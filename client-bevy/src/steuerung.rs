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
    szene::KollisionsWelt,
};

#[derive(Component)]
pub struct SpielKamera;

#[derive(Component)]
pub struct TaschenlampeLicht;

#[derive(Resource)]
pub struct SpielerZustand {
    pub flug_modus: bool,
    pub duckt: bool,
    pub ausdauer: f32,
    pub taschenlampe_an: bool,
    pub geschwindigkeit: Vec3,
    pub vert_vel: f32,
    pub am_boden: bool,
    pub schritt_zaehler: u32,
    pub drinnen: bool,
}

impl Default for SpielerZustand {
    fn default() -> Self {
        Self {
            flug_modus: false,
            duckt: false,
            ausdauer: 100.0,
            taschenlampe_an: false,
            geschwindigkeit: Vec3::ZERO,
            vert_vel: 0.0,
            am_boden: true,
            schritt_zaehler: 0,
            drinnen: false,
        }
    }
}

pub struct SteuerungPlugin;

impl Plugin for SteuerungPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpielerZustand>()
            .add_systems(Startup, kamera_erzeugen)
            .add_systems(
                Update,
                (zeiger_sperren, kamera_umsehen, kamera_bewegen).chain(),
            );
    }
}

fn kamera_erzeugen(mut commands: Commands) {
    commands
        .spawn((
            Camera3d::default(),
            Projection::Perspective(PerspectiveProjection {
                fov: 68.0_f32.to_radians(),
                near: 0.08,
                far: 360.0,
                ..default()
            }),
            Tonemapping::AcesFitted,
            Bloom::NATURAL,
            Msaa::Sample4,
            DistanceFog {
                color: Color::srgba(0.92, 0.72, 0.50, 1.0),
                directional_light_color: Color::srgba(1.0, 0.84, 0.56, 0.45),
                directional_light_exponent: 24.0,
                falloff: FogFalloff::from_visibility_colors(
                    165.0,
                    Color::srgb(0.62, 0.48, 0.36),
                    Color::srgb(0.94, 0.74, 0.52),
                ),
            },
            // Realistische menschliche Augenhoehe (1.65 m) auf der weiten Hofallee
            Transform::from_xyz(0.0, 1.65, 22.0).looking_at(Vec3::new(0.0, 2.2, -10.0), Vec3::Y),
            SpielKamera,
        ))
        .with_children(|p| {
            p.spawn((
                TaschenlampeLicht,
                SpotLight {
                    color: Color::srgb_u8(255, 242, 218),
                    intensity: 0.0,
                    range: 34.0,
                    outer_angle: 0.52,
                    inner_angle: 0.26,
                    shadow_maps_enabled: true,
                    ..default()
                },
                Transform::from_xyz(0.18, -0.14, -0.25),
            ));
        });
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
        q_e_yaw += 1.65 * zeit.delta_secs();
    }
    if tasten.pressed(KeyCode::KeyE) {
        q_e_yaw -= 1.65 * zeit.delta_secs();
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
    welt: Res<KollisionsWelt>,
    mut spieler: ResMut<SpielerZustand>,
    mut kamera: Query<(&mut Transform, &mut Projection), With<SpielKamera>>,
    mut lampe_q: Query<&mut SpotLight, With<TaschenlampeLicht>>,
    mut flug_y: Local<Option<f32>>,
    mut aktueller_fuss_y: Local<Option<f32>>,
    mut schritt_phase: Local<f32>,
) {
    if fotomodus.aktiv {
        return;
    }

    let dt = zeit.delta_secs().min(0.05);

    if tasten.just_pressed(KeyCode::Tab) {
        spieler.taschenlampe_an = !spieler.taschenlampe_an;
        for mut light in &mut lampe_q {
            light.intensity = if spieler.taschenlampe_an {
                140_000.0
            } else {
                0.0
            };
        }
    }

    if tasten.just_pressed(KeyCode::KeyV) {
        spieler.flug_modus = !spieler.flug_modus;
        spieler.vert_vel = 0.0;
        if spieler.flug_modus {
            *flug_y = Some(7.5);
        }
    }

    for (mut transform, mut proj) in &mut kamera {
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
        let move_dir = richtung.normalize_or_zero();

        let ducken = !spieler.flug_modus
            && (tasten.pressed(KeyCode::KeyC) || tasten.pressed(KeyCode::ControlLeft));
        spieler.duckt = ducken;

        let will_sprint = !ducken
            && (tasten.pressed(KeyCode::ShiftLeft) || tasten.pressed(KeyCode::ShiftRight));
        let sprint = will_sprint && move_dir != Vec3::ZERO && spieler.ausdauer > 1.0;

        if sprint {
            spieler.ausdauer = (spieler.ausdauer - 24.0 * dt).max(0.0);
        } else if !will_sprint || move_dir == Vec3::ZERO {
            spieler.ausdauer = (spieler.ausdauer + 18.0 * dt).min(100.0);
        }

        let max_tempo = if spieler.flug_modus {
            if will_sprint { 14.0 } else { 7.5 }
        } else if ducken {
            2.3
        } else if sprint {
            8.2
        } else {
            4.5
        };

        // Sanfte Beschleunigung & Bodenreibung fuer echtes Spielgefuehl
        let ziel_vel = move_dir * max_tempo;
        let faktor = if move_dir != Vec3::ZERO { 16.0 } else { 13.0 };
        let alpha = (faktor * dt).min(1.0);
        spieler.geschwindigkeit = spieler.geschwindigkeit.lerp(ziel_vel, alpha);
        transform.translation += spieler.geschwindigkeit * dt;

        // Dynamisches Kamera-FOV fuer Sprint / Ducken
        if let Projection::Perspective(ref mut p) = *proj {
            let ziel_fov = if sprint {
                74.0_f32.to_radians()
            } else if ducken {
                64.0_f32.to_radians()
            } else {
                68.0_f32.to_radians()
            };
            p.fov += (ziel_fov - p.fov) * (8.0 * dt).min(1.0);
        }

        if spieler.flug_modus {
            let base_h = flug_y.get_or_insert(7.5);
            let mut dy = mausrad.delta.y * 0.65;
            if tasten.pressed(KeyCode::PageUp) {
                dy += 6.0 * dt;
            }
            if tasten.pressed(KeyCode::PageDown) {
                dy -= 6.0 * dt;
            }
            *base_h = (*base_h + dy).clamp(0.9, 28.0);
            transform.translation.y = *base_h;
            spieler.am_boden = false;
        } else {
            // Waende, Zwinger & Moebel blockieren im Laufmodus sauber
            transform.translation = welt.loese_xz(transform.translation, 0.36);

            let ziel_augen_y = if ducken { 1.02 } else { 1.65 };
            let fuss_y = aktueller_fuss_y.get_or_insert(0.0);

            if spieler.am_boden && tasten.just_pressed(KeyCode::KeyJ) {
                spieler.vert_vel = 6.2;
                spieler.am_boden = false;
            }
            if !spieler.am_boden {
                spieler.vert_vel -= 18.5 * dt;
                *fuss_y += spieler.vert_vel * dt;
                if *fuss_y <= 0.0 {
                    *fuss_y = 0.0;
                    spieler.vert_vel = 0.0;
                    spieler.am_boden = true;
                    spieler.schritt_zaehler = spieler.schritt_zaehler.wrapping_add(1);
                }
            }

            let speed_xz = Vec2::new(spieler.geschwindigkeit.x, spieler.geschwindigkeit.z).length();
            let mut bob = 0.0;
            if spieler.am_boden && speed_xz > 0.65 {
                let alt_halb = (*schritt_phase / std::f32::consts::PI).floor() as i32;
                *schritt_phase += dt * if sprint { 13.5 } else if ducken { 6.5 } else { 9.5 };
                let neu_halb = (*schritt_phase / std::f32::consts::PI).floor() as i32;
                if neu_halb != alt_halb {
                    spieler.schritt_zaehler = spieler.schritt_zaehler.wrapping_add(1);
                }
                bob = schritt_phase.sin() * if ducken { 0.016 } else { 0.032 };
            }

            let target_cam_y = *fuss_y + ziel_augen_y + bob;
            transform.translation.y += (target_cam_y - transform.translation.y) * (14.0 * dt).min(1.0);
        }

        let p = transform.translation;
        spieler.drinnen = p.x.abs() < 16.0 && p.z < -8.0 && p.z > -28.0 && p.y < 5.4;
    }
}
