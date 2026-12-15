use super::*;
#[derive(Default, Copy, Clone, PartialEq)]
pub enum Mode {
    #[default]
    Auto,
    Day,
    Night,
}
impl Mode {
    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Day,
            Self::Day => Self::Night,
            Self::Night => Self::Auto,
        }
    }
    fn dark(self, hour: u16) -> bool {
        match self {
            Self::Auto => !(7..18).contains(&hour),
            Self::Day => false,
            Self::Night => true,
        }
    }
    pub fn apply(self, ctx: &Context) {
        let mut time = windows_sys::Win32::Foundation::SYSTEMTIME::default();
        if self == Self::Auto {
            // SAFETY: GetLocalTime initializes a writable SYSTEMTIME on this stack.
            unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut time) }
            ctx.request_repaint_after(Duration::from_millis(
                60000 - u64::from(time.wSecond) * 1000 - u64::from(time.wMilliseconds),
            ));
        }
        let dark = self.dark(time.wHour);
        if ctx.style().visuals.dark_mode == dark {
            return;
        }
        ctx.set_theme(if dark { Theme::Dark } else { Theme::Light });
        ctx.request_repaint();
    }
}
pub fn tone(dark: bool, v: u8) -> Color32 {
    Color32::from_gray(if dark { v } else { 255 - v })
}
pub fn setup(ctx: &Context) {
    if let Some(dir) = std::env::var_os("WINDIR")
        && let Ok(bytes) = std::fs::read(PathBuf::from(dir).join("Fonts/georgiai.ttf"))
    {
        let mut fonts = FontDefinitions::default();
        fonts
            .font_data
            .insert("editorial".into(), FontData::from_owned(bytes).into());
        fonts.families.insert(
            FontFamily::Name("editorial".into()),
            vec!["editorial".into()],
        );
        ctx.set_fonts(fonts);
        ctx.data_mut(|d| d.insert_temp(Id::new("serif"), true));
    }
    for theme in [Theme::Dark, Theme::Light] {
        let gray = |v| tone(theme == Theme::Dark, v);
        ctx.style_mut_of(theme, |s| {
            s.override_font_id = Some(FontId::monospace(14.));
            s.spacing.interact_size.y = 24.;
            s.spacing.slider_width = 165.;
            let v = &mut s.visuals;
            v.panel_fill = gray(0);
            v.window_fill = gray(20);
            v.window_corner_radius = CornerRadius::ZERO;
            v.selection.bg_fill = gray(95);
            v.selection.stroke = Stroke::new(1_f32, gray(255));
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
                let c = gray([20, 20, 62, 95, 60][i]);
                k.bg_fill = c;
                k.weak_bg_fill = c;
                k.bg_stroke = Stroke::new(1_f32, gray(51));
                k.fg_stroke.color = gray(255);
                k.corner_radius = CornerRadius::ZERO;
            }
        });
    }
}
pub fn cycle(index: usize, dy: f32) -> usize {
    let count = MODES.len();
    if dy > 0. {
        (index + count - 1) % count
    } else if dy < 0. {
        (index + 1) % count
    } else {
        index
    }
}
#[test]
fn transitions() {
    assert!(Mode::Auto.dark(6));
    assert!(!Mode::Auto.dark(7));
    assert!(!Mode::Auto.dark(17));
    assert!(Mode::Auto.dark(18));
    assert!(!Mode::Auto.next().dark(22));
    assert!(Mode::Day.next().dark(12));
    assert!(Mode::Night.next() == Mode::Auto);
    assert_eq!(MODES[Fx::default().mode], "PH0SPH0R");
    assert_eq!(cycle(0, 1.), 5);
    assert_eq!(cycle(5, -1.), 0);
}
