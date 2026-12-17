use std::{
    fs,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        Arc,
    },
};

use bevy::prelude::*;

use crate::{
    animationen::{PatrickKapustochka, SchlagFeedback},
    extras::Az5Zustand,
    interaktion::InteraktionsStatus,
    steuerung::{SpielKamera, SpielerZustand},
};

const AUDIO_SR: u32 = 22_050;
const EINBETT_PATRICK_WAV: &[u8] = include_bytes!("../assets/sounds/patrick_kapustochka.wav");

#[derive(Resource)]
pub struct AudioStatus {
    pub stumm: bool,
    pub custom_wav: bool,
}

#[derive(Resource)]
struct AudioSteuerung {
    patrick_gain_l: AtomicU32,
    patrick_gain_r: AtomicU32,
    bonk_trigger: AtomicU32,
    schritt_trigger: AtomicU32,
    chime_trigger: AtomicU32,
    az5_trigger: AtomicU32,
    stumm: AtomicBool,
    _beenden: Option<Arc<AtomicBool>>,
}

impl AudioSteuerung {
    fn setze_patrick_gain(&self, links: f32, rechts: f32) {
        self.patrick_gain_l
            .store(links.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.patrick_gain_r
            .store(rechts.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    fn lese_patrick_gain(&self) -> (f32, f32) {
        let l = f32::from_bits(self.patrick_gain_l.load(Ordering::Relaxed));
        let r = f32::from_bits(self.patrick_gain_r.load(Ordering::Relaxed));
        (l, r)
    }
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        let (patrick_samples, custom_wav) = lade_patrick_samples();
        let bonk_samples = erzeuge_bonk_sfx();
        let schritt_samples = erzeuge_schritt_sfx();
        let chime_samples = erzeuge_chime_sfx();
        let az5_samples = erzeuge_az5_sfx();

        let beenden = Arc::new(AtomicBool::new(false));
        let steuerung = Arc::new(AudioSteuerung {
            patrick_gain_l: AtomicU32::new(0.0_f32.to_bits()),
            patrick_gain_r: AtomicU32::new(0.0_f32.to_bits()),
            bonk_trigger: AtomicU32::new(0),
            schritt_trigger: AtomicU32::new(0),
            chime_trigger: AtomicU32::new(0),
            az5_trigger: AtomicU32::new(0),
            stumm: AtomicBool::new(false),
            _beenden: Some(beenden.clone()),
        });

        #[cfg(target_os = "windows")]
        starte_winmm_audio_thread(
            patrick_samples,
            bonk_samples,
            schritt_samples,
            chime_samples,
            az5_samples,
            steuerung.clone(),
            beenden,
        );

        #[cfg(not(target_os = "windows"))]
        let _ = (
            patrick_samples,
            bonk_samples,
            schritt_samples,
            chime_samples,
            az5_samples,
            beenden,
        );

        app.insert_resource(AudioStatus {
            stumm: false,
            custom_wav,
        })
        .insert_resource(AudioResource(steuerung))
        .add_systems(Update, audio_aktualisieren);
    }
}

#[derive(Resource)]
struct AudioResource(Arc<AudioSteuerung>);

fn audio_aktualisieren(
    tasten: Res<ButtonInput<KeyCode>>,
    feedback: Res<SchlagFeedback>,
    interaktion: Res<InteraktionsStatus>,
    az5: Res<Az5Zustand>,
    spieler: Res<SpielerZustand>,
    kamera: Query<&Transform, With<SpielKamera>>,
    patrick: Query<&Transform, With<PatrickKapustochka>>,
    mut status: ResMut<AudioStatus>,
    audio: Res<AudioResource>,
    mut letzter_bonk: Local<u32>,
    mut letzter_schritt: Local<u32>,
    mut letzter_chime: Local<u32>,
    mut letzter_az5: Local<u32>,
) {
    if tasten.just_pressed(KeyCode::KeyM) {
        status.stumm = !status.stumm;
        audio.0.stumm.store(status.stumm, Ordering::Relaxed);
    }

    if feedback.bonk_zaehler != *letzter_bonk {
        *letzter_bonk = feedback.bonk_zaehler;
        audio.0.bonk_trigger.fetch_add(1, Ordering::Relaxed);
    }
    if spieler.schritt_zaehler != *letzter_schritt {
        *letzter_schritt = spieler.schritt_zaehler;
        audio.0.schritt_trigger.fetch_add(1, Ordering::Relaxed);
    }
    if interaktion.chime_zaehler != *letzter_chime {
        *letzter_chime = interaktion.chime_zaehler;
        audio.0.chime_trigger.fetch_add(1, Ordering::Relaxed);
    }
    if az5.alarm_zaehler != *letzter_az5 {
        *letzter_az5 = az5.alarm_zaehler;
        audio.0.az5_trigger.fetch_add(1, Ordering::Relaxed);
    }

    if let (Ok(cam_tf), Ok(pat_tf)) = (kamera.single(), patrick.single()) {
        let delta = pat_tf.translation + Vec3::Y * 0.5 - cam_tf.translation;
        let dist = delta.length();
        // Hoerbar im ganzen Hof (bis 28 m), besonders laut in Patricks Naehe
        let dist_gain = if dist >= 28.0 {
            0.0
        } else {
            let norm = (1.0 - (dist - 2.5).max(0.0) / 25.5).clamp(0.0, 1.0);
            norm * norm * 0.85
        };

        let cam_right = cam_tf.rotation * Vec3::X;
        let pan = if dist > 1e-3 {
            (delta / dist).dot(cam_right).clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let gain_l = dist_gain * ((1.0 - pan * 0.72) * 0.5 + 0.5).clamp(0.25, 1.15);
        let gain_r = dist_gain * ((1.0 + pan * 0.72) * 0.5 + 0.5).clamp(0.25, 1.15);
        audio.0.setze_patrick_gain(gain_l, gain_r);
    }
}

fn lade_patrick_samples() -> (Arc<Vec<f32>>, bool) {
    for pfad in ["sounds/patrick.wav", "patrick.wav"] {
        if let Ok(bytes) = fs::read(pfad) {
            if let Some(samples) = dekodiere_wav_zu_22050_mono(&bytes) {
                info!("Benutzerdefinierter Patrick-Sound geladen: {pfad} ({} Samples)", samples.len());
                return (Arc::new(samples), true);
            }
        }
    }
    if let Ok(bytes) = fs::read("sounds/patrick_kapustochka.wav") {
        if let Some(samples) = dekodiere_wav_zu_22050_mono(&bytes) {
            return (Arc::new(samples), false);
        }
    }
    let samples = dekodiere_wav_zu_22050_mono(EINBETT_PATRICK_WAV).unwrap_or_else(|| vec![0.0; 1024]);
    (Arc::new(samples), false)
}

pub fn dekodiere_wav_zu_22050_mono(bytes: &[u8]) -> Option<Vec<f32>> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }

    let mut pos = 12_usize;
    let mut channels = 1_u16;
    let mut sample_rate = AUDIO_SR;
    let mut bits_per_sample = 16_u16;
    let mut fmt_gefunden = false;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        let payload_start = pos + 8;
        let payload_end = payload_start.saturating_add(size).min(bytes.len());

        if id == b"fmt " && payload_end - payload_start >= 16 {
            let p = &bytes[payload_start..payload_end];
            let audio_format = u16::from_le_bytes([p[0], p[1]]);
            if audio_format != 1 {
                return None;
            }
            channels = u16::from_le_bytes([p[2], p[3]]).max(1);
            sample_rate = u32::from_le_bytes([p[4], p[5], p[6], p[7]]).max(4_000);
            bits_per_sample = u16::from_le_bytes([p[14], p[15]]);
            fmt_gefunden = true;
        } else if id == b"data" {
            data_slice = Some(&bytes[payload_start..payload_end]);
        }

        pos = payload_start.saturating_add(size + (size & 1));
    }

