//! The command line and what the app does with it at startup.

use bowlingbox_render::{
    RenderMode, ThemeId, render_mode_from_env, render_mode_warning, theme_from_name,
};
use clap::Parser;
use std::path::PathBuf;

use crate::hud_text;
use crate::screen::{Screen, ScreenState, unknown_screen_message};

#[derive(Parser, Debug, Default)]
#[command(name = "bowlingbox", version = env!("BK_VERSION_FULL"), about = "A 3D bowling game")]
pub struct Cli {
    /// Look of the hall: neon, classic or outdoor (any letter case)
    #[arg(long, value_name = "NAME")]
    pub theme: Option<String>,
    /// Start without sound (this session only)
    #[arg(long)]
    pub mute: bool,
    /// Show the top-down physics view instead of the 3D view
    #[arg(long)]
    pub debug_view: bool,
    /// Open a named screen at start, for screenshots: game, controls, about, sound-menu,
    /// theme-classic or theme-outdoor
    #[arg(long, value_name = "NAME")]
    pub screen: Option<String>,
    /// Write a screenshot of the screen (the game without `--screen`) to this PNG file and exit
    #[arg(long, value_name = "PATH")]
    pub capture: Option<PathBuf>,
    /// Fullscreen, for a game kiosk: no window frame and no quit key
    #[arg(long, conflicts_with_all = ["screen", "capture"])]
    pub kiosk: bool,
}

/// What the command line and the environment decided.
#[derive(Debug, PartialEq)]
pub struct Startup {
    pub theme: ThemeId,
    pub debug_view: bool,
    pub mute: bool,
    pub kiosk: bool,
    pub screen: ScreenState,
    pub render_mode: RenderMode,
    /// `--capture`: where to write the screenshot.
    pub capture: Option<PathBuf>,
    /// A capture run cannot start (an unknown screen): print `capture failed: <this>` and exit 1.
    pub capture_error: Option<String>,
    /// Lines for stderr, each printed once at startup.
    pub warnings: Vec<String>,
}

