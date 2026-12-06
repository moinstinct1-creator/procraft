//! Finger-friendly native nib angle, installed independently of the app.
use kit::app::{self, Panel};

fn show() {
    Panel::new("Nib angle")
        .slider("Angle", 0.0, 360.0, 1.0, app::brush_shape_angle() * 360.0, "°")
        .text("Shape angle, not canvas rotation. Applies when you release the slider. Round tips may look unchanged.")
        .show();
}

kit::actions!(|_| {
    show();
});
kit::panel!(|row, value| {
    if row == 0 {
        app::set_brush_shape_angle(value / 360.0);
    }
});
