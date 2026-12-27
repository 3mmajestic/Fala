use fala::media::{self, Profile};
use std::{io::{Read,Write},net::{TcpListener,TcpStream,Shutdown},process::{Command,Stdio},sync::{Arc,atomic::{AtomicBool,Ordering}},thread,time::Duration};

// Serve a complete HTTP response and close the write side gracefully.
// Windows can reset connections when a socket is dropped with unread data.
fn serve_media(stream:TcpStream,bytes:&[u8])->std::io::Result<()>{
    serve(stream,|_|Some(("video/mp4",bytes)))
}

fn serve<'a>(mut stream:TcpStream,route:impl Fn(&str)->Option<(&'static str,&'a [u8])>)->std::io::Result<()>{
    // Winsock can inherit nonblocking mode from the listening socket.
    // Normalize accepted streams before applying blocking I/O timeouts.
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut request=Vec::new();
    let mut buf=[0u8;2048];
    while !request.windows(4).any(|w|w==b"\r\n\r\n"){
        let n=stream.read(&mut buf)?;
        if n==0{return Ok(());}
        request.extend_from_slice(&buf[..n]);
        if request.len()>32768{return Err(std::io::Error::new(std::io::ErrorKind::InvalidData,"HTTP headers too large"));}
    }
    let headers=String::from_utf8_lossy(&request);
    let mut lines=headers.lines();
    let mut first=lines.next().unwrap_or("").split_whitespace();
    let method=first.next().unwrap_or("");
    let found=route(first.next().unwrap_or(""));
    let (kind,bytes)=found.unwrap_or(("text/plain",b""));
    let range=lines.filter_map(|line|line.split_once(':'))
        .find(|(name,_)|name.eq_ignore_ascii_case("range"))
        .map(|(_,value)|value.trim());
    let mut start=0;
    let mut end=bytes.len().saturating_sub(1);
    let mut status="200 OK";
    let mut extra=String::new();
    let mut valid=!bytes.is_empty();
    if let Some(range)=range{
        valid=false;
        if let Some((first,last))=range.strip_prefix("bytes=").and_then(|v|v.split_once('-')){
            if first.is_empty(){
                if let Ok(n)=last.parse::<usize>(){
                    if n>0&&!bytes.is_empty(){start=bytes.len().saturating_sub(n);valid=true;}
                }
            }else if let Ok(n)=first.parse::<usize>(){
                start=n;
                if last.is_empty(){valid=start<bytes.len();}
                else if let Ok(n)=last.parse::<usize>(){end=n.min(end);valid=start<=end&&start<bytes.len();}
            }
        }
        if valid{
            status="206 Partial Content";
            extra=format!("Content-Range: bytes {start}-{end}/{}\r\n",bytes.len());
        }else{
            status="416 Range Not Satisfiable";
            extra=format!("Content-Range: bytes */{}\r\n",bytes.len());
        }
    }
    if found.is_none(){status="404 Not Found";extra.clear();}
    let body=if valid{&bytes[start..=end]}else{&[]};
    let header=format!("HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\n{extra}Connection: close\r\n\r\n",body.len());
    stream.write_all(header.as_bytes())?;
    if method!="HEAD"{stream.write_all(body)?;}
    stream.flush()?;
    stream.shutdown(Shutdown::Write)?;
    // Drain any remaining client data, with a bounded wait, before dropping.
    stream.set_read_timeout(Some(Duration::from_millis(500)))?;
    let deadline=std::time::Instant::now()+Duration::from_secs(1);
    while std::time::Instant::now()<deadline{
        match stream.read(&mut buf){
            Ok(0)=>break,
            Ok(_)=>{},
            Err(e) if matches!(e.kind(),std::io::ErrorKind::WouldBlock|std::io::ErrorKind::TimedOut|std::io::ErrorKind::ConnectionReset|std::io::ErrorKind::ConnectionAborted)=>break,
            Err(e)=>return Err(e),
        }
    }
    Ok(())
}

#[test]
fn http_fixture_supports_head_and_byte_ranges(){
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    let addr=listener.local_addr().unwrap();
    let worker=thread::spawn(move||{
        for _ in 0..3{
            let (stream,_)=listener.accept().unwrap();
            serve_media(stream,b"abcdef").unwrap();
        }
    });
    let request=|header:&str|{
        let mut client=TcpStream::connect(addr).unwrap();
        client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        client.write_all(header.as_bytes()).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        let mut response=String::new();
        client.read_to_string(&mut response).unwrap();
        response
    };
    let head=request("HEAD /sample.mp4 HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 200 OK"));
    assert!(head.contains("Content-Length: 6\r\n"));
    assert!(head.ends_with("\r\n\r\n"));
    let partial=request("GET /sample.mp4 HTTP/1.1\r\nHost: localhost\r\nRange: bytes=2-4\r\n\r\n");
    assert!(partial.starts_with("HTTP/1.1 206 Partial Content"));
    assert!(partial.contains("Content-Range: bytes 2-4/6\r\n"));
    assert!(partial.ends_with("\r\n\r\ncde"));
    let full=request("GET /sample.mp4 HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(full.ends_with("\r\n\r\nabcdef"));
    worker.join().unwrap();
}

