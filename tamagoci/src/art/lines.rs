//! Nové rody postaviček s úplně jinou stavbou těla: ptáček, rybka, robot, houbička a dráček.
//! Každý rod má vlastní vejce, mládě, dítě, náctiletého a tři dospělé podoby (podle péče).
//! Kreslí se v „návrhových jednotkách“ a celá postava se pak zmenší podle stupně vývoje.

use super::*;
use crate::game::{Form, Line};

struct Look {
    /// měřítko podle stupně vývoje
    s: f32,
    a: Color32,
    b: Color32,
    c: Color32,
    d: Color32,
    e: Color32,
}

fn scale(f: Form) -> f32 {
    match f {
        Form::Egg => 1.0,
        Form::Baby => 0.55,
        Form::Child => 0.72,
        Form::Teen => 0.88,
        Form::Good => 1.05,
        Form::Hidden => 1.1,
        Form::Mid => 0.98,
        Form::Bad => 0.92,
    }
}

fn look(l: Line, f: Form) -> Look {
    let s = scale(f);
    let (a, b, c, d, e) = match (l, f) {
        // ptáček: tělo, bříško, zobák/nohy, křídla, hřebínek
        (Line::Ptacek, Form::Baby) => (rgb(255, 232, 130), rgb(255, 248, 200), rgb(255, 170, 60), rgb(250, 210, 100), rgb(255, 200, 80)),
        (Line::Ptacek, Form::Child) => (rgb(255, 214, 80), rgb(255, 240, 170), rgb(255, 150, 50), rgb(244, 190, 60), rgb(250, 170, 50)),
        (Line::Ptacek, Form::Teen) => (rgb(206, 160, 108), rgb(244, 226, 196), rgb(240, 150, 60), rgb(170, 124, 80), rgb(150, 100, 60)),
        (Line::Ptacek, Form::Good) => (rgb(90, 200, 120), rgb(200, 240, 170), rgb(255, 196, 60), rgb(60, 130, 230), rgb(240, 70, 70)),
        (Line::Ptacek, Form::Mid) => (rgb(176, 136, 96), rgb(236, 220, 196), rgb(240, 160, 70), rgb(130, 96, 66), rgb(110, 78, 52)),
        (Line::Ptacek, Form::Hidden) => (rgb(255, 140, 40), rgb(255, 224, 130), rgb(255, 200, 60), rgb(255, 90, 40), rgb(255, 230, 90)),
        (Line::Ptacek, _) => (rgb(70, 74, 100), rgb(110, 116, 150), rgb(120, 120, 130), rgb(48, 50, 72), rgb(40, 42, 62)),
        // rybka: tělo, bříško, ploutve, doplňková, skvrny
        (Line::Rybka, Form::Baby) => (rgb(255, 196, 214), rgb(255, 236, 244), rgb(255, 160, 190), rgb(255, 214, 226), rgb(255, 255, 255)),
        (Line::Rybka, Form::Child) => (rgb(255, 160, 80), rgb(255, 224, 170), rgb(255, 110, 60), rgb(255, 190, 110), rgb(255, 255, 255)),
        (Line::Rybka, Form::Teen) => (rgb(110, 190, 190), rgb(214, 242, 232), rgb(70, 140, 170), rgb(150, 210, 210), rgb(60, 110, 140)),
        (Line::Rybka, Form::Good) => (rgb(255, 150, 70), rgb(255, 246, 232), rgb(255, 90, 140), rgb(90, 190, 255), rgb(255, 255, 255)),
        (Line::Rybka, Form::Mid) => (rgb(196, 170, 70), rgb(240, 226, 160), rgb(160, 130, 50), rgb(210, 190, 100), rgb(140, 110, 40)),
        (Line::Rybka, Form::Hidden) => (rgb(255, 200, 50), rgb(255, 244, 190), rgb(255, 170, 40), rgb(255, 225, 120), rgb(255, 255, 255)),
        (Line::Rybka, _) => (rgb(84, 100, 120), rgb(230, 90, 80), rgb(60, 72, 92), rgb(110, 128, 150), rgb(255, 255, 255)),
        // robot: tělo, panely, akcent, obrazovka, LED
        (Line::Robot, Form::Baby) => (rgb(120, 200, 140), rgb(190, 236, 200), rgb(60, 140, 90), rgb(30, 50, 44), rgb(150, 255, 190)),
        (Line::Robot, Form::Child) => (rgb(222, 150, 100), rgb(246, 210, 176), rgb(160, 90, 50), rgb(46, 36, 34), rgb(255, 210, 120)),
        (Line::Robot, Form::Teen) => (rgb(130, 160, 200), rgb(200, 220, 240), rgb(70, 100, 150), rgb(30, 38, 56), rgb(120, 220, 255)),
        (Line::Robot, Form::Good) => (rgb(226, 234, 244), rgb(255, 255, 255), rgb(90, 170, 230), rgb(24, 34, 54), rgb(100, 240, 255)),
        (Line::Robot, Form::Mid) => (rgb(250, 200, 60), rgb(255, 232, 150), rgb(230, 130, 30), rgb(40, 36, 30), rgb(255, 230, 90)),
        (Line::Robot, Form::Hidden) => (rgb(240, 208, 110), rgb(255, 244, 200), rgb(255, 150, 50), rgb(24, 30, 52), rgb(255, 240, 120)),
        (Line::Robot, _) => (rgb(150, 130, 116), rgb(190, 170, 150), rgb(110, 70, 50), rgb(36, 32, 30), rgb(255, 110, 70)),
        // houbička: stopka, světlá část, třeň/prstenec, klobouk, skvrny
        (Line::Houba, Form::Baby) => (rgb(250, 238, 214), rgb(255, 250, 236), rgb(120, 190, 90), rgb(230, 190, 150), rgb(255, 255, 255)),
        (Line::Houba, Form::Child) => (rgb(246, 232, 204), rgb(255, 248, 230), rgb(150, 110, 70), rgb(176, 118, 72), rgb(220, 180, 130)),
        (Line::Houba, Form::Teen) => (rgb(240, 228, 206), rgb(255, 248, 232), rgb(126, 96, 70), rgb(150, 112, 84), rgb(104, 76, 56)),
        (Line::Houba, Form::Good) => (rgb(250, 244, 226), rgb(255, 252, 240), rgb(220, 150, 150), rgb(226, 52, 60), rgb(255, 255, 255)),
        (Line::Houba, Form::Mid) => (rgb(226, 204, 160), rgb(246, 232, 196), rgb(168, 132, 90), rgb(214, 188, 140), rgb(170, 140, 100)),
        (Line::Houba, Form::Hidden) => (rgb(240, 230, 255), rgb(255, 255, 255), rgb(190, 140, 255), rgb(110, 84, 214), rgb(255, 240, 150)),
        (Line::Houba, _) => (rgb(120, 170, 110), rgb(176, 214, 150), rgb(70, 120, 80), rgb(94, 150, 100), rgb(200, 230, 140)),
        // dráček: tělo, bříško, trny/rohy, blány, oči
        (Line::Drak, Form::Baby) => (rgb(255, 170, 110), rgb(255, 226, 180), rgb(240, 120, 70), rgb(255, 150, 120), rgb(255, 220, 100)),
        (Line::Drak, Form::Child) => (rgb(150, 214, 110), rgb(222, 244, 170), rgb(90, 160, 70), rgb(190, 230, 130), rgb(255, 230, 100)),
        (Line::Drak, Form::Teen) => (rgb(86, 190, 150), rgb(214, 244, 200), rgb(50, 130, 110), rgb(120, 210, 170), rgb(255, 230, 100)),
        (Line::Drak, Form::Good) => (rgb(232, 76, 70), rgb(255, 214, 120), rgb(255, 200, 60), rgb(250, 130, 90), rgb(255, 236, 90)),
        (Line::Drak, Form::Mid) => (rgb(70, 150, 214), rgb(200, 232, 250), rgb(40, 100, 170), rgb(110, 180, 230), rgb(255, 236, 90)),
        (Line::Drak, Form::Hidden) => (rgb(255, 210, 80), rgb(255, 245, 200), rgb(255, 120, 60), rgb(255, 170, 80), rgb(120, 230, 255)),
        (Line::Drak, _) => (rgb(124, 118, 70), rgb(190, 180, 120), rgb(84, 76, 44), rgb(150, 140, 84), rgb(230, 230, 90)),
    };
    Look { s, a, b, c, d, e }
}

