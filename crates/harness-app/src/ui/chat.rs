//! Chat transcript: messages, streaming answer, reasoning, tool activity.
//!
//! The transcript is derived from the persisted message list so every item
//! keeps its place in time. A tool call renders directly under the assistant
//! turn that asked for it, and the final answer therefore sits at the bottom
//! where it can be read. The previous version rendered every message first and
//! then every tool card, which buried the answer above a wall of boxes.
//!
//! Tool rows are one line by default — status, readable command, first line of
//! result — and expand to the full output on click. A finished turn ends with
//! a "Task finished" line so there is never a doubt about whether the agent is
//! still working.

use crate::markdown;
use crate::theme;
use crate::ui::ToolCard;
use base64::Engine;
use egui::{Align, Layout, RichText, Ui};
use harness_core::api::{ImagePart, Message, ToolCall};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

/// Decoded attachment thumbnails, keyed by a hash of the base64 payload.
pub type ImageCache = HashMap<u64, (egui::TextureHandle, egui::Vec2)>;

/// Live streaming buffers for the turn currently in flight.
#[derive(Debug, Default)]
pub struct LiveTurn {
    pub reasoning: String,
    pub content: String,
    /// Seconds spent thinking, frozen once the turn completes.
    pub reasoning_secs: Option<f32>,
    pub reasoning_started: Option<std::time::Instant>,
    /// Start of the current in-flight wait so the rainbow cubes show elapsed seconds.
    pub thinking_started: Option<std::time::Instant>,
}

impl LiveTurn {
    pub fn clear(&mut self) {
        self.reasoning.clear();
        self.content.clear();
        self.reasoning_secs = None;
        self.reasoning_started = None;
        self.thinking_started = None;
    }

    pub fn touch_thinking(&mut self) {
        if self.thinking_started.is_none() {
            self.thinking_started = Some(std::time::Instant::now());
        }
    }

    pub fn is_empty(&self) -> bool {
        self.reasoning.is_empty() && self.content.is_empty()
    }

    /// Note the first reasoning delta so we can show "Thought for Ns".
    pub fn touch_reasoning(&mut self) {
        if self.reasoning_started.is_none() {
            self.reasoning_started = Some(std::time::Instant::now());
        }
    }

    pub fn freeze_reasoning_clock(&mut self) {
        if let Some(start) = self.reasoning_started.take() {
            self.reasoning_secs = Some(start.elapsed().as_secs_f32());
        }
    }
}

/// Quick-launch action triggered from the ZEROFRAME empty-state launchpad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickAction {
    Skills,
    Draft(&'static str),
    OpenModelFactory,
    OpenPalette,
    OpenPlugins,
    OpenPlan,
}

/// What the user asked the transcript to do.
#[derive(Debug, Clone)]
pub enum ChatAction {
    Approve(String),
    Reject(String),
    /// Read an assistant answer aloud through the voice chain.
    Speak(String),
    OpenAgentCrew,
    OpenSkillsStudio,
    OpenPlanStudio,
    QuickAction(QuickAction),
}

pub struct ChatState<'a> {
    pub messages: &'a [Message],
    pub live: &'a LiveTurn,
    pub steps: &'a [harness_core::agent::AgentStep],
    pub cards: &'a [ToolCard],
    pub busy: bool,
    pub cache: &'a mut egui_commonmark::CommonMarkCache,
    pub images: &'a mut ImageCache,
    /// Answers from slash commands — `/help`, `/sessions`, engine output.
    pub notes: &'a [crate::commands::CommandNote],
    /// Canonical ZEROFRAME medallion texture for the empty-state hero.
    pub logo: Option<&'a egui::TextureHandle>,
}

pub fn show(ui: &mut Ui, state: &mut ChatState<'_>) -> Option<ChatAction> {
    let mut action = None;

    // Capture any active label selection on right-click press BEFORE egui clears it.
    if ui.input(|i| i.pointer.secondary_pressed()) {
        ui.ctx().input_mut(|i| i.events.push(egui::Event::Copy));
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .drag_to_scroll(false)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            crate::ui::drag_select_autoscroll(ui);
            let avail = ui.available_width();
            let col_w = avail.min(860.0);
            let side = ((avail - col_w) * 0.5).max(0.0);

            ui.horizontal(|ui| {
                if side > 0.5 {
                    ui.add_space(side);
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        let mut clip = ui.clip_rect();
                        clip.min.x = clip.min.x.max(ui.max_rect().min.x);
                        clip.max.x = clip.max.x.min(ui.max_rect().max.x);
                        ui.set_clip_rect(clip);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        if state.messages.is_empty() && state.live.is_empty() {
                            if let Some(qa) = welcome(ui, state.logo) {
                                action = Some(ChatAction::QuickAction(qa));
                            }
                            render_notes(ui, state.notes);
                            return;
                        }

                        ui.add_space(4.0);
                        let rows = transcript_rows(state.messages, state.cards);
                        for (row_idx, row) in rows.iter().enumerate() {
                            let result = match row {
                                TranscriptRow::Message(msg) => {
                                    render_message(ui, row_idx, state.cache, state.images, msg)
                                }
                                TranscriptRow::Call { call, result, card } => {
                                    render_call(ui, state.images, call, *result, *card, state.busy)
                                }
                                TranscriptRow::Orphan(card) => {
                                    render_orphan_card(ui, card, state.busy)
                                }
                            };
                            if result.is_some() {
                                action = result;
                            }
                        }

                        render_notes(ui, state.notes);
                        render_live(ui, state);
                        turn_footer(ui, state.messages, state.busy);
                        ui.add_space(8.0);
                    },
                );
            });
        });

    show_message_menu(ui, &mut action);

    action
}

/// Command answers sit after the conversation: they are UI feedback, not part
/// of what gets sent to the model.
fn render_notes(ui: &mut Ui, notes: &[crate::commands::CommandNote]) {
    for note in notes {
        ui.add_space(6.0);
        egui::Frame::none()
            .fill(theme::bubble())
            .stroke(egui::Stroke::new(
                1.0_f32,
                if note.error {
                    theme::danger().gamma_multiply(0.6)
                } else {
                    theme::structure()
                },
            ))
            .rounding(egui::Rounding::same(6.0))
            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.label(RichText::new(&note.title).strong().color(if note.error {
                    theme::danger()
                } else {
                    theme::accent()
                }));
                for line in &note.lines {
                    ui.label(RichText::new(line).monospace().color(if note.error {
                        theme::danger()
                    } else {
                        theme::text()
                    }));
                }
            });
    }
}

