use bevy::prelude::*;

use crate::{
    animationen::{PhysikProp, SchlagFeedback, SchlagbaresTier},
    figuren::{RtFigurProxy, RtProxyBox},
    fotomodus::FotomodusStatus,
    interaktion::InteraktionsStatus,
    steuerung::{SpielKamera, SpielerZustand},
};

pub const AZ5_PULT_POS: Vec3 = Vec3::new(1.15, 0.165, -21.2);
const AZ5_SCHLOT_POS: Vec3 = Vec3::new(12.0, 6.8, -25.4);
const TOR_POS: Vec3 = Vec3::new(-10.5, 0.0, 10.5);
const TRAMPOLIN_POS: Vec3 = Vec3::new(11.5, 0.0, 12.0);
const AZ5_DAUER: f32 = 18.0;

#[derive(Resource)]
pub struct Az5Zustand {
    pub aktiv: bool,
    pub timer: f32,
    pub roentgen: f32,
    pub shake_intensitaet: f32,
    pub alarm_zaehler: u32,
    pub schockwelle_ausgeloest: bool,
    pub ausloesungen: u32,
    pub tore: u32,
    pub tor_cooldown: f32,
    pub trampolin_cooldown: f32,
    pub gold_kohl_gesammelt: u32,
    pub gold_kohl_gesamt: u32,
    pub meldung: Option<(String, f32)>,
}

impl Default for Az5Zustand {
    fn default() -> Self {
        Self {
            aktiv: false,
            timer: 0.0,
            roentgen: 3.6,
            shake_intensitaet: 0.0,
            alarm_zaehler: 0,
            schockwelle_ausgeloest: false,
            ausloesungen: 0,
            tore: 0,
            tor_cooldown: 0.0,
            trampolin_cooldown: 0.0,
            gold_kohl_gesammelt: 0,
            gold_kohl_gesamt: 5,
            meldung: None,
        }
    }
}

impl Az5Zustand {
    /// Startet (oder meldet) die AZ-5 Reaktor-Not-Aus-Sequenz.
    pub fn ausloesen(&mut self) {
        if self.aktiv {
            self.meldung = Some((
                format!(
                    "AZ-5 LAEUFT BEREITS! {:.0} Roentgen/h (nicht gut, nicht schrecklich)",
                    self.roentgen
                ),
                2.5,
            ));
            return;
        }
        self.aktiv = true;
        self.timer = 0.0;
        self.roentgen = 3.6;
        self.shake_intensitaet = 0.03;
        self.schockwelle_ausgeloest = false;
        self.ausloesungen = self.ausloesungen.wrapping_add(1);
        self.alarm_zaehler = self.alarm_zaehler.wrapping_add(1);
        self.meldung = Some((
            "AZ-5 NOT-AUS GEDRUECKT! Graphitspitzen fahren ein (3.6 Roentgen)...".to_owned(),
            3.2,
        ));
    }

