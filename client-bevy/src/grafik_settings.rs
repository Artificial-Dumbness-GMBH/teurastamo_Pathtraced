use bevy::{
    post_process::bloom::Bloom,
    prelude::*,
};

use crate::{
    fotomodus::FotomodusStatus,
    native_upscaler::UpscalerModus,
    rt_renderer::{RtStatus, DISPLAY_H, DISPLAY_W},
    shader::TagNachtZustand,
    steuerung::SpielKamera,
    szene::SonneLicht,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GrafikPreset {
    #[default]
    Ultra,
    Hoch,
    Mittel,
    Performance,
}

impl GrafikPreset {
    pub fn naechstes(self) -> Self {
        match self {
            Self::Ultra => Self::Hoch,
            Self::Hoch => Self::Mittel,
            Self::Mittel => Self::Performance,
            Self::Performance => Self::Ultra,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Ultra => "Ultra",
            Self::Hoch => "Hoch",
            Self::Mittel => "Mittel",
            Self::Performance => "Performance",
        }
    }

    pub fn msaa(self) -> Msaa {
        match self {
            Self::Ultra | Self::Hoch => Msaa::Sample4,
            Self::Mittel => Msaa::Sample2,
            Self::Performance => Msaa::Off,
        }
    }

    pub fn schatten(self) -> bool {
        !matches!(self, Self::Performance)
    }
}

#[derive(Resource)]
pub struct GrafikEinstellungen {
    pub menue_offen: bool,
    pub preset: GrafikPreset,
    pub bloom_aktiv: bool,
    pub nebel_aktiv: bool,
}

impl Default for GrafikEinstellungen {
    fn default() -> Self {
        Self {
            menue_offen: false,
            preset: GrafikPreset::Ultra,
            bloom_aktiv: true,
            nebel_aktiv: true,
        }
    }
}

#[derive(Component)]
struct GrafikMenueRoot;

#[derive(Component)]
struct GrafikMenueInhalt;

pub struct GrafikSettingsPlugin;

impl Plugin for GrafikSettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GrafikEinstellungen>()
            .add_systems(Startup, menue_aufbauen)
            .add_systems(
                Update,
                (settings_tasten, settings_anwenden, menue_aktualisieren).chain(),
            );
    }
}

fn menue_aufbauen(mut commands: Commands) {
    commands
        .spawn((
            GrafikMenueRoot,
            GlobalZIndex(15),
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                width: px(470.0),
                margin: UiRect {
                    left: px(-235.0),
                    top: px(-195.0),
                    ..default()
                },
                padding: UiRect::all(px(20.0)),
                row_gap: px(8.0),
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(px(16.0)),
                ..default()
            },
            BackgroundColor(Color::srgba_u8(46, 32, 22, 238)),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("Grafik- & PBR-Einstellungen"),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
                TextColor(Color::srgb_u8(245, 148, 56)),
            ));
            root.spawn((
                GrafikMenueInhalt,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb_u8(248, 232, 208)),
            ));
        });
}

fn settings_tasten(
    tasten: Res<ButtonInput<KeyCode>>,
    fotomodus: Res<FotomodusStatus>,
    mut settings: ResMut<GrafikEinstellungen>,
) {
    if fotomodus.aktiv {
        settings.menue_offen = false;
        return;
    }

    if tasten.just_pressed(KeyCode::F1) {
        settings.menue_offen = !settings.menue_offen;
    }
    if tasten.just_pressed(KeyCode::F2) {
        settings.preset = settings.preset.naechstes();
        settings.bloom_aktiv = !matches!(settings.preset, GrafikPreset::Performance);
        settings.nebel_aktiv = !matches!(settings.preset, GrafikPreset::Performance);
    }
    if tasten.just_pressed(KeyCode::KeyB) {
        settings.bloom_aktiv = !settings.bloom_aktiv;
    }
    if tasten.just_pressed(KeyCode::KeyO) {
        settings.nebel_aktiv = !settings.nebel_aktiv;
    }
}

fn settings_anwenden(
    mut commands: Commands,
    settings: Res<GrafikEinstellungen>,
    mut cam_q: Query<(Entity, &mut Msaa, Option<&Bloom>), With<SpielKamera>>,
    mut sonne_q: Query<&mut DirectionalLight, With<SonneLicht>>,
) {
    if !settings.is_changed() {
        return;
    }

    for (cam_ent, mut msaa, bloom_opt) in &mut cam_q {
        *msaa = settings.preset.msaa();
        if settings.bloom_aktiv {
            if bloom_opt.is_none() {
                commands.entity(cam_ent).insert(Bloom::NATURAL);
            }
        } else if bloom_opt.is_some() {
            commands.entity(cam_ent).remove::<Bloom>();
        }
    }

    for mut sun in &mut sonne_q {
        sun.shadow_maps_enabled = settings.preset.schatten();
    }
}

fn menue_aktualisieren(
    zeit: Res<Time>,
    settings: Res<GrafikEinstellungen>,
    rt_status: Res<RtStatus>,
    tag_nacht: Res<TagNachtZustand>,
    mut root_q: Query<&mut Visibility, With<GrafikMenueRoot>>,
    mut text_q: Query<&mut Text, With<GrafikMenueInhalt>>,
) {
    for mut vis in &mut root_q {
        *vis = if settings.menue_offen {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if !settings.menue_offen {
        return;
    }

    let dt = zeit.delta_secs().max(0.0001);
    let fps = 1.0 / dt;
    let ms = dt * 1000.0;
    let msaa_str = match settings.preset.msaa() {
        Msaa::Sample4 => "4x MSAA",
        Msaa::Sample2 => "2x MSAA",
        _ => "Aus",
    };
    let bloom_str = if settings.bloom_aktiv { "An (Natural)" } else { "Aus" };
    let nebel_str = if settings.nebel_aktiv { "An (Volumetrisch + Distanz)" } else { "Aus" };
    let schatten_str = if settings.preset.schatten() { "4-Cascade Shadows" } else { "Aus" };
    let up_str = if rt_status.upscaler == UpscalerModus::Native {
        "Aus (Nativ)".to_owned()
    } else {
        format!(
            "{} ({})",
            rt_status.upscaler.name(),
            rt_status.qualitaet.name()
        )
    };

    let inhalt = format!(
        "Leistung:            {fps:.0} FPS ({ms:.1} ms)\n\
         [F2] Grafik-Preset:  {}\n\
         [R]  Rendermodus:    {}\n\
         [G]  Upscaler:       {up_str}\n\
              Backend:        {}\n\
         [H]  Aufloesung:     {}x{} -> {}x{}\n\
              Kantenglaett.:  {msaa_str} + ACES Tonemapping\n\
              Schatten:       {schatten_str}\n\
         [B]  HDR-Bloom:      {bloom_str}\n\
         [O]  Nebel/Atmos.:   {nebel_str}\n\
         [L]  Tageszeit:      {}\n\
         [F]  Fotomodus:      256 Samples Compute-Pathtracing\n\n\
         PBR-Texturen: 256x256 Albedo + Normal + Roughness/Metallic\n\
         [F1] Dieses Menue schliessen",
        settings.preset.name(),
        rt_status.modus.name(),
        rt_status.backend_text(),
        rt_status.render_w,
        rt_status.render_h,
        DISPLAY_W,
        DISPLAY_H,
        tag_nacht.label(),
    );

    for mut text in &mut text_q {
        text.0 = inhalt.clone();
    }
}
