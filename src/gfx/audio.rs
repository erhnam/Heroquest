//! Efectos de sonido sintetizados en memoria (sin assets externos) y mapeo
//! de eventos del motor a sonidos. El volumen y el silencio se guardan en
//! `settings.json`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound};

use crate::game::Event;

const SAMPLE_RATE: u32 = 22_050;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SoundKind {
    Move,
    Door,
    Attack,
    Trap,
    Spell,
    Gold,
    Victory,
    Defeat,
    Music,
}

struct GameAudio {
    sounds: HashMap<SoundKind, Sound>,
}

thread_local! {
    static AUDIO: RefCell<Option<GameAudio>> = const { RefCell::new(None) };
    static VOLUME: Cell<f32> = const { Cell::new(0.6) };
    static MUTED: Cell<bool> = const { Cell::new(false) };
    static MUSIC_ON: Cell<bool> = const { Cell::new(true) };
    static MUSIC_PLAYING: Cell<bool> = const { Cell::new(false) };
}

pub fn set_volume(volume: f32) {
    VOLUME.with(|cell| cell.set(volume.clamp(0.0, 1.0)));
    restart_music();
}

pub fn volume() -> f32 {
    VOLUME.with(Cell::get)
}

pub fn set_muted(muted: bool) {
    MUTED.with(|cell| cell.set(muted));
    restart_music();
}

pub fn muted() -> bool {
    MUTED.with(Cell::get)
}

pub fn set_music_enabled(enabled: bool) {
    MUSIC_ON.with(|cell| cell.set(enabled));
    restart_music();
}

pub fn music_enabled() -> bool {
    MUSIC_ON.with(Cell::get)
}

/// Carga los sonidos sintetizados. Si el backend de audio falla, el juego
/// sigue funcionando en silencio.
pub async fn init() {
    if !cfg!(feature = "audio") {
        return;
    }
    let mut sounds = HashMap::new();
    for (kind, samples) in [
        (SoundKind::Move, step_sound()),
        (SoundKind::Door, sweep(150.0, 70.0, 0.24, 0.15)),
        (SoundKind::Attack, attack_sound()),
        (SoundKind::Trap, sweep(620.0, 180.0, 0.28, 0.35)),
        (SoundKind::Spell, sweep(480.0, 1_200.0, 0.30, 0.05)),
        (SoundKind::Gold, sequence(&[880.0, 1_320.0], 0.09)),
        (
            SoundKind::Victory,
            sequence(&[523.25, 659.25, 783.99, 1_046.5], 0.12),
        ),
        (SoundKind::Defeat, sequence(&[392.0, 329.63, 261.63], 0.18)),
        (SoundKind::Music, music_loop()),
    ] {
        let bytes = wav_bytes(&samples);
        match load_sound_from_bytes(&bytes).await {
            Ok(sound) => {
                sounds.insert(kind, sound);
            }
            Err(error) => {
                eprintln!("Audio: no se pudo cargar {kind:?}: {error}");
            }
        }
    }
    AUDIO.with(|slot| {
        *slot.borrow_mut() = Some(GameAudio { sounds });
    });
    restart_music();
}

fn restart_music() {
    if !cfg!(feature = "audio") {
        return;
    }
    AUDIO.with(|slot| {
        let borrow = slot.borrow();
        let Some(audio) = borrow.as_ref() else {
            return;
        };
        let Some(sound) = audio.sounds.get(&SoundKind::Music) else {
            return;
        };
        if MUSIC_PLAYING.with(Cell::get) {
            stop_sound(sound);
            MUSIC_PLAYING.with(|cell| cell.set(false));
        }
        let volume = volume();
        if MUSIC_ON.with(Cell::get) && !muted() && volume > 0.0 {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: (volume * 0.18).clamp(0.0, 1.0),
                },
            );
            MUSIC_PLAYING.with(|cell| cell.set(true));
        }
    });
}

