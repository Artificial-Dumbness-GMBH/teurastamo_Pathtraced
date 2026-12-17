use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{fotomodus::FotomodusStatus, steuerung::SpielKamera};

#[derive(Component)]
pub struct PflegerPatrouille {
    pub x_min: f32,
    pub x_max: f32,
    pub z: f32,
    pub tempo: f32,
    pub richtung: f32,
}

#[derive(Component)]
pub struct NpcAtmen {
    pub basis_y: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct NpcKopf {
    pub phase: f32,
    pub max_winkel: f32,
}

#[derive(Component)]
pub struct NpcGlied {
    pub seite: f32,
    pub ist_arm: bool,
    pub ist_patrouille: bool,
    pub basis_y: f32,
}

#[derive(Component)]
pub struct SchlachthausWarnleuchte;

#[derive(Component)]
pub struct SchlachthausWarnlicht;

#[derive(Component)]
pub struct DrehVentilator;

#[derive(Component)]
pub struct SchwingHaken {
    pub phase: f32,
}

#[derive(Component)]
pub struct UhrenZeiger {
    pub schnell: bool,
}

#[derive(Component)]
pub struct EkgPulsLed;

#[derive(Component)]
pub struct BrunnenWasser {
    pub basis_y: f32,
}

#[derive(Component)]
pub struct BaumKroneWind {
    pub basis_x: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct TierSchwanzMarker {
    pub phase: f32,
}

#[derive(Component)]
pub struct PatrickKapustochka;

#[derive(Component)]
pub struct KapustochkaKohl {
    pub basis_y: f32,
}

#[derive(Component)]
pub struct PatrickLicht;

#[derive(Component)]
struct BonkStern {
    timer: f32,
    vel: Vec3,
}

#[derive(Component)]
pub struct AutobahnFahrzeug {
    pub tempo: f32,
    pub richtung: f32,
    pub x_limit: f32,
    pub z: f32,
}

#[derive(Component)]
pub struct SchlagbaresTier {
    pub name: String,
    pub ist_patrick: bool,
    pub basis_pos: Vec3,
    pub basis_rot: Quat,
    pub treffer_timer: f32,
    pub rueckstoss_dir: Vec3,
    pub treffer_anzahl: u32,
}

impl SchlagbaresTier {
    pub fn neu(name: impl Into<String>, ist_patrick: bool, pos: Vec3, rot: Quat) -> Self {
        Self {
            name: name.into(),
            ist_patrick,
            basis_pos: pos,
            basis_rot: rot,
            treffer_timer: 0.0,
            rueckstoss_dir: Vec3::NEG_Z,
            treffer_anzahl: 0,
        }
    }
}

#[derive(Resource, Default)]
pub struct SchlagFeedback {
    pub meldung: Option<(String, f32)>,
    pub schwung_timer: f32,
    pub bonk_zaehler: u32,
}

pub struct AnimationenPlugin;

impl Plugin for AnimationenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SchlagFeedback>().add_systems(
            Update,
            (
                patrouille_und_npcs,
                schlachthaus_und_technik,
                hof_natur_animationen,
                hintergrund_und_meme_animationen,
                tier_schlagen_und_reaktion,
                bonk_sterne_animieren,
            ),
        );
    }
}

