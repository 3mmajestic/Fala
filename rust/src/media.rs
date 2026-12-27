//! Media operations for Fala. No Python interpreter is needed by this crate.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    env, ffi::{OsStr, OsString}, fs, io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf}, process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering}, thread, time::{Duration, Instant},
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

fn executable(name: &str) -> Option<PathBuf> {
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_owned() };
    let adjacent = env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(&file)));
    adjacent.into_iter()
        .chain(env::var_os("PATH").into_iter().flat_map(|p| env::split_paths(&p).collect::<Vec<_>>())
            .filter(|p| p.is_absolute()).map(|d| d.join(&file)))
        .find(|path| path.is_file())
}

/// Bitdefender gives Chrome an SSLKEYLOGFILE on its own virtual disk, and Fala
/// inherits it when it is opened from the browser. yt-dlp cannot open that file
/// and then fails every HTTPS request. Media tools never need to log TLS keys.
fn drop_tls_key_log(cmd: &mut Command) {
    cmd.env_remove("SSLKEYLOGFILE");
}

fn command(name: &str) -> Result<Command> {
    // Fail closed rather than inventing an executable path or searching the cwd.
    let path=executable(name).ok_or_else(||format!("toolMissing:{name}"))?;
    let mut cmd = Command::new(path);
    drop_tls_key_log(&mut cmd);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    Ok(cmd)
}

#[cfg(windows)]
struct Job(windows_sys::Win32::Foundation::HANDLE);
#[cfg(windows)]
impl Job {
    fn attach(child: &Child) -> Option<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        // SAFETY: the job is owned by this guard; the child handle is borrowed.
        unsafe {
            let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if handle.is_null() { return None; }
            let job = Self(handle);
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(handle, JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                std::mem::size_of_val(&limits) as u32) == 0 { return None; }
            if AssignProcessToJobObject(handle, child.as_raw_handle().cast()) == 0 { return None; }
            Some(job)
        }
    }
}
#[cfg(windows)]
impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: this guard owns exactly one live job handle.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0); }
    }
}

fn terminate_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Some(root)=env::var_os("SystemRoot").map(PathBuf::from).filter(|p|p.is_absolute()) {
            let _=Command::new(root.join("System32").join("taskkill.exe"))
                .creation_flags(0x08000000).args(["/PID",&child.id().to_string(),"/T","/F"])
                .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        }
    }
    #[cfg(unix)]
    {
        // SAFETY: children are started in their own process group.
        unsafe { libc::kill(-(child.id() as i32),libc::SIGKILL); }
    }
    let _=child.kill();
    let _=child.wait();
}

fn sanitize(message: &str) -> String {
    static URLS:std::sync::OnceLock<regex::Regex>=std::sync::OnceLock::new();
    URLS.get_or_init(||regex::Regex::new(r"(?i)https?://\S+").expect("fixed regex"))
        .replace_all(message,"[URL]").chars().filter(|c|!c.is_control()).take(500).collect()
}

fn parse_progress(line: &str) -> Option<(&'static str, Option<u8>)> {
    let line=line.trim();
    if let Some(raw)=line.strip_prefix("FALA_PROGRESS:") {
        let pct=raw.trim().trim_end_matches('%').trim().parse::<f64>().ok()
            .filter(|p|p.is_finite()&&(0.0..=100.0).contains(p)).map(|p|p.round() as u8);
        return Some(("downloading",pct));
    }
    if line=="FALA_PROCESSING" { return Some(("processing",None)); }
    None
}

/// The line that explains a failure. yt-dlp ends with a summary that only counts
/// "unexpected error(s)"; the cause is in the lines before it.
fn error_line(output: &str) -> &str {
    let mut lines=output.lines().rev().map(str::trim).filter(|line|!line.is_empty()&&parse_progress(line).is_none());
    let last=lines.next().unwrap_or("");
    if !last.contains("unexpected error(s)") {return last;}
    lines.find(|line|line.contains("Unexpected error:"))
        .map(|line|line.split("; please report this issue").next().unwrap_or(line)).unwrap_or(last)
}

#[derive(Default)]
struct Tail { pending:Vec<u8> }
impl Tail {
    fn read(&mut self, file:&mut fs::File, notify:&mut impl FnMut(&str,Option<u8>)) -> Result<()> {
        let mut bytes=[0u8;8192];
        // Bound each pass so a noisy subprocess cannot starve cancellation.
        for _ in 0..8 {
            let count=file.read(&mut bytes).map_err(|e|e.to_string())?;
            if count==0 {break;}
            for &byte in &bytes[..count] {
                if byte==b'\n' {
                    if let Some((status,pct))=parse_progress(&String::from_utf8_lossy(&self.pending)) {notify(status,pct);}
                    self.pending.clear();
                } else if self.pending.len()<65536 {self.pending.push(byte);}
            }
        }
        Ok(())
    }
}