    if !fmt_gefunden {
        return None;
    }
    let raw = data_slice?;

    let mono: Vec<f32> = match bits_per_sample {
        16 => {
            let frame_bytes = (channels as usize) * 2;
            let frames = raw.len() / frame_bytes;
            let mut out = Vec::with_capacity(frames);
            for f in 0..frames {
                let mut sum = 0.0_f32;
                for c in 0..(channels as usize) {
                    let off = f * frame_bytes + c * 2;
                    let s = i16::from_le_bytes([raw[off], raw[off + 1]]) as f32 / 32768.0;
                    sum += s;
                }
                out.push(sum / channels as f32);
            }
            out
        }
        8 => {
            let frame_bytes = channels as usize;
            let frames = raw.len() / frame_bytes;
            let mut out = Vec::with_capacity(frames);
            for f in 0..frames {
                let mut sum = 0.0_f32;
                for c in 0..(channels as usize) {
                    let off = f * frame_bytes + c;
                    let s = (raw[off] as f32 - 128.0) / 128.0;
                    sum += s;
                }
                out.push(sum / channels as f32);
            }
            out
        }
        _ => return None,
    };

    if mono.is_empty() {
        return None;
    }
    if sample_rate == AUDIO_SR {
        return Some(mono);
    }

    let out_len = ((mono.len() as f64) * (AUDIO_SR as f64) / (sample_rate as f64)).round() as usize;
    let out_len = out_len.max(1);
    let ratio = (mono.len() as f64) / (out_len as f64);
    let mut resampled = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = (i as f64) * ratio;
        let i0 = (src.floor() as usize).min(mono.len() - 1);
        let i1 = (i0 + 1).min(mono.len() - 1);
        let frac = (src - i0 as f64) as f32;
        resampled.push(mono[i0] * (1.0 - frac) + mono[i1] * frac);
    }
    Some(resampled)
}

