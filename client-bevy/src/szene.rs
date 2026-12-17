use bevy::{
    light::CascadeShadowConfigBuilder,
    prelude::*,
};

use crate::{
    animationen::{
        BaumKroneWind, BrunnenWasser, DrehVentilator, EkgPulsLed, SchlachthausWarnleuchte,
        SchlachthausWarnlicht, SchwingHaken, UhrenZeiger,
    },
    figuren::{RtFigurProxy, RtProxyBox},
    protokoll::StationZustand,
    sync::{tier_farbe, LagerboxMarker},
    texturen::PbrMaterialBibliothek,
};

pub const ANZAHL_ZWINGER: usize = 8;
pub const ZWINGER_ABSTAND: f32 = 5.4;
pub const ZWINGER_Z: f32 = 3.5;

#[derive(Component)]
pub struct SonneLicht;

#[derive(Component)]
pub struct SchlachthausTuer {
    pub offen: bool,
    pub x_offen: f32,
    pub x_zu: f32,
}

#[derive(Clone, Debug)]
pub struct KollisionsAabb {
    pub min_x: f32,
    pub max_x: f32,
    pub min_z: f32,
    pub max_z: f32,
}

#[derive(Resource, Default)]
pub struct KollisionsWelt {
    pub statisch: Vec<KollisionsAabb>,
    pub schlachthaus_tuer_zu: bool,
}

impl KollisionsWelt {
    /// Gibt die begehbare Bodenhoehe (y in Metern) an Position `(x, z)` zurueck:
    /// `0.165 m` auf dem Fundament/Boden der Klinik & des Schlachthauses, sonst `0.0 m`.
    pub fn boden_hoehe(&self, x: f32, z: f32) -> f32 {
        if x.abs() <= 16.6 && z <= -7.1 && z >= -28.6 {
            0.165
        } else {
            0.0
        }
    }

    pub fn loese_xz(&self, mut pos: Vec3, radius: f32) -> Vec3 {
        let loese_eine = |p: &mut Vec3, b: &KollisionsAabb| {
            let cx = p.x.clamp(b.min_x, b.max_x);
            let cz = p.z.clamp(b.min_z, b.max_z);
            let dx = p.x - cx;
            let dz = p.z - cz;
            let dist2 = dx * dx + dz * dz;
            if dist2 >= radius * radius {
                return;
            }
            if dist2 > 1e-6 {
                let dist = dist2.sqrt();
                let push = radius - dist;
                p.x += (dx / dist) * push;
                p.z += (dz / dist) * push;
            } else {
                // Mittelpunkt liegt innerhalb der AABB -> kuerzester Ausweg
                let l = (p.x - b.min_x).abs();
                let r = (b.max_x - p.x).abs();
                let f = (p.z - b.min_z).abs();
                let k = (b.max_z - p.z).abs();
                let m = l.min(r).min(f).min(k);
                if m == l {
                    p.x = b.min_x - radius;
                } else if m == r {
                    p.x = b.max_x + radius;
                } else if m == f {
                    p.z = b.min_z - radius;
                } else {
                    p.z = b.max_z + radius;
                }
            }
        };

        for _ in 0..2 {
            for b in &self.statisch {
                loese_eine(&mut pos, b);
            }
            if self.schlachthaus_tuer_zu {
                let tuer_aabb = KollisionsAabb {
                    min_x: 3.30,
                    max_x: 6.70,
                    min_z: -18.55,
                    max_z: -18.05,
                };
                loese_eine(&mut pos, &tuer_aabb);
            }
        }
        pos.x = pos.x.clamp(-128.0, 128.0);
        pos.z = pos.z.clamp(-128.0, 128.0);
        pos
    }
}

#[derive(Clone, Debug)]
pub struct SzeneBox {
    pub min: Vec3,
    pub max: Vec3,
    pub farbe: LinearRgba,
    pub roughness: f32,
    pub metallic: f32,
    pub emissive: f32,
}

pub struct SzenePlugin;

impl Plugin for SzenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(KollisionsWelt {
            statisch: sammel_kollisions_boxen(),
            schlachthaus_tuer_zu: false,
        })
        .add_systems(Startup, szene_aufbauen);
    }
}

pub fn zwinger_x(platz: usize) -> f32 {
    (platz as f32 - (ANZAHL_ZWINGER - 1) as f32 / 2.0) * ZWINGER_ABSTAND
}

#[derive(Clone, Copy)]
enum PbrTexTyp {
    Gras,
    Pflaster,
    Putz,
    PutzInnen,
    Ziegel,
    Holz,
    HolzDunkel,
    KachelnHell,
    KachelnKalt,
    BetonDunkel,
    Stahl,
    EisenDunkel,
    Rinde,
    LaubA,
    LaubB,
    Unifarben,
}

#[derive(Clone, Copy)]
struct BoxMatInfo {
    farbe: Color,
    roughness: f32,
    metallic: f32,
    emissive: f32,
    tex: PbrTexTyp,
}

impl BoxMatInfo {
    const fn pbr(farbe: Color, roughness: f32, metallic: f32, tex: PbrTexTyp) -> Self {
        Self {
            farbe,
            roughness,
            metallic,
            emissive: 0.0,
            tex,
        }
    }

    const fn matte(farbe: Color) -> Self {
        Self {
            farbe,
            roughness: 0.80,
            metallic: 0.0,
            emissive: 0.0,
            tex: PbrTexTyp::Unifarben,
        }
    }

    const fn leuchtend(farbe: Color, emissive: f32) -> Self {
        Self {
            farbe,
            roughness: 0.22,
            metallic: 0.0,
            emissive,
            tex: PbrTexTyp::Unifarben,
        }
    }
}

struct SzeneEintrag {
    center: Vec3,
    size: Vec3,
    info: BoxMatInfo,
    name: Option<String>,
}

struct SzeneBauer {
    nur_fuer_pathtracer: bool,
    eintraege: Vec<SzeneEintrag>,
}

impl SzeneBauer {
    fn box_hinzufuegen(&mut self, center: Vec3, size: Vec3, info: BoxMatInfo, name: Option<&str>) {
        self.eintraege.push(SzeneEintrag {
            center,
            size,
            info,
            name: name.map(str::to_owned),
        });
    }
}

