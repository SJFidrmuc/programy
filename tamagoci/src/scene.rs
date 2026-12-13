//! Pokoj, počasí, bubliny, hromádky a částice kolem mazlíčka (vše vektorově).

use eframe::egui::{Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, vec2};
use std::f32::consts::{PI, TAU};

/// Rozložení scény: `u` pixelů na jednotku, počátek postavy a rozsah pohybu.
#[derive(Clone, Copy)]
pub struct Room {
    pub u: f32,
    pub cx: f32,
    pub origin_y: f32,
    pub half_units: f32,
}

pub fn layout(rect: Rect) -> Room {
    let u = (rect.height() / 58.0).min(rect.width() / 78.0).max(2.0);
    Room { u, cx: rect.center().x, origin_y: rect.top() + rect.height() * 0.5 + 18.0 * u, half_units: rect.width() / u / 2.0 }
}

impl Room {
    pub fn pos(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.cx + x * self.u, self.origin_y + y * self.u)
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}
fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn gradient(p: &Painter, r: Rect, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.right_bottom(), bottom);
    m.colored_vertex(r.left_bottom(), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
}

fn ellipse(p: &Painter, c: Pos2, rx: f32, ry: f32, fill: Color32) {
    let pts: Vec<Pos2> = (0..36).map(|i| {
        let a = i as f32 / 36.0 * TAU;
        Pos2::new(c.x + a.cos() * rx, c.y + a.sin() * ry)
    }).collect();
    p.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
}

/// (horní barva, spodní barva, světlo 0..1) oblohy podle herních hodin.
pub fn sky(clock: u32) -> (Color32, Color32, f32) {
    let h = clock as f32 / 60.0;
    let k: [(f32, Color32, Color32, f32); 8] = [
        (0.0, rgb(16, 20, 54), rgb(38, 44, 94), 0.0),
        (5.0, rgb(18, 22, 58), rgb(44, 50, 100), 0.0),
        (7.0, rgb(255, 168, 128), rgb(255, 214, 160), 0.5),
        (9.0, rgb(104, 182, 255), rgb(200, 232, 255), 1.0),
        (17.0, rgb(112, 186, 255), rgb(204, 234, 255), 1.0),
        (19.0, rgb(255, 138, 100), rgb(255, 198, 140), 0.5),
        (21.0, rgb(20, 24, 62), rgb(46, 52, 104), 0.0),
        (24.0, rgb(16, 20, 54), rgb(38, 44, 94), 0.0),
    ];
    for w in k.windows(2) {
        if h >= w[0].0 && h <= w[1].0 {
            let t = (h - w[0].0) / (w[1].0 - w[0].0);
            return (mix(w[0].1, w[1].1, t), mix(w[0].2, w[1].2, t), w[0].3 * (1.0 - t) + w[1].3 * t);
        }
    }
    (k[0].1, k[0].2, 0.0)
}

