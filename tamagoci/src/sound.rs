//! Zvuky: celý zvukový doprovod se generuje v kódu (pípání ve stylu původní hračky),
//! takže nejsou potřeba žádné zvukové soubory. Přehrává se přes `rodio`;
//! když není k dispozici zvukové zařízení, hra jede dál beze zvuku.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::num::NonZero;

pub const RATE: u32 = 44_100;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sfx {
    Click,
    Hatch,
    Evolve,
    Call,
    DiscCall,
    Munch,
    Snack,
    Refuse,
    Happy,
    Squeak,
    Medicine,
    Cured,
    Sick,
    Poop,
    Clean,
    LightOn,
    LightOff,
    Sleep,
    Wake,
    Death,
    Right,
    Wrong,
    Win,
    Lose,
}

impl Sfx {
    pub const ALL: [Sfx; 24] = [
        Sfx::Click, Sfx::Hatch, Sfx::Evolve, Sfx::Call, Sfx::DiscCall, Sfx::Munch, Sfx::Snack, Sfx::Refuse,
        Sfx::Happy, Sfx::Squeak, Sfx::Medicine, Sfx::Cured, Sfx::Sick, Sfx::Poop, Sfx::Clean, Sfx::LightOn,
        Sfx::LightOff, Sfx::Sleep, Sfx::Wake, Sfx::Death, Sfx::Right, Sfx::Wrong, Sfx::Win, Sfx::Lose,
    ];
}

#[derive(Clone, Copy)]
enum Wave {
    Square(f32), // střída
    Tri,
    Sine,
    Noise,
}

/// Jeden tón: frekvence od–do (klouzavě), délka, vlna, hlasitost. Frekvence 0 = pauza.
#[derive(Clone, Copy)]
struct Note {
    f0: f32,
    f1: f32,
    dur: f32,
    wave: Wave,
    vol: f32,
}

const fn n(f: f32, dur: f32, wave: Wave, vol: f32) -> Note {
    Note { f0: f, f1: f, dur, wave, vol }
}
const fn slide(f0: f32, f1: f32, dur: f32, wave: Wave, vol: f32) -> Note {
    Note { f0, f1, dur, wave, vol }
}
const fn rest(dur: f32) -> Note {
    Note { f0: 0.0, f1: 0.0, dur, wave: Wave::Sine, vol: 0.0 }
}

const SQ: Wave = Wave::Square(0.5);
const SQ25: Wave = Wave::Square(0.25);

// noty
const C5: f32 = 523.25;
const D5: f32 = 587.33;
const E5: f32 = 659.25;
const F5: f32 = 698.46;
const G5: f32 = 783.99;
const A5: f32 = 880.0;
const C6: f32 = 1046.5;
const E6: f32 = 1318.5;
const G4: f32 = 392.0;
const A4: f32 = 440.0;
const C4: f32 = 261.63;
const E4: f32 = 329.63;