fn run(cmd:Command,cancel:&AtomicBool)->Result<String> {
    run_observed(cmd,cancel,None,|_,_|{})
}

fn run_observed(cmd: Command, cancel: &AtomicBool, timeout:Option<Duration>, notify:impl FnMut(&str,Option<u8>)) -> Result<String> {
    let (output,failure)=run_captured(cmd,cancel,timeout,notify)?;
    match failure {Some(e)=>Err(e),None=>Ok(output)}
}

/// Returns the output together with the tool's own failure, if any. A failed
/// playlist download still reports the files that it finished.
fn run_captured(mut cmd: Command, cancel: &AtomicBool, timeout:Option<Duration>, mut notify:impl FnMut(&str,Option<u8>)) -> Result<(String,Option<String>)> {
    if cancel.load(Ordering::Acquire) { return Err("cancelled".into()); }
    let stdout=tempfile::NamedTempFile::new().map_err(|e|e.to_string())?;
    let stderr=tempfile::NamedTempFile::new().map_err(|e|e.to_string())?;
    // Separate opens give the parent its own read cursor; never seek a shared writer.
    let mut out_reader=stdout.reopen().map_err(|e|e.to_string())?;
    let mut err_reader=stderr.reopen().map_err(|e|e.to_string())?;
    cmd.stdin(Stdio::null()).stdout(Stdio::from(stdout.reopen().map_err(|e|e.to_string())?))
        .stderr(Stdio::from(stderr.reopen().map_err(|e|e.to_string())?));
    let mut child=cmd.spawn().map_err(|e|format!("Cannot start media tool: {e}"))?;
    #[cfg(windows)]
    let job=Job::attach(&child);
    let started=Instant::now();
    let mut out_tail=Tail::default();
    let mut err_tail=Tail::default();
    let result=(||->Result<std::process::ExitStatus>{
        loop {
            if cancel.load(Ordering::Acquire){return Err("cancelled".into());}
            if timeout.is_some_and(|limit|started.elapsed()>=limit){return Err("searchTimeout".into());}
            out_tail.read(&mut out_reader,&mut notify)?;
            err_tail.read(&mut err_reader,&mut notify)?;
            if stdout.as_file().metadata().map_err(|e|e.to_string())?.len()>32*1024*1024 ||
                stderr.as_file().metadata().map_err(|e|e.to_string())?.len()>32*1024*1024 {
                return Err("Media tool output too large".into());
            }
            if let Some(status)=child.try_wait().map_err(|e|e.to_string())?{
                let _=out_tail.read(&mut out_reader,&mut notify);
                let _=err_tail.read(&mut err_reader,&mut notify);
                return Ok(status);
            }
            thread::sleep(Duration::from_millis(100));
        }
    })();
    let status=match result{
        Ok(status)=>status,
        Err(e)=>{
            #[cfg(windows)]
            if job.is_some(){drop(job);let _=child.wait();return Err(e);}
            terminate_tree(&mut child);
            return Err(e);
        }
    };
    #[cfg(windows)]
    drop(job);
    let mut failure=None;
    if !status.success(){
        let mut errors=stderr.reopen().map_err(|e|e.to_string())?;
        let len=errors.metadata().map_err(|e|e.to_string())?.len();
        errors.seek(SeekFrom::Start(len.saturating_sub(8192))).map_err(|e|e.to_string())?;
        let mut bytes=Vec::new();errors.take(8192).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
        let msg=String::from_utf8_lossy(&bytes);
        failure=Some(sanitize(&format!("{status}: {}",error_line(&msg))));
    }
    let mut bytes=Vec::new();
    stdout.reopen().map_err(|e|e.to_string())?.take(32*1024*1024+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len()>32*1024*1024 {return Err("Media tool output too large".into());}
    match String::from_utf8(bytes) {
        Ok(output)=>Ok((output,failure)),
        Err(e)=>Err(failure.unwrap_or_else(||e.to_string())),
    }
}

pub fn tools_available() -> bool {
    ["ffmpeg","ffprobe"].iter().all(|name| executable(name).is_some())
}

fn ffmpeg_location() -> Option<PathBuf> {
    let path=executable("ffmpeg")?;
    let probe=executable("ffprobe")?;
    if path.parent()==probe.parent(){path.parent().map(Path::to_owned)}else{None}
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
    let mut cmd = command("yt-dlp")?;
    cmd.args(["--ignore-config","--no-plugin-dirs","--skip-download","--flat-playlist","--dump-single-json",
        "--no-warnings","--socket-timeout","20","--retries","2","--extractor-retries","2","--playlist-end","200","--", &target]);
    let raw = run_observed(cmd,cancel,Some(Duration::from_secs(120)),|_,_|{})?;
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
            title: field("title").unwrap_or("Untitled").into(),
            channel: field("channel").or_else(|| field("uploader")).unwrap_or("").into(),
            duration: e.get("duration").and_then(Value::as_f64),
            url: url.into(),
        })
    }).collect())
}

