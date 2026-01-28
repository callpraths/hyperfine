use anyhow::Result;
use ratatui::{
    crossterm::event,
    layout::{Constraint, Direction, Layout},
    DefaultTerminal,
};

use crate::ui::output::Output;
use crate::ui::plot::Plot;
use crate::worker::Worker;

pub fn app(terminal: &mut DefaultTerminal, worker: Worker) -> Result<()> {
    let mut app = App::new(worker);
    loop {
        if app.worker.check_result().is_some() {
            return app.worker.into_result().unwrap();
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

        terminal.draw(|frame| {
            app.render(frame);
        })?;
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

pub struct App {
    worker: Worker,
    output: Output,
    plot: Plot,
}

impl App {
    pub fn new(worker: Worker) -> Self {
        Self {
            worker,
            output: Output::new(),
            plot: Plot::new(),
        }
    }

    pub fn render(&mut self, frame: &mut ratatui::Frame) {
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Min(10),
                Constraint::Length(0), // Fixed gap.
                Constraint::Percentage(100),
            ])
            .split(frame.area());

        let top = layout[0];
        let bottom = layout[2];

        frame.render_stateful_widget(self.output, top, &mut self.worker);
        frame.render_stateful_widget(self.plot, bottom, &mut self.worker);
    }
}
