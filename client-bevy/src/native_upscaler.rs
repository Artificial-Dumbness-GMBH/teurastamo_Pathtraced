#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UpscalerModus {
    #[default]
    Native,
    Fsr316,
    Fsr411,
    XeSS,
}

impl UpscalerModus {
    pub fn naechster(self) -> Self {
        match self {
            Self::Native => Self::Fsr316,
            Self::Fsr316 => Self::Fsr411,
            Self::Fsr411 => Self::XeSS,
            Self::XeSS => Self::Native,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Native => "Aus (Nativ)",
            Self::Fsr316 => "FSR 3.1.6",
            Self::Fsr411 => "FSR 4.1.1",
            Self::XeSS => "XeSS 2.0",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QualitaetsStufe {
    #[default]
    Quality,
    Balanced,
    Performance,
    NativeAA,
}

impl QualitaetsStufe {
    pub fn naechste(self) -> Self {
        match self {
            Self::Quality => Self::Balanced,
            Self::Balanced => Self::Performance,
            Self::Performance => Self::NativeAA,
            Self::NativeAA => Self::Quality,
        }
    }

    pub fn faktor(self) -> f32 {
        match self {
            Self::Quality => 1.0 / 1.5,     // 66.7%
            Self::Balanced => 1.0 / 1.7,    // 58.8%
            Self::Performance => 0.5,       // 50.0%
            Self::NativeAA => 1.0,          // 100%
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Quality => "Quality",
            Self::Balanced => "Balanced",
            Self::Performance => "Performance",
            Self::NativeAA => "NativeAA",
        }
    }
}

pub struct NativeDispatchInfo {
    pub render_w: u32,
    pub render_h: u32,
    pub display_w: u32,
    pub display_h: u32,
    pub jitter_x: f32,
    pub jitter_y: f32,
    pub delta_ms: f32,
    pub fov_y_rad: f32,
    pub near_z: f32,
    pub far_z: f32,
    pub reset: bool,
    pub native_out_is_common: bool,
    pub sharpness: f32,
}

#[cfg(target_os = "windows")]
mod imp {
    use std::{
        ffi::{c_char, c_void, CStr},
        path::PathBuf,
        ptr::null_mut,
    };

    use bevy::render::{render_resource::Texture, renderer::RenderDevice};
    use bevy::log::{info, warn};
    use windows::{
        core::{Interface, PCWSTR},
        Win32::{
            Foundation::{CloseHandle, HANDLE, HMODULE, WAIT_OBJECT_0},
            Graphics::{
                Direct3D12::*,
                Dxgi::Common::DXGI_FORMAT_R16G16B16A16_FLOAT,
            },
            System::{
                LibraryLoader::{GetProcAddress, LoadLibraryW},
                Threading::{CreateEventW, WaitForSingleObject},
            },
        },
    };

    use super::{NativeDispatchInfo, QualitaetsStufe, UpscalerModus};

    // =========================================================================
    // AMD FidelityFX API (FSR 3.1.6 / FSR 4.1.1) C-ABI
    // =========================================================================
    const FFX_OK: u32 = 0;
    const FFX_DESC_BACKEND_DX12: u64 = 0x0000_0002;
    const FFX_DESC_GET_VERSIONS: u64 = 0x0000_0004;
    const FFX_DESC_OVERRIDE_VERSION: u64 = 0x0000_0006;
    const FFX_DESC_CREATE_UPSCALE: u64 = 0x0001_0000;
    const FFX_DESC_DISPATCH_UPSCALE: u64 = 0x0001_0001;

    const FFX_UPSCALE_HDR: u32 = 1 << 0;
    const FFX_UPSCALE_AUTO_EXPOSURE: u32 = 1 << 3;
    const FFX_UPSCALE_DYNAMIC_RES: u32 = 1 << 4;
    const FFX_UPSCALE_INT8_RDNA3: u32 = 1 << 8;
    const FFX_UPSCALE_NATIVE_AA: u32 = 1 << 9;

    const FFX_FMT_RGBA16F: u32 = 6;
    const FFX_FMT_R32F: u32 = 9;
    const FFX_FMT_RG16F: u32 = 15;

    const FFX_STATE_UAV: u32 = 1 << 1;
    const FFX_STATE_COMPUTE_READ: u32 = 1 << 2;

    #[repr(C)]
    struct FfxHeader {
        desc_type: u64,
        p_next: *mut FfxHeader,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FfxDims2D {
        width: u32,
        height: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FfxFloat2D {
        x: f32,
        y: f32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FfxResourceDesc {
        res_type: u32,
        format: u32,
        width: u32,
        height: u32,
        depth: u32,
        mip_count: u32,
        flags: u32,
        usage: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FfxResource {
        resource: *mut c_void,
        description: FfxResourceDesc,
        state: u32,
    }

    #[repr(C)]
    struct FfxCreateBackendDx12Desc {
        header: FfxHeader,
        device: *mut c_void,
    }

    #[repr(C)]
    struct FfxOverrideVersionDesc {
        header: FfxHeader,
        version_id: u64,
    }

    #[repr(C)]
    struct FfxQueryGetVersionsDesc {
        header: FfxHeader,
        create_desc_type: u64,
        device: *mut c_void,
        output_count: *mut u64,
        version_ids: *mut u64,
        version_names: *mut *const c_char,
    }

    #[repr(C)]
    struct FfxCreateContextUpscaleDesc {
        header: FfxHeader,
        flags: u32,
        max_render_size: FfxDims2D,
        max_upscale_size: FfxDims2D,
        fp_message: *mut c_void,
    }

    #[repr(C)]
    struct FfxDispatchUpscaleDesc {
        header: FfxHeader,
        command_list: *mut c_void,
        color: FfxResource,
        depth: FfxResource,
        motion_vectors: FfxResource,
        exposure: FfxResource,
        reactive: FfxResource,
        transparency_and_composition: FfxResource,
        output: FfxResource,
        jitter_offset: FfxFloat2D,
        motion_vector_scale: FfxFloat2D,
        render_size: FfxDims2D,
        upscale_size: FfxDims2D,
        enable_sharpening: bool,
        sharpness: f32,
        frame_time_delta: f32,
        pre_exposure: f32,
        reset: bool,
        camera_near: f32,
        camera_far: f32,
        camera_fov_angle_vertical: f32,
        view_space_to_meters_factor: f32,
        flags: u32,
    }

    type FnFfxCreateContext = unsafe extern "C" fn(*mut *mut c_void, *const FfxHeader, *mut c_void) -> u32;
    type FnFfxDestroyContext = unsafe extern "C" fn(*mut *mut c_void, *mut c_void) -> u32;
    type FnFfxQuery = unsafe extern "C" fn(*mut *mut c_void, *mut FfxHeader) -> u32;
    type FnFfxDispatch = unsafe extern "C" fn(*mut *mut c_void, *const FfxHeader) -> u32;

    // =========================================================================
    // Intel XeSS 2.0 C-ABI
    // =========================================================================
    const XESS_OK: i32 = 0;
    const XESS_QUALITY_PERF: u32 = 101;
    const XESS_QUALITY_BALANCED: u32 = 102;
    const XESS_QUALITY_QUALITY: u32 = 103;
    const XESS_QUALITY_AA: u32 = 106;
    const XESS_INIT_AUTO_EXPOSURE: u32 = 1 << 2;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct XessVersion {
        major: u16,
        minor: u16,
        patch: u16,
        reserved: u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct XessCoord2D {
        x: u32,
        y: u32,
    }

    #[repr(C)]
    struct XessD3D12InitParams {
        output_resolution: XessCoord2D,
        quality_setting: u32,
        init_flags: u32,
        creation_node_mask: u32,
        visible_node_mask: u32,
        p_temp_buffer_heap: *mut c_void,
        buffer_heap_offset: u64,
        p_temp_texture_heap: *mut c_void,
        texture_heap_offset: u64,
        p_pipeline_library: *mut c_void,
    }

    #[repr(C)]
    struct XessD3D12ExecuteParams {
        p_color_texture: *mut c_void,
        p_velocity_texture: *mut c_void,
        p_depth_texture: *mut c_void,
        p_exposure_scale_texture: *mut c_void,
        p_responsive_pixel_mask_texture: *mut c_void,
        p_output_texture: *mut c_void,
        jitter_offset_x: f32,
        jitter_offset_y: f32,
        exposure_scale: f32,
        reset_history: u32,
        input_width: u32,
        input_height: u32,
        input_color_base: XessCoord2D,
        input_motion_vector_base: XessCoord2D,
        input_depth_base: XessCoord2D,
        input_responsive_mask_base: XessCoord2D,
        output_color_base: XessCoord2D,
    }

    type FnXessCreate = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> i32;
    type FnXessDestroy = unsafe extern "C" fn(*mut c_void) -> i32;
    type FnXessInit = unsafe extern "C" fn(*mut c_void, *const XessD3D12InitParams) -> i32;
    type FnXessExecute = unsafe extern "C" fn(*mut c_void, *mut c_void, *const XessD3D12ExecuteParams) -> i32;
    type FnXessGetVersion = unsafe extern "C" fn(*mut XessVersion) -> i32;
    type FnXessSetScale = unsafe extern "C" fn(*mut c_void, f32, f32) -> i32;

    fn wide_z(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn load_dll(names: &[&str]) -> Option<(HMODULE, String)> {
        let mut search_dirs: Vec<PathBuf> = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                search_dirs.push(dir.to_path_buf());
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            search_dirs.push(cwd.clone());
            search_dirs.push(cwd.join("dist"));
        }

        for name in names {
            for dir in &search_dirs {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    let w = wide_z(&candidate.to_string_lossy());
                    if let Ok(h) = unsafe { LoadLibraryW(PCWSTR(w.as_ptr())) } {
                        if !h.is_invalid() {
                            return Some((h, candidate.display().to_string()));
                        }
                    }
                }
            }
            let w = wide_z(name);
            if let Ok(h) = unsafe { LoadLibraryW(PCWSTR(w.as_ptr())) } {
                if !h.is_invalid() {
                    return Some((h, (*name).to_owned()));
                }
            }
        }
        None
    }

    unsafe fn get_proc<T>(module: HMODULE, sym: &[u8]) -> Option<T> {
        let addr = unsafe { GetProcAddress(module, windows::core::PCSTR(sym.as_ptr())) }?;
        Some(unsafe { std::mem::transmute_copy::<_, T>(&addr) })
    }

    struct Dx12CmdHelper {
        device: ID3D12Device,
        queue: ID3D12CommandQueue,
        allocator: ID3D12CommandAllocator,
        cmd_list: ID3D12GraphicsCommandList,
        fence: ID3D12Fence,
        event: HANDLE,
        fence_val: u64,
    }

    impl Dx12CmdHelper {
        unsafe fn new(device: ID3D12Device, queue: ID3D12CommandQueue) -> Option<Self> {
            let allocator: ID3D12CommandAllocator =
                unsafe { device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT) }.ok()?;
            let cmd_list: ID3D12GraphicsCommandList = unsafe {
                device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
            }
            .ok()?;
            let _ = unsafe { cmd_list.Close() };
            let fence: ID3D12Fence = unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.ok()?;
            let event = unsafe { CreateEventW(None, false, false, None) }.ok()?;
            Some(Self {
                device,
                queue,
                allocator,
                cmd_list,
                fence,
                event,
                fence_val: 0,
            })
        }

        unsafe fn begin(&self) -> bool {
            unsafe { self.allocator.Reset() }.is_ok()
                && unsafe { self.cmd_list.Reset(&self.allocator, None) }.is_ok()
        }

        unsafe fn submit_and_wait(&mut self) -> bool {
            if unsafe { self.cmd_list.Close() }.is_err() {
                return false;
            }
            let list_base: ID3D12CommandList = match self.cmd_list.cast() {
                Ok(l) => l,
                Err(_) => return false,
            };
            unsafe { self.queue.ExecuteCommandLists(&[Some(list_base)]) };
            self.fence_val += 1;
            if unsafe { self.queue.Signal(&self.fence, self.fence_val) }.is_err() {
                return false;
            }
            if unsafe { self.fence.GetCompletedValue() } < self.fence_val {
                if unsafe { self.fence.SetEventOnCompletion(self.fence_val, self.event) }.is_ok() {
                    let _ = unsafe { WaitForSingleObject(self.event, 2000) } == WAIT_OBJECT_0;
                }
            }
            true
        }
    }

    impl Drop for Dx12CmdHelper {
        fn drop(&mut self) {
            if !self.event.is_invalid() {
                let _ = unsafe { CloseHandle(self.event) };
            }
        }
    }

    unsafe fn transition_barrier(
        cmd_list: &ID3D12GraphicsCommandList,
        res: &ID3D12Resource,
        before: D3D12_RESOURCE_STATES,
        after: D3D12_RESOURCE_STATES,
    ) {
        if before == after {
            return;
        }
        let barrier = D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: unsafe { std::mem::transmute_copy(res) },
                    Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                    StateBefore: before,
                    StateAfter: after,
                }),
            },
        };
        unsafe { cmd_list.ResourceBarrier(&[barrier]) };
    }

    struct FfxState {
        _mod: HMODULE,
        create_ctx: FnFfxCreateContext,
        destroy_ctx: FnFfxDestroyContext,
        query: FnFfxQuery,
        dispatch: FnFfxDispatch,
        ctx: *mut c_void,
        versions: Vec<(u64, String)>,
        active_modus: UpscalerModus,
        render_w: u32,
        render_h: u32,
        display_w: u32,
        display_h: u32,
        qualitaet: QualitaetsStufe,
    }

    struct XessState {
        _mod: HMODULE,
        create_ctx: FnXessCreate,
        destroy_ctx: FnXessDestroy,
        init: FnXessInit,
        execute: FnXessExecute,
        set_jitter_scale: Option<FnXessSetScale>,
        set_vel_scale: Option<FnXessSetScale>,
        ctx: *mut c_void,
        ready: bool,
        version_str: String,
        display_w: u32,
        display_h: u32,
        qualitaet: QualitaetsStufe,
    }

    pub struct NativeUpscalerBridge {
        dx12: Option<Dx12CmdHelper>,
        ffx: Option<FfxState>,
        xess: Option<XessState>,
        pub letzter_status: String,
    }

    // SAFETY: Wird ausschliesslich im Bevy-Render-Thread unter &mut ResMut<NativeUpscalerBridge> genutzt.
    unsafe impl Send for NativeUpscalerBridge {}
    unsafe impl Sync for NativeUpscalerBridge {}

    impl NativeUpscalerBridge {
        pub fn new(render_device: &RenderDevice) -> Self {
            let mut bridge = Self {
                dx12: None,
                ffx: None,
                xess: None,
                letzter_status: "WGSL TSR".to_owned(),
            };

            let hal_guard = unsafe { render_device.wgpu_device().as_hal::<wgpu::hal::api::Dx12>() };
            let Some(hal_dev) = hal_guard else {
                info!("Native DX12 Upscaler: wgpu laeuft nicht auf DX12 -> nutze WGSL TSR.");
                return bridge;
            };
            let d3d_dev = hal_dev.raw_device().clone();
            let d3d_queue = hal_dev.raw_queue().clone();
            drop(hal_dev);

            bridge.dx12 = unsafe { Dx12CmdHelper::new(d3d_dev.clone(), d3d_queue) };
            if bridge.dx12.is_none() {
                warn!("Konnte DX12-CommandList fuer FSR/XeSS nicht anlegen.");
                return bridge;
            }

            // 1. AMD FidelityFX Loader/Upscaler (FSR 3.1.6 & FSR 4.1.1) laden
            if let Some((ffx_mod, pfad)) = unsafe {
                load_dll(&[
                    "amd_fidelityfx_loader_dx12.dll",
                    "amd_fidelityfx_upscaler_dx12.dll",
                    "amd_fidelityfx_dx12.dll",
                ])
            } {
                unsafe {
                    if let (Some(create_ctx), Some(destroy_ctx), Some(query), Some(dispatch)) = (
                        get_proc::<FnFfxCreateContext>(ffx_mod, b"ffxCreateContext\0"),
                        get_proc::<FnFfxDestroyContext>(ffx_mod, b"ffxDestroyContext\0"),
                        get_proc::<FnFfxQuery>(ffx_mod, b"ffxQuery\0"),
                        get_proc::<FnFfxDispatch>(ffx_mod, b"ffxDispatch\0"),
                    ) {
                        let versions = query_ffx_versions(query, d3d_dev.as_raw());
                        info!(
                            "AMD FidelityFX geladen ({}): {} Versionen gefunden: {:?}",
                            pfad,
                            versions.len(),
                            versions
                        );
                        bridge.ffx = Some(FfxState {
                            _mod: ffx_mod,
                            create_ctx,
                            destroy_ctx,
                            query,
                            dispatch,
                            ctx: null_mut(),
                            versions,
                            active_modus: UpscalerModus::Native,
                            render_w: 0,
                            render_h: 0,
                            display_w: 0,
                            display_h: 0,
                            qualitaet: QualitaetsStufe::Quality,
                        });
                    } else {
                        warn!("AMD FidelityFX DLL gefunden ({pfad}), aber Exporte fehlen.");
                    }
                }
            } else {
                info!("amd_fidelityfx_loader_dx12.dll nicht gefunden -> FSR faellt auf WGSL TSR zurueck.");
            }

            // 2. Intel XeSS (libxess.dll) laden
            if let Some((xess_mod, pfad)) = unsafe { load_dll(&["libxess.dll"]) } {
                unsafe {
                    if let (Some(create_ctx), Some(destroy_ctx), Some(init), Some(execute)) = (
                        get_proc::<FnXessCreate>(xess_mod, b"xessD3D12CreateContext\0"),
                        get_proc::<FnXessDestroy>(xess_mod, b"xessDestroyContext\0"),
                        get_proc::<FnXessInit>(xess_mod, b"xessD3D12Init\0"),
                        get_proc::<FnXessExecute>(xess_mod, b"xessD3D12Execute\0"),
                    ) {
                        let get_ver = get_proc::<FnXessGetVersion>(xess_mod, b"xessGetVersion\0");
                        let set_jitter_scale = get_proc::<FnXessSetScale>(xess_mod, b"xessSetJitterScale\0");
                        let set_vel_scale = get_proc::<FnXessSetScale>(xess_mod, b"xessSetVelocityScale\0");

                        let mut ver = XessVersion::default();
                        if let Some(gv) = get_ver {
                            let _ = gv(&mut ver);
                        }
                        let ver_str = format!("{}.{}.{}", ver.major, ver.minor, ver.patch);
                        let mut ctx: *mut c_void = null_mut();
                        let rc = create_ctx(d3d_dev.as_raw(), &mut ctx);
                        if rc == XESS_OK && !ctx.is_null() {
                            info!("Intel XeSS {} geladen ({})", ver_str, pfad);
                            bridge.xess = Some(XessState {
                                _mod: xess_mod,
                                create_ctx,
                                destroy_ctx,
                                init,
                                execute,
                                set_jitter_scale,
                                set_vel_scale,
                                ctx,
                                ready: false,
                                version_str: ver_str,
                                display_w: 0,
                                display_h: 0,
                                qualitaet: QualitaetsStufe::Quality,
                            });
                        } else {
                            warn!("xessD3D12CreateContext fehlgeschlagen (rc={rc}).");
                        }
                    }
                }
            } else {
                info!("libxess.dll nicht gefunden -> XeSS faellt auf WGSL TSR zurueck.");
            }

            bridge
        }

        pub fn try_dispatch(
            &mut self,
            modus: UpscalerModus,
            qualitaet: QualitaetsStufe,
            info: &NativeDispatchInfo,
            color_tex: &Texture,
            depth_tex: &Texture,
            motion_tex: &Texture,
            output_tex: &Texture,
        ) -> bool {
            if modus == UpscalerModus::Native {
                self.letzter_status = "WGSL TSR".to_owned();
                return false;
            }

            let Some(dx12) = self.dx12.as_mut() else {
                self.letzter_status = "WGSL TSR".to_owned();
                return false;
            };

            let (Some(c_hal), Some(d_hal), Some(m_hal), Some(o_hal)) = (
                unsafe { color_tex.as_hal::<wgpu::hal::api::Dx12>() },
                unsafe { depth_tex.as_hal::<wgpu::hal::api::Dx12>() },
                unsafe { motion_tex.as_hal::<wgpu::hal::api::Dx12>() },
                unsafe { output_tex.as_hal::<wgpu::hal::api::Dx12>() },
            ) else {
                self.letzter_status = "WGSL TSR".to_owned();
                return false;
            };

            let c_res = unsafe { c_hal.raw_resource() };
            let d_res = unsafe { d_hal.raw_resource() };
            let m_res = unsafe { m_hal.raw_resource() };
            let o_res = unsafe { o_hal.raw_resource() };

            let out_before = if info.native_out_is_common {
                D3D12_RESOURCE_STATE_COMMON
            } else {
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE
            };

            match modus {
                UpscalerModus::Fsr316 | UpscalerModus::Fsr411 => {
                    let Some(ffx) = self.ffx.as_mut() else {
                        self.letzter_status = "WGSL TSR (DLL fehlt)".to_owned();
                        return false;
                    };
                    if !ensure_ffx_context(ffx, &dx12.device, modus, qualitaet, info) {
                        self.letzter_status = format!("WGSL TSR ({} Init)", modus.name());
                        return false;
                    }
                    unsafe {
                        if !dx12.begin() {
                            return false;
                        }
                        transition_barrier(&dx12.cmd_list, c_res, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
                        transition_barrier(&dx12.cmd_list, d_res, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
                        transition_barrier(&dx12.cmd_list, m_res, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
                        transition_barrier(&dx12.cmd_list, o_res, out_before, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);

                        let d = FfxDispatchUpscaleDesc {
                            header: FfxHeader {
                                desc_type: FFX_DESC_DISPATCH_UPSCALE,
                                p_next: null_mut(),
                            },
                            command_list: dx12.cmd_list.as_raw(),
                            color: make_ffx_res(c_res.as_raw(), FFX_FMT_RGBA16F, info.render_w, info.render_h, FFX_STATE_COMPUTE_READ),
                            depth: make_ffx_res(d_res.as_raw(), FFX_FMT_R32F, info.render_w, info.render_h, FFX_STATE_COMPUTE_READ),
                            motion_vectors: make_ffx_res(m_res.as_raw(), FFX_FMT_RG16F, info.render_w, info.render_h, FFX_STATE_COMPUTE_READ),
                            exposure: empty_ffx_res(),
                            reactive: empty_ffx_res(),
                            transparency_and_composition: empty_ffx_res(),
                            output: make_ffx_res(o_res.as_raw(), FFX_FMT_RGBA16F, info.display_w, info.display_h, FFX_STATE_UAV),
                            jitter_offset: FfxFloat2D { x: -info.jitter_x, y: -info.jitter_y },
                            motion_vector_scale: FfxFloat2D { x: info.render_w as f32, y: info.render_h as f32 },
                            render_size: FfxDims2D { width: info.render_w, height: info.render_h },
                            upscale_size: FfxDims2D { width: info.display_w, height: info.display_h },
                            enable_sharpening: info.sharpness > 0.01,
                            sharpness: info.sharpness,
                            frame_time_delta: info.delta_ms.max(0.1),
                            pre_exposure: 1.0,
                            reset: info.reset,
                            camera_near: info.near_z,
                            camera_far: info.far_z,
                            camera_fov_angle_vertical: info.fov_y_rad,
                            view_space_to_meters_factor: 1.0,
                            flags: 0,
                        };
                        let rc = (ffx.dispatch)(&mut ffx.ctx, &d.header);

                        transition_barrier(&dx12.cmd_list, c_res, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
                        transition_barrier(&dx12.cmd_list, d_res, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
                        transition_barrier(&dx12.cmd_list, m_res, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
                        transition_barrier(&dx12.cmd_list, o_res, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, out_before);

                        if !dx12.submit_and_wait() || rc != FFX_OK {
                            self.letzter_status = format!("WGSL TSR ({} rc={rc})", modus.name());
                            return false;
                        }
                    }
                    self.letzter_status = format!("Native DX12 {}", modus.name());
                    true
                }
                UpscalerModus::XeSS => {
                    let Some(xess) = self.xess.as_mut() else {
                        self.letzter_status = "WGSL TSR (libxess fehlt)".to_owned();
                        return false;
                    };
                    if !ensure_xess_context(xess, &dx12.device, qualitaet, info) {
                        self.letzter_status = "WGSL TSR (XeSS Init)".to_owned();
                        return false;
                    }
                    unsafe {
                        if !dx12.begin() {
                            return false;
                        }
                        if let Some(sv) = xess.set_vel_scale {
                            let _ = sv(xess.ctx, info.render_w as f32, info.render_h as f32);
                        }
                        transition_barrier(&dx12.cmd_list, c_res, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
                        transition_barrier(&dx12.cmd_list, d_res, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
                        transition_barrier(&dx12.cmd_list, m_res, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
                        transition_barrier(&dx12.cmd_list, o_res, out_before, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);

                        let exec = XessD3D12ExecuteParams {
                            p_color_texture: c_res.as_raw(),
                            p_velocity_texture: m_res.as_raw(),
                            p_depth_texture: d_res.as_raw(),
                            p_exposure_scale_texture: null_mut(),
                            p_responsive_pixel_mask_texture: null_mut(),
                            p_output_texture: o_res.as_raw(),
                            jitter_offset_x: info.jitter_x,
                            jitter_offset_y: info.jitter_y,
                            exposure_scale: 1.0,
                            reset_history: u32::from(info.reset),
                            input_width: info.render_w,
                            input_height: info.render_h,
                            input_color_base: XessCoord2D::default(),
                            input_motion_vector_base: XessCoord2D::default(),
                            input_depth_base: XessCoord2D::default(),
                            input_responsive_mask_base: XessCoord2D::default(),
                            output_color_base: XessCoord2D::default(),
                        };
                        let rc = (xess.execute)(xess.ctx, dx12.cmd_list.as_raw(), &exec);

                        transition_barrier(&dx12.cmd_list, c_res, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
                        transition_barrier(&dx12.cmd_list, d_res, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
                        transition_barrier(&dx12.cmd_list, m_res, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
                        transition_barrier(&dx12.cmd_list, o_res, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, out_before);

                        if !dx12.submit_and_wait() || rc != XESS_OK {
                            self.letzter_status = format!("WGSL TSR (XeSS rc={rc})");
                            return false;
                        }
                    }
                    self.letzter_status = format!("Native DX12 XeSS {}", xess.version_str);
                    true
                }
                UpscalerModus::Native => unreachable!(),
            }
        }
    }

    impl Drop for NativeUpscalerBridge {
        fn drop(&mut self) {
            if let Some(mut ffx) = self.ffx.take() {
                if !ffx.ctx.is_null() {
                    unsafe {
                        let _ = (ffx.destroy_ctx)(&mut ffx.ctx, null_mut());
                    }
                }
            }
            if let Some(xess) = self.xess.take() {
                if !xess.ctx.is_null() {
                    unsafe {
                        let _ = (xess.destroy_ctx)(xess.ctx);
                    }
                }
            }
        }
    }

    unsafe fn query_ffx_versions(query: FnFfxQuery, device_raw: *mut c_void) -> Vec<(u64, String)> {
        let mut count: u64 = 0;
        let mut backend = FfxCreateBackendDx12Desc {
            header: FfxHeader {
                desc_type: FFX_DESC_BACKEND_DX12,
                p_next: null_mut(),
            },
            device: device_raw,
        };
        let mut q = FfxQueryGetVersionsDesc {
            header: FfxHeader {
                desc_type: FFX_DESC_GET_VERSIONS,
                p_next: &mut backend.header,
            },
            create_desc_type: FFX_DESC_CREATE_UPSCALE,
            device: device_raw,
            output_count: &mut count,
            version_ids: null_mut(),
            version_names: null_mut(),
        };
        if unsafe { query(null_mut(), &mut q.header) } != FFX_OK || count == 0 {
            return Vec::new();
        }
        let n = (count as usize).min(32);
        let mut ids = vec![0u64; n];
        let mut names: Vec<*const c_char> = vec![std::ptr::null(); n];
        count = n as u64;
        q.version_ids = ids.as_mut_ptr();
        q.version_names = names.as_mut_ptr();
        if unsafe { query(null_mut(), &mut q.header) } != FFX_OK {
            return Vec::new();
        }
        let mut out = Vec::new();
        for i in 0..(count as usize).min(n) {
            let name = if names[i].is_null() {
                format!("0x{:x}", ids[i])
            } else {
                unsafe { CStr::from_ptr(names[i]) }.to_string_lossy().into_owned()
            };
            out.push((ids[i], name));
        }
        out
    }

    fn ensure_ffx_context(
        ffx: &mut FfxState,
        device: &ID3D12Device,
        modus: UpscalerModus,
        qualitaet: QualitaetsStufe,
        info: &NativeDispatchInfo,
    ) -> bool {
        if !ffx.ctx.is_null()
            && ffx.active_modus == modus
            && ffx.render_w == info.render_w
            && ffx.render_h == info.render_h
            && ffx.display_w == info.display_w
            && ffx.display_h == info.display_h
            && ffx.qualitaet == qualitaet
        {
            return true;
        }

        if !ffx.ctx.is_null() {
            unsafe {
                let _ = (ffx.destroy_ctx)(&mut ffx.ctx, null_mut());
            }
            ffx.ctx = null_mut();
        }

        let gesuchte_version = match modus {
            UpscalerModus::Fsr316 => ffx
                .versions
                .iter()
                .find(|(_, name)| name.contains("3.1"))
                .map(|(id, _)| *id),
            UpscalerModus::Fsr411 => ffx
                .versions
                .iter()
                .find(|(_, name)| name.contains("4.1") || name.contains("4.0"))
                .map(|(id, _)| *id),
            _ => None,
        };

        let mut backend = FfxCreateBackendDx12Desc {
            header: FfxHeader {
                desc_type: FFX_DESC_BACKEND_DX12,
                p_next: null_mut(),
            },
            device: device.as_raw(),
        };
        let mut override_ver = FfxOverrideVersionDesc {
            header: FfxHeader {
                desc_type: FFX_DESC_OVERRIDE_VERSION,
                p_next: &mut backend.header,
            },
            version_id: gesuchte_version.unwrap_or(0),
        };
        let next_ptr = if gesuchte_version.is_some() {
            &mut override_ver.header as *mut FfxHeader
        } else {
            &mut backend.header as *mut FfxHeader
        };

        let mut flags = FFX_UPSCALE_HDR | FFX_UPSCALE_AUTO_EXPOSURE | FFX_UPSCALE_DYNAMIC_RES;
        if modus == UpscalerModus::Fsr411 {
            flags |= FFX_UPSCALE_INT8_RDNA3;
        }
        if qualitaet == QualitaetsStufe::NativeAA {
            flags |= FFX_UPSCALE_NATIVE_AA;
        }

        let create_desc = FfxCreateContextUpscaleDesc {
            header: FfxHeader {
                desc_type: FFX_DESC_CREATE_UPSCALE,
                p_next: next_ptr,
            },
            flags,
            max_render_size: FfxDims2D {
                width: info.render_w.max(1),
                height: info.render_h.max(1),
            },
            max_upscale_size: FfxDims2D {
                width: info.display_w.max(1),
                height: info.display_h.max(1),
            },
            fp_message: null_mut(),
        };

        let rc = unsafe { (ffx.create_ctx)(&mut ffx.ctx, &create_desc.header, null_mut()) };
        if rc != FFX_OK || ffx.ctx.is_null() {
            warn!("ffxCreateContext ({}) fehlgeschlagen: rc={rc}", modus.name());
            ffx.ctx = null_mut();
            return false;
        }

        ffx.active_modus = modus;
        ffx.render_w = info.render_w;
        ffx.render_h = info.render_h;
        ffx.display_w = info.display_w;
        ffx.display_h = info.display_h;
        ffx.qualitaet = qualitaet;
        true
    }

    fn ensure_xess_context(
        xess: &mut XessState,
        device: &ID3D12Device,
        qualitaet: QualitaetsStufe,
        info: &NativeDispatchInfo,
    ) -> bool {
        if xess.ctx.is_null() {
            let mut ctx: *mut c_void = null_mut();
            let rc = unsafe { (xess.create_ctx)(device.as_raw(), &mut ctx) };
            if rc != XESS_OK || ctx.is_null() {
                return false;
            }
            xess.ctx = ctx;
        }
        if xess.ready
            && xess.display_w == info.display_w
            && xess.display_h == info.display_h
            && xess.qualitaet == qualitaet
        {
            return true;
        }

        let q = match qualitaet {
            QualitaetsStufe::Quality => XESS_QUALITY_QUALITY,
            QualitaetsStufe::Balanced => XESS_QUALITY_BALANCED,
            QualitaetsStufe::Performance => XESS_QUALITY_PERF,
            QualitaetsStufe::NativeAA => XESS_QUALITY_AA,
        };
        let params = XessD3D12InitParams {
            output_resolution: XessCoord2D {
                x: info.display_w.max(1),
                y: info.display_h.max(1),
            },
            quality_setting: q,
            init_flags: XESS_INIT_AUTO_EXPOSURE,
            creation_node_mask: 0,
            visible_node_mask: 0,
            p_temp_buffer_heap: null_mut(),
            buffer_heap_offset: 0,
            p_temp_texture_heap: null_mut(),
            texture_heap_offset: 0,
            p_pipeline_library: null_mut(),
        };
        let rc = unsafe { (xess.init)(xess.ctx, &params) };
        if rc != XESS_OK {
            warn!("xessD3D12Init fehlgeschlagen: rc={rc}");
            return false;
        }
        if let Some(sj) = xess.set_jitter_scale {
            let _ = unsafe { sj(xess.ctx, 1.0, 1.0) };
        }
        let _ = DXGI_FORMAT_R16G16B16A16_FLOAT;
        xess.ready = true;
        xess.display_w = info.display_w;
        xess.display_h = info.display_h;
        xess.qualitaet = qualitaet;
        true
    }

    fn make_ffx_res(
        res: *mut c_void,
        format: u32,
        width: u32,
        height: u32,
        state: u32,
    ) -> FfxResource {
        FfxResource {
            resource: res,
            description: FfxResourceDesc {
                res_type: 1,
                format,
                width,
                height,
                depth: 1,
                mip_count: 1,
                flags: 0,
                usage: 0,
            },
            state,
        }
    }

    fn empty_ffx_res() -> FfxResource {
        FfxResource {
            resource: null_mut(),
            description: FfxResourceDesc {
                res_type: 0,
                format: 0,
                width: 0,
                height: 0,
                depth: 0,
                mip_count: 0,
                flags: 0,
                usage: 0,
            },
            state: 0,
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use bevy::render::{render_resource::Texture, renderer::RenderDevice};
    use super::{NativeDispatchInfo, QualitaetsStufe, UpscalerModus};

    pub struct NativeUpscalerBridge {
        pub letzter_status: String,
    }

    impl NativeUpscalerBridge {
        pub fn new(_: &RenderDevice) -> Self {
            Self {
                letzter_status: "WGSL TSR".to_owned(),
            }
        }

        pub fn try_dispatch(
            &mut self,
            _: UpscalerModus,
            _: QualitaetsStufe,
            _: &NativeDispatchInfo,
            _: &Texture,
            _: &Texture,
            _: &Texture,
            _: &Texture,
        ) -> bool {
            self.letzter_status = "WGSL TSR".to_owned();
            false
        }
    }
}

pub use imp::NativeUpscalerBridge;
