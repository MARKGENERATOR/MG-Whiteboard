use egui::*;
use crate::ui::{card_for, palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorResult { Pending, Apply(Color32), Cancel }

#[derive(Clone, Copy, Debug)]
struct Hsv { h: f32, s: f32, v: f32 }

impl Hsv {
    fn from_rgb(rgb: [u8; 3], remembered_hue: f32) -> Self {
        let [r, g, b] = rgb.map(|n| n as f32 / 255.0);
        let hi = r.max(g).max(b);
        let lo = r.min(g).min(b);
        let d = hi - lo;
        let h = if d <= f32::EPSILON { remembered_hue }
        else if hi == r { ((g - b) / d).rem_euclid(6.0) / 6.0 }
        else if hi == g { ((b - r) / d + 2.0) / 6.0 }
        else { ((r - g) / d + 4.0) / 6.0 };
        Self { h: h.rem_euclid(1.0), s: if hi == 0.0 { 0.0 } else { d / hi }, v: hi }
    }

    fn rgb(self) -> [u8; 3] {
        let h = self.h.rem_euclid(1.0) * 6.0;
        let s = self.s.clamp(0.0, 1.0);
        let v = self.v.clamp(0.0, 1.0);
        let c = v * s;
        let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
        let m = v - c;
        let a = match h.floor() as i32 {
            0 => [c, x, 0.0], 1 => [x, c, 0.0], 2 => [0.0, c, x],
            3 => [0.0, x, c], 4 => [x, 0.0, c], _ => [c, 0.0, x],
        };
        a.map(|n| ((n + m) * 255.0).round().clamp(0.0, 255.0) as u8)
    }

    fn color(self) -> Color32 {
        let [r, g, b] = self.rgb();
        Color32::from_rgb(r, g, b)
    }
}

fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim();
    let s = s.strip_prefix('#').unwrap_or(s);
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

fn parse_rgb(fields: &[String; 3]) -> Option<[u8; 3]> {
    Some([fields[0].trim().parse().ok()?, fields[1].trim().parse().ok()?, fields[2].trim().parse().ok()?])
}

// Keep the palette within the drawing workspace and clear of the fixed top bar.
fn palette_workspace(screen: Rect) -> Rect {
    let mut workspace = screen.shrink(8.);
    if screen.height() >= 400. { workspace.min.y += 64.; }
    workspace
}

fn bounded_position(position: Pos2, size: Vec2, workspace: Rect) -> Pos2 {
    let limit = (workspace.max - size).max(workspace.min);
    pos2(position.x.clamp(workspace.min.x, limit.x),
         position.y.clamp(workspace.min.y, limit.y))
}

pub struct ColorDialog {
    position: Option<Pos2>,
    measured_size: Option<Vec2>,
    #[cfg(test)]
    header_rect: Rect,
    #[cfg(test)]
    rendered_rect: Rect,
    hsv: Hsv,
    rgb: [String; 3],
    hex: String,
    message: Option<String>,
    #[cfg(windows)]
    picker: Option<screen_pick::Picker>,
}

impl ColorDialog {
    pub fn new(color: Color32) -> Self {
        let [r, g, b, _] = color.to_srgba_unmultiplied();
        Self {
            position: None,
            measured_size: None,
            #[cfg(test)]
            header_rect: Rect::NOTHING,
            #[cfg(test)]
            rendered_rect: Rect::NOTHING,
            hsv: Hsv::from_rgb([r, g, b], 0.0),
            rgb: [r.to_string(), g.to_string(), b.to_string()],
            hex: hex([r, g, b]),
            message: None,
            #[cfg(windows)]
            picker: None,
        }
    }

    fn sync_hsv(&mut self) {
        let rgb = self.hsv.rgb();
        self.rgb = rgb.map(|n| n.to_string());
        self.hex = hex(rgb);
        self.message = None;
    }

    fn from_rgb_field(&mut self) -> bool {
        if let Some(rgb) = parse_rgb(&self.rgb) {
            self.hsv = Hsv::from_rgb(rgb, self.hsv.h);
            self.hex = hex(rgb);
            self.message = None;
            true
        } else { false }
    }

    fn from_hex_field(&mut self) -> bool {
        if let Some(rgb) = parse_hex(&self.hex) {
            self.hsv = Hsv::from_rgb(rgb, self.hsv.h);
            self.rgb = rgb.map(|n| n.to_string());
            self.message = None;
            true
        } else { false }
    }

    fn valid(&self) -> bool {
        let rgb = self.hsv.rgb();
        parse_rgb(&self.rgb) == Some(rgb) && parse_hex(&self.hex) == Some(rgb)
    }

    #[cfg(windows)]
    fn poll_picker(&mut self, ctx: &Context) -> bool {
        if self.picker.is_none() { return false; }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.picker = None;
            self.message = None;
            return false;
        }
        let outcome = self.picker.as_ref().and_then(|p| p.poll());
        if let Some(outcome) = outcome {
            self.picker = None;
            match outcome {
                screen_pick::Outcome::Color(rgb) => {
                    self.hsv = Hsv::from_rgb(rgb, self.hsv.h);
                    self.sync_hsv();
                }
                screen_pick::Outcome::Cancelled => { self.message = None; }
                screen_pick::Outcome::Failed => {
                    self.message = Some("Не удалось считать цвет этого пикселя. Попробуйте ещё раз.".into());
                }
            }
            false
        } else {
            ctx.set_cursor_icon(CursorIcon::Crosshair);
            Area::new(Id::new("screen-pick-instruction")).order(Order::Foreground)
                .anchor(Align2::CENTER_TOP, vec2(0.0, 75.0)).movable(false).show(ctx, |ui| {
                    card_for(ctx).inner_margin(Margin::symmetric(16., 12.)).show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("Пипетка").size(16.).strong());
                            ui.label("Щёлкните по нужному цвету на экране");
                            ui.label(RichText::new("Esc — отмена").color(palette(ctx).soft));
                        });
                    });
                });
            true
        }
    }

    pub fn show(&mut self, ctx: &Context) -> ColorResult {
        #[cfg(windows)]
        {
            let was_picking = self.picker.is_some();
            if self.poll_picker(ctx) { return ColorResult::Pending; }
            // Escape while pipette is armed cancels pipette, not the dialog.
            if was_picking && ctx.input(|i| i.key_pressed(Key::Escape)) {
                return ColorResult::Pending;
            }
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) { return ColorResult::Cancel; }

        let theme = palette(ctx);
        let workspace = palette_workspace(ctx.screen_rect());
        // Leave room for every input and both actions, even at the minimum window size.
        let side = (workspace.height() - 310.).clamp(110., 252.)
            .min((workspace.width() - 50.).max(110.));
        let width = side.max(248.);
        let estimated = vec2(width + 28., side + 290.);
        let size = self.measured_size.unwrap_or(estimated);
        let first_frame = self.position.is_none();
        let current = bounded_position(
            self.position.unwrap_or_else(|| workspace.center() - estimated / 2.),
            size, workspace);
        let mut drag_delta = Vec2::ZERO;
        let mut result = ColorResult::Pending;
        let area = Area::new(Id::new("custom-color-palette"))
            .order(Order::Foreground).fixed_pos(current).movable(false)
            .show(ctx, |ui| {
                card_for(ctx).inner_margin(Margin::same(14.)).show(ui, |ui| {
                ui.set_min_width(width);
                ui.set_max_width(width);
                ui.spacing_mut().item_spacing = vec2(7., 6.);
                let (header, drag) = ui.allocate_exact_size(vec2(width, 30.), Sense::drag());
                #[cfg(test)]
                { self.header_rect = header; }
                if drag.hovered() || drag.dragged() {
                    ui.painter().rect_filled(header, 8., theme.control);
                    ctx.set_cursor_icon(if drag.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
                }
                // A discreet grip and the complete title form one drag handle.
                let grip = pos2(header.left() + 11., header.center().y);
                for dy in [-5., 0., 5.] {
                    ui.painter().line_segment([grip + vec2(-3., dy), grip + vec2(3., dy)],
                        Stroke::new(1.3, theme.soft));
                }
                ui.painter().text(header.center(), Align2::CENTER_CENTER, "Выбрать цвет",
                    FontId::proportional(18.), theme.ink);
                if drag.dragged() { drag_delta = drag.drag_delta(); }
                drag.on_hover_text("Перетащить палитру");
                ui.vertical_centered(|ui| {
                    if saturation_square(ui, &mut self.hsv, side) { self.sync_hsv(); }
                    if hue_bar(ui, &mut self.hsv, side) { self.sync_hsv(); }
                });

                let gap = ui.spacing().item_spacing.x;
                let field_width = (width - gap * 2.) / 3.;
                ui.horizontal(|ui| {
                    for (i, name) in ["R", "G", "B"].into_iter().enumerate() {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(name).size(12.).color(theme.soft));
                            let response = ui.add_sized([field_width, 34.], TextEdit::singleline(&mut self.rgb[i])
                                .desired_width(field_width).horizontal_align(Align::Center)
                                .vertical_align(Align::Center).font(FontId::proportional(15.)));
                            if response.changed() { self.from_rgb_field(); }
                            if response.lost_focus() && parse_rgb(&self.rgb).is_some() { self.sync_hsv(); }
                        });
                    }
                });
                ui.horizontal(|ui| {
                    // Balanced HEX editor and an opaque swatch of the selected value.
                    let preview_width = 66.;
                    let hex_width = width - preview_width - gap;
                    ui.vertical(|ui| {
                        ui.label(RichText::new("HEX").size(12.).color(theme.soft));
                        let response = ui.add_sized([hex_width, 34.], TextEdit::singleline(&mut self.hex)
                            .desired_width(hex_width).horizontal_align(Align::Center)
                            .vertical_align(Align::Center).font(FontId::monospace(15.)));
                        if response.changed() { self.from_hex_field(); }
                        if response.lost_focus() && parse_hex(&self.hex).is_some() { self.sync_hsv(); }
                    });
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Цвет").size(12.).color(theme.soft));
                        let (r, _) = ui.allocate_exact_size(vec2(preview_width, 34.), Sense::hover());
                        ui.painter().rect_filled(r, 8., self.hsv.color());
                        ui.painter().rect_stroke(r, 8., Stroke::new(1., theme.outline));
                    });
                });

                #[cfg(windows)]
                if ui.add_sized([width, 34.], Button::new("Пипетка · цвет с экрана").rounding(8.)).clicked() {
                    self.message = None;
                    match screen_pick::Picker::start(ctx.clone()) {
                        Ok(p) => self.picker = Some(p),
                        Err(_) => self.message = Some("Не удалось включить пипетку.".into()),
                    }
                }

                #[cfg(not(windows))]
                {
                    ui.add_enabled(false, Button::new("Пипетка · цвет с экрана"))
                        .on_disabled_hover_text("Доступна в версии для Windows");
                }

                if !self.valid() {
                    ui.label(RichText::new("RGB: 0–255. HEX: 6 цифр (например #3399FF).")
                        .size(12.).color(theme.soft));
                } else if let Some(msg) = &self.message {
                    ui.label(RichText::new(msg).size(12.).color(theme.soft));
                }
                ui.horizontal(|ui| {
                    let button_w = (width - gap) / 2.;
                    if ui.add_sized([button_w, 38.], Button::new("Отмена").rounding(9.)).clicked() {
                        result = ColorResult::Cancel;
                    }
                    if ui.add_enabled_ui(self.valid(), |ui| {
                        ui.add_sized([button_w, 38.],
                            Button::new(RichText::new("Применить").strong().color(Color32::WHITE))
                                .fill(crate::ui::BLUE).rounding(9.))
                    }).inner.clicked() {
                        result = ColorResult::Apply(self.hsv.color());
                    }
                });
                });
            });
        // Recalculate using the real rendered dimensions (and again after a
        // viewport resize or a validation message changes the card height).
        let actual_rect = area.response.rect;
        #[cfg(test)]
        { self.rendered_rect = actual_rect; }
        let actual_size = actual_rect.size();
        if actual_size.x.is_finite() && actual_size.y.is_finite()
            && actual_size.x > 0. && actual_size.y > 0. {
            let desired = if first_frame { workspace.center() - actual_size / 2. }
                else { current + drag_delta };
            self.measured_size = Some(actual_size);
            let next = bounded_position(desired, actual_size, workspace);
            if next.distance(current) > 0.1 { ctx.request_repaint(); }
            self.position = Some(next);
        }
        result
    }
}