pub fn draw_room(p: &Painter, rect: Rect, room: &Room, clock: u32, lamp_lit: bool, t: f32) {
    let u = room.u;
    let wall_bottom = room.origin_y - 5.5 * u;
    let wall = Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), wall_bottom));
    let floor = Rect::from_min_max(Pos2::new(rect.left(), wall_bottom), rect.right_bottom());
    let (sky_top, sky_bot, day) = sky(clock);

    // zeď s tapetou
    gradient(p, wall, rgb(250, 232, 214), rgb(240, 212, 190));
    let mut x = rect.left() + (rect.width() % (6.0 * u)) / 2.0;
    while x < rect.right() {
        p.rect_filled(Rect::from_min_size(Pos2::new(x, wall.top()), vec2(1.6 * u, wall.height())), 0.0, Color32::from_rgba_unmultiplied(220, 150, 140, 26));
        x += 6.0 * u;
    }
    // lišta a podlaha
    p.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), wall_bottom - 1.4 * u), vec2(rect.width(), 1.4 * u)), 0.0, rgb(150, 108, 78));
    gradient(p, floor, rgb(206, 160, 112), rgb(168, 120, 80));
    let rows = 5;
    for r in 1..rows {
        let y = floor.top() + floor.height() * (r as f32 / rows as f32).powf(1.3);
        p.line_segment([Pos2::new(floor.left(), y), Pos2::new(floor.right(), y)], Stroke::new(0.12 * u, Color32::from_black_alpha(36)));
        let off = if r % 2 == 0 { 0.0 } else { 9.0 * u };
        let y2 = floor.top() + floor.height() * ((r + 1) as f32 / rows as f32).powf(1.3);
        let mut xx = floor.left() + off - 18.0 * u;
        while xx < floor.right() {
            p.line_segment([Pos2::new(xx, y), Pos2::new(xx, y2.min(floor.bottom()))], Stroke::new(0.1 * u, Color32::from_black_alpha(26)));
            xx += 18.0 * u;
        }
    }
    // koberec
    ellipse(p, room.pos(0.0, 2.0), 31.0 * u, 5.4 * u, rgb(196, 86, 100));
    ellipse(p, room.pos(0.0, 2.0), 28.0 * u, 4.5 * u, rgb(224, 120, 132));
    ellipse(p, room.pos(0.0, 2.0), 22.0 * u, 3.4 * u, rgb(236, 150, 158));

    // okno
    let win = Rect::from_min_size(Pos2::new(rect.left() + 7.0 * u, wall.top() + 5.0 * u), vec2(18.0 * u, 18.0 * u));
    p.rect_filled(win.expand(1.1 * u), 2.0, rgb(250, 246, 238));
    gradient(p, win, sky_top, sky_bot);
    let hh = clock as f32 / 60.0;
    if day < 0.6 {
        let a = (1.0 - day / 0.6).clamp(0.0, 1.0);
        for i in 0..14 {
            let (sx, sy) = (((i * 37 + 11) % 100) as f32 / 100.0, ((i * 53 + 7) % 70) as f32 / 100.0);
            let tw = ((t * 2.0 + i as f32).sin() * 0.5 + 0.5) * 0.6 + 0.4;
            p.circle_filled(Pos2::new(win.left() + sx * win.width(), win.top() + sy * win.height()), 0.28 * u, Color32::from_rgba_unmultiplied(255, 250, 220, (200.0 * a * tw) as u8));
        }
    }
    // slunce / měsíc
    let (prog, is_sun) = if (6.0..20.0).contains(&hh) { ((hh - 6.0) / 14.0, true) } else { (((hh + 4.0) % 24.0) / 10.0, false) };
    let (bx, by) = (win.left() + prog.clamp(0.0, 1.0) * win.width(), win.bottom() - (prog * PI).sin().max(0.0) * win.height() * 0.8 - 1.0 * u);
    if is_sun {
        p.circle_filled(Pos2::new(bx, by), 3.6 * u, Color32::from_rgba_unmultiplied(255, 236, 160, 70));
        p.circle_filled(Pos2::new(bx, by), 2.1 * u, rgb(255, 232, 120));
    } else {
        p.circle_filled(Pos2::new(bx, by), 2.8 * u, Color32::from_rgba_unmultiplied(220, 230, 255, 50));
        p.circle_filled(Pos2::new(bx, by), 1.8 * u, rgb(236, 240, 255));
        p.circle_filled(Pos2::new(bx + 0.6 * u, by - 0.3 * u), 1.5 * u, mix(sky_top, sky_bot, 0.5));
    }
    // mraky
    for (i, y) in [4.0f32, 9.5].iter().enumerate() {
        let x = win.left() + ((t * (0.35 + i as f32 * 0.2) + i as f32 * 9.0) % 26.0 - 4.0) * u;
        let col = alpha(Color32::WHITE, (60.0 + 150.0 * day) as u8);
        for (dx, r) in [(0.0, 1.6), (1.6, 2.0), (3.2, 1.5)] {
            let c = Pos2::new(x + dx * u, win.top() + y * u);
            if win.contains(c) {
                p.circle_filled(c, r * u, col);
            }
        }
    }
    let fr = Stroke::new(0.7 * u, rgb(250, 246, 238));
    p.line_segment([win.center_top(), win.center_bottom()], fr);
    p.line_segment([win.left_center(), win.right_center()], fr);
    p.rect_filled(Rect::from_min_size(Pos2::new(win.left() - 1.8 * u, win.bottom() + 1.0 * u), vec2(win.width() + 3.6 * u, 1.2 * u)), 1.0, rgb(214, 190, 160));
    for sg in [-1.0f32, 1.0] {
        let cx = if sg < 0.0 { win.left() - 1.0 * u } else { win.right() + 1.0 * u };
        let pts: Vec<Pos2> = (0..=12).map(|i| {
            let s = i as f32 / 12.0;
            Pos2::new(cx + sg * (2.0 + (s * PI).sin() * 1.2) * u * -1.0 * -1.0, win.top() - 1.0 * u + s * (win.height() + 1.5 * u))
        }).collect();
        let mut poly = pts.clone();
        poly.push(Pos2::new(cx - sg * 3.0 * u, win.bottom() + 0.5 * u));
        poly.push(Pos2::new(cx - sg * 3.0 * u, win.top() - 1.0 * u));
        p.add(Shape::convex_polygon(poly, Color32::from_rgba_unmultiplied(232, 120, 150, 230), Stroke::NONE));
    }

    // obraz
    let pic = Rect::from_min_size(Pos2::new(rect.right() - 25.0 * u, wall.top() + 7.0 * u), vec2(14.0 * u, 11.0 * u));
    p.rect_filled(pic.expand(0.9 * u), 1.5, rgb(150, 100, 70));
    gradient(p, pic, rgb(170, 220, 250), rgb(220, 240, 255));
    p.add(Shape::convex_polygon(vec![pic.left_bottom(), Pos2::new(pic.left() + 5.0 * u, pic.top() + 4.5 * u), Pos2::new(pic.left() + 9.5 * u, pic.bottom())], rgb(130, 190, 120), Stroke::NONE));
    p.add(Shape::convex_polygon(vec![Pos2::new(pic.left() + 6.0 * u, pic.bottom()), Pos2::new(pic.left() + 10.5 * u, pic.top() + 3.0 * u), pic.right_bottom()], rgb(96, 160, 100), Stroke::NONE));
    p.circle_filled(Pos2::new(pic.right() - 2.5 * u, pic.top() + 2.4 * u), 1.4 * u, rgb(255, 232, 120));

    // květina
    let pot = Pos2::new(rect.left() + 10.0 * u, room.origin_y - 3.0 * u);
    for (a, l) in [(-0.7f32, 7.0), (-0.2, 9.0), (0.3, 8.0), (0.8, 6.0)] {
        let sway = (t * 1.2 + a * 3.0).sin() * 0.15;
        let tip = Pos2::new(pot.x + (a + sway).sin() * l * u, pot.y - 2.0 * u - (a + sway).cos() * l * u);
        p.add(Shape::convex_polygon(vec![Pos2::new(pot.x - 0.5 * u, pot.y - 2.0 * u), tip, Pos2::new(pot.x + 0.7 * u, pot.y - 2.0 * u)], rgb(88, 166, 96), Stroke::new(0.25 * u, rgb(56, 120, 70))));
    }
    p.add(Shape::convex_polygon(vec![Pos2::new(pot.x - 3.0 * u, pot.y - 2.0 * u), Pos2::new(pot.x + 3.0 * u, pot.y - 2.0 * u), Pos2::new(pot.x + 2.2 * u, pot.y + 2.4 * u), Pos2::new(pot.x - 2.2 * u, pot.y + 2.4 * u)], rgb(204, 112, 84), Stroke::new(0.3 * u, rgb(150, 76, 56))));

    // lampa
    let lamp = Pos2::new(rect.right() - 8.0 * u, room.origin_y - 3.5 * u);
    p.line_segment([lamp, Pos2::new(lamp.x, lamp.y - 15.0 * u)], Stroke::new(0.8 * u, rgb(120, 96, 80)));
    ellipse(p, Pos2::new(lamp.x, lamp.y + 0.2 * u), 3.0 * u, 0.9 * u, rgb(120, 96, 80));
    if lamp_lit {
        for (r, a) in [(16.0f32, 14u8), (11.0, 22), (7.0, 34)] {
            p.circle_filled(Pos2::new(lamp.x, lamp.y - 14.0 * u), r * u, Color32::from_rgba_unmultiplied(255, 220, 140, a));
        }
    }
    let shade = if lamp_lit { rgb(255, 226, 150) } else { rgb(214, 190, 150) };
    p.add(Shape::convex_polygon(vec![Pos2::new(lamp.x - 2.0 * u, lamp.y - 19.0 * u), Pos2::new(lamp.x + 2.0 * u, lamp.y - 19.0 * u), Pos2::new(lamp.x + 3.6 * u, lamp.y - 14.0 * u), Pos2::new(lamp.x - 3.6 * u, lamp.y - 14.0 * u)], shade, Stroke::new(0.3 * u, rgb(170, 140, 100))));
}

