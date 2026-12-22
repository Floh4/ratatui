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
use ratatui::buffer::Cell;
use ratatui::layout::{Position, Rect};
use ratatui::prelude::{Size, Style};

pub struct Cursor {
    pub position: Position,
    pub style: Style,
    pub symbol: Option<String>,
    pub mode: CursorMode,
    //last_position: Position,
    //original_cell: Cell,
    //changed_pos: bool,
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
            //last_position: Position::default(),
            //original_cell: Cell::new(""),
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

    pub fn set_style(&mut self, new_style: Style) {
        self.style = new_style;
    }

    pub fn move_to(&mut self, new_x: u16, new_y: u16) {
        //    // change last_position to the current position
        //    self.last_position = self.position;

        // apply the new position
        self.position = Position::new(new_x, new_y);
    }

    pub fn move_relative(&mut self, relative_x: u16, relative_y: u16) {
        //    // update the last position
        //    self.last_position = self.position;

        // move the cursor
        self.position.x += relative_x;
        self.position.y += relative_y;
    }

    // render the cursor
    pub fn render(&self, frame: &mut Frame) {
        // make the cursor blinking
        let _ = match self.mode {
            CursorMode::Blinking => self.style.rapid_blink(),
            _ => self.style.not_rapid_blink(),
        };
        // check if the position is inside the screen, to not panic
        if self.position.x > frame.area().x || self.position.y > frame.area().y {
            // the position is outside the screen

        // draws
        frame.buffer_mut()[(0, 0)].set_char('A').set_style(Style::default().red().on_light_red().rapid_blink());        



        // get the buffer
        //let buffer = frame.buffer_mut();
        //let mut default_cell = Cell::default();
        //let mut cell: &mut Cell = buffer.cell_mut(self.position).unwrap_or(&mut default_cell);
        //cell.set_style(self.style);
        //cell.set_symbol(self.symbol.clone().unwrap_or("".to_string()).as_str());
        // get the cell at cursors position
        //let mut cell = match buffer.cell(self.position) {
        //    Some(cell) => cell,
        //    None => &Cell::default(),
        //};
        //// render
        //cell.set_style(self.style);
        //let _ = match self.symbol {
        //    Some(ref symbol) => cell.set_symbol(&symbol),
        //    None => {&mut Cell::default()},
        //};
    }

    //fn update_original_cell(&mut self) {
    //    // update the original cell, when position changed
    //    // needs a frame to get the cell...
    //    fl
    //}
    //
    //    fn update(&mut self) {
    //
    //    }
}
