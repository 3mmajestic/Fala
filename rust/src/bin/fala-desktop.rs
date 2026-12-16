#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use fala::{media::{self, Item, Profile, Result}, queue::{Queue, GuiSettings, DEFAULT_ACCENT}};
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
const TEXT: Color32 = Color32::from_rgb(244, 242, 247);
const MUTED: Color32 = Color32::from_rgb(179, 181, 189);
const GREEN: Color32 = Color32::from_rgb(126, 213, 170);
const RED: Color32 = Color32::from_rgb(249, 146, 155);

fn mix(a:Color32,b:Color32,t:f32)->Color32 {
    let c=|x:u8,y:u8| (x as f32+(y as f32-x as f32)*t).round() as u8;
    Color32::from_rgb(c(a.r(),b.r()),c(a.g(),b.g()),c(a.b(),b.b()))
}
fn luminance(c:Color32)->f32{
    let channel=|v:u8|{let v=v as f32/255.0;if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}};
    0.2126*channel(c.r())+0.7152*channel(c.g())+0.0722*channel(c.b())
}
fn contrast(a:Color32,b:Color32)->f32 {
    let a=luminance(a);let b=luminance(b);
    (a.max(b)+0.05)/(a.min(b)+0.05)
}
#[derive(Clone, Copy)]
struct Palette {
    accent: Color32,
    primary: Color32,
    soft: Color32,
    hover: Color32,
    border: Color32,
}
impl Palette {
    fn new(rgb:[u8;3])->Self {
    let raw=Color32::from_rgb(rgb[0],rgb[1],rgb[2]);
    let mut accent=raw;
    while contrast(accent,SURFACE)<4.5 {
        let next=mix(accent,Color32::WHITE,0.12);
        if next==accent{accent=Color32::WHITE;break;}
        accent=next;
    }
    let mut primary=mix(raw,BG,0.38);
    while contrast(TEXT,primary)<4.5 {
        let next=mix(primary,Color32::BLACK,0.12);
        if next==primary{primary=Color32::BLACK;break;}
        primary=next;
    }
    Self { accent, primary, soft:mix(SURFACE,accent,0.12),
        hover:mix(SURFACE,accent,0.20), border:mix(BORDER,accent,0.48) }
    }
}
fn accent(ui:&egui::Ui)->Color32{ui.visuals().selection.stroke.color}
fn primary_color(ui:&egui::Ui)->Color32{ui.visuals().selection.bg_fill}
fn apply_theme(ctx:&egui::Context,rgb:[u8;3]){
    let p=Palette::new(rgb);
    let mut visuals=ctx.style().visuals.clone();
    visuals.selection.bg_fill=p.primary;
    visuals.selection.stroke=egui::Stroke::new(1.0,p.accent);
    visuals.widgets.hovered.bg_fill=p.hover;
    visuals.widgets.hovered.weak_bg_fill=p.hover;
    visuals.widgets.hovered.bg_stroke=egui::Stroke::new(1.0,p.border);
    visuals.widgets.active.bg_fill=p.primary;
    visuals.widgets.active.weak_bg_fill=p.primary;
    visuals.widgets.active.bg_stroke=egui::Stroke::new(1.0,p.accent);
    visuals.widgets.open.bg_fill=p.soft;
    visuals.widgets.open.weak_bg_fill=p.soft;
    visuals.widgets.open.bg_stroke=egui::Stroke::new(1.0,p.border);
    visuals.widgets.active.fg_stroke=egui::Stroke::new(1.0,TEXT);
    visuals.widgets.hovered.fg_stroke=egui::Stroke::new(1.0,TEXT);
    visuals.widgets.open.fg_stroke=egui::Stroke::new(1.0,TEXT);
    ctx.set_visuals(visuals);
}
fn surface(fill: Color32) -> egui::Frame {
    egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(16).inner_margin(egui::Margin::same(18))
}

fn primary(ui:&egui::Ui,label: String) -> egui::Button<'static> {
    egui::Button::new(RichText::new(label).color(TEXT)).fill(primary_color(ui)).stroke(egui::Stroke::NONE)
        .min_size(egui::vec2(112.0, 44.0))
}

