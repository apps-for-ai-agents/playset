use super::Image;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread::JoinHandle;

pub fn ffmpeg_available() -> bool {
    Command::new("ffmpeg").arg("-version").stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false)
}

pub struct Mp4Writer {
    child: Child,
    stdin: Option<ChildStdin>,
    stderr: Option<JoinHandle<String>>,
    src_w: u32,
    src_h: u32,
    w: u32,
    h: u32,
    frames: u64,
}

fn tail(s: &str) -> String {
    let lines: Vec<&str> = s.lines().filter(|l| !l.trim().is_empty()).collect();
    let start = lines.len().saturating_sub(12);
    lines[start..].join("\n")
}

impl Mp4Writer {
    pub fn start(path: &Path, w: u32, h: u32, fps: f32, audio_wav: Option<&Path>) -> Result<Mp4Writer, String> {
        let (ew, eh) = (w & !1, h & !1);
        if ew < 2 || eh < 2 {
            return Err(format!("video size {w}x{h} is too small for H.264"));
        }
        let fps = if fps.is_finite() && fps > 0.0 { fps } else { 30.0 };
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s"]);
        cmd.arg(format!("{ew}x{eh}")).arg("-r").arg(format!("{fps}")).args(["-i", "-"]);
        if let Some(a) = audio_wav {
            cmd.arg("-i").arg(a);
        }
        cmd.args(["-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "18", "-preset", "medium", "-movflags", "+faststart"]);
        if audio_wav.is_some() {
            cmd.args(["-c:a", "aac", "-b:a", "160k", "-shortest"]);
        }
        cmd.arg(path);
        cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| format!("could not start ffmpeg: {e}"))?;
        let stdin = child.stdin.take();
        let mut err = child.stderr.take().ok_or("ffmpeg stderr unavailable")?;
        let stderr = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = err.read_to_string(&mut s);
            s
        });
        Ok(Mp4Writer { child, stdin, stderr: Some(stderr), src_w: w, src_h: h, w: ew, h: eh, frames: 0 })
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    fn fail(&mut self, what: String) -> String {
        drop(self.stdin.take());
        let _ = self.child.wait();
        let log = self.stderr.take().and_then(|j| j.join().ok()).unwrap_or_default();
        let t = tail(&log);
        if t.is_empty() {
            what
        } else {
            format!("{what}\n{t}")
        }
    }

    pub fn push(&mut self, img: &Image) -> Result<(), String> {
        let resized;
        let src = if img.w == self.src_w && img.h == self.src_h {
            img
        } else {
            resized = img.resize(self.src_w, self.src_h);
            &resized
        };
        let Some(stdin) = self.stdin.as_mut() else {
            return Err("ffmpeg already finished".into());
        };
        let row = self.w as usize * 4;
        let stride = src.w as usize * 4;
        let mut buf = Vec::with_capacity(row * self.h as usize);
        for y in 0..self.h as usize {
            buf.extend_from_slice(&src.rgba[y * stride..y * stride + row]);
        }
        if let Err(e) = stdin.write_all(&buf) {
            return Err(self.fail(format!("ffmpeg stopped reading frames: {e}")));
        }
        self.frames += 1;
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), String> {
        drop(self.stdin.take());
        let status = self.child.wait().map_err(|e| format!("ffmpeg: {e}"))?;
        let log = self.stderr.take().and_then(|j| j.join().ok()).unwrap_or_default();
        if status.success() {
            Ok(())
        } else {
            Err(format!("ffmpeg failed ({status})\n{}", tail(&log)))
        }
    }
}

impl Drop for Mp4Writer {
    fn drop(&mut self) {
        if self.stdin.take().is_some() {
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::{encode_wav, test_scene};

    #[test]
    fn writes_mp4_with_audio_when_ffmpeg_exists() {
        if !ffmpeg_available() {
            println!("mp4: ffmpeg not found, skipped");
            return;
        }
        let dir = std::env::temp_dir().join(format!("playset-media-mp4-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let wav = dir.join("a.wav");
        let samples: Vec<f32> = (0..48000).flat_map(|i| {
            let v = (i as f32 * 440.0 * std::f32::consts::TAU / 48000.0).sin() * 0.3;
            [v, v]
        }).collect();
        std::fs::write(&wav, encode_wav(&samples, 48000)).unwrap();
        let out = dir.join("c.mp4");
        let mut m = Mp4Writer::start(&out, 161, 91, 30.0, Some(&wav)).unwrap();
        for i in 0..30 {
            m.push(&test_scene(161, 91, i as f32 / 30.0)).unwrap();
        }
        assert_eq!(m.frames(), 30);
        m.finish().unwrap();
        let meta = std::fs::metadata(&out).unwrap();
        assert!(meta.len() > 1000);
        let probe = Command::new("ffprobe")
            .args(["-v", "error", "-show_entries", "stream=codec_name,width,height", "-of", "csv=p=0"])
            .arg(&out)
            .output();
        if let Ok(p) = probe {
            let s = String::from_utf8_lossy(&p.stdout).to_string();
            println!("mp4: {} bytes, ffprobe: {}", meta.len(), s.replace('\n', " | "));
            assert!(s.contains("h264,160,90"), "{s}");
            assert!(s.contains("aac"), "{s}");
        }
        let bad = Mp4Writer::start(&dir.join("no/such/dir/x.mp4"), 64, 64, 30.0, None);
        if let Ok(mut b) = bad {
            let mut r = Ok(());
            for _ in 0..200 {
                r = b.push(&Image::new(64, 64));
                if r.is_err() {
                    break;
                }
            }
            let fin = if r.is_ok() { b.finish() } else { r };
            assert!(fin.is_err());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
