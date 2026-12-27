//! Thread-safe Fala queue and locally persisted history.
use crate::media::{self, Item, Profile, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashSet, VecDeque}, env, fs, io::Write,
    path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}},
    thread,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Record { title: String, path: String, codec: String }
#[derive(Debug, Clone, Serialize)]
struct Job { title: String, status: String, pct: Option<u8>, codec: String, detail: String }
#[derive(Debug, Clone, Serialize)]
struct Event { time: String, status: String, title: String, detail: String, pct: Option<u8> }
#[derive(Debug, Clone)]
struct Batch { items: Vec<Item>, folder: PathBuf, local: bool, profile: Profile }
pub const DEFAULT_ACCENT: [u8; 3] = [182, 155, 255];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct GuiSettings {
    pub accent: [u8; 3],
    pub language: String,
}
impl Default for GuiSettings {
    fn default() -> Self {
        Self { accent: DEFAULT_ACCENT, language: "pl".into() }
    }
}

struct Inner {
    gui: GuiSettings,
    folder: PathBuf, history: Vec<Record>, jobs: Vec<Job>, busy: bool,
    ffmpeg: bool, warning: String, events: VecDeque<Event>,
    items: Vec<Item>, local: bool, batch: Option<Batch>,
}
#[derive(Clone)]
pub struct Queue {
    inner: Arc<Mutex<Inner>>,
    cancel: Arc<AtomicBool>,
    state_file: PathBuf,
}

