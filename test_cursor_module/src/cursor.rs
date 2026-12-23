// make a cursor module
//
// struct cursor
//
// fields:
//  - position
//  - Style
//  - symbol
//  - mode (idk, blinking, underlined, ...)
//
// - changed_pos: when the position got changed the original cell needs to be updated, so that the
//                cell later wont be different
//
//
// Do we need to reset the cell when the cursor moved?
//  everytime the whole screen gets drawn new, so we wont need to change back the cell where the
//  cursor last was?
//
//
// maybe have fields for the original cell?
//  - original_cell
//
// enum modifiers
//  - blinking
//
// Using Cell to render the Cursor...
//
//
//
// Maybe let it have different modes instead of modifiers:
//  - writing
//  - normal
//
//
// How should the Cursor be used?
// 1. create new cursor
// 2. maybe add custom style
// 3. maybe add custom symbol
//   - when the symbol is None, then just use the symbol from the cell the cursor is on
// 4. render it
//   - to render it, the original cell and everything needs to be updated
//   - how to get the original cell?
//     - to get the cell we need a frame
//     - in render function we need a frame so we update it in the render function
//     - How do we know that it needs to be updated?
//       - when the cursor gets a new position
//
//
use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::prelude::Style;
use ratatui::widgets::{Block, Paragraph, Wrap};

use crate::fps::Fps;
use crate::fps::SetFps;

#[derive(Debug)]
pub struct Cursor {
    pub position: Position,
    pub style: Style,
    pub symbol: Option<String>,
    pub mode: CursorMode,
    fps: Fps,
    render_mode: RenderMode,
}

#[derive(Debug)]
pub enum CursorMode {
    Shown,
    Hidden,
    Blinking(u32), //  how many frames the cursor should be shown
}

#[derive(Debug)]
enum RenderMode {
    Show,
    Hide,
}

impl Cursor {
    pub fn new() -> Self {
        Cursor {
            position: Position::default(),
            style: Style::new(),
            symbol: None,
            mode: CursorMode::Hidden,
            fps: Fps::from(60),
            render_mode: RenderMode::Hide,
        }
    }

    pub fn show(&mut self) {
        self.mode = CursorMode::Shown;
    }

    pub fn hide(&mut self) {
        self.mode = CursorMode::Hidden;
    }

    pub fn blink(&mut self, rate: u32) {
        self.mode = CursorMode::Blinking(rate);
    }

    pub fn set_style(&mut self, new_style: Style) {
        self.style = new_style;
    }

    pub fn move_to(&mut self, new_x: u16, new_y: u16) {
        // apply the new position
        self.position = Position::new(new_x, new_y);
    }

    pub fn move_relative(&mut self, relative_x: u16, relative_y: u16) {
        // move the cursor
        self.position.x += relative_x;
        self.position.y += relative_y;
    }

    pub fn set_fps(&mut self, fps: f32) {
        self.fps.set_fps(fps);
    }

    fn toggle_visibility(&mut self) {
        self.mode = match self.mode {
            CursorMode::Shown => CursorMode::Hidden,
            CursorMode::Hidden => CursorMode::Shown,
            CursorMode::Blinking(rate) => CursorMode::Blinking(rate),
        };
        self.render_mode = match self.render_mode {
            RenderMode::Show => RenderMode::Hide,
            RenderMode::Hide => RenderMode::Show,
        };
    }

    // render the cursor
    pub fn render(&mut self, frame: &mut Frame) {
        let debug = Paragraph::new(format!("{:#?}", self.position))
            .block(Block::bordered())
            .wrap(Wrap { trim: false });
        frame.render_widget(debug, Rect::new(10, 10, 100, 10));

        // check if the position is inside the screen, to not panic
        if self.position.x > frame.area().width || self.position.y > frame.area().height {
            // the position is outside the screen
            self.position = Position::new(0, 0);
        }

        let debug2 = Paragraph::new(format!(
            "{:?}; {:?}; {:?}",
            self.position,
            frame.area(),
            self
        ))
        .block(Block::bordered())
        .wrap(Wrap { trim: false });
        frame.render_widget(debug2, Rect::new(10, 21, 100, 10));

        match self.mode {
            CursorMode::Hidden => {
                self.render_mode = RenderMode::Hide;
            }
            CursorMode::Shown => {
                self.render_mode = RenderMode::Show;
            }
            CursorMode::Blinking(rate) => {
                if self.fps.frame_count % rate as u64 == 0 {
                    self.toggle_visibility();
                }
            }
        }

        match self.render_mode {
            RenderMode::Hide => {
                frame.buffer_mut()[self.position].set_style(Style::default());
            }
            RenderMode::Show => {
                // draw
                match self.symbol {
                    Some(ref s) => {
                        frame.buffer_mut()[self.position]
                            .set_symbol(&s)
                            .set_style(self.style);
                    }
                    None => {
                        frame.buffer_mut()[self.position].set_style(self.style);
                    }
                }
            }
        }

        self.fps.sleep();
    }
}

// TODO: make a fps minimum -> not less than 30 fps -> weird things start to happen...
