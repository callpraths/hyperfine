#![cfg_attr(
    all(windows, feature = "windows_process_extensions_main_thread_handle"),
    feature(windows_process_extensions_main_thread_handle)
)]

use std::{env, io::Write};

use benchmark::scheduler::Scheduler;
use cli::get_cli_arguments;
use command::Commands;
use export::ExportManager;
use options::Options;

use anyhow::Result;
use colored::*;

use crate::worker::Worker;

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

fn run() -> Result<()> {
    // Enabled ANSI colors on Windows 10
    #[cfg(windows)]
    colored::control::set_virtual_terminal(true).unwrap();

    let cli_arguments = get_cli_arguments(env::args_os());

    let mut worker = Worker::run(cli_arguments);
    let mut iter = 0;
    loop {
        if let Some(result) = worker.check_result() {
            return worker.into_result().unwrap();
        }

        println!("Iteration {}", iter);
        std::io::stdout()
            .write_all(&worker.vterm_rx().term_contents_formatted())
            .unwrap();
        std::io::stdout().flush().unwrap();

        iter += 1;
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn main() {
    match run() {
        Ok(_) => {}
        Err(e) => {
            eprintln!("{} {:#}", "Error:".red(), e);
            std::process::exit(1);
        }
    }
}