fn saturation_square(ui: &mut Ui, hsv: &mut Hsv, side: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click_and_drag());
    let p = ui.painter();
    // Interpolate a tessellated HSV square. A two-triangle quad is visibly
    // inaccurate because saturation and value multiply rather than add.
    const N: u32 = 24;
    let mut mesh = Mesh::default();
    for y in 0..=N {
        for x in 0..=N {
            let s = x as f32 / N as f32;
            let v = 1. - y as f32 / N as f32;
            let pos = rect.min + vec2(s * side, (1. - v) * side);
            mesh.colored_vertex(pos, Hsv { h: hsv.h, s, v }.color());
        }
    }
    for y in 0..N {
        for x in 0..N {
            let a = y * (N + 1) + x;
            let b = a + 1;
            let c = a + N + 1;
            let d = c + 1;
            mesh.add_triangle(a, b, c);
            mesh.add_triangle(b, d, c);
        }
    }
    p.add(Shape::mesh(mesh));
    p.rect_stroke(rect, 0., Stroke::new(1., palette(ui.ctx()).outline));
    let changed = if response.clicked() || response.dragged() || response.is_pointer_button_down_on() {
        if let Some(pos) = response.interact_pointer_pos() {
            hsv.s = ((pos.x - rect.left()) / side).clamp(0., 1.);
            hsv.v = (1. - (pos.y - rect.top()) / side).clamp(0., 1.);
            true
        } else { false }
    } else { false };
    let center = rect.min + vec2(hsv.s * side, (1. - hsv.v) * side);
    p.circle_stroke(center, 6.0, Stroke::new(2.0, Color32::BLACK));
    p.circle_stroke(center, 4.5, Stroke::new(1.7, Color32::WHITE));
    changed
}

