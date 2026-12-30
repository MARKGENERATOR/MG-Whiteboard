use crate::{model::P, render::TextLayout};
use egui::*;
use std::{ops::Range, sync::Arc, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditCommand { Continue, Commit, Cancel }

pub fn edit_command(ctx: &Context) -> EditCommand {
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        EditCommand::Cancel
    } else if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Enter)) {
        EditCommand::Commit
    } else {
        EditCommand::Continue
    }
}

const HIT_PADDING: f32 = 1.5;

/// Logical screen bounds of the editable text, including only a 1.5 point
/// pointer slop. The caller may use the adjacent external ring to move objects.
pub fn editor_rect(screen: Pos2, layout: &TextLayout, zoom: f32) -> Rect {
    let scale = zoom.max(0.001);
    Rect::from_min_size(screen, vec2(
        (layout.width * scale).max(1.),
        (layout.height * scale).max(1.),
    )).expand(HIT_PADDING)
}

/// Pointer hit detection on this layer lets the canvas continue processing
/// wheel zoom even while an editable item lies underneath the pointer.
pub fn editor_layer(id: Id) -> LayerId { LayerId::new(Order::Foreground, id.with("area")) }

pub struct InlineResult {
    pub rect: Rect,
    pub changed: bool,
    pub focused: bool,
}

#[derive(Clone, Debug)]
struct Snapshot { text: Arc<str>, anchor: usize, caret: usize }

