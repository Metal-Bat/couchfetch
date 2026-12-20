use std::process::Command;
fn run(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_couchfetch"))
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out.stderr);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains('\x1b'));
    text
}
#[test]
fn message_and_art_omit_machine_information() {
    assert_eq!(run(&["say", "Ready", "--demo"]), "Ready\n");
    assert_eq!(run(&["art", "--demo", "--theme", "ember"]), "Ember\n");
}
#[test]
fn simulated_values_are_labeled() {
    let out = run(&["--simulate", "cpu=95,ram=50"]);
    assert!(out.contains("95%") && out.contains("DEMO") && out.contains("16.0 / 32.0"));
}
#[test]
fn sample_theme_is_reusable() {
    let template = run(&["theme", "create"]);
    assert!(couchfetch::theme::Theme::parse(&template).is_ok());
    assert!(run(&["theme", "validate", "themes/lagoon.toml"]).contains("Lagoon"));
}
#[test]
fn system_activity_changes_every_scene() {
    use couchfetch::{
        art::Canvas,
        system::Stats,
        theme::{Scene, Theme},
    };
    for scene in [Scene::Ocean, Scene::Lake, Scene::Ember] {
        let theme = Theme::builtin(scene);
        let paint = |load: f64| {
            let mut canvas = Canvas::new(58, 48);
            let s = Stats {
                busy: Some(load),
                ..Stats::demo(0.)
            };
            canvas.paint(&theme, 1., theme.targets(s));
            canvas.pixels
        };
        assert_ne!(paint(5.), paint(95.));
    }
}