fn hue_bar(ui: &mut Ui, hsv: &mut Hsv, width: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 22.), Sense::click_and_drag());
    let p = ui.painter();
    let mut mesh = Mesh::default();
    for x in 0..=6u32 {
        let h = x as f32 / 6.;
        let color = Hsv { h, s: 1., v: 1. }.color();
        let px = rect.left() + h * width;
        mesh.colored_vertex(pos2(px, rect.top()), color);
        mesh.colored_vertex(pos2(px, rect.bottom()), color);
    }
    for x in 0..6u32 {
        let a = x * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 2, a + 3);
    }
    p.add(Shape::mesh(mesh));
    p.rect_stroke(rect, 0., Stroke::new(1., palette(ui.ctx()).outline));
    let changed = if response.clicked() || response.dragged() || response.is_pointer_button_down_on() {
        if let Some(pos) = response.interact_pointer_pos() {
            hsv.h = ((pos.x - rect.left()) / width).clamp(0., 1.);
            true
        } else { false }
    } else { false };
    let x = rect.left() + hsv.h * width;
    let indicator = Rect::from_center_size(pos2(x, rect.center().y), vec2(7., rect.height() + 4.));
    p.rect_stroke(indicator, 2., Stroke::new(2., Color32::BLACK));
    p.rect_stroke(indicator.shrink(1.), 2., Stroke::new(1.4, Color32::WHITE));
    changed
}

