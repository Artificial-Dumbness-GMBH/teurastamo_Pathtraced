import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.Map;

/** TCP-Adapter zwischen der unveraenderten Pflegestation und dem Bevy-Client. */
public class PflegestationServer {

    private static final int PORT = 4711;
    private static final int ANZAHL_ZWINGER = 8;

    private final Pflegestation station = new Pflegestation();
    private int naechsteNummer = 1;

    public static void main(String[] args) {
        try {
            new PflegestationServer().starten();
        } catch (IOException ausnahme) {
            System.err.println("Server konnte nicht gestartet werden: " + ausnahme.getMessage());
            System.exit(1);
        }
    }

    private void starten() throws IOException {
        ServerSocket server = new ServerSocket();
        server.bind(new InetSocketAddress(InetAddress.getLoopbackAddress(), PORT));
        System.out.println("PflegestationServer lauscht auf 127.0.0.1:" + PORT);
        System.out.println("Beenden mit Strg+C.");
        while (true) {
            Socket client = server.accept();
            Thread thread = new Thread(new Runnable() {
                @Override
                public void run() {
                    behandleClient(client);
                }
            }, "Pflegestation-Client-" + client.getRemoteSocketAddress());
            thread.start();
        }
    }

    private void behandleClient(Socket client) {
        System.out.println("Client verbunden: " + client.getRemoteSocketAddress());
        try (Socket socket = client;
                BufferedReader eingabe = new BufferedReader(new InputStreamReader(
                        socket.getInputStream(), StandardCharsets.UTF_8));
                PrintWriter ausgabe = new PrintWriter(new OutputStreamWriter(
                        socket.getOutputStream(), StandardCharsets.UTF_8), true)) {
            String zeile;
            while ((zeile = eingabe.readLine()) != null) {
                if (zeile.trim().isEmpty()) {
                    continue;
                }
                String antwort;
                synchronized (station) {
                    antwort = verarbeite(zeile);
                }
                ausgabe.println(antwort);
            }
        } catch (IOException ausnahme) {
            System.out.println("Verbindung beendet: " + ausnahme.getMessage());
        } finally {
            System.out.println("Client getrennt: " + client.getRemoteSocketAddress());
        }
    }

    private String verarbeite(String zeile) {
        try {
            Map<String, Object> anfrage = EinfachesJson.alsObjekt(EinfachesJson.lesen(zeile));
            Object befehl = anfrage.get("cmd");
            if (!(befehl instanceof String)) {
                return antwort(false, "Feld 'cmd' fehlt oder ist kein Text.");
            }
            String kommando = (String) befehl;
            if (kommando.equals("zustand")) {
                return antwort(true, "Zustand geladen.");
            }
            if (kommando.equals("aufnehmen")) {
                return aufnehmen(anfrage);
            }
            if (kommando.equals("entlassen")) {
                return entlassen(anfrage);
            }
            if (kommando.equals("tierarzt")) {
                return zumTierarzt(anfrage);
            }
            if (kommando.equals("aufrufen")) {
                Tier tier = station.rufeNaechstesTierAuf();
                if (tier == null) {
                    return antwort(false, "Kein Tier in der Warteschlange.");
                }
                return antwort(true, "Aufgerufen: " + tier.getName());
            }
            if (kommando.equals("rueckgaengig")) {
                Tier tier = station.letzteBehandlungRueckgaengig();
                if (tier == null) {
                    return antwort(false, "Keine Behandlung zum Rueckgaengigmachen.");
                }
                return antwort(true, "Zurueck in die Warteschlange: " + tier.getName());
            }
            return antwort(false, "Unbekannter Befehl: " + kommando);
        } catch (IllegalArgumentException ausnahme) {
            return antwort(false, "Ungueltige Anfrage: " + ausnahme.getMessage());
        }
    }

    private String aufnehmen(Map<String, Object> anfrage) {
        Object namenswert = anfrage.get("name");
        if (!(namenswert instanceof String) || ((String) namenswert).trim().isEmpty()) {
            throw new IllegalArgumentException("Feld 'name' fehlt oder ist leer.");
        }
        String name = ((String) namenswert).trim();
        int alter = ganzeZahl(anfrage, "alter");
        int gesundheit = ganzeZahl(anfrage, "gesundheit");
        Object geimpftWert = anfrage.get("geimpft");
        if (!(geimpftWert instanceof Boolean)) {
            throw new IllegalArgumentException("Feld 'geimpft' fehlt oder ist kein Boolean.");
        }
        if (alter < 0) {
            throw new IllegalArgumentException("Das Alter darf nicht negativ sein.");
        }
        if (gesundheit < 1 || gesundheit > 10) {
            throw new IllegalArgumentException("Die Gesundheit muss zwischen 1 und 10 liegen.");
        }
        if (belegteZwinger() >= ANZAHL_ZWINGER) {
            return antwort(false, "Alle 8 Zwinger sind belegt.");
        }

        String id = "T-" + String.format("%02d", naechsteNummer);
        naechsteNummer++;
        Tier tier = new Tier(id, name, alter, ((Boolean) geimpftWert).booleanValue(), gesundheit);
        station.aufnehmeTierInZwinger(tier);
        return antwort(true, "Neues Tier aufgenommen: " + tier.getName());
    }

