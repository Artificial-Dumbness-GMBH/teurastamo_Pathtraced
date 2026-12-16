use bevy::{mesh::MeshBuilder, prelude::*};

use crate::{
    protokoll::StationZustand,
    sync::{tier_farbe, LagerboxMarker},
};

pub const ANZAHL_ZWINGER: usize = 8;
pub const ZWINGER_ABSTAND: f32 = 3.4;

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
struct BoxMatInfo {
    farbe: Color,
    roughness: f32,
    metallic: f32,
    emissive: f32,
}

impl BoxMatInfo {
    const fn matte(farbe: Color) -> Self {
        Self {
            farbe,
            roughness: 0.85,
            metallic: 0.0,
            emissive: 0.0,
        }
    }

    const fn metall(farbe: Color, roughness: f32) -> Self {
        Self {
            farbe,
            roughness,
            metallic: 0.85,
            emissive: 0.0,
        }
    }

    const fn leuchtend(farbe: Color, emissive: f32) -> Self {
        Self {
            farbe,
            roughness: 0.3,
            metallic: 0.0,
            emissive,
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
    let gras_a = BoxMatInfo::matte(Color::srgb_u8(184, 154, 112));
    let gras_b = BoxMatInfo::matte(Color::srgb_u8(170, 140, 100));
    let wand_zwinger = BoxMatInfo::matte(Color::srgb_u8(238, 218, 186));
    let dach_zwinger = BoxMatInfo::matte(Color::srgb_u8(222, 116, 48));
    let tuer_zwinger = BoxMatInfo::matte(Color::srgb_u8(118, 72, 44));
    let weg = BoxMatInfo::matte(Color::srgb_u8(224, 198, 162));
    let holz = BoxMatInfo::matte(Color::srgb_u8(128, 84, 50));
    let blaetter_a = BoxMatInfo::matte(Color::srgb_u8(168, 120, 56));
    let blaetter_b = BoxMatInfo::matte(Color::srgb_u8(212, 138, 60));
    let zaun = BoxMatInfo::matte(Color::srgb_u8(244, 228, 204));

    // 16x16 Boden-Grid
    for gx in 0..16 {
        for gz in 0..16 {
            let x = (gx as f32 - 7.5) * 5.0;
            let z = (gz as f32 - 7.5) * 5.0;
            let mat = if (gx + gz) % 2 == 0 { gras_a } else { gras_b };
            bauer.box_hinzufuegen(Vec3::new(x, -0.05, z), Vec3::new(5.0, 0.1, 5.0), mat, None);
        }
    }

    // 8 Zwingerhaeuser (nur Boxen fuer Pathtracer + Wege; visuelle Daecher als Cone unten)
    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        bauer.box_hinzufuegen(
            Vec3::new(x, 1.0, 0.0),
            Vec3::new(2.6, 2.0, 2.6),
            wand_zwinger,
            Some(&format!("Zwinger {}", platz)),
        );
        bauer.box_hinzufuegen(
            Vec3::new(x, 0.65, 1.32),
            Vec3::new(0.95, 1.3, 0.06),
            tuer_zwinger,
            None,
        );
        bauer.box_hinzufuegen(
            Vec3::new(x, 0.02, 2.6),
            Vec3::new(2.9, 0.04, 2.6),
            weg,
            None,
        );
        // Fuer Pathtracing auch gestuftes Satteldach als AABB-Pyramide anlegen,
        // waehrend die Bevy-Szene weiterhin den Cone nutzt:
        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(
                Vec3::new(x, 2.25, 0.0),
                Vec3::new(2.9, 0.5, 2.9),
                dach_zwinger,
                None,
            );
            bauer.box_hinzufuegen(
                Vec3::new(x, 2.72, 0.0),
                Vec3::new(1.7, 0.45, 1.7),
                dach_zwinger,
                None,
            );
        }
    }

