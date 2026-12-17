use std::{
    fs,
    io::Write,
    path::PathBuf,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
    time::{SystemTime, UNIX_EPOCH},
};

use bevy::{
    asset::{uuid_handle, RenderAssetUsages},
    core_pipeline::schedule::camera_driver,
    prelude::*,
    render::{
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        gpu_readback::{ReadbackComplete, ReadbackOnce},
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{storage_buffer, storage_buffer_read_only, texture_storage_2d, uniform_buffer},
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
    net::NetzClient,
    shader::TagNachtZustand,
    steuerung::SpielKamera,
    szene::{sammel_szene_boxen, SzeneBox},
};

const PATHTRACER_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("8c12a7e5-4d91-49a0-b5e2-7a913d6c4420");
// 960 * 4 = 3840 (durch 256 teilbar, kein wgpu-Row-Padding bei Readback)
pub const FOTO_BREITE: u32 = 960;
pub const FOTO_HOEHE: u32 = 540;
const WORKGROUP_SIZE: u32 = 8;
pub const ZIEL_SAMPLES: u32 = 256;
const SAMPLES_PRO_FRAME: u32 = 4;

#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct PathTracerParamsGpu {
    pub cam_pos: Vec4,
    pub cam_forward: Vec4,
    pub cam_right: Vec4,
    pub cam_up: Vec4,      // w = tan(fov_y / 2)
    pub sun_dir: Vec4,     // w = tag_faktor
    pub sky_top: Vec4,
    pub sky_horizon: Vec4,
    pub dims: UVec4,       // x = width, y = height, z = sample_start, w = spp
    pub counts: UVec4,     // x = box_count, y = target_samples
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GpuBox {
    pub min_p: [f32; 4],   // xyz = min, w = roughness
    pub max_p: [f32; 4],   // xyz = max, w = metallic
    pub albedo: [f32; 4],  // rgb = linear albedo, w = emissive
}

impl From<&SzeneBox> for GpuBox {
    fn from(b: &SzeneBox) -> Self {
        Self {
            min_p: [b.min.x, b.min.y, b.min.z, b.roughness],
            max_p: [b.max.x, b.max.y, b.max.z, b.metallic],
            albedo: [b.farbe.red, b.farbe.green, b.farbe.blue, b.emissive],
        }
    }
}

fn verpacke_boxen(boxen: &[SzeneBox]) -> Vec<[f32; 4]> {
    let mut daten = Vec::with_capacity(boxen.len().max(1) * 3);
    for b in boxen {
        let g = GpuBox::from(b);
        daten.push(g.min_p);
        daten.push(g.max_p);
        daten.push(g.albedo);
    }
    if daten.is_empty() {
        daten.extend_from_slice(&[[0.0; 4]; 3]);
    }
    daten
}

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct FotomodusStatus {
    pub aktiv: bool,
    pub ziel_samples: u32,
    pub sitzung_id: u64,
    pub gpu_samples: Arc<AtomicU32>,
    pub gespeichert_hinweis: Option<String>,
    pub bild: Option<Handle<Image>>,
    pub accum_buf: Option<Handle<ShaderBuffer>>,
    pub box_buf: Option<Handle<ShaderBuffer>>,
    pub bvh_buf: Option<Handle<ShaderBuffer>>,
    pub params: PathTracerParamsGpu,
}

impl Default for FotomodusStatus {
    fn default() -> Self {
        Self {
            aktiv: false,
            ziel_samples: ZIEL_SAMPLES,
            sitzung_id: 0,
            gpu_samples: Arc::new(AtomicU32::new(0)),
            gespeichert_hinweis: None,
            bild: None,
            accum_buf: None,
            box_buf: None,
            bvh_buf: None,
            params: PathTracerParamsGpu::default(),
        }
    }
}

#[derive(Component)]
struct FotoOverlayRoot;

#[derive(Component)]
struct FotoBannerText;

pub struct FotomodusPlugin;

impl Plugin for FotomodusPlugin {
    fn build(&self, app: &mut App) {
        let _ = app.world_mut().resource_mut::<Assets<Shader>>().insert(
            &PATHTRACER_SHADER_HANDLE,
            Shader::from_wgsl(
                include_str!("../assets/shader/pathtracer.wgsl"),
                "assets/shader/pathtracer.wgsl",
            ),
        );
        app.init_resource::<FotomodusStatus>()
            .add_plugins(ExtractResourcePlugin::<FotomodusStatus>::default())
            .add_systems(Startup, fotomodus_aufbauen)
            .add_systems(Update, (fotomodus_steuern, fotomodus_ui_aktualisieren).chain());

        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .init_resource::<RenderPathtraceFortschritt>()
                .add_systems(RenderStartup, init_pathtracer_pipeline)
                .add_systems(Render, vorbereiten_batch.in_set(RenderSystems::Prepare))
                .add_systems(
                    Render,
                    prepare_pathtracer_bind_group.in_set(RenderSystems::PrepareBindGroups),
                )
                .add_systems(RenderGraph, pathtracer_dispatch.before(camera_driver));
        }
    }
}