/// Polovina šířky a výška postavy v jednotkách (včetně měřítka).
pub fn dims(l: Line, f: Form) -> (f32, f32) {
    let (hw, h) = match l {
        Line::Ptacek => (12.0, 24.0),
        Line::Rybka => (11.5, 30.0),
        Line::Robot => (12.5, 31.0),
        Line::Houba => (14.0, 29.0),
        Line::Drak => (15.0, 28.0),
    };
    if f == Form::Egg {
        return (9.0, 11.5);
    }
    let s = scale(f);
    (hw * s, h * s)
}

// ---------------------------------------------------------------------------
// společné součásti
// ---------------------------------------------------------------------------

const INK: Color32 = Color32::from_rgb(52, 48, 66);

fn eye(cx: &Ctx, x: f32, y: f32, r: f32, pose: &Pose, iris: Color32) {
    if pose.sleepy || pose.sick || pose.blink > 0.55 {
        let pts: Vec<(f32, f32)> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0 * 2.0 - 1.0;
                (x + t * r * 1.1, y + r * 0.35 * (1.0 - t * t))
            })
            .collect();
        cx.line(&pts, 0.5, INK);
        if pose.sick {
            cx.blob(x, y + r * 1.7, r * 0.9, r * 0.35, 0.0, alpha(rgb(120, 90, 150), 90), None);
        }
        return;
    }
    let ry = r * 1.2 * (1.0 - pose.blink * 0.8);
    cx.blob(x, y, r, ry, 0.0, Color32::WHITE, Some((0.4, darken(iris, 0.5))));
    let (lx, ly) = (pose.look.0 * r * 0.38, pose.look.1 * r * 0.3);
    cx.circle(x + lx, y + ly + r * 0.22, r * 0.72, iris);
    cx.circle(x + lx, y + ly + r * 0.22, r * 0.50, INK);
    cx.circle(x + lx - r * 0.26, y + ly - r * 0.15, r * 0.26, Color32::WHITE);
}

fn smile(cx: &Ctx, x: f32, y: f32, w: f32, pose: &Pose, teeth: bool) {
    if pose.open > 0.05 {
        let (mw, mh) = (w * 0.9, 1.2 + 1.6 * pose.open);
        cx.blob(x, y + mh * 0.3, mw, mh, 0.0, rgb(135, 40, 66), Some((0.35, INK)));
        cx.blob(x, y + mh * 0.75, mw * 0.62, mh * 0.42, 0.0, rgb(246, 122, 148), None);
    } else {
        let pts: Vec<(f32, f32)> = (0..=12)
            .map(|i| {
                let t = i as f32 / 12.0 * 2.0 - 1.0;
                (x + t * w, y + 0.9 * (1.0 - t * t))
            })
            .collect();
        cx.line(&pts, 0.5, rgb(120, 40, 62));
        if teeth {
            for sg in [-1.0f32, 1.0] {
                cx.poly(&[(x + sg * w * 0.5 - 0.7, y + 0.6), (x + sg * w * 0.5 + 0.7, y + 0.6), (x + sg * w * 0.5, y + 2.1)], Color32::WHITE, Some((0.2, rgb(170, 150, 150))));
            }
        }
    }
}

fn cheeks(cx: &Ctx, x: f32, y: f32, r: f32) {
    for sg in [-1.0f32, 1.0] {
        cx.blob(sg * x, y, r, r * 0.58, 0.0, alpha(rgb(255, 120, 150), 150), None);
    }
}

fn angry_brows(cx: &Ctx, x: f32, y: f32, r: f32) {
    for sg in [-1.0f32, 1.0] {
        cx.line(&[(sg * (x + r * 1.3), y - r * 1.9), (sg * (x - r * 0.9), y - r * 0.9)], 0.75, INK);
    }
}

fn rrect(cx: &Ctx, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, fill: Color32, stroke: Option<(f32, Color32)>) {
    let mut pts = vec![];
    for (ox, oy, a0) in [(x1 - r, y0 + r, -PI / 2.0), (x1 - r, y1 - r, 0.0), (x0 + r, y1 - r, PI / 2.0), (x0 + r, y0 + r, PI)] {
        for i in 0..=5 {
            let a = a0 + i as f32 / 5.0 * (PI / 2.0);
            pts.push((ox + a.cos() * r, oy + a.sin() * r));
        }
    }
    cx.poly(&pts, fill, stroke);
}

fn drops(cx: &Ctx, pose: &Pose, rx: f32, top: f32) {
    if pose.sick {
        let k = (pose.t * 1.5).fract();
        cx.blob(rx * 0.7, top + k * 4.0, 0.9, 1.4, 0.0, alpha(rgb(130, 200, 255), (220.0 * (1.0 - k)) as u8), None);
    }
}

// ---------------------------------------------------------------------------
// vejce
// ---------------------------------------------------------------------------

