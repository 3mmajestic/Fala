use clap::{Parser, Subcommand};
use fala::media::{self, Profile};
use std::{path::PathBuf, sync::{Arc,atomic::{AtomicBool,Ordering}}};

#[derive(Parser)]
#[command(name="Fala", version, about="Fala Rust migration preview")]
struct Cli {
    #[command(subcommand)]
    command: Operation,
}
#[derive(Subcommand)]
enum Operation {
    Search {
        query: String,
        #[arg(long, default_value="youtube")]
        source: String,
    },
    Download {
        query: String,
        #[arg(short, long, default_value="mp3")]
        format: String,
        #[arg(short, long, default_value="320")]
        quality: String,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long, default_value_t=0)]
        height: u32,
        #[arg(long)]
        no_tags: bool,
        #[arg(long)]
        playlist: bool,
    },
    Convert {
        source: PathBuf,
        #[arg(short, long, default_value="mp3")]
        format: String,
        #[arg(short, long, default_value="320")]
        quality: String,
        #[arg(short, long)]
        output: PathBuf,
    },
}
fn execute() -> media::Result<()> {
    let cancel=Arc::new(AtomicBool::new(false));
    let flag=cancel.clone();
    ctrlc::set_handler(move || flag.store(true,Ordering::Release)).map_err(|e|e.to_string())?;
    match Cli::parse().command {
        Operation::Search { query, source } => {
            let items = media::resolve(&query,&source,&cancel)?;
            println!("{}", serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?);
        }
        Operation::Download { query,format,quality,output,height,no_tags,playlist } => {
            let target = media::search_target(&query,"youtube",1)?;
            let p = Profile { codec:format,quality,height,tags:!no_tags,playlist };
            for path in media::download_observed(&target,&output,&p,&cancel,|status,pct|{
                if let Some(pct)=pct{eprint!("\\r{status}: {pct}%   ");}else{eprintln!("{status}");}
            })? { println!("{}",path.display()); }
        }
        Operation::Convert { source,format,quality,output } => {
            let p = Profile {codec:format,quality,height:0,tags:false,playlist:false};
            println!("{}",media::convert(&source,&output,&p,&cancel)?.display());
        }
    }
    Ok(())
}
fn main() -> std::process::ExitCode {
    match execute() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => { eprintln!("Fala: {e}"); std::process::ExitCode::FAILURE }
    }
}
