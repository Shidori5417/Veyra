use fontdue::Font;
use std::collections::HashMap;
use tiny_skia::*;
pub struct Canvas {
    pub image: Pixmap,
    fonts: [Font; 2],
    glyphs: HashMap<(char, u16, bool, u32), (Pixmap, fontdue::Metrics)>,
}
fn paint(c: u32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, 255);
    p
}
impl Canvas {
    pub fn new() -> Self {
        #[cfg(windows)]
        let paths = [
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/segoeuib.ttf",
        ];
        #[cfg(not(windows))]
        let paths = [
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        ];
        Self {
            image: Pixmap::new(1432, 944).unwrap(),
            fonts: paths.map(|path| {
                Font::from_bytes(std::fs::read(path).unwrap(), Default::default()).unwrap()
            }),
            glyphs: HashMap::new(),
        }
    }
    pub fn text(&mut self, s: &str, x: i32, y: i32, size: u16, bold: bool, color: u32) {
        let font = &self.fonts[bold as usize];
        let mut xx = x as f32
            - s.chars()
                .map(|ch| font.metrics(ch, size as f32).advance_width)
                .sum::<f32>()
                / 2.;
        for ch in s.chars() {
            let (im, m) = self
                .glyphs
                .entry((ch, size, bold, color))
                .or_insert_with(|| {
                    let (m, mask) = font.rasterize(ch, size as f32);
                    let mut im =
                        Pixmap::new(m.width.max(1) as u32, m.height.max(1) as u32).unwrap();
                    for (px, a) in im.pixels_mut().iter_mut().zip(mask) {
                        *px = ColorU8::from_rgba(
                            (color >> 16) as u8,
                            (color >> 8) as u8,
                            color as u8,
                            a,
                        )
                        .premultiply();
                    }
                    (im, m)
                });
            self.image.draw_pixmap(
                xx.round() as i32 + m.xmin,
                y - m.height as i32 - m.ymin,
                im.as_ref(),
                &Default::default(),
                Transform::identity(),
                None,
            );
            xx += m.advance_width;
        }
    }
    fn fill(&mut self, path: Path, c: u32) {
        self.image.fill_path(
            &path,
            &paint(c),
            FillRule::Winding,
            Transform::identity(),
            None,
        )
    }
    pub fn circle(&mut self, x: f32, y: f32, r: f32, c: u32) {
        self.fill(PathBuilder::from_circle(x, y, r).unwrap(), c)
    }
    pub fn rect(&mut self, [x, y, w, h]: [f32; 4], r: f32, c: u32) {
        let mut b = PathBuilder::new();
        b.move_to(x + r, y);
        b.line_to(x + w - r, y);
        b.quad_to(x + w, y, x + w, y + r);
        b.line_to(x + w, y + h - r);
        b.quad_to(x + w, y + h, x + w - r, y + h);
        b.line_to(x + r, y + h);
        b.quad_to(x, y + h, x, y + h - r);
        b.line_to(x, y + r);
        b.quad_to(x, y, x + r, y);
        b.close();
        self.fill(b.finish().unwrap(), c)
    }
    pub fn path(&mut self, pts: &[(f32, f32)], width: f32, c: u32) {
        let mut b = PathBuilder::new();
        b.move_to(pts[0].0, pts[0].1);
        for &(x, y) in &pts[1..] {
            b.line_to(x, y)
        }
        let path = b.finish().unwrap();
        if width == 0. {
            self.fill(path, c)
        } else {
            self.image.stroke_path(
                &path,
                &paint(c),
                &Stroke {
                    width,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            )
        }
    }
    pub fn toggle(&mut self, x: f32, y: f32, on: bool) {
        self.rect([x, y, 64., 34.], 17., if on { 0x196aff } else { 0x9699ad });
        self.circle(x + if on { 47. } else { 17. }, y + 17., 14., 0xffffff)
    }
}
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[test]
fn duration_independent_of_refresh() {
    for hz in [60, 120, 144, 240, 360] {
        let steps = (hz as f32 * 0.3).ceil();
        assert_eq!(ease(steps / hz as f32 / 0.3), 1.);
    }
}
