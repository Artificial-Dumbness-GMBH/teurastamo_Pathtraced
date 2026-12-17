use std::sync::{Arc, Mutex};

use bevy::{
    asset::{uuid_handle, RenderAssetUsages},
    camera::CameraProjection,
    core_pipeline::schedule::camera_driver,
    prelude::*,
    render::{
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{
                storage_buffer, storage_buffer_read_only, texture_2d, texture_storage_2d,
                uniform_buffer,
            },
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue},
        storage::{GpuShaderBuffer, ShaderBuffer},
        texture::GpuImage,
        Render, RenderApp, RenderStartup, RenderSystems,
    },
};

use crate::{
    bvh::baue_bvh,
    figuren::{rt_proxy_zu_szene_boxen, RtFigurProxy},
    fotomodus::FotomodusStatus,
    native_upscaler::{NativeDispatchInfo, NativeUpscalerBridge, QualitaetsStufe, UpscalerModus},
    net::NetzClient,
    shader::TagNachtZustand,
    steuerung::SpielKamera,
    szene::{sammel_szene_boxen, SzeneBox},
};

const RT_SHADER_HANDLE: Handle<Shader> = uuid_handle!("6e2b40c1-3f9e-4d19-9a0b-51c2a7e8f001");
const UPSCALER_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("9a71c3e2-1d4b-4b88-8c23-44f0d92e1b02");
const DENOISER_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("4b8e9a12-7c3d-4f5a-b012-88e1d9a4c303");

pub const DISPLAY_W: u32 = 1280;
pub const DISPLAY_H: u32 = 720;
const WORKGROUP: u32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderModus {
    #[default]
    Raster,
    Raytracing,
    Pathtracing,
}

impl RenderModus {
    pub fn naechster(self) -> Self {
        match self {
            Self::Raster => Self::Raytracing,
            Self::Raytracing => Self::Pathtracing,
            Self::Pathtracing => Self::Raster,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Raster => "Raster",
            Self::Raytracing => "Echtzeit-RT",
            Self::Pathtracing => "Echtzeit-PT",
        }
    }
}

pub fn render_aufloesung(stufe: QualitaetsStufe) -> (u32, u32) {
    match stufe {
        QualitaetsStufe::Quality => (856, 480),
        QualitaetsStufe::Balanced => (752, 424),
        QualitaetsStufe::Performance => (640, 360),
        QualitaetsStufe::NativeAA => (DISPLAY_W, DISPLAY_H),
    }
}

fn halton(mut index: u32, base: u32) -> f32 {
    let mut f = 1.0_f32;
    let mut r = 0.0_f32;
    while index > 0 {
        f /= base as f32;
        r += f * (index % base) as f32;
        index /= base;
    }
    r
}

#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct RtParamsGpu {
    pub cam_pos: Vec4,
    pub cam_forward: Vec4,
    pub cam_right: Vec4,
    pub cam_up: Vec4,
    pub sun_dir: Vec4,
    pub sky_top: Vec4,
    pub sky_horizon: Vec4,
    pub prev_view_proj: Mat4,
    pub jitter_and_planes: Vec4,
    pub dims: UVec4,
    pub counts: UVec4,
}

#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct UpscaleParamsGpu {
    pub dims: UVec4,
    pub flags: Vec4,
}

#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct DenoiseParamsGpu {
    pub dims: UVec4,
    pub flags: Vec4,
}

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct RtStatus {
    pub modus: RenderModus,
    pub upscaler: UpscalerModus,
    pub qualitaet: QualitaetsStufe,
    pub denoiser_aktiv: bool,
    pub render_w: u32,
    pub render_h: u32,
    pub frame_idx: u32,
    pub reset_history: bool,
    pub delta_ms: f32,
    pub fov_y_rad: f32,
    pub fotomodus_aktiv: bool,
    pub params: RtParamsGpu,
    pub upscale_params: UpscaleParamsGpu,
    pub denoise_params_p1: DenoiseParamsGpu,
    pub denoise_params_p2: DenoiseParamsGpu,
    pub denoise_params_p3: DenoiseParamsGpu,
    pub color_hdr: Option<Handle<Image>>,
    pub normal_tex: Option<Handle<Image>>,
    pub albedo_tex: Option<Handle<Image>>,
    pub denoise_tmp: Option<Handle<Image>>,
    pub denoised_hdr: Option<Handle<Image>>,
    pub depth_tex: Option<Handle<Image>>,
    pub motion_tex: Option<Handle<Image>>,
    pub native_upscaled: Option<Handle<Image>>,
    pub display_ldr: Option<Handle<Image>>,
    pub accum_buf: Option<Handle<ShaderBuffer>>,
    pub radiance_cache: Option<Handle<ShaderBuffer>>,
    pub denoise_history: Option<Handle<ShaderBuffer>>,
    pub tsr_history: Option<Handle<ShaderBuffer>>,
    pub box_buf: Option<Handle<ShaderBuffer>>,
    pub bvh_buf: Option<Handle<ShaderBuffer>>,
    pub backend_info: Arc<Mutex<String>>,
}

