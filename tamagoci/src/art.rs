//! Vektorové postavičky kreslené přímo přes egui Painter: vyhlazené tvary,
//! stínování vrstvami, oči s odlesky, animované části. Nezávisí na rozlišení.
//!
//! Souřadnice postavy jsou v „jednotkách“: počátek je střed podlahy pod postavou,
//! osa y míří dolů (jako v egui), tedy tělo má záporné y. `u` je počet pixelů na jednotku.

mod lines;

use crate::game::Kind;
use eframe::egui::{Color32, Painter, Pos2, Shape, Stroke, vec2};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub struct Pose {
    /// výška výskoku (jednotky)
    pub jump: f32,
    /// −0.2..0.2; kladné = zploštění (dopad), záporné = natažení
    pub squash: f32,
    /// 0..1 otevřená pusa
    pub open: f32,
    /// 0..1 zavřená víčka
    pub blink: f32,
    /// pohled (−1..1)
    pub look: (f32, f32),
    /// 0..1 zvednuté ruce
    pub arms_up: f32,
    /// zrcadlit doprava/doleva
    pub flip: bool,
    /// fáze kroku (rad), 0 = stojí
    pub walk: f32,
    pub tongue: bool,
    /// naklonění celé postavy (rad)
    pub tilt: f32,
    /// spí (zavřené oči)
    pub sleepy: bool,
    pub sick: bool,
    /// vejce: 0..1 praskliny
    pub crack: f32,
    /// čas v sekundách pro nekonečné animace (tykadla, třpyt)
    pub t: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Pose {
            jump: 0.0,
            squash: 0.0,
            open: 0.0,
            blink: 0.0,
            look: (0.0, 0.0),
            arms_up: 0.0,
            flip: false,
            walk: 0.0,
            tongue: false,
            tilt: 0.0,
            sleepy: false,
            sick: false,
            crack: 0.0,
            t: 0.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Eyes {
    Dot,
    Glasses,
    Mask,
    Slit,
    Angry,
    Star,
    Stalks,
    Brows,
}
#[derive(Clone, Copy, PartialEq)]
enum Ears {
    None,
    Point,
    Round,
}
#[derive(Clone, Copy, PartialEq)]
enum Ant {
    None,
    Bulb,
    Whisk,
}
#[derive(Clone, Copy, PartialEq)]
enum Mouth {
    Small,
    Big,
    Droop,
}
#[derive(Clone, Copy, PartialEq)]
enum Extra {
    None,
    Tail,
    Shell,
    Beard,
    StarMark,
    Tongue,
    Elytra,
    Tuft,
}

struct Spec {
    rx: f32,
    ry: f32,
    body: Color32,
    belly: Option<Color32>,
    accent: Color32,
    eyes: Eyes,
    ears: Ears,
    ant: Ant,
    mouth: Mouth,
    extra: Extra,
    cheeks: bool,
    arms: bool,
    feet: bool,
    teeth: bool,
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn spec(kind: Kind) -> Spec {
    let base = |rx, ry, body, belly, accent| Spec {
        rx,
        ry,
        body,
        belly,
        accent,
        eyes: Eyes::Dot,
        ears: Ears::None,
        ant: Ant::None,
        mouth: Mouth::Small,
        extra: Extra::None,
        cheeks: false,
        arms: true,
        feet: true,
        teeth: false,
    };
    match kind {
        Kind::X(..) => unreachable!("nové rody kreslí art::lines"),
        Kind::Egg => Spec { arms: false, feet: false, ..base(9.0, 11.5, rgb(252, 244, 222), None, rgb(240, 150, 170)) },
        Kind::Baby => Spec { cheeks: true, arms: false, feet: false, extra: Extra::Tuft, ..base(6.6, 5.8, rgb(255, 176, 200), None, rgb(240, 130, 165)) },
        Kind::Child => Spec { cheeks: true, extra: Extra::Tuft, ..base(9.0, 8.2, rgb(255, 214, 96), Some(rgb(255, 240, 176)), rgb(240, 172, 64)) },
        Kind::Kulatak => Spec { cheeks: true, ears: Ears::Round, ..base(11.0, 9.2, rgb(124, 202, 255), Some(rgb(214, 242, 255)), rgb(72, 152, 232)) },
        Kind::Tlamoun => Spec { mouth: Mouth::Big, teeth: true, ..base(13.0, 9.4, rgb(192, 154, 255), Some(rgb(228, 210, 255)), rgb(140, 100, 222)) },
        Kind::Moudrik => Spec { cheeks: true, ant: Ant::Bulb, ..base(10.0, 13.0, rgb(122, 212, 142), Some(rgb(204, 242, 210)), rgb(70, 164, 102)) },
        Kind::Brylak => Spec { eyes: Eyes::Glasses, ears: Ears::Point, ..base(12.0, 11.0, rgb(244, 154, 92), Some(rgb(255, 226, 192)), rgb(204, 102, 52)) },
        Kind::Maskac => Spec { eyes: Eyes::Mask, ears: Ears::Round, extra: Extra::Tail, ..base(11.0, 12.0, rgb(204, 124, 208), Some(rgb(240, 208, 244)), rgb(150, 72, 164)) },
        Kind::Zrout => Spec { mouth: Mouth::Big, teeth: true, ears: Ears::Point, ..base(14.0, 10.2, rgb(236, 102, 102), Some(rgb(255, 208, 194)), rgb(192, 62, 72)) },
        Kind::Plazik => Spec { eyes: Eyes::Slit, extra: Extra::Tongue, ..base(7.6, 14.2, rgb(92, 192, 172), Some(rgb(194, 238, 224)), rgb(50, 142, 126)) },
        Kind::Svab => Spec { eyes: Eyes::Angry, ant: Ant::Whisk, extra: Extra::Elytra, ..base(13.0, 8.4, rgb(156, 124, 92), None, rgb(100, 76, 52)) },
        Kind::Hvezdon => Spec { eyes: Eyes::Star, extra: Extra::StarMark, cheeks: true, ..base(11.0, 12.0, rgb(255, 226, 96), Some(rgb(255, 247, 196)), rgb(242, 172, 44)) },
        Kind::Slimak => Spec { eyes: Eyes::Stalks, mouth: Mouth::Droop, extra: Extra::Shell, arms: false, ..base(11.0, 8.6, rgb(168, 208, 94), Some(rgb(218, 238, 164)), rgb(122, 144, 52)) },
        Kind::Starestina => Spec { eyes: Eyes::Brows, extra: Extra::Beard, ..base(10.0, 11.0, rgb(250, 246, 232), None, rgb(176, 170, 152)) },
    }
}

/// Výška postavy v jednotkách (pro umístění bublin a částic).
pub fn height(kind: Kind) -> f32 {
    if let Kind::X(l, f) = kind {
        return lines::dims(l, f).1;
    }
    let s = spec(kind);
    let extra = match s.ant {
        Ant::Bulb => 11.0,
        Ant::Whisk => 9.0,
        Ant::None => match (s.eyes, s.ears) {
            (Eyes::Stalks, _) => 11.0,
            (_, Ears::Point) => 5.0,
            (_, Ears::Round) => 2.5,
            _ => 0.0,
        },
    };
    s.ry * 2.0 + if s.feet { 1.0 } else { 0.0 } + extra
}

pub fn half_width(kind: Kind) -> f32 {
    if let Kind::X(l, f) = kind {
        return lines::dims(l, f).0;
    }
    spec(kind).rx + if spec(kind).extra == Extra::Tail { 9.0 } else { 3.0 }
}

// ---------------------------------------------------------------------------
// Kreslicí kontext
// ---------------------------------------------------------------------------

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}
fn lighten(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::WHITE, t)
}
fn darken(c: Color32, t: f32) -> Color32 {
    // ztmavení se zachováním odstínu (mírně do fialova)
    let k = 1.0 - t * 0.62;
    let f = |x: u8, add: f32| ((x as f32 * k) + add * t).clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(f(c.r(), 6.0), f(c.g(), 2.0), f(c.b(), 14.0), c.a())
}
fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

struct Ctx<'a> {
    p: &'a Painter,
    o: Pos2,
    u: f32,
    f: f32,
    tint: Option<Color32>,
    tilt: f32,
}