fn draw_egg(cx: &Ctx, l: Line, pose: &Pose, jump: f32) {
    let (rx, ry) = (9.0, 11.5);
    let cy = -ry + 0.6 - jump;
    let (base, outline, spot) = match l {
        Line::Ptacek => (rgb(176, 222, 240), rgb(96, 126, 150), rgb(120, 86, 60)),
        Line::Rybka => (rgb(170, 236, 232), rgb(70, 140, 150), rgb(255, 255, 255)),
        Line::Robot => (rgb(190, 198, 210), rgb(90, 98, 112), rgb(90, 220, 255)),
        Line::Houba => (rgb(226, 214, 176), rgb(120, 100, 66), rgb(104, 160, 84)),
        Line::Drak => (rgb(240, 130, 96), rgb(140, 60, 44), rgb(255, 196, 120)),
    };
    cx.shaded(0.0, cy, rx, ry, 0.14, base, outline);
    match l {
        Line::Ptacek => {
            for (a, b, r) in [(-3.2, -3.0, 0.9), (3.0, 1.5, 1.1), (-2.0, 4.2, 0.8), (3.6, -5.2, 0.7), (0.2, -7.0, 0.7), (-4.4, 0.6, 0.6), (1.0, 6.0, 0.8), (-0.6, -0.6, 0.6)] {
                cx.blob(a, cy + b, r * 1.3, r, 0.3, alpha(spot, 220), None);
            }
        }
        Line::Rybka => {
            for k in 0..4 {
                let y = cy - 6.0 + k as f32 * 4.0;
                let pts: Vec<(f32, f32)> = (0..=10).map(|i| (-6.0 + i as f32 * 1.2, y + (i as f32 * 1.1 + k as f32).sin() * 0.9)).collect();
                cx.line(&pts, 0.55, alpha(spot, 200));
            }
            cx.circle(-3.0, cy - 5.0, 1.2, alpha(Color32::WHITE, 170));
        }
        Line::Robot => {
            cx.line(&[(-8.0, cy - 1.0), (8.0, cy - 1.0)], 0.5, alpha(outline, 200));
            for (a, b) in [(-5.5, -4.5), (5.5, -4.5), (-5.5, 3.5), (5.5, 3.5)] {
                cx.circle(a, cy + b, 0.8, alpha(outline, 220));
            }
            let blink = if (pose.t * 1.5).fract() < 0.6 { 255 } else { 90 };
            cx.circle(0.0, cy + 4.5, 1.5, alpha(spot, blink));
        }
        Line::Houba => {
            for (a, b, r) in [(-3.0, -5.0, 2.0), (3.4, -1.0, 2.4), (-2.6, 3.4, 1.8), (2.0, 6.0, 1.3), (-5.0, -0.4, 1.2)] {
                cx.blob(a, cy + b, r, r * 0.8, 0.4, alpha(spot, 210), None);
            }
        }
        Line::Drak => {
            for k in 0..4 {
                for j in 0..3 {
                    let x = -4.5 + j as f32 * 4.5 + if k % 2 == 0 { 0.0 } else { 2.2 };
                    let y = cy - 6.0 + k as f32 * 3.7;
                    cx.line(&[(x - 1.4, y), (x, y + 1.3), (x + 1.4, y)], 0.45, alpha(spot, 230));
                }
            }
        }
    }
    if pose.crack > 0.0 {
        let pts = [(-3.0, -2.0), (-1.4, -3.4), (0.2, -1.8), (1.6, -3.4), (3.2, -2.0)];
        let n = ((pts.len() as f32) * pose.crack).ceil() as usize;
        let v: Vec<(f32, f32)> = pts.iter().take(n.max(2)).map(|&(x, y)| (x, cy + y)).collect();
        cx.line(&v, 0.5, rgb(70, 56, 50));
    }
}

// ---------------------------------------------------------------------------
// ptáček
// ---------------------------------------------------------------------------

fn bird(cx: &Ctx, f: Form, k: &Look, pose: &Pose, jump: f32) {
    let (rx, ry) = (10.5, 9.5);
    let cy = -(ry + 3.8) - jump;
    let outline = darken(k.a, 0.62);
    // nohy
    for (i, sg) in [-1.0f32, 1.0].iter().enumerate() {
        let ph = pose.walk + if i == 0 { 0.0 } else { PI };
        let lift = if pose.walk != 0.0 { ph.sin().max(0.0) * 1.4 } else { 0.0 };
        let x = sg * 3.8;
        let y = -lift - jump;
        cx.line(&[(x, cy + ry - 1.0), (x, y - 0.4)], 0.8, k.c);
        for t in [-1.6f32, 0.0, 1.6] {
            cx.line(&[(x, y - 0.4), (x + t, y + 0.2)], 0.6, k.c);
        }
    }
    // ocas za tělem
    if matches!(f, Form::Good | Form::Mid | Form::Bad | Form::Teen) {
        for (dx, h, col) in [(-2.4, 5.5, k.d), (0.0, 7.0, k.e), (2.4, 5.5, k.d)] {
            cx.blob(dx, cy + ry + 1.0, 1.4, h * 0.6, dx * 0.12, col, Some((0.4, outline)));
        }
    }
    // hřebínek
    let sway = (pose.t * 2.4).sin() * 0.5;
    match f {
        Form::Good => {
            for (dx, h, a, col) in [(-2.2, 7.0, -0.4, k.e), (0.0, 9.0, 0.0, rgb(255, 150, 60)), (2.2, 7.0, 0.4, k.e)] {
                cx.blob(dx + sway * 0.3, cy - ry - h * 0.35, 1.5, h * 0.55, a, col, Some((0.4, darken(col, 0.5))));
            }
        }
        Form::Bad => {
            for (dx, h) in [(-2.4, 4.5), (0.0, 6.5), (2.4, 4.0)] {
                cx.poly(&[(dx - 1.3, cy - ry + 1.2), (dx + sway * 0.3, cy - ry - h), (dx + 1.3, cy - ry + 1.2)], k.e, Some((0.4, outline)));
            }
        }
        Form::Mid | Form::Teen => {
            for (dx, h) in [(-1.2, 3.0), (0.0, 4.2), (1.2, 2.8)] {
                cx.line(&[(dx, cy - ry + 0.8), (dx * 1.6 + sway, cy - ry - h)], 0.9, k.e);
            }
        }
        Form::Child => {
            for (dx, h) in [(-0.8, 2.6), (0.8, 3.2)] {
                cx.line(&[(dx, cy - ry + 0.8), (dx * 1.6 + sway, cy - ry - h)], 0.9, k.c);
            }
        }
        _ => {
            cx.line(&[(0.0, cy - ry + 0.8), (0.6 + sway, cy - ry - 3.0), (2.0 + sway, cy - ry - 3.4)], 0.9, k.c);
        }
    }
    // tělo a bříško
    cx.shaded(0.0, cy, rx, ry, 0.0, k.a, outline);
    cx.blob(0.0, cy + ry * 0.35, rx * 0.62, ry * 0.58, 0.0, k.b, None);
    cx.blob(-rx * 0.12, cy + ry * 0.12, rx * 0.36, ry * 0.26, 0.0, alpha(Color32::WHITE, 70), None);
    if f == Form::Mid {
        for (dx, dy) in [(-3.0, 4.0), (0.5, 5.4), (3.2, 3.8)] {
            cx.line(&[(dx, cy + dy), (dx, cy + dy + 1.6)], 0.4, alpha(k.e, 200));
        }
    }
    // křídla
    let up = pose.arms_up;
    let flap = (pose.t * 9.0).sin() * 0.3 * up;
    for sg in [-1.0f32, 1.0] {
        let ang = sg * (0.28 + up * (-1.4)) + flap * sg;
        let (wx, wy) = (sg * (rx - 0.2 + up * 1.2), cy + 1.0 - up * 5.0);
        cx.blob(wx, wy, 3.1, 6.2, ang, k.d, Some((0.5, outline)));
        if f == Form::Good {
            cx.blob(wx, wy + 1.8, 2.0, 2.6, ang, rgb(255, 210, 70), None);
        }
    }
    // obličej
    let (ex, ey) = (3.6, cy - 1.8);
    if f == Form::Good {
        for sg in [-1.0f32, 1.0] {
            cx.blob(sg * ex, ey, 3.3, 3.4, 0.0, rgb(255, 252, 240), Some((0.3, outline)));
        }
    }
    for sg in [-1.0f32, 1.0] {
        eye(cx, sg * ex, ey, 1.9, pose, darken(k.a, 0.3));
    }
    if matches!(f, Form::Baby | Form::Child) {
        cheeks(cx, ex + 2.8, ey + 3.0, 1.9);
    }
    if f == Form::Bad {
        angry_brows(cx, ex, ey, 1.9);
    }
    // zobák
    let (bw, bh) = if f == Form::Bad { (2.6, 4.8) } else { (2.0, 3.4) };
    let by = cy + 1.0;
    let gape = pose.open * 1.8;
    cx.poly(&[(-bw, by), (bw, by), (0.0, by + bh * 0.52)], lighten(k.c, 0.1), Some((0.35, darken(k.c, 0.5))));
    cx.poly(&[(-bw * 0.9, by + 0.5 + gape), (bw * 0.9, by + 0.5 + gape), (0.0, by + bh + gape)], k.c, Some((0.35, darken(k.c, 0.5))));
    drops(cx, pose, rx, cy - ry * 0.7);
}

