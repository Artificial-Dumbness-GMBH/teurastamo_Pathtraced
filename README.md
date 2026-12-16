# teurastamo_Pathtraced – TierheimPlus

Schulprojekt zur Tierheim-Verwaltung mit den Abitur-Datenstrukturen `List`, `Queue` und `Stack`.
Die Java-Logik und das Swing-Frontend `Spiel3D.java` bleiben erhalten. Der neue Bevy-Client ist ein
zusaetzlicher 3D-Client und kommuniziert ueber TCP mit der unveraenderten Java-Logik.

## Aktueller Umfang: Meilensteine M1 und M2

- **M1:** Java-TCP-Server auf `127.0.0.1:4711`, JSON Lines (eine JSON-Nachricht pro Zeile),
  vollstaendiger Stationszustand nach jedem Befehl und Startskripte fuer Windows/Linux.
- **M2:** Bevy-0.20.1-Client mit automatischer Verbindung und Wiederverbindung, 16×16-Boden-Grid,
  acht Zwingerhaeusern, Baeumen, Zaun sowie WASD-/Maus-Kamera.
- Tierdarstellung, Klick-Auswahl und das vollstaendige HUD gehoeren zu M3/M4 und sind noch nicht
  Bestandteil dieses Stands.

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

Jede Antwort enthaelt `ok`, `meldung` und den vollstaendigen `zustand` mit `zwinger`,
`warteschlange` und `verlauf`. Der Server vergibt die IDs `T-01`, `T-02`, … selbst. Es gibt acht
Plaetze mit den Indizes 0 bis 7; die Aufnahme eines neunten Tiers wird mit einer Fehlermeldung
abgelehnt. Wie in der bisherigen Logik werden Tiere beim Entlassen aus der Liste entfernt, wodurch
nachfolgende Tiere aufruecken.

Da die Queue in `Pflegestation` privat ist und die Logik nicht veraendert werden darf, liest der
Server sie ausschliesslich ueber die vorhandenen oeffentlichen Methoden. Dabei wird die Reihenfolge
zweimal umgedreht und anschliessend wiederhergestellt. Queue und Behandlungsverlauf sind nach jeder
Zustandsabfrage daher unveraendert; es wird weder Reflexion noch eine gespiegelte Zweitdatenbank
verwendet.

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

Die geschuetzten Dateien `Pflegestation.java`, `Tier.java`, `List.java`, `Queue.java`, `Stack.java`
und `Testlauf.java` wurden fuer M1/M2 nicht veraendert.

# teurastamo_Pathtraced – TierheimPlus

Schulprojekt: Tierheim-Verwaltung mit den Abitur-Datenstrukturen (`List`, `Queue`, `Stack`) und
3D-Darstellung. Der aktuelle Stand ist `Spiel3D.java` (Swing-Software-Renderer).

## Wichtigste Regel für alle Weiterentwicklungen

Die Logik-Klassen bleiben **unangetastet**:

- `Pflegestation.java`
- `Tier.java`
- `List.java`, `Queue.java`, `Stack.java`
- `Testlauf.java` (Konsole-Tests der Logik)

Es kommen nur **neue** Dateien dazu. Die Darstellung (`Spiel3D.java`) bleibt als einfaches
Frontend erhalten und wird nicht gelöscht.

---

# Plan: 3D-Client mit Bevy (Rust) über TCP-Brücke

Bevy läuft nicht mit Java. Deshalb: Die Java-Logik läuft als eigener Prozess (Server), der
Bevy-Client (Rust) ist reine 3D-Darstellung und steuert die Logik über ein Textprotokoll.

```
Schicht 3 (Darstellung):   Bevy-Client (Rust)        Spiel3D (Java, parallel weiter nutzbar)
Schicht 2 (Schnittstelle): PflegestationServer.java  (TCP, JSON-Zeilen)
Schicht 1 (Logik):         Pflegestation, Tier, List, Queue, Stack   ← UNVERÄNDERT
```

## 1. Ziel-Dateistruktur

Neu entstehen nur die Ordner `server/` und `client-bevy/`. Bestehende Dateien bleiben
an ihrem Platz im Root.