impl Default for RtStatus {
    fn default() -> Self {
        let (rw, rh) = render_aufloesung(QualitaetsStufe::Quality);
        Self {
            modus: RenderModus::Raster,
            upscaler: UpscalerModus::Fsr316,
            qualitaet: QualitaetsStufe::Quality,
            denoiser_aktiv: true,
            render_w: rw,
            render_h: rh,
            frame_idx: 0,
            reset_history: true,
            delta_ms: 16.6,
            fov_y_rad: std::f32::consts::FRAC_PI_4,
            fotomodus_aktiv: false,
            params: RtParamsGpu::default(),
            upscale_params: UpscaleParamsGpu::default(),
            denoise_params_p1: DenoiseParamsGpu::default(),
            denoise_params_p2: DenoiseParamsGpu::default(),
            denoise_params_p3: DenoiseParamsGpu::default(),
            color_hdr: None,
            normal_tex: None,
            albedo_tex: None,
            denoise_tmp: None,
            denoised_hdr: None,
            depth_tex: None,
            motion_tex: None,
            native_upscaled: None,
            display_ldr: None,
            accum_buf: None,
            radiance_cache: None,
            denoise_history: None,
            tsr_history: None,
            box_buf: None,
            bvh_buf: None,
            backend_info: Arc::new(Mutex::new("Bereit".to_owned())),
        }
    }
}

impl RtStatus {
    pub fn aktiv(&self) -> bool {
        self.modus != RenderModus::Raster && !self.fotomodus_aktiv
    }

    pub fn backend_text(&self) -> String {
        self.backend_info
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| "Unbekannt".to_owned())
    }
}

#[derive(Component)]
struct RtOverlayRoot;

pub struct RtUpscalerPlugin;

impl Plugin for RtUpscalerPlugin {
    fn build(&self, app: &mut App) {
        {
            let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
            let _ = shaders.insert(
                &RT_SHADER_HANDLE,
                Shader::from_wgsl(
                    include_str!("../assets/shader/rt_realtime.wgsl"),
                    "assets/shader/rt_realtime.wgsl",
                ),
            );
            let _ = shaders.insert(
                &UPSCALER_SHADER_HANDLE,
                Shader::from_wgsl(
                    include_str!("../assets/shader/upscaler.wgsl"),
                    "assets/shader/upscaler.wgsl",
                ),
            );
            let _ = shaders.insert(
                &DENOISER_SHADER_HANDLE,
                Shader::from_wgsl(
                    include_str!("../assets/shader/denoiser.wgsl"),
                    "assets/shader/denoiser.wgsl",
                ),
            );
        }

        app.init_resource::<RtStatus>()
            .add_plugins(ExtractResourcePlugin::<RtStatus>::default())
            .add_systems(Startup, rt_aufbauen)
            .add_systems(Update, (rt_steuern, rt_frame_vorbereiten).chain());

        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .init_resource::<RenderUpscaleState>()
                .add_systems(RenderStartup, init_rt_pipelines)
                .add_systems(
                    Render,
                    prepare_rt_bind_groups.in_set(RenderSystems::PrepareBindGroups),
                )
                .add_systems(RenderGraph, rt_und_upscale_ausfuehren.before(camera_driver));
        }
    }
}

fn erstelle_storage_textur(
    images: &mut Assets<Image>,
    w: u32,
    h: u32,
    format: TextureFormat,
) -> Handle<Image> {
    let mut img = Image::new_target_texture(w, h, format, None);
    img.asset_usage = RenderAssetUsages::RENDER_WORLD;
    img.texture_descriptor.usage = TextureUsages::STORAGE_BINDING
        | TextureUsages::TEXTURE_BINDING
        | TextureUsages::COPY_DST
        | TextureUsages::COPY_SRC;
    images.add(img)
}

fn passe_textur_groesse_an(
    images: &mut Assets<Image>,
    handle: &Option<Handle<Image>>,
    w: u32,
    h: u32,
    format: TextureFormat,
) {
    if let Some(h_img) = handle {
        if let Some(mut img) = images.get_mut(h_img) {
            let mut neu = Image::new_target_texture(w, h, format, None);
            neu.asset_usage = RenderAssetUsages::RENDER_WORLD;
            neu.texture_descriptor.usage = TextureUsages::STORAGE_BINDING
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::COPY_SRC;
            *img = neu;
        }
    }
}

