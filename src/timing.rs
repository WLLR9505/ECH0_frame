use crate::media::*;
#[derive(Clone, PartialEq)]
pub struct Timeline {
    pub clips: [Clip; 2],
    pub size: [usize; 2],
}
pub fn sample(t: f64, delay: i32, fps: f64, duration: f64) -> i64 {
    ((t * fps + 1e-7).floor() as i64 - delay as i64)
        .clamp(0, ((duration * fps - 1e-6).ceil() as i64 - 1).max(0))
}
#[derive(Default)]
pub struct Pair {
    pub readers: [Reader; 2],
    last: Option<Timeline>,
}
impl Pair {
    pub fn render(&mut self, line: &Timeline, t: f64, fx: &crate::fx::Fx) -> Res<Vec<u8>> {
        if self.last.as_ref() != Some(line) {
            self.readers = Default::default();
            self.last = Some(line.clone());
        }
        let fps = line.clips[0].fps;
        for (i, r) in self.readers.iter_mut().enumerate() {
            let c = &line.clips[i];
            r.get(c, sample(t, fx.delay[i], fps, c.duration), fps, line.size)?;
        }
        let mut fx = *fx;
        for l in &mut fx.layers {
            l.x = (l.x as f64 * line.size[0] as f64 / line.clips[0].w as f64).round() as i32;
            l.y = (l.y as f64 * line.size[1] as f64 / line.clips[0].h as f64).round() as i32;
        }
        Ok(fx.mix(&self.readers[0].rgb, &self.readers[1].rgb, line.size))
    }
}
#[test]
fn limits() {
    assert_eq!(sample(0., 3, 30., 2.), 0);
    assert_eq!(sample(1., -3, 30., 2.), 33);
    assert_eq!(sample(5., 0, 30., 2.), 59);
}