// ---------------------------------------------------------------------------
// rybka
// ---------------------------------------------------------------------------

fn fish(cx: &Ctx, f: Form, k: &Look, pose: &Pose, jump: f32) {
    let (rx, ry) = (9.4, 11.0);
    let bob = (pose.t * 2.0).sin() * 0.4 + if pose.walk != 0.0 { pose.walk.sin().abs() * 1.2 } else { 0.0 };
    let cy = -(ry + 3.4) - jump - bob;
    let outline = darken(k.a, 0.62);
    let sway = (pose.t * 3.0).sin() * 1.4;
    // ocasní ploutev (za tělem, dole)
    let tail_col = if f == Form::Good { k.d } else { k.c };
    for sg in [-1.0f32, 1.0] {
        cx.poly(&[(0.0, cy + ry * 0.7), (sg * (6.6 + sway * sg * 0.3), -0.3 - jump * 0.3), (sg * 1.6, -3.0 - jump * 0.3)], tail_col, Some((0.4, outline)));
    }
    // hřbetní ploutev
    let dorsal = [k.c, if f == Form::Good { k.d } else { k.c }, k.c];
    for (i, dx) in [-3.4f32, 0.0, 3.4].iter().enumerate() {
        let h = if i == 1 { 7.5 } else { 5.4 };
        cx.poly(&[(dx - 1.8, cy - ry * 0.9), (dx * 1.3 + sway * 0.15, cy - ry - h), (dx + 1.8, cy - ry * 0.9)], dorsal[i], Some((0.4, outline)));
    }
    // tělo
    cx.shaded(0.0, cy, rx, ry, 0.0, k.a, outline);
    cx.blob(0.0, cy + ry * 0.30, rx * 0.64, ry * 0.62, 0.0, k.b, None);
    // šupiny
    for row in 0..4 {
        for col in 0..3 {
            let x = -4.2 + col as f32 * 4.2 + if row % 2 == 0 { 0.0 } else { 2.1 };
            let y = cy + 1.0 + row as f32 * 2.3;
            if x.abs() < rx - 2.0 {
                let pts: Vec<(f32, f32)> = (0..=6).map(|i| {
                    let a = i as f32 / 6.0 * PI;
                    (x + a.cos() * 1.5, y + a.sin() * 1.1)
                }).collect();
                cx.line(&pts, 0.3, alpha(outline, 130));
            }
        }
    }
    match f {
        Form::Good => {
            for (x, y, r, col) in [(-3.4, cy - 3.0, 2.8, k.b), (3.0, cy + 4.0, 3.0, k.b), (-2.0, cy + 7.0, 2.0, rgb(255, 120, 80))] {
                cx.blob(x, y, r, r * 0.8, 0.5, alpha(col, 230), None);
            }
        }
        Form::Teen => {
            for (x, y) in [(-4.0, cy - 2.0), (3.6, cy - 5.0), (4.8, cy + 3.0), (-3.0, cy + 5.0), (0.0, cy - 7.0)] {
                cx.circle(x, y, 0.8, alpha(k.e, 210));
            }
        }
        Form::Bad => {
            cx.blob(0.0, cy + ry * 0.45, rx * 0.8, ry * 0.40, 0.0, alpha(rgb(220, 70, 70), 190), None);
        }
        _ => {}
    }
    // žábry
    for sg in [-1.0f32, 1.0] {
        let pts: Vec<(f32, f32)> = (0..=6).map(|i| {
            let t = i as f32 / 6.0;
            (sg * (rx - 1.6 - (t - 0.5).abs() * 1.4), cy - 1.0 + t * 5.0)
        }).collect();
        cx.line(&pts, 0.4, alpha(outline, 170));
    }
    // postranní ploutve (ruce)
    let up = pose.arms_up;
    let wave = (pose.t * 9.0).sin() * 0.3 * up;
    for sg in [-1.0f32, 1.0] {
        let (ax, ay) = (sg * (rx + 0.4 + up * 1.2), cy + ry * 0.15 - up * ry * 0.55);
        let ang = sg * (0.9 + up * (-1.8)) + wave * sg;
        cx.blob(ax, ay, 2.0, 4.2, ang, k.c, Some((0.45, outline)));
    }
    // obličej
    let (ex, ey) = (3.9, cy - 3.2);
    for sg in [-1.0f32, 1.0] {
        eye(cx, sg * ex, ey, 2.6, pose, if f == Form::Bad { rgb(240, 80, 70) } else { darken(k.a, 0.3) });
    }
    if matches!(f, Form::Baby | Form::Child) {
        cheeks(cx, ex + 3.0, ey + 4.6, 1.9);
    }
    if f == Form::Bad {
        angry_brows(cx, ex, ey, 2.4);
    }
    // pusa: rybí „o“ se rty
    let my = cy + 3.2;
    let open = pose.open;
    cx.blob(0.0, my, 2.6 + open * 0.8, 1.5 + open * 1.9, 0.0, rgb(255, 130, 140), Some((0.4, darken(rgb(255, 130, 140), 0.5))));
    cx.blob(0.0, my + 0.1, 1.5 + open * 0.8, 0.7 + open * 1.4, 0.0, rgb(120, 36, 60), None);
    if f == Form::Bad {
        for sg in [-1.0f32, 1.0] {
            cx.poly(&[(sg * 2.0 - 0.7, my - 1.4), (sg * 2.0 + 0.7, my - 1.4), (sg * 2.0, my + 0.4)], Color32::WHITE, None);
        }
    }
    if f == Form::Mid {
        for sg in [-1.0f32, 1.0] {
            let w = (pose.t * 3.0 + sg).sin() * 0.7;
            cx.line(&[(sg * 2.6, my + 0.6), (sg * 5.0 + w, my + 3.4), (sg * 6.0 + w, my + 7.0)], 0.5, outline);
        }
    }
    // bublinky
    let ph = (pose.t * 0.6).fract();
    cx.circle(2.0 + (ph * 9.0).sin(), cy - ry - 4.0 - ph * 8.0, 1.2 * (1.0 - ph * 0.5), alpha(rgb(200, 235, 255), (200.0 * (1.0 - ph)) as u8));
    drops(cx, pose, rx, cy - ry * 0.7);
}