fn verpacke_boxen(boxen: &[SzeneBox]) -> Vec<[f32; 4]> {
    let mut out = Vec::with_capacity(boxen.len().max(1) * 3);
    for b in boxen {
        out.push([b.min.x, b.min.y, b.min.z, b.roughness]);
        out.push([b.max.x, b.max.y, b.max.z, b.metallic]);
        out.push([b.farbe.red, b.farbe.green, b.farbe.blue, b.emissive]);
    }
    if out.is_empty() {
        out.extend_from_slice(&[[0.0; 4]; 3]);
    }
    out
}

fn rt_aufbauen(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut status: ResMut<RtStatus>,
) {
    let rw = status.render_w;
    let rh = status.render_h;

    let color_hdr = erstelle_storage_textur(&mut images, rw, rh, TextureFormat::Rgba16Float);
    let normal_tex = erstelle_storage_textur(&mut images, rw, rh, TextureFormat::Rgba16Float);
    let albedo_tex = erstelle_storage_textur(&mut images, rw, rh, TextureFormat::Rgba16Float);
    let denoise_tmp = erstelle_storage_textur(&mut images, rw, rh, TextureFormat::Rgba16Float);
    let denoised_hdr = erstelle_storage_textur(&mut images, rw, rh, TextureFormat::Rgba16Float);
    let depth_tex = erstelle_storage_textur(&mut images, rw, rh, TextureFormat::R32Float);
    let motion_tex = erstelle_storage_textur(&mut images, rw, rh, TextureFormat::Rg16Float);
    let native_upscaled =
        erstelle_storage_textur(&mut images, DISPLAY_W, DISPLAY_H, TextureFormat::Rgba16Float);
    let display_ldr =
        erstelle_storage_textur(&mut images, DISPLAY_W, DISPLAY_H, TextureFormat::Rgba8Unorm);

    let accum_buf = buffers.add(ShaderBuffer::from(vec![
        [0.0_f32; 4];
        (DISPLAY_W * DISPLAY_H) as usize
    ]));
    // 65536 Weltkoordinaten-Zellen fuer Spatial-Hash Radiance Caching (~1 MB VRAM)
    let radiance_cache = buffers.add(ShaderBuffer::from(vec![[0.0_f32; 4]; 65_536]));
    let denoise_history = buffers.add(ShaderBuffer::from(vec![
        [0.0_f32; 4];
        (DISPLAY_W * DISPLAY_H) as usize
    ]));
    let tsr_history = buffers.add(ShaderBuffer::from(vec![
        [0.0_f32; 4];
        (DISPLAY_W * DISPLAY_H) as usize
    ]));
    let box_buf = buffers.add(ShaderBuffer::from(vec![[0.0_f32; 4]; 3]));
    let bvh_buf = buffers.add(ShaderBuffer::from(vec![[0.0_f32; 4]; 2]));

    status.color_hdr = Some(color_hdr);
    status.normal_tex = Some(normal_tex);
    status.albedo_tex = Some(albedo_tex);
    status.denoise_tmp = Some(denoise_tmp);
    status.denoised_hdr = Some(denoised_hdr);
    status.depth_tex = Some(depth_tex);
    status.motion_tex = Some(motion_tex);
    status.native_upscaled = Some(native_upscaled);
    status.display_ldr = Some(display_ldr.clone());
    status.accum_buf = Some(accum_buf);
    status.radiance_cache = Some(radiance_cache);
    status.denoise_history = Some(denoise_history);
    status.tsr_history = Some(tsr_history);
    status.box_buf = Some(box_buf);
    status.bvh_buf = Some(bvh_buf);

    commands
        .spawn((
            RtOverlayRoot,
            GlobalZIndex(-5),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(display_ldr),
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
            ));
        });
}

