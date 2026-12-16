use bevy::prelude::*;

use crate::{
    animationen::{NpcAtmen, NpcGlied, NpcKopf, PflegerPatrouille},
    texturen::PbrMaterialBibliothek,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TierArt {
    Hund,
    Katze,
    Schwein,
    Schaf,
    Kaninchen,
}

impl TierArt {
    pub fn aus_name_hash(hash: i32) -> Self {
        match hash.unsigned_abs() % 5 {
            0 => Self::Hund,
            1 => Self::Katze,
            2 => Self::Schwein,
            3 => Self::Schaf,
            _ => Self::Kaninchen,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Hund => "Hund",
            Self::Katze => "Katze",
            Self::Schwein => "Schwein",
            Self::Schaf => "Schaf",
            Self::Kaninchen => "Kaninchen",
        }
    }
}

pub struct TierTeileMeshes {
    pub kapsel: Handle<Mesh>,
    pub zylinder: Handle<Mesh>,
    pub kugel: Handle<Mesh>,
    pub quader: Handle<Mesh>,
    pub auge_mat: Handle<StandardMaterial>,
    pub schnauze_rosa_mat: Handle<StandardMaterial>,
    pub halsband_mat: Handle<StandardMaterial>,
}

impl TierTeileMeshes {
    pub fn neu(
        meshes: &mut Assets<Mesh>,
        materialien: &mut Assets<StandardMaterial>,
    ) -> Self {
        Self {
            kapsel: meshes.add(Capsule3d::new(0.5, 1.0)),
            zylinder: meshes.add(Cylinder::new(0.5, 1.0)),
            kugel: meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
            quader: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
            auge_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(20, 18, 18),
                perceptual_roughness: 0.10,
                reflectance: 0.90,
                ..default()
            }),
            schnauze_rosa_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(228, 148, 144),
                perceptual_roughness: 0.55,
                ..default()
            }),
            halsband_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(232, 118, 42),
                perceptual_roughness: 0.45,
                ..default()
            }),
        }
    }
}

