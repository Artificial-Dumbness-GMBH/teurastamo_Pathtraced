use bevy::{
    light::CascadeShadowConfigBuilder,
    prelude::*,
};

use crate::{
    animationen::{
        BaumKroneWind, BrunnenWasser, DrehVentilator, EkgPulsLed, SchlachthausWarnleuchte,
        SchlachthausWarnlicht, SchwingHaken, UhrenZeiger,
    },
    protokoll::StationZustand,
    sync::{tier_farbe, LagerboxMarker},
    texturen::PbrMaterialBibliothek,
};

pub const ANZAHL_ZWINGER: usize = 8;
pub const ZWINGER_ABSTAND: f32 = 4.0;
pub const ZWINGER_Z: f32 = 1.5;

#[derive(Component)]
pub struct SonneLicht;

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
        app.add_systems(Startup, szene_aufbauen);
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
    let heu_gold = BoxMatInfo::matte(Color::srgb_u8(216, 178, 88));
    let lager_box_mat = BoxMatInfo::pbr(Color::srgb_u8(172, 180, 190), 0.42, 0.35, PbrTexTyp::Stahl);
    let lampe_weiss = BoxMatInfo::leuchtend(Color::srgb_u8(255, 246, 224), 4.5);
    let lampe_warm = BoxMatInfo::leuchtend(Color::srgb_u8(255, 204, 128), 4.0);
    let lampe_cyan = BoxMatInfo::leuchtend(Color::srgb_u8(180, 232, 255), 3.2);
    let lampe_gruen = BoxMatInfo::leuchtend(Color::srgb_u8(70, 235, 130), 3.2);
    let pflanze_gruen = BoxMatInfo::matte(Color::srgb_u8(122, 146, 68));
    let inventar_gruen = BoxMatInfo::matte(Color::srgb_u8(84, 168, 108));
    let inventar_amber = BoxMatInfo::matte(Color::srgb_u8(230, 152, 54));
    let inventar_rot = BoxMatInfo::matte(Color::srgb_u8(214, 78, 56));
    let wasser_blau = BoxMatInfo::matte(Color::srgb_u8(116, 186, 218));

    // =========================================================================
    // 1. Gelaende (16x16 x 6m fuer Raster; im Pathtracer analytische Bodenebene!)
    // =========================================================================
    if !bauer.nur_fuer_pathtracer {
        for gx in 0..16 {
            for gz in 0..16 {
                let x = (gx as f32 - 7.5) * 6.0;
                let z = (gz as f32 - 7.5) * 6.0;
                let mat = if (gx + gz) % 2 == 0 { gras_a } else { gras_b };
                bauer.box_hinzufuegen(Vec3::new(x, -0.05, z), Vec3::new(6.0, 0.1, 6.0), mat, None);
            }
        }
    }

    // Durchgehende Hof-Pflasterung: Promenade vor Zwingern, Allee zum Tor, Vorplatz vor Klinik
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.02, 4.4),
        Vec3::new(34.0, 0.05, 3.0),
        pflaster,
        Some("Hofpromenade"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.02, 6.2),
        Vec3::new(5.2, 0.05, 25.0),
        pflaster,
        Some("Hauptzufahrt"),
    );
    // Zufahrt zum Liefer-Tor rechts (Schlachthaus-Laderampe)
    bauer.box_hinzufuegen(
        Vec3::new(11.5, 0.02, -4.0),
        Vec3::new(7.5, 0.05, 19.0),
        pflaster,
        None,
    );

    // =========================================================================
    // 2. Acht Zwingerhaeuser mit eingezaeuntem Front-Auslauf (z = 1.5, Abstand 4.0)
    // =========================================================================
    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        // Sandstein-Sockel & Boden fuer Auslauf
        bauer.box_hinzufuegen(Vec3::new(x, 0.06, ZWINGER_Z), Vec3::new(3.3, 0.12, 3.4), pflaster, None);
        bauer.box_hinzufuegen(Vec3::new(x, 0.03, ZWINGER_Z + 2.3), Vec3::new(3.3, 0.06, 1.8), pflaster, None);

        // Hauskoerper (3.0 x 2.5 x 3.2 m) mit dunklen Holz-Eckbalken
        bauer.box_hinzufuegen(
            Vec3::new(x, 1.37, ZWINGER_Z),
            Vec3::new(3.0, 2.5, 3.2),
            putz_aussen,
            Some(&format!("Zwinger {}", platz)),
        );
        for (bx, bz) in [(-1.46, -1.56), (1.46, -1.56), (-1.46, 1.56), (1.46, 1.56)] {
            bauer.box_hinzufuegen(Vec3::new(x + bx, 1.37, ZWINGER_Z + bz), Vec3::new(0.14, 2.52, 0.14), holz_dunkel, None);
        }
        bauer.box_hinzufuegen(Vec3::new(x, 2.66, ZWINGER_Z), Vec3::new(3.25, 0.12, 3.45), holz_dunkel, None);

        // Tuer, Sturz & Seitenfenster
        bauer.box_hinzufuegen(Vec3::new(x, 0.92, ZWINGER_Z + 1.62), Vec3::new(1.04, 1.60, 0.08), holz, None);
        bauer.box_hinzufuegen(Vec3::new(x, 1.76, ZWINGER_Z + 1.64), Vec3::new(1.26, 0.12, 0.12), holz_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(x + 1.52, 1.48, ZWINGER_Z), Vec3::new(0.06, 0.72, 0.92), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(x + 1.54, 1.10, ZWINGER_Z), Vec3::new(0.12, 0.08, 1.04), pflaster, None);

        // Front-Auslauf-Zaun (Metallgitter + Eckpfosten)
        for fx in [x - 1.55, x + 1.55] {
            bauer.box_hinzufuegen(Vec3::new(fx, 0.52, ZWINGER_Z + 2.3), Vec3::new(0.06, 0.94, 1.8), eisen_dunkel, None);
            bauer.box_hinzufuegen(Vec3::new(fx, 0.56, ZWINGER_Z + 3.18), Vec3::new(0.10, 1.04, 0.10), eisen_dunkel, None);
        }
        // Niedrige Frontbarriere mit offener Durchgangsseite
        bauer.box_hinzufuegen(Vec3::new(x - 0.95, 0.52, ZWINGER_Z + 3.18), Vec3::new(1.2, 0.94, 0.06), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(x + 1.15, 0.52, ZWINGER_Z + 3.18), Vec3::new(0.8, 0.94, 0.06), eisen_dunkel, None);

        // Schlafmatte & Edelstahl-Naepfe im Auslauf
        bauer.box_hinzufuegen(Vec3::new(x - 0.85, 0.10, ZWINGER_Z + 2.45), Vec3::new(0.85, 0.07, 0.65), orange_stoff, None);
        bauer.box_hinzufuegen(Vec3::new(x + 0.85, 0.12, ZWINGER_Z + 2.25), Vec3::new(0.30, 0.11, 0.30), stahl, None);
        bauer.box_hinzufuegen(Vec3::new(x + 1.22, 0.12, ZWINGER_Z + 2.25), Vec3::new(0.30, 0.11, 0.30), stahl, None);
        // Wandlaterne + Namensschild
        bauer.box_hinzufuegen(Vec3::new(x + 0.80, 1.92, ZWINGER_Z + 1.66), Vec3::new(0.15, 0.24, 0.12), lampe_warm, None);
        bauer.box_hinzufuegen(Vec3::new(x - 0.80, 1.78, ZWINGER_Z + 1.63), Vec3::new(0.46, 0.24, 0.04), weiss_lack, None);

        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(Vec3::new(x, 2.92, ZWINGER_Z), Vec3::new(3.4, 0.50, 3.6), ziegel, None);
            bauer.box_hinzufuegen(Vec3::new(x, 3.40, ZWINGER_Z), Vec3::new(2.0, 0.46, 2.1), ziegel, None);
        }
    }

    // =========================================================================
    // 3. Grosses Hauptgebaeude: Tierheim-Klinik + integriertes Schlachthaus hinten
    //    20.0 x 4.2 x 12.0 m bei z = -12.0 (x in [-10, 10], z in [-18, -6])
    // =========================================================================
    // Fundament + breite Eingangsstufen + Laderampe rechts
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.06, -12.0), Vec3::new(21.0, 0.18, 12.8), pflaster, Some("Klinik Fundament"));
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.05, -5.28), Vec3::new(3.8, 0.10, 0.70), pflaster, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.10, -5.65), Vec3::new(3.6, 0.09, 0.50), pflaster, None);
    // Laderampe hinter/neben Schlachthaus (rechts aussen)
    bauer.box_hinzufuegen(Vec3::new(11.3, 0.35, -14.8), Vec3::new(2.4, 0.70, 4.2), beton_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(11.3, 0.72, -12.8), Vec3::new(2.4, 0.06, 0.14), warn_orange, None);

    // Klinik-Boden (Vorderbereich, Flur, Behandlungszimmer)
    bauer.box_hinzufuegen(Vec3::new(-5.0, 0.155, -12.0), Vec3::new(9.8, 0.02, 11.7), kacheln_hell, None);
    bauer.box_hinzufuegen(Vec3::new(5.0, 0.155, -8.9), Vec3::new(9.8, 0.02, 5.6), kacheln_hell, None);
    // Kalter feuchter Schlachthaus-Betonboden + breite Edelstahl-Ablaufrinne
    bauer.box_hinzufuegen(Vec3::new(5.0, 0.155, -14.8), Vec3::new(9.6, 0.02, 5.8), beton_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(5.0, 0.17, -14.8), Vec3::new(0.55, 0.015, 4.6), stahl, None);

    // Flachdach + industrielle Attika + Dachlueftungsrohre & Schlachthaus-Schlot
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.44, -12.0), Vec3::new(20.6, 0.20, 12.6), eisen_dunkel, Some("Klinik Dach"));
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.58, -5.75), Vec3::new(20.8, 0.16, 0.18), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.58, -18.25), Vec3::new(20.8, 0.16, 0.18), eisen_dunkel, None);
    // Lueftungsanlage & Kamin auf dem Dach ueber dem Schlachthaus
    bauer.box_hinzufuegen(Vec3::new(5.2, 4.95, -14.8), Vec3::new(2.4, 0.85, 1.8), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(7.4, 5.45, -16.2), Vec3::new(0.65, 1.85, 0.65), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(2.2, 4.78, -14.8), Vec3::new(4.2, 0.42, 0.45), stahl, None);

    // Aussenwaende (Hoehe 4.20 m: y in [0.15, 4.35], Mitte y = 2.25) + Stahl-H-Traeger Pilaster
    bauer.box_hinzufuegen(Vec3::new(0.0, 2.25, -17.88), Vec3::new(20.0, 4.20, 0.26), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(-9.88, 2.25, -12.0), Vec3::new(0.26, 4.20, 12.0), putz_aussen, None);
    // Ostwand mit Hintertuer/Laderampe-Tor (x=9.88)
    bauer.box_hinzufuegen(Vec3::new(9.88, 2.25, -8.9), Vec3::new(0.26, 4.20, 6.2), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(9.88, 3.65, -14.8), Vec3::new(0.26, 1.40, 5.8), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(9.88, 2.25, -17.0), Vec3::new(0.26, 4.20, 1.8), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(9.88, 2.25, -12.6), Vec3::new(0.26, 4.20, 1.2), putz_aussen, None);
    // Industrielles Rolltor zur Laderampe (halb geoeffnet / gerahmt)
    bauer.box_hinzufuegen(Vec3::new(9.92, 2.55, -14.8), Vec3::new(0.14, 0.80, 2.8), stahl, None);
    for px in [-9.95, -5.0, 5.0, 9.95] {
        bauer.box_hinzufuegen(Vec3::new(px, 2.25, -5.95), Vec3::new(0.22, 4.22, 0.22), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(px, 2.25, -18.02), Vec3::new(0.22, 4.22, 0.22), eisen_dunkel, None);
    }

    // Kalte gekachelte Innenwaende fuer das Schlachthaus hinten rechts
    bauer.box_hinzufuegen(Vec3::new(5.0, 2.25, -17.72), Vec3::new(9.5, 4.10, 0.05), kacheln_kalt, None);
    bauer.box_hinzufuegen(Vec3::new(0.16, 2.25, -14.8), Vec3::new(0.05, 4.10, 5.8), kacheln_kalt, None);

    // Vorderfassade (z = -6.12): 2.6 x 2.8 m Eingang, grosses Vordach, Panorama-Fenster
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.65, -6.12), Vec3::new(2.6, 1.40, 0.26), putz_aussen, None);
    for sx in [-1.95, 1.95, -9.35, 9.35] {
        bauer.box_hinzufuegen(Vec3::new(sx, 2.25, -6.12), Vec3::new(1.3, 4.20, 0.26), putz_aussen, None);
    }
    for sx in [-5.65, 5.65] {
        bauer.box_hinzufuegen(Vec3::new(sx, 0.55, -6.12), Vec3::new(6.1, 0.80, 0.26), putz_aussen, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 3.65, -6.12), Vec3::new(6.1, 1.40, 0.26), putz_aussen, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 0.98, -6.12), Vec3::new(6.1, 0.08, 0.30), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 2.94, -6.12), Vec3::new(6.1, 0.08, 0.30), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 1.96, -6.12), Vec3::new(0.09, 1.95, 0.28), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 0.92, -5.94), Vec3::new(6.2, 0.07, 0.14), pflaster, None);
    }
    // Grosses Eingangs-Vordach + beleuchtetes Klinik-/Tierheim-Schild
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.12, -5.05), Vec3::new(4.6, 0.16, 2.0), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.02, -5.05), Vec3::new(2.2, 0.04, 0.50), lampe_warm, None);
    for sx in [-1.36, 1.36] {
        bauer.box_hinzufuegen(Vec3::new(sx, 1.54, -5.42), Vec3::new(0.07, 2.75, 1.25), eisen_dunkel, None);
    }
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.74, -5.92), Vec3::new(2.8, 0.82, 0.12), weiss_lack, Some("Klinikschild"));
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.74, -5.84), Vec3::new(0.62, 0.18, 0.04), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.74, -5.84), Vec3::new(0.18, 0.62, 0.04), warn_orange, None);

    // Zwischenwand Vorderbereich <-> Flur (z = -9.60, 3.2 m breiter Durchgang)
    bauer.box_hinzufuegen(Vec3::new(-5.7, 2.25, -9.60), Vec3::new(8.2, 4.20, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(5.7, 2.25, -9.60), Vec3::new(8.2, 4.20, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.65, -9.60), Vec3::new(3.2, 1.40, 0.22), putz_innen, None);

    // Trennwand Behandlungszimmer <-> Schlachthausraum
    bauer.box_hinzufuegen(Vec3::new(0.0, 2.25, -14.8), Vec3::new(0.26, 4.20, 6.0), putz_innen, None);

    // Flur-Rueckwand Behandlungszimmer (z = -11.80, Tuer bei x = -4.8, 1.3 x 2.4 m)
    bauer.box_hinzufuegen(Vec3::new(-7.625, 2.25, -11.80), Vec3::new(4.35, 4.20, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-2.075, 2.25, -11.80), Vec3::new(4.15, 4.20, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-4.8, 3.45, -11.80), Vec3::new(1.30, 1.80, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-5.48, 1.35, -12.46), Vec3::new(0.07, 2.35, 1.24), weiss_lack, None);

    // Flur-Rueckwand Schlachthausraum (z = -11.80, Stahltuer 2.6 x 2.6 m bei x = 4.8)
    bauer.box_hinzufuegen(Vec3::new(1.75, 2.25, -11.80), Vec3::new(3.50, 4.20, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(7.95, 2.25, -11.80), Vec3::new(3.70, 4.20, 0.24), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(4.80, 3.55, -11.80), Vec3::new(2.60, 1.60, 0.24), putz_innen, None);
    // Schwerer Stahlrahmen, Warnstreifen, I-Traeger-Laufschiene, aufgeschobene Stahltuer
    for sx in [3.44, 6.16] {
        bauer.box_hinzufuegen(Vec3::new(sx, 1.46, -11.72), Vec3::new(0.14, 2.64, 0.28), eisen_dunkel, None);
        for wy in [0.50, 1.35, 2.20] {
            bauer.box_hinzufuegen(Vec3::new(sx, wy, -11.57), Vec3::new(0.15, 0.30, 0.03), warn_orange, None);
        }
    }
    bauer.box_hinzufuegen(Vec3::new(4.80, 2.82, -11.72), Vec3::new(2.86, 0.16, 0.28), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(6.1, 2.98, -11.62), Vec3::new(5.6, 0.12, 0.14), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(7.55, 1.46, -11.60), Vec3::new(2.55, 2.58, 0.09), stahl, Some("Schlachthaustuer"));

    // Flur-Ausstattung: Edelstahl-Wandschutz, Feuerloescher, Desinfektionsspender, Decken-LED
    bauer.box_hinzufuegen(Vec3::new(-2.4, 0.62, -11.66), Vec3::new(3.6, 0.90, 0.03), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(2.2, 0.62, -11.66), Vec3::new(2.4, 0.90, 0.03), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-1.8, 1.15, -11.55), Vec3::new(0.18, 0.56, 0.18), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(2.5, 1.45, -11.60), Vec3::new(0.16, 0.30, 0.14), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 4.30, -10.7), Vec3::new(2.8, 0.06, 0.55), lampe_weiss, None);

    // --- Rezeption (links vorn) ---
    bauer.box_hinzufuegen(Vec3::new(-5.6, 0.66, -7.6), Vec3::new(3.8, 1.02, 0.82), weiss_lack, Some("Rezeption"));
    bauer.box_hinzufuegen(Vec3::new(-5.6, 1.20, -7.6), Vec3::new(3.94, 0.07, 0.92), holz, None);
    bauer.box_hinzufuegen(Vec3::new(-7.2, 0.66, -8.4), Vec3::new(0.80, 1.02, 1.65), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-7.2, 1.20, -8.4), Vec3::new(0.88, 0.07, 1.72), holz, None);
    // Doppel-Monitore, Schreibtischlampe, Aktenschraenke, Aktenordner, Ficus
    for mx in [-5.9, -5.0] {
        bauer.box_hinzufuegen(Vec3::new(mx, 1.32, -7.6), Vec3::new(0.12, 0.18, 0.10), dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(mx, 1.56, -7.6), Vec3::new(0.68, 0.42, 0.04), dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(mx, 1.56, -7.57), Vec3::new(0.62, 0.36, 0.01), lampe_cyan, None);
    }
    bauer.box_hinzufuegen(Vec3::new(-6.7, 1.42, -7.55), Vec3::new(0.18, 0.42, 0.18), lampe_warm, None);
    bauer.box_hinzufuegen(Vec3::new(-8.9, 1.15, -8.2), Vec3::new(0.65, 2.0, 2.2), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-2.4, 0.44, -6.9), Vec3::new(0.46, 0.58, 0.46), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-2.4, 1.06, -6.9), Vec3::new(0.74, 0.72, 0.74), pflanze_gruen, None);

    // --- Wartebereich (rechts vorn) ---
    for bx in [3.3, 6.2, 8.6] {
        bauer.box_hinzufuegen(Vec3::new(bx, 0.54, -8.3), Vec3::new(2.2, 0.12, 0.64), orange_stoff, None);
        bauer.box_hinzufuegen(Vec3::new(bx, 0.88, -8.58), Vec3::new(2.2, 0.58, 0.10), orange_stoff, None);
        for leg_x in [bx - 1.02, bx + 1.02] {
            bauer.box_hinzufuegen(Vec3::new(leg_x, 0.42, -8.3), Vec3::new(0.10, 0.68, 0.66), holz_dunkel, None);
        }
    }
    // Couchtisch, Wasserspender, Transportbox, Topfpflanze
    bauer.box_hinzufuegen(Vec3::new(4.8, 0.42, -7.1), Vec3::new(1.3, 0.06, 0.75), holz, None);
    bauer.box_hinzufuegen(Vec3::new(4.8, 0.28, -7.1), Vec3::new(1.1, 0.26, 0.58), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(9.2, 0.68, -9.1), Vec3::new(0.46, 1.05, 0.46), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(9.2, 1.42, -9.1), Vec3::new(0.32, 0.46, 0.32), wasser_blau, None);
    bauer.box_hinzufuegen(Vec3::new(2.4, 0.40, -6.8), Vec3::new(0.68, 0.50, 0.52), orange_stoff, None);
    bauer.box_hinzufuegen(Vec3::new(8.8, 0.44, -6.9), Vec3::new(0.46, 0.58, 0.46), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(8.8, 1.06, -6.9), Vec3::new(0.74, 0.72, 0.74), pflanze_gruen, None);

    // --- Behandlungszimmer (links hinten: SEHR DETAILIERT) ---
    // Hydraulischer Edelstahl-OP-/Untersuchungstisch (2.1 x 0.92 x 1.0 m) + Fusspedal + Seitenschienen
    bauer.box_hinzufuegen(Vec3::new(-4.5, 0.48, -14.6), Vec3::new(0.62, 0.68, 0.85), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-4.5, 0.19, -14.0), Vec3::new(0.35, 0.06, 0.22), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-4.5, 0.88, -14.6), Vec3::new(2.10, 0.10, 1.02), stahl, Some("OP-Untersuchungstisch"));
    bauer.box_hinzufuegen(Vec3::new(-4.5, 0.945, -14.6), Vec3::new(1.55, 0.03, 0.84), weiss_lack, None);
    for rz in [-15.14, -14.06] {
        bauer.box_hinzufuegen(Vec3::new(-4.5, 0.92, rz), Vec3::new(1.95, 0.04, 0.04), stahl, None);
    }
    // Rollbarer Mayo-Instrumententisch neben dem OP-Tisch
    bauer.box_hinzufuegen(Vec3::new(-6.0, 0.56, -13.9), Vec3::new(0.06, 0.82, 0.06), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-6.0, 0.98, -13.9), Vec3::new(0.66, 0.05, 0.46), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-6.0, 1.02, -13.9), Vec3::new(0.45, 0.03, 0.28), inventar_gruen, None);
    // Rollhocker
    bauer.box_hinzufuegen(Vec3::new(-2.9, 0.36, -13.6), Vec3::new(0.38, 0.42, 0.38), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-2.9, 0.62, -13.6), Vec3::new(0.46, 0.09, 0.46), orange_stoff, None);
    // Gelenkige OP-Deckenlampe
    bauer.box_hinzufuegen(Vec3::new(-4.5, 3.72, -14.6), Vec3::new(0.12, 1.10, 0.12), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-4.5, 3.12, -14.6), Vec3::new(1.30, 0.12, 0.72), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-4.5, 3.04, -14.6), Vec3::new(1.10, 0.04, 0.56), lampe_weiss, None);
    // Infusionsstaender (IV Drip) mit Infusionsbeutel
    bauer.box_hinzufuegen(Vec3::new(-5.7, 0.19, -15.3), Vec3::new(0.55, 0.06, 0.55), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-5.7, 1.25, -15.3), Vec3::new(0.04, 2.10, 0.04), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-5.58, 2.02, -15.3), Vec3::new(0.14, 0.26, 0.09), lampe_cyan, None);
    // Vital-EKG-Monitor auf Rollwagen
    bauer.box_hinzufuegen(Vec3::new(-3.1, 0.66, -15.7), Vec3::new(0.56, 1.02, 0.52), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-3.1, 1.42, -15.7), Vec3::new(0.52, 0.40, 0.24), dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-3.1, 1.42, -15.57), Vec3::new(0.44, 0.30, 0.02), lampe_gruen, None);
    // Roentgen-Leuchtkasten an der Trennwand (x = -0.18)
    bauer.box_hinzufuegen(Vec3::new(-0.18, 1.92, -14.6), Vec3::new(0.08, 0.85, 1.35), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-0.23, 1.92, -14.6), Vec3::new(0.02, 0.74, 1.22), lampe_cyan, None);
    // Medizinische Laborzeile + Doppelwaschbecken + Haengeschraenke + Mikroskop an Rueckwand
    bauer.box_hinzufuegen(Vec3::new(-5.6, 0.62, -17.30), Vec3::new(6.8, 0.94, 0.78), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-5.6, 1.12, -17.30), Vec3::new(6.9, 0.06, 0.82), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-7.4, 1.28, -17.52), Vec3::new(0.10, 0.28, 0.18), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-3.4, 1.32, -17.30), Vec3::new(0.24, 0.36, 0.28), dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-5.6, 2.72, -17.48), Vec3::new(6.4, 1.15, 0.44), weiss_lack, None);
    for (idx, fx) in [-7.8_f32, -7.2, -6.5, -5.8, -5.1, -4.4, -3.7].iter().enumerate() {
        let f_mat = match idx % 3 {
            0 => inventar_gruen,
            1 => inventar_amber,
            _ => lampe_cyan,
        };
        bauer.box_hinzufuegen(Vec3::new(*fx, 1.25, -17.28), Vec3::new(0.12, 0.20, 0.12), f_mat, None);
    }
    // Rollbarer Medikamentenwagen & Tierwaage & Muelleimer
    bauer.box_hinzufuegen(Vec3::new(-9.1, 0.62, -14.2), Vec3::new(0.68, 0.96, 1.10), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(-9.1, 1.12, -14.2), Vec3::new(0.72, 0.06, 1.14), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-8.6, 0.22, -12.6), Vec3::new(1.05, 0.10, 0.75), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-1.8, 0.44, -17.2), Vec3::new(0.42, 0.56, 0.42), stahl, None);

    // --- Schlachthausraum (rechts hinten: SEHR DETAILIERT) ---
    // Stahldecken-Traeger + Decken-Laufschiene (y = 3.55) + 8 Lagerboxen (0.64 x 0.48 x 0.64)
    for tz in [-13.2, -16.2] {
        bauer.box_hinzufuegen(Vec3::new(5.0, 4.18, tz), Vec3::new(9.5, 0.20, 0.18), eisen_dunkel, None);
    }
    bauer.box_hinzufuegen(Vec3::new(5.0, 3.60, -14.8), Vec3::new(7.4, 0.12, 0.12), stahl, None);
    for platz in 0..ANZAHL_ZWINGER {
        let hx = 1.65 + platz as f32 * 0.95;
        // Statische Boxen fuer Pathtracer; animierte Haken in szene_aufbauen
        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(Vec3::new(hx, 2.75, -14.8), Vec3::new(0.06, 1.65, 0.06), stahl, None);
            bauer.box_hinzufuegen(Vec3::new(hx, 1.66, -14.8), Vec3::new(0.64, 0.48, 0.64), lager_box_mat, None);
        }
    }
    // Schwerer Zerlege-/Arbeitstisch mit Schneidblock + Wand-Messerleiste + Rollwanne
    bauer.box_hinzufuegen(Vec3::new(4.2, 0.54, -16.8), Vec3::new(2.4, 0.78, 0.85), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(4.2, 0.96, -16.8), Vec3::new(2.55, 0.09, 0.96), stahl, Some("Schlachthaus-Arbeitstisch"));
    bauer.box_hinzufuegen(Vec3::new(4.2, 1.04, -16.8), Vec3::new(1.10, 0.07, 0.62), holz, None);
    bauer.box_hinzufuegen(Vec3::new(4.2, 1.78, -17.64), Vec3::new(1.50, 0.08, 0.05), eisen_dunkel, None);
    for kx in [3.65, 3.95, 4.25, 4.55, 4.85] {
        bauer.box_hinzufuegen(Vec3::new(kx, 1.65, -17.62), Vec3::new(0.05, 0.34, 0.02), stahl, None);
    }
    // Rollbarer Edelstahl-Transportwagen / Wanne
    bauer.box_hinzufuegen(Vec3::new(1.5, 0.46, -16.4), Vec3::new(1.10, 0.62, 0.75), stahl, None);
    // Schaltkasten mit Status-LEDs & Wasserschlauch-Trommel an Wand
    bauer.box_hinzufuegen(Vec3::new(0.32, 1.85, -12.8), Vec3::new(0.24, 0.85, 0.62), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(0.45, 2.10, -12.65), Vec3::new(0.03, 0.06, 0.06), lampe_gruen, None);
    bauer.box_hinzufuegen(Vec3::new(0.45, 2.10, -12.95), Vec3::new(0.03, 0.06, 0.06), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(0.34, 1.15, -16.5), Vec3::new(0.30, 0.56, 0.56), warn_orange, None);
    // Drei 2.1 m hohe 3-Boeden-Industrieregal-Tuerme mit Kuehlboxen & Vorraeten
    for rz in [-12.5, -14.3, -16.2] {
        for dx in [-0.28, 0.28] {
            for dz in [-0.52, 0.52] {
                bauer.box_hinzufuegen(Vec3::new(9.2 + dx, 1.18, rz + dz), Vec3::new(0.06, 2.15, 0.06), eisen_dunkel, None);
            }
        }
        for (idx, by) in [0.68_f32, 1.38, 2.08].iter().enumerate() {
            bauer.box_hinzufuegen(Vec3::new(9.2, *by, rz), Vec3::new(0.62, 0.06, 1.12), stahl, None);
            let box_mat = match idx {
                0 => inventar_gruen,
                1 => inventar_amber,
                _ => inventar_rot,
            };
            bauer.box_hinzufuegen(Vec3::new(9.2, *by + 0.14, rz - 0.25), Vec3::new(0.34, 0.22, 0.34), box_mat, None);
            bauer.box_hinzufuegen(Vec3::new(9.2, *by + 0.12, rz + 0.24), Vec3::new(0.28, 0.18, 0.36), weiss_lack, None);
        }
    }
    // Industrie-Deckenleuchten im Schlachthaus
    for lx in [2.8, 7.0] {
        bauer.box_hinzufuegen(Vec3::new(lx, 4.25, -14.8), Vec3::new(1.8, 0.08, 0.38), lampe_cyan, None);
    }

    // =========================================================================
    // 4. Volle Hofwelt: Tierheim-Transporter, Futterlager, Brunnen, Baenke, Tor & Mauer
    // =========================================================================
    // Tierheim-Transporter Van (rechts auf der Hofzufahrt: x = 13.8, z = 5.0)
    bauer.box_hinzufuegen(Vec3::new(13.8, 1.48, 4.4), Vec3::new(2.25, 1.95, 3.8), van_beige, Some("Tierheim-Transporter"));
    bauer.box_hinzufuegen(Vec3::new(13.8, 1.18, 7.0), Vec3::new(2.20, 1.35, 1.6), van_beige, None);
    bauer.box_hinzufuegen(Vec3::new(13.8, 1.48, 7.65), Vec3::new(1.96, 0.64, 0.22), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(13.8, 1.50, 4.4), Vec3::new(2.30, 0.26, 3.6), warn_orange, None);
    for (wx, wz) in [(12.65, 3.3), (14.95, 3.3), (12.65, 6.9), (14.95, 6.9)] {
        bauer.box_hinzufuegen(Vec3::new(wx, 0.42, wz), Vec3::new(0.30, 0.84, 0.84), dunkel, None);
    }
    for sx in [13.0, 14.6] {
        bauer.box_hinzufuegen(Vec3::new(sx, 0.82, 7.82), Vec3::new(0.32, 0.18, 0.05), lampe_warm, None);
    }

    // Hoelzernes Futterlager / Scheune (links aussen: x = -16.8, z = -3.2)
    bauer.box_hinzufuegen(Vec3::new(-16.8, 1.45, -3.2), Vec3::new(4.2, 2.9, 5.2), holz, Some("Futterlager"));
    bauer.box_hinzufuegen(Vec3::new(-16.8, 3.05, -3.2), Vec3::new(4.6, 0.22, 5.6), ziegel, None);
    // Heuballen & Paletten davor
    for (hx, hy, hz) in [(-14.1, 0.45, -2.0), (-14.1, 0.45, -3.2), (-14.1, 1.30, -2.6)] {
        bauer.box_hinzufuegen(Vec3::new(hx, hy, hz), Vec3::new(1.05, 0.85, 1.05), heu_gold, None);
    }
    bauer.box_hinzufuegen(Vec3::new(-14.2, 0.10, -4.6), Vec3::new(1.3, 0.16, 1.1), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-14.2, 0.44, -4.6), Vec3::new(0.95, 0.52, 0.85), weiss_lack, None);

    // Hof-Brunnen mit Rundsitzbank (auf dem Vorplatz rechts neben der Allee: x = 5.4, z = 9.2)
    bauer.box_hinzufuegen(Vec3::new(5.4, 0.34, 9.2), Vec3::new(2.8, 0.68, 2.8), pflaster, Some("Hofbrunnen"));
    bauer.box_hinzufuegen(Vec3::new(5.4, 0.92, 9.2), Vec3::new(0.65, 1.25, 0.65), pflaster, None);
    if bauer.nur_fuer_pathtracer {
        bauer.box_hinzufuegen(Vec3::new(5.4, 0.58, 9.2), Vec3::new(2.2, 0.12, 2.2), wasser_blau, None);
    }
    // Holz-Picknickbank auf der linken Seite (x = -5.5, z = 9.2)
    bauer.box_hinzufuegen(Vec3::new(-5.5, 0.74, 9.2), Vec3::new(2.2, 0.08, 0.95), holz, None);
    bauer.box_hinzufuegen(Vec3::new(-5.5, 0.44, 8.3), Vec3::new(2.2, 0.08, 0.38), holz, None);
    bauer.box_hinzufuegen(Vec3::new(-5.5, 0.44, 10.1), Vec3::new(2.2, 0.08, 0.38), holz, None);
    for lx in [-6.3, -4.7] {
        bauer.box_hinzufuegen(Vec3::new(lx, 0.36, 9.2), Vec3::new(0.12, 0.72, 1.8), holz_dunkel, None);
    }

    // Hof-Laternen entlang Allee und Eingang
    for (lx, lz) in [(-2.8, 12.0), (2.8, 12.0), (-2.8, 6.2), (2.8, 6.2), (-2.8, -4.4), (2.8, -4.4)] {
        bauer.box_hinzufuegen(Vec3::new(lx, 1.8, lz), Vec3::new(0.15, 3.6, 0.15), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(lx, 3.65, lz), Vec3::new(0.38, 0.26, 0.38), lampe_warm, None);
    }

    // 14 Baeume + Blumenbeete fuer volle Aussenwelt
    let baeume = [
        (-19.5, -12.0), (-19.0, 2.0), (-18.5, 11.5), (-14.5, 17.5),
        (19.5, -12.0), (19.5, -1.5), (18.5, 11.5), (14.5, 17.5),
        (-12.5, -20.0), (12.5, -20.0), (0.0, -21.0), (-7.5, 16.5),
        (7.5, 16.5), (-22.0, -4.5),
    ];
    for (x, z) in baeume {
        bauer.box_hinzufuegen(Vec3::new(x, 1.8, z), Vec3::new(0.62, 3.6, 0.62), rinde, None);
        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(Vec3::new(x, 4.1, z), Vec3::new(3.2, 2.0, 3.2), laub_a, None);
            bauer.box_hinzufuegen(Vec3::new(x + 0.4, 5.2, z - 0.3), Vec3::new(2.2, 1.7, 2.2), laub_b, None);
        }
    }
    for (bx, bz) in [(-4.2, -5.6), (4.2, -5.6), (-8.4, -5.6), (8.4, -5.6)] {
        bauer.box_hinzufuegen(Vec3::new(bx, 0.24, bz), Vec3::new(2.4, 0.42, 0.72), pflaster, None);
        bauer.box_hinzufuegen(Vec3::new(bx, 0.56, bz), Vec3::new(2.1, 0.42, 0.52), pflanze_gruen, None);
    }

    // Gelaende-Umzaeunung hinten (z = -22.0) & vorne mit Eingangs-Torpfeilern (z = 20.5)
    for (fz, off) in [(-22.0_f32, 0.0_f32), (20.5_f32, 3.2_f32)] {
        for i in -8..=8 {
            let fx = i as f32 * 2.8;
            if off > 0.0 && fx.abs() < off {
                continue;
            }
            let pfeiler = i % 2 == 0;
            bauer.box_hinzufuegen(
                Vec3::new(fx, if pfeiler { 0.85 } else { 0.75 }, fz),
                if pfeiler { Vec3::new(0.42, 1.7, 0.42) } else { Vec3::new(0.18, 1.5, 0.18) },
                if pfeiler { pflaster } else { holz },
                None,
            );
        }
        if off == 0.0 {
            for y in [0.55, 1.15] {
                bauer.box_hinzufuegen(Vec3::new(0.0, y, fz), Vec3::new(45.0, 0.12, 0.08), holz, None);
            }
        } else {
            for sx in [-13.0_f32, 13.0] {
                for y in [0.55, 1.15] {
                    bauer.box_hinzufuegen(Vec3::new(sx, y, fz), Vec3::new(19.5, 0.12, 0.08), holz, None);
                }
            }
        }
    }
    // Massive Eingangs-Torpfeiler mit Torlampen
    for tx in [-3.1, 3.1] {
        bauer.box_hinzufuegen(Vec3::new(tx, 1.35, 20.5), Vec3::new(0.75, 2.7, 0.75), pflaster, None);
        bauer.box_hinzufuegen(Vec3::new(tx, 2.82, 20.5), Vec3::new(0.45, 0.32, 0.45), lampe_warm, None);
    }
}

