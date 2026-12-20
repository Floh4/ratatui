// make a cursor module
//
// struct cursor
//
// field:
//  - position
//  - Style
//  - symbol
//  - mode (idk, blinking, underlined, ...)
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
//
//
use ratatui::buffer::Cell;
use ratatui::layout::Position;
use ratatui::prelude::Style;

pub struct Cursor {
    pub position: Position,
    pub style: Style,
    pub symbol: Option<String>,
    pub mode: CursorMode,
    original_cell: Cell,
}

pub enum CursorMode {
    Shown,
    Hidden,
    Blinking,
}

impl Cursor {
    pub fn new() -> Self {
        Cursor {
            position: Position::default(),
            style: Style::new(),
            symbol: None,
            mode: CursorMode::Hidden,
            original_cell: Cell::new(""),
        }
    }

    pub fn show(&mut self) {
        self.mode = CursorMode::Shown;
    }

    pub fn hide(&mut self) {
        self.mode = CursorMode::Hidden;
    }

    pub fn blink(&mut self) {
        self.mode = CursorMode::Blinking;
    }
}
