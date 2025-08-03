use color_eyre::Result;
use crossterm::event::{self, Event};
use ratatui::{DefaultTerminal, Frame};

use crate::widgets::{LineChart, Widget};

pub struct App {
  pub widgets: Vec<Box<dyn Widget>>,
}

impl App {
  pub fn new() -> Self {
    Self { widgets: vec![] }
  }

  pub fn run(&mut self) -> Result<()> {
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = self.draw(terminal);

    ratatui::restore();
    result
  }

  fn draw(&mut self, mut terminal: DefaultTerminal) -> Result<()> {
    loop {
      terminal.draw(|frame| self.render(frame))?;
      if matches!(event::read()?, Event::Key(_)) {
        break Ok(());
      }
    }
  }

  fn render(&mut self, frame: &mut Frame) {
    let line_chart = LineChart::new(
      [(1., 1.), (4., 4.)].to_vec(),
      "Line Chart".into(),
      "X Axis".into(),
      "Y Axis".into(),
    );
    line_chart.render(frame, frame.area());
  }
}
