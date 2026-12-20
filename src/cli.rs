use couchfetch::{
    system::Stats,
    theme::{Scene, Theme},
};
use std::io::{self, IsTerminal, Read};
pub const HELP: &str = "couchfetch [live|art|say TEXT] [OPTIONS]
  --theme NAME|FILE    ocean, lake, ember, or a local .toml file
  --scene NAME         alias for --theme
  --random             choose an initial built-in location
  --demo               use fictional machine information
  --simulate cpu=90,ram=60,disk=30  override demo percentages
  --fps 1..30          target frames per second (default 15)
  --once               print one frame and leave it in the scrollback
  --plain              text only (automatic for redirected output)
  theme list           show built-ins
  theme validate FILE  check a local theme
  theme create         print a template to redirect into a file

Default is live. Tab cycles locations. Space freezes the view. Q or Esc exits.";
#[derive(Default)]
pub struct Simulation {
    cpu: Option<f64>,
    ram: Option<f64>,
    disk: Option<f64>,
}
impl Simulation {
    fn update(&mut self, s: &str) -> Result<(), String> {
        for item in s.split(',') {
            let (key, value) = item.split_once('=').ok_or("use metric=percentage")?;
            let val = value
                .parse::<f64>()
                .ok()
                .filter(|x| (0.0..=100.).contains(x))
                .ok_or("expected 0 to 100")?;
            match key {
                "cpu" => self.cpu = Some(val),
                "ram" => self.ram = Some(val),
                "disk" => self.disk = Some(val),
                _ => return Err("expected cpu, ram or disk".into()),
            }
        }
        Ok(())
    }
    pub fn sample(&self, t: f64) -> Stats {
        let mut s = Stats::demo(t);
        if let Some(x) = self.cpu {
            s.busy = Some(x)
        }
        if let Some(x) = self.ram {
            s.ram = Some((32. * x / 100., 32.))
        }
        if let Some(x) = self.disk {
            s.disk = Some((512. * x / 100., 512.))
        }
        s
    }
}
pub struct Options {
    pub theme: Theme,
    pub demo: bool,
    pub fps: u32,
    pub once: bool,
    pub plain: bool,
    pub art: bool,
    pub message: Option<String>,
    pub sim: Simulation,
}
fn message(raw: &str) -> Result<String, String> {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty()
        || text.len() > 240
        || !text.bytes().all(|x| x == b' ' || x.is_ascii_graphic())
    {
        return Err("use 1 to 240 printable ASCII characters".into());
    }
    Ok(text)
}
impl Options {
    pub fn parse() -> Result<Option<Self>, String> {
        let mut o = Self {
            theme: Theme::builtin(Scene::Ocean),
            demo: false,
            fps: 15,
            once: false,
            plain: false,
            art: false,
            message: None,
            sim: Simulation::default(),
        };
        let mut args = std::env::args().skip(1).peekable();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "theme" => {
                    match args.next().as_deref() {
                        Some("list") => println!("ocean   Pelagic\nlake    Boreal\nember   Ember"),
                        Some("create") => print!("{}", include_str!("../themes/lagoon.toml")),
                        Some("validate") => {
                            let path = args.next().ok_or("missing theme file")?;
                            let t = Theme::load(std::path::Path::new(&path))?;
                            println!("Valid theme {}", t.name)
                        }
                        _ => return Err("expected theme list, create or validate".into()),
                    }
                    return Ok(None);
                }
                "live" => {}
                "art" => o.art = true,
                "say" => {
                    let mut text = String::new();
                    if args.peek().is_some_and(|s| !s.starts_with("--")) {
                        text = args.next().unwrap()
                    } else if !io::stdin().is_terminal() {
                        io::stdin()
                            .take(4097)
                            .read_to_string(&mut text)
                            .map_err(|e| e.to_string())?;
                        if text.len() > 4096 {
                            return Err("input exceeds 4096 bytes".into());
                        }
                    }
                    o.message = Some(message(&text)?);
                }
                "--theme" | "--scene" => {
                    o.theme = Theme::resolve(&args.next().ok_or("missing theme")?)?
                }
                "--random" => {
                    use std::time::{SystemTime, UNIX_EPOCH};
                    let n = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .subsec_nanos() as usize;
                    o.theme = Theme::builtin([Scene::Ocean, Scene::Lake, Scene::Ember][n % 3]);
                }
                "--simulate" => {
                    o.demo = true;
                    o.sim.update(&args.next().ok_or("missing simulation")?)?;
                }
                "--demo" => o.demo = true,
                "--plain" => o.plain = true,
                "--once" => o.once = true,
                "--fps" => {
                    o.fps = args
                        .next()
                        .and_then(|s| s.parse().ok())
                        .filter(|x| (1..=30).contains(x))
                        .ok_or("--fps requires 1 to 30")?
                }
                "--help" | "-h" => {
                    println!("{HELP}");
                    return Ok(None);
                }
                "--version" | "-V" => {
                    println!("couchfetch {}", env!("CARGO_PKG_VERSION"));
                    return Ok(None);
                }
                _ => return Err(format!("unknown option {arg:?}")),
            }
        }
        if o.art && o.message.is_some() {
            return Err("choose art or say".into());
        }
        Ok(Some(o))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simulated_metrics() {
        let mut s = Simulation::default();
        s.update("cpu=20,ram=50,disk=25").unwrap();
        let d = s.sample(32.);
        assert_eq!(d.busy, Some(20.));
        assert_eq!(d.ram, Some((16., 32.)));
        assert_eq!(d.disk, Some((128., 512.)));
        for bad in ["foo=11", "ram=101", "cpu=nan", "disk=-1"] {
            assert!(s.update(bad).is_err())
        }
    }
    #[test]
    fn sanitizes_text() {
        assert!(message("\x1b[0m").is_err());
        assert!(message(&"X".repeat(241)).is_err());
        assert_eq!(message("a\nb").unwrap(), "a b")
    }
}