#[derive(Clone, Debug, Default)]
struct InputState {
    anchor: usize,
    caret: usize,
    vertical_x: Option<f32>,
    dragging: bool,
    last_action: f64,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

impl InputState {
    fn clamp(&mut self, text: &str) {
        let n = text.chars().count();
        self.anchor = self.anchor.min(n);
        self.caret = self.caret.min(n);
    }
    fn selected(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }
    fn go(&mut self, index: usize, extend: bool, preserve_x: bool) {
        self.caret = index;
        if !extend { self.anchor = index; }
        if !preserve_x { self.vertical_x = None; }
    }
    fn snapshot(&self, text: &str) -> Snapshot {
        Snapshot { text: Arc::from(text), anchor: self.anchor, caret: self.caret }
    }
    fn remember(&mut self, text: &str) {
        self.redo.clear();
        // Bound edit-local undo memory; board-level undo is still handled by
        // the parent. Very large pastes cannot duplicate unlimited text.
        if text.len() > 1_000_000 { self.undo.clear(); return; }
        self.undo.push(self.snapshot(text));
        if self.undo.len() > 32 { self.undo.remove(0); }
    }
    fn restore(&mut self, text: &mut String, redo: bool) -> bool {
        let previous = if redo { self.redo.pop() } else { self.undo.pop() };
        if let Some(previous) = previous {
            let current = self.snapshot(text);
            if redo { self.undo.push(current); } else { self.redo.push(current); }
            text.clear();
            text.push_str(&previous.text);
            self.anchor = previous.anchor;
            self.caret = previous.caret;
            self.vertical_x = None;
            self.clamp(text);
            true
        } else { false }
    }
    fn replace(&mut self, text: &mut String, range: Range<usize>, inserted: &str) -> bool {
        let from = byte_index(text, range.start);
        let to = byte_index(text, range.end);
        if from == to && inserted.is_empty() { return false; }
        self.remember(text);
        text.replace_range(from..to, inserted);
        self.go(range.start + inserted.chars().count(), false, false);
        true
    }
    fn insert(&mut self, text: &mut String, inserted: &str) -> bool {
        // Keep newlines platform-neutral. Control keys arrive as separate
        // key events, and should never become invisible control characters.
        let inserted: String = inserted.replace("\r\n", "\n").replace('\r', "\n")
            .chars().filter(|c| !c.is_control() || *c == '\n' || *c == '\t').collect();
        if inserted.is_empty() { return false; }
        self.replace(text, self.selected(), &inserted)
    }
    fn touch(&mut self, time: f64) { self.last_action = time; }
}

fn byte_index(text: &str, index: usize) -> usize {
    text.char_indices().nth(index).map(|(at, _)| at).unwrap_or(text.len())
}

fn word_class(c: char) -> u8 {
    if c.is_whitespace() { 0 } else if c.is_alphanumeric() || c == '_' { 1 } else { 2 }
}

fn word_left(chars: &[char], index: usize) -> usize {
    let mut i = index.min(chars.len());
    while i > 0 && chars[i - 1].is_whitespace() { i -= 1; }
    if i > 0 {
        let class = word_class(chars[i - 1]);
        while i > 0 && word_class(chars[i - 1]) == class { i -= 1; }
    }
    i
}

fn word_right(chars: &[char], index: usize) -> usize {
    let mut i = index.min(chars.len());
    if i < chars.len() {
        let class = word_class(chars[i]);
        while i < chars.len() && word_class(chars[i]) == class { i += 1; }
    }
    while i < chars.len() && chars[i].is_whitespace() { i += 1; }
    i
}

fn nearest_char(layout: &TextLayout, screen: Pos2, zoom: f32, p: Pos2) -> usize {
    layout.hit_test(P::new(
        layout.origin.x + (p.x - screen.x) / zoom.max(0.001),
        layout.origin.y + (p.y - screen.y) / zoom.max(0.001),
    ))
}

fn copy_selection(ctx: &Context, text: &str, state: &InputState) {
    let range = state.selected();
    if !range.is_empty() {
        let a = byte_index(text, range.start);
        let b = byte_index(text, range.end);
        ctx.copy_text(text[a..b].to_string());
    }
}

fn select_word(state: &mut InputState, text: &str, index: usize) {
    let chars: Vec<_> = text.chars().collect();
    if chars.is_empty() { return; }
    // Place a double-click at the nearest actual character, including the
    // last glyph when the clicked caret happens to be its trailing boundary.
    let i = index.min(chars.len() - 1);
    let class = word_class(chars[i]);
    let mut a = i;
    let mut b = i + 1;
    while a > 0 && word_class(chars[a - 1]) == class { a -= 1; }
    while b < chars.len() && word_class(chars[b]) == class { b += 1; }
    state.anchor = a;
    state.caret = b;
    state.vertical_x = None;
}

fn key_event(ctx: &Context, state: &mut InputState, text: &mut String,
             layout: &TextLayout, key: Key, mods: Modifiers,
             clipboard_event: bool) -> bool {
    let cmd = mods.command || mods.ctrl || mods.mac_cmd;
    let extend = mods.shift;
    let range = state.selected();
    let n = text.chars().count();
    let at = state.caret.min(n);
    match key {
        Key::A if cmd => { state.anchor = 0; state.caret = n; state.vertical_x = None; }
        Key::C if cmd && !clipboard_event => copy_selection(ctx, text, state),
        Key::X if cmd && !clipboard_event => {
            copy_selection(ctx, text, state);
            return state.replace(text, range, "");
        }
        Key::Z if cmd => return state.restore(text, mods.shift),
        Key::Y if cmd => return state.restore(text, true),
        Key::ArrowLeft => {
            let next = if !extend && !range.is_empty() { range.start }
                else if cmd { word_left(&text.chars().collect::<Vec<_>>(), at) }
                else { at.saturating_sub(1) };
            state.go(next, extend, false);
        }
        Key::ArrowRight => {
            let next = if !extend && !range.is_empty() { range.end }
                else if cmd { word_right(&text.chars().collect::<Vec<_>>(), at) }
                else { (at + 1).min(n) };
            state.go(next, extend, false);
        }
        Key::ArrowUp | Key::ArrowDown => {
            let caret = layout.caret(at);
            let x = state.vertical_x.unwrap_or(caret.position.x);
            state.vertical_x = Some(x);
            let line = if key == Key::ArrowUp { caret.line.saturating_sub(1) }
                else { (caret.line + 1).min(layout.lines.len().saturating_sub(1)) };
            if let Some(line) = layout.lines.get(line) {
                let target = layout.hit_test(P::new(layout.origin.x + x,
                    layout.origin.y + line.y + layout.line_height * 0.5));
                state.go(target, extend, true);
            }
        }
        Key::Home | Key::End => {
            let next = if cmd {
                if key == Key::Home { 0 } else { n }
            } else if let Some(line) = layout.lines.get(layout.caret(at).line) {
                if key == Key::Home { line.start } else { line.end }
            } else { at };
            state.go(next, extend, false);
        }
        Key::Backspace => {
            let from = if cmd { word_left(&text.chars().collect::<Vec<_>>(), at) }
                else { at.saturating_sub(1) };
            return state.replace(text, if range.is_empty() { from..at } else { range }, "");
        }
        Key::Delete => {
            let to = if cmd { word_right(&text.chars().collect::<Vec<_>>(), at) }
                else { (at + 1).min(n) };
            return state.replace(text, if range.is_empty() { at..to } else { range }, "");
        }
        Key::Enter if !cmd => return state.insert(text, "\n"),
        // Escape / Ctrl+Enter are reserved for the parent commit/cancel logic.
        _ => {}
    }
    false
}

fn paint_overlay(ctx: &Context, id: Id, clip: Rect, state: &InputState,
                 layout: &TextLayout, screen: Pos2, zoom: f32, color: Color32) {
    let painter = ctx.layer_painter(editor_layer(id)).with_clip_rect(clip);
    let scale = zoom.max(0.001);
    let selected = state.selected();
    if !selected.is_empty() {
        // Text is rendered by the board exactly once; translucent selection
        // highlights lie over it. The only emitted shapes are rectangles and
        // the caret segment, never an egui galley or any visible glyph.
        let highlight = Color32::from_rgba_unmultiplied(66, 132, 255, 83);
        for line in &layout.lines {
            let a = selected.start.max(line.start);
            let b = selected.end.min(line.end);
            let includes_newline = selected.start <= line.end && selected.end > line.end
                && line.end + 1 < layout.carets.len();
            if a < b || includes_newline {
                let x0 = layout.caret(a.min(line.end)).position.x;
                let mut x1 = layout.caret(b.max(line.start)).position.x;
                if includes_newline {
                    x1 = x1.max(line.width) + layout.line_height * 0.28;
                }
                let rect = Rect::from_min_max(
                    screen + vec2(x0.min(x1) * scale, line.y * scale),
                    screen + vec2(x0.max(x1) * scale, (line.y + layout.line_height) * scale),
                );
                if rect.is_positive() && rect.intersects(clip) {
                    painter.rect_filled(rect, 0., highlight);
                }
            }
        }
    }
    let caret = layout.caret(state.caret);
    let a = screen + vec2(caret.position.x * scale, caret.position.y * scale);
    let b = a + vec2(0., (caret.height * scale).max(1.));
    let elapsed = ctx.input(|i| i.time) - state.last_action;
    // Keep a responsive caret visible while entering text, then blink.
    let visible = state.dragging || elapsed < 0.65 || (elapsed % 1.1) < 0.65;
    if visible { painter.line_segment([a, b], Stroke::new(1.3, color)); }
    ctx.request_repaint_after(Duration::from_millis(if visible { 500 } else { 300 }));
}

/// Transparent input surface backed by the same ab_glyph layout used by the
/// renderer. Never lays out or rasterizes glyphs in egui, regardless of zoom.
/// `relayout` is called only after a text mutation, so caret/selection remain
/// in exact renderer coordinates when editing and wheel zooming.
#[allow(clippy::too_many_arguments)]
pub fn inline_editor(
    ctx: &Context, id: Id, screen: Pos2, clip: Rect, text: &mut String,
    mut layout: TextLayout, zoom: f32, color: Color32, request_focus: bool,
    click: Option<Pos2>, mut relayout: impl FnMut(&str) -> TextLayout,
) -> InlineResult {
    let state_id = id.with("input-state");
    let mut state = ctx.data_mut(|d| d.get_temp::<InputState>(state_id)).unwrap_or_else(|| {
        let n = text.chars().count();
        InputState { anchor: n, caret: n, ..Default::default() }
    });
    state.clamp(text);
    let time = ctx.input(|i| i.time);
    let full_rect = editor_rect(screen, &layout, zoom);
    let visible = full_rect.intersect(clip);
    let interaction = if visible.is_positive() { visible }
        else { Rect::from_min_size(clip.min, vec2(0.1, 0.1)) };
    let mut focused = false;
    let mut pointer_action = false;
    Area::new(id.with("area")).fixed_pos(interaction.min).constrain(false)
        .order(Order::Foreground).movable(false).show(ctx, |ui| {
            ui.set_clip_rect(clip);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let response = ui.allocate_response(interaction.size(), Sense::click_and_drag());
            if request_focus {
                response.request_focus();
                if let Some(p) = click {
                    // New editing session (or explicit re-entry): forget
                    // previous item-local history, and target the real glyph.
                    let at = nearest_char(&layout, screen, zoom, p);
                    state = InputState { anchor: at, caret: at, last_action: time,
                        dragging: ctx.input(|i| i.pointer.primary_down()), ..Default::default() };
                }
            }
            let pointer = ctx.input(|i| (
                i.pointer.interact_pos(), i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.primary_down(), i.modifiers.shift,
            ));
            if visible.is_positive() && response.hovered() {
                ctx.set_cursor_icon(CursorIcon::Text);
            }
            if visible.is_positive() && pointer.1 && (response.hovered()
                || response.is_pointer_button_down_on()) {
                if let Some(p) = pointer.0 {
                    let at = nearest_char(&layout, screen, zoom, p);
                    state.go(at, pointer.3, false);
                    state.dragging = true;
                    response.request_focus();
                    pointer_action = true;
                }
            }
            if state.dragging {
                if let Some(p) = pointer.0 {
                    state.go(nearest_char(&layout, screen, zoom, p), true, false);
                    pointer_action = true;
                }
                if !pointer.2 { state.dragging = false; }
            }
            if response.double_clicked() {
                if let Some(p) = pointer.0 {
                    select_word(&mut state, text, nearest_char(&layout, screen, zoom, p));
                    pointer_action = true;
                }
            }
            focused = request_focus || response.has_focus();
        });
    let mut changed = false;
    if pointer_action { state.touch(time); }
    if focused {
        // Only the active focused editor consumes these existing egui input
        // events. Using the native event/clipboard bridge avoids OS hooks.
        let events = ctx.input(|i| i.events.clone());
        let has_copy = events.iter().any(|e| matches!(e, Event::Copy));
        let has_cut = events.iter().any(|e| matches!(e, Event::Cut));
        let has_enter = events.iter().any(|e| matches!(e, Event::Key { key: Key::Enter, pressed: true, .. }));
        for event in events {
            let mutated = match event {
                Event::Text(s) if !(has_enter && (s == "\n" || s == "\r")) => state.insert(text, &s),
                Event::Paste(s) => state.insert(text, &s),
                Event::Ime(ImeEvent::Commit(s)) => state.insert(text, &s),
                Event::Copy => { copy_selection(ctx, text, &state); false }
                Event::Cut => {
                    copy_selection(ctx, text, &state);
                    state.replace(text, state.selected(), "")
                }
                Event::Key { key, pressed: true, modifiers, .. } => {
                    state.touch(time);
                    key_event(ctx, &mut state, text, &layout, key, modifiers,
                        (key == Key::C && has_copy) || (key == Key::X && has_cut))
                }
                _ => false,
            };
            if mutated {
                changed = true;
                state.touch(time);
                layout = relayout(text);
                state.clamp(text);
            }
        }
        // Keep the native IME candidate window anchored to the same caret.
        let caret = layout.caret(state.caret);
        let top = screen + vec2(caret.position.x * zoom, caret.position.y * zoom);
        let ime_cursor = Rect::from_min_size(top, vec2(1., (caret.height * zoom).max(1.)));
        ctx.output_mut(|o| {
            o.mutable_text_under_cursor = true;
            o.ime = Some(egui::output::IMEOutput {
                rect: editor_rect(screen, &layout, zoom).intersect(clip),
                cursor_rect: ime_cursor,
            });
        });
        paint_overlay(ctx, id, clip, &state, &layout, screen, zoom, color);
    } else {
        state.dragging = false;
    }
    if changed || pointer_action { ctx.request_repaint(); }
    ctx.data_mut(|d| d.insert_temp(state_id, state));
    InlineResult { rect: editor_rect(screen, &layout, zoom).intersect(clip), changed, focused }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{model::Item, render::Renderer};

    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
    }
    fn pointer(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }
    fn shape_has_text(s: &Shape) -> bool {
        match s {
            Shape::Text(_) => true,
            Shape::Vec(shapes) => shapes.iter().any(shape_has_text),
            _ => false,
        }
    }

