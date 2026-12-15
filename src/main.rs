#![windows_subsystem = "windows"]
mod export;
mod fx;
mod layout;
mod media;
mod theme;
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
    logo: TextureHandle,
    theme: theme::Mode,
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
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("bundled icon");
    eframe::run_native(
        concat!("ECH0_FRAME ", env!("CARGO_PKG_VERSION")),
        eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_icon(icon.clone())
                .with_decorations(false)
                .with_inner_size([1120., 700.])
                .with_min_inner_size([640., 400.])
                .with_drag_and_drop(true),
            ..Default::default()
        },
        Box::new(move |cc| {
            let mut app = App::new(&cc.egui_ctx, &icon);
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
    fn new(context: &Context, icon: &IconData) -> Self {
        let ctx = context.clone();
        theme::setup(&ctx);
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
        Self {
            logo: context.load_texture(
                "icon",
                ColorImage::from_rgba_unmultiplied(
                    [icon.width as usize, icon.height as usize],
                    &icon.rgba,
                ),
                TextureOptions::LINEAR,
            ),
            theme: Default::default(),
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
        }
    }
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
            if !l.paired() {
                self.layer = usize::from(l.clips[0].is_none());
            }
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
        Window::new("PARAMETERS")
            .open(&mut self.params)
            .resizable(false)
            .show(ctx, |ui| {
                let paired = self.line.as_ref().is_none_or(Timeline::paired);
                ui.horizontal(|ui| {
                    ui.label("LAYER");
                    for (i, name) in [" A ", " B "].into_iter().enumerate() {
                        ui.add_enabled_ui(paired || i == self.layer, |ui| {
                            ui.selectable_value(&mut self.layer, i, name);
                        });
                    }
                });
                let f = &mut self.fx;
                if !paired {
                    ui.checkbox(&mut f.layers[self.layer].invert, "INVERT INPUT");
                    if ui.button(" RESET ").clicked() {
                        f.layers[self.layer].invert = false;
                    }
                    return;
                }
                if f.mode == 0 {
                    ui.add(Slider::new(&mut f.opacity, 0.0..=1.).text("OPACITY B"));
                }
                ui.add(Slider::new(&mut f.gain, 0.0..=4.).text("INTENSITY"));
                let l = &mut f.layers[self.layer];
                ui.add(Slider::new(&mut l.x, -500..=500).text("OFFSET X"));
                ui.add(Slider::new(&mut l.y, -500..=500).text("OFFSET Y"));
                ui.add(Slider::new(&mut l.hue, -180.0..=180.).text("HUE"));
                let help = "Inverte a camada antes da composição.";
                ui.checkbox(&mut l.invert, "INVERT INPUT")
                    .on_hover_text(help);
                ui.checkbox(&mut l.gray, "GRAYSCALE");
                if ui.button(" RESET ").clicked() {
                    *f = Fx {
                        mode: f.mode,
                        delay: f.delay,
                        ..Default::default()
                    };
                }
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
        self.theme.apply(ctx);
        if !ctx.wants_keyboard_input() {
            if !self.params && !self.save && !ctx.memory(|m| m.any_popup_open()) {
                let dy = ctx.input(|i| {
                    if i.modifiers.is_none() {
                        i.raw_scroll_delta.y
                    } else {
                        0.
                    }
                });
                self.fx.mode = theme::cycle(self.fx.mode, dy);
            }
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
            if let Some(l) = &self.line {
                self.t = loop_position(self.t, prev.elapsed().as_secs_f64(), l.primary().duration);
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
                                ctx.data_mut(|d| {
                                    d.insert_temp(
                                        Id::new("fps_label"),
                                        format!(
                                            "PREVIEW   /   {:.1} FPS",
                                            (n - 1) as f64 / start.elapsed().as_secs_f64()
                                        ),
                                    )
                                });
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
        CentralPanel::default()
            .frame(Frame::NONE.fill(ctx.style().visuals.panel_fill))
            .show(ctx, |ui| self.layout(ui));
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

#[test]
fn mouse_controls() {
    let ctx = Context::default();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap();
    let mut app = App::new(&ctx, &icon);
    app.change(
        None,
        Some(Clip {
            path: "sample.mp4".into(),
            w: 640,
            h: 360,
            fps: 30.,
            duration: 2.,
        }),
    );
    let frame = |app: &mut App, events| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1120., 700.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default()
                .frame(Frame::NONE)
                .show(ctx, |ui| app.layout(ui));
        });
    };
    frame(&mut app, vec![]);
    let click = |app: &mut App, pos, button| {
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
    };
    let preview = pos2(560., 250.);
    click(&mut app, preview, PointerButton::Primary);
    assert!(app.clock.is_some());
    click(&mut app, pos2(560., 662.), PointerButton::Primary);
    assert!(app.clock.is_none());
    click(&mut app, preview, PointerButton::Middle);
    assert!(app.params);
    app.layer = 1;
    click(&mut app, preview, PointerButton::Secondary);
    assert!(app.fx.layers[1].invert && !app.fx.layers[0].invert);
    click(&mut app, preview, PointerButton::Secondary);
    assert!(!app.fx.layers[1].invert);
}
