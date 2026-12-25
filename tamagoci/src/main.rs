#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod game;
mod scene;
mod sound;

use art::Pose;
use chrono::Timelike;
use eframe::egui::{self, Color32, Key, Pos2, RichText, Vec2, vec2};
use game::{Ev, Feedback, Kind, Pet, Reaction, Stage, fmt_clock};
use scene::{Icon, PKind, Particle};
use serde::{Deserialize, Serialize};
use sound::{Sfx, Sound};
use std::f32::consts::PI;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// Uložení
// ---------------------------------------------------------------------------

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Cfg {
    speed: f32,
    paused: bool,
    catch_up: bool,
    sound: bool,
    volume: f32,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg { speed: 1.0, paused: false, catch_up: true, sound: true, volume: 0.5 }
    }
}

#[derive(Serialize, Deserialize)]
struct Save {
    pet: Pet,
    cfg: Cfg,
    saved_at: u64,
}

fn save_path() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.unwrap_or_else(|| PathBuf::from(".")).join("tamagoci").join("save.json")
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn local_minutes() -> u32 {
    let n = chrono::Local::now();
    n.hour() * 60 + n.minute()
}

// ---------------------------------------------------------------------------
// Aplikace
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Meal,
    Snack,
    Game,
    Clean,
    Medicine,
    Light,
    Scold,
}

#[derive(Clone, Copy, PartialEq)]
enum AnimKind {
    Eat,
    Refuse,
    Happy,
    Med,
}

struct Anim {
    kind: AnimKind,
    start: f64,
    dur: f64,
}

struct MiniGame {
    round: u32,
    wins: u32,
    msg: String,
    done: bool,
    /// poslední směr otočení (−1 doleva, 1 doprava)
    dir: i32,
    last_ok: bool,
}

struct App {
    pet: Pet,
    cfg: Cfg,
    acc: f64,
    saved: Instant,
    // pohyb a animace
    x: f32,
    target: f32,
    wander_t: f32,
    flip: bool,
    walk: f32,
    moving: bool,
    limit: f32,
    anim: Option<Anim>,
    parts: Vec<Particle>,
    rng: u64,
    zzz_t: f32,
    fx_t: f32,
    fx_anim: f32,
    last_kind: Kind,
    last_dead: bool,
    msg: (String, f64),
    game: Option<MiniGame>,
    confirm_reset: bool,
    sound: Sound,
    call_t: f32,
}

impl App {
    fn new() -> Self {
        let seed = (unix_now() << 8) ^ 0x9E37_79B9_7F4A_7C15 ^ std::process::id() as u64;
        let mut cfg = Cfg::default();
        let mut pet = None;
        if let Ok(txt) = std::fs::read_to_string(save_path()) {
            if let Ok(s) = serde_json::from_str::<Save>(&txt) {
                cfg = s.cfg;
                let mut p = s.pet;
                if cfg.catch_up && !cfg.paused {
                    let away = unix_now().saturating_sub(s.saved_at) as f64;
                    let mins = (away * cfg.speed as f64 / 60.0) as u32;
                    if mins >= 2 {
                        p.catch_up(mins);
                    }
                }
                pet = Some(p);
            }
        }
        #[allow(unused_mut)]
        let mut pet = pet.unwrap_or_else(|| Pet::random_egg(1, local_minutes(), seed, vec![]));
        // jen pro vývoj: TAMAGOCI_PREVIEW=Moudrik zobrazí danou postavu
        #[cfg(debug_assertions)]
        if let Ok(name) = std::env::var("TAMAGOCI_PREVIEW") {
            let dbg = |k: &Kind| match k {
                Kind::X(l, f) => format!("{l:?}.{f:?}"),
                k => format!("{k:?}"),
            };
            let all = Kind::full_album().into_iter().chain([Kind::Egg]).chain(game::Line::ALL.map(|l| Kind::X(l, game::Form::Egg)));
            if let Some(k) = all.into_iter().find(|k| dbg(k) == name) {
                pet.kind = k;
                pet.stage = k.stage();
                pet.hunger = 4;
                pet.happy = 4;
                pet.sleeping = false;
                if std::env::var("TAMAGOCI_SICK").is_ok() {
                    pet.sick = true;
                }
            }
        }
        pet.events.clear(); // po dohnání času offline nic nehraje
        let (kind, dead) = (pet.kind, pet.dead);
        #[allow(unused_mut)]
        let mut app = App {
            pet,
            cfg,
            acc: 0.0,
            saved: Instant::now(),
            x: 0.0,
            target: 0.0,
            wander_t: 2.0,
            flip: false,
            walk: 0.0,
            moving: false,
            limit: 20.0,
            anim: None,
            parts: vec![],
            rng: seed | 1,
            zzz_t: 0.0,
            fx_t: 0.0,
            fx_anim: 0.0,
            last_kind: kind,
            last_dead: dead,
            msg: ("Vejce se vylíhne za 5 herních minut.".into(), 0.0),
            game: None,
            confirm_reset: false,
            sound: Sound::new(),
            call_t: 0.0,
        };
        #[cfg(debug_assertions)]
        if std::env::var("TAMAGOCI_GAME").is_ok() {
            app.game = Some(MiniGame { round: 2, wins: 1, msg: "Otočil se doprava – správně!".into(), done: false, dir: 1, last_ok: true });
        }
        app
    }