impl Ctx<'_> {
    fn c(&self, col: Color32) -> Color32 {
        match self.tint {
            Some(t) => mix(col, t, 0.34),
            None => col,
        }
    }
    /// Jednotky → obrazovka (zrcadlení a náklon kolem paty postavy).
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        let x = x * self.f;
        let (s, c) = self.tilt.sin_cos();
        let (rx, ry) = (x * c - y * s, x * s + y * c);
        Pos2::new(self.o.x + rx * self.u, self.o.y + ry * self.u)
    }
    fn blob_pts(&self, cx: f32, cy: f32, rx: f32, ry: f32, ang: f32, egg: f32) -> Vec<Pos2> {
        let n = 40;
        let (sa, ca) = (ang * self.f).sin_cos();
        (0..n)
            .map(|i| {
                let th = i as f32 / n as f32 * TAU;
                let (st, ct) = th.sin_cos();
                let x = rx * ct * (1.0 - egg * st);
                let y = -ry * st;
                // otočení tvaru kolem jeho středu (se zrcadlením úhlu)
                let (x, y) = (x * ca - y * sa, x * sa + y * ca);
                self.pt(cx + x * self.f, cy + y)
            })
            .collect()
    }
    fn blob(&self, cx: f32, cy: f32, rx: f32, ry: f32, ang: f32, fill: Color32, stroke: Option<(f32, Color32)>) {
        let pts = self.blob_pts(cx, cy, rx, ry, ang, 0.0);
        let st = match stroke {
            Some((w, c)) => Stroke::new(w * self.u, self.c(c)),
            None => Stroke::NONE,
        };
        self.p.add(Shape::convex_polygon(pts, self.c(fill), st));
    }
    fn egg_blob(&self, cx: f32, cy: f32, rx: f32, ry: f32, ang: f32, egg: f32, fill: Color32, stroke: Option<(f32, Color32)>) {
        let pts = self.blob_pts(cx, cy, rx, ry, ang, egg);
        let st = match stroke {
            Some((w, c)) => Stroke::new(w * self.u, self.c(c)),
            None => Stroke::NONE,
        };
        self.p.add(Shape::convex_polygon(pts, self.c(fill), st));
    }
    fn circle(&self, cx: f32, cy: f32, r: f32, fill: Color32) {
        self.blob(cx, cy, r, r, 0.0, fill, None);
    }
    fn line(&self, pts: &[(f32, f32)], w: f32, col: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        self.p.add(Shape::line(v, Stroke::new(w * self.u, self.c(col))));
    }
    fn poly(&self, pts: &[(f32, f32)], fill: Color32, stroke: Option<(f32, Color32)>) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        let st = match stroke {
            Some((w, c)) => Stroke::new(w * self.u, self.c(c)),
            None => Stroke::NONE,
        };
        self.p.add(Shape::convex_polygon(v, self.c(fill), st));
    }
    /// Tělo s plynulým stínováním: obrys, tmavý okraj → světlé jádro posunuté nahoru-doleva.
    fn shaded(&self, cx: f32, cy: f32, rx: f32, ry: f32, egg: f32, base: Color32, outline: Color32) {
        let o = 0.7;
        self.egg_blob(cx, cy, rx + o, ry + o, 0.0, egg, outline, None);
        let n = 9;
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let col = mix(darken(base, 0.17), lighten(base, 0.30), t.powf(0.8));
            let sc = 1.0 - 0.62 * t;
            self.egg_blob(cx - rx * 0.20 * t, cy - ry * 0.26 * t, rx * sc, ry * sc, 0.0, egg, col, None);
        }
        // odlesk
        self.blob(cx - rx * 0.42, cy - ry * 0.58, rx * 0.20, ry * 0.11, -0.55, alpha(Color32::WHITE, 120), None);
    }
}