pub fn download_args(profile: &Profile, output: &Path) -> Result<Vec<OsString>> {
    profile.validate()?;
    let mut args: Vec<OsString> = ["--ignore-config","--no-plugin-dirs","--no-overwrites","--windows-filenames",
        "--progress","--newline","--color","never","--progress-delta","0.3",
        "--progress-template","download:FALA_PROGRESS:%(progress._percent_str)s",
        "--progress-template","postprocess:FALA_PROCESSING",
        "--socket-timeout","20","--retries","3","--fragment-retries","3",
        "--print","after_move:%(filepath)j","--no-simulate","-P"]
        .into_iter().map(OsString::from).collect();
    // A folder may legitimately contain percent signs. Keep it outside the template.
    args.push(output.as_os_str().to_owned());
    args.push("-o".into());
    args.push(format!("%(title).120s [%(extractor_key)s-%(id)s] [{}].%(ext)s",profile.name()).into());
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
    download_observed(url,output,profile,cancel,|_,_|{})
}

pub fn download_observed(url: &str, output: &Path, profile: &Profile, cancel: &AtomicBool, notify:impl FnMut(&str,Option<u8>)) -> Result<Vec<PathBuf>> {
    if cancel.load(Ordering::Acquire){return Err("cancelled".into());}
    profile.validate()?;
    if !is_http(url) && !url.starts_with("ytsearch1:") { return Err("Invalid download target".into()); }
    let mut cmd = command("yt-dlp")?;
    fs::create_dir_all(output).map_err(|e| e.to_string())?;
    let output = output.canonicalize().map_err(|e| e.to_string())?;
    // Keep every intermediate (including metadata and thumbnails) in an
    // owned per-download directory on the destination filesystem. Only
    // yt-dlp's reported final files are published. Never sweep user folders.
    let workspace=tempfile::Builder::new().prefix(".fala-download-").tempdir_in(&output).map_err(|e|e.to_string())?;
    let staging=workspace.path().canonicalize().map_err(|e|e.to_string())?;
    cmd.args(download_args(profile, &staging)?).arg("--").arg(url);
    let (raw,failure)=run_captured(cmd,cancel,None,notify)?;
    // One broken playlist entry must not discard the entries that succeeded.
    if let Some(e)=failure.as_ref().filter(|_|!profile.playlist){return Err(e.clone());}
    if cancel.load(Ordering::Acquire){return Err("cancelled".into());}
    let mut paths=Vec::new();
    let mut seen=std::collections::HashSet::new();
    for path in raw.lines().filter_map(|line|serde_json::from_str::<String>(line).ok())
        .map(PathBuf::from).filter_map(|p|p.canonicalize().ok()){
        if path.parent()!=Some(staging.as_path())||!path.is_file()||!seen.insert(path.clone()){continue;}
        paths.push(path);
    }
    if paths.is_empty(){return Err(failure.unwrap_or_else(||"noOutput".into()));}
    let mut published=Vec::new();
    for path in paths{
        // Once a complete file has been published, preserve it even if a
        // later playlist item fails. This avoids deleting valid media.
        published.push(publish_download(&path,&output,cancel)?);
    }
    // TempDir removes only our own workspace after yt-dlp/FFmpeg has stopped.
    // On power loss or forced termination it can remain; never auto-sweep it.
    if let Some(e)=failure{return Err(format!("{e} (files saved: {})",published.len()));}
    Ok(published)
}

