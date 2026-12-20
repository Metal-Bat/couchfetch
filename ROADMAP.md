# Couchfetch roadmap

A location reacts to the computer around it. One command should give a useful snapshot, and one editable file should be enough to remix a scene.

## 0.1 · Prototype

- [x] Read Linux CPU, memory, uptime and root filesystem counters.
- [x] Render ocean and lake scenes with RGB half blocks.
- [x] Handle pause, resize, scene changes and graceful exit.
- [x] Support fictional demo readings and plain output for pipes.

## 0.2 · Reactive locations

- [x] Map CPU, RAM and root usage to bounded, smoothed scene inputs.
- [x] Add a third location and use one rendering contract for all three.
- [x] Load versioned TOML themes and reject invalid inputs before entering the alternate screen.
- [x] Support a shareable message, an art-only view and repeatable simulations.
- [x] Test each theme at 72 × 18 and 80 × 24 and add Linux CI.

To pass this milestone, an artist can change a binding and a color without rebuilding, run the same scene twice with 5% and 95% CPU, then see a predictable change while the text remains legible.

## 0.3 · Authoring and feedback

- [ ] Add a user theme folder with local install, list and remove commands.
- [ ] Reload edits while keeping the last valid theme if validation fails.
- [ ] Add a documented palette, background layers and optional sprite sheets with bounded dimensions.
- [ ] Allow a location to change with local time and optional battery or charging status.
- [ ] Add an input inspector for theme authors and validate community examples.

To pass this milestone, build a fourth visually distinct location from assets and TOML alone. A desktop without a battery must still render it correctly.

## 0.4 · Terminal compatibility and performance

- [ ] Measure cold start, frame times, resident memory and terminal bytes per second at 80 × 24 and 160 × 50.
- [ ] Reuse buffers where profiling shows material cost and back off on slow terminals.
- [ ] Test local, SSH and tmux output on Linux. Check reduced motion, UTF-8 and color fallback.
- [ ] Add network rate and temperature inputs only with documented units, missing-sensor behavior and deterministic fixtures.

To pass this milestone, publish reproducible measurements and a terminal support matrix. At 15 FPS, target a p95 frame time below 66 ms on the reference machine. Report any missed target.

## 1.0 · Stable Linux release

- [ ] Freeze schema v1 and CLI behavior with compatibility fixtures and migration notes.
- [ ] Verify release artifacts on clean x86-64 and arm64 Linux machines.
- [ ] Ship a gallery, licensing guidance, checksums and a contributor guide for the three official locations.
- [ ] Run an external theme-author trial before tagging 1.0.

The v1 scope excludes persistent worlds, pets, character behavior, remote stores, executable plugins, sound, AI and weather services. Revisit other platforms and native graphics protocols after Linux v1.
