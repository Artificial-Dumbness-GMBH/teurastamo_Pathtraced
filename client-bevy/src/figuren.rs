use bevy::prelude::*;

use crate::{
    animationen::{
        AutobahnFahrzeug, KapustochkaKohl, NpcAtmen, NpcGlied, NpcKopf, PatrickKapustochka,
        PatrickLicht, PflegerPatrouille, PhysikProp, SchlagbaresTier,
    },
    szene::SzeneBox,
    texturen::PbrMaterialBibliothek,
};

#[derive(Clone, Debug)]
pub struct RtProxyBox {
    pub offset: Vec3,
    pub half_extents: Vec3,
    pub farbe: LinearRgba,
    pub roughness: f32,
    pub metallic: f32,
    pub emissive: f32,
}

#[derive(Component, Clone, Debug)]
pub struct RtFigurProxy {
    pub teile: Vec<RtProxyBox>,
}

pub fn rt_proxy_zu_szene_boxen(
    gtf: &GlobalTransform,
    proxy: &RtFigurProxy,
    out: &mut Vec<SzeneBox>,
) {
    let aff = gtf.affine();
    let m = aff.matrix3;
    let abs_col0 = m.x_axis.abs();
    let abs_col1 = m.y_axis.abs();
    let abs_col2 = m.z_axis.abs();
    for b in &proxy.teile {
        let world_c = gtf.transform_point(b.offset);
        let world_h: Vec3 = (abs_col0 * b.half_extents.x
            + abs_col1 * b.half_extents.y
            + abs_col2 * b.half_extents.z)
            .into();
        out.push(SzeneBox {
            min: world_c - world_h,
            max: world_c + world_h,
            farbe: b.farbe,
            roughness: b.roughness,
            metallic: b.metallic,
            emissive: b.emissive,
        });
    }
}

