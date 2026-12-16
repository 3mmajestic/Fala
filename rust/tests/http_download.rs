use fala::media::{self, Profile};
use std::{io::{Read,Write},net::TcpListener,process::{Command,Stdio},sync::{Arc,atomic::{AtomicBool,Ordering}},thread,time::Duration};

#[test]
fn http_video_survives_audio_export_and_reports_progress(){
    let required=std::env::var_os("FALA_REQUIRE_MEDIA_TESTS").is_some();
    let yt=Command::new("yt-dlp").arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s|s.success());
    if !media::tools_available()||!yt{
        assert!(!required,"CI requires FFmpeg and yt-dlp");
        return;
    }
    let dir=tempfile::tempdir().unwrap();
    let source=dir.path().join("sample.mp4");
    assert!(Command::new("ffmpeg").args(["-nostdin","-v","error","-f","lavfi","-i","color=s=128x96:d=1","-f","lavfi","-i","sine=duration=1","-c:v","libx264","-c:a","aac"]).arg(&source).status().unwrap().success());
    let original=std::fs::read(&source).unwrap();
    let bytes=original.clone();
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr=listener.local_addr().unwrap();
    let stop=Arc::new(AtomicBool::new(false));
    let flag=stop.clone();
    let worker=thread::spawn(move||{
        while !flag.load(Ordering::Acquire){
            match listener.accept(){
                Ok((mut stream,_))=>{
                    let _=stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let _=stream.set_write_timeout(Some(Duration::from_secs(2)));
                    let mut request=Vec::new();let mut b=[0u8;1024];
                    while request.len()<16384&&!request.windows(4).any(|x|x==b"\r\n\r\n"){
                        match stream.read(&mut b){Ok(0)|Err(_)=>break,Ok(n)=>request.extend_from_slice(&b[..n])}
                    }
                    let head=request.starts_with(b"HEAD ");
                    let header=format!("HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len());
                    let _=stream.write_all(header.as_bytes());
                    if !head{let _=stream.write_all(&bytes);}
                }
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(10)),
                Err(_)=>break,
            }
        }
    });
    let outcome=(||{
        let output=dir.path().join("out 100% media");
        let url=format!("http://{addr}/sample.mp4");
        let cancel=AtomicBool::new(false);
        let mut p=Profile{codec:"mp4".into(),quality:"192".into(),height:0,tags:false,playlist:false};
        let mut observed=false;
        let video=media::download_observed(&url,&output,&p,&cancel,|status,pct|{if status=="downloading"&&pct.is_some(){observed=true;}}).unwrap();
        p.codec="mp3".into();
        let audio=media::download(&url,&output,&p,&cancel).unwrap();
        assert_eq!(video.len(),1);assert_eq!(audio.len(),1);
        assert!(observed,"expected download progress");
        assert_eq!(std::fs::read(&video[0]).unwrap(),original);
        assert_eq!(audio[0].extension().unwrap(),"mp3");
        assert!(audio[0].metadata().unwrap().len()>0);
        let probe=Command::new("ffprobe").args(["-v","error","-select_streams","v:0","-show_entries","stream=codec_name","-of","csv=p=0"]).arg(&video[0]).output().unwrap();
        assert!(probe.status.success());assert_eq!(String::from_utf8_lossy(&probe.stdout).trim(),"h264");
    });
    // Join the HTTP worker even when a test assertion panics.
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(outcome));
    stop.store(true,Ordering::Release);
    worker.join().unwrap();
    if let Err(payload)=result{std::panic::resume_unwind(payload);}
}