fn patrouille_und_npcs(
    zeit: Res<Time>,
    mut patrouille_q: Query<(&mut PflegerPatrouille, &mut Transform), Without<NpcGlied>>,
    mut atmen_q: Query<
        (&NpcAtmen, &mut Transform),
        (Without<PflegerPatrouille>, Without<NpcGlied>, Without<NpcKopf>),
    >,
    mut kopf_q: Query<
        (&NpcKopf, &mut Transform),
        (Without<PflegerPatrouille>, Without<NpcGlied>, Without<NpcAtmen>),
    >,
    mut glied_q: Query<
        (&NpcGlied, &mut Transform),
        (Without<PflegerPatrouille>, Without<NpcAtmen>, Without<NpcKopf>),
    >,
) {
    let dt = zeit.delta_secs();
    let t = zeit.elapsed_secs();

    for (mut p, mut tf) in &mut patrouille_q {
        tf.translation.x += p.richtung * p.tempo * dt;
        tf.translation.z = p.z;
        if tf.translation.x >= p.x_max {
            tf.translation.x = p.x_max;
            p.richtung = -1.0;
        } else if tf.translation.x <= p.x_min {
            tf.translation.x = p.x_min;
            p.richtung = 1.0;
        }
        let ziel_yaw = if p.richtung >= 0.0 {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        };
        tf.rotation = Quat::from_rotation_y(ziel_yaw);
        tf.translation.y = (t * 7.2).sin().abs() * 0.028;
    }

    for (atmen, mut tf) in &mut atmen_q {
        tf.translation.y = atmen.basis_y + (t * 2.1 + atmen.phase).sin() * 0.012;
    }

    for (kopf, mut tf) in &mut kopf_q {
        let yaw = (t * 0.9 + kopf.phase).sin() * kopf.max_winkel;
        tf.rotation = Quat::from_rotation_y(yaw);
    }

    for (g, mut tf) in &mut glied_q {
        if g.ist_patrouille {
            let phase = (t * 4.4).sin() * g.seite;
            let amp = if g.ist_arm { 0.42 } else { 0.52 };
            tf.rotation = Quat::from_rotation_x(phase * amp);
        } else {
            let amp = if g.ist_arm { 0.06 } else { 0.0 };
            tf.rotation = Quat::from_rotation_x((t * 1.8 + g.seite).sin() * amp);
        }
        tf.translation.y = g.basis_y;
    }
}

fn schlachthaus_und_technik(
    zeit: Res<Time>,
    mut warn_q: Query<&mut Transform, (With<SchlachthausWarnleuchte>, Without<DrehVentilator>, Without<SchwingHaken>, Without<UhrenZeiger>)>,
    mut warnlicht_q: Query<&mut PointLight, (With<SchlachthausWarnlicht>, Without<EkgPulsLed>)>,
    mut vent_q: Query<&mut Transform, (With<DrehVentilator>, Without<SchlachthausWarnleuchte>, Without<SchwingHaken>, Without<UhrenZeiger>)>,
    mut haken_q: Query<(&SchwingHaken, &mut Transform), (Without<SchlachthausWarnleuchte>, Without<DrehVentilator>, Without<UhrenZeiger>)>,
    mut zeiger_q: Query<(&UhrenZeiger, &mut Transform), (Without<SchlachthausWarnleuchte>, Without<DrehVentilator>, Without<SchwingHaken>)>,
    mut ekg_q: Query<&mut Transform, (With<EkgPulsLed>, Without<SchlachthausWarnleuchte>, Without<DrehVentilator>, Without<SchwingHaken>, Without<UhrenZeiger>)>,
) {
    let dt = zeit.delta_secs();
    let t = zeit.elapsed_secs();

    for mut tf in &mut warn_q {
        tf.rotate_y(dt * 4.5);
    }

    let puls = (t * 5.0).sin() * 0.5 + 0.5;
    for mut light in &mut warnlicht_q {
        light.intensity = 1_800.0 + puls * 5_500.0;
    }

    for mut tf in &mut vent_q {
        tf.rotate_z(dt * 9.5);
    }

    for (h, mut tf) in &mut haken_q {
        let sway_z = (t * 1.35 + h.phase).sin() * 0.045;
        let sway_x = (t * 0.95 + h.phase * 1.7).cos() * 0.025;
        tf.rotation = Quat::from_euler(EulerRot::XYZ, sway_x, 0.0, sway_z);
    }

    for (z, mut tf) in &mut zeiger_q {
        let speed = if z.schnell { -0.45 } else { -0.05 };
        tf.rotation = Quat::from_rotation_z(t * speed);
    }

    let ekg_scale = 0.8 + ((t * 4.2).sin().max(0.0).powi(4)) * 0.65;
    for mut tf in &mut ekg_q {
        tf.scale = Vec3::splat(ekg_scale);
    }
}

