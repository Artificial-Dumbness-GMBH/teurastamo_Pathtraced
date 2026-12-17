# teurastamo_Pathtraced – TierheimPlus

Schulprojekt zur Tierheim-Verwaltung mit den Abitur-Datenstrukturen `List`, `Queue` und `Stack`.
Die Java-Logik und das Swing-Frontend `Spiel3D.java` bleiben erhalten. Der neue Bevy-Client ist ein
zusaetzlicher 3D-Client und kommuniziert ueber TCP mit der unveraenderten Java-Logik.

```
Schicht 3 (Darstellung):   Bevy-Client (Rust)        Spiel3D (Java, parallel weiter nutzbar)
Schicht 2 (Schnittstelle): PflegestationServer.java  (TCP, JSON-Zeilen)
Schicht 1 (Logik):         Pflegestation, Tier, List, Queue, Stack   ← UNVERÄNDERT
```

**Regel für alle Weiterentwicklungen:** Die geschützten Dateien `Pflegestation.java`,
`Tier.java`, `List.java`, `Queue.java`, `Stack.java` und `Testlauf.java` werden nicht veraendert.
Es kommen nur neue Dateien dazu.

## Aktueller Umfang: Meilensteine M1 bis M5

- **M1:** Java-TCP-Server auf `127.0.0.1:4711`, JSON Lines (eine JSON-Nachricht pro Zeile),
  vollstaendiger Stationszustand nach jedem Befehl und Startskripte fuer Windows/Linux.
- **M2:** Bevy-0.20.1-Client mit automatischer Verbindung und Wiederverbindung, 16×16-Boden-Grid,
  acht Zwingerhaeusern, Baeumen, Zaun sowie WASD-/Maus-Kamera.
- **M3:** Live-Synchronisation (`sync.rs`) aller belegten Zwinger inkl. anatomischer prozeduraler
  3D-Tiere (5 Arten: Hund, Katze, Schwein, Schaf, Kaninchen) mit `name.hashCode() % 360` HSB-Farbgebung,
  Ray-AABB-Klickauswahl auf Zwingerhaeuser, Auswahlrahmen und Tastatur-Befehle (`N`, `X`, `T`, `Space`, `U`, `1-8`).
- **M4:** Riesiges, begehbares **Tierheim- & Klinikgebaeude mit integriertem hinterem Schlachthaus**
  (`32 × 5,2 × 20 m` auf `34 × 21,6 m`-Fundament: weites Foyer mit Rezeption & Wartebereich, breiter
  Flur, grosses **Behandlungszimmer** mit 2 hydraulischen OP-Tischen, Mayo-Tablett, OP-Leuchten,
  Infusionsstaender, EKG-Monitor samt Puls-LED, Roentgen-Leuchtkasten, Medikamentenwagen, langer
  Laborzeile & Tierwaage sowie grossem hinteren **Schlachthausraum** mit Stahlschiebetuer, Warnleuchte,
  drehendem Abluftventilator, 8 schwingenden Haken + 1:1 synchronisierten Lagerboxen, 2 Zerlegetischen,
  Messerblock, Kuehlhaustuer, Schlauchrolle und 4 Industrieregalen), weitlaeufige Aussenanlage
  (8 groessere Zwinger mit Auslaeufen, Tierheim-Transporter, Futterlagerschuppen, grosser Hofbrunnen,
  Picknickbaenke, Pausenpavillon, Agility-Parcours, 18 Wind-animierte Baeume) plus vierspuriger
  **Highway mit animierten Fahrzeugen** und **Bergkette** im Hintergrund, menschliche **NPCs,
  Patrick Kapustochka** (tanzender Meme-Hase samt Kohlkopf) & schlagbare Tiere (`figuren.rs`,
  `animationen.rs`), GPU-Instancing, prozedurale **256×256-PBR-Texturen** (`texturen.rs`),
  `ACES`/`Bloom::NATURAL`/`4x MSAA`/`DistanceFog` sowie **Grafik-Menue (`F1`)** und **HUD**.
