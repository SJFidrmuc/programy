//! Herní logika Tamagoči bez závislosti na grafice. Jeden krok = jedna herní minuta.

use serde::{Deserialize, Serialize};

pub const SLEEP_FROM: u32 = 22 * 60;
pub const SLEEP_TO: u32 = 7 * 60;
const MAX_LOG: usize = 80;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stage {
    Egg,
    Baby,
    Child,
    Teen,
    Adult,
}

/// Další rody (vedle klasického): každý má vlastní vejce, tvar těla a celý život.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Line {
    Ptacek,
    Rybka,
    Robot,
    Houba,
    Drak,
}

/// Vývojový stupeň v novém rodu; dospělý podle péče: Good / Mid / Bad.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Form {
    Egg,
    Baby,
    Child,
    Teen,
    Good,
    Mid,
    Bad,
    /// skrytá podoba: bezchybná péče až do 10 let
    Hidden,
}

impl Line {
    pub const ALL: [Line; 5] = [Line::Ptacek, Line::Rybka, Line::Robot, Line::Houba, Line::Drak];

    pub fn title(self) -> &'static str {
        match self {
            Line::Ptacek => "Ptáčci",
            Line::Rybka => "Rybky",
            Line::Robot => "Roboti",
            Line::Houba => "Houbičky",
            Line::Drak => "Dráčci",
        }
    }
}

impl Form {
    pub const ALBUM: [Form; 7] = [Form::Baby, Form::Child, Form::Teen, Form::Good, Form::Mid, Form::Bad, Form::Hidden];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Kind {
    /// postava z nového rodu
    X(Line, Form),
    Egg,
    Baby,
    Child,
    Kulatak,
    Tlamoun,
    Moudrik,
    Brylak,
    Maskac,
    Zrout,
    Plazik,
    Svab,
    Hvezdon,
    Slimak,
    Starestina,
}

impl Kind {
    /// Postavy, které se zapisují do alba (bez vejce).
    pub const ALBUM: [Kind; 13] = [
        Kind::Baby,
        Kind::Child,
        Kind::Kulatak,
        Kind::Tlamoun,
        Kind::Hvezdon,
        Kind::Moudrik,
        Kind::Brylak,
        Kind::Maskac,
        Kind::Zrout,
        Kind::Plazik,
        Kind::Svab,
        Kind::Slimak,
        Kind::Starestina,
    ];

    /// Celé album: klasické postavy a pak postupně všechny nové rody.
    pub fn full_album() -> Vec<Kind> {
        let mut v = Kind::ALBUM.to_vec();
        for l in Line::ALL {
            v.extend(Form::ALBUM.iter().map(|&f| Kind::X(l, f)));
        }
        v
    }

    pub fn line(self) -> Option<Line> {
        match self {
            Kind::X(l, _) => Some(l),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::X(l, f) => x_name(l, f),
            Kind::Egg => "Vejce",
            Kind::Baby => "Mládě",
            Kind::Child => "Dítě",
            Kind::Kulatak => "Kulaťák",
            Kind::Tlamoun => "Tlamoun",
            Kind::Moudrik => "Moudřík",
            Kind::Brylak => "Brýlák",
            Kind::Maskac => "Maskáč",
            Kind::Zrout => "Žrout",
            Kind::Plazik => "Plazík",
            Kind::Svab => "Šváb",
            Kind::Hvezdon => "Hvězdoň",
            Kind::Slimak => "Slimák",
            Kind::Starestina => "Stařešina",
        }
    }

    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub fn stage(self) -> Stage {
        match self {
            Kind::X(_, f) => match f {
                Form::Egg => Stage::Egg,
                Form::Baby => Stage::Baby,
                Form::Child => Stage::Child,
                Form::Teen => Stage::Teen,
                _ => Stage::Adult,
            },
            Kind::Egg => Stage::Egg,
            Kind::Baby => Stage::Baby,
            Kind::Child => Stage::Child,
            Kind::Kulatak | Kind::Tlamoun => Stage::Teen,
            _ => Stage::Adult,
        }
    }

    /// Délka života dospělého ve dnech (let) od vylíhnutí.
    pub fn lifespan(self) -> u32 {
        match self {
            Kind::X(_, Form::Hidden) => 30,
            Kind::X(_, Form::Good) => 22,
            Kind::X(_, Form::Mid) => 14,
            Kind::X(_, Form::Bad) => 9,
            Kind::Hvezdon => 24,
            Kind::Moudrik => 22,
            Kind::Brylak => 18,
            Kind::Maskac => 14,
            Kind::Zrout => 14,
            Kind::Plazik => 10,
            Kind::Svab => 8,
            Kind::Slimak => 7,
            Kind::Starestina => 30,
            _ => u32::MAX,
        }
    }

