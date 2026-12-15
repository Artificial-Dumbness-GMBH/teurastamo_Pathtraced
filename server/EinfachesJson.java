import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.Map;

/** Minimaler JSON-Parser und -Writer fuer das zeilenbasierte Serverprotokoll. */
public final class EinfachesJson {

    private EinfachesJson() {
    }

    public static String schreiben(Object wert) {
        StringBuilder text = new StringBuilder();
        schreibeWert(wert, text);
        return text.toString();
    }

    public static Object lesen(String text) {
        if (text == null) {
            throw new IllegalArgumentException("JSON-Text fehlt.");
        }
        Parser parser = new Parser(text);
        Object wert = parser.liesWert();
        parser.ueberspringeLeerzeichen();
        if (!parser.istEnde()) {
            throw parser.fehler("Unerwartete Zeichen nach dem JSON-Wert.");
        }
        return wert;
    }

    @SuppressWarnings("unchecked")
    public static Map<String, Object> alsObjekt(Object wert) {
        if (!(wert instanceof Map)) {
            throw new IllegalArgumentException("Ein JSON-Objekt wurde erwartet.");
        }
        return (Map<String, Object>) wert;
    }

    private static void schreibeWert(Object wert, StringBuilder text) {
        if (wert == null) {
            text.append("null");
        } else if (wert instanceof String) {
            schreibeText((String) wert, text);
        } else if (wert instanceof Boolean) {
            text.append(wert.toString());
        } else if (wert instanceof Number) {
            schreibeZahl((Number) wert, text);
        } else if (wert instanceof Map) {
            schreibeObjekt((Map<?, ?>) wert, text);
        } else if (wert instanceof Iterable) {
            schreibeArray((Iterable<?>) wert, text);
        } else {
            throw new IllegalArgumentException("Nicht als JSON darstellbar: " + wert.getClass().getName());
        }
    }

    private static void schreibeZahl(Number zahl, StringBuilder text) {
        if (zahl instanceof Double || zahl instanceof Float) {
            double wert = zahl.doubleValue();
            if (Double.isNaN(wert) || Double.isInfinite(wert)) {
                throw new IllegalArgumentException("NaN und Unendlich sind kein gueltiges JSON.");
            }
        }
        text.append(zahl.toString());
    }

    private static void schreibeObjekt(Map<?, ?> objekt, StringBuilder text) {
        text.append('{');
        boolean erstes = true;
        for (Map.Entry<?, ?> eintrag : objekt.entrySet()) {
            if (!(eintrag.getKey() instanceof String)) {
                throw new IllegalArgumentException("JSON-Objektschluessel muessen Text sein.");
            }
            if (!erstes) {
                text.append(',');
            }
            erstes = false;
            schreibeText((String) eintrag.getKey(), text);
            text.append(':');
            schreibeWert(eintrag.getValue(), text);
        }
        text.append('}');
    }

    private static void schreibeArray(Iterable<?> array, StringBuilder text) {
        text.append('[');
        boolean erstes = true;
        for (Object wert : array) {
            if (!erstes) {
                text.append(',');
            }
            erstes = false;
            schreibeWert(wert, text);
        }
        text.append(']');
    }

    private static void schreibeText(String wert, StringBuilder text) {
        text.append('"');
        for (int i = 0; i < wert.length(); i++) {
            char zeichen = wert.charAt(i);
            switch (zeichen) {
                case '"':
                    text.append("\\\"");
                    break;
                case '\\':
                    text.append("\\\\");
                    break;
                case '\b':
                    text.append("\\b");
                    break;
                case '\f':
                    text.append("\\f");
                    break;
                case '\n':
                    text.append("\\n");
                    break;
                case '\r':
                    text.append("\\r");
                    break;
                case '\t':
                    text.append("\\t");
                    break;
                default:
                    if (zeichen < 0x20) {
                        text.append(String.format("\\u%04x", (int) zeichen));
                    } else {
                        text.append(zeichen);
                    }
            }
        }
        text.append('"');
    }

    private static final class Parser {
        private final String text;
        private int position;

        private Parser(String text) {
            this.text = text;
            this.position = 0;
        }

        private Object liesWert() {
            ueberspringeLeerzeichen();
            if (istEnde()) {
                throw fehler("Ein JSON-Wert wurde erwartet.");
            }
            char zeichen = text.charAt(position);
            switch (zeichen) {
                case '{':
                    return liesObjekt();
                case '[':
                    return liesArray();
                case '"':
                    return liesText();
                case 't':
                    liesLiteral("true");
                    return Boolean.TRUE;
                case 'f':
                    liesLiteral("false");
                    return Boolean.FALSE;
                case 'n':
                    liesLiteral("null");
                    return null;
                default:
                    if (zeichen == '-' || istZiffer(zeichen)) {
                        return liesZahl();
                    }
                    throw fehler("Unerwartetes Zeichen: " + zeichen);
            }
        }

        private Map<String, Object> liesObjekt() {
            LinkedHashMap<String, Object> objekt = new LinkedHashMap<String, Object>();
            position++;
            ueberspringeLeerzeichen();
            if (liesZeichenFallsVorhanden('}')) {
                return objekt;
            }
            while (true) {
                ueberspringeLeerzeichen();
                if (istEnde() || text.charAt(position) != '"') {
                    throw fehler("Ein Textschluessel wurde erwartet.");
                }
                String schluessel = liesText();
                ueberspringeLeerzeichen();
                erwartetesZeichen(':');
                objekt.put(schluessel, liesWert());
                ueberspringeLeerzeichen();
                if (liesZeichenFallsVorhanden('}')) {
                    return objekt;
                }
                erwartetesZeichen(',');
            }
        }