fn fotomodus_aufbauen(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut status: ResMut<FotomodusStatus>,
) {
    let mut image = Image::new_target_texture(FOTO_BREITE, FOTO_HOEHE, TextureFormat::Rgba8Unorm, None);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.texture_descriptor.usage =
        TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC;
    let bild_handle = images.add(image);

    let pixel_count = (FOTO_BREITE * FOTO_HOEHE) as usize;
    let accum_buf = buffers.add(ShaderBuffer::from(vec![[0.0_f32; 4]; pixel_count]));
    let box_buf = buffers.add(ShaderBuffer::from(vec![[0.0_f32; 4]; 3]));
    let bvh_buf = buffers.add(ShaderBuffer::from(vec![[0.0_f32; 4]; 2]));

    status.bild = Some(bild_handle.clone());
    status.accum_buf = Some(accum_buf);
    status.box_buf = Some(box_buf);
    status.bvh_buf = Some(bvh_buf);

    commands
        .spawn((
            FotoOverlayRoot,
            GlobalZIndex(20),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(bild_handle),
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(16.0),
                    padding: UiRect::axes(px(18.0), px(10.0)),
                    border_radius: BorderRadius::all(px(12.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba_u8(46, 32, 22, 222)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    FotoBannerText,
                    Text::new("Pathtracing-Fotomodus: 0 / 256 Samples"),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb_u8(248, 232, 208)),
                ));
            });
        });
}

fn fotomodus_steuern(
    mut commands: Commands,
    tasten: Res<ButtonInput<KeyCode>>,
    netz: Res<NetzClient>,
    tag_nacht: Res<TagNachtZustand>,
    kamera: Query<(&Transform, &Projection), With<SpielKamera>>,
    proxies: Query<(&GlobalTransform, &RtFigurProxy)>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut status: ResMut<FotomodusStatus>,
) {
    if tasten.just_pressed(KeyCode::KeyF) {
        if status.aktiv {
            status.aktiv = false;
            status.gespeichert_hinweis = None;
            return;
        }

        let Ok((cam_tf, proj)) = kamera.single() else {
            return;
        };
        let fov_y = match proj {
            Projection::Perspective(p) => p.fov,
            _ => std::f32::consts::FRAC_PI_4,
        };
        let tan_half_fov = (fov_y * 0.5).tan();
        let forward = (cam_tf.rotation * Vec3::NEG_Z).normalize();
        let right = (cam_tf.rotation * Vec3::X).normalize();
        let up = (cam_tf.rotation * Vec3::Y).normalize();

        let mut szene_boxen = sammel_szene_boxen(netz.letzter_zustand.as_ref());
        let bvh = baue_bvh(&mut szene_boxen);
        let static_count = szene_boxen.len() as u32;
        for (gtf, proxy) in &proxies {
            rt_proxy_zu_szene_boxen(gtf, proxy, &mut szene_boxen);
        }
        let box_count = szene_boxen.len() as u32;
        let gpu_boxen = verpacke_boxen(&szene_boxen);

        if let Some(box_handle) = &status.box_buf {
            if let Some(mut buf) = buffers.get_mut(box_handle) {
                *buf = ShaderBuffer::from(gpu_boxen);
            }
        }
        if let Some(bvh_handle) = &status.bvh_buf {
            if let Some(mut buf) = buffers.get_mut(bvh_handle) {
                *buf = ShaderBuffer::from(bvh.nodes);
            }
        }

        let sun_dir = tag_nacht.sonnen_richtung();
        let tag = tag_nacht.tag_faktor();
        let (sky_top, sky_horizon, _) = tag_nacht.himmel_farben();

        status.params = PathTracerParamsGpu {
            cam_pos: cam_tf.translation.extend(1.0),
            cam_forward: forward.extend(0.0),
            cam_right: right.extend(0.0),
            cam_up: up.extend(tan_half_fov),
            sun_dir: sun_dir.extend(tag),
            sky_top: Vec4::new(sky_top.red, sky_top.green, sky_top.blue, 1.0),
            sky_horizon: Vec4::new(sky_horizon.red, sky_horizon.green, sky_horizon.blue, 1.0),
            dims: UVec4::new(FOTO_BREITE, FOTO_HOEHE, 0, SAMPLES_PRO_FRAME),
            counts: UVec4::new(box_count, ZIEL_SAMPLES, static_count, bvh.node_count),
        };
        status.gpu_samples.store(0, Ordering::Relaxed);
        status.sitzung_id = status.sitzung_id.wrapping_add(1);
        status.gespeichert_hinweis = None;
        status.aktiv = true;
    }

    if status.aktiv && tasten.just_pressed(KeyCode::KeyP) {
        if let Some(bild_handle) = status.bild.clone() {
            let gpu_samples = status.gpu_samples.load(Ordering::Relaxed);
            status.gespeichert_hinweis = Some("Speichere Foto …".to_owned());
            commands
                .spawn(ReadbackOnce::texture(bild_handle))
                .observe(move |event: On<ReadbackComplete>, mut st: ResMut<FotomodusStatus>| {
                    match speichere_ppm(&event.data, FOTO_BREITE, FOTO_HOEHE, gpu_samples) {
                        Ok(pfad) => {
                            info!("Pathtracing-Foto gespeichert: {}", pfad.display());
                            st.gespeichert_hinweis =
                                Some(format!("Gespeichert: {}", pfad.display()));
                        }
                        Err(err) => {
                            warn!("Foto konnte nicht gespeichert werden: {}", err);
                            st.gespeichert_hinweis = Some(format!("Fehler: {err}"));
                        }
                    }
                });
        }
    }
}