// ---------------------------------------------------------------------------
// robot
// ---------------------------------------------------------------------------

fn robot(cx: &Ctx, f: Form, k: &Look, pose: &Pose, jump: f32) {
    let j = jump;
    let outline = darken(k.a, 0.62);
    let t = pose.t;
    // pásy / kola
    let roll = pose.walk * 0.8 + t * 0.0;
    for sg in [-1.0f32, 1.0] {
        cx.blob(sg * 5.2, -2.3 - j, 2.9, 2.3, 0.0, rgb(58, 60, 70), Some((0.4, rgb(30, 30, 40))));
        cx.circle(sg * 5.2, -2.3 - j, 1.1, rgb(150, 154, 170));
        let (s, c) = roll.sin_cos();
        cx.line(&[(sg * 5.2 - c * 1.1, -2.3 - j - s * 1.1), (sg * 5.2 + c * 1.1, -2.3 - j + s * 1.1)], 0.4, rgb(70, 72, 84));
    }
    // trup
    rrect(cx, -7.4, -12.4 - j, 7.4, -4.0 - j, 2.2, k.a, Some((0.6, outline)));
    rrect(cx, -5.4, -11.0 - j, 5.4, -5.4 - j, 1.4, k.b, None);
    cx.blob(-2.0, -10.0 - j, 2.4, 0.7, -0.3, alpha(Color32::WHITE, 120), None);
    let led = if (t * 1.4).fract() < 0.7 { 255 } else { 80 };
    cx.circle(-2.6, -8.2 - j, 0.9, alpha(k.e, led));
    for (i, x) in [0.0f32, 1.8, 3.6].iter().enumerate() {
        cx.circle(*x, -8.2 - j, 0.55, if i == 1 { k.c } else { darken(k.b, 0.3) });
    }
    // krk
    cx.poly(&[(-2.0, -13.6 - j), (2.0, -13.6 - j), (2.2, -12.0 - j), (-2.2, -12.0 - j)], rgb(96, 100, 116), None);
    // ruce
    let up = pose.arms_up;
    let wave = (t * 9.0).sin() * 0.3 * up;
    for sg in [-1.0f32, 1.0] {
        let (sx, sy) = (sg * 7.6, -10.0 - j);
        let (ex, ey) = (sg * (10.6 + up * 0.8), -6.6 - j - up * 7.5 + wave * 3.0);
        cx.line(&[(sx, sy), (sg * 9.6, (sy + ey) * 0.5 + 0.8), (ex, ey)], 1.5, outline);
        cx.line(&[(sx, sy), (sg * 9.6, (sy + ey) * 0.5 + 0.8), (ex, ey)], 0.9, k.c);
        cx.circle(ex, ey, 1.5, k.c);
        cx.line(&[(ex, ey + 0.4), (ex + sg * 0.9, ey + 2.0)], 0.5, outline);
    }
    // anténa
    let sway = (t * 2.2).sin() * 0.7;
    if f == Form::Bad {
        cx.line(&[(0.0, -26.0 - j), (1.4, -29.0 - j), (3.6, -29.6 - j)], 0.6, rgb(90, 90, 96));
        cx.circle(3.8, -29.4 - j, 1.0, rgb(150, 70, 50));
    } else if f == Form::Mid {
        // ochranná přilba
        cx.blob(0.0, -26.0 - j, 9.4, 4.6, 0.0, k.a, Some((0.6, outline)));
        rrect(cx, -10.2, -26.6 - j, 10.2, -25.0 - j, 0.6, k.c, Some((0.4, outline)));
        cx.line(&[(0.0, -30.4 - j), (0.0, -26.2 - j)], 0.9, k.c);
    } else {
        cx.line(&[(0.0, -26.0 - j), (sway * 0.5, -28.6 - j), (sway, -30.2 - j)], 0.7, rgb(110, 112, 128));
        for (r, a) in [(3.0, 30u8), (2.2, 60)] {
            cx.circle(sway, -30.8 - j, r, alpha(k.e, a));
        }
        cx.circle(sway, -30.8 - j, 1.3, k.e);
    }
    // hlava
    rrect(cx, -8.8, -26.0 - j, 8.8, -13.4 - j, 3.0, k.a, Some((0.6, outline)));
    cx.blob(-4.0, -24.6 - j, 3.0, 0.7, -0.3, alpha(Color32::WHITE, 130), None);
    for sg in [-1.0f32, 1.0] {
        cx.circle(sg * 8.8, -19.6 - j, 1.4, k.c);
    }
    // obrazovka
    rrect(cx, -6.9, -24.2 - j, 6.9, -15.2 - j, 2.2, k.d, Some((0.4, darken(k.d, 0.3))));
    let closed = pose.sleepy || pose.sick || pose.blink > 0.55;
    for sg in [-1.0f32, 1.0] {
        let x = sg * 3.2 + pose.look.0 * 0.5;
        let y = -20.8 - j + pose.look.1 * 0.4;
        if closed {
            cx.line(&[(x - 1.6, y), (x + 1.6, y)], 0.6, k.e);
        } else if f == Form::Bad && sg > 0.0 {
            cx.line(&[(x - 1.4, y - 1.4), (x + 1.4, y + 1.4)], 0.6, k.e);
            cx.line(&[(x - 1.4, y + 1.4), (x + 1.4, y - 1.4)], 0.6, k.e);
        } else if f == Form::Good {
            cx.blob(x, y, 2.0, 1.6, 0.0, alpha(k.e, 70), None);
            cx.blob(x, y, 1.5, 1.2 * (1.0 - pose.blink * 0.8), 0.0, k.e, None);
        } else {
            cx.blob(x, y, 1.7, 1.9 * (1.0 - pose.blink * 0.8), 0.0, alpha(k.e, 70), None);
            cx.blob(x, y, 1.3, 1.5 * (1.0 - pose.blink * 0.8), 0.0, k.e, None);
            cx.circle(x - 0.4, y - 0.5, 0.35, Color32::WHITE);
        }
    }
    // ústa z LED
    let (mx, my) = (0.0, -17.0 - j);
    if pose.open > 0.05 {
        rrect(cx, -2.4, my - 0.9, 2.4, my + 0.4 + pose.open * 1.6, 0.8, k.e, None);
    } else if f == Form::Bad {
        cx.line(&[(-2.4, my + 0.6), (-0.8, my - 0.2), (0.8, my + 0.5), (2.4, my - 0.3)], 0.5, k.e);
    } else {
        let pts: Vec<(f32, f32)> = (0..=8).map(|i| {
            let tt = i as f32 / 8.0 * 2.0 - 1.0;
            (mx + tt * 2.6, my - 0.3 + 0.9 * (1.0 - tt * tt))
        }).collect();
        cx.line(&pts, 0.55, k.e);
    }
    // opotřebení a kouř
    if f == Form::Bad {
        for (x, y, rx, ry) in [(-5.0, -10.0, 2.4, 1.4), (4.6, -6.6, 1.8, 1.0), (-6.0, -22.0, 1.6, 2.2)] {
            cx.blob(x, y - j, rx, ry, 0.4, alpha(rgb(150, 76, 40), 170), None);
        }
        for i in 0..2 {
            let ph = (t * 0.5 + i as f32 * 0.5).fract();
            cx.circle(-4.0 + ph * 3.0 + i as f32 * 3.0, -27.0 - j - ph * 8.0, 1.2 + ph * 1.6, alpha(rgb(120, 120, 128), (150.0 * (1.0 - ph)) as u8));
        }
    }
    if f == Form::Good {
        cx.line(&[(-7.0, -22.5 - j), (-7.0, -17.5 - j)], 0.5, alpha(Color32::WHITE, 150));
    }
    drops(cx, pose, 9.0, -22.0 - j);
}

