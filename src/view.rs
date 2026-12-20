//! Paint a character buffer that Ratatui can diff, or print it once inline.
use crate::art::{Canvas, Ink, BASE};
use crate::system::{Host, Stats};
use crate::theme::{Environment, Theme};
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier, Style},
};
use std::io::{self, Write};
pub const MIN: (u16, u16) = (72, 18);
const CREAM: Ink = [248, 239, 215];
const MUTED: Ink = [142, 171, 196];
const CORAL: Ink = [255, 162, 124];
const JADE: Ink = [103, 229, 205];
const LILAC: Ink = [191, 173, 254];

fn rgb([r, g, b]: Ink) -> Color {
    Color::Rgb(r, g, b)
}
pub struct View<'a> {
    pub host: &'a Host,
    pub stats: Stats,
    pub theme: Theme,
    pub env: Environment,
    pub art_only: bool,
    pub message: Option<String>,
    pub paused: bool,
    pub demo: bool,
    pub time: f32,
}
impl View<'_> {
    fn info(&self) -> [(&str, &str); 5] {
        let h = &self.host;
        [
            ("OS", &h.os),
            ("Kernel", &h.kernel),
            ("Chip", &h.cpu),
            ("Shell", &h.shell),
            ("Term", &h.term),
        ]
    }
    pub fn plain(&self) -> String {
        if let Some(msg) = &self.message {
            return format!("{msg}\n");
        }
        if self.art_only {
            return format!("{}\n", self.theme.name);
        }
        let mut s = if self.demo {
            "Couchfetch / DEMO\n"
        } else {
            "Couchfetch\n"
        }
        .to_owned();
        for (k, v) in self.info() {
            s += &format!("{k:<8}{v}\n")
        }
        s += &format!("Uptime  {}\n", self.stats.uptime());
        for (k, _, v) in self.stats.meters() {
            s += &format!("{k:<8}{v}\n")
        }
        s
    }
    pub fn draw(&self, buf: &mut Buffer, interactive: bool) {
        let area = buf.area;
        let (w, h) = (area.width, area.height);
        let base = Style::default().fg(rgb(CREAM)).bg(rgb(BASE));
        buf.set_style(area, base);
        if w < MIN.0 || h < MIN.1 {
            if w > 0 && h > 0 {
                buf.set_stringn(
                    0,
                    0,
                    "Resize to 72 x 18 or press q to quit",
                    w as usize,
                    base,
                );
            }
            return;
        }
        let n = w.min(160);
        let rows = h.min(50);
        let left = (w - n) / 2;
        let top = (h - rows) / 2;
        let panel = if self.art_only {
            0
        } else {
            (n * 42 / 100).clamp(35, 55)
        };
        let art_width = (n - panel) as usize;
        let mut img = Canvas::new(art_width, rows as usize * 2);
        img.paint(&self.theme, self.time, self.env);
        for y in 0..rows {
            for x in 0..art_width {
                let i = 2 * y as usize * art_width + x;
                let (a, b) = (img.pixels[i], img.pixels[i + art_width]);
                let cell = &mut buf[(left + panel + x as u16, top + y)];
                cell.set_char(if a == b { ' ' } else { '▀' })
                    .set_fg(rgb(a))
                    .set_bg(rgb(b));
            }
        }
        if self.art_only {
            return;
        }
        let pad = if n < 88 { 2 } else { 4 };
        let max = panel - pad;
        let mut text = |x: u16, y: u16, s: &str, color: Ink, bold: bool| {
            let mut style = base.fg(rgb(color));
            if bold {
                style = style.add_modifier(Modifier::BOLD);
            }
            let limit = (max - x) as usize;
            let mut v = s.to_string();
            if v.chars().count() > limit {
                v = v.chars().take(limit - 1).collect::<String>() + "…";
            }
            buf.set_stringn(left + pad + x, top + y, v, limit, style);
        };
        let start = (rows - 17) / 2;
        let title = &self.theme.name;
        text(0, start, "couchfetch", CREAM, true);
        text(12, start, &format!("/ {title}"), self.theme.accent, false);
        if self.demo {
            text(27, start, "DEMO", CORAL, true)
        }
        if let Some(msg) = &self.message {
            let width = (max - 2) as usize;
            let lines = msg.as_bytes().chunks(width);
            let y = start + 8 - lines.len() as u16 / 2;
            for (i, line) in lines.enumerate() {
                text(0, y + i as u16, "│", self.theme.accent, true);
                text(
                    2,
                    y + i as u16,
                    std::str::from_utf8(line).unwrap_or("?"),
                    CREAM,
                    true,
                );
            }
        } else {
            for (i, (k, v)) in self.info().into_iter().enumerate() {
                text(0, start + 2 + i as u16, k, MUTED, false);
                text(8, start + 2 + i as u16, v, CREAM, false);
            }
            text(0, start + 7, "Uptime", MUTED, false);
            text(8, start + 7, &self.stats.uptime(), CREAM, false);
            let bar = (max - 8).min(27);
            for (i, (k, ratio, val)) in self.stats.meters().into_iter().enumerate() {
                let y = start + 9 + i as u16 * 2;
                let ink = [CORAL, JADE, LILAC][i];
                text(0, y, k, ink, true);
                text(8, y, &val, CREAM, false);
                let count =
                    (ratio.unwrap_or(0.).clamp(0., 100.) * bar as f64 / 100.).round() as u16;
                if count > 0 {
                    text(8, y + 1, &"━".repeat(count as usize), ink, false);
                }
                if count < bar {
                    text(
                        8 + count,
                        y + 1,
                        &"━".repeat((bar - count) as usize),
                        [43, 62, 85],
                        false,
                    )
                }
            }
        }
        if interactive {
            text(
                0,
                start + 16,
                if self.paused {
                    "Tab scene   Space play    Q quit"
                } else {
                    "Tab scene   Space pause   Q quit"
                },
                MUTED,
                false,
            );
        }
    }
}

pub fn inline(buf: &Buffer) -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for y in 0..buf.area.height {
        let mut last = None;
        for x in 0..buf.area.width {
            let c = &buf[(x, y)];
            if last != Some((c.fg, c.bg, c.modifier)) {
                if let (Color::Rgb(r, g, b), Color::Rgb(u, v, w)) = (c.fg, c.bg) {
                    let attr = if c.modifier.contains(Modifier::BOLD) {
                        1
                    } else {
                        22
                    };
                    write!(out, "\x1b[{attr};38;2;{r};{g};{b};48;2;{u};{v};{w}m")?;
                }
                last = Some((c.fg, c.bg, c.modifier));
            }
            write!(out, "{}", c.symbol())?;
        }
        writeln!(out, "\x1b[0m")?;
    }
    out.flush()
}
