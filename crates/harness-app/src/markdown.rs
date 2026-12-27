//! Markdown rendering via `egui_commonmark`.
//!
//! Code blocks render syntax-highlighted (syntect) with a built-in copy
//! button, which is what the "rich markdown" requirement asks for.

use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

/// Render `text` as CommonMark into `ui`, reusing `cache` across frames.
pub fn show(ui: &mut egui::Ui, cache: &mut CommonMarkCache, text: &str) {
    // Keep the full clip rect so long wrapped lines are not cut off on the
    // right edge of the bubble. `CommonMarkViewer` already wraps text to the
    // available width, so narrowing the clip here only truncates long answers.
    let clip = ui.clip_rect();
    ui.scope(|ui| {
        ui.set_clip_rect(clip);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        CommonMarkViewer::new().show(ui, cache, text);
    });
}