    fn save(&mut self) {
        let s = Save { pet: self.pet.clone(), cfg: self.cfg.clone(), saved_at: unix_now() };
        let path = save_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(txt) = serde_json::to_string(&s) {
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, txt).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
        self.saved = Instant::now();
    }

    fn rnd(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        ((x >> 40) as f32) / ((1u64 << 24) as f32)
    }

    fn spawn(&mut self, kind: PKind, x: f32, y: f32, n: usize, spread: f32, up: f32, life: f32, size: f32) {
        for _ in 0..n {
            let (a, b, c) = (self.rnd() - 0.5, self.rnd() - 0.5, self.rnd());
            self.parts.push(Particle::new(kind, x + a * spread, y + b * spread * 0.5, a * spread * 1.4, -up * (0.6 + c * 0.8), life * (0.7 + c * 0.6), size * (0.8 + c * 0.5)));
        }
    }

    fn sfx(&self, s: Sfx) {
        if self.cfg.sound {
            self.sound.play(s, self.cfg.volume);
        }
    }

    /// Zvuky podle událostí z herní logiky; při velkém zrychlení jen ty důležité.
    fn play_events(&mut self, dt: f32) {
        let evs = std::mem::take(&mut self.pet.events);
        let fast = self.cfg.speed > 10.0;
        let mut important = None;
        for e in evs {
            let s = match e {
                Ev::Hatched => Sfx::Hatch,
                Ev::Evolved => Sfx::Evolve,
                Ev::Died => Sfx::Death,
                _ if fast => continue,
                Ev::Call | Ev::DiscCall => {
                    self.call_t = 0.0;
                    continue;
                }
                Ev::Sick => Sfx::Sick,
                Ev::Cured => Sfx::Cured,
                Ev::Poop => Sfx::Poop,
                Ev::Sleep => Sfx::Sleep,
                Ev::Wake => Sfx::Wake,
            };
            // z dávky se přehraje jen jeden zvuk, ať se nehromadí
            important = Some(important.map_or(s, |old: Sfx| if matches!(old, Sfx::Death | Sfx::Evolve | Sfx::Hatch) { old } else { s }));
        }
        if let Some(s) = important {
            self.sfx(s);
        }
        // opakované volání, dokud mazlíček chce pozornost
        if !fast && !self.cfg.paused && !self.pet.dead && !self.pet.sleeping && self.pet.attention() {
            self.call_t -= dt;
            if self.call_t <= 0.0 {
                self.call_t = 5.0;
                self.sfx(if self.pet.disc_call { Sfx::DiscCall } else { Sfx::Call });
            }
        } else {
            self.call_t = 0.0;
        }
    }

    fn sound_if(&self, ok: bool) {
        self.sfx(if ok { Sfx::Right } else { Sfx::Wrong });
    }

    fn set_msg(&mut self, text: impl Into<String>, now: f64) {
        self.msg = (text.into(), now);
    }

    fn start_anim(&mut self, kind: AnimKind, dur: f64, now: f64) {
        self.anim = Some(Anim { kind, start: now, dur });
    }

    fn head_y(&self) -> f32 {
        -art::height(self.pet.kind) * 0.8
    }

