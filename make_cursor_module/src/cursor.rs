// make a struct for better cursor handling
use crossterm::cursor::*;
use crossterm::execute;
use ratatui::prelude::Position;
use std::io;

#[derive(Debug)]
pub struct Cursor {
    pub position: Position,
    pub mode: CursorMode,
    pub show: bool,
    enable_blinking: bool,
}

#[derive(Debug)]
pub enum CursorMode {
    Default,
    BlinkingBlock,
    SteadyBlock,
    BlinkingUnderScore,
    SteadyUnderScore,
    BlinkingBar,
    SteadyBar,
}

impl Default for Cursor {
    fn default() -> Self {
        Cursor {
            position: Position::default(),
            mode: CursorMode::Default,
            show: false,
            enable_blinking: true,
        }
    }
}

impl Cursor {
    pub const fn new() -> Self {
        Cursor {
            position: Position::new(0, 0),
            mode: CursorMode::Default,
            show: false,
            enable_blinking: true,
        }
    }

    pub fn move_to(&mut self, new_x: u16, new_y: u16) -> &mut Self {
        self.position = Position::new(new_x, new_y);
        self
    }

    pub fn move_to_x(&mut self, new_x: u16) -> &mut Self {
        self.position.x = new_x;
        self
    }

    pub fn move_to_y(&mut self, new_y: u16) -> &mut Self {
        self.position.y = new_y;
        self
    }

    pub fn move_relative(&mut self, x: i16, y: i16) -> &mut Self {
        if self.position.x as i16 + x < 0 {
            self.position.x = 0;
        } else if self.position.y as i16 + y < 0 {
            self.position.y = 0;
        } else {
            let old_x = self.position.x as i16;
            let old_y = self.position.y as i16;
            self.position = Position::new((old_x + x) as u16, (old_y + y) as u16);
        }
        self
    }

    pub fn move_relative_x(&mut self, x: i16) -> &mut Self {
        if self.position.x as i16 + x < 0 {
            self.position.x = 0;
        } else {
            let old_x = self.position.x as i16;
            self.position.x = (old_x + x) as u16;
        }
        self
    }

    pub fn move_relative_y(&mut self, y: i16) -> &mut Self {
        if self.position.y as i16 + y < 0 {
            self.position.y = 0;
        } else {
            let old_y = self.position.y as i16;
            self.position.y = (old_y + y) as u16;
        }
        self
    }

    pub fn hide(&mut self) -> &mut Self {
        self.show = false;
        self
    }

    pub fn show(&mut self) -> &mut Self {
        self.show = true;
        self
    }

    pub fn style_default(&mut self) -> &mut Self {
        self.mode = CursorMode::Default;
        self
    }

    pub fn style_blinking_block(&mut self) -> &mut Self {
        self.mode = CursorMode::BlinkingBlock;
        self
    }

    pub fn style_steady_block(&mut self) -> &mut Self {
        self.mode = CursorMode::SteadyBlock;
        self
    }

    pub fn style_blinking_underscore(&mut self) -> &mut Self {
        self.mode = CursorMode::BlinkingUnderScore;
        self
    }

    pub fn style_steady_underscore(&mut self) -> &mut Self {
        self.mode = CursorMode::SteadyUnderScore;
        self
    }

    pub fn style_blinking_bar(&mut self) -> &mut Self {
        self.mode = CursorMode::BlinkingBar;
        self
    }

    pub fn style_steady_bar(&mut self) -> &mut Self {
        self.mode = CursorMode::SteadyBar;
        self
    }

    pub fn disable_blinking(&mut self) -> &mut Self {
        self.enable_blinking = false;
        self
    }

    pub fn enable_blinking(&mut self) -> &mut Self {
        self.enable_blinking = true;
        self
    }

    pub fn render(&mut self) -> io::Result<()> {
        execute!(
            io::stdout(),
            MoveTo(self.position.x, self.position.y),
            // Test:
            //EnableBlinking,
            //SetCursorStyle::BlinkingBlock,
            //Show
        )?;

        match self.show {
            true => execute!(io::stdout(), Show)?,
            false => execute!(io::stdout(), Show)?,
        }

        match self.enable_blinking {
            true => execute!(io::stdout(), EnableBlinking)?,
            false => execute!(io::stdout(), DisableBlinking)?,
        }

        match self.mode {
            CursorMode::Default => execute!(io::stdout(), SetCursorStyle::DefaultUserShape)?,
            CursorMode::BlinkingBlock => execute!(io::stdout(), SetCursorStyle::BlinkingBlock)?,
            CursorMode::SteadyBlock => execute!(io::stdout(), SetCursorStyle::SteadyBlock)?,
            CursorMode::BlinkingUnderScore => {
                execute!(io::stdout(), SetCursorStyle::BlinkingUnderScore)?
            }
            CursorMode::SteadyUnderScore => {
                execute!(io::stdout(), SetCursorStyle::SteadyUnderScore)?
            }
            CursorMode::BlinkingBar => execute!(io::stdout(), SetCursorStyle::BlinkingBar)?,
            CursorMode::SteadyBar => execute!(io::stdout(), SetCursorStyle::SteadyBar)?,
        }
        Ok(())
    }
}