    private String entlassen(Map<String, Object> anfrage) {
        int platz = platz(anfrage);
        Tier tier = station.entlasseTierAusZwinger(platz);
        if (tier == null) {
            return antwort(false, "Platz " + platz + " ist leer.");
        }
        return antwort(true, "Entlassen: " + tier.getName());
    }

    private String zumTierarzt(Map<String, Object> anfrage) {
        int platz = platz(anfrage);
        Tier tier = station.getTierAusZwinger(platz);
        if (tier == null) {
            return antwort(false, "Platz " + platz + " ist leer.");
        }
        station.meldeZuTierarztAn(tier);
        return antwort(true, tier.getName() + " beim Tierarzt angemeldet.");
    }

    private int platz(Map<String, Object> anfrage) {
        int platz = ganzeZahl(anfrage, "platz");
        if (platz < 0 || platz >= ANZAHL_ZWINGER) {
            throw new IllegalArgumentException("Der Platz muss zwischen 0 und 7 liegen.");
        }
        return platz;
    }

    private int ganzeZahl(Map<String, Object> anfrage, String feld) {
        Object wert = anfrage.get(feld);
        if (!(wert instanceof Number)) {
            throw new IllegalArgumentException("Feld '" + feld + "' fehlt oder ist keine Zahl.");
        }
        Number zahl = (Number) wert;
        if (zahl instanceof Double || zahl instanceof Float) {
            double komma = zahl.doubleValue();
            if (!Double.isFinite(komma) || komma != Math.rint(komma)) {
                throw new IllegalArgumentException("Feld '" + feld + "' muss eine ganze Zahl sein.");
            }
        }
        long lang = zahl.longValue();
        if (lang < Integer.MIN_VALUE || lang > Integer.MAX_VALUE) {
            throw new IllegalArgumentException("Feld '" + feld + "' ist ausserhalb des Zahlenbereichs.");
        }
        return (int) lang;
    }

    private int belegteZwinger() {
        int anzahl = 0;
        while (station.getTierAusZwinger(anzahl) != null) {
            anzahl++;
        }
        return anzahl;
    }

    private String antwort(boolean ok, String meldung) {
        Map<String, Object> antwort = new LinkedHashMap<String, Object>();
        antwort.put("ok", Boolean.valueOf(ok));
        antwort.put("meldung", meldung);
        antwort.put("zustand", zustandJson());
        return EinfachesJson.schreiben(antwort);
    }

    private Map<String, Object> zustandJson() {
        Map<String, Object> zustand = new LinkedHashMap<String, Object>();
        ArrayList<Object> zwinger = new ArrayList<Object>();
        for (int platz = 0; platz < ANZAHL_ZWINGER; platz++) {
            Map<String, Object> eintrag = new LinkedHashMap<String, Object>();
            eintrag.put("platz", Integer.valueOf(platz));
            eintrag.put("tier", tierJson(station.getTierAusZwinger(platz)));
            zwinger.add(eintrag);
        }
        zustand.put("zwinger", zwinger);
        zustand.put("warteschlange", tiereJson(leseWarteschlange()));

        List<Tier> verlauf = station.durchsucheVerlaufNachArt(Tier.class);
        ArrayList<Tier> verlaufTiere = new ArrayList<Tier>();
        verlauf.toFirst();
        while (verlauf.hasAccess()) {
            verlaufTiere.add(verlauf.getContent());
            verlauf.next();
        }
        zustand.put("verlauf", tiereJson(verlaufTiere));
        return zustand;
    }

    private ArrayList<Object> tiereJson(ArrayList<Tier> tiere) {
        ArrayList<Object> json = new ArrayList<Object>();
        for (Tier tier : tiere) {
            json.add(tierJson(tier));
        }
        return json;
    }

    private Map<String, Object> tierJson(Tier tier) {
        if (tier == null) {
            return null;
        }
        Map<String, Object> json = new LinkedHashMap<String, Object>();
        json.put("id", tier.getTierId());
        json.put("name", tier.getName());
        json.put("alter", Integer.valueOf(tier.getAlterInMonaten()));
        json.put("geimpft", Boolean.valueOf(tier.isGeimpft()));
        json.put("gesundheit", Integer.valueOf(tier.getGesundheitszustand()));
        return json;
    }

    /**
     * Liest die private Queue nur ueber oeffentliche, reversible Operationen.
     * Nach dem zweiten Umdrehen sind Queue und Behandlungsverlauf wieder im
     * exakt gleichen Zustand wie vor dem Lesen.
     */
    private ArrayList<Tier> leseWarteschlange() {
        ArrayList<Tier> ergebnis = new ArrayList<Tier>();
        Tier tier = station.rufeNaechstesTierAuf();
        while (tier != null) {
            ergebnis.add(tier);
            tier = station.rufeNaechstesTierAuf();
        }

        int anzahl = ergebnis.size();
        for (int i = 0; i < anzahl; i++) {
            station.letzteBehandlungRueckgaengig();
        }
        for (int i = 0; i < anzahl; i++) {
            station.rufeNaechstesTierAuf();
        }
        for (int i = 0; i < anzahl; i++) {
            station.letzteBehandlungRueckgaengig();
        }
        return ergebnis;
    }
}
