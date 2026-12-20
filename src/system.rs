//! Only local counters. The demo path never asks for machine information.
use std::{env, fs};

fn read(path: &str) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_owned()
}
fn clean(s: &str) -> String {
    let out: String = s
        .chars()
        .map(|c| if c.is_ascii_graphic() { c } else { ' ' })
        .collect();
    let value = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if value.is_empty() {
        "unknown".into()
    } else {
        value
    }
}
fn variable(key: &str) -> String {
    let s = env::var(key).unwrap_or_default();
    clean(s.rsplit('/').next().unwrap_or(""))
}
#[derive(Clone, Debug)]
pub struct Host {
    pub os: String,
    pub kernel: String,
    pub cpu: String,
    pub shell: String,
    pub term: String,
}
impl Host {
    pub fn new(demo: bool) -> Self {
        if demo {
            return Self {
                os: "Fedora Linux 43".into(),
                kernel: "6.17.5  /  x86_64".into(),
                cpu: "AMD Ryzen 7 7700X".into(),
                shell: "fish".into(),
                term: "kitty".into(),
            };
        }
        let release = read("/etc/os-release");
        let name = release
            .lines()
            .find_map(|l| l.strip_prefix("PRETTY_NAME="))
            .unwrap_or("Linux")
            .trim_matches('"');
        let cpu = read("/proc/cpuinfo");
        let model = cpu
            .lines()
            .filter_map(|s| s.split_once(':'))
            .find(|(k, _)| matches!(k.trim(), "model name" | "Hardware" | "CPU model"))
            .map(|(_, v)| v)
            .unwrap_or(env::consts::ARCH);
        let term = if env::var_os("TERM_PROGRAM").is_some() {
            variable("TERM_PROGRAM")
        } else {
            variable("TERM")
        };
        Self {
            os: clean(name),
            kernel: format!(
                "{} / {}",
                clean(&read("/proc/sys/kernel/osrelease")),
                env::consts::ARCH
            ),
            cpu: clean(&model.replace("(R)", "").replace("(TM)", "")),
            shell: variable("SHELL"),
            term,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub busy: Option<f64>,
    pub ram: Option<(f64, f64)>,
    pub disk: Option<(f64, f64)>,
    pub up: Option<u64>,
}
impl Stats {
    pub fn demo(t: f64) -> Self {
        Self {
            busy: Some(30.0 + 14.0 * (t * 1.6).sin() + 6.0 * (t * 0.8).cos()),
            ram: Some((12.4 + (t * 0.8).sin() * 0.35, 32.0)),
            disk: Some((189.0, 512.0)),
            up: Some(187080 + t as u64),
        }
    }
    pub fn uptime(&self) -> String {
        self.up
            .map(|s| format!("{}d {:02}h {:02}m", s / 86400, s / 3600 % 24, s / 60 % 60))
            .unwrap_or_else(|| "unavailable".into())
    }
    pub fn meters(&self) -> [(&'static str, Option<f64>, String); 3] {
        fn storage(v: Option<(f64, f64)>) -> (Option<f64>, String) {
            match v {
                Some((used, total)) if total > 0. => (
                    Some(100. * used / total),
                    format!("{used:.1} / {total:.1} GiB"),
                ),
                _ => (None, "unavailable".into()),
            }
        }
        let (r, ram) = storage(self.ram);
        let (d, disk) = storage(self.disk);
        [
            (
                "CPU",
                self.busy,
                self.busy
                    .map(|b| format!("{b:.0}%"))
                    .unwrap_or_else(|| "sampling".into()),
            ),
            ("RAM", r, ram),
            ("Root", d, disk),
        ]
    }
}

// Linux reports guest time inside user/nice already. Ignore the last two columns.
fn cpu(text: &str) -> Option<(u64, u64)> {
    let mut fields = text.lines().next()?.split_whitespace();
    if fields.next()? != "cpu" {
        return None;
    }
    let values: Vec<u64> = fields
        .take(8)
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let idle = values.get(3)? + values.get(4).copied().unwrap_or(0);
    Some((values.iter().sum(), idle))
}
fn delta(old: (u64, u64), now: (u64, u64)) -> Option<f64> {
    let total = now.0.checked_sub(old.0)?;
    let idle = now.1.checked_sub(old.1)?;
    (total > 0).then(|| 100. * total.saturating_sub(idle) as f64 / total as f64)
}
fn ram(text: &str) -> Option<(f64, f64)> {
    let get = |k: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(k))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()
    };
    let total = get("MemTotal:")?;
    let available = get("MemAvailable:")?;
    Some((
        total.checked_sub(available)? as f64 / 1048576.,
        total as f64 / 1048576.,
    ))
}
fn disk() -> Option<(f64, f64)> {
    let mut buf = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: a NUL-terminated constant and a valid output pointer. Read only on success.
    let v = unsafe {
        if libc::statvfs(c"/".as_ptr(), buf.as_mut_ptr()) != 0 {
            return None;
        }
        buf.assume_init()
    };
    let gib = v.f_frsize as f64 / 1073741824.;
    Some((
        v.f_blocks.saturating_sub(v.f_bfree) as f64 * gib,
        v.f_blocks as f64 * gib,
    ))
}
#[derive(Default)]
pub struct Sampler(Option<(u64, u64)>);
impl Sampler {
    pub fn sample(&mut self) -> Stats {
        let current = cpu(&read("/proc/stat"));
        let busy = self.0.zip(current).and_then(|(a, b)| delta(a, b));
        self.0 = current;
        Stats {
            busy,
            ram: ram(&read("/proc/meminfo")),
            disk: disk(),
            up: read("/proc/uptime")
                .split('.')
                .next()
                .and_then(|s| s.parse().ok()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_guest_and_counts_iowait_as_idle() {
        assert_eq!(
            cpu("cpu  40 10 20 20 5 3 1 1 9 7\ncpu0 42"),
            Some((100, 25))
        );
        assert_eq!(delta((100, 25), (200, 85)), Some(40.));
        assert_eq!(delta((100, 25), (100, 25)), None);
        assert_eq!(delta((200, 85), (100, 25)), None);
    }
    #[test]
    fn available_memory() {
        assert_eq!(
            ram("MemTotal: 2097152 kB\nMemAvailable: 524288 kB"),
            Some((1.5, 2.))
        );
        assert_eq!(ram(""), None);
    }
    #[test]
    fn no_control_sequences() {
        assert!(!clean("ab\x1b[0m\r\nZZ").contains('\x1b'))
    }
}