/// One line of the transcript, in the order it happened.
#[derive(Debug)]
enum TranscriptRow<'a> {
    Message(&'a Message),
    Call {
        call: &'a ToolCall,
        result: Option<&'a Message>,
        card: Option<&'a ToolCard>,
    },
    Orphan(&'a ToolCard),
}

/// Interleave assistant turns, their tool calls, and the final answer by
/// walking the saved messages in order. Raw `role = "tool"` messages are
/// skipped: their text is shown inside the call row instead of duplicating it
/// as a second block. Cards whose call is not in the message list yet are
/// appended so a request that is still in flight never disappears.
fn transcript_rows<'a>(messages: &'a [Message], cards: &'a [ToolCard]) -> Vec<TranscriptRow<'a>> {
    let results: HashMap<&str, &Message> = messages
        .iter()
        .filter(|m| m.role == "tool")
        .filter_map(|m| m.tool_call_id.as_deref().map(|id| (id, m)))
        .collect();
    let cards_by_id: HashMap<&str, &ToolCard> =
        cards.iter().map(|c| (c.call_id.as_str(), c)).collect();

    let mut rows = Vec::new();
    let mut shown_calls: HashSet<&str> = HashSet::new();
    let known_calls: HashSet<&str> = messages
        .iter()
        .flat_map(|m| m.tool_calls.iter().map(|c| c.id.as_str()))
        .collect();
    for msg in messages {
        if msg.role == "tool" {
            let paired = msg
                .tool_call_id
                .as_deref()
                .is_some_and(|id| known_calls.contains(id));
            if paired {
                continue;
            }
        }
        rows.push(TranscriptRow::Message(msg));
        if msg.role == "assistant" {
            for call in &msg.tool_calls {
                shown_calls.insert(call.id.as_str());
                rows.push(TranscriptRow::Call {
                    call,
                    result: results.get(call.id.as_str()).copied(),
                    card: cards_by_id.get(call.id.as_str()).copied(),
                });
            }
        }
    }
    for card in cards {
        if !shown_calls.contains(card.call_id.as_str()) {
            rows.push(TranscriptRow::Orphan(card));
        }
    }
    rows
}

/// Recreate Ghost Relay's canvas scarf in native egui, between the city and
/// the transparent courier layer. Coordinates refer to the 1600×900 scene.
fn paint_courier(ui: &mut Ui, rect: egui::Rect, uv: egui::Rect) {
    use egui::{pos2, Color32, Rect, Stroke};
    let painter = ui.painter_at(rect);
    let map = |x: f32, y: f32| {
        pos2(
            rect.left() + (x / 1600.0 - uv.min.x) / uv.width() * rect.width(),
            rect.top() + (y / 900.0 - uv.min.y) / uv.height() * rect.height(),
        )
    };
    let time = 1.4_f32; /* frozen pose — zero frames, no animation */
    let silk_x = 1123.582;
    let silk_y = 208.344;
    let sx = 493.969 / 575.0;
    let sy = 196.719 / 229.0;
    for (len, phase, offset, width, color, edge) in [
        (475.0_f32, 0.6_f32, -29.0_f32, 20.0_f32, Color32::from_rgb(95,16,27), Color32::from_rgb(159,31,36)),
        (417.0, 0.3, -45.0, 32.0, Color32::from_rgb(195,23,32), Color32::from_rgb(254,57,40)),
        (352.0, 0.0, -36.0, 9.0, Color32::from_rgb(130,22,36), Color32::from_rgb(158,24,23)),
        (363.0, 1.0, 8.0, 8.0, Color32::from_rgb(87,11,25), Color32::from_rgb(175,20,27)),
    ] {
        let mut mesh = egui::Mesh::default();
        let mut top = Vec::new();
        for i in 0..=64 {
            let k = i as f32 / 64.0;
            let x = k * len + 22.0;
            let y = 94.0 + offset * k + ((k * 7.6 - time * 2.0 + phase).sin() * 27.0
                + (k * 14.3 - time * 2.38).sin() * 8.0) * k.powf(0.68);
            let w = width * (1.0 - k.powf(2.3)) * (0.92 + 0.16 * (k * 12.0 - time * 2.0).sin());
            let a = map(silk_x + x * sx, silk_y + y * sy);
            let b = map(silk_x + x * sx, silk_y + (y + w) * sy);
            top.push(a);
            mesh.colored_vertex(a, color);
            mesh.colored_vertex(b, color);
            if i > 0 {
                let n = (i * 2) as u32;
                mesh.add_triangle(n - 2, n - 1, n);
                mesh.add_triangle(n, n - 1, n + 1);
            }
        }
        painter.add(mesh);
        painter.add(egui::Shape::line(top, Stroke::new(0.65_f32, edge)));
    }
    let id = ui.make_persistent_id("courier-runner-texture");
    let texture = ui.data_mut(|d| d.get_temp::<egui::TextureHandle>(id)).or_else(|| {
        let image = egui_extras::image::load_image_bytes(include_bytes!("../../../../assets/courier-runner.webp")).ok()?;
        let tex = ui.ctx().load_texture("courier-runner", image, egui::TextureOptions::LINEAR);
        ui.data_mut(|d| d.insert_temp(id, tex.clone()));
        Some(tex)
    });
    if let Some(tex) = texture {
        painter.image(tex.id(), Rect::from_min_max(map(930.973,183.422),map(1463.598,836.328)),
            Rect::from_min_max(pos2(0.0,0.0),pos2(1.0,1.0)), Color32::WHITE);
    }
    let _ = rect; /* frozen: single static frame, no repaint loop */
}

fn welcome(ui: &mut Ui, _logo: Option<&egui::TextureHandle>) -> Option<QuickAction> {
    use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke};
    const SCENES: [(&str, &[u8]); 4] = [
        (
            "COURIER / FIRST LIGHT",
            include_bytes!("../../../../assets/courier-background.png"),
        ),
        (
            "NEON NIGHT",
            include_bytes!("../../../../assets/spinner-sky.png"),
        ),
        (
            "SMOG DUSK",
            include_bytes!("../../../../assets/hero-city.png"),
        ),
        (
            "SUB-DECK",
            include_bytes!("../../../../assets/ground-car.png"),
        ),
    ];
    let id = ui.make_persistent_id("solaris-scene");
    let scene = ui.data_mut(|data| data.get_temp::<usize>(id)).unwrap_or(0) % SCENES.len();
    let (label, bytes) = SCENES[scene];
    let width = ui.available_width();
    let cols = if width > 730.0 { 8 } else if width > 327.0 { 4 } else { 2 };
    let controls = 82.0 * (8 / cols) as f32 + 90.0;
    let height = (ui.clip_rect().bottom() - ui.cursor().top() - controls)
        .min(width * 0.56)
        .clamp(155.0, 480.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Click to switch the workspace artwork")
        .clicked()
    {
        ui.data_mut(|data| data.insert_temp(id, (scene + 1) % SCENES.len()));
    }
    let key = id.with(scene);
    let tex = ui
        .data_mut(|data| data.get_temp::<egui::TextureHandle>(key))
        .or_else(|| {
            let img = egui_extras::image::load_image_bytes(bytes).ok()?;
            let tex = ui
                .ctx()
                .load_texture(label, img, egui::TextureOptions::LINEAR);
            ui.data_mut(|data| data.insert_temp(key, tex.clone()));
            Some(tex)
        });
    let painter = ui.painter_at(rect);
    let red = Color32::from_rgb(255, 57, 74);
    let white = Color32::from_rgb(255, 248, 242);
    if let Some(tex) = tex {
        let size = tex.size_vec2();
        let scale = (width / size.x).max(height / size.y);
        let span = rect.size() / size / scale;
        let y = if scene == 3 { 0.62 } else { 0.5 };
        let top = pos2((1.0 - span.x) * 0.5, (1.0 - span.y) * y);
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_size(top, span),
            Color32::WHITE,
        );
        if scene == 0 {
            paint_courier(ui, rect, Rect::from_min_size(top, span));
        }
    }
    // The launcher fades the artwork at both edges to keep HUD labels readable.
    let mut mesh = egui::Mesh::default();
    for (i, (y, alpha)) in [(0.0, 255), (0.27, 160), (0.52, 12), (0.70, 5), (1.0, 255)]
        .into_iter()
        .enumerate()
    {
        let c = Color32::from_rgba_unmultiplied(9, 9, 12, alpha);
        for x in [rect.left(), rect.right()] {
            mesh.colored_vertex(pos2(x, rect.top() + height * y), c);
        }
        if i > 0 {
            let n = (2 * i) as u32;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n, n - 1, n + 1);
        }
    }
    painter.add(mesh);
    let x = rect.left() + 14.0;
    let y = rect.top() + 18.0;
    let right = rect.right() - 14.0;
    painter.text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        "///",
        FontId::monospace(18.0),
        red,
    );
    painter.text(
        pos2(x + 42.0, y),
        Align2::LEFT_CENTER,
        "AURA SPECOPS V",
        FontId::monospace(13.0),
        white,
    );
    if width > 365.0 {
        painter.text(
            pos2(right, y),
            Align2::RIGHT_CENTER,
            "GAME  /  DEV",
            FontId::monospace(12.0),
            red,
        );
    }
    painter.line_segment(
        [pos2(x, y + 18.0), pos2(right, y + 18.0)],
        Stroke::new(1.0_f32, red.gamma_multiply(0.65)),
    );
    let size = (width * 0.101).min(height * 0.205).min(76.0);
    let family = egui::FontFamily::Name("display".into());
    let font = if ui.fonts(|f| f.families().contains(&family)) {
        FontId::new(size, family)
    } else {
        FontId::proportional(size * 0.85)
    };
    painter.text(
        pos2(x - 2.0, y + 22.0),
        Align2::LEFT_TOP,
        "ZEROFRAME",
        font,
        white,
    );
    if width > 430.0 {
        let now = chrono::Local::now();
        let clock = now.format("%H:%M").to_string();
        painter.text(
            pos2(right, y + 26.0),
            Align2::RIGHT_TOP,
            clock,
            FontId::monospace(22.0),
            white,
        );
        painter.text(
            pos2(right, y + 53.0),
            Align2::RIGHT_TOP,
            now.format("%a %d %b").to_string().to_uppercase(),
            FontId::monospace(11.0),
            red,
        );
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(1));
    }
    for i in 0..21 {
        let major = i % 5 == 0;
        let cy = rect.top() + height * (0.44 + i as f32 * 0.019);
        let w = if major { 14.0 } else { 6.0 };
        painter.line_segment(
            [pos2(right - w, cy), pos2(right, cy)],
            Stroke::new(
                1.0_f32,
                if major {
                    red
                } else {
                    white.gamma_multiply(0.7)
                },
            ),
        );
    }
    let bottom = rect.bottom() - 18.0;
    painter.text(
        pos2(x, bottom),
        Align2::LEFT_CENTER,
        format!("0{}  /  {}", scene + 1, label),
        FontId::monospace(12.0),
        white,
    );
    // Scene steering: ‹ previous · cycle (cue) · next ›
    if width > 380.0 {
        let btn_h = 20.0;
        let gap = 8.0;
        let side_w = 26.0;
        let cycle_w = 196.0_f32.min(width * 0.42);
        let cycle_rect = Rect::from_min_size(
            pos2(right - cycle_w, bottom - btn_h * 0.5),
            vec2(cycle_w, btn_h),
        );
        let next_rect = Rect::from_min_max(
            pos2(cycle_rect.right() + gap, bottom - btn_h * 0.5),
            pos2(right, bottom + btn_h * 0.5),
        );
        let prev_rect = Rect::from_min_max(
            pos2(next_rect.left() - gap - side_w, bottom - btn_h * 0.5),
            pos2(next_rect.left() - gap, bottom + btn_h * 0.5),
        );
        let steer = |ui: &mut Ui, r: Rect, text: &str, cue: bool, delta: isize| {
            let resp = ui
                .allocate_rect(r, Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(if delta < 0 {
                    "Show the previous scene"
                } else if delta > 0 {
                    "Show the next scene"
                } else {
                    "Cycle through the launcher scenes"
                });
            let hot = resp.hovered() || resp.has_focus();
            let (border, fg) = if cue {
                (
                    if hot {
                        red
                    } else {
                        red.gamma_multiply(0.62)
                    },
                    if hot {
                        Color32::from_rgb(255, 96, 106)
                    } else {
                        red
                    },
                )
            } else if hot {
                (white, white)
            } else {
                (white.gamma_multiply(0.42), white.gamma_multiply(0.82))
            };
            let painter = ui.painter_at(rect);
            painter.rect_filled(
                r,
                3.0,
                Color32::from_rgba_unmultiplied(9, 9, 12, if hot { 200 } else { 120 }),
            );
            painter.rect_stroke(r, 3.0, Stroke::new(1.0_f32, border));
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                text,
                FontId::monospace(if cue { 11.5 } else { 14.0 }),
                fg,
            );
            if resp.clicked() {
                let next_scene = if delta == 0 {
                    (scene + 1) % SCENES.len()
                } else {
                    ((scene as isize + delta + SCENES.len() as isize) % SCENES.len() as isize)
                        as usize
                };
                ui.data_mut(|data| data.insert_temp(id, next_scene));
            }
        };
        steer(ui, prev_rect, "‹", false, -1);
        steer(ui, cycle_rect, "CLICK TO CHANGE SCENE  ›", true, 0);
        steer(ui, next_rect, "›", false, 1);
    }
    for i in 0..SCENES.len() {
        let pt = pos2(rect.center().x + (i as f32 - (SCENES.len() - 1) as f32 * 0.5) * 29.0, bottom);
        painter.rect_filled(
            Rect::from_center_size(pt, vec2(21.0, 3.0)),
            0.0,
            if scene == i {
                red
            } else {
                white.gamma_multiply(0.55)
            },
        );
    }
    let mut picked = None;
    let actions = [
        ("Prototype", "▶", QuickAction::Draft("Use game-prototype to build a playable loop with a goal, failure and restart. My idea is ")),
        ("Level design", "grid", QuickAction::Draft("Use level-design to block out a route and test its checkpoints. The level is ")),
        ("Playtest", "⚑", QuickAction::Draft("Use game-playtest to verify win, loss and restart in this project. Record a reproducible route.")),
        ("Performance", "bars", QuickAction::Draft("Use game-performance-capture to measure frame times and identify the biggest bottleneck.")),
        ("Plan", "list", QuickAction::OpenPlan),
        ("Models", "◈", QuickAction::OpenModelFactory),
        ("Plugins", "⚙", QuickAction::OpenPlugins),
        ("Commands", "⌘", QuickAction::OpenPalette),
    ];
    ui.add_space(5.0);
    for row in actions.chunks(cols) {
        ui.columns(cols, |columns| {
            for (col, (title, glyph, action)) in columns.iter_mut().zip(row) {
                let (r, resp) =
                    col.allocate_exact_size(vec2(col.available_width(), 76.0), Sense::click());
                let tip = match *title {
                    "Prototype" => "Draft a playable game prototype request",
                    "Level design" => "Draft a level blockout request",
                    "Playtest" => "Draft a reproducible playtest request",
                    "Performance" => "Draft a performance investigation request",
                    "Plan" => "Open the planning workspace",
                    "Models" => "Choose and configure a model",
                    "Plugins" => "Browse plugins and integrations",
                    "Commands" => "Open the command palette",
                    _ => "Open",
                };
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);
                let center = r.center_top() + vec2(0.0, 25.0);
                let hot = resp.hovered() || resp.has_focus();
                let p = col.painter();
                p.circle_filled(center, 22.0, if hot { red } else { theme::card_elevated() });
                p.circle_stroke(
                    center,
                    22.0,
                    Stroke::new(
                        1.5_f32,
                        if hot {
                            white
                        } else {
                            theme::dim().gamma_multiply(0.65)
                        },
                    ),
                );
                let ink = if hot { white } else { theme::accent() };
                let stroke = Stroke::new(1.8_f32, ink);
                match *glyph {
                    "grid" => {
                        for x in [-5.0, 5.0] {
                            for y in [-5.0, 5.0] {
                                let cell = Rect::from_center_size(center + vec2(x,y),vec2(7.0,7.0));
                                p.rect_stroke(cell, 1.0, stroke);
                            }
                        }
                    }
                    "bars" => {
                        for (x, h) in [(-8.0,6.0),(-3.0,12.0),(2.0,9.0),(7.0,17.0)] {
                            let bar = Rect::from_min_size(center + vec2(x,8.0-h),vec2(3.0,h));
                            p.rect_filled(bar, 0.5, ink);
                        }
                    }
                    "list" => {
                        for y in [-7.0, 0.0, 7.0] {
                            p.circle_filled(center + vec2(-8.0,y),1.7,ink);
                            p.line_segment([center + vec2(-3.0,y), center + vec2(9.0,y)],stroke);
                        }
                    }
                    _ => {
                        p.text(center, Align2::CENTER_CENTER, *glyph, FontId::proportional(21.0), ink);
                    }
                }
                p.text(
                    r.center_bottom() - vec2(0.0, 9.0),
                    Align2::CENTER_CENTER,
                    *title,
                    FontId::proportional(11.5),
                    theme::text(),
                );
                if resp.clicked() {
                    picked = Some(*action);
                }
            }
        });
    }
    ui.add_space(9.0);
    let button = egui::Button::new(
        RichText::new("⌃    ALL SKILLS")
            .monospace()
            .strong()
            .color(theme::on_accent()),
    )
    .fill(theme::accent())
    .rounding(7.0);
    if ui.add_sized([width, 40.0], button).clicked() {
        picked = Some(QuickAction::Skills);
    }
    picked
}