    /// Jak se k postavě dostat (zobrazuje se u odemčených v albu).
    pub fn hint(self) -> &'static str {
        match self {
            Kind::X(_, Form::Egg) => "",
            Kind::X(_, Form::Baby) => "Vylíhne se z vejce.",
            Kind::X(_, Form::Child) => "Mládě po 65 minutách.",
            Kind::X(_, Form::Teen) => "Dítě ve 3 letech.",
            Kind::X(_, Form::Good) => "Dospělý v 6 letech: do 2 chyb v péči a nejvýš 1 chyba v disciplíně.",
            Kind::X(_, Form::Mid) => "Dospělý v 6 letech: do 5 chyb v péči a do 3 chyb v disciplíně.",
            Kind::X(_, Form::Bad) => "Dospělý v 6 letech: při zanedbané péči nebo disciplíně.",
            Kind::X(_, Form::Hidden) => "Skrytá: výborná podoba bez jediné chyby, která se dožije 10 let.",
            Kind::Egg => "",
            Kind::Baby => "Vylíhne se z vejce.",
            Kind::Child => "Mládě po 65 minutách.",
            Kind::Kulatak => "Dítě ve 3 letech, pokud máš méně než 3 chyby v péči.",
            Kind::Tlamoun => "Dítě ve 3 letech, pokud máš 3 a více chyb v péči.",
            Kind::Hvezdon => "Kulaťák v 6 letech: žádná chyba v péči ani v disciplíně.",
            Kind::Moudrik => "Kulaťák v 6 letech: do 2 chyb v péči, žádná chyba v disciplíně.",
            Kind::Brylak => "Kulaťák v 6 letech: do 2 chyb v péči, jedna chyba v disciplíně.",
            Kind::Maskac => "Kulaťák v 6 letech: do 2 chyb v péči, 2 a více chyb v disciplíně.",
            Kind::Zrout => "Tlamoun nebo Kulaťák s mnoha chybami v péči, do 1 chyby v disciplíně.",
            Kind::Plazik => "Při horší péči a 2 až 3 chybách v disciplíně.",
            Kind::Svab => "Při horší péči a 4 až 5 chybách v disciplíně.",
            Kind::Slimak => "Při horší péči a 6 a více chybách v disciplíně.",
            Kind::Starestina => "Skrytá: Hvězdoň nebo Moudřík bez jediné chyby, který se dožije 10 let.",
        }
    }
}

fn x_name(l: Line, f: Form) -> &'static str {
    match (l, f) {
        (_, Form::Egg) => "Vejce",
        (Line::Ptacek, Form::Baby) => "Pírko",
        (Line::Ptacek, Form::Child) => "Kuřátko",
        (Line::Ptacek, Form::Teen) => "Skřivánek",
        (Line::Ptacek, Form::Good) => "Papoušek",
        (Line::Ptacek, Form::Mid) => "Vrabec",
        (Line::Ptacek, Form::Hidden) => "Fénix",
        (Line::Ptacek, Form::Bad) => "Havran",
        (Line::Rybka, Form::Baby) => "Plůdek",
        (Line::Rybka, Form::Child) => "Rybička",
        (Line::Rybka, Form::Teen) => "Pstruh",
        (Line::Rybka, Form::Good) => "Duhovka",
        (Line::Rybka, Form::Mid) => "Kapr",
        (Line::Rybka, Form::Hidden) => "Zlatá rybka",
        (Line::Rybka, Form::Bad) => "Piraňa",
        (Line::Robot, Form::Baby) => "Čip",
        (Line::Robot, Form::Child) => "Šroubek",
        (Line::Robot, Form::Teen) => "Bolt",
        (Line::Robot, Form::Good) => "Android",
        (Line::Robot, Form::Mid) => "Robotník",
        (Line::Robot, Form::Hidden) => "Mistr Stroj",
        (Line::Robot, Form::Bad) => "Šrot",
        (Line::Houba, Form::Baby) => "Výhonek",
        (Line::Houba, Form::Child) => "Hříbek",
        (Line::Houba, Form::Teen) => "Bedla",
        (Line::Houba, Form::Good) => "Muchomůrka",
        (Line::Houba, Form::Mid) => "Pýchavka",
        (Line::Houba, Form::Hidden) => "Kouzelná houba",
        (Line::Houba, Form::Bad) => "Plíseň",
        (Line::Drak, Form::Baby) => "Dráčátko",
        (Line::Drak, Form::Child) => "Ještěrka",
        (Line::Drak, Form::Teen) => "Dráček",
        (Line::Drak, Form::Good) => "Drak",
        (Line::Drak, Form::Mid) => "Wyvern",
        (Line::Drak, Form::Hidden) => "Zlatý drak",
        (Line::Drak, Form::Bad) => "Bahňák",
    }
}

