//! Data-only themes map system counters to three normalized scene parameters.
use crate::system::Stats;
use serde::Deserialize;
use std::{fs::File, io::Read, path::Path};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Scene {
    Ocean,
    Lake,
    Ember,
}
impl Scene {
    pub fn next(self) -> Self {
        match self {
            Self::Ocean => Self::Lake,
            Self::Lake => Self::Ember,
            Self::Ember => Self::Ocean,
        }
    }
}
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Metric {
    Cpu,
    Ram,
    Disk,
}
impl Metric {
    fn read(self, s: Stats) -> f32 {
        let ratio = |v: Option<(f64, f64)>| {
            v.filter(|(_, total)| *total > 0.)
                .map(|(used, total)| used / total)
        };
        let value = match self {
            Self::Cpu => s.busy.map(|x| x / 100.),
            Self::Ram => ratio(s.ram),
            Self::Disk => ratio(s.disk),
        };
        value
            .filter(|x| x.is_finite())
            .unwrap_or(0.35)
            .clamp(0., 1.) as f32
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bindings {
    motion: Metric,
    density: Metric,
    glow: Metric,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    version: u8,
    pub name: String,
    pub scene: Scene,
    pub accent: [u8; 3],
    pub speed: f32,
    smoothing_ms: u32,
    bindings: Bindings,
}
impl Theme {
    pub fn builtin(scene: Scene) -> Self {
        let (name, accent) = match scene {
            Scene::Ocean => ("Pelagic", [103, 229, 205]),
            Scene::Lake => ("Boreal", [130, 223, 232]),
            Scene::Ember => ("Ember", [255, 179, 101]),
        };
        Self {
            version: 1,
            name: name.into(),
            scene,
            accent,
            speed: 1.,
            smoothing_ms: 950,
            bindings: Bindings {
                motion: Metric::Cpu,
                density: Metric::Ram,
                glow: Metric::Cpu,
            },
        }
    }
    pub fn parse(text: &str) -> Result<Self, String> {
        let cfg: Self = toml::from_str(text).map_err(|e| e.message().to_string())?;
        if cfg.version != 1 {
            return Err("expected theme version 1".into());
        }
        if !(1..=12).contains(&cfg.name.len())
            || !cfg
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err("name must contain 1 to 12 ASCII letters, digits or hyphens".into());
        }
        if !(0.1..=3.0).contains(&cfg.speed) || cfg.smoothing_ms > 10000 {
            return Err("speed must be 0.1 to 3.0 and smoothing_ms at most 10000".into());
        }
        Ok(cfg)
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        if !file.metadata().map_err(|e| e.to_string())?.is_file() {
            return Err("expected a regular theme file".into());
        }
        let mut text = String::new();
        Read::by_ref(&mut file)
            .take(16385)
            .read_to_string(&mut text)
            .map_err(|e| e.to_string())?;
        if text.len() > 16384 {
            return Err("theme exceeds 16 KiB".into());
        }
        Self::parse(&text)
    }
    pub fn resolve(name: &str) -> Result<Self, String> {
        match name {
            "ocean" | "pelagic" => Ok(Self::builtin(Scene::Ocean)),
            "lake" | "boreal" => Ok(Self::builtin(Scene::Lake)),
            "ember" => Ok(Self::builtin(Scene::Ember)),
            path if path.ends_with(".toml") => Self::load(Path::new(path)),
            _ => Err("choose ocean, lake, ember or a .toml path".into()),
        }
    }
    pub fn targets(&self, s: Stats) -> Environment {
        let b = &self.bindings;
        Environment {
            motion: b.motion.read(s),
            density: b.density.read(s),
            glow: b.glow.read(s),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Environment {
    pub motion: f32,
    pub density: f32,
    pub glow: f32,
}
impl Environment {
    /// Exponential smoothing keeps the same response at different refresh rates.
    pub fn update(&mut self, theme: &Theme, s: Stats, dt: f32) {
        let target = theme.targets(s);
        let k = if theme.smoothing_ms == 0 {
            1.
        } else {
            1. - (-1000. * dt / theme.smoothing_ms as f32).exp()
        };
        self.motion += (target.motion - self.motion) * k;
        self.density += (target.density - self.density) * k;
        self.glow += (target.glow - self.glow) * k;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = include_str!("../themes/lagoon.toml");
    #[test]
    fn remaps_inputs() {
        let t = Theme::parse(SAMPLE).unwrap();
        let s = Stats {
            busy: Some(80.),
            ram: Some((1., 4.)),
            disk: Some((5., 10.)),
            up: None,
        };
        assert_eq!(
            t.targets(s),
            Environment {
                motion: 0.25,
                density: 0.8,
                glow: 0.5
            }
        );
    }
    #[test]
    fn malformed_themes_fail() {
        for (a, b) in [
            ("version = 1", "version = 2"),
            ("0.8", "nan"),
            ("0.8", "0.0"),
            ("Lagoon", "bad name"),
            ("ocean", "garden"),
            ("cpu", "oops"),
            ("1200", "30000"),
            ("133", "400"),
            ("speed", "spede"),
        ] {
            assert!(Theme::parse(&SAMPLE.replace(a, b)).is_err(), "{b}");
        }
    }
    #[test]
    fn smoothing_is_time_based() {
        let t = Theme::builtin(Scene::Lake);
        let mut a = t.targets(Stats::default());
        let mut b = a;
        let s = Stats {
            busy: Some(200.),
            ..Default::default()
        };
        a.update(&t, s, 1.);
        for _ in 0..30 {
            b.update(&t, s, 1. / 30.)
        }
        assert!((a.motion - b.motion).abs() < 1e-5);
        assert!(a.motion > 0.35 && a.motion < 1.);
        assert_eq!(a.density, 0.35);
        assert_eq!(t.targets(s).motion, 1.);
    }
}