fn render_message(
    ui: &mut Ui,
    row_idx: usize,
    cache: &mut egui_commonmark::CommonMarkCache,
    images: &mut ImageCache,
    msg: &Message,
) -> Option<ChatAction> {
    let mut action = None;
    let hover_id = ui.id().with(("msg-hover", row_idx));
    let was_hovered: bool = ui.memory(|m| m.data.get_temp(hover_id)).unwrap_or(false);
    let action_alpha = 0.22 + 0.78 * ui.ctx().animate_bool(hover_id.with("fade"), was_hovered);
    match msg.role.as_str() {
        "user" => {
            ui.add_space(4.0);
            let bubble = egui::Frame::none()
                .fill(theme::bubble())
                .stroke(egui::Stroke::new(1.0_f32, theme::badge_stroke(theme::accent())))
                .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                .rounding(egui::Rounding::same(10.0))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        crate::ui::pill_badge(ui, "YOU", theme::accent());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if !msg.content.is_empty()
                                && crate::ui::ghost_button_alpha(ui, "Copy", action_alpha)
                                    .on_hover_text("Copy prompt")
                                    .clicked()
                            {
                                crate::ui::copy_text_reliable(ui.ctx(), &msg.content);
                            }
                        });
                    });
                    if !msg.images.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for img in &msg.images {
                                match thumbnail(ui.ctx(), images, img) {
                                    Some((tex, size)) => {
                                        let r = ui.add(
                                            egui::Image::new((tex.id(), size))
                                                .max_width(ui.available_width().max(1.0))
                                                .rounding(6.0),
                                        );
                                        ui.painter().rect_stroke(
                                            r.rect,
                                            6.0,
                                            egui::Stroke::new(1.0_f32, theme::border_subtle()),
                                        );
                                    }
                                    None => {
                                        crate::ui::pill_badge(
                                            ui,
                                            &format!("{} image", img.mime),
                                            theme::dim(),
                                        );
                                    }
                                }
                            }
                        });
                    }
                    if !msg.content.is_empty() {
                        ui.add_space(2.0);
                        ui.add(egui::Label::new(
                            RichText::new(&msg.content).color(theme::text()).size(13.8),
                        ).wrap());
                    }
                });
            // Subtle accent bar on the left edge of the user card.
            let r = bubble.response.rect;
            ui.painter().rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(r.left() + 1.0, r.top() + 8.0),
                    egui::pos2(r.left() + 3.5, r.bottom() - 8.0),
                ),
                egui::Rounding::same(1.5),
                theme::accent(),
            );
            let hovered_now = ui.rect_contains_pointer(r);
            ui.memory_mut(|m| m.data.insert_temp(hover_id, hovered_now));
            note_right_click(ui, r, msg);
            ui.add_space(10.0);
        }
        "assistant" => {
            let visible = display_text(&msg.content);
            let has_reasoning = !msg.reasoning_content.trim().is_empty();
            let block = ui.scope(|ui| {
                if has_reasoning {
                    reasoning_block(ui, &msg.reasoning_content, None);
                }
                if !visible.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("◆  ZEROFRAME")
                                .color(theme::accent())
                                .strong()
                                .size(11.0),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if crate::ui::ghost_button_alpha(ui, "Copy", action_alpha).clicked() {
                                crate::ui::copy_text_reliable(ui.ctx(), &visible);
                            }
                            if crate::ui::ghost_button_alpha(ui, "▸ Speak", action_alpha)
                                .on_hover_text("Read this answer aloud")
                                .clicked()
                            {
                                action = Some(ChatAction::Speak(visible.to_string()));
                            }
                        });
                    });
                    ui.add_space(2.0);
                    markdown::show(ui, cache, &visible);
                    ui.add_space(6.0);
                } else if !has_reasoning && msg.tool_calls.is_empty() {
                    ui.label(
                        RichText::new("(no response — retry or check error)")
                            .color(theme::dim())
                            .small(),
                    );
                }
            });
            let hovered_now = ui.rect_contains_pointer(block.response.rect);
            ui.memory_mut(|m| m.data.insert_temp(hover_id, hovered_now));
            note_right_click(ui, block.response.rect, msg);
            ui.add_space(6.0);
        }
        // Only reached for a result whose call was not saved (very old
        // sessions); normal results render inside their call row.
        "tool" => {
            let card = egui::Frame::none()
                .fill(theme::field())
                .stroke(egui::Stroke::new(1.0_f32, theme::border_subtle()))
                .inner_margin(egui::Margin::same(8.0))
                .rounding(egui::Rounding::same(6.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("tool result").color(theme::dim()).small());
                    ui.label(
                        RichText::new(&msg.content)
                            .color(theme::dim())
                            .monospace()
                            .small(),
                    );
                });
            note_right_click(ui, card.response.rect, msg);
            ui.add_space(4.0);
        }
        _ => {}
    }
    action
}

