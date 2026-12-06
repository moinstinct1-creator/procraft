//! Finger-friendly native nib angle, installed independently of the app.
use kit::app::{self, Panel};

/// The angle the slider reaches, in degrees, and what one turn of the tip is in them.
const MOST_DEGREES: f32 = 90.0;
const TURN_DEGREES: f32 = 360.0;

fn show() {
    // (a brush already past the slider's reach shows at its top; the first drag brings it in)
    let now = (app::brush_shape_angle() * TURN_DEGREES).clamp(0.0, MOST_DEGREES);
    Panel::new("Nib angle")
        .slider("Angle", 0.0, MOST_DEGREES, 1.0, now, "°")
        .text("Shape angle, not canvas rotation. Applies when you release the slider. Round tips may look unchanged.")
        .show();
}

kit::actions!(|_| {
    show();
});
kit::panel!(|row, value| {
    if row == 0 {
        // the slider is in degrees, the brush's angle in turns of the tip
        app::set_brush_shape_angle(value / TURN_DEGREES);
    }
});