// ---------------------------------------------------------------------------
// houbička
// ---------------------------------------------------------------------------

fn shroom(cx: &Ctx, f: Form, k: &Look, pose: &Pose, jump: f32) {
    let j = jump;
    let t = pose.t;
    // rozměry podle podoby: (poloměr klobouku, výška klobouku, poloha klobouku, šířka třeně, výška třeně)
    let (crx, cry, cyc, sw, sh) = match f {
        Form::Baby => (8.0, 4.4, -13.0, 4.6, 12.0),
        Form::Child => (12.0, 6.0, -15.5, 6.4, 13.0),
        Form::Teen => (13.5, 5.2, -22.0, 4.6, 21.0),
        Form::Good => (14.0, 8.0, -19.5, 5.2, 18.0),
        Form::Mid => (11.5, 10.5, -14.5, 7.0, 10.0),
        _ => (11.0, 9.0, -13.0, 8.5, 12.0),
    };
    let outline = darken(k.d, 0.6);
    let o_stem = darken(k.a, 0.55);
    // stopka
    cx.shaded(0.0, -sh * 0.5 - 0.6 - j, sw, sh * 0.5 + 0.6, 0.0, k.a, o_stem);
    // nohy
    for (i, sg) in [-1.0f32, 1.0].iter().enumerate() {
        let ph = pose.walk + if i == 0 { 0.0 } else { PI };
        let lift = if pose.walk != 0.0 { ph.sin().max(0.0) * 1.4 } else { 0.0 };
        cx.blob(sg * sw * 0.6, -0.9 - lift - j, 3.0, 1.6, 0.0, k.a, Some((0.5, o_stem)));
    }
    // klobouk
    if f == Form::Bad {
        // plíseň: chlupaté tělo bez klobouku
        let fuzz = (cyc + 8.0, 11.0);
        let _ = fuzz;
        cx.shaded(0.0, -9.5 - j, 11.0, 9.5, 0.0, k.d, outline);
        for i in 0..18 {
            let a = i as f32 / 18.0 * TAU;
            let w = (t * 3.0 + i as f32).sin() * 0.3;
            cx.circle(a.cos() * (11.0 + w), -9.5 - j + a.sin() * (9.5 + w), 1.4, alpha(k.d, 230));
        }
        for (x, y, r) in [(-5.0, -14.0, 1.8), (4.0, -12.0, 2.2), (-2.0, -5.0, 1.6), (6.0, -6.0, 1.4)] {
            cx.circle(x, y - j, r, alpha(k.e, 200));
        }
        let ph = (t * 0.7).fract();
        cx.blob(7.0, -0.5 - j - ph * 0.0, 1.1, 1.8 + ph * 1.5, 0.0, alpha(k.d, 220), None);
    } else {
        cx.shaded(0.0, cyc - j, crx, cry, 0.0, k.d, outline);
        // spodek klobouku
        cx.blob(0.0, cyc + cry * 0.82 - j, crx * 0.93, 1.5, 0.0, darken(k.b, 0.12), Some((0.4, outline)));
        match f {
            Form::Good => {
                for (x, y, r) in [(-6.0, -2.0, 2.0), (0.5, -5.0, 2.4), (6.0, -1.5, 1.8), (-1.8, 0.8, 1.3), (9.0, 1.4, 1.0), (-9.0, 1.2, 1.1)] {
                    cx.blob(x, cyc + y - j, r, r * 0.7, 0.0, alpha(k.e, 240), None);
                }
            }
            Form::Teen | Form::Mid => {
                for (x, y, r) in [(-6.0, -1.0, 1.3), (-1.0, -3.4, 1.6), (5.0, -1.5, 1.3), (1.6, 1.0, 1.0), (-3.0, 1.6, 0.9), (8.0, 1.4, 0.8)] {
                    cx.blob(x, cyc + y - j, r, r * 0.7, 0.0, alpha(k.e, 200), None);
                }
            }
            Form::Baby => {
                // klíček s lístky
                cx.line(&[(0.0, cyc - cry + 0.6 - j), (0.6, cyc - cry - 2.6 - j)], 0.8, k.c);
                cx.blob(-2.0, cyc - cry - 3.0 - j, 2.4, 1.1, -0.5, k.c, Some((0.3, darken(k.c, 0.5))));
                cx.blob(2.4, cyc - cry - 3.6 - j, 2.4, 1.1, 0.5, k.c, Some((0.3, darken(k.c, 0.5))));
            }
            _ => {
                cx.blob(-3.5, cyc - cry * 0.5 - j, crx * 0.4, cry * 0.25, -0.25, alpha(Color32::WHITE, 70), None);
            }
        }
        if f == Form::Mid {
            // pýchavka: otvor a výtrusy
            cx.blob(0.0, cyc - cry + 0.4 - j, 2.2, 0.9, 0.0, darken(k.d, 0.5), None);
            for i in 0..3 {
                let ph = (t * 0.5 + i as f32 / 3.0).fract();
                cx.circle((i as f32 - 1.0) * 1.6 + (ph * 7.0 + i as f32).sin() * 1.2, cyc - cry - 1.0 - j - ph * 9.0, 0.8 + ph * 0.6, alpha(rgb(210, 190, 140), (190.0 * (1.0 - ph)) as u8));
            }
        }
    }
    // ruce – lístky
    let up = pose.arms_up;
    let wave = (t * 9.0).sin() * 0.3 * up;
    let ay = if f == Form::Bad { -9.0 } else { -sh * 0.62 };
    let ax = if f == Form::Bad { 11.0 } else { sw };
    for sg in [-1.0f32, 1.0] {
        let ang = sg * (0.9 + up * (-1.8)) + wave * sg;
        cx.blob(sg * (ax + 0.8 + up), ay - up * 4.0 - j, 1.7, 3.0, ang, if f == Form::Bad { k.d } else { k.c }, Some((0.4, darken(k.c, 0.5))));
    }
    // obličej
    let (ex, ey, my) = match f {
        Form::Bad => (3.6, -11.0, -6.0),
        Form::Mid => (3.2, -9.0, -4.0),
        Form::Good => (sw * 0.52, -8.2, -4.2),
        _ => (sw * 0.52, -sh * 0.62, -sh * 0.28),
    };
    let er = (sw * 0.36).clamp(1.5, 2.4);
    for sg in [-1.0f32, 1.0] {
        eye(cx, sg * ex, ey - j, er, pose, darken(k.c, 0.2));
    }
    cheeks(cx, ex + er * 1.5, ey + er * 1.6 - j, er);
    if f == Form::Bad {
        angry_brows(cx, ex, ey - j, er);
    }
    smile(cx, 0.0, my - j, if f == Form::Bad { 2.8 } else { 2.0 }, pose, f == Form::Bad);
    drops(cx, pose, sw, cyc - j);
}

