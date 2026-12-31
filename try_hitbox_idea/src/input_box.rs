use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::prelude::{Color, Line, Modifier, Span, Text};
use ratatui::style::Style;
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};

#[derive(Debug, PartialEq)]
pub struct InputBox {
    pub area: Rect,               // area of the input box
    pub selected_style: Style,    // highlight it when it is selected
    pub normal_style: Style,      // normal look
    pub mode: InputMode,          // what mode it's currently in
    pub title: String,            // title
    pub input: String,            // the content of the input
    pub text_cursor_index: usize, // the index where the cursor is in the text
}

#[derive(Debug, PartialEq)]
pub enum InputMode {
    Normal,
    Editing,
    Selected,
}

impl Default for InputBox {
    fn default() -> Self {
        InputBox {
            area: Rect::new(5, 5, 30, 3),
            selected_style: Style::new(),
            normal_style: Style::new(),
            mode: InputMode::Normal,
            title: String::from("Input"),
            input: String::new(),
            text_cursor_index: 0,
        }
    }
}

impl InputBox {
    pub const fn new() -> InputBox {
        InputBox {
            area: Rect::new(5, 5, 30, 3),
            selected_style: Style::new(),
            normal_style: Style::new(),
            title: String::new(),
            mode: InputMode::Normal,
            input: String::new(),
            text_cursor_index: 0,
        }
    }

    pub fn create(area: Rect, style: Style, normal_style: Style, title: &str) -> InputBox {
        InputBox {
            area: area,
            selected_style: style,
            normal_style: normal_style,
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
                    lines.push(Line::from(vec![Span::styled(
                        "Press e to start writing",
                        Style::default()
                            .fg(Color::Gray)
                            .add_modifier(Modifier::ITALIC),
                    )]));
                    Text::from(lines)
                } else {
                    Text::from(self.input.clone())
                };

                let input_box = Paragraph::new(input).style(self.normal_style).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(self.title.clone())
                        .border_type(BorderType::Rounded),
                );
                frame.render_widget(input_box, self.area);
            }
            InputMode::Editing => {
                let input_box = Paragraph::new(self.input.clone())
                    .style(self.selected_style)
                    .block(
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
                    lines.push(Line::from(vec![Span::styled(
                        "Press e to start writing",
                        self.selected_style
                            .fg(Color::Gray)
                            .add_modifier(Modifier::ITALIC),
                    )]));
                    Text::from(lines)
                } else {
                    Text::from(self.input.clone())
                };

                let input_box = Paragraph::new(input).style(self.selected_style).block(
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