    /// Aktualisiert Zeitverlauf, Roentgen-Wert und Kamerawackeln um `dt` Sekunden.
    pub fn fortschreiten(&mut self, dt: f32) {
        if let Some((_, ref mut t)) = self.meldung {
            *t -= dt;
            if *t <= 0.0 {
                self.meldung = None;
            }
        }
        self.tor_cooldown = (self.tor_cooldown - dt).max(0.0);
        self.trampolin_cooldown = (self.trampolin_cooldown - dt).max(0.0);

        if !self.aktiv {
            self.roentgen = 3.6;
            self.shake_intensitaet = 0.0;
            return;
        }

        self.timer += dt;
        if self.timer < 3.0 {
            let p = (self.timer / 3.0).clamp(0.0, 1.0);
            self.roentgen = 3.6 + p * 236.4;
            self.shake_intensitaet = 0.02 + p * 0.05;
        } else if self.timer < 11.0 {
            let p = ((self.timer - 3.0) / 8.0).clamp(0.0, 1.0);
            let peak = (p * std::f32::consts::PI).sin().max(0.15);
            self.roentgen = 240.0 + peak * 14_760.0;
            self.shake_intensitaet = 0.05 + peak * 0.14;
            if p < 0.12 && self.meldung.is_none() {
                self.meldung = Some((
                    "CHERENKOV-STRAHL! 15.000 Roentgen/h – Druckwelle im Schlachthaus!".to_owned(),
                    3.6,
                ));
            }
        } else if self.timer < AZ5_DAUER {
            let p = ((self.timer - 11.0) / (AZ5_DAUER - 11.0)).clamp(0.0, 1.0);
            self.roentgen = (1.0 - p) * (1.0 - p) * 2_400.0 + 3.6;
            self.shake_intensitaet = (1.0 - p) * 0.05;
        } else {
            self.aktiv = false;
            self.timer = 0.0;
            self.roentgen = 3.6;
            self.shake_intensitaet = 0.0;
            self.meldung = Some((
                "Reaktor stabilisiert: 3.6 Roentgen – alles wieder normal. [F5] erneut testen".to_owned(),
                3.2,
            ));
        }
    }
}

#[derive(Component)]
struct Az5Knopf {
    basis_y: f32,
}

#[derive(Component)]
struct Az5Strahl;

#[derive(Component)]
struct Az5Licht {
    ist_dach: bool,
}

#[derive(Component)]
struct GoldenerKohl {
    basis_y: f32,
    phase: f32,
}

#[derive(Component)]
struct Az5Partikel {
    timer: f32,
    max_timer: f32,
    vel: Vec3,
}

pub struct ExtrasPlugin;

impl Plugin for ExtrasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Az5Zustand>()
            .add_systems(Startup, extras_spawnen)
            .add_systems(
                Update,
                (az5_event_system, hof_extras_system, az5_partikel_animieren).chain(),
            );
    }
}

