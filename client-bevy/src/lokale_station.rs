use std::collections::VecDeque;

use crate::protokoll::{Befehl, ServerAntwort, StationZustand, Tier, ZwingerPlatz};
use crate::szene::ANZAHL_ZWINGER;

/// Generische Liste analog zu `List.java` (Abitur-Datenstruktur).
#[derive(Debug, Clone, Default)]
pub struct AbiturList<T> {
    daten: Vec<T>,
}

impl<T> AbiturList<T> {
    pub fn neu() -> Self {
        Self { daten: Vec::new() }
    }

    pub fn append(&mut self, item: T) {
        self.daten.push(item);
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.daten.get(index)
    }

    pub fn remove_at(&mut self, index: usize) -> Option<T> {
        if index < self.daten.len() {
            Some(self.daten.remove(index))
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        self.daten.len()
    }
}

/// Generische Warteschlange (FIFO) analog zu `Queue.java`.
#[derive(Debug, Clone, Default)]
pub struct AbiturQueue<T> {
    daten: VecDeque<T>,
}

impl<T: Clone> AbiturQueue<T> {
    pub fn neu() -> Self {
        Self {
            daten: VecDeque::new(),
        }
    }

    pub fn enqueue(&mut self, item: T) {
        self.daten.push_back(item);
    }

    pub fn dequeue(&mut self) -> Option<T> {
        self.daten.pop_front()
    }

    pub fn is_empty(&self) -> bool {
        self.daten.is_empty()
    }

    pub fn as_vec(&self) -> Vec<T> {
        self.daten.iter().cloned().collect()
    }
}

/// Generischer Stapel (LIFO) analog zu `Stack.java`.
#[derive(Debug, Clone, Default)]
pub struct AbiturStack<T> {
    daten: Vec<T>,
}

impl<T: Clone> AbiturStack<T> {
    pub fn neu() -> Self {
        Self { daten: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.daten.push(item);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.daten.pop()
    }

    pub fn is_empty(&self) -> bool {
        self.daten.is_empty()
    }

    pub fn as_vec(&self) -> Vec<T> {
        self.daten.clone()
    }
}

/// Eingebaute Rust-Spiegelung von `Pflegestation.java`, damit `List`, `Queue` und `Stack`
/// auch direkt ohne laufenden Java-TCP-Server voll funktionsfaehig sind.
#[derive(Debug, Clone)]
pub struct LokalePflegestation {
    zwingerslots: AbiturList<Tier>,
    tierarzt_warteschlange: AbiturQueue<Tier>,
    behandlungsverlauf: AbiturStack<Tier>,
    naechste_id: u32,
}

impl Default for LokalePflegestation {
    fn default() -> Self {
        Self::mit_beispiel_tieren()
    }
}

impl LokalePflegestation {
    pub fn mit_beispiel_tieren() -> Self {
        let mut zwingerslots = AbiturList::neu();
        let t1 = Tier {
            id: "T-01".to_owned(),
            name: "Bello".to_owned(),
            alter: 24,
            geimpft: true,
            gesundheit: 9,
        };
        let t2 = Tier {
            id: "T-02".to_owned(),
            name: "Minki".to_owned(),
            alter: 14,
            geimpft: false,
            gesundheit: 7,
        };
        let t3 = Tier {
            id: "T-03".to_owned(),
            name: "Felix".to_owned(),
            alter: 36,
            geimpft: true,
            gesundheit: 8,
        };
        let t4 = Tier {
            id: "T-04".to_owned(),
            name: "Luna".to_owned(),
            alter: 8,
            geimpft: false,
            gesundheit: 6,
        };
        zwingerslots.append(t1.clone());
        zwingerslots.append(t2.clone());
        zwingerslots.append(t3);
        zwingerslots.append(t4.clone());

        let mut tierarzt_warteschlange = AbiturQueue::neu();
        tierarzt_warteschlange.enqueue(t2);
        tierarzt_warteschlange.enqueue(t4);

        let mut behandlungsverlauf = AbiturStack::neu();
        behandlungsverlauf.push(t1);

        Self {
            zwingerslots,
            tierarzt_warteschlange,
            behandlungsverlauf,
            naechste_id: 5,
        }
    }

    pub fn zustand(&self) -> StationZustand {
        let zwinger = (0..ANZAHL_ZWINGER)
            .map(|platz| ZwingerPlatz {
                platz,
                tier: self.zwingerslots.get(platz).cloned(),
            })
            .collect();
        StationZustand {
            zwinger,
            warteschlange: self.tierarzt_warteschlange.as_vec(),
            verlauf: self.behandlungsverlauf.as_vec(),
        }
    }