    struct Harness {
        ctx: Context, renderer: Renderer, item: Item,
        id: Id, screen: Rect, origin: Pos2, zoom: f32, rect: Rect, focused: bool,
    }

    impl Harness {
        fn new(text: &str) -> Self {
            Self {
                ctx: Context::default(), renderer: Renderer::new(),
                item: Item { kind: "Text".into(), text: text.into(), size: 28., font: "DejaVu Sans".into(), ..Default::default() },
                id: Id::new("test-inline"), screen: Rect::from_min_size(Pos2::ZERO, vec2(900., 700.)),
                origin: pos2(240., 180.), zoom: 1., rect: Rect::NOTHING, focused: false,
            }
        }
        fn run(&mut self, events: Vec<Event>, focus: bool, click: Option<Pos2>) -> FullOutput {
            let mut template = self.item.clone();
            let layout = self.renderer.text_layout(&template);
            let ctx = self.ctx.clone();
            let screen = self.screen;
            let id = self.id;
            let zoom = self.zoom;
            let origin = self.origin;
            ctx.run(RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ctx| {
                let r = inline_editor(ctx, id, origin, screen, &mut self.item.text, layout.clone(),
                    zoom, Color32::BLACK, focus, click, |s| {
                        template.text.clear(); template.text.push_str(s);
                        self.renderer.text_layout(&template)
                    });
                self.rect = r.rect;
                self.focused = r.focused;
            })
        }
        fn caret_pos(&mut self, index: usize) -> Pos2 {
            let caret = self.renderer.text_layout(&self.item).caret(index);
            self.origin + vec2(caret.position.x * self.zoom,
                (caret.position.y + caret.height * 0.5) * self.zoom)
        }
    }

