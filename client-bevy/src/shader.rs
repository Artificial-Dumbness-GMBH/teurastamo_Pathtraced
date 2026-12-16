use bevy::{
    asset::uuid_handle,
    light::NotShadowCaster,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    reflect::TypePath,
    render::{
        mesh::MeshVertexBufferLayoutRef,
        render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    },
    shader::ShaderRef,
};

const HIMMEL_SHADER_HANDLE: Handle<Shader> = uuid_handle!("4f3c8e2a-91d4-4c68-8a1e-3f02b9c71d11");

use crate::{
    fotomodus::FotomodusStatus,
    steuerung::SpielKamera,
    szene::SonneLicht,
};

#[derive(ShaderType, Debug, Clone, Copy)]
pub struct HimmelUniforms {
    pub sonnen_richtung: Vec4,
    pub himmel_oben: Vec4,
    pub himmel_horizont: Vec4,
    pub nebel_farbe: Vec4,
    pub zeit_und_nebel: Vec4,
    pub kamera_pos: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HimmelMaterial {
    #[uniform(0)]
    pub uniforms: HimmelUniforms,
}

impl Material for HimmelMaterial {
    fn fragment_shader() -> ShaderRef {
        HIMMEL_SHADER_HANDLE.into()
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Innenseite der Himmels-Sphaere rendern
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Component)]
struct HimmelKuppel;

#[derive(Resource)]
pub struct TagNachtZustand {
    /// Tageszeit in Stunden (0.0 .. 24.0), Standard 13.5 Uhr (Mittagssonne)
    pub stunde: f32,
    pub automatik: bool,
}

impl Default for TagNachtZustand {
    fn default() -> Self {
        Self {
            stunde: 13.5,
            automatik: false,
        }
    }
}

impl TagNachtZustand {
    pub fn sonnen_richtung(&self) -> Vec3 {
        // 6 Uhr Aufgang (+X), 12 Uhr Zenit (+Y/+Z), 18 Uhr Untergang (-X)
        let winkel = ((self.stunde - 6.0) / 24.0) * std::f32::consts::TAU;
        Vec3::new(winkel.cos() * 0.65, winkel.sin(), 0.42).normalize()
    }

    pub fn tag_faktor(&self) -> f32 {
        let y = self.sonnen_richtung().y;
        ((y + 0.12) / 0.45).clamp(0.0, 1.0)
    }

    pub fn himmel_farben(&self) -> (LinearRgba, LinearRgba, LinearRgba) {
        let tag = self.tag_faktor();
        let daemmerung = (1.0 - (self.sonnen_richtung().y.abs() * 4.5).clamp(0.0, 1.0)) * 0.65;

        let tag_oben = LinearRgba::rgb(0.11, 0.35, 0.78);
        let tag_horizont = LinearRgba::rgb(0.60, 0.78, 0.94);
        let nacht_oben = LinearRgba::rgb(0.015, 0.025, 0.07);
        let nacht_horizont = LinearRgba::rgb(0.05, 0.08, 0.16);
        let abend_rot = LinearRgba::rgb(0.88, 0.36, 0.18);

        let oben = mix_lin(nacht_oben, tag_oben, tag);
        let mut horizont = mix_lin(nacht_horizont, tag_horizont, tag);
        horizont = mix_lin(horizont, abend_rot, daemmerung);
        let nebel = mix_lin(horizont, LinearRgba::rgb(0.75, 0.85, 0.92), 0.25 * tag);
        (oben, horizont, nebel)
    }

