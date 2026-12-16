use std::{
    io::{self, BufRead, BufReader, Write},
    net::{SocketAddr, TcpStream},
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    lokale_station::LokalePflegestation,
    protokoll::{Befehl, ServerAntwort, StationZustand},
};

const SERVER_ADRESSE: &str = "127.0.0.1:4711";
const WIEDERVERBINDEN_NACH: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbindungsStatus {
    Lokal,
    Verbunden,
}

impl VerbindungsStatus {
    fn als_text(self) -> &'static str {
        match self {
            Self::Lokal => "Lokal (List / Queue / Stack)",
            Self::Verbunden => "Java-Server verbunden",
        }
    }
}

#[derive(Resource)]
pub struct NetzClient {
    befehle_tx: Sender<Befehl>,
    lokal_tx: Sender<ServerAntwort>,
    lokale_station: Arc<Mutex<LokalePflegestation>>,
    antworten_rx: Mutex<Receiver<ServerAntwort>>,
    status_rx: Mutex<Receiver<VerbindungsStatus>>,
    pub status: VerbindungsStatus,
    pub letzte_ok: bool,
    pub letzte_meldung: String,
    pub letzter_zustand: Option<StationZustand>,
    pub zustand_version: u64,
}

impl NetzClient {
    pub fn senden(&self, befehl: Befehl) -> Result<(), mpsc::SendError<Befehl>> {
        if self.status == VerbindungsStatus::Verbunden {
            self.befehle_tx.send(befehl)
        } else {
            if let Ok(mut st) = self.lokale_station.lock() {
                let antwort = st.verarbeite(&befehl);
                let _ = self.lokal_tx.send(antwort);
            }
            Ok(())
        }
    }
}

pub struct NetzPlugin;

impl Plugin for NetzPlugin {
    fn build(&self, app: &mut App) {
        let (befehle_tx, befehle_rx) = mpsc::channel();
        let (antworten_tx, antworten_rx) = mpsc::channel();
        let (status_tx, status_rx) = mpsc::channel();

        let mut start_station = LokalePflegestation::mit_beispiel_tieren();
        let init_antwort = start_station.verarbeite(&Befehl::Zustand);
        let lokale_station = Arc::new(Mutex::new(start_station));
        let lokal_tx = antworten_tx.clone();

        thread::spawn(move || netzschleife(befehle_rx, antworten_tx, status_tx));

        app.insert_resource(NetzClient {
            befehle_tx,
            lokal_tx,
            lokale_station,
            antworten_rx: Mutex::new(antworten_rx),
            status_rx: Mutex::new(status_rx),
            status: VerbindungsStatus::Lokal,
            letzte_ok: init_antwort.ok,
            letzte_meldung: init_antwort.meldung,
            letzter_zustand: Some(init_antwort.zustand),
            zustand_version: 1,
        })
        .add_systems(
            Update,
            (netz_aktualisieren, fenstertitel_aktualisieren).chain(),
        );
    }
}

fn netz_aktualisieren(mut netz: ResMut<NetzClient>) {
    let status_updates = {
        let empfaenger = netz.status_rx.lock().expect("Status-Mutex vergiftet");
        let mut updates = Vec::new();
        while let Ok(status) = empfaenger.try_recv() {
            updates.push(status);
        }
        updates
    };
    for status in status_updates {
        netz.status = status;
    }

    let antworten = {
        let empfaenger = netz.antworten_rx.lock().expect("Antwort-Mutex vergiftet");
        let mut antworten = Vec::new();
        while let Ok(antwort) = empfaenger.try_recv() {
            antworten.push(antwort);
        }
        antworten
    };
    for antwort in antworten {
        let belegte_plaetze = antwort
            .zustand
            .zwinger
            .iter()
            .filter(|platz| platz.tier.is_some())
            .map(|platz| platz.platz.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        info!(
            "Server (ok={}): {} (belegte Zwinger: [{}], {} wartend, {} im Verlauf)",
            antwort.ok,
            antwort.meldung,
            belegte_plaetze,
            antwort.zustand.warteschlange.len(),
            antwort.zustand.verlauf.len()
        );
        netz.letzte_ok = antwort.ok;
        netz.letzte_meldung = antwort.meldung;
        netz.letzter_zustand = Some(antwort.zustand);
        netz.zustand_version = netz.zustand_version.wrapping_add(1);
    }
}

fn fenstertitel_aktualisieren(
    netz: Res<NetzClient>,
    mut fenster: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !netz.is_changed() {
        return;
    }
    for mut window in &mut fenster {
        window.title = format!("TierheimPlus – {}", netz.status.als_text());
    }
}

fn netzschleife(
    befehle_rx: Receiver<Befehl>,
    antworten_tx: Sender<ServerAntwort>,
    status_tx: Sender<VerbindungsStatus>,
) {
    let adresse: SocketAddr = SERVER_ADRESSE
        .parse()
        .expect("Die feste Serveradresse muss gueltig sein");

    loop {
        match TcpStream::connect_timeout(&adresse, Duration::from_millis(450)) {
            Ok(stream) => {
                let _ = status_tx.send(VerbindungsStatus::Verbunden);
                info!("Mit Java-Server {} verbunden", SERVER_ADRESSE);
                if let Err(fehler) = verbindung_bearbeiten(stream, &befehle_rx, &antworten_tx) {
                    warn!("Netzwerkverbindung beendet: {}", fehler);
                }
                let _ = status_tx.send(VerbindungsStatus::Lokal);
            }
            Err(fehler) => {
                let _ = status_tx.send(VerbindungsStatus::Lokal);
                debug!("Java-Server nicht aktiv (nutze lokale Station): {}", fehler);
            }
        }
        thread::sleep(WIEDERVERBINDEN_NACH);
    }
}

fn verbindung_bearbeiten(
    stream: TcpStream,
    befehle_rx: &Receiver<Befehl>,
    antworten_tx: &Sender<ServerAntwort>,
) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(Duration::from_millis(100)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;

    let mut eingabe = BufReader::new(stream.try_clone()?);
    let mut ausgabe = stream;
    schreibe_befehl(&mut ausgabe, &Befehl::Zustand)?;
    let mut zeile = String::new();

    loop {
        while let Ok(befehl) = befehle_rx.try_recv() {
            schreibe_befehl(&mut ausgabe, &befehl)?;
        }

        zeile.clear();
        match eingabe.read_line(&mut zeile) {
            Ok(0) => return Ok(()),
            Ok(_) => match serde_json::from_str::<ServerAntwort>(&zeile) {
                Ok(antwort) => {
                    if antworten_tx.send(antwort).is_err() {
                        return Ok(());
                    }
                }
                Err(fehler) => warn!("Ungueltige Serverantwort: {}", fehler),
            },
            Err(fehler)
                if fehler.kind() == io::ErrorKind::WouldBlock
                    || fehler.kind() == io::ErrorKind::TimedOut => {}
            Err(fehler) => return Err(fehler),
        }
    }
}

fn schreibe_befehl(ausgabe: &mut TcpStream, befehl: &Befehl) -> io::Result<()> {
    let json = serde_json::to_string(befehl).map_err(io::Error::other)?;
    ausgabe.write_all(json.as_bytes())?;
    ausgabe.write_all(b"\n")?;
    ausgabe.flush()
}