#[cfg(windows)]
mod screen_pick {
    use std::{ffi::c_void, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc}, time::Duration};

    type Hdc = *mut c_void;
    #[repr(C)]
    struct Point { x: i32, y: i32 }

    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(vkey: i32) -> i16;
        fn GetCursorPos(point: *mut Point) -> i32;
        fn GetDC(window: *mut c_void) -> Hdc;
        fn ReleaseDC(window: *mut c_void, dc: Hdc) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn GetPixel(dc: Hdc, x: i32, y: i32) -> u32;
    }

    pub enum Outcome { Color([u8; 3]), Cancelled, Failed }

    pub struct Picker {
        stopped: Arc<AtomicBool>,
        outcome: mpsc::Receiver<Outcome>,
    }

    impl Picker {
        pub fn start(ctx: egui::Context) -> std::io::Result<Self> {
            let (tx, outcome) = mpsc::channel();
            let stopped = Arc::new(AtomicBool::new(false));
            let cancellation = stopped.clone();
            std::thread::Builder::new().name("whiteboard-pipette".into()).spawn(move || {
                // Wait out the button that enabled the picker, then select the
                // next deliberate press. No pixel is read during polling.
                let mut released = false;
                let result = loop {
                    if cancellation.load(Ordering::Relaxed) { return; }
                    let escape = unsafe { GetAsyncKeyState(0x1B) } < 0;
                    if escape { break Outcome::Cancelled; }
                    let left_down = unsafe { GetAsyncKeyState(0x01) } < 0;
                    if !left_down { released = true; }
                    else if released {
                        if cancellation.load(Ordering::Relaxed) { return; }
                        // Exactly one screen pixel, acquired only after a user click.
                        break sample().map(Outcome::Color).unwrap_or(Outcome::Failed);
                    }
                    std::thread::sleep(Duration::from_millis(4));
                };
                if cancellation.load(Ordering::Relaxed) { return; }
                let _ = tx.send(result);
                ctx.request_repaint();
            })?;
            Ok(Self { stopped, outcome })
        }

        pub fn poll(&self) -> Option<Outcome> {
            match self.outcome.try_recv() {
                Ok(outcome) => Some(outcome),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => Some(Outcome::Failed),
            }
        }
    }

    impl Drop for Picker {
        fn drop(&mut self) { self.stopped.store(true, Ordering::Relaxed); }
    }

    fn sample() -> Option<[u8; 3]> {
        unsafe {
            let mut position = Point { x: 0, y: 0 };
            if GetCursorPos(&mut position) == 0 { return None; }
            let dc = GetDC(std::ptr::null_mut());
            if dc.is_null() { return None; }
            let color = GetPixel(dc, position.x, position.y);
            let _ = ReleaseDC(std::ptr::null_mut(), dc);
            if color == 0xFFFF_FFFF { return None; }
            // Windows COLORREF is 0x00BBGGRR.
            Some([color as u8, (color >> 8) as u8, (color >> 16) as u8])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_primaries_and_rgb_round_trip() {
        assert_eq!(Hsv { h: 0., s: 1., v: 1. }.rgb(), [255, 0, 0]);
        assert_eq!(Hsv { h: 1./3., s: 1., v: 1. }.rgb(), [0, 255, 0]);
        assert_eq!(Hsv { h: 2./3., s: 1., v: 1. }.rgb(), [0, 0, 255]);
        for r in (0..=255).step_by(17) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(17) {
                    let rgb = [r, g, b];
                    assert_eq!(Hsv::from_rgb(rgb, 0.37).rgb(), rgb);
                }
            }
        }
    }

    #[test]
    fn hex_rgb_fields_synchronize_and_reject_invalid() {
        let mut d = ColorDialog::new(Color32::from_rgb(10, 32, 255));
        assert_eq!(d.hex, "#0A20FF");
        d.hex = "aa22bC".into();
        assert!(d.from_hex_field());
        assert_eq!(d.rgb, ["170", "34", "188"].map(str::to_owned));
        assert!(d.valid());
        d.rgb[0] = "255".into();
        assert!(d.from_rgb_field());
        assert_eq!(d.hex, "#FF22BC");
        d.rgb[1] = "256".into();
        assert!(!d.from_rgb_field());
        assert!(!d.valid());
        d.rgb[1] = "0".into();
        assert!(d.from_rgb_field());
        assert!(d.valid());
        for s in ["#123", "#GGGGGG", "#01020304", "⑥a00ff"] {
            assert_eq!(parse_hex(s), None);
        }
        d.hsv = Hsv { h: 0.5, s: 1., v: 1. };
        d.sync_hsv();
        assert_eq!(d.hex, "#00FFFF");
        assert!(d.valid());
    }

    #[test]
    fn grayscale_preserves_hue() {
        let hsv = Hsv::from_rgb([120, 120, 120], 0.8);
        assert_eq!(hsv.h, 0.8);
        assert_eq!(hsv.rgb(), [120, 120, 120]);
    }

    fn palette_frame(ctx: &Context, dialog: &mut ColorDialog, screen: Rect, events: Vec<Event>) {
        let _ = ctx.run(RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ctx| {
            assert_eq!(dialog.show(ctx), ColorResult::Pending);
        });
    }

    fn click_event(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    #[test]
    fn palette_header_drag_moves_actual_card_and_stays_inside_workspace() {
        let ctx = Context::default();
        crate::ui::init_style(&ctx);
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1000., 820.));
        let mut dialog = ColorDialog::new(Color32::from_rgb(33, 66, 99));
        for _ in 0..3 { palette_frame(&ctx, &mut dialog, screen, vec![]); }
        let initial = dialog.rendered_rect;
        assert!(initial.is_positive(), "{initial:?}");
        let point = dialog.header_rect.center();
        palette_frame(&ctx, &mut dialog, screen, vec![Event::PointerMoved(point)]);
        palette_frame(&ctx, &mut dialog, screen, vec![click_event(point, true)]);
        let dest = point + vec2(115., 35.);
        palette_frame(&ctx, &mut dialog, screen, vec![Event::PointerMoved(dest)]);
        palette_frame(&ctx, &mut dialog, screen, vec![click_event(dest, false)]);
        palette_frame(&ctx, &mut dialog, screen, vec![]);
        assert!(dialog.rendered_rect.min.x > initial.min.x + 55.,
            "the widget must move, not only the model: {initial:?} -> {:?}", dialog.rendered_rect);
        let moved = dialog.rendered_rect;
        assert_eq!(dialog.hex, "#214263");

        // Theme change must not recenter the card.
        crate::ui::set_theme(&ctx, true);
        palette_frame(&ctx, &mut dialog, screen, vec![]);
        assert!(dialog.rendered_rect.min.distance(moved.min) <= 2.);

        // Grab the actual header again and drag it beyond the workspace edge.
        let point = dialog.header_rect.center();
        palette_frame(&ctx, &mut dialog, screen, vec![Event::PointerMoved(point)]);
        palette_frame(&ctx, &mut dialog, screen, vec![click_event(point, true)]);
        let edge = screen.min + vec2(1., 1.);
        palette_frame(&ctx, &mut dialog, screen, vec![Event::PointerMoved(edge)]);
        palette_frame(&ctx, &mut dialog, screen, vec![click_event(edge, false)]);
        palette_frame(&ctx, &mut dialog, screen, vec![]);
        let workspace = palette_workspace(screen).expand(1.);
        assert!(workspace.contains_rect(dialog.rendered_rect),
            "drag moved palette outside the workspace: {:?} in {workspace:?}", dialog.rendered_rect);
        let corner = dialog.rendered_rect.min;
        assert!(corner.x < workspace.min.x + 5. && corner.y < workspace.min.y + 5.,
            "drag must reach the constrained workspace corner: {corner:?}");
        assert_eq!(dialog.hsv.rgb(), [33, 66, 99]);

        // Dragging a previously moved dialog followed by a viewport resize
        // must retain a fully visible, usable palette.
        let small = Rect::from_min_size(Pos2::ZERO, vec2(780., 520.));
        for _ in 0..3 { palette_frame(&ctx, &mut dialog, small, vec![]); }
        let workspace = palette_workspace(small).expand(1.);
        assert!(workspace.contains_rect(dialog.rendered_rect),
            "minimum viewport clips palette: {:?} in {workspace:?}", dialog.rendered_rect);
    }
}