// ---------------------------------------------------------------------------
// Postavy
// ---------------------------------------------------------------------------

/// Nakreslí postavu. `origin` = střed podlahy pod postavou, `u` = pixelů na jednotku.
pub fn draw_pet(p: &Painter, kind: Kind, origin: Pos2, u: f32, pose: &Pose, tint: Option<Color32>) {
    if let Kind::X(l, f) = kind {
        lines::draw_x(p, l, f, origin, u, pose, tint);
        return;
    }
    let s = spec(kind);
    let cx = Ctx { p, o: origin, u, f: if pose.flip { -1.0 } else { 1.0 }, tint, tilt: pose.tilt };
    let breathe = (pose.t * 2.2).sin() * 0.025;
    let sq = pose.squash + breathe;
    let (rx, ry) = (s.rx * (1.0 + sq), s.ry * (1.0 - sq));
    let fh = if s.feet { 1.2 } else { 0.0 };
    let jump = pose.jump;

    // stín na podlaze (neotáčí se, zmenšuje se při výskoku)
    {
        let k = 1.0 - (jump / 18.0).clamp(0.0, 0.5);
        let pts: Vec<Pos2> = (0..32)
            .map(|i| {
                let th = i as f32 / 32.0 * TAU;
                Pos2::new(origin.x + th.cos() * rx * 0.95 * k * u, origin.y + th.sin() * 1.5 * k * u)
            })
            .collect();
        p.add(Shape::convex_polygon(pts, Color32::from_black_alpha(52), Stroke::NONE));
    }

    // všechny další souřadnice jsou posunuté o výskok
    let cy = -(ry + fh) - jump;
    let body = s.body;
    let outline = darken(body, 0.62);

    if kind == Kind::Egg {
        draw_egg(&cx, &s, pose, jump);
        return;
    }

    // ---- za tělem ----
    let top_at = |x: f32| cy - ry * (1.0 - (x / rx).powi(2)).max(0.0).sqrt();
    match s.ears {
        Ears::Point => {
            for sg in [-1.0f32, 1.0] {
                let x = sg * rx * 0.55;
                let yt = top_at(x);
                let flick = if kind == Kind::Brylak { (pose.t * 3.0 + sg).sin() * 0.25 } else { 0.0 };
                cx.poly(&[(x - 3.0, yt + 2.0), (x + sg * 0.8 + flick, yt - 6.2), (x + 3.0, yt + 2.0)], s.accent, Some((0.6, outline)));
                cx.poly(&[(x - 1.4, yt + 1.2), (x + sg * 0.6 + flick * 0.7, yt - 3.8), (x + 1.4, yt + 1.2)], lighten(rgb(255, 170, 190), 0.1), None);
            }
        }
        Ears::Round => {
            for sg in [-1.0f32, 1.0] {
                let x = sg * rx * 0.62;
                let yt = top_at(x);
                cx.blob(x, yt - 0.2, 3.5, 3.4, 0.0, s.accent, Some((0.6, outline)));
                cx.blob(x, yt - 0.1, 2.0, 1.9, 0.0, rgb(255, 176, 196), None);
            }
        }
        Ears::None => {}
    }
    match s.ant {
        Ant::Bulb => {
            let sway = (pose.t * 2.4).sin() * 0.8;
            let yt = top_at(0.0);
            cx.line(&[(0.0, yt + 1.0), (sway * 0.5, yt - 4.0), (sway, yt - 7.0)], 0.9, s.accent);
            let (bx, by) = (sway, yt - 8.4);
            for (r, a) in [(6.0, 26u8), (4.8, 40), (3.8, 70)] {
                cx.circle(bx, by, r, alpha(rgb(255, 232, 96), a));
            }
            cx.circle(bx, by, 3.0, rgb(255, 236, 120));
            cx.circle(bx - 0.8, by - 0.9, 1.0, alpha(Color32::WHITE, 200));
        }
        Ant::Whisk => {
            let yt = top_at(0.0);
            for sg in [-1.0f32, 1.0] {
                let mut pts = vec![];
                for i in 0..=14 {
                    let s2 = i as f32 / 14.0;
                    let wob = (pose.t * 4.0 + sg + s2 * 3.0).sin() * 0.5 * s2;
                    pts.push((sg * (rx * 0.30 + 11.0 * s2 + wob), yt - 11.0 * s2 + 5.0 * s2 * s2));
                }
                cx.line(&pts, 0.45, rgb(70, 52, 38));
            }
        }
        Ant::None => {}
    }
    if s.extra == Extra::Tail {
        let wag = (pose.t * 3.0).sin() * 1.2;
        let mut pts = vec![];
        for i in 0..=18 {
            let t = i as f32 / 18.0;
            pts.push((rx * 0.75 + 11.0 * t + 1.6 * (t * 6.0).sin(), cy + ry * 0.55 - 13.0 * t * t - wag * t));
        }
        let end = *pts.last().unwrap();
        cx.line(&pts, 2.6, outline);
        cx.line(&pts, 1.8, s.accent);
        cx.circle(end.0, end.1, 2.0, rgb(255, 232, 100));
        cx.circle(end.0 - 0.5, end.1 - 0.5, 0.7, alpha(Color32::WHITE, 200));
    }
    if s.eyes == Eyes::Stalks {
        for sg in [-1.0f32, 1.0] {
            let sway = (pose.t * 1.8 + sg * 1.3).sin() * 0.9;
            let x0 = sg * rx * 0.38;
            let y0 = top_at(x0);
            let (xe, ye) = (x0 + sg * 1.4 + sway, y0 - 8.4);
            cx.line(&[(x0, y0 + 1.0), (x0 + sway * 0.4, y0 - 4.0), (xe, ye + 1.0)], 2.2, outline);
            cx.line(&[(x0, y0 + 1.0), (x0 + sway * 0.4, y0 - 4.0), (xe, ye + 1.0)], 1.5, s.accent);
            cx.blob(xe, ye, 3.4, 3.4, 0.0, Color32::WHITE, Some((0.5, outline)));
            if pose.sleepy || pose.blink > 0.5 {
                cx.line(&[(xe - 2.0, ye), (xe, ye + 0.8), (xe + 2.0, ye)], 0.5, rgb(52, 48, 66));
            } else {
                cx.circle(xe + pose.look.0 * 1.0, ye + pose.look.1 * 0.8, 1.8, rgb(35, 35, 55));
                cx.circle(xe + pose.look.0 * 1.0 - 0.6, ye - 0.6, 0.55, Color32::WHITE);
            }
        }
    }
    if s.extra == Extra::Tuft {
        let yt = top_at(0.0);
        let sw = (pose.t * 2.0).sin() * 0.5;
        for (dx, h) in [(-1.2, 3.2), (0.0, 4.4), (1.2, 3.0)] {
            cx.line(&[(dx, yt + 0.8), (dx * 1.6 + sw, yt - h)], 0.9, s.accent);
        }
    }

    // ---- tělo ----
    cx.shaded(0.0, cy, rx, ry, 0.0, body, outline);
    if let Some(b) = s.belly {
        cx.blob(0.0, cy + ry * 0.28, rx * 0.62, ry * 0.60, 0.0, b, None);
        cx.blob(-rx * 0.12, cy + ry * 0.12, rx * 0.40, ry * 0.30, 0.0, alpha(Color32::WHITE, 70), None);
    }
    match s.extra {
        Extra::None | Extra::Tail | Extra::Tuft | Extra::StarMark | Extra::Tongue => {}
        Extra::Elytra => {
            cx.line(&[(0.0, cy - ry * 0.95), (0.0, cy + ry * 0.98)], 0.45, alpha(outline, 200));
            for sg in [-1.0f32, 1.0] {
                cx.blob(sg * rx * 0.46, cy - ry * 0.25, rx * 0.2, ry * 0.5, sg * 0.25, alpha(Color32::WHITE, 46), None);
            }
        }
        Extra::Shell => {
            let (sx, sy) = (-rx * 0.52, cy - ry * 0.30);
            cx.shaded(sx, sy, rx * 0.56, ry * 0.82, 0.0, s.accent, darken(s.accent, 0.55));
            let mut spiral = vec![];
            for i in 0..=36 {
                let t = i as f32 / 36.0;
                let a = t * 3.4 * PI;
                spiral.push((sx + (rx * 0.42) * (1.0 - t) * a.cos(), sy + (ry * 0.62) * (1.0 - t) * a.sin()));
            }
            cx.line(&spiral, 0.5, darken(s.accent, 0.5));
        }
        Extra::Beard => {}
    }
    if kind == Kind::Plazik {
        for k in 0..4 {
            let y = cy - ry * 0.55 + k as f32 * ry * 0.38;
            for sg in [-1.0f32, 1.0] {
                cx.blob(sg * rx * 0.74, y, 1.6, 0.8, 0.0, alpha(s.accent, 200), None);
            }
        }
    }

    // ---- nohy ----
    if s.feet {
        for (i, sg) in [-1.0f32, 1.0].iter().enumerate() {
            let ph = pose.walk + if i == 0 { 0.0 } else { PI };
            let lift = if pose.walk != 0.0 { ph.sin().max(0.0) * 1.4 } else { 0.0 };
            cx.blob(sg * rx * 0.46, -0.9 - lift - jump, 3.2, 1.7, 0.0, s.accent, Some((0.5, outline)));
        }
    }
    // ---- ruce ----
    if s.arms {
        let up = pose.arms_up;
        let wave = (pose.t * 9.0).sin() * 0.25 * up;
        for sg in [-1.0f32, 1.0] {
            let (ax, ay) = (sg * (rx - 0.3 + up * 1.4), cy + ry * 0.14 - up * ry * 0.62);
            let ang = sg * (0.35 + up * (-1.6)) + wave * sg;
            cx.blob(ax, ay, 2.1, 3.6, ang, s.accent, Some((0.5, outline)));
        }
    }

    // ---- obličej ----
    let ex = rx * 0.38;
    let ey = cy - ry * 0.16;
    let er = (rx * 0.165).clamp(1.45, 2.5);
    let ery = er * 1.28;
    let my = cy + ry * 0.36;
    let ink = rgb(52, 48, 66);
    let closed = pose.sleepy || pose.sick || pose.blink > 0.55;
    if s.eyes == Eyes::Mask {
        cx.blob(0.0, ey, ex + er * 2.1, ery * 1.55, 0.0, rgb(58, 40, 72), None);
    }
    if s.eyes != Eyes::Stalks {
        for sg in [-1.0f32, 1.0] {
            let x = sg * ex;
            if closed {
                let pts: Vec<(f32, f32)> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0 * 2.0 - 1.0;
                        (x + t * er * 1.1, ey + er * 0.35 * (1.0 - t * t))
                    })
                    .collect();
                cx.line(&pts, 0.5, if s.eyes == Eyes::Mask { Color32::WHITE } else { ink });
                if pose.sick {
                    cx.blob(x, ey + er * 1.7, er * 0.9, er * 0.35, 0.0, alpha(rgb(120, 90, 150), 90), None);
                }
            } else {
                let (er2, ery2) = (er, ery * (1.0 - pose.blink * 0.8));
                let eye_col = if s.eyes == Eyes::Slit { rgb(255, 226, 90) } else { Color32::WHITE };
                cx.blob(x, ey, er2, ery2, 0.0, eye_col, Some((0.4, darken(body, 0.5))));
                let (lx, ly) = (pose.look.0 * er * 0.38, pose.look.1 * er * 0.3);
                match s.eyes {
                    Eyes::Slit => {
                        cx.blob(x + lx, ey, er * 0.28, ery2 * 0.95, 0.0, ink, None);
                    }
                    Eyes::Star => {
                        cx.circle(x + lx, ey + ly + er * 0.25, er * 0.78, rgb(255, 176, 40));
                        cx.circle(x + lx, ey + ly + er * 0.25, er * 0.5, ink);
                        star(&cx, x + lx - er * 0.25, ey + ly - er * 0.1, er * 0.42, er * 0.15, Color32::WHITE);
                    }
                    _ => {
                        cx.circle(x + lx, ey + ly + er * 0.22, er * 0.72, darken(s.accent, 0.35));
                        cx.circle(x + lx, ey + ly + er * 0.22, er * 0.50, ink);
                        cx.circle(x + lx - er * 0.26, ey + ly - er * 0.15, er * 0.26, Color32::WHITE);
                        cx.circle(x + lx + er * 0.2, ey + ly + er * 0.5, er * 0.12, alpha(Color32::WHITE, 200));
                    }
                }
            }
        }
    }
    match s.eyes {
        Eyes::Glasses => {
            for sg in [-1.0f32, 1.0] {
                let x = sg * ex;
                let r = er * 1.55;
                cx.blob(x, ey, r, r, 0.0, alpha(rgb(200, 230, 255), 50), Some((0.5, ink)));
                cx.blob(x - r * 0.35, ey - r * 0.4, r * 0.28, r * 0.12, -0.7, alpha(Color32::WHITE, 170), None);
                cx.line(&[(sg * (ex + r), ey - 0.2), (sg * (rx - 0.4), ey - 0.6)], 0.4, ink);
            }
            cx.line(&[(-ex + er * 1.5, ey - 0.2), (0.0, ey - 0.7), (ex - er * 1.5, ey - 0.2)], 0.4, ink);
        }
        Eyes::Angry => {
            for sg in [-1.0f32, 1.0] {
                cx.line(&[(sg * (ex + er * 1.3), ey - er * 1.9), (sg * (ex - er * 0.9), ey - er * 0.9)], 0.75, ink);
            }
        }
        Eyes::Brows => {
            for sg in [-1.0f32, 1.0] {
                cx.blob(sg * ex, ey - er * 1.75, er * 1.55, er * 0.62, sg * -0.25, rgb(250, 248, 242), Some((0.35, rgb(160, 156, 140))));
            }
        }
        _ => {}
    }
    if s.cheeks {
        for sg in [-1.0f32, 1.0] {
            cx.blob(sg * (ex + er * 1.35), ey + ery * 1.35, er * 0.95, er * 0.55, 0.0, alpha(rgb(255, 120, 150), 150), None);
        }
    }

    // ---- pusa ----
    let w = match s.mouth {
        Mouth::Big => 4.6,
        _ => 2.2,
    };
    let open = pose.open;
    if open > 0.05 {
        let (mw, mh) = (w * 0.9, (1.3 + 1.7 * open) * if s.mouth == Mouth::Big { 1.35 } else { 1.0 });
        cx.blob(0.0, my + mh * 0.3, mw, mh, 0.0, rgb(135, 40, 66), Some((0.35, ink)));
        cx.blob(0.0, my + mh * 0.75, mw * 0.62, mh * 0.42, 0.0, rgb(246, 122, 148), None);
        if s.teeth {
            for sg in [-1.0f32, 1.0] {
                cx.poly(&[(sg * mw * 0.7 - 0.6, my - mh * 0.55), (sg * mw * 0.7 + 0.6, my - mh * 0.55), (sg * mw * 0.7, my - mh * 0.55 + 1.5)], Color32::WHITE, None);
            }
        }
    } else {
        let d = if s.mouth == Mouth::Big { 1.4 } else { 0.9 };
        let sign = if s.mouth == Mouth::Droop { -1.0 } else { 1.0 };
        let pts: Vec<(f32, f32)> = (0..=12)
            .map(|i| {
                let t = i as f32 / 12.0 * 2.0 - 1.0;
                (t * w, my + sign * d * (1.0 - t * t) - if sign < 0.0 { d } else { 0.0 })
            })
            .collect();
        cx.line(&pts, 0.5, rgb(120, 40, 62));
        if s.teeth {
            for sg in [-1.0f32, 1.0] {
                cx.poly(&[(sg * w * 0.5 - 0.7, my + d * 0.7), (sg * w * 0.5 + 0.7, my + d * 0.7), (sg * w * 0.5, my + d * 0.7 + 1.5)], Color32::WHITE, Some((0.2, rgb(170, 150, 150))));
            }
        }
    }
    if s.extra == Extra::Tongue && pose.tongue {
        let wig = (pose.t * 18.0).sin() * 0.4;
        let tip = my + 5.2;
        cx.line(&[(0.0, my + 0.8), (wig, my + 3.0), (wig, tip)], 0.55, rgb(240, 100, 130));
        cx.line(&[(wig, tip), (wig - 0.9, tip + 1.1)], 0.45, rgb(240, 100, 130));
        cx.line(&[(wig, tip), (wig + 0.9, tip + 1.1)], 0.45, rgb(240, 100, 130));
    }

    // ---- doplňky přes obličej ----
    match s.extra {
        Extra::StarMark => {
            let (sx, sy) = (0.0, cy - ry * 0.58);
            for (r, a) in [(5.4, 28u8), (4.2, 46)] {
                cx.circle(sx, sy, r, alpha(rgb(255, 240, 150), a));
            }
            star(&cx, sx, sy, 2.7, 1.1, rgb(255, 250, 200));
            for k in 0..4 {
                let a = pose.t * 1.1 + k as f32 * TAU / 4.0;
                let (ox, oy) = (a.cos() * (rx + 4.0), cy + a.sin() * (ry + 3.0) * 0.8);
                let tw = ((pose.t * 3.0 + k as f32 * 1.7).sin() * 0.5 + 0.5) * 0.9 + 0.3;
                star(&cx, ox, oy, 1.7 * tw, 0.5 * tw, rgb(255, 238, 140));
            }
        }
        Extra::Beard => {
            let ys = my - 0.8;
            cx.poly(
                &[(-rx * 0.74, ys), (-rx * 0.6, my + ry * 0.45), (-rx * 0.28, cy + ry * 0.92), (0.0, cy + ry * 1.02), (rx * 0.28, cy + ry * 0.92), (rx * 0.6, my + ry * 0.45), (rx * 0.74, ys)],
                rgb(252, 252, 250),
                Some((0.45, rgb(170, 166, 150))),
            );
            for k in 0..3 {
                let y = my + ry * (0.22 + 0.2 * k as f32);
                cx.line(&[(-rx * 0.4, y), (-rx * 0.1, y + 0.7)], 0.3, rgb(200, 196, 184));
                cx.line(&[(rx * 0.4, y), (rx * 0.1, y + 0.7)], 0.3, rgb(200, 196, 184));
            }
            for sg in [-1.0f32, 1.0] {
                cx.blob(sg * 2.2, my - 0.9, 2.6, 1.0, sg * 0.35, rgb(252, 252, 250), Some((0.3, rgb(170, 166, 150))));
            }
            // hůl
            let hx = rx + 3.2;
            cx.line(&[(hx, cy + ry * 0.2), (hx + 0.4, -0.2 - jump)], 0.9, rgb(120, 82, 52));
            cx.line(&[(hx - 1.6, cy + ry * 0.12), (hx - 0.4, cy + ry * 0.0), (hx + 1.4, cy + ry * 0.1)], 0.9, rgb(120, 82, 52));
        }
        _ => {}
    }
    // nemoc: potící se kapka
    if pose.sick {
        let k = (pose.t * 1.5).fract();
        cx.blob(rx * 0.7, cy - ry * 0.7 + k * 4.0, 0.9, 1.4, 0.0, alpha(rgb(130, 200, 255), (220.0 * (1.0 - k)) as u8), None);
    }
}