fn publish_download(source:&Path,folder:&Path,cancel:&AtomicBool)->Result<PathBuf>{
    let name=source.file_name().ok_or("Missing filename")?;
    let stem=source.file_stem().ok_or("Missing filename")?.to_string_lossy();
    let ext=source.extension().map(|e|e.to_string_lossy());
    for index in 1..=10000{
        if cancel.load(Ordering::Acquire){return Err("cancelled".into());}
        let target=if index==1{folder.join(name)}else{
            let suffix=ext.as_ref().map(|e|format!(".{e}")).unwrap_or_default();
            folder.join(format!("{stem} ({index}){suffix}"))
        };
        match fs::hard_link(source,&target){
            Ok(())=>return Ok(target),
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
            Err(_)=>{
                // Copy only into an exclusively created file (e.g. exFAT).
                let mut src=fs::File::open(source).map_err(|e|e.to_string())?;
                match fs::OpenOptions::new().write(true).create_new(true).open(&target){
                    Ok(mut dst)=>{
                        let result=(||->Result<()>{
                            let mut buf=[0u8;65536];
                            loop{
                                if cancel.load(Ordering::Acquire){return Err("cancelled".into());}
                                let n=src.read(&mut buf).map_err(|e|e.to_string())?;
                                if n==0{break;}
                                dst.write_all(&buf[..n]).map_err(|e|e.to_string())?;
                            }
                            dst.sync_all().map_err(|e|e.to_string())?;
                            if cancel.load(Ordering::Acquire){return Err("cancelled".into());}
                            Ok(())
                        })();
                        drop(dst);
                        if let Err(e)=result{let _=fs::remove_file(&target);return Err(e);}
                        return Ok(target);
                    }
                    Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
                    Err(e)=>return Err(e.to_string()),
                }
            }
        }
    }
    Err("Too many existing exports".into())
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
    if cancel.load(Ordering::Acquire){return Err("cancelled".into());}
    profile.validate()?;
    if !source.is_file() || !source.extension().and_then(OsStr::to_str).is_some_and(|e| e.eq_ignore_ascii_case("mp4")) {
        return Err("Expected an existing MP4 file".into());
    }
    let (encoder, ext) = encoder(&profile.codec)?;
    let source=source.canonicalize().map_err(|e|e.to_string())?;
    let mut cmd=command("ffmpeg")?;
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let temp = tempfile::tempdir_in(folder).map_err(|e| e.to_string())?;
    let output = temp.path().join(format!("audio.{ext}"));
    // Local MP4 conversion must not open network protocols. This is not a sandbox.
    cmd.args(["-nostdin","-v","error","-protocol_whitelist","file","-f","mov","-i"]).arg(&source)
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
        // Fast atomic publication on NTFS; copy without overwrite on FAT/exFAT.
        match fs::hard_link(&output,&target) {
            Ok(())=>return Ok(target),
            Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
            Err(_)=>{
                let mut src=fs::File::open(&output).map_err(|e|e.to_string())?;
                match fs::OpenOptions::new().write(true).create_new(true).open(&target) {
                    Ok(mut dst)=>{
                        let result=(||->Result<()>{
                            let mut buf=[0u8;65536];
                            loop{
                                if cancel.load(Ordering::Acquire){return Err("cancelled".into());}
                                let n=src.read(&mut buf).map_err(|e|e.to_string())?;
                                if n==0{break;}
                                dst.write_all(&buf[..n]).map_err(|e|e.to_string())?;
                            }
                            dst.sync_all().map_err(|e|e.to_string())
                        })();
                        drop(dst);
                        if let Err(e)=result{let _=fs::remove_file(&target);return Err(e);}
                        return Ok(target);
                    }
                    Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
                    Err(e)=>return Err(e.to_string()),
                }
            }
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
    #[test] fn progress_is_validated() {
        assert_eq!(parse_progress("FALA_PROGRESS: 42.6%"),Some(("downloading",Some(43))));
        assert_eq!(parse_progress("FALA_PROGRESS: NA"),Some(("downloading",None)));
        assert_eq!(parse_progress("FALA_PROGRESS: 999%"),Some(("downloading",None)));
        assert_eq!(parse_progress("FALA_PROCESSING"),Some(("processing",None)));
        assert_eq!(parse_progress("https://example.invalid"),None);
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
    #[test] fn cancellation_and_invalid_profile_do_not_create_output() {
        let d=tempfile::tempdir().unwrap();
        let out=d.path().join("not-created");
        let stopped=AtomicBool::new(true);
        assert_eq!(download("https://example.invalid",&out,&profile("mp3"),&stopped).unwrap_err(),"cancelled");
        assert_eq!(convert(&d.path().join("missing.mp4"),&out,&profile("mp3"),&stopped).unwrap_err(),"cancelled");
        let running=AtomicBool::new(false);
        assert!(download("https://example.invalid",&out,&profile("invalid"),&running).is_err());
        assert!(!out.exists());
    }
    #[test] fn staged_publication_never_overwrites_or_sweeps_user_files(){
        let d=tempfile::tempdir().unwrap();
        let existing=d.path().join("song.mp3");
        let metadata=d.path().join("user.metadata");
        fs::write(&existing,b"previous").unwrap();
        fs::write(&metadata,b"keep").unwrap();
        let workspace=tempfile::Builder::new().prefix(".fala-download-").tempdir_in(d.path()).unwrap();
        let staging=workspace.path().to_path_buf();
        let source=staging.join("song.mp3");
        fs::write(&source,b"new audio").unwrap();
        fs::write(staging.join("song.metadata"),b"temporary").unwrap();
        let cancel=AtomicBool::new(false);
        let path=publish_download(&source,d.path(),&cancel).unwrap();
        assert_eq!(path,d.path().join("song (2).mp3"));
        assert_eq!(fs::read(path).unwrap(),b"new audio");
        cancel.store(true,Ordering::Release);
        assert_eq!(publish_download(&source,d.path(),&cancel).unwrap_err(),"cancelled");
        drop(workspace);
        assert!(!staging.exists());
        assert_eq!(fs::read(existing).unwrap(),b"previous");
        assert_eq!(fs::read(metadata).unwrap(),b"keep");
        assert!(!d.path().join("song (3).mp3").exists());
    }
    #[test] fn media_tools_do_not_inherit_a_tls_key_log() {
        let mut cmd=Command::new("yt-dlp");
        cmd.env("SSLKEYLOGFILE","unreachable.log");
        drop_tls_key_log(&mut cmd);
        assert!(cmd.get_envs().any(|(key,value)|key==OsStr::new("SSLKEYLOGFILE")&&value.is_none()));
    }
    #[test] fn failure_shows_the_cause_instead_of_the_summary() {
        let summary="ERROR: Unable to handle request: Unsupported url scheme: \"https\" (websockets) + 2 unexpected error(s)";
        let cause="ERROR: [urllib] Unexpected error: PermissionError: [Errno 13] Permission denied: 'x.log'";
        assert_eq!(error_line(&format!("{cause}; please report this issue on  https://example.com\n{summary}\n\n")),cause);
        assert_eq!(error_line(summary),summary);
        assert_eq!(error_line("ERROR: first\nERROR: Video unavailable\nFALA_PROCESSING\n"),"ERROR: Video unavailable");
        assert_eq!(error_line(""),"");
    }
    #[test] fn output_folder_is_not_an_output_template() {
        let folder=Path::new("100% music");
        let args=download_args(&profile("mp3"),folder).unwrap();
        let pos=args.iter().position(|a|a==OsStr::new("-P")).unwrap();
        assert_eq!(args[pos+1],folder.as_os_str());
        assert_eq!(args[pos+2],OsStr::new("-o"));
        assert!(!args[pos+3].to_string_lossy().contains("100% music"));
    }
    #[cfg(unix)]
    #[test] fn process_timeout_and_cancellation_stop_a_running_child(){
        use std::os::unix::process::CommandExt;
        let mut cmd=Command::new("sleep");cmd.arg("30").process_group(0);
        let start=Instant::now();
        assert_eq!(run_observed(cmd,&AtomicBool::new(false),Some(Duration::from_millis(250)),|_,_|{}).unwrap_err(),"searchTimeout");
        assert!(start.elapsed()<Duration::from_secs(5));
        let cancel=AtomicBool::new(false);
        thread::scope(|scope|{
            scope.spawn(||{thread::sleep(Duration::from_millis(250));cancel.store(true,Ordering::Release);});
            let mut cmd=Command::new("sleep");cmd.arg("30").process_group(0);
            let start=Instant::now();
            assert_eq!(run(cmd,&cancel).unwrap_err(),"cancelled");
            assert!(start.elapsed()<Duration::from_secs(5));
        });
    }
    #[test] fn video_cap_and_codec_preference() {
        let mut p = profile("mp4"); p.height = 1080;
        let args = download_args(&p, Path::new("out")).unwrap();
        assert!(args.iter().any(|a| a.to_string_lossy().contains("[vcodec^=avc1][height<=1080]")));
    }
}