/// Podoba dospělého v novém rodu podle chyb v péči a v disciplíně.
pub fn pick_form(care: u32, disc: u32) -> Form {
    if care < 3 && disc <= 1 {
        Form::Good
    } else if care < 6 && disc <= 3 {
        Form::Mid
    } else {
        Form::Bad
    }
}

/// Vyhodnocení podoby dospělého podle chyb v péči a v disciplíně.
pub fn pick_adult(teen: Kind, care: u32, disc: u32) -> Kind {
    if teen == Kind::Kulatak && care < 3 {
        return match (care, disc) {
            (0, 0) => Kind::Hvezdon,
            (_, 0) => Kind::Moudrik,
            (_, 1) => Kind::Brylak,
            _ => Kind::Maskac,
        };
    }
    match disc {
        0..=1 => Kind::Zrout,
        2..=3 => Kind::Plazik,
        4..=5 => Kind::Svab,
        _ => Kind::Slimak,
    }
}

/// Události pro zvuky a efekty; nejsou součástí uložené hry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ev {
    Hatched,
    Evolved,
    Call,
    DiscCall,
    Sick,
    Cured,
    Died,
    Poop,
    Sleep,
    Wake,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub clock: u32,
    pub day: u32,
    pub text: String,
}

/// Výsledek akce hráče: text pro stavový řádek a druh reakce pro animaci.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reaction {
    Good,
    Refuse,
    Info,
}

pub struct Feedback {
    pub msg: String,
    pub reaction: Reaction,
}