    pub fn label(&self) -> String {
        let h = self.stunde.floor() as u32 % 24;
        let m = ((self.stunde.fract()) * 60.0) as u32 % 60;
        let modus = if self.automatik { "Auto" } else { "Fest" };
        format!("{h:02}:{m:02} ({modus})")
    }
}

fn mix_lin(a: LinearRgba, b: LinearRgba, t: f32) -> LinearRgba {
    LinearRgba::rgb(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
    )
}

fn lin_zu_vec4(c: LinearRgba) -> Vec4 {
    Vec4::new(c.red, c.green, c.blue, 1.0)
}

pub struct ShaderPlugin;

impl Plugin for ShaderPlugin {
    fn build(&self, app: &mut App) {
        let _ = app.world_mut().resource_mut::<Assets<Shader>>().insert(
            &HIMMEL_SHADER_HANDLE,
            Shader::from_wgsl(
                include_str!("../assets/shader/himmel.wgsl"),
                "assets/shader/himmel.wgsl",
            ),
        );
        app.add_plugins(MaterialPlugin::<HimmelMaterial>::default())
            .init_resource::<TagNachtZustand>()
            .insert_resource(GlobalAmbientLight {
                color: Color::srgb_u8(215, 228, 250),
                brightness: 320.0,
                ..default()
            })
            .add_systems(Startup, himmel_kuppel_erzeugen)
            .add_systems(
                Update,
                (
                    tag_nacht_steuern,
                    himmel_und_licht_aktualisieren,
                    himmel_kuppel_folgt_kamera,
                )
                    .chain(),
            );
    }
}

fn himmel_kuppel_erzeugen(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut himmel_materialien: ResMut<Assets<HimmelMaterial>>,
    tag_nacht: Res<TagNachtZustand>,
) {
    let dir = tag_nacht.sonnen_richtung();
    let tag = tag_nacht.tag_faktor();
    let (oben, horizont, nebel) = tag_nacht.himmel_farben();

    let mat = himmel_materialien.add(HimmelMaterial {
        uniforms: HimmelUniforms {
            sonnen_richtung: Vec4::new(dir.x, dir.y, dir.z, tag),
            himmel_oben: lin_zu_vec4(oben),
            himmel_horizont: lin_zu_vec4(horizont),
            nebel_farbe: lin_zu_vec4(nebel),
            zeit_und_nebel: Vec4::new(0.0, 0.0042, 0.65, 0.0),
            kamera_pos: Vec4::new(0.0, 1.75, 14.0, 1.0),
        },
    });

    commands.spawn((
        Name::new("HimmelKuppel"),
        HimmelKuppel,
        NotShadowCaster,
        Mesh3d(meshes.add(Sphere::new(190.0))),
        MeshMaterial3d(mat),
        Transform::default(),
    ));
}

fn tag_nacht_steuern(
    zeit: Res<Time>,
    tasten: Res<ButtonInput<KeyCode>>,
    fotomodus: Res<FotomodusStatus>,
    mut tag_nacht: ResMut<TagNachtZustand>,
) {
    if fotomodus.aktiv {
        return;
    }

    if tasten.just_pressed(KeyCode::KeyL) {
        if !tag_nacht.automatik && (tag_nacht.stunde - 13.5).abs() < 0.5 {
            // Wechsel Mittag -> Daemmerung/Nacht -> Auto-Zyklus
            tag_nacht.stunde = 21.8;
        } else if !tag_nacht.automatik {
            tag_nacht.automatik = true;
        } else {
            tag_nacht.automatik = false;
            tag_nacht.stunde = 13.5;
        }
    }

    if tag_nacht.automatik {
        tag_nacht.stunde = (tag_nacht.stunde + zeit.delta_secs() * 0.7) % 24.0;
    }
}

fn himmel_und_licht_aktualisieren(
    zeit: Res<Time>,
    tag_nacht: Res<TagNachtZustand>,
    kamera: Query<&Transform, With<SpielKamera>>,
    mut himmel_materialien: ResMut<Assets<HimmelMaterial>>,
    mut sonne_q: Query<(&mut DirectionalLight, &mut Transform), (With<SonneLicht>, Without<SpielKamera>)>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut clear_color: ResMut<ClearColor>,
) {
    let dir = tag_nacht.sonnen_richtung();
    let tag = tag_nacht.tag_faktor();
    let (oben, horizont, nebel) = tag_nacht.himmel_farben();
    let cam_pos = kamera
        .single()
        .map(|tf| tf.translation)
        .unwrap_or(Vec3::new(0.0, 1.75, 14.0));

    for (_, mat) in himmel_materialien.iter_mut() {
        mat.uniforms.sonnen_richtung = Vec4::new(dir.x, dir.y, dir.z, tag);
        mat.uniforms.himmel_oben = lin_zu_vec4(oben);
        mat.uniforms.himmel_horizont = lin_zu_vec4(horizont);
        mat.uniforms.nebel_farbe = lin_zu_vec4(nebel);
        mat.uniforms.zeit_und_nebel.x = zeit.elapsed_secs();
        mat.uniforms.kamera_pos = cam_pos.extend(1.0);
    }

    clear_color.0 = Color::LinearRgba(horizont);

    let sonnen_pos = dir * 24.0;
    for (mut light, mut tf) in &mut sonne_q {
        *tf = Transform::from_translation(sonnen_pos).looking_at(Vec3::ZERO, Vec3::Y);
        light.illuminance = 600.0 + 17_500.0 * tag;
        let farbe = mix_lin(
            LinearRgba::rgb(0.45, 0.55, 0.85),
            LinearRgba::rgb(1.0, 0.96, 0.90),
            tag,
        );
        light.color = Color::LinearRgba(farbe);
    }

    ambient.brightness = 95.0 + 280.0 * tag;
    ambient.color = Color::LinearRgba(mix_lin(
        LinearRgba::rgb(0.28, 0.35, 0.58),
        LinearRgba::rgb(0.85, 0.90, 0.98),
        tag,
    ));
}

fn himmel_kuppel_folgt_kamera(
    kamera: Query<&Transform, (With<SpielKamera>, Without<HimmelKuppel>)>,
    mut kuppel: Query<&mut Transform, (With<HimmelKuppel>, Without<SpielKamera>)>,
) {
    let Ok(cam_tf) = kamera.single() else {
        return;
    };
    for mut tf in &mut kuppel {
        tf.translation = cam_tf.translation;
    }
}
