#![cfg_attr(
    all(windows, feature = "windows_process_extensions_main_thread_handle"),
    feature(windows_process_extensions_main_thread_handle)
)]

use std::{env, io};

use cli::get_cli_arguments;
use command::Commands;
use indicatif::InMemoryTerm;
use options::Options;
use ratatui::backend::Backend;
use ratatui::prelude::CrosstermBackend;

use anyhow::Result;
use colored::*;

pub mod benchmark;
pub mod cli;
pub mod command;
pub mod error;
pub mod export;
pub mod options;
pub mod outlier_detection;
pub mod output;
pub mod parameter;
pub mod timer;
pub mod util;
mod worker;

async fn run() -> Result<()> {
    // Enabled ANSI colors on Windows 10
    #[cfg(windows)]
    colored::control::set_virtual_terminal(true).unwrap();

    let (width, height) = get_term_size();
    let term = InMemoryTerm::new(width, height);
    let mut rx = worker::run_worker(get_cli_arguments(env::args_os()), term);

    loop {
        tokio::select! {
            maybe_app_event = rx.recv() => {
                match maybe_app_event {
                    Some(worker::WorkerMessage::Quit) => return Ok(()),
                    Some(worker::WorkerMessage::QuitErr(e)) => return Err(e),
                    None => panic!("Worker channel closed unexpectedly"),
                }
            }
        }
    }
}

#[tokio::main]
async fn main() {
    match run().await {
        Ok(_) => {}
        Err(e) => {
            eprintln!("{} {:#}", "Error:".red(), e);
            std::process::exit(1);
        }
    }
}

fn get_term_size() -> (u16, u16) {
    let backend = CrosstermBackend::new(io::stdout());
    let size: ratatui::layout::Size = backend.size().unwrap();
    (size.width, size.height)
}