fn star(cx: &Ctx, x: f32, y: f32, ro: f32, ri: f32, col: Color32) {
    let mut pts = vec![];
    for i in 0..8 {
        let a = i as f32 * PI / 4.0 - PI / 2.0;
        let r = if i % 2 == 0 { ro } else { ri };
        pts.push((x + a.cos() * r, y + a.sin() * r));
    }
    // konvexní polygon neumí konkávní hvězdu: poskládáme z kosočtverců
    cx.poly(&[pts[0], pts[1], pts[7]], col, None);
    cx.poly(&[pts[2], pts[1], pts[3]], col, None);
    cx.poly(&[pts[4], pts[3], pts[5]], col, None);
    cx.poly(&[pts[6], pts[5], pts[7]], col, None);
    cx.poly(&[pts[1], pts[3], pts[5], pts[7]], col, None);
}

fn draw_egg(cx: &Ctx, s: &Spec, pose: &Pose, jump: f32) {
    let (rx, ry) = (s.rx, s.ry);
    let cy = -ry + 0.6 - jump;
    let outline = rgb(150, 126, 96);
    cx.shaded(0.0, cy, rx, ry, 0.14, s.body, outline);
    for (a, b, r, c) in [(-3.2, -3.0, 1.9, s.accent), (3.0, 1.5, 2.3, rgb(150, 200, 240)), (-2.0, 4.2, 1.6, rgb(160, 220, 170)), (3.6, -5.2, 1.4, s.accent), (0.2, -7.0, 1.2, rgb(150, 200, 240)), (-4.4, 0.6, 1.1, rgb(250, 200, 120))] {
        cx.blob(a, cy + b, r, r * 0.9, 0.0, alpha(c, 220), None);
    }
    if pose.crack > 0.0 {
        let pts = [(-3.0, -2.0), (-1.4, -3.4), (0.2, -1.8), (1.6, -3.4), (3.2, -2.0)];
        let n = ((pts.len() as f32) * pose.crack).ceil() as usize;
        let v: Vec<(f32, f32)> = pts.iter().take(n.max(2)).map(|&(x, y)| (x, cy + y)).collect();
        cx.line(&v, 0.5, rgb(70, 56, 50));
    }
}