/// Spawnt anatomisch differenzierte Kinder-Entities fuer ein Tier (Hund, Katze,
/// Schwein, Schaf oder Kaninchen) auf einem beliebigen Root-Entity.
pub fn spawne_tier_anatomie(
    parent: &mut ChildSpawnerCommands,
    art: TierArt,
    tier_mat: &Handle<StandardMaterial>,
    teile: &TierTeileMeshes,
    schwanz_komponente: Option<f32>,
) {
    match art {
        TierArt::Hund => {
            // Rumpf
            parent.spawn((
                Mesh3d(teile.kapsel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.46, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.46, 0.52, 0.46)),
            ));
            // 4 Beine
            for (lx, lz) in [(-0.14, 0.25), (0.14, 0.25), (-0.14, -0.25), (0.14, -0.25)] {
                parent.spawn((
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(lx, 0.16, lz).with_scale(Vec3::new(0.12, 0.32, 0.12)),
                ));
            }
            // Halsband + Kopf + Schnauze + Nase
            parent.spawn((
                Mesh3d(teile.zylinder.clone()),
                MeshMaterial3d(teile.halsband_mat.clone()),
                Transform::from_xyz(0.0, 0.64, 0.28)
                    .with_rotation(Quat::from_rotation_x(0.45))
                    .with_scale(Vec3::new(0.30, 0.08, 0.30)),
            ));
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.80, 0.36).with_scale(Vec3::splat(0.40)),
            ));
            parent.spawn((
                Mesh3d(teile.quader.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.74, 0.54).with_scale(Vec3::new(0.16, 0.13, 0.18)),
            ));
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(teile.auge_mat.clone()),
                Transform::from_xyz(0.0, 0.78, 0.64).with_scale(Vec3::splat(0.075)),
            ));
            for sx in [-0.13, 0.13] {
                parent.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(sx, 1.00, 0.34)
                        .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.20))
                        .with_scale(Vec3::new(0.09, 0.18, 0.06)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(sx * 0.7, 0.85, 0.53).with_scale(Vec3::splat(0.06)),
                ));
            }
            spawne_schwanz(
                parent,
                teile,
                tier_mat,
                Vec3::new(0.0, 0.56, -0.46),
                Vec3::new(0.08, 0.26, 0.08),
                schwanz_komponente,
            );
        }
        TierArt::Katze => {
            // Schlanker Katzenkoerper
            parent.spawn((
                Mesh3d(teile.kapsel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.32, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.30, 0.42, 0.28)),
            ));
            for (lx, lz) in [(-0.09, 0.20), (0.09, 0.20), (-0.09, -0.20), (0.09, -0.20)] {
                parent.spawn((
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(lx, 0.12, lz).with_scale(Vec3::new(0.08, 0.24, 0.08)),
                ));
            }
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.54, 0.30).with_scale(Vec3::splat(0.29)),
            ));
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(teile.schnauze_rosa_mat.clone()),
                Transform::from_xyz(0.0, 0.50, 0.44).with_scale(Vec3::splat(0.05)),
            ));
            for sx in [-0.09, 0.09] {
                parent.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(sx, 0.69, 0.29)
                        .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.15))
                        .with_scale(Vec3::new(0.07, 0.13, 0.04)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(sx * 0.72, 0.57, 0.42).with_scale(Vec3::splat(0.05)),
                ));
            }
            spawne_schwanz(
                parent,
                teile,
                tier_mat,
                Vec3::new(0.0, 0.46, -0.36),
                Vec3::new(0.055, 0.34, 0.055),
                schwanz_komponente,
            );
        }
        TierArt::Schwein => {
            // Kraeftiges Schwein (kompakter Rumpf + Steckdosenschnauze + Ringelschwanz)
            parent.spawn((
                Mesh3d(teile.kapsel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.44, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.56, 0.52, 0.54)),
            ));
            for (lx, lz) in [(-0.17, 0.25), (0.17, 0.25), (-0.17, -0.25), (0.17, -0.25)] {
                parent.spawn((
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(lx, 0.14, lz).with_scale(Vec3::new(0.13, 0.28, 0.13)),
                ));
            }
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.56, 0.44).with_scale(Vec3::new(0.42, 0.38, 0.40)),
            ));
            parent.spawn((
                Mesh3d(teile.zylinder.clone()),
                MeshMaterial3d(teile.schnauze_rosa_mat.clone()),
                Transform::from_xyz(0.0, 0.52, 0.64)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.18, 0.12, 0.16)),
            ));
            for sx in [-0.14, 0.14] {
                parent.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(sx, 0.75, 0.43)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.55, 0.0, -sx.signum() * 0.25))
                        .with_scale(Vec3::new(0.11, 0.16, 0.04)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(sx * 0.72, 0.62, 0.58).with_scale(Vec3::splat(0.055)),
                ));
            }
            spawne_schwanz(
                parent,
                teile,
                tier_mat,
                Vec3::new(0.0, 0.52, -0.50),
                Vec3::new(0.06, 0.14, 0.06),
                schwanz_komponente,
            );
        }
        TierArt::Schaf => {
            // Wolliges Schaf (bauschiger Koerper + schmaler Kopf)
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(0.62, 0.54, 0.86)),
            ));
            for (lx, lz) in [(-0.16, 0.24), (0.16, 0.24), (-0.16, -0.24), (0.16, -0.24)] {
                parent.spawn((
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(lx, 0.16, lz).with_scale(Vec3::new(0.09, 0.32, 0.09)),
                ));
            }
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(teile.auge_mat.clone()),
                Transform::from_xyz(0.0, 0.68, 0.46).with_scale(Vec3::new(0.28, 0.28, 0.34)),
            ));
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.80, 0.40).with_scale(Vec3::new(0.26, 0.14, 0.24)),
            ));
            for sx in [-0.15, 0.15] {
                parent.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(sx, 0.70, 0.42)
                        .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.55))
                        .with_scale(Vec3::new(0.06, 0.14, 0.05)),
                ));
            }
        }
        TierArt::Kaninchen => {
            // Kompaktes Kaninchen mit langen Löffel-Ohren & Puschelschwanz
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.24, 0.0).with_scale(Vec3::new(0.30, 0.28, 0.42)),
            ));
            for (lx, lz) in [(-0.10, -0.12), (0.10, -0.12)] {
                parent.spawn((
                    Mesh3d(teile.kapsel.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(lx, 0.12, lz)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.11, 0.14, 0.11)),
                ));
            }
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.38, 0.22).with_scale(Vec3::splat(0.22)),
            ));
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(teile.schnauze_rosa_mat.clone()),
                Transform::from_xyz(0.0, 0.36, 0.33).with_scale(Vec3::splat(0.045)),
            ));
            for sx in [-0.06, 0.06] {
                parent.spawn((
                    Mesh3d(teile.kapsel.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(sx, 0.60, 0.18)
                        .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.12))
                        .with_scale(Vec3::new(0.06, 0.18, 0.04)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(sx * 1.1, 0.41, 0.30).with_scale(Vec3::splat(0.04)),
                ));
            }
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.24, -0.23).with_scale(Vec3::splat(0.11)),
            ));
        }
    }
}