fn speichere_ppm(
    rgba_bytes: &[u8],
    breite: u32,
    hoehe: u32,
    samples: u32,
) -> std::io::Result<PathBuf> {
    let dir = PathBuf::from("fotos");
    fs::create_dir_all(&dir)?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let pfad = dir.join(format!("foto_{ts}_{samples}spp.ppm"));
    let mut file = fs::File::create(&pfad)?;
    write!(file, "P6\n{breite} {hoehe}\n255\n")?;

    let erwartete_bytes = ((breite as usize) * (hoehe as usize) * 4).min(rgba_bytes.len());
    let mut rgb = Vec::with_capacity((breite as usize) * (hoehe as usize) * 3);
    for px in rgba_bytes[..erwartete_bytes].chunks_exact(4) {
        rgb.push(px[0]);
        rgb.push(px[1]);
        rgb.push(px[2]);
    }
    file.write_all(&rgb)?;
    Ok(pfad)
}

fn fotomodus_ui_aktualisieren(
    status: Res<FotomodusStatus>,
    mut root_q: Query<&mut Visibility, With<FotoOverlayRoot>>,
    mut text_q: Query<&mut Text, With<FotoBannerText>>,
) {
    for mut vis in &mut root_q {
        *vis = if status.aktiv {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if !status.aktiv {
        return;
    }

    let spp = status.gpu_samples.load(Ordering::Relaxed);
    let hinweis = status
        .gespeichert_hinweis
        .as_deref()
        .map(|h| format!(" | {h}"))
        .unwrap_or_default();

    for mut text in &mut text_q {
        text.0 = format!(
            "Pathtracing-Fotomodus: {spp} / {} Samples | [P] Foto speichern | [F] Beenden{hinweis}",
            status.ziel_samples
        );
    }
}

// ============================================================================
// RenderApp Compute-Pipeline (wgpu / DX12)
// ============================================================================

#[derive(Resource)]
struct PathtracerPipeline {
    layout: BindGroupLayoutDescriptor,
    pipeline: CachedComputePipelineId,
}

#[derive(Resource, Default)]
struct RenderPathtraceFortschritt {
    sitzung_id: u64,
    dispatched_samples: u32,
    aktiver_batch_start: Option<u32>,
}

#[derive(Resource)]
struct PathtracerBindGroup(BindGroup);

fn init_pathtracer_pipeline(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "PathtracerLayout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                texture_storage_2d(TextureFormat::Rgba8Unorm, StorageTextureAccess::WriteOnly),
                storage_buffer::<Vec<[f32; 4]>>(false),
                uniform_buffer::<PathTracerParamsGpu>(false),
                storage_buffer_read_only::<Vec<[f32; 4]>>(false),
                storage_buffer_read_only::<Vec<[f32; 4]>>(false),
            ),
        ),
    );
    let pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("Pathtracer Compute Shader".into()),
        layout: vec![layout.clone()],
        shader: PATHTRACER_SHADER_HANDLE,
        entry_point: Some("pathtrace".into()),
        ..default()
    });
    commands.insert_resource(PathtracerPipeline { layout, pipeline });
}

