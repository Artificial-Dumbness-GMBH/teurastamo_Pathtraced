mod animationen;
mod audio;
mod bvh;
mod extras;
mod figuren;
mod fotomodus;
mod grafik_settings;
mod hud;
mod interaktion;
mod lokale_station;
mod native_upscaler;
mod net;
mod protokoll;
mod rt_renderer;
mod shader;
mod steuerung;
mod sync;
mod szene;
mod texturen;

use animationen::AnimationenPlugin;
use audio::AudioPlugin;
use bevy::{
    prelude::*,
    render::{
        settings::{Backends, RenderCreation, WgpuSettings},
        RenderPlugin,
    },
};
use extras::ExtrasPlugin;
use figuren::FigurenPlugin;
use fotomodus::FotomodusPlugin;
use grafik_settings::GrafikSettingsPlugin;
use hud::HudPlugin;
use interaktion::InteraktionPlugin;
use net::NetzPlugin;
use rt_renderer::RtUpscalerPlugin;
use shader::ShaderPlugin;
use steuerung::SteuerungPlugin;
use sync::SyncPlugin;
use szene::SzenePlugin;
use texturen::TexturenPlugin;

fn main() {
    #[cfg(target_os = "windows")]
    let render_plugin = RenderPlugin {
        render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
            backends: Some(Backends::DX12),
            ..default()
        })),
        ..default()
    };
    #[cfg(not(target_os = "windows"))]
    let render_plugin = RenderPlugin::default();

    App::new()
        .insert_resource(ClearColor(Color::srgb_u8(232, 184, 138)))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "TierheimPlus – Lokal (List / Queue / Stack)".to_owned(),
                        resolution: (1280, 720).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(render_plugin),
        )
        .add_plugins((
            NetzPlugin,
            TexturenPlugin,
            SzenePlugin,
            FigurenPlugin,
            AnimationenPlugin,
            ExtrasPlugin,
            AudioPlugin,
            SteuerungPlugin,
            InteraktionPlugin,
            SyncPlugin,
            RtUpscalerPlugin,
            GrafikSettingsPlugin,
            HudPlugin,
            ShaderPlugin,
            FotomodusPlugin,
        ))
        .run();
}