    fn do_action(&mut self, a: Action, now: f64) {
        let poops = self.pet.poops;
        let fb: Feedback = match a {
            Action::Meal => self.pet.meal(),
            Action::Snack => self.pet.snack(),
            Action::Clean => self.pet.clean(),
            Action::Medicine => self.pet.medicine(),
            Action::Light => self.pet.toggle_light(),
            Action::Scold => self.pet.scold(),
            Action::Game => match self.pet.can_play() {
                Ok(()) => {
                    self.sfx(Sfx::Click);
                    self.game = Some(MiniGame { round: 0, wins: 0, msg: "Kam se mazlíček otočí?".into(), done: false, dir: 0, last_ok: false });
                    return;
                }
                Err(f) => f,
            },
        };
        self.set_msg(fb.msg, now);
        let s = match (a, fb.reaction) {
            (Action::Meal, Reaction::Good) => Sfx::Munch,
            (Action::Snack, Reaction::Good) => Sfx::Snack,
            (Action::Medicine, Reaction::Good) => Sfx::Medicine,
            (Action::Clean, Reaction::Good) => Sfx::Clean,
            (Action::Light, _) => if self.pet.light { Sfx::LightOn } else { Sfx::LightOff },
            (_, Reaction::Refuse) => Sfx::Refuse,
            _ => Sfx::Click,
        };
        self.sfx(s);
        match (a, fb.reaction) {
            (Action::Meal | Action::Snack, Reaction::Good) => self.start_anim(AnimKind::Eat, 1.4, now),
            (Action::Medicine, Reaction::Good) => self.start_anim(AnimKind::Med, 1.3, now),
            (Action::Clean, Reaction::Good) => {
                for i in 0..poops {
                    let px = self.poop_x(i);
                    self.spawn(PKind::Sparkle, px, -3.0, 6, 7.0, 6.0, 0.9, 1.6);
                }
            }
            (_, Reaction::Refuse) => self.start_anim(AnimKind::Refuse, 0.8, now),
            _ => {}
        }
    }

    fn poop_x(&self, i: u8) -> f32 {
        self.limit + art::half_width(self.pet.kind) - 4.0 - i as f32 * 7.5
    }

    fn advance(&mut self, dt: f32, now: f64) {
        if !self.cfg.paused {
            self.acc += dt as f64 * self.cfg.speed as f64 / 60.0;
            let mut n = 0;
            while self.acc >= 1.0 && n < 4000 {
                self.pet.step();
                self.acc -= 1.0;
                n += 1;
            }
            if self.acc >= 1.0 {
                self.acc = 0.0;
            }
        }
        self.play_events(dt);
        // změna podoby nebo smrt = efekt
        if self.pet.kind != self.last_kind || self.pet.dead != self.last_dead {
            let (x, y) = (self.x, -art::height(self.pet.kind) * 0.5);
            if self.pet.dead {
                self.spawn(PKind::Sparkle, x, y, 10, 14.0, 4.0, 1.8, 1.4);
            } else {
                self.spawn(PKind::Sparkle, x, y, 22, 22.0, 8.0, 1.6, 2.0);
                self.start_anim(AnimKind::Happy, 1.6, now);
            }
            self.last_kind = self.pet.kind;
            self.last_dead = self.pet.dead;
        }
        // částice
        for q in &mut self.parts {
            q.update(dt);
        }
        self.parts.retain(|q| q.alive());
        if self.parts.len() > 400 {
            self.parts.drain(0..100);
        }
        if let Some(a) = &self.anim {
            let (kind, e, dur) = (a.kind, now - a.start, a.dur);
            if e > dur {
                self.anim = None;
            } else {
                self.fx_anim -= dt;
                if self.fx_anim <= 0.0 {
                    let (x, y) = (self.x, -art::height(self.pet.kind) * 0.35);
                    match kind {
                        AnimKind::Eat => {
                            self.fx_anim = 0.09;
                            self.spawn(PKind::Crumb, x + if self.flip { -4.0 } else { 4.0 }, y, 1, 2.0, 6.0, 0.8, 0.8);
                        }
                        AnimKind::Med => {
                            self.fx_anim = 0.18;
                            self.spawn(PKind::Plus, x, y - 2.0, 1, 10.0, 7.0, 1.3, 1.0);
                        }
                        AnimKind::Happy => {
                            self.fx_anim = 0.28;
                            let hy = self.head_y();
                            self.spawn(PKind::Heart, x, hy, 1, 8.0, 6.0, 1.5, 0.9);
                        }
                        AnimKind::Refuse => {
                            self.fx_anim = 0.3;
                            let hy = self.head_y();
                            self.spawn(PKind::Note, x, hy, 0, 1.0, 1.0, 1.0, 1.0);
                        }
                    }
                }
            }
        }
        // spánek: Zzz
        if self.pet.sleeping && !self.pet.dead {
            self.zzz_t -= dt;
            if self.zzz_t <= 0.0 {
                self.zzz_t = 1.4;
                let (x, y) = (self.x + 3.0, self.head_y());
                self.parts.push(Particle::new(PKind::Zzz, x, y, 3.0, -4.5, 2.6, 1.2));
            }
        }
        // radost: občasná srdíčka, když je vše v pořádku
        if !self.pet.sleeping && !self.pet.dead && self.pet.stage != Stage::Egg && self.pet.hunger == 4 && self.pet.happy == 4 {
            self.fx_t -= dt;
            if self.fx_t <= 0.0 {
                self.fx_t = 3.0 + self.rnd() * 3.0;
                let (x, y) = (self.x, self.head_y());
                self.spawn(PKind::Heart, x, y, 1, 3.0, 5.0, 2.0, 0.9);
            }
        }
        // pohyb po pokoji
        let awake = !self.pet.dead && self.pet.stage != Stage::Egg && !self.pet.sleeping;
        self.moving = false;
        if awake && self.anim.is_none() {
            self.wander_t -= dt;
            if self.wander_t <= 0.0 {
                let idle = self.rnd() < 0.35;
                self.target = if idle { self.x } else { (self.rnd() * 2.0 - 1.0) * self.limit * 0.9 };
                self.wander_t = 2.5 + self.rnd() * 4.5;
            }
            let speed = if self.pet.sick { 3.0 } else if self.pet.stage == Stage::Baby { 5.0 } else { 8.0 };
            let d = self.target - self.x;
            if d.abs() > 0.3 {
                self.x += d.signum() * (speed * dt).min(d.abs());
                self.flip = d < 0.0;
                self.moving = true;
                self.walk += dt * 10.0;
            }
        } else if !awake {
            self.target = if self.pet.stage == Stage::Egg { 0.0 } else { self.x };
            if self.pet.stage == Stage::Egg {
                self.x += (0.0 - self.x) * (dt * 4.0).min(1.0);
            }
        }
        self.x = self.x.clamp(-self.limit, self.limit);
        if !self.moving {
            self.walk = 0.0;
        }
        if self.pet.stage == Stage::Egg || self.pet.dead {
            self.walk = 0.0;
        }
    }

