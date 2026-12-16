//! Media operations for Fala. No Python interpreter is needed by this crate.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    env, ffi::{OsStr, OsString}, fs, io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf}, process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering}, thread, time::Duration,
};

pub type Result<T> = std::result::Result<T, String>;
pub const FORMATS: &[&str] = &["mp4","best","mp3","m4a","aac","opus","vorbis","flac","wav","alac"];
const LOSSY: &[&str] = &["mp3","m4a","aac","opus","vorbis"];
const COVER: &[&str] = &["best","mp3","m4a","opus","vorbis","flac","alac"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub title: String,
    pub channel: String,
    pub duration: Option<f64>,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub codec: String,
    pub quality: String,
    pub height: u32,
    pub tags: bool,
    pub playlist: bool,
}

impl Profile {
    pub fn validate(&self) -> Result<()> {
        if !FORMATS.contains(&self.codec.as_str()) { return Err("checkFormat".into()); }
        if LOSSY.contains(&self.codec.as_str()) &&
            !["0","96","128","192","256","320"].contains(&self.quality.as_str()) {
            return Err("Invalid audio quality".into());
        }
        if ![0,480,720,1080,1440,2160].contains(&self.height) {
            return Err("Invalid video height".into());
        }
        Ok(())
    }
    pub fn name(&self) -> String {
        if LOSSY.contains(&self.codec.as_str()) {
            if self.quality == "0" { format!("{}-v0", self.codec) }
            else { format!("{}-{}k", self.codec, self.quality) }
        } else if self.codec == "mp4" && self.height != 0 {
            format!("mp4-{}p", self.height)
        } else { self.codec.clone() }
    }
}

fn executable(name: &str) -> OsString {
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_owned() };
    if let Some(path) = env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(&file))) {
        if path.is_file() { return path.into_os_string(); }
    }
    file.into()
}