fn extras_spawnen(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
) {
    let quader = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let zylinder = meshes.add(Cylinder::new(0.5, 1.0));
    let kugel = meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap());

    let stahl_dunkel_c = Color::srgb_u8(52, 58, 66);
    let warn_gelb_c = Color::srgb_u8(236, 178, 42);
    let knopf_rot_c = Color::srgb_u8(240, 42, 34);
    let cherenkov_c = Color::srgb_u8(54, 212, 255);
    let weiss_c = Color::srgb_u8(246, 246, 248);
    let orange_c = Color::srgb_u8(232, 118, 42);
    let trampolin_blau_c = Color::srgb_u8(46, 134, 212);
    let gold_c = Color::srgb_u8(255, 206, 56);

    let stahl_dunkel = materialien.add(StandardMaterial {
        base_color: stahl_dunkel_c,
        metallic: 0.75,
        perceptual_roughness: 0.35,
        ..default()
    });
    let warn_gelb = materialien.add(StandardMaterial {
        base_color: warn_gelb_c,
        perceptual_roughness: 0.45,
        ..default()
    });
    let knopf_rot = materialien.add(StandardMaterial {
        base_color: knopf_rot_c,
        emissive: LinearRgba::rgb(3.2, 0.25, 0.18),
        perceptual_roughness: 0.25,
        ..default()
    });
    let screen_gruen = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(60, 220, 110),
        emissive: LinearRgba::rgb(0.3, 1.8, 0.6),
        ..default()
    });
    let cherenkov_mat = materialien.add(StandardMaterial {
        base_color: cherenkov_c,
        emissive: LinearRgba::rgb(2.5, 11.5, 18.0),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let tor_weiss = materialien.add(StandardMaterial {
        base_color: weiss_c,
        perceptual_roughness: 0.32,
        metallic: 0.2,
        ..default()
    });
    let tor_orange = materialien.add(StandardMaterial {
        base_color: orange_c,
        perceptual_roughness: 0.40,
        ..default()
    });
    let trampolin_blau = materialien.add(StandardMaterial {
        base_color: trampolin_blau_c,
        perceptual_roughness: 0.65,
        ..default()
    });
    let gold_mat = materialien.add(StandardMaterial {
        base_color: gold_c,
        metallic: 0.85,
        perceptual_roughness: 0.18,
        emissive: LinearRgba::rgb(2.2, 1.5, 0.2),
        ..default()
    });

    // =========================================================================
    // 1. AZ-5 Not-Aus-Pult im Schlachthaus + Cherenkov-Strahl & Lichter
    // =========================================================================
    commands
        .spawn((
            Name::new("AZ-5 Not-Aus-Pult"),
            RtFigurProxy {
                teile: vec![
                    RtProxyBox {
                        offset: Vec3::new(0.0, 0.56, 0.0),
                        half_extents: Vec3::new(0.32, 0.56, 0.28),
                        farbe: stahl_dunkel_c.to_linear(),
                        roughness: 0.35,
                        metallic: 0.75,
                        emissive: 0.0,
                    },
                    RtProxyBox {
                        offset: Vec3::new(0.0, 1.18, 0.0),
                        half_extents: Vec3::new(0.10, 0.06, 0.10),
                        farbe: knopf_rot_c.to_linear(),
                        roughness: 0.25,
                        metallic: 0.0,
                        emissive: 3.5,
                    },
                ],
            },
            Transform::from_translation(AZ5_PULT_POS),
            Visibility::default(),
        ))
        .with_children(|p| {
            // Standfuss + Warnkragen
            p.spawn((
                Mesh3d(quader.clone()),
                MeshMaterial3d(stahl_dunkel.clone()),
                Transform::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(0.62, 1.04, 0.52)),
            ));
            p.spawn((
                Mesh3d(quader.clone()),
                MeshMaterial3d(warn_gelb.clone()),
                Transform::from_xyz(0.0, 1.05, 0.0).with_scale(Vec3::new(0.68, 0.08, 0.58)),
            ));
            // Dosimeter-Anzeige
            p.spawn((
                Mesh3d(quader.clone()),
                MeshMaterial3d(screen_gruen),
                Transform::from_xyz(-0.18, 1.11, -0.10).with_scale(Vec3::new(0.18, 0.04, 0.14)),
            ));
            // AZ-5 Pilztaster (bewegt sich beim Druecken nach unten)
            p.spawn((
                Az5Knopf { basis_y: 1.15 },
                Mesh3d(zylinder.clone()),
                MeshMaterial3d(knopf_rot),
                Transform::from_xyz(0.08, 1.15, 0.04).with_scale(Vec3::new(0.18, 0.10, 0.18)),
            ));
        });

    // Cherenkov-Strahl ueber dem Schlachthaus-Schlot (startet unsichtbar / skaliert auf 0)
    commands.spawn((
        Name::new("AZ-5 Cherenkov-Strahl"),
        Az5Strahl,
        RtFigurProxy {
            teile: vec![RtProxyBox {
                offset: Vec3::new(0.0, 0.5, 0.0),
                half_extents: Vec3::new(0.42, 0.5, 0.42),
                farbe: cherenkov_c.to_linear(),
                roughness: 0.15,
                metallic: 0.0,
                emissive: 14.0,
            }],
        },
        Mesh3d(zylinder.clone()),
        MeshMaterial3d(cherenkov_mat),
        Transform::from_translation(AZ5_SCHLOT_POS).with_scale(Vec3::ZERO),
        Visibility::Hidden,
    ));

    commands.spawn((
        Az5Licht { ist_dach: false },
        PointLight {
            color: cherenkov_c,
            intensity: 0.0,
            range: 34.0,
            ..default()
        },
        Transform::from_xyz(8.0, 3.8, -23.2),
    ));
    commands.spawn((
        Az5Licht { ist_dach: true },
        PointLight {
            color: cherenkov_c,
            intensity: 0.0,
            range: 75.0,
            ..default()
        },
        Transform::from_xyz(AZ5_SCHLOT_POS.x, 12.5, AZ5_SCHLOT_POS.z),
    ));

    // =========================================================================
    // 2. Hof-Fussballtor auf der linken Wiese (oeffnet nach +X zum Ball!)
    // =========================================================================
    commands
        .spawn((
            Name::new("Hof-Fussballtor"),
            RtFigurProxy {
                teile: vec![
                    RtProxyBox {
                        offset: Vec3::new(0.0, 0.90, -1.60),
                        half_extents: Vec3::new(0.06, 0.90, 0.06),
                        farbe: weiss_c.to_linear(),
                        roughness: 0.35,
                        metallic: 0.2,
                        emissive: 0.0,
                    },
                    RtProxyBox {
                        offset: Vec3::new(0.0, 0.90, 1.60),
                        half_extents: Vec3::new(0.06, 0.90, 0.06),
                        farbe: weiss_c.to_linear(),
                        roughness: 0.35,
                        metallic: 0.2,
                        emissive: 0.0,
                    },
                    RtProxyBox {
                        offset: Vec3::new(0.0, 1.80, 0.0),
                        half_extents: Vec3::new(0.06, 0.06, 1.66),
                        farbe: orange_c.to_linear(),
                        roughness: 0.4,
                        metallic: 0.1,
                        emissive: 0.0,
                    },
                ],
            },
            Transform::from_translation(TOR_POS),
            Visibility::default(),
        ))
        .with_children(|p| {
            // Linker & rechter Pfosten + Latte + Netz-Rahmen
            for sz in [-1.60_f32, 1.60] {
                p.spawn((
                    Mesh3d(zylinder.clone()),
                    MeshMaterial3d(tor_weiss.clone()),
                    Transform::from_xyz(0.0, 0.90, sz).with_scale(Vec3::new(0.11, 1.80, 0.11)),
                ));
                p.spawn((
                    Mesh3d(quader.clone()),
                    MeshMaterial3d(tor_weiss.clone()),
                    Transform::from_xyz(-0.55, 0.05, sz).with_scale(Vec3::new(1.10, 0.08, 0.08)),
                ));
                p.spawn((
                    Mesh3d(quader.clone()),
                    MeshMaterial3d(tor_weiss.clone()),
                    Transform::from_xyz(-0.55, 0.90, sz)
                        .with_rotation(Quat::from_rotation_z(-0.54))
                        .with_scale(Vec3::new(0.07, 1.98, 0.07)),
                ));
            }
            p.spawn((
                Mesh3d(zylinder.clone()),
                MeshMaterial3d(tor_orange.clone()),
                Transform::from_xyz(0.0, 1.80, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.11, 3.30, 0.11)),
            ));
            // Feine Netzstreben hinten
            for ni in -3..=3 {
                let nz = ni as f32 * 0.45;
                p.spawn((
                    Mesh3d(quader.clone()),
                    MeshMaterial3d(tor_weiss.clone()),
                    Transform::from_xyz(-0.55, 0.90, nz)
                        .with_rotation(Quat::from_rotation_z(-0.54))
                        .with_scale(Vec3::new(0.025, 1.95, 0.025)),
                ));
            }
        });

    // =========================================================================
    // 3. Hof-Trampolin auf der rechten Wiese
    // =========================================================================
    commands
        .spawn((
            Name::new("Hof-Trampolin"),
            RtFigurProxy {
                teile: vec![RtProxyBox {
                    offset: Vec3::new(0.0, 0.36, 0.0),
                    half_extents: Vec3::new(1.38, 0.08, 1.38),
                    farbe: trampolin_blau_c.to_linear(),
                    roughness: 0.60,
                    metallic: 0.0,
                    emissive: 0.0,
                }],
            },
            Transform::from_translation(TRAMPOLIN_POS),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(zylinder.clone()),
                MeshMaterial3d(tor_orange.clone()),
                Transform::from_xyz(0.0, 0.38, 0.0).with_scale(Vec3::new(2.90, 0.10, 2.90)),
            ));
            p.spawn((
                Mesh3d(zylinder.clone()),
                MeshMaterial3d(trampolin_blau),
                Transform::from_xyz(0.0, 0.40, 0.0).with_scale(Vec3::new(2.38, 0.09, 2.38)),
            ));
            for li in 0..6 {
                let a = li as f32 * std::f32::consts::TAU / 6.0;
                p.spawn((
                    Mesh3d(zylinder.clone()),
                    MeshMaterial3d(stahl_dunkel.clone()),
                    Transform::from_xyz(a.cos() * 1.28, 0.18, a.sin() * 1.28)
                        .with_scale(Vec3::new(0.09, 0.36, 0.09)),
                ));
            }
        });

    // =========================================================================
    // 4. Fuenf sammelbare Goldene Kapustochkas
    // =========================================================================
    let gold_plaetze = [
        Vec3::new(0.0, 1.35, 19.2),
        Vec3::new(-19.0, 0.95, 16.5),
        Vec3::new(11.0, 1.05, -9.8),
        Vec3::new(-11.0, 1.55, -26.2),
        Vec3::new(12.5, 1.10, -25.8),
    ];
    for (idx, pos) in gold_plaetze.iter().enumerate() {
        commands
            .spawn((
                Name::new(format!("Goldener Kapustochka {}", idx + 1)),
                GoldenerKohl {
                    basis_y: pos.y,
                    phase: idx as f32 * 1.25,
                },
                RtFigurProxy {
                    teile: vec![RtProxyBox {
                        offset: Vec3::ZERO,
                        half_extents: Vec3::splat(0.24),
                        farbe: gold_c.to_linear(),
                        roughness: 0.18,
                        metallic: 0.85,
                        emissive: 2.2,
                    }],
                },
                Transform::from_translation(*pos),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(kugel.clone()),
                    MeshMaterial3d(gold_mat.clone()),
                    Transform::from_scale(Vec3::splat(0.46)),
                ));
                for bi in 0..4 {
                    let a = bi as f32 * std::f32::consts::FRAC_PI_2;
                    p.spawn((
                        Mesh3d(kugel.clone()),
                        MeshMaterial3d(gold_mat.clone()),
                        Transform::from_xyz(a.cos() * 0.16, 0.04, a.sin() * 0.16)
                            .with_scale(Vec3::new(0.22, 0.34, 0.16)),
                    ));
                }
            });
    }
}

