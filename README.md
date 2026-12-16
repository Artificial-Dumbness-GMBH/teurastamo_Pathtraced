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

## Aktueller Umfang: Meilensteine M1 und M2

- **M1:** Java-TCP-Server auf `127.0.0.1:4711`, JSON Lines (eine JSON-Nachricht pro Zeile),
  vollstaendiger Stationszustand nach jedem Befehl und Startskripte fuer Windows/Linux.
- **M2:** Bevy-0.20.1-Client mit automatischer Verbindung und Wiederverbindung, 16×16-Boden-Grid,
  acht Zwingerhaeusern, Baeumen, Zaun sowie WASD-/Maus-Kamera.
- Tierdarstellung, Klick-Auswahl und das vollstaendige HUD gehoeren zu M3/M4 und sind noch nicht
  Bestandteil dieses Stands.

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
    ├── Cargo.toml                              bevy 0.20.1, serde, serde_json
    └── src/
        ├── main.rs                             Bevy-App, Plugins, Kamera-Setup
        ├── protokoll.rs                        serde-Structs fuer Befehle und Antworten
        ├── net.rs                              TcpStream, JSON-Zeilen, Reconnect alle 2 s
        ├── szene.rs                            Boden-Grid, Zwingerhaeuser, Baeume, Zaun
        └── steuerung.rs                        WASD + Maus-Look (Pointer-Lock)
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
Fenstertitel. Falls der Server fehlt oder die Verbindung abbricht, versucht der Client alle zwei
Sekunden erneut zu verbinden.

### Kamera

| Eingabe | Funktion |
|---|---|
| Linksklick | Mauszeiger fuer Maus-Look sperren |
| Maus | Umsehen |
| `W` `A` `S` `D` | Ueber den Hof bewegen |
| `Shift` | Schneller bewegen |
| `Esc` | Mauszeiger wieder freigeben |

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

Server und Client getrennt kompilieren:

```sh
javac -encoding UTF-8 -d server/classes List.java Queue.java Stack.java Tier.java Pflegestation.java server/EinfachesJson.java server/PflegestationServer.java
cd client-bevy
cargo check
```

Manueller Durchlauf: Befehle per `nc 127.0.0.1 4711` oder Telnet senden und die Antworten auf
`ok`/`zustand` pruefen. `git diff Pflegestation.java Tier.java List.java Queue.java Stack.java
Testlauf.java` muss immer leer sein.

## Ausblick: M3 bis M5

Naechste Schritte – weiterhin ohne Aenderungen an den geschuetzten Dateien, nur neue Module im
Bevy-Client:

- **M3 – Sync und Auswahl:** neues `sync.rs` gleicht nach jeder Server-Antwort den `zustand` mit
  den Entities ab (Tier-Entities spawnen/despawnen, Position/Farbe). Tierfarbe wie im Swing-Frontend
  aus `name.hashCode() % 360` als HSB. Klick-Auswahl per Raycast gegen die Zwingerhaeuser liefert
  den Platz-Index fuer die Befehle. Protokoll bleibt unveraendert.
- **M4 – Praxisgebaeude, HUD und Optik:** Die Klinik wird als eigenes Gebaeude in `szene.rs`
  ergaenzt (Entwurf siehe unten). Danach `hud.rs` als Gegenstueck zu `hudZeichnen()`: Zwingerliste,
  Statuszeile, Meldungen. Spaeter Shader-Arbeit in `assets/shader/` (WGSL): Himmel-Gradient,
  volumetrischer Nebel per Raymarching.
- **M5 – Bonus:** Pathtracing-Fotomodus als Compute-Shader (Taste `F`: Szene einfrieren,
  z. B. 256 Samples/Pixel, Ergebnis als Textur), glTF-Tiermodelle, Tag/Nacht. Bevy nutzt `wgpu`
  und waehlt unter Windows automatisch DX12; echtes Echtzeit-Pathtracing ist nicht das Ziel.

### Entwurf: Praxisgebaeude

Die Praxis steht zwischen Zwingerreihe (z = 0) und Zaun (z = -11), etwa bei z = -7.5, Front nach
+z zur Kamerastartposition. Alles Prozedural aus `Cuboid`-Teilen, konsistent zum bisherigen
Szenenstil. **Alle Raeume sind begehbar**: Waende haben echte Tuer- und Durchgangsoeffnungen, die
Kamera kann durch den Eingang, den Flur und die Tueren in jeden Raum laufen. Jeder Raum bekommt
ein eigenes Licht (PointLight), damit Innenraeume nicht grau werden.

