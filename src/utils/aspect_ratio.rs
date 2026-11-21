// Computes a centered viewport of the given aspect ratio (height/width) that
// fits within an available area of size (available_w, available_h).
// Mirrors AspectRatioWidget::applyAspectRatio from the C++ stencil, which
// letterboxes the Realtime QOpenGLWidget inside its parent.
pub fn apply_aspect_ratio(available_w: f32, available_h: f32, ratio: f32) -> (f32, f32) {
    let aspect = available_h / available_w;

    if aspect < ratio {
        // parent is too wide
        let target_width = available_h / ratio;
        (target_width, available_h)
    } else {
        // parent is too high
        let target_height = available_w * ratio;
        (available_w, target_height)
    }
}