// ---------------------------------------------------------------------------
// dráček
// ---------------------------------------------------------------------------

fn dragon(cx: &Ctx, f: Form, k: &Look, pose: &Pose, jump: f32) {
    let (rx, ry) = (9.6, 10.4);
    let cy = -(ry + 1.4) - jump;
    let outline = darken(k.a, 0.62);
    let t = pose.t;
    let up = pose.arms_up;
    let flap = (t * (3.0 + up * 6.0)).sin() * (1.0 + up * 2.0);
    // křídla (za tělem)
    let wsize = match f {
        Form::Good => 1.0,
        Form::Mid => 0.9,
        Form::Bad => 0.5,
        _ => 0.6,
    };
    for sg in [-1.0f32, 1.0] {
        let tip = (sg * (rx + 9.0 * wsize), cy - 8.0 * wsize - flap * 1.3 - up * 4.0);
        cx.poly(
            &[(sg * 4.0, cy - 3.5), tip, (sg * (rx + 7.0 * wsize), cy + 1.0 * wsize - flap * 0.5), (sg * (rx - 0.6), cy + 5.0)],
            k.d,
            Some((0.5, outline)),
        );
        cx.line(&[(sg * 5.0, cy - 2.0), tip], 0.5, alpha(outline, 200));
        cx.line(&[(sg * 5.0, cy - 1.0), (sg * (rx + 7.0 * wsize), cy + 1.0 * wsize - flap * 0.5)], 0.4, alpha(outline, 150));
    }
    // ocas
    let wag = (t * 3.0).sin() * 1.3;
    let mut pts = vec![];
    for i in 0..=16 {
        let s = i as f32 / 16.0;
        pts.push((rx * 0.7 + 10.0 * s + 1.5 * (s * 6.0).sin(), cy + ry * 0.62 - 11.0 * s * s - wag * s));
    }
    let end = *pts.last().unwrap();
    cx.line(&pts, 2.8, outline);
    cx.line(&pts, 2.0, k.a);
    cx.poly(&[(end.0 - 1.8, end.1 + 0.8), (end.0 + 0.2, end.1 - 2.8), (end.0 + 1.9, end.1 + 0.6)], k.c, Some((0.3, outline)));
    // rohy
    let horn = match f {
        Form::Good => 5.8,
        Form::Mid => 4.6,
        Form::Bad => 3.0,
        _ => 3.0,
    };
    for sg in [-1.0f32, 1.0] {
        let x = sg * rx * 0.48;
        let yt = cy - ry * (1.0 - (x / rx).powi(2)).sqrt();
        let bend = if f == Form::Bad { 0.0 } else { sg * 1.2 };
        cx.poly(&[(x - 1.7, yt + 1.4), (x + sg * 0.9 + bend, yt - horn), (x + 1.7, yt + 1.4)], k.c, Some((0.4, darken(k.c, 0.5))));
    }
    // nohy
    for (i, sg) in [-1.0f32, 1.0].iter().enumerate() {
        let ph = pose.walk + if i == 0 { 0.0 } else { PI };
        let lift = if pose.walk != 0.0 { ph.sin().max(0.0) * 1.4 } else { 0.0 };
        cx.blob(sg * rx * 0.46, -0.9 - lift - jump, 3.4, 1.8, 0.0, k.a, Some((0.5, outline)));
        for d in [-1.0f32, 0.0, 1.0] {
            cx.line(&[(sg * rx * 0.46 + d * 1.4, -0.5 - lift - jump), (sg * rx * 0.46 + d * 1.7, 0.4 - lift - jump)], 0.4, k.c);
        }
    }
    // tělo
    cx.shaded(0.0, cy, rx, ry, 0.0, k.a, outline);
    cx.blob(0.0, cy + ry * 0.30, rx * 0.60, ry * 0.62, 0.0, k.b, None);
    for i in 0..4 {
        let y = cy + ry * (0.0 + 0.24 * i as f32);
        cx.line(&[(-rx * 0.46 + i as f32 * 0.3, y), (rx * 0.46 - i as f32 * 0.3, y)], 0.35, alpha(darken(k.b, 0.35), 170));
    }
    // trny na hřbetě (vykukují nad hlavou)
    for (dx, h) in [(-4.5, 3.4), (4.5, 3.4)] {
        let _ = (dx, h);
    }
    if f == Form::Bad {
        for (x, y, r) in [(-5.0, -3.0, 1.1), (4.5, 0.0, 1.4), (-3.0, 5.0, 1.0), (6.0, -5.0, 0.9)] {
            cx.circle(x, cy + y, r, alpha(darken(k.a, 0.4), 200));
        }
        let ph = (t * 0.8).fract();
        cx.blob(-6.5, cy + ry * 0.75 + ph * 3.0, 0.9, 1.6, 0.0, alpha(k.a, (230.0 * (1.0 - ph * 0.5)) as u8), None);
    }
    // ruce
    if f != Form::Mid {
        for sg in [-1.0f32, 1.0] {
            let (ax, ay) = (sg * (rx - 0.2 + up * 1.2), cy + ry * 0.18 - up * ry * 0.5);
            let ang = sg * (0.35 + up * (-1.4));
            cx.blob(ax, ay, 2.0, 3.4, ang, k.a, Some((0.5, outline)));
        }
    }
    // čumák
    let (ex, ey) = (3.9, cy - 2.6);
    cx.blob(0.0, cy + 2.4, 5.4, 3.5, 0.0, lighten(k.a, 0.28), Some((0.4, outline)));
    for sg in [-1.0f32, 1.0] {
        cx.circle(sg * 2.0, cy + 1.6, 0.5, alpha(outline, 230));
    }
    // oči se svislou zřítelnicí
    for sg in [-1.0f32, 1.0] {
        let x = sg * ex;
        if pose.sleepy || pose.sick || pose.blink > 0.55 {
            let pts: Vec<(f32, f32)> = (0..=8).map(|i| {
                let tt = i as f32 / 8.0 * 2.0 - 1.0;
                (x + tt * 2.1, ey + 0.7 * (1.0 - tt * tt))
            }).collect();
            cx.line(&pts, 0.5, INK);
        } else {
            let er = 2.0;
            cx.blob(x, ey, er, er * 1.2 * (1.0 - pose.blink * 0.8), 0.0, k.e, Some((0.4, outline)));
            cx.blob(x + pose.look.0 * 0.5, ey, 0.5, er * 1.1, 0.0, INK, None);
            cx.circle(x - 0.5, ey - 0.7, 0.4, Color32::WHITE);
        }
    }
    if f == Form::Bad {
        angry_brows(cx, ex, ey, 2.0);
    }
    if matches!(f, Form::Baby | Form::Child) {
        cheeks(cx, ex + 2.6, ey + 3.4, 1.8);
    }
    smile(cx, 0.0, cy + 4.4, 2.3, pose, matches!(f, Form::Bad | Form::Good));
    if pose.open > 0.6 && f == Form::Good {
        let fl = (t * 14.0).sin() * 0.5;
        cx.blob(0.0, cy + 9.5, 2.0 + fl * 0.4, 3.4, 0.0, alpha(rgb(255, 150, 40), 200), None);
        cx.blob(0.0, cy + 9.0, 1.1, 2.0, 0.0, alpha(rgb(255, 230, 120), 230), None);
    }
    if f == Form::Baby {
        // kus skořápky na hlavě
        cx.blob(0.0, cy - ry + 1.2, 5.2, 2.8, 0.0, rgb(252, 246, 232), Some((0.4, rgb(150, 126, 96))));
        for i in 0..5 {
            let x = -4.0 + i as f32 * 2.0;
            cx.poly(&[(x - 1.0, cy - ry + 2.6), (x + 1.0, cy - ry + 2.6), (x, cy - ry + 4.2)], rgb(252, 246, 232), Some((0.3, rgb(150, 126, 96))));
        }
    }
    drops(cx, pose, rx, cy - ry * 0.7);
}