fn erzeuge_bonk_sfx() -> Arc<Vec<f32>> {
    // 0.26 s komischer Cartoon-*BONK!* (hohler Schlag + tiefer Pitch-Drop + kurzer Hall)
    let len = (AUDIO_SR as f32 * 0.26) as usize;
    let mut out = Vec::with_capacity(len);
    let mut phase = 0.0_f32;
    for i in 0..len {
        let t = i as f32 / AUDIO_SR as f32;
        let freq = 420.0 * (-t * 14.0).exp() + 115.0;
        phase += 2.0 * std::f32::consts::PI * freq / AUDIO_SR as f32;
        let env = (-t * 16.0).exp();
        let knock = phase.sin() * 0.65 + (phase * 1.9).sin() * 0.25;
        let slap = if t < 0.018 {
            ((i as f32 * 13.7).sin()) * (1.0 - t / 0.018) * 0.45
        } else {
            0.0
        };
        out.push(((knock + slap) * env * 0.85).clamp(-0.95, 0.95));
    }
    Arc::new(out)
}

fn erzeuge_schritt_sfx() -> Arc<Vec<f32>> {
    // 0.08 s dezenter Schritt-Sound (gedaempfter Bodenkontakt)
    let len = (AUDIO_SR as f32 * 0.08) as usize;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 / AUDIO_SR as f32;
        let env = (-t * 48.0).exp();
        let thump = (2.0 * std::f32::consts::PI * 95.0 * t).sin() * 0.55;
        let grit = ((i as f32 * 27.3).sin() + (i as f32 * 41.1).cos()) * 0.22;
        out.push(((thump + grit) * env * 0.32).clamp(-0.6, 0.6));
    }
    Arc::new(out)
}

fn erzeuge_chime_sfx() -> Arc<Vec<f32>> {
    // 0.18 s freundlicher Zweiklang fuer Interaktionen & Streicheln
    let len = (AUDIO_SR as f32 * 0.18) as usize;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 / AUDIO_SR as f32;
        let env = (-t * 16.0).exp();
        let f1 = (2.0 * std::f32::consts::PI * 587.33 * t).sin();
        let f2 = if t > 0.055 {
            (2.0 * std::f32::consts::PI * 880.0 * (t - 0.055)).sin() * 0.85
        } else {
            0.0
        };
        out.push(((f1 + f2) * 0.28 * env).clamp(-0.6, 0.6));
    }
    Arc::new(out)
}

fn erzeuge_az5_sfx() -> Arc<Vec<f32>> {
    // 7.0 s AZ-5 Reaktor-Not-Aus: Tiefer Klaxon-Sirenenpuls + Geiger-Knacken + Cherenkov-Brummen
    let len = (AUDIO_SR as f32 * 7.0) as usize;
    let mut out = Vec::with_capacity(len);
    let mut seed: u32 = 0x5A35_1986;
    for i in 0..len {
        let t = i as f32 / AUDIO_SR as f32;
        let klaxon_cycle = (t * 1.45) % 1.0;
        let klaxon_on = if klaxon_cycle < 0.55 && t < 5.2 { 1.0 } else { 0.0 };
        let klaxon_freq = 440.0 + (klaxon_cycle * 6.0).sin() * 48.0;
        let klaxon = ((2.0 * std::f32::consts::PI * klaxon_freq * t).sin() * 0.65
            + (2.0 * std::f32::consts::PI * (klaxon_freq * 1.5) * t).sin() * 0.25)
            * klaxon_on
            * 0.34;

        // Cherenkov Sub-Bass-Brummen ab t = 2.8 s
        let surge_env = ((t - 2.6) * 1.4).clamp(0.0, 1.0) * (1.0 - ((t - 5.8).max(0.0) / 1.2)).clamp(0.0, 1.0);
        let sub = (2.0 * std::f32::consts::PI * 58.0 * t).sin() * 0.38
            + (2.0 * std::f32::consts::PI * 116.0 * t).sin() * 0.16;

        // Geigerzaehler-Impulse (haeufiger waehrend des Peaks)
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let rnd = (seed >> 16) as f32 / 65535.0;
        let rate = if t > 2.8 { 0.032 } else { 0.009 };
        let click = if rnd < rate { 0.48 } else { 0.0 };

        let env = (1.0 - ((t - 6.3).max(0.0) / 0.7)).clamp(0.0, 1.0);
        out.push(((klaxon + sub * surge_env + click) * env).clamp(-0.92, 0.92));
    }
    Arc::new(out)
}

