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

#[test]
fn failed_local_job_can_be_retried_without_duplicate_history(){
    use fala::{media::Item,queue::Queue};
    use std::{thread,time::{Duration,Instant}};
    if !media::tools_available(){
        assert!(std::env::var_os("FALA_REQUIRE_MEDIA_TESTS").is_none(),"CI needs FFmpeg");
        return;
    }
    let d=tempfile::tempdir().unwrap();
    let source=d.path().join("missing.mp4");
    let out=d.path().join("exports");
    let queue=Queue::new(d.path().join("state.json"),out,true);
    queue.set_items(vec![Item{title:"Local retry".into(),channel:String::new(),duration:None,url:source.to_string_lossy().into_owned()}],true);
    let p=Profile{codec:"mp3".into(),quality:"192".into(),height:0,tags:false,playlist:false};
    let wait=||{
        let start=Instant::now();
        while queue.is_busy(){
            assert!(start.elapsed()<Duration::from_secs(30),"queue did not become idle");
            thread::sleep(Duration::from_millis(20));
        }
    };
    queue.start(vec![0],p).unwrap();wait();
    assert_eq!(queue.snapshot(false)["jobs"][0]["status"],"failed");
    assert_eq!(queue.snapshot(false)["history"].as_array().unwrap().len(),0);
    assert!(Command::new("ffmpeg").args(["-nostdin","-v","error","-f","lavfi","-i","sine=duration=1","-c:a","aac"]).arg(&source).status().unwrap().success());
    let chosen=d.path().join("chosen");
    std::fs::create_dir(&chosen).unwrap();
    queue.set_folder(chosen.clone()).unwrap();
    queue.retry_failed().unwrap();wait();
    assert_eq!(queue.snapshot(false)["jobs"][0]["status"],"done");
    assert_eq!(queue.snapshot(false)["history"].as_array().unwrap().len(),1);
    assert!(chosen.join("missing.mp3").is_file(),"retry must use the newly chosen folder");
    assert!(source.is_file());
    assert!(queue.retry_failed().is_err());
}