- **M5:** Echtzeit-**Raytracing** und **Pathtracing** (`rt_renderer.rs` + `assets/shader/rt_realtime.wgsl`,
  Taste `R`) mit vollstaendigem **Cook-Torrance-GGX-PBR** (Schlick-Fresnel, GGX-Importance-Sampling,
  prozedurale Mikro-Normalen), dynamischen RT-Proxies (`RtFigurProxy`) fuer Menschen, Tiere &
  Autobahn-Fahrzeuge, mehrstufigem **GPU-Denoiser** (`assets/shader/denoiser.wgsl`, Temporal
  Reprojection + 2-Pass Edge-Aware À-Trous, Taste `F3`), analytischer Bodenebene auf nativem DX12 mit
  **AMD FSR 3.1.6**, **AMD FSR 4.1.1** und **Intel XeSS 2.0** (`native_upscaler.rs`, Taste `G`/`H`),
  GPU-Compute-**Pathtracing-Fotomodus** bis 256 Samples/Pixel (Taste `F`/`P`) & **Tag-/Nacht-Zyklus** (`L`).

## Projektstruktur

```
teurastamo_Pathtraced/
├── Spiel3D.java / Koerper.java / Kamera.java   (Swing-Frontend, unveraendert)
├── Pflegestation.java / Tier.java              (Logik, UNVERÄNDERT)
├── List.java / Queue.java / Stack.java         (Logik, UNVERÄNDERT)
├── Testlauf.java                               (Logik-Tests, UNVERÄNDERT)
│
├── server/                                     Java-Adapter (Schicht 2)
│   ├── PflegestationServer.java                TCP-Server, Befehle → Pflegestation-Aufrufe
│   ├── EinfachesJson.java                      minimaler JSON-Parser/Writer (ohne externe Libs)
│   ├── start-server.sh / start-server.bat      Startskripte
│   └── classes/                                Kompilat (nicht im Repo)
│
└── client-bevy/                                Bevy-Client (Schicht 3, Rust)
    ├── Cargo.toml                              bevy 0.20.1 (3d + ui), serde, serde_json
    ├── assets/
    │   ├── shader/
    │   │   ├── denoiser.wgsl                   Temporal Reprojection + 2-Pass Edge-Aware A-Trous
    │   │   ├── himmel.wgsl                     Himmel-Gradient, Wolken & volumetrischer Nebel
    │   │   ├── pathtracer.wgsl                 Fotomodus-Pathtracer (256 spp, Cook-Torrance GGX)
    │   │   ├── rt_realtime.wgsl                Echtzeit-RT/PT (GGX-PBR + Motion Vectors)
    │   │   └── upscaler.wgsl                   WGSL-TSR & HDR->ACES-Tonemapping
    │   └── sounds/
    │       └── patrick_kapustochka.wav         3D-Meme-Sound ("Petryk! Kapustochka!")
    └── src/
        ├── main.rs                             Bevy-App (DX12) & Plugin-Registrierung
        ├── protokoll.rs                        serde-Structs fuer Befehle und Antworten
        ├── lokale_station.rs                   Eingebaute Abitur-List/Queue/Stack-Logik
        ├── net.rs                              TcpStream + automatischer lokaler Station-Fallback
        ├── audio.rs                            3D-Audio fuer Patrick Kapustochka & *BONK*-SFX
        ├── szene.rs                            Hofanlage, Zwinger, Klinik + Schlachthaus, Kollision
        ├── figuren.rs                          5 Tierarten (PBR-Anatomie), NPCs & Hof-Tiere
        ├── animationen.rs                      Patrouille, Atmen, Warnleuchte, Haken, Wind, EKG
        ├── interaktion.rs                      [I] Streicheln, Schlachthaustuer, Rezeption, OP-Tisch
        ├── steuerung.rs                        WASD, Sprint/Ausdauer, Ducken, Springen, Taschenlampe
        ├── texturen.rs                         256x256 PBR-Texturen (Albedo, Normal, Roughness)
        ├── grafik_settings.rs                  F1 Grafik-Menue, F2 Presets, Bloom & Nebel
        ├── sync.rs                             Tier-Synchronisation (5 Arten), Raycast, Befehle
        ├── native_upscaler.rs                  DX12-FFI fuer FSR 3.1.6, FSR 4.1.1 & XeSS 2.0
        ├── rt_renderer.rs                      Echtzeit-RT/PT-Pipeline & Upscaler-Steuerung
        ├── hud.rs                              Zwingerliste, Grafik-Panel (FPS/Upscaler), Status
        ├── shader.rs                           HimmelMaterial & Tag-/Nacht-Zyklus
        └── fotomodus.rs                        Compute-Pathtracer (256 spp) & Foto-Export
```