/// One open right-click menu for the transcript.
#[derive(Clone, Default)]
struct ChatMenu {
    pos: egui::Pos2,
    content: String,
    selection: Option<String>,
    speak: bool,
}

fn menu_id() -> egui::Id {
    egui::Id::new("chat-context-menu")
}

fn captured_selection_id() -> egui::Id {
    egui::Id::new("chat-captured-selection")
}

/// Remember that a message was right-clicked. The menu is painted by
/// [`show_message_menu`] after the scroll area, so it cannot be clipped.
fn note_right_click(ui: &Ui, rect: egui::Rect, msg: &Message) {
    // Save any text egui copied on secondary_pressed before secondary_clicked fires.
    let copied = ui.ctx().output(|o| o.copied_text.clone());
    if !copied.is_empty() && ui.input(|i| i.pointer.secondary_pressed() || i.pointer.secondary_down()) {
        ui.data_mut(|d| d.insert_temp(captured_selection_id(), copied));
    }

    let (pos, clicked) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.secondary_clicked()));
    if let (true, Some(pos)) = (clicked, pos) {
        if rect.contains(pos) {
            let visible = display_text(&msg.content);
            let content = if msg.role == "assistant" {
                visible.to_string()
            } else {
                msg.content.clone()
            };
            let selection = ui
                .data_mut(|d| d.remove_temp::<String>(captured_selection_id()))
                .filter(|s| !s.trim().is_empty());
            let speak = msg.role == "assistant" && !visible.is_empty();
            ui.data_mut(|data| {
                data.insert_temp(
                    menu_id(),
                    ChatMenu {
                        pos,
                        content,
                        selection,
                        speak,
                    },
                )
            });
        }
    }
}

/// Draw the transcript's right-click menu: copy the whole message, and read
/// an assistant answer aloud. Text selection inside a bubble still copies
/// with Ctrl+C; this is the one-click path.
fn show_message_menu(ui: &mut Ui, action: &mut Option<ChatAction>) {
    let Some(menu) = ui.data(|data| data.get_temp::<ChatMenu>(menu_id())) else {
        return;
    };
    let mut close = false;
    let area = egui::Area::new(egui::Id::new("chat-context-popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(menu.pos)
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(185.0);
                if let Some(ref sel) = menu.selection {
                    if ui
                        .button("Copy selection")
                        .on_hover_text("Copy highlighted text")
                        .clicked()
                    {
                        crate::ui::copy_text_reliable(ui.ctx(), sel);
                        close = true;
                    }
                }
                if ui.button("Copy message").clicked() {
                    crate::ui::copy_text_reliable(ui.ctx(), &menu.content);
                    close = true;
                }
                if menu.speak
                    && ui
                        .button("Speak")
                        .on_hover_text("Read this answer aloud")
                        .clicked()
                {
                    *action = Some(ChatAction::Speak(menu.content.clone()));
                    close = true;
                }
                ui.separator();
                if ui
                    .button("Agent Crew")
                    .on_hover_text("Open Agent Crew / Subagent Kanban Board")
                    .clicked()
                {
                    *action = Some(ChatAction::OpenAgentCrew);
                    close = true;
                }
                if ui
                    .button("Reusable Skills Studio")
                    .on_hover_text("Open Reusable Skills Studio")
                    .clicked()
                {
                    *action = Some(ChatAction::OpenSkillsStudio);
                    close = true;
                }
                if ui
                    .button("Plan Studio")
                    .on_hover_text("Open Plan Studio")
                    .clicked()
                {
                    *action = Some(ChatAction::OpenPlanStudio);
                    close = true;
                }
            });
        });
    let clicked_outside = ui.input(|i| {
        i.pointer.primary_clicked()
            && i.pointer
                .interact_pos()
                .is_some_and(|pos| !area.response.rect.contains(pos))
    });
    if close || clicked_outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui.data_mut(|data| data.remove_temp::<ChatMenu>(menu_id()));
    }
}

