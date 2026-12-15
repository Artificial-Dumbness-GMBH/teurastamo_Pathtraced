public class Kamera {

    private double x;
    private double y;
    private double z;
    private double yaw;
    private int breite;
    private int hoehe;
    private double brennweite;
    private double near;

    public Kamera(int pBreite, int pHoehe) {
        x = 0;
        y = 2.2;
        z = -7;
        yaw = 0;
        breite = pBreite;
        hoehe = pHoehe;
        brennweite = 700;
        near = 0.2;
    }

    public double gibX() {
        return x;
    }

    public double gibY() {
        return y;
    }

    public double gibZ() {
        return z;
    }

    public void setzeAufloesung(int pBreite, int pHoehe) {
        breite = pBreite;
        hoehe = pHoehe;
    }

    public void drehen(double pWinkel) {
        yaw = yaw + pWinkel;
    }

    public void bewegen(double pVorwaerts, double pSeitwaerts) {
        double sin = Math.sin(yaw);
        double cos = Math.cos(yaw);
        x = x + sin * pVorwaerts + cos * pSeitwaerts;
        z = z + cos * pVorwaerts - sin * pSeitwaerts;
    }

    public double[] transformieren(double pX, double pY, double pZ) {
        double dx = pX - x;
        double dy = pY - y;
        double dz = pZ - z;
        double cos = Math.cos(yaw);
        double sin = Math.sin(yaw);
        double rx = cos * dx - sin * dz;
        double rz = sin * dx + cos * dz;
        return new double[] { rx, dy, rz };
    }

    public int[] projizieren(double[] pAnsicht) {
        if (pAnsicht[2] <= near) {
            return null;
        }
        int sx = (int) Math.round(breite / 2.0 + brennweite * pAnsicht[0] / pAnsicht[2]);
        int sy = (int) Math.round(hoehe / 2.0 - brennweite * pAnsicht[1] / pAnsicht[2]);
        return new int[] { sx, sy };
    }

    public double gibBrennweite() {
        return brennweite;
    }

}
