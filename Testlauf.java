public class Testlauf {

    public static void main(String[] args) {
        Pflegestation station = new Pflegestation();

        Tier t1 = new Tier("T-01", "Bello", 36, true, 8);
        Tier t2 = new Tier("T-02", "Bello", 12, false, 5);
        Tier t3 = new Tier("T-03", "Minki", 48, true, 9);
        Tier t4 = new Tier("T-04", "Felix", 12, false, 4);

        station.aufnehmeTierInZwinger(t1);
        station.aufnehmeTierInZwinger(t2);
        station.aufnehmeTierInZwinger(t3);
        station.aufnehmeTierInZwinger(t4);
        System.out.println("Platz 1 im Zwinger: " + station.getTierAusZwinger(1));

        Tier alterPlatz0 = station.tauscheTierImZwinger(0, t4);
        System.out.println("Ersetzt auf Platz 0: " + alterPlatz0.getName() + " durch " + station.getTierAusZwinger(0).getName());

        System.out.println("Entlassen: " + station.entlasseTierAusZwinger(3).getName());

        System.out.println("-- Suche nach 'Bello' --");
        ausgeben(station.sucheNachName("Bello"));

        System.out.println("-- Suche nach Alter 12 Monate --");
        ausgeben(station.sucheNachAlter(12));

        System.out.println("-- Ungeimpfte Tiere im Zwinger --");
        ausgeben(station.filtrereUngeimpfteTiere());

        station.meldeZuTierarztAn(t1);
        station.meldeZuTierarztAn(t2);
        station.meldeZuTierarztAn(t3);
        System.out.println("Aufgerufen: " + station.rufeNaechstesTierAuf().getName());
        System.out.println("Aufgerufen: " + station.rufeNaechstesTierAuf().getName());
        System.out.println("Aufgerufen: " + station.rufeNaechstesTierAuf().getName());

        System.out.println("-- Alle Tiere im Behandlungsverlauf --");
        ausgeben(station.durchsucheVerlaufNachArt(Tier.class));

        System.out.println("Rueckgaengig: " + station.letzteBehandlungRueckgaengig().getName());
        System.out.println("Rueckgaengig: " + station.letzteBehandlungRueckgaengig().getName());
        System.out.println("-- Verlauf nach zwei Rueckgaengigkeiten --");
        ausgeben(station.durchsucheVerlaufNachArt(Tier.class));
    }

    private static void ausgeben(List<Tier> pListe) {
        pListe.toFirst();
        while (pListe.hasAccess()) {
            System.out.println("  " + pListe.getContent());
            pListe.next();
        }
    }

}