// ---------------------------------------------------------------------------
// vstup
// ---------------------------------------------------------------------------

pub fn draw_x(p: &Painter, l: Line, f: Form, origin: Pos2, u: f32, pose: &Pose, tint: Option<Color32>) {
    let k = look(l, f);
    let s = if f == Form::Egg { 1.0 } else { k.s };
    let (hw, _) = dims(l, f);
    // stín na podlaze (neotáčí se, zmenšuje se při výskoku)
    {
        let sh = 1.0 - (pose.jump / 18.0).clamp(0.0, 0.5);
        let pts: Vec<Pos2> = (0..32)
            .map(|i| {
                let th = i as f32 / 32.0 * TAU;
                Pos2::new(origin.x + th.cos() * hw * 0.82 * sh * u, origin.y + th.sin() * 1.5 * s.max(0.7) * sh * u)
            })
            .collect();
        p.add(Shape::convex_polygon(pts, Color32::from_black_alpha(52), Stroke::NONE));
    }
    let cx = Ctx { p, o: origin, u: u * s, f: if pose.flip { -1.0 } else { 1.0 }, tint, tilt: pose.tilt };
    let jump = pose.jump / s + (pose.t * 2.2).sin() * 0.12;
    let hidden = f == Form::Hidden;
    let f = if hidden { Form::Good } else { f };
    if hidden {
        // záře za postavou
        let (_, h) = dims(l, Form::Hidden);
        for (r, a) in [(1.0f32, 16u8), (0.8, 24), (0.6, 34)] {
            p.circle_filled(Pos2::new(origin.x, origin.y - h * 0.5 * u), h * 0.62 * r * u, alpha(k.e, a));
        }
    }
    match (l, f) {
        (_, Form::Egg) => draw_egg(&cx, l, pose, pose.jump),
        (Line::Ptacek, _) => bird(&cx, f, &k, pose, jump),
        (Line::Rybka, _) => fish(&cx, f, &k, pose, jump),
        (Line::Robot, _) => robot(&cx, f, &k, pose, jump),
        (Line::Houba, _) => shroom(&cx, f, &k, pose, jump),
        (Line::Drak, _) => dragon(&cx, f, &k, pose, jump),
    }
    if hidden {
        let (hw, h) = dims(l, Form::Hidden);
        let c2 = Ctx { p, o: origin, u, f: cx.f, tint, tilt: pose.tilt };
        for i in 0..5 {
            let a = pose.t * 1.0 + i as f32 * TAU / 5.0;
            let (ox, oy) = (a.cos() * (hw + 3.0), -h * 0.5 + a.sin() * h * 0.42);
            let tw = ((pose.t * 3.0 + i as f32 * 1.7).sin() * 0.5 + 0.5) * 0.9 + 0.3;
            star(&c2, ox, oy, 1.9 * tw, 0.6 * tw, k.e);
        }
    }
}
