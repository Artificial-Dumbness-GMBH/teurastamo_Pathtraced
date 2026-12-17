use bevy::prelude::*;

use crate::{
    animationen::SchlagbaresTier,
    extras::{Az5Zustand, AZ5_PULT_POS},
    fotomodus::FotomodusStatus,
    net::NetzClient,
    protokoll::Befehl,
    steuerung::{SpielKamera, SpielerZustand},
    szene::{KollisionsWelt, SchlachthausTuer},
};

const TIERNAMEN: [&str; 8] = [
    "Bello", "Minki", "Felix", "Hasso", "Luna", "Charly", "Peter", "Nala",
];

#[derive(Resource, Default)]
pub struct InteraktionsStatus {
    pub hinweis: Option<String>,
    pub meldung: Option<(String, f32)>,
    pub chime_zaehler: u32,
}

#[derive(Component)]
struct HerzEffekt {
    timer: f32,
    vel: Vec3,
}

pub struct InteraktionPlugin;

impl Plugin for InteraktionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InteraktionsStatus>().add_systems(
            Update,
            (
                schlachthaus_tuer_animieren,
                welt_interaktion,
                herzen_animieren,
            ),
        );
    }
}

fn schlachthaus_tuer_animieren(
    zeit: Res<Time>,
    mut welt: ResMut<KollisionsWelt>,
    mut q: Query<(&SchlachthausTuer, &mut Transform)>,
) {
    let dt = zeit.delta_secs();
    for (tuer, mut tf) in &mut q {
        welt.schlachthaus_tuer_zu = !tuer.offen;
        let ziel_x = if tuer.offen { tuer.x_offen } else { tuer.x_zu };
        let diff = ziel_x - tf.translation.x;
        let schritt = (4.4 * dt).min(diff.abs());
        tf.translation.x += diff.signum() * schritt;
    }
}

#[derive(Clone)]
enum InteraktionsZiel {
    Tuer { offener_text: bool },
    Az5Pult,
    Patrick(Vec3),
    Tier { name: String, pos: Vec3 },
    Rezeption,
    OpTisch,
    Brunnen,
    Transporter,
}

fn ray_punkt_treffer(
    cam_pos: Vec3,
    cam_fwd: Vec3,
    punkt: Vec3,
    max_dist: f32,
    max_radius: f32,
) -> Option<f32> {
    let to_p = punkt - cam_pos;
    let proj = to_p.dot(cam_fwd);
    if proj > 0.1 && proj <= max_dist {
        let perp = (to_p - cam_fwd * proj).length();
        if perp <= max_radius {
            return Some(proj);
        }
    }
    None
}

