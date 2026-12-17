use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    animationen::SchlagFeedback,
    audio::AudioStatus,
    extras::Az5Zustand,
    fotomodus::FotomodusStatus,
    grafik_settings::GrafikEinstellungen,
    interaktion::InteraktionsStatus,
    native_upscaler::UpscalerModus,
    net::{NetzClient, VerbindungsStatus},
    rt_renderer::{RenderModus, RtStatus, DISPLAY_H, DISPLAY_W},
    shader::TagNachtZustand,
    steuerung::SpielerZustand,
    sync::{tier_farbe, AusgewaehlterZwinger},
    szene::ANZAHL_ZWINGER,
};

#[derive(Component)]
struct HudWurzel;

#[derive(Component)]
struct HudKopfzeile;

#[derive(Component)]
struct HudZwingerPfeil(usize);

#[derive(Component)]
struct HudZwingerFarbe(usize);

#[derive(Component)]
struct HudZwingerText(usize);

#[derive(Component)]
struct HudWarteschlangeText;

#[derive(Component)]
struct HudStatusText;

#[derive(Component)]
struct HudVerlaufText;

#[derive(Component)]
struct HudGrafikText;

#[derive(Component)]
struct Fadenkreuz;

#[derive(Component)]
struct HudBonkBanner;

#[derive(Component)]
struct HudBonkText;

#[derive(Component)]
struct HudInteraktionHinweis;

#[derive(Component)]
struct HudInteraktionText;

#[derive(Component)]
struct HudSpielerText;

#[derive(Component)]
struct HudAusdauerFill;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hud_aufbauen).add_systems(
            Update,
            (hud_panel_aktualisieren, hud_status_aktualisieren),
        );
    }
}

