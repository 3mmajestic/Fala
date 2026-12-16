#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use fala::{media::{self, Item, Profile, Result}, queue::Queue};
use serde_json::Value;
use std::{path::PathBuf, process::Command, sync::atomic::AtomicBool};
use tauri::{Manager, State};

#[tauri::command]
fn snapshot(queue: State<'_, Queue>, include_logs: bool) -> Value { queue.snapshot(include_logs) }

#[tauri::command]
async fn choose_folder(queue: State<'_, Queue>) -> Result<()> {
    let queue=queue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(folder)=rfd::FileDialog::new().pick_folder() { queue.set_folder(folder)?; }
        Ok(())
    }).await.map_err(|e|e.to_string())?
}

#[tauri::command]
fn reveal(queue: State<'_, Queue>, index:i32) -> Result<()> {
    let path=queue.reveal_path(index)?;
    #[cfg(windows)]
    let mut command={
        let mut c=Command::new("explorer.exe");
        if index == -1 { c.arg(&path); } else { c.arg("/select,").arg(&path); }
        c
    };
    #[cfg(not(windows))]
    let mut command={
        let mut c=Command::new(if cfg!(target_os="macos") {"open"} else {"xdg-open"});
        let target=if index == -1 {path.as_path()} else {path.parent().ok_or("fileMissing")?};
        c.arg(target);
        c
    };
    command.spawn().map_err(|e|e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn find_items(queue:State<'_,Queue>,query:String,source:String)->Result<Option<Value>> {
    let queue=queue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let local=source=="local";
        let items=if local {
            let Some(paths)=rfd::FileDialog::new().add_filter("MP4",&["mp4"]).pick_files() else { return Ok(None); };
            paths.into_iter().filter(|p|p.extension().and_then(|e|e.to_str()).is_some_and(|e|e.eq_ignore_ascii_case("mp4")))
                .map(|p:PathBuf|Item{title:p.file_name().unwrap_or_default().to_string_lossy().into_owned(),channel:String::new(),duration:None,url:p.to_string_lossy().into_owned()}).collect()
        } else {
            media::resolve(&query,&source,&AtomicBool::new(false))?
        };
        Ok(Some(queue.set_items(items,local)))
    }).await.map_err(|e|e.to_string())?
}

#[tauri::command]
fn start(queue:State<'_,Queue>,indices:Vec<usize>,codec:String,quality:String,tags:bool)->Result<()> {
    let height=if codec=="mp4" {quality.parse::<u32>().map_err(|_|"checkFormat")?} else {0};
    queue.start(indices,Profile{codec,quality,height,tags,playlist:false})
}

#[tauri::command]
fn cancel(queue:State<'_,Queue>) { queue.cancel(); }

#[tauri::command]
fn retry_failed(queue:State<'_,Queue>)->Result<()> { queue.retry_failed() }

fn main() {
    tauri::Builder::default()
        .manage(Queue::default())
        .invoke_handler(tauri::generate_handler![snapshot,choose_folder,reveal,find_items,start,cancel,retry_failed])
        .on_window_event(|window,event| {
            if matches!(event,tauri::WindowEvent::CloseRequested{..}) {
                window.state::<Queue>().cancel();
            }
        })
        .run(tauri::generate_context!())
        .expect("Fala desktop startup failed");
}
