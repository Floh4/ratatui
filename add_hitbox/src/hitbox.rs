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
            object: Object::Default,
            is_selected: false,
        }
    }

    pub const fn create(cursor_pos: Position, area: Rect) -> Self {
        Hitbox {
            cursor_pos,
            hitbox: area,
            object: Object::Default,
            is_selected: false,
        }
    }

    pub fn select(mut self) -> Self {
        self.is_selected = true;
        self
    }

    fn centered_pos(&self) -> Position {
        self.hitbox.as_position().offset(Offset::new(
            (self.hitbox.width / 2).into(),
            (self.hitbox.height / 2).into(),
        ))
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

pub fn get_next_hitbox<'a>(
    direction: Direction,
    hitboxes: &'a Vec<Hitbox>,
) -> Result<&'a Hitbox<'a>, HitboxError> {
    if hitboxes.is_empty() {
        return Err(HitboxError::NoHitboxesProvided(
            "received empty vector!".to_string(),
        ));
    }

    let current_hitbox;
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

// Test get_next_hitbox
#[test]
fn test_create_new_hitbox() {
    let hitbox = Hitbox::create(Position::new(5, 10), Rect::new(2, 6, 20, 17)).select();
    assert_eq!(hitbox.cursor_pos, Position::new(5, 10));
    assert_eq!(hitbox.hitbox, Rect::new(2, 6, 20, 17));
    assert_eq!(hitbox.is_selected, true);
}