fn hud_aufbauen(mut commands: Commands) {
    let panel_bg = Color::srgba_u8(46, 32, 22, 218);
    let titel_font = TextFont {
        font_size: FontSize::Px(19.0),
        ..default()
    };
    let text_font = TextFont {
        font_size: FontSize::Px(13.5),
        ..default()
    };
    let klein_font = TextFont {
        font_size: FontSize::Px(12.0),
        ..default()
    };

    commands
        .spawn((
            HudWurzel,
            GlobalZIndex(10),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Visibility::Visible,
        ))
        .with_children(|root| {
            // Linkes oberes Zwinger-Panel (analog Spiel3D.hudZeichnen)
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(15.0),
                    top: px(15.0),
                    width: px(360.0),
                    padding: UiRect::all(px(14.0)),
                    row_gap: px(5.0),
                    flex_direction: FlexDirection::Column,
                    border_radius: BorderRadius::all(px(14.0)),
                    ..default()
                },
                BackgroundColor(panel_bg),
            ))
            .with_children(|panel| {
                panel.spawn((
                    HudKopfzeile,
                    Text::new("TierheimPlus 3D – Server wird gesucht"),
                    titel_font.clone(),
                    TextColor(Color::srgb_u8(248, 232, 208)),
                ));

                for platz in 0..ANZAHL_ZWINGER {
                    panel
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(7.0),
                            height: px(20.0),
                            ..default()
                        })
                        .with_children(|zeile| {
                            zeile.spawn((
                                HudZwingerPfeil(platz),
                                Node {
                                    width: px(14.0),
                                    ..default()
                                },
                                Text::new(if platz == 0 { ">" } else { " " }),
                                text_font.clone(),
                                TextColor(Color::srgb_u8(245, 148, 56)),
                            ));
                            zeile.spawn((
                                HudZwingerFarbe(platz),
                                Node {
                                    width: px(12.0),
                                    height: px(12.0),
                                    border_radius: BorderRadius::all(px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba_u8(126, 98, 72, 120)),
                            ));
                            zeile.spawn((
                                HudZwingerText(platz),
                                Text::new(format!("[{}] - leer -", platz + 1)),
                                text_font.clone(),
                                TextColor(Color::srgb_u8(198, 174, 146)),
                            ));
                        });
                }

                panel.spawn((
                    HudWarteschlangeText,
                    Node {
                        margin: UiRect::top(px(6.0)),
                        ..default()
                    },
                    Text::new("Tierarzt-Warteschlange: -"),
                    klein_font.clone(),
                    TextColor(Color::srgb_u8(242, 198, 142)),
                ));
            });

            // Rechtes oberes Grafik-/Upscaling-Panel (RT/PT/FSR/XeSS/FPS)
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: px(15.0),
                    top: px(15.0),
                    width: px(320.0),
                    padding: UiRect::all(px(12.0)),
                    border_radius: BorderRadius::all(px(12.0)),
                    ..default()
                },
                BackgroundColor(panel_bg),
            ))
            .with_children(|gpanel| {
                gpanel.spawn((
                    HudGrafikText,
                    Text::new("Modus: Raster | [R] RT/PT [G] Upscaler [H] Qualitaet"),
                    klein_font.clone(),
                    TextColor(Color::srgb_u8(248, 188, 118)),
                ));
            });

            // Untere Statusleiste
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(15.0),
                    right: px(15.0),
                    bottom: px(15.0),
                    padding: UiRect::axes(px(16.0), px(10.0)),
                    row_gap: px(4.0),
                    flex_direction: FlexDirection::Column,
                    border_radius: BorderRadius::all(px(14.0)),
                    ..default()
                },
                BackgroundColor(panel_bg),
            ))
            .with_children(|bar| {
                bar.spawn((
                    HudStatusText,
                    Text::new("Status: Suche Server …"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb_u8(248, 232, 208)),
                ));
                bar.spawn((
                    HudVerlaufText,
                    Text::new("Behandlungsverlauf: -"),
                    klein_font.clone(),
                    TextColor(Color::srgb_u8(232, 208, 178)),
                ));
                bar.spawn((
                    Text::new(
                        "WASD | Shift: Sprint | C/Ctrl: Ducken | J: Springen | Tab: Lampe | I: Interaktion | K/LMB: Klaps | V: Flug | R/F3/G/H/F1 | M: Audio | F: Foto",
                    ),
                    klein_font.clone(),
                    TextColor(Color::srgb_u8(214, 186, 154)),
                ));
            });

            // Spieler-Status & Ausdauer-Leiste ueber der Statusleiste links
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(15.0),
                    bottom: px(106.0),
                    width: px(370.0),
                    padding: UiRect::axes(px(12.0), px(8.0)),
                    row_gap: px(5.0),
                    flex_direction: FlexDirection::Column,
                    border_radius: BorderRadius::all(px(10.0)),
                    ..default()
                },
                BackgroundColor(panel_bg),
            ))
            .with_children(|sp| {
                sp.spawn((
                    HudSpielerText,
                    Text::new("Modus: Laufen | Hof | Lampe [Tab]: Aus | Ausdauer: 100%"),
                    klein_font.clone(),
                    TextColor(Color::srgb_u8(248, 232, 208)),
                ));
                sp.spawn((
                    Node {
                        width: percent(100),
                        height: px(7.0),
                        border_radius: BorderRadius::all(px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba_u8(24, 18, 14, 180)),
                ))
                .with_children(|track| {
                    track.spawn((
                        HudAusdauerFill,
                        Node {
                            width: percent(100),
                            height: percent(100),
                            border_radius: BorderRadius::all(px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(118, 214, 114)),
                    ));
                });
            });

            // Kontext-Hinweis unter dem Fadenkreuz ([I] Interagieren / Streicheln / Tuer)
            root.spawn((
                HudInteraktionHinweis,
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(54),
                    left: percent(25),
                    right: percent(25),
                    padding: UiRect::axes(px(14.0), px(7.0)),
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba_u8(36, 26, 18, 224)),
                Visibility::Hidden,
            ))
            .with_children(|h| {
                h.spawn((
                    HudInteraktionText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.5),
                        ..default()
                    },
                    TextColor(Color::srgb_u8(255, 224, 148)),
                ));
            });

            // BONK / Klaps Feedback Banner oben mittig
            root.spawn((
                HudBonkBanner,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(18.0),
                    left: percent(28),
                    right: percent(28),
                    padding: UiRect::axes(px(18.0), px(10.0)),
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(14.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba_u8(224, 108, 34, 232)),
                Visibility::Hidden,
            ))
            .with_children(|b| {
                b.spawn((
                    HudBonkText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb_u8(255, 248, 234)),
                ));
            });

            // Dezentes Fadenkreuz in der Bildschirmmitte bei Maus-Sperre
            root.spawn((
                Fadenkreuz,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    top: percent(50),
                    width: px(6.0),
                    height: px(6.0),
                    margin: UiRect {
                        left: px(-3.0),
                        top: px(-3.0),
                        ..default()
                    },
                    border_radius: BorderRadius::all(px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba_u8(255, 255, 255, 190)),
                Visibility::Hidden,
            ));
        });
}

#[derive(bevy::ecs::system::SystemParam)]
struct HudPanelResourcen<'w> {
    netz: Res<'w, NetzClient>,
    ausgewaehlt: Res<'w, AusgewaehlterZwinger>,
    tag_nacht: Res<'w, TagNachtZustand>,
    fotomodus: Res<'w, FotomodusStatus>,
    feedback: Res<'w, SchlagFeedback>,
    interaktion: Res<'w, InteraktionsStatus>,
    az5: Res<'w, Az5Zustand>,
}

