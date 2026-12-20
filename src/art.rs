//! Procedural scenes. Each color is a virtual pixel, two per terminal row.
//! Animation depends on elapsed time, never the number of frames presented.
use crate::theme::{Environment, Scene, Theme};
use std::f32::consts::PI;
pub type Ink = [u8; 3];
pub const BASE: Ink = [7, 14, 30];
pub fn blend(a: Ink, b: Ink, p: f32) -> Ink {
    let p = p.clamp(0., 1.);
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * p).round() as u8)
}
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<Ink>,
}
impl Canvas {
    fn dot(&mut self, x: i32, y: i32, ink: Ink, alpha: f32) {
        if x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32 {
            let i = y as usize * self.w + x as usize;
            self.pixels[i] = blend(self.pixels[i], ink, alpha)
        }
    }
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![BASE; w * h],
        }
    }
    pub fn paint(&mut self, theme: &Theme, t: f32, env: Environment) {
        let t = t * theme.speed;
        match theme.scene {
            Scene::Ocean => self.ocean(t, env),
            Scene::Lake => self.lake(t, env),
            Scene::Ember => self.ember(t, env),
        }
        for pixel in &mut self.pixels {
            let amount = *pixel.iter().max().unwrap() as f32 / 255.;
            *pixel = blend(*pixel, theme.accent, amount * 0.12);
        }
        // Blend into the text area. A narrow terminal still gets the full scene.
        for row in self.pixels.chunks_exact_mut(self.w) {
            for (i, col) in row.iter_mut().enumerate().take(8) {
                *col = blend(BASE, *col, i as f32 / 8.);
            }
        }
    }
    fn ocean(&mut self, t: f32, env: Environment) {
        let w = self.w as f32;
        let h = self.h as f32;
        let r = w.min(h) * 0.24;
        for y in 0..self.h {
            let v = y as f32 / h;
            for x in 0..self.w {
                let u = x as f32 / w;
                let a = (u - 0.69) / (0.55 + v);
                let shaft = (a * 24. + t * 0.32 + (a * 9. - t * 0.4).sin())
                    .cos()
                    .max(0.)
                    .powi(4);
                let caustic = (u * 46. + t * 1.2 + (u * 13. + v * 48. + t).sin() * 3.).sin();
                let lum =
                    (0.34 + (0.18 + 0.46 * env.glow) * shaft + 0.19 * caustic * (-v * 16.).exp())
                        * (1. - v).powi(3);
                self.pixels[y * self.w + x] = blend([6, 16, 40], [24, 165, 184], lum);
            }
        }
        for i in 0..(42. + env.density * 95.) as usize {
            let k = i as f32;
            let x =
                (k * 17.34 + 4. * env.motion * (k + t).sin() + t * (0.3 + (k * 9.).sin() * 0.2))
                    .rem_euclid(w);
            let y = (k * k * 7.324 - t * (0.6 + 0.6 * (k * 4.).cos())).rem_euclid(h);
            self.dot(
                x as i32,
                y as i32,
                [123, 229, 246],
                0.25 + 0.18 * (t + k).cos(),
            );
        }
        for (dx, dy, size, phase) in [
            (0.23, 0.23, 0.31, 3.),
            (0.85, 0.19, 0.38, 1.4),
            (0.24, 0.63, 0.48, 0.7),
            (0.57, 0.40, 1., 0.),
        ] {
            let time = t + phase;
            let x = w * dx + (0.04 + 0.16 * env.motion) * r * (time * 0.7).sin();
            let y = h * dy + r * size * 0.15 * (time * 1.6).sin();
            self.jelly(x, y, r * size, time, size);
        }
    }
    fn jelly(&mut self, x: f32, y: f32, r: f32, t: f32, size: f32) {
        let pulse = (t * 3.).cos();
        let width = r * (1. + 0.09 * pulse);
        let height = r * (0.77 - 0.12 * pulse);
        let aqua = [110, 248, 228];
        let rosy = [255, 137, 140];
        let gold = [255, 223, 163];
        let brightness = 0.42 + size * 0.58;
        // Unequal strands follow a travelling wave delayed toward their tips.
        for i in 0..9 {
            let k = i as f32;
            let offset = (k - 4.) * 0.18;
            let len = r * (1.1 + 1.12 * (k * 2.7).cos().abs());
            for j in 0..=(len * 2.) as i32 {
                let p = j as f32 / (len * 2.);
                let swing =
                    (p * 8. - 2. * t + k).sin() * (0.05 + 0.13 * p) + p * 0.28 * (p * 4. - t).cos();
                let xx = x + width * (offset * (1. - 0.45 * p) + swing);
                let yy = y + p * len;
                self.dot(
                    xx.round() as i32,
                    yy.round() as i32,
                    if i % 2 == 0 { rosy } else { aqua },
                    (0.65 - p * 0.49) * brightness,
                );
            }
        }
        for j in -(height.ceil() as i32) - 3..=3 {
            for i in -(width.ceil() as i32) - 2..=width.ceil() as i32 + 2 {
                let u = i as f32 / width;
                let v = j as f32 / height;
                let dist = (u * u + v * v).sqrt();
                let edge = 0.04 + 0.075 * (u * 14. + t * 2.).sin();
                let rim = (v - edge).abs() < 0.65 / height;
                let xx = x.round() as i32 + i;
                let yy = y.round() as i32 + j;
                if u.abs() <= 1. && (rim || (dist <= 1. && v <= edge)) {
                    let rib = (u.atan2(-v + 0.22) * 8. + t * 0.3).cos().max(0.);
                    let mut ink = blend([149, 69, 164], rosy, 0.38 + 0.52 * rib);
                    if dist > 0.86 {
                        ink = blend(rosy, gold, 0.68);
                    }
                    if rim {
                        ink = aqua
                    }
                    self.dot(xx, yy, ink, brightness);
                } else if dist < 1.35 && v < 0. {
                    self.dot(xx, yy, rosy, 0.22 * brightness * (1.35 - dist));
                }
            }
        }
    }

    // The fire is a stack of tapered flames, with a brighter inner core.
    fn ember(&mut self, t: f32, env: Environment) {
        let (w, h) = (self.w as f32, self.h as f32);
        let r = w.min(h);
        let cx = 0.53 * w;
        let base = 0.78 * h;
        for y in 0..self.h {
            let v = y as f32 / h;
            for x in 0..self.w {
                let u = x as f32 / w;
                let d = (x as f32 - cx).hypot(y as f32 - base) / r;
                let mut ink = blend([10, 14, 40], [110, 53, 76], v);
                if v > 0.38 + 0.13 * (u * 10. + 1.).sin() + 0.04 * (u * 22.).cos() {
                    ink = [41, 36, 67]
                }
                if v > 0.56 + 0.08 * (u * 9.).sin() {
                    ink = [22, 23, 45]
                }
                if v > 0.73 {
                    ink = [20, 16, 31]
                }
                self.pixels[y * self.w + x] = blend(
                    ink,
                    [243, 86, 39],
                    (-d * 4.).exp() * (0.55 + 0.3 * env.glow + 0.06 * (t * 9.).cos()),
                );
            }
        }
        for i in 0..38 {
            let x = (i * i * 29 + i * 53 + 1) % self.w;
            let y = (i * 19 + i * i * 5 + 7) % (self.h / 4);
            self.dot(
                x as i32,
                y as i32,
                [255, 222, 178],
                0.45 + 0.31 * (i as f32 + t).sin(),
            );
        }
        for (u, size) in [
            (0.13, 0.41),
            (0.23, 0.27),
            (0.78, 0.29),
            (0.9, 0.49),
            (0.99, 0.36),
        ] {
            let height = h * size;
            let x = (u * w) as i32;
            for j in 0..height as i32 {
                let width = ((j as f32 * 0.22) * (0.68 + 0.32 * (j % 4) as f32 / 3.)) as i32;
                for k in -width..=width {
                    self.dot(x + k, (h * 0.76 - height) as i32 + j, [9, 15, 32], 1.);
                }
            }
        }
        for dir in [-1., 1.] {
            for x in -(0.2 * r) as i32..=(0.2 * r) as i32 {
                let y = base + 0.04 * r + dir * x as f32 * 0.23;
                for j in 0..=(r * 0.055) as i32 {
                    self.dot(
                        cx as i32 + x,
                        y as i32 + j,
                        if j == 0 { [182, 81, 47] } else { [70, 39, 40] },
                        1.,
                    );
                }
            }
        }
        for k in [-1.0_f32, 1., 0.] {
            let height =
                r * (0.33 + 0.13 * env.motion - 0.13 * k.abs() + 0.04 * (t * 6. + k).sin());
            for j in 0..=height as i32 {
                let v = j as f32 / height;
                let width = (0.13 - 0.05 * k.abs()) * r * (1. - v).powf(0.68);
                let x = cx + k * r * 0.103 + r * 0.055 * v * (v * 6. - t * 4. + k).sin();
                for i in -(width as i32)..=width as i32 {
                    let heat = 1. - (i as f32 / (width + 0.01)).abs() * 0.56 - v * 0.54;
                    let c = if heat > 0.76 {
                        [255, 245, 175]
                    } else if heat > 0.5 {
                        [255, 181, 52]
                    } else if heat > 0.28 {
                        [255, 99, 36]
                    } else {
                        [239, 57, 45]
                    };
                    self.dot(x.round() as i32 + i, base as i32 - j, c, 1.);
                }
            }
        }
        for i in 0..(6. + env.density * 36.) as usize {
            let n = i as f32;
            let age = (n * 0.618 + t * (0.36 + 0.13 * n.sin())).fract();
            let x = cx + r * (0.14 * (n * 7.).cos() + 0.12 * age * (n + t * 2.).sin());
            self.dot(
                x as i32,
                (base - r * (0.13 + age * 0.6)) as i32,
                [255, 194, 73],
                1. - age * 0.91,
            );
        }
    }
    fn lake(&mut self, t: f32, env: Environment) {
        let w = self.w as f32;
        let h = self.h as f32;
        let horizon = (0.66 * h) as usize;
        let mx = 0.68 * w;
        let my = h * 0.29;
        let r = w.min(h) * 0.105;
        for x in 0..self.w {
            let u = x as f32 / w;
            let band = 0.3
                + (0.08 + 0.11 * env.motion) * (u * 6. + t * 0.54).sin()
                + 0.035 * (u * 15. - t * 0.92).sin();
            for y in 0..horizon {
                let v = y as f32 / h;
                let mut ink = blend([13, 21, 57], [127, 81, 141], (v * 1.5).powi(2));
                let strength = (0.66 + env.glow * 0.33) * (0.78 + 0.18 * (u * 95. + t).cos());
                let glow = (-(v - band).abs() * if v > band { 34. } else { 8. }).exp();
                ink = blend(ink, [74, 237, 197], glow * strength);
                let d = (((x as f32 - mx).powi(2) + (y as f32 - my).powi(2)).sqrt()) / r;
                if d < 1. {
                    ink = [255, 229, 168]
                } else {
                    ink = blend(ink, [253, 191, 134], 0.38 * (-(d - 1.) * 1.4).exp());
                }
                self.pixels[y * self.w + x] = ink;
            }
        }
        for i in 0..(23. + env.density * 80.) as usize {
            let x = (37 * i + 11 * i * i + 9) % self.w;
            let y = (i * 83 + 7 * i * i + 13) % (horizon * 2 / 3);
            if (x as f32 - mx).hypot(y as f32 - my) > r {
                self.dot(
                    x as i32,
                    y as i32,
                    [247, 240, 217],
                    0.56 + 0.36 * (i as f32 + t * 2.).sin(),
                );
            }
        }
        // Angular peaks with snow on one face.
        for (cx, peak, spread, ink) in [
            (0.48, 0.39, 0.39, [53, 53, 101]),
            (0.92, 0.35, 0.37, [38, 46, 86]),
            (0.21, 0.32, 0.4, [24, 38, 75]),
        ] {
            for x in 0..self.w {
                let u = (x as f32 / w - cx) / spread;
                let top = peak + 0.31 * u.abs() + 0.012 * (x as f32 * 1.43).cos();
                for y in (top * h) as usize..horizon {
                    let dy = y as f32 / h - peak;
                    let shade = if u > 0. {
                        blend(ink, [104, 99, 159], 0.45)
                    } else {
                        ink
                    };
                    let snow = if dy < 0.09 + 0.018 * (x as f32 * 2.).cos() && u > -0.06 {
                        [182, 178, 210]
                    } else {
                        shade
                    };
                    self.pixels[y * self.w + x] = snow;
                }
            }
        }
        for x in 0..self.w {
            let dx = (x as f32 / w - 0.66).abs();
            let height = (h * (0.03 + 0.31 * dx) * (0.65 + 0.3 * (x as f32 * 2.3).sin())) as usize;
            for j in 0..=height {
                let half = if height - j > 3 && j > 0 { 1 } else { 0 };
                for d in -half..=half {
                    self.dot(x as i32 + d, (horizon - j - 1) as i32, [9, 21, 44], 1.)
                }
            }
        }
        for y in horizon..self.h {
            let v = (y - horizon) as f32;
            let ripple = (v * 2. + 2.6 * t).cos() + (v * 0.8 - 1.7 * t).sin();
            for x in 0..self.w {
                let xx = (x as i32 + (ripple * 1.55) as i32).clamp(0, self.w as i32 - 1) as usize;
                let reflection = self.pixels[(2 * horizon - y - 1) * self.w + xx];
                let mut ink = blend([10, 29, 52], reflection, 0.65 + 0.14 * ripple);
                let d = ((x as f32 - mx) + ripple * 1.5).abs();
                if d < r * (0.5 + 0.45 * (v * 2.7 + t * 2.).cos())
                    && (v * PI * 0.95 + t * 2.1).sin() > 0.
                {
                    ink = blend(ink, [255, 218, 142], 0.75);
                }
                self.pixels[y * self.w + x] = ink;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_drives_all_scenes() {
        for scene in [Scene::Ocean, Scene::Lake, Scene::Ember] {
            let theme = Theme::builtin(scene);
            let env = theme.targets(crate::system::Stats::demo(0.));
            for (w, h) in [(26, 36), (67, 48), (120, 100)] {
                let mut c = Canvas::new(w, h);
                c.paint(&theme, 1., env);
                let pixels = c.pixels.clone();
                c.paint(&theme, 2., env);
                assert_ne!(pixels, c.pixels);
                c.paint(&theme, 1., env);
                assert_eq!(pixels, c.pixels)
            }
        }
    }
}
