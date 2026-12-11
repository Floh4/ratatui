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