/// Duch zemřelého mazlíčka.
pub fn draw_ghost(p: &Painter, origin: Pos2, u: f32, t: f32) {
    let bob = (t * 1.6).sin() * 1.2;
    let cy = -14.0 + bob;
    let mut pts: Vec<Pos2> = vec![];
    for i in 0..=20 {
        let a = PI + i as f32 / 20.0 * PI;
        pts.push(Pos2::new(origin.x + a.cos() * 7.5 * u, origin.y + (cy + a.sin() * 8.0) * u));
    }
    for i in 0..=8 {
        let x = 7.5 - i as f32 * (15.0 / 8.0);
        let wave = (t * 3.0 + i as f32).sin() * 0.5;
        pts.push(Pos2::new(origin.x + x * u, origin.y + (cy + 7.0 + if i % 2 == 0 { 2.2 } else { 0.0 } + wave) * u));
    }
    p.add(Shape::Path(eframe::epaint::PathShape::convex_polygon(pts, Color32::from_rgba_unmultiplied(236, 242, 255, 190), Stroke::new(0.5 * u, Color32::from_rgba_unmultiplied(150, 165, 210, 220)))));
    let ink = rgb(70, 70, 100);
    for sg in [-1.0f32, 1.0] {
        p.circle_filled(Pos2::new(origin.x + sg * 2.8 * u, origin.y + (cy - 1.0) * u), 1.2 * u, ink);
    }
    p.circle_filled(Pos2::new(origin.x, origin.y + (cy + 3.0) * u), 1.1 * u, ink);
    // záře
    p.circle_filled(Pos2::new(origin.x, origin.y + cy * u), 11.0 * u, Color32::from_rgba_unmultiplied(220, 230, 255, 18));
    let _ = vec2(0.0, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Form, Line};
    use eframe::egui::{Context, LayerId};

    #[test]
    fn every_kind_draws_in_many_poses() {
        let ctx = Context::default();
        let p = ctx.layer_painter(LayerId::background());
        for k in [Kind::Egg].into_iter().chain(Kind::full_album()).chain(Line::ALL.map(|l| Kind::X(l, Form::Egg))) {
            for (i, flip) in [false, true].into_iter().enumerate() {
                let pose = Pose { jump: 3.0, squash: 0.1, open: 1.0, blink: 0.3, arms_up: 1.0, flip, walk: 1.0 + i as f32, tongue: true, tilt: 0.1, sick: i == 1, crack: 1.0, t: 1.3, ..Default::default() };
                draw_pet(&p, k, Pos2::new(200.0, 300.0), 8.0, &pose, Some(Color32::from_rgb(80, 120, 60)));
            }
            assert!(height(k) > 5.0 && half_width(k) > 4.0);
        }
        draw_ghost(&p, Pos2::new(100.0, 100.0), 8.0, 1.0);
    }
}