    #[test]
    fn inline_editor_actual_focus_typing_newline_reedit_and_transparent_layout() {
        let mut h = Harness::new("");
        let o = h.origin;
        let out = h.run(vec![], true, Some(o));
        assert!(out.shapes.iter().all(|shape| !shape_has_text(&shape.shape)));
        for events in [
            vec![Event::Text("Привет".into())],
            vec![key(Key::Enter, Modifiers::NONE)],
            vec![Event::Text("мир".into())],
        ] {
            let out = h.run(events, false, None);
            assert!(out.shapes.iter().all(|shape| !shape_has_text(&shape.shape)));
        }
        assert_eq!(h.item.text, "Привет\nмир");
        assert!(h.focused);
        assert!(h.rect.min.distance(o) <= HIT_PADDING * 2.);
        assert!(h.rect.width() < 200. && h.rect.height() < 100., "unexpected popup-sized rect {:?}", h.rect);
        h.run(vec![], true, Some(o));
        h.run(vec![Event::Text("!".into())], false, None);
        assert!(h.item.text.starts_with('!'), "{}", h.item.text);
    }

    #[test]
    fn inline_renderer_coordinates_selection_survive_wheel_zoom() {
        let mut h = Harness::new("alpha\nbeta");
        let start = h.caret_pos(2);
        h.run(vec![], true, Some(start));
        for zoom in [0.5, 1.5, 4., 10., 0.8, 1.] {
            h.zoom = zoom;
            // These ordinary wheel events must not change input or invoke
            // a scaled font atlas; only the geometry transforms.
            let out = h.run(vec![Event::MouseWheel { unit: MouseWheelUnit::Line,
                delta: vec2(0., 1.), modifiers: Modifiers::NONE }], false, None);
            assert!(out.shapes.iter().all(|s| !shape_has_text(&s.shape)));
            let layout = h.renderer.text_layout(&h.item);
            let expected = editor_rect(h.origin, &layout, zoom).intersect(h.screen);
            assert_eq!(h.rect, expected);
            assert_eq!(h.item.text, "alpha\nbeta");
            let state = h.ctx.data(|d| d.get_temp::<InputState>(h.id.with("input-state"))).unwrap();
            assert_eq!(state.caret, 2);
        }
        // Pointer down + drag uses the real renderer caret coordinates.
        let a = h.caret_pos(2);
        let b = h.caret_pos(4);
        h.run(vec![Event::PointerMoved(a)], false, None);
        h.run(vec![pointer(a, true)], false, None);
        h.run(vec![Event::PointerMoved(b)], false, None);
        h.run(vec![pointer(b, false)], false, None);
        let state = h.ctx.data(|d| d.get_temp::<InputState>(h.id.with("input-state"))).unwrap();
        assert_eq!(state.selected(), 2..4);
        h.run(vec![Event::Text("!".into())], false, None);
        assert_eq!(h.item.text, "al!a\nbeta");
        let cmd = Modifiers { ctrl: true, command: true, ..Default::default() };
        h.run(vec![key(Key::A, cmd), Event::Paste("one\r\ntwo".into())], false, None);
        assert_eq!(h.item.text, "one\ntwo");
        h.run(vec![key(Key::Home, Modifiers::NONE), key(Key::ArrowUp, Modifiers::NONE)], false, None);
        h.run(vec![Event::Text(">".into())], false, None);
        assert_eq!(h.item.text, ">one\ntwo");
    }

    #[test]
    fn inline_keyboard_commands_do_not_treat_plain_enter_as_commit() {
        let ctx = Context::default();
        let mut action = EditCommand::Continue;
        for (key_code, mods, want) in [
            (Key::Enter, Modifiers::NONE, EditCommand::Continue),
            (Key::Enter, Modifiers { ctrl: true, command: true, ..Default::default() }, EditCommand::Commit),
            (Key::Escape, Modifiers::NONE, EditCommand::Cancel),
        ] {
            let _ = ctx.run(RawInput { modifiers: mods, events: vec![key(key_code, mods)], ..Default::default() },
                |ctx| { action = edit_command(ctx); });
            assert_eq!(action, want);
            let _ = ctx.run(RawInput { events: vec![Event::Key { key: key_code,
                physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }],
                ..Default::default() }, |_| {});
        }
    }
}