fn notes(s: Sfx) -> Vec<Note> {
    match s {
        Sfx::Click => vec![n(1400.0, 0.035, SQ, 0.5)],
        Sfx::Hatch => vec![
            n(C5, 0.07, SQ, 0.6), n(E5, 0.07, SQ, 0.6), n(G5, 0.07, SQ, 0.6), n(C6, 0.07, SQ, 0.6),
            n(G5, 0.07, SQ, 0.6), n(C6, 0.07, SQ, 0.6), n(E6, 0.26, SQ25, 0.6),
        ],
        Sfx::Evolve => vec![
            n(C5, 0.11, SQ, 0.55), n(C5, 0.11, SQ, 0.55), n(C5, 0.11, SQ, 0.55), n(G5, 0.2, SQ, 0.6),
            n(E5, 0.1, SQ, 0.55), n(G5, 0.1, SQ, 0.55), n(C6, 0.45, SQ25, 0.65),
        ],
        Sfx::Call => vec![n(1760.0, 0.09, SQ, 0.55), rest(0.06), n(1760.0, 0.09, SQ, 0.55), rest(0.06), n(1760.0, 0.09, SQ, 0.55)],
        Sfx::DiscCall => vec![n(1250.0, 0.1, SQ25, 0.55), n(900.0, 0.1, SQ25, 0.55), n(1250.0, 0.1, SQ25, 0.55), n(900.0, 0.1, SQ25, 0.55)],
        Sfx::Munch => vec![
            slide(260.0, 170.0, 0.07, Wave::Noise, 0.55), rest(0.05),
            slide(260.0, 170.0, 0.07, Wave::Noise, 0.55), rest(0.05),
            slide(240.0, 150.0, 0.08, Wave::Noise, 0.5),
        ],
        Sfx::Snack => vec![n(G5, 0.06, SQ, 0.5), n(C6, 0.06, SQ, 0.5), slide(1500.0, 700.0, 0.12, Wave::Tri, 0.6), slide(300.0, 180.0, 0.07, Wave::Noise, 0.45)],
        Sfx::Refuse => vec![n(150.0, 0.12, SQ, 0.55), rest(0.05), n(150.0, 0.12, SQ, 0.55), rest(0.05), n(120.0, 0.2, SQ, 0.55)],
        Sfx::Happy => vec![n(C5, 0.08, SQ, 0.5), n(E5, 0.08, SQ, 0.5), n(G5, 0.08, SQ, 0.5), n(E5, 0.08, SQ, 0.5), n(G5, 0.08, SQ, 0.5), n(C6, 0.2, SQ25, 0.55)],
        Sfx::Squeak => vec![slide(900.0, 1700.0, 0.06, Wave::Sine, 0.6), slide(1700.0, 1200.0, 0.06, Wave::Sine, 0.5)],
        Sfx::Medicine => vec![slide(500.0, 900.0, 0.1, Wave::Sine, 0.5), n(G5, 0.07, Wave::Tri, 0.5), n(C6, 0.07, Wave::Tri, 0.5), n(E6, 0.16, Wave::Tri, 0.5)],
        Sfx::Cured => vec![n(C5, 0.09, SQ, 0.5), n(G5, 0.09, SQ, 0.5), n(E5, 0.09, SQ, 0.5), n(G5, 0.09, SQ, 0.5), n(C6, 0.3, SQ25, 0.55)],
        Sfx::Sick => vec![slide(600.0, 150.0, 0.45, Wave::Tri, 0.65), rest(0.05), slide(420.0, 120.0, 0.4, Wave::Tri, 0.6)],
        Sfx::Poop => vec![slide(220.0, 90.0, 0.16, Wave::Sine, 0.7), slide(150.0, 70.0, 0.1, Wave::Sine, 0.5)],
        Sfx::Clean => vec![slide(300.0, 2200.0, 0.28, Wave::Noise, 0.3), slide(1600.0, 2600.0, 0.1, Wave::Sine, 0.3)],
        Sfx::LightOn => vec![n(700.0, 0.04, SQ, 0.45), n(1050.0, 0.07, SQ, 0.45)],
        Sfx::LightOff => vec![n(1050.0, 0.04, SQ, 0.45), n(700.0, 0.07, SQ, 0.45)],
        Sfx::Sleep => vec![n(G4, 0.22, Wave::Tri, 0.5), n(E4, 0.22, Wave::Tri, 0.5), n(C4, 0.45, Wave::Tri, 0.5)],
        Sfx::Wake => vec![n(C4, 0.1, Wave::Tri, 0.5), n(E4, 0.1, Wave::Tri, 0.5), n(G4, 0.1, Wave::Tri, 0.5), n(C5, 0.25, Wave::Tri, 0.55)],
        Sfx::Death => vec![
            n(A5, 0.22, SQ, 0.5), n(F5, 0.22, SQ, 0.5), n(D5, 0.22, SQ, 0.5), n(A4, 0.3, SQ, 0.5),
            slide(300.0, 60.0, 0.9, Wave::Tri, 0.6),
        ],
        Sfx::Right => vec![n(E5, 0.07, SQ, 0.5), n(A5, 0.14, SQ, 0.5)],
        Sfx::Wrong => vec![n(220.0, 0.12, SQ, 0.55), n(165.0, 0.2, SQ, 0.55)],
        Sfx::Win => vec![n(C5, 0.1, SQ, 0.55), n(E5, 0.1, SQ, 0.55), n(G5, 0.1, SQ, 0.55), rest(0.03), n(G5, 0.1, SQ, 0.55), n(C6, 0.4, SQ25, 0.6)],
        Sfx::Lose => vec![n(G5, 0.14, SQ, 0.5), n(E5, 0.14, SQ, 0.5), n(C5, 0.14, SQ, 0.5), slide(200.0, 100.0, 0.35, Wave::Tri, 0.55)],
    }
}

