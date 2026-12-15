use std::{
    io::Read,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
};
pub type Res<T> = Result<T, String>;
pub fn tool(name: &str) -> Command {
    let mut dir = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    if cfg!(test)
        || (dir.starts_with(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"))
            && !dir.join(name).exists())
    {
        dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("dist")
            .join(env!("CARGO_PKG_VERSION"));
    }
    let mut c = Command::new(dir.join(name));
    c.creation_flags(0x08000000).stdin(Stdio::null());
    c
}
#[derive(Clone, PartialEq)]
pub struct Clip {
    pub path: PathBuf,
    pub w: usize,
    pub h: usize,
    pub fps: f64,
    pub duration: f64,
}
pub fn probe(path: PathBuf) -> Res<Clip> {
    let out = tool("ffprobe.exe")
        .args([
            "-v",
            "error",
            "-protocol_whitelist",
            "file",
            "-select_streams",
            "V:0",
            "-show_streams",
            "-show_format",
            "-of",
            "json",
            "-i",
        ])
        .arg(&path)
        .output()
        .map_err(|e| format!("ffprobe: {e}"))?;
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let s = &v["streams"][0];
    let mut w = s["width"].as_u64().unwrap_or_default() as usize;
    let mut h = s["height"].as_u64().unwrap_or_default() as usize;
    if s["side_data_list"].as_array().is_some_and(|a| {
        a.iter()
            .any(|m| m["rotation"].as_i64().unwrap_or(0).abs() == 90)
    }) {
        std::mem::swap(&mut w, &mut h);
    }
    let duration = [&s["duration"], &v["format"]["duration"]]
        .into_iter()
        .find_map(|x| x.as_str()?.parse::<f64>().ok())
        .unwrap_or_default();
    if w == 0
        || h == 0
        || w > 8192
        || h > 8192
        || w * h > 34000000
        || !(0.0..864000.).contains(&duration)
        || duration == 0.
    {
        return Err("Vídeo incompatível ou sem duração válida".into());
    }
    let fps = s["avg_frame_rate"]
        .as_str()
        .and_then(|r| {
            let (a, b) = r.split_once('/')?;
            Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?)
        })
        .filter(|f| (1.0..=240.).contains(f))
        .unwrap_or(30.);
    Ok(Clip {
        path,
        w,
        h,
        fps,
        duration,
    })
}
pub struct Process(pub Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[derive(Default)]
pub struct Reader {
    proc: Option<Process>,
    index: i64,
    pub rgb: Vec<u8>,
}
impl Reader {
    pub fn get(&mut self, c: &Clip, index: i64, fps: f64, [w, h]: [usize; 2]) -> Res<()> {
        if self.proc.is_none() || index < self.index || index - self.index > 24 {
            self.proc = None;
            let start = (index - 2).max(0);
            let filter = format!(
                "tpad=stop_mode=clone:stop_duration=2,fps={fps}:start_time=0:round=up,scale={w}:{h}:force_original_aspect_ratio=decrease:flags=bilinear,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,format=rgb24"
            );
            let child = tool("ffmpeg.exe")
                .args([
                    "-v",
                    "error",
                    "-xerror",
                    "-protocol_whitelist",
                    "file",
                    "-threads",
                    "1",
                    "-noaccurate_seek",
                    "-ss",
                    &(start as f64 / fps).to_string(),
                    "-i",
                ])
                .arg(&c.path)
                .args([
                    "-map",
                    "0:V:0",
                    "-filter_threads",
                    "1",
                    "-vf",
                    &filter,
                    "-f",
                    "rawvideo",
                    "pipe:1",
                ])
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|e| format!("FFmpeg: {e}"))?;
            self.proc = Some(Process(child));
            self.index = start - 1;
            self.rgb.resize(w * h * 3, 0);
        }
        let p = &mut self.proc.as_mut().unwrap().0;
        while self.index < index {
            if p.stdout
                .as_mut()
                .unwrap()
                .read_exact(&mut self.rgb)
                .is_err()
            {
                return Err(format!("Falha ao decodificar {}", c.path.display()));
            }
            self.index += 1;
        }
        Ok(())
    }
}
