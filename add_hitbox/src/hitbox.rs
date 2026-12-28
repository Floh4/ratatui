// Hitbox module
use crate::input_box::InputBox;
use ratatui::layout::{Position, Rect};

#[derive(Debug)]
pub struct Hitbox<'a> {
    pub cursor_pos: Position,
    pub hitbox: Rect,
    pub object: Object<'a>,
    is_selected: bool,
}

#[derive(Debug)]
pub enum Object<'a> {
    TabBar,
    InputBox(&'a InputBox),
    Default,
}

#[derive(Debug)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

pub trait AddHitbox {
    fn new(&self) -> Hitbox<'_>;
}

impl Hitbox<'_> {
    pub const fn new() -> Self {
        Hitbox {
            cursor_pos: Position::new(0, 0),
            hitbox: Rect::new(0, 0, 1, 1),
            object: Object::TabBar,
            is_selected: false,
        }
    }

    pub fn get_next_hitbox(direction: Direction, hitboxes: &mut Vec<Hitbox>) /*-> Self */
    {
        let mut current_hitbox;
        for hitbox in hitboxes {
            if hitbox.is_selected {
                current_hitbox = hitbox;
            }
        }
        // TODO: Get the nearest hitbox in specified direction
        // The position from where it checks the nearest should centered in the middle of the hitbox
        // if eg. a hitbox if slightly above but more to the left then it wont return that
        // if nothing could be found -> return current_hitbox
        match direction {
            Direction::Up => {
                // check for hitboxes above current
            }
            Direction::Right => {}
            Direction::Down => {}
            Direction::Left => {}
        }
    }
}

impl AddHitbox for InputBox {
    fn new(&self) -> Hitbox<'_> {
        Hitbox {
            cursor_pos: Position::new(self.area.x, self.area.y),
            hitbox: self.area,
            object: Object::InputBox(&self),
            is_selected: false,
        }
    }
}

//#[derive(Debug)]
//pub struct Hitbox {
//    pub cursor_pos: Position,
//    pub hitbox: Rect,
//    pub object: Object,
//    is_selected: bool,
//}
//
//#[derive(Debug)]
//pub enum Object {
//    TabBar,
//    InputBox(InputBox),
//    Default,
//}
//
//pub trait AddHitbox {
//    type Object;
//
//    fn new(self, object: Self::Object) -> Hitbox;
//    //fn new(&self) -> Hitbox;
//}
//
//impl Hitbox {
//    pub const fn new() -> Self {
//        Hitbox {
//            cursor_pos: Position::new(0, 0),
//            hitbox: Rect::new(0, 0, 1, 1),
//            object: Object::TabBar,
//            is_selected: false,
//        }
//    }
//}
//
//impl AddHitbox for InputBox {
//    type Object = InputBox;
//
//    fn new(self, object: InputBox) -> Hitbox {
//        Hitbox {
//            cursor_pos: Position::new(self.area.x, self.area.y),
//            hitbox: self.area,
//            object: Object::InputBox(self),
//            is_selected: false,
//        }
//    }
//}
