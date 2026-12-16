#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use fala::{media::{self, Item, Profile, Result}, queue::Queue};
use serde_json::Value;
use std::{
    path::PathBuf, process::Command,
    sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver}},
    thread, time::Duration,
};

const ACCENT: Color32 = Color32::from_rgb(172, 140, 255);
const MUTED: Color32 = Color32::from_rgb(162, 162, 179);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Search, Queue, History, Logs }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang { Pl, En }
impl Lang {
    fn t<'a>(self, pl: &'a str, en: &'a str) -> &'a str { if self == Self::Pl { pl } else { en } }
    fn status(self, value: &str) -> &str {
        match value {
            "waiting" => self.t("Oczekuje","Waiting"),
            "connecting" => self.t("Łączenie","Connecting"),
            "downloading" => self.t("Pobieranie","Downloading"),
            "processing" => self.t("Przetwarzanie","Processing"),
            "converting" => self.t("Konwersja","Converting"),
            "done" => self.t("Gotowe","Done"),
            "failed" => self.t("Błąd","Failed"),
            "cancelled" => self.t("Anulowano","Cancelled"),
            "retry" => self.t("Ponowienie","Retry"),
            "batchStart" => self.t("Start kolejki","Batch start"),
            "batchEnd" => self.t("Koniec kolejki","Batch end"),
            _ => self.t("Zdarzenie","Event"),
        }
    }
}