```
teurastamo_Pathtraced/
├── README.md                       ← dieser Plan
├── Spiel3D.java                    (bestehend, unverändert)
├── Koerper.java / Kamera.java      (bestehend, unverändert)
├── Pflegestation.java              (Logik, UNVERÄNDERT)
├── Tier.java                       (Logik, UNVERÄNDERT)
├── List.java / Queue.java / Stack.java  (Logik, UNVERÄNDERT)
├── Testlauf.java                   (Logik-Tests, UNVERÄNDERT)
│
├── server/                         ← NEU: Java-Adapter (Schicht 2)
│   ├── PflegestationServer.java    TCP-Server, nimmt Befehle an, ruft Pflegestation auf
│   ├── EinfachesJson.java          minimaler JSON-Parser/Writer (ohne externe Libs)
│   ├── start-server.sh             Startskript (javac + java)
│   └── start-server.bat            Startskript für Windows
│
└── client-bevy/                    ← NEU: Bevy-Client (Schicht 3, Rust)
    ├── Cargo.toml                  bevy, serde, serde_json
    ├── assets/
    │   ├── shader/
    │   │   ├── himmel.wgsl         Sky-Gradient
    │   │   ├── raymarch.wgsl       volumetrischer Nebel über dem Zwingerhof
    │   │   └── pathtrace.wgsl      Compute-Pfadtracer für „Fotomodus“
    │   └── modelle/                (optional: glTF-Tiermodelle, sonst Prozedural aus Boxen)
    └── src/
        ├── main.rs                 Bevy-App, Plugin-Registrierung, Kamera-Setup
        ├── protokoll.rs            serde-Structs für Befehle und Antworten
        ├── net.rs                  TcpStream, Senden/Empfangen (JSON-Zeilen), Reconnect
        ├── szene.rs                Boden-Grid, 8 Zwinger, Bäume, Zaun, Tier-Figuren
        ├── sync.rs                 System: Java-Zustand ↔ Entities abgleichen
        ├── steuerung.rs            WASD + Maus-Look, Klick-Auswahl per Raycast
        ├── hud.rs                  Zwingerliste, Statuszeile, Bedienungshinweise
        └── pathtrace.rs            Compute-Pass für den Fotomodus (später)
```

## 2. Protokoll (Schicht 2 ↔ 3)

TCP auf Port `4711`, **JSON Lines**: jede Nachricht eine Zeile, beendet mit `\n`.
Nach jedem Befehl antwortet der Server mit dem vollständigen Zustand, damit der Client
niemals raten muss.

### Befehle (Client → Server)

```json
{"cmd":"zustand"}
{"cmd":"aufnehmen","name":"Bello","alter":12,"geimpft":true,"gesundheit":7}
{"cmd":"entlassen","platz":3}
{"cmd":"tierarzt","platz":2}
{"cmd":"aufrufen"}
{"cmd":"rueckgaengig"}
```

Zuordnung zu bestehenden Methoden (keine der Methoden wird geändert):

| Befehl | Aufruf in `Pflegestation` |
|---|---|
| `aufnehmen` | `new Tier(...)` + `aufnehmeTierInZwinger(tier)` |
| `entlassen` | `getTierAusZwinger(platz)` + `entlasseTierAusZwinger(platz)` |
| `tierarzt` | `getTierAusZwinger(platz)` + `meldeZuTierarztAn(tier)` |
| `aufrufen` | `rufeNaechstesTierAuf()` |
| `rueckgaengig` | `letzteBehandlungRueckgaengig()` |
| `zustand` | nur lesende Aufrufe (siehe unten) |

### Antwort (Server → Client)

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

### Technische Hinweise für den Server

- `getTierAusZwinger`, `sucheNachName` usw. liefern `List<Tier>`/`Tier` – mit
  `toFirst()/hasAccess()/next()/getContent()` auslesen.
- **Warteschlange lesen:** `Queue` hat nur `front()`/`dequeue()` (zerstörend). Der Server
  nimmt die Queue deshalb kurz auseinander (`dequeue` alles in eine Hilfsliste) und fügt sie
  in gleicher Reihenfolge wieder zusammen (`enqueue`). Zustand wird synchron wiederhergestellt,
  es geht nichts verloren.
- **Verlauf lesen:** `durchsucheVerlaufNachArt(Tier.class)` liefert den Stack-Inhalt ohne
  Änderung – genau dafür ist die Methode da.
- **Bekannte Grenze (dokumentieren, nicht beheben):** `aufnehmeTierInZwinger` hängt ans Ende
  der Liste, es gibt kein „erster freier Platz“. Ein leerer Zwinger in der Mitte bleibt optisch
  leer, neue Tiere landen immer hinten. Der Client zeigt einfach den echten Zustand.
- IDs: Der Server verwaltet den Zähler `T-01, T-02, ...` selbst (wie in `Spiel3D.neuesTier()`),
  damit `Tier`-Objekte eindeutig dem Client-Cache zugeordnet werden können.
- JSON ohne externe Bibliothek: `EinfachesJson.java` (Writer + minimaler Parser) reicht für
  flache Strukturen und hält das Projekt `javac`-kompatibel ohne Maven/Gradle.

## 3. Bevy-Client: Aufbau

