import java.awt.AlphaComposite;
import java.awt.Color;
import java.awt.Dimension;
import java.awt.Font;
import java.awt.GradientPaint;
import java.awt.Graphics;
import java.awt.Graphics2D;
import java.awt.Polygon;
import java.awt.RenderingHints;
import java.awt.event.KeyEvent;
import java.awt.event.KeyListener;
import java.util.ArrayList;
import java.util.Random;
import javax.swing.JFrame;
import javax.swing.JPanel;
import javax.swing.Timer;

public class Spiel3D extends JPanel implements KeyListener {

    private static final int ANZAHL_ZWINGER = 8;
    private static final double ZWINGER_ABSTAND = 3.4;

    private Pflegestation station;
    private Kamera kamera;
    private ArrayList<Koerper> boden;
    private ArrayList<Koerper> kulisse;
    private ArrayList<Koerper> tiere;
    private ArrayList<double[]> schatten;
    private boolean[] tasten;
    private int ausgewaehlt;
    private int naechsteNummer;
    private int frameZaehler;
    private String status;
    private Random zufall;
    private String[] namen;

    private static final Color HIMMEL_OBEN = new Color(90, 160, 235);
    private static final Color HIMMEL_HORIZONT = new Color(205, 228, 245);
    private static final double[] LICHT = normalisiere(0.35, 0.8, 0.45);

    public Spiel3D() {
        station = new Pflegestation();
        kamera = new Kamera(1000, 700);
        boden = new ArrayList<Koerper>();
        kulisse = new ArrayList<Koerper>();
        tiere = new ArrayList<Koerper>();
        schatten = new ArrayList<double[]>();
        tasten = new boolean[256];
        ausgewaehlt = 0;
        naechsteNummer = 1;
        frameZaehler = 0;
        status = "Willkommen im Tierheim!";
        zufall = new Random();
        namen = new String[] { "Bello", "Minki", "Felix", "Hasso", "Luna", "Charly", "Peter", "Nala" };

        baueKulisse();

        setPreferredSize(new Dimension(1000, 700));
        setFocusable(true);
        addKeyListener(this);

        Timer takt = new Timer(16, e -> {
            aktualisieren();
            repaint();
        });
        takt.start();
    }

    private static double[] normalisiere(double pX, double pY, double pZ) {
        double l = Math.sqrt(pX * pX + pY * pY + pZ * pZ);
        return new double[] { pX / l, pY / l, pZ / l };
    }

    private void baueKulisse() {
        Color grasA = new Color(106, 172, 92);
        Color grasB = new Color(96, 160, 84);
        for (int gx = 0; gx < 16; gx++) {
            for (int gz = 0; gz < 16; gz++) {
                double x = (gx - 7.5) * 5;
                double z = (gz - 7.5) * 5;
                Color farbe = (gx + gz) % 2 == 0 ? grasA : grasB;
                boden.add(Koerper.platte(x, 0, z, 5, 5, farbe));
            }
        }

        for (int i = 0; i < ANZAHL_ZWINGER; i++) {
            double zx = (i - (ANZAHL_ZWINGER - 1) / 2.0) * ZWINGER_ABSTAND;
            kulisse.add(Koerper.quader(zx, 1.0, 0, 2.6, 2.0, 2.6, new Color(222, 202, 168)));
            kulisse.add(Koerper.pyramide(zx, 2.0, 0, 3.1, 1.1, 3.1, new Color(196, 74, 62)));
            kulisse.add(Koerper.quader(zx, 0.65, 1.32, 0.95, 1.3, 0.06, new Color(82, 56, 42)));
            kulisse.add(Koerper.platte(zx, 0.02, 2.6, 2.9, 2.6, new Color(203, 193, 170)));
        }

        double[][] baeume = { { -13, -6 }, { -11, 5 }, { 13, -7 }, { 15, 3 }, { -15, 9 }, { 16, 9 } };
        for (int i = 0; i < baeume.length; i++) {
            double bx = baeume[i][0];
            double bz = baeume[i][1];
            kulisse.add(Koerper.quader(bx, 1.0, bz, 0.5, 2.0, 0.5, new Color(110, 78, 52)));
            kulisse.add(Koerper.pyramide(bx, 2.0, bz, 2.3, 1.7, 2.3, new Color(58, 122, 66)));
            kulisse.add(Koerper.pyramide(bx, 3.2, bz, 1.6, 1.5, 1.6, new Color(70, 138, 74)));
        }

        for (int i = 0; i <= 10; i++) {
            double fx = (i - 5) * 3.0;
            kulisse.add(Koerper.quader(fx, 0.6, -11, 0.18, 1.2, 0.18, new Color(245, 245, 240)));
        }
        kulisse.add(Koerper.quader(0, 0.5, -11, 30, 0.12, 0.08, new Color(245, 245, 240)));
        kulisse.add(Koerper.quader(0, 1.0, -11, 30, 0.12, 0.08, new Color(245, 245, 240)));
    }