fn command(name: &str) -> Command {
    let mut cmd = Command::new(executable(name));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

fn sanitize(message: &str) -> String {
    let urls = regex::Regex::new(r"(?i)https?://\S+").expect("fixed regex");
    urls.replace_all(message, "[URL]").chars().take(500).collect()
}

fn run(mut cmd: Command, cancel: &AtomicBool) -> Result<String> {
    if cancel.load(Ordering::Acquire) { return Err("cancelled".into()); }
    let mut stdout = tempfile::tempfile().map_err(|e| e.to_string())?;
    let mut stderr = tempfile::tempfile().map_err(|e| e.to_string())?;
    cmd.stdin(Stdio::null())
        .stdout(Stdio::from(stdout.try_clone().map_err(|e| e.to_string())?))
        .stderr(Stdio::from(stderr.try_clone().map_err(|e| e.to_string())?));
    let mut child = cmd.spawn().map_err(|e| format!("Cannot start media tool: {e}"))?;
    let status = loop {
        if cancel.load(Ordering::Acquire) {
            #[cfg(windows)]
            {
                let _ = command("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"])
                    .stdout(Stdio::null()).stderr(Stdio::null()).status();
            }
            let _ = child.kill();
            let _ = child.wait();
            return Err("cancelled".into());
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? { break status; }
        thread::sleep(Duration::from_millis(100));
    };
    if !status.success() {
        stderr.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        stderr.take(65536).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        return Err(sanitize(&format!("{status}: {}", String::from_utf8_lossy(&bytes))));
    }
    stdout.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    stdout.take(32 * 1024 * 1024 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > 32 * 1024 * 1024 { return Err("Media tool output too large".into()); }
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

pub fn tools_available() -> bool {
    ["ffmpeg","ffprobe"].iter().all(|name| command(name).arg("-version")
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .status().map(|s| s.success()).unwrap_or(false))
}

fn ffmpeg_location() -> Option<PathBuf> {
    let path = PathBuf::from(executable("ffmpeg"));
    if path.is_absolute() && PathBuf::from(executable("ffprobe")).parent() == path.parent() {
        path.parent().map(Path::to_owned)
    } else { None }
}

pub fn is_http(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    s.starts_with("https://") || s.starts_with("http://")
}

pub fn search_target(query: &str, source: &str, limit: u32) -> Result<String> {
    let query = query.trim();
    if query.is_empty() { return Err("Empty query".into()); }
    if is_http(query) { return Ok(query.into()); }
    let prefix = match source { "youtube" => "ytsearch", "soundcloud" => "scsearch", _ => return Err("Unknown source".into()) };
    Ok(format!("{prefix}{limit}:{query}"))
}

pub fn duration_label(seconds: Option<f64>) -> String {
    let Some(s) = seconds.filter(|s| s.is_finite() && *s > 0.0) else { return String::new(); };
    let s = s as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s/3600, s/60%60, s%60) }
    else { format!("{}:{:02}", s/60, s%60) }
}

pub fn resolve(query: &str, source: &str, cancel: &AtomicBool) -> Result<Vec<Item>> {
    let target = search_target(query, source, 15)?;
    let mut cmd = command("yt-dlp");
    cmd.args(["--ignore-config","--skip-download","--flat-playlist","--dump-single-json",
        "--no-warnings","--playlist-end","200","--", &target]);
    let raw = run(cmd, cancel)?;
    let info: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let entries = info.get("entries").and_then(Value::as_array);
    let list: Vec<&Value> = match entries {
        Some(entries) => entries.iter().take(200).collect(),
        None => vec![&info],
    };
    Ok(list.into_iter().filter_map(|e| {
        let field = |key| e.get(key).and_then(Value::as_str);
        let url = ["webpage_url","url","original_url"].iter()
            .filter_map(|key| field(*key)).find(|u| is_http(u))?;
        Some(Item {
            title: field("title").unwrap_or(url).into(),
            channel: field("channel").or_else(|| field("uploader")).unwrap_or("").into(),
            duration: e.get("duration").and_then(Value::as_f64),
            url: url.into(),
        })
    }).collect())
}

pub fn download_args(profile: &Profile, output: &Path) -> Result<Vec<OsString>> {
    profile.validate()?;
    let mut args: Vec<OsString> = ["--ignore-config","--no-overwrites","--windows-filenames",
        "--no-progress","--print","after_move:%(filepath)j","--no-simulate","-o"]
        .into_iter().map(OsString::from).collect();
    args.push(output.join(format!("%(title).120s [%(extractor_key)s-%(id)s] [{}].%(ext)s", profile.name())).into_os_string());
    if !profile.playlist { args.push("--no-playlist".into()); }
    if let Some(dir) = ffmpeg_location() { args.extend([OsString::from("--ffmpeg-location"),dir.into_os_string()]); }
    let mut add = |values: &[&str]| args.extend(values.iter().map(OsString::from));
    if profile.codec == "mp4" {
        let cap = if profile.height == 0 { String::new() } else { format!("[height<={}]", profile.height) };
        let selection = format!("bv[ext=mp4][vcodec^=avc1]{cap}+ba[ext=m4a]/b[ext=mp4][vcodec^=avc1]{cap}/bv[ext=mp4]{cap}+ba[ext=m4a]/b[ext=mp4]{cap}/bv{cap}+ba/b{cap}");
        add(&["-f", &selection, "--merge-output-format","mp4","--remux-video","mp4"]);
    } else {
        add(&["-f","bestaudio/best","-x","--audio-format",&profile.codec]);
        if LOSSY.contains(&profile.codec.as_str()) { add(&["--audio-quality",&profile.quality]); }
        if profile.tags && COVER.contains(&profile.codec.as_str()) {
            add(&["--embed-metadata","--embed-thumbnail","--convert-thumbnails","jpg"]);
        }
    }
    Ok(args)
}

pub fn download(url: &str, output: &Path, profile: &Profile, cancel: &AtomicBool) -> Result<Vec<PathBuf>> {
    if !is_http(url) && !url.starts_with("ytsearch1:") { return Err("Invalid download target".into()); }
    fs::create_dir_all(output).map_err(|e| e.to_string())?;
    let output = output.canonicalize().map_err(|e| e.to_string())?;
    let mut cmd = command("yt-dlp");
    cmd.args(download_args(profile, &output)?).arg("--").arg(url);
    let raw = run(cmd, cancel)?;
    let paths: Vec<PathBuf> = raw.lines().filter_map(|line| serde_json::from_str::<String>(line).ok())
        .map(PathBuf::from).filter_map(|p| p.canonicalize().ok())
        .filter(|p| p.is_file() && p.starts_with(&output)).collect();
    if paths.is_empty() { Err("noOutput".into()) } else { Ok(paths) }
}

fn encoder(codec: &str) -> Result<(&'static str, &'static str)> {
    match codec {
        "mp3" => Ok(("libmp3lame","mp3")), "m4a" => Ok(("aac","m4a")),
        "aac" => Ok(("aac","aac")), "opus" => Ok(("libopus","opus")),
        "vorbis" => Ok(("libvorbis","ogg")), "flac" => Ok(("flac","flac")),
        "wav" => Ok(("pcm_s16le","wav")), "alac" => Ok(("alac","m4a")),
        _ => Err("checkFormat".into()),
    }
}

pub fn convert(source: &Path, folder: &Path, profile: &Profile, cancel: &AtomicBool) -> Result<PathBuf> {
    profile.validate()?;
    if !source.is_file() || !source.extension().and_then(OsStr::to_str).is_some_and(|e| e.eq_ignore_ascii_case("mp4")) {
        return Err("Expected an existing MP4 file".into());
    }
    let (encoder, ext) = encoder(&profile.codec)?;
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let temp = tempfile::tempdir_in(folder).map_err(|e| e.to_string())?;
    let output = temp.path().join(format!("audio.{ext}"));
    let mut cmd = command("ffmpeg");
    cmd.args(["-nostdin","-v","error","-i"]).arg(source)
        .args(["-map","0:a:0","-vn","-c:a",encoder]);
    if LOSSY.contains(&profile.codec.as_str()) {
        if profile.quality == "0" { cmd.args(["-q:a","0"]); }
        else { cmd.args(["-b:a", &format!("{}k", profile.quality)]); }
    }
    cmd.arg(&output);
    run(cmd, cancel)?;
    if cancel.load(Ordering::Acquire) { return Err("cancelled".into()); }
    let stem = source.file_stem().ok_or("Missing filename")?.to_string_lossy();
    for index in 1..=10000 {
        let name = if index == 1 { format!("{stem}.{ext}") } else { format!("{stem} ({index}).{ext}") };
        let target = folder.join(name);
        // Hard links publish the completed file without overwriting an existing export.
        match fs::hard_link(&output, &target) {
            Ok(()) => return Ok(target),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("Too many existing exports".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile(codec: &str) -> Profile {
        Profile {codec:codec.into(),quality:"192".into(),height:0,tags:true,playlist:false}
    }
    #[test] fn profiles_do_not_collide() {
        assert_ne!(profile("mp4").name(),profile("mp3").name());
        assert_eq!(profile("mp3").name(),"mp3-192k");
    }
    #[test] fn rejects_invalid_quality() {
        let mut p = profile("mp3"); p.quality = "--bad".into(); assert!(p.validate().is_err());
    }
    #[test] fn queries() {
        assert_eq!(search_target("test","soundcloud",15).unwrap(),"scsearch15:test");
        assert_eq!(duration_label(Some(3661.0)),"1:01:01");
    }
    #[test] fn logs_redact_urls() {
        assert_eq!(sanitize("error https://example.invalid/?token=private"),"error [URL]");
    }
    #[test] fn video_cap_and_codec_preference() {
        let mut p = profile("mp4"); p.height = 1080;
        let args = download_args(&p, Path::new("out")).unwrap();
        assert!(args.iter().any(|a| a.to_string_lossy().contains("[vcodec^=avc1][height<=1080]")));
    }
}
