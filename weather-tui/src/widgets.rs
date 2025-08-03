use ratatui::{
  Frame,
  layout::{Constraint, Rect},
  style::{Color, Style, Stylize},
  symbols,
  text::Line,
  widgets::{Axis, Block, Chart, Dataset, GraphType, LegendPosition},
};

/// Trait for a widget, that are rendered on the terminal user interface.
/// Requires a `render` method that takes a mutable reference to a `Frame` and a `Rect` area.
pub trait Widget {
  fn render(&self, frame: &mut Frame, area: Rect);
}

pub struct Compass {
  pub degrees: i32,
}

impl Compass {
  pub fn new(degrees: i32) -> Self {
    Self { degrees }
  }
}

impl Widget for Compass {
  fn render(&self, frame: &mut Frame, area: Rect) {
    frame.render_widget(
      format!("Compass placeholder, degrees: {}", self.degrees),
      area,
    );
  }
}

pub struct LineChart {
  title: String,
  x_axis: String,
  y_axis: String,
  dataset: Vec<(f64, f64)>,
}

impl LineChart {
  pub fn new(dataset: Vec<(f64, f64)>, title: String, x_axis: String, y_axis: String) -> Self {
    Self {
      dataset,
      title,
      x_axis,
      y_axis,
    }
  }
}

impl Widget for LineChart {
  fn render(&self, frame: &mut Frame, area: Rect) {
    let datasets = vec![
      Dataset::default()
        .name(self.title.clone().italic())
        .marker(symbols::Marker::Braille)
        .style(Style::default().fg(Color::Yellow))
        .graph_type(GraphType::Line)
        .data(&self.dataset),
    ];

    let min_x = weather_libs::min(self.dataset.iter().map(|(x, _)| *x).collect()) * 0.9;
    let max_x = weather_libs::max(self.dataset.iter().map(|(x, _)| *x).collect()) * 1.1;
    let min_y = weather_libs::min(self.dataset.iter().map(|(_, y)| *y).collect()) * 0.9;
    let max_y = weather_libs::max(self.dataset.iter().map(|(_, y)| *y).collect()) * 1.1;

    let chart = Chart::new(datasets)
      .block(Block::bordered().title(Line::from("Line chart").cyan().bold().centered()))
      .x_axis(
        Axis::default()
          .title(self.x_axis.clone())
          .style(Style::default().gray())
          .bounds([min_x, max_x]),
      )
      .y_axis(
        Axis::default()
          .title(self.y_axis.clone())
          .style(Style::default().gray())
          .bounds([min_y, max_y]),
      )
      .legend_position(Some(LegendPosition::TopLeft))
      .hidden_legend_constraints((Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)));

    frame.render_widget(chart, area);
  }
}