fn az5_event_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
    zeit: Res<Time>,
    tasten: Res<ButtonInput<KeyCode>>,
    fotomodus: Res<FotomodusStatus>,
    mut az5: ResMut<Az5Zustand>,
    mut knopf_q: Query<
        &mut Transform,
        (
            With<Az5Knopf>,
            Without<Az5Strahl>,
            Without<GoldenerKohl>,
            Without<PhysikProp>,
            Without<SchlagbaresTier>,
            Without<Az5Partikel>,
        ),
    >,
    mut strahl_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<Az5Strahl>,
            Without<Az5Knopf>,
            Without<GoldenerKohl>,
            Without<PhysikProp>,
            Without<SchlagbaresTier>,
            Without<Az5Partikel>,
        ),
    >,
    mut licht_q: Query<(&Az5Licht, &mut PointLight)>,
    mut props_q: Query<
        (&mut PhysikProp, &mut Transform),
        (
            Without<Az5Knopf>,
            Without<Az5Strahl>,
            Without<GoldenerKohl>,
            Without<SchlagbaresTier>,
            Without<Az5Partikel>,
        ),
    >,
    mut tiere_q: Query<
        (&mut SchlagbaresTier, &mut Transform),
        (
            Without<Az5Knopf>,
            Without<Az5Strahl>,
            Without<GoldenerKohl>,
            Without<PhysikProp>,
            Without<Az5Partikel>,
        ),
    >,
    mut partikel_cooldown: Local<f32>,
) {
    let dt = zeit.delta_secs().min(0.05);
    let t = zeit.elapsed_secs();

    if !fotomodus.aktiv && tasten.just_pressed(KeyCode::F5) {
        az5.ausloesen();
    }
    az5.fortschreiten(dt);

    // 1. AZ-5 Knopf, Cherenkov-Strahl, Lichter, Partikel & Druckwelle
    for mut tf in &mut knopf_q {
        let down = if az5.aktiv { 0.048 } else { 0.0 };
        tf.translation.y = Az5Knopf { basis_y: 1.15 }.basis_y - down;
    }

    let (strahl_vis, strahl_radius, strahl_hoehe, licht_faktor) = if az5.aktiv {
        if az5.timer < 3.0 {
            (Visibility::Hidden, 0.0, 0.0, (az5.timer / 3.0) * 0.28)
        } else if az5.timer < 11.0 {
            let p = ((az5.timer - 3.0) / 8.0).clamp(0.0, 1.0);
            let h = 44.0 * (p * std::f32::consts::PI).sin().max(0.20);
            let r = 0.72 + (t * 24.0).sin() * 0.14;
            (Visibility::Visible, r, h, 1.0)
        } else {
            let p = ((az5.timer - 11.0) / (AZ5_DAUER - 11.0)).clamp(0.0, 1.0);
            let h = 14.0 * (1.0 - p);
            let r = 0.55 * (1.0 - p);
            (
                if p > 0.92 {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                },
                r,
                h,
                1.0 - p,
            )
        }
    } else {
        (Visibility::Hidden, 0.0, 0.0, 0.0)
    };

    for (mut tf, mut vis) in &mut strahl_q {
        *vis = strahl_vis;
        if strahl_hoehe > 0.05 {
            tf.translation = Vec3::new(
                AZ5_SCHLOT_POS.x,
                AZ5_SCHLOT_POS.y + strahl_hoehe * 0.5,
                AZ5_SCHLOT_POS.z,
            );
            tf.scale = Vec3::new(strahl_radius, strahl_hoehe, strahl_radius);
        } else {
            tf.scale = Vec3::ZERO;
        }
    }

    for (licht_info, mut light) in &mut licht_q {
        let base = if licht_info.ist_dach {
            420_000.0
        } else {
            210_000.0
        };
        let flackern = 0.85 + (t * 21.0).sin() * 0.15;
        light.intensity = base * licht_faktor * flackern;
    }

    if az5.aktiv && az5.timer >= 3.0 && !az5.schockwelle_ausgeloest {
        az5.schockwelle_ausgeloest = true;
        for (mut prop, tf) in &mut props_q {
            let dir = (tf.translation - AZ5_PULT_POS).normalize_or(Vec3::Z);
            prop.vel += Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero() * 9.5 + Vec3::Y * 6.5;
        }
        for (mut tier, tf) in &mut tiere_q {
            let dir = (tf.translation - AZ5_PULT_POS).normalize_or(Vec3::Z);
            tier.treffer_timer = 1.90;
            tier.vel = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero() * 7.2 + Vec3::Y * 5.8;
            tier.ang_vel = 13.0;
            tier.squash = 0.35;
        }
    }

    if az5.aktiv && az5.timer >= 3.0 && az5.timer < 12.0 {
        *partikel_cooldown -= dt;
        if *partikel_cooldown <= 0.0 {
            *partikel_cooldown = 0.14;
            let p_mesh = meshes.add(Cuboid::new(0.18, 0.18, 0.18));
            let p_mat = materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(90, 224, 255),
                emissive: LinearRgba::rgb(2.0, 8.0, 14.0),
                ..default()
            });
            for k in 0..3 {
                let a = t * 5.2 + k as f32 * 2.1;
                commands.spawn((
                    Az5Partikel {
                        timer: 1.25,
                        max_timer: 1.25,
                        vel: Vec3::new(a.cos() * 2.4, 7.5 + k as f32 * 1.4, a.sin() * 2.4),
                    },
                    Mesh3d(p_mesh.clone()),
                    MeshMaterial3d(p_mat.clone()),
                    Transform::from_translation(AZ5_SCHLOT_POS + Vec3::Y * 0.8),
                ));
            }
        }
    }
}