        private ArrayList<Object> liesArray() {
            ArrayList<Object> array = new ArrayList<Object>();
            position++;
            ueberspringeLeerzeichen();
            if (liesZeichenFallsVorhanden(']')) {
                return array;
            }
            while (true) {
                array.add(liesWert());
                ueberspringeLeerzeichen();
                if (liesZeichenFallsVorhanden(']')) {
                    return array;
                }
                erwartetesZeichen(',');
            }
        }

        private String liesText() {
            erwartetesZeichen('"');
            StringBuilder wert = new StringBuilder();
            while (!istEnde()) {
                char zeichen = text.charAt(position++);
                if (zeichen == '"') {
                    return wert.toString();
                }
                if (zeichen == '\\') {
                    wert.append(liesEscape());
                } else {
                    if (zeichen < 0x20) {
                        throw fehler("Steuerzeichen muessen in JSON-Texten escaped werden.");
                    }
                    wert.append(zeichen);
                }
            }
            throw fehler("Nicht abgeschlossener JSON-Text.");
        }

        private char liesEscape() {
            if (istEnde()) {
                throw fehler("Nicht abgeschlossene Escape-Sequenz.");
            }
            char zeichen = text.charAt(position++);
            switch (zeichen) {
                case '"':
                case '\\':
                case '/':
                    return zeichen;
                case 'b':
                    return '\b';
                case 'f':
                    return '\f';
                case 'n':
                    return '\n';
                case 'r':
                    return '\r';
                case 't':
                    return '\t';
                case 'u':
                    return liesUnicode();
                default:
                    throw fehler("Unbekannte Escape-Sequenz: \\" + zeichen);
            }
        }

        private char liesUnicode() {
            if (position + 4 > text.length()) {
                throw fehler("Nicht abgeschlossene Unicode-Escape-Sequenz.");
            }
            int wert = 0;
            for (int i = 0; i < 4; i++) {
                char zeichen = text.charAt(position++);
                int ziffer = Character.digit(zeichen, 16);
                if (ziffer < 0) {
                    throw fehler("Ungueltige Unicode-Escape-Sequenz.");
                }
                wert = wert * 16 + ziffer;
            }
            return (char) wert;
        }

        private Number liesZahl() {
            int start = position;
            liesZeichenFallsVorhanden('-');
            if (liesZeichenFallsVorhanden('0')) {
                if (!istEnde() && istZiffer(text.charAt(position))) {
                    throw fehler("Fuehrende Nullen sind nicht erlaubt.");
                }
            } else {
                liesZiffern();
            }
            boolean kommazahl = false;
            if (liesZeichenFallsVorhanden('.')) {
                kommazahl = true;
                liesZiffern();
            }
            if (!istEnde() && (text.charAt(position) == 'e' || text.charAt(position) == 'E')) {
                kommazahl = true;
                position++;
                if (!istEnde() && (text.charAt(position) == '+' || text.charAt(position) == '-')) {
                    position++;
                }
                liesZiffern();
            }
            String zahl = text.substring(start, position);
            try {
                if (kommazahl) {
                    double wert = Double.parseDouble(zahl);
                    if (Double.isNaN(wert) || Double.isInfinite(wert)) {
                        throw fehler("Die Zahl ist nicht darstellbar.");
                    }
                    return Double.valueOf(wert);
                }
                return Long.valueOf(zahl);
            } catch (NumberFormatException ausnahme) {
                throw fehler("Ungueltige Zahl.");
            }
        }

        private void liesZiffern() {
            int start = position;
            while (!istEnde() && istZiffer(text.charAt(position))) {
                position++;
            }
            if (start == position) {
                throw fehler("Mindestens eine Ziffer wurde erwartet.");
            }
        }

        private void liesLiteral(String literal) {
            if (!text.regionMatches(position, literal, 0, literal.length())) {
                throw fehler("Ungueltiges JSON-Literal.");
            }
            position += literal.length();
        }

        private void erwartetesZeichen(char erwartet) {
            if (istEnde() || text.charAt(position) != erwartet) {
                throw fehler("Zeichen '" + erwartet + "' wurde erwartet.");
            }
            position++;
        }

        private boolean liesZeichenFallsVorhanden(char zeichen) {
            if (!istEnde() && text.charAt(position) == zeichen) {
                position++;
                return true;
            }
            return false;
        }

        private void ueberspringeLeerzeichen() {
            while (!istEnde()) {
                char zeichen = text.charAt(position);
                if (zeichen != ' ' && zeichen != '\n' && zeichen != '\r' && zeichen != '\t') {
                    return;
                }
                position++;
            }
        }

        private boolean istZiffer(char zeichen) {
            return zeichen >= '0' && zeichen <= '9';
        }

        private boolean istEnde() {
            return position >= text.length();
        }

        private IllegalArgumentException fehler(String meldung) {
            return new IllegalArgumentException(meldung + " Position: " + position);
        }
    }
}
