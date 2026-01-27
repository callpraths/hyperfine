use std::{sync::mpsc, thread};

use clap::ArgMatches;
use indicatif::{InMemoryTerm, TermLike};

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
                let (_rx, tx) = setup_shared_space();

                let mut options = Options::from_cli_arguments(&cli_arguments)?;
                let commands = Commands::from_cli_arguments(&cli_arguments)?;
                let export_manager = ExportManager::from_cli_arguments(
                    &cli_arguments,
                    options.time_unit,
                    options.sort_order_exports,
                )?;

                options.validate_against_command_list(&commands)?;

                let mut scheduler = Scheduler::new(&commands, &options, &export_manager);
                scheduler.run_benchmarks(&mut tx.output(), &mut tx.error())?;
                scheduler.print_relative_speed_comparison(&mut tx.output(), &mut tx.error());
                scheduler.final_export(&mut tx.output())?;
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

#[derive(Clone, Debug)]
pub struct WorkerRx {
    term: InMemoryTerm,
}

impl WorkerRx {
    pub fn term_contents_formatted(&self) -> Vec<u8> {
        self.term.contents_formatted()
    }
}

#[derive(Clone, Debug)]
pub struct WorkerTx {
    term: InMemoryTerm,
}

impl WorkerTx {
    pub fn output(&self) -> impl std::io::Write {
        WorkerTxOutput {
            term: self.term.clone(),
        }
    }

    pub fn error(&self) -> impl std::io::Write {
        WorkerTxOutput {
            term: self.term.clone(),
        }
    }

    pub fn output_term(&self) -> impl TermLike {
        self.term.clone()
    }
}

struct WorkerTxOutput {
    term: InMemoryTerm,
}

impl std::io::Write for WorkerTxOutput {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let s = String::from_utf8_lossy(buf);
        // TODO(prprabhu): InMemoryTerm really should expose a write method.
        self.term.write_str(&s)?;
        Ok(s.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.term.flush()
    }
}

fn setup_shared_space() -> (WorkerRx, WorkerTx) {
    let term = InMemoryTerm::new(20, 20);
    (WorkerRx { term: term.clone() }, WorkerTx { term })
}
