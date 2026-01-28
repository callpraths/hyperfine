use crate::worker::Worker;
use ansi_to_tui::IntoText;
use ratatui::widgets::{Block, Borders, Paragraph, StatefulWidget, Widget};

#[derive(Clone, Copy)]
pub struct Output;

impl Output {
    pub fn new() -> Self {
        Self
    }
}

impl StatefulWidget for Output {
    type State = Worker;

    fn render(
        self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        worker: &mut Worker,
    ) {
        let text = worker
            .vterm_rx()
            .term_contents_formatted()
            .into_text()
            .unwrap();

        Paragraph::new(text)
            .block(Block::default().borders(Borders::ALL))
            .render(area, buf);
    }
}