fn rt_steuern(
    tasten: Res<ButtonInput<KeyCode>>,
    fotomodus: Res<FotomodusStatus>,
    mut images: ResMut<Assets<Image>>,
    mut status: ResMut<RtStatus>,
    mut overlay_q: Query<&mut Visibility, With<RtOverlayRoot>>,
) {
    status.fotomodus_aktiv = fotomodus.aktiv;

    if !fotomodus.aktiv {
        if tasten.just_pressed(KeyCode::KeyR) {
            status.modus = status.modus.naechster();
            status.reset_history = true;
        }
        if tasten.just_pressed(KeyCode::KeyG) {
            status.upscaler = status.upscaler.naechster();
            status.reset_history = true;
        }
        if tasten.just_pressed(KeyCode::KeyH) {
            status.qualitaet = status.qualitaet.naechste();
            status.reset_history = true;
        }
        if tasten.just_pressed(KeyCode::F3) {
            status.denoiser_aktiv = !status.denoiser_aktiv;
            status.reset_history = true;
        }

        let (ziel_w, ziel_h) = if status.upscaler == UpscalerModus::Native {
            (DISPLAY_W, DISPLAY_H)
        } else {
            render_aufloesung(status.qualitaet)
        };
        if status.render_w != ziel_w || status.render_h != ziel_h {
            status.render_w = ziel_w;
            status.render_h = ziel_h;
            passe_textur_groesse_an(&mut images, &status.color_hdr, ziel_w, ziel_h, TextureFormat::Rgba16Float);
            passe_textur_groesse_an(&mut images, &status.normal_tex, ziel_w, ziel_h, TextureFormat::Rgba16Float);
            passe_textur_groesse_an(&mut images, &status.albedo_tex, ziel_w, ziel_h, TextureFormat::Rgba16Float);
            passe_textur_groesse_an(&mut images, &status.denoise_tmp, ziel_w, ziel_h, TextureFormat::Rgba16Float);
            passe_textur_groesse_an(&mut images, &status.denoised_hdr, ziel_w, ziel_h, TextureFormat::Rgba16Float);
            passe_textur_groesse_an(&mut images, &status.depth_tex, ziel_w, ziel_h, TextureFormat::R32Float);
            passe_textur_groesse_an(&mut images, &status.motion_tex, ziel_w, ziel_h, TextureFormat::Rg16Float);
            status.reset_history = true;
        }
    }

    let sichtbar = status.aktiv();
    for mut vis in &mut overlay_q {
        *vis = if sichtbar {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn rt_frame_vorbereiten(
    zeit: Res<Time>,
    netz: Res<NetzClient>,
    tag_nacht: Res<TagNachtZustand>,
    kamera: Query<(&Transform, &Projection), With<SpielKamera>>,
    proxies: Query<(&GlobalTransform, &RtFigurProxy)>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut status: ResMut<RtStatus>,
    mut prev_view_proj: Local<Option<Mat4>>,
    mut letzter_zustand_ver: Local<u64>,
    mut geaendert: Local<bool>,
    mut static_cache: Local<Vec<SzeneBox>>,
    mut static_count_cache: Local<u32>,
    mut bvh_node_count_cache: Local<u32>,
) {
    if !status.aktiv() {
        *prev_view_proj = None;
        return;
    }

    let Ok((cam_tf, proj)) = kamera.single() else {
        return;
    };

    let (fov_y, near_z, far_z) = match proj {
        Projection::Perspective(p) => (p.fov, p.near.max(0.05), p.far.min(360.0)),
        _ => (std::f32::consts::FRAC_PI_4, 0.1, 360.0),
    };

    // Statische Szene + BVH einmalig (bzw. bei Stationsaenderung) bauen, dynamische Proxies anhaengen!
    if !*geaendert || *letzter_zustand_ver != netz.zustand_version {
        let mut stat = sammel_szene_boxen(netz.letzter_zustand.as_ref());
        let bvh = baue_bvh(&mut stat);
        *static_count_cache = stat.len() as u32;
        *bvh_node_count_cache = bvh.node_count;
        *static_cache = stat;
        *letzter_zustand_ver = netz.zustand_version;
        *geaendert = true;

        if let Some(h_bvh) = &status.bvh_buf {
            if let Some(mut buf) = buffers.get_mut(h_bvh) {
                *buf = ShaderBuffer::from(bvh.nodes);
            }
        }
    }
    let mut boxen = static_cache.clone();
    boxen.reserve(96);
    for (gtf, proxy) in &proxies {
        rt_proxy_zu_szene_boxen(gtf, proxy, &mut boxen);
    }
    let packed = verpacke_boxen(&boxen);
    let total_boxes = boxen.len() as u32;
    if let Some(h_box) = &status.box_buf {
        if let Some(mut buf) = buffers.get_mut(h_box) {
            *buf = ShaderBuffer::from(packed);
        }
    }

    let (rw, rh) = if status.upscaler == UpscalerModus::Native {
        (DISPLAY_W, DISPLAY_H)
    } else {
        (status.render_w, status.render_h)
    };
    if status.render_w != rw || status.render_h != rh {
        status.render_w = rw;
        status.render_h = rh;
    }

    let aspect = rw as f32 / rh as f32;
    let proj_mat = PerspectiveProjection {
        fov: fov_y,
        aspect_ratio: aspect,
        near: near_z,
        far: far_z,
        ..default()
    }
    .get_clip_from_view();
    let view_mat = cam_tf.to_matrix().inverse();
    let cur_vp = proj_mat * view_mat;
    let prev_vp = prev_view_proj.unwrap_or(cur_vp);
    *prev_view_proj = Some(cur_vp);

    status.frame_idx = status.frame_idx.wrapping_add(1);
    let (jx, jy) = if status.upscaler == UpscalerModus::Native && status.modus == RenderModus::Raytracing
    {
        (0.0, 0.0)
    } else {
        let idx = (status.frame_idx % 16) + 1;
        (halton(idx, 2) - 0.5, halton(idx, 3) - 0.5)
    };

    let forward = (cam_tf.rotation * Vec3::NEG_Z).normalize();
    let right = (cam_tf.rotation * Vec3::X).normalize();
    let up = (cam_tf.rotation * Vec3::Y).normalize();
    let sun_dir = tag_nacht.sonnen_richtung();
    let tag = tag_nacht.tag_faktor();
    let (sky_top, sky_horizon, _) = tag_nacht.himmel_farben();

    status.delta_ms = (zeit.delta_secs() * 1000.0).clamp(1.0, 100.0);
    status.fov_y_rad = fov_y;

    let mode_u32 = match status.modus {
        RenderModus::Raster => 0,
        RenderModus::Raytracing => 1,
        RenderModus::Pathtracing => 2,
    };
    let reset_u32 = u32::from(status.reset_history);

    status.params = RtParamsGpu {
        cam_pos: cam_tf.translation.extend(1.0),
        cam_forward: forward.extend(0.0),
        cam_right: right.extend(0.0),
        cam_up: up.extend((fov_y * 0.5).tan()),
        sun_dir: sun_dir.extend(tag),
        sky_top: Vec4::new(sky_top.red, sky_top.green, sky_top.blue, 1.0),
        sky_horizon: Vec4::new(sky_horizon.red, sky_horizon.green, sky_horizon.blue, 1.0),
        prev_view_proj: prev_vp,
        jitter_and_planes: Vec4::new(jx, jy, near_z, far_z),
        dims: UVec4::new(rw, rh, status.frame_idx, mode_u32),
        counts: UVec4::new(total_boxes, reset_u32, *static_count_cache, *bvh_node_count_cache),
    };

    status.upscale_params = UpscaleParamsGpu {
        dims: UVec4::new(rw, rh, DISPLAY_W, DISPLAY_H),
        flags: Vec4::new(0.65, reset_u32 as f32, jx, jy),
    };
    let dn_en = if status.denoiser_aktiv { 1.0 } else { 0.0 };
    status.denoise_params_p1 = DenoiseParamsGpu {
        dims: UVec4::new(rw, rh, 1, mode_u32),
        flags: Vec4::new(dn_en, reset_u32 as f32, 0.0, 0.0),
    };
    status.denoise_params_p2 = DenoiseParamsGpu {
        dims: UVec4::new(rw, rh, 2, mode_u32),
        flags: Vec4::new(dn_en, reset_u32 as f32, 1.0, 0.0),
    };
    status.denoise_params_p3 = DenoiseParamsGpu {
        dims: UVec4::new(rw, rh, 4, mode_u32),
        flags: Vec4::new(dn_en, reset_u32 as f32, 2.0, 0.0),
    };
    status.reset_history = false;
}

// ============================================================================
// RenderApp: RT/PT + Radiance Cache + 3-Pass Neural KPCN Denoiser + FSR/XeSS
// ============================================================================

#[derive(Resource)]
struct RtPipelines {
    rt_layout: BindGroupLayoutDescriptor,
    rt_pipeline: CachedComputePipelineId,
    dn_layout: BindGroupLayoutDescriptor,
    dn_pass1_pipeline: CachedComputePipelineId,
    dn_pass2_pipeline: CachedComputePipelineId,
    dn_pass3_pipeline: CachedComputePipelineId,
    up_layout: BindGroupLayoutDescriptor,
    tsr_pipeline: CachedComputePipelineId,
    tonemap_pipeline: CachedComputePipelineId,
}

#[derive(Resource, Default)]
struct RenderUpscaleState {
    native_bridge: Option<NativeUpscalerBridge>,
    native_out_initialized: bool,
}

#[derive(Resource)]
struct RtBindGroups {
    rt_bg: BindGroup,
    dn_bg1: BindGroup,
    dn_bg2: BindGroup,
    dn_bg3: BindGroup,
    up_bg: BindGroup,
}

fn init_rt_pipelines(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    pipeline_cache: Res<PipelineCache>,
) {
    let rt_layout = BindGroupLayoutDescriptor::new(
        "RtRealtimeLayout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
                texture_storage_2d(TextureFormat::R32Float, StorageTextureAccess::WriteOnly),
                texture_storage_2d(TextureFormat::Rg16Float, StorageTextureAccess::WriteOnly),
                storage_buffer::<Vec<[f32; 4]>>(false),
                uniform_buffer::<RtParamsGpu>(false),
                storage_buffer_read_only::<Vec<[f32; 4]>>(false),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
                storage_buffer::<Vec<[f32; 4]>>(false),
                storage_buffer_read_only::<Vec<[f32; 4]>>(false),
            ),
        ),
    );
    let rt_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("RealtimeRTCompute".into()),
        layout: vec![rt_layout.clone()],
        shader: RT_SHADER_HANDLE,
        entry_point: Some("trace_realtime".into()),
        ..default()
    });

    let dn_layout = BindGroupLayoutDescriptor::new(
        "DenoiserLayout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                storage_buffer::<Vec<[f32; 4]>>(false),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
                uniform_buffer::<DenoiseParamsGpu>(false),
            ),
        ),
    );
    let dn_pass1_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("RtDenoisePass1".into()),
        layout: vec![dn_layout.clone()],
        shader: DENOISER_SHADER_HANDLE,
        entry_point: Some("denoise_pass1".into()),
        ..default()
    });
    let dn_pass2_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("RtDenoisePass2".into()),
        layout: vec![dn_layout.clone()],
        shader: DENOISER_SHADER_HANDLE,
        entry_point: Some("denoise_pass2".into()),
        ..default()
    });
    let dn_pass3_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("RtDenoisePass3Remod".into()),
        layout: vec![dn_layout.clone()],
        shader: DENOISER_SHADER_HANDLE,
        entry_point: Some("denoise_pass3_remod".into()),
        ..default()
    });

    let up_layout = BindGroupLayoutDescriptor::new(
        "UpscaleLayout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                storage_buffer::<Vec<[f32; 4]>>(false),
                texture_storage_2d(TextureFormat::Rgba8Unorm, StorageTextureAccess::WriteOnly),
                uniform_buffer::<UpscaleParamsGpu>(false),
            ),
        ),
    );
    let tsr_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("UpscaleTSR".into()),
        layout: vec![up_layout.clone()],
        shader: UPSCALER_SHADER_HANDLE,
        entry_point: Some("upscale_tsr".into()),
        ..default()
    });
    let tonemap_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("TonemapHDR".into()),
        layout: vec![up_layout.clone()],
        shader: UPSCALER_SHADER_HANDLE,
        entry_point: Some("tonemap_hdr".into()),
        ..default()
    });

    commands.insert_resource(RtPipelines {
        rt_layout,
        rt_pipeline,
        dn_layout,
        dn_pass1_pipeline,
        dn_pass2_pipeline,
        dn_pass3_pipeline,
        up_layout,
        tsr_pipeline,
        tonemap_pipeline,
    });

    let bridge = NativeUpscalerBridge::new(&render_device);
    commands.insert_resource(RenderUpscaleState {
        native_bridge: Some(bridge),
        native_out_initialized: false,
    });
}