/// Přítmí přes celou scénu (spánek bez světla, noc).
pub fn dim(p: &Painter, rect: Rect, amount: f32) {
    if amount > 0.01 {
        p.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(8, 12, 48, (amount * 255.0) as u8));
    }
}

pub fn draw_poop(p: &Painter, pos: Pos2, u: f32, t: f32, fresh: bool) {
    ellipse(p, Pos2::new(pos.x, pos.y + 0.2 * u), 3.4 * u, 0.9 * u, Color32::from_black_alpha(40));
    for (dy, rx, ry, c) in [(-1.0f32, 3.1f32, 1.5f32, rgb(120, 78, 46)), (-2.6, 2.4, 1.3, rgb(138, 90, 54)), (-4.0, 1.6, 1.2, rgb(154, 102, 62))] {
        ellipse(p, Pos2::new(pos.x, pos.y + dy * u), (rx + 0.35) * u, (ry + 0.35) * u, rgb(78, 48, 28));
        ellipse(p, Pos2::new(pos.x, pos.y + dy * u), rx * u, ry * u, c);
        ellipse(p, Pos2::new(pos.x - rx * 0.35 * u, pos.y + (dy - ry * 0.35) * u), rx * 0.3 * u, ry * 0.22 * u, alpha(Color32::WHITE, 70));
    }
    p.add(Shape::convex_polygon(vec![Pos2::new(pos.x - 0.9 * u, pos.y - 4.6 * u), Pos2::new(pos.x + 0.9 * u, pos.y - 4.6 * u), Pos2::new(pos.x + 0.2 * u, pos.y - 6.2 * u)], rgb(154, 102, 62), Stroke::new(0.3 * u, rgb(78, 48, 28))));
    if !fresh {
        for k in 0..3 {
            let ph = t * 1.5 + k as f32 * 2.1;
            let x0 = pos.x + (k as f32 - 1.0) * 1.8 * u;
            let pts: Vec<Pos2> = (0..=8).map(|i| {
                let s = i as f32 / 8.0;
                Pos2::new(x0 + (s * 6.0 + ph).sin() * 0.6 * u, pos.y - (6.0 + s * 5.0) * u)
            }).collect();
            p.add(Shape::line(pts, Stroke::new(0.25 * u, Color32::from_rgba_unmultiplied(110, 150, 70, 150))));
        }
        for k in 0..2 {
            let a = t * 3.0 + k as f32 * PI;
            p.circle_filled(Pos2::new(pos.x + a.cos() * 4.0 * u, pos.y - 8.0 * u + a.sin() * 1.6 * u), 0.3 * u, Color32::from_black_alpha(200));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Hungry,
    Sad,
    Scold,
    Sick,
}

/// Bublina s ikonou nad hlavou mazlíčka.
pub fn draw_bubble(p: &Painter, tip: Pos2, u: f32, icon: Icon, t: f32) {
    let bob = (t * 4.0).sin() * 0.7 * u;
    let c = Pos2::new(tip.x + 4.0 * u, tip.y - 8.0 * u + bob);
    p.add(Shape::convex_polygon(vec![Pos2::new(c.x - 3.0 * u, c.y + 3.0 * u), Pos2::new(c.x + 0.5 * u, c.y + 4.2 * u), Pos2::new(tip.x + 1.0 * u, tip.y + bob)], Color32::WHITE, Stroke::new(0.3 * u, rgb(120, 120, 140))));
    ellipse(p, Pos2::new(c.x, c.y + 0.35 * u), 6.0 * u, 5.4 * u, Color32::from_black_alpha(36));
    ellipse(p, c, 5.8 * u, 5.2 * u, Color32::WHITE);
    p.add(Shape::closed_line((0..32).map(|i| { let a = i as f32 / 32.0 * TAU; Pos2::new(c.x + a.cos() * 5.8 * u, c.y + a.sin() * 5.2 * u) }).collect(), Stroke::new(0.3 * u, rgb(120, 120, 140))));
    match icon {
        Icon::Hungry => {
            let pts = vec![Pos2::new(c.x, c.y - 3.4 * u), Pos2::new(c.x + 3.4 * u, c.y + 2.6 * u), Pos2::new(c.x - 3.4 * u, c.y + 2.6 * u)];
            p.add(Shape::convex_polygon(pts, rgb(252, 252, 248), Stroke::new(0.3 * u, rgb(90, 90, 100))));
            p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y + 1.4 * u), vec2(3.0 * u, 2.2 * u)), 0.0, rgb(40, 54, 50));
        }
        Icon::Sad => {
            for (dx, dy, r) in [(-1.6f32, 0.0f32, 1.9f32), (0.4, -0.9, 2.3), (2.0, 0.2, 1.7)] {
                p.circle_filled(Pos2::new(c.x + dx * u, c.y - 0.8 * u + dy * u), r * u, rgb(150, 160, 190));
            }
            for k in 0..3 {
                let s = ((t * 1.6 + k as f32 * 0.33) % 1.0) * 2.4;
                p.line_segment([Pos2::new(c.x - 1.8 * u + k as f32 * 1.8 * u, c.y + 1.2 * u + s * u), Pos2::new(c.x - 2.0 * u + k as f32 * 1.8 * u, c.y + 2.0 * u + s * u)], Stroke::new(0.4 * u, rgb(90, 150, 230)));
            }
        }
        Icon::Scold => {
            p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y - 0.9 * u), vec2(1.7 * u, 4.4 * u)), 0.8 * u, rgb(224, 56, 60));
            p.circle_filled(Pos2::new(c.x, c.y + 2.8 * u), 1.0 * u, rgb(224, 56, 60));
        }
        Icon::Sick => {
            p.circle_filled(Pos2::new(c.x, c.y - 0.6 * u), 3.2 * u, rgb(240, 244, 236));
            p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y + 2.5 * u), vec2(3.2 * u, 2.2 * u)), 0.4 * u, rgb(240, 244, 236));
            for sg in [-1.0f32, 1.0] {
                p.circle_filled(Pos2::new(c.x + sg * 1.2 * u, c.y - 0.5 * u), 0.85 * u, rgb(50, 56, 60));
            }
            p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y + 0.9 * u), vec2(0.5 * u, 0.9 * u)), 0.0, rgb(50, 56, 60));
            for k in 0..3 {
                p.rect_filled(Rect::from_center_size(Pos2::new(c.x + (k as f32 - 1.0) * 1.0 * u, c.y + 2.7 * u), vec2(0.3 * u, 1.3 * u)), 0.0, rgb(120, 126, 120));
            }
        }
    }
}

