//! The window the app opens in.

use crate::capture;
use eframe::egui::{Pos2, ViewportBuilder, ViewportCommand, ViewportInfo};

/// A kiosk fills the screen with no frame and no minimum size; a capture run uses the capture size.
pub fn viewport(kiosk: bool, capturing: bool) -> ViewportBuilder {
    let base = ViewportBuilder::default()
        .with_title("Bowlingbox")
        .with_app_id("Bowlingbox");
    if kiosk {
        return base.with_fullscreen(true).with_decorations(false);
    }
    base.with_inner_size(if capturing {
        capture::WINDOW.map(f32::from)
    } else {
        [960.0, 640.0]
    })
    .with_min_inner_size([800.0, 600.0])
}

/// The commands that move a kiosk window to the top-left corner and size it to the monitor, or
/// none when it already covers it. Fullscreen is a request to the window manager; under a bare X
/// server (the Yocto kiosk) nothing acts on it and the window keeps its default size. An X server
/// without `RandR` outputs (the fbdev driver) gets winit's 1x1 placeholder monitor, which is
/// skipped.
pub fn cover_monitor(info: &ViewportInfo) -> Vec<ViewportCommand> {
    let (Some(monitor), Some(inner)) = (info.monitor_size, info.inner_rect) else {
        return Vec::new();
    };
    if monitor.min_elem() <= 1.0 {
        return Vec::new();
    }
    if inner.min.to_vec2().length() < 0.5 && (inner.size() - monitor).length() < 0.5 {
        return Vec::new();
    }
    vec![
        ViewportCommand::OuterPosition(Pos2::ZERO),
        ViewportCommand::InnerSize(monitor),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;

    #[test]
    fn a_kiosk_window_is_fullscreen_without_decorations_or_minimum() {
        let v = viewport(true, false);
        assert_eq!(v.fullscreen, Some(true));
        assert_eq!(v.decorations, Some(false));
        assert_eq!(v.min_inner_size, None);
    }

    #[test]
    fn a_normal_window_keeps_its_size_and_minimum() {
        let v = viewport(false, false);
        assert_ne!(v.fullscreen, Some(true));
        assert_eq!(v.inner_size, Some(egui::vec2(960.0, 640.0)));
        assert_eq!(v.min_inner_size, Some(egui::vec2(800.0, 600.0)));
    }

    fn info(monitor: [f32; 2], inner: [f32; 4]) -> egui::ViewportInfo {
        egui::ViewportInfo {
            monitor_size: Some(egui::vec2(monitor[0], monitor[1])),
            inner_rect: Some(egui::Rect::from_min_size(
                egui::pos2(inner[0], inner[1]),
                egui::vec2(inner[2], inner[3]),
            )),
            ..Default::default()
        }
    }

    #[test]
    fn a_kiosk_window_short_of_the_monitor_is_moved_and_resized_to_cover_it() {
        let commands = cover_monitor(&info([1024.0, 768.0], [0.0, 0.0, 800.0, 600.0]));
        assert_eq!(
            commands,
            vec![
                egui::ViewportCommand::OuterPosition(egui::pos2(0.0, 0.0)),
                egui::ViewportCommand::InnerSize(egui::vec2(1024.0, 768.0)),
            ]
        );
    }

    #[test]
    fn a_kiosk_window_that_covers_the_monitor_is_left_alone() {
        assert!(cover_monitor(&info([1024.0, 768.0], [0.0, 0.0, 1024.0, 768.0])).is_empty());
    }

    #[test]
    fn a_window_off_the_origin_is_moved_back() {
        assert!(!cover_monitor(&info([1024.0, 768.0], [10.0, 0.0, 1024.0, 768.0])).is_empty());
    }

    #[test]
    fn the_placeholder_monitor_of_an_x_server_without_randr_is_ignored() {
        assert!(cover_monitor(&info([1.0, 1.0], [0.0, 0.0, 800.0, 600.0])).is_empty());
    }

    #[test]
    fn nothing_is_sent_while_the_sizes_are_unknown() {
        assert!(cover_monitor(&egui::ViewportInfo::default()).is_empty());
    }

    #[test]
    fn a_capture_window_has_the_capture_size() {
        let [w, h] = capture::WINDOW.map(f32::from);
        assert_eq!(viewport(false, true).inner_size, Some(egui::vec2(w, h)));
    }
}