    // Baeume
    let baeume = [
        (-13.0, -6.0),
        (-11.0, 5.0),
        (13.0, -7.0),
        (15.0, 3.0),
        (-15.0, 9.0),
        (16.0, 9.0),
    ];
    for (x, z) in baeume {
        bauer.box_hinzufuegen(
            Vec3::new(x, 1.0, z),
            Vec3::new(0.5, 2.0, 0.5),
            holz,
            None,
        );
        if bauer.nur_fuer_pathtracer {
            bauer.box_hinzufuegen(
                Vec3::new(x, 2.75, z),
                Vec3::new(2.2, 1.5, 2.2),
                blaetter_a,
                None,
            );
            bauer.box_hinzufuegen(
                Vec3::new(x, 3.85, z),
                Vec3::new(1.5, 1.3, 1.5),
                blaetter_b,
                None,
            );
        }
    }

    // Zaun bei z = -11.0
    for i in 0..=10 {
        bauer.box_hinzufuegen(
            Vec3::new((i - 5) as f32 * 3.0, 0.6, -11.0),
            Vec3::new(0.18, 1.2, 0.18),
            zaun,
            None,
        );
    }
    for y in [0.5, 1.0] {
        bauer.box_hinzufuegen(
            Vec3::new(0.0, y, -11.0),
            Vec3::new(30.0, 0.12, 0.08),
            zaun,
            None,
        );
    }

    // =========================================================================
    // Praxisgebaeude (M4): zwischen Zwingerreihe (z=0) und Zaun (z=-11) bei z=-7.5
    // =========================================================================
    let fassade = BoxMatInfo::matte(Color::srgb_u8(242, 226, 202));
    let dach_praxis = BoxMatInfo::matte(Color::srgb_u8(198, 124, 72));
    let boden_praxis = BoxMatInfo::matte(Color::srgb_u8(220, 198, 170));
    let boden_kalt = BoxMatInfo::matte(Color::srgb_u8(58, 65, 74));
    let wand_kalt = BoxMatInfo::matte(Color::srgb_u8(204, 222, 226));
    let innen_wand = BoxMatInfo::matte(Color::srgb_u8(244, 232, 212));
    let rahmen_metall = BoxMatInfo::metall(Color::srgb_u8(110, 120, 130), 0.35);
    let stahltuer = BoxMatInfo::metall(Color::srgb_u8(125, 134, 144), 0.32);
    let rot = BoxMatInfo::matte(Color::srgb_u8(222, 86, 42));
    let weiss = BoxMatInfo::matte(Color::srgb_u8(248, 240, 226));
    let holz_hell = BoxMatInfo::matte(Color::srgb_u8(196, 136, 76));
    let blau_bank = BoxMatInfo::matte(Color::srgb_u8(224, 126, 50));
    let edelstahl = BoxMatInfo::metall(Color::srgb_u8(186, 194, 202), 0.25);
    let dunkel = BoxMatInfo::matte(Color::srgb_u8(42, 46, 54));
    let lager_box_mat = BoxMatInfo::matte(Color::srgb_u8(165, 174, 184));
    let regal_mat = BoxMatInfo::metall(Color::srgb_u8(140, 148, 158), 0.45);
    let lampe_weiss = BoxMatInfo::leuchtend(Color::srgb_u8(255, 252, 235), 4.0);
    let lampe_rot = BoxMatInfo::leuchtend(Color::srgb_u8(255, 45, 40), 5.0);
    let inventar_gruen = BoxMatInfo::matte(Color::srgb_u8(68, 168, 118));
    let inventar_blau = BoxMatInfo::matte(Color::srgb_u8(66, 135, 210));
    let inventar_rot = BoxMatInfo::matte(Color::srgb_u8(205, 72, 68));

