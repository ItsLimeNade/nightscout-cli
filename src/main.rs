use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, read};
use tui_textarea::{TextArea, Input, Key};
use ratatui::{
    DefaultTerminal,
    Frame,
    style::{Style, Stylize, Color},
    widgets::{Block, Axis, Chart, Dataset, GraphType, Paragraph},
    symbols,
    text::Span,
    layout::Rect
};

mod settings;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}

#[derive(Debug, Default)]
pub struct App<'a> {
    running: bool,
    nightscout_url: String,
    onboarding: bool,
    textarea: TextArea<'a>,
    input_mode: bool
}

impl App<'_> {
    pub fn new() -> Self {
        let mut app = Self::default();

        // TODO
        // Check if a nightscout URL is set or not. Activate onboarding if not.
        let mut textarea = TextArea::new(vec![String::new()]);
        textarea.set_placeholder_text("Enter your Nightscout URL…");
        textarea.set_placeholder_style(Style::new().fg(Color::DarkGray).italic());
        textarea.set_cursor_style(Style::new().fg(Color::Yellow));

        app.onboarding = true;
        app.input_mode = app.onboarding;
        app.textarea = textarea;
        app
    }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_crossterm_events()?;
        }
        Ok(())
    }

    fn draw_chart(&self) -> Result<Chart> {
        let dataset = Dataset::default()
        .name("Simple Line")
        .marker(symbols::Marker::Dot)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Yellow))
        .data(&[(1.0, 2.0), (2.0, 3.0), (3.0, 5.0), (4.0,4.0)]);

        let x_axis = Axis::default()
        .title("X Axis")
        .style(Style::default().gray())
        .bounds([0.0, 5.0])
        .labels(["0".bold(), "2.5".into(), "5.0".bold()]);

        let y_axis = Axis::default()
        .title("Y Axis")
        .style(Style::default().gray())
        .bounds([0.0, 5.0])
        .labels(["0".bold(), "2.5".into(), "5.0".bold()]);

        let chart = Chart::new(vec![dataset])
            .block(Block::default().title("Chart Example").borders(ratatui::widgets::Borders::ALL))
            .x_axis(x_axis)
            .y_axis(y_axis);

        Ok(chart)
    }

    fn draw_textarea(&self) {
            let mut textarea = TextArea::new(vec![String::new()]);

            
    }
    fn render(&mut self, frame: &mut Frame) {
        if self.onboarding {
            let area: Rect = frame.area(); // Or place within a layout
            let mut ta = &self.textarea;
            frame.render_widget(ta, area);
        } else {
            frame.render_widget(self.draw_chart().unwrap(), frame.area());
        }
    }

    fn handle_crossterm_events(&mut self) -> Result<()> {
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_event(key),
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            _ => {}
        }
        Ok(())
    }

    fn on_key_event(&mut self, key: KeyEvent) {
        
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc | KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => self.quit(),
            _ => {}
        }

        if self.input_mode {
            let input: Input = key.into();
            self.textarea.input(input);

            if key.code == KeyCode::Enter {
                let url = self.textarea.lines()[0].clone();
                self.onboarding = false;
                self.input_mode = false;
                return;
            }
        }
    }

    fn quit(&mut self) {
        self.running = false;
    }
}
