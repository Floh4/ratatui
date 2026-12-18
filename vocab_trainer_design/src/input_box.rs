use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::prelude::{Color, Modifier, Span, Line, Text};

pub struct InputBox {
    pub area: Rect,
    pub style: Style,
    pub mode: InputMode,
    pub title: String,
    pub input: String,
}

enum InputMode {
    Normal,
    Editing,
    Selected,
}

impl Default for InputBox {
    fn default() -> Self {
        InputBox {
            area: Rect::new(5, 5, 30, 3),
            style: Style::new(),
            title: String::from("Input"),
            mode: InputMode::Normal,
            input: String::new(),
        }
    }
}

impl InputBox {
    pub const fn new() -> InputBox {
        InputBox {
            area: Rect::new(5, 5, 30, 3),
            style: Style::new(),
            title: String::new(),
            mode: InputMode::Normal,
            input: String::new(),
        }
    }

    pub fn create(area: Rect, style: Style, title: &str) -> InputBox {
        InputBox {
            area: area,
            style: style,
            title: title.to_string(),
            ..Default::default()
        }
    }

    pub fn add_char(&mut self, character: char) {
        self.input.push(character);
    }

    pub fn del_char(&mut self) {
        self.input.pop();
    }

    pub fn render(&self, frame: &mut Frame) {
        match self.mode {
            InputMode::Normal => {
                let input = if self.input.is_empty() {
                    let mut lines = vec![];
                    lines.push(Line::from(vec![
                            Span::styled("Press e to start writing", Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC))
                    ]));
                    Text::from(lines)
                }
                else {
                    Text::from(self.input.clone())
                };

                let input_box = Paragraph::new(input).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(self.title.clone())
                        .border_type(BorderType::Rounded),
                );
                frame.render_widget(input_box, self.area);
            }
            InputMode::Editing => {
                let input_box = Paragraph::new(self.input.clone()).style(self.style).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(self.title.clone())
                        .border_type(BorderType::Rounded),
                );
                frame.render_widget(input_box, self.area);
            }
            InputMode::Selected => {
                let input = if self.input.is_empty() {
                    let mut lines = vec![];
                    lines.push(Line::from(vec![
                            Span::styled("Press e to start writing", self.style.fg(Color::Gray).add_modifier(Modifier::ITALIC))
                    ]));
                    Text::from(lines)
                }
                else {
                    Text::from(self.input.clone())
                };

                let input_box = Paragraph::new(input).style(self.style).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(self.title.clone())
                        .border_type(BorderType::Rounded),
                );
                frame.render_widget(input_box, self.area);
            }
        }
    }

    pub fn enable(&mut self) {
        self.mode = InputMode::Editing;
    }

    pub fn select(&mut self) {
        self.mode = InputMode::Selected;
    }

    pub fn disable(&mut self) {
        self.mode = InputMode::Normal;
    }
}
