use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "cmd")]
pub enum Befehl {
    #[serde(rename = "zustand")]
    Zustand,
    #[serde(rename = "aufnehmen")]
    Aufnehmen {
        name: String,
        alter: i32,
        geimpft: bool,
        gesundheit: i32,
    },
    #[serde(rename = "entlassen")]
    Entlassen { platz: usize },
    #[serde(rename = "tierarzt")]
    Tierarzt { platz: usize },
    #[serde(rename = "aufrufen")]
    Aufrufen,
    #[serde(rename = "rueckgaengig")]
    Rueckgaengig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerAntwort {
    pub ok: bool,
    pub meldung: String,
    pub zustand: StationZustand,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StationZustand {
    pub zwinger: Vec<ZwingerPlatz>,
    pub warteschlange: Vec<Tier>,
    pub verlauf: Vec<Tier>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ZwingerPlatz {
    pub platz: usize,
    pub tier: Option<Tier>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Tier {
    pub id: String,
    pub name: String,
    pub alter: i32,
    pub geimpft: bool,
    pub gesundheit: i32,
}
