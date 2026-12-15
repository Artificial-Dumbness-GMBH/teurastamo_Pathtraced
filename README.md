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
