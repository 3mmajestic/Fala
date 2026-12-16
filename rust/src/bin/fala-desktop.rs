#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use fala::{media::{self, Item, Profile, Result}, queue::Queue};
use serde_json::Value;
use std::{
    path::PathBuf, process::Command,
    sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver}},
    thread, time::Duration,
};

const BG: Color32 = Color32::from_rgb(17, 18, 21);
const SIDEBAR: Color32 = Color32::from_rgb(17, 18, 21);
const SURFACE: Color32 = Color32::from_rgb(25, 27, 32);
const BORDER: Color32 = Color32::from_rgb(48, 50, 57);
const ACCENT: Color32 = Color32::from_rgb(182, 155, 255);
const PRIMARY: Color32 = Color32::from_rgb(105, 75, 186);
const TEXT: Color32 = Color32::from_rgb(244, 242, 247);
const MUTED: Color32 = Color32::from_rgb(179, 181, 189);
const GREEN: Color32 = Color32::from_rgb(126, 213, 170);
const RED: Color32 = Color32::from_rgb(249, 146, 155);

fn surface(fill: Color32) -> egui::Frame {
    egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(16).inner_margin(egui::Margin::same(18))
}

fn primary(label: String) -> egui::Button<'static> {
    egui::Button::new(label).fill(PRIMARY).stroke(egui::Stroke::NONE)
        .min_size(egui::vec2(112.0, 44.0))
}

fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(30.0).strong().color(TEXT));
    ui.label(RichText::new(subtitle).size(14.0).color(MUTED));
    ui.add_space(12.0);
}

fn empty_state(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.add_space(8.0);
    surface(SURFACE).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(100.0, 44.0), egui::Sense::hover());
            for (i, h) in [10.0_f32, 19.0, 32.0, 42.0, 25.0, 36.0, 16.0, 9.0].into_iter().enumerate() {
                let x = rect.center().x - 42.0 + 12.0 * i as f32;
                ui.painter().line_segment([egui::pos2(x, rect.center().y - h / 2.0), egui::pos2(x, rect.center().y + h / 2.0)],
                    egui::Stroke::new(5.0, ACCENT));
            }
            ui.add_space(10.0);
            ui.label(RichText::new(title).size(19.0).strong());
            ui.label(RichText::new(subtitle).color(MUTED));
            ui.add_space(8.0);
        });
    });
}

fn row_card(fill: Color32, selected: bool) -> egui::Frame {
    egui::Frame::new().fill(fill)
        .stroke(egui::Stroke::new(1.0, if selected { PRIMARY } else { BORDER }))
        .corner_radius(12).inner_margin(egui::Margin::same(12))
}

fn count_label(ui: &mut egui::Ui, value: usize, label: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(value.to_string()).size(24.0).strong().color(color));
        ui.label(RichText::new(label).size(12.0).color(MUTED));
    });
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Search, Queue, History, Logs }

// Use the same centered allocation for enabled and disabled buttons.
fn centered_button(ui: &mut egui::Ui, enabled: bool, label: &str) -> egui::Response {
    let width=ui.available_width();
    ui.add_enabled_ui(enabled,|ui|{
        ui.add_sized([width,38.0],egui::Button::new(label))
    }).inner
}

fn status_dot(ui:&mut egui::Ui, color:Color32){
    let (rect,_)=ui.allocate_exact_size(egui::vec2(10.0,14.0),egui::Sense::hover());
    ui.painter().circle_filled(rect.center(),3.5,color);
}

