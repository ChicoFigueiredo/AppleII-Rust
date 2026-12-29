//! An egui host without a window: feeds input, keeps the textures and paints the output on the CPU
//! the way the wgpu renderer does (gamma-space blending, premultiplied alpha).

use egui::epaint::{ClippedShape, ImageDelta, Primitive, Vertex};
use egui::{
    Color32, ColorImage, Context, Event, ImageData, Key, Modifiers, PointerButton, Pos2, Rect,
    TextureFilter, TextureId, Theme, Vec2,
};
use image::RgbaImage;
use std::collections::HashMap;

pub struct Host {
    pub ctx: Context,
    pub size: Vec2,
    pub ppp: f32,
    theme: Theme,
    time: f64,
    textures: HashMap<TextureId, (ColorImage, bool)>,
    shapes: Vec<ClippedShape>,
}

impl Host {
    pub fn new(size: [f32; 2], ppp: f32, theme: Theme) -> Self {
        let ctx = Context::default();
        apple2_rust_shell::theme::install(&ctx);
        Host {
            ctx,
            size: size.into(),
            ppp,
            theme,
            time: 0.0,
            textures: HashMap::new(),
            shapes: Vec::new(),
        }
    }

    pub fn frame(&mut self, events: Vec<Event>, run: impl FnMut(&Context)) {
        self.time += 1.0 / 30.0;
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            system_theme: Some(self.theme),
            time: Some(self.time),
            max_texture_side: Some(8192),
            focused: true,
            events,
            ..Default::default()
        };
        if let Some(v) = raw.viewports.get_mut(&egui::ViewportId::ROOT) {
            v.native_pixels_per_point = Some(self.ppp);
        }
        apple2_rust_shell::theme::widgets::leave_tab_to_the_apple(&self.ctx, &mut raw);
        let out = self.ctx.run(raw, run);
        for (id, delta) in out.textures_delta.set {
            self.set_texture(id, delta);
        }
        for id in out.textures_delta.free {
            self.textures.remove(&id);
        }
        self.shapes = out.shapes;
    }

    fn set_texture(&mut self, id: TextureId, delta: ImageDelta) {
        let img = match &delta.image {
            ImageData::Color(c) => (**c).clone(),
            ImageData::Font(f) => ColorImage {
                size: f.size,
                pixels: f.srgba_pixels(None).collect(),
            },
        };
        let nearest = delta.options.magnification == TextureFilter::Nearest;
        match delta.pos {
            None => {
                self.textures.insert(id, (img, nearest));
            }
            Some([x, y]) => {
                let (dst, _) = self.textures.get_mut(&id).expect("texture exists");
                for row in 0..img.size[1] {
                    let o = (y + row) * dst.size[0] + x;
                    dst.pixels[o..o + img.size[0]]
                        .copy_from_slice(&img.pixels[row * img.size[0]..][..img.size[0]]);
                }
            }
        }
    }

    /// Every visible text of the last frame with its rectangle.
    pub fn texts(&self) -> Vec<(String, Rect)> {
        fn walk(s: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
            match s {
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    if clip.intersects(r) {
                        out.push((t.galley.text().to_string(), r));
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in &self.shapes {
            walk(&c.shape, c.clip_rect, &mut out);
        }
        out
    }

    /// Rectangles of exactly `size` drawn without being cut by their panel.
    pub fn whole_rects(&self, size: Vec2) -> usize {
        self.shapes
            .iter()
            .filter(|c| match &c.shape {
                egui::Shape::Rect(r) => {
                    (r.rect.size() - size).length() < 0.1 && c.clip_rect.contains_rect(r.rect)
                }
                _ => false,
            })
            .count()
    }

    pub fn has_text(&self, text: &str) -> bool {
        self.texts().iter().any(|(t, _)| t == text)
    }

    /// Clicks the topmost widget whose text is exactly `text`.
    pub fn click(&mut self, text: &str, run: impl FnMut(&Context)) {
        let (_, r) = self
            .texts()
            .into_iter()
            .rfind(|(t, _)| t == text)
            .unwrap_or_else(|| panic!("no `{text}` on screen: {:?}", self.texts()));
        self.click_at(r.center(), run);
    }

    /// Clicks `text` after turning the wheel over its scrolling panel until it is in sight.
    #[allow(dead_code)] // the Machines screens only
    pub fn click_scrolled(&mut self, text: &str, mut run: impl FnMut(&Context)) {
        fn walk(s: &egui::Shape, clip: Rect, text: &str, out: &mut Option<(Rect, Rect)>) {
            match s {
                egui::Shape::Text(t) if t.galley.text() == text => {
                    *out = Some((t.galley.rect.translate(t.pos.to_vec2()), clip));
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, text, out)),
                _ => {}
            }
        }
        for _ in 0..60 {
            let mut found = None;
            for c in &self.shapes {
                walk(&c.shape, c.clip_rect, text, &mut found);
            }
            let (r, clip) = found.unwrap_or_else(|| panic!("no `{text}`: {:?}", self.texts()));
            let window = Rect::from_min_size(Pos2::ZERO, self.size);
            if clip.contains_rect(r) && window.contains_rect(r) {
                return self.click_at(r.center(), run);
            }
            // the row is cut by its own rectangle, which is as wide as the panel
            let over = Pos2::new(r.center().x, window.center().y);
            let down = r.center().y > window.center().y;
            let wheel = Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0.0, if down { -40.0 } else { 40.0 }),
                modifiers: Modifiers::NONE,
            };
            self.frame(vec![Event::PointerMoved(over)], &mut run);
            self.frame(vec![wheel], &mut run);
            self.frame(vec![], &mut run);
        }
        panic!("`{text}` never came into sight");
    }

    /// Clicks whatever is at `pos`.
    pub fn click_at(&mut self, pos: Pos2, mut run: impl FnMut(&Context)) {
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos)], &mut run);
        self.frame(vec![button(true)], &mut run);
        self.frame(vec![button(false)], &mut run);
        self.frame(vec![Event::PointerGone], &mut run);
    }

    pub fn key(&mut self, key: Key, mut run: impl FnMut(&Context)) {
        let ev = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![ev(true)], &mut run);
        self.frame(vec![ev(false)], &mut run);
    }

    pub fn paint(&self) -> RgbaImage {
        let (w, h) = (
            (self.size.x * self.ppp).round() as usize,
            (self.size.y * self.ppp).round() as usize,
        );
        let mut px = vec![Color32::BLACK; w * h];
        for p in self.ctx.tessellate(self.shapes.clone(), self.ppp) {
            let Primitive::Mesh(m) = p.primitive else {
                continue;
            };
            let Some(tex) = self.textures.get(&m.texture_id) else {
                continue;
            };
            let c = p.clip_rect;
            let edge = |v: f32, max: usize| ((v * self.ppp).round().max(0.0) as usize).min(max);
            let clip = [
                edge(c.min.x, w),
                edge(c.min.y, h),
                edge(c.max.x, w),
                edge(c.max.y, h),
            ];
            for t in m.indices.as_chunks::<3>().0 {
                let v = [0, 1, 2].map(|i| m.vertices[t[i] as usize]);
                triangle(&mut px, w, clip, v, self.ppp, tex);
            }
        }
        let bytes = px.iter().flat_map(|c| [c.r(), c.g(), c.b(), 255]).collect();
        RgbaImage::from_raw(w as u32, h as u32, bytes).unwrap()
    }
}

