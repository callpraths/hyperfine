use anyhow::Result;
use indicatif::InMemoryTerm;

use crate::benchmark::scheduler::Scheduler;
use crate::command::Commands;
use crate::export::ExportManager;
use crate::options::Options;
use clap::ArgMatches;
use tokio::sync::mpsc;

pub enum WorkerMessage {
    Quit,
    QuitErr(anyhow::Error),
}

pub fn run_worker(cli_arguments: ArgMatches, term: InMemoryTerm) -> mpsc::Receiver<WorkerMessage> {
    let (tx, rx) = mpsc::channel::<WorkerMessage>(42);
    tokio::spawn(async move {
        match run_background(cli_arguments, term) {
            Ok(_) => {
                tx.send(WorkerMessage::Quit).await.unwrap();
            }
            Err(e) => {
                tx.send(WorkerMessage::QuitErr(e)).await.unwrap();
            }
        }
    });
    rx
}

fn run_background(cli_arguments: ArgMatches, _term: InMemoryTerm) -> Result<()> {
    let mut options = Options::from_cli_arguments(&cli_arguments)?;
    let commands = Commands::from_cli_arguments(&cli_arguments)?;
    options.validate_against_command_list(&commands)?;
    let export_manager = ExportManager::from_cli_arguments(
        &cli_arguments,
        options.time_unit,
        options.sort_order_exports,
    )?;

    let mut scheduler = Scheduler::new(&commands, &options, &export_manager);
    scheduler.run_benchmarks()?;
    scheduler.print_relative_speed_comparison();
    scheduler.final_export()?;

    Ok(())
}
