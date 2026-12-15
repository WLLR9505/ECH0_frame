use super::*;
fn palette(p: &Painter) -> impl Fn(u8) -> Color32 + use<> {
    let dark = p.ctx().style().visuals.dark_mode;
    move |v| theme::tone(dark, v)
}
fn box_at(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn line(p: &Painter, a: Pos2, b: Pos2, width: f32, c: Color32) {
    p.line_segment([a, b], Stroke::new(width, c));
}
fn label(p: &Painter, at: Pos2, align: Align2, s: impl ToString, size: f32, c: Color32) {
    p.text(at, align, s, FontId::monospace(size), c);
}
fn stripes(p: &Painter, r: Rect) {
    let gray = palette(p);
    let p = p.with_clip_rect(r);
    let mut x = r.left() - r.height();
    while x < r.right() {
        line(
            &p,
            pos2(x, r.bottom()),
            pos2(x + r.height(), r.top()),
            3.,
            gray(255),
        );
        x += 8.;
    }
}
fn cross(p: &Painter, c: Pos2, d: f32, close: bool, col: Color32) {
    let a = if close { vec2(d, d) } else { vec2(d, 0.) };
    for v in [a, a.rot90()] {
        line(p, c - v, c + v, 1.7, col)
    }
}
fn hit(ui: &Ui, r: Rect, key: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
fn title(ui: &Ui, r: Rect, mode: &mut theme::Mode, logo: TextureId) {
    let gray = palette(ui.painter());
    let switch = box_at(r.right() - 192., r.top(), 48., r.height());
    let center = switch.center();
    let response = hit(ui, switch, "theme").on_hover_text(match mode {
        theme::Mode::Auto => "Automático · Dia 07h–18h / Noite 18h–07h",
        theme::Mode::Day => "Dia · Clique para noite",
        theme::Mode::Night => "Noite · Clique para automático",
    });
    let bg = gray(if response.hovered() { 52 } else { 0 });
    let ink = gray(255);
    let painter = ui.painter();
    painter.rect_filled(switch, 0., bg);
    match mode {
        theme::Mode::Auto => {
            painter.circle_stroke(center, 11., Stroke::new(1_f32, gray(136)));
            label(painter, center, Align2::CENTER_CENTER, "A", 15., ink);
        }
        theme::Mode::Day => {
            painter.circle_filled(center, 5., ink);
            for i in 0..8 {
                let v = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                line(painter, center + v * 7., center + v * 10., 1.6, ink);
            }
        }
        theme::Mode::Night => {
            painter.circle_filled(center, 9., ink);
            painter.circle_filled(center + vec2(4., -3.), 8., bg);
        }
    }
    if response.clicked() {
        *mode = mode.next();
        ui.ctx().request_repaint();
    }
    let ctx = ui.ctx();
    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let p = ui.painter();
    let y = r.center().y;
    let drag = ui.interact(
        Rect::from_min_max(r.min, r.max - vec2(192., 0.)),
        ui.id().with("title"),
        Sense::click_and_drag(),
    );
    if drag.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!max))
    } else if drag.drag_started() {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag)
    }
    p.image(
        logo,
        Rect::from_center_size(pos2(r.left() + 17., y), Vec2::splat(32.)),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
    for dx in [0., 0.9] {
        p.text(
            pos2(r.left() + 46. + dx, y),
            Align2::LEFT_CENTER,
            "ECH0_FRAME",
            FontId::proportional(23.),
            gray(255),
        );
    }
    stripes(p, box_at(r.left() + 208., y - 6., 63., 12.));
    if r.width() > 900. {
        label(
            p,
            r.center(),
            Align2::CENTER_CENTER,
            ctx.data(|d| d.get_temp::<String>(Id::new("fps_label")))
                .unwrap_or_else(|| {
                    concat!(
                        "T E M P O R A L   C O M P O S I T O R   /   ",
                        env!("CARGO_PKG_VERSION")
                    )
                    .into()
                }),
            11.,
            gray(155),
        );
    }
    for (i, cmd) in [
        ViewportCommand::Minimized(true),
        ViewportCommand::Maximized(!max),
        ViewportCommand::Close,
    ]
    .into_iter()
    .enumerate()
    {
        let b = box_at(r.right() - 48. * (3 - i) as f32, r.top(), 48., r.height());
        let c = b.center();
        let res = hit(ui, b, ("window", i));
        if res.hovered() {
            p.rect_filled(b, 0., gray(52));
        }
        match i {
            0 => line(p, c - vec2(6., 0.), c + vec2(6., 0.), 1.6, gray(255)),
            1 => {
                for off in if max { &[2., -2.][..] } else { &[0.][..] } {
                    let sq = Rect::from_center_size(c + vec2(*off, -*off), Vec2::splat(12.));
                    p.rect_filled(sq, 0., gray(12));
                    p.rect_stroke(sq, 0., Stroke::new(1.5_f32, gray(255)), StrokeKind::Inside);
                }
            }
            _ => cross(p, c, 6., true, gray(255)),
        }
        if res.clicked() {
            ctx.send_viewport_cmd(cmd)
        }
    }
    if !max {
        resize(ui)
    }
}
fn resize(ui: &Ui) {
    use ResizeDirection::*;
    let ctx = ui.ctx();
    let r = ctx.screen_rect();
    let Some(pt) = ctx.pointer_hover_pos() else {
        return;
    };
    let edge = |v: f32, n: f32| {
        if v < 5. {
            -1
        } else if v > n - 5. {
            1
        } else {
            0
        }
    };
    let (d, c) = match (edge(pt.x, r.width()), edge(pt.y, r.height())) {
        (-1, -1) => (NorthWest, CursorIcon::ResizeNwSe),
        (1, 1) => (SouthEast, CursorIcon::ResizeNwSe),
        (1, -1) => (NorthEast, CursorIcon::ResizeNeSw),
        (-1, 1) => (SouthWest, CursorIcon::ResizeNeSw),
        (0, -1) => (North, CursorIcon::ResizeVertical),
        (0, 1) => (South, CursorIcon::ResizeVertical),
        (-1, 0) => (West, CursorIcon::ResizeHorizontal),
        (1, 0) => (East, CursorIcon::ResizeHorizontal),
        _ => return,
    };
    ctx.set_cursor_icon(c);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(d))
    }
}
fn frame(p: &Painter, r: Rect, margin: f32, clip: Option<&Clip>) {
    let gray = palette(p);
    p.rect_stroke(r, 0., Stroke::new(1_f32, gray(60)), StrokeKind::Inside);
    for (c, x, y) in [
        (r.min, 1., 1.),
        (r.right_top(), -1., 1.),
        (r.max, -1., -1.),
        (r.left_bottom(), 1., -1.),
    ] {
        line(p, c, c + vec2(x * 20., 0.), 2., gray(255));
        line(p, c, c + vec2(0., y * 20.), 2., gray(255));
    }
    if margin > 52. && r.height() > 270. {
        for (i, x) in [r.left() + margin / 2., r.right() - margin / 2.]
            .into_iter()
            .enumerate()
        {
            cross(p, pos2(x, r.center().y), 7., false, gray(190));
            let s = if i == 0 {
                "OUTPUT / 01".to_owned()
            } else if let Some(c) = clip {
                format!("{}×{} / {:.2} FPS", c.w, c.h, c.fps)
            } else {
                "INPUT / 00".into()
            };
            let col = gray(149);
            let galley = p.layout_no_wrap(s, FontId::monospace(11.), col);
            if galley.size().x < r.height() / 2. - 36. {
                let dir = if i == 0 { -1. } else { 1. };
                let at = pos2(
                    x + dir * 6.,
                    if i == 0 {
                        r.bottom() - 22.
                    } else {
                        r.top() + 22.
                    },
                );
                p.add(
                    epaint::TextShape::new(at, galley, col)
                        .with_angle(dir * std::f32::consts::FRAC_PI_2),
                );
            }
        }
    }
}
// During an Explorer drop Windows can withhold normal pointer-move events.
fn drop_point(ctx: &Context) -> Option<Pos2> {
    let Some(bounds) = ctx.input(|i| i.viewport().inner_rect) else {
        return ctx.pointer_latest_pos();
    };
    let origin = bounds.min;
    let mut pt = windows_sys::Win32::Foundation::POINT::default();
    // SAFETY: GetCursorPos writes one POINT into this valid local buffer.
    if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt) } == 0 {
        return ctx.pointer_latest_pos();
    }
    Some(pos2(pt.x as f32, pt.y as f32) / ctx.pixels_per_point() - origin.to_vec2())
}
impl App {
    fn footer(&mut self, ui: &mut Ui, r: Rect) -> Option<usize> {
        let gray = palette(ui.painter());
        let ctx = ui.ctx().clone();
        let w = r.width();
        let h = r.height();
        let y = r.top();
        let left = r.left();
        let right = r.right();
        let wing = (w * 0.22).clamp(150., 250.);
        let gap = if w > 850. { 22. } else { 6. };
        let play = Rect::from_center_size(r.center(), vec2(h * 1.45, h));
        let slot_width = w / 2. - wing - gap - play.width() / 2. - 7.;
        let paired = self.line.as_ref().is_some_and(Timeline::paired);
        let mut target = None;
        let dropping =
            ctx.input(|i| !i.raw.hovered_files.is_empty() || !i.raw.dropped_files.is_empty());
        let pointer = if dropping { drop_point(&ctx) } else { None };
        let p = ui.painter().clone();
        line(
            &p,
            r.left_top() - vec2(0., 11.),
            r.right_top() - vec2(0., 11.),
            1.,
            gray(65),
        );
        let c = play.center();
        let active = self.line.is_some();
        let hover = if active {
            let res = hit(ui, play, "play").on_hover_text(if self.clock.is_some() {
                "Pausar · Espaço"
            } else {
                "Reproduzir · Espaço"
            });
            if res.clicked() {
                self.toggle();
            }
            res.hovered()
        } else {
            false
        };
        let cyan = if !active {
            Color32::from_rgb(28, 147, 158)
        } else if hover {
            Color32::from_rgb(119, 248, 255)
        } else {
            Color32::from_rgb(0, 226, 243)
        };
        p.rect_filled(play, 0., cyan);
        if self.clock.is_some() {
            for d in [-4., 4.] {
                line(&p, c + vec2(d, -8.), c + vec2(d, 8.), 4., Color32::BLACK);
            }
        } else {
            p.add(Shape::convex_polygon(
                vec![c + vec2(-6., -9.), c + vec2(9., 0.), c + vec2(-6., 9.)],
                Color32::BLACK,
                Stroke::NONE,
            ));
        }
        for i in 0..2 {
            let b = box_at(
                if i == 0 {
                    play.left() - 7. - slot_width
                } else {
                    play.right() + 7.
                },
                y,
                slot_width,
                h,
            );
            if pointer.is_some_and(|pt| b.contains(pt)) {
                target = Some(i);
            }
            let path = self
                .line
                .as_ref()
                .and_then(|l| l.clips[i].as_ref())
                .map(|c| &c.path);
            let filled = path.is_some();
            let res = hit(ui, b, ("slot", i)).on_hover_text(if let Some(path) = path {
                format!(
                    "{}\nClique para remover {} · Arraste para substituir",
                    path.file_name().unwrap_or_default().to_string_lossy(),
                    ["A", "B"][i]
                )
            } else {
                "Clique ou arraste um vídeo para adicionar".into()
            });
            let hot = if dropping {
                target == Some(i)
            } else {
                res.hovered()
            };
            let fg = if hot { gray(0) } else { gray(255) };
            p.rect_filled(b, 0., if hot { gray(255) } else { gray(21) });
            let border = Stroke::new(1_f32, if filled { gray(85) } else { gray(150) });
            if filled {
                p.rect_stroke(b, 0., border, StrokeKind::Inside);
            } else {
                p.extend(Shape::dashed_line(
                    &[b.min, b.right_top(), b.max, b.left_bottom(), b.min],
                    border,
                    6.,
                    5.,
                ));
            }
            label(
                &p,
                b.center(),
                Align2::CENTER_CENTER,
                ["A", "B"][i],
                19.,
                fg,
            );
            if filled && self.fx.layers[i].invert {
                label(
                    &p,
                    b.left_center() + vec2(9., 0.),
                    Align2::LEFT_CENTER,
                    "INV",
                    11.,
                    fg,
                );
            }
            cross(
                &p,
                b.right_center() - vec2(17., 0.),
                if filled { 5. } else { 7. },
                filled,
                fg,
            );
            if res.clicked() {
                if filled {
                    self.change(Some(i), None)
                } else if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Vídeo", &["mp4", "mov", "mkv", "webm", "avi"])
                    .pick_file()
                {
                    self.load(path, Some(i));
                }
            }
        }
        let plus = box_at(left + wing - h, y, h, h);
        let add = hit(ui, plus, "params").on_hover_text("Parâmetros");
        p.rect_filled(plus, 0., gray(if add.hovered() { 60 } else { 22 }));
        p.rect_stroke(plus, 0., Stroke::new(1_f32, gray(130)), StrokeKind::Inside);
        cross(&p, plus.center(), 10., false, gray(255));
        if add.clicked() {
            self.params = !self.params;
            self.save = false;
        }
        let effect = box_at(left, y, wing - h - 7., h);
        ui.scope_builder(UiBuilder::new().max_rect(effect), |ui| {
            ui.spacing_mut().interact_size.y = h;
            ui.style_mut().override_font_id = Some(FontId::monospace(if effect.width() < 125. {
                11.
            } else {
                14.
            }));
            ComboBox::from_id_salt("mode")
                .width(effect.width())
                .selected_text("")
                .show_ui(ui, |u| {
                    u.spacing_mut().interact_size.y = 28.;
                    for (i, m) in MODES.iter().enumerate() {
                        u.selectable_value(&mut self.fx.mode, i, *m);
                    }
                })
                .response
                .on_hover_text(if paired {
                    "Role para mudar o efeito"
                } else {
                    "O efeito será aplicado com A e B carregados"
                });
        });
        filter_badge(&p, effect, self.fx.mode);
        let export = box_at(right - wing * 0.76, y, wing * 0.76, h);
        stripes(&p, box_at(right - wing, y, wing * 0.24 - 6., h));
        let go = hit(ui, export, "export");
        p.rect_filled(export, 0., if go.hovered() { gray(202) } else { gray(255) });
        for dx in [0., 0.8] {
            p.text(
                export.left_center() + vec2(12. + dx, 0.),
                Align2::LEFT_CENTER,
                "EXPORT",
                FontId::proportional(if wing < 180. { 16. } else { 20. }),
                gray(0),
            );
        }
        let tip = export.right_center() + vec2(-14., -7.);
        for v in [vec2(-14., 14.), vec2(-12., 0.), vec2(0., 12.)] {
            line(&p, tip, tip + v, 2.5, gray(0));
        }
        if go.clicked() && self.task.is_none() {
            if self.line.is_some() {
                self.save = true;
                self.params = false;
            } else {
                self.msg = "Adicione um vídeo para exportar".into();
            }
        }
        target
    }
    fn rails(&mut self, ui: &mut Ui, r: Rect) {
        let gray = palette(ui.painter());
        let p = ui.painter().clone();
        let dur = self.line.as_ref().map_or(0., |l| l.primary().duration);
        let a = r.left() + 46.;
        let b = r.right() - 176.;
        for i in 0..3 {
            let y = r.top() + r.height() * (i as f32 + 0.5) / 3.;
            let c = pos2(r.left() + 16., y);
            let enabled = if i == 0 {
                dur > 0.
            } else {
                self.line.as_ref().is_some_and(Timeline::paired)
            };
            let col = if enabled { gray(255) } else { gray(118) };
            let rail = box_at(a, y - 11., b - a, 22.);
            if enabled {
                let res = ui
                    .interact(rail, ui.id().with(("rail", i)), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                if (res.clicked() || res.dragged())
                    && let Some(pt) = res.interact_pointer_pos()
                {
                    let f = ((pt.x - a) / (b - a)).clamp(0., 1.);
                    if i == 0 {
                        self.t = dur * f as f64;
                    } else {
                        self.fx.delay[i - 1] = (240. * f - 120.).round() as i32;
                    }
                }
            }
            line(&p, pos2(a, y), pos2(b, y), 1.5, gray(83));
            for j in 0..=4 {
                let x = a + (b - a) * j as f32 / 4.;
                line(&p, pos2(x, y - 4.), pos2(x, y + 4.), 1., gray(128));
            }
            let mid = (a + b) * 0.5;
            let (start, x) = if i == 0 {
                p.circle_stroke(c, 7., Stroke::new(1.3_f32, col));
                line(&p, c, c - vec2(0., 4.), 1.3, col);
                line(&p, c, c + vec2(3., 1.), 1.3, col);
                for (j, v) in (0..(b - a) as usize).step_by(9).enumerate() {
                    let x = a + v as f32;
                    line(
                        &p,
                        pos2(x, y - 15.),
                        pos2(x, y - if j % 2 == 0 { 9. } else { 12. }),
                        1.,
                        gray(121),
                    );
                }
                label(
                    &p,
                    pos2(r.right(), y),
                    Align2::RIGHT_CENTER,
                    format!("{} / {}", time(self.t), time(dur)),
                    13.,
                    col,
                );
                (a, a + (b - a) * (self.t / dur.max(0.00001)) as f32)
            } else {
                label(&p, c, Align2::CENTER_CENTER, ["A", "B"][i - 1], 16., col);
                let d = &mut self.fx.delay[i - 1];
                if enabled {
                    ui.put(
                        box_at(r.right() - 75., y - 11., 75., 22.),
                        DragValue::new(&mut *d)
                            .range(-120..=120)
                            .speed(0.2)
                            .custom_formatter(|v, _| format!("{:+03} FR", v as i32))
                            .custom_parser(|s| s.trim_end_matches(" FR").parse().ok()),
                    );
                } else {
                    label(
                        &p,
                        pos2(r.right(), y),
                        Align2::RIGHT_CENTER,
                        "— FR",
                        14.,
                        col,
                    );
                }
                (
                    mid,
                    mid + if enabled {
                        (b - a) * *d as f32 / 240.
                    } else {
                        0.
                    },
                )
            };
            line(&p, pos2(start, y), pos2(x, y), 3., col);
            p.rect_filled(
                Rect::from_center_size(pos2(x, y), vec2(if i == 0 { 7. } else { 11. }, 17.)),
                0.,
                col,
            );
        }
    }
    pub fn layout(&mut self, ui: &mut Ui) {
        let gray = palette(ui.painter());
        let ctx = ui.ctx().clone();
        let all = ui.max_rect();
        let pad = (all.width() * 0.008).clamp(7., 13.);
        let body = all.shrink2(vec2(pad, 0.));
        let h = if all.height() < 520. || all.width() < 760. {
            34.
        } else {
            44.
        };
        let mut slot = None;
        let rect = if self.clean {
            resize(ui);
            all
        } else {
            title(
                ui,
                box_at(pad, 5., body.width(), h),
                &mut self.theme,
                self.logo.id(),
            );
            let bottom = box_at(pad, all.height() - h - 16., body.width(), h);
            slot = self.footer(ui, bottom);
            let rails = box_at(pad, bottom.top() - h * 2.3 - 17., body.width(), h * 2.3);
            self.rails(ui, rails);
            box_at(pad, h + 8., body.width(), rails.top() - h - 17.)
        };
        for file in ctx.input(|i| i.raw.dropped_files.clone()) {
            if let Some(path) = file.path {
                self.load(path, slot);
            }
        }
        if !self.save && !ctx.memory(|m| m.any_popup_open()) {
            let preview = ui.interact(rect, ui.id().with("preview"), Sense::click());
            if preview.clicked_by(PointerButton::Primary) {
                self.toggle();
            }
            if preview.clicked_by(PointerButton::Middle) {
                self.params = !self.params;
            }
            if preview.clicked_by(PointerButton::Secondary) && self.line.is_some() {
                let layer = &mut self.fx.layers[self.layer];
                layer.invert = !layer.invert;
            }
        }
        let paint = ui.painter();
        paint.rect_filled(rect, 0., gray(8));
        if !self.clean && self.line.is_none() {
            poster(paint, rect, self.fx.mode);
        }
        let mut margin = rect.width() * 0.15;
        if let Some(tex) = &self.texture {
            let size = tex.size_vec2();
            let k = (rect.width() / size.x).min(rect.height() / size.y);
            margin = (rect.width() - size.x * k) / 2.;
            paint.image(
                tex.id(),
                Rect::from_center_size(rect.center(), size * k),
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
        } else if self.clean || self.line.is_some() {
            label(
                paint,
                rect.center(),
                Align2::CENTER_CENTER,
                if self.line.is_some() {
                    "DECODIFICANDO ..."
                } else {
                    "[ + ]   ARRASTE UM VÍDEO AQUI"
                },
                15.,
                gray(159),
            );
        }
        if !self.clean {
            frame(
                paint,
                rect,
                margin,
                self.line.as_ref().map(Timeline::primary),
            );
        }
        if let Some((s, _)) = &self.task {
            if ui
                .put(
                    Rect::from_center_size(rect.center(), vec2(220., 36.)),
                    Button::new(format!("{}%   /   CANCELAR", s.percent.load(Relaxed))),
                )
                .clicked()
            {
                s.cancel.store(true, Relaxed);
            }
            ctx.request_repaint_after(Duration::from_millis(100));
        } else if !self.msg.is_empty()
            && ui
                .put(
                    Rect::from_center_size(
                        rect.center_bottom() - vec2(0., 32.),
                        vec2(rect.width() - 20., 40.),
                    ),
                    Button::new(&self.msg).truncate(),
                )
                .on_hover_text(&self.msg)
                .clicked()
        {
            self.msg.clear();
        }
    }
}

fn serif(p: &Painter, size: f32) -> FontId {
    if p.ctx()
        .data(|d| d.get_temp::<bool>(Id::new("serif")).unwrap_or(false))
    {
        FontId::new(size, FontFamily::Name("editorial".into()))
    } else {
        FontId::proportional(size)
    }
}
fn filter_badge(p: &Painter, r: Rect, index: usize) {
    let gray = palette(p);
    let p = p.with_clip_rect(r.shrink(1.));
    let compact = r.width() < 150.;
    let x = r.left() + if compact { 6. } else { 39. };
    if !compact {
        let block = box_at(r.left(), r.top(), 33., r.height());
        p.rect_filled(block, 0., gray(255));
        p.text(
            block.center(),
            Align2::CENTER_CENTER,
            format!("{:02}", index + 1),
            serif(&p, 21.),
            gray(0),
        );
    }
    let size = ((r.right() - x - 22.) / (MODES[index].len() as f32 * 0.69)).clamp(10., 19.);
    let y = r.center().y + if compact { 0. } else { 5. };
    if !compact {
        label(
            &p,
            pos2(x, r.top() + 8.),
            Align2::LEFT_CENTER,
            "F X   /   0 6",
            9.,
            gray(170),
        );
        for i in 0..6 {
            let v = r.right() - 53. + i as f32 * 5.;
            p.rect_filled(
                box_at(v, r.top() + 6., 3., 5.),
                0.,
                gray(if i == index { 255 } else { 75 }),
            );
        }
    }
    for dx in [0., 0.6] {
        p.text(
            pos2(x + dx, y),
            Align2::LEFT_CENTER,
            MODES[index],
            FontId::proportional(size),
            gray(255),
        );
    }
}
// Procedural print artwork is only drawn on the empty canvas.
fn poster(p: &Painter, r: Rect, index: usize) {
    let gray = palette(p);
    let p = p.with_clip_rect(r.shrink(2.));
    let c = r.center();
    let unit = (r.width() / 1020.).min(r.height() / 430.);
    let origin = c - vec2(0., 28. * unit);
    for i in 0..36 {
        let t = i as f32 / 35.;
        let phase = t * 3.5 + index as f32 * 0.42;
        let points = (0..=96)
            .map(|j| {
                let a = j as f32 * std::f32::consts::TAU / 96.;
                let radius = 1. + 0.15 * (3. * a + phase).sin();
                origin
                    + vec2(
                        (a.cos() * 246. * radius + 145. * (t - 0.5)) * unit,
                        (a.sin() * 126. * radius + 26. * (phase + a).cos()) * unit,
                    )
            })
            .collect::<Vec<_>>();
        p.add(Shape::line(points, Stroke::new(1_f32, gray(47))));
    }
    let size = unit * 88.;
    let name = MODES[index];
    let font = FontId::proportional(size);
    let at = origin - vec2(0., 8. * unit);
    for d in [0., 1.5, 3.] {
        p.text(
            at + vec2(d * unit, 0.),
            Align2::CENTER_CENTER,
            name,
            font.clone(),
            gray(235),
        );
    }
    let num = origin + vec2(0., -80. * unit);
    p.text(
        num,
        Align2::CENTER_CENTER,
        format!("( {:02} )", index + 1),
        serif(&p, 34. * unit),
        gray(230),
    );
    let prompt = c + vec2(0., 55. * unit);
    p.rect_filled(
        Rect::from_center_size(prompt, vec2(300., 30.)),
        0.,
        gray(255),
    );
    label(
        &p,
        prompt,
        Align2::CENTER_CENTER,
        "[ + ]   ARRASTE UM VÍDEO AQUI",
        14.,
        gray(0),
    );
    for i in 0..12 {
        for j in 0..2 {
            if (i + j) % 2 == 0 {
                p.rect_filled(
                    box_at(
                        c.x + (i as f32 - 6.) * 7. * unit,
                        c.y + (130. + j as f32 * 7.) * unit,
                        7. * unit,
                        7. * unit,
                    ),
                    0.,
                    gray(176),
                );
            }
        }
    }
}