pub fn sammel_szene_boxen(zustand: Option<&StationZustand>) -> Vec<SzeneBox> {
    let mut bauer = SzeneBauer {
        nur_fuer_pathtracer: true,
        eintraege: Vec::with_capacity(320),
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
            let x = zwinger_x(eintrag.platz);
            let tz = ZWINGER_Z + 2.35;
            let farbe = tier_farbe(&tier.name).to_linear();
            let dunkel = LinearRgba::rgb(0.03, 0.03, 0.04);

            boxen.push(SzeneBox {
                min: Vec3::new(x - 0.28, 0.24, tz - 0.42),
                max: Vec3::new(x + 0.28, 0.70, tz + 0.42),
                farbe,
                roughness: 0.72,
                metallic: 0.0,
                emissive: 0.0,
            });
            boxen.push(SzeneBox {
                min: Vec3::new(x - 0.19, 0.64, tz + 0.16),
                max: Vec3::new(x + 0.19, 1.04, tz + 0.56),
                farbe,
                roughness: 0.72,
                metallic: 0.0,
                emissive: 0.0,
            });
            for ax in [-0.08, 0.08] {
                boxen.push(SzeneBox {
                    min: Vec3::new(x + ax - 0.03, 0.85, tz + 0.54),
                    max: Vec3::new(x + ax + 0.03, 0.91, tz + 0.58),
                    farbe: dunkel,
                    roughness: 0.25,
                    metallic: 0.0,
                    emissive: 0.0,
                });
            }

            let hx = 1.65 + eintrag.platz as f32 * 0.95;
            boxen.push(SzeneBox {
                min: Vec3::new(hx - 0.22, 1.52, -14.8 - 0.34),
                max: Vec3::new(hx + 0.22, 1.80, -14.8 + 0.34),
                farbe,
                roughness: 0.45,
                metallic: 0.0,
                emissive: 0.0,
            });
        }
    }

    boxen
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
        bevy::prelude::Cone::new(2.55, 1.25)
            .mesh()
            .resolution(4)
            .build(),
    );
    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        commands.spawn((
            Mesh3d(dach_mesh.clone()),
            MeshMaterial3d(bib.ziegel.clone()),
            Transform::from_xyz(x, 3.30, ZWINGER_Z)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
        if platz % 2 == 0 {
            commands.spawn((
                PointLight {
                    color: Color::srgb_u8(255, 198, 128),
                    intensity: 5_500.0,
                    range: 8.5,
                    ..default()
                },
                Transform::from_xyz(x + 0.80, 1.98, ZWINGER_Z + 1.85),
            ));
        }
    }

    // Animierte Schlachthaus-Haken + Lagerboxen (1:1 zu den 8 Zwingern)
    let marker_mesh = meshes.add(Cuboid::new(0.44, 0.28, 0.66));
    let platzhalter_mat = bib.stahl.clone();
    for platz in 0..ANZAHL_ZWINGER {
        let hx = 1.65 + platz as f32 * 0.95;
        commands
            .spawn((
                SchwingHaken {
                    phase: platz as f32 * 0.75,
                },
                Transform::from_xyz(hx, 3.55, -14.8),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(einheits_quader.clone()),
                    MeshMaterial3d(bib.stahl.clone()),
                    Transform::from_xyz(0.0, -0.82, 0.0).with_scale(Vec3::new(0.06, 1.64, 0.06)),
                ));
                p.spawn((
                    Name::new(format!("Lagerbox {}", platz)),
                    Mesh3d(einheits_quader.clone()),
                    MeshMaterial3d(bib.stahl.clone()),
                    Transform::from_xyz(0.0, -1.88, 0.0).with_scale(Vec3::new(0.64, 0.48, 0.64)),
                ));
                p.spawn((
                    Name::new(format!("LagerboxMarker {}", platz)),
                    LagerboxMarker { platz },
                    Mesh3d(marker_mesh.clone()),
                    MeshMaterial3d(platzhalter_mat.clone()),
                    Transform::from_xyz(0.0, -1.88, 0.0),
                    Visibility::Hidden,
                ));
            });
    }

    // Animierte rotierende Schlachthaus-Warnleuchte + pulsierendes PointLight
    let rot_lampe_mat = hole_uni_mat(BoxMatInfo::leuchtend(Color::srgb_u8(255, 52, 36), 6.0));
    commands
        .spawn((
            SchlachthausWarnleuchte,
            Transform::from_xyz(3.5, 3.04, -11.54),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(einheits_quader.clone()),
                MeshMaterial3d(rot_lampe_mat.clone()),
                Transform::from_scale(Vec3::new(0.22, 0.22, 0.18)),
            ));
            p.spawn((
                Mesh3d(einheits_quader.clone()),
                MeshMaterial3d(bib.eisen_dunkel.clone()),
                Transform::from_xyz(0.0, 0.0, 0.04).with_scale(Vec3::new(0.26, 0.05, 0.08)),
            ));
        });
    commands.spawn((
        SchlachthausWarnlicht,
        PointLight {
            color: Color::srgb_u8(255, 52, 34),
            intensity: 4_500.0,
            range: 5.5,
            ..default()
        },
        Transform::from_xyz(3.5, 3.04, -11.30),
    ));

    // Animierter Industrie-Abluftventilator in der Schlachthaus-Rueckwand (x = 7.4, y = 3.25, z = -17.65)
    commands.spawn((
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(bib.eisen_dunkel.clone()),
        Transform::from_xyz(7.4, 3.25, -17.68).with_scale(Vec3::new(1.15, 1.15, 0.14)),
    ));
    commands
        .spawn((
            DrehVentilator,
            Transform::from_xyz(7.4, 3.25, -17.58),
            Visibility::default(),
        ))
        .with_children(|p| {
            for winkel in [0.0_f32, std::f32::consts::FRAC_PI_3, -std::f32::consts::FRAC_PI_3] {
                p.spawn((
                    Mesh3d(einheits_quader.clone()),
                    MeshMaterial3d(bib.stahl.clone()),
                    Transform::from_rotation(Quat::from_rotation_z(winkel))
                        .with_scale(Vec3::new(0.92, 0.16, 0.04)),
                ));
            }
        });

    // Animierte Wartezimmer-Wanduhr (z = -9.47, x = 5.4, y = 2.65)
    let weiss_mat = hole_uni_mat(BoxMatInfo::matte(Color::srgb_u8(248, 242, 232)));
    let dunkel_mat = hole_uni_mat(BoxMatInfo::matte(Color::srgb_u8(36, 32, 30)));
    let uhr_scheibe = meshes.add(Cylinder::new(0.32, 0.04));
    commands.spawn((
        Mesh3d(uhr_scheibe),
        MeshMaterial3d(weiss_mat),
        Transform::from_xyz(5.4, 2.65, -9.47)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    ));
    commands.spawn((
        UhrenZeiger { schnell: true },
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(dunkel_mat.clone()),
        Transform::from_xyz(5.4, 2.65, -9.43).with_scale(Vec3::new(0.03, 0.24, 0.02)),
    ));
    commands.spawn((
        UhrenZeiger { schnell: false },
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(dunkel_mat),
        Transform::from_xyz(5.4, 2.65, -9.42).with_scale(Vec3::new(0.04, 0.16, 0.02)),
    ));

    // Animierte EKG-Puls-LED am Monitor im Behandlungszimmer
    let ekg_led_mat = hole_uni_mat(BoxMatInfo::leuchtend(Color::srgb_u8(80, 255, 140), 5.0));
    commands.spawn((
        EkgPulsLed,
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(ekg_led_mat),
        Transform::from_xyz(-2.92, 1.54, -15.55).with_scale(Vec3::splat(0.05)),
    ));

    // Animiertes Brunnenwasser (x = 5.4, z = 9.2)
    let wasser_mat = materialien.add(StandardMaterial {
        base_color: Color::srgba_u8(105, 185, 220, 195),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        reflectance: 0.90,
        ..default()
    });
    commands.spawn((
        BrunnenWasser { basis_y: 0.58 },
        Mesh3d(einheits_quader.clone()),
        MeshMaterial3d(wasser_mat),
        Transform::from_xyz(5.4, 0.58, 9.2).with_scale(Vec3::new(2.2, 0.12, 2.2)),
    ));

    // Organische mehrteilige Baumkronen mit sanfter Windanimation
    let krone_mesh = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let baeume = [
        (-19.5, -12.0), (-19.0, 2.0), (-18.5, 11.5), (-14.5, 17.5),
        (19.5, -12.0), (19.5, -1.5), (18.5, 11.5), (14.5, 17.5),
        (-12.5, -20.0), (12.5, -20.0), (0.0, -21.0), (-7.5, 16.5),
        (7.5, 16.5), (-22.0, -4.5),
    ];
    for (idx, (x, z)) in baeume.iter().enumerate() {
        let ph = idx as f32 * 0.65;
        commands.spawn((
            BaumKroneWind { basis_x: *x, phase: ph },
            Mesh3d(krone_mesh.clone()),
            MeshMaterial3d(bib.laub_a.clone()),
            Transform::from_xyz(*x, 4.1, *z).with_scale(Vec3::new(1.85, 1.50, 1.85)),
        ));
        commands.spawn((
            BaumKroneWind { basis_x: *x + 0.85, phase: ph + 1.0 },
            Mesh3d(krone_mesh.clone()),
            MeshMaterial3d(bib.laub_b.clone()),
            Transform::from_xyz(*x + 0.85, 4.75, *z + 0.6).with_scale(Vec3::splat(1.30)),
        ));
        commands.spawn((
            BaumKroneWind { basis_x: *x - 0.78, phase: ph + 2.0 },
            Mesh3d(krone_mesh.clone()),
            MeshMaterial3d(bib.laub_b.clone()),
            Transform::from_xyz(*x - 0.78, 5.05, *z - 0.55).with_scale(Vec3::splat(1.05)),
        ));
    }

    // Reflektierendes Glas fuer Panorama-Fenster & Doppeltuer
    let glas_mat = materialien.add(StandardMaterial {
        base_color: Color::srgba_u8(230, 212, 185, 68),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.06,
        metallic: 0.1,
        reflectance: 0.85,
        ..default()
    });
    for sx in [-5.65, 5.65] {
        commands.spawn((
            Mesh3d(einheits_quader.clone()),
            MeshMaterial3d(glas_mat.clone()),
            Transform::from_xyz(sx, 1.96, -6.12).with_scale(Vec3::new(6.0, 1.88, 0.04)),
        ));
    }
    for sx in [-1.36, 1.36] {
        commands.spawn((
            Mesh3d(einheits_quader.clone()),
            MeshMaterial3d(glas_mat.clone()),
            Transform::from_xyz(sx, 1.54, -5.42).with_scale(Vec3::new(0.03, 2.65, 1.15)),
        ));
    }

    // Raumlichter (PointLight) im grossen Gebaeude (20 x 4.2 x 12 m)
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(255, 236, 206),
            intensity: 95_000.0,
            range: 20.0,
            ..default()
        },
        Transform::from_xyz(0.0, 3.7, -8.0),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(255, 240, 220),
            intensity: 60_000.0,
            range: 14.0,
            ..default()
        },
        Transform::from_xyz(0.0, 3.7, -10.7),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(250, 252, 255),
            intensity: 110_000.0,
            range: 18.0,
            ..default()
        },
        Transform::from_xyz(-5.0, 3.7, -14.8),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(190, 220, 255),
            intensity: 52_000.0,
            range: 16.0,
            ..default()
        },
        Transform::from_xyz(5.0, 3.7, -14.8),
    ));
    for (lx, lz) in [(-2.8, 12.0), (2.8, 12.0), (-2.8, 6.2), (2.8, 6.2), (-2.8, -4.4), (2.8, -4.4)] {
        commands.spawn((
            PointLight {
                color: Color::srgb_u8(255, 202, 136),
                intensity: 16_000.0,
                range: 12.0,
                ..default()
            },
            Transform::from_xyz(lx, 3.48, lz),
        ));
    }

    // Haupt-Sonnenlicht mit 4 Shadow-Cascades bis 140 m
    commands.spawn((
        SonneLicht,
        DirectionalLight {
            illuminance: 17_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            maximum_distance: 140.0,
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
        // Analytische Bodenebene im Shader spart 256 Gras-Boxen -> kompaktere AABB-Liste
        assert!(
            boxen.len() > 200 && boxen.len() < 900,
            "unerwartete Box-Anzahl: {}",
            boxen.len()
        );
    }
}
