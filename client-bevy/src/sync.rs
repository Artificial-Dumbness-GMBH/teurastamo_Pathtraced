use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    animationen::SchlagbaresTier,
    figuren::{spawne_tier_anatomie, tier_rt_proxy, TierArt, TierTeileMeshes},
    fotomodus::FotomodusStatus,
    net::NetzClient,
    protokoll::Befehl,
    steuerung::SpielKamera,
    szene::{zwinger_x, ANZAHL_ZWINGER, ZWINGER_Z},
    texturen::PbrMaterialBibliothek,
};

const TIERNAMEN: [&str; 8] = [
    "Bello", "Minki", "Felix", "Hasso", "Luna", "Charly", "Peter", "Nala",
];

#[derive(Resource, Default)]
pub struct AusgewaehlterZwinger {
    pub platz: usize,
}

#[derive(Component)]
pub struct TierEntity {
    pub platz: usize,
}

#[derive(Component)]
struct TierKoerperRoot;

#[derive(Component)]
pub struct ZwingerAuswahlRahmen;

#[derive(Component)]
pub struct LagerboxMarker {
    pub platz: usize,
}

pub struct SyncPlugin;

impl Plugin for SyncPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AusgewaehlterZwinger>()
            .add_systems(Startup, auswahl_rahmen_erzeugen)
            .add_systems(
                Update,
                (
                    tiere_synchronisieren,
                    tiere_animieren,
                    zwinger_klick_auswahl,
                    befehle_tastatur,
                    auswahl_rahmen_aktualisieren,
                )
                    .chain(),
            );
    }
}

pub fn java_hash_code(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, u| h.wrapping_mul(31).wrapping_add(u as i32))
}

pub fn hsb_zu_srgb(hue_deg: f32, saturation: f32, brightness: f32) -> Color {
    let h = ((hue_deg % 360.0) + 360.0) % 360.0 / 60.0;
    let c = brightness * saturation;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = brightness - c;

    let (r1, g1, b1) = if h < 1.0 {
        (c, x, 0.0)
    } else if h < 2.0 {
        (x, c, 0.0)
    } else if h < 3.0 {
        (0.0, c, x)
    } else if h < 4.0 {
        (0.0, x, c)
    } else if h < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color::srgb(r1 + m, g1 + m, b1 + m)
}

pub fn tier_farbe(name: &str) -> Color {
    let hue = (java_hash_code(name).unsigned_abs() % 360) as f32;
    hsb_zu_srgb(hue, 0.6, 0.85)
}