/// Vykreslí zvuk do mono vzorků (−1..1).
pub fn render(s: Sfx) -> Vec<f32> {
    let mut out: Vec<f32> = Vec::new();
    let mut noise: u32 = 0x1234_5678;
    for note in notes(s) {
        let len = (note.dur * RATE as f32) as usize;
        let mut phase = 0.0f32;
        let mut held = 0.0f32;
        for i in 0..len {
            let t = i as f32 / len.max(1) as f32;
            let f = note.f0 + (note.f1 - note.f0) * t;
            let v = if note.vol <= 0.0 || f <= 0.0 {
                0.0
            } else {
                phase = (phase + f / RATE as f32).fract();
                match note.wave {
                    Wave::Square(duty) => {
                        if phase < duty { 1.0 } else { -1.0 }
                    }
                    Wave::Tri => 4.0 * (phase - 0.5).abs() - 1.0,
                    Wave::Sine => (phase * TAU).sin(),
                    Wave::Noise => {
                        // šum vzorkovaný frekvencí f (zní jako šustění/chroupání)
                        if i % ((RATE as f32 / (f * 4.0)).max(1.0) as usize) == 0 {
                            noise ^= noise << 13;
                            noise ^= noise >> 17;
                            noise ^= noise << 5;
                            held = (noise as f32 / u32::MAX as f32) * 2.0 - 1.0;
                        }
                        held
                    }
                }
            };
            // obálka: krátký náběh a doznění, aby nepraskalo
            let att = (i as f32 / (0.004 * RATE as f32)).min(1.0);
            let rel = ((len - i) as f32 / (0.012 * RATE as f32)).min(1.0);
            let env = att * rel;
            // lehké zeslabení u dlouhých tónů
            let decay = 1.0 - 0.35 * t;
            out.push(v * note.vol * env * decay * 0.55);
        }
    }
    out
}

pub struct Sound {
    _sink: Option<rodio::MixerDeviceSink>,
    bank: HashMap<Sfx, Vec<f32>>,
    pub available: bool,
}

impl Sound {
    pub fn new() -> Self {
        let sink = rodio::DeviceSinkBuilder::open_default_sink().ok();
        let available = sink.is_some();
        let mut bank = HashMap::new();
        if available {
            for s in Sfx::ALL {
                bank.insert(s, render(s));
            }
        }
        Sound { _sink: sink, bank, available }
    }

    pub fn play(&self, s: Sfx, volume: f32) {
        let (Some(sink), Some(data)) = (&self._sink, self.bank.get(&s)) else {
            return;
        };
        let v = volume.clamp(0.0, 1.0);
        if v <= 0.0 {
            return;
        }
        let samples: Vec<f32> = data.iter().map(|x| x * v).collect();
        let buf = rodio::buffer::SamplesBuffer::new(NonZero::new(1).unwrap(), NonZero::new(RATE).unwrap(), samples);
        sink.mixer().add(buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_effects_render_sane_audio() {
        for s in Sfx::ALL {
            let d = render(s);
            let secs = d.len() as f32 / RATE as f32;
            assert!(secs > 0.02 && secs < 2.5, "{s:?} trvá {secs} s");
            let peak = d.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.05, "{s:?} je skoro němý ({peak})");
            assert!(peak <= 1.0, "{s:?} přebuzený ({peak})");
            assert!(d.iter().all(|x| x.is_finite()));
        }
    }
}
