use crate::worker::Worker;
use ratatui::{
    style::{Color, Style},
    symbols,
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, StatefulWidget, Widget},
};

#[derive(Clone, Copy)]
pub struct Plot;

impl Plot {
    pub fn new() -> Self {
        Self
    }
}

const RESIZE_WINDOW: usize = 3;

impl StatefulWidget for Plot {
    type State = Worker;

    fn render(
        self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        worker: &mut Worker,
    ) {
        let colors = [
            Color::Red,
            Color::Green,
            Color::Blue,
            Color::Yellow,
            Color::Magenta,
            Color::Cyan,
        ];

        let binding = worker.vterm_rx().results();
        let plot_data = binding
            .iter()
            .map(|r| PlotData {
                name: &r.command,
                points: r
                    .times
                    .as_ref()
                    .unwrap_or(&Vec::new())
                    .iter()
                    .enumerate()
                    .map(|(i, t)| (i as f64, *t))
                    .collect(),
            })
            .collect::<Vec<_>>();

        let max_iterations = plot_data.iter().map(|r| r.points.len()).max().unwrap_or(0);
        let x_axis_max = max_iterations / RESIZE_WINDOW * RESIZE_WINDOW + RESIZE_WINDOW;
        let y_axis_min = plot_data
            .iter()
            .map(|r| {
                r.points
                    .iter()
                    .map(|(_, t)| t.floor() as u64)
                    .min()
                    .unwrap_or(0)
            })
            .min()
            .unwrap_or(0) as f64
            - 1.0;
        let y_axis_max = plot_data
            .iter()
            .map(|r| {
                r.points
                    .iter()
                    .map(|(_, t)| t.ceil() as u64)
                    .max()
                    .unwrap_or(0)
            })
            .max()
            .unwrap_or(0) as f64
            + 1.0;

        let datasets = plot_data
            .iter()
            .enumerate()
            .map(|(i, r)| {
                Dataset::default()
                    .name(r.name)
                    .marker(symbols::Marker::Dot)
                    .graph_type(GraphType::Scatter)
                    .style(Style::default().fg(colors[i % colors.len()]))
                    .data(&r.points)
            })
            .collect::<Vec<_>>();

        let x_axis_max_label = format!("{x_axis_max}");
        let x_axis = Axis::default()
            .style(Style::default())
            .title("Iteration")
            .bounds([0., x_axis_max as f64])
            .labels(["0", &x_axis_max_label]);

        let y_axis_min_label = format!("{:.1}", y_axis_min);
        let y_axis_max_label = format!("{:.1}", y_axis_max);
        let y_axis = Axis::default()
            .style(Style::default())
            .title("Time (s)")
            .bounds([y_axis_min, y_axis_max])
            .labels([y_axis_min_label, y_axis_max_label]);

        Chart::new(datasets)
            .x_axis(x_axis)
            .y_axis(y_axis)
            .block(Block::default().borders(Borders::ALL))
            .render(area, buf);
    }
}

struct PlotData<'a> {
    name: &'a str,
    points: Vec<(f64, f64)>,
}