fn baue_statische_geometrie(bauer: &mut SzeneBauer) {
    let gras_a = BoxMatInfo::pbr(Color::srgb_u8(184, 154, 108), 0.90, 0.0, PbrTexTyp::Gras);
    let gras_b = BoxMatInfo::pbr(Color::srgb_u8(172, 142, 98), 0.92, 0.0, PbrTexTyp::Gras);
    let pflaster = BoxMatInfo::pbr(Color::srgb_u8(224, 198, 162), 0.74, 0.0, PbrTexTyp::Pflaster);
    let putz_aussen = BoxMatInfo::pbr(Color::srgb_u8(242, 224, 196), 0.84, 0.0, PbrTexTyp::Putz);
    let putz_innen = BoxMatInfo::pbr(Color::srgb_u8(246, 236, 218), 0.82, 0.0, PbrTexTyp::PutzInnen);
    let ziegel = BoxMatInfo::pbr(Color::srgb_u8(220, 114, 48), 0.68, 0.0, PbrTexTyp::Ziegel);
    let holz = BoxMatInfo::pbr(Color::srgb_u8(168, 114, 66), 0.68, 0.0, PbrTexTyp::Holz);
    let holz_dunkel = BoxMatInfo::pbr(Color::srgb_u8(108, 70, 42), 0.70, 0.0, PbrTexTyp::HolzDunkel);
    let kacheln_hell = BoxMatInfo::pbr(Color::srgb_u8(242, 232, 214), 0.34, 0.0, PbrTexTyp::KachelnHell);
    let kacheln_kalt = BoxMatInfo::pbr(Color::srgb_u8(196, 212, 218), 0.30, 0.0, PbrTexTyp::KachelnKalt);
    let beton_dunkel = BoxMatInfo::pbr(Color::srgb_u8(62, 68, 76), 0.38, 0.0, PbrTexTyp::BetonDunkel);
    let stahl = BoxMatInfo::pbr(Color::srgb_u8(204, 210, 218), 0.24, 0.90, PbrTexTyp::Stahl);
    let eisen_dunkel = BoxMatInfo::pbr(Color::srgb_u8(84, 90, 98), 0.36, 0.85, PbrTexTyp::EisenDunkel);
    let rinde = BoxMatInfo::pbr(Color::srgb_u8(116, 78, 48), 0.88, 0.0, PbrTexTyp::Rinde);
    let laub_a = BoxMatInfo::pbr(Color::srgb_u8(178, 122, 52), 0.78, 0.0, PbrTexTyp::LaubA);
    let laub_b = BoxMatInfo::pbr(Color::srgb_u8(222, 138, 52), 0.76, 0.0, PbrTexTyp::LaubB);

    let weiss_lack = BoxMatInfo::matte(Color::srgb_u8(248, 242, 232));
    let orange_stoff = BoxMatInfo::matte(Color::srgb_u8(224, 124, 48));
    let van_beige = BoxMatInfo::matte(Color::srgb_u8(236, 214, 180));
    let warn_orange = BoxMatInfo::matte(Color::srgb_u8(228, 86, 38));
    let dunkel = BoxMatInfo::matte(Color::srgb_u8(38, 36, 36));
    let asphalt = BoxMatInfo::pbr(Color::srgb_u8(46, 48, 52), 0.86, 0.0, PbrTexTyp::BetonDunkel);
    let berg_basis = BoxMatInfo::matte(Color::srgb_u8(84, 92, 74));
    let berg_fels = BoxMatInfo::matte(Color::srgb_u8(128, 124, 118));
    let schnee = BoxMatInfo::pbr(Color::srgb_u8(246, 248, 252), 0.45, 0.0, PbrTexTyp::Unifarben);
    let schild_blau = BoxMatInfo::matte(Color::srgb_u8(28, 88, 164));
    let heu_gold = BoxMatInfo::matte(Color::srgb_u8(216, 178, 88));
    let lager_box_mat = BoxMatInfo::pbr(Color::srgb_u8(172, 180, 190), 0.42, 0.35, PbrTexTyp::Stahl);
    let lampe_weiss = BoxMatInfo::leuchtend(Color::srgb_u8(255, 246, 224), 4.8);
    let lampe_warm = BoxMatInfo::leuchtend(Color::srgb_u8(255, 204, 128), 4.2);
    let lampe_cyan = BoxMatInfo::leuchtend(Color::srgb_u8(180, 232, 255), 3.4);
    let lampe_gruen = BoxMatInfo::leuchtend(Color::srgb_u8(70, 235, 130), 3.4);
    let pflanze_gruen = BoxMatInfo::matte(Color::srgb_u8(116, 152, 64));
    let inventar_gruen = BoxMatInfo::matte(Color::srgb_u8(84, 168, 108));
    let inventar_amber = BoxMatInfo::matte(Color::srgb_u8(230, 152, 54));
    let inventar_rot = BoxMatInfo::matte(Color::srgb_u8(214, 78, 56));
    let wasser_blau = BoxMatInfo::matte(Color::srgb_u8(116, 186, 218));

    // =========================================================================
    // 1. Weitlaeufiges Gelaende (28x28 x 10m Raster; im RT/PT analytische Ebene!)
    // =========================================================================
    if !bauer.nur_fuer_pathtracer {
        for gx in 0..28 {
            for gz in 0..28 {
                let x = (gx as f32 - 13.5) * 10.0;
                let z = (gz as f32 - 13.5) * 10.0;
                let mat = if (gx + gz) % 2 == 0 { gras_a } else { gras_b };
                bauer.box_hinzufuegen(Vec3::new(x, -0.05, z), Vec3::new(10.0, 0.1, 10.0), mat, None);
            }
        }
    }

    // Grosse Hof-Pflasterung: Zwinger-Promenade, breite Hauptallee, Liefer-Zufahrt
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.02, 8.2),
        Vec3::new(46.0, 0.05, 3.8),
        pflaster,
        Some("Hofpromenade"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.02, 10.5),
        Vec3::new(6.8, 0.05, 35.0),
        pflaster,
        Some("Hauptzufahrt"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(20.5, 0.02, -5.0),
        Vec3::new(9.0, 0.05, 34.0),
        pflaster,
        None,
    );
    // Platz rund um den grossen Hofbrunnen
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.02, 16.5), Vec3::new(13.0, 0.05, 7.0), pflaster, None);

    // =========================================================================
    // 2. Acht geraeumige Zwingerhaeuser mit grossen Auslaeufen (z = 3.5, Abstand 5.4)
    // =========================================================================
    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        bauer.box_hinzufuegen(Vec3::new(x, 0.06, ZWINGER_Z), Vec3::new(3.9, 0.12, 4.0), pflaster, None);
        bauer.box_hinzufuegen(Vec3::new(x, 0.03, ZWINGER_Z + 3.0), Vec3::new(3.9, 0.06, 2.4), pflaster, None);

        // Hauskoerper (3.5 x 2.8 x 3.6 m) mit dunklen Holz-Eckbalken
        bauer.box_hinzufuegen(
            Vec3::new(x, 1.52, ZWINGER_Z),
            Vec3::new(3.5, 2.8, 3.6),
            putz_aussen,
            Some(&format!("Zwinger {}", platz)),
        );
        for (bx, bz) in [(-1.70, -1.75), (1.70, -1.75), (-1.70, 1.75), (1.70, 1.75)] {
            bauer.box_hinzufuegen(Vec3::new(x + bx, 1.52, ZWINGER_Z + bz), Vec3::new(0.16, 2.82, 0.16), holz_dunkel, None);
        }
        bauer.box_hinzufuegen(Vec3::new(x, 2.96, ZWINGER_Z), Vec3::new(3.8, 0.14, 3.9), holz_dunkel, None);

        // Tuer, Griff, Sturz & Seitenfenster
        bauer.box_hinzufuegen(Vec3::new(x, 1.02, ZWINGER_Z + 1.82), Vec3::new(1.18, 1.80, 0.08), holz, None);
        bauer.box_hinzufuegen(Vec3::new(x + 0.42, 1.02, ZWINGER_Z + 1.88), Vec3::new(0.14, 0.05, 0.06), stahl, None);
        bauer.box_hinzufuegen(Vec3::new(x, 1.98, ZWINGER_Z + 1.84), Vec3::new(1.42, 0.14, 0.14), holz_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(x + 1.77, 1.62, ZWINGER_Z), Vec3::new(0.06, 0.82, 1.05), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(x + 1.79, 1.18, ZWINGER_Z), Vec3::new(0.12, 0.08, 1.18), pflaster, None);

        // Front-Auslauf-Zaun (Metallgitter + Eckpfosten)
        for fx in [x - 1.85, x + 1.85] {
            bauer.box_hinzufuegen(Vec3::new(fx, 0.56, ZWINGER_Z + 3.0), Vec3::new(0.06, 1.00, 2.4), eisen_dunkel, None);
            bauer.box_hinzufuegen(Vec3::new(fx, 0.60, ZWINGER_Z + 4.18), Vec3::new(0.10, 1.10, 0.10), eisen_dunkel, None);
        }
        bauer.box_hinzufuegen(Vec3::new(x - 1.15, 0.56, ZWINGER_Z + 4.18), Vec3::new(1.4, 1.00, 0.06), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(x + 1.35, 0.56, ZWINGER_Z + 4.18), Vec3::new(1.0, 1.00, 0.06), eisen_dunkel, None);

        // Schlafmatte, Naepfe & Huette
        bauer.box_hinzufuegen(Vec3::new(x - 1.05, 0.10, ZWINGER_Z + 2.85), Vec3::new(0.95, 0.08, 0.72), orange_stoff, None);
        bauer.box_hinzufuegen(Vec3::new(x + 0.95, 0.12, ZWINGER_Z + 2.65), Vec3::new(0.32, 0.12, 0.32), stahl, None);
        bauer.box_hinzufuegen(Vec3::new(x + 1.35, 0.12, ZWINGER_Z + 2.65), Vec3::new(0.32, 0.12, 0.32), stahl, None);
        bauer.box_hinzufuegen(Vec3::new(x + 0.92, 2.12, ZWINGER_Z + 1.86), Vec3::new(0.16, 0.26, 0.12), lampe_warm, None);
        bauer.box_hinzufuegen(Vec3::new(x - 0.92, 1.98, ZWINGER_Z + 1.83), Vec3::new(0.54, 0.26, 0.04), weiss_lack, None);

        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(Vec3::new(x, 3.25, ZWINGER_Z), Vec3::new(3.9, 0.55, 4.0), ziegel, None);
            bauer.box_hinzufuegen(Vec3::new(x, 3.76, ZWINGER_Z), Vec3::new(2.3, 0.50, 2.4), ziegel, None);
        }
    }

    // =========================================================================
    // 3. Riesiges Hauptgebaeude: Tierheim-Klinik + integriertes Schlachthaus
    //    32.0 x 5.2 x 20.0 m bei z = -18.0 (x in [-16, 16], z in [-28, -8])
    // =========================================================================
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.06, -18.0), Vec3::new(34.0, 0.18, 21.6), pflaster, Some("Klinik Fundament"));
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.05, -6.7), Vec3::new(5.2, 0.10, 0.85), pflaster, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.10, -7.2), Vec3::new(5.0, 0.09, 0.65), pflaster, None);
    // Laderampe hinter/neben Schlachthaus (rechts aussen bei x = 17.8, z = -23.2)
    bauer.box_hinzufuegen(Vec3::new(17.8, 0.38, -23.2), Vec3::new(3.6, 0.76, 6.2), beton_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(17.8, 0.79, -20.2), Vec3::new(3.6, 0.07, 0.16), warn_orange, None);

    // Klinik-Boden: Linker Fluegel komplett + Rezeption/Flur rechts hell gekachelt
    bauer.box_hinzufuegen(Vec3::new(-8.0, 0.155, -18.0), Vec3::new(15.8, 0.02, 19.6), kacheln_hell, None);
    bauer.box_hinzufuegen(Vec3::new(8.0, 0.155, -13.1), Vec3::new(15.8, 0.02, 9.8), kacheln_hell, None);
    // Kalter Schlachthaus-Betonboden + breite Edelstahl-Ablaufrinne (x in [0..16], z in [-28..-18.5])
    bauer.box_hinzufuegen(Vec3::new(8.0, 0.155, -23.2), Vec3::new(15.6, 0.02, 9.4), beton_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(8.0, 0.17, -23.2), Vec3::new(0.75, 0.015, 7.2), stahl, None);

    // Flachdach + Attika + Industrie-Lueftung & Schlot
    bauer.box_hinzufuegen(Vec3::new(0.0, 5.45, -18.0), Vec3::new(32.8, 0.22, 20.8), eisen_dunkel, Some("Klinik Dach"));
    bauer.box_hinzufuegen(Vec3::new(0.0, 5.62, -7.65), Vec3::new(33.0, 0.18, 0.20), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 5.62, -28.35), Vec3::new(33.0, 0.18, 0.20), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(8.2, 6.02, -23.2), Vec3::new(3.6, 1.00, 2.4), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(12.0, 6.75, -25.4), Vec3::new(0.85, 2.40, 0.85), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(3.2, 5.82, -23.2), Vec3::new(6.8, 0.48, 0.55), stahl, None);

    // Aussenwaende (Hoehe 5.20 m: y in [0.15, 5.35], Mitte y = 2.75) + Stahl-Pilaster
    bauer.box_hinzufuegen(Vec3::new(0.0, 2.75, -27.88), Vec3::new(32.0, 5.20, 0.26), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(-15.88, 2.75, -18.0), Vec3::new(0.26, 5.20, 20.0), putz_aussen, None);
    // Ostwand (x = 15.88) mit Laderampen-Rolltor bei z in [-25.2, -21.2]
    bauer.box_hinzufuegen(Vec3::new(15.88, 2.75, -14.5), Vec3::new(0.26, 5.20, 13.0), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(15.88, 2.75, -26.5), Vec3::new(0.26, 5.20, 2.8), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(15.88, 4.45, -23.2), Vec3::new(0.26, 1.80, 4.2), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(15.92, 3.25, -23.2), Vec3::new(0.14, 0.90, 4.0), stahl, None);
    for px in [-15.95, -8.0, 8.0, 15.95] {
        bauer.box_hinzufuegen(Vec3::new(px, 2.75, -7.95), Vec3::new(0.26, 5.24, 0.26), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(px, 2.75, -28.05), Vec3::new(0.26, 5.24, 0.26), eisen_dunkel, None);
    }

    // Kalte gekachelte Innenwaende fuer den grossen Schlachthausraum
    bauer.box_hinzufuegen(Vec3::new(8.0, 2.75, -27.72), Vec3::new(15.4, 5.10, 0.05), kacheln_kalt, None);
    bauer.box_hinzufuegen(Vec3::new(0.18, 2.75, -23.2), Vec3::new(0.05, 5.10, 9.4), kacheln_kalt, None);

    // Vorderfassade (z = -8.12): 4.0 x 3.2 m Haupteingang, breite Panoramafenster
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.35, -8.12), Vec3::new(4.0, 2.00, 0.26), putz_aussen, None);
    for sx in [-2.85, 2.85, -15.1, 15.1] {
        bauer.box_hinzufuegen(Vec3::new(sx, 2.75, -8.12), Vec3::new(1.70, 5.20, 0.26), putz_aussen, None);
    }
    for sx in [-9.0, 9.0] {
        bauer.box_hinzufuegen(Vec3::new(sx, 0.65, -8.12), Vec3::new(10.6, 1.00, 0.26), putz_aussen, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 4.35, -8.12), Vec3::new(10.6, 2.00, 0.26), putz_aussen, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 1.18, -8.12), Vec3::new(10.6, 0.08, 0.30), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 3.38, -8.12), Vec3::new(10.6, 0.08, 0.30), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 2.28, -8.12), Vec3::new(0.10, 2.20, 0.28), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 1.12, -7.92), Vec3::new(10.7, 0.08, 0.16), pflaster, None);
    }
    // Grosses Eingangs-Vordach + beleuchtetes Klinik-/Tierheim-Schild
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.55, -6.75), Vec3::new(6.4, 0.18, 2.6), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.44, -6.75), Vec3::new(3.2, 0.05, 0.65), lampe_warm, None);
    for sx in [-2.05, 2.05] {
        bauer.box_hinzufuegen(Vec3::new(sx, 1.75, -7.15), Vec3::new(0.08, 3.20, 1.65), eisen_dunkel, None);
    }
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.42, -7.90), Vec3::new(3.6, 1.05, 0.14), weiss_lack, Some("Klinikschild"));
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.42, -7.81), Vec3::new(0.76, 0.22, 0.04), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.42, -7.81), Vec3::new(0.22, 0.76, 0.04), warn_orange, None);

    // Zwischenwand Foyer <-> Zentral-Flur (z = -14.50, breiter 4.4 m Durchgang)
    bauer.box_hinzufuegen(Vec3::new(-9.0, 2.75, -14.50), Vec3::new(13.6, 5.20, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(9.0, 2.75, -14.50), Vec3::new(13.6, 5.20, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.45, -14.50), Vec3::new(4.4, 1.80, 0.22), putz_innen, None);

    // Trennwand Behandlungszimmer <-> Schlachthausraum (x = 0.0, z in [-28, -18.5])
    bauer.box_hinzufuegen(Vec3::new(0.0, 2.75, -23.2), Vec3::new(0.28, 5.20, 9.6), putz_innen, None);

    // Flur-Rueckwand Behandlungszimmer (z = -18.50, grosse Doppeltuer bei x = -7.5, 2.2 x 2.8 m)
    bauer.box_hinzufuegen(Vec3::new(-12.2, 2.75, -18.50), Vec3::new(7.2, 5.20, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-3.2, 2.75, -18.50), Vec3::new(6.4, 5.20, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-7.5, 4.15, -18.50), Vec3::new(2.20, 2.40, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-8.62, 1.55, -19.55), Vec3::new(0.08, 2.75, 2.00), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-8.52, 1.25, -20.32), Vec3::new(0.06, 0.06, 0.18), stahl, None);

    // Flur-Rueckwand Schlachthausraum (z = -18.50, breite Stahltuer 3.4 x 3.2 m bei x = 5.0)
    bauer.box_hinzufuegen(Vec3::new(1.65, 2.75, -18.50), Vec3::new(3.30, 5.20, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(11.25, 2.75, -18.50), Vec3::new(9.10, 5.20, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(5.00, 4.35, -18.50), Vec3::new(3.40, 2.00, 0.24), putz_innen, None);
    for sx in [3.22, 6.78] {
        bauer.box_hinzufuegen(Vec3::new(sx, 1.75, -18.42), Vec3::new(0.16, 3.24, 0.30), eisen_dunkel, None);
        for wy in [0.55, 1.65, 2.75] {
            bauer.box_hinzufuegen(Vec3::new(sx, wy, -18.25), Vec3::new(0.17, 0.34, 0.03), warn_orange, None);
        }
    }
    bauer.box_hinzufuegen(Vec3::new(5.00, 3.42, -18.42), Vec3::new(3.72, 0.18, 0.30), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(7.2, 3.66, -18.28), Vec3::new(8.2, 0.14, 0.16), stahl, None);

    // Breiter Flur: Spinde, Hygienestation, Reinigungswagen, Decken-LED
    bauer.box_hinzufuegen(Vec3::new(-3.2, 0.68, -18.34), Vec3::new(5.4, 1.00, 0.03), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(2.0, 0.68, -18.34), Vec3::new(2.6, 1.00, 0.03), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-14.6, 1.18, -16.5), Vec3::new(1.2, 2.05, 3.2), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(14.6, 1.18, -16.5), Vec3::new(1.2, 2.05, 3.2), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-2.4, 1.25, -18.20), Vec3::new(0.20, 0.62, 0.20), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(2.8, 1.55, -18.24), Vec3::new(0.18, 0.34, 0.14), weiss_lack, None);
    for lx in [-5.0, 0.0, 5.0] {
        bauer.box_hinzufuegen(Vec3::new(lx, 5.26, -16.5), Vec3::new(2.6, 0.08, 0.65), lampe_weiss, None);
    }

    // --- Rezeption (links vorn im grossen Foyer) ---
    bauer.box_hinzufuegen(Vec3::new(-7.5, 0.66, -10.5), Vec3::new(5.2, 1.02, 0.90), weiss_lack, Some("Rezeption"));
    bauer.box_hinzufuegen(Vec3::new(-7.5, 1.20, -10.5), Vec3::new(5.4, 0.08, 1.02), holz, None);
    bauer.box_hinzufuegen(Vec3::new(-9.8, 0.66, -11.8), Vec3::new(0.90, 1.02, 2.6), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-9.8, 1.20, -11.8), Vec3::new(1.00, 0.08, 2.7), holz, None);
    for mx in [-8.2, -6.9] {
        bauer.box_hinzufuegen(Vec3::new(mx, 1.32, -10.5), Vec3::new(0.14, 0.20, 0.12), dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(mx, 1.58, -10.5), Vec3::new(0.76, 0.46, 0.04), dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(mx, 1.58, -10.47), Vec3::new(0.70, 0.40, 0.01), lampe_cyan, None);
    }
    bauer.box_hinzufuegen(Vec3::new(-9.1, 1.44, -10.45), Vec3::new(0.20, 0.44, 0.20), lampe_warm, None);
    bauer.box_hinzufuegen(Vec3::new(-14.6, 1.20, -11.2), Vec3::new(0.85, 2.1, 3.8), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-3.8, 0.44, -9.2), Vec3::new(0.55, 0.62, 0.55), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-3.8, 1.12, -9.2), Vec3::new(0.88, 0.85, 0.88), pflanze_gruen, None);

    // --- Wartebereich (rechts vorn im Foyer) ---
    for bx in [5.5, 9.5, 13.2] {
        bauer.box_hinzufuegen(Vec3::new(bx, 0.54, -11.2), Vec3::new(2.8, 0.14, 0.72), orange_stoff, None);
        bauer.box_hinzufuegen(Vec3::new(bx, 0.90, -11.52), Vec3::new(2.8, 0.64, 0.12), orange_stoff, None);
        for leg_x in [bx - 1.28, bx + 1.28] {
            bauer.box_hinzufuegen(Vec3::new(leg_x, 0.42, -11.2), Vec3::new(0.12, 0.70, 0.74), holz_dunkel, None);
        }
    }
    bauer.box_hinzufuegen(Vec3::new(7.5, 0.44, -9.6), Vec3::new(2.2, 0.07, 1.05), holz, None);
    bauer.box_hinzufuegen(Vec3::new(7.5, 0.28, -9.6), Vec3::new(1.8, 0.28, 0.80), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(14.8, 0.70, -13.5), Vec3::new(0.52, 1.12, 0.52), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(14.8, 1.48, -13.5), Vec3::new(0.36, 0.50, 0.36), wasser_blau, None);
    bauer.box_hinzufuegen(Vec3::new(3.8, 0.42, -9.2), Vec3::new(0.82, 0.56, 0.64), orange_stoff, None);
    bauer.box_hinzufuegen(Vec3::new(13.8, 0.44, -9.2), Vec3::new(0.55, 0.62, 0.55), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(13.8, 1.12, -9.2), Vec3::new(0.88, 0.85, 0.88), pflanze_gruen, None);

    // --- Grosses Behandlungszimmer (links hinten: x in [-16..0], z in [-28..-18.5]) ---
    // Haupt-OP-Tisch (-7.5, -23.0) & Zweiter Untersuchungstisch (-12.5, -23.0)
    for tx in [-7.5_f32, -12.5] {
        bauer.box_hinzufuegen(Vec3::new(tx, 0.50, -23.0), Vec3::new(0.72, 0.72, 0.92), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(tx, 0.19, -22.2), Vec3::new(0.38, 0.06, 0.24), stahl, None);
        bauer.box_hinzufuegen(Vec3::new(tx, 0.90, -23.0), Vec3::new(2.35, 0.10, 1.15), stahl, Some("OP-Untersuchungstisch"));
        bauer.box_hinzufuegen(Vec3::new(tx, 0.965, -23.0), Vec3::new(1.80, 0.03, 0.92), weiss_lack, None);
        for rz in [-23.62, -22.38] {
            bauer.box_hinzufuegen(Vec3::new(tx, 0.94, rz), Vec3::new(2.15, 0.04, 0.04), stahl, None);
        }
        bauer.box_hinzufuegen(Vec3::new(tx, 4.42, -23.0), Vec3::new(0.14, 1.65, 0.14), stahl, None);
        bauer.box_hinzufuegen(Vec3::new(tx, 3.55, -23.0), Vec3::new(1.50, 0.14, 0.85), weiss_lack, None);
        bauer.box_hinzufuegen(Vec3::new(tx, 3.46, -23.0), Vec3::new(1.26, 0.04, 0.68), lampe_weiss, None);
    }
    // Mayo-Instrumententisch & Rollhocker
    bauer.box_hinzufuegen(Vec3::new(-9.6, 0.58, -22.1), Vec3::new(0.07, 0.86, 0.07), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-9.6, 1.02, -22.1), Vec3::new(0.76, 0.05, 0.52), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-9.6, 1.06, -22.1), Vec3::new(0.54, 0.03, 0.34), inventar_gruen, None);
    bauer.box_hinzufuegen(Vec3::new(-5.2, 0.38, -21.8), Vec3::new(0.42, 0.44, 0.42), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-5.2, 0.64, -21.8), Vec3::new(0.50, 0.10, 0.50), orange_stoff, None);
    // Infusionsstaender + Vital-EKG-Monitor auf Rollwagen
    bauer.box_hinzufuegen(Vec3::new(-9.2, 0.19, -24.1), Vec3::new(0.60, 0.06, 0.60), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-9.2, 1.35, -24.1), Vec3::new(0.04, 2.30, 0.04), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-9.05, 2.18, -24.1), Vec3::new(0.16, 0.28, 0.10), lampe_cyan, None);
    bauer.box_hinzufuegen(Vec3::new(-5.8, 0.68, -24.2), Vec3::new(0.62, 1.05, 0.56), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-5.8, 1.44, -24.2), Vec3::new(0.56, 0.44, 0.26), dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-5.8, 1.44, -24.06), Vec3::new(0.48, 0.34, 0.02), lampe_gruen, None);
    // Roentgen-Leuchtkasten an Trennwand (x = -0.20)
    bauer.box_hinzufuegen(Vec3::new(-0.20, 2.10, -23.0), Vec3::new(0.08, 1.05, 1.85), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-0.26, 2.10, -23.0), Vec3::new(0.02, 0.92, 1.68), lampe_cyan, None);
    // Lange medizinische Laborzeile + Waschbecken + Oberschraenke + Kuehlschrank an Rueckwand (z = -27.2)
    bauer.box_hinzufuegen(Vec3::new(-8.2, 0.64, -27.25), Vec3::new(11.6, 0.98, 0.88), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-8.2, 1.16, -27.25), Vec3::new(11.8, 0.06, 0.92), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-11.4, 1.34, -27.52), Vec3::new(0.12, 0.32, 0.20), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-5.8, 1.38, -27.25), Vec3::new(0.28, 0.42, 0.32), dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-8.2, 3.15, -27.45), Vec3::new(11.0, 1.35, 0.48), weiss_lack, None);
    for (idx, fx) in [-12.2_f32, -11.0, -9.8, -8.6, -7.4, -6.2, -5.0, -3.8].iter().enumerate() {
        let f_mat = match idx % 3 {
            0 => inventar_gruen,
            1 => inventar_amber,
            _ => lampe_cyan,
        };
        bauer.box_hinzufuegen(Vec3::new(*fx, 1.29, -27.22), Vec3::new(0.14, 0.22, 0.14), f_mat, None);
    }
    // Proben-Kuehlschrank, Medikamentenwagen, Tierwaage, Aufwachboxen
    bauer.box_hinzufuegen(Vec3::new(-1.4, 1.25, -26.9), Vec3::new(1.15, 2.20, 0.95), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-15.1, 0.64, -22.2), Vec3::new(0.75, 0.98, 1.25), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(-15.1, 1.15, -22.2), Vec3::new(0.80, 0.06, 1.30), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-14.6, 0.22, -19.8), Vec3::new(1.25, 0.12, 0.85), stahl, None);
    for kz in [-25.0_f32, -26.3] {
        bauer.box_hinzufuegen(Vec3::new(-14.9, 0.62, kz), Vec3::new(1.05, 0.95, 1.05), stahl, None);
    }

    // --- Grosser Schlachthausraum (rechts hinten: x in [0..16], z in [-28..-18.5]) ---
    for tz in [-20.8, -25.4] {
        bauer.box_hinzufuegen(Vec3::new(8.0, 5.15, tz), Vec3::new(15.2, 0.24, 0.22), eisen_dunkel, None);
    }
    bauer.box_hinzufuegen(Vec3::new(8.0, 4.45, -23.2), Vec3::new(11.4, 0.14, 0.14), stahl, None);
    for platz in 0..ANZAHL_ZWINGER {
        let hx = 2.4 + platz as f32 * 1.45;
        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(Vec3::new(hx, 3.45, -23.2), Vec3::new(0.07, 1.95, 0.07), stahl, None);
            bauer.box_hinzufuegen(Vec3::new(hx, 2.20, -23.2), Vec3::new(0.72, 0.54, 0.72), lager_box_mat, None);
        }
    }
    // Zwei schwere Zerlegetische mit Schneidblock + Wand-Messerleiste + Rollwannen
    for (tx, name_opt) in [(5.0_f32, Some("Schlachthaus-Arbeitstisch")), (10.2_f32, None)] {
        bauer.box_hinzufuegen(Vec3::new(tx, 0.54, -26.2), Vec3::new(2.8, 0.78, 1.0), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(tx, 0.98, -26.2), Vec3::new(3.0, 0.10, 1.12), stahl, name_opt);
        bauer.box_hinzufuegen(Vec3::new(tx, 1.06, -26.2), Vec3::new(1.30, 0.08, 0.72), holz, None);
    }
    bauer.box_hinzufuegen(Vec3::new(5.0, 1.90, -27.64), Vec3::new(2.10, 0.10, 0.06), eisen_dunkel, None);
    for kx in [4.2, 4.6, 5.0, 5.4, 5.8] {
        bauer.box_hinzufuegen(Vec3::new(kx, 1.74, -27.61), Vec3::new(0.06, 0.38, 0.02), stahl, None);
    }
    // Kuehlhaus-Tuer hinten rechts
    bauer.box_hinzufuegen(Vec3::new(14.0, 1.65, -27.66), Vec3::new(2.4, 3.0, 0.14), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(12.95, 1.65, -27.56), Vec3::new(0.12, 0.55, 0.10), eisen_dunkel, None);
    // Rollbarer Edelstahl-Transportwagen, Schaltkasten & Wasserschlauch-Trommel
    bauer.box_hinzufuegen(Vec3::new(1.8, 0.48, -25.8), Vec3::new(1.30, 0.66, 0.85), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(0.36, 1.95, -20.0), Vec3::new(0.28, 0.95, 0.72), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(0.51, 2.24, -19.8), Vec3::new(0.03, 0.07, 0.07), lampe_gruen, None);
    bauer.box_hinzufuegen(Vec3::new(0.51, 2.24, -20.2), Vec3::new(0.03, 0.07, 0.07), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(0.38, 1.25, -25.5), Vec3::new(0.34, 0.64, 0.64), warn_orange, None);
    // Vier 2.4 m hohe 3-Boeden-Industrieregal-Tuerme an Ostseite
    for rz in [-19.8, -21.8, -23.8, -25.8] {
        for dx in [-0.32, 0.32] {
            for dz in [-0.60, 0.60] {
                bauer.box_hinzufuegen(Vec3::new(14.9 + dx, 1.32, rz + dz), Vec3::new(0.07, 2.40, 0.07), eisen_dunkel, None);
            }
        }
        for (idx, by) in [0.72_f32, 1.50, 2.28].iter().enumerate() {
            bauer.box_hinzufuegen(Vec3::new(14.9, *by, rz), Vec3::new(0.72, 0.07, 1.28), stahl, None);
            let box_mat = match idx {
                0 => inventar_gruen,
                1 => inventar_amber,
                _ => inventar_rot,
            };
            bauer.box_hinzufuegen(Vec3::new(14.9, *by + 0.16, rz - 0.30), Vec3::new(0.38, 0.25, 0.38), box_mat, None);
            bauer.box_hinzufuegen(Vec3::new(14.9, *by + 0.14, rz + 0.28), Vec3::new(0.32, 0.20, 0.42), weiss_lack, None);
        }
    }
    for lx in [4.5, 11.2] {
        bauer.box_hinzufuegen(Vec3::new(lx, 5.26, -23.2), Vec3::new(2.8, 0.08, 0.45), lampe_cyan, None);
    }

    // =========================================================================
    // 4. Weitlaeufige Hofwelt: Transporter, Futterlager, Brunnen, Pavillon, Parcours
    // =========================================================================
    // Tierheim-Transporter Van (x = 22.0, z = 11.0)
    bauer.box_hinzufuegen(Vec3::new(22.0, 1.48, 11.0), Vec3::new(2.35, 2.05, 4.1), van_beige, Some("Tierheim-Transporter"));
    bauer.box_hinzufuegen(Vec3::new(22.0, 1.18, 13.8), Vec3::new(2.30, 1.40, 1.7), van_beige, None);
    bauer.box_hinzufuegen(Vec3::new(22.0, 1.48, 14.5), Vec3::new(2.04, 0.66, 0.24), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(22.0, 1.50, 11.0), Vec3::new(2.40, 0.28, 3.8), warn_orange, None);
    for (wx, wz) in [(20.8, 9.8), (23.2, 9.8), (20.8, 13.6), (23.2, 13.6)] {
        bauer.box_hinzufuegen(Vec3::new(wx, 0.42, wz), Vec3::new(0.32, 0.84, 0.84), dunkel, None);
    }
    for sx in [21.2, 22.8] {
        bauer.box_hinzufuegen(Vec3::new(sx, 0.82, 14.68), Vec3::new(0.34, 0.20, 0.05), lampe_warm, None);
    }

    // Grosses Futterlager / Scheune (x = -26.0, z = 4.0)
    bauer.box_hinzufuegen(Vec3::new(-26.0, 1.80, 4.0), Vec3::new(7.0, 3.6, 5.0), holz, Some("Futterlager"));
    bauer.box_hinzufuegen(Vec3::new(-26.0, 3.72, 4.0), Vec3::new(7.6, 0.26, 5.6), ziegel, None);
    for (hx, hy, hz) in [(-21.6, 0.48, 3.0), (-21.6, 0.48, 4.4), (-21.6, 1.38, 3.7)] {
        bauer.box_hinzufuegen(Vec3::new(hx, hy, hz), Vec3::new(1.15, 0.90, 1.15), heu_gold, None);
    }
    bauer.box_hinzufuegen(Vec3::new(-21.6, 0.10, 5.8), Vec3::new(1.4, 0.18, 1.2), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-21.6, 0.46, 5.8), Vec3::new(1.05, 0.56, 0.90), weiss_lack, None);

    // Grosser Hof-Brunnen in der Platzmitte (x = 0.0, z = 16.5)
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.36, 16.5), Vec3::new(3.6, 0.72, 3.6), pflaster, Some("Hofbrunnen"));
    bauer.box_hinzufuegen(Vec3::new(0.0, 1.05, 16.5), Vec3::new(0.75, 1.45, 0.75), pflaster, None);
    if bauer.nur_fuer_pathtracer {
        bauer.box_hinzufuegen(Vec3::new(0.0, 0.62, 16.5), Vec3::new(2.9, 0.14, 2.9), wasser_blau, None);
    }

    // Zwei Holz-Picknickbaenke links & rechts vom Brunnenplatz
    for bx in [-8.5_f32, 8.5] {
        bauer.box_hinzufuegen(Vec3::new(bx, 0.76, 16.0), Vec3::new(2.6, 0.09, 1.05), holz, None);
        bauer.box_hinzufuegen(Vec3::new(bx, 0.46, 15.05), Vec3::new(2.6, 0.08, 0.40), holz, None);
        bauer.box_hinzufuegen(Vec3::new(bx, 0.46, 16.95), Vec3::new(2.6, 0.08, 0.40), holz, None);
        for lx in [bx - 0.95, bx + 0.95] {
            bauer.box_hinzufuegen(Vec3::new(lx, 0.38, 16.0), Vec3::new(0.14, 0.76, 2.0), holz_dunkel, None);
        }
    }

    // Hoelzerner Pausenpavillon (x = -19.0, z = 16.5) + Agility-Parcours (x = 16.0, z = 18.0)
    for (px, pz) in [(-20.8, 14.8), (-17.2, 14.8), (-20.8, 18.2), (-17.2, 18.2)] {
        bauer.box_hinzufuegen(Vec3::new(px, 1.35, pz), Vec3::new(0.20, 2.7, 0.20), holz_dunkel, None);
    }
    bauer.box_hinzufuegen(Vec3::new(-19.0, 2.78, 16.5), Vec3::new(4.4, 0.20, 4.4), ziegel, None);
    bauer.box_hinzufuegen(Vec3::new(-19.0, 0.06, 16.5), Vec3::new(4.2, 0.12, 4.2), pflaster, None);
    // Agility-Wippe & Huerden
    bauer.box_hinzufuegen(Vec3::new(15.5, 0.28, 18.0), Vec3::new(3.6, 0.12, 0.85), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(15.5, 0.16, 18.0), Vec3::new(0.42, 0.32, 0.95), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(19.0, 0.45, 19.5), Vec3::new(0.14, 0.90, 0.14), holz, None);
    bauer.box_hinzufuegen(Vec3::new(19.0, 0.45, 21.1), Vec3::new(0.14, 0.90, 0.14), holz, None);
    bauer.box_hinzufuegen(Vec3::new(19.0, 0.65, 20.3), Vec3::new(0.08, 0.08, 1.6), weiss_lack, None);

    // Hof-Laternen entlang der breiten Allee
    for (lx, lz) in [(-3.6, 22.0), (3.6, 22.0), (-3.6, 12.5), (3.6, 12.5), (-3.6, -5.5), (3.6, -5.5)] {
        bauer.box_hinzufuegen(Vec3::new(lx, 2.0, lz), Vec3::new(0.16, 4.0, 0.16), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(lx, 4.05, lz), Vec3::new(0.42, 0.28, 0.42), lampe_warm, None);
    }

    // 18 Baeume + Blumenbeete fuer volle Aussenwelt
    let baeume = [
        (-31.0, -24.0), (-31.0, -8.0), (-31.0, 14.0), (-26.0, 23.0),
        (31.0, -24.0), (31.0, -8.0), (31.0, 14.0), (26.0, 23.0),
        (-20.0, -32.0), (0.0, -33.0), (20.0, -32.0), (-12.5, 23.5),
        (12.5, 23.5), (-25.0, -14.0), (25.0, -14.0), (-33.0, 2.0),
        (33.0, 2.0), (0.0, 25.0),
    ];
    for (x, z) in baeume {
        bauer.box_hinzufuegen(Vec3::new(x, 2.0, z), Vec3::new(0.68, 4.0, 0.68), rinde, None);
        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(Vec3::new(x, 4.6, z), Vec3::new(3.6, 2.2, 3.6), laub_a, None);
            bauer.box_hinzufuegen(Vec3::new(x + 0.5, 5.8, z - 0.4), Vec3::new(2.5, 1.9, 2.5), laub_b, None);
        }
    }
    for (bx, bz) in [(-5.5, -7.2), (5.5, -7.2), (-11.5, -7.2), (11.5, -7.2)] {
        bauer.box_hinzufuegen(Vec3::new(bx, 0.24, bz), Vec3::new(3.0, 0.44, 0.80), pflaster, None);
        bauer.box_hinzufuegen(Vec3::new(bx, 0.58, bz), Vec3::new(2.7, 0.46, 0.58), pflanze_gruen, None);
    }

    // Weite Gelaende-Umzaeunung (x: -38..38, z: -36..27) mit grossen Eingangs-Torpfeilern
    for (fz, off) in [(-36.0_f32, 0.0_f32), (27.0_f32, 4.2_f32)] {
        for i in -12..=12 {
            let fx = i as f32 * 3.1;
            if off > 0.0 && fx.abs() < off {
                continue;
            }
            let pfeiler = i % 2 == 0;
            bauer.box_hinzufuegen(
                Vec3::new(fx, if pfeiler { 0.90 } else { 0.80 }, fz),
                if pfeiler { Vec3::new(0.46, 1.8, 0.46) } else { Vec3::new(0.20, 1.6, 0.20) },
                if pfeiler { pflaster } else { holz },
                None,
            );
        }
        if off == 0.0 {
            for y in [0.60, 1.25] {
                bauer.box_hinzufuegen(Vec3::new(0.0, y, fz), Vec3::new(76.0, 0.14, 0.09), holz, None);
            }
        } else {
            for sx in [-21.0_f32, 21.0] {
                for y in [0.60, 1.25] {
                    bauer.box_hinzufuegen(Vec3::new(sx, y, fz), Vec3::new(33.5, 0.14, 0.09), holz, None);
                }
            }
        }
    }
    for fx in [-38.0_f32, 38.0] {
        for y in [0.60, 1.25] {
            bauer.box_hinzufuegen(Vec3::new(fx, y, -4.5), Vec3::new(0.09, 0.14, 63.0), holz, None);
        }
        for i in -10..=8 {
            let fz = i as f32 * 3.3;
            bauer.box_hinzufuegen(Vec3::new(fx, 0.85, fz), Vec3::new(0.32, 1.7, 0.32), holz_dunkel, None);
        }
    }
    for tx in [-4.2, 4.2] {
        bauer.box_hinzufuegen(Vec3::new(tx, 1.55, 27.0), Vec3::new(0.95, 3.1, 0.95), pflaster, None);
        bauer.box_hinzufuegen(Vec3::new(tx, 3.25, 27.0), Vec3::new(0.55, 0.38, 0.55), lampe_warm, None);
    }

    // =========================================================================
    // 5. Hintergrund: Vierspurige Autobahn / Highway (z = -56) & Gebirgskette
    // =========================================================================
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.03, -56.0), Vec3::new(270.0, 0.08, 14.5), asphalt, Some("Highway"));
    // Mittel-Leitplanke (Beton) & Aussen-Leitplanken (Stahl)
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.48, -56.0), Vec3::new(270.0, 0.88, 0.55), pflaster, None);
    for gz in [-48.6_f32, -63.4] {
        bauer.box_hinzufuegen(Vec3::new(0.0, 0.58, gz), Vec3::new(270.0, 0.28, 0.16), stahl, None);
    }
    // Weisse Fahrbahnmarkierungen
    for step in -14..=14 {
        let sx = step as f32 * 9.0;
        for lz in [-52.4_f32, -59.6] {
            bauer.box_hinzufuegen(Vec3::new(sx, 0.08, lz), Vec3::new(4.2, 0.02, 0.18), weiss_lack, None);
        }
    }
    // Autobahn-Leitpfosten entlang der Seitenstreifen
    for pi in -6..=6 {
        let px = pi as f32 * 20.0;
        for pz in [-48.2_f32, -63.8] {
            bauer.box_hinzufuegen(Vec3::new(px, 0.45, pz), Vec3::new(0.14, 0.90, 0.12), weiss_lack, None);
            bauer.box_hinzufuegen(Vec3::new(px, 0.72, pz), Vec3::new(0.16, 0.18, 0.14), dunkel, None);
        }
    }
    // Verstreute Gebirgs-Felsbrocken im Vorland (z = -72 bis -82)
    for (fx, fz, fs) in [
        (-85.0_f32, -74.0, 2.4),
        (-52.0, -78.0, 3.2),
        (-22.0, -73.0, 2.1),
        (14.0, -76.0, 2.8),
        (46.0, -80.0, 3.6),
        (78.0, -74.0, 2.6),
    ] {
        bauer.box_hinzufuegen(Vec3::new(fx, fs * 0.35, fz), Vec3::new(fs * 1.4, fs * 0.70, fs * 1.1), berg_fels, None);
    }
    // Autobahn-Laternen & Schilderbruecke
    for li in -4..=4 {
        let lx = li as f32 * 26.0;
        bauer.box_hinzufuegen(Vec3::new(lx, 4.2, -56.0), Vec3::new(0.24, 8.4, 0.24), stahl, None);
        bauer.box_hinzufuegen(Vec3::new(lx, 8.3, -56.0), Vec3::new(0.32, 0.22, 3.2), stahl, None);
        bauer.box_hinzufuegen(Vec3::new(lx, 8.15, -54.5), Vec3::new(0.45, 0.12, 0.35), lampe_warm, None);
        bauer.box_hinzufuegen(Vec3::new(lx, 8.15, -57.5), Vec3::new(0.45, 0.12, 0.35), lampe_warm, None);
    }
    // Autobahn-Schilderbruecke bei x = -14.0
    bauer.box_hinzufuegen(Vec3::new(-14.0, 3.6, -48.3), Vec3::new(0.45, 7.2, 0.45), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-14.0, 3.6, -63.7), Vec3::new(0.45, 7.2, 0.45), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-14.0, 7.1, -56.0), Vec3::new(0.45, 0.55, 16.0), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-14.0, 6.9, -56.0), Vec3::new(0.20, 1.85, 7.4), schild_blau, None);
    bauer.box_hinzufuegen(Vec3::new(-13.85, 6.9, -56.0), Vec3::new(0.06, 0.28, 5.2), weiss_lack, None);

    // Majestätische Bergkette im Hintergrund (z = -84 bis -122)
    let berge: [(f32, f32, f32, f32); 11] = [
        (-115.0, -96.0, 36.0, 36.0),
        (-92.0, -88.0, 28.0, 30.0),
        (-68.0, -98.0, 44.0, 42.0),
        (-42.0, -92.0, 32.0, 34.0),
        (-18.0, -104.0, 56.0, 48.0),
        (8.0, -94.0, 38.0, 36.0),
        (32.0, -106.0, 52.0, 46.0),
        (58.0, -92.0, 34.0, 34.0),
        (82.0, -100.0, 46.0, 42.0),
        (106.0, -90.0, 30.0, 32.0),
        (124.0, -102.0, 40.0, 38.0),
    ];
    for (bx, bz, h, w) in berge {
        let h1 = h * 0.42;
        let h2 = h * 0.36;
        let h3 = h * 0.22;
        bauer.box_hinzufuegen(Vec3::new(bx, h1 * 0.5, bz), Vec3::new(w, h1, w * 0.85), berg_basis, Some("Bergmassiv"));
        bauer.box_hinzufuegen(Vec3::new(bx + w * 0.04, h1 + h2 * 0.5, bz - 1.5), Vec3::new(w * 0.68, h2, w * 0.58), berg_fels, None);
        bauer.box_hinzufuegen(Vec3::new(bx + w * 0.05, h1 + h2 + h3 * 0.5, bz - 2.5), Vec3::new(w * 0.34, h3, w * 0.30), schnee, None);
    }
    // Seitenhuegel fuer geschlossenes Tal-Panorama
    for (hx, hz, hw, hh) in [(-125.0_f32, -25.0, 26.0, 18.0), (125.0_f32, -25.0, 26.0, 20.0)] {
        bauer.box_hinzufuegen(Vec3::new(hx, hh * 0.5, hz), Vec3::new(hw, hh, 110.0), berg_basis, None);
    }
}