pub fn draw_tomb(p: &Painter, pos: Pos2, u: f32) {
    ellipse(p, Pos2::new(pos.x, pos.y), 9.0 * u, 1.8 * u, Color32::from_black_alpha(50));
    let mut pts = vec![Pos2::new(pos.x - 6.0 * u, pos.y)];
    for i in 0..=14 {
        let a = PI + i as f32 / 14.0 * PI;
        pts.push(Pos2::new(pos.x + a.cos() * 6.0 * u, pos.y - 12.0 * u + a.sin() * 6.0 * u));
    }
    pts.push(Pos2::new(pos.x + 6.0 * u, pos.y));
    p.add(Shape::convex_polygon(pts.clone(), rgb(176, 180, 190), Stroke::new(0.5 * u, rgb(96, 100, 112))));
    let inner: Vec<Pos2> = pts.iter().map(|q| Pos2::new(pos.x + (q.x - pos.x) * 0.84, pos.y + (q.y - pos.y) * 0.9 - 0.4 * u)).collect();
    p.add(Shape::convex_polygon(inner, rgb(196, 200, 210), Stroke::NONE));
    p.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y - 9.0 * u), vec2(1.3 * u, 6.0 * u)), 0.3 * u, rgb(110, 114, 126));
    p.rect_filled(Rect::from_center_size(Pos2::new(pos.x, pos.y - 10.2 * u), vec2(4.0 * u, 1.3 * u)), 0.3 * u, rgb(110, 114, 126));
    for (dx, col) in [(-5.2f32, rgb(250, 120, 150)), (5.4, rgb(250, 210, 90)), (-3.5, rgb(130, 170, 250))] {
        p.circle_filled(Pos2::new(pos.x + dx * u, pos.y + 0.2 * u), 0.9 * u, col);
        p.circle_filled(Pos2::new(pos.x + dx * u, pos.y + 0.2 * u), 0.35 * u, rgb(255, 245, 200));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum PKind {
    Heart,
    Crumb,
    Sparkle,
    Zzz,
    Note,
    Plus,
}

/// Částice v jednotkách scény vzhledem ke středu podlahy.
#[derive(Clone, Copy)]
pub struct Particle {
    pub kind: PKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub life: f32,
    pub size: f32,
}

impl Particle {
    pub fn new(kind: PKind, x: f32, y: f32, vx: f32, vy: f32, life: f32, size: f32) -> Self {
        Particle { kind, x, y, vx, vy, age: 0.0, life, size }
    }
    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        match self.kind {
            PKind::Crumb => self.vy += 38.0 * dt,
            PKind::Heart | PKind::Zzz | PKind::Note | PKind::Plus => self.vx += (self.age * 5.0).sin() * 0.12,
            PKind::Sparkle => self.vy += 6.0 * dt,
        }
    }
    pub fn alive(&self) -> bool {
        self.age < self.life
    }
}

