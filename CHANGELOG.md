# Changelog

## Unreleased

### For players

- `--kiosk` starts the game fullscreen without a window frame. Esc and Ctrl+Q ask whether to shut down
  or restart the machine instead of quitting, and the Game menu has no Quit item. It cannot be combined with `--screen` or `--capture`.
- On Linux, a broken sound setup (no PulseAudio server and an ALSA configuration with an error) no longer
  stops the game from starting: it runs without sound and prints a `sound disabled:` line.

### For developers

- The project builds with Rust 1.92.0, eframe 0.35 and wgpu 29. CI checks the aarch64 build on that version.
- The `bowlingbox` crate has the default features `wayland` and `accessibility`. The X11-only kiosk build is
  `cargo build -p bowlingbox --profile kiosk --no-default-features --locked`. It is stripped, uses thin LTO and
  links no Wayland library.

## 2.0.0

Bowlingbox 2.0.0 is the Rust port of the 3D ten-pin bowling game. It succeeds
[Bowlingbox 1.x](https://github.com/medaminben/Bowlingbox), the C++ version.

### For players

- Three themes: Neon Hall (the default), Classic Alley and Outdoor. Press T or use View, Theme.
  `--theme=classic` starts in one.
- Sound: rolling ball, pin knocks, strike and spare cues, and an ambience per theme. M mutes, + and -
  change the volume, B switches the ambience. The Sound menu does the same, and `--mute` starts silent.
- Mute, volume and ambience are saved in `app.ron` in the game's data folder
  (`~/.local/share/bowlingbox` on Linux, `%APPDATA%\Bowlingbox\data` on Windows). The theme and window
  size are not saved.
- Two render paths. The full path has shadows, lane reflection and bloom. The basic path drops them and
  is used when the graphics card cannot do the full one. `BOWLINGBOX_RENDER=basic` forces the basic path.
- The full path measured, at 1920x1080 on an Intel UHD (Comet Lake GT2) on Linux, a median of 71 frames
  per second in Neon Hall, 72 in Classic Alley and 90 in Outdoor. Neon Hall's slowest second was 63.
- Menu bar (Game, View, Sound, Help) with Controls and About windows.
- On Windows, Bowlingbox 2.0.0 installs beside Bowling Box 1.5.5 rather than replacing it. Uninstall
  1.5.5 from Settings, Apps if you no longer want it.

### For contributors

- `bowlingbox --screen=<name>` opens a named screen: `game`, `controls`, `about`, `sound-menu`,
  `theme-classic` or `theme-outdoor`. `--capture=<path>` writes a PNG of it and exits.
- `cargo bk manual capture` runs those screens and writes the manual's screenshots to
  `docs/manual/assets/shots/en/`. Manual pages reference them as `![caption](shot:name)`.
- On Linux the build needs `libasound2-dev`.

### Known limitations

- Checked by hand on Linux only. Still open, among others: the sound checked by ear, and the whole
  checklist on Windows. The full list of open checks is in [docs/ACCEPTANCE.md](https://github.com/medaminben/Bowlingbox_R/blob/main/docs/ACCEPTANCE.md).
- The aim guide blends slightly differently from 1.x: its cyan is up to about 16 of 255 levels less
  bright.
