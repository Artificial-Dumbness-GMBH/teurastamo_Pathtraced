use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

#[derive(Component)]
pub struct SpielKamera;

pub struct SteuerungPlugin;

impl Plugin for SteuerungPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, kamera_erzeugen).add_systems(
            Update,
            (zeiger_sperren, kamera_umsehen, kamera_bewegen).chain(),
        );
    }
}

fn kamera_erzeugen(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 4.5, 15.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
        SpielKamera,
    ));
}

fn zeiger_sperren(
    maus: Res<ButtonInput<MouseButton>>,
    tasten: Res<ButtonInput<KeyCode>>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    for mut options in &mut cursor {
        if maus.just_pressed(MouseButton::Left) {
            options.grab_mode = CursorGrabMode::Locked;
            options.visible = false;
        }
        if tasten.just_pressed(KeyCode::Escape) {
            options.grab_mode = CursorGrabMode::None;
            options.visible = true;
        }
    }
}

fn kamera_umsehen(
    maus: Res<AccumulatedMouseMotion>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    mut kamera: Query<&mut Transform, With<SpielKamera>>,
) {
    let gesperrt = cursor
        .iter()
        .any(|options| options.grab_mode == CursorGrabMode::Locked);
    if !gesperrt || maus.delta == Vec2::ZERO {
        return;
    }

    for mut transform in &mut kamera {
        let (mut yaw, mut pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);
        yaw -= maus.delta.x * 0.002;
        pitch = (pitch - maus.delta.y * 0.002).clamp(-1.54, 1.54);
        transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
    }
}

fn kamera_bewegen(
    zeit: Res<Time>,
    tasten: Res<ButtonInput<KeyCode>>,
    mut kamera: Query<&mut Transform, With<SpielKamera>>,
) {
    for mut transform in &mut kamera {
        let mut vorwaerts = transform.rotation * Vec3::NEG_Z;
        let mut seitwaerts = transform.rotation * Vec3::X;
        vorwaerts.y = 0.0;
        seitwaerts.y = 0.0;
        vorwaerts = vorwaerts.normalize_or_zero();
        seitwaerts = seitwaerts.normalize_or_zero();

        let mut richtung = Vec3::ZERO;
        if tasten.pressed(KeyCode::KeyW) {
            richtung += vorwaerts;
        }
        if tasten.pressed(KeyCode::KeyS) {
            richtung -= vorwaerts;
        }
        if tasten.pressed(KeyCode::KeyD) {
            richtung += seitwaerts;
        }
        if tasten.pressed(KeyCode::KeyA) {
            richtung -= seitwaerts;
        }

        let geschwindigkeit =
            if tasten.pressed(KeyCode::ShiftLeft) || tasten.pressed(KeyCode::ShiftRight) {
                12.0
            } else {
                6.0
            };
        transform.translation += richtung.normalize_or_zero() * geschwindigkeit * zeit.delta_secs();
    }
}
