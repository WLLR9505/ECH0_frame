use crate::{fx::Fx, media::*, timing::*};
use std::{
    io::Write,
    path::PathBuf,
    process::Stdio,
    sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
};
#[derive(Default)]
pub struct Status {
    pub cancel: AtomicBool,
    pub percent: AtomicU32,
}
#[derive(Clone)]
pub struct Output {
    pub path: PathBuf,
    pub fps: f64,
    pub crf: i32,
    pub audio: bool,
}
pub fn encode(line: Timeline, fx: Fx, out: Output, status: &Status) -> Res<()> {
    let fail = |e: std::io::Error| e.to_string();
    if out.path.exists() {
        return Err("Arquivo existente. Escolha um novo nome.".into());
    }
    let tmp = tempfile::Builder::new()
        .suffix(".mp4")
        .tempfile_in(out.path.parent().ok_or("Destino inválido")?)
        .map_err(fail)?;
    let a = line.primary();
    let [w, h] = line.size;
    let mut cmd = tool("ffmpeg.exe");
    cmd.args([
        "-v",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pixel_format",
        "rgb24",
        "-video_size",
        &format!("{w}x{h}"),
        "-framerate",
        &out.fps.to_string(),
        "-i",
        "pipe:0",
    ]);
    if out.audio {
        cmd.args([
            "-itsoffset",
            &(if line.paired() {
                fx.delay[0] as f64
            } else {
                0.0
            } / a.fps)
                .to_string(),
            "-protocol_whitelist",
            "file",
            "-i",
        ])
        .arg(&a.path)
        .args(["-map", "0:v", "-map", "1:a:0?", "-c:a", "aac"]);
    }
    let mut encoder = Process(
        cmd.args([
            "-t",
            &a.duration.to_string(),
            "-vf",
            "pad=ceil(iw/2)*2:ceil(ih/2)*2",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            &out.crf.to_string(),
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(tmp.path())
        .stdin(Stdio::piped())
        .spawn()
        .map_err(fail)?,
    );
    let mut pair = Pair::default();
    let count = (a.duration * out.fps).ceil() as u64;
    for i in 0..count {
        if status.cancel.load(Relaxed) {
            return Err("Cancelado".into());
        }
        let frame = pair.render(&line, i as f64 / out.fps, &fx)?;
        encoder
            .0
            .stdin
            .as_mut()
            .unwrap()
            .write_all(&frame)
            .map_err(fail)?;
        status.percent.store((100 * i / count) as u32, Relaxed);
    }
    drop(encoder.0.stdin.take());
    if !encoder.0.wait().map_err(fail)?.success() {
        return Err("Erro ao codificar MP4. Verifique o espaço em disco.".into());
    }
    if status.cancel.load(Relaxed) {
        return Err("Cancelado".into());
    }
    tmp.persist_noclobber(out.path).map_err(|e| e.to_string())?;
    Ok(())
}
#[test]
#[ignore = "requires bundled FFmpeg"]
fn roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let generate = |name: &str, spec: &str| {
        let path = dir.path().join(name);
        assert!(
            tool("ffmpeg.exe")
                .args(["-v", "error", "-f", "lavfi", "-i", spec, "-c:v", "libx264"])
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        probe(path).unwrap()
    };
    let a = generate("a.mp4", "testsrc2=size=320x180:rate=30:duration=2");
    let b = generate("b.mkv", "testsrc2=size=144x192:rate=24:duration=1");
    let line = Timeline {
        clips: [a.clone(), b].map(Some),
        size: [320, 180],
    };
    let mut pair = Pair::default();
    let mut f = Fx::default();
    for i in 0..6 {
        f.mode = i;
        let img = pair.render(&line, 0.5, &f).unwrap();
        assert!(img.iter().any(|x| *x != 0));
    }
    let end = pair.render(&line, 2., &f).unwrap();
    pair.render(&line, 0., &f).unwrap();
    for i in 1..60 {
        pair.render(&line, i as f64 / 30., &f).unwrap();
    }
    assert_eq!(
        pair.render(&line, 2., &f)
            .unwrap()
            .iter()
            .zip(end)
            .filter(|(x, y)| **x != *y)
            .count(),
        0
    );
    let out = Output {
        path: dir.path().join("test.mp4"),
        fps: 30.,
        audio: false,
        crf: 18,
    };
    let s = Status::default();
    s.cancel.store(true, Relaxed);
    assert!(encode(line.clone(), f, out.clone(), &s).is_err());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    s.cancel.store(false, Relaxed);
    encode(line.clone(), f, out.clone(), &s).unwrap();
    let solo = Timeline::change(Some(&line), Some(0), None).unwrap();
    assert_eq!(solo.size, [144, 192]);
    let raw = pair.render(&solo, 0.5, &f).unwrap();
    assert_eq!(raw, pair.render(&solo, 0.5, &Fx::default()).unwrap());
    let mut inverted = f;
    inverted.layers[1].invert = true;
    let negative = pair.render(&solo, 0.5, &inverted).unwrap();
    assert!(raw.iter().zip(negative).all(|(a, b)| *a == 255 - b));
    let solo_path = dir.path().join("solo.mp4");
    encode(
        solo,
        f,
        Output {
            path: solo_path.clone(),
            ..out.clone()
        },
        &s,
    )
    .unwrap();
    let b = probe(solo_path).unwrap();
    assert_eq!((b.w, b.h), (144, 192));
    assert!(encode(line, f, out.clone(), &s).is_err());
    let c = probe(out.path).unwrap();
    assert_eq!((c.w, c.h, c.duration), (320, 180, 2.));
    let same = Timeline {
        clips: [a.clone(), a].map(Some),
        size: [320, 180],
    };
    let classic = Fx {
        mode: 0,
        delay: [0, 0],
        ..Default::default()
    };
    assert!(
        pair.render(&same, 1., &classic)
            .unwrap()
            .iter()
            .all(|v| *v == 128)
    );
}
#[test]
#[ignore = "requires bundled FFmpeg"]
fn audio_and_formats() {
    let dir = tempfile::tempdir().unwrap();
    let mov = dir.path().join("a.mov");
    let web = dir.path().join("b.webm");
    for (path, codec) in [(&mov, "libx264"), (&web, "libvpx-vp9")] {
        assert!(
            tool("ffmpeg.exe")
                .args([
                    "-v",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=size=128x96:rate=25:duration=1",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=duration=1",
                    "-c:v",
                    codec
                ])
                .arg(path)
                .status()
                .unwrap()
                .success()
        );
    }
    let line = Timeline {
        clips: [probe(mov).unwrap(), probe(web).unwrap()].map(Some),
        size: [127, 95],
    };
    let output = Output {
        path: dir.path().join("out.mp4"),
        fps: 24.,
        audio: true,
        crf: 20,
    };
    encode(
        line,
        Fx {
            delay: [3, -2],
            ..Default::default()
        },
        output.clone(),
        &Status::default(),
    )
    .unwrap();
    let c = probe(output.path.clone()).unwrap();
    assert_eq!((c.w, c.h, c.fps), (128, 96, 24.));
    let check = tool("ffmpeg.exe")
        .args(["-v", "error", "-xerror", "-i"])
        .arg(output.path)
        .args(["-map", "0:v", "-map", "0:a", "-f", "null", "-"])
        .status()
        .unwrap();
    assert!(check.success());
    assert!(probe(dir.path().join("invalid.mp4")).is_err());
}