/// Decode an attached image once and keep the texture for later frames.
/// Thumbnails are capped so a 12 MP photo does not become a 12 MP GPU
/// texture just to be shown in a chat bubble.
fn thumbnail(
    ctx: &egui::Context,
    cache: &mut ImageCache,
    img: &ImagePart,
) -> Option<(egui::TextureHandle, egui::Vec2)> {
    let key = {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        img.data.hash(&mut h);
        h.finish()
    };
    if let Some((tex, size)) = cache.get(&key) {
        return Some((tex.clone(), *size));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&img.data)
        .ok()?;
    decode_cached_thumbnail(ctx, cache, key, &bytes, 260.0)
}

fn thumbnail_from_path(
    ctx: &egui::Context,
    cache: &mut ImageCache,
    path: &str,
) -> Option<(egui::TextureHandle, egui::Vec2)> {
    let key = {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        path.hash(&mut h);
        h.finish()
    };
    if let Some((tex, size)) = cache.get(&key) {
        return Some((tex.clone(), *size));
    }
    let bytes = std::fs::read(path).ok()?;
    decode_cached_thumbnail(ctx, cache, key, &bytes, 360.0)
}

fn decode_cached_thumbnail(
    ctx: &egui::Context,
    cache: &mut ImageCache,
    key: u64,
    bytes: &[u8],
    edge: f32,
) -> Option<(egui::TextureHandle, egui::Vec2)> {
    let decoded = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = decoded.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let scale = (edge / w.max(h) as f32).min(1.0);
    let rgba = if scale < 1.0 {
        image::imageops::resize(
            &decoded,
            (w as f32 * scale).max(1.0) as u32,
            (h as f32 * scale).max(1.0) as u32,
            image::imageops::FilterType::Triangle,
        )
    } else {
        decoded
    };
    let size = egui::vec2(rgba.width() as f32, rgba.height() as f32);
    let color = egui::ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    );
    let tex = ctx.load_texture(
        format!("attachment-{key}"),
        color,
        egui::TextureOptions::LINEAR,
    );
    cache.insert(key, (tex.clone(), size));
    Some((tex, size))
}

fn extract_saved_image_paths(output: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("[image saved: ") {
            if let Some(p) = rest.split(" (").next() {
                let p = p.trim();
                if !p.is_empty() && !paths.contains(&p.to_string()) {
                    paths.push(p.to_string());
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("Screenshot saved to ") {
            let p = rest.trim();
            if !p.is_empty() && !paths.contains(&p.to_string()) {
                paths.push(p.to_string());
            }
        }
    }
    paths
}

/// Dimmed, collapsed-by-default chain of thought.
fn reasoning_block(ui: &mut Ui, text: &str, secs: Option<f32>) {
    let header = match secs {
        Some(s) => format!("◆ Thought for {s:.1}s"),
        None => "◆ Reasoning".to_string(),
    };
    egui::CollapsingHeader::new(
        RichText::new(header)
            .color(theme::dim())
            .italics()
            .size(12.0),
    )
    .id_salt(("reasoning", text.len()))
    .default_open(false)
    .show(ui, |ui| {
        egui::Frame::none()
            .fill(theme::field())
            .stroke(egui::Stroke::new(1.0_f32, theme::border_subtle()))
            .rounding(egui::Rounding::same(6.0))
            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.label(RichText::new(text).color(theme::dim()).italics().size(12.2));
            });
    });
}

// ---- tool activity -------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolStatus {
    Running,
    Waiting,
    Ok,
    Warn,
    Failed,
    Stopped,
}

impl ToolStatus {
    fn glyph(self) -> &'static str {
        match self {
            ToolStatus::Running => "…",
            ToolStatus::Waiting => "?",
            ToolStatus::Ok => "✓",
            ToolStatus::Warn => "!",
            ToolStatus::Failed => "✕",
            ToolStatus::Stopped => "–",
        }
    }

    fn color(self) -> egui::Color32 {
        match self {
            ToolStatus::Running | ToolStatus::Stopped => theme::dim(),
            ToolStatus::Waiting | ToolStatus::Warn => theme::warn(),
            ToolStatus::Ok => theme::ok(),
            ToolStatus::Failed => theme::danger(),
        }
    }
}

/// A saved tool result and the live card (approval verdict + error flag) may
/// disagree about liveness; the card wins while the turn is in flight.
fn classify<'a>(
    result: Option<&'a Message>,
    card: Option<&'a ToolCard>,
    busy: bool,
) -> (ToolStatus, Option<&'a str>) {
    let output = card
        .and_then(|c| c.output.as_deref())
        .or_else(|| result.map(|m| m.content.as_str()));
    if card.is_some_and(|c| c.awaiting_approval()) {
        return (ToolStatus::Waiting, output);
    }
    let Some(text) = output else {
        return (
            if busy {
                ToolStatus::Running
            } else {
                ToolStatus::Stopped
            },
            None,
        );
    };
    let failed = card.is_some_and(|c| c.is_error) || output_looks_failed(text);
    if failed {
        // A non-zero shell exit is a warning, an explicit tool error is a
        // failure. Neither should wear the green "ok" tick.
        let hard = text.starts_with("[tool error]")
            || text.starts_with("[user rejected")
            || card.is_some_and(|c| c.is_error && !text.contains("[exit code:"));
        return (
            if hard {
                ToolStatus::Failed
            } else {
                ToolStatus::Warn
            },
            output,
        );
    }
    (ToolStatus::Ok, output)
}

fn output_looks_failed(s: &str) -> bool {
    if s.starts_with("[tool error]") {
        return true;
    }
    if let Some(pos) = s.rfind("[exit code: ") {
        let code = s[pos + "[exit code: ".len()..]
            .split(']')
            .next()
            .unwrap_or("")
            .trim();
        return code != "0";
    }
    false
}

/// Turn `shell({"command":"…"})` into `$ …`, and other calls into a one-line
/// human label. The raw JSON was the reason the transcript could not be read.
fn friendly_call(name: &str, arguments: &str) -> String {
    let parsed: serde_json::Value = serde_json::from_str(arguments).unwrap_or_default();
    let get = |key: &str| parsed.get(key).and_then(|v| v.as_str()).unwrap_or("");
    let one = |s: &str| first_line(s, 160);
    match name {
        "shell" => format!("$ {}", one(get("command"))),
        "read_file" => format!("read {}", one(get("path"))),
        "write_file" => format!("write {}", one(get("path"))),
        "edit_file" => format!("edit {}", one(get("path"))),
        "list_files" => format!("ls {}", one(get("path"))),
        "grep" => format!("grep {} · {}", one(get("pattern")), one(get("path"))),
        "glob" => format!("glob {} · {}", one(get("pattern")), one(get("path"))),
        "update_steps" => {
            let count = parsed
                .get("steps")
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            format!("plan ({count} steps)")
        }
        "spawn_subagent" => {
            let role = get("role");
            let task = get("task");
            if role.is_empty() {
                format!("subagent: {}", one(task))
            } else {
                format!("subagent ({role}): {}", one(task))
            }
        }
        _ if name.starts_with("mcp_") => {
            let args = parsed.to_string();
            if args == "null" || args == "{}" {
                name.to_string()
            } else {
                format!("{name} {}", one(&args))
            }
        }
        _ => {
            let args = parsed.to_string();
            if args == "null" || args == "{}" {
                name.to_string()
            } else {
                format!("{name} · {}", one(&args))
            }
        }
    }
}

/// First line of `s`, trimmed to `max` characters on a char boundary.
fn first_line(s: &str, max: usize) -> String {
    let line = s
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    if line.chars().count() <= max {
        return line.to_string();
    }
    let cut: String = line.chars().take(max).collect();
    format!("{cut}…")
}

/// Some providers leak their tool-call sentinel into the text stream. DeepSeek
/// behind NVIDIA NIM, for example, writes `<｜DSML｜ calls>` as the whole
/// answer even though the calls themselves arrived structured. That marker is
/// transport noise, not prose; hide it from the rendered answer without
/// touching what is saved or sent back to the model.
fn display_text(raw: &str) -> std::borrow::Cow<'_, str> {
    if !raw.contains("DSML") {
        return std::borrow::Cow::Borrowed(raw);
    }
    let mut out = String::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.contains("DSML") || trimmed == "calls>" {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    std::borrow::Cow::Owned(out.trim().to_string())
}

/// The line under the command: what actually came back.
fn result_preview(output: &str) -> Option<String> {
    let line = output
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("[stderr]"))?;
    Some(first_line(line, 150))
}