fn hof_natur_animationen(
    zeit: Res<Time>,
    mut wasser_q: Query<(&BrunnenWasser, &mut Transform), (Without<BaumKroneWind>, Without<TierSchwanzMarker>)>,
    mut baum_q: Query<(&BaumKroneWind, &mut Transform), (Without<BrunnenWasser>, Without<TierSchwanzMarker>)>,
    mut schwanz_q: Query<(&TierSchwanzMarker, &mut Transform), (Without<BrunnenWasser>, Without<BaumKroneWind>)>,
) {
    let t = zeit.elapsed_secs();
    for (w, mut tf) in &mut wasser_q {
        tf.translation.y = w.basis_y + (t * 3.1).sin() * 0.015;
    }
    for (b, mut tf) in &mut baum_q {
        tf.translation.x = b.basis_x + (t * 1.2 + b.phase).sin() * 0.04;
    }
    for (s, mut tf) in &mut schwanz_q {
        let wedel = (t * 7.2 + s.phase).sin() * 0.35;
        tf.rotation = Quat::from_euler(EulerRot::YXZ, wedel, 0.65, 0.0);
    }
}

fn hintergrund_und_meme_animationen(
    zeit: Res<Time>,
    mut kohl_q: Query<(&KapustochkaKohl, &mut Transform), Without<AutobahnFahrzeug>>,
    mut auto_q: Query<(&AutobahnFahrzeug, &mut Transform), Without<KapustochkaKohl>>,
    mut pat_licht_q: Query<&mut PointLight, With<PatrickLicht>>,
) {
    let dt = zeit.delta_secs();
    let t = zeit.elapsed_secs();

    let beat_puls = (t * 13.8).sin() * 0.5 + 0.5;
    for mut light in &mut pat_licht_q {
        light.intensity = 2_400.0 + beat_puls * 4_600.0;
    }

    for (k, mut tf) in &mut kohl_q {
        tf.translation.y = k.basis_y + (t * 6.9).sin().abs() * 0.09;
        tf.rotation = Quat::from_rotation_y(t * 3.2);
    }

    for (a, mut tf) in &mut auto_q {
        tf.translation.x += a.richtung * a.tempo * dt;
        tf.translation.z = a.z;
        if tf.translation.x > a.x_limit {
            tf.translation.x = -a.x_limit;
        } else if tf.translation.x < -a.x_limit {
            tf.translation.x = a.x_limit;
        }
        let yaw = if a.richtung >= 0.0 {
            0.0
        } else {
            std::f32::consts::PI
        };
        tf.rotation = Quat::from_rotation_y(yaw);
    }
}