fn vorbereiten_batch(
    status: Option<Res<FotomodusStatus>>,
    pipeline: Res<PathtracerPipeline>,
    pipeline_cache: Res<PipelineCache>,
    mut fortschritt: ResMut<RenderPathtraceFortschritt>,
) {
    fortschritt.aktiver_batch_start = None;

    let Some(status) = status else {
        return;
    };
    if fortschritt.sitzung_id != status.sitzung_id {
        fortschritt.sitzung_id = status.sitzung_id;
        fortschritt.dispatched_samples = 0;
    }

    if !status.aktiv || fortschritt.dispatched_samples >= status.ziel_samples {
        return;
    }

    if pipeline_cache.get_compute_pipeline(pipeline.pipeline).is_none() {
        return;
    }

    let start = fortschritt.dispatched_samples;
    let next = (start + SAMPLES_PRO_FRAME).min(status.ziel_samples);
    fortschritt.aktiver_batch_start = Some(start);
    fortschritt.dispatched_samples = next;
    status.gpu_samples.store(next, Ordering::Relaxed);
}

fn prepare_pathtracer_bind_group(
    mut commands: Commands,
    status: Option<Res<FotomodusStatus>>,
    fortschritt: Res<RenderPathtraceFortschritt>,
    pipeline: Res<PathtracerPipeline>,
    pipeline_cache: Res<PipelineCache>,
    render_device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    gpu_images: Res<RenderAssets<GpuImage>>,
    gpu_buffers: Res<RenderAssets<GpuShaderBuffer>>,
) {
    let Some(batch_start) = fortschritt.aktiver_batch_start else {
        return;
    };
    let Some(status) = status else {
        return;
    };
    let (Some(bild_h), Some(accum_h), Some(box_h), Some(bvh_h)) =
        (&status.bild, &status.accum_buf, &status.box_buf, &status.bvh_buf)
    else {
        return;
    };

    let (Some(gpu_img), Some(gpu_accum), Some(gpu_boxes), Some(gpu_bvh)) = (
        gpu_images.get(bild_h),
        gpu_buffers.get(accum_h),
        gpu_buffers.get(box_h),
        gpu_buffers.get(bvh_h),
    ) else {
        return;
    };

    let mut params = status.params;
    params.dims.z = batch_start;
    params.dims.w = (status.ziel_samples - batch_start).min(SAMPLES_PRO_FRAME);

    let mut uniform_buf = UniformBuffer::from(params);
    uniform_buf.write_buffer(&render_device, &queue);

    let bind_group = render_device.create_bind_group(
        Some("PathtracerBindGroup"),
        &pipeline_cache.get_bind_group_layout(&pipeline.layout),
        &BindGroupEntries::sequential((
            &gpu_img.texture_view,
            gpu_accum.buffer.as_entire_buffer_binding(),
            &uniform_buf,
            gpu_boxes.buffer.as_entire_buffer_binding(),
            gpu_bvh.buffer.as_entire_buffer_binding(),
        )),
    );
    commands.insert_resource(PathtracerBindGroup(bind_group));
}

fn pathtracer_dispatch(
    mut render_context: RenderContext,
    fortschritt: Res<RenderPathtraceFortschritt>,
    pipeline: Res<PathtracerPipeline>,
    pipeline_cache: Res<PipelineCache>,
    bind_group: Option<Res<PathtracerBindGroup>>,
) {
    if fortschritt.aktiver_batch_start.is_none() {
        return;
    }
    let (Some(compute_pipeline), Some(bind_group)) = (
        pipeline_cache.get_compute_pipeline(pipeline.pipeline),
        bind_group,
    ) else {
        return;
    };

    let mut pass = render_context
        .command_encoder()
        .begin_compute_pass(&ComputePassDescriptor {
            label: Some("PathtracerComputePass"),
            ..default()
        });
    pass.set_bind_group(0, &bind_group.0, &[]);
    pass.set_pipeline(compute_pipeline);
    pass.dispatch_workgroups(
        FOTO_BREITE.div_ceil(WORKGROUP_SIZE),
        FOTO_HOEHE.div_ceil(WORKGROUP_SIZE),
        1,
    );
}
