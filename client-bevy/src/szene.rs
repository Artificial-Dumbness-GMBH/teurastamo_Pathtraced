use bevy::{
    light::CascadeShadowConfigBuilder,
    prelude::*,
};

use crate::{
    protokoll::StationZustand,
    sync::{tier_farbe, LagerboxMarker},
    texturen::PbrMaterialBibliothek,
};

pub const ANZAHL_ZWINGER: usize = 8;
pub const ZWINGER_ABSTAND: f32 = 3.8;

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
            roughness: 0.82,
            metallic: 0.0,
            emissive: 0.0,
            tex: PbrTexTyp::Unifarben,
        }
    }

    const fn leuchtend(farbe: Color, emissive: f32) -> Self {
        Self {
            farbe,
            roughness: 0.25,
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
    let kacheln_kalt = BoxMatInfo::pbr(Color::srgb_u8(198, 214, 220), 0.30, 0.0, PbrTexTyp::KachelnKalt);
    let beton_dunkel = BoxMatInfo::pbr(Color::srgb_u8(62, 68, 76), 0.38, 0.0, PbrTexTyp::BetonDunkel);
    let stahl = BoxMatInfo::pbr(Color::srgb_u8(204, 210, 218), 0.24, 0.90, PbrTexTyp::Stahl);
    let eisen_dunkel = BoxMatInfo::pbr(Color::srgb_u8(94, 100, 110), 0.36, 0.85, PbrTexTyp::EisenDunkel);
    let rinde = BoxMatInfo::pbr(Color::srgb_u8(116, 78, 48), 0.88, 0.0, PbrTexTyp::Rinde);
    let laub_a = BoxMatInfo::pbr(Color::srgb_u8(178, 122, 52), 0.78, 0.0, PbrTexTyp::LaubA);
    let laub_b = BoxMatInfo::pbr(Color::srgb_u8(222, 138, 52), 0.76, 0.0, PbrTexTyp::LaubB);

    let weiss_lack = BoxMatInfo::matte(Color::srgb_u8(248, 240, 226));
    let orange_stoff = BoxMatInfo::matte(Color::srgb_u8(224, 124, 48));
    let warn_orange = BoxMatInfo::matte(Color::srgb_u8(228, 86, 38));
    let dunkel = BoxMatInfo::matte(Color::srgb_u8(42, 38, 36));
    let lager_box_mat = BoxMatInfo::pbr(Color::srgb_u8(172, 180, 190), 0.42, 0.35, PbrTexTyp::Stahl);
    let lampe_weiss = BoxMatInfo::leuchtend(Color::srgb_u8(255, 246, 224), 4.5);
    let lampe_warm = BoxMatInfo::leuchtend(Color::srgb_u8(255, 206, 132), 4.0);
    let lampe_rot = BoxMatInfo::leuchtend(Color::srgb_u8(255, 52, 36), 5.5);
    let pflanze_gruen = BoxMatInfo::matte(Color::srgb_u8(122, 146, 68));
    let inventar_gruen = BoxMatInfo::matte(Color::srgb_u8(84, 168, 108));
    let inventar_amber = BoxMatInfo::matte(Color::srgb_u8(230, 152, 54));
    let inventar_rot = BoxMatInfo::matte(Color::srgb_u8(214, 78, 56));

    // =========================================================================
    // 1. Gelaende (16x16 x 6m = 96x96 m Wiese mit PBR-Gras) + gepflasterter Hof
    // =========================================================================
    for gx in 0..16 {
        for gz in 0..16 {
            let x = (gx as f32 - 7.5) * 6.0;
            let z = (gz as f32 - 7.5) * 6.0;
            let mat = if (gx + gz) % 2 == 0 { gras_a } else { gras_b };
            bauer.box_hinzufuegen(Vec3::new(x, -0.05, z), Vec3::new(6.0, 0.1, 6.0), mat, None);
        }
    }

    // Durchgehende gepflasterte Hof-Promenade vor den Zwingern und Hauptweg zur Klinik
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.02, 2.75),
        Vec3::new(31.2, 0.05, 2.7),
        pflaster,
        Some("Hofpromenade"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.02, -2.5),
        Vec3::new(4.2, 0.05, 8.2),
        pflaster,
        Some("Klinik-Vorplatz"),
    );

    // =========================================================================
    // 2. Acht lebensgrosse Zwingerhaeuser (2.8 x 2.2 x 2.8 m, Abstand 3.8 m)
    // =========================================================================
    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        // Sandstein-Sockel
        bauer.box_hinzufuegen(
            Vec3::new(x, 0.06, 0.0),
            Vec3::new(3.1, 0.12, 3.1),
            pflaster,
            None,
        );
        // Verputztes Zwingerhaus
        bauer.box_hinzufuegen(
            Vec3::new(x, 1.22, 0.0),
            Vec3::new(2.8, 2.2, 2.8),
            putz_aussen,
            Some(&format!("Zwinger {}", platz)),
        );
        // Holz-Traufgesims rundum
        bauer.box_hinzufuegen(
            Vec3::new(x, 2.34, 0.0),
            Vec3::new(3.05, 0.10, 3.05),
            holz_dunkel,
            None,
        );
        // Gerahmte Holztuer & Sturz (1.0 x 1.48 m)
        bauer.box_hinzufuegen(
            Vec3::new(x, 0.86, 1.42),
            Vec3::new(0.98, 1.48, 0.08),
            holz,
            None,
        );
        bauer.box_hinzufuegen(
            Vec3::new(x, 1.64, 1.44),
            Vec3::new(1.18, 0.12, 0.12),
            holz_dunkel,
            None,
        );
        // Seitenfenster mit Fensterbank
        bauer.box_hinzufuegen(
            Vec3::new(x + 1.42, 1.35, 0.0),
            Vec3::new(0.06, 0.68, 0.86),
            eisen_dunkel,
            None,
        );
        bauer.box_hinzufuegen(
            Vec3::new(x + 1.44, 0.98, 0.0),
            Vec3::new(0.12, 0.08, 0.98),
            pflaster,
            None,
        );
        // Edelstahl-Fress- und Wassernapf vor jedem Zwinger
        bauer.box_hinzufuegen(
            Vec3::new(x - 0.72, 0.10, 1.75),
            Vec3::new(0.32, 0.12, 0.32),
            stahl,
            None,
        );
        bauer.box_hinzufuegen(
            Vec3::new(x + 0.72, 0.10, 1.75),
            Vec3::new(0.32, 0.12, 0.32),
            stahl,
            None,
        );
        // Warme Wandlaterne rechts neben der Zwingertuer
        bauer.box_hinzufuegen(
            Vec3::new(x + 0.72, 1.78, 1.46),
            Vec3::new(0.14, 0.22, 0.12),
            lampe_warm,
            None,
        );
        // Zugangsweg zur Promenade
        bauer.box_hinzufuegen(
            Vec3::new(x, 0.025, 1.55),
            Vec3::new(3.1, 0.05, 1.1),
            pflaster,
            None,
        );

        // Fuer Pathtracing gestuftes Ziegeldach als AABB-Pyramide (Bevy-Szene nutzt Cone mit Ziegel-PBR)
        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(
                Vec3::new(x, 2.58, 0.0),
                Vec3::new(3.2, 0.48, 3.2),
                ziegel,
                None,
            );
            bauer.box_hinzufuegen(
                Vec3::new(x, 3.04, 0.0),
                Vec3::new(1.9, 0.44, 1.9),
                ziegel,
                None,
            );
        }
    }

    // =========================================================================
    // 3. Organische Baeume (Rinden-Stamm + mehrteilige Laubkronen) & Hof-Laternen
    // =========================================================================
    let baeume = [
        (-17.5, -8.5),
        (-16.0, 6.5),
        (17.5, -8.5),
        (17.0, 6.0),
        (-19.0, 13.0),
        (19.0, 13.0),
        (-11.5, -15.5),
        (11.5, -15.5),
    ];
    for (x, z) in baeume {
        bauer.box_hinzufuegen(Vec3::new(x, 1.7, z), Vec3::new(0.58, 3.4, 0.58), rinde, None);
        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(Vec3::new(x, 3.9, z), Vec3::new(3.0, 1.9, 3.0), laub_a, None);
            bauer.box_hinzufuegen(Vec3::new(x + 0.4, 5.0, z - 0.3), Vec3::new(2.1, 1.6, 2.1), laub_b, None);
        }
    }

    // Hoflaternen entlang des Hauptwegs
    for (lx, lz) in [(-2.3, 1.0), (2.3, 1.0), (-2.3, -4.6), (2.3, -4.6)] {
        bauer.box_hinzufuegen(Vec3::new(lx, 1.6, lz), Vec3::new(0.14, 3.2, 0.14), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(lx, 3.25, lz), Vec3::new(0.36, 0.24, 0.36), lampe_warm, None);
    }

    // Zaun mit Sandstein-Pfeilern bei z = -17.5
    for i in 0..=14 {
        let fx = (i - 7) as f32 * 3.0;
        let pfeiler = i % 2 == 0;
        bauer.box_hinzufuegen(
            Vec3::new(fx, if pfeiler { 0.72 } else { 0.65 }, -17.5),
            if pfeiler {
                Vec3::new(0.34, 1.44, 0.34)
            } else {
                Vec3::new(0.16, 1.30, 0.16)
            },
            if pfeiler { pflaster } else { holz },
            None,
        );
    }
    for y in [0.52, 1.04] {
        bauer.box_hinzufuegen(
            Vec3::new(0.0, y, -17.5),
            Vec3::new(42.0, 0.11, 0.08),
            holz,
            None,
        );
    }

    // =========================================================================
    // 4. Lebensgrosse Tierklinik / Praxisgebaeude (16.0 x 3.6 x 8.0 m bei z = -10.5)
    // =========================================================================
    // Fundamentplatte (16.8 x 0.16 x 8.8) + Eingangsstufen
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.04, -10.5),
        Vec3::new(16.8, 0.16, 8.8),
        pflaster,
        Some("Klinik Fundament"),
    );
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.05, -5.85), Vec3::new(3.2, 0.10, 0.6), pflaster, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 0.09, -6.15), Vec3::new(3.0, 0.08, 0.45), pflaster, None);

    // Gefliester Klinikboden (Rezeption, Wartebereich, Flur, Behandlungszimmer)
    bauer.box_hinzufuegen(
        Vec3::new(-3.9, 0.125, -10.5),
        Vec3::new(7.8, 0.02, 7.6),
        kacheln_hell,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(3.9, 0.125, -8.7),
        Vec3::new(7.8, 0.02, 4.0),
        kacheln_hell,
        None,
    );
    // Kalter dunkler Betonboden + Bodenablauf im Schlachthausraum
    bauer.box_hinzufuegen(
        Vec3::new(3.9, 0.125, -12.55),
        Vec3::new(7.6, 0.02, 3.5),
        beton_dunkel,
        None,
    );
    bauer.box_hinzufuegen(Vec3::new(3.9, 0.138, -12.55), Vec3::new(0.46, 0.01, 2.2), stahl, None);

    // Flachdach mit Ueberstand & Attika-Blende
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 3.79, -10.5),
        Vec3::new(16.5, 0.18, 8.5),
        ziegel,
        Some("Klinik Dach"),
    );
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.89, -6.30), Vec3::new(16.6, 0.12, 0.16), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.89, -14.70), Vec3::new(16.6, 0.12, 0.16), eisen_dunkel, None);

    // Aussenwaende (Rueckwand z=-14.38, West x=-7.88, Ost x=7.88, Hoehe 3.60 m)
    bauer.box_hinzufuegen(Vec3::new(0.0, 1.90, -14.38), Vec3::new(16.0, 3.60, 0.24), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(-7.88, 1.90, -10.5), Vec3::new(0.24, 3.60, 8.0), putz_aussen, None);
    bauer.box_hinzufuegen(Vec3::new(7.88, 1.90, -10.5), Vec3::new(0.24, 3.60, 8.0), putz_aussen, None);

    // Kalte Kachel-Innenverkleidung im Schlachthausraum
    bauer.box_hinzufuegen(Vec3::new(3.95, 1.90, -14.23), Vec3::new(7.6, 3.52, 0.05), kacheln_kalt, None);
    bauer.box_hinzufuegen(Vec3::new(7.73, 1.90, -12.55), Vec3::new(0.05, 3.52, 3.4), kacheln_kalt, None);
    bauer.box_hinzufuegen(Vec3::new(0.15, 1.90, -12.55), Vec3::new(0.05, 3.52, 3.4), kacheln_kalt, None);

    // Vorderfassade (z = -6.62): 2.4 x 2.6 m Eingang, Vordach, Panorama-Fenster, Rotkreuz-Schild
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.20, -6.62), Vec3::new(2.4, 1.0, 0.24), putz_aussen, None);
    for sx in [-1.75, 1.75, -7.45, 7.45] {
        bauer.box_hinzufuegen(Vec3::new(sx, 1.90, -6.62), Vec3::new(1.1, 3.60, 0.24), putz_aussen, None);
    }
    for sx in [-4.6, 4.6] {
        // Bruestung & Sturz
        bauer.box_hinzufuegen(Vec3::new(sx, 0.50, -6.62), Vec3::new(4.6, 0.80, 0.24), putz_aussen, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 3.175, -6.62), Vec3::new(4.6, 1.05, 0.24), putz_aussen, None);
        // Fensterrahmen + Mittelstrebe + Fensterbank
        bauer.box_hinzufuegen(Vec3::new(sx, 0.92, -6.62), Vec3::new(4.6, 0.07, 0.28), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 2.63, -6.62), Vec3::new(4.6, 0.07, 0.28), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 1.78, -6.62), Vec3::new(0.08, 1.70, 0.26), eisen_dunkel, None);
        bauer.box_hinzufuegen(Vec3::new(sx, 0.86, -6.48), Vec3::new(4.7, 0.06, 0.12), pflaster, None);
    }
    // Vordach ueber Haupteingang + Eingangsleuchte
    bauer.box_hinzufuegen(Vec3::new(0.0, 2.86, -5.70), Vec3::new(3.8, 0.14, 1.7), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 2.77, -5.70), Vec3::new(1.6, 0.04, 0.45), lampe_warm, None);
    // Geoeffnete Glas-Doppeltuer-Rahmen
    for sx in [-1.26, 1.26] {
        bauer.box_hinzufuegen(Vec3::new(sx, 1.38, -5.98), Vec3::new(0.07, 2.52, 1.15), eisen_dunkel, None);
    }
    // Beleuchtetes Klinikschild mit rotem Kreuz
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.34, -6.44), Vec3::new(2.2, 0.72, 0.10), weiss_lack, Some("Klinikschild"));
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.34, -6.37), Vec3::new(0.52, 0.16, 0.04), warn_orange, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.34, -6.37), Vec3::new(0.16, 0.52, 0.04), warn_orange, None);

    // Zwischenwand Vorderbereich <-> Flur (z = -9.20, 2.8 m breiter Durchgang)
    bauer.box_hinzufuegen(Vec3::new(-4.6, 1.90, -9.20), Vec3::new(6.4, 3.60, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(4.6, 1.90, -9.20), Vec3::new(6.4, 3.60, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(0.0, 3.225, -9.20), Vec3::new(2.8, 0.95, 0.22), putz_innen, None);

    // Trennwand Behandlungszimmer <-> Schlachthausraum
    bauer.box_hinzufuegen(Vec3::new(0.0, 1.90, -12.53), Vec3::new(0.24, 3.60, 3.55), putz_innen, None);

    // Flur-Rueckwand Behandlungszimmer (z = -10.80, Tuer bei x=-4.0, 1.1 x 2.2 m)
    bauer.box_hinzufuegen(Vec3::new(-6.175, 1.90, -10.80), Vec3::new(3.25, 3.60, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-1.725, 1.90, -10.80), Vec3::new(3.45, 3.60, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-4.0, 3.00, -10.80), Vec3::new(1.1, 1.40, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(-4.58, 1.20, -11.38), Vec3::new(0.06, 2.15, 1.04), weiss_lack, None);

    // Flur-Rueckwand Schlachthausraum (z = -10.80, Stahltuer 2.4 x 2.4 m bei x=3.9)
    bauer.box_hinzufuegen(Vec3::new(1.35, 1.90, -10.80), Vec3::new(2.70, 3.60, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(6.45, 1.90, -10.80), Vec3::new(2.70, 3.60, 0.22), putz_innen, None);
    bauer.box_hinzufuegen(Vec3::new(3.90, 3.10, -10.80), Vec3::new(2.40, 1.20, 0.22), putz_innen, None);
    // Schwerer Stahlrahmen, Warnstreifen, Laufschiene, aufgeschobene Stahltuer & rotes Warnlicht
    for sx in [2.66, 5.14] {
        bauer.box_hinzufuegen(Vec3::new(sx, 1.32, -10.72), Vec3::new(0.12, 2.44, 0.26), eisen_dunkel, None);
        for wy in [0.45, 1.25, 2.05] {
            bauer.box_hinzufuegen(Vec3::new(sx, wy, -10.58), Vec3::new(0.13, 0.26, 0.03), warn_orange, None);
        }
    }
    bauer.box_hinzufuegen(Vec3::new(3.90, 2.54, -10.72), Vec3::new(2.60, 0.14, 0.26), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(5.1, 2.68, -10.64), Vec3::new(5.0, 0.10, 0.12), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(6.25, 1.32, -10.62), Vec3::new(2.30, 2.36, 0.08), stahl, Some("Schlachthaustuer"));
    bauer.box_hinzufuegen(Vec3::new(2.75, 2.82, -10.58), Vec3::new(0.20, 0.20, 0.16), lampe_rot, Some("Signallampe"));

    // --- Rezeption (links vorn) ---
    bauer.box_hinzufuegen(Vec3::new(-4.8, 0.62, -7.65), Vec3::new(3.2, 1.00, 0.78), weiss_lack, Some("Rezeption"));
    bauer.box_hinzufuegen(Vec3::new(-4.8, 1.15, -7.65), Vec3::new(3.32, 0.07, 0.88), holz, None);
    bauer.box_hinzufuegen(Vec3::new(-6.2, 0.62, -8.35), Vec3::new(0.75, 1.00, 1.40), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-6.2, 1.15, -8.35), Vec3::new(0.84, 0.07, 1.48), holz, None);
    // Monitor + Schreibtischlampe
    bauer.box_hinzufuegen(Vec3::new(-4.6, 1.28, -7.65), Vec3::new(0.14, 0.18, 0.12), dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-4.6, 1.52, -7.65), Vec3::new(0.68, 0.42, 0.05), dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-5.6, 1.40, -7.60), Vec3::new(0.18, 0.44, 0.18), lampe_warm, None);
    // Topfpflanze am Empfang
    bauer.box_hinzufuegen(Vec3::new(-2.4, 0.40, -7.2), Vec3::new(0.42, 0.56, 0.42), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-2.4, 0.92, -7.2), Vec3::new(0.64, 0.62, 0.64), pflanze_gruen, None);

    // --- Wartebereich (rechts vorn) ---
    for bx in [3.2, 5.9] {
        bauer.box_hinzufuegen(Vec3::new(bx, 0.52, -7.85), Vec3::new(2.1, 0.12, 0.62), orange_stoff, None);
        bauer.box_hinzufuegen(Vec3::new(bx, 0.84, -8.12), Vec3::new(2.1, 0.54, 0.10), orange_stoff, None);
        for leg_x in [bx - 0.98, bx + 0.98] {
            bauer.box_hinzufuegen(Vec3::new(leg_x, 0.40, -7.85), Vec3::new(0.10, 0.68, 0.64), holz_dunkel, None);
        }
    }
    // Beistelltisch + Pflanze
    bauer.box_hinzufuegen(Vec3::new(4.55, 0.34, -7.05), Vec3::new(1.1, 0.06, 0.65), holz, None);
    bauer.box_hinzufuegen(Vec3::new(4.55, 0.22, -7.05), Vec3::new(0.95, 0.22, 0.50), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(7.2, 0.40, -7.2), Vec3::new(0.42, 0.56, 0.42), holz_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(7.2, 0.95, -7.2), Vec3::new(0.66, 0.68, 0.66), pflanze_gruen, None);

    // --- Behandlungszimmer (links hinten) ---
    // Hydraulischer Edelstahl-Untersuchungstisch (1.8 x 0.88 x 0.9 m)
    bauer.box_hinzufuegen(Vec3::new(-3.8, 0.48, -12.6), Vec3::new(0.55, 0.74, 0.72), eisen_dunkel, None);
    bauer.box_hinzufuegen(Vec3::new(-3.8, 0.88, -12.6), Vec3::new(1.80, 0.10, 0.90), stahl, Some("Untersuchungstisch"));
    // Rollhocker
    bauer.box_hinzufuegen(Vec3::new(-2.4, 0.32, -12.4), Vec3::new(0.36, 0.40, 0.36), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-2.4, 0.56, -12.4), Vec3::new(0.44, 0.09, 0.44), orange_stoff, None);
    // Medizinische Schrankzeile + Waschtisch an der Rueckwand
    bauer.box_hinzufuegen(Vec3::new(-5.8, 0.56, -13.85), Vec3::new(3.2, 0.90, 0.72), weiss_lack, None);
    bauer.box_hinzufuegen(Vec3::new(-5.8, 1.03, -13.85), Vec3::new(3.26, 0.06, 0.76), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-6.6, 1.18, -14.05), Vec3::new(0.08, 0.24, 0.16), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-5.8, 2.38, -14.0), Vec3::new(3.0, 0.95, 0.42), weiss_lack, None);
    // Hoher Medikamentenschrank an der Westwand
    bauer.box_hinzufuegen(Vec3::new(-7.4, 1.20, -12.2), Vec3::new(0.65, 2.20, 1.40), weiss_lack, None);
    // OP-Deckenlampe
    bauer.box_hinzufuegen(Vec3::new(-3.8, 3.25, -12.6), Vec3::new(0.12, 0.75, 0.12), stahl, None);
    bauer.box_hinzufuegen(Vec3::new(-3.8, 2.86, -12.6), Vec3::new(1.15, 0.10, 0.55), lampe_weiss, None);

    // --- Schlachthausraum (rechts hinten) ---
    // Schwere Decken-Laufschiene + 8 Haken + 8 Lagerboxen (0.60 x 0.45 x 0.60)
    bauer.box_hinzufuegen(Vec3::new(3.9, 3.22, -12.55), Vec3::new(6.2, 0.10, 0.10), stahl, None);
    for platz in 0..ANZAHL_ZWINGER {
        let hx = 1.25 + platz as f32 * 0.76;
        bauer.box_hinzufuegen(Vec3::new(hx, 2.42, -12.55), Vec3::new(0.05, 1.50, 0.05), stahl, None);
        bauer.box_hinzufuegen(
            Vec3::new(hx, 1.42, -12.55),
            Vec3::new(0.60, 0.45, 0.60),
            lager_box_mat,
            Some(&format!("Lagerbox {}", platz)),
        );
    }
    // Zwei 1.9 m hohe 3-Boeden-Regale an der Ostwand mit Inventar
    for rz in [-11.85, -13.30] {
        for dx in [-0.24, 0.24] {
            for dz in [-0.45, 0.45] {
                bauer.box_hinzufuegen(Vec3::new(7.25 + dx, 1.08, rz + dz), Vec3::new(0.06, 1.95, 0.06), eisen_dunkel, None);
            }
        }
        for (idx, by) in [0.62_f32, 1.24, 1.86].iter().enumerate() {
            bauer.box_hinzufuegen(Vec3::new(7.25, *by, rz), Vec3::new(0.54, 0.06, 0.96), stahl, None);
            let box_mat = match idx {
                0 => inventar_gruen,
                1 => inventar_amber,
                _ => inventar_rot,
            };
            bauer.box_hinzufuegen(Vec3::new(7.25, *by + 0.12, rz - 0.22), Vec3::new(0.28, 0.18, 0.28), box_mat, None);
            bauer.box_hinzufuegen(Vec3::new(7.25, *by + 0.10, rz + 0.22), Vec3::new(0.24, 0.14, 0.30), weiss_lack, None);
        }
    }
}

