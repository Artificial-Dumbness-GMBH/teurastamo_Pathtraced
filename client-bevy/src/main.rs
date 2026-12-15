mod net;
mod protokoll;
mod steuerung;
mod szene;

use bevy::prelude::*;
use net::NetzPlugin;
use steuerung::SteuerungPlugin;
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
        .add_plugins((NetzPlugin, SzenePlugin, SteuerungPlugin))
        .run();
}