impl Cli {
    /// `render_env` is the value of `BOWLINGBOX_RENDER`. An unknown theme name falls back to the
    /// default theme with a warning.
    pub fn startup(&self, render_env: Option<&str>) -> Startup {
        let mut warnings = Vec::new();
        warnings.extend(render_mode_warning(render_env));
        let theme_id = match self.theme.as_deref() {
            None => ThemeId::NeonHall,
            Some(name) => theme_from_name(name).unwrap_or_else(|| {
                warnings.push(hud_text::unknown_theme_message(name));
                ThemeId::NeonHall
            }),
        };
        // A capture run without a screen shows the game, and never saves settings.
        let mut capture_error = None;
        let screen = match self
            .screen
            .as_deref()
            .or(self.capture.as_ref().map(|_| "game"))
        {
            None => ScreenState::default(),
            Some(name) => ScreenState {
                read_only: true,
                ..Screen::parse(name)
                    .unwrap_or_else(|| {
                        if self.capture.is_some() {
                            capture_error = Some(unknown_screen_message(name));
                        } else {
                            warnings.push(unknown_screen_message(name));
                        }
                        Screen::Game
                    })
                    .state()
            },
        };
        Startup {
            // A theme screen shows its own theme, whatever `--theme` says.
            theme: screen.theme.unwrap_or(theme_id),
            debug_view: self.debug_view,
            mute: self.mute,
            kiosk: self.kiosk,
            screen,
            render_mode: render_mode_from_env(render_env),
            capture: self.capture.clone(),
            capture_error,
            warnings,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(std::iter::once("bowlingbox").chain(args.iter().copied())).unwrap()
    }

    #[test]
    fn no_arguments_start_with_neon_hall() {
        let startup = parse(&[]).startup(None);
        assert_eq!(startup.theme, ThemeId::NeonHall);
        assert!(!startup.debug_view);
        assert!(!startup.kiosk);
        assert_eq!(startup.warnings, Vec::<String>::new());
    }

    #[test]
    fn theme_names_ignore_case() {
        assert_eq!(
            parse(&["--theme=CLASSIC"]).startup(None).theme,
            ThemeId::ClassicAlley
        );
        assert_eq!(
            parse(&["--theme", "Outdoor"]).startup(None),
            Startup {
                theme: ThemeId::Outdoor,
                debug_view: false,
                mute: false,
                kiosk: false,
                screen: ScreenState::default(),
                render_mode: RenderMode::Full,
                capture: None,
                capture_error: None,
                warnings: vec![],
            }
        );
    }

    #[test]
    fn an_unknown_theme_warns_and_gives_neon_hall() {
        let startup = parse(&["--theme=space"]).startup(None);
        assert_eq!(startup.theme, ThemeId::NeonHall);
        assert_eq!(
            startup.warnings,
            ["unknown theme 'space'; use neon, classic or outdoor"]
        );
    }

    #[test]
    fn an_unknown_render_path_warns_exactly_once() {
        let startup = parse(&["--theme=outdoor"]).startup(Some("fancy"));
        assert_eq!(
            startup.warnings,
            ["render: unknown BOWLINGBOX_RENDER 'fancy'; using the full path where supported"]
        );
        assert_eq!(startup.render_mode, RenderMode::Full);
        let basic = parse(&[]).startup(Some("BASIC"));
        assert_eq!(basic.warnings, Vec::<String>::new());
        assert_eq!(basic.render_mode, RenderMode::Basic);
    }

    #[test]
    fn mute_starts_muted_and_the_default_does_not() {
        assert!(parse(&["--mute"]).startup(None).mute);
        assert!(!parse(&[]).startup(None).mute);
    }

    #[test]
    fn screen_names_set_up_their_state() {
        let startup = parse(&["--screen=controls"]).startup(None);
        assert_eq!(
            startup.screen.dialog,
            Some(crate::dialogs::Dialog::Controls)
        );
        assert_eq!(startup.warnings, Vec::<String>::new());
        assert!(
            parse(&["--screen", "sound-menu"])
                .startup(None)
                .screen
                .sound_menu_open
        );
        assert_eq!(parse(&[]).startup(None).screen, ScreenState::default());
    }

    #[test]
    fn any_screen_flag_makes_the_run_read_only() {
        assert!(!parse(&[]).startup(None).screen.read_only);
        for name in ["game", "about", "lobby"] {
            let flag = format!("--screen={name}");
            assert!(parse(&[&flag]).startup(None).screen.read_only, "{name}");
        }
    }

    #[test]
    fn a_theme_screen_wins_over_the_theme_flag() {
        let startup = parse(&["--theme=neon", "--screen=theme-outdoor"]).startup(None);
        assert_eq!(startup.theme, ThemeId::Outdoor);
        let startup = parse(&["--theme=classic", "--screen=about"]).startup(None);
        assert_eq!(startup.theme, ThemeId::ClassicAlley);
    }

    #[test]
    fn an_unknown_screen_warns_once_and_starts_normally() {
        let startup = parse(&["--screen=lobby"]).startup(None);
        assert_eq!(
            startup.warnings,
            [
                "unknown screen 'lobby'; use game, controls, about, sound-menu, theme-classic or theme-outdoor"
            ]
        );
        assert_eq!(
            startup.screen,
            ScreenState {
                read_only: true,
                ..ScreenState::default()
            }
        );
        assert_eq!(startup.theme, ThemeId::NeonHall);
    }

    #[test]
    fn capture_takes_a_path_and_defaults_to_the_game_screen() {
        assert_eq!(parse(&[]).startup(None).capture, None);
        let startup = parse(&["--capture=/tmp/a.png"]).startup(None);
        assert_eq!(startup.capture, Some(PathBuf::from("/tmp/a.png")));
        assert!(startup.screen.read_only);
        assert_eq!(
            startup.screen,
            ScreenState {
                read_only: true,
                ..Screen::Game.state()
            }
        );
        assert_eq!(startup.warnings, Vec::<String>::new());
        let startup = parse(&["--capture", "b.png", "--screen=about"]).startup(None);
        assert_eq!(startup.capture, Some(PathBuf::from("b.png")));
        assert_eq!(startup.screen.dialog, Some(crate::dialogs::Dialog::About));
        assert!(Cli::try_parse_from(["bowlingbox", "--capture"]).is_err());
    }

    #[test]
    fn an_unknown_screen_fails_a_capture_run_and_only_warns_otherwise() {
        let startup = parse(&["--screen=lobby", "--capture=a.png"]).startup(None);
        assert_eq!(
            startup.capture_error.as_deref(),
            Some(
                "unknown screen 'lobby'; use game, controls, about, sound-menu, theme-classic or theme-outdoor"
            )
        );
        assert_eq!(startup.warnings, Vec::<String>::new());
        let startup = parse(&["--screen=lobby"]).startup(None);
        assert_eq!(startup.capture_error, None);
        assert_eq!(startup.warnings.len(), 1);
        assert_eq!(
            parse(&["--screen=about", "--capture=a.png"])
                .startup(None)
                .capture_error,
            None
        );
    }

    #[test]
    fn flags_parse() {
        let cli = parse(&["--mute", "--debug-view", "--kiosk"]);
        assert!(cli.mute && cli.debug_view && cli.kiosk);
        assert!(Cli::try_parse_from(["bowlingbox", "--bogus"]).is_err());
    }

    #[test]
    fn kiosk_starts_the_game_and_saves_settings() {
        let s = parse(&["--kiosk"]).startup(None);
        assert!(s.kiosk);
        assert_eq!(s.screen, ScreenState::default());
        assert_eq!(s.theme, ThemeId::NeonHall);
    }

    #[test]
    fn kiosk_keeps_theme_and_mute() {
        let s = parse(&["--kiosk", "--theme=classic", "--mute"]).startup(None);
        assert!(s.kiosk && s.mute);
        assert_eq!(s.theme, ThemeId::ClassicAlley);
    }

    #[test]
    fn kiosk_refuses_screen_and_capture() {
        assert!(Cli::try_parse_from(["bowlingbox", "--kiosk", "--screen=game"]).is_err());
        assert!(Cli::try_parse_from(["bowlingbox", "--kiosk", "--capture=x.png"]).is_err());
    }
}