fn tool_kind_badge(name: &str) -> &'static str {
    match name {
        "shell" => "SHELL",
        "read_file" => "READ",
        "write_file" => "WRITE",
        "edit_file" => "EDIT",
        "list_files" | "glob" | "grep" => "SEARCH",
        "update_steps" => "PLAN",
        "spawn_subagent" => "AGENT",
        _ if name.starts_with("mcp_") => "MCP",
        _ => "TOOL",
    }
}

fn render_call(
    ui: &mut Ui,
    images: &mut ImageCache,
    call: &ToolCall,
    result: Option<&Message>,
    card: Option<&ToolCard>,
    busy: bool,
) -> Option<ChatAction> {
    let mut action = None;
    let (status, output) = classify(result, card, busy);
    let detail = friendly_call(&call.function.name, &call.function.arguments);
    let full_detail = detail.clone();
    let default_open = matches!(status, ToolStatus::Failed | ToolStatus::Warn);
    let kind_badge = tool_kind_badge(&call.function.name);

    let workflow_text = match status {
        ToolStatus::Running => format!("Running {detail} …"),
        ToolStatus::Waiting => format!("Approval required: {detail}"),
        ToolStatus::Failed => format!("Failed {detail}"),
        ToolStatus::Warn => format!("{detail} (warning)"),
        ToolStatus::Stopped => format!("Stopped {detail}"),
        ToolStatus::Ok => detail.clone(),
    };

    let header_id = ui.make_persistent_id(("tool-call", call.id.as_str()));
    let state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        header_id,
        default_open,
    );

    let mut header_rect = egui::Rect::NOTHING;
    let header = state.show_header(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if status == ToolStatus::Running {
                ui.add(egui::Spinner::new().size(10.5).color(theme::accent()));
            } else {
                ui.label(
                    RichText::new(status.glyph())
                        .color(status.color())
                        .monospace()
                        .strong()
                        .size(11.5),
                );
            }
            crate::ui::pill_badge(ui, kind_badge, status.color());
            ui.add(
                egui::Label::new(
                    RichText::new(&workflow_text)
                        .color(if matches!(status, ToolStatus::Failed) {
                            theme::danger()
                        } else {
                            theme::text_secondary()
                        })
                        .monospace()
                        .size(12.0),
                )
                .truncate(),
            );
        });
        if let Some(text) = output {
            if status != ToolStatus::Running {
                if let Some(preview) = result_preview(text) {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("↳ {preview}"))
                                .color(theme::faint())
                                .size(11.2),
                        )
                        .truncate(),
                    );
                }
            }
        }
        header_rect = ui.min_rect();
    });

    // A command that needs a verdict can never be collapsed away: the buttons
    // are the only way the turn continues.
    if status == ToolStatus::Waiting {
        egui::Frame::none()
            .fill(theme::badge_fill(theme::warn()))
            .stroke(egui::Stroke::new(1.0_f32, theme::badge_stroke(theme::warn())))
            .rounding(egui::Rounding::same(7.0))
            .inner_margin(egui::Margin::symmetric(10.0, 6.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Approve this local command execution?")
                            .color(theme::warn())
                            .strong()
                            .small(),
                    );
                    if crate::ui::primary_button(ui, "Approve", true).clicked() {
                        action = Some(ChatAction::Approve(call.id.clone()));
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Reject").color(egui::Color32::WHITE).strong(),
                            )
                            .fill(theme::danger())
                            .rounding(egui::Rounding::same(7.0)),
                        )
                        .clicked()
                    {
                        action = Some(ChatAction::Reject(call.id.clone()));
                    }
                });
            });
        ui.add_space(4.0);
        return action;
    }

    header.body(|ui| {
        // Displaying a 50 MB command output would stall the UI; the model
        // still has the full text in history.
        let text = match output {
            Some(t) if !t.trim().is_empty() => t,
            Some(_) => "[no output]",
            None => "[no result recorded]",
        };
        let text = harness_core::agent::truncate_for_display(text, 12_000);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} line{}",
                    text.lines().count(),
                    if text.lines().count() == 1 { "" } else { "s" }
                ))
                .color(theme::dim())
                .small(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if crate::ui::ghost_button(ui, "Copy output").clicked() {
                    crate::ui::copy_text_reliable(ui.ctx(), &text);
                }
            });
        });
        egui::Frame::none()
            .fill(theme::field())
            .stroke(egui::Stroke::new(1.0_f32, theme::border_subtle()))
            .inner_margin(egui::Margin::same(9.0))
            .rounding(egui::Rounding::same(6.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("tool-output", call.id.as_str()))
                    .max_height(220.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        crate::ui::drag_select_autoscroll(ui);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&text)
                                    .color(theme::text_secondary())
                                    .monospace()
                                    .size(11.8),
                            )
                            .wrap(),
                        );
                        for img_path in extract_saved_image_paths(&text) {
                            if let Some((tex, size)) =
                                thumbnail_from_path(ui.ctx(), images, &img_path)
                            {
                                ui.add_space(4.0);
                                ui.image(egui::load::SizedTexture::new(tex.id(), size));
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&img_path).color(theme::dim()).small());
                                    if crate::ui::ghost_button(ui, "Copy path").clicked() {
                                        ui.ctx().copy_text(img_path);
                                    }
                                });
                            }
                        }
                    });
            });
    });

    // The triangle alone is a tiny target. Make the whole row toggle.
    let row_click = ui
        .interact(
            header_rect,
            header_id.with("row-click"),
            egui::Sense::click(),
        )
        .on_hover_text(full_detail.clone())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if row_click.clicked() {
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            header_id,
            default_open,
        );
        state.toggle(ui);
        state.store(ui.ctx());
    }
    ui.add_space(2.0);

    action
}

/// Fallback for a card whose assistant message is not in the transcript yet.
fn render_orphan_card(ui: &mut Ui, card: &ToolCard, busy: bool) -> Option<ChatAction> {
    let mut action = None;
    let (status, output) = classify(None, Some(card), busy);
    let label = if card.summary.trim().is_empty() {
        card.name.as_str()
    } else {
        card.summary.as_str()
    };
    if status == ToolStatus::Waiting {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(status.glyph())
                    .color(status.color())
                    .monospace()
                    .small(),
            );
            ui.label(
                RichText::new(label)
                    .monospace()
                    .small()
                    .color(theme::text()),
            );
        });
        ui.horizontal(|ui| {
            ui.add_space(18.0);
            if ui
                .add(
                    egui::Button::new(RichText::new("Approve").color(theme::on_accent()).strong())
                        .fill(theme::accent()),
                )
                .clicked()
            {
                action = Some(ChatAction::Approve(card.call_id.clone()));
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("Reject").color(theme::text()).strong())
                        .fill(theme::danger()),
                )
                .clicked()
            {
                action = Some(ChatAction::Reject(card.call_id.clone()));
            }
        });
        return action;
    }
    ui.horizontal(|ui| {
        if status == ToolStatus::Running {
            ui.add(egui::Spinner::new().size(11.0).color(status.color()));
        } else {
            ui.label(
                RichText::new(status.glyph())
                    .color(status.color())
                    .monospace()
                    .small(),
            );
        }
        ui.add(
            egui::Label::new(
                RichText::new(label)
                    .color(theme::text())
                    .monospace()
                    .small(),
            )
            .truncate(),
        );
    });
    if let Some(text) = output {
        ui.horizontal(|ui| {
            ui.add_space(18.0);
            ui.add(
                egui::Label::new(
                    RichText::new(first_line(text, 150))
                        .color(theme::dim())
                        .small(),
                )
                .truncate(),
            );
        });
    }
    ui.add_space(2.0);
    action
}