fn sample((img, nearest): &(ColorImage, bool), u: f32, v: f32) -> [f32; 4] {
    let (w, h) = (img.size[0] as i32, img.size[1] as i32);
    let at = |x: i32, y: i32| {
        let c = img.pixels[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
        c.to_array().map(f32::from)
    };
    let (x, y) = (u * w as f32, v * h as f32);
    if *nearest {
        return at(x.floor() as i32, y.floor() as i32);
    }
    let (x, y) = (x - 0.5, y - 0.5);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (x0, y0) = (x0 as i32, y0 as i32);
    let (a, b, c, d) = (
        at(x0, y0),
        at(x0 + 1, y0),
        at(x0, y0 + 1),
        at(x0 + 1, y0 + 1),
    );
    std::array::from_fn(|i| {
        (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy
    })
}

fn triangle(
    px: &mut [Color32],
    w: usize,
    clip: [usize; 4],
    mut v: [Vertex; 3],
    ppp: f32,
    tex: &(ColorImage, bool),
) {
    let cross = |a: Pos2, b: Pos2, p: Pos2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    for q in &mut v {
        q.pos = (q.pos.to_vec2() * ppp).to_pos2();
    }
    let area = cross(v[0].pos, v[1].pos, v[2].pos);
    if area == 0.0 {
        return;
    }
    if area < 0.0 {
        v.swap(1, 2);
    }
    let area = area.abs();
    // top-left rule: neighbouring triangles never paint the same pixel twice
    let inside =
        |a: Pos2, b: Pos2, e: f32| e > 0.0 || e == 0.0 && (b.y < a.y || b.y == a.y && b.x > a.x);
    let r = Rect::from_points(&v.map(|q| q.pos));
    let (x0, x1) = (
        clip[0].max(r.min.x.max(0.0) as usize),
        clip[2].min(r.max.x.max(0.0).ceil() as usize),
    );
    let (y0, y1) = (
        clip[1].max(r.min.y.max(0.0) as usize),
        clip[3].min(r.max.y.max(0.0).ceil() as usize),
    );
    let col = v.map(|q| q.color.to_array().map(f32::from));
    for y in y0..y1 {
        for x in x0..x1 {
            let p = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
            let e = [
                cross(v[1].pos, v[2].pos, p),
                cross(v[2].pos, v[0].pos, p),
                cross(v[0].pos, v[1].pos, p),
            ];
            if !(inside(v[1].pos, v[2].pos, e[0])
                && inside(v[2].pos, v[0].pos, e[1])
                && inside(v[0].pos, v[1].pos, e[2]))
            {
                continue;
            }
            let k = e.map(|e| e / area);
            let mix = |f: [f32; 3]| k[0] * f[0] + k[1] * f[1] + k[2] * f[2];
            let t = sample(tex, mix(v.map(|q| q.uv.x)), mix(v.map(|q| q.uv.y)));
            let src: [f32; 4] =
                std::array::from_fn(|i| mix([col[0][i], col[1][i], col[2][i]]) * t[i] / 255.0);
            let dst = &mut px[y * w + x];
            let d = dst.to_array().map(f32::from);
            let out: [u8; 4] = std::array::from_fn(|i| {
                (src[i] + d[i] * (1.0 - src[3] / 255.0))
                    .round()
                    .clamp(0.0, 255.0) as u8
            });
            *dst = Color32::from_rgba_premultiplied(out[0], out[1], out[2], out[3]);
        }
    }
}