fn spawne_schwanz(
    parent: &mut ChildSpawnerCommands,
    teile: &TierTeileMeshes,
    tier_mat: &Handle<StandardMaterial>,
    pos: Vec3,
    scale: Vec3,
    phase: Option<f32>,
) {
    let mut ec = parent.spawn((
        Mesh3d(teile.kapsel.clone()),
        MeshMaterial3d(tier_mat.clone()),
        Transform::from_translation(pos)
            .with_rotation(Quat::from_rotation_x(0.65))
            .with_scale(scale),
    ));
    if let Some(ph) = phase {
        ec.insert(crate::animationen::TierSchwanzMarker { phase: ph });
    }
}

pub struct FigurenPlugin;

impl Plugin for FigurenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, figuren_und_ambiente_spawnen);
    }
}

fn spawne_mensch(
    commands: &mut Commands,
    teile: &TierTeileMeshes,
    name: &str,
    pos: Vec3,
    yaw: f32,
    oberteil_mat: Handle<StandardMaterial>,
    hose_mat: Handle<StandardMaterial>,
    haut_mat: Handle<StandardMaterial>,
    haar_mat: Handle<StandardMaterial>,
    schuh_mat: Handle<StandardMaterial>,
    patrouille: Option<(f32, f32, f32)>,
    sitzt: bool,
    phase: f32,
) {
    let mut root = commands.spawn((
        Name::new(name.to_owned()),
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
        Visibility::default(),
    ));
    if let Some((x_min, x_max, tempo)) = patrouille {
        root.insert(PflegerPatrouille {
            x_min,
            x_max,
            z: pos.z,
            tempo,
            richtung: 1.0,
        });
    } else if !sitzt {
        root.insert(NpcAtmen {
            basis_y: pos.y,
            phase,
        });
    }

    let ist_patrouille = patrouille.is_some();
    let hueft_y = if sitzt { 0.56 } else { 0.88 };

    root.with_children(|p| {
        // Beine & Schuhe
        for seite in [-1.0_f32, 1.0_f32] {
            let bx = seite * 0.11;
            if sitzt {
                // Oberschenkel horizontal + Unterschenkel senkrecht
                p.spawn((
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(hose_mat.clone()),
                    Transform::from_xyz(bx, 0.52, 0.18)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.14, 0.42, 0.14)),
                ));
                p.spawn((
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(hose_mat.clone()),
                    Transform::from_xyz(bx, 0.28, 0.36).with_scale(Vec3::new(0.13, 0.46, 0.13)),
                ));
                p.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(schuh_mat.clone()),
                    Transform::from_xyz(bx, 0.05, 0.41).with_scale(Vec3::new(0.12, 0.09, 0.24)),
                ));
            } else {
                p.spawn((
                    NpcGlied {
                        seite,
                        ist_arm: false,
                        ist_patrouille,
                        basis_y: 0.44,
                    },
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(hose_mat.clone()),
                    Transform::from_xyz(bx, 0.44, 0.0).with_scale(Vec3::new(0.14, 0.84, 0.14)),
                ));
                p.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(schuh_mat.clone()),
                    Transform::from_xyz(bx, 0.045, 0.04).with_scale(Vec3::new(0.13, 0.09, 0.25)),
                ));
            }
        }

        // Oberkoerper / Kittel / Schuerze
        p.spawn((
            Mesh3d(teile.kapsel.clone()),
            MeshMaterial3d(oberteil_mat.clone()),
            Transform::from_xyz(0.0, hueft_y + 0.30, 0.0).with_scale(Vec3::new(0.42, 0.56, 0.24)),
        ));

        // Arme + Haende
        for seite in [-1.0_f32, 1.0_f32] {
            let ax = seite * 0.27;
            p.spawn((
                NpcGlied {
                    seite: -seite,
                    ist_arm: true,
                    ist_patrouille,
                    basis_y: hueft_y + 0.28,
                },
                Mesh3d(teile.zylinder.clone()),
                MeshMaterial3d(oberteil_mat.clone()),
                Transform::from_xyz(ax, hueft_y + 0.28, 0.0)
                    .with_scale(Vec3::new(0.10, 0.52, 0.10)),
            ));
            p.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(haut_mat.clone()),
                Transform::from_xyz(ax, hueft_y + 0.01, 0.02).with_scale(Vec3::splat(0.09)),
            ));
        }

        // Hals + animierter Kopf mit Haaren & Augen
        p.spawn((
            Mesh3d(teile.zylinder.clone()),
            MeshMaterial3d(haut_mat.clone()),
            Transform::from_xyz(0.0, hueft_y + 0.62, 0.0).with_scale(Vec3::new(0.10, 0.12, 0.10)),
        ));
        p.spawn((
            NpcKopf {
                phase,
                max_winkel: if ist_patrouille { 0.18 } else { 0.35 },
            },
            Transform::from_xyz(0.0, hueft_y + 0.77, 0.0),
            Visibility::default(),
        ))
        .with_children(|k| {
            k.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(haut_mat.clone()),
                Transform::from_scale(Vec3::new(0.22, 0.25, 0.23)),
            ));
            k.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(haar_mat.clone()),
                Transform::from_xyz(0.0, 0.05, -0.03).with_scale(Vec3::new(0.235, 0.21, 0.24)),
            ));
            for ex in [-0.045, 0.045] {
                k.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(ex, 0.02, 0.105).with_scale(Vec3::splat(0.026)),
                ));
            }
        });
    });
}

