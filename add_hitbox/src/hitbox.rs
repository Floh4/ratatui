// Hitbox module
use crate::input_box::InputBox;
use ratatui::layout::{Offset, Position, Rect};

#[derive(Debug, PartialEq)]
pub struct Hitbox<'a> {
    pub cursor_pos: Position,
    pub hitbox: Rect,
    pub object: Object<'a>,
    is_selected: bool,
}

#[derive(Debug, PartialEq)]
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

#[derive(Debug)]
pub enum HitboxError {
    NoSelectedHitbox(String),
    NoHitboxesProvided(String),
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

    fn centered_pos(&self) -> Position {
        self.hitbox.as_position().offset(Offset::new(
            (self.hitbox.width / 2).into(),
            (self.hitbox.height / 2).into(),
        ))
    }
}

pub fn get_next_hitbox<'a>(
    direction: Direction,
    hitboxes: &'a Vec<Hitbox>,
) -> Result<&'a Hitbox<'a>, HitboxError> {
    if hitboxes.is_empty() {
        return Err(HitboxError::NoHitboxesProvided(
            "received empty vector!".to_string(),
        ));
    }

    let mut current_hitbox;
    let mut iter = hitboxes.iter();
    loop {
        let hitbox_wrapped = iter.next();
        match hitbox_wrapped {
            Some(hitbox) => {
                if hitbox.is_selected {
                    current_hitbox = hitbox;
                    break;
                }
            }
            None => {
                return Err(HitboxError::NoSelectedHitbox(
                    "No hitbox is selected".to_string(),
                ));
            }
        }
    }

    match direction {
        Direction::Up => {
            // check for hitboxes above current
            for hitbox in hitboxes {
                if hitbox == current_hitbox {
                    continue;
                }
                // center the position of the hitbox
                let centered = hitbox.centered_pos();
                // centered position from the current hitbox
                let centered_current = current_hitbox.centered_pos();

                // Note that y is inverted
                let diff_x = (centered.x as i32 - centered_current.x as i32).abs();
                let diff_y = (centered.y as i32 - centered_current.y as i32).abs();
                if centered_current.y > centered.y && diff_x < diff_y {
                    return Ok(hitbox);
                }
            }
        }
        Direction::Right => {
            for hitbox in hitboxes {
                if hitbox == current_hitbox {
                    continue;
                }
                let centered = hitbox.centered_pos();
                let centered_current = current_hitbox.centered_pos();

                let diff_x = (centered.x as i32 - centered_current.x as i32).abs();
                let diff_y = (centered.y as i32 - centered_current.y as i32).abs();
                if centered_current.x < centered.x && diff_x > diff_y {
                    return Ok(hitbox);
                }
            }
        }
        Direction::Down => {
            for hitbox in hitboxes {
                if hitbox == current_hitbox {
                    continue;
                }
                let centered = hitbox.centered_pos();
                let centered_current = current_hitbox.centered_pos();

                let diff_x = (centered.x as i32 - centered_current.x as i32).abs();
                let diff_y = (centered.y as i32 - centered_current.y as i32).abs();
                if centered_current.y < centered.y && diff_x < diff_y {
                    return Ok(hitbox);
                }
            }
        }
        Direction::Left => {
            for hitbox in hitboxes {
                if hitbox == current_hitbox {
                    continue;
                }
                let centered = hitbox.centered_pos();
                let centered_current = current_hitbox.centered_pos();

                let diff_x = (centered.x as i32 - centered_current.x as i32).abs();
                let diff_y = (centered.y as i32 - centered_current.y as i32).abs();
                if centered_current.x > centered.x && diff_x > diff_y {
                    return Ok(hitbox);
                }
            }
        }
    }
    Ok(current_hitbox)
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
