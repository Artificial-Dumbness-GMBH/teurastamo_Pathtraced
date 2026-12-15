public class Pflegestation {

    private List<Tier> zwingerslots;
    private Queue<Tier> tierarztWarteschlange;
    private Stack<Tier> behandlungsverlauf;

    public Pflegestation() {
        zwingerslots = new List<Tier>();
        tierarztWarteschlange = new Queue<Tier>();
        behandlungsverlauf = new Stack<Tier>();
    }

    public void aufnehmeTierInZwinger(Tier pTier) {
        if (pTier != null) {
            zwingerslots.append(pTier);
        }
    }

    public Tier getTierAusZwinger(int pPlatz) {
        zwingerslots.toFirst();
        int platz = 0;
        while (zwingerslots.hasAccess()) {
            if (platz == pPlatz) {
                return zwingerslots.getContent();
            }
            zwingerslots.next();
            platz = platz + 1;
        }
        return null;
    }

    public Tier tauscheTierImZwinger(int pPlatz, Tier pNeuesTier) {
        if (pNeuesTier == null) {
            return null;
        }
        zwingerslots.toFirst();
        int platz = 0;
        while (zwingerslots.hasAccess()) {
            if (platz == pPlatz) {
                Tier altesTier = zwingerslots.getContent();
                zwingerslots.setContent(pNeuesTier);
                return altesTier;
            }
            zwingerslots.next();
            platz = platz + 1;
        }
        return null;
    }

    public Tier entlasseTierAusZwinger(int pPlatz) {
        zwingerslots.toFirst();
        int platz = 0;
        while (zwingerslots.hasAccess()) {
            if (platz == pPlatz) {
                Tier entlassenesTier = zwingerslots.getContent();
                zwingerslots.remove();
                return entlassenesTier;
            }
            zwingerslots.next();
            platz = platz + 1;
        }
        return null;
    }

    public List<Tier> sucheNachName(String pName) {
        List<Tier> ergebnis = new List<Tier>();
        zwingerslots.toFirst();
        while (zwingerslots.hasAccess()) {
            Tier tier = zwingerslots.getContent();
            if (tier.getName().equals(pName)) {
                ergebnis.append(tier);
            }
            zwingerslots.next();
        }
        return ergebnis;
    }

    public List<Tier> sucheNachAlter(int pAlterInMonaten) {
        List<Tier> ergebnis = new List<Tier>();
        zwingerslots.toFirst();
        while (zwingerslots.hasAccess()) {
            Tier tier = zwingerslots.getContent();
            if (tier.getAlterInMonaten() == pAlterInMonaten) {
                ergebnis.append(tier);
            }
            zwingerslots.next();
        }
        return ergebnis;
    }

    public void meldeZuTierarztAn(Tier pTier) {
        if (pTier != null) {
            tierarztWarteschlange.enqueue(pTier);
        }
    }

    public Tier rufeNaechstesTierAuf() {
        if (tierarztWarteschlange.isEmpty()) {
            return null;
        }
        Tier naechstesTier = tierarztWarteschlange.front();
        tierarztWarteschlange.dequeue();
        behandlungsverlauf.push(naechstesTier);
        return naechstesTier;
    }

    public List<Tier> filtrereUngeimpfteTiere() {
        List<Tier> ergebnis = new List<Tier>();
        zwingerslots.toFirst();
        while (zwingerslots.hasAccess()) {
            Tier tier = zwingerslots.getContent();
            if (!tier.isGeimpft()) {
                ergebnis.append(tier);
            }
            zwingerslots.next();
        }
        return ergebnis;
    }

    public Tier letzteBehandlungRueckgaengig() {
        if (behandlungsverlauf.isEmpty()) {
            return null;
        }
        Tier tier = behandlungsverlauf.top();
        behandlungsverlauf.pop();
        tierarztWarteschlange.enqueue(tier);
        return tier;
    }

    public List<Tier> durchsucheVerlaufNachArt(Class<?> pTyp) {
        List<Tier> ergebnis = new List<Tier>();
        Stack<Tier> hilfsstapel = new Stack<Tier>();

        while (!behandlungsverlauf.isEmpty()) {
            Tier tier = behandlungsverlauf.top();
            behandlungsverlauf.pop();
            hilfsstapel.push(tier);
        }

        while (!hilfsstapel.isEmpty()) {
            Tier tier = hilfsstapel.top();
            hilfsstapel.pop();
            if (pTyp.isInstance(tier)) {
                ergebnis.append(tier);
            }
            behandlungsverlauf.push(tier);
        }
        return ergebnis;
    }

}