    private void aktualisieren() {
        double vorwaerts = 0;
        double seitwaerts = 0;
        if (tasten[KeyEvent.VK_W]) {
            vorwaerts = vorwaerts + 0.12;
        }
        if (tasten[KeyEvent.VK_S]) {
            vorwaerts = vorwaerts - 0.12;
        }
        if (tasten[KeyEvent.VK_A]) {
            seitwaerts = seitwaerts - 0.12;
        }
        if (tasten[KeyEvent.VK_D]) {
            seitwaerts = seitwaerts + 0.12;
        }
        if (tasten[KeyEvent.VK_Q]) {
            kamera.drehen(-0.022);
        }
        if (tasten[KeyEvent.VK_E]) {
            kamera.drehen(0.022);
        }
        kamera.bewegen(vorwaerts, seitwaerts);
        frameZaehler = frameZaehler + 1;
    }

    private Color tierFarbe(Tier pTier) {
        int wert = Math.abs(pTier.getName().hashCode()) % 360;
        return Color.getHSBColor(wert / 360.0f, 0.6f, 0.85f);
    }

    private double tierX(int pPlatz) {
        return (pPlatz - (ANZAHL_ZWINGER - 1) / 2.0) * ZWINGER_ABSTAND;
    }

    private void baueTiere() {
        tiere.clear();
        schatten.clear();
        for (int i = 0; i < ANZAHL_ZWINGER; i++) {
            Tier tier = station.getTierAusZwinger(i);
            if (tier == null) {
                continue;
            }
            double x = tierX(i);
            double bob = Math.sin(frameZaehler * 0.05 + i * 1.3) * 0.05;
            Color farbe = tierFarbe(tier);
            tiere.add(Koerper.quader(x, 0.42 + bob, 1.4, 0.6, 0.45, 0.9, farbe));
            tiere.add(Koerper.quader(x, 0.8 + bob, 1.72, 0.42, 0.42, 0.42, farbe));
            tiere.add(Koerper.quader(x - 0.13, 1.06 + bob, 1.72, 0.1, 0.16, 0.08, farbe));
            tiere.add(Koerper.quader(x + 0.13, 1.06 + bob, 1.72, 0.1, 0.16, 0.08, farbe));
            schatten.add(new double[] { x, 1.4, 0.55 });
            if (i == ausgewaehlt) {
                tiere.add(Koerper.quader(x, 1.0, 0, 3.0, 2.4, 3.0, new Color(255, 210, 70, 60)));
            }
        }
    }

