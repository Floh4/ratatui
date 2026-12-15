// Plan for a input box module:
// How should it be activated / deactivated?
//  - make a function that enables it
//  - if you enter or press esc than you exit it
//
// (how do you get the input?
//  - make a function to get the input)
//
// What fields should the stuct InputBox have?
//  - area
//  - style
//  - mode
//  - title (not necessary)
//  - input
// (- cursor_pos)
//
// Mode:
//  - Normal: It doesnt take input
//  - Editing: It takes the Input
//  - Selected: The cursor is on the box -> Then you can start editing
//
// How is it gonna be rendered?
//  - pub fn render
//  - highlight the box when in editing mode
//  -
//
// (  Maybe make it so that if the input box is running the rest is not running
//    - run() : loop {...}
//    - it could be problematic if the rest isnt then rendered...  )
//
// How to Handle Input?
//  - add_char: push a char to input
//  - remove_last: pop last char
//  - pub read(key): take a KeyEvent as input

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::prelude::{Color, Line, Modifier, Span, Text};
use ratatui::style::Style;
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};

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

    pub fn set_style(mut self, new_style: Style) -> Self {
        self.style = new_style;
        self
    }

    pub fn set_title(mut self, new_title: &str) -> Self {
        self.title = new_title.to_string();
        self
    }

    pub fn set_area(mut self, new_area: Rect) -> Self {
        self.area = new_area;
        self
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
                    lines.push(Line::from(vec![Span::styled(
                        "Press e to start writing",
                        self.style.fg(Color::Gray).add_modifier(Modifier::ITALIC),
                    )]));
                    Text::from(lines)
                } else {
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

/*
use crossterm::event;
use ratatui;
use ratatui::layout::Rect;

pub struct InputBox {
    area: Rect,
    mode: InputMode,
    title: String,
    input: String,
}

enum InputMode {
    Normal,
    Editing,
}

impl Default for InputBox {
    fn default() -> Self {
        InputBox {
            area: Rect::new(5, 5, 30, 3),
            mode: InputMode::Normal,
            title: String::from("Input"),
            input: String::new(),
        }
    }
}

impl InputBox {
    pub const fn new() -> InputBox {
        InputBox {
            area: Rect::new(5, 5, 30, 3),
            mode: InputMode::Normal,
            title: String::new(),
            input: String::new(),
        }
    }

    pub fn create(area: Rect, mode: InputMode, title: String) -> InputBox {
        InputBox {
            area: area,
            mode: mode,
            title: title,
            ..Default::default()
        }
    }

    fn default() -> Self {
        Default::default()
    }

    fn add_char(&mut self, character: char) {
        self.input.push(character);
    }

    fn remove_last(&mut self) {
        self.input.pop();
    }

    pub fn read_input(&mut self, key: KeyEvent) -> Option<String> {
        match self.mode {
            InputMode::Normal => None,
            InputMode::Editing if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Enter => {
                    self.mode = InputMode::Normal;
                    Some(self.input)
                }
                KeyCode::Char(to_enter) => {
                    self.add_char(to_enter);
                    None
                }
                KeyCode::Backspace => {
                    self.remove_last();
                    None
                }
                KeyCode::Esc => {
                    self.mode = {
                        InputMode::Normal;
                        None
                    }
                }
                _ => {
                    InputMode::Normal;
                    None
                }
            },
            _ => None,
        }
    }

    //fn render(&mut self, frame: Frame) {
    //    let input_box = Block::new()
    //    frame.render_widget();
    //}
}
*/
