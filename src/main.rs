#![windows_subsystem = "windows"]
mod export;
mod fx;
mod media;
mod timing;
use eframe::egui::*;
use export::*;
use fx::*;
use media::*;
use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering::Relaxed, mpsc::*},
    thread,
    time::{Duration, Instant},
};
use timing::*;
type Job = (Timeline, f64, Fx);
type Task = (Arc<Status>, thread::JoinHandle<Res<()>>);
struct App {
    line: Option<Timeline>,
    fx: Fx,
    t: f64,
    clock: Option<Instant>,
    texture: Option<TextureHandle>,
    tx: Option<Sender<Option<Job>>>,
    rx: Receiver<Res<ColorImage>>,
    worker: Option<thread::JoinHandle<()>>,
    busy: bool,
    last: Option<Job>,
    clean: bool,
    params: bool,
    layer: usize,
    save: bool,
    out: Output,
    scale: usize,
    task: Option<Task>,
    msg: String,
}
impl Drop for App {
    fn drop(&mut self) {
        if let Some((s, h)) = self.task.take() {
            s.cancel.store(true, Relaxed);
            let _ = h.join();
        }
        self.tx.take();
        let _ = self.worker.take().unwrap().join();
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "ECH0_FRAME",
        eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size([1040., 740.])
                .with_min_inner_size([540., 380.])
                .with_drag_and_drop(true),
            ..Default::default()
        },
        Box::new(|cc| {
            let ctx = cc.egui_ctx.clone();
            ctx.style_mut(|s| {
                s.override_font_id = Some(FontId::monospace(14.));
                s.spacing.interact_size.y = 24.;
                s.spacing.slider_width = 165.;
                let v = &mut s.visuals;
                v.panel_fill = Color32::from_gray(8);
                v.window_fill = Color32::from_gray(20);
                v.window_corner_radius = CornerRadius::ZERO;
                v.selection.bg_fill = Color32::WHITE;
                v.selection.stroke = Stroke::new(1_f32, Color32::BLACK);
                v.handle_shape = style::HandleShape::Rect { aspect_ratio: 0.45 };
                let w = &mut v.widgets;
                for (i, k) in [
                    &mut w.noninteractive,
                    &mut w.inactive,
                    &mut w.hovered,
                    &mut w.active,
                    &mut w.open,
                ]
                .into_iter()
                .enumerate()
                {
                    let c = Color32::from_gray([20, 20, 62, 95, 60][i]);
                    k.bg_fill = c;
                    k.weak_bg_fill = c;
                    k.bg_stroke = Stroke::new(1_f32, Color32::from_gray(51));
                    k.fg_stroke.color = Color32::WHITE;
                    k.corner_radius = CornerRadius::ZERO;
                }
            });
            let (tx, jobs) = channel::<Option<Job>>();
            let (send, rx) = channel();
            let worker = thread::spawn(move || {
                let mut pair = Pair::default();
                for job in jobs {
                    let Some((line, t, fx)) = job else {
                        pair = Pair::default();
                        continue;
                    };
                    let r = pair
                        .render(&line, t, &fx)
                        .map(|b| ColorImage::from_rgb(line.size, &b));
                    if send.send(r).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
            let mut app = App {
                line: None,
                fx: Fx::default(),
                t: 0.,
                clock: None,
                texture: None,
                tx: Some(tx),
                rx,
                worker: Some(worker),
                busy: false,
                last: None,
                clean: false,
                params: false,
                layer: 0,
                save: false,
                out: Output {
                    path: Default::default(),
                    fps: 30.,
                    audio: false,
                    crf: 18,
                },
                scale: 1,
                task: None,
                msg: String::new(),
            };
            let autoplay = std::env::args_os().any(|p| p == "--play");
            for p in std::env::args_os()
                .skip(1)
                .filter(|p| p != "--play")
                .take(2)
            {
                app.load(p.into(), None);
            }
            if autoplay {
                app.toggle();
            }
            Ok(Box::new(app))
        }),
    )
}
fn time(t: f64) -> String {
    format!(
        "{:02}:{:02}.{:02}",
        t as u64 / 60,
        t as u64 % 60,
        (t.fract() * 100.) as u32
    )
}
impl App {
    fn load(&mut self, path: PathBuf, slot: Option<usize>) {
        let c = match probe(path) {
            Ok(c) => c,
            Err(e) => {
                self.msg = e;
                return;
            }
        };
        self.change(slot, Some(c));
    }
    fn change(&mut self, slot: Option<usize>, clip: Option<Clip>) {
        self.line = Timeline::change(self.line.as_ref(), slot, clip);
        self.params = false;
        self.save = false;
        if let Some(l) = &self.line {
            let a = l.primary();
            self.out.fps = a.fps;
            self.out.path = a.path.with_extension("echo.mp4");
        } else {
            let _ = self.tx.as_ref().unwrap().send(None);
        }
        self.t = 0.;
        self.clock = None;
        self.last = None;
        self.texture = None;
        self.msg.clear();
    }
    fn toggle(&mut self) {
        if let Some(l) = &self.line
            && self.clock.take().is_none()
        {
            if self.t >= l.primary().duration {
                self.t = 0.
            }
            self.clock = Some(Instant::now());
        }
    }
    fn panels(&mut self, ctx: &Context) {
        Window::new("PARAMETERS").open(&mut self.params).resizable(false).show(ctx,|ui|{
ui.horizontal(|ui|{ui.label("LAYER");ui.selectable_value(&mut self.layer,0," A ");ui.selectable_value(&mut self.layer,1," B ");});
let f=&mut self.fx;
if f.mode==0{ui.add(Slider::new(&mut f.opacity,0.0..=1.).text("OPACITY B"));}
ui.add(Slider::new(&mut f.gain,0.0..=4.).text("INTENSITY"));
let l=&mut f.layers[self.layer];
ui.add(Slider::new(&mut l.x,-500..=500).text("OFFSET X"));
ui.add(Slider::new(&mut l.y,-500..=500).text("OFFSET Y"));
ui.add(Slider::new(&mut l.hue,-180.0..=180.).text("HUE"));
ui.checkbox(&mut l.invert,"INVERT INPUT").on_hover_text("Inverte antes do efeito. Em EXTRACTION, inverter B cancela a inversão automática.");
ui.checkbox(&mut l.gray,"GRAYSCALE");
if ui.button(" RESET ").clicked(){*f=Fx{mode:f.mode,delay:f.delay,..Default::default()};}
});
        let mut start = false;
        Window::new("EXPORT  /  H.264")
            .open(&mut self.save)
            .resizable(false)
            .show(ctx, |ui| {
                if let Some(line) = &self.line {
                    let a = line.primary();
                    if ui.button("DESTINO ...").clicked()
                        && let Some(p) = rfd::FileDialog::new()
                            .add_filter("MP4", &["mp4"])
                            .set_file_name("echo.mp4")
                            .save_file()
                    {
                        self.out.path = p.with_extension("mp4");
                    }
                    ui.set_max_width(420.);
                    ui.label(self.out.path.display().to_string());
                    ui.horizontal(|ui| {
                        for k in [1, 2, 4] {
                            ui.selectable_value(
                                &mut self.scale,
                                k,
                                format!("{}×{}", (a.w / k).max(2), (a.h / k).max(2)),
                            );
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("FPS");
                        ui.add(
                            DragValue::new(&mut self.out.fps)
                                .range(1.0..=240.)
                                .speed(0.1),
                        );
                        if ui.button("ORIGINAL").clicked() {
                            self.out.fps = a.fps;
                        }
                    });
                    ui.add(Slider::new(&mut self.out.crf, 12..=32).text("CRF · menor = melhor"));
                    ui.checkbox(
                        &mut self.out.audio,
                        if line.clips[0].is_some() {
                            "AUDIO A"
                        } else {
                            "AUDIO B"
                        },
                    );
                    if self.out.path.exists() {
                        ui.label("Arquivo existente. Escolha outro nome.");
                    } else {
                        start = ui.button(" GERAR MP4 ").clicked();
                    }
                }
            });
        if start {
            let mut line = self.line.clone().unwrap();
            let a = line.primary();
            line.size = [a.w, a.h].map(|n| (n / self.scale).max(2));
            let s = Arc::new(Status::default());
            let st = s.clone();
            let f = self.fx;
            let o = self.out.clone();
            let path = o.path.clone();
            self.task = Some((s, thread::spawn(move || encode(line, f, o, &st))));
            self.save = false;
            self.clock = None;
            self.msg = format!("Salvo em {}", path.display());
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if !ctx.wants_keyboard_input() {
            ctx.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::Tab) {
                    self.clean = !self.clean;
                    self.params = false;
                    self.save = false;
                }
                if i.key_pressed(Key::Escape) {
                    self.params = false;
                    self.save = false;
                    self.clean = false;
                    self.msg.clear();
                }
                if i.key_pressed(Key::Space) {
                    self.toggle();
                }
            });
        }
        if let Some(prev) = self.clock.replace(Instant::now()) {
            self.t += prev.elapsed().as_secs_f64();
            if let Some(l) = &self.line
                && self.t >= l.primary().duration
            {
                self.t = l.primary().duration;
                self.clock = None;
            }
            ctx.request_repaint_after(Duration::from_millis(10));
        } else {
            self.clock = None;
        }
        if let Ok(r) = self.rx.try_recv() {
            self.busy = false;
            if self.last.is_some() {
                match r {
                    Ok(img) => {
                        if std::env::var_os("ECH0_STATS").is_some() && self.clock.is_some() {
                            let id = Id::new("stats");
                            let (start, n) = ctx.data_mut(|d| {
                                let v =
                                    d.get_temp_mut_or_insert_with(id, || (Instant::now(), 0_u64));
                                v.1 += 1;
                                *v
                            });
                            if n % 10 == 0 {
                                ctx.send_viewport_cmd(ViewportCommand::Title(format!(
                                    "ECH0_FRAME | {:.1} FPS",
                                    (n - 1) as f64 / start.elapsed().as_secs_f64()
                                )));
                            }
                        }
                        if let Some(tex) = &mut self.texture {
                            tex.set(img, TextureOptions::LINEAR)
                        } else {
                            self.texture =
                                Some(ctx.load_texture("OUTPUT", img, TextureOptions::LINEAR))
                        }
                    }
                    Err(e) => {
                        self.msg = e;
                        self.clock = None;
                    }
                }
            }
        }
        if self.task.as_ref().is_some_and(|(_, h)| h.is_finished()) {
            match self.task.take().unwrap().1.join() {
                Ok(Ok(())) => {}
                Ok(Err(e)) => self.msg = e,
                Err(_) => self.msg = "Erro na exportação".into(),
            }
        }
        let mut slot = None;
        CentralPanel::default().show(ctx, |ui| {
            if !self.clean {
                ui.columns(2, |cols| {
                    for (i, u) in cols.iter_mut().enumerate() {
                        let path = self
                            .line
                            .as_ref()
                            .and_then(|l| l.clips[i].as_ref().map(|c| c.path.clone()))
                            .unwrap_or_default();
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("ADICIONAR VÍDEO");
                        let res = u
                            .add_sized(
                                [u.available_width(), 26.],
                                Button::new(format!(
                                    "{}  /  {}",
                                    ["A", "B"][i],
                                    name.chars().take(26).collect::<String>()
                                ))
                                .truncate(),
                            )
                            .on_hover_text(path.display().to_string());
                        if ctx
                            .input(|s| s.pointer.latest_pos().is_some_and(|p| res.rect.contains(p)))
                        {
                            slot = Some(i);
                        }
                        if res.clicked()
                            && let Some(p) = rfd::FileDialog::new()
                                .add_filter("Vídeo", &["mp4", "mov", "mkv", "webm", "avi"])
                                .pick_file()
                        {
                            self.load(p, Some(i));
                        }
                    }
                });
            }
            for file in ctx.input(|i| i.raw.dropped_files.clone()) {
                if let Some(p) = file.path {
                    self.load(p, slot);
                }
            }
            let (rect, _) = ui.allocate_exact_size(
                vec2(
                    ui.available_width(),
                    (ui.available_height() - if self.clean { 0. } else { 119. }).max(1.),
                ),
                Sense::hover(),
            );
            let paint = ui.painter();
            paint.rect_filled(rect, 0., Color32::BLACK);
            if let Some(tex) = &self.texture {
                let size = tex.size_vec2();
                let k = (rect.width() / size.x).min(rect.height() / size.y);
                paint.image(
                    tex.id(),
                    Rect::from_center_size(rect.center(), size * k),
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
            } else {
                paint.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    if self.line.is_some() {
                        "DECODIFICANDO ..."
                    } else {
                        "[ + ]   ARRASTE UM VÍDEO AQUI"
                    },
                    FontId::monospace(15.),
                    Color32::from_gray(135),
                );
            }
            if let Some((s, _)) = &self.task {
                ui.put(
                    Rect::from_center_size(rect.center(), vec2(220., 36.)),
                    Button::new(format!("{}%   /   CANCELAR", s.percent.load(Relaxed))),
                )
                .clicked()
                .then(|| s.cancel.store(true, Relaxed));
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
            if self.clean {
                return;
            }
            let dur = self.line.as_ref().map_or(0., |l| l.primary().duration);
            ui.add_enabled_ui(dur > 0., |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [36., 24.],
                            Button::new(if self.clock.is_some() { "II" } else { ">" }),
                        )
                        .clicked()
                    {
                        self.toggle();
                    }
                    ui.spacing_mut().slider_width = ui.available_width() - 195.;
                    ui.add(
                        Slider::new(&mut self.t, 0.0..=dur)
                            .show_value(false)
                            .smart_aim(false),
                    );
                    ui.label(format!("{} / {}", time(self.t), time(dur)));
                });
                for i in 0..2 {
                    ui.horizontal(|ui| {
                        ui.add_sized([36., 24.], Label::new(["A", "B"][i]));
                        ui.spacing_mut().slider_width = ui.available_width() - 195.;
                        ui.add(Slider::new(&mut self.fx.delay[i], -120..=120).suffix(" FR"));
                    });
                }
            });
            ui.horizontal(|ui| {
                ComboBox::from_id_salt("effect")
                    .selected_text(MODES[self.fx.mode])
                    .show_ui(ui, |u| {
                        for (i, m) in MODES.iter().enumerate() {
                            u.selectable_value(&mut self.fx.mode, i, *m);
                        }
                    });
                if ui.button(" + ").clicked() {
                    self.params = !self.params;
                    self.save = false;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |u| {
                    if u.add_enabled(
                        dur > 0. && self.task.is_none(),
                        Button::new(RichText::new(" EXPORT ↗ ").color(Color32::BLACK))
                            .fill(Color32::WHITE),
                    )
                    .clicked()
                    {
                        self.save = true;
                        self.params = false;
                    }
                });
            });
        });
        self.panels(ctx);
        if !self.busy
            && let Some(l) = &self.line
        {
            let fps = l.primary().fps;
            let job = (l.clone(), (self.t * fps).floor() / fps, self.fx);
            if self.last.as_ref() != Some(&job) {
                self.busy = self.tx.as_ref().unwrap().send(Some(job.clone())).is_ok();
                self.last = Some(job);
            }
        }
    }
}