    private void zeichneSchatten(Graphics2D g, Kamera pKamera) {
        g.setComposite(AlphaComposite.getInstance(AlphaComposite.SRC_OVER, 0.25f));
        g.setColor(Color.BLACK);
        for (int i = 0; i < schatten.size(); i++) {
            double[] s = schatten.get(i);
            Polygon schattenPoly = new Polygon();
            for (int j = 0; j < 14; j++) {
                double winkel = j * 2 * Math.PI / 14;
                double px = s[0] + Math.cos(winkel) * s[2];
                double pz = s[1] + Math.sin(winkel) * s[2];
                int[] punkt = pKamera.projizieren(pKamera.transformieren(px, 0.02, pz));
                if (punkt != null) {
                    schattenPoly.addPoint(punkt[0], punkt[1]);
                }
            }
            g.fillPolygon(schattenPoly);
        }
        g.setComposite(AlphaComposite.getInstance(AlphaComposite.SRC_OVER, 1.0f));
    }

    private void neuesTier() {
        String name = namen[zufall.nextInt(namen.length)];
        int alter = 3 + zufall.nextInt(60);
        boolean geimpft = zufall.nextBoolean();
        int gesundheit = 1 + zufall.nextInt(10);
        Tier tier = new Tier("T-" + String.format("%02d", naechsteNummer), name, alter, geimpft, gesundheit);
        naechsteNummer = naechsteNummer + 1;
        station.aufnehmeTierInZwinger(tier);
        status = "Neues Tier aufgenommen: " + tier.getName();
    }

    private void entlasseTier() {
        Tier tier = station.entlasseTierAusZwinger(ausgewaehlt);
        if (tier == null) {
            status = "Platz " + ausgewaehlt + " ist leer.";
        } else {
            status = "Entlassen: " + tier.getName();
        }
    }

    private void zumTierarzt() {
        Tier tier = station.getTierAusZwinger(ausgewaehlt);
        if (tier == null) {
            status = "Platz " + ausgewaehlt + " ist leer.";
        } else {
            station.meldeZuTierarztAn(tier);
            status = tier.getName() + " beim Tierarzt angemeldet.";
        }
    }

    private void rufeAuf() {
        Tier tier = station.rufeNaechstesTierAuf();
        if (tier == null) {
            status = "Kein Tier in der Warteschlange.";
        } else {
            status = "Aufgerufen: " + tier.getName();
        }
    }

    private void rueckgaengig() {
        Tier tier = station.letzteBehandlungRueckgaengig();
        if (tier == null) {
            status = "Keine Behandlung zum Rueckgaengigmachen.";
        } else {
            status = "Zurueck in die Warteschlange: " + tier.getName();
        }
    }

    private String verlaufText() {
        List<Tier> verlauf = station.durchsucheVerlaufNachArt(Tier.class);
        StringBuilder text = new StringBuilder();
        verlauf.toFirst();
        while (verlauf.hasAccess()) {
            text.append(verlauf.getContent().getName()).append("  ");
            verlauf.next();
        }
        if (text.length() == 0) {
            return "-";
        }
        return text.toString();
    }

    public void paintComponent(Graphics g) {
        super.paintComponent(g);
        Graphics2D g2 = (Graphics2D) g;
        kamera.setzeAufloesung(getWidth(), getHeight());
        baueTiere();

        g2.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
        g2.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON);

        g2.setPaint(new GradientPaint(0, 0, HIMMEL_OBEN, 0, getHeight() * 0.75f, HIMMEL_HORIZONT));
        g2.fillRect(0, 0, getWidth(), getHeight());

        g2.setColor(new Color(255, 236, 160));
        g2.fillOval(getWidth() - 160, 40, 90, 90);
        g2.setColor(new Color(255, 255, 255, 200));
        int wolkenX = (frameZaehler / 2) % (getWidth() + 400) - 200;
        g2.fillOval(wolkenX, 70, 130, 45);
        g2.fillOval(wolkenX + 50, 50, 100, 40);
        g2.fillOval(wolkenX + 550, 120, 150, 50);
        g2.fillOval(wolkenX + 610, 100, 110, 45);

        for (int i = 0; i < boden.size(); i++) {
            boden.get(i).zeichnen(g2, kamera, LICHT, HIMMEL_HORIZONT);
        }

        zeichneSchatten(g2, kamera);

