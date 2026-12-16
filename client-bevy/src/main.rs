mod fotomodus;
mod hud;
mod net;
mod protokoll;
mod shader;
mod steuerung;
mod sync;
mod szene;

use bevy::prelude::*;
use fotomodus::FotomodusPlugin;
use hud::HudPlugin;
use net::NetzPlugin;
use shader::ShaderPlugin;
use steuerung::SteuerungPlugin;
use sync::SyncPlugin;
use szene::SzenePlugin;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb_u8(150, 200, 240)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "TierheimPlus – Server wird gesucht …".to_owned(),
                resolution: (1000, 700).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            NetzPlugin,
            SzenePlugin,
            SteuerungPlugin,
            SyncPlugin,
            HudPlugin,
            ShaderPlugin,
            FotomodusPlugin,
        ))
        .run();
}