pub fn ray_aabb_treffer(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut t_min = 0.0_f32;
    let mut t_max = f32::INFINITY;

    for axis in 0..3 {
        let d = dir[axis];
        let o = origin[axis];
        if d.abs() < 1e-6 {
            if o < min[axis] || o > max[axis] {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (min[axis] - o) * inv;
            let mut t2 = (max[axis] - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
    }

    if t_max >= 0.0 {
        Some(t_min)
    } else {
        None
    }
}

pub fn zwinger_treffer(origin: Vec3, dir: Vec3) -> Option<usize> {
    let mut bester: Option<(usize, f32)> = None;
    for platz in 0..ANZAHL_ZWINGER {
        let cx = zwinger_x(platz);
        let min = Vec3::new(cx - 1.90, 0.0, ZWINGER_Z - 1.95);
        let max = Vec3::new(cx + 1.90, 4.0, ZWINGER_Z + 4.25);
        if let Some(t) = ray_aabb_treffer(origin, dir, min, max) {
            if bester.is_none_or(|(_, best_t)| t < best_t) {
                bester = Some((platz, t));
            }
        }
    }
    bester.map(|(platz, _)| platz)
}

fn auswahl_rahmen_erzeugen(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
) {
    let rahmen_mesh = meshes.add(Cuboid::new(4.1, 3.6, 6.4));
    let rahmen_mat = materialien.add(StandardMaterial {
        base_color: Color::srgba_u8(245, 148, 56, 48),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Name::new("Auswahlrahmen"),
        ZwingerAuswahlRahmen,
        Mesh3d(rahmen_mesh),
        MeshMaterial3d(rahmen_mat),
        Transform::from_xyz(zwinger_x(0), 1.8, ZWINGER_Z + 1.15),
    ));
}

fn tiere_synchronisieren(
    mut commands: Commands,
    netz: Res<NetzClient>,
    mut letzte_version: Local<u64>,
    bestehende_tiere: Query<Entity, With<TierEntity>>,
    mut lagerboxen: Query<(
        &LagerboxMarker,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
    bib: Res<PbrMaterialBibliothek>,
) {
    if netz.zustand_version == *letzte_version {
        return;
    }
    *letzte_version = netz.zustand_version;

    for entity in &bestehende_tiere {
        commands.entity(entity).despawn();
    }

    let Some(zustand) = &netz.letzter_zustand else {
        return;
    };

    let teile = TierTeileMeshes::neu(&mut meshes, &mut materialien);
    let schatten_mesh = meshes.add(Cylinder::new(0.56, 0.01));
    let schatten_mat = materialien.add(StandardMaterial {
        base_color: Color::srgba_u8(20, 14, 10, 72),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    for eintrag in &zustand.zwinger {
        let Some(tier) = &eintrag.tier else {
            continue;
        };
        let x = zwinger_x(eintrag.platz);
        let tz = ZWINGER_Z + 2.85;
        let farbe = tier_farbe(&tier.name);
        let art = TierArt::aus_name_hash(java_hash_code(&tier.name));
        let tier_mat = materialien.add(StandardMaterial {
            base_color: farbe,
            normal_map_texture: Some(bib.fell_normal.clone()),
            metallic_roughness_texture: Some(bib.fell_roughness.clone()),
            perceptual_roughness: 1.0,
            metallic: 1.0,
            ..default()
        });

        commands.spawn((
            Mesh3d(schatten_mesh.clone()),
            MeshMaterial3d(schatten_mat.clone()),
            Transform::from_xyz(x, 0.075, tz),
            TierEntity {
                platz: eintrag.platz,
            },
        ));

        let pos = Vec3::new(x, 0.06, tz);
        commands
            .spawn((
                Name::new(format!("{} {} ({})", art.label(), tier.name, tier.id)),
                TierEntity {
                    platz: eintrag.platz,
                },
                TierKoerperRoot,
                SchlagbaresTier::neu(tier.name.clone(), false, pos, Quat::IDENTITY),
                tier_rt_proxy(art, farbe, false),
                Transform::from_translation(pos),
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawne_tier_anatomie(
                    parent,
                    art,
                    &tier_mat,
                    &teile,
                    Some(eintrag.platz as f32 * 1.1),
                );
            });
    }

    // 1:1 Synchronisierung der Lagerboxen im Schlachthausraum
    for (marker, mut vis, mut mat) in &mut lagerboxen {
        let belegt = zustand
            .zwinger
            .iter()
            .find(|z| z.platz == marker.platz)
            .and_then(|z| z.tier.as_ref());
        if let Some(tier) = belegt {
            *vis = Visibility::Visible;
            mat.0 = materialien.add(StandardMaterial {
                base_color: tier_farbe(&tier.name),
                normal_map_texture: Some(bib.fell_normal.clone()),
                metallic_roughness_texture: Some(bib.fell_roughness.clone()),
                perceptual_roughness: 1.0,
                metallic: 1.0,
                ..default()
            });
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn tiere_animieren(
    zeit: Res<Time>,
    mut tiere: Query<(&TierEntity, &SchlagbaresTier, &mut Transform), With<TierKoerperRoot>>,
) {
    let t = zeit.elapsed_secs();
    for (tier, schlag, mut tf) in &mut tiere {
        if schlag.treffer_timer <= 0.0 {
            tf.translation.y =
                schlag.basis_pos.y + (t * 2.6 + tier.platz as f32 * 1.3).sin() * 0.025;
        }
    }
}

fn auswahl_rahmen_aktualisieren(
    ausgewaehlt: Res<AusgewaehlterZwinger>,
    mut rahmen: Query<&mut Transform, With<ZwingerAuswahlRahmen>>,
) {
    if !ausgewaehlt.is_changed() {
        return;
    }
    for mut tf in &mut rahmen {
        tf.translation.x = zwinger_x(ausgewaehlt.platz);
    }
}

fn zwinger_klick_auswahl(
    maus: Res<ButtonInput<MouseButton>>,
    fotomodus: Res<FotomodusStatus>,
    mut ausgewaehlt: ResMut<AusgewaehlterZwinger>,
    fenster: Query<(&Window, &CursorOptions), With<PrimaryWindow>>,
    kamera: Query<(&Camera, &GlobalTransform), With<SpielKamera>>,
) {
    if fotomodus.aktiv || !maus.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok((window, cursor)) = fenster.single() else {
        return;
    };
    let Ok((cam, cam_tf)) = kamera.single() else {
        return;
    };

    let zielpunkt = if cursor.grab_mode == CursorGrabMode::Locked {
        Some(Vec2::new(window.width() * 0.5, window.height() * 0.5))
    } else {
        window.cursor_position()
    };

    let Some(punkt) = zielpunkt else {
        return;
    };
    let Ok(strahl) = cam.viewport_to_world(cam_tf, punkt) else {
        return;
    };
    if let Some(platz) = zwinger_treffer(strahl.origin, *strahl.direction) {
        ausgewaehlt.platz = platz;
    }
}

fn befehle_tastatur(
    tasten: Res<ButtonInput<KeyCode>>,
    zeit: Res<Time>,
    fotomodus: Res<FotomodusStatus>,
    mut ausgewaehlt: ResMut<AusgewaehlterZwinger>,
    netz: Res<NetzClient>,
    mut zaehler: Local<u64>,
) {
    if fotomodus.aktiv {
        return;
    }

    let ziffern = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
    ];
    for (idx, taste) in ziffern.iter().enumerate() {
        if tasten.just_pressed(*taste) {
            ausgewaehlt.platz = idx;
        }
    }

    if tasten.just_pressed(KeyCode::KeyN) {
        *zaehler = zaehler.wrapping_add(1);
        let seed = zeit.elapsed().as_nanos() as u64 ^ (*zaehler * 6364136223846793005);
        let name = TIERNAMEN[(seed as usize) % TIERNAMEN.len()].to_owned();
        let alter = 3 + ((seed >> 8) % 60) as i32;
        let geimpft = ((seed >> 16) & 1) == 1;
        let gesundheit = 1 + ((seed >> 20) % 10) as i32;
        let _ = netz.senden(Befehl::Aufnehmen {
            name,
            alter,
            geimpft,
            gesundheit,
        });
    }
    if tasten.just_pressed(KeyCode::KeyX) {
        let _ = netz.senden(Befehl::Entlassen {
            platz: ausgewaehlt.platz,
        });
    }
    if tasten.just_pressed(KeyCode::KeyT) {
        let _ = netz.senden(Befehl::Tierarzt {
            platz: ausgewaehlt.platz,
        });
    }
    if tasten.just_pressed(KeyCode::Space) {
        let _ = netz.senden(Befehl::Aufrufen);
    }
    if tasten.just_pressed(KeyCode::KeyU) {
        let _ = netz.senden(Befehl::Rueckgaengig);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_java_hash_code_und_farbe() {
        assert_eq!(java_hash_code("Bello"), 64068524);
        assert_eq!(java_hash_code("Minki"), 74348304);
        let c1 = tier_farbe("Bello");
        let c2 = tier_farbe("Bello");
        assert_eq!(c1, c2);
        assert_ne!(tier_farbe("Bello"), tier_farbe("Minki"));
    }

    #[test]
    fn test_ray_aabb_zwinger_treffer() {
        let x2 = zwinger_x(2);
        let origin = Vec3::new(x2, 1.0, 14.0);
        let dir = Vec3::new(0.0, 0.0, -1.0);
        assert_eq!(zwinger_treffer(origin, dir), Some(2));

        let miss = zwinger_treffer(Vec3::new(100.0, 1.0, 14.0), dir);
        assert_eq!(miss, None);
    }
}