const ACTION_SIZE: [f32;2]=[152.0,40.0];

fn action_button(ui:&mut egui::Ui,label:&str,enabled:bool,filled:bool)->egui::Response{
    let fill=if filled{primary_color(ui)}else{SURFACE};
    let stroke=if filled{egui::Stroke::NONE}else{egui::Stroke::new(1.0,BORDER)};
    ui.add_enabled_ui(enabled,|ui|{
        ui.add_sized(ACTION_SIZE,egui::Button::new(label).fill(fill).stroke(stroke))
    }).inner
}

fn choice_button(ui:&mut egui::Ui,label:&str,selected:bool,enabled:bool)->egui::Response{
    let fill=if selected{primary_color(ui)}else{SIDEBAR};
    let stroke=egui::Stroke::new(1.0,if selected{accent(ui)}else{BORDER});
    ui.add_enabled(enabled,egui::Button::new(label).fill(fill).stroke(stroke))
}

fn progress(ui:&mut egui::Ui,fraction:f32,label:String){
    // Put the label above the bar, so it remains readable at every fill level.
    ui.label(RichText::new(label).size(12.0).color(TEXT));
    ui.add(egui::ProgressBar::new(fraction.clamp(0.0,1.0))
        .desired_height(8.0).fill(accent(ui)));
}

fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(30.0).strong().color(TEXT));
    ui.label(RichText::new(subtitle).size(14.0).color(MUTED));
    ui.add_space(12.0);
}

fn empty_state(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.add_space(8.0);
    surface(mix(SURFACE,accent(ui),0.045)).stroke(egui::Stroke::new(1.0,mix(BORDER,accent(ui),0.30))).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(100.0, 44.0), egui::Sense::hover());
            for (i, h) in [10.0_f32, 19.0, 32.0, 42.0, 25.0, 36.0, 16.0, 9.0].into_iter().enumerate() {
                let x = rect.center().x - 42.0 + 12.0 * i as f32;
                ui.painter().line_segment([egui::pos2(x, rect.center().y - h / 2.0), egui::pos2(x, rect.center().y + h / 2.0)],
                    egui::Stroke::new(5.0, accent(ui)));
            }
            ui.add_space(10.0);
            ui.label(RichText::new(title).size(19.0).strong());
            ui.label(RichText::new(subtitle).color(MUTED));
            ui.add_space(8.0);
        });
    });
}

fn row_card(ui:&egui::Ui,fill: Color32, selected: bool) -> egui::Frame {
    egui::Frame::new().fill(fill)
        .stroke(egui::Stroke::new(1.0, if selected { accent(ui) } else { BORDER }))
        .corner_radius(12).inner_margin(egui::Margin::same(12))
}

