//! Emit 120 demo frames as rows of (UTF-8 symbol,ink,background) tab-separated cells.
use couchfetch::{
    system,
    theme::{Scene, Theme},
    view,
};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut file = io::BufWriter::new(io::stdout().lock());
    let host = system::Host::new(true);
    for k in 0..120 {
        let t = k as f32 / 10.;
        let theme = Theme::builtin([Scene::Ocean, Scene::Lake, Scene::Ember][k / 40]);
        let v = view::View {
            host: &host,
            stats: system::Stats::demo(t.floor() as f64),
            time: t,
            env: theme.targets(system::Stats::demo(t.floor() as f64)),
            theme,
            art_only: false,
            message: None,
            paused: false,
            demo: true,
        };
        let mut buf = Buffer::empty(Rect::new(0, 0, 104, 26));
        v.draw(&mut buf, true);
        for c in &buf.content {
            if let (Color::Rgb(r, g, b), Color::Rgb(u, v, w)) = (c.fg, c.bg) {
                writeln!(file, "{}\t{r},{g},{b}\t{u},{v},{w}", c.symbol())?;
            }
        }
    }
    file.flush()
}