fn play(kind: SoundKind) {
    if !cfg!(feature = "audio") || muted() {
        return;
    }
    let volume = volume();
    if volume <= 0.0 {
        return;
    }
    AUDIO.with(|slot| {
        if let Some(audio) = slot.borrow().as_ref()
            && let Some(sound) = audio.sounds.get(&kind)
        {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    });
}

fn priority(kind: SoundKind) -> u8 {
    match kind {
        SoundKind::Victory | SoundKind::Defeat => 100,
        SoundKind::Trap => 80,
        SoundKind::Attack => 70,
        SoundKind::Door => 60,
        SoundKind::Spell => 55,
        SoundKind::Gold => 50,
        SoundKind::Move => 10,
        SoundKind::Music => 0,
    }
}

/// Reproduce como mucho un sonido por lote de eventos, eligiendo el de mayor
/// prioridad para no saturar cuando Zargon mueve a muchos monstruos.
pub fn play_events(events: &[Event]) {
    let mut selected: Option<SoundKind> = None;
    for event in events {
        let kind = match event {
            Event::Victory => SoundKind::Victory,
            Event::Defeat => SoundKind::Defeat,
            Event::TrapTriggered { .. }
            | Event::TrapDisarmFailed { .. }
            | Event::HazardDrawn { .. } => SoundKind::Trap,
            Event::AttackResolved { .. } => SoundKind::Attack,
            Event::DoorOpened { .. } => SoundKind::Door,
            Event::SpellCast { .. }
            | Event::WanderingMonster { .. }
            | Event::MonstersSummoned { .. }
            | Event::Teleported { .. } => SoundKind::Spell,
            Event::GoldFound { .. }
            | Event::PotionFound { .. }
            | Event::ScrollFound { .. }
            | Event::WeaponFound { .. }
            | Event::ArmorFound { .. }
            | Event::ArtifactFound { .. }
            | Event::ShopBought { .. } => SoundKind::Gold,
            Event::Moved { .. } | Event::MonsterMoved { .. } => SoundKind::Move,
            _ => continue,
        };
        if selected.is_none_or(|current| priority(kind) > priority(current)) {
            selected = Some(kind);
        }
    }
    if let Some(kind) = selected {
        play(kind);
    }
}

fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

fn sweep(start: f32, end: f32, duration: f32, noise: f32) -> Vec<f32> {
    let count = (duration * SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0_f32;
    let mut out = Vec::with_capacity(count);
    let mut rng = 0x1234_5678u32;
    for i in 0..count {
        let t = i as f32 / count.max(1) as f32;
        let freq = start + (end - start) * t;
        phase += freq / SAMPLE_RATE as f32;
        let envelope = (1.0 - t).powf(1.6);
        rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = (rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let wave = (phase * std::f32::consts::TAU).sin();
        out.push((wave * (1.0 - noise) + white * noise) * envelope * 0.35);
    }
    out
}

fn sequence(notes: &[f32], note_duration: f32) -> Vec<f32> {
    let mut out = Vec::new();
    for (index, note) in notes.iter().enumerate() {
        let duration = if index + 1 == notes.len() {
            note_duration * 1.8
        } else {
            note_duration
        };
        out.extend(sweep(*note, *note, duration, 0.0));
    }
    out
}

fn step_sound() -> Vec<f32> {
    let mut out = sweep(180.0, 120.0, 0.06, 0.65);
    out.extend(sweep(160.0, 110.0, 0.05, 0.55));
    out
}

fn attack_sound() -> Vec<f32> {
    let mut out = sweep(340.0, 120.0, 0.10, 0.55);
    out.extend(sweep(720.0, 240.0, 0.07, 0.30));
    out
}

/// Bucle de música de fondo: pad lento de cuatro acordes con una campana
/// tenue. Se sintetiza para no depender de assets externos.
fn music_loop() -> Vec<f32> {
    const DURATION: f32 = 8.0;
    const TAU: f32 = std::f32::consts::TAU;
    let chords = [
        [146.83, 174.61, 220.00], // Re menor
        [130.81, 164.81, 196.00], // Do mayor
        [110.00, 146.83, 174.61], // La menor
        [123.47, 155.56, 196.00], // Si bemol
    ];
    let count = (DURATION * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let t = i as f32 / SAMPLE_RATE as f32;
        let section = ((t / 2.0) as usize).min(chords.len() - 1);
        let local = t % 2.0;
        let fade = (local / 0.3).min(1.0) * ((2.0 - local) / 0.3).min(1.0);
        let mut sample = (TAU * 73.42 * t).sin() * 0.04;
        for frequency in chords[section] {
            sample += (TAU * frequency * t).sin() * 0.075;
        }
        if (0.4..1.2).contains(&local) {
            let bell_t = local - 0.4;
            let envelope = (1.0 - bell_t / 0.8).max(0.0);
            sample += (TAU * 587.33 * bell_t).sin() * 0.05 * envelope;
        }
        out.push(sample * fade);
    }
    out
}