fn count_label(ui: &mut egui::Ui, value: usize, label: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(value.to_string()).size(24.0).strong().color(color));
        ui.label(RichText::new(label).size(12.0).color(MUTED));
    });
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Search, Queue, History, Logs, Settings, Licenses }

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
    let fill=if active{mix(SIDEBAR,accent(ui),0.22)}else if response.hovered(){mix(SURFACE,accent(ui),0.10)}else{SIDEBAR};
    painter.rect_filled(rect,12,fill);
    if active || response.has_focus(){
        painter.rect_stroke(rect,12,egui::Stroke::new(1.0,mix(BORDER,accent(ui),0.55)),egui::StrokeKind::Inside);
    }
    if active{
        let marker=egui::Rect::from_center_size(egui::pos2(rect.left()+3.0,rect.center().y),egui::vec2(3.0,22.0));
        painter.rect_filled(marker,2,accent(ui));
    }
    let color=if active{accent(ui)}else{MUTED};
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
        Page::Settings|Page::Licenses=>{
            for (y,x) in [(-5.0,-2.0),(0.0,3.0),(5.0,-3.0)]{
                painter.line_segment([p(-7.0,y),p(7.0,y)],stroke);
                painter.circle_filled(p(x,y),2.5,fill);
                painter.circle_stroke(p(x,y),2.5,stroke);
            }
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
    fn error(self,value:&str)->String{
        if let Some(tool)=value.strip_prefix("toolMissing:"){
            return format!("{}: {tool}. {}",self.t("Brak narzędzia","Missing tool"),self.t("Umieść je obok Fala.exe lub dodaj do PATH.","Place it next to Fala.exe or add it to PATH."));
        }
        let translated=match value{
            "checkQueue"=>self.t("Kolejka jest zajęta, nie wybrano plików lub brakuje FFmpeg.","Queue is busy, no files selected, or FFmpeg is missing."),
            "checkFormat"=>self.t("Ten format nie jest obsługiwany w wybranym trybie.","This format is not supported in the selected mode."),
            "fileMissing"=>self.t("Plik został przeniesiony lub usunięty.","The file was moved or deleted."),
            "noOutput"=>self.t("Nie znaleziono pliku wynikowego. Sprawdź logi i ustawienia formatu.","No output file was found. Check the logs and format settings."),
            "saveFailed"=>self.t("Nie udało się zapisać ustawień. Sprawdź uprawnienia.","Settings could not be saved. Check permissions."),
            "searchTimeout"=>self.t("Wyszukiwanie przekroczyło 120 s. Sprawdź połączenie i spróbuj ponownie.","Search exceeded 120 s. Check your connection and try again."),
            "cancelled"=>self.t("Operacja anulowana.","Operation cancelled."),
            "Empty query"=>self.t("Wpisz tytuł lub adres URL.","Enter a title or URL."),
            "Expected an existing MP4 file"=>self.t("Wybierz istniejący plik MP4.","Choose an existing MP4 file."),
            "Invalid folder"=>self.t("Wybrany folder nie istnieje.","The selected folder does not exist."),
            _=>return value.to_owned(),
        };
        translated.into()
    }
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

const OWN_LICENSE:&str=include_str!("../../../LICENSE");
const NOTICE_JSON:&str=include_str!(concat!(env!("OUT_DIR"),"/fala-notices.json"));

#[derive(serde::Deserialize)]
struct LicenseEntry{
    name:String,
    version:String,
    license:String,
    repository:Option<String>,
    text:String,
    needs_review:bool,
}
fn license_entries()->&'static [LicenseEntry]{
    static ENTRIES:std::sync::OnceLock<Vec<LicenseEntry>>=std::sync::OnceLock::new();
    ENTRIES.get_or_init(||serde_json::from_str(NOTICE_JSON).expect("Generated license bundle")).as_slice()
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
    theme_rgb: [u8;3],
    saved_gui: GuiSettings,
    license_query:String,
    license_selected:usize,
    search: Option<Search>,
    notice: String,
    closing: bool,
    ffmpeg: bool,
    logo: egui::TextureHandle,
}
impl Fala {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let queue = Queue::default();
        let saved_gui=queue.gui_settings();
        let theme_rgb=saved_gui.accent;
        let lang=if saved_gui.language=="en"{Lang::En}else{Lang::Pl};
        let initial=Palette::new(theme_rgb);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG;
        visuals.window_fill = SURFACE;
        visuals.extreme_bg_color = Color32::from_rgb(17, 18, 21);
        visuals.faint_bg_color = SIDEBAR;
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT);
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT);
        visuals.selection.bg_fill = initial.primary;
        visuals.selection.stroke = egui::Stroke::new(1.0, initial.accent);
        for widget in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active, &mut visuals.widgets.open, &mut visuals.widgets.noninteractive] {
            widget.corner_radius = egui::CornerRadius::same(8);
            widget.bg_stroke = egui::Stroke::new(1.0, BORDER);
        }
        visuals.widgets.inactive.bg_fill = SURFACE;
        visuals.widgets.inactive.weak_bg_fill = SURFACE;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(47, 42, 67);
        visuals.widgets.hovered.weak_bg_fill = visuals.widgets.hovered.bg_fill;
        visuals.widgets.active.bg_fill = initial.primary;
        visuals.widgets.active.weak_bg_fill = initial.primary;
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
        apply_theme(ctx,theme_rgb);
        let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/Fala.png")).expect("Fala logo");
        let logo = ctx.load_texture("fala-logo", egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba), Default::default());
        let ffmpeg = queue.snapshot(false)["ffmpeg"].as_bool().unwrap_or(false);
        Self {queue,query:String::new(),source:"youtube",items:vec![],selected:vec![],local:false,
            codec:"mp3".into(),quality:"320".into(),height:1080,tags:true,page:Page::Search,
            lang,theme_rgb,saved_gui,license_query:String::new(),license_selected:0,search:None,notice:String::new(),closing:false,ffmpeg,logo}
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
                    if choice_button(ui,name,active,true).clicked(){self.source=id;}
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
                if ui.add_enabled(ready,primary(ui,l.t("Szukaj","Search").to_owned())).clicked() ||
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
                if choice_button(ui,l.t("Audio","Audio"),self.codec!="mp4",true).clicked()&&self.codec=="mp4"{self.codec="mp3".into();}
                if choice_button(ui,l.t("Wideo","Video"),self.codec=="mp4",!self.local).clicked(){self.codec="mp4".into();}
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
                    if ui.add_enabled(!busy&&self.search.is_none()&&count>0&&self.ffmpeg,primary(ui,text)).clicked(){self.start();}
                });
            });
        }
        ui.scope(|ui|{
            if self.items.is_empty(){empty_state(ui,l.t("Twoja biblioteka zaczyna się tutaj","Your library starts here"),l.t("Wyszukaj utwór, wklej link lub zaimportuj MP4.","Search for a track, paste a link or import an MP4."));}
            for (i,item) in self.items.iter().enumerate(){
                let selected=self.selected[i];
                row_card(ui,if selected{mix(SURFACE,accent(ui),0.09)}else{SURFACE},selected).show(ui,|ui|{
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
                count_label(ui,jobs.len().saturating_sub(done+failed+cancelled),l.t("Pozostałe","Remaining"),accent(ui));
            });
            if !jobs.is_empty(){progress(ui,(done+failed+cancelled) as f32/jobs.len() as f32,format!("{}: {}/{}",l.t("Zakończone","Finished"),done+failed+cancelled,jobs.len()));}
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled(busy,egui::Button::new(l.t("Anuluj kolejkę","Cancel queue"))).clicked(){self.queue.cancel();}
                if ui.add_enabled(!busy&&failed>0,primary(ui,l.t("Ponów nieudane","Retry failed").to_owned())).clicked(){let r=self.queue.retry_failed();self.show_result(r);}
            });
        });
        ui.add_space(10.0);
        if jobs.is_empty(){empty_state(ui,l.t("Kolejka jest pusta","Queue is empty"),l.t("Wybierz materiały z wyników wyszukiwania.","Choose items from your search results."));}
        ui.scope(|ui|{
            for j in jobs {
                row_card(ui,SURFACE,false).show(ui,|ui|{
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(j["title"].as_str().unwrap_or("")).size(15.0).strong());
                    let status=j["status"].as_str().unwrap_or("");
                    let c=match status{"done"=>GREEN,"failed"=>RED,"waiting"|"cancelled"=>MUTED,_=>accent(ui)};
                    ui.label(RichText::new(format!("{} · {}",l.status(status),j["codec"].as_str().unwrap_or("").to_uppercase())).color(c));
                    if let Some(p)=j["pct"].as_f64(){progress(ui,(p/100.0) as f32,format!("{p:.0}%"));}
                    else if ["connecting","downloading","processing","converting"].contains(&status){ui.spinner();}
                    if let Some(detail)=j["detail"].as_str().filter(|s|!s.is_empty()){ui.label(RichText::new(if status=="failed"{l.error(detail)}else{detail.to_owned()}).color(MUTED));}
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
                row_card(ui,SURFACE,false).show(ui,|ui|{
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
    fn save_gui(&mut self, settings:GuiSettings){
        match self.queue.set_gui_settings(settings.clone()){
            Ok(())=>{self.saved_gui=settings;self.notice.clear();}
            Err(_)=>self.notice=self.lang.t("Nie udało się zapisać ustawień.","Settings could not be saved.").into(),
        }
    }

    fn settings_ui(&mut self,ui:&mut egui::Ui,busy:bool){
        let l=self.lang;
        heading(ui,l.t("Ustawienia","Settings"),l.t("Wygląd i zachowanie aplikacji.","Appearance and application preferences."));
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.label(RichText::new(l.t("Wygląd","Appearance")).size(18.0).strong());
            ui.label(RichText::new(l.t("Ciemny interfejs pozostaje neutralny. Kolor akcentu zmienia zaznaczenia, przyciski i wskaźniki postępu.","The dark interface stays neutral. The accent changes selections, buttons and progress indicators.")).color(MUTED));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui|{
                for (pl,en,rgb) in [
                    ("Fala","Fala",DEFAULT_ACCENT),
                    ("MOST","MOST",[255,171,123]),
                    ("Błękit","Blue",[109,168,255]),
                    ("Mięta","Mint",[93,213,167]),
                    ("Róż","Rose",[242,133,173]),
                ] {
                    let swatch=Color32::from_rgb(rgb[0],rgb[1],rgb[2]);
                    let (ink,bg)=if contrast(TEXT,swatch)>=4.5{(TEXT,swatch)}else{(BG,swatch)};
                    let selected=self.theme_rgb==rgb;
                    if ui.add(egui::Button::new(RichText::new(l.t(pl,en)).color(ink)).fill(bg)
                        .stroke(egui::Stroke::new(if selected{2.0}else{0.0},TEXT))).clicked(){self.theme_rgb=rgb;}
                }
            });
            ui.horizontal_wrapped(|ui|{
                ui.label(l.t("Własny kolor","Custom color"));
                ui.color_edit_button_srgb(&mut self.theme_rgb);
                let [r,g,b]=self.theme_rgb;
                ui.label(RichText::new(format!("#{r:02X}{g:02X}{b:02X}")).monospace().color(MUTED));
            });
            ui.label(RichText::new(l.t("Kolory tekstu i przycisków są dopasowywane automatycznie dla czytelności.","Text and button colors adapt automatically for readability.")).small().color(MUTED));
            let preview=Palette::new(self.theme_rgb);
            row_card(ui,preview.soft,false).stroke(egui::Stroke::new(1.0,preview.border)).show(ui,|ui|{
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui|{
                    status_dot(ui,preview.accent);
                    ui.label(RichText::new(l.t("Podgląd akcentu","Accent preview")).color(preview.accent).strong());
                    ui.label(RichText::new(l.t("Aktywny element","Active item")).color(TEXT).background_color(preview.primary));
                });
                ui.add(egui::ProgressBar::new(0.65).desired_height(8.0).fill(preview.accent));
            });
            ui.add_space(4.0);
            let dirty=self.theme_rgb!=self.saved_gui.accent;
            ui.label(RichText::new(if dirty{l.t("Niezapisane zmiany","Unsaved changes")}else{l.t("Akcent zapisany","Accent saved")}).small().color(if dirty{preview.accent}else{MUTED}));
            ui.horizontal_wrapped(|ui|{
                if action_button(ui,l.t("Zapisz akcent","Save accent"),dirty,true).clicked(){
                    let mut settings=self.saved_gui.clone();settings.accent=self.theme_rgb;self.save_gui(settings);
                }
                if action_button(ui,l.t("Domyślny fiolet","Default purple"),self.theme_rgb!=DEFAULT_ACCENT,false).clicked(){self.theme_rgb=DEFAULT_ACCENT;}
                if action_button(ui,l.t("Cofnij zmiany","Discard changes"),dirty,false).clicked(){self.theme_rgb=self.saved_gui.accent;}
            });
        });
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.label(RichText::new(l.t("Zachowanie","Behavior")).size(18.0).strong());
            ui.horizontal_wrapped(|ui|{
                ui.label(l.t("Język","Language"));
                if choice_button(ui,"Polski",self.lang==Lang::Pl,true).clicked(){self.lang=Lang::Pl;}
                if choice_button(ui,"English",self.lang==Lang::En,true).clicked(){self.lang=Lang::En;}
            });
            ui.separator();
            ui.label(RichText::new(l.t("Folder zapisu","Output folder")).strong());
            ui.label(self.queue.snapshot(false)["folder"].as_str().unwrap_or(""));
            ui.horizontal_wrapped(|ui|{
                if action_button(ui,l.t("Zmień folder","Change folder"),!busy,false).clicked(){
                    if let Some(folder)=rfd::FileDialog::new().pick_folder(){let r=self.queue.set_folder(folder);self.show_result(r);}
                }
                if action_button(ui,l.t("Otwórz folder","Open folder"),true,false).clicked(){self.reveal(-1);}
            });
        });
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.label(RichText::new(l.t("O programie","About")).size(18.0).strong());
            ui.label(RichText::new(concat!("Fala ",env!("CARGO_PKG_VERSION"))).strong());
            ui.label(l.t("Downloader i konwerter multimediów · 3mmajestic","Media downloader and converter · 3mmajestic"));
            ui.label(RichText::new(l.t("Rust / egui · Bez odtwarzacza, kont i telemetrii Fali.","Rust / egui · No player, account or Fala telemetry.")).color(MUTED));
            ui.label(RichText::new(l.t("Licencja Fali: MIT","Fala license: MIT")).color(accent(ui)));
            if action_button(ui,l.t("Licencje i autorzy","Licenses & credits"),true,false).clicked(){
                self.page=Page::Licenses;
                ui.ctx().request_repaint();
            }
        });
    }

    fn licenses_ui(&mut self,ui:&mut egui::Ui){
        let l=self.lang;
        if ui.button(l.t("Wróć do ustawień","Back to settings")).clicked(){
            self.page=Page::Settings;
            ui.ctx().request_repaint();
        }
        heading(ui,l.t("Licencje i autorzy","Licenses & credits"),l.t("Informacje dostępne lokalnie, bez połączenia z internetem.","Available offline, without an internet connection."));
        let entries=license_entries();
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Fala · MIT").size(18.0).strong());
            ui.label("Copyright (c) 2026 3mmajestic");
            if ui.button(l.t("Kopiuj licencję MIT","Copy MIT license")).clicked(){ui.ctx().copy_text(OWN_LICENSE.to_owned());}
            egui::CollapsingHeader::new(l.t("Pełny tekst licencji Fali","Full Fala license text")).default_open(false).show(ui,|ui|{
                ui.add(egui::Label::new(OWN_LICENSE).selectable(true).wrap());
            });
        });
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.label(RichText::new(l.t("Komponenty zewnętrzne","Third-party components")).size(18.0).strong());
            if entries.is_empty(){
                ui.label(l.t("Kompilacja deweloperska bez wygenerowanego wykazu. Użyj Build_EXE.bat, aby osadzić teksty licencji.","Development build without a generated inventory. Use Build_EXE.bat to embed notices."));
                ui.label(include_str!("../../../THIRD_PARTY_NOTICES.md"));
                return;
            }
            ui.label(format!("{}: {}",l.t("Komponenty","Components"),entries.len()));
            let missing=entries.iter().filter(|e|e.needs_review).count();
            if missing>0{
                ui.colored_label(MUTED,format!("{}: {missing}",l.t("Wpisy wymagające weryfikacji licencyjnej","Entries requiring license review")));
            }
            ui.add(egui::TextEdit::singleline(&mut self.license_query)
                .margin(egui::Margin::symmetric(12,8))
                .hint_text(l.t("Szukaj nazwy lub licencji","Search name or license"))
                .desired_width(ui.available_width()));
            let query=self.license_query.trim().to_lowercase();
            let matches:Vec<usize>=entries.iter().enumerate().filter(|(_,e)|
                query.is_empty()||e.name.to_lowercase().contains(&query)||e.license.to_lowercase().contains(&query)).map(|(i,_)|i).collect();
            if matches.is_empty(){
                ui.label(l.t("Brak wyników.","No results."));
                return;
            }
            if !matches.contains(&self.license_selected){self.license_selected=matches[0];}
            egui::ComboBox::from_id_salt("license_component").width(ui.available_width().min(460.0))
                .selected_text(format!("{} {}",entries[self.license_selected].name,entries[self.license_selected].version))
                .show_ui(ui,|ui|{
                    for i in matches{
                        let e=&entries[i];
                        ui.selectable_value(&mut self.license_selected,i,format!("{} {}",e.name,e.version));
                    }
                });
            let e=&entries[self.license_selected];
            ui.separator();
            ui.label(RichText::new(&e.license).strong().color(accent(ui)));
            if let Some(url)=&e.repository{ui.add(egui::Label::new(url).selectable(true).wrap());}
            if e.needs_review{ui.label(RichText::new(l.t("Brakuje pełnych informacji w źródłowej paczce lub wymagają sprawdzenia.","The source package lacks complete notices or requires review.")).color(MUTED));}
            if ui.button(l.t("Kopiuj tekst licencji","Copy license text")).clicked(){ui.ctx().copy_text(e.text.clone());}
            ui.add(egui::Label::new(&e.text).selectable(true).wrap());
        });
        surface(SURFACE).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.label(RichText::new(l.t("Narzędzia instalowane osobno","Separately installed tools")).size(18.0).strong());
            ui.label(l.t("Nie są dołączone do Fala.exe. Obowiązują ich własne licencje i warunki dystrybucji.","Not bundled in Fala.exe. Their own licenses and distribution terms apply."));
            ui.hyperlink_to("yt-dlp","https://github.com/yt-dlp/yt-dlp#licensing");
            ui.hyperlink_to("FFmpeg / FFprobe","https://ffmpeg.org/legal.html");
            ui.hyperlink_to("Deno (optional)","https://github.com/denoland/deno/blob/main/LICENSE.md");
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
        let previous_theme=self.theme_rgb;
        let previous_lang=self.lang;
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
                        ui.label(RichText::new(".").size(27.0).strong().color(accent(ui)));
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if choice_button(ui,"EN",self.lang==Lang::En,true).clicked(){self.lang=Lang::En;}
                    if choice_button(ui,"PL",self.lang==Lang::Pl,true).clicked(){self.lang=Lang::Pl;}
                    ui.separator();
                    ui.label(RichText::new(concat!("v",env!("CARGO_PKG_VERSION"))).color(MUTED).small());
                });
            });
        });
        egui::TopBottomPanel::bottom("notice").frame(egui::Frame::new().fill(SIDEBAR).inner_margin(egui::Margin::symmetric(18,9))).show(ctx,|ui|{
            if !self.notice.is_empty(){ui.colored_label(RED,l.error(&self.notice));}
            if snapshot["warning"]=="saveFailed"{ui.colored_label(RED,l.t("Nie zapisano ustawień","Settings could not be saved"));}
            ui.horizontal_wrapped(|ui|{
                let label=if busy{l.t("Kolejka aktywna","Queue active")}else if self.search.is_some(){l.t("Wyszukiwanie","Searching")}else{l.t("Gotowa do pracy","Ready")};
                status_dot(ui,if busy||self.search.is_some(){accent(ui)}else{GREEN});
                ui.label(RichText::new(label).color(if busy||self.search.is_some(){accent(ui)}else{GREEN}));
                ui.separator();
                ui.label(RichText::new(l.t("Bez konta i telemetrii Fali.","No Fala account or telemetry.")).color(MUTED).small());
            });
        });
        egui::SidePanel::left("sidebar").exact_width(212.0).frame(egui::Frame::new().fill(SIDEBAR).inner_margin(egui::Margin::same(14))).show(ctx,|ui|{
            ui.label(RichText::new(l.t("BIBLIOTEKA","LIBRARY")).small().color(MUTED).strong());
            ui.add_space(7.0);
            let jobs=snapshot["jobs"].as_array().map_or(0,Vec::len);
            let history=snapshot["history"].as_array().map_or(0,Vec::len);
            for (p,name,count) in [(Page::Search,l.t("Odkrywaj","Discover"),None),(Page::Queue,l.t("Kolejka","Queue"),Some(jobs)),(Page::History,l.t("Historia","History"),Some(history)),(Page::Logs,l.t("Logi","Logs"),None),(Page::Settings,l.t("Ustawienia","Settings"),None)]{
                let active=self.page==p||(self.page==Page::Licenses&&p==Page::Settings);
                let label=if let Some(n)=count{format!("{name}  ·  {n}")}else{name.to_owned()};
                if nav_button(ui,p,&label,active).clicked(){self.page=p;ctx.request_repaint();}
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
            let scroll_id=match page{Page::Search=>"discover",Page::Queue=>"queue",Page::History=>"history",Page::Logs=>"logs",Page::Settings=>"settings",Page::Licenses=>"licenses"};
            egui::ScrollArea::vertical().id_salt(scroll_id).auto_shrink([false,false])
                .stick_to_bottom(page==Page::Logs).show(ui,|ui|{
                    let width=ui.available_width().min(1000.0);
                    ui.vertical_centered(|ui|{
                        ui.allocate_ui_with_layout(egui::vec2(width,0.0),egui::Layout::top_down(egui::Align::Min),|ui|{
                            ui.set_width(width);
                            match page{
                                Page::Search=>self.search_ui(ui,busy),Page::Queue=>self.queue_ui(ui,&snapshot,busy),
                                Page::History=>self.history_ui(ui,&snapshot),Page::Logs=>self.logs_ui(ui,&snapshot),Page::Settings=>self.settings_ui(ui,busy),Page::Licenses=>self.licenses_ui(ui),
                            }
                            ui.add_space(12.0);
                        });
                    });
                });
        });
        if self.theme_rgb!=previous_theme {apply_theme(ctx,self.theme_rgb);ctx.request_repaint();}
        if self.lang!=previous_lang{
            let mut settings=self.saved_gui.clone();
            settings.language=if self.lang==Lang::Pl{"pl"}else{"en"}.into();
            self.save_gui(settings);
            ctx.request_repaint();
        }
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

#[cfg(test)]
mod theme_tests{
    use super::*;
    #[test]
    fn embedded_notices_parse_and_include_fonts_when_generated(){
        assert!(OWN_LICENSE.contains("Copyright (c) 2026 3mmajestic"));
        let entries=license_entries();
        if option_env!("FALA_NOTICE_BUNDLE").is_some(){
            assert!(!entries.is_empty());
            let fonts=entries.iter().find(|e|e.name=="epaint_default_fonts").expect("font notices");
            assert!(fonts.text.contains("OFL"));
            assert!(fonts.text.contains("UFL"));
            assert!(fonts.text.contains("emoji-icon-font-mit-license"));
        }
    }
    #[test]
    fn settings_actions_use_equal_dimensions(){
        let ctx=egui::Context::default();
        let _=ctx.run(egui::RawInput::default(),|ctx|{
            egui::CentralPanel::default().show(ctx,|ui|{
                ui.horizontal_wrapped(|ui|{
                    let a=action_button(ui,"Zapisz akcent",true,true);
                    let b=action_button(ui,"Domyślny fiolet",true,false);
                    let c=action_button(ui,"Cofnij zmiany",false,false);
                    assert_eq!(a.rect.size(),b.rect.size());
                    assert_eq!(b.rect.size(),c.rect.size());
                });
            });
        });
    }
    #[test]
    fn accents_and_buttons_have_readable_contrast(){
        for r in [0,32,128,255]{for g in [0,32,128,255]{for b in [0,32,128,255]{
            let p=Palette::new([r,g,b]);
            assert!(contrast(p.accent,SURFACE)>=4.5);
            assert!(contrast(TEXT,p.primary)>=4.5);
            assert!(contrast(TEXT,p.soft)>=4.5);
            assert!(contrast(TEXT,p.hover)>=4.5);
        }}}
    }
}