fn prepare_rt_bind_groups(
    mut commands: Commands,
    status: Option<Res<RtStatus>>,
    pipelines: Res<RtPipelines>,
    pipeline_cache: Res<PipelineCache>,
    render_device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    gpu_images: Res<RenderAssets<GpuImage>>,
    gpu_buffers: Res<RenderAssets<GpuShaderBuffer>>,
) {
    let Some(status) = status else {
        return;
    };
    if !status.aktiv() {
        return;
    }

    let (
        Some(c_h),
        Some(norm_h),
        Some(alb_h),
        Some(dt_h),
        Some(dn_h),
        Some(d_h),
        Some(m_h),
        Some(n_h),
        Some(o_h),
        Some(acc_h),
        Some(rc_h),
        Some(dhist_h),
        Some(tsr_h),
        Some(box_h),
        Some(bvh_h),
    ) = (
        &status.color_hdr,
        &status.normal_tex,
        &status.albedo_tex,
        &status.denoise_tmp,
        &status.denoised_hdr,
        &status.depth_tex,
        &status.motion_tex,
        &status.native_upscaled,
        &status.display_ldr,
        &status.accum_buf,
        &status.radiance_cache,
        &status.denoise_history,
        &status.tsr_history,
        &status.box_buf,
        &status.bvh_buf,
    )
    else {
        return;
    };

    let (
        Some(c_img),
        Some(norm_img),
        Some(alb_img),
        Some(dt_img),
        Some(dn_img),
        Some(d_img),
        Some(m_img),
        Some(n_img),
        Some(o_img),
        Some(acc_buf),
        Some(rc_buf),
        Some(dhist_buf),
        Some(tsr_buf),
        Some(box_buf),
        Some(bvh_buf),
    ) = (
        gpu_images.get(c_h),
        gpu_images.get(norm_h),
        gpu_images.get(alb_h),
        gpu_images.get(dt_h),
        gpu_images.get(dn_h),
        gpu_images.get(d_h),
        gpu_images.get(m_h),
        gpu_images.get(n_h),
        gpu_images.get(o_h),
        gpu_buffers.get(acc_h),
        gpu_buffers.get(rc_h),
        gpu_buffers.get(dhist_h),
        gpu_buffers.get(tsr_h),
        gpu_buffers.get(box_h),
        gpu_buffers.get(bvh_h),
    )
    else {
        return;
    };

    let mut rt_ub = UniformBuffer::from(status.params);
    rt_ub.write_buffer(&render_device, &queue);

    let mut dn_ub1 = UniformBuffer::from(status.denoise_params_p1);
    dn_ub1.write_buffer(&render_device, &queue);

    let mut dn_ub2 = UniformBuffer::from(status.denoise_params_p2);
    dn_ub2.write_buffer(&render_device, &queue);

    let mut dn_ub3 = UniformBuffer::from(status.denoise_params_p3);
    dn_ub3.write_buffer(&render_device, &queue);

    let mut up_ub = UniformBuffer::from(status.upscale_params);
    up_ub.write_buffer(&render_device, &queue);

    let rt_bg = render_device.create_bind_group(
        Some("RtRealtimeBindGroup"),
        &pipeline_cache.get_bind_group_layout(&pipelines.rt_layout),
        &BindGroupEntries::sequential((
            &c_img.texture_view,
            &d_img.texture_view,
            &m_img.texture_view,
            acc_buf.buffer.as_entire_buffer_binding(),
            &rt_ub,
            box_buf.buffer.as_entire_buffer_binding(),
            &norm_img.texture_view,
            &alb_img.texture_view,
            rc_buf.buffer.as_entire_buffer_binding(),
            bvh_buf.buffer.as_entire_buffer_binding(),
        )),
    );

    let dn_layout = pipeline_cache.get_bind_group_layout(&pipelines.dn_layout);
    let dn_bg1 = render_device.create_bind_group(
        Some("DenoisePass1BG"),
        &dn_layout,
        &BindGroupEntries::sequential((
            &c_img.texture_view,
            &d_img.texture_view,
            &m_img.texture_view,
            &norm_img.texture_view,
            &alb_img.texture_view,
            dhist_buf.buffer.as_entire_buffer_binding(),
            &dn_img.texture_view,
            &dn_ub1,
        )),
    );
    let dn_bg2 = render_device.create_bind_group(
        Some("DenoisePass2BG"),
        &dn_layout,
        &BindGroupEntries::sequential((
            &dn_img.texture_view,
            &d_img.texture_view,
            &m_img.texture_view,
            &norm_img.texture_view,
            &alb_img.texture_view,
            dhist_buf.buffer.as_entire_buffer_binding(),
            &dt_img.texture_view,
            &dn_ub2,
        )),
    );
    let dn_bg3 = render_device.create_bind_group(
        Some("DenoisePass3BG"),
        &dn_layout,
        &BindGroupEntries::sequential((
            &dt_img.texture_view,
            &d_img.texture_view,
            &m_img.texture_view,
            &norm_img.texture_view,
            &alb_img.texture_view,
            dhist_buf.buffer.as_entire_buffer_binding(),
            &dn_img.texture_view,
            &dn_ub3,
        )),
    );

    let up_bg = render_device.create_bind_group(
        Some("UpscaleBindGroup"),
        &pipeline_cache.get_bind_group_layout(&pipelines.up_layout),
        &BindGroupEntries::sequential((
            &dn_img.texture_view,
            &d_img.texture_view,
            &m_img.texture_view,
            &n_img.texture_view,
            tsr_buf.buffer.as_entire_buffer_binding(),
            &o_img.texture_view,
            &up_ub,
        )),
    );

    commands.insert_resource(RtBindGroups {
        rt_bg,
        dn_bg1,
        dn_bg2,
        dn_bg3,
        up_bg,
    });
}

