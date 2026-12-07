//! The window the app opens in.

use crate::capture;
use eframe::egui::ViewportBuilder;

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

    #[test]
    fn a_capture_window_has_the_capture_size() {
        let [w, h] = crate::capture::WINDOW.map(f32::from);
        assert_eq!(viewport(false, true).inner_size, Some(egui::vec2(w, h)));
    }
}