fn heart(p: &Painter, c: Pos2, r: f32, col: Color32) {
    p.circle_filled(Pos2::new(c.x - r * 0.5, c.y - r * 0.2), r * 0.58, col);
    p.circle_filled(Pos2::new(c.x + r * 0.5, c.y - r * 0.2), r * 0.58, col);
    p.add(Shape::convex_polygon(vec![Pos2::new(c.x - r * 1.04, c.y - 0.0 * r), Pos2::new(c.x + r * 1.04, c.y - 0.0 * r), Pos2::new(c.x, c.y + r * 1.15)], col, Stroke::NONE));
}

pub fn draw_particles(p: &Painter, room: &Room, parts: &[Particle]) {
    let u = room.u;
    for q in parts {
        let k = (q.age / q.life).clamp(0.0, 1.0);
        let a = if k < 0.12 { k / 0.12 } else { 1.0 - ((k - 0.12) / 0.88).powi(2) };
        let c = room.pos(q.x, q.y + 3.0);
        let s = q.size * u;
        match q.kind {
            PKind::Heart => heart(p, c, s, Color32::from_rgba_unmultiplied(244, 80, 120, (255.0 * a) as u8)),
            PKind::Crumb => {
                p.circle_filled(c, s * 0.4, Color32::from_rgba_unmultiplied(214, 160, 96, (255.0 * a) as u8));
            }
            PKind::Sparkle => {
                let col = Color32::from_rgba_unmultiplied(255, 236, 130, (255.0 * a) as u8);
                let r = s * (1.0 - 0.4 * k);
                p.add(Shape::convex_polygon(vec![Pos2::new(c.x, c.y - r), Pos2::new(c.x + r * 0.28, c.y), Pos2::new(c.x, c.y + r), Pos2::new(c.x - r * 0.28, c.y)], col, Stroke::NONE));
                p.add(Shape::convex_polygon(vec![Pos2::new(c.x - r, c.y), Pos2::new(c.x, c.y - r * 0.28), Pos2::new(c.x + r, c.y), Pos2::new(c.x, c.y + r * 0.28)], col, Stroke::NONE));
            }
            PKind::Zzz => {
                p.text(c, Align2::CENTER_CENTER, "Z", FontId::proportional(s * 1.8), Color32::from_rgba_unmultiplied(120, 130, 220, (255.0 * a) as u8));
            }
            PKind::Note => {
                p.text(c, Align2::CENTER_CENTER, "♪", FontId::proportional(s * 1.8), Color32::from_rgba_unmultiplied(90, 170, 120, (255.0 * a) as u8));
            }
            PKind::Plus => {
                let col = Color32::from_rgba_unmultiplied(80, 200, 130, (255.0 * a) as u8);
                p.rect_filled(Rect::from_center_size(c, vec2(s * 0.5, s * 1.6)), s * 0.15, col);
                p.rect_filled(Rect::from_center_size(c, vec2(s * 1.6, s * 0.5)), s * 0.15, col);
            }
        }
    }
}