        ArrayList<Koerper> alle = new ArrayList<Koerper>();
        alle.addAll(kulisse);
        alle.addAll(tiere);
        for (int i = 0; i < alle.size(); i++) {
            alle.get(i).berechneTiefe(kamera);
        }
        alle.sort((a, b) -> Double.compare(b.gibTiefe(), a.gibTiefe()));
        for (int i = 0; i < alle.size(); i++) {
            alle.get(i).zeichnen(g2, kamera, LICHT, HIMMEL_HORIZONT);
        }

        hudZeichnen(g2);
    }

    private void hudZeichnen(Graphics2D g2) {
        g2.setColor(new Color(25, 35, 60, 190));
        g2.fillRoundRect(15, 15, 330, 90 + ANZAHL_ZWINGER * 24, 18, 18);
        g2.setColor(Color.WHITE);
        g2.setFont(new Font("SansSerif", Font.BOLD, 20));
        g2.drawString("TierheimPlus 3D", 32, 45);
        g2.setFont(new Font("SansSerif", Font.PLAIN, 14));
        for (int i = 0; i < ANZAHL_ZWINGER; i++) {
            Tier tier = station.getTierAusZwinger(i);
            int y = 72 + i * 24;
            if (i == ausgewaehlt) {
                g2.setColor(new Color(255, 210, 70));
                g2.drawString(">", 30, y);
            }
            if (tier != null) {
                g2.setColor(tierFarbe(tier));
                g2.fillRect(48, y - 10, 12, 12);
                g2.setColor(i == ausgewaehlt ? new Color(255, 210, 70) : Color.WHITE);
                g2.drawString(tier.getName() + "  (" + tier.getTierId() + ")", 68, y);
            } else {
                g2.setColor(new Color(150, 160, 180));
                g2.drawString("- leer -", 68, y);
            }
        }

        int b = getHeight();
        g2.setColor(new Color(25, 35, 60, 190));
        g2.fillRoundRect(15, b - 95, getWidth() - 30, 80, 18, 18);
        g2.setColor(Color.WHITE);
        g2.setFont(new Font("SansSerif", Font.BOLD, 14));
        g2.drawString("Status: " + status, 32, b - 70);
        g2.setFont(new Font("SansSerif", Font.PLAIN, 13));
        g2.drawString("Behandlungsverlauf: " + verlaufText(), 32, b - 48);
        g2.setColor(new Color(180, 195, 220));
        g2.drawString("WASD laufen   Q/E drehen   1-8 Platz   N neu   X entlassen   T Tierarzt   Leertaste aufrufen   U rueckgaengig", 32, b - 27);
    }

    public void keyPressed(KeyEvent e) {
        int code = e.getKeyCode();
        if (code < tasten.length) {
            tasten[code] = true;
        }
        if (code >= KeyEvent.VK_1 && code <= KeyEvent.VK_8) {
            ausgewaehlt = code - KeyEvent.VK_1;
        }
        if (code == KeyEvent.VK_N) {
            neuesTier();
        }
        if (code == KeyEvent.VK_X) {
            entlasseTier();
        }
        if (code == KeyEvent.VK_T) {
            zumTierarzt();
        }
        if (code == KeyEvent.VK_SPACE) {
            rufeAuf();
        }
        if (code == KeyEvent.VK_U) {
            rueckgaengig();
        }
    }

    public void keyReleased(KeyEvent e) {
        int code = e.getKeyCode();
        if (code < tasten.length) {
            tasten[code] = false;
        }
    }

    public void keyTyped(KeyEvent e) {
    }

    public static void main(String[] args) {
        JFrame fenster = new JFrame("TierheimPlus 3D");
        Spiel3D spiel = new Spiel3D();
        fenster.add(spiel);
        fenster.pack();
        fenster.setDefaultCloseOperation(JFrame.EXIT_ON_CLOSE);
        fenster.setLocationRelativeTo(null);
        fenster.setVisible(true);
        spiel.requestFocus();
    }

}