fn hud_panel_aktualisieren(
    res: HudPanelResourcen,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    mut hud_vis: Query<
        &mut Visibility,
        (
            With<HudWurzel>,
            Without<Fadenkreuz>,
            Without<HudBonkBanner>,
            Without<HudInteraktionHinweis>,
        ),
    >,
    mut fadenkreuz_q: Query<
        (&mut Visibility, &mut Node, &mut BackgroundColor),
        (
            With<Fadenkreuz>,
            Without<HudWurzel>,
            Without<HudZwingerFarbe>,
            Without<HudBonkBanner>,
            Without<HudInteraktionHinweis>,
            Without<HudAusdauerFill>,
        ),
    >,
    mut bonk_vis: Query<
        &mut Visibility,
        (
            With<HudBonkBanner>,
            Without<HudWurzel>,
            Without<Fadenkreuz>,
            Without<HudInteraktionHinweis>,
        ),
    >,
    mut kopf_q: Query<
        &mut Text,
        (
            With<HudKopfzeile>,
            Without<HudZwingerPfeil>,
            Without<HudZwingerText>,
            Without<HudWarteschlangeText>,
            Without<HudBonkText>,
        ),
    >,
    mut pfeil_q: Query<
        (&HudZwingerPfeil, &mut Text),
        (
            Without<HudKopfzeile>,
            Without<HudZwingerText>,
            Without<HudWarteschlangeText>,
            Without<HudBonkText>,
        ),
    >,
    mut farbe_q: Query<(&HudZwingerFarbe, &mut BackgroundColor), Without<Fadenkreuz>>,
    mut zeile_q: Query<
        (&HudZwingerText, &mut Text, &mut TextColor),
        (
            Without<HudKopfzeile>,
            Without<HudZwingerPfeil>,
            Without<HudWarteschlangeText>,
            Without<HudBonkText>,
        ),
    >,
    mut warte_q: Query<
        &mut Text,
        (
            With<HudWarteschlangeText>,
            Without<HudKopfzeile>,
            Without<HudZwingerPfeil>,
            Without<HudZwingerText>,
            Without<HudBonkText>,
        ),
    >,
    mut bonk_text_q: Query<
        &mut Text,
        (
            With<HudBonkText>,
            Without<HudKopfzeile>,
            Without<HudZwingerPfeil>,
            Without<HudZwingerText>,
            Without<HudWarteschlangeText>,
        ),
    >,
) {
    for mut vis in &mut hud_vis {
        *vis = if res.fotomodus.aktiv {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    let gesperrt = !res.fotomodus.aktiv
        && cursor
            .iter()
            .any(|o| o.grab_mode == CursorGrabMode::Locked);
    let schwung = res.feedback.schwung_timer > 0.0;
    for (mut vis, mut node, mut bg) in &mut fadenkreuz_q {
        *vis = if gesperrt {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if schwung {
            node.width = px(14.0);
            node.height = px(14.0);
            node.margin.left = px(-7.0);
            node.margin.top = px(-7.0);
            node.border_radius = BorderRadius::all(px(7.0));
            bg.0 = Color::srgba_u8(255, 148, 48, 240);
        } else {
            node.width = px(6.0);
            node.height = px(6.0);
            node.margin.left = px(-3.0);
            node.margin.top = px(-3.0);
            node.border_radius = BorderRadius::all(px(3.0));
            bg.0 = Color::srgba_u8(255, 255, 255, 190);
        }
    }

    let az5_live = if res.az5.aktiv {
        Some(format!(
            "⚠ AZ-5 AKTIV ({:.1}s) | {:.0} Roentgen/h{}",
            res.az5.timer,
            res.az5.roentgen,
            res.az5
                .meldung
                .as_ref()
                .map(|(m, _)| format!(" – {m}"))
                .unwrap_or_default()
        ))
    } else {
        res.az5.meldung.as_ref().map(|(m, _)| m.clone())
    };
    let toast_msg: Option<String> = az5_live
        .or_else(|| res.feedback.meldung.as_ref().map(|(m, _)| m.clone()))
        .or_else(|| res.interaktion.meldung.as_ref().map(|(m, _)| m.clone()));
    for mut vis in &mut bonk_vis {
        *vis = if !res.fotomodus.aktiv && toast_msg.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Some(ref msg) = toast_msg {
        for mut txt in &mut bonk_text_q {
            txt.0 = msg.clone();
        }
    }

    if res.fotomodus.aktiv {
        return;
    }

    let verbindungs_text = match res.netz.status {
        VerbindungsStatus::Lokal => "lokal: List/Queue/Stack",
        VerbindungsStatus::Verbunden => "Java-Server verbunden",
    };
    let netz = &res.netz;
    let ausgewaehlt = &res.ausgewaehlt;
    let tag_nacht = &res.tag_nacht;
    let tageszeit = tag_nacht.label();
    for mut text in &mut kopf_q {
        text.0 = format!("TierheimPlus 3D  [{verbindungs_text} | {tageszeit}]");
    }

    for (pfeil, mut text) in &mut pfeil_q {
        text.0 = if pfeil.0 == ausgewaehlt.platz {
            ">".to_owned()
        } else {
            " ".to_owned()
        };
    }

    let zwinger_slice = netz
        .letzter_zustand
        .as_ref()
        .map(|z| z.zwinger.as_slice())
        .unwrap_or(&[]);

    for (feld, mut bg) in &mut farbe_q {
        let tier = zwinger_slice
            .iter()
            .find(|z| z.platz == feld.0)
            .and_then(|z| z.tier.as_ref());
        bg.0 = match tier {
            Some(t) => tier_farbe(&t.name),
            None => Color::srgba_u8(126, 98, 72, 110),
        };
    }

    for (zeile, mut text, mut color) in &mut zeile_q {
        let platz = zeile.0;
        let tier = zwinger_slice
            .iter()
            .find(|z| z.platz == platz)
            .and_then(|z| z.tier.as_ref());
        let markiert = platz == ausgewaehlt.platz;
        match tier {
            Some(t) => {
                let impf = if t.geimpft { "Geimpft" } else { "Ungeimpft" };
                text.0 = format!(
                    "[{}] {} ({}) · {}M · {} · G:{}",
                    platz + 1,
                    t.name,
                    t.id,
                    t.alter,
                    impf,
                    t.gesundheit
                );
                color.0 = if markiert {
                    Color::srgb_u8(245, 148, 56)
                } else {
                    Color::srgb_u8(248, 232, 208)
                };
            }
            None => {
                text.0 = format!("[{}] - leer -", platz + 1);
                color.0 = if markiert {
                    Color::srgb_u8(245, 148, 56)
                } else {
                    Color::srgb_u8(198, 174, 146)
                };
            }
        }
    }

    if let Some(zustand) = &netz.letzter_zustand {
        let warte = if zustand.warteschlange.is_empty() {
            "-".to_owned()
        } else {
            zustand
                .warteschlange
                .iter()
                .map(|t| format!("{} ({})", t.name, t.id))
                .collect::<Vec<_>>()
                .join(", ")
        };
        for mut text in &mut warte_q {
            text.0 = format!("Tierarzt-Warteschlange: {warte}");
        }
    }
}

fn hud_status_aktualisieren(
    zeit: Res<Time>,
    netz: Res<NetzClient>,
    fotomodus: Res<FotomodusStatus>,
    rt_status: Res<RtStatus>,
    settings: Res<GrafikEinstellungen>,
    audio_status: Res<AudioStatus>,
    interaktion: Res<InteraktionsStatus>,
    az5: Res<Az5Zustand>,
    spieler: Res<SpielerZustand>,
    mut status_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<HudStatusText>,
            Without<HudVerlaufText>,
            Without<HudGrafikText>,
            Without<HudInteraktionText>,
            Without<HudSpielerText>,
        ),
    >,
    mut verlauf_q: Query<
        &mut Text,
        (
            With<HudVerlaufText>,
            Without<HudStatusText>,
            Without<HudGrafikText>,
            Without<HudInteraktionText>,
            Without<HudSpielerText>,
        ),
    >,
    mut grafik_q: Query<
        &mut Text,
        (
            With<HudGrafikText>,
            Without<HudStatusText>,
            Without<HudVerlaufText>,
            Without<HudInteraktionText>,
            Without<HudSpielerText>,
        ),
    >,
    mut hinweis_vis_q: Query<
        &mut Visibility,
        (
            With<HudInteraktionHinweis>,
            Without<HudWurzel>,
            Without<Fadenkreuz>,
            Without<HudBonkBanner>,
        ),
    >,
    mut hinweis_txt_q: Query<
        &mut Text,
        (
            With<HudInteraktionText>,
            Without<HudStatusText>,
            Without<HudVerlaufText>,
            Without<HudGrafikText>,
            Without<HudSpielerText>,
        ),
    >,
    mut spieler_txt_q: Query<
        &mut Text,
        (
            With<HudSpielerText>,
            Without<HudStatusText>,
            Without<HudVerlaufText>,
            Without<HudGrafikText>,
            Without<HudInteraktionText>,
        ),
    >,
    mut ausdauer_fill_q: Query<
        (&mut Node, &mut BackgroundColor),
        (With<HudAusdauerFill>, Without<Fadenkreuz>, Without<HudZwingerFarbe>),
    >,
) {
    if fotomodus.aktiv {
        return;
    }

    for mut vis in &mut hinweis_vis_q {
        *vis = if interaktion.hinweis.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Some(ref text) = interaktion.hinweis {
        for mut t in &mut hinweis_txt_q {
            t.0 = text.clone();
        }
    }

    let modus_str = if spieler.flug_modus {
        "Freiflug [V]"
    } else if spieler.duckt {
        "Geduckt [V]"
    } else {
        "Laufen [V]"
    };
    let ort_str = if spieler.drinnen { "Klinik/Schlachthaus" } else { "Hof" };
    let lampe_str = if spieler.taschenlampe_an { "An" } else { "Aus" };
    for mut t in &mut spieler_txt_q {
        t.0 = format!(
            "{modus_str} | {ort_str} | Lampe [Tab]: {lampe_str} | Tore: {} | Gold-Kohl: {}/{} | [F5] AZ-5",
            az5.tore, az5.gold_kohl_gesammelt, az5.gold_kohl_gesamt
        );
    }
    for (mut node, mut bg) in &mut ausdauer_fill_q {
        node.width = percent(spieler.ausdauer.clamp(0.0, 100.0));
        bg.0 = if spieler.ausdauer > 45.0 {
            Color::srgb_u8(118, 214, 114)
        } else if spieler.ausdauer > 20.0 {
            Color::srgb_u8(242, 168, 62)
        } else {
            Color::srgb_u8(224, 78, 56)
        };
    }

    if let Some(zustand) = &netz.letzter_zustand {
        let verlauf = if zustand.verlauf.is_empty() {
            "-".to_owned()
        } else {
            zustand
                .verlauf
                .iter()
                .map(|t| t.name.as_str())
                .collect::<Vec<_>>()
                .join("  ")
        };
        for mut text in &mut verlauf_q {
            text.0 = format!("Behandlungsverlauf: {verlauf}");
        }
    }

    for (mut text, mut color) in &mut status_q {
        let meldung = if netz.letzte_meldung.is_empty() {
            match netz.status {
                VerbindungsStatus::Lokal => "Lokaler Modus (List / Queue / Stack aktiv).",
                VerbindungsStatus::Verbunden => "Mit Java-Server verbunden.",
            }
        } else {
            &netz.letzte_meldung
        };
        text.0 = format!("Status: {meldung}");
        color.0 = if netz.letzte_ok {
            Color::srgb_u8(248, 232, 208)
        } else {
            Color::srgb_u8(255, 130, 100)
        };
    }

    let dt = zeit.delta_secs().max(0.0001);
    let fps = 1.0 / dt;
    let ms = dt * 1000.0;
    let dn_label = if rt_status.denoiser_aktiv {
        "Neural+RC (F3)"
    } else {
        "Aus (F3)"
    };
    let ton_label = if audio_status.stumm {
        "Aus (M)"
    } else if audio_status.custom_wav {
        "Custom WAV (M)"
    } else {
        "An (M)"
    };
    let grafik_text = if rt_status.modus == RenderModus::Raster {
        format!(
            "Render: Raster ({}) | {fps:.0} FPS ({ms:.1} ms)\n[F1] Grafik-Menue | [F2] Preset | Sound: {ton_label}\n[R] RT/PT | [G] {} ({})",
            settings.preset.name(),
            rt_status.upscaler.name(),
            rt_status.qualitaet.name()
        )
    } else {
        let up_name = if rt_status.upscaler == UpscalerModus::Native {
            "Nativ".to_owned()
        } else {
            format!(
                "{} ({})",
                rt_status.upscaler.name(),
                rt_status.qualitaet.name()
            )
        };
        format!(
            "Render: {} ({}) | {fps:.0} FPS ({ms:.1} ms)\nUpscaler: {up_name} | Denoiser: {dn_label}\nBackend: {} | Sound: {ton_label}\nAufloesung: {}x{} -> {}x{} | [F1] Menue",
            rt_status.modus.name(),
            settings.preset.name(),
            rt_status.backend_text(),
            rt_status.render_w,
            rt_status.render_h,
            DISPLAY_W,
            DISPLAY_H
        )
    };
    for mut text in &mut grafik_q {
        text.0 = grafik_text.clone();
    }
}
