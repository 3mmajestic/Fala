use fala::media::{self, Profile};
use std::{process::{Command, Stdio}, sync::atomic::AtomicBool};

#[test]
fn video_survives_two_audio_exports() {
    // Core CI installs FFmpeg. Developers without FFmpeg can run unit tests.
    if !media::tools_available() { eprintln!("FFmpeg missing; skipping integration test"); return; }
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("sample.mp4");
    let status = Command::new("ffmpeg").args(["-nostdin","-v","error","-f","lavfi","-i",
        "color=s=128x96:d=1","-f","lavfi","-i","sine=duration=1","-c:v","mpeg4","-c:a","aac"])
        .arg(&source).stdin(Stdio::null()).status().unwrap();
    assert!(status.success());
    let original = std::fs::read(&source).unwrap();
    let profile = Profile { codec:"mp3".into(), quality:"192".into(), height:0,tags:false,playlist:false };
    let cancel=AtomicBool::new(false);
    let first=media::convert(&source,dir.path(),&profile,&cancel).unwrap();
    let before=std::fs::read(&first).unwrap();
    let second=media::convert(&source,dir.path(),&profile,&cancel).unwrap();
    assert_ne!(first,second);
    assert!(!before.is_empty());
    assert_eq!(before,std::fs::read(&first).unwrap());
    assert_eq!(original,std::fs::read(&source).unwrap());
}