    // Bodenplatte 12.4 x 5.4 und Vorplatz-Weg
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.0, -7.5),
        Vec3::new(12.4, 0.1, 5.4),
        boden_praxis,
        Some("Praxis Bodenplatte"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 0.02, -3.5),
        Vec3::new(2.8, 0.04, 2.8),
        weg,
        None,
    );
    // Kalter dunkler Boden im Schlachthausraum
    bauer.box_hinzufuegen(
        Vec3::new(3.0, 0.055, -8.9),
        Vec3::new(5.8, 0.01, 2.0),
        boden_kalt,
        None,
    );
    // Flachdach
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 3.13, -7.5),
        Vec3::new(12.3, 0.16, 5.3),
        dach_praxis,
        Some("Praxis Dach"),
    );

    // Rueckwand & Seitenwaende (Wandstaerke 0.2)
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 1.55, -9.9),
        Vec3::new(12.0, 3.0, 0.2),
        fassade,
        Some("Praxis Rueckwand"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(-5.9, 1.55, -7.5),
        Vec3::new(0.2, 3.0, 5.0),
        fassade,
        Some("Praxis Westwand"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(5.9, 1.55, -7.5),
        Vec3::new(0.2, 3.0, 5.0),
        fassade,
        Some("Praxis Ostwand"),
    );

    // Gekachelte, blasse Innenverkleidung fuer den Schlachthausraum
    bauer.box_hinzufuegen(
        Vec3::new(3.0, 1.55, -9.78),
        Vec3::new(5.7, 2.95, 0.04),
        wand_kalt,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(5.78, 1.55, -8.9),
        Vec3::new(0.04, 2.95, 2.0),
        wand_kalt,
        None,
    );

    // Vorderfassade (z = -5.1) mit mittiger Eingangsoeffnung (2.0 x 2.4) und Fenstern
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 2.75, -5.1),
        Vec3::new(2.0, 0.6, 0.2),
        fassade,
        None,
    );
    for sx in [-1.4, 1.4, -5.6, 5.6] {
        bauer.box_hinzufuegen(
            Vec3::new(sx, 1.55, -5.1),
            Vec3::new(0.8, 3.0, 0.2),
            fassade,
            None,
        );
    }
    for sx in [-3.5, 3.5] {
        // Bruestung unter Fenster
        bauer.box_hinzufuegen(
            Vec3::new(sx, 0.50, -5.1),
            Vec3::new(3.4, 0.9, 0.2),
            fassade,
            None,
        );
        // Sturz ueber Fenster
        bauer.box_hinzufuegen(
            Vec3::new(sx, 2.70, -5.1),
            Vec3::new(3.4, 0.7, 0.2),
            fassade,
            None,
        );
        // Fensterrahmen
        bauer.box_hinzufuegen(
            Vec3::new(sx, 0.97, -5.1),
            Vec3::new(3.4, 0.05, 0.22),
            rahmen_metall,
            None,
        );
        bauer.box_hinzufuegen(
            Vec3::new(sx, 2.33, -5.1),
            Vec3::new(3.4, 0.05, 0.22),
            rahmen_metall,
            None,
        );
    }

    // Geoeffnete Glas-Doppeltuer-Rahmen seitlich am Eingang
    for sx in [-1.06, 1.06] {
        bauer.box_hinzufuegen(
            Vec3::new(sx, 1.25, -4.65),
            Vec3::new(0.06, 2.35, 0.85),
            rahmen_metall,
            None,
        );
    }

    // Schild mit rotem Kreuz ueber dem Eingang
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 2.78, -4.96),
        Vec3::new(1.4, 0.56, 0.08),
        weiss,
        Some("Klinikschild"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 2.78, -4.91),
        Vec3::new(0.38, 0.12, 0.04),
        rot,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 2.78, -4.91),
        Vec3::new(0.12, 0.38, 0.04),
        rot,
        None,
    );

    // Zwischenwand Vorderbereich <-> Flur (z = -6.5), Durchgang 2.4m breit
    bauer.box_hinzufuegen(
        Vec3::new(-3.5, 1.55, -6.5),
        Vec3::new(4.6, 3.0, 0.2),
        innen_wand,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(3.5, 1.55, -6.5),
        Vec3::new(4.6, 3.0, 0.2),
        innen_wand,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 2.75, -6.5),
        Vec3::new(2.4, 0.6, 0.2),
        innen_wand,
        None,
    );

    // Trennwand zwischen Behandlungszimmer (links) und Schlachthausraum (rechts)
    bauer.box_hinzufuegen(
        Vec3::new(0.0, 1.55, -8.85),
        Vec3::new(0.2, 3.0, 2.1),
        innen_wand,
        None,
    );

    // Flur-Rueckwand zum Behandlungszimmer (z = -7.8), Tuer bei x = -3.0 (1.0 x 2.1)
    bauer.box_hinzufuegen(
        Vec3::new(-4.65, 1.55, -7.8),
        Vec3::new(2.3, 3.0, 0.2),
        innen_wand,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(-1.25, 1.55, -7.8),
        Vec3::new(2.5, 3.0, 0.2),
        innen_wand,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(-3.0, 2.60, -7.8),
        Vec3::new(1.0, 0.9, 0.2),
        innen_wand,
        None,
    );
    // Geoeffnetes weisses Tuerblatt im Behandlungszimmer
    bauer.box_hinzufuegen(
        Vec3::new(-3.52, 1.10, -8.28),
        Vec3::new(0.06, 2.05, 0.92),
        weiss,
        None,
    );

    // Flur-Rueckwand zum Schlachthausraum (z = -7.8), Stahltuer-Oeffnung bei x = 3.0 (2.1 x 2.2)
    bauer.box_hinzufuegen(
        Vec3::new(0.975, 1.55, -7.8),
        Vec3::new(1.95, 3.0, 0.2),
        innen_wand,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(4.925, 1.55, -7.8),
        Vec3::new(1.75, 3.0, 0.2),
        innen_wand,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(3.0, 2.65, -7.8),
        Vec3::new(2.1, 0.8, 0.2),
        innen_wand,
        None,
    );
    // Schwerer Stahlrahmen, rote Warnstreifen, Laufschiene, aufgeschobene Stahltuer & Signallampe
    for sx in [1.92, 4.08] {
        bauer.box_hinzufuegen(
            Vec3::new(sx, 1.15, -7.72),
            Vec3::new(0.10, 2.25, 0.24),
            rahmen_metall,
            None,
        );
        // Rote Warnstreifen
        for wy in [0.45, 1.15, 1.85] {
            bauer.box_hinzufuegen(
                Vec3::new(sx, wy, -7.59),
                Vec3::new(0.11, 0.22, 0.03),
                rot,
                None,
            );
        }
    }
    bauer.box_hinzufuegen(
        Vec3::new(3.0, 2.28, -7.72),
        Vec3::new(2.26, 0.12, 0.24),
        rahmen_metall,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(3.9, 2.40, -7.66),
        Vec3::new(3.9, 0.08, 0.10),
        edelstahl,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(4.95, 1.15, -7.65),
        Vec3::new(1.95, 2.15, 0.08),
        stahltuer,
        Some("Schlachthaustuer"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(2.05, 2.52, -7.62),
        Vec3::new(0.18, 0.18, 0.14),
        lampe_rot,
        Some("Signallampe"),
    );

    // Rezeption (links vorn): weisse Theke mit Holzplatte + Monitor
    bauer.box_hinzufuegen(
        Vec3::new(-3.6, 0.52, -5.75),
        Vec3::new(2.4, 0.94, 0.70),
        weiss,
        Some("Rezeptionstheke"),
    );
    bauer.box_hinzufuegen(
        Vec3::new(-3.6, 1.02, -5.75),
        Vec3::new(2.5, 0.06, 0.80),
        holz_hell,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(-3.6, 1.12, -5.75),
        Vec3::new(0.12, 0.14, 0.12),
        dunkel,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(-3.6, 1.32, -5.75),
        Vec3::new(0.56, 0.34, 0.05),
        dunkel,
        None,
    );

    // Wartebereich (rechts vorn): zwei blaue Sitzbaenke mit Lehne & Seitenteilen
    for bx in [2.6, 4.5] {
        bauer.box_hinzufuegen(
            Vec3::new(bx, 0.44, -5.85),
            Vec3::new(1.45, 0.10, 0.52),
            blau_bank,
            None,
        );
        bauer.box_hinzufuegen(
            Vec3::new(bx, 0.72, -6.08),
            Vec3::new(1.45, 0.48, 0.08),
            blau_bank,
            None,
        );
        for leg_x in [bx - 0.68, bx + 0.68] {
            bauer.box_hinzufuegen(
                Vec3::new(leg_x, 0.34, -5.85),
                Vec3::new(0.08, 0.58, 0.54),
                rahmen_metall,
                None,
            );
        }
    }

    // Behandlungszimmer (links hinten): Untersuchungstisch, Rollhocker, Schrank, Waschtisch, Deckenlampe
    bauer.box_hinzufuegen(
        Vec3::new(-3.0, 0.42, -9.05),
        Vec3::new(0.45, 0.74, 0.70),
        weiss,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(-3.0, 0.82, -9.05),
        Vec3::new(1.50, 0.08, 0.82),
        edelstahl,
        Some("Untersuchungstisch"),
    );
    // Rollhocker
    bauer.box_hinzufuegen(
        Vec3::new(-1.85, 0.24, -8.95),
        Vec3::new(0.32, 0.38, 0.32),
        rahmen_metall,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(-1.85, 0.47, -8.95),
        Vec3::new(0.40, 0.08, 0.40),
        blau_bank,
        None,
    );
    // Weisser Schrank
    bauer.box_hinzufuegen(
        Vec3::new(-5.45, 0.95, -9.0),
        Vec3::new(0.60, 1.80, 1.20),
        weiss,
        None,
    );
    // Kleiner Waschtisch
    bauer.box_hinzufuegen(
        Vec3::new(-4.5, 0.45, -9.55),
        Vec3::new(0.70, 0.80, 0.50),
        weiss,
        None,
    );
    bauer.box_hinzufuegen(
        Vec3::new(-4.5, 0.92, -9.68),
        Vec3::new(0.08, 0.16, 0.14),
        edelstahl,
        None,
    );
    // Deckenlampe Behandlungszimmer
    bauer.box_hinzufuegen(
        Vec3::new(-3.0, 2.98, -8.9),
        Vec3::new(1.0, 0.06, 0.35),
        lampe_weiss,
        None,
    );

    // Schlachthausraum (rechts hinten): Deckenschiene, 8 Haken, 8 Lagerboxen, 2 Regale (3 Boeden)
    bauer.box_hinzufuegen(
        Vec3::new(3.0, 2.72, -8.95),
        Vec3::new(4.6, 0.08, 0.08),
        edelstahl,
        None,
    );
    for platz in 0..ANZAHL_ZWINGER {
        let hx = 1.0 + platz as f32 * 0.57;
        // Hakenstange von Deckenschiene
        bauer.box_hinzufuegen(
            Vec3::new(hx, 2.08, -8.95),
            Vec3::new(0.04, 1.20, 0.04),
            edelstahl,
            None,
        );
        // Lagerbox direkt unter jedem Haken (0.50 x 0.40 x 0.55)
        bauer.box_hinzufuegen(
            Vec3::new(hx, 1.26, -8.95),
            Vec3::new(0.48, 0.40, 0.55),
            lager_box_mat,
            Some(&format!("Lagerbox {}", platz)),
        );
    }

    // Zwei Regale mit je 3 Boeden (1.8m hoch) + Inventar-Boxen
    for rz in [-8.38, -9.35] {
        for dx in [-0.20, 0.20] {
            for dz in [-0.36, 0.36] {
                bauer.box_hinzufuegen(
                    Vec3::new(5.45 + dx, 0.95, rz + dz),
                    Vec3::new(0.05, 1.80, 0.05),
                    regal_mat,
                    None,
                );
            }
        }
        for (idx, by) in [0.55_f32, 1.12, 1.68].iter().enumerate() {
            bauer.box_hinzufuegen(
                Vec3::new(5.45, *by, rz),
                Vec3::new(0.45, 0.05, 0.78),
                regal_mat,
                None,
            );
            let box_mat = match idx {
                0 => inventar_gruen,
                1 => inventar_blau,
                _ => inventar_rot,
            };
            bauer.box_hinzufuegen(
                Vec3::new(5.45, *by + 0.11, rz - 0.16),
                Vec3::new(0.24, 0.16, 0.22),
                box_mat,
                None,
            );
            bauer.box_hinzufuegen(
                Vec3::new(5.45, *by + 0.09, rz + 0.18),
                Vec3::new(0.20, 0.12, 0.24),
                weiss,
                None,
            );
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

    // Lebende Tiere aus dem aktuellen Serverzustand ebenfalls als Boxen fuer den Pathtracer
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
                min: Vec3::new(x - 0.30, 0.195, 1.4 - 0.45),
                max: Vec3::new(x + 0.30, 0.645, 1.4 + 0.45),
                farbe,
                roughness: 0.65,
                metallic: 0.0,
                emissive: 0.0,
            });
            // Kopf
            boxen.push(SzeneBox {
                min: Vec3::new(x - 0.21, 0.59, 1.72 - 0.21),
                max: Vec3::new(x + 0.21, 1.01, 1.72 + 0.21),
                farbe,
                roughness: 0.65,
                metallic: 0.0,
                emissive: 0.0,
            });
            // Ohren
            for ox in [-0.13, 0.13] {
                boxen.push(SzeneBox {
                    min: Vec3::new(x + ox - 0.05, 0.98, 1.72 - 0.04),
                    max: Vec3::new(x + ox + 0.05, 1.14, 1.72 + 0.04),
                    farbe,
                    roughness: 0.65,
                    metallic: 0.0,
                    emissive: 0.0,
                });
            }
            // Augen
            for ax in [-0.10, 0.10] {
                boxen.push(SzeneBox {
                    min: Vec3::new(x + ax - 0.03, 0.82, 1.92),
                    max: Vec3::new(x + ax + 0.03, 0.88, 1.96),
                    farbe: dunkel,
                    roughness: 0.4,
                    metallic: 0.0,
                    emissive: 0.0,
                });
            }

            // Zugehoeriger Lagerbox-Indikator im Schlachthausraum
            let hx = 1.0 + eintrag.platz as f32 * 0.57;
            boxen.push(SzeneBox {
                min: Vec3::new(hx - 0.17, 1.14, -8.95 - 0.29),
                max: Vec3::new(hx + 0.17, 1.38, -8.95 + 0.29),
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
) {
    let mut bauer = SzeneBauer {
        nur_fuer_pathtracer: false,
        eintraege: Vec::with_capacity(512),
    };
    baue_statische_geometrie(&mut bauer);
    for e in bauer.eintraege {
        let mesh = meshes.add(Cuboid::new(e.size.x, e.size.y, e.size.z));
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
        let mat = materialien.add(StandardMaterial {
            base_color: e.info.farbe,
            perceptual_roughness: e.info.roughness,
            metallic: e.info.metallic,
            emissive: emissive_color,
            ..default()
        });
        let mut ec = commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::from_translation(e.center),
        ));
        if let Some(n) = e.name {
            ec.insert(Name::new(n));
        }
    }

    // Daecher der Zwingerhaeuser (Pyramiden-Cones wie in M2)
    let dach = materialien.add(Color::srgb_u8(222, 116, 48));
    let dach_mesh = meshes.add(
        bevy::prelude::Cone::new(2.192, 1.1)
            .mesh()
            .resolution(4)
            .build(),
    );
    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        commands.spawn((
            Mesh3d(dach_mesh.clone()),
            MeshMaterial3d(dach.clone()),
            Transform::from_xyz(x, 2.55, 0.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
    }

    // Baumkronen (Cones wie in M2)
    let blaetter_a = materialien.add(Color::srgb_u8(168, 120, 56));
    let blaetter_b = materialien.add(Color::srgb_u8(212, 138, 60));
    let krone_unten_mesh = meshes.add(
        bevy::prelude::Cone::new(1.63, 1.7)
            .mesh()
            .resolution(4)
            .build(),
    );
    let krone_oben_mesh = meshes.add(
        bevy::prelude::Cone::new(1.13, 1.5)
            .mesh()
            .resolution(4)
            .build(),
    );
    let baeume = [
        (-13.0, -6.0),
        (-11.0, 5.0),
        (13.0, -7.0),
        (15.0, 3.0),
        (-15.0, 9.0),
        (16.0, 9.0),
    ];
    for (x, z) in baeume {
        commands.spawn((
            Mesh3d(krone_unten_mesh.clone()),
            MeshMaterial3d(blaetter_a.clone()),
            Transform::from_xyz(x, 2.85, z)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
        commands.spawn((
            Mesh3d(krone_oben_mesh.clone()),
            MeshMaterial3d(blaetter_b.clone()),
            Transform::from_xyz(x, 3.95, z)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
    }

    // Halbtransparente Glasscheiben fuer Praxis-Fenster & Doppeltuer
    let glas_mat = materialien.add(StandardMaterial {
        base_color: Color::srgba_u8(170, 220, 245, 85),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.1,
        ..default()
    });
    let fenster_glas = meshes.add(Cuboid::new(3.4, 1.32, 0.04));
    for sx in [-3.5, 3.5] {
        commands.spawn((
            Mesh3d(fenster_glas.clone()),
            MeshMaterial3d(glas_mat.clone()),
            Transform::from_xyz(sx, 1.65, -5.1),
        ));
    }
    let tuer_glas = meshes.add(Cuboid::new(0.03, 2.25, 0.78));
    for sx in [-1.06, 1.06] {
        commands.spawn((
            Mesh3d(tuer_glas.clone()),
            MeshMaterial3d(glas_mat.clone()),
            Transform::from_xyz(sx, 1.25, -4.65),
        ));
    }

    // 8 Lagerbox-Marker im Schlachthausraum (1:1 zu den 8 Zwingerplaetzen)
    let marker_mesh = meshes.add(Cuboid::new(0.34, 0.24, 0.58));
    let platzhalter_mat = materialien.add(StandardMaterial::default());
    for platz in 0..ANZAHL_ZWINGER {
        let hx = 1.0 + platz as f32 * 0.57;
        commands.spawn((
            Name::new(format!("LagerboxMarker {}", platz)),
            LagerboxMarker { platz },
            Mesh3d(marker_mesh.clone()),
            MeshMaterial3d(platzhalter_mat.clone()),
            Transform::from_xyz(hx, 1.26, -8.95),
            Visibility::Hidden,
        ));
    }

    // Raumlichter (PointLight) in der Praxis, damit Innenraeume nicht grau werden
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(255, 245, 225),
            intensity: 45_000.0,
            range: 12.0,
            ..default()
        },
        Transform::from_xyz(0.0, 2.75, -5.75),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(245, 248, 255),
            intensity: 32_000.0,
            range: 9.0,
            ..default()
        },
        Transform::from_xyz(0.0, 2.75, -7.15),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(245, 255, 255),
            intensity: 55_000.0,
            range: 10.0,
            ..default()
        },
        Transform::from_xyz(-3.0, 2.75, -8.9),
    ));
    // Schlachthausraum bewusst kuehler & etwas dunkler
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(200, 225, 255),
            intensity: 26_000.0,
            range: 9.0,
            ..default()
        },
        Transform::from_xyz(3.0, 2.75, -8.9),
    ));

    // Haupt-Sonnenlicht
    commands.spawn((
        SonneLicht,
        DirectionalLight {
            illuminance: 15_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(8.0, 12.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sammel_szene_boxen_ohne_tiere() {
        let boxen = sammel_szene_boxen(None);
        // 256 Bodenplatten + 8 Zwinger + Baeume + Zaun + Praxisgebaeude
        assert!(boxen.len() > 300);
    }
}