fn hof_extras_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
    zeit: Res<Time>,
    mut az5: ResMut<Az5Zustand>,
    mut spieler: ResMut<SpielerZustand>,
    mut feedback: ResMut<SchlagFeedback>,
    mut interaktion: ResMut<InteraktionsStatus>,
    cam_q: Query<
        &Transform,
        (
            With<SpielKamera>,
            Without<GoldenerKohl>,
            Without<PhysikProp>,
            Without<Az5Partikel>,
        ),
    >,
    mut props_q: Query<
        (&mut PhysikProp, &mut Transform),
        (Without<GoldenerKohl>, Without<SpielKamera>, Without<Az5Partikel>),
    >,
    mut kohl_q: Query<
        (Entity, &GoldenerKohl, &mut Transform),
        (Without<PhysikProp>, Without<SpielKamera>, Without<Az5Partikel>),
    >,
) {
    let dt = zeit.delta_secs().min(0.05);
    let t = zeit.elapsed_secs();

    // 2. Hof-Fussballtor Erkennung
    if az5.tor_cooldown <= 0.0 {
        for (mut prop, mut tf) in &mut props_q {
            let p = tf.translation;
            if p.x <= TOR_POS.x + 0.35
                && p.x >= TOR_POS.x - 1.25
                && p.z >= TOR_POS.z - 1.55
                && p.z <= TOR_POS.z + 1.55
                && p.y <= 1.85
            {
                az5.tore += 1;
                az5.tor_cooldown = 2.5;
                interaktion.chime_zaehler = interaktion.chime_zaehler.wrapping_add(1);
                prop.vel = Vec3::new(5.5, 4.2, (p.z - TOR_POS.z) * 1.2);
                tf.translation.x = TOR_POS.x + 0.45;
                az5.meldung = Some((
                    format!("TOR!! {} landet im Hof-Tor! (Stand: {})", prop.name, az5.tore),
                    3.0,
                ));
                let gold_spark_mesh = meshes.add(Cuboid::new(0.14, 0.14, 0.14));
                let gold_spark_mat = materialien.add(StandardMaterial {
                    base_color: Color::srgb_u8(255, 206, 56),
                    emissive: LinearRgba::rgb(6.0, 4.0, 0.5),
                    ..default()
                });
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::TAU / 8.0;
                    commands.spawn((
                        Az5Partikel {
                            timer: 0.9,
                            max_timer: 0.9,
                            vel: Vec3::new(a.cos() * 2.8, 3.8, a.sin() * 2.8),
                        },
                        Mesh3d(gold_spark_mesh.clone()),
                        MeshMaterial3d(gold_spark_mat.clone()),
                        Transform::from_translation(TOR_POS + Vec3::Y * 1.8),
                    ));
                }
                break;
            }
        }
    }

    // 3. Hof-Trampolin (Spieler & Props!)
    for (mut prop, mut tf) in &mut props_q {
        let d_xz = Vec2::new(
            tf.translation.x - TRAMPOLIN_POS.x,
            tf.translation.z - TRAMPOLIN_POS.z,
        )
        .length();
        if d_xz < 1.38 && tf.translation.y < 0.95 && prop.vel.y <= 0.8 {
            prop.vel.y = 10.6;
            tf.translation.y = 0.96;
            feedback.bonk_zaehler = feedback.bonk_zaehler.wrapping_add(1);
        }
    }

    if let Ok(cam_tf) = cam_q.single() {
        let cam_pos = cam_tf.translation;

        if !spieler.flug_modus && az5.trampolin_cooldown <= 0.0 {
            let d_xz = Vec2::new(cam_pos.x - TRAMPOLIN_POS.x, cam_pos.z - TRAMPOLIN_POS.z).length();
            if d_xz < 1.35 && cam_pos.y < 2.45 {
                spieler.vert_vel = 12.8;
                spieler.am_boden = false;
                az5.trampolin_cooldown = 0.55;
                feedback.bonk_zaehler = feedback.bonk_zaehler.wrapping_add(1);
                if !az5.aktiv && az5.meldung.is_none() {
                    az5.meldung = Some(("*BOING!* Hof-Trampolin Super-Sprung!".to_owned(), 1.8));
                }
            }
        }

        // 4. Goldene Kapustochkas rotieren & aufsammeln
        for (ent, gk, mut tf) in &mut kohl_q {
            tf.translation.y = gk.basis_y + (t * 2.6 + gk.phase).sin() * 0.14;
            tf.rotate_y(dt * 1.9);

            if (cam_pos - tf.translation).length() < 1.55 {
                commands.entity(ent).despawn();
                az5.gold_kohl_gesammelt += 1;
                interaktion.chime_zaehler = interaktion.chime_zaehler.wrapping_add(1);
                let msg = if az5.gold_kohl_gesammelt >= az5.gold_kohl_gesamt {
                    "ALLE 5 GOLDENEN KAPUSTOCHKAS GEFUNDEN! Patrick ist stolz!".to_owned()
                } else {
                    format!(
                        "Goldener Kapustochka gefunden! ({}/{})",
                        az5.gold_kohl_gesammelt, az5.gold_kohl_gesamt
                    )
                };
                az5.meldung = Some((msg, 3.2));
                let spark_mesh = meshes.add(Cuboid::new(0.12, 0.12, 0.12));
                let spark_mat = materialien.add(StandardMaterial {
                    base_color: Color::srgb_u8(255, 218, 72),
                    emissive: LinearRgba::rgb(6.5, 4.5, 0.5),
                    ..default()
                });
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::TAU / 8.0;
                    commands.spawn((
                        Az5Partikel {
                            timer: 0.85,
                            max_timer: 0.85,
                            vel: Vec3::new(a.cos() * 2.6, 3.2, a.sin() * 2.6),
                        },
                        Mesh3d(spark_mesh.clone()),
                        MeshMaterial3d(spark_mat.clone()),
                        Transform::from_translation(tf.translation),
                    ));
                }
            }
        }
    }
}