pub fn tier_rt_proxy(art: TierArt, farbe: Color, ist_patrick: bool) -> RtFigurProxy {
    let c = farbe.to_linear();
    let dunkel = LinearRgba::rgb(0.03, 0.03, 0.04);
    if ist_patrick {
        // Patrick Kapustochka: aufrecht tanzendes Kaninchen mit langen Loeffel-Ohren
        return RtFigurProxy {
            teile: vec![
                RtProxyBox {
                    offset: Vec3::new(0.0, 0.36, 0.0),
                    half_extents: Vec3::new(0.22, 0.28, 0.20),
                    farbe: c,
                    roughness: 0.72,
                    metallic: 0.0,
                    emissive: 0.0,
                },
                RtProxyBox {
                    offset: Vec3::new(0.0, 0.72, 0.04),
                    half_extents: Vec3::new(0.16, 0.16, 0.16),
                    farbe: c,
                    roughness: 0.72,
                    metallic: 0.0,
                    emissive: 0.0,
                },
                RtProxyBox {
                    offset: Vec3::new(-0.08, 1.02, 0.02),
                    half_extents: Vec3::new(0.045, 0.17, 0.035),
                    farbe: c,
                    roughness: 0.72,
                    metallic: 0.0,
                    emissive: 0.0,
                },
                RtProxyBox {
                    offset: Vec3::new(0.08, 1.02, 0.02),
                    half_extents: Vec3::new(0.045, 0.17, 0.035),
                    farbe: c,
                    roughness: 0.72,
                    metallic: 0.0,
                    emissive: 0.0,
                },
            ],
        };
    }
    let (rumpf_y, rumpf_h, kopf_pos, kopf_h, ohr_y) = match art {
        TierArt::Hund => (
            0.44,
            Vec3::new(0.25, 0.23, 0.42),
            Vec3::new(0.0, 0.78, 0.38),
            Vec3::new(0.18, 0.18, 0.22),
            1.00,
        ),
        TierArt::Katze => (
            0.30,
            Vec3::new(0.16, 0.15, 0.32),
            Vec3::new(0.0, 0.54, 0.30),
            Vec3::new(0.14, 0.14, 0.15),
            0.69,
        ),
        TierArt::Schwein => (
            0.42,
            Vec3::new(0.29, 0.27, 0.44),
            Vec3::new(0.0, 0.56, 0.46),
            Vec3::new(0.20, 0.19, 0.22),
            0.75,
        ),
        TierArt::Schaf => (
            0.50,
            Vec3::new(0.31, 0.27, 0.43),
            Vec3::new(0.0, 0.68, 0.46),
            Vec3::new(0.14, 0.14, 0.17),
            0.76,
        ),
        TierArt::Kaninchen => (
            0.24,
            Vec3::new(0.16, 0.15, 0.22),
            Vec3::new(0.0, 0.38, 0.22),
            Vec3::new(0.11, 0.11, 0.12),
            0.58,
        ),
    };
    RtFigurProxy {
        teile: vec![
            RtProxyBox {
                offset: Vec3::new(0.0, rumpf_y, 0.0),
                half_extents: rumpf_h,
                farbe: c,
                roughness: 0.74,
                metallic: 0.0,
                emissive: 0.0,
            },
            RtProxyBox {
                offset: kopf_pos,
                half_extents: kopf_h,
                farbe: if art == TierArt::Schaf { dunkel } else { c },
                roughness: 0.70,
                metallic: 0.0,
                emissive: 0.0,
            },
            RtProxyBox {
                offset: Vec3::new(-0.08, ohr_y, kopf_pos.z - 0.02),
                half_extents: Vec3::new(0.04, 0.09, 0.03),
                farbe: if art == TierArt::Schaf { dunkel } else { c },
                roughness: 0.74,
                metallic: 0.0,
                emissive: 0.0,
            },
            RtProxyBox {
                offset: Vec3::new(0.08, ohr_y, kopf_pos.z - 0.02),
                half_extents: Vec3::new(0.04, 0.09, 0.03),
                farbe: if art == TierArt::Schaf { dunkel } else { c },
                roughness: 0.74,
                metallic: 0.0,
                emissive: 0.0,
            },
        ],
    }
}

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
    pub augen_glanz_mat: Handle<StandardMaterial>,
    pub schnauze_rosa_mat: Handle<StandardMaterial>,
    pub halsband_mat: Handle<StandardMaterial>,
    pub leder_mat: Handle<StandardMaterial>,
    pub gold_mat: Handle<StandardMaterial>,
    pub rot_kreuz_mat: Handle<StandardMaterial>,
    pub creme_mat: Handle<StandardMaterial>,
    pub kohl_blatt_mat: Handle<StandardMaterial>,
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
            augen_glanz_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(252, 252, 255),
                emissive: LinearRgba::rgb(0.35, 0.35, 0.40),
                perceptual_roughness: 0.05,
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
            leder_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(48, 36, 30),
                perceptual_roughness: 0.55,
                ..default()
            }),
            gold_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(232, 186, 62),
                metallic: 0.85,
                perceptual_roughness: 0.25,
                ..default()
            }),
            rot_kreuz_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(212, 42, 42),
                perceptual_roughness: 0.45,
                ..default()
            }),
            creme_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(246, 236, 218),
                perceptual_roughness: 0.78,
                ..default()
            }),
            kohl_blatt_mat: materialien.add(StandardMaterial {
                base_color: Color::srgb_u8(102, 186, 76),
                perceptual_roughness: 0.48,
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
            // 4 Beine + dunkle Pfoten
            for (lx, lz) in [(-0.14, 0.25), (0.14, 0.25), (-0.14, -0.25), (0.14, -0.25)] {
                parent.spawn((
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(lx, 0.16, lz).with_scale(Vec3::new(0.12, 0.32, 0.12)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.leder_mat.clone()),
                    Transform::from_xyz(lx, 0.03, lz + 0.02).with_scale(Vec3::new(0.13, 0.07, 0.15)),
                ));
            }
            // Halsband + goldene Hundemarke + Kopf + Schnauze + Nase
            parent.spawn((
                Mesh3d(teile.zylinder.clone()),
                MeshMaterial3d(teile.halsband_mat.clone()),
                Transform::from_xyz(0.0, 0.64, 0.28)
                    .with_rotation(Quat::from_rotation_x(0.45))
                    .with_scale(Vec3::new(0.30, 0.08, 0.30)),
            ));
            parent.spawn((
                Mesh3d(teile.zylinder.clone()),
                MeshMaterial3d(teile.gold_mat.clone()),
                Transform::from_xyz(0.0, 0.57, 0.42)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.07, 0.02, 0.07)),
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
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(teile.schnauze_rosa_mat.clone()),
                    Transform::from_xyz(sx * 0.96, 0.99, 0.36)
                        .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.20))
                        .with_scale(Vec3::new(0.05, 0.12, 0.025)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(sx * 0.7, 0.85, 0.53).with_scale(Vec3::splat(0.06)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.augen_glanz_mat.clone()),
                    Transform::from_xyz(sx * 0.66, 0.865, 0.556).with_scale(Vec3::splat(0.018)),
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
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.creme_mat.clone()),
                    Transform::from_xyz(lx, 0.025, lz + 0.015).with_scale(Vec3::new(0.09, 0.05, 0.11)),
                ));
            }
            // Katzengloeckchen + Kopf + Schnurrhaare + Augen-Glanz
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(teile.gold_mat.clone()),
                Transform::from_xyz(0.0, 0.42, 0.34).with_scale(Vec3::splat(0.055)),
            ));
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
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(teile.schnauze_rosa_mat.clone()),
                    Transform::from_xyz(sx * 0.96, 0.68, 0.305)
                        .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.15))
                        .with_scale(Vec3::new(0.04, 0.08, 0.02)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(sx * 0.72, 0.57, 0.42).with_scale(Vec3::splat(0.05)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.augen_glanz_mat.clone()),
                    Transform::from_xyz(sx * 0.68, 0.585, 0.44).with_scale(Vec3::splat(0.015)),
                ));
                for wy in [-0.012_f32, 0.012] {
                    parent.spawn((
                        Mesh3d(teile.quader.clone()),
                        MeshMaterial3d(teile.creme_mat.clone()),
                        Transform::from_xyz(sx * 1.45, 0.50 + wy, 0.42)
                            .with_rotation(Quat::from_rotation_z(wy * 4.0))
                            .with_scale(Vec3::new(0.14, 0.008, 0.008)),
                    ));
                }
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
                parent.spawn((
                    Mesh3d(teile.zylinder.clone()),
                    MeshMaterial3d(teile.leder_mat.clone()),
                    Transform::from_xyz(lx, 0.03, lz).with_scale(Vec3::new(0.14, 0.06, 0.14)),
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
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.augen_glanz_mat.clone()),
                    Transform::from_xyz(sx * 0.68, 0.635, 0.602).with_scale(Vec3::splat(0.016)),
                ));
                // Nasenloecher auf Steckdosenschnauze
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.leder_mat.clone()),
                    Transform::from_xyz(sx * 0.24, 0.52, 0.70).with_scale(Vec3::splat(0.026)),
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
            // Wolliges Schaf (bauschiger Koerper + zusaetzliche Woll-Baeusche + schmaler Kopf)
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(tier_mat.clone()),
                Transform::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(0.62, 0.54, 0.86)),
            ));
            for (wx, wy, wz, ws) in [
                (-0.18, 0.66, 0.08, 0.34),
                (0.18, 0.66, -0.08, 0.32),
                (0.0, 0.56, -0.34, 0.36),
            ] {
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(tier_mat.clone()),
                    Transform::from_xyz(wx, wy, wz).with_scale(Vec3::splat(ws)),
                ));
            }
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
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.augen_glanz_mat.clone()),
                    Transform::from_xyz(sx * 0.55, 0.72, 0.59).with_scale(Vec3::splat(0.022)),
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
                    Mesh3d(teile.kapsel.clone()),
                    MeshMaterial3d(teile.schnauze_rosa_mat.clone()),
                    Transform::from_xyz(sx, 0.60, 0.195)
                        .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.12))
                        .with_scale(Vec3::new(0.03, 0.13, 0.02)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(sx * 1.1, 0.41, 0.30).with_scale(Vec3::splat(0.04)),
                ));
                parent.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.augen_glanz_mat.clone()),
                    Transform::from_xyz(sx * 1.02, 0.42, 0.318).with_scale(Vec3::splat(0.013)),
                ));
                for wy in [-0.01_f32, 0.01] {
                    parent.spawn((
                        Mesh3d(teile.quader.clone()),
                        MeshMaterial3d(teile.creme_mat.clone()),
                        Transform::from_xyz(sx * 1.5, 0.36 + wy, 0.31)
                            .with_scale(Vec3::new(0.11, 0.007, 0.007)),
                    ));
                }
            }
            parent.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(teile.creme_mat.clone()),
                Transform::from_xyz(0.0, 0.24, -0.23).with_scale(Vec3::splat(0.12)),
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
    oberteil: (&Handle<StandardMaterial>, Color),
    hose: (&Handle<StandardMaterial>, Color),
    haut: (&Handle<StandardMaterial>, Color),
    haar: (&Handle<StandardMaterial>, Color),
    schuh_mat: Handle<StandardMaterial>,
    patrouille: Option<(f32, f32, f32)>,
    sitzt: bool,
    phase: f32,
) {
    let (oberteil_mat, oberteil_col) = oberteil;
    let (hose_mat, hose_col) = hose;
    let (haut_mat, haut_col) = haut;
    let (haar_mat, haar_col) = haar;
    let hueft_y = if sitzt { 0.56 } else { 0.88 };

    let proxy = RtFigurProxy {
        teile: vec![
            // Beine
            RtProxyBox {
                offset: Vec3::new(-0.11, if sitzt { 0.36 } else { 0.44 }, if sitzt { 0.24 } else { 0.0 }),
                half_extents: Vec3::new(0.075, if sitzt { 0.30 } else { 0.43 }, 0.085),
                farbe: hose_col.to_linear(),
                roughness: 0.82,
                metallic: 0.0,
                emissive: 0.0,
            },
            RtProxyBox {
                offset: Vec3::new(0.11, if sitzt { 0.36 } else { 0.44 }, if sitzt { 0.24 } else { 0.0 }),
                half_extents: Vec3::new(0.075, if sitzt { 0.30 } else { 0.43 }, 0.085),
                farbe: hose_col.to_linear(),
                roughness: 0.82,
                metallic: 0.0,
                emissive: 0.0,
            },
            // Oberkoerper + Arme
            RtProxyBox {
                offset: Vec3::new(0.0, hueft_y + 0.30, 0.0),
                half_extents: Vec3::new(0.22, 0.30, 0.13),
                farbe: oberteil_col.to_linear(),
                roughness: 0.74,
                metallic: 0.0,
                emissive: 0.0,
            },
            RtProxyBox {
                offset: Vec3::new(-0.27, hueft_y + 0.28, 0.0),
                half_extents: Vec3::new(0.055, 0.26, 0.055),
                farbe: oberteil_col.to_linear(),
                roughness: 0.74,
                metallic: 0.0,
                emissive: 0.0,
            },
            RtProxyBox {
                offset: Vec3::new(0.27, hueft_y + 0.28, 0.0),
                half_extents: Vec3::new(0.055, 0.26, 0.055),
                farbe: oberteil_col.to_linear(),
                roughness: 0.74,
                metallic: 0.0,
                emissive: 0.0,
            },
            // Der ikonische komische Nacken + Kopf + Haare (auch im RT/PT sichtbar!)
            RtProxyBox {
                offset: Vec3::new(0.0, hueft_y + 0.62, 0.0),
                half_extents: Vec3::new(0.05, 0.07, 0.05),
                farbe: haut_col.to_linear(),
                roughness: 0.62,
                metallic: 0.0,
                emissive: 0.0,
            },
            RtProxyBox {
                offset: Vec3::new(0.0, hueft_y + 0.77, 0.0),
                half_extents: Vec3::new(0.115, 0.13, 0.12),
                farbe: haut_col.to_linear(),
                roughness: 0.62,
                metallic: 0.0,
                emissive: 0.0,
            },
            RtProxyBox {
                offset: Vec3::new(0.0, hueft_y + 0.83, -0.02),
                half_extents: Vec3::new(0.12, 0.09, 0.12),
                farbe: haar_col.to_linear(),
                roughness: 0.75,
                metallic: 0.0,
                emissive: 0.0,
            },
        ],
    };

    let mut root = commands.spawn((
        Name::new(name.to_owned()),
        proxy,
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

        // Oberkoerper / Kittel / Schuerze + Guertel + Kragen + Rollen-Accessoires
        p.spawn((
            Mesh3d(teile.kapsel.clone()),
            MeshMaterial3d(oberteil_mat.clone()),
            Transform::from_xyz(0.0, hueft_y + 0.30, 0.0).with_scale(Vec3::new(0.42, 0.56, 0.24)),
        ));
        // Guertel & goldene Schnalle + Hemdkragen
        p.spawn((
            Mesh3d(teile.zylinder.clone()),
            MeshMaterial3d(teile.leder_mat.clone()),
            Transform::from_xyz(0.0, hueft_y + 0.05, 0.0).with_scale(Vec3::new(0.39, 0.06, 0.23)),
        ));
        p.spawn((
            Mesh3d(teile.quader.clone()),
            MeshMaterial3d(teile.gold_mat.clone()),
            Transform::from_xyz(0.0, hueft_y + 0.05, 0.12).with_scale(Vec3::new(0.07, 0.055, 0.02)),
        ));
        p.spawn((
            Mesh3d(teile.zylinder.clone()),
            MeshMaterial3d(oberteil_mat.clone()),
            Transform::from_xyz(0.0, hueft_y + 0.56, 0.0).with_scale(Vec3::new(0.20, 0.05, 0.16)),
        ));

        if name.contains("Tieraerztin") {
            // Rotes Medizin-Kreuz auf Brusttasche + Stethoskop-Kragen
            p.spawn((
                Mesh3d(teile.quader.clone()),
                MeshMaterial3d(teile.rot_kreuz_mat.clone()),
                Transform::from_xyz(-0.10, hueft_y + 0.42, 0.125).with_scale(Vec3::new(0.08, 0.025, 0.015)),
            ));
            p.spawn((
                Mesh3d(teile.quader.clone()),
                MeshMaterial3d(teile.rot_kreuz_mat.clone()),
                Transform::from_xyz(-0.10, hueft_y + 0.42, 0.125).with_scale(Vec3::new(0.025, 0.08, 0.015)),
            ));
            p.spawn((
                Mesh3d(teile.kapsel.clone()),
                MeshMaterial3d(teile.leder_mat.clone()),
                Transform::from_xyz(0.0, hueft_y + 0.52, 0.10)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.03, 0.16, 0.03)),
            ));
        } else if name.contains("Empfang") {
            p.spawn((
                Mesh3d(teile.quader.clone()),
                MeshMaterial3d(teile.gold_mat.clone()),
                Transform::from_xyz(0.10, hueft_y + 0.42, 0.125).with_scale(Vec3::new(0.09, 0.04, 0.015)),
            ));
        } else if name.contains("Schlachthaus") {
            for sx in [-0.11_f32, 0.11] {
                p.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(teile.leder_mat.clone()),
                    Transform::from_xyz(sx, hueft_y + 0.34, 0.115).with_scale(Vec3::new(0.045, 0.44, 0.02)),
                ));
                if !sitzt {
                    p.spawn((
                        Mesh3d(teile.zylinder.clone()),
                        MeshMaterial3d(teile.leder_mat.clone()),
                        Transform::from_xyz(sx, 0.22, 0.0).with_scale(Vec3::new(0.165, 0.36, 0.165)),
                    ));
                }
            }
        }

        // Schulterkapseln + Arme + Haende
        for seite in [-1.0_f32, 1.0_f32] {
            let ax = seite * 0.27;
            p.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(oberteil_mat.clone()),
                Transform::from_xyz(seite * 0.24, hueft_y + 0.50, 0.0).with_scale(Vec3::splat(0.13)),
            ));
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

        // Hals (komischer Nacken bleibt!) + animierter Kopf mit Haaren, Ohren, Nase, Mund & Augen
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
            // Nase + Mund
            k.spawn((
                Mesh3d(teile.quader.clone()),
                MeshMaterial3d(haut_mat.clone()),
                Transform::from_xyz(0.0, -0.01, 0.125).with_scale(Vec3::new(0.026, 0.042, 0.032)),
            ));
            k.spawn((
                Mesh3d(teile.quader.clone()),
                MeshMaterial3d(teile.leder_mat.clone()),
                Transform::from_xyz(0.0, -0.06, 0.112).with_scale(Vec3::new(0.055, 0.012, 0.015)),
            ));
            for ex in [-0.045_f32, 0.045] {
                k.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(teile.auge_mat.clone()),
                    Transform::from_xyz(ex, 0.02, 0.105).with_scale(Vec3::splat(0.026)),
                ));
                k.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(haar_mat.clone()),
                    Transform::from_xyz(ex, 0.046, 0.104).with_scale(Vec3::new(0.038, 0.012, 0.014)),
                ));
            }
            for sx in [-0.118_f32, 0.118] {
                k.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(haut_mat.clone()),
                    Transform::from_xyz(sx, -0.005, 0.0).with_scale(Vec3::new(0.028, 0.055, 0.036)),
                ));
            }
            if name.contains("Besucher") {
                k.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(oberteil_mat.clone()),
                    Transform::from_xyz(0.0, 0.095, 0.09).with_scale(Vec3::new(0.18, 0.022, 0.11)),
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

    let haut_hell_c = Color::srgb_u8(232, 186, 152);
    let haut_mittel_c = Color::srgb_u8(198, 146, 108);
    let haar_dunkel_c = Color::srgb_u8(46, 34, 28);
    let haar_kupfer_c = Color::srgb_u8(156, 76, 38);
    let kittel_weiss_c = Color::srgb_u8(248, 244, 236);
    let hemd_orange_c = Color::srgb_u8(224, 122, 46);
    let jacke_beige_c = Color::srgb_u8(210, 178, 134);
    let schuerze_dunkel_c = Color::srgb_u8(46, 52, 60);
    let hose_dunkel_c = Color::srgb_u8(54, 52, 56);

    let haut_hell = materialien.add(StandardMaterial {
        base_color: haut_hell_c,
        perceptual_roughness: 0.62,
        ..default()
    });
    let haut_mittel = materialien.add(StandardMaterial {
        base_color: haut_mittel_c,
        perceptual_roughness: 0.62,
        ..default()
    });
    let haar_dunkel = materialien.add(StandardMaterial {
        base_color: haar_dunkel_c,
        perceptual_roughness: 0.75,
        ..default()
    });
    let haar_kupfer = materialien.add(StandardMaterial {
        base_color: haar_kupfer_c,
        perceptual_roughness: 0.68,
        ..default()
    });
    let kittel_weiss = materialien.add(StandardMaterial {
        base_color: kittel_weiss_c,
        perceptual_roughness: 0.72,
        ..default()
    });
    let hemd_orange = materialien.add(StandardMaterial {
        base_color: hemd_orange_c,
        perceptual_roughness: 0.78,
        ..default()
    });
    let jacke_beige = materialien.add(StandardMaterial {
        base_color: jacke_beige_c,
        perceptual_roughness: 0.80,
        ..default()
    });
    let schuerze_dunkel = materialien.add(StandardMaterial {
        base_color: schuerze_dunkel_c,
        perceptual_roughness: 0.42,
        ..default()
    });
    let hose_dunkel = materialien.add(StandardMaterial {
        base_color: hose_dunkel_c,
        perceptual_roughness: 0.82,
        ..default()
    });
    let schuh_mat = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(36, 30, 28),
        perceptual_roughness: 0.45,
        ..default()
    });

    // 1. Tieraerztin im grossen Behandlungszimmer neben Haupt-OP-Tisch
    spawne_mensch(
        &mut commands,
        &teile,
        "Tieraerztin",
        Vec3::new(-5.9, 0.13, -23.0),
        -std::f32::consts::FRAC_PI_2,
        (&kittel_weiss, kittel_weiss_c),
        (&hose_dunkel, hose_dunkel_c),
        (&haut_hell, haut_hell_c),
        (&haar_kupfer, haar_kupfer_c),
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
        Vec3::new(-7.5, 0.13, -11.6),
        0.15,
        (&hemd_orange, hemd_orange_c),
        (&hose_dunkel, hose_dunkel_c),
        (&haut_mittel, haut_mittel_c),
        (&haar_dunkel, haar_dunkel_c),
        schuh_mat.clone(),
        None,
        false,
        1.7,
    );

    // 3. Besucher sitzend auf der Wartebank im grossen Foyer
    spawne_mensch(
        &mut commands,
        &teile,
        "Besucher",
        Vec3::new(6.5, 0.13, -11.2),
        0.0,
        (&jacke_beige, jacke_beige_c),
        (&hose_dunkel, hose_dunkel_c),
        (&haut_hell, haut_hell_c),
        (&haar_dunkel, haar_dunkel_c),
        schuh_mat.clone(),
        None,
        true,
        2.5,
    );

    // 4. Patrouillierender Tierpfleger entlang der grossen Zwingerpromenade
    spawne_mensch(
        &mut commands,
        &teile,
        "Tierpfleger",
        Vec3::new(-10.0, 0.05, 8.2),
        std::f32::consts::FRAC_PI_2,
        (&hemd_orange, hemd_orange_c),
        (&hose_dunkel, hose_dunkel_c),
        (&haut_mittel, haut_mittel_c),
        (&haar_dunkel, haar_dunkel_c),
        schuh_mat.clone(),
        Some((-20.0, 20.0, 2.2)),
        false,
        0.0,
    );

    // 5. Schlachthaus-Mitarbeiter im grossen Schlachthausraum hinten rechts
    spawne_mensch(
        &mut commands,
        &teile,
        "Schlachthaus-Personal",
        Vec3::new(8.5, 0.13, -23.8),
        -1.2,
        (&schuerze_dunkel, schuerze_dunkel_c),
        (&hose_dunkel, hose_dunkel_c),
        (&haut_hell, haut_hell_c),
        (&haar_dunkel, haar_dunkel_c),
        schuh_mat,
        None,
        false,
        3.2,
    );

    // Ambient-Tiere (schlagbar mit K / Linksklick + volle RT/PT-Proxies!)
    let mut spawne_ambient_tier =
        |name: &str, art: TierArt, pos: Vec3, yaw: f32, farbe: Color, phase: f32, ist_patrick: bool| {
            let rot = Quat::from_rotation_y(yaw);
            let mat = materialien.add(StandardMaterial {
                base_color: farbe,
                normal_map_texture: Some(bib.fell_normal.clone()),
                metallic_roughness_texture: Some(bib.fell_roughness.clone()),
                perceptual_roughness: 1.0,
                metallic: 1.0,
                ..default()
            });
            let mut ec = commands.spawn((
                Name::new(name.to_owned()),
                SchlagbaresTier::neu(name, ist_patrick, pos, rot),
                tier_rt_proxy(art, farbe, ist_patrick),
                Transform::from_translation(pos).with_rotation(rot),
                Visibility::default(),
            ));
            if ist_patrick {
                ec.insert(PatrickKapustochka);
            }
            ec.with_children(|p| {
                if ist_patrick {
                    // Aufrechter viraler Patrick-Kapustochka-Tanz-Hasenkoerper!
                    p.spawn((
                        Mesh3d(teile.kapsel.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(0.0, 0.36, 0.0).with_scale(Vec3::new(0.38, 0.36, 0.32)),
                    ));
                    // Weisser Bauchfleck + puscheliger Stummelschwanz + kleines Kohlblatt in der Pfote
                    p.spawn((
                        Mesh3d(teile.kapsel.clone()),
                        MeshMaterial3d(teile.creme_mat.clone()),
                        Transform::from_xyz(0.0, 0.36, 0.085).with_scale(Vec3::new(0.24, 0.26, 0.18)),
                    ));
                    p.spawn((
                        Mesh3d(teile.kugel.clone()),
                        MeshMaterial3d(teile.creme_mat.clone()),
                        Transform::from_xyz(0.0, 0.24, -0.17).with_scale(Vec3::splat(0.13)),
                    ));
                    p.spawn((
                        Mesh3d(teile.kugel.clone()),
                        MeshMaterial3d(teile.kohl_blatt_mat.clone()),
                        Transform::from_xyz(0.23, 0.42, 0.14).with_scale(Vec3::new(0.11, 0.13, 0.07)),
                    ));
                    for (lx, ly, lz) in [
                        (-0.18, 0.42, 0.06),
                        (0.18, 0.42, 0.06),
                        (-0.11, 0.12, 0.0),
                        (0.11, 0.12, 0.0),
                    ] {
                        p.spawn((
                            Mesh3d(teile.kapsel.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_xyz(lx, ly, lz).with_scale(Vec3::new(0.10, 0.16, 0.10)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(teile.kugel.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(0.0, 0.70, 0.04).with_scale(Vec3::splat(0.28)),
                    ));
                    p.spawn((
                        Mesh3d(teile.kugel.clone()),
                        MeshMaterial3d(teile.schnauze_rosa_mat.clone()),
                        Transform::from_xyz(0.0, 0.68, 0.18).with_scale(Vec3::splat(0.055)),
                    ));
                    for sx in [-0.075_f32, 0.075] {
                        p.spawn((
                            Mesh3d(teile.kapsel.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_xyz(sx, 0.99, 0.02)
                                .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.16))
                                .with_scale(Vec3::new(0.07, 0.24, 0.05)),
                        ));
                        p.spawn((
                            Mesh3d(teile.kapsel.clone()),
                            MeshMaterial3d(teile.schnauze_rosa_mat.clone()),
                            Transform::from_xyz(sx, 0.99, 0.038)
                                .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.16))
                                .with_scale(Vec3::new(0.036, 0.17, 0.02)),
                        ));
                        p.spawn((
                            Mesh3d(teile.kugel.clone()),
                            MeshMaterial3d(teile.auge_mat.clone()),
                            Transform::from_xyz(sx * 1.1, 0.74, 0.15).with_scale(Vec3::splat(0.05)),
                        ));
                        p.spawn((
                            Mesh3d(teile.kugel.clone()),
                            MeshMaterial3d(teile.augen_glanz_mat.clone()),
                            Transform::from_xyz(sx * 1.0, 0.755, 0.172).with_scale(Vec3::splat(0.016)),
                        ));
                        p.spawn((
                            Mesh3d(teile.quader.clone()),
                            MeshMaterial3d(teile.leder_mat.clone()),
                            Transform::from_xyz(sx * 1.1, 0.785, 0.152)
                                .with_rotation(Quat::from_rotation_z(-sx.signum() * 0.22))
                                .with_scale(Vec3::new(0.055, 0.014, 0.016)),
                        ));
                    }
                } else {
                    spawne_tier_anatomie(p, art, &mat, &teile, Some(phase));
                }
            });
        };

    // Patient-Katze auf Haupt-Untersuchungstisch im Behandlungszimmer
    spawne_ambient_tier(
        "Klinik-Katze",
        TierArt::Katze,
        Vec3::new(-7.5, 1.00, -23.0),
        1.4,
        Color::srgb_u8(224, 152, 86),
        0.3,
        false,
    );
    // Schwein beim grossen Futterlager
    spawne_ambient_tier(
        "Hof-Schwein",
        TierArt::Schwein,
        Vec3::new(-20.0, 0.0, 2.0),
        0.8,
        Color::srgb_u8(232, 168, 158),
        1.1,
        false,
    );
    // Schaf auf der linken Hofwiese
    spawne_ambient_tier(
        "Hof-Schaf",
        TierArt::Schaf,
        Vec3::new(-14.5, 0.0, 12.0),
        2.3,
        Color::srgb_u8(244, 236, 220),
        2.1,
        false,
    );
    // VIRALER MEME-STAR: Patrick Kapustochka direkt auf dem Hofplatz!
    spawne_ambient_tier(
        "Patrick Kapustochka",
        TierArt::Kaninchen,
        Vec3::new(4.5, 0.0, 12.5),
        0.0,
        Color::srgb_u8(206, 168, 134),
        2.8,
        true,
    );
    // Wachhund beim Transporter
    spawne_ambient_tier(
        "Hof-Hund",
        TierArt::Hund,
        Vec3::new(16.5, 0.0, 9.5),
        -0.5,
        Color::srgb_u8(168, 114, 68),
        3.6,
        false,
    );

    // Kapustochka (Kohlkopf / Cabbage) direkt vor Patrick + Holzschild!
    let kohl_aussen_c = Color::srgb_u8(98, 178, 72);
    let kohl_innen_c = Color::srgb_u8(148, 214, 108);
    let kohl_aussen = materialien.add(StandardMaterial {
        base_color: kohl_aussen_c,
        perceptual_roughness: 0.52,
        ..default()
    });
    let kohl_innen = materialien.add(StandardMaterial {
        base_color: kohl_innen_c,
        perceptual_roughness: 0.45,
        ..default()
    });
    let holz_schild = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(164, 112, 62),
        perceptual_roughness: 0.72,
        ..default()
    });
    let kohl_proxy = RtFigurProxy {
        teile: vec![RtProxyBox {
            offset: Vec3::ZERO,
            half_extents: Vec3::splat(0.24),
            farbe: kohl_aussen_c.to_linear(),
            roughness: 0.50,
            metallic: 0.0,
            emissive: 0.0,
        }],
    };
    commands
        .spawn((
            Name::new("Kapustochka Kohl"),
            KapustochkaKohl { basis_y: 0.24 },
            kohl_proxy,
            Transform::from_xyz(4.5, 0.24, 13.55),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(kohl_innen),
                Transform::from_scale(Vec3::splat(0.42)),
            ));
            for i in 0..5 {
                let ang = i as f32 * std::f32::consts::TAU / 5.0;
                p.spawn((
                    Mesh3d(teile.kugel.clone()),
                    MeshMaterial3d(kohl_aussen.clone()),
                    Transform::from_xyz(ang.cos() * 0.14, 0.02, ang.sin() * 0.14)
                        .with_rotation(Quat::from_rotation_y(ang))
                        .with_scale(Vec3::new(0.22, 0.34, 0.12)),
                ));
            }
        });
    // Aufgewertetes Meme-Hinweisschild neben Patrick + pulsierendes Tanz-Licht
    let schild_orange = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(232, 136, 48),
        perceptual_roughness: 0.45,
        ..default()
    });
    commands.spawn((
        Mesh3d(teile.quader.clone()),
        MeshMaterial3d(holz_schild.clone()),
        Transform::from_xyz(5.6, 0.45, 13.0).with_scale(Vec3::new(0.08, 0.90, 0.08)),
    ));
    commands.spawn((
        Mesh3d(teile.quader.clone()),
        MeshMaterial3d(holz_schild),
        Transform::from_xyz(5.6, 0.88, 13.0).with_scale(Vec3::new(0.92, 0.42, 0.06)),
    ));
    commands.spawn((
        Mesh3d(teile.quader.clone()),
        MeshMaterial3d(schild_orange),
        Transform::from_xyz(5.6, 0.88, 13.035).with_scale(Vec3::new(0.84, 0.34, 0.02)),
    ));
    commands.spawn((
        Mesh3d(teile.kugel.clone()),
        MeshMaterial3d(kohl_aussen),
        Transform::from_xyz(5.6, 0.88, 13.055).with_scale(Vec3::splat(0.22)),
    ));
    commands.spawn((
        PatrickLicht,
        PointLight {
            color: Color::srgb_u8(152, 245, 118),
            intensity: 4_500.0,
            range: 6.5,
            ..default()
        },
        Transform::from_xyz(4.5, 1.9, 13.0),
    ));

    // =========================================================================
    // Interaktive Physik-Props auf dem Hof (schiebbar, kickbar mit K/Klick & in RT/PT!)
    // =========================================================================
    let ball_c = Color::srgb_u8(218, 56, 44);
    let ball_mat = materialien.add(StandardMaterial {
        base_color: ball_c,
        perceptual_roughness: 0.28,
        reflectance: 0.75,
        ..default()
    });
    let weiss_streifen_mat = teile.creme_mat.clone();
    commands
        .spawn((
            Name::new("Spielball"),
            PhysikProp {
                name: "Roter Spielball".to_owned(),
                vel: Vec3::ZERO,
                radius: 0.28,
                restitution: 0.72,
                roll_faktor: 1.0,
            },
            RtFigurProxy {
                teile: vec![RtProxyBox {
                    offset: Vec3::ZERO,
                    half_extents: Vec3::splat(0.24),
                    farbe: ball_c.to_linear(),
                    roughness: 0.28,
                    metallic: 0.0,
                    emissive: 0.0,
                }],
            },
            Transform::from_xyz(2.0, 0.28, 7.2),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(ball_mat),
                Transform::from_scale(Vec3::splat(0.56)),
            ));
            p.spawn((
                Mesh3d(teile.zylinder.clone()),
                MeshMaterial3d(weiss_streifen_mat),
                Transform::from_scale(Vec3::new(0.57, 0.08, 0.57)),
            ));
        });

    let eimer_c = Color::srgb_u8(178, 186, 196);
    let eimer_mat = materialien.add(StandardMaterial {
        base_color: eimer_c,
        metallic: 0.85,
        perceptual_roughness: 0.30,
        ..default()
    });
    commands
        .spawn((
            Name::new("Futter-Eimer"),
            PhysikProp {
                name: "Futter-Eimer".to_owned(),
                vel: Vec3::ZERO,
                radius: 0.24,
                restitution: 0.35,
                roll_faktor: 0.5,
            },
            RtFigurProxy {
                teile: vec![RtProxyBox {
                    offset: Vec3::ZERO,
                    half_extents: Vec3::new(0.20, 0.22, 0.20),
                    farbe: eimer_c.to_linear(),
                    roughness: 0.30,
                    metallic: 0.85,
                    emissive: 0.0,
                }],
            },
            Transform::from_xyz(-4.2, 0.24, 6.2),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(teile.zylinder.clone()),
                MeshMaterial3d(eimer_mat),
                Transform::from_scale(Vec3::new(0.38, 0.44, 0.38)),
            ));
            p.spawn((
                Mesh3d(teile.zylinder.clone()),
                MeshMaterial3d(teile.halsband_mat.clone()),
                Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::new(0.41, 0.05, 0.41)),
            ));
        });

    commands
        .spawn((
            Name::new("Kohl-Ball"),
            PhysikProp {
                name: "Kohl-Ball".to_owned(),
                vel: Vec3::ZERO,
                radius: 0.25,
                restitution: 0.55,
                roll_faktor: 1.0,
            },
            RtFigurProxy {
                teile: vec![RtProxyBox {
                    offset: Vec3::ZERO,
                    half_extents: Vec3::splat(0.22),
                    farbe: kohl_aussen_c.to_linear(),
                    roughness: 0.48,
                    metallic: 0.0,
                    emissive: 0.0,
                }],
            },
            Transform::from_xyz(6.2, 0.25, 11.2),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(teile.kugel.clone()),
                MeshMaterial3d(teile.kohl_blatt_mat.clone()),
                Transform::from_scale(Vec3::splat(0.50)),
            ));
        });

    // =========================================================================
    // 6 Animierte Autobahn-Fahrzeuge im Hintergrund (auch in RT/PT sichtbar!)
    // =========================================================================
    let fahrzeuge: [(f32, f32, f32, f32, bool, Color); 6] = [
        (-95.0, -52.5, 1.0, 26.0, false, Color::srgb_u8(216, 78, 46)),
        (-15.0, -52.5, 1.0, 29.0, false, Color::srgb_u8(62, 134, 210)),
        (60.0, -52.5, 1.0, 21.0, true, Color::srgb_u8(236, 218, 184)),
        (90.0, -59.5, -1.0, 28.0, false, Color::srgb_u8(232, 168, 52)),
        (10.0, -59.5, -1.0, 24.0, false, Color::srgb_u8(198, 206, 214)),
        (-65.0, -59.5, -1.0, 20.0, true, Color::srgb_u8(186, 82, 54)),
    ];
    let auto_dunkel = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(34, 34, 38),
        perceptual_roughness: 0.70,
        ..default()
    });
    let scheinwerfer_mat = materialien.add(StandardMaterial {
        base_color: Color::srgb_u8(255, 242, 198),
        emissive: LinearRgba::rgb(4.0, 3.6, 2.5),
        ..default()
    });
    for (idx, (sx, sz, dir, tempo, lkw, farbe)) in fahrzeuge.iter().enumerate() {
        let len = if *lkw { 8.4 } else { 4.2 };
        let h = if *lkw { 2.6 } else { 1.35 };
        let w = if *lkw { 2.3 } else { 1.85 };
        let body_mat = materialien.add(StandardMaterial {
            base_color: *farbe,
            perceptual_roughness: 0.35,
            metallic: 0.35,
            ..default()
        });
        let proxy = RtFigurProxy {
            teile: vec![
                RtProxyBox {
                    offset: Vec3::new(0.0, h * 0.5 + 0.35, 0.0),
                    half_extents: Vec3::new(len * 0.5, h * 0.5, w * 0.5),
                    farbe: farbe.to_linear(),
                    roughness: 0.35,
                    metallic: 0.35,
                    emissive: 0.0,
                },
                RtProxyBox {
                    offset: Vec3::new(len * 0.52, 0.72, 0.0),
                    half_extents: Vec3::new(0.08, 0.14, w * 0.38),
                    farbe: LinearRgba::rgb(1.0, 0.92, 0.75),
                    roughness: 0.20,
                    metallic: 0.0,
                    emissive: 4.0,
                },
            ],
        };
        commands
            .spawn((
                Name::new(format!("Autobahn-Fahrzeug {}", idx + 1)),
                AutobahnFahrzeug {
                    tempo: *tempo,
                    richtung: *dir,
                    x_limit: 128.0,
                    z: *sz,
                },
                proxy,
                Transform::from_xyz(*sx, 0.0, *sz),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(body_mat),
                    Transform::from_xyz(0.0, h * 0.5 + 0.35, 0.0).with_scale(Vec3::new(len, h, w)),
                ));
                p.spawn((
                    Mesh3d(teile.quader.clone()),
                    MeshMaterial3d(scheinwerfer_mat.clone()),
                    Transform::from_xyz(len * 0.51, 0.72, 0.0)
                        .with_scale(Vec3::new(0.08, 0.24, w * 0.80)),
                ));
                for wx in [-len * 0.32, len * 0.32] {
                    p.spawn((
                        Mesh3d(teile.quader.clone()),
                        MeshMaterial3d(auto_dunkel.clone()),
                        Transform::from_xyz(wx, 0.36, 0.0)
                            .with_scale(Vec3::new(0.75, 0.72, w + 0.10)),
                    ));
                }
            });
    }
}