fn render_live(ui: &mut Ui, state: &mut ChatState<'_>) {
    if !state.steps.is_empty() {
        let total = state.steps.len();
        let done = state
            .steps
            .iter()
            .filter(|s| s.status == "done" || s.status == "skipped")
            .count();
        crate::ui::section_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Execution plan")
                        .color(theme::accent())
                        .strong()
                        .size(12.5),
                );
                crate::ui::pill_badge(
                    ui,
                    &format!("{done}/{total} steps"),
                    if done == total {
                        theme::ok()
                    } else {
                        theme::accent()
                    },
                );
            });
            let frac = (done as f32 / total.max(1) as f32).clamp(0.0, 1.0);
            let bar_w = ui.available_width();
            let (track, _) = ui.allocate_exact_size(egui::vec2(bar_w, 4.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(track, egui::Rounding::same(2.0), theme::field());
            if frac > 0.0 {
                let fill_rect = egui::Rect::from_min_size(
                    track.min,
                    egui::vec2((bar_w * frac).max(6.0), track.height()),
                );
                ui.painter()
                    .rect_filled(fill_rect, egui::Rounding::same(2.0), theme::accent());
            }
            ui.add_space(4.0);
            for step in state.steps {
                let (mark, color) = match step.status.as_str() {
                    "done" => ("✓", theme::ok()),
                    "in_progress" => ("●", theme::accent()),
                    "failed" => ("✕", theme::danger()),
                    "skipped" => ("–", theme::dim()),
                    _ => ("○", theme::faint()),
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(mark).monospace().strong().small().color(color));
                    ui.label(
                        RichText::new(&step.title)
                            .size(12.2)
                            .color(if step.status == "in_progress" {
                                theme::text()
                            } else if step.status == "done" {
                                theme::text_secondary()
                            } else {
                                theme::dim()
                            }),
                    );
                });
            }
        });
        ui.add_space(6.0);
    }
    if !state.live.reasoning.is_empty() {
        reasoning_block(ui, &state.live.reasoning, state.live.reasoning_secs);
    }
    let visible = display_text(&state.live.content);
    if !visible.is_empty() {
        ui.label(
            RichText::new("◆  ZEROFRAME")
                .color(theme::accent())
                .strong()
                .size(11.0),
        );
        markdown::show(ui, state.cache, &visible);
    }
    if state.busy {
        ui.add_space(3.0);
        let label = if visible.is_empty() { "Thinking…" } else { "Streaming…" };
        let cube_count = if visible.is_empty() { 6 } else { 3 };
        render_rainbow_cubes(ui, state.live.thinking_started, cube_count, label);
    }
    ui.with_layout(Layout::right_to_left(Align::TOP), |_ui| {});
}

fn rainbow_lerp(phase: f64) -> egui::Color32 {
    const RAINBOW: [[u8; 3]; 8] = [
        [0xff, 0x5f, 0x87],
        [0xff, 0x87, 0x5f],
        [0xff, 0xaf, 0x00],
        [0xd7, 0xff, 0x00],
        [0x00, 0xff, 0x87],
        [0x00, 0xd7, 0xff],
        [0x5f, 0xaf, 0xff],
        [0xaf, 0x87, 0xff],
    ];
    let n = RAINBOW.len() as f64;
    let wrapped = phase.rem_euclid(n);
    let i0 = wrapped.floor() as usize % RAINBOW.len();
    let i1 = (i0 + 1) % RAINBOW.len();
    let frac = (wrapped - wrapped.floor()) as f32;
    let mix = |a: u8, b: u8| ((a as f32) + (b as f32 - a as f32) * frac).round() as u8;
    egui::Color32::from_rgb(
        mix(RAINBOW[i0][0], RAINBOW[i1][0]),
        mix(RAINBOW[i0][1], RAINBOW[i1][1]),
        mix(RAINBOW[i0][2], RAINBOW[i1][2]),
    )
}

/// Animated organic rainbow cubes + live elapsed timer while thinking/streaming.
fn render_rainbow_cubes(
    ui: &mut Ui,
    started: Option<std::time::Instant>,
    count: usize,
    verb: &str,
) {
    let t = ui.input(|i| i.time);
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(33));

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let width = (count as f32) * 12.0 + 4.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 16.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        for idx in 0..count {
            let phase = t * 4.2 - (idx as f64) * 0.72;
            let wave = ((phase.sin() + 1.0) * 0.5) as f32;
            let size = 4.2 + wave * 5.8; // smooth organic breathing cube 4.2..10 px
            let cx = rect.left() + 6.0 + (idx as f32) * 12.0;
            let cy = rect.center().y - wave * 1.6;
            let cube = egui::Rect::from_center_size(egui::pos2(cx, cy), egui::vec2(size, size));
            let color = rainbow_lerp(t * 2.1 + (idx as f64) * 0.65);
            let alpha = (0.48 + wave * 0.52).clamp(0.0, 1.0);
            // Soft outer aura halo
            painter.rect_filled(
                cube.expand(1.5),
                egui::Rounding::same(3.0),
                color.gamma_multiply(0.16 * wave),
            );
            painter.rect_filled(
                cube,
                egui::Rounding::same(2.2),
                color.gamma_multiply(alpha),
            );
        }
        let elapsed = started
            .map(|s| format!(" {:.1}s", s.elapsed().as_secs_f32()))
            .unwrap_or_default();
        ui.label(
            RichText::new(format!("{verb}{elapsed}"))
                .color(theme::dim())
                .size(12.0),
        );
    });
}

/// "Task finished · 12 tool calls · 1m 24s" under a completed answer.
///
/// Tool activity above this line is history; nothing is still running and the
/// answer directly above is the final one. Reloading an old chat shows the
/// same marker because it is computed from the saved messages.
fn turn_footer(ui: &mut Ui, messages: &[Message], busy: bool) {
    if busy {
        return;
    }
    let Some(stats) = last_turn_stats(messages) else {
        return;
    };
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new("✓").color(theme::ok()).strong().size(11.5));
        ui.label(
            RichText::new("Task finished")
                .color(theme::text_secondary())
                .size(11.5),
        );
        let mut meta = format!(
            "· {} tool call{}",
            stats.calls,
            if stats.calls == 1 { "" } else { "s" }
        );
        if let Some(secs) = stats.secs {
            meta.push_str(&format!(" · {}", human_duration(secs)));
        }
        ui.label(RichText::new(meta).color(theme::dim()).monospace().size(11.0));
    });
}

#[derive(Debug, PartialEq)]
struct TurnStats {
    calls: usize,
    secs: Option<f64>,
}

/// Stats for the last user turn, but only when it ended on an assistant turn
/// (with or without text — a model that stops silently still gets a marker).
fn last_turn_stats(messages: &[Message]) -> Option<TurnStats> {
    let last = messages.last()?;
    if last.role != "assistant" {
        return None;
    }
    let user_idx = messages.iter().rposition(|m| m.role == "user")?;
    let calls = messages[user_idx + 1..]
        .iter()
        .map(|m| m.tool_calls.len())
        .sum();
    let secs = match (messages[user_idx].ts, last.ts) {
        (Some(start), Some(end)) => Some((end - start).num_milliseconds().max(0) as f64 / 1000.0),
        _ => None,
    };
    Some(TurnStats { calls, secs })
}