fn figuren_und_ambiente_spawnen(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
    bib: Res<PbrMaterialBibliothek>,
) {
    let teile = TierTeileMeshes::neu(&mut meshes, &mut materialien);

    let haut_hell = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(232, 186, 152),
        perceptual_roughness: 0.62,
        ..default()
    });
    let haut_mittel = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(198, 146, 108),
        perceptual_roughness: 0.62,
        ..default()
    });
    let haar_dunkel = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(46, 34, 28),
        perceptual_roughness: 0.75,
        ..default()
    });
    let haar_kupfer = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(156, 76, 38),
        perceptual_roughness: 0.68,
        ..default()
    });
    let kittel_weiss = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(248, 244, 236),
        perceptual_roughness: 0.72,
        ..default()
    });
    let hemd_orange = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(224, 122, 46),
        perceptual_roughness: 0.78,
        ..default()
    });
    let jacke_beige = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(210, 178, 134),
        perceptual_roughness: 0.80,
        ..default()
    });
    let schuerze_dunkel = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(46, 52, 60),
        perceptual_roughness: 0.42,
        ..default()
    });
    let hose_dunkel = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(54, 52, 56),
        perceptual_roughness: 0.82,
        ..default()
    });
    let schuh_mat = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(36, 30, 28),
        perceptual_roughness: 0.45,
        ..default()
    });

    // 1. Tieraerztin im Behandlungszimmer neben dem OP-Tisch
    spawne_mensch(
        &mut commands,
        &teile,
        "Tieraerztin",
        Vec3::new(-2.85, 0.13, -14.6),
        -std::f32::consts::FRAC_PI_2,
        kittel_weiss.clone(),
        hose_dunkel.clone(),
        haut_hell.clone(),
        haar_kupfer.clone(),
        schuh_mat.clone(),
        None,
        false,
        0.4,
    );

    // 2. Empfangsmitarbeiter hinter der Rezeption
    spawne_mensch(
        &mut commands,
        &teile,
        "Empfangsmitarbeiter",
        Vec3::new(-5.4, 0.13, -8.55),
        0.15,
        hemd_orange.clone(),
        hose_dunkel.clone(),
        haut_mittel.clone(),
        haar_dunkel.clone(),
        schuh_mat.clone(),
        None,
        false,
        1.7,
    );

    // 3. Besucher sitzend auf der Wartebank
    spawne_mensch(
        &mut commands,
        &teile,
        "Besucher",
        Vec3::new(3.8, 0.13, -8.35),
        0.0,
        jacke_beige.clone(),
        hose_dunkel.clone(),
        haut_hell.clone(),
        haar_dunkel.clone(),
        schuh_mat.clone(),
        None,
        true,
        2.5,
    );

    // 4. Patrouillierender Tierpfleger entlang der Zwingerpromenade
    spawne_mensch(
        &mut commands,
        &teile,
        "Tierpfleger",
        Vec3::new(-8.0, 0.05, 4.4),
        std::f32::consts::FRAC_PI_2,
        hemd_orange,
        hose_dunkel.clone(),
        haut_mittel,
        haar_dunkel.clone(),
        schuh_mat.clone(),
        Some((-13.5, 13.5, 1.85)),
        false,
        0.0,
    );

    // 5. Schlachthaus-Mitarbeiter im hinteren Schlachthausraum
    spawne_mensch(
        &mut commands,
        &teile,
        "Schlachthaus-Personal",
        Vec3::new(5.6, 0.13, -15.4),
        -1.2,
        schuerze_dunkel,
        hose_dunkel,
        haut_hell,
        haar_dunkel,
        schuh_mat,
        None,
        false,
        3.2,
    );

    // Ambient-Tiere: Katze auf Untersuchungstisch + Schwein, Schaf, Hund & Kaninchen auf dem Hof
    let mut spawne_ambient_tier =
        |name: &str, art: TierArt, pos: Vec3, yaw: f32, farbe: Color, phase: f32| {
            let mat = materialien.add(StandardMaterial {
                base_color: farbe,
                normal_map_texture: Some(bib.fell_normal.clone()),
                metallic_roughness_texture: Some(bib.fell_roughness.clone()),
                perceptual_roughness: 1.0,
                metallic: 1.0,
                ..default()
            });
            commands
                .spawn((
                    Name::new(name.to_owned()),
                    Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
                    Visibility::default(),
                ))
                .with_children(|p| {
                    spawne_tier_anatomie(p, art, &mat, &teile, Some(phase));
                });
        };

    // Patient-Katze auf dem Edelstahl-Untersuchungstisch im Behandlungszimmer
    spawne_ambient_tier(
        "Klinik-Patient Katze",
        TierArt::Katze,
        Vec3::new(-4.1, 0.98, -14.6),
        1.4,
        Color::srgb_u8(224, 152, 86),
        0.3,
    );
    // Schwein beim Futterlager
    spawne_ambient_tier(
        "Hof-Schwein",
        TierArt::Schwein,
        Vec3::new(-14.2, 0.0, 0.2),
        0.8,
        Color::srgb_u8(232, 168, 158),
        1.1,
    );
    // Schaf auf der linken Hofwiese
    spawne_ambient_tier(
        "Hof-Schaf",
        TierArt::Schaf,
        Vec3::new(-11.5, 0.0, 8.6),
        2.3,
        Color::srgb_u8(244, 236, 220),
        2.1,
    );
    // Kaninchen nahe beim Brunnen
    spawne_ambient_tier(
        "Hof-Kaninchen",
        TierArt::Kaninchen,
        Vec3::new(3.2, 0.0, 9.6),
        -0.7,
        Color::srgb_u8(196, 158, 124),
        2.8,
    );
    // Wachhund beim Transporter
    spawne_ambient_tier(
        "Hof-Hund",
        TierArt::Hund,
        Vec3::new(10.8, 0.0, 6.2),
        -0.5,
        Color::srgb_u8(168, 114, 68),
        3.6,
    );
}