## Starten

Zuerst den Java-Server im Projektverzeichnis starten:

```bat
server\start-server.bat
```

Alternativ unter Linux/macOS:

```sh
sh server/start-server.sh
```

Danach in einem zweiten Terminal den Bevy-Client starten:

```sh
cd client-bevy
cargo run
```

Der Client verbindet sich automatisch und sendet `zustand`. Der Verbindungsstatus steht im
Fenstertitel sowie im HUD. Falls der Server fehlt oder die Verbindung abbricht, versucht der
Client alle zwei Sekunden erneut zu verbinden.

### Steuerung & Befehle

| Eingabe | Funktion |
|---|---|
| Linksklick (auf Zwinger) | Zwinger-Platz auswaehlen (per Raycast) |
| Linksklick (frei) / Rechtsklick | Mauszeiger fuer Maus-Look sperren / freigeben |
| Maus / `Q` `E` | Umsehen / Kamera drehen |
| `W` `A` `S` `D` | Ueber den Hof und durch das Praxisgebaeude laufen |
| `Shift` | Sprinten (verbraucht Ausdauer, erhoeht FOV) |
| `C` / `Strg` | Ducken (1,02 m Augenhoehe) |
| `J` | Springen (mit Schwerkraft im Laufmodus) |
| `Tab` | Taschenlampe an der Kamera ein-/ausschalten |
| `I` | Kontext-Interaktion (Tiere streicheln, Patrick Kohl geben, Schlachthaustuer, Rezeption, OP-Tisch, Brunnen) |
| `PageUp` / `PageDown` / Mausrad | Kamerahoehe im Freiflug (`V`) anpassen |
| `K` / Linksklick (gesperrt) | Naechstes Tier / Patrick Kapustochka im Blickfeld schlagen (*BONK!*) |
| `M` | 3D-Audio (Patrick-Kapustochka-Sound, Schritte & SFX) stummschalten |
| `V` | Zwischen realistischem Laufmodus (mit Kollision) und Freiflug-Uebersicht (`7,5 m`) wechseln |
| `Esc` | Mauszeiger wieder freigeben |
| `1`–`8` | Zwingerplatz 1–8 direkt auswaehlen |
| `N` | Neues Tier aufnehmen |
| `X` | Tier aus ausgewaehltem Zwinger entlassen |
| `T` | Tier aus ausgewaehltem Zwinger beim Tierarzt anmelden |
| `Leertaste` | Naechstes Tier aus der Warteschlange aufrufen |
| `U` | Letzte Behandlung rueckgaengig machen |
| `L` | Tag / Nacht / automatischen Tageszyklus umschalten |
| `R` | Rendermodus wechseln: `Raster` → `Echtzeit-RT` → `Echtzeit-PT` |
| `F3` | Echtzeit-RT/PT GPU-Denoiser (`denoiser.wgsl`) ein-/ausschalten |
| `G` | Upscaler wechseln: `Aus (Nativ)` → `FSR 3.1.6` → `FSR 4.1.1` → `XeSS 2.0` |
| `H` | Upscaling-Qualitaet wechseln: `Quality` → `Balanced` → `Performance` → `NativeAA` |
| `F1` | Grafik- & PBR-Einstellungsmenue oeffnen / schliessen |
| `F2` | Grafik-Preset wechseln: `Ultra` → `Hoch` → `Mittel` → `Performance` |
| `B` / `O` | HDR-Bloom (`B`) bzw. Atmosphaerischen Nebel (`O`) ein-/ausschalten |
| `F` | Pathtracing-Fotomodus (256 Samples/Pixel) starten / beenden |
| `P` | Im Fotomodus gerendertes Bild als `.ppm` in `client-bevy/fotos/` speichern |

## Protokoll

Befehle werden als UTF-8-kodierte JSON-Zeilen an Port `4711` gesendet:

```json
{"cmd":"zustand"}
{"cmd":"aufnehmen","name":"Bello","alter":12,"geimpft":true,"gesundheit":7}
{"cmd":"entlassen","platz":3}
{"cmd":"tierarzt","platz":2}
{"cmd":"aufrufen"}
{"cmd":"rueckgaengig"}
```

Zuordnung zu den bestehenden Methoden (keine davon wird geaendert):

| Befehl | Aufruf in `Pflegestation` |
|---|---|
| `aufnehmen` | `new Tier(...)` + `aufnehmeTierInZwinger(tier)` |
| `entlassen` | `getTierAusZwinger(platz)` + `entlasseTierAusZwinger(platz)` |
| `tierarzt` | `getTierAusZwinger(platz)` + `meldeZuTierarztAn(tier)` |
| `aufrufen` | `rufeNaechstesTierAuf()` |
| `rueckgaengig` | `letzteBehandlungRueckgaengig()` |
| `zustand` | nur lesende Aufrufe (siehe unten) |

Jede Antwort enthaelt `ok`, `meldung` und den vollstaendigen `zustand` mit `zwinger`,
`warteschlange` und `verlauf`:

```json
{
  "ok": true,
  "meldung": "Neues Tier aufgenommen: Bello",
  "zustand": {
    "zwinger": [
      {"platz": 0, "tier": {"id": "T-01", "name": "Bello", "alter": 36, "geimpft": true, "gesundheit": 8}},
      {"platz": 1, "tier": null}
    ],
    "warteschlange": [{"id": "T-02", "name": "Minki"}],
    "verlauf": [{"id": "T-03", "name": "Felix"}]
  }
}
```

Bei Fehlern: `{"ok": false, "meldung": "Platz 3 ist leer.", "zustand": {...}}`.

Der Server vergibt die IDs `T-01`, `T-02`, … selbst. Es gibt acht Plaetze mit den Indizes 0 bis 7;
die Aufnahme eines neunten Tiers wird mit einer Fehlermeldung abgelehnt. Wie in der bisherigen
Logik werden Tiere beim Entlassen aus der Liste entfernt, wodurch nachfolgende Tiere aufruecken.

Da die Queue in `Pflegestation` privat ist und die Logik nicht veraendert werden darf, liest der
Server sie ausschliesslich ueber die vorhandenen oeffentlichen Methoden. Dabei wird die Reihenfolge
zweimal umgedreht und anschliessend wiederhergestellt. Queue und Behandlungsverlauf sind nach jeder
Zustandsabfrage daher unveraendert; es wird weder Reflexion noch eine gespiegelte Zweitdatenbank
verwendet. Der Behandlungsverlauf wird ueber `durchsucheVerlaufNachArt(Tier.class)` gelesen, ohne
den Stack zu veraendern.

## Pruefen

Die Logik-Tests laufen unveraendert:

```sh
javac *.java
java Testlauf
```

Server und Client getrennt kompilieren und testen:

```sh
javac -encoding UTF-8 -d server/classes List.java Queue.java Stack.java Tier.java Pflegestation.java server/EinfachesJson.java server/PflegestationServer.java
cd client-bevy
cargo check
cargo test
```

Manueller Durchlauf: Befehle per `nc 127.0.0.1 4711` oder Telnet senden und die Antworten auf
`ok`/`zustand` pruefen. `git diff Pflegestation.java Tier.java List.java Queue.java Stack.java
Testlauf.java` muss immer leer sein.

## Bewusste Grenzen

- Zwei Prozesse (Java + Rust) muessen beide laufen; ohne Server zeigt der Client einen
  Verbindungs-Hinweis und reconnectet alle 2 s.
- `aufnehmeTierInZwinger` haengt ans Ende der Liste, es gibt kein „erster freier Platz“: Leere
  Zwinger in der Mitte bleiben leer, neue Tiere landen hinten. Der Client zeigt den echten Zustand.
- Im Echtzeit-RT/PT-Modus werden die vereinfachten Szene-AABBs (inkl. analytischer Bodenebene)
  geraytraced; sehr feine Sub-Detail-Meshes werden dort ueber die umgebenden Raum-/Inventar-Boxen
  abgebildet.
- Die Belegung ausgewaehlter Plaetze ueber `tauscheTierImZwinger` waere eine spaete, optionale
  Erweiterung eines neuen Befehls `ersetzen`.
