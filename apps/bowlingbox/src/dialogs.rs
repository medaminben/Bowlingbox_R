//! The Controls, About and (kiosk) power dialogs. While one is open the lane keeps running, but
//! `command::route` drops the game keys.

use eframe::egui;

use crate::hud_text;
use crate::power::Power;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    Controls,
    About,
    /// Kiosk: shut down or restart the machine.
    Power,
}

pub fn about_text(version: &str) -> String {
    format!("Bowlingbox {version}\nA 3D ten-pin bowling game, rebuilt in Rust.\nPhysics: Rapier.")
}

/// Shows the open dialog; its close button or title-bar cross clears `open`. Returns the power
/// button the player clicked, if any.
pub fn show(
    ctx: &egui::Context,
    open: &mut Option<Dialog>,
    version: &str,
    kiosk: bool,
) -> Option<Power> {
    let dialog = (*open)?;
    let (title, text) = match dialog {
        Dialog::Controls => ("Controls", hud_text::controls_help(kiosk).to_owned()),
        Dialog::About => ("About", about_text(version)),
        Dialog::Power => ("Shut down", POWER_TEXT.to_owned()),
    };
    let mut window_open = true;
    let mut close = false;
    // A kiosk may have no visible pointer (X runs with -nocursor): the keys work too
    let mut power = if dialog == Dialog::Power {
        ctx.input(|i| {
            if i.key_pressed(egui::Key::S) {
                Some(Power::ShutDown)
            } else if i.key_pressed(egui::Key::R) {
                Some(Power::Restart)
            } else {
                None
            }
        })
    } else {
        None
    };
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .open(&mut window_open)
        .show(ctx, |ui| {
            ui.label(text);
            ui.add_space(8.0);
            if dialog == Dialog::Power {
                ui.horizontal(|ui| {
                    if ui.button("Shut down (S)").clicked() {
                        power = Some(Power::ShutDown);
                    }
                    if ui.button("Restart (R)").clicked() {
                        power = Some(Power::Restart);
                    }
                    close = ui.button("Cancel (Esc)").clicked();
                });
            } else {
                close = ui.button("Close").clicked();
            }
        });
    if !window_open || close || power.is_some() {
        *open = None;
    }
    power
}

const POWER_TEXT: &str = "Turn the BowlingBox off, or restart it?";

#[cfg(test)]
mod tests {
    use super::*;

    /// One frame of the power dialog with `key` pressed; returns what it chose.
    fn power_dialog_with_key(key: egui::Key) -> Option<Power> {
        let ctx = egui::Context::default();
        let mut open = Some(Dialog::Power);
        let mut chosen = None;
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |ui| {
            chosen = show(ui.ctx(), &mut open, "test", true);
        });
        chosen
    }

    #[test]
    fn the_power_dialog_works_without_a_mouse() {
        assert_eq!(power_dialog_with_key(egui::Key::S), Some(Power::ShutDown));
        assert_eq!(power_dialog_with_key(egui::Key::R), Some(Power::Restart));
        assert_eq!(power_dialog_with_key(egui::Key::N), None);
    }

    #[test]
    fn about_names_the_version_and_the_physics() {
        let text = about_text("2.0.0-dev");
        assert!(text.starts_with("Bowlingbox 2.0.0-dev"), "{text}");
        assert!(text.contains("Rapier"));
    }
}
