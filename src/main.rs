#![cfg_attr(
    all(windows, feature = "windows_process_extensions_main_thread_handle"),
    feature(windows_process_extensions_main_thread_handle)
)]

use std::{env, io::Write};

use ansi_to_tui::IntoText;
use benchmark::scheduler::Scheduler;
use cli::get_cli_arguments;
use command::Commands;
use export::ExportManager;
use options::Options;

use anyhow::Result;
use colored::*;
use ratatui::{
    crossterm::event,
    symbols,
    widgets::{Block, Borders, Chart, Dataset, GraphType, Paragraph},
    DefaultTerminal, Frame,
};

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

    let worker = Worker::run(cli_arguments);
    ratatui::run(|terminal| app(terminal, worker))
}

fn app(terminal: &mut DefaultTerminal, mut worker: Worker) -> Result<()> {
    loop {
        if worker.check_result().is_some() {
            return worker.into_result().unwrap();
        }

        if event::poll(std::time::Duration::from_millis(100))? {
            if let event::Event::Key(key) = event::read()? {
                if key.code == event::KeyCode::Char('c')
                    && key.modifiers.contains(event::KeyModifiers::CONTROL)
                {
                    // What about worker shutdown, eh?
                    return Ok(());
                }
            }
        }

        terminal.draw(|frame| render(frame, &mut worker))?;
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn render(frame: &mut Frame, worker: &mut Worker) {
    let layout = ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints(vec![
            ratatui::layout::Constraint::Min(10),
            ratatui::layout::Constraint::Length(0), // Fixed gap.
            ratatui::layout::Constraint::Percentage(100),
        ])
        .split(frame.area());

    let top = layout[0];
    let bottom = layout[2];

    let text = worker
        .vterm_rx()
        .term_contents_formatted()
        .into_text()
        .unwrap();
    frame.render_widget(
        Paragraph::new(text).block(Block::default().borders(Borders::ALL)),
        top,
    );

    let data = worker
        .vterm_rx()
        .results()
        .iter()
        .map(|r| {
            r.times
                .as_ref()
                .unwrap_or(&Vec::new())
                .iter()
                .enumerate()
                .map(|(i, t)| (i as f64, *t))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let max_iterations = data.iter().map(|r| r.len()).max().unwrap_or(0);
    let x_axis_max = max_iterations / 10 * 10 + 10;
    let y_axis_min = data
        .iter()
        .map(|r| r.iter().map(|(_, t)| t.floor() as u64).min().unwrap_or(0))
        .min()
        .unwrap_or(0) as f64
        - 1.0;
    let y_axis_max = data
        .iter()
        .map(|r| r.iter().map(|(_, t)| t.ceil() as u64).max().unwrap_or(0))
        .max()
        .unwrap_or(0) as f64
        + 1.0;

    let datasets = data
        .iter()
        .map(|r| {
            Dataset::default()
                .name("my data")
                .marker(symbols::Marker::Dot)
                .graph_type(GraphType::Scatter)
                .style(ratatui::style::Style::default().red())
                .data(&r)
        })
        .collect::<Vec<_>>();

    let x_axis_max_label = format!("{x_axis_max}");
    let x_axis = ratatui::widgets::Axis::default()
        .style(ratatui::style::Style::default().green())
        .title("Iteration")
        .bounds([0., x_axis_max as f64])
        .labels(["0", &x_axis_max_label]);

    let y_axis_min_label = format!("{:.1}", y_axis_min);
    let y_axis_max_label = format!("{:.1}", y_axis_max);
    let y_axis = ratatui::widgets::Axis::default()
        .style(ratatui::style::Style::default().green())
        .title("Time (s)")
        .bounds([y_axis_min, y_axis_max])
        .labels([y_axis_min_label, y_axis_max_label]);
    frame.render_widget(
        Chart::new(datasets)
            .x_axis(x_axis)
            .y_axis(y_axis)
            .block(Block::default().borders(Borders::ALL)),
        bottom,
    );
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
