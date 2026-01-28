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
        let (min_y, max_y) = plot_data
            .iter()
            .flat_map(|r| r.points.iter().map(|(_, t)| *t))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), val| {
                (min.min(val), max.max(val))
            });

        let (y_axis_min, y_axis_max) = if min_y.is_infinite() {
            (0.0, 1.0)
        } else {
            let range = max_y - min_y;
            if range == 0.0 {
                (min_y - 1.0, max_y + 1.0)
            } else {
                (min_y - 0.1 * range, max_y + 0.1 * range)
            }
        };

        let mean_lines: Vec<Vec<(f64, f64)>> = plot_data
            .iter()
            .map(|r| {
                let mean = if r.points.is_empty() {
                    0.0
                } else {
                    r.points.iter().map(|(_, y)| y).sum::<f64>() / r.points.len() as f64
                };
                vec![(0.0, mean), (x_axis_max as f64, mean)]
            })
            .collect();

        let datasets = plot_data
            .iter()
            .zip(mean_lines.iter())
            .enumerate()
            .flat_map(|(i, (r, mean_line))| {
                let color = colors[i % colors.len()];

                vec![
                    Dataset::default()
                        .name(r.name)
                        .marker(symbols::Marker::Dot)
                        .graph_type(GraphType::Scatter)
                        .style(Style::default().fg(color))
                        .data(&r.points),
                    Dataset::default()
                        .marker(symbols::Marker::Braille)
                        .graph_type(GraphType::Line)
                        .style(Style::default().fg(color))
                        .data(mean_line.as_slice()),
                ]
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
