public class Tier {

    private String tierId;
    private String name;
    private int alterInMonaten;
    private boolean geimpft;
    private int gesundheitszustand;

    public Tier(String pTierId, String pName, int pAlterInMonaten, boolean pGeimpft, int pGesundheitszustand) {
        tierId = pTierId;
        name = pName;
        alterInMonaten = pAlterInMonaten;
        geimpft = pGeimpft;
        gesundheitszustand = pGesundheitszustand;
    }

    public String getTierId() {
        return tierId;
    }

    public String getName() {
        return name;
    }

    public int getAlterInMonaten() {
        return alterInMonaten;
    }

    public boolean isGeimpft() {
        return geimpft;
    }

    public void setGeimpft(boolean pGeimpft) {
        geimpft = pGeimpft;
    }

    public int getGesundheitszustand() {
        return gesundheitszustand;
    }

    public void setGesundheitszustand(int pGesundheitszustand) {
        gesundheitszustand = pGesundheitszustand;
    }

    public String toString() {
        String geimpftText;
        if (geimpft) {
            geimpftText = "geimpft";
        } else {
            geimpftText = "ungeimpft";
        }
        return tierId + " | " + name + " | " + alterInMonaten + " Monate | " + geimpftText
                + " | Gesundheitszustand: " + gesundheitszustand;
    }

}