fn fb(msg: impl Into<String>, reaction: Reaction) -> Feedback {
    Feedback { msg: msg.into(), reaction }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Pet {
    pub generation: u32,
    pub min: u64,
    pub clock0: u32,
    pub egg_min: u32,
    pub life: u32,
    pub stage: Stage,
    pub kind: Kind,
    pub hunger: u8,
    pub happy: u8,
    h_t: u32,
    p_t: u32,
    poop_t: u32,
    dirty: u32,
    pub poops: u8,
    pub call: bool,
    call_t: u32,
    call_mist: bool,
    pub disc_call: bool,
    disc_t: u32,
    pub disc: u8,
    pub disc_m: u32,
    pub care: u32,
    pub sick: bool,
    sick_t: u32,
    pub doses: u8,
    sick_count: u32,
    snack: u32,
    pub weight: u32,
    pub light: bool,
    pub sleeping: bool,
    sleep_min: u32,
    light_mist: bool,
    starve_t: u32,
    pub dead: bool,
    pub cause: String,
    pub legacy: bool,
    pub log: Vec<LogEntry>,
    pub album: Vec<Kind>,
    rng: u64,
    #[serde(skip)]
    pub events: Vec<Ev>,
}

fn base_weight(s: Stage) -> u32 {
    match s {
        Stage::Egg | Stage::Baby => 5,
        Stage::Child => 10,
        Stage::Teen => 20,
        Stage::Adult => 30,
    }
}

pub fn fmt_clock(m: u32) -> String {
    let m = m % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

impl Pet {
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn new(generation: u32, clock0: u32, seed: u64, album: Vec<Kind>) -> Self {
        Pet::with_line(generation, clock0, seed, album, None)
    }

    /// Náhodné vejce: klasické, nebo z některého nového rodu (každý stejně pravděpodobný).
    pub fn random_egg(generation: u32, clock0: u32, seed: u64, album: Vec<Kind>) -> Self {
        let mut x = seed ^ 0x9E37_79B9_7F4A_7C15;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let i = ((x >> 11) % 6) as usize;
        let line = if i == 0 { None } else { Some(Line::ALL[i - 1]) };
        Pet::with_line(generation, clock0, seed, album, line)
    }

    pub fn with_line(generation: u32, clock0: u32, seed: u64, album: Vec<Kind>, line: Option<Line>) -> Self {
        Pet {
            generation,
            min: 0,
            clock0: clock0 % 1440,
            egg_min: 0,
            life: 0,
            stage: Stage::Egg,
            kind: line.map_or(Kind::Egg, |l| Kind::X(l, Form::Egg)),
            hunger: 3,
            happy: 3,
            h_t: 0,
            p_t: 0,
            poop_t: 0,
            dirty: 0,
            poops: 0,
            call: false,
            call_t: 0,
            call_mist: false,
            disc_call: false,
            disc_t: 0,
            disc: 0,
            disc_m: 0,
            care: 0,
            sick: false,
            sick_t: 0,
            doses: 0,
            sick_count: 0,
            snack: 0,
            weight: 5,
            light: true,
            sleeping: false,
            sleep_min: 0,
            light_mist: false,
            starve_t: 0,
            dead: false,
            cause: String::new(),
            legacy: false,
            log: Vec::new(),
            album,
            rng: seed | 1,
            events: Vec::new(),
        }
    }

    // ---- pomocné ----

    pub fn clock(&self) -> u32 {
        ((self.clock0 as u64 + self.min) % 1440) as u32
    }

    pub fn day(&self) -> u32 {
        (self.min / 1440) as u32 + 1
    }

    pub fn age(&self) -> u32 {
        self.life / 1440
    }

    /// Mazlíček na něco čeká (ikona pozornosti).
    pub fn attention(&self) -> bool {
        !self.dead && (self.call || self.disc_call)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn chance(&mut self, one_in: u32) -> bool {
        (self.next() >> 11) % one_in as u64 == 0
    }

    pub fn coin(&mut self) -> bool {
        self.next() >> 40 & 1 == 1
    }

    fn ev(&mut self, e: Ev) {
        if self.events.len() < 64 {
            self.events.push(e);
        }
    }

    fn log(&mut self, text: impl Into<String>) {
        let e = LogEntry { clock: self.clock(), day: self.day(), text: text.into() };
        self.log.insert(0, e);
        self.log.truncate(MAX_LOG);
    }

    fn unlock(&mut self, k: Kind) {
        if k != Kind::Egg && !self.album.contains(&k) {
            self.album.push(k);
            self.log(format!("Nová postavička v albu: {}.", k.name()));
        }
    }

    fn hunger_interval(&self) -> u32 {
        match self.stage {
            Stage::Baby => 10,
            Stage::Child => 25,
            Stage::Adult if self.age() + 5 >= self.kind.lifespan() => 12,
            _ => 30,
        }
    }

    fn make_sick(&mut self, why: &str) {
        if self.sick || self.dead {
            return;
        }
        self.sick = true;
        self.sick_t = 0;
        self.doses = 1 + (self.next() % 2) as u8;
        self.sick_count += 1;
        self.log(format!("Onemocněl: {why}."));
        self.ev(Ev::Sick);
        if self.sick_count >= 3 {
            self.die("nemoc");
        }
    }

    fn die(&mut self, cause: &str) {
        if self.dead {
            return;
        }
        self.dead = true;
        self.ev(Ev::Died);
        self.cause = cause.to_string();
        self.call = false;
        self.disc_call = false;
        if cause == "stáří" && self.care <= 3 {
            self.legacy = true;
            self.log("Dožil se vysokého věku a odešel domů. Nechal po sobě vejce.");
        } else {
            self.log(format!("Mazlíček zemřel ({cause})."));
        }
    }

    fn add_poop(&mut self) {
        if self.poops < 4 {
            self.poops += 1;
            self.log("Udělal hromádku.");
            self.ev(Ev::Poop);
        }
    }

    fn evolve(&mut self, to: Stage) {
        let prev = self.stage;
        self.stage = to;
        self.sick_count = 0;
        self.weight = base_weight(to);
        match to {
            Stage::Child => {
                self.kind = self.kind.line().map_or(Kind::Child, |l| Kind::X(l, Form::Child));
                self.poop_t = 175;
                self.log("Z mláděte je dítě.");
            }
            Stage::Teen => {
                self.kind = match self.kind.line() {
                    Some(l) => Kind::X(l, Form::Teen),
                    None if self.care < 3 => Kind::Kulatak,
                    None => Kind::Tlamoun,
                };
                self.log(format!("Dospívá: {}.", self.kind.name()));
            }
            Stage::Adult => {
                self.kind = match self.kind.line() {
                    Some(l) => Kind::X(l, pick_form(self.care, self.disc_m)),
                    None => pick_adult(self.kind, self.care, self.disc_m),
                };
                self.log(format!("Vyrostl v dospělého: {}.", self.kind.name()));
            }
            _ => {}
        }
        let k = self.kind;
        self.unlock(k);
        self.ev(Ev::Evolved);
        if prev != Stage::Baby && self.chance(4) {
            self.make_sick("vývoj ho vyčerpal");
        }
    }

    // ---- simulace ----

    /// Posune hru o jednu minutu.
    pub fn step(&mut self) {
        self.min += 1;
        if self.dead {
            return;
        }
        if self.stage == Stage::Egg {
            self.egg_min += 1;
            if self.egg_min >= 5 {
                self.stage = Stage::Baby;
                self.kind = self.kind.line().map_or(Kind::Baby, |l| Kind::X(l, Form::Baby));
                self.life = 0;
                self.weight = 5;
                self.log("Vejce se vylíhlo!");
                self.ev(Ev::Hatched);
                let k = self.kind;
                self.unlock(k);
            }
            return;
        }
        self.life += 1;
        match self.stage {
            Stage::Baby if self.life >= 65 => self.evolve(Stage::Child),
            Stage::Child if self.age() >= 3 => self.evolve(Stage::Teen),
            Stage::Teen if self.age() >= 6 => self.evolve(Stage::Adult),
            _ => {}
        }
        if self.dead {
            return;
        }
        // skrytá podoba
        if self.stage == Stage::Adult
            && matches!(self.kind, Kind::Hvezdon | Kind::Moudrik)
            && self.age() >= 10
            && self.care == 0
            && self.disc_m == 0
        {
            self.kind = Kind::Starestina;
            self.log("Zestárl v moudrou Stařešinu.");
            self.unlock(Kind::Starestina);
            self.ev(Ev::Evolved);
        }
        if let Kind::X(l, Form::Good) = self.kind {
            if self.stage == Stage::Adult && self.age() >= 10 && self.care == 0 && self.disc_m == 0 {
                self.kind = Kind::X(l, Form::Hidden);
                self.log(format!("Zázrak: z mazlíčka je {}!", self.kind.name()));
                let k = self.kind;
                self.unlock(k);
                self.ev(Ev::Evolved);
            }
        }

        let c = self.clock();
        let night = c >= SLEEP_FROM || c < SLEEP_TO;
        if night && !self.sleeping {
            self.sleeping = true;
            self.sleep_min = 0;
            self.light_mist = false;
            self.call = false;
            self.disc_call = false;
            self.log("Jde spát. Zhasni světlo.");
            self.ev(Ev::Sleep);
        }
        if !night && self.sleeping {
            self.sleeping = false;
            self.light = true;
            self.log("Probudil se.");
            self.ev(Ev::Wake);
        }

        if self.sleeping {
            self.sleep_min += 1;
            if self.light && self.sleep_min >= 30 && !self.light_mist {
                self.care += 1;
                self.light_mist = true;
                self.log("Svítilo se při spánku (chyba v péči).");
            }
        } else {
            self.awake_minute();
        }

        if self.sick && !self.dead {
            self.sick_t += 1;
            if self.sick_t >= 480 {
                self.die("nemoc");
            }
        }
        if self.stage == Stage::Adult && !self.dead && self.age() >= self.kind.lifespan() {
            self.die("stáří");
        }
    }

    fn awake_minute(&mut self) {
        self.h_t += 1;
        self.p_t += 1;
        let hi = self.hunger_interval();
        if self.h_t >= hi {
            self.h_t = 0;
            self.hunger = self.hunger.saturating_sub(1);
        }
        if self.p_t >= hi * 6 / 5 {
            self.p_t = 0;
            self.happy = self.happy.saturating_sub(1);
        }
        if self.stage == Stage::Baby {
            if self.life == 15 || self.life == 42 {
                self.add_poop();
            }
        } else {
            self.poop_t += 1;
            if self.poop_t >= 180 {
                self.poop_t = 0;
                self.add_poop();
            }
        }
        if self.poops > 0 {
            self.dirty += 1;
            if self.dirty >= 90 && !self.sick {
                self.make_sick("špína");
            }
        } else {
            self.dirty = 0;
        }

        let need = self.hunger == 0 || self.happy == 0;
        if need {
            if !self.call {
                self.call = true;
                self.call_t = 0;
                self.call_mist = false;
                self.log(if self.hunger == 0 { "Má hlad!" } else { "Je smutný!" });
                self.ev(Ev::Call);
            } else {
                self.call_t += 1;
                if self.call_t >= 15 && !self.call_mist {
                    self.care += 1;
                    self.call_mist = true;
                    self.log("Nevšiml sis ho včas (chyba v péči).");
                }
            }
        } else if self.call {
            self.call = false;
        }

        if self.disc_call {
            self.disc_t += 1;
            if self.disc_t >= 15 {
                self.disc_m += 1;
                self.disc_call = false;
                self.log("Zmeškané pokárání (chyba v disciplíně).");
            }
        } else if !need && !self.sick && self.stage != Stage::Baby && self.chance(420) {
            self.disc_call = true;
            self.disc_t = 0;
            self.log("Pípá bez důvodu. Pokárej ho.");
            self.ev(Ev::DiscCall);
        }

        if self.hunger == 0 && self.happy == 0 {
            self.starve_t += 1;
            if self.starve_t >= 720 {
                self.die("zanedbání");
            }
        } else {
            self.starve_t = 0;
        }
        if self.min % 60 == 0 && self.snack > 0 {
            self.snack -= 1;
        }
    }

    /// Dohnání uplynulého času (hra běžela, zatímco byl program zavřený).
    pub fn catch_up(&mut self, minutes: u32) {
        for _ in 0..minutes.min(1440) {
            self.step();
        }
    }

    // ---- akce hráče ----

    fn blocked(&self, needs_awake: bool) -> Option<Feedback> {
        if self.dead {
            Some(fb("Mazlíček už tu není. Začni s novým vejcem.", Reaction::Info))
        } else if self.stage == Stage::Egg {
            Some(fb("Vejce se ještě líhne…", Reaction::Info))
        } else if needs_awake && self.sleeping {
            Some(fb("Spí. Nech ho spát.", Reaction::Info))
        } else {
            None
        }
    }

    pub fn meal(&mut self) -> Feedback {
        if let Some(f) = self.blocked(true) {
            return f;
        }
        if self.hunger >= 4 {
            return fb("Je plný, jíst nechce.", Reaction::Refuse);
        }
        self.hunger += 1;
        self.weight += 1;
        fb(format!("Mňam! Hlad {}/4.", self.hunger), Reaction::Good)
    }

    pub fn snack(&mut self) -> Feedback {
        if let Some(f) = self.blocked(true) {
            return f;
        }
        if self.happy >= 4 {
            return fb("Je spokojený, svačinu nechce.", Reaction::Refuse);
        }
        self.happy += 1;
        self.weight += 2;
        self.snack += 1;
        let msg = format!("Sladká svačinka! Štěstí {}/4.", self.happy);
        if self.stage == Stage::Baby && self.snack >= 5 {
            self.die("přejedení sladkostmi");
        } else if self.snack >= 3 {
            self.make_sick("příliš mnoho sladkostí");
        }
        fb(msg, Reaction::Good)
    }

    pub fn toggle_light(&mut self) -> Feedback {
        if let Some(f) = self.blocked(false) {
            return f;
        }
        if !self.sleeping {
            return fb("Světlo se zhasíná, až když spí (po 22:00).", Reaction::Info);
        }
        self.light = !self.light;
        fb(if self.light { "Světlo zapnuto." } else { "Světlo zhasnuto. Dobrou noc." }, Reaction::Info)
    }

    pub fn medicine(&mut self) -> Feedback {
        if let Some(f) = self.blocked(false) {
            return f;
        }
        if !self.sick {
            return fb("Není nemocný.", Reaction::Info);
        }
        self.doses = self.doses.saturating_sub(1);
        if self.doses == 0 {
            self.sick = false;
            self.sick_t = 0;
            self.log("Vyléčen.");
            self.ev(Ev::Cured);
            fb("Je zdravý!", Reaction::Good)
        } else {
            fb("Potřebuje ještě jednu dávku.", Reaction::Good)
        }
    }

    pub fn clean(&mut self) -> Feedback {
        if let Some(f) = self.blocked(false) {
            return f;
        }
        if self.poops == 0 {
            return fb("Není co uklízet.", Reaction::Info);
        }
        self.poops = 0;
        self.dirty = 0;
        fb("Uklizeno.", Reaction::Good)
    }

    pub fn scold(&mut self) -> Feedback {
        if let Some(f) = self.blocked(true) {
            return f;
        }
        if !self.disc_call {
            return fb("Nemá za co být pokárán.", Reaction::Info);
        }
        self.disc_call = false;
        self.disc = (self.disc + 25).min(100);
        let m = format!("Pokárán. Disciplína {} %.", self.disc);
        self.log(m.clone());
        fb(m, Reaction::Refuse)
    }

    pub fn can_play(&self) -> Result<(), Feedback> {
        match self.blocked(true) {
            Some(f) => Err(f),
            None => Ok(()),
        }
    }

    /// Dokončení hry „doleva / doprava“: 3 výhry z 5 přidají srdíčko štěstí.
    pub fn finish_game(&mut self, wins: u32) -> Feedback {
        self.weight = self.weight.saturating_sub(1).max(base_weight(self.stage).saturating_sub(3));
        if wins >= 3 {
            if self.happy < 4 {
                self.happy += 1;
            }
            fb(format!("Vyhráno {wins}:{}. Štěstí +1.", 5 - wins), Reaction::Good)
        } else {
            fb(format!("Prohráno {wins}:{}.", 5 - wins), Reaction::Info)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pet(seed: u64) -> Pet {
        // začátek v 8:00, aby první hodiny nebyly noc
        Pet::new(1, 8 * 60, seed, vec![])
    }

    /// Jednoduchý „pečovatel“: dělá, co by dělal pečlivý hráč.
    fn carer(p: &mut Pet) {
        if p.dead || p.stage == Stage::Egg {
            return;
        }
        if p.sleeping {
            if p.light {
                p.toggle_light();
            }
            return;
        }
        if p.hunger <= 2 {
            p.meal();
        }
        if p.happy <= 2 {
            p.finish_game(5);
        }
        if p.poops > 0 {
            p.clean();
        }
        if p.sick {
            p.medicine();
        }
        if p.disc_call {
            p.scold();
        }
    }

    #[test]
    fn egg_hatches_after_five_minutes() {
        let mut p = pet(1);
        for _ in 0..4 {
            p.step();
        }
        assert_eq!(p.stage, Stage::Egg);
        p.step();
        assert_eq!(p.stage, Stage::Baby);
        assert!(p.album.contains(&Kind::Baby));
    }

    #[test]
    fn full_life_with_good_care_reaches_adult_and_dies_of_old_age() {
        let mut p = pet(7);
        let mut stages = vec![];
        for _ in 0..(45 * 1440) {
            p.step();
            carer(&mut p);
            if stages.last() != Some(&p.stage) {
                stages.push(p.stage);
            }
            if p.dead {
                break;
            }
        }
        assert!(p.dead);
        assert_eq!(p.cause, "stáří", "log: {:?}", p.log.iter().take(5).map(|l| l.text.clone()).collect::<Vec<_>>());
        assert_eq!(stages, vec![Stage::Egg, Stage::Baby, Stage::Child, Stage::Teen, Stage::Adult]);
        assert!(matches!(p.kind.stage(), Stage::Adult));
        assert!(p.album.len() >= 4);
    }

    #[test]
    fn new_lines_have_full_life_and_forms() {
        assert_eq!(pick_form(0, 0), Form::Good);
        assert_eq!(pick_form(2, 1), Form::Good);
        assert_eq!(pick_form(3, 1), Form::Mid);
        assert_eq!(pick_form(5, 3), Form::Mid);
        assert_eq!(pick_form(6, 0), Form::Bad);
        assert_eq!(pick_form(0, 4), Form::Bad);
        for (i, line) in Line::ALL.into_iter().enumerate() {
            let mut p = Pet::with_line(1, 8 * 60, 11 + i as u64, vec![], Some(line));
            assert_eq!(p.kind, Kind::X(line, Form::Egg));
            let mut stages = vec![];
            for _ in 0..(45 * 1440) {
                p.step();
                carer(&mut p);
                if stages.last() != Some(&p.stage) {
                    stages.push(p.stage);
                }
                if p.dead {
                    break;
                }
            }
            assert!(p.dead);
            assert_eq!(stages, vec![Stage::Egg, Stage::Baby, Stage::Child, Stage::Teen, Stage::Adult]);
            assert_eq!(p.kind.line(), Some(line));
            assert!(matches!(p.kind, Kind::X(_, Form::Good | Form::Mid | Form::Hidden)), "{:?}", p.kind);
            assert!(p.album.contains(&Kind::X(line, Form::Baby)));
            assert!(p.album.iter().all(|k| k.line() == Some(line)));
        }
    }

    #[test]
    fn random_egg_covers_all_lines() {
        let mut seen = std::collections::HashSet::new();
        for seed in 1..400u64 {
            seen.insert(Pet::random_egg(1, 0, seed.wrapping_mul(0x2545_F491_4F6C_DD1D), vec![]).kind);
        }
        assert_eq!(seen.len(), 6, "{seen:?}");
    }

    #[test]
    fn full_album_is_unique() {
        let a = Kind::full_album();
        assert_eq!(a.len(), 13 + 5 * 7);
        let set: std::collections::HashSet<_> = a.iter().collect();
        assert_eq!(set.len(), a.len());
    }

    #[test]
    fn neglect_leads_to_death() {
        let mut p = pet(3);
        for _ in 0..(10 * 1440) {
            p.step();
            if p.dead {
                break;
            }
        }
        assert!(p.dead);
        assert!(p.cause == "zanedbání" || p.cause == "nemoc", "příčina: {}", p.cause);
    }

    #[test]
    fn adult_choice_table() {
        assert_eq!(pick_adult(Kind::Kulatak, 0, 0), Kind::Hvezdon);
        assert_eq!(pick_adult(Kind::Kulatak, 2, 0), Kind::Moudrik);
        assert_eq!(pick_adult(Kind::Kulatak, 1, 1), Kind::Brylak);
        assert_eq!(pick_adult(Kind::Kulatak, 2, 5), Kind::Maskac);
        assert_eq!(pick_adult(Kind::Kulatak, 3, 0), Kind::Zrout);
        assert_eq!(pick_adult(Kind::Tlamoun, 9, 3), Kind::Plazik);
        assert_eq!(pick_adult(Kind::Tlamoun, 9, 5), Kind::Svab);
        assert_eq!(pick_adult(Kind::Tlamoun, 9, 6), Kind::Slimak);
    }

    #[test]
    fn full_pet_refuses_food_and_snacks() {
        let mut p = pet(5);
        for _ in 0..10 {
            p.step();
        }
        p.hunger = 4;
        p.happy = 4;
        assert_eq!(p.meal().reaction, Reaction::Refuse);
        assert_eq!(p.snack().reaction, Reaction::Refuse);
    }

    #[test]
    fn too_many_snacks_make_sick() {
        let mut p = pet(5);
        for _ in 0..10 {
            p.step();
        }
        for _ in 0..3 {
            p.happy = 1;
            p.snack();
        }
        assert!(p.sick);
        for _ in 0..3 {
            p.medicine();
        }
        assert!(!p.sick);
    }

    #[test]
    fn light_on_at_night_is_a_care_mistake() {
        let mut p = Pet::new(1, 21 * 60 + 50, 9, vec![]);
        for _ in 0..5 {
            p.step();
        }
        for _ in 0..(10 + 45) {
            p.step();
        }
        assert!(p.sleeping);
        assert!(p.care >= 1);
    }

    #[test]
    fn hidden_form_requires_perfect_care() {
        let mut p = pet(11);
        let mut got = false;
        for _ in 0..(14 * 1440) {
            p.step();
            carer(&mut p);
            // dokonalý hráč: nikdy neudělá chybu
            if p.care == 0 && p.disc_m == 0 && p.kind == Kind::Starestina {
                got = true;
                break;
            }
            if p.dead {
                break;
            }
        }
        assert!(got, "bezchybný pečovatel měl získat skrytou podobu, skončil jako {:?}", p.kind);
    }

    #[test]
    fn hidden_forms_of_new_lines() {
        for (i, line) in Line::ALL.into_iter().enumerate() {
            let mut p = Pet::with_line(1, 8 * 60, 11 + i as u64, vec![], Some(line));
            let mut got = false;
            for _ in 0..(16 * 1440) {
                p.step();
                carer(&mut p);
                if p.kind == Kind::X(line, Form::Hidden) {
                    got = true;
                    break;
                }
                if p.dead {
                    break;
                }
            }
            assert!(got, "{line:?}: skrytá podoba nevznikla, skončil jako {:?} (chyby {}/{})", p.kind, p.care, p.disc_m);
        }
    }

    #[test]
    fn save_roundtrip() {
        let mut p = pet(2);
        for _ in 0..500 {
            p.step();
        }
        let s = serde_json::to_string(&p).unwrap();
        let q: Pet = serde_json::from_str(&s).unwrap();
        assert_eq!(q.min, p.min);
        assert_eq!(q.kind, p.kind);
        assert_eq!(q.log.len(), p.log.len());
    }

    #[test]
    fn catch_up_is_capped() {
        let mut p = pet(4);
        p.catch_up(100_000);
        assert_eq!(p.min, 1440);
    }
}