    pub fn verarbeite(&mut self, befehl: &Befehl) -> ServerAntwort {
        let (ok, meldung) = match befehl {
            Befehl::Zustand => (
                true,
                "Lokaler Modus (List / Queue / Stack aktiv – bereit fuer Java-Server)."
                    .to_owned(),
            ),
            Befehl::Aufnehmen {
                name,
                alter,
                geimpft,
                gesundheit,
            } => {
                if self.zwingerslots.len() >= ANZAHL_ZWINGER {
                    (false, format!("Alle {ANZAHL_ZWINGER} Zwinger sind voll!"))
                } else {
                    let id = format!("T-{:02}", self.naechste_id);
                    self.naechste_id += 1;
                    let tier = Tier {
                        id: id.clone(),
                        name: name.clone(),
                        alter: *alter,
                        geimpft: *geimpft,
                        gesundheit: *gesundheit,
                    };
                    self.zwingerslots.append(tier);
                    (true, format!("Neues Tier aufgenommen: {name} ({id})"))
                }
            }
            Befehl::Entlassen { platz } => match self.zwingerslots.remove_at(*platz) {
                Some(tier) => (
                    true,
                    format!(
                        "{} ({}) aus Zwinger {} entlassen.",
                        tier.name,
                        tier.id,
                        platz + 1
                    ),
                ),
                None => (false, format!("Platz {} ist leer.", platz + 1)),
            },
            Befehl::Tierarzt { platz } => match self.zwingerslots.get(*platz).cloned() {
                Some(tier) => {
                    self.tierarzt_warteschlange.enqueue(tier.clone());
                    (
                        true,
                        format!(
                            "{} ({}) in Tierarzt-Queue eingereiht.",
                            tier.name, tier.id
                        ),
                    )
                }
                None => (false, format!("Platz {} ist leer.", platz + 1)),
            },
            Befehl::Aufrufen => {
                if self.tierarzt_warteschlange.is_empty() {
                    (false, "Tierarzt-Warteschlange ist leer.".to_owned())
                } else if let Some(tier) = self.tierarzt_warteschlange.dequeue() {
                    self.behandlungsverlauf.push(tier.clone());
                    (
                        true,
                        format!(
                            "Naechstes Tier aufgerufen: {} ({}) -> Stack.",
                            tier.name, tier.id
                        ),
                    )
                } else {
                    (false, "Tierarzt-Warteschlange ist leer.".to_owned())
                }
            }
            Befehl::Rueckgaengig => {
                if self.behandlungsverlauf.is_empty() {
                    (false, "Behandlungsverlauf (Stack) ist leer.".to_owned())
                } else if let Some(tier) = self.behandlungsverlauf.pop() {
                    self.tierarzt_warteschlange.enqueue(tier.clone());
                    (
                        true,
                        format!(
                            "Rueckgaengig: {} ({}) zurueck in Queue.",
                            tier.name, tier.id
                        ),
                    )
                } else {
                    (false, "Behandlungsverlauf (Stack) ist leer.".to_owned())
                }
            }
        };

        ServerAntwort {
            ok,
            meldung,
            zustand: self.zustand(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lokale_station_list_queue_stack() {
        let mut st = LokalePflegestation::mit_beispiel_tieren();
        assert_eq!(
            st.zustand().zwinger.iter().filter(|z| z.tier.is_some()).count(),
            4
        );
        assert_eq!(st.zustand().warteschlange.len(), 2);
        assert_eq!(st.zustand().verlauf.len(), 1);

        // Aufnahme (List::append) -> Platz 5 (Index 4)
        let r_auf = st.verarbeite(&Befehl::Aufnehmen {
            name: "Waldi".to_owned(),
            alter: 18,
            geimpft: true,
            gesundheit: 10,
        });
        assert!(r_auf.ok);
        assert_eq!(r_auf.zustand.zwinger[4].tier.as_ref().unwrap().name, "Waldi");

        // Entlassen aus Platz 1 ("Minki") -> nachfolgende ruecken auf
        let r_ent = st.verarbeite(&Befehl::Entlassen { platz: 1 });
        assert!(r_ent.ok);
        assert_eq!(r_ent.zustand.zwinger[1].tier.as_ref().unwrap().name, "Felix");
        assert_eq!(r_ent.zustand.zwinger[3].tier.as_ref().unwrap().name, "Waldi");
        assert!(r_ent.zustand.zwinger[4].tier.is_none());

        // Tierarzt anmelden -> Queue::enqueue
        let r_ta = st.verarbeite(&Befehl::Tierarzt { platz: 3 });
        assert!(r_ta.ok);
        assert_eq!(r_ta.zustand.warteschlange.last().unwrap().name, "Waldi");

        // Aufrufen -> Queue::dequeue -> Stack::push
        let r_call = st.verarbeite(&Befehl::Aufrufen);
        assert!(r_call.ok);
        assert_eq!(r_call.zustand.verlauf.last().unwrap().name, "Minki");

        // Rueckgaengig -> Stack::pop -> Queue::enqueue
        let r_undo = st.verarbeite(&Befehl::Rueckgaengig);
        assert!(r_undo.ok);
        assert_eq!(r_undo.zustand.warteschlange.last().unwrap().name, "Minki");
    }
}