#[cfg(target_os = "windows")]
fn starte_winmm_audio_thread(
    patrick: Arc<Vec<f32>>,
    bonk: Arc<Vec<f32>>,
    schritt: Arc<Vec<f32>>,
    chime: Arc<Vec<f32>>,
    az5_sfx: Arc<Vec<f32>>,
    steuerung: Arc<AudioSteuerung>,
    beenden: Arc<AtomicBool>,
) {
    use std::ptr;

    #[repr(C)]
    struct WaveFormatEx {
        w_format_tag: u16,
        n_channels: u16,
        n_samples_per_sec: u32,
        n_avg_bytes_per_sec: u32,
        n_block_align: u16,
        w_bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        lp_data: *mut i16,
        dw_buffer_length: u32,
        dw_bytes_recorded: u32,
        dw_user: usize,
        dw_flags: u32,
        dw_loops: u32,
        lp_next: *mut WaveHdr,
        reserved: usize,
    }

    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(
            phwo: *mut isize,
            u_device_id: u32,
            pwfx: *const WaveFormatEx,
            dw_callback: usize,
            dw_instance: usize,
            fdw_open: u32,
        ) -> u32;
        fn waveOutPrepareHeader(hwo: isize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutWrite(hwo: isize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutUnprepareHeader(hwo: isize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutClose(hwo: isize) -> u32;
    }

    const WAVE_MAPPER: u32 = u32::MAX;
    const WHDR_DONE: u32 = 0x0000_0001;
    const FRAMES: usize = 1024;
    const BUF_COUNT: usize = 3;

    std::thread::spawn(move || {
        let wfx = WaveFormatEx {
            w_format_tag: 1,
            n_channels: 2,
            n_samples_per_sec: AUDIO_SR,
            n_avg_bytes_per_sec: AUDIO_SR * 4,
            n_block_align: 4,
            w_bits_per_sample: 16,
            cb_size: 0,
        };
        let mut hwo: isize = 0;
        let rc = unsafe { waveOutOpen(&mut hwo, WAVE_MAPPER, &wfx, 0, 0, 0) };
        if rc != 0 || hwo == 0 {
            warn!("Windows Audio (winmm) nicht verfuegbar (Code {rc}) – stumm.");
            return;
        }
        info!("Patrick-Kapustochka & *BONK!* 3D-Audio aktiv (winmm 22050 Hz Stereo).");

        let mut buffers: Vec<Vec<i16>> = (0..BUF_COUNT).map(|_| vec![0_i16; FRAMES * 2]).collect();
        let mut hdrs: Vec<WaveHdr> = buffers
            .iter_mut()
            .map(|b| WaveHdr {
                lp_data: b.as_mut_ptr(),
                dw_buffer_length: (FRAMES * 4) as u32,
                dw_bytes_recorded: 0,
                dw_user: 0,
                dw_flags: 0,
                dw_loops: 0,
                lp_next: ptr::null_mut(),
                reserved: 0,
            })
            .collect();

        let mut pat_idx: usize = 0;
        let mut bonk_pos: Option<usize> = None;
        let mut schritt_pos: Option<usize> = None;
        let mut chime_pos: Option<usize> = None;
        let mut az5_pos: Option<usize> = None;
        let mut bekannter_bonk: u32 = steuerung.bonk_trigger.load(Ordering::Relaxed);
        let mut bekannter_schritt: u32 = steuerung.schritt_trigger.load(Ordering::Relaxed);
        let mut bekannter_chime: u32 = steuerung.chime_trigger.load(Ordering::Relaxed);
        let mut bekannter_az5: u32 = steuerung.az5_trigger.load(Ordering::Relaxed);

        let fuelle_buffer = |dst: &mut [i16],
                             pat_idx: &mut usize,
                             bonk_pos: &mut Option<usize>,
                             schritt_pos: &mut Option<usize>,
                             chime_pos: &mut Option<usize>,
                             az5_pos: &mut Option<usize>,
                             bekannter_bonk: &mut u32,
                             bekannter_schritt: &mut u32,
                             bekannter_chime: &mut u32,
                             bekannter_az5: &mut u32| {
            let stumm = steuerung.stumm.load(Ordering::Relaxed);
            let cur_bonk = steuerung.bonk_trigger.load(Ordering::Relaxed);
            if cur_bonk != *bekannter_bonk {
                *bekannter_bonk = cur_bonk;
                *bonk_pos = Some(0);
            }
            let cur_schritt = steuerung.schritt_trigger.load(Ordering::Relaxed);
            if cur_schritt != *bekannter_schritt {
                *bekannter_schritt = cur_schritt;
                *schritt_pos = Some(0);
            }
            let cur_chime = steuerung.chime_trigger.load(Ordering::Relaxed);
            if cur_chime != *bekannter_chime {
                *bekannter_chime = cur_chime;
                *chime_pos = Some(0);
            }
            let cur_az5 = steuerung.az5_trigger.load(Ordering::Relaxed);
            if cur_az5 != *bekannter_az5 {
                *bekannter_az5 = cur_az5;
                *az5_pos = Some(0);
            }
            let (gl, gr) = if stumm {
                (0.0, 0.0)
            } else {
                steuerung.lese_patrick_gain()
            };

            let step_sample = |pos: &mut Option<usize>, buf: &[f32], gain: f32| -> f32 {
                if let Some(p) = *pos {
                    let v = if stumm { 0.0 } else { buf[p] * gain };
                    if p + 1 >= buf.len() {
                        *pos = None;
                    } else {
                        *pos = Some(p + 1);
                    }
                    v
                } else {
                    0.0
                }
            };

            for f in 0..FRAMES {
                let p = if patrick.is_empty() {
                    0.0
                } else {
                    let s = patrick[*pat_idx];
                    *pat_idx = (*pat_idx + 1) % patrick.len();
                    s
                };
                let b = step_sample(bonk_pos, &bonk, 0.78);
                let stp = step_sample(schritt_pos, &schritt, 0.55);
                let chm = step_sample(chime_pos, &chime, 0.65);
                let az = step_sample(az5_pos, &az5_sfx, 0.72);
                let sfx = b + stp + chm + az;
                let l = ((p * gl + sfx) * 32000.0).clamp(-32767.0, 32767.0) as i16;
                let r = ((p * gr + sfx) * 32000.0).clamp(-32767.0, 32767.0) as i16;
                dst[f * 2] = l;
                dst[f * 2 + 1] = r;
            }
        };

        let hdr_size = std::mem::size_of::<WaveHdr>() as u32;
        for i in 0..BUF_COUNT {
            fuelle_buffer(
                &mut buffers[i],
                &mut pat_idx,
                &mut bonk_pos,
                &mut schritt_pos,
                &mut chime_pos,
                &mut az5_pos,
                &mut bekannter_bonk,
                &mut bekannter_schritt,
                &mut bekannter_chime,
                &mut bekannter_az5,
            );
            unsafe {
                waveOutPrepareHeader(hwo, &mut hdrs[i], hdr_size);
                waveOutWrite(hwo, &mut hdrs[i], hdr_size);
            }
        }

        while !beenden.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(12));
            for i in 0..BUF_COUNT {
                if (hdrs[i].dw_flags & WHDR_DONE) != 0 {
                    unsafe {
                        waveOutUnprepareHeader(hwo, &mut hdrs[i], hdr_size);
                    }
                    fuelle_buffer(
                        &mut buffers[i],
                        &mut pat_idx,
                        &mut bonk_pos,
                        &mut schritt_pos,
                        &mut chime_pos,
                        &mut az5_pos,
                        &mut bekannter_bonk,
                        &mut bekannter_schritt,
                        &mut bekannter_chime,
                        &mut bekannter_az5,
                    );
                    hdrs[i].dw_flags = 0;
                    unsafe {
                        waveOutPrepareHeader(hwo, &mut hdrs[i], hdr_size);
                        waveOutWrite(hwo, &mut hdrs[i], hdr_size);
                    }
                }
            }
        }

        for i in 0..BUF_COUNT {
            unsafe {
                waveOutUnprepareHeader(hwo, &mut hdrs[i], hdr_size);
            }
        }
        unsafe {
            waveOutClose(hwo);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eingebettete_patrick_wav_gueltig() {
        let samples = dekodiere_wav_zu_22050_mono(EINBETT_PATRICK_WAV)
            .expect("eingebettete Patrick WAV muss gueltig sein");
        assert!(samples.len() > AUDIO_SR as usize * 5);
        let peak = samples.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
        assert!(peak > 0.25, "WAV darf nicht stumm sein (peak={peak})");
    }
}