pub fn sammel_szene_boxen(zustand: Option<&StationZustand>) -> Vec<SzeneBox> {
    let mut bauer = SzeneBauer {
        nur_fuer_pathtracer: true,
        eintraege: Vec::with_capacity(520),
    };
    baue_statische_geometrie(&mut bauer);
    let mut boxen: Vec<SzeneBox> = bauer
        .eintraege
        .into_iter()
        .map(|e| {
            let half = e.size * 0.5;
            SzeneBox {
                min: e.center - half,
                max: e.center + half,
                farbe: e.info.farbe.to_linear(),
                roughness: e.info.roughness,
                metallic: e.info.metallic,
                emissive: e.info.emissive,
            }
        })
        .collect();

    if let Some(st) = zustand {
        for eintrag in &st.zwinger {
            let Some(tier) = &eintrag.tier else {
                continue;
            };
            let farbe = tier_farbe(&tier.name).to_linear();
            let hx = 2.4 + eintrag.platz as f32 * 1.45;
            boxen.push(SzeneBox {
                min: Vec3::new(hx - 0.25, 2.02, -23.2 - 0.38),
                max: Vec3::new(hx + 0.25, 2.38, -23.2 + 0.38),
                farbe,
                roughness: 0.45,
                metallic: 0.0,
                emissive: 0.0,
            });
        }
    }

    boxen
}