    // ------------------------------------------------------------------

    fn pose(&mut self, now: f64, ptr: Option<Pos2>, room: &scene::Room) -> Pose {
        let t = now as f32;
        let mut p = Pose { t, flip: self.flip, walk: if self.moving { self.walk } else { 0.0 }, ..Default::default() };
        // mrkání
        let b = t % 4.3;
        if b < 0.16 {
            p.blink = 1.0 - ((b / 0.08) - 1.0).abs();
        }
        // pohled za myší
        let origin = room.pos(self.x, 0.0);
        if let Some(m) = ptr {
            let hy = art::height(self.pet.kind) * 0.5 * room.u;
            p.look = (((m.x - origin.x) / (9.0 * room.u)).clamp(-1.0, 1.0), ((m.y - (origin.y - hy)) / (9.0 * room.u)).clamp(-1.0, 1.0));
        } else if self.moving {
            p.look = (if self.flip { -1.0 } else { 1.0 }, 0.0);
        }
        if self.pet.stage == Stage::Egg {
            let m = self.pet.egg_min as f32;
            let burst = (t % 2.4) < 0.7;
            p.tilt = if m >= 2.0 && burst { (t * 22.0).sin() * 0.09 } else { (t * 1.6).sin() * 0.02 };
            p.crack = if m >= 3.0 { (m - 2.0) / 3.0 } else { 0.0 };
            return p;
        }
        if self.pet.sleeping {
            if self.pet.light {
                p.tilt = (t * 12.0).sin() * 0.04; // neklidný
            } else {
                p.sleepy = true;
                p.squash = (t * 1.3).sin() * 0.03;
            }
        }
        if self.pet.sick {
            p.sick = true;
            p.tilt = (t * 2.0).sin() * 0.04;
        }
        // upozornění: poskakuje
        if self.pet.attention() && !self.pet.sleeping {
            let ph = t % 1.8;
            if ph < 0.45 {
                p.jump = (ph / 0.45 * PI).sin() * 2.4;
                p.arms_up = 0.6;
            }
        }
        if let Some(a) = &self.anim {
            let e = (now - a.start) as f32;
            match a.kind {
                AnimKind::Eat => {
                    p.open = 0.5 + 0.5 * (e * 14.0).sin();
                    p.squash = (e * 14.0).sin() * 0.04;
                    p.arms_up = 0.3;
                }
                AnimKind::Refuse => {
                    p.tilt = (e * 24.0).sin() * 0.12 * (1.0 - e / a.dur as f32);
                    p.look = ((e * 24.0).sin(), 0.0);
                }
                AnimKind::Happy => {
                    let ph = (e * 2.4) % 1.0;
                    p.jump = (ph * PI).sin() * 5.0;
                    p.squash = if ph < 0.08 || ph > 0.92 { 0.12 } else { -0.04 };
                    p.arms_up = 1.0;
                    p.open = 0.6;
                    p.blink = 0.0;
                }
                AnimKind::Med => {
                    p.squash = (e * 10.0).sin() * 0.06;
                    p.sick = false;
                    p.open = 0.3;
                }
            }
        }
        p
    }

