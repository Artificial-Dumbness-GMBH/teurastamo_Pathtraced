import java.awt.Color;
import java.awt.Graphics2D;
import java.awt.Polygon;

public class Koerper {

    private double[][] ecken;
    private int[][] flaechen;
    private Color farbe;
    private double tiefe;

    public static Koerper quader(double pX, double pY, double pZ, double pB, double pH, double pT, Color pFarbe) {
        double[][] e = new double[8][3];
        int n = 0;
        for (int i = 0; i <= 1; i++) {
            for (int j = 0; j <= 1; j++) {
                for (int k = 0; k <= 1; k++) {
                    e[n][0] = pX + (i - 0.5) * pB;
                    e[n][1] = pY + (j - 0.5) * pH;
                    e[n][2] = pZ + (k - 0.5) * pT;
                    n = n + 1;
                }
            }
        }
        int[][] f = { { 1, 5, 7, 3 }, { 0, 2, 6, 4 }, { 4, 6, 7, 5 }, { 0, 1, 3, 2 }, { 2, 3, 7, 6 }, { 0, 4, 5, 1 } };
        return new Koerper(e, f, pFarbe);
    }

    public static Koerper pyramide(double pX, double pY, double pZ, double pB, double pH, double pT, Color pFarbe) {
        double hx = pB / 2;
        double hz = pT / 2;
        double[][] e = {
            { pX - hx, pY, pZ - hz },
            { pX + hx, pY, pZ - hz },
            { pX + hx, pY, pZ + hz },
            { pX - hx, pY, pZ + hz },
            { pX, pY + pH, pZ }
        };
        int[][] f = { { 3, 2, 4 }, { 1, 0, 4 }, { 2, 1, 4 }, { 0, 3, 4 } };
        return new Koerper(e, f, pFarbe);
    }

    public static Koerper platte(double pX, double pY, double pZ, double pB, double pT, Color pFarbe) {
        double hx = pB / 2;
        double hz = pT / 2;
        double[][] e = {
            { pX - hx, pY, pZ - hz },
            { pX - hx, pY, pZ + hz },
            { pX + hx, pY, pZ + hz },
            { pX + hx, pY, pZ - hz }
        };
        return new Koerper(e, new int[][] { { 0, 1, 2, 3 } }, pFarbe);
    }

    private Koerper(double[][] pEcken, int[][] pFlaechen, Color pFarbe) {
        ecken = pEcken;
        flaechen = pFlaechen;
        farbe = pFarbe;
        tiefe = 0;
    }

    public void berechneTiefe(Kamera pKamera) {
        double summe = 0;
        for (int i = 0; i < ecken.length; i++) {
            double[] ansicht = pKamera.transformieren(ecken[i][0], ecken[i][1], ecken[i][2]);
            summe = summe + ansicht[2];
        }
        tiefe = summe / ecken.length;
    }

    public double gibTiefe() {
        return tiefe;
    }

    public void zeichnen(Graphics2D g, Kamera pKamera, double[] pLicht, Color pNebel) {
        int anzahl = ecken.length;
        double[][] ansicht = new double[anzahl][3];
        int[][] punkt = new int[anzahl][2];
        for (int i = 0; i < anzahl; i++) {
            ansicht[i] = pKamera.transformieren(ecken[i][0], ecken[i][1], ecken[i][2]);
            int[] p = pKamera.projizieren(ansicht[i]);
            if (p == null) {
                p = new int[] { 0, 0 };
            }
            punkt[i][0] = p[0];
            punkt[i][1] = p[1];
        }

        double camX = pKamera.gibX();
        double camY = pKamera.gibY();
        double camZ = pKamera.gibZ();

        for (int i = 0; i < flaechen.length; i++) {
            int[] f = flaechen[i];

            boolean hinterKamera = false;
            for (int j = 0; j < f.length; j++) {
                if (ansicht[f[j]][2] <= 0.2) {
                    hinterKamera = true;
                }
            }
            if (hinterKamera) {
                continue;
            }

            double[] a = ecken[f[0]];
            double[] b = ecken[f[1]];
            double[] c = ecken[f[2]];
            double e1x = b[0] - a[0];
            double e1y = b[1] - a[1];
            double e1z = b[2] - a[2];
            double e2x = c[0] - a[0];
            double e2y = c[1] - a[1];
            double e2z = c[2] - a[2];
            double nx = e1y * e2z - e1z * e2y;
            double ny = e1z * e2x - e1x * e2z;
            double nz = e1x * e2y - e1y * e2x;

            double cx = 0;
            double cy = 0;
            double cz = 0;
            for (int j = 0; j < f.length; j++) {
                cx = cx + ecken[f[j]][0];
                cy = cy + ecken[f[j]][1];
                cz = cz + ecken[f[j]][2];
            }
            cx = cx / f.length;
            cy = cy / f.length;
            cz = cz / f.length;

            if (nx * (cx - camX) + ny * (cy - camY) + nz * (cz - camZ) > 0) {
                continue;
            }

            double laenge = Math.sqrt(nx * nx + ny * ny + nz * nz);
            if (laenge < 0.000001) {
                continue;
            }
            double dot = (nx * pLicht[0] + ny * pLicht[1] + nz * pLicht[2]) / laenge;
            double hell = 0.45 + 0.55 * Math.max(0, dot);

            double tiefeFlaeche = 0;
            for (int j = 0; j < f.length; j++) {
                tiefeFlaeche = tiefeFlaeche + ansicht[f[j]][2];
            }
            tiefeFlaeche = tiefeFlaeche / f.length;

            double nebelFaktor = (tiefeFlaeche - 18.0) / 45.0;
            if (nebelFaktor < 0) {
                nebelFaktor = 0;
            }
            if (nebelFaktor > 0.85) {
                nebelFaktor = 0.85;
            }

            Color schattiert = new Color(
                (int) Math.min(255, farbe.getRed() * hell),
                (int) Math.min(255, farbe.getGreen() * hell),
                (int) Math.min(255, farbe.getBlue() * hell));
            Color finalFarbe = mische(schattiert, pNebel, nebelFaktor);
            g.setColor(finalFarbe);

            Polygon polygon = new Polygon();
            for (int j = 0; j < f.length; j++) {
                polygon.addPoint(punkt[f[j]][0], punkt[f[j]][1]);
            }
            g.fillPolygon(polygon);
        }
    }

    private Color mische(Color pA, Color pB, double pFaktor) {
        int r = (int) (pA.getRed() * (1 - pFaktor) + pB.getRed() * pFaktor);
        int gr = (int) (pA.getGreen() * (1 - pFaktor) + pB.getGreen() * pFaktor);
        int b = (int) (pA.getBlue() * (1 - pFaktor) + pB.getBlue() * pFaktor);
        return new Color(r, gr, b);
    }

}
