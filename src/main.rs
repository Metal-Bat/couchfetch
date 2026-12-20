mod cli;
use cli::{Options, Simulation};
use couchfetch::{system, theme::Theme, view};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{buffer::Buffer, layout::Rect};
use std::{
    io::{self, IsTerminal},
    time::{Duration, Instant},
};
use system::{Host, Sampler};
use view::View;
fn main() -> io::Result<()> {
    let Some(opt) = Options::parse().unwrap_or_else(|e| {
        eprintln!("{e}\n{}", cli::HELP);
        std::process::exit(2)
    }) else {
        return Ok(());
    };
    let host = Host::new(opt.demo);
    let mut sampler = Sampler::default();
    let stats = if opt.demo {
        opt.sim.sample(0.)
    } else {
        sampler.sample();
        std::thread::sleep(Duration::from_millis(100));
        sampler.sample()
    };
    let mut view = View {
        host: &host,
        stats,
        env: opt.theme.targets(stats),
        theme: opt.theme,
        art_only: opt.art,
        message: opt.message,
        paused: false,
        demo: opt.demo,
        time: 0.,
    };
    if opt.plain
        || !io::stdout().is_terminal()
        || std::env::var("TERM").as_deref() == Ok("dumb")
        || std::env::var_os("NO_COLOR").is_some()
    {
        print!("{}", view.plain());
        return Ok(());
    }
    if opt.once || !io::stdin().is_terminal() {
        let (w, h) = crossterm::terminal::size()?;
        if w < view::MIN.0 || h <= view::MIN.1 {
            print!("{}", view.plain());
            return Ok(());
        }
        let mut buf = Buffer::empty(Rect::new(0, 0, w.min(120), (h - 1).min(24)));
        view.draw(&mut buf, false);
        return view::inline(&buf);
    }
    let mut term = ratatui::init();
    let result = run(&mut term, &mut view, &mut sampler, opt.fps, &opt.sim);
    ratatui::restore();
    result
}
fn run(
    term: &mut ratatui::DefaultTerminal,
    view: &mut View<'_>,
    sampler: &mut Sampler,
    fps: u32,
    sim: &Simulation,
) -> io::Result<()> {
    let interval = Duration::from_secs_f64(1. / fps as f64);
    let mut elapsed = Duration::ZERO;
    let mut last = Instant::now();
    let mut next = last;
    let mut sample_at = last + Duration::from_secs(1);
    let mut dirty = true;
    loop {
        let now = Instant::now();
        if !view.paused {
            elapsed += now - last;
            view.env
                .update(&view.theme, view.stats, (now - last).as_secs_f32());
        }
        last = now;
        view.time = elapsed.as_secs_f32();
        if !view.paused && now >= sample_at {
            view.stats = if view.demo {
                sim.sample(elapsed.as_secs_f64())
            } else {
                sampler.sample()
            };
            sample_at = now + Duration::from_secs(1);
        }
        if dirty || (!view.paused && now >= next) {
            term.draw(|f| view.draw(f.buffer_mut(), true))?;
            dirty = false;
            next = now + interval;
        }
        let wait = if view.paused {
            Duration::from_secs(1)
        } else {
            next.saturating_duration_since(Instant::now())
        };
        if !event::poll(wait)? {
            continue;
        }
        match event::read()? {
            Event::Resize(..) => dirty = true,
            Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                KeyCode::Char('q' | 'Q') | KeyCode::Esc => break,
                KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break,
                KeyCode::Char(' ') => {
                    view.paused = !view.paused;
                    last = Instant::now();
                    dirty = true;
                }
                KeyCode::Tab => {
                    view.theme = Theme::builtin(view.theme.scene.next());
                    view.env = view.theme.targets(view.stats);
                    dirty = true;
                }
                _ => {}
            },
            _ => {}
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use couchfetch::{system::Stats, theme::Scene};
    #[test]
    fn fits_terminal() {
        let host = Host::new(true);
        for (w, h) in [(0, 0), (38, 8), (72, 18), (80, 24), (110, 29), (205, 60)] {
            for scene in [Scene::Ocean, Scene::Lake, Scene::Ember] {
                let mut buf = Buffer::empty(Rect::new(0, 0, w, h));
                let v = View {
                    host: &host,
                    stats: Stats::demo(0.),
                    theme: Theme::builtin(scene),
                    env: Theme::builtin(scene).targets(Stats::demo(0.)),
                    art_only: false,
                    message: None,
                    paused: false,
                    demo: true,
                    time: 0.,
                };
                v.draw(&mut buf, true);
                if w >= 72 {
                    let text = buf.content.iter().map(|c| c.symbol()).collect::<String>();
                    for s in ["DEMO", "Fedora Linux", "Uptime", "CPU", "Q quit", "▀"] {
                        assert!(text.contains(s), "{w} {s}");
                    }
                }
            }
        }
    }
}
