use std::{sync::mpsc, thread};

use clap::ArgMatches;

use crate::{
    benchmark::scheduler::Scheduler, command::Commands, export::ExportManager, options::Options,
};

pub struct Worker {
    rx: mpsc::Receiver<anyhow::Result<()>>,
    result: Option<anyhow::Result<()>>,
}

impl Worker {
    pub fn run(cli_arguments: ArgMatches) -> Self {
        let (tx, rx) = mpsc::sync_channel::<anyhow::Result<()>>(1);
        thread::spawn(move || {
            let result = (move || {
                let mut wout = std::io::stdout();
                let mut werr = std::io::stderr();

                let mut options = Options::from_cli_arguments(&cli_arguments)?;
                let commands = Commands::from_cli_arguments(&cli_arguments)?;
                let export_manager = ExportManager::from_cli_arguments(
                    &cli_arguments,
                    options.time_unit,
                    options.sort_order_exports,
                )?;

                options.validate_against_command_list(&commands)?;

                let mut scheduler = Scheduler::new(&commands, &options, &export_manager);
                scheduler.run_benchmarks(&mut wout, &mut werr)?;
                scheduler.print_relative_speed_comparison(&mut wout, &mut werr);
                scheduler.final_export(&mut wout)?;
                Ok(())
            })();
            tx.send(result).unwrap();
        });
        Self { rx, result: None }
    }

    pub fn check_result(&mut self) -> &Option<anyhow::Result<()>> {
        if self.result.is_none() {
            match self.rx.try_recv() {
                Ok(result) => self.result = Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.result = Some(Err(anyhow::anyhow!("Worker disconnected")))
                }
                Err(mpsc::TryRecvError::Empty) => { /* Worker is still running */ }
            }
        }
        &self.result
    }

    pub fn into_result(self) -> Option<anyhow::Result<()>> {
        self.result
    }
}
