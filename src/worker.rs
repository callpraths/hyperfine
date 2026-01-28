use std::{sync::mpsc, thread};

use clap::ArgMatches;
use indicatif::{InMemoryTerm, TermLike};

use crate::{
    benchmark::{benchmark_result::BenchmarkResult, scheduler::Scheduler},
    command::Commands,
    export::ExportManager,
    options::Options,
    util::units::Second,
};

pub struct Worker {
    channel_rx: mpsc::Receiver<anyhow::Result<()>>,
    vterm_rx: WorkerRx,
    result: Option<anyhow::Result<()>>,
}

impl Worker {
    pub fn run(cli_arguments: ArgMatches) -> Self {
        let (channel_tx, channel_rx) = mpsc::sync_channel::<anyhow::Result<()>>(1);
        let (vterm_rx, vterm_tx) = setup_shared_space();
        thread::spawn(move || {
            let result = (move || {
                let mut options = Options::from_cli_arguments(&cli_arguments)?;
                let commands = Commands::from_cli_arguments(&cli_arguments)?;
                let export_manager = ExportManager::from_cli_arguments(
                    &cli_arguments,
                    options.time_unit,
                    options.sort_order_exports,
                )?;

                options.validate_against_command_list(&commands)?;

                let mut scheduler = Scheduler::new(&commands, &options, &export_manager);
                scheduler.run_benchmarks(&vterm_tx)?;
                scheduler.print_relative_speed_comparison(&vterm_tx);
                scheduler.final_export(&vterm_tx)?;
                Ok(())
            })();
            channel_tx.send(result).unwrap();
        });
        Self {
            vterm_rx,
            channel_rx,
            result: None,
        }
    }

    pub fn check_result(&mut self) -> &Option<anyhow::Result<()>> {
        if self.result.is_none() {
            match self.channel_rx.try_recv() {
                Ok(result) => self.result = Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.result = Some(Err(anyhow::anyhow!("Worker disconnected")))
                }
                Err(mpsc::TryRecvError::Empty) => { /* Worker is still running */ }
            }
        }
        &self.result
    }

    pub fn vterm_rx(&mut self) -> &mut WorkerRx {
        &mut self.vterm_rx
    }

    pub fn into_result(self) -> Option<anyhow::Result<()>> {
        self.result
    }
}

#[derive(Debug)]
pub struct WorkerRx {
    term: InMemoryTerm,
    rx: mpsc::Receiver<BenchmarkResultOnWire>,
    results: Vec<BenchmarkResult>,
}

impl WorkerRx {
    pub fn term_contents_formatted(&self) -> Vec<u8> {
        self.term.contents_formatted()
    }

    pub fn results(&mut self) -> &Vec<BenchmarkResult> {
        while let Ok(result) = self.rx.try_recv() {
            match result {
                BenchmarkResultOnWire::New(command) => {
                    let mut result = BenchmarkResult::default();
                    result.command = command;
                    self.results.push(result);
                }
                BenchmarkResultOnWire::Incremental(real_time) => {
                    let last_result = self.results.last_mut().unwrap();
                    let mut times = last_result.times.take().unwrap_or_default();
                    times.push(real_time);
                    last_result.times = Some(times);
                }
                BenchmarkResultOnWire::Final(result) => {
                    // Drop the last incrementally built result.
                    self.results.pop();
                    self.results.push(result);
                }
            }
        }
        &self.results
    }
}

enum BenchmarkResultOnWire {
    New(String),         // name
    Incremental(Second), // real_time
    Final(BenchmarkResult),
}

#[derive(Clone, Debug)]
pub struct WorkerTx {
    term: InMemoryTerm,
    tx: mpsc::Sender<BenchmarkResultOnWire>,
}

impl WorkerTx {
    pub fn stdout(&self) -> impl std::io::Write {
        WorkerTxOutput {
            term: self.term.clone(),
        }
    }

    pub fn stderr(&self) -> impl std::io::Write {
        WorkerTxOutput {
            term: self.term.clone(),
        }
    }

    pub fn output_term(&self) -> Box<dyn TermLike> {
        Box::new(self.term.clone())
    }

    pub fn benchmark_result_start(&self, command: String) {
        self.tx.send(BenchmarkResultOnWire::New(command)).unwrap();
    }
    pub fn benchmark_result_incremental(&self, real_time: Second) {
        self.tx
            .send(BenchmarkResultOnWire::Incremental(real_time))
            .unwrap();
    }
    pub fn benchmark_result_final(&self, result: BenchmarkResult) {
        self.tx.send(BenchmarkResultOnWire::Final(result)).unwrap();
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
    // Err this default size is nonsense.
    let term = InMemoryTerm::new(40, 80);
    let (tx, rx) = mpsc::channel::<BenchmarkResultOnWire>();
    (
        WorkerRx {
            term: term.clone(),
            rx,
            results: Vec::new(),
        },
        WorkerTx { term, tx },
    )
}
