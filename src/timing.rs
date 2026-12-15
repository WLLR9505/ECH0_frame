use crate::media::*;
#[derive(Clone, PartialEq)]
pub struct Timeline {
    pub clips: [Option<Clip>; 2],
    pub size: [usize; 2],
}
impl Timeline {
    pub fn primary(&self) -> &Clip {
        self.clips
            .iter()
            .flatten()
            .next()
            .expect("timeline requires a source")
    }
    pub fn paired(&self) -> bool {
        self.clips.iter().all(Option::is_some)
    }
    pub fn change(old: Option<&Self>, slot: Option<usize>, clip: Option<Clip>) -> Option<Self> {
        let mut clips = old.map(|l| l.clips.clone()).unwrap_or_default();
        match slot {
            Some(i) => clips[i] = clip,
            None if old.is_none() => clips = [clip.clone(), clip],
            None => clips[usize::from(clips[0].is_some())] = clip,
        }
        let a = clips.iter().flatten().next()?;
        let ratio = (960. / a.w as f64).min(540. / a.h as f64).min(1.);
        let size = [a.w, a.h].map(|n| ((n as f64 * ratio).round() as usize).max(1));
        Some(Self { clips, size })
    }
}
pub fn loop_position(t: f64, elapsed: f64, duration: f64) -> f64 {
    (t + elapsed).rem_euclid(duration)
}
#[test]
fn loop_wraps() {
    assert_eq!(loop_position(1.75, 0.25, 2.), 0.);
    assert_eq!(loop_position(1.75, 4.5, 2.), 0.25);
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
        let fps = line.primary().fps;
        for (i, r) in self.readers.iter_mut().enumerate() {
            let Some(c) = &line.clips[i] else { continue };
            if !line.paired() {
                r.get(c, sample(t, 0, fps, c.duration), fps, line.size)?;
                return Ok(if fx.layers[i].invert {
                    r.rgb.iter().map(|v| 255 - v).collect()
                } else {
                    r.rgb.clone()
                });
            }
            r.get(c, sample(t, fx.delay[i], fps, c.duration), fps, line.size)?;
        }
        let mut fx = *fx;
        for l in &mut fx.layers {
            l.x = (l.x as f64 * line.size[0] as f64 / line.primary().w as f64).round() as i32;
            l.y = (l.y as f64 * line.size[1] as f64 / line.primary().h as f64).round() as i32;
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
#[test]
fn slots() {
    let clip = |p: &str| Clip {
        path: p.into(),
        w: 640,
        h: 360,
        fps: 24.,
        duration: 5.,
    };
    let pair = Timeline::change(None, None, Some(clip("first"))).unwrap();
    assert!(pair.paired());
    for i in 0..2 {
        let solo = Timeline::change(Some(&pair), Some(i), None).unwrap();
        assert!(solo.clips[i].is_none());
        assert_eq!(solo.primary().path, clip("first").path);
        assert!(Timeline::change(Some(&solo), Some(1 - i), None).is_none());
        let restored = Timeline::change(Some(&solo), None, Some(clip("second"))).unwrap();
        assert_eq!(
            restored.clips[i].as_ref().unwrap().path,
            clip("second").path
        );
        assert!(restored.paired());
    }
}