pub fn sammel_kollisions_boxen() -> Vec<KollisionsAabb> {
    let mut bauer = SzeneBauer {
        nur_fuer_pathtracer: true,
        eintraege: Vec::with_capacity(520),
    };
    baue_statische_geometrie(&mut bauer);
    bauer
        .eintraege
        .into_iter()
        .filter_map(|e| {
            let half = e.size * 0.5;
            let min = e.center - half;
            let max = e.center + half;
            // Boeden/Stufen (<= 0.35 m) und Tuerstuerze/Decken (>= 2.0 m) ueberspringen
            if min.y < 1.95 && max.y > 0.35 {
                Some(KollisionsAabb {
                    min_x: min.x,
                    max_x: max.x,
                    min_z: min.z,
                    max_z: max.z,
                })
            } else {
                None
            }
        })
        .collect()
}

fn szene_aufbauen(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
    bib: Res<PbrMaterialBibliothek>,
) {
    let mut bauer = SzeneBauer {
        nur_fuer_pathtracer: false,
        eintraege: Vec::with_capacity(512),
    };
    baue_statische_geometrie(&mut bauer);

    // Performance-Optimierung: 1 gemeinsames Unit-Cuboid-Mesh per Scale-Transform (GPU Instancing!)
    let einheits_quader = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let mut uni_cache: Vec<([u8; 4], u8, u8, u8, Handle<StandardMaterial>)> = Vec::new();

    let mut hole_uni_mat = |info: BoxMatInfo| -> Handle<StandardMaterial> {
        let srgb = info.farbe.to_srgba();
        let key = [
            (srgb.red * 255.0) as u8,
            (srgb.green * 255.0) as u8,
            (srgb.blue * 255.0) as u8,
            (srgb.alpha * 255.0) as u8,
        ];
        let rq = (info.roughness * 100.0) as u8;
        let mq = (info.metallic * 100.0) as u8;
        let eq = (info.emissive * 10.0) as u8;
        if let Some((_, _, _, _, h)) = uni_cache
            .iter()
            .find(|(k, r, m, e, _)| *k == key && *r == rq && *m == mq && *e == eq)
        {
            return h.clone();
        }
        let emissive_color = if info.emissive > 0.0 {
            let lin = info.farbe.to_linear();
            LinearRgba::rgb(
                lin.red * info.emissive,
                lin.green * info.emissive,
                lin.blue * info.emissive,
            )
        } else {
            LinearRgba::BLACK
        };
        let h = materialien.add(StandardMaterial {
            base_color: info.farbe,
            perceptual_roughness: info.roughness,
            metallic: info.metallic,
            emissive: emissive_color,
            ..default()
        });
        uni_cache.push((key, rq, mq, eq, h.clone()));
        h
    };

    for e in bauer.eintraege {
        let mat_handle = match e.info.tex {
            PbrTexTyp::Gras => bib.gras.clone(),
            PbrTexTyp::Pflaster => bib.pflaster.clone(),
            PbrTexTyp::Putz => bib.putz.clone(),
            PbrTexTyp::PutzInnen => bib.putz_innen.clone(),
            PbrTexTyp::Ziegel => bib.ziegel.clone(),
            PbrTexTyp::Holz => bib.holz.clone(),
            PbrTexTyp::HolzDunkel => bib.holz_dunkel.clone(),
            PbrTexTyp::KachelnHell => bib.kacheln_hell.clone(),
            PbrTexTyp::KachelnKalt => bib.kacheln_kalt.clone(),
            PbrTexTyp::BetonDunkel => bib.beton_dunkel.clone(),
            PbrTexTyp::Stahl => bib.stahl.clone(),
            PbrTexTyp::EisenDunkel => bib.eisen_dunkel.clone(),
            PbrTexTyp::Rinde => bib.rinde.clone(),
            PbrTexTyp::LaubA => bib.laub_a.clone(),
            PbrTexTyp::LaubB => bib.laub_b.clone(),
            PbrTexTyp::Unifarben => hole_uni_mat(e.info),
        };

        let mut ec = commands.spawn((
            Mesh3d(einheits_quader.clone()),
            MeshMaterial3d(mat_handle),
            Transform::from_translation(e.center).with_scale(e.size),
        ));
        if let Some(n) = e.name {
            ec.insert(Name::new(n));
        }
    }

    // Ziegel-Pyramiden-Daecher der Zwingerhaeuser
    let dach_mesh = meshes.add(
        bevy::prelude::Cone::new(3.0, 1.40)
            .mesh()
            .resolution(4)
            .build(),
    );
    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        commands.spawn((
            Mesh3d(dach_mesh.clone()),
            MeshMaterial3d(bib.ziegel.clone()),
            Transform::from_xyz(x, 3.68, ZWINGER_Z)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
        if platz % 2 == 0 {
            commands.spawn((
                PointLight {
                    color: Color::srgb_u8(255, 198, 128),
                    intensity: 6_500.0,
                    range: 10.0,
                    ..default()
                },
                Transform::from_xyz(x + 0.92, 2.18, ZWINGER_Z + 2.05),
            ));
        }
    }

    // Interaktive Schlachthaus-Stahlschiebetuer (auch in RT/PT sichtbar!)
    commands.spawn((
        Name::new("Schlachthaustuer"),
        SchlachthausTuer {
            offen: true,
            x_offen: 9.05,
            x_zu: 5.00,
        },
        RtFigurProxy {
            teile: vec![RtProxyBox {
                offset: Vec3::ZERO,
                half_extents: Vec3::new(1.65, 1.575, 0.06),
                farbe: Color::srgb_u8(204, 210, 218).to_linear(),
                roughness: 0.24,
                metallic: 0.90,
                emissive: 0.0,
            }],
        },
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(bib.stahl.clone()),
        Transform::from_xyz(9.05, 1.75, -18.25).with_scale(Vec3::new(3.30, 3.15, 0.12)),
    ));

    // Animierte Schlachthaus-Haken + Lagerboxen (1:1 zu den 8 Zwingern)
    let marker_mesh = meshes.add(Cuboid::new(0.50, 0.34, 0.76));
    let platzhalter_mat = bib.stahl.clone();
    for platz in 0..ANZAHL_ZWINGER {
        let hx = 2.4 + platz as f32 * 1.45;
        commands
            .spawn((
                SchwingHaken {
                    phase: platz as f32 * 0.75,
                },
                Transform::from_xyz(hx, 4.40, -23.2),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(einheits_quader.clone()),
                    MeshMaterial3d(bib.stahl.clone()),
                    Transform::from_xyz(0.0, -0.95, 0.0).with_scale(Vec3::new(0.07, 1.90, 0.07)),
                ));
                p.spawn((
                    Name::new(format!("Lagerbox {}", platz)),
                    Mesh3d(einheits_quader.clone()),
                    MeshMaterial3d(bib.stahl.clone()),
                    Transform::from_xyz(0.0, -2.18, 0.0).with_scale(Vec3::new(0.72, 0.54, 0.72)),
                ));
                p.spawn((
                    Name::new(format!("LagerboxMarker {}", platz)),
                    LagerboxMarker { platz },
                    Mesh3d(marker_mesh.clone()),
                    MeshMaterial3d(platzhalter_mat.clone()),
                    Transform::from_xyz(0.0, -2.18, 0.0),
                    Visibility::Hidden,
                ));
            });
    }

    // Animierte rotierende Schlachthaus-Warnleuchte + pulsierendes PointLight
    let rot_lampe_mat = hole_uni_mat(BoxMatInfo::leuchtend(Color::srgb_u8(255, 52, 36), 6.0));
    commands
        .spawn((
            SchlachthausWarnleuchte,
            Transform::from_xyz(3.2, 3.65, -18.22),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(einheits_quader.clone()),
                MeshMaterial3d(rot_lampe_mat.clone()),
                Transform::from_scale(Vec3::new(0.24, 0.24, 0.20)),
            ));
            p.spawn((
                Mesh3d(einheits_quader.clone()),
                MeshMaterial3d(bib.eisen_dunkel.clone()),
                Transform::from_xyz(0.0, 0.0, 0.05).with_scale(Vec3::new(0.28, 0.06, 0.09)),
            ));
        });
    commands.spawn((
        SchlachthausWarnlicht,
        PointLight {
            color: Color::srgb_u8(255, 52, 34),
            intensity: 6_500.0,
            range: 7.5,
            ..default()
        },
        Transform::from_xyz(3.2, 3.65, -17.95),
    ));

    // Animierter Industrie-Abluftventilator in der Schlachthaus-Rueckwand (x = 11.8, y = 3.85, z = -27.62)
    commands.spawn((
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(bib.eisen_dunkel.clone()),
        Transform::from_xyz(11.8, 3.85, -27.68).with_scale(Vec3::new(1.45, 1.45, 0.16)),
    ));
    commands
        .spawn((
            DrehVentilator,
            Transform::from_xyz(11.8, 3.85, -27.56),
            Visibility::default(),
        ))
        .with_children(|p| {
            for winkel in [0.0_f32, std::f32::consts::FRAC_PI_3, -std::f32::consts::FRAC_PI_3] {
                p.spawn((
                    Mesh3d(einheits_quader.clone()),
                    MeshMaterial3d(bib.stahl.clone()),
                    Transform::from_rotation(Quat::from_rotation_z(winkel))
                        .with_scale(Vec3::new(1.18, 0.20, 0.05)),
                ));
            }
        });

    // Animierte Foyer-/Wartezimmer-Wanduhr (z = -14.36, x = 8.0, y = 3.20)
    let weiss_mat = hole_uni_mat(BoxMatInfo::matte(Color::srgb_u8(248, 242, 232)));
    let dunkel_mat = hole_uni_mat(BoxMatInfo::matte(Color::srgb_u8(36, 32, 30)));
    let uhr_scheibe = meshes.add(Cylinder::new(0.40, 0.05));
    commands.spawn((
        Mesh3d(uhr_scheibe),
        MeshMaterial3d(weiss_mat),
        Transform::from_xyz(8.0, 3.20, -14.36)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    ));
    commands.spawn((
        UhrenZeiger { schnell: true },
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(dunkel_mat.clone()),
        Transform::from_xyz(8.0, 3.20, -14.32).with_scale(Vec3::new(0.035, 0.30, 0.02)),
    ));
    commands.spawn((
        UhrenZeiger { schnell: false },
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(dunkel_mat),
        Transform::from_xyz(8.0, 3.20, -14.31).with_scale(Vec3::new(0.045, 0.20, 0.02)),
    ));

    // Animierte EKG-Puls-LED am Monitor im Behandlungszimmer
    let ekg_led_mat = hole_uni_mat(BoxMatInfo::leuchtend(Color::srgb_u8(80, 255, 140), 5.5));
    commands.spawn((
        EkgPulsLed,
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(ekg_led_mat),
        Transform::from_xyz(-5.60, 1.56, -24.04).with_scale(Vec3::splat(0.06)),
    ));

    // Animiertes Brunnenwasser (x = 0.0, z = 16.5)
    let wasser_mat = materialien.add(StandardMaterial {
        base_color: Color::srgba_u8(105, 185, 220, 195),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        reflectance: 0.90,
        ..default()
    });
    commands.spawn((
        BrunnenWasser { basis_y: 0.62 },
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(wasser_mat),
        Transform::from_xyz(0.0, 0.62, 16.5).with_scale(Vec3::new(2.9, 0.14, 2.9)),
    ));

    // Organische mehrteilige Baumkronen mit sanfter Windanimation (18 Baeume)
    let krone_mesh = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let baeume = [
        (-31.0, -24.0), (-31.0, -8.0), (-31.0, 14.0), (-26.0, 23.0),
        (31.0, -24.0), (31.0, -8.0), (31.0, 14.0), (26.0, 23.0),
        (-20.0, -32.0), (0.0, -33.0), (20.0, -32.0), (-12.5, 23.5),
        (12.5, 23.5), (-25.0, -14.0), (25.0, -14.0), (-33.0, 2.0),
        (33.0, 2.0), (0.0, 25.0),
    ];
    for (idx, (x, z)) in baeume.iter().enumerate() {
        let ph = idx as f32 * 0.65;
        commands.spawn((
            BaumKroneWind { basis_x: *x, phase: ph },
            Mesh3d(krone_mesh.clone()),
            MeshMaterial3d(bib.laub_a.clone()),
            Transform::from_xyz(*x, 4.6, *z).with_scale(Vec3::new(2.10, 1.65, 2.10)),
        ));
        commands.spawn((
            BaumKroneWind { basis_x: *x + 0.95, phase: ph + 1.0 },
            Mesh3d(krone_mesh.clone()),
            MeshMaterial3d(bib.laub_b.clone()),
            Transform::from_xyz(*x + 0.95, 5.35, *z + 0.7).with_scale(Vec3::splat(1.45)),
        ));
        commands.spawn((
            BaumKroneWind { basis_x: *x - 0.85, phase: ph + 2.0 },
            Mesh3d(krone_mesh.clone()),
            MeshMaterial3d(bib.laub_b.clone()),
            Transform::from_xyz(*x - 0.85, 5.65, *z - 0.65).with_scale(Vec3::splat(1.18)),
        ));
    }

    // Reflektierendes Glas fuer breite Panorama-Fenster & Doppeltuer
    let glas_mat = materialien.add(StandardMaterial {
        base_color: Color::srgba_u8(230, 212, 185, 68),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.06,
        metallic: 0.1,
        reflectance: 0.85,
        ..default()
    });
    for sx in [-9.0, 9.0] {
        commands.spawn((
            Mesh3d(einheits_quader.clone()),
            MeshMaterial3d(glas_mat.clone()),
            Transform::from_xyz(sx, 2.28, -8.12).with_scale(Vec3::new(10.4, 2.12, 0.04)),
        ));
    }
    for sx in [-2.05, 2.05] {
        commands.spawn((
            Mesh3d(einheits_quader.clone()),
            MeshMaterial3d(glas_mat.clone()),
            Transform::from_xyz(sx, 1.75, -7.15).with_scale(Vec3::new(0.03, 3.10, 1.55)),
        ));
    }

    // Helle Raumlichter (PointLight) im grossen 32 x 5.2 x 20 m Gebaeude
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(255, 236, 206),
            intensity: 145_000.0,
            range: 26.0,
            ..default()
        },
        Transform::from_xyz(0.0, 4.7, -11.2),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(255, 240, 220),
            intensity: 105_000.0,
            range: 22.0,
            ..default()
        },
        Transform::from_xyz(0.0, 4.7, -16.5),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(250, 252, 255),
            intensity: 165_000.0,
            range: 24.0,
            ..default()
        },
        Transform::from_xyz(-8.0, 4.7, -23.2),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(190, 220, 255),
            intensity: 85_000.0,
            range: 22.0,
            ..default()
        },
        Transform::from_xyz(8.0, 4.7, -23.2),
    ));
    for (lx, lz) in [(-3.6, 22.0), (3.6, 22.0), (-3.6, 12.5), (3.6, 12.5), (-3.6, -5.5), (3.6, -5.5)] {
        commands.spawn((
            PointLight {
                color: Color::srgb_u8(255, 202, 136),
                intensity: 20_000.0,
                range: 15.0,
                ..default()
            },
            Transform::from_xyz(lx, 3.88, lz),
        ));
    }

    // Haupt-Sonnenlicht mit 4 Shadow-Cascades bis 220 m (fuer Berge & Highway)
    commands.spawn((
        SonneLicht,
        DirectionalLight {
            illuminance: 17_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            maximum_distance: 220.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(14.0, 16.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sammel_szene_boxen_ohne_tiere() {
        let boxen = sammel_szene_boxen(None);
        assert!(
            boxen.len() > 260 && boxen.len() < 1600,
            "unerwartete Box-Anzahl: {}",
            boxen.len()
        );
    }

    #[test]
    fn test_kollision_tueren_frei_und_waende_blockiert() {
        let welt = KollisionsWelt {
            statisch: sammel_kollisions_boxen(),
            schlachthaus_tuer_zu: false,
        };
        // Alle wichtigen Tuerdurchgaenge & das Eingangstor muessen frei begehbar sein
        for p in [
            Vec3::new(0.0, 1.65, 27.0),   // Eingangstor
            Vec3::new(0.0, 1.65, -8.12),  // Haupteingang Klinik
            Vec3::new(0.0, 1.65, -14.50), // Foyer -> Zentralflur
            Vec3::new(-7.5, 1.65, -18.50),// Flur -> Behandlungszimmer
            Vec3::new(5.0, 1.65, -18.50), // Flur -> Schlachthaus (offene Tuer)
        ] {
            let geloest = welt.loese_xz(p, 0.36);
            assert!(
                (geloest.x - p.x).abs() < 1e-4 && (geloest.z - p.z).abs() < 1e-4,
                "Durchgang bei {:?} blockiert -> {:?}",
                p,
                geloest
            );
        }

        // Solide Aussenwand & geschlossene Schlachthaustuer muessen abweisen
        let wand = Vec3::new(-15.88, 1.65, -18.0);
        assert!((welt.loese_xz(wand, 0.36) - wand).length() > 0.25);

        let mut welt_zu = welt;
        welt_zu.schlachthaus_tuer_zu = true;
        let tuer_mitte = Vec3::new(5.0, 1.65, -18.30);
        assert!((welt_zu.loese_xz(tuer_mitte, 0.36) - tuer_mitte).length() > 0.25);
    }

    #[test]
    fn test_boden_hoehe_klinik_und_hof() {
        let welt = KollisionsWelt::default();
        assert!((welt.boden_hoehe(0.0, -12.0) - 0.165).abs() < 1e-4);
        assert!((welt.boden_hoehe(8.0, -23.0) - 0.165).abs() < 1e-4);
        assert!((welt.boden_hoehe(0.0, 10.0) - 0.0).abs() < 1e-4);
    }
}