fn human_duration(secs: f64) -> String {
    let total = secs.round() as u64;
    if total < 60 {
        format!("{total}s")
    } else if total < 3600 {
        format!("{}m {:02}s", total / 60, total % 60)
    } else {
        format!("{}h {:02}m", total / 3600, (total % 3600) / 60)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn long_user_text_wraps_inside_the_transcript() {
        let ctx = egui::Context::default();
        let prompt = format!("wrap-check {}", "https://example.com/abc".repeat(25));
        let output = ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(360.0, 600.0))),
            ..Default::default()
        }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                show(ui, &mut ChatState {
                    messages: &[Message::user(prompt.clone())],
                    live: &LiveTurn::default(),
                    steps: &[],
                    cards: &[],
                    busy: false,
                    cache: &mut egui_commonmark::CommonMarkCache::default(),
                    images: &mut ImageCache::new(),
                    notes: &[],
                    logo: None,
                });
            });
        });

        fn wrapped(shape: &egui::Shape, clip: egui::Rect) -> bool {
            match shape {
                egui::Shape::Text(text) if text.galley.text().starts_with("wrap-check") => {
                    text.galley.rows.len() > 1 && text.pos.x + text.galley.rect.max.x <= clip.max.x + 1.0
                }
                egui::Shape::Vec(parts) => parts.iter().any(|shape| wrapped(shape, clip)),
                _ => false,
            }
        }
        assert!(output.shapes.iter().any(|shape| wrapped(&shape.shape, shape.clip_rect)));
    }

    use super::*;
    use harness_core::agent::Approval;

    #[test]
    fn live_turn_tracks_reasoning_clock() {
        let mut live = LiveTurn::default();
        assert!(live.is_empty());
        live.reasoning.push_str("hmm");
        assert!(!live.is_empty());
        live.touch_reasoning();
        assert!(live.reasoning_started.is_some());
        live.freeze_reasoning_clock();
        assert!(live.reasoning_secs.is_some());
        assert!(live.reasoning_started.is_none());
        live.clear();
        assert!(live.is_empty());
        assert!(live.reasoning_secs.is_none());
    }

    #[test]
    fn tool_card_approval_lifecycle() {
        let mut card = ToolCard::new("c1".into(), "cmd_echo".into(), "cmd_echo({})".into(), true);
        assert!(card.is_pending());
        assert!(card.awaiting_approval());
        card.decision = Some(Approval::Approve);
        assert!(!card.awaiting_approval());
        card.output = Some("ok".into());
        assert!(!card.is_pending());
    }

    #[test]
    fn mcp_card_never_awaits_approval() {
        let card = ToolCard::new("c1".into(), "mcp_x_y".into(), "mcp_x_y({})".into(), false);
        assert!(!card.awaiting_approval());
    }

    #[test]
    fn shell_calls_read_as_commands() {
        assert_eq!(
            friendly_call("shell", r#"{"command":"ls -la"}"#),
            "$ ls -la"
        );
        assert_eq!(
            friendly_call("edit_file", r#"{"path":"src/main.rs","old_string":"a"}"#),
            "edit src/main.rs"
        );
        // Multi-line heredocs keep only their first line in the collapsed row.
        let heredoc = friendly_call(
            "shell",
            r#"{"command":"cd /tmp\npython3 - <<'PY'\nprint(1)\nPY"}"#,
        );
        assert!(heredoc.starts_with("$ cd /tmp"), "{heredoc}");
        assert!(!heredoc.contains("print(1)"), "{heredoc}");
    }

    #[test]
    fn provider_markers_never_reach_the_answer() {
        assert_eq!(display_text("\n\n<｜DSML｜ calls>\n").as_ref(), "");
        assert_eq!(
            display_text("Done.\n\n<｜DSML｜ calls>\n").as_ref(),
            "Done."
        );
        assert_eq!(display_text("plain answer").as_ref(), "plain answer");
    }

    #[test]
    fn non_zero_exit_is_not_green() {
        assert!(output_looks_failed("ok\n[exit code: -1]"));
        assert!(output_looks_failed("[tool error]\nboom"));
        assert!(!output_looks_failed("fine\n[exit code: 0]"));
        assert!(!output_looks_failed("plain output"));
    }

    #[test]
    fn turn_stats_count_only_the_last_turn() {
        let mut user = Message::user("build it");
        user.ts = Some(chrono::Utc::now());
        let mut call = ToolCall::new("c1", 0, "shell", r#"{"command":"ls"}"#);
        call.id = "c1".into();
        let mut assistant = Message::user("");
        assistant.role = "assistant".into();
        assistant.tool_calls = vec![call];
        let mut answer = Message::user("done");
        answer.role = "assistant".into();
        answer.ts = Some(user.ts.unwrap() + chrono::Duration::seconds(65));
        let messages = vec![user, assistant, answer];
        let stats = last_turn_stats(&messages).unwrap();
        assert_eq!(stats.calls, 1);
        assert_eq!(stats.secs, Some(65.0));
        assert_eq!(human_duration(65.0), "1m 05s");
    }

    #[test]
    fn an_unanswered_turn_has_no_footer() {
        let user = Message::user("hi");
        assert!(last_turn_stats(&[user]).is_none());
    }

    #[test]
    fn the_answer_renders_last_and_tool_results_belong_to_their_call() {
        let user = Message::user("build it");
        let mut assistant = Message::user("");
        assistant.role = "assistant".into();
        assistant.tool_calls = vec![ToolCall::new("c1", 0, "shell", r#"{"command":"ls"}"#)];
        let tool = Message::tool_result("c1", "file.txt");
        let mut answer = Message::user("done");
        answer.role = "assistant".into();
        let messages = vec![user, assistant, tool, answer];

        let rows = transcript_rows(&messages, &[]);
        // user, assistant, the call, the answer. The raw role="tool" message
        // does not become a row of its own.
        assert_eq!(rows.len(), 4);
        match &rows[2] {
            TranscriptRow::Call { call, result, card } => {
                assert_eq!(call.id, "c1");
                assert_eq!(result.map(|m| m.content.as_str()), Some("file.txt"));
                assert!(card.is_none());
            }
            other => panic!("expected a tool call row, got {other:?}"),
        }
        assert!(
            matches!(&rows[3], TranscriptRow::Message(m) if m.content == "done"),
            "the final answer must be the last row"
        );
    }

    #[test]
    fn a_live_card_without_a_message_still_renders() {
        let card = ToolCard::new("c9".into(), "shell".into(), "$ ls".into(), false);
        let rows = transcript_rows(&[], std::slice::from_ref(&card));
        assert!(matches!(&rows[0], TranscriptRow::Orphan(c) if c.call_id == "c9"));
    }

    /// Render a real transcript through egui's layout pass (no GPU) and look
    /// at where the text was actually painted. The final answer and the
    /// finished marker must sit below every tool row.
    #[test]
    fn the_answer_is_painted_below_the_tool_rows() {
        fn call(id: &str, command: &str) -> Message {
            let mut m = Message::user("");
            m.role = "assistant".into();
            m.tool_calls = vec![ToolCall::new(
                id,
                0,
                "shell",
                format!(r#"{{"command":"{command}"}}"#),
            )];
            m
        }

        let messages = vec![
            Message::user("build it"),
            call("c1", "echo one"),
            Message::tool_result("c1", "one.txt"),
            call("c2", "echo two"),
            Message::tool_result("c2", "two.txt"),
            {
                let mut m = Message::user("FINAL ANSWER: all done");
                m.role = "assistant".into();
                m.ts = Some(chrono::Utc::now());
                m
            },
        ];

        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 2400.0),
            )),
            ..Default::default()
        };
        let mut cache = egui_commonmark::CommonMarkCache::default();
        let mut images = ImageCache::new();
        let live = LiveTurn::default();
        // First pass primes sizing; the second pass has settled layout.
        let _ = ctx.run(input.clone(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut state = ChatState {
                    messages: &messages,
                    live: &live,
                    steps: &[],
                    cards: &[],
                    busy: false,
                    cache: &mut cache,
                    images: &mut images,
                    notes: &[],
                    logo: None,
                };
                show(ui, &mut state);
            });
        });
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut state = ChatState {
                    messages: &messages,
                    live: &live,
                    steps: &[],
                    cards: &[],
                    busy: false,
                    cache: &mut cache,
                    images: &mut images,
                    notes: &[],
                    logo: None,
                };
                show(ui, &mut state);
            });
        });

        let mut texts: Vec<(String, f32)> = Vec::new();
        fn collect(shape: &egui::Shape, out: &mut Vec<(String, f32)>) {
            match shape {
                egui::Shape::Text(t) => out.push((t.galley.text().to_string(), t.pos.y)),
                egui::Shape::Vec(v) => {
                    for s in v {
                        collect(s, out);
                    }
                }
                _ => {}
            }
        }
        for clipped in &output.shapes {
            collect(&clipped.shape, &mut texts);
        }

        let y_of = |needle: &str| {
            texts
                .iter()
                .find(|(t, _)| t.contains(needle))
                .map(|(_, y)| *y)
                .unwrap_or_else(|| panic!("{needle:?} was not painted: {texts:?}"))
        };
        let answer_y = y_of("FINAL ANSWER");
        let footer_y = y_of("Task finished");
        assert!(
            y_of("$ echo one") < answer_y,
            "first tool row must precede the answer"
        );
        assert!(
            y_of("$ echo two") < answer_y,
            "second tool row must precede the answer"
        );
        assert!(
            footer_y > answer_y,
            "the finished marker must come after the answer, not before it"
        );
    }

    #[test]
    fn extracts_saved_image_paths_from_tool_output() {
        let out = "Screenshot saved to /tmp/aura-chrome/tab1-123.png\n[image saved: /tmp/shot.png (image/png, 4096 bytes)]";
        let paths = extract_saved_image_paths(out);
        assert_eq!(paths, vec!["/tmp/aura-chrome/tab1-123.png", "/tmp/shot.png"]);
    }
}