#[test]
fn nonblocking_listener_accepts_delayed_http_request(){
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr=listener.local_addr().unwrap();
    let (accepted,ready)=std::sync::mpsc::channel();
    let worker=thread::spawn(move||{
        let deadline=std::time::Instant::now()+Duration::from_secs(5);
        let stream=loop{
            match listener.accept(){
                Ok((stream,_))=>break stream,
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>{
                    assert!(std::time::Instant::now()<deadline,"accept timed out");
                    thread::sleep(Duration::from_millis(10));
                }
                Err(e)=>panic!("accept failed: {e}"),
            }
        };
        // Force the mode explicitly, so the regression is exercised on Unix too.
        stream.set_nonblocking(true).unwrap();
        accepted.send(()).unwrap();
        serve_media(stream,b"abcdef").unwrap();
    });
    let mut client=TcpStream::connect(addr).unwrap();
    client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    ready.recv_timeout(Duration::from_secs(5)).unwrap();
    // Ensure the server has entered its read before the client sends headers.
    thread::sleep(Duration::from_millis(150));
    client.write_all(b"GET /sample.mp4 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    let mut response=String::new();
    client.read_to_string(&mut response).unwrap();
    worker.join().unwrap();
    assert!(response.starts_with("HTTP/1.1 200 OK"));
    assert!(response.ends_with("\r\n\r\nabcdef"));
}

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
                Ok((stream,_))=>{
                    if let Err(e)=serve_media(stream,&bytes){eprintln!("HTTP fixture: {e}");}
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
        let audio=media::download(&url,&output,&p,&cancel).expect("MP3 download from local fixture");
        let repeated=media::download(&url,&output,&p,&cancel).expect("Repeated MP3 download");
        assert_ne!(audio,repeated);
        assert!(audio[0].is_file());
        assert!(!std::fs::read_dir(&output).unwrap().any(|e|e.unwrap().file_name().to_string_lossy().starts_with(".fala-download-")));
        let sentinel=output.join("keep.metadata");
        std::fs::write(&sentinel,b"user file").unwrap();
        let stop_download=AtomicBool::new(false);
        let cancelled=media::download_observed(&url,&output,&p,&stop_download,|status,pct|{
            if status=="downloading"&&pct.is_some(){stop_download.store(true,Ordering::Release);}
        });
        assert_eq!(cancelled.unwrap_err(),"cancelled");
        assert_eq!(std::fs::read(&sentinel).unwrap(),b"user file");
        assert!(!std::fs::read_dir(&output).unwrap().any(|e|e.unwrap().file_name().to_string_lossy().starts_with(".fala-download-")));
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

#[test]
fn playlist_keeps_finished_files_when_one_entry_fails(){
    let required=std::env::var_os("FALA_REQUIRE_MEDIA_TESTS").is_some();
    let yt=Command::new("yt-dlp").arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s|s.success());
    if !media::tools_available()||!yt{
        assert!(!required,"CI requires FFmpeg and yt-dlp");
        return;
    }
    let dir=tempfile::tempdir().unwrap();
    let source=dir.path().join("sample.mp4");
    assert!(Command::new("ffmpeg").args(["-nostdin","-v","error","-f","lavfi","-i","color=s=128x96:d=1","-f","lavfi","-i","sine=duration=1","-c:v","libx264","-c:a","aac"]).arg(&source).status().unwrap().success());
    let clip=std::fs::read(&source).unwrap();
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr=listener.local_addr().unwrap();
    let stop=Arc::new(AtomicBool::new(false));
    let flag=stop.clone();
    let worker=thread::spawn(move||{
        let page:&[u8]=b"<html><head><title>Mix</title></head><body><video src='/one.mp4'></video><video src='/missing.mp4'></video><video src='/two.mp4'></video></body></html>";
        while !flag.load(Ordering::Acquire){
            match listener.accept(){
                Ok((stream,_))=>{
                    let sent=serve(stream,|path|match path{
                        "/list"=>Some(("text/html",page)),
                        "/one.mp4"|"/two.mp4"=>Some(("video/mp4",clip.as_slice())),
                        _=>None,
                    });
                    if let Err(e)=sent{eprintln!("HTTP fixture: {e}");}
                }
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(10)),
                Err(_)=>break,
            }
        }
    });
    let output=dir.path().join("out");
    let p=Profile{codec:"mp4".into(),quality:"192".into(),height:0,tags:false,playlist:true};
    let result=media::download(&format!("http://{addr}/list"),&output,&p,&AtomicBool::new(false));
    stop.store(true,Ordering::Release);
    worker.join().unwrap();
    let error=result.expect_err("the broken entry must still be reported");
    assert!(error.contains("404")&&error.ends_with("(files saved: 2)"),"{error}");
    let names:Vec<_>=std::fs::read_dir(&output).unwrap().map(|e|e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(),2,"{names:?}");
    assert!(names.iter().all(|n|n.ends_with(".mp4")),"{names:?}");
}