    fn scene_ui(&mut self, ui: &mut egui::Ui, dt: f32, now: f64) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click());
        let rect = resp.rect;
        let room = scene::layout(rect);
        let painter = painter.with_clip_rect(rect);
        let t = now as f32;
        self.limit = (room.half_units - art::half_width(self.pet.kind) - 3.0).max(6.0);
        let clock = self.pet.clock();
        let asleep = self.pet.sleeping;
        let lamp_lit = !(asleep && !self.pet.light);
        scene::draw_room(&painter, rect, &room, clock, lamp_lit, t);

        // digitální hodiny hry (důležité hlavně při zrychleném čase)
        {
            let txt = fmt_clock(clock);
            let sub = format!("den {}", self.pet.day());
            let speed = if self.cfg.paused { "pauza".to_string() } else if self.cfg.speed != 1.0 { format!("×{}", self.cfg.speed) } else { String::new() };
            let font = egui::FontId::monospace(30.0);
            let r = egui::Rect::from_min_size(rect.left_top() + vec2(12.0, 12.0), vec2(118.0, if speed.is_empty() { 62.0 } else { 80.0 }));
            painter.rect_filled(r, 10.0, Color32::from_rgba_unmultiplied(36, 40, 56, 205));
            painter.rect_stroke(r, 10.0, egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 60)), egui::StrokeKind::Inside);
            let night = self.pet.sleeping;
            let col = if self.cfg.paused { Color32::from_rgb(255, 190, 90) } else if night { Color32::from_rgb(150, 170, 255) } else { Color32::from_rgb(130, 240, 170) };
            painter.text(r.center_top() + vec2(0.0, 8.0), egui::Align2::CENTER_TOP, txt, font, col);
            painter.text(r.center_top() + vec2(0.0, 42.0), egui::Align2::CENTER_TOP, sub, egui::FontId::proportional(14.0), Color32::from_gray(205));
            if !speed.is_empty() {
                painter.text(r.center_top() + vec2(0.0, 60.0), egui::Align2::CENTER_TOP, speed, egui::FontId::proportional(14.0), Color32::from_rgb(255, 214, 120));
            }
        }

        // hromádky
        if !self.pet.dead {
            for i in 0..self.pet.poops {
                scene::draw_poop(&painter, room.pos(self.poop_x(i), 3.5), room.u, t + i as f32, false);
            }
        }

        let ptr = ui.ctx().pointer_hover_pos().filter(|p| rect.contains(*p));
        let kind = self.pet.kind;
        let origin = room.pos(self.x, 3.0);
        if self.pet.dead {
            scene::draw_tomb(&painter, room.pos(self.x, 3.5), room.u);
            art::draw_ghost(&painter, room.pos(self.x - 10.0, 3.0), room.u, t);
            if self.pet.legacy {
                art::draw_pet(&painter, Kind::Egg, room.pos(self.x + 11.0, 3.0), room.u * 0.7, &Pose { t, tilt: (t * 1.5).sin() * 0.03, ..Default::default() }, None);
            }
        } else {
            let pose = self.pose(now, ptr, &room);
            let tint = if pose.sick { Some(Color32::from_rgb(110, 196, 90)) } else { None };
            art::draw_pet(&painter, kind, room.pos(self.x, 3.0), room.u, &pose, tint);
            // klik = pohlazení
            if resp.clicked() {
                if let Some(c) = resp.interact_pointer_pos() {
                    let (dx, dy) = ((c.x - origin.x).abs() / room.u, (origin.y - c.y) / room.u);
                    if dx < art::half_width(kind) + 2.0 && (-2.0..art::height(kind) + 3.0).contains(&dy) {
                        if self.pet.sleeping {
                            self.set_msg("Pssst, spí.", now);
                        } else if self.pet.stage != Stage::Egg {
                            let (x, y) = (self.x, self.head_y());
                            self.spawn(PKind::Heart, x, y, 3, 5.0, 6.0, 1.8, 1.0);
                            self.start_anim(AnimKind::Happy, 0.9, now);
                            self.sfx(Sfx::Squeak);
                            self.set_msg("Mazlíček se raduje z pohlazení.", now);
                        }
                    }
                }
            }
            // bubliny
            if !asleep && self.pet.stage != Stage::Egg {
                let icon = if self.pet.sick {
                    Some(Icon::Sick)
                } else if self.pet.call && self.pet.hunger == 0 {
                    Some(Icon::Hungry)
                } else if self.pet.call {
                    Some(Icon::Sad)
                } else if self.pet.disc_call {
                    Some(Icon::Scold)
                } else {
                    None
                };
                if let Some(i) = icon {
                    let tip = room.pos(self.x - 1.0, 3.0 - art::height(kind) - 1.5);
                    scene::draw_bubble(&painter, tip, room.u, i, t);
                }
            }
        }
        scene::draw_particles(&painter, &room, &self.parts);
        // tma
        let (_, _, day) = scene::sky(clock);
        let dark = if asleep && !self.pet.light { 0.62 } else if asleep { 0.0 } else { (1.0 - day) * 0.10 };
        scene::dim(&painter, rect, dark);
        let _ = dt;
    }
}