fn az5_partikel_animieren(
    mut commands: Commands,
    zeit: Res<Time>,
    mut q: Query<(Entity, &mut Az5Partikel, &mut Transform)>,
) {
    let dt = zeit.delta_secs().min(0.05);
    for (ent, mut part, mut tf) in &mut q {
        part.timer -= dt;
        if part.timer <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        part.vel.y -= 6.5 * dt;
        tf.translation += part.vel * dt;
        tf.rotate_y(dt * 8.0);
        tf.rotate_x(dt * 6.0);
        let s = (part.timer / part.max_timer).clamp(0.1, 1.0);
        tf.scale = Vec3::splat(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_az5_sequenz_und_abkuehlung() {
        let mut st = Az5Zustand::default();
        assert!(!st.aktiv);
        assert!((st.roentgen - 3.6).abs() < 1e-4);

        st.ausloesen();
        assert!(st.aktiv);
        assert_eq!(st.ausloesungen, 1);
        assert_eq!(st.alarm_zaehler, 1);

        // Nach 6.5 Sekunden mitten im Cherenkov-Peak
        for _ in 0..65 {
            st.fortschreiten(0.1);
        }
        assert!(st.aktiv);
        assert!(st.roentgen > 1_000.0);
        assert!(st.shake_intensitaet > 0.05);

        // Nach insgesamt 19 Sekunden komplett abgeklungen
        for _ in 0..125 {
            st.fortschreiten(0.1);
        }
        assert!(!st.aktiv);
        assert!((st.roentgen - 3.6).abs() < 1e-4);
        assert!(st.shake_intensitaet.abs() < 1e-6);
    }
}