// Draw vector icons directly instead of relying on platform-dependent symbol fonts.
fn nav_button(ui:&mut egui::Ui,page:Page,label:&str,active:bool)->egui::Response{
    let (rect,response)=ui.allocate_exact_size(egui::vec2(ui.available_width(),46.0),egui::Sense::click());
    let painter=ui.painter();
    let fill=if active{Color32::from_rgb(55,43,82)}else if response.hovered(){SURFACE}else{SIDEBAR};
    painter.rect_filled(rect,12,fill);
    let color=if active{ACCENT}else{MUTED};
    let c=egui::pos2(rect.left()+20.0,rect.center().y);
    let stroke=egui::Stroke::new(1.7,color);
    let p=|x:f32,y:f32|c+egui::vec2(x,y);
    match page{
        Page::Search=>{
            painter.circle_stroke(p(-1.5,-1.5),5.5,stroke);
            painter.line_segment([p(2.5,2.5),p(7.0,7.0)],stroke);
        }
        Page::Queue=>{
            for y in [-5.0,0.0,5.0]{
                painter.circle_filled(p(-6.0,y),1.2,color);
                painter.line_segment([p(-2.0,y),p(7.0,y)],stroke);
            }
        }
        Page::History=>{
            painter.circle_stroke(c,7.0,stroke);
            painter.line_segment([c,p(0.0,-4.5)],stroke);
            painter.line_segment([c,p(3.0,1.5)],stroke);
        }
        Page::Logs=>{
            painter.rect_stroke(egui::Rect::from_center_size(c,egui::vec2(16.0,12.0)),3,stroke,egui::StrokeKind::Inside);
            painter.line_segment([p(-5.0,-2.5),p(-2.0,0.0)],stroke);
            painter.line_segment([p(-2.0,0.0),p(-5.0,2.5)],stroke);
            painter.line_segment([p(0.0,3.0),p(5.0,3.0)],stroke);
        }
    }
    painter.text(egui::pos2(rect.left()+37.0,rect.center().y),egui::Align2::LEFT_CENTER,label,egui::FontId::proportional(14.0),if active{TEXT}else{MUTED});
    response.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,label));
    response
}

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
        visuals.panel_fill = BG;
        visuals.window_fill = SURFACE;
        visuals.extreme_bg_color = Color32::from_rgb(17, 18, 21);
        visuals.faint_bg_color = SIDEBAR;
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT);
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT);
        visuals.selection.bg_fill = PRIMARY;
        visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT);
        for widget in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active, &mut visuals.widgets.open, &mut visuals.widgets.noninteractive] {
            widget.corner_radius = egui::CornerRadius::same(8);
            widget.bg_stroke = egui::Stroke::new(1.0, BORDER);
        }
        visuals.widgets.inactive.bg_fill = SURFACE;
        visuals.widgets.inactive.weak_bg_fill = SURFACE;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(47, 42, 67);
        visuals.widgets.hovered.weak_bg_fill = visuals.widgets.hovered.bg_fill;
        visuals.widgets.active.bg_fill = PRIMARY;
        visuals.widgets.active.weak_bg_fill = PRIMARY;
        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(13.0, 8.0);
        style.spacing.interact_size.y = 34.0;
        style.spacing.combo_width = 136.0;
        for (key, size) in [(egui::TextStyle::Body, 14.0), (egui::TextStyle::Button, 14.0), (egui::TextStyle::Small, 12.0), (egui::TextStyle::Heading, 23.0)] {
            style.text_styles.insert(key, egui::FontId::proportional(size));
        }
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
        heading(ui,l.t("Odkrywaj i pobieraj","Discover and download"),l.t("Twoja muzyka i filmy. Na Twoich zasadach.","Your music and videos. On your terms."));
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui|{
                ui.label(RichText::new(l.t("Źródło","Source")).color(MUTED).small());
                for (id,name) in [("youtube","YouTube"),("soundcloud","SoundCloud")] {
                    let active=self.source==id;
                    if ui.add(egui::Button::new(name).fill(if active { PRIMARY } else { SIDEBAR })).clicked(){self.source=id;}
                }
                if ui.add_enabled(self.search.is_none(),egui::Button::new(l.t("Importuj MP4","Import MP4"))).clicked(){self.import();}
            });
            ui.add_space(5.0);
            ui.horizontal(|ui|{
                let width=(ui.available_width()-122.0).max(100.0);
                let response=ui.add_sized([width,44.0],egui::TextEdit::singleline(&mut self.query)
                    .margin(egui::Margin::symmetric(12,10))
                    .vertical_align(egui::Align::Center)
                    .hint_text(RichText::new(l.t("Wyszukaj tytuł lub wklej adres URL","Search a title or paste a URL")).color(MUTED)));
                let ready=self.search.is_none()&&!self.query.trim().is_empty();
                if ui.add_enabled(ready,primary(l.t("Szukaj","Search").to_owned())).clicked() ||
                    (ready && response.lost_focus() && ui.input(|i|i.key_pressed(egui::Key::Enter))) { self.search(); }
            });
            if let Some(s)=&self.search {
                ui.horizontal(|ui|{ui.spinner();ui.label(l.t("Wyszukiwanie…","Searching…"));if ui.button(l.t("Anuluj","Cancel")).clicked(){s.cancel.store(true,Ordering::Release);}});
            }
        });
        ui.add_space(4.0);
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.label(RichText::new(l.t("Ustawienia pobierania","Download settings")).size(16.0).strong());
            ui.horizontal_wrapped(|ui|{
                ui.label(RichText::new(l.t("Tryb","Mode")).color(MUTED));
                if ui.add(egui::Button::new(l.t("Audio","Audio")).fill(if self.codec!="mp4"{PRIMARY}else{SIDEBAR})).clicked()&&self.codec=="mp4"{self.codec="mp3".into();}
                if ui.add_enabled(!self.local,egui::Button::new(l.t("Wideo","Video")).fill(if self.codec=="mp4"{PRIMARY}else{SIDEBAR})).clicked(){self.codec="mp4".into();}
                ui.separator();
                ui.label(RichText::new(l.t("Format","Format")).color(MUTED));
                let video=self.codec=="mp4";
                let codecs=media::FORMATS.iter().copied().filter(|c| if video{*c=="mp4"}else{*c!="mp4"&&(!self.local||*c!="best")});
                egui::ComboBox::from_id_salt("codec").selected_text(self.codec.to_uppercase()).show_ui(ui,|ui|{
                    for codec in codecs {ui.selectable_value(&mut self.codec,codec.to_owned(),codec.to_uppercase());}
                });
                if video {
                    ui.label(RichText::new(l.t("Rozdzielczość","Resolution")).color(MUTED));
                    egui::ComboBox::from_id_salt("height").selected_text(if self.height==0{l.t("Najlepsza","Best").into()}else{format!("{}p",self.height)}).show_ui(ui,|ui|{
                        for h in [0,480,720,1080,1440,2160] { ui.selectable_value(&mut self.height,h,if h==0{l.t("Najlepsza","Best").into()}else{format!("{h}p")}); }
                    });
                } else if ["mp3","m4a","aac","opus","vorbis"].contains(&self.codec.as_str()) {
                    ui.label(RichText::new(l.t("Jakość","Quality")).color(MUTED));
                    let rates:&[&str]=if ["opus","vorbis"].contains(&self.codec.as_str()){&["128","96"]}else if self.codec=="mp3"{&["320","256","192","128","96","0"]}else{&["320","256","192","128","96"]};
                    if !rates.contains(&self.quality.as_str()){self.quality=rates[0].into();}
                    egui::ComboBox::from_id_salt("quality").selected_text(if self.quality=="0"{"VBR V0".into()}else{format!("{} kb/s",self.quality)}).show_ui(ui,|ui|{
                        for rate in rates {ui.selectable_value(&mut self.quality,(*rate).to_owned(),if *rate=="0"{"VBR V0".into()}else{format!("{rate} kb/s")});}
                    });
                }
            });
            if !self.local&&!["mp4","wav","aac"].contains(&self.codec.as_str()){ui.checkbox(&mut self.tags,l.t("Dołącz metadane i okładkę","Include metadata and cover"));}
            if self.codec!="mp4"{ui.label(RichText::new(l.t("Wyższy bitrate nie przywraca jakości utraconej w źródle.","A higher bitrate cannot restore quality lost in the source.")).small().color(MUTED));}
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui|{
            ui.label(RichText::new(format!("{} ({})",if self.local{l.t("Pliki lokalne","Local files")}else{l.t("Wyniki","Results")},self.items.len())).size(19.0).strong());
            if !self.items.is_empty(){
                if ui.button(l.t("Zaznacz wszystkie","Select all")).clicked(){self.selected.fill(true);}
                if ui.button(l.t("Odznacz","Clear")).clicked(){self.selected.fill(false);}
            }
        });
        let count=self.selected.iter().filter(|v|**v).count();
        if !self.items.is_empty(){
            let text=format!("{} ({count})",if self.local{l.t("Konwertuj","Convert")}else{l.t("Pobierz","Download")});
            ui.horizontal(|ui|{
                ui.label(RichText::new(format!("{}: {count}",l.t("Wybrano","Selected"))).color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if ui.add_enabled(!busy&&self.search.is_none()&&count>0&&self.ffmpeg,primary(text)).clicked(){self.start();}
                });
            });
        }
        ui.scope(|ui|{
            if self.items.is_empty(){empty_state(ui,l.t("Twoja biblioteka zaczyna się tutaj","Your library starts here"),l.t("Wyszukaj utwór, wklej link lub zaimportuj MP4.","Search for a track, paste a link or import an MP4."));}
            for (i,item) in self.items.iter().enumerate(){
                let selected=self.selected[i];
                row_card(if selected{Color32::from_rgb(35,31,51)}else{SURFACE},selected).show(ui,|ui|{
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui|{
                        ui.checkbox(&mut self.selected[i],"");
                        ui.vertical(|ui|{
                            ui.label(RichText::new(&item.title).size(15.0).strong());
                            ui.label(RichText::new(format!("{}  {}",if self.local{l.t("Plik lokalny","Local file")}else{&item.channel},media::duration_label(item.duration))).color(MUTED));
                        });
                    });
                });
            }
        });
    }
    fn queue_ui(&mut self,ui:&mut egui::Ui,snapshot:&Value,busy:bool){
        let l=self.lang;
        heading(ui,l.t("Kolejka pobierania","Download queue"),l.t("Śledź zadania i zarządzaj pobieraniem.","Track tasks and manage downloads."));
        let jobs=snapshot["jobs"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let done=jobs.iter().filter(|j|j["status"]=="done").count();
        let failed=jobs.iter().filter(|j|j["status"]=="failed").count();
        let cancelled=jobs.iter().filter(|j|j["status"]=="cancelled").count();
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui|{
                count_label(ui,jobs.len(),l.t("Wszystkie","Total"),TEXT);ui.separator();
                count_label(ui,done,l.t("Gotowe","Done"),GREEN);ui.separator();
                count_label(ui,failed,l.t("Błędy","Failed"),RED);ui.separator();
                count_label(ui,jobs.len().saturating_sub(done+failed+cancelled),l.t("Pozostałe","Remaining"),ACCENT);
            });
            if !jobs.is_empty(){ui.add(egui::ProgressBar::new((done+failed+cancelled) as f32/jobs.len() as f32).text(format!("{}/{}",done+failed+cancelled,jobs.len())));}
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled(busy,egui::Button::new(l.t("Anuluj kolejkę","Cancel queue"))).clicked(){self.queue.cancel();}
                if ui.add_enabled(!busy&&failed>0,primary(l.t("Ponów nieudane","Retry failed").to_owned())).clicked(){let r=self.queue.retry_failed();self.show_result(r);}
            });
        });
        ui.add_space(10.0);
        if jobs.is_empty(){empty_state(ui,l.t("Kolejka jest pusta","Queue is empty"),l.t("Wybierz materiały z wyników wyszukiwania.","Choose items from your search results."));}
        ui.scope(|ui|{
            for j in jobs {
                row_card(SURFACE,false).show(ui,|ui|{
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(j["title"].as_str().unwrap_or("")).size(15.0).strong());
                    let status=j["status"].as_str().unwrap_or("");
                    let c=match status{"done"=>GREEN,"failed"=>RED,"waiting"|"cancelled"=>MUTED,_=>ACCENT};
                    ui.label(RichText::new(format!("{} · {}",l.status(status),j["codec"].as_str().unwrap_or("").to_uppercase())).color(c));
                    if let Some(p)=j["pct"].as_f64(){ui.add(egui::ProgressBar::new((p/100.0).clamp(0.0,1.0) as f32).show_percentage());}
                    else if ["connecting","downloading","processing","converting"].contains(&status){ui.spinner();}
                    if let Some(detail)=j["detail"].as_str().filter(|s|!s.is_empty()){ui.label(RichText::new(detail).color(MUTED));}
                });
            }
        });
    }
    fn history_ui(&mut self,ui:&mut egui::Ui,snapshot:&Value){
        let l=self.lang;
        heading(ui,l.t("Twoja historia","Your history"),l.t("Ostatnio zapisane pliki na tym komputerze.","Recently saved files on this computer."));
        if snapshot["history"].as_array().is_none_or(|v|v.is_empty()){empty_state(ui,l.t("Brak historii","No history"),l.t("Ukończone zadania pojawią się w tym miejscu.","Completed tasks will appear here."));}
        ui.scope(|ui|{
            for (i,j) in snapshot["history"].as_array().into_iter().flatten().enumerate(){
                row_card(SURFACE,false).show(ui,|ui|{
                    ui.set_width(ui.available_width());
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
        heading(ui,l.t("Dziennik zdarzeń","Activity log"),l.t("Diagnostyka bieżącej kolejki, przechowywana w pamięci.","Current queue diagnostics, kept in memory."));
        let lines:Vec<String>=snapshot["events"].as_array().into_iter().flatten().map(|j|{
            format!("{} · {} · {} · {}",j["time"].as_str().unwrap_or(""),l.status(j["status"].as_str().unwrap_or("")),j["title"].as_str().unwrap_or(""),j["detail"].as_str().unwrap_or(""))
        }).collect();
        if ui.button(l.t("Kopiuj logi","Copy logs")).clicked(){ui.ctx().copy_text(lines.join("\n"));}
        if lines.is_empty(){empty_state(ui,l.t("Brak zdarzeń","No events"),l.t("Zdarzenia pojawią się podczas pracy kolejki.","Events will appear while the queue runs."));}
        ui.scope(|ui|{for line in lines{ui.label(RichText::new(line).monospace().size(12.0));}});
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
        egui::TopBottomPanel::top("header").frame(egui::Frame::new().fill(SIDEBAR).inner_margin(egui::Margin::symmetric(20,12))).show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.image((self.logo.id(),egui::vec2(40.0,40.0)));
                ui.vertical(|ui|{
                    ui.horizontal(|ui|{
                        ui.spacing_mut().item_spacing.x=0.0;
                        ui.label(RichText::new("Fala").size(27.0).strong().color(TEXT));
                        ui.label(RichText::new(".").size(27.0).strong().color(ACCENT));
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    ui.selectable_value(&mut self.lang,Lang::En,"EN");
                    ui.selectable_value(&mut self.lang,Lang::Pl,"PL");
                    ui.separator();
                    ui.label(RichText::new(concat!("v",env!("CARGO_PKG_VERSION"))).color(MUTED).small());
                });
            });
        });
        egui::TopBottomPanel::bottom("notice").frame(egui::Frame::new().fill(SIDEBAR).inner_margin(egui::Margin::symmetric(18,9))).show(ctx,|ui|{
            if !self.notice.is_empty(){ui.colored_label(RED,&self.notice);}
            if snapshot["warning"]=="saveFailed"{ui.colored_label(RED,l.t("Nie zapisano ustawień","Settings could not be saved"));}
            ui.horizontal_wrapped(|ui|{
                let label=if busy{l.t("Kolejka aktywna","Queue active")}else if self.search.is_some(){l.t("Wyszukiwanie","Searching")}else{l.t("Gotowa do pracy","Ready")};
                status_dot(ui,if busy||self.search.is_some(){ACCENT}else{GREEN});
                ui.label(RichText::new(label).color(if busy||self.search.is_some(){ACCENT}else{GREEN}));
                ui.separator();
                ui.label(RichText::new(l.t("Bez konta i telemetrii Fali.","No Fala account or telemetry.")).color(MUTED).small());
            });
        });
        egui::SidePanel::left("sidebar").exact_width(212.0).frame(egui::Frame::new().fill(SIDEBAR).inner_margin(egui::Margin::same(14))).show(ctx,|ui|{
            ui.label(RichText::new(l.t("BIBLIOTEKA","LIBRARY")).small().color(MUTED).strong());
            ui.add_space(7.0);
            let jobs=snapshot["jobs"].as_array().map_or(0,Vec::len);
            let history=snapshot["history"].as_array().map_or(0,Vec::len);
            for (p,name,count) in [(Page::Search,l.t("Odkrywaj","Discover"),None),(Page::Queue,l.t("Kolejka","Queue"),Some(jobs)),(Page::History,l.t("Historia","History"),Some(history)),(Page::Logs,l.t("Logi","Logs"),None)]{
                let active=self.page==p;
                let label=if let Some(n)=count{format!("{name}  ·  {n}")}else{name.to_owned()};
                if nav_button(ui,p,&label,active).clicked(){self.page=p;}
            }
            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new(l.t("FOLDER ZAPISU","OUTPUT FOLDER")).small().color(MUTED).strong());
            let folder=snapshot["folder"].as_str().unwrap_or("");
            let short=PathBuf::from(folder);
            ui.label(RichText::new(short.file_name().and_then(|n|n.to_str()).unwrap_or(folder)).strong()).on_hover_text(folder);
            ui.label(RichText::new(l.t("Pliki pozostają na dysku.","Files stay on your disk.")).small().color(MUTED));
            if centered_button(ui,!busy,l.t("Zmień folder","Change folder")).clicked(){
                if let Some(folder)=rfd::FileDialog::new().pick_folder(){let r=self.queue.set_folder(folder);self.show_result(r);}
            }
            if centered_button(ui,true,l.t("Otwórz folder","Open folder")).clicked(){self.reveal(-1);}
            ui.add_space(12.0);
            if !self.ffmpeg {ui.colored_label(RED,l.t("Brak FFmpeg / FFprobe","FFmpeg / FFprobe missing"));}
            else {ui.horizontal(|ui|{status_dot(ui,GREEN);ui.label(RichText::new("FFmpeg / FFprobe").color(GREEN).small());});}
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(20))).show(ctx,|ui|{
            let page=self.page;
            let scroll_id=match page{Page::Search=>"discover",Page::Queue=>"queue",Page::History=>"history",Page::Logs=>"logs"};
            egui::ScrollArea::vertical().id_salt(scroll_id).auto_shrink([false,false])
                .stick_to_bottom(page==Page::Logs).show(ui,|ui|{
                    let width=ui.available_width().min(1000.0);
                    ui.vertical_centered(|ui|{
                        ui.allocate_ui_with_layout(egui::vec2(width,0.0),egui::Layout::top_down(egui::Align::Min),|ui|{
                            ui.set_width(width);
                            match page{
                                Page::Search=>self.search_ui(ui,busy),Page::Queue=>self.queue_ui(ui,&snapshot,busy),
                                Page::History=>self.history_ui(ui,&snapshot),Page::Logs=>self.logs_ui(ui,&snapshot),
                            }
                            ui.add_space(12.0);
                        });
                    });
                });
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