fn welt_interaktion(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
    zeit: Res<Time>,
    tasten: Res<ButtonInput<KeyCode>>,
    fotomodus: Res<FotomodusStatus>,
    netz: Res<NetzClient>,
    mut az5: ResMut<Az5Zustand>,
    mut spieler: ResMut<SpielerZustand>,
    mut status: ResMut<InteraktionsStatus>,
    kamera: Query<
        &Transform,
        (
            With<SpielKamera>,
            Without<SchlachthausTuer>,
            Without<SchlagbaresTier>,
            Without<HerzEffekt>,
        ),
    >,
    mut tuer_q: Query<(&mut SchlachthausTuer, &Transform), Without<SchlagbaresTier>>,
    tiere_q: Query<(&SchlagbaresTier, &Transform), Without<SchlachthausTuer>>,
    mut zaehler: Local<u64>,
) {
    let dt = zeit.delta_secs();
    if let Some((_, ref mut t)) = status.meldung {
        *t -= dt;
        if *t <= 0.0 {
            status.meldung = None;
        }
    }

    if fotomodus.aktiv {
        status.hinweis = None;
        return;
    }

    let Ok(cam_tf) = kamera.single() else {
        return;
    };
    let cam_pos = cam_tf.translation;
    let cam_fwd = (cam_tf.rotation * Vec3::NEG_Z).normalize();

    let mut bester: Option<(f32, String, InteraktionsZiel)> = None;
    let mut merke = |dist: f32, text: String, ziel: InteraktionsZiel| {
        if bester.as_ref().is_none_or(|(bd, _, _)| dist < *bd) {
            bester = Some((dist, text, ziel));
        }
    };

    // 1. Schlachthaus-Schiebetuer (Rahmenmitte x = 5.0, y = 1.7, z = -18.35 oder Tuerblatt)
    if let Some((tuer, tuer_tf)) = tuer_q.iter().next() {
        let pos = if tuer.offen {
            Vec3::new(5.0, 1.7, -18.35)
                .lerp(tuer_tf.translation, 0.35)
        } else {
            tuer_tf.translation
        };
        if let Some(d) = ray_punkt_treffer(cam_pos, cam_fwd, pos, 5.2, 2.2) {
            let aktion = if tuer.offen { "schliessen" } else { "oeffnen" };
            merke(
                d,
                format!("[I] Schlachthaustuer {aktion}"),
                InteraktionsZiel::Tuer {
                    offener_text: tuer.offen,
                },
            );
        }
    }

    // 1b. AZ-5 Reaktor-Not-Aus-Pult im Schlachthaus
    if let Some(d) = ray_punkt_treffer(cam_pos, cam_fwd, AZ5_PULT_POS + Vec3::Y * 1.1, 4.8, 1.2) {
        merke(
            d,
            format!("[I] AZ-5 NOT-AUS druecken! ({:.1} Roentgen)", az5.roentgen),
            InteraktionsZiel::Az5Pult,
        );
    }

    // 2. Tiere & Patrick Kapustochka
    for (tier, tf) in &tiere_q {
        let p = tf.translation + Vec3::Y * 0.45;
        if let Some(d) = ray_punkt_treffer(cam_pos, cam_fwd, p, 5.2, 1.15) {
            if tier.ist_patrick {
                merke(
                    d,
                    "[I] Patrick Kapustochka Kohl geben  |  [K/LMB] Klaps".to_owned(),
                    InteraktionsZiel::Patrick(p),
                );
            } else {
                merke(
                    d,
                    format!("[I] {} streicheln  |  [K/LMB] Klaps", tier.name),
                    InteraktionsZiel::Tier {
                        name: tier.name.clone(),
                        pos: p,
                    },
                );
            }
        }
    }
    if let Some(d) = ray_punkt_treffer(cam_pos, cam_fwd, Vec3::new(4.5, 0.35, 13.55), 5.0, 0.95) {
        merke(
            d,
            "[I] Patrick Kapustochka Kohl geben".to_owned(),
            InteraktionsZiel::Patrick(Vec3::new(4.5, 0.7, 12.8)),
        );
    }

    // 3. Rezeption, OP-Tisch, Hofbrunnen, Tierheim-Transporter
    if let Some(d) = ray_punkt_treffer(cam_pos, cam_fwd, Vec3::new(-7.5, 1.2, -10.5), 4.8, 1.8) {
        merke(
            d,
            "[I] Rezeption: Neues Tier aufnehmen".to_owned(),
            InteraktionsZiel::Rezeption,
        );
    }
    if let Some(d) = ray_punkt_treffer(cam_pos, cam_fwd, Vec3::new(-7.5, 1.1, -23.0), 4.8, 1.8) {
        merke(
            d,
            "[I] OP-Tisch: Naechstes Tier aus Warteschlange behandeln".to_owned(),
            InteraktionsZiel::OpTisch,
        );
    }
    if let Some(d) = ray_punkt_treffer(cam_pos, cam_fwd, Vec3::new(0.0, 0.9, 16.5), 4.8, 1.8) {
        merke(
            d,
            "[I] Am Brunnen erfrischen (+Ausdauer)".to_owned(),
            InteraktionsZiel::Brunnen,
        );
    }
    if let Some(d) = ray_punkt_treffer(cam_pos, cam_fwd, Vec3::new(22.0, 1.4, 11.0), 5.5, 2.2) {
        merke(
            d,
            "[I] Tierheim-Transporter pruefen".to_owned(),
            InteraktionsZiel::Transporter,
        );
    }

    let Some((_, hinweis_text, ziel)) = bester else {
        status.hinweis = None;
        return;
    };
    status.hinweis = Some(hinweis_text);

    if !tasten.just_pressed(KeyCode::KeyI) {
        return;
    }

    status.chime_zaehler = status.chime_zaehler.wrapping_add(1);
    match ziel {
        InteraktionsZiel::Tuer { offener_text } => {
            for (mut tuer, _) in &mut tuer_q {
                tuer.offen = !tuer.offen;
            }
            let msg = if offener_text {
                "Schlachthaus-Stahltuer verriegelt."
            } else {
                "Schlachthaus-Stahltuer geoeffnet!"
            };
            status.meldung = Some((msg.to_owned(), 2.4));
        }
        InteraktionsZiel::Az5Pult => {
            az5.ausloesen();
        }
        InteraktionsZiel::Patrick(pos) => {
            let stern_mesh = meshes.add(Cuboid::new(0.14, 0.14, 0.14));
            let kohl_mat = materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(120, 238, 92),
                emissive: LinearRgba::rgb(1.4, 3.8, 0.8),
                ..default()
            });
            for k in 0..5 {
                let a = k as f32 * std::f32::consts::TAU / 5.0;
                commands.spawn((
                    HerzEffekt {
                        timer: 0.90,
                        vel: Vec3::new(a.cos() * 1.4, 2.2, a.sin() * 1.4),
                    },
                    Mesh3d(stern_mesh.clone()),
                    MeshMaterial3d(kohl_mat.clone()),
                    Transform::from_translation(pos + Vec3::Y * 0.4),
                ));
            }
            status.meldung = Some((
                "Petryk, dy syudy, kapustochka! Patrick freut sich ueber frischen Kohl!".to_owned(),
                2.8,
            ));
        }
        InteraktionsZiel::Tier { name, pos } => {
            let herz_mesh = meshes.add(Cuboid::new(0.14, 0.14, 0.14));
            let herz_mat = materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(255, 118, 168),
                emissive: LinearRgba::rgb(3.8, 0.9, 1.8),
                ..default()
            });
            for k in 0..3 {
                let dx = (k as f32 - 1.0) * 0.35;
                commands.spawn((
                    HerzEffekt {
                        timer: 0.85,
                        vel: Vec3::new(dx, 1.65 + k as f32 * 0.2, 0.15),
                    },
                    Mesh3d(herz_mesh.clone()),
                    MeshMaterial3d(herz_mat.clone()),
                    Transform::from_translation(pos + Vec3::new(dx * 0.3, 0.45, 0.0)),
                ));
            }
            status.meldung = Some((
                format!("{name} wedelt vor Freude ueber die Streicheleinheit!"),
                2.5,
            ));
        }
        InteraktionsZiel::Rezeption => {
            *zaehler = zaehler.wrapping_add(1);
            let seed = zeit.elapsed().as_nanos() as u64 ^ (*zaehler * 6364136223846793005);
            let name = TIERNAMEN[(seed as usize) % TIERNAMEN.len()].to_owned();
            let alter = 4 + ((seed >> 8) % 54) as i32;
            let geimpft = ((seed >> 16) & 1) == 1;
            let gesundheit = 3 + ((seed >> 20) % 8) as i32;
            let _ = netz.senden(Befehl::Aufnehmen {
                name: name.clone(),
                alter,
                geimpft,
                gesundheit,
            });
            status.meldung = Some((
                format!("Rezeption: Aufnahme fuer {name} an List gesendet!"),
                2.4,
            ));
        }
        InteraktionsZiel::OpTisch => {
            let _ = netz.senden(Befehl::Aufrufen);
            status.meldung = Some((
                "OP-Team ruft naechstes Tier aus der Queue auf!".to_owned(),
                2.4,
            ));
        }
        InteraktionsZiel::Brunnen => {
            spieler.ausdauer = 100.0;
            status.meldung = Some((
                "Am Hofbrunnen erfrischt – Ausdauer wieder bei 100%!".to_owned(),
                2.5,
            ));
        }
        InteraktionsZiel::Transporter => {
            status.meldung = Some((
                "Tierheim-Transporter vollgetankt und einsatzbereit fuer Rettungen!".to_owned(),
                2.5,
            ));
        }
    }
}

fn herzen_animieren(
    mut commands: Commands,
    zeit: Res<Time>,
    mut q: Query<(Entity, &mut HerzEffekt, &mut Transform)>,
) {
    let dt = zeit.delta_secs();
    for (ent, mut h, mut tf) in &mut q {
        h.timer -= dt;
        if h.timer <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        tf.translation += h.vel * dt;
        tf.rotate_y(dt * 4.5);
        tf.scale = Vec3::splat((h.timer / 0.85).clamp(0.15, 1.0));
    }
}