// ---------------------------------------------------------------------------
// Rozhraní
// ---------------------------------------------------------------------------

fn bar(ui: &mut egui::Ui, label: &str, frac: f32, text: String, col: Color32) {
    ui.horizontal(|ui| {
        ui.add_sized([86.0, 18.0], egui::Label::new(label));
        ui.add(egui::ProgressBar::new(frac.clamp(0.0, 1.0)).fill(col).text(text).desired_width(ui.available_width()));
    });
}

impl App {
    fn info_ui(&mut self, ui: &mut egui::Ui, now: f64) {
        let pet = &self.pet;
        let state = if pet.dead {
            format!("Mrtvý ({})", pet.cause)
        } else if pet.stage == Stage::Egg {
            "Vejce".to_string()
        } else {
            let mut s = pet.kind.name().to_string();
            if pet.sleeping {
                s += " · spí";
            }
            if pet.sick {
                s += " · nemocný";
            }
            s
        };
        ui.heading(state);
        ui.label(RichText::new(format!("Generace {} · den {} · {}", pet.generation, pet.day(), fmt_clock(pet.clock()))).weak());
        ui.add_space(6.0);
        bar(ui, "Hlad", pet.hunger as f32 / 4.0, format!("{}/4", pet.hunger), Color32::from_rgb(240, 150, 70));
        bar(ui, "Štěstí", pet.happy as f32 / 4.0, format!("{}/4", pet.happy), Color32::from_rgb(236, 90, 130));
        bar(ui, "Disciplína", pet.disc as f32 / 100.0, format!("{} %", pet.disc), Color32::from_rgb(90, 150, 230));
        ui.add_space(4.0);
        egui::Grid::new("stat").num_columns(2).spacing([14.0, 3.0]).show(ui, |ui| {
            ui.label("Věk");
            ui.label(if pet.stage == Stage::Egg { "–".into() } else { format!("{} let", pet.age()) });
            ui.end_row();
            ui.label("Váha");
            ui.label(format!("{} kg", pet.weight));
            ui.end_row();
            ui.label("Chyby v péči");
            ui.label(pet.care.to_string());
            ui.end_row();
            ui.label("Chyby v disciplíně");
            ui.label(pet.disc_m.to_string());
            ui.end_row();
        });
        ui.separator();
        ui.label(RichText::new("Album postaviček").strong());
        let current = pet.kind;
        let unlocked = pet.album.clone();
        let mut groups: Vec<(&str, Vec<Kind>)> = vec![("Klasika", Kind::ALBUM.to_vec())];
        for l in game::Line::ALL {
            groups.push((l.title(), game::Form::ALBUM.iter().map(|&f| Kind::X(l, f)).collect()));
        }
        for (title, kinds) in groups {
            let got = kinds.iter().filter(|k| unlocked.contains(k)).count();
            let here = kinds.iter().any(|k| *k == current) || current.line().map(|l| l.title()) == Some(title) || (title == "Klasika" && current.line().is_none());
            egui::CollapsingHeader::new(format!("{title} {got}/{}", kinds.len()))
                .id_salt(title)
                .default_open(here || got > 0)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for k in kinds {
                            let (resp, painter) = ui.allocate_painter(vec2(64.0, 70.0), egui::Sense::hover());
                            let r = resp.rect;
                            let known = unlocked.contains(&k);
                            painter.rect_filled(r, 8.0, if k == current && !self.pet.dead { Color32::from_rgb(255, 238, 190) } else { ui.visuals().faint_bg_color });
                            painter.rect_stroke(r, 8.0, egui::Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
                            if known {
                                let u = ((r.height() - 16.0) / art::height(k)).min((r.width() - 8.0) / (2.0 * art::half_width(k)));
                                art::draw_pet(&painter, k, Pos2::new(r.center().x, r.bottom() - 6.0), u, &Pose::default(), None);
                                resp.on_hover_text(format!("{}\n{}", k.name(), k.hint()));
                            } else {
                                painter.text(r.center(), egui::Align2::CENTER_CENTER, "?", egui::FontId::proportional(28.0), Color32::from_gray(150));
                                resp.on_hover_text(k.hint());
                            }
                        }
                    });
                });
        }
        ui.label(RichText::new(format!("Odemčeno {}/{}", unlocked.len(), Kind::full_album().len())).weak());
        ui.separator();
        ui.label(RichText::new("Nastavení").strong());
        ui.horizontal(|ui| {
            ui.label("Rychlost");
            egui::ComboBox::from_id_salt("speed")
                .selected_text(format!("{}×", self.cfg.speed))
                .show_ui(ui, |ui| {
                    for (v, l) in [(1.0, "1× (jako originál)"), (10.0, "10×"), (60.0, "60× (1 s = 1 min)"), (360.0, "360× (zkoušení)")] {
                        ui.selectable_value(&mut self.cfg.speed, v, l);
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.cfg.sound, "Zvuk");
            ui.add_enabled(self.cfg.sound, egui::Slider::new(&mut self.cfg.volume, 0.0..=1.0).show_value(false));
            if !self.sound.available {
                ui.label(RichText::new("(žádný zvukový výstup)").weak());
            }
        });
        ui.checkbox(&mut self.cfg.paused, "Pauza");
        ui.checkbox(&mut self.cfg.catch_up, "Hra běží i při zavřeném okně (nejvýš 24 h)");
        ui.horizontal(|ui| {
            if ui.add_enabled(self.pet.dead, egui::Button::new("Nové vejce")).clicked() {
                let g = self.pet.generation + 1;
                let album = self.pet.album.clone();
                let seed = self.rng ^ unix_now();
                self.pet = Pet::random_egg(g, local_minutes(), seed, album);
                self.reset_view(now);
                self.set_msg(format!("Nové vejce, generace {g}."), now);
            }
            if ui.button("Začít od nuly").clicked() {
                self.confirm_reset = true;
            }
        });
        ui.separator();
        ui.label(RichText::new("Deník").strong());
        egui::ScrollArea::vertical().max_height(200.0).auto_shrink([false, true]).show(ui, |ui| {
            if self.pet.log.is_empty() {
                ui.label(RichText::new("Zatím nic.").weak());
            }
            for e in &self.pet.log {
                ui.label(RichText::new(format!("{}  {}", fmt_clock(e.clock), e.text)).size(12.5));
            }
        });
    }

    fn reset_view(&mut self, _now: f64) {
        self.x = 0.0;
        self.target = 0.0;
        self.parts.clear();
        self.anim = None;
        self.game = None;
        self.last_kind = self.pet.kind;
        self.last_dead = self.pet.dead;
        self.acc = 0.0;
    }

    fn buttons_ui(&mut self, ui: &mut egui::Ui, now: f64) {
        let p = &self.pet;
        let hot = |b: bool| if b { Some(Color32::from_rgb(255, 214, 120)) } else { None };
        let items: [(Action, &str, &str, Option<Color32>); 7] = [
            (Action::Meal, "Jídlo", "1", hot(p.hunger <= 1 && !p.dead)),
            (Action::Snack, "Svačina", "2", hot(p.happy <= 1 && !p.dead && p.hunger > 1)),
            (Action::Game, "Hra", "3", None),
            (Action::Clean, "Uklidit", "4", hot(p.poops > 0)),
            (Action::Medicine, "Léky", "5", hot(p.sick)),
            (Action::Light, if p.sleeping && !p.light { "Rozsvítit" } else { "Zhasnout" }, "6", hot(p.sleeping && p.light)),
            (Action::Scold, "Pokárat", "7", hot(p.disc_call)),
        ];
        let w = ((ui.available_width() - 6.0 * ui.spacing().item_spacing.x) / 7.0).max(60.0);
        let mut chosen = None;
        ui.horizontal(|ui| {
            for (a, label, key, hl) in items {
                let mut b = egui::Button::new(RichText::new(format!("{label}\n[{key}]")).size(14.0));
                if let Some(c) = hl {
                    b = b.fill(c);
                }
                if ui.add_sized([w, 46.0], b).clicked() {
                    chosen = Some(a);
                }
            }
        });
        let keys = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7];
        let acts = [Action::Meal, Action::Snack, Action::Game, Action::Clean, Action::Medicine, Action::Light, Action::Scold];
        for (k, a) in keys.iter().zip(acts) {
            if ui.input(|i| i.key_pressed(*k)) {
                chosen = Some(a);
            }
        }
        if let Some(a) = chosen {
            self.do_action(a, now);
        }
        // stavový řádek
        let age = now - self.msg.1;
        let col = if age < 6.0 { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
        ui.add_space(2.0);
        ui.label(RichText::new(&self.msg.0).color(col));
    }

    fn game_ui(&mut self, ctx: &egui::Context, now: f64) {
        let Some(mut g) = self.game.take() else { return };
        let mut open = true;
        let mut close = false;
        egui::Window::new("Hra: kam se otočí?").collapsible(false).resizable(false).open(&mut open).anchor(egui::Align2::CENTER_CENTER, vec2(0.0, -20.0)).show(ctx, |ui| {
            let (resp, painter) = ui.allocate_painter(vec2(260.0, 170.0), egui::Sense::hover());
            let area = resp.rect;
            painter.rect_filled(area, 10.0, Color32::from_rgb(250, 236, 214));
            painter.rect_filled(egui::Rect::from_min_max(Pos2::new(area.left(), area.bottom() - 34.0), area.right_bottom()), 10.0, Color32::from_rgb(196, 150, 104));
            let kind = self.pet.kind;
            let u = 100.0 / art::height(kind);
            let pose = Pose { t: now as f32, flip: g.dir < 0, open: if g.last_ok && g.round > 0 { 0.6 } else { 0.0 }, arms_up: if g.last_ok && g.round > 0 { 1.0 } else { 0.0 }, look: (g.dir as f32, 0.0), ..Default::default() };
            art::draw_pet(&painter.with_clip_rect(area), kind, Pos2::new(area.center().x, area.bottom() - 18.0), u, &pose, None);
            ui.label(format!("Kolo {}/5 · výhry {}", (g.round + 1).min(5), g.wins));
            ui.label(&g.msg);
            if !g.done {
                ui.horizontal(|ui| {
                    for (label, guess) in [("◀ Doleva", -1), ("Doprava ▶", 1)] {
                        if ui.add_sized([120.0, 34.0], egui::Button::new(label)).clicked() {
                            let real = if self.pet.coin() { 1 } else { -1 };
                            g.round += 1;
                            g.dir = real;
                            g.last_ok = real == guess;
                            if g.last_ok {
                                g.wins += 1;
                            }
                            self.sound_if(g.last_ok);
                            g.msg = format!("Otočil se {} – {}", if real > 0 { "doprava" } else { "doleva" }, if g.last_ok { "správně!" } else { "chyba." });
                            if g.round >= 5 {
                                g.done = true;
                            }
                        }
                    }
                });
            } else if ui.add_sized([248.0, 34.0], egui::Button::new("Hotovo")).clicked() {
                close = true;
            }
        });
        if g.done && (close || !open) {
            let fb = self.pet.finish_game(g.wins);
            self.set_msg(fb.msg, now);
            self.sfx(if fb.reaction == Reaction::Good { Sfx::Win } else { Sfx::Lose });
            if fb.reaction == Reaction::Good {
                self.start_anim(AnimKind::Happy, 1.6, now);
                let (x, y) = (self.x, self.head_y());
                self.spawn(PKind::Heart, x, y, 4, 6.0, 6.0, 1.8, 1.0);
            }
        } else if open && !close {
            self.game = Some(g);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let dt = ctx.input(|i| i.unstable_dt).clamp(0.0, 0.25);
        let now = ctx.input(|i| i.time);
        self.advance(dt, now);

        egui::Panel::right("info").default_size(330.0).min_size(280.0).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.info_ui(ui, now));
        });
        egui::Panel::bottom("akce").show(ui, |ui| {
            ui.add_space(4.0);
            self.buttons_ui(ui, now);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
            self.scene_ui(ui, dt, now);
        });

        self.game_ui(&ctx, now);

        if self.confirm_reset {
            egui::Window::new("Začít od nuly?").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(&ctx, |ui| {
                ui.label("Smaže se mazlíček i album postaviček.");
                ui.horizontal(|ui| {
                    if ui.button("Smazat").clicked() {
                        let seed = self.rng ^ unix_now();
                        self.pet = Pet::random_egg(1, local_minutes(), seed, vec![]);
                        self.reset_view(now);
                        self.set_msg("Začínáš od nuly.", now);
                        self.confirm_reset = false;
                    }
                    if ui.button("Zrušit").clicked() {
                        self.confirm_reset = false;
                    }
                });
            });
        }

        if self.saved.elapsed() > Duration::from_secs(5) {
            self.save();
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }

    fn on_exit(&mut self) {
        self.save();
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 720.0]).with_min_inner_size([820.0, 560.0]).with_title("Tamagoči"),
        ..Default::default()
    };
    eframe::run_native(
        "Tamagoči",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::new(App::new()))
        }),
    )
}