- **Bevy-Version:** aktuelle stabile (Bevy 0.14+), Features: `bevy_wgpu`, `bevy_pbr`, UI über `bevy_ui`.
- **Szene (`szene.rs`):** Boden als 16×16-Grid aus Quadern (wie in `Spiel3D.baueKulisse()`),
  8 Zwinger in Reihe mit x-Abstand 3.4, Pyramidendächer als Cone-Mesh, Bäume, Zaun.
  Tiere zunächst prozedural aus Boxen (gleiche Proportionen wie `Spiel3D.baueTiere()`),
  Tierfarbe aus `name.hashCode() % 360` als HSB – 1:1 wie in `tierFarbe()`.
- **Steuerung (`steuerung.rs`):** WASD-Bewegung, Maus-Look (Pointer-Lock), Linksklick =
  Raycast (`bevy_picking` oder eigener Strahl gegen die Zwinger-Boxen) → liefert den Platz,
  der als `"platz"` im nächsten Befehl verwendet wird.
- **Sync (`sync.rs`):** Nach jeder Server-Antwort den `zustand` mit den Entities abgleichen:
  Tier-Entity spawnen/despawnen, Position/Farbe setzen, Warteschlange als Figurenreihe vor
  dem Behandlungszimmer, Verlauf-Anzeige im HUD. Ressource `ServerZustand` als Quelle der Wahrheit.
- **HUD (`hud.rs`):** Zwingerliste + Statuszeile + Meldungen – Gegenstück zu `hudZeichnen()`.
- **Shader:**
  - `raymarch.wgsl`: Fullscreen-Pass für volumetrischen Nebel (Raymarching zwischen Kamera
    und Terrain-Distanzfeld oder einfache Höhennebel-Integration).
  - `pathtrace.wgsl`: Compute-Shader-Pfadtracer, akkumuliert in einem Buffer, nur aktiv im
    „Fotomodus“ (Taste F): friert die Szene ein, rendert z. B. 256 Samples/Pixel, zeigt das
    Ergebnis als Textur. Für Echtzeit bleibt es beim normalen PBR-Renderer.
- **DX12:** passiert automatisch – Bevy nutzt `wgpu`, das unter Windows DX12 wählt.

## 4. Meilensteine

| # | Ziel | fertig, wenn |
|---|---|---|
| M1 | Java-Adapter | `javac server/*.java`, `java PflegestationServer` läuft, Befehle per `nc`/Telnet testbar, `zustand` liefert korrektes JSON |
| M2 | Bevy-Grundgerüst | Client verbindet sich, leeres Boden-Grid + 8 Zwinger sichtbar, Kamera steuerbar |
| M3 | Sync | `aufnehmen`/`entlassen`/`tierarzt`/`aufrufen` in Bevy sichtbar wirken, Klick wählt Zwinger |
| M4 | Optik | Tierfiguren mit Farben, HUD, Nebel-Raymarching |
| M5 | Bonus | Pathtracing-Fotomodus, glTF-Tiermodelle, Tag/Nacht |

Jeder Meilenstein ist einzeln nutzbar: Bis M3 ist das Spiel voll spielbar, M4/M5 sind optional.

## 5. Verifikation

- `javac *.java && java Testlauf` – Logik-Tests müssen **vor und nach** jeder Änderung
  identisch durchlaufen (Nachweis, dass die Logik unberührt ist).
- `javac server/*.java && java -cp server PflegestationServer` – Server-Start.
- `cd client-bevy && cargo run` – Client-Start (Java-Server muss laufen).
- Manueller Durchlauf: Tier aufnehmen → erscheint im letzten freien hinteren Zwinger,
  zum Tierarzt anmelden → steht in der Warteschlange, aufrufen → wandert in den Verlauf,
  rueckgaengig → zurück in der Warteschlange. Sichtbar in Bevy **und** im HUD.
- `git diff Pflegestation.java Tier.java List.java Queue.java Stack.java` muss leer sein.

## 6. Bewusste Grenzen

- Zwei Prozesse (Java + Rust) müssen beide laufen; der Client zeigt beim Fehlen des Servers
  einen Verbindungs-Hinweis und reconnectet alle 2 s.
- Kein echtes Echtzeit-Pathtracing – nur der Fotomodus (M5).
- Leere Zwinger bleiben leer (siehe Protokoll-Hinweise); Belegung von ausgewählten Plätzen
  über `tauscheTierImZwinger` wäre eine späte, optionale Erweiterung eines neuen Befehls
  `ersetzen`.

 !!!!!!!!! M1 und m2 sind bereits umgestetzt!!!!!!!!\
 !!!!!!geschuetzte datein nicht anfassen oder der qwuellcoed veraendern oder nur bedigt  !!!!!!!!!!