pub fn sammel_szene_boxen(zustand: Option<&StationZustand>) -> Vec<SzeneBox> {
    let mut bauer = SzeneBauer {
        nur_fuer_pathtracer: true,
        eintraege: Vec::with_capacity(512),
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
            let farbe = tier_farbe(&tier.name).to_linear();
            let dunkel = LinearRgba::rgb(0.03, 0.03, 0.04);

            // Koerper
            boxen.push(SzeneBox {
                min: Vec3::new(x - 0.30, 0.26, 1.72 - 0.44),
                max: Vec3::new(x + 0.30, 0.72, 1.72 + 0.44),
                farbe,
                roughness: 0.72,
                metallic: 0.0,
                emissive: 0.0,
            });
            // Kopf & Schnauze
            boxen.push(SzeneBox {
                min: Vec3::new(x - 0.20, 0.68, 2.02 - 0.20),
                max: Vec3::new(x + 0.20, 1.08, 2.02 + 0.20),
                farbe,
                roughness: 0.72,
                metallic: 0.0,
                emissive: 0.0,
            });
            for ox in [-0.13, 0.13] {
                boxen.push(SzeneBox {
                    min: Vec3::new(x + ox - 0.05, 1.06, 2.02 - 0.04),
                    max: Vec3::new(x + ox + 0.05, 1.24, 2.02 + 0.04),
                    farbe,
                    roughness: 0.72,
                    metallic: 0.0,
                    emissive: 0.0,
                });
            }
            for ax in [-0.09, 0.09] {
                boxen.push(SzeneBox {
                    min: Vec3::new(x + ax - 0.03, 0.90, 2.20),
                    max: Vec3::new(x + ax + 0.03, 0.96, 2.24),
                    farbe: dunkel,
                    roughness: 0.25,
                    metallic: 0.0,
                    emissive: 0.0,
                });
            }

            // Zugehoeriger Lagerbox-Indikator im Schlachthausraum
            let hx = 1.25 + eintrag.platz as f32 * 0.76;
            boxen.push(SzeneBox {
                min: Vec3::new(hx - 0.21, 1.28, -12.55 - 0.32),
                max: Vec3::new(hx + 0.21, 1.56, -12.55 + 0.32),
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

    for e in bauer.eintraege {
        let mesh = meshes.add(Cuboid::new(e.size.x, e.size.y, e.size.z));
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
            PbrTexTyp::Unifarben => {
                let emissive_color = if e.info.emissive > 0.0 {
                    let lin = e.info.farbe.to_linear();
                    LinearRgba::rgb(
                        lin.red * e.info.emissive,
                        lin.green * e.info.emissive,
                        lin.blue * e.info.emissive,
                    )
                } else {
                    LinearRgba::BLACK
                };
                materialien.add(StandardMaterial {
                    base_color: e.info.farbe,
                    perceptual_roughness: e.info.roughness,
                    metallic: e.info.metallic,
                    emissive: emissive_color,
                    ..default()
                })
            }
        };

        let mut ec = commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat_handle),
            Transform::from_translation(e.center),
        ));
        if let Some(n) = e.name {
            ec.insert(Name::new(n));
        }
    }

    // Ziegel-Pyramiden-Daecher der Zwingerhaeuser
    let dach_mesh = meshes.add(
        bevy::prelude::Cone::new(2.38, 1.18)
            .mesh()
            .resolution(4)
            .build(),
    );
    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        commands.spawn((
            Mesh3d(dach_mesh.clone()),
            MeshMaterial3d(bib.ziegel.clone()),
            Transform::from_xyz(x, 2.94, 0.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
        // Warme Hoflaterne an jedem zweiten Zwinger als echtes PointLight
        if platz % 2 == 0 {
            commands.spawn((
                PointLight {
                    color: Color::srgb_u8(255, 198, 128),
                    intensity: 4_800.0,
                    range: 7.5,
                    ..default()
                },
                Transform::from_xyz(x + 0.72, 1.85, 1.72),
            ));
        }
    }

    // Organische mehrteilige Baumkronen (Sphaeren-Cluster mit PBR-Laub)
    let krone_gross = meshes.add(Sphere::new(1.65).mesh().ico(2).unwrap());
    let krone_mittel = meshes.add(Sphere::new(1.22).mesh().ico(2).unwrap());
    let krone_klein = meshes.add(Sphere::new(0.95).mesh().ico(2).unwrap());
    let baeume = [
        (-17.5, -8.5),
        (-16.0, 6.5),
        (17.5, -8.5),
        (17.0, 6.0),
        (-19.0, 13.0),
        (19.0, 13.0),
        (-11.5, -15.5),
        (11.5, -15.5),
    ];
    for (x, z) in baeume {
        commands.spawn((
            Mesh3d(krone_gross.clone()),
            MeshMaterial3d(bib.laub_a.clone()),
            Transform::from_xyz(x, 3.85, z).with_scale(Vec3::new(1.1, 0.9, 1.1)),
        ));
        commands.spawn((
            Mesh3d(krone_mittel.clone()),
            MeshMaterial3d(bib.laub_b.clone()),
            Transform::from_xyz(x + 0.75, 4.45, z + 0.55),
        ));
        commands.spawn((
            Mesh3d(krone_klein.clone()),
            MeshMaterial3d(bib.laub_b.clone()),
            Transform::from_xyz(x - 0.70, 4.75, z - 0.50),
        ));
    }

    // Hochwertiges reflektierendes Glas fuer Panorama-Fenster & Doppeltuer
    let glas_mat = materialien.add(StandardMaterial {
        base_color: Color::srgba_u8(230, 212, 185, 68),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.06,
        metallic: 0.1,
        reflectance: 0.85,
        ..default()
    });
    let fenster_glas = meshes.add(Cuboid::new(4.52, 1.64, 0.04));
    for sx in [-4.6, 4.6] {
        commands.spawn((
            Mesh3d(fenster_glas.clone()),
            MeshMaterial3d(glas_mat.clone()),
            Transform::from_xyz(sx, 1.78, -6.62),
        ));
    }
    let tuer_glas = meshes.add(Cuboid::new(0.03, 2.40, 1.06));
    for sx in [-1.26, 1.26] {
        commands.spawn((
            Mesh3d(tuer_glas.clone()),
            MeshMaterial3d(glas_mat.clone()),
            Transform::from_xyz(sx, 1.38, -5.98),
        ));
    }

    // 8 Lagerbox-Marker im Schlachthausraum (1:1 zu den 8 Zwingerplaetzen)
    let marker_mesh = meshes.add(Cuboid::new(0.42, 0.28, 0.64));
    let platzhalter_mat = materialien.add(StandardMaterial::default());
    for platz in 0..ANZAHL_ZWINGER {
        let hx = 1.25 + platz as f32 * 0.76;
        commands.spawn((
            Name::new(format!("LagerboxMarker {}", platz)),
            LagerboxMarker { platz },
            Mesh3d(marker_mesh.clone()),
            MeshMaterial3d(platzhalter_mat.clone()),
            Transform::from_xyz(hx, 1.42, -12.55),
            Visibility::Hidden,
        ));
    }

    // Raumlichter (PointLight) in der lebensgrossen Klinik
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(255, 236, 206),
            intensity: 75_000.0,
            range: 16.0,
            ..default()
        },
        Transform::from_xyz(0.0, 3.35, -7.8),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(255, 240, 220),
            intensity: 48_000.0,
            range: 12.0,
            ..default()
        },
        Transform::from_xyz(0.0, 3.35, -10.0),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(250, 252, 255),
            intensity: 85_000.0,
            range: 14.0,
            ..default()
        },
        Transform::from_xyz(-3.9, 3.35, -12.5),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(195, 222, 255),
            intensity: 40_000.0,
            range: 13.0,
            ..default()
        },
        Transform::from_xyz(3.9, 3.35, -12.5),
    ));
    // Subtiles rotes Warnlicht an der Schlachthaustuer
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(255, 60, 40),
            intensity: 3_500.0,
            range: 4.5,
            ..default()
        },
        Transform::from_xyz(2.75, 2.82, -10.42),
    ));
    // Hoflaternen-PointLights
    for (lx, lz) in [(-2.3, 1.0), (2.3, 1.0), (-2.3, -4.6), (2.3, -4.6)] {
        commands.spawn((
            PointLight {
                color: Color::srgb_u8(255, 202, 136),
                intensity: 14_000.0,
                range: 11.0,
                ..default()
            },
            Transform::from_xyz(lx, 3.10, lz),
        ));
    }

    // Haupt-Sonnenlicht mit 4 Shadow-Cascades fuer scharfe Schatten bis 120 m
    commands.spawn((
        SonneLicht,
        DirectionalLight {
            illuminance: 16_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            maximum_distance: 120.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(12.0, 14.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sammel_szene_boxen_ohne_tiere() {
        let boxen = sammel_szene_boxen(None);
        assert!(boxen.len() > 350);
    }
}