**Grundriss (Vorschlag):**

```
        +z (vorne, zur Kamera)
┌───────────────────────────────┐
│  Rezeption   │   Wartebank    │   Vorderbereich (hell, Fassade mit Glas-Doppeltuer)
├──────────────┴────────────────┤
│            Flur               │   Verbindung nach hinten
├───────────────┬───────────────┤
│ Behandlungs-  │ Schlacht-     │   Rueckraum, zwei Raeume mit Tueren vom Flur
│ zimmer (hell) │ hausraum      │
└───────────────┴───────────────┘
        -z (hinten)
```

- **Vorne normal:** Hell verputzte Fassade (L 238/238/234), Flachdach, Glas-Doppeltuer mittig,
  beidseitig grosse Fenster, Schild mit rotem Kreuz ueber dem Eingang. Durch den Eingang und die
  Fenster sieht man Rezeption und Wartebereich.
- **Rezeption (links vorn):** weisse Theke mit Holzplatte, Monitor darauf.
- **Wartebereich (rechts):** zwei blaue Sitzbaenke mit Lehne und Seitenteilen, zum Eingang
  ausgerichtet.
- **Behandlungszimmer (links hinten, normal):** Eine weisse Tuer vom Flur, sonst ganz normale
  Klinik-Einrichtung: Untersuchungstisch (ca. 0.8 m hoch, Edelstahl-Grau), Rollhocker, weisser
  Schrank, kleiner Waschtisch, Deckenlampe. Hier soll spaeter die normale Behandlung
  (Tierarzt-Warteschlange, `aufrufen`, `rueckgaengig`) spielen.
- **Schlachthausraum (rechts hinten):** Zugang durch die schwere Stahltuer im
  Schlachthaus-Look (Stahlrahmen, rote Warnstreifen, Laufschiene, rote Signallampe). Im Raum:
  - **Lagerboxen unter den Haeken:** An der Decke eine Schiene mit Haken; direkt unter jedem
    Haken eine kleine Box (ca. 0.6 × 0.4 × 0.6), in der Tiere gelagert werden koennen.
    **Anzahl = Groesse der Zwinger-Liste** (aktuell 8, `ANZAHL_ZWINGER`) – so kann jede Box
    spaeter 1:1 einem Platz aus `Pflegestation` zugeordnet und synchronisiert werden.
  - **Regale:** an der Wand zwei Regale mit je 3 Boeden, darauf kleine Boxen als Impfspritzen
    und Inventar (Verbandszeug, Instrumente) – rein dekorativ fuer M4, spaeter optional an
    Inventar-Daten koppelbar.
  - Raum wirkt bewusst kaelter: gekachelte, blasse Wandfarbe, dunkler Boden, weniger Licht als
    im Vorderbereich.
- **Massangaben (Startpunkt):** Gebaeude 12 × 3 × 5 (B × H × T) auf Bodenplatte 12.4 × 5.4,
  Wandstaerke 0.2, Eingangsoeffnung 2.0 breit / 2.4 hoch, Innenwaende mit Tueroeffnungen
  1.0 breit / 2.1 hoch, Flur ca. 2.0 breit, Schlachttuer 2.1 × 2.2, Lagerbox ca. 0.6 × 0.4 × 0.6,
  Regal ca. 1.8 hoch mit 3 Boeden.

## Bewusste Grenzen

- Zwei Prozesse (Java + Rust) muessen beide laufen; ohne Server zeigt der Client einen
  Verbindungs-Hinweis und reconnectet alle 2 s.
- `aufnehmeTierInZwinger` haengt ans Ende der Liste, es gibt kein „erster freier Platz“: Leere
  Zwinger in der Mitte bleiben leer, neue Tiere landen hinten. Der Client zeigt den echten Zustand.
- Kein echtes Echtzeit-Pathtracing – nur der Fotomodus (M5).
- Die Belegung ausgewaehlter Plaetze ueber `tauscheTierImZwinger` waere eine spaete, optionale
  Erweiterung eines neuen Befehls `ersetzen`.

 !!!!!!!!! M1 und m2 sind bereits umgestetzt!!!!!!!!\
 !!!!!!geschuetzte datein nicht anfassen oder der qwuellcoed veraendern oder nur bedigt  !!!!!!!!!!
