pub const MODES: [&str; 6] = [
    "EXTRACTION",
    "DIFFERENCE",
    "CHROMATIC",
    "THERMAL",
    "PH0SPH0R",
    "ANAGLYPH",
];
#[derive(Default, Clone, Copy, PartialEq)]
pub struct Layer {
    pub x: i32,
    pub y: i32,
    pub hue: f32,
    pub invert: bool,
    pub gray: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub struct Fx {
    pub mode: usize,
    pub delay: [i32; 2],
    pub opacity: f32,
    pub gain: f32,
    pub layers: [Layer; 2],
}
impl Default for Fx {
    fn default() -> Self {
        Self {
            mode: 4,
            delay: [0, 3],
            opacity: 0.5,
            gain: 1.,
            layers: Default::default(),
        }
    }
}
impl Layer {
    fn pixel(self, src: &[u8], x: i32, y: i32, w: i32, h: i32, (sn, cs): (f32, f32)) -> [f32; 3] {
        let (x, y) = (x - self.x, y - self.y);
        if x < 0 || x >= w || y < 0 || y >= h {
            return [0.; 3];
        }
        let i = ((y * w + x) * 3) as usize;
        let mut p = [src[i] as f32, src[i + 1] as f32, src[i + 2] as f32];
        if self.gray {
            p = [luma(p); 3]
        } else if self.hue != 0. {
            let avg = p.iter().sum::<f32>() / 3.;
            p = std::array::from_fn(|i| {
                (avg + cs * (p[i] - avg) + sn * (p[(i + 2) % 3] - p[(i + 1) % 3]) * 0.57735026)
                    .clamp(0., 255.)
            });
        }
        if self.invert {
            p = p.map(|v| 255. - v)
        }
        p
    }
}
fn luma([r, g, b]: [f32; 3]) -> f32 {
    0.299 * r + 0.587 * g + 0.114 * b
}
impl Fx {
    pub fn mix(&self, a: &[u8], b: &[u8], [w, h]: [usize; 2]) -> Vec<u8> {
        let mut result = Vec::with_capacity(w * h * 3);
        let o = self.opacity.clamp(0., 1.);
        let angles = self.layers.map(|l| l.hue.to_radians().sin_cos());
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let p = self.layers[0].pixel(a, x, y, w as i32, h as i32, angles[0]);
                let q = self.layers[1].pixel(b, x, y, w as i32, h as i32, angles[1]);
                let d: [f32; 3] = std::array::from_fn(|i| (p[i] - q[i]).abs());
                let color = match self.mode {
                    0 => std::array::from_fn(|i| p[i] * (1. - o) + (255. - q[i]) * o),
                    1 => d,
                    2 => {
                        let v = luma(p) - luma(q);
                        [v.max(0.), d[1], (-v).max(0.)]
                    }
                    3 => {
                        let t = luma(d) * 4.;
                        [t - 255., t - 510., (255. - (t - 255.).abs()).max(t - 765.)]
                    }
                    4 => [0., (luma(p) - luma(q)).abs(), 0.],
                    _ => [p[0], q[1], q[2]],
                };
                result.extend(color.map(|v| (v * self.gain.clamp(0., 4.) + 0.5) as u8));
            }
        }
        result
    }
}
#[test]
fn classic() {
    let mut f = Fx {
        mode: 0,
        ..Default::default()
    };
    let a = [12, 45, 198];
    assert_eq!(f.mix(&a, &a, [1, 1]), [128; 3]);
    f.mode = 1;
    assert_eq!(f.mix(&a, &a, [1, 1]), [0; 3]);
    f.gain = -1.;
    assert_eq!(f.mix(&a, &[0; 3], [1, 1]), [0; 3]);
}