fn rt_und_upscale_ausfuehren(
    mut render_context: RenderContext,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    status: Option<Res<RtStatus>>,
    pipelines: Res<RtPipelines>,
    pipeline_cache: Res<PipelineCache>,
    bind_groups: Option<Res<RtBindGroups>>,
    gpu_images: Res<RenderAssets<GpuImage>>,
    mut upscale_state: ResMut<RenderUpscaleState>,
) {
    let Some(status) = status else {
        return;
    };
    if !status.aktiv() {
        return;
    }
    let Some(bgs) = bind_groups else {
        return;
    };
    let (
        Some(rt_pipe),
        Some(dn1_pipe),
        Some(dn2_pipe),
        Some(dn3_pipe),
        Some(tsr_pipe),
        Some(tm_pipe),
    ) = (
        pipeline_cache.get_compute_pipeline(pipelines.rt_pipeline),
        pipeline_cache.get_compute_pipeline(pipelines.dn_pass1_pipeline),
        pipeline_cache.get_compute_pipeline(pipelines.dn_pass2_pipeline),
        pipeline_cache.get_compute_pipeline(pipelines.dn_pass3_pipeline),
        pipeline_cache.get_compute_pipeline(pipelines.tsr_pipeline),
        pipeline_cache.get_compute_pipeline(pipelines.tonemap_pipeline),
    )
    else {
        return;
    };

    // 1. Echtzeit-RT/PT (Radiance Cache + Demodulation) + 3-Pass Neural KPCN Denoiser
    //    direkt auf der Queue, damit FSR/XeSS gestochen scharfe, noise-freie HDR-Frames sehen.
    {
        let mut rt_enc = render_device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("RealtimeRTAndNeuralDenoiseEncoder"),
        });
        let wg_x = status.render_w.div_ceil(WORKGROUP);
        let wg_y = status.render_h.div_ceil(WORKGROUP);
        {
            let mut pass = rt_enc.begin_compute_pass(&ComputePassDescriptor {
                label: Some("RealtimeRTPass"),
                ..default()
            });
            pass.set_bind_group(0, &bgs.rt_bg, &[]);
            pass.set_pipeline(rt_pipe);
            pass.dispatch_workgroups(wg_x, wg_y, 1);
        }
        {
            let mut pass = rt_enc.begin_compute_pass(&ComputePassDescriptor {
                label: Some("DenoisePass1"),
                ..default()
            });
            pass.set_bind_group(0, &bgs.dn_bg1, &[]);
            pass.set_pipeline(dn1_pipe);
            pass.dispatch_workgroups(wg_x, wg_y, 1);
        }
        {
            let mut pass = rt_enc.begin_compute_pass(&ComputePassDescriptor {
                label: Some("DenoisePass2"),
                ..default()
            });
            pass.set_bind_group(0, &bgs.dn_bg2, &[]);
            pass.set_pipeline(dn2_pipe);
            pass.dispatch_workgroups(wg_x, wg_y, 1);
        }
        {
            let mut pass = rt_enc.begin_compute_pass(&ComputePassDescriptor {
                label: Some("DenoisePass3RemodCAS"),
                ..default()
            });
            pass.set_bind_group(0, &bgs.dn_bg3, &[]);
            pass.set_pipeline(dn3_pipe);
            pass.dispatch_workgroups(wg_x, wg_y, 1);
        }
        render_queue.submit([rt_enc.finish()]);
    }

    // 2. Versuche natives DX12 FSR 3.1.6 / FSR 4.1.1 / XeSS 2.0 Upscaling (mit entrauschter HDR)
    let mut native_ok = false;
    if status.upscaler != UpscalerModus::Native {
        if let (Some(dn_h), Some(d_h), Some(m_h), Some(n_h)) = (
            &status.denoised_hdr,
            &status.depth_tex,
            &status.motion_tex,
            &status.native_upscaled,
        ) {
            if let (Some(dn_img), Some(d_img), Some(m_img), Some(n_img)) = (
                gpu_images.get(dn_h),
                gpu_images.get(d_h),
                gpu_images.get(m_h),
                gpu_images.get(n_h),
            ) {
                let dispatch_info = NativeDispatchInfo {
                    render_w: status.render_w,
                    render_h: status.render_h,
                    display_w: DISPLAY_W,
                    display_h: DISPLAY_H,
                    jitter_x: status.params.jitter_and_planes.x,
                    jitter_y: status.params.jitter_and_planes.y,
                    delta_ms: status.delta_ms,
                    fov_y_rad: status.fov_y_rad,
                    near_z: status.params.jitter_and_planes.z,
                    far_z: status.params.jitter_and_planes.w,
                    reset: status.params.counts.y != 0,
                    native_out_is_common: !upscale_state.native_out_initialized,
                    sharpness: status.upscale_params.flags.x,
                };

                let native_out_init = upscale_state.native_out_initialized;
                if let Some(bridge) = upscale_state.native_bridge.as_mut() {
                    let ok = bridge.try_dispatch(
                        status.upscaler,
                        status.qualitaet,
                        &dispatch_info,
                        &dn_img.texture,
                        &d_img.texture,
                        &m_img.texture,
                        &n_img.texture,
                    );
                    if let Ok(mut info) = status.backend_info.lock() {
                        *info = bridge.letzter_status.clone();
                    }
                    if ok {
                        native_ok = true;
                        if !native_out_init {
                            upscale_state.native_out_initialized = true;
                        }
                    }
                }
            }
        }
    } else if let Ok(mut info) = status.backend_info.lock() {
        *info = "Nativ (WGSL)".to_owned();
    }

    // 3. Tonemap (nach Native DX12 Upscaling) oder WGSL-TSR-Upscale + Tonemap (Fallback)
    {
        let mut pass = render_context
            .command_encoder()
            .begin_compute_pass(&ComputePassDescriptor {
                label: Some("UpscaleTonemapPass"),
                ..default()
            });
        pass.set_bind_group(0, &bgs.up_bg, &[]);
        pass.set_pipeline(if native_ok { tm_pipe } else { tsr_pipe });
        pass.dispatch_workgroups(
            DISPLAY_W.div_ceil(WORKGROUP),
            DISPLAY_H.div_ceil(WORKGROUP),
            1,
        );
    }
    upscale_state.native_out_initialized = true;
}