fn tier_schlagen_und_reaktion(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
    zeit: Res<Time>,
    tasten: Res<ButtonInput<KeyCode>>,
    maus: Res<ButtonInput<MouseButton>>,
    fotomodus: Res<FotomodusStatus>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    kamera: Query<&Transform, (With<SpielKamera>, Without<SchlagbaresTier>, Without<BonkStern>)>,
    mut feedback: ResMut<SchlagFeedback>,
    mut tiere_q: Query<(&mut SchlagbaresTier, &mut Transform), (Without<SpielKamera>, Without<BonkStern>)>,
) {
    let dt = zeit.delta_secs();
    let t = zeit.elapsed_secs();

    feedback.schwung_timer = (feedback.schwung_timer - dt).max(0.0);
    if let Some((_, ref mut timer)) = feedback.meldung {
        *timer -= dt;
        if *timer <= 0.0 {
            feedback.meldung = None;
        }
    }

    let gesperrt = cursor
        .single()
        .is_ok_and(|c| c.grab_mode == CursorGrabMode::Locked);
    let ausgelost = !fotomodus.aktiv
        && (tasten.just_pressed(KeyCode::KeyK) || (gesperrt && maus.just_pressed(MouseButton::Left)));

    if ausgelost {
        feedback.schwung_timer = 0.25;
        if let Ok(cam_tf) = kamera.single() {
            let cam_pos = cam_tf.translation;
            let cam_fwd = (cam_tf.rotation * Vec3::NEG_Z).normalize();
            let mut best_idx: Option<usize> = None;
            let mut best_dist = f32::INFINITY;

            for (idx, (_, tf)) in tiere_q.iter().enumerate() {
                let target = tf.translation + Vec3::Y * 0.40;
                let to_animal = target - cam_pos;
                let proj = to_animal.dot(cam_fwd);
                if proj > 0.1 && proj <= 6.5 {
                    let perp = (to_animal - cam_fwd * proj).length();
                    if perp <= 1.25 && proj < best_dist {
                        best_dist = proj;
                        best_idx = Some(idx);
                    }
                }
            }

            if let Some(hit_idx) = best_idx {
                let mut hit_pos = None;
                if let Some((mut tier, tf)) = tiere_q.iter_mut().nth(hit_idx) {
                    hit_pos = Some(tf.translation + Vec3::Y * 0.55);
                    tier.treffer_timer = 0.85;
                    tier.treffer_anzahl += 1;
                    feedback.bonk_zaehler = feedback.bonk_zaehler.wrapping_add(1);
                    let mut dir = Vec3::new(cam_fwd.x, 0.0, cam_fwd.z);
                    if dir.length_squared() < 1e-4 {
                        dir = Vec3::NEG_Z;
                    }
                    tier.rueckstoss_dir = dir.normalize();
                    let msg = if tier.ist_patrick {
                        format!(
                            "*BONK!* Patrick Kapustochka tanzt unbeeindruckt weiter! (x{})",
                            tier.treffer_anzahl
                        )
                    } else {
                        format!(
                            "*BONK!* {} hat einen Klaps abbekommen! (x{})",
                            tier.name, tier.treffer_anzahl
                        )
                    };
                    feedback.meldung = Some((msg, 2.8));
                }
                if let Some(pos) = hit_pos {
                    let stern_mesh = meshes.add(Cuboid::new(0.14, 0.14, 0.14));
                    let stern_mat = materialien.add(StandardMaterial {
                        base_color: Color::srgb_u8(255, 192, 48),
                        emissive: LinearRgba::rgb(4.5, 2.2, 0.2),
                        ..default()
                    });
                    for k in 0..4 {
                        let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
                        let vel = Vec3::new(a.cos() * 2.2, 2.4, a.sin() * 2.2);
                        commands.spawn((
                            BonkStern { timer: 0.45, vel },
                            Mesh3d(stern_mesh.clone()),
                            MeshMaterial3d(stern_mat.clone()),
                            Transform::from_translation(pos),
                        ));
                    }
                }
            }
        }
    }

    for (mut tier, mut tf) in &mut tiere_q {
        if tier.treffer_timer > 0.0 {
            tier.treffer_timer = (tier.treffer_timer - dt).max(0.0);
            let p = 1.0 - (tier.treffer_timer / 0.85);
            let arc = (p * std::f32::consts::PI).sin();
            let hop = arc * 1.15;
            let push = arc * 0.85;
            let spin = p * std::f32::consts::TAU;
            tf.translation = tier.basis_pos + tier.rueckstoss_dir * push + Vec3::Y * hop;
            tf.rotation = tier.basis_rot * Quat::from_rotation_y(spin);
            if tier.treffer_timer <= 0.0 {
                tf.translation = tier.basis_pos;
                tf.rotation = tier.basis_rot;
            }
        } else if tier.ist_patrick {
            // Ikonischer Patrick-Kapustochka-Tanz (~132 BPM Phonk-Bounce)
            let bounce = (t * 13.8).sin().abs() * 0.32;
            let sway_z = (t * 6.9).sin() * 0.34;
            let twist_y = (t * 6.9).cos() * 0.42;
            let bob_x = (t * 6.9).sin() * 0.16;
            tf.translation = tier.basis_pos + Vec3::new(bob_x, bounce, 0.0);
            tf.rotation = tier.basis_rot * Quat::from_euler(EulerRot::YXZ, twist_y, 0.0, sway_z);
        }
    }
}

fn bonk_sterne_animieren(
    mut commands: Commands,
    zeit: Res<Time>,
    mut q: Query<(Entity, &mut BonkStern, &mut Transform)>,
) {
    let dt = zeit.delta_secs();
    for (ent, mut stern, mut tf) in &mut q {
        stern.timer -= dt;
        if stern.timer <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        stern.vel.y -= 5.2 * dt;
        tf.translation += stern.vel * dt;
        tf.rotate_y(dt * 11.0);
        tf.rotate_x(dt * 7.0);
        let s = (stern.timer / 0.45).clamp(0.1, 1.0);
        tf.scale = Vec3::splat(s);
    }
}
