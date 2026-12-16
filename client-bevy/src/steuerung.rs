use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    post_process::bloom::Bloom,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    fotomodus::FotomodusStatus,
    sync::zwinger_treffer,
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
        Tonemapping::AcesFitted,
        Bloom::NATURAL,
        Msaa::Sample4,
        DistanceFog {
            color: Color::srgba(0.92, 0.72, 0.50, 1.0),
            directional_light_color: Color::srgba(1.0, 0.84, 0.56, 0.45),
            directional_light_exponent: 24.0,
            falloff: FogFalloff::from_visibility_colors(
                85.0,
                Color::srgb(0.62, 0.48, 0.36),
                Color::srgb(0.94, 0.74, 0.52),
            ),
        },
        // Lebensgrosse Augenhöhe (1.75 m) auf dem Hof vor dem Klinik-Vorplatz
        Transform::from_xyz(0.0, 1.75, 14.5).looking_at(Vec3::new(0.0, 1.5, -2.0), Vec3::Y),
        SpielKamera,
    ));
}

fn zeiger_sperren(
    maus: Res<ButtonInput<MouseButton>>,
    tasten: Res<ButtonInput<KeyCode>>,
    fotomodus: Res<FotomodusStatus>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
    fenster: Query<&Window, With<PrimaryWindow>>,
    kamera: Query<(&Camera, &GlobalTransform), With<SpielKamera>>,
) {
    if fotomodus.aktiv {
        for mut options in &mut cursor {
            options.grab_mode = CursorGrabMode::None;
            options.visible = true;
        }
        return;
    }

    let klick_auf_zwinger = if maus.just_pressed(MouseButton::Left) {
        if let (Ok(window), Ok((cam, cam_tf))) = (fenster.single(), kamera.single()) {
            window
                .cursor_position()
                .and_then(|p| cam.viewport_to_world(cam_tf, p).ok())
                .and_then(|ray| zwinger_treffer(ray.origin, *ray.direction))
                .is_some()
        } else {
            false
        }
    } else {
        false
    };

    for mut options in &mut cursor {
        if maus.just_pressed(MouseButton::Right)
            || (maus.just_pressed(MouseButton::Left)
                && options.grab_mode != CursorGrabMode::Locked
                && !klick_auf_zwinger)
        {
            if options.grab_mode == CursorGrabMode::Locked {
                options.grab_mode = CursorGrabMode::None;
                options.visible = true;
            } else {
                options.grab_mode = CursorGrabMode::Locked;
                options.visible = false;
            }
        }
        if tasten.just_pressed(KeyCode::Escape) {
            options.grab_mode = CursorGrabMode::None;
            options.visible = true;
        }
    }
}

fn kamera_umsehen(
    zeit: Res<Time>,
    tasten: Res<ButtonInput<KeyCode>>,
    maus: Res<AccumulatedMouseMotion>,
    fotomodus: Res<FotomodusStatus>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    mut kamera: Query<&mut Transform, With<SpielKamera>>,
) {
    if fotomodus.aktiv {
        return;
    }

    let gesperrt = cursor
        .iter()
        .any(|options| options.grab_mode == CursorGrabMode::Locked);

    let mut q_e_yaw = 0.0_f32;
    if tasten.pressed(KeyCode::KeyQ) {
        q_e_yaw += 1.6 * zeit.delta_secs();
    }
    if tasten.pressed(KeyCode::KeyE) {
        q_e_yaw -= 1.6 * zeit.delta_secs();
    }

    let mouse_delta = if gesperrt { maus.delta } else { Vec2::ZERO };
    if q_e_yaw == 0.0 && mouse_delta == Vec2::ZERO {
        return;
    }

    for mut transform in &mut kamera {
        let (mut yaw, mut pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);
        yaw += q_e_yaw - mouse_delta.x * 0.002;
        pitch = (pitch - mouse_delta.y * 0.002).clamp(-1.54, 1.54);
        transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
    }
}

fn kamera_bewegen(
    zeit: Res<Time>,
    tasten: Res<ButtonInput<KeyCode>>,
    mausrad: Res<AccumulatedMouseScroll>,
    fotomodus: Res<FotomodusStatus>,
    mut kamera: Query<&mut Transform, With<SpielKamera>>,
) {
    if fotomodus.aktiv {
        return;
    }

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

        // Vertikale Hoehe per PageUp/PageDown, Mausrad oder Taste V (Laufhoehe <-> Uebersicht)
        let mut dy = mausrad.delta.y * 0.45;
        if tasten.pressed(KeyCode::PageUp) {
            dy += 4.0 * zeit.delta_secs();
        }
        if tasten.pressed(KeyCode::PageDown) {
            dy -= 4.0 * zeit.delta_secs();
        }
        if dy != 0.0 {
            transform.translation.y = (transform.translation.y + dy).clamp(0.75, 14.0);
        }
        if tasten.just_pressed(KeyCode::KeyV) {
            transform.translation.y = if transform.translation.y < 2.6 {
                4.5
            } else {
                1.65
            };
        }
    }
}