struct Search {
    receiver: Receiver<Result<Vec<Item>>>,
    cancel: Arc<AtomicBool>,
    worker: thread::JoinHandle<()>,
}
struct Fala {
    queue: Queue,
    query: String,
    source: &'static str,
    items: Vec<Item>,
    selected: Vec<bool>,
    local: bool,
    codec: String,
    quality: String,
    height: u32,
    tags: bool,
    page: Page,
    lang: Lang,
    search: Option<Search>,
    notice: String,
    closing: bool,
    ffmpeg: bool,
    logo: egui::TextureHandle,
}
impl Fala {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(19, 19, 27);
        visuals.window_fill = Color32::from_rgb(27, 27, 37);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(39, 38, 53);
        visuals.selection.bg_fill = Color32::from_rgb(86, 62, 150);
        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(10.0, 9.0);
        style.spacing.button_padding = egui::vec2(13.0, 7.0);
        ctx.set_style(style);
        let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/Fala.png")).expect("Fala logo");
        let logo = ctx.load_texture("fala-logo", egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba), Default::default());
        let queue = Queue::default();
        let ffmpeg = queue.snapshot(false)["ffmpeg"].as_bool().unwrap_or(false);
        Self {queue,query:String::new(),source:"youtube",items:vec![],selected:vec![],local:false,
            codec:"mp3".into(),quality:"320".into(),height:1080,tags:true,page:Page::Search,
            lang:Lang::Pl,search:None,notice:String::new(),closing:false,ffmpeg,logo}
    }
    fn set_items(&mut self, items: Vec<Item>, local: bool) {
        self.queue.set_items(items.clone(),local);
        self.selected = vec![false;items.len()];
        if let Some(first) = self.selected.first_mut() { *first = true; }
        self.items = items; self.local = local; self.page = Page::Search;
        if local && ["mp4","best"].contains(&self.codec.as_str()) { self.codec = "mp3".into(); }
    }
    fn search(&mut self) {
        if self.search.is_some() || self.query.trim().is_empty() { return; }
        self.notice.clear();
        let query = self.query.clone(); let source = self.source;
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (sender,receiver) = mpsc::channel();
        match thread::Builder::new().name("fala-search".into()).spawn(move || {
            let _ = sender.send(media::resolve(&query,source,&flag));
        }) {
            Ok(worker) => self.search=Some(Search{receiver,cancel,worker}),
            Err(e) => self.notice=e.to_string(),
        }
    }
    fn poll_search(&mut self) {
        let result = self.search.as_ref().map(|s|s.receiver.try_recv());
        match result {
            Some(Ok(result)) => {
                if let Some(s)=self.search.take() { let _=s.worker.join(); }
                match result { Ok(items)=>self.set_items(items,false), Err(e)=>self.notice=e }
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                if let Some(s)=self.search.take() { let _=s.worker.join(); }
                self.notice=self.lang.t("Wyszukiwanie przerwane","Search stopped").into();
            }
            _ => {}
        }
    }
    fn stop(&self) {
        self.queue.cancel();
        if let Some(s)=&self.search { s.cancel.store(true,Ordering::Release); }
    }
    fn show_result(&mut self, result: Result<()>) {
        self.notice = result.err().unwrap_or_default();
    }
    fn import(&mut self) {
        if let Some(paths)=rfd::FileDialog::new().add_filter("MP4",&["mp4"]).pick_files() {
            let items=paths.into_iter().filter(|p|p.extension().and_then(|e|e.to_str()).is_some_and(|e|e.eq_ignore_ascii_case("mp4")))
                .map(|p|Item{title:p.file_name().unwrap_or_default().to_string_lossy().into_owned(),channel:String::new(),duration:None,url:p.to_string_lossy().into_owned()}).collect();
            self.set_items(items,true);
        }
    }
    fn reveal(&mut self, index:i32) {
        let result=self.queue.reveal_path(index).and_then(|path| {
            #[cfg(windows)]
            let mut cmd = {
                let mut c = Command::new("explorer.exe");
                if index == -1 { c.arg(&path); } else { c.arg(format!("/select,{}",path.display())); }
                c
            };
            #[cfg(not(windows))]
            let mut cmd = {
                let mut c=Command::new(if cfg!(target_os="macos") {"open"} else {"xdg-open"});
                let target=if index == -1 { path.as_path() } else { path.parent().ok_or("fileMissing")? };
                c.arg(target); c
            };
            cmd.spawn().map(|_|()).map_err(|e|e.to_string())
        });
        self.show_result(result);
    }
    fn start(&mut self) {
        let indices=self.selected.iter().enumerate().filter(|(_,v)|**v).map(|(i,_)|i).collect();
        let profile=Profile{codec:self.codec.clone(),quality:self.quality.clone(),height:if self.codec=="mp4"{self.height}else{0},tags:self.tags,playlist:false};
        match self.queue.start(indices,profile) {
            Ok(())=>{self.page=Page::Queue;self.notice.clear();}
            Err(e)=>self.notice=e,
        }
    }
    fn search_ui(&mut self, ui:&mut egui::Ui, busy:bool) {
        let l=self.lang;
        ui.heading(l.t("Znajdź coś dla siebie","Find something to listen to"));
        ui.label(RichText::new(l.t("Wklej link, wyszukaj nagranie lub wybierz własny plik MP4.","Paste a link, search for a track or select your own MP4.")).color(MUTED));
        ui.horizontal_wrapped(|ui|{
            egui::ComboBox::from_id_salt("source").selected_text(if self.source=="youtube"{"YouTube"}else{"SoundCloud"})
                .show_ui(ui,|ui|{ui.selectable_value(&mut self.source,"youtube","YouTube");ui.selectable_value(&mut self.source,"soundcloud","SoundCloud");});
            let response=ui.add_sized([ui.available_width().clamp(180.0,480.0)-110.0,32.0],egui::TextEdit::singleline(&mut self.query).hint_text(l.t("Tytuł lub URL","Title or URL")));
            let ready=self.search.is_none()&&!self.query.trim().is_empty();
            if ui.add_enabled(ready,egui::Button::new(l.t("Szukaj","Search"))).clicked() ||
                (ready && response.lost_focus() && ui.input(|i|i.key_pressed(egui::Key::Enter))) { self.search(); }
            if ui.add_enabled(self.search.is_none(),egui::Button::new(l.t("Wybierz MP4","Choose MP4"))).clicked(){self.import();}
            if let Some(s)=&self.search {
                ui.spinner(); if ui.button(l.t("Anuluj","Cancel")).clicked(){s.cancel.store(true,Ordering::Release);}
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui|{
            ui.label(l.t("Format","Format"));
            let codecs=media::FORMATS.iter().copied().filter(|c|!self.local||!["mp4","best"].contains(c));
            egui::ComboBox::from_id_salt("codec").selected_text(self.codec.to_uppercase()).show_ui(ui,|ui|{
                for codec in codecs {ui.selectable_value(&mut self.codec,codec.to_owned(),codec.to_uppercase());}
            });
            if self.codec=="mp4" {
                egui::ComboBox::from_id_salt("height").selected_text(if self.height==0{l.t("Najlepsza","Best").into()}else{format!("{}p",self.height)}).show_ui(ui,|ui|{
                    for h in [0,480,720,1080,1440,2160] { ui.selectable_value(&mut self.height,h,if h==0{l.t("Najlepsza","Best").into()}else{format!("{h}p")}); }
                });
            } else if ["mp3","m4a","aac","opus","vorbis"].contains(&self.codec.as_str()) {
                let rates:&[&str]=if ["opus","vorbis"].contains(&self.codec.as_str()){&["128","96"]}else if self.codec=="mp3"{&["320","256","192","128","96","0"]}else{&["320","256","192","128","96"]};
                if !rates.contains(&self.quality.as_str()){self.quality=rates[0].into();}
                egui::ComboBox::from_id_salt("quality").selected_text(if self.quality=="0"{"VBR V0".into()}else{format!("{} kb/s",self.quality)}).show_ui(ui,|ui|{
                    for rate in rates {ui.selectable_value(&mut self.quality,(*rate).to_owned(),if *rate=="0"{"VBR V0".into()}else{format!("{rate} kb/s")});}
                });
            }
            if !self.local&&!["mp4","wav","aac"].contains(&self.codec.as_str()){ui.checkbox(&mut self.tags,l.t("Metadane i okładka","Metadata and cover"));}
        });
        ui.horizontal_wrapped(|ui|{
            if ui.button(l.t("Zaznacz wszystkie","Select all")).clicked(){self.selected.fill(true);}
            if ui.button(l.t("Odznacz","Clear")).clicked(){self.selected.fill(false);}
            let count=self.selected.iter().filter(|v|**v).count();
            let text=format!("{} ({count})",if self.local{l.t("Konwertuj","Convert")}else{l.t("Pobierz","Download")});
            if ui.add_enabled(!busy&&self.search.is_none()&&count>0&&self.ffmpeg,egui::Button::new(RichText::new(text).strong()).fill(Color32::from_rgb(86,62,150))).clicked(){self.start();}
        });
        egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui|{
            if self.items.is_empty(){ui.add_space(24.0);ui.label(l.t("Nie ma jeszcze wyników.","No results yet."));}
            for (i,item) in self.items.iter().enumerate(){
                ui.group(|ui|{ui.horizontal(|ui|{
                    ui.checkbox(&mut self.selected[i],"");
                    ui.vertical(|ui|{ui.label(RichText::new(&item.title).strong());ui.label(RichText::new(format!("{}  {}",item.channel,media::duration_label(item.duration))).color(MUTED));});
                });});
            }
        });
    }
    fn queue_ui(&mut self,ui:&mut egui::Ui,snapshot:&Value,busy:bool){
        let l=self.lang;
        ui.heading(l.t("Kolejka","Queue"));
        let jobs=snapshot["jobs"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        ui.horizontal(|ui|{
            if ui.add_enabled(busy,egui::Button::new(l.t("Anuluj kolejkę","Cancel queue"))).clicked(){self.queue.cancel();}
            if ui.add_enabled(!busy&&jobs.iter().any(|j|j["status"]=="failed"),egui::Button::new(l.t("Ponów nieudane","Retry failed"))).clicked(){let r=self.queue.retry_failed();self.show_result(r);}
            ui.label(format!("{}/{}",jobs.iter().filter(|j|j["status"]=="done").count(),jobs.len()));
        });
        egui::ScrollArea::vertical().show(ui,|ui|{
            for j in jobs {
                ui.group(|ui|{
                    ui.label(RichText::new(j["title"].as_str().unwrap_or("")).strong());
                    let status=j["status"].as_str().unwrap_or("");
                    let c=match status{"done"=>Color32::LIGHT_GREEN,"failed"=>Color32::LIGHT_RED,_=>ACCENT};
                    ui.label(RichText::new(format!("{} · {}",l.status(status),j["codec"].as_str().unwrap_or("").to_uppercase())).color(c));
                    if let Some(p)=j["pct"].as_f64(){ui.add(egui::ProgressBar::new((p/100.0) as f32).show_percentage());}
                    else if ["connecting","downloading","processing","converting"].contains(&status){ui.spinner();}
                    if let Some(detail)=j["detail"].as_str().filter(|s|!s.is_empty()){ui.label(detail);}
                });
            }
        });
    }
    fn history_ui(&mut self,ui:&mut egui::Ui,snapshot:&Value){
        let l=self.lang;
        ui.heading(l.t("Historia","History"));
        egui::ScrollArea::vertical().show(ui,|ui|{
            for (i,j) in snapshot["history"].as_array().into_iter().flatten().enumerate(){
                ui.group(|ui|{
                    ui.horizontal_wrapped(|ui|{
                        ui.label(RichText::new(j["title"].as_str().unwrap_or("")).strong());
                        if ui.button(l.t("Pokaż plik","Show file")).clicked(){self.reveal(i as i32);}
                    });
                    ui.label(RichText::new(j["path"].as_str().unwrap_or("")).color(MUTED));
                });
            }
        });
    }
    fn logs_ui(&self,ui:&mut egui::Ui,snapshot:&Value){
        let l=self.lang;
        ui.heading(l.t("Logi bieżącej kolejki","Current batch logs"));
        let lines:Vec<String>=snapshot["events"].as_array().into_iter().flatten().map(|j|{
            format!("{} · {} · {} · {}",j["time"].as_str().unwrap_or(""),l.status(j["status"].as_str().unwrap_or("")),j["title"].as_str().unwrap_or(""),j["detail"].as_str().unwrap_or(""))
        }).collect();
        if ui.button(l.t("Kopiuj logi","Copy logs")).clicked(){ui.ctx().copy_text(lines.join("\n"));}
        egui::ScrollArea::vertical().stick_to_bottom(true).show(ui,|ui|{for line in lines{ui.label(line);}});
    }
}
impl eframe::App for Fala {
    fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
        self.poll_search();
        let snapshot=self.queue.snapshot(self.page==Page::Logs);
        let busy=snapshot["busy"].as_bool().unwrap_or(false);
        let l=self.lang;
        if ctx.input(|i|i.viewport().close_requested())&&(busy||self.search.is_some()){
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.closing=true; self.stop();
        }
        if self.closing {
            if !busy&&self.search.is_none(){ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
            else {egui::CentralPanel::default().show(ctx,|ui|{ui.heading(l.t("Zamykanie Fali…","Closing Fala…"));ui.spinner();});}
            ctx.request_repaint_after(Duration::from_millis(100));return;
        }
        egui::TopBottomPanel::top("header").show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.image((self.logo.id(),egui::vec2(44.0,44.0)));
                ui.label(RichText::new("Fala").size(30.0).strong().color(ACCENT));
                ui.label(RichText::new("v0.3.0 alpha.2").color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    ui.selectable_value(&mut self.lang,Lang::En,"EN");
                    ui.selectable_value(&mut self.lang,Lang::Pl,"PL");
                });
            });
        });
        egui::SidePanel::left("sidebar").exact_width(195.0).show(ctx,|ui|{
            ui.add_space(12.0);
            for (p,name) in [(Page::Search,l.t("Szukaj","Search")),(Page::Queue,l.t("Kolejka","Queue")),(Page::History,l.t("Historia","History")),(Page::Logs,l.t("Logi","Logs"))]{
                ui.selectable_value(&mut self.page,p,name);
            }
            ui.separator();ui.label(l.t("Folder zapisu","Output folder"));
            ui.label(RichText::new(snapshot["folder"].as_str().unwrap_or("")).color(MUTED));
            if ui.add_enabled(!busy,egui::Button::new(l.t("Zmień","Change"))).clicked(){
                if let Some(folder)=rfd::FileDialog::new().pick_folder(){let r=self.queue.set_folder(folder);self.show_result(r);}
            }
            if ui.button(l.t("Otwórz folder","Open folder")).clicked(){self.reveal(-1);}
            if !self.ffmpeg {ui.colored_label(Color32::LIGHT_RED,l.t("Brak FFmpeg / FFprobe","FFmpeg / FFprobe missing"));}
        });
        egui::TopBottomPanel::bottom("notice").show(ctx,|ui|{
            if !self.notice.is_empty(){ui.colored_label(Color32::LIGHT_RED,&self.notice);}
            if snapshot["warning"]=="saveFailed"{ui.colored_label(Color32::LIGHT_RED,l.t("Nie zapisano ustawień","Settings could not be saved"));}
            ui.label(RichText::new(l.t("Lokalnie. Bez konta i telemetrii Fali.","Local. No Fala account or telemetry.")).color(MUTED));
        });
        egui::CentralPanel::default().show(ctx,|ui|match self.page{
            Page::Search=>self.search_ui(ui,busy),Page::Queue=>self.queue_ui(ui,&snapshot,busy),
            Page::History=>self.history_ui(ui,&snapshot),Page::Logs=>self.logs_ui(ui,&snapshot),
        });
        if busy||self.search.is_some(){ctx.request_repaint_after(Duration::from_millis(150));}
    }
}
impl Drop for Fala {
    fn drop(&mut self){
        self.stop();
        if let Some(s)=self.search.take(){let _=s.worker.join();}
        self.queue.wait_until_idle();
    }
}
fn main()->eframe::Result<()>{
    let icon=eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/Fala.png")).expect("Fala icon");
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1180.0,800.0]).with_min_inner_size([900.0,650.0]).with_icon(icon),..Default::default()};
    eframe::run_native("Fala",options,Box::new(|cc|Ok(Box::new(Fala::new(cc)))))
}