fn home() -> PathBuf {
    env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn event(s: &mut Inner, status: &str, title: &str, detail: &str, pct: Option<u8>) {
    if s.events.len() >= 400 { s.events.pop_front(); }
    s.events.push_back(Event {
        time: chrono::Local::now().format("%H:%M:%S").to_string(),
        status: status.into(), title: redact(title), detail: redact(detail), pct,
    });
}

fn redact(value:&str)->String {
    static URLS:std::sync::OnceLock<regex::Regex>=std::sync::OnceLock::new();
    URLS.get_or_init(||regex::Regex::new(r"(?i)https?://\S+").expect("fixed regex")).replace_all(value,"[URL]").chars().take(500).collect()
}

fn update(s: &mut Inner, index: usize, status: &str, pct: Option<u8>, detail: &str) {
    let detail=redact(detail);
    let job = &mut s.jobs[index];
    let record=job.status!=status||job.detail!=detail||
        pct.map(|p|p/25)!=job.pct.map(|p|p/25);
    job.status = status.into();
    job.pct = pct;
    job.detail = detail.clone();
    if record {
        let title=job.title.clone();
        event(s,status,&title,&detail,pct);
    }
}

impl Default for Queue {
    fn default() -> Self {
        Self::new(home().join(".fala.json"),home().join("Music").join("MusicDownloader"),media::tools_available())
    }
}
impl Queue {
    pub fn new(state_file: PathBuf, mut folder: PathBuf, ffmpeg: bool) -> Self {
        let mut history = Vec::new();
        let mut gui = GuiSettings::default();
        if let Ok(raw) = fs::read_to_string(&state_file) {
            if let Ok(data) = serde_json::from_str::<Value>(&raw) {
                if let Some(value) = data.get("folder").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
                    folder = PathBuf::from(value);
                }
                if let Some(settings) = data.get("gui").and_then(Value::as_object) {
                    if let Some(color) = settings.get("accent").and_then(|v|serde_json::from_value::<[u8;3]>(v.clone()).ok()) {
                        gui.accent = color;
                    }
                    if let Some(lang) = settings.get("language").and_then(Value::as_str).filter(|s|["pl","en"].contains(s)) {
                        gui.language = lang.into();
                    }
                }
                if let Some(records) = data.get("history").and_then(Value::as_array) {
                    history = records.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).take(100).collect();
                }
            }
        }
        Self { inner: Arc::new(Mutex::new(Inner {
            gui, folder, history, jobs: vec![], busy: false, ffmpeg, warning: String::new(),
            events: VecDeque::new(), items: vec![], local: false, batch: None,
        })), cancel: Arc::new(AtomicBool::new(false)), state_file }
    }

    fn save(&self, s: &mut Inner) {
        let result = (|| -> Result<()> {
            let parent = self.state_file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
            let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
            serde_json::to_writer(&mut temp,&json!({"folder":s.folder,"history":s.history,"gui":s.gui})).map_err(|e| e.to_string())?;
            temp.flush().map_err(|e| e.to_string())?;
            temp.as_file().sync_all().map_err(|e| e.to_string())?;
            temp.persist(&self.state_file).map_err(|e| e.to_string())?;
            Ok(())
        })();
        s.warning = if result.is_ok() { String::new() } else { "saveFailed".into() };
    }

    pub fn gui_settings(&self) -> GuiSettings {
        self.inner.lock().expect("queue lock").gui.clone()
    }

    pub fn set_gui_settings(&self, settings: GuiSettings) -> Result<()> {
        if !["pl","en"].contains(&settings.language.as_str()) { return Err("Invalid language".into()); }
        let mut s = self.inner.lock().expect("queue lock");
        let previous = s.gui.clone();
        s.gui = settings;
        self.save(&mut s);
        if !s.warning.is_empty() {
            s.gui = previous;
            return Err("saveFailed".into());
        }
        Ok(())
    }

    pub fn is_busy(&self)->bool { self.inner.lock().expect("queue lock").busy }

    pub fn snapshot(&self, include_logs: bool) -> Value {
        let s = self.inner.lock().expect("queue lock");
        let mut snapshot = json!({"folder":s.folder,"history":s.history,"jobs":s.jobs,"busy":s.busy,"ffmpeg":s.ffmpeg,"warning":s.warning});
        if include_logs { snapshot["events"] = json!(s.events); }
        snapshot
    }

    pub fn set_folder(&self, folder: PathBuf) -> Result<()> {
        let mut s = self.inner.lock().expect("queue lock");
        if s.busy { return Err("checkQueue".into()); }
        if !folder.is_dir() { return Err("Invalid folder".into()); }
        let folder=folder.canonicalize().map_err(|e|e.to_string())?;
        let previous=std::mem::replace(&mut s.folder,folder);
        self.save(&mut s);
        if !s.warning.is_empty(){s.folder=previous;return Err("saveFailed".into());}
        Ok(())
    }

    pub fn reveal_path(&self,index: i32) -> Result<PathBuf> {
        let s = self.inner.lock().expect("queue lock");
        if index == -1 {
            fs::create_dir_all(&s.folder).map_err(|e| e.to_string())?;
            return Ok(s.folder.clone());
        }
        let record = usize::try_from(index).ok().and_then(|i| s.history.get(i)).ok_or("fileMissing")?;
        let path = PathBuf::from(&record.path);
        if path.is_file() { Ok(path) } else { Err("fileMissing".into()) }
    }

    pub fn set_items(&self, items: Vec<Item>, local: bool) -> Value {
        let mut s = self.inner.lock().expect("queue lock");
        let rows: Vec<_> = items.iter().map(|i| json!({"title":i.title,"author":i.channel,"time":media::duration_label(i.duration)})).collect();
        s.items = items; s.local = local;
        json!(rows)
    }

    pub fn cancel(&self) { self.cancel.store(true,Ordering::Release); }

    pub fn wait_until_idle(&self) {
        loop {
            let busy=self.inner.lock().expect("queue lock").busy;
            if !busy {break;}
            thread::sleep(std::time::Duration::from_millis(100));
        }
    }

    pub fn start(&self, indices: Vec<usize>, profile: Profile) -> Result<()> {
        profile.validate()?;
        let mut s = self.inner.lock().expect("queue lock");
        if s.busy || indices.is_empty() || !s.ffmpeg { return Err("checkQueue".into()); }
        if s.local && ["mp4","best"].contains(&profile.codec.as_str()) { return Err("checkFormat".into()); }
        let mut seen = HashSet::new();
        let items: Vec<Item> = indices.into_iter().map(|i| {
            if !seen.insert(i) { return Err("checkQueue".to_owned()); }
            s.items.get(i).cloned().ok_or_else(|| "checkQueue".to_owned())
        }).collect::<Result<_>>()?;
        let batch = Batch { items, folder:s.folder.clone(), local:s.local, profile };
        s.jobs = batch.items.iter().map(|i| Job {title:i.title.clone(),status:"waiting".into(),pct:None,codec:batch.profile.codec.clone(),detail:String::new()}).collect();
        s.events.clear();
        let len = batch.items.len();
        event(&mut s,"batchStart","",&format!("{len} · {}",batch.profile.codec.to_uppercase()),None);
        s.batch = Some(batch.clone());
        self.launch(&mut s,batch,(0..len).collect())
    }

    pub fn retry_failed(&self) -> Result<()> {
        let mut s = self.inner.lock().expect("queue lock");
        if s.busy { return Err("checkQueue".into()); }
        let indices: Vec<_> = s.jobs.iter().enumerate().filter(|(_,j)| j.status=="failed").map(|(i,_)|i).collect();
        if indices.is_empty() { return Err("checkQueue".into()); }
        let mut batch = s.batch.clone().ok_or("checkQueue")?;
        // The folder may have been changed because saving to the old one failed.
        batch.folder = s.folder.clone();
        for i in &indices {
            let j = &mut s.jobs[*i];
            j.status = "waiting".into(); j.pct=None; j.detail.clear();
        }
        event(&mut s,"retry","",&indices.len().to_string(),None);
        self.launch(&mut s,batch,indices)
    }

    fn launch(&self,s:&mut Inner,batch:Batch,indices:Vec<usize>) -> Result<()> {
        self.cancel.store(false,Ordering::Release);
        s.busy=true;
        let worker=self.clone();
        let failed=indices.clone();
        if let Err(e)=thread::Builder::new().name("fala-queue".into()).spawn(move || {
            let runner=worker.clone();
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(||runner.run(batch,indices))).is_err(){
                let mut s=worker.inner.lock().unwrap_or_else(|e|e.into_inner());
                for i in 0..s.jobs.len(){if !["done","failed","cancelled"].contains(&s.jobs[i].status.as_str()){update(&mut s,i,"failed",None,"Internal worker error");}}
                s.busy=false;
                worker.inner.clear_poison();
            }
        }) {
            s.busy=false;
            for i in failed { update(s,i,"failed",None,&e.to_string()); }
            return Err(e.to_string());
        }
        Ok(())
    }

    fn run(&self,batch:Batch,indices:Vec<usize>) {
        for index in indices {
            if self.cancel.load(Ordering::Acquire) { break; }
            let item=&batch.items[index];
            {
                let mut s=self.inner.lock().expect("queue lock");
                update(&mut s,index,if batch.local {"converting"} else {"connecting"},None,"");
            }
            let result=if batch.local {
                media::convert(Path::new(&item.url),&batch.folder,&batch.profile,&self.cancel).map(|p|vec![p])
            } else {
                media::download_observed(&item.url,&batch.folder,&batch.profile,&self.cancel,|status,pct|{
                    let mut s=self.inner.lock().expect("queue lock");
                    update(&mut s,index,status,pct,"");
                })
            };
            let mut s=self.inner.lock().expect("queue lock");
            match result {
                Ok(paths) if !paths.is_empty() => {
                    let mut name=String::new();
                    for path in paths {
                        if !path.is_file() { continue; }
                        name=path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                        let path=path.canonicalize().unwrap_or(path);
                        s.history.insert(0,Record{title:item.title.clone(),codec:path.extension().unwrap_or_default().to_string_lossy().into_owned(),path:path.to_string_lossy().into_owned()});
                    }
                    if name.is_empty() { update(&mut s,index,"failed",None,"noOutput"); }
                    else { s.history.truncate(100); self.save(&mut s); update(&mut s,index,"done",Some(100),&name); }
                }
                _ if self.cancel.load(Ordering::Acquire) => break,
                Err(e) => update(&mut s,index,"failed",None,&e),
                _ => update(&mut s,index,"failed",None,"noOutput"),
            }
        }
        let mut s=self.inner.lock().expect("queue lock");
        if self.cancel.load(Ordering::Acquire) {
            for i in 0..s.jobs.len() {
                if !["done","failed","cancelled"].contains(&s.jobs[i].status.as_str()) {
                    update(&mut s,i,"cancelled",None,"");
                }
            }
        }
        let done=s.jobs.iter().filter(|j|j.status=="done").count();
        let detail=format!("{done}/{}",s.jobs.len());
        event(&mut s,"batchEnd","",&detail,None);
        s.busy=false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistence_uses_existing_schema_and_excludes_logs() {
        let d=tempfile::tempdir().unwrap();
        let file=d.path().join(".fala.json");
        fs::write(&file,serde_json::to_string(&json!({"folder":d.path(),"history":[{"title":"Test","path":"test.mp3","codec":"mp3"},{"broken":true}]})).unwrap()).unwrap();
        let q=Queue::new(file.clone(),PathBuf::new(),true);
        assert_eq!(q.snapshot(false)["history"].as_array().unwrap().len(),1);
        assert!(q.snapshot(false).get("events").is_none());
        assert!(q.snapshot(true).get("events").is_some());
        q.set_folder(d.path().to_path_buf()).unwrap();
        let data:Value=serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
        assert!(data.get("events").is_none());
        assert_eq!(data["history"][0]["title"],"Test");
    }
    #[test]
    fn gui_preferences_round_trip_without_losing_history() {
        let d=tempfile::tempdir().unwrap();
        let file=d.path().join(".fala.json");
        fs::write(&file,serde_json::to_string(&json!({"folder":d.path(),"history":[{"title":"Test","path":"test.mp3","codec":"mp3"}]})).unwrap()).unwrap();
        let queue=Queue::new(file.clone(),PathBuf::new(),true);
        assert_eq!(queue.gui_settings(),GuiSettings::default());
        let custom=GuiSettings{accent:[0,120,255],language:"en".into()};
        queue.set_gui_settings(custom.clone()).unwrap();
        queue.set_folder(d.path().to_path_buf()).unwrap();
        let reopened=Queue::new(file,PathBuf::new(),true);
        assert_eq!(reopened.gui_settings(),custom);
        assert_eq!(reopened.snapshot(false)["history"][0]["title"],"Test");
    }
    #[test]
    fn malformed_gui_preferences_keep_valid_fields() {
        let d=tempfile::tempdir().unwrap();
        let file=d.path().join("state");
        fs::write(&file,r#"{"gui":{"accent":[-1,300,0],"language":"en"}}"#).unwrap();
        let queue=Queue::new(file,d.path().into(),true);
        assert_eq!(queue.gui_settings().accent,DEFAULT_ACCENT);
        assert_eq!(queue.gui_settings().language,"en");
    }
    #[test]
    fn failed_settings_write_does_not_replace_active_folder(){
        let d=tempfile::tempdir().unwrap();
        let before=d.path().join("before");let after=d.path().join("after");
        fs::create_dir(&before).unwrap();fs::create_dir(&after).unwrap();
        let queue=Queue::new(d.path().join("nonexistent-parent").join("state"),before.clone(),true);
        assert_eq!(queue.set_folder(after).unwrap_err(),"saveFailed");
        assert_eq!(queue.snapshot(false)["folder"],json!(before));
    }
    #[test]
    fn diagnostic_urls_are_redacted() {
        assert_eq!(redact("a https://example.invalid/?token=private"),"a [URL]");
    }
    #[test]
    fn rejects_empty_or_out_of_range_selection() {
        let d=tempfile::tempdir().unwrap();
        let q=Queue::new(d.path().join("state"),d.path().into(),true);
        let p=Profile{codec:"mp3".into(),quality:"192".into(),height:0,tags:true,playlist:false};
        assert!(q.start(vec![],p.clone()).is_err());
        assert!(q.start(vec![9],p).is_err());
        assert!(q.retry_failed().is_err());
    }
}
