// Hitbox module
use crate::cursor::Cursor;
use crate::input_box::InputBox;
use ratatui::layout::{Offset, Position, Rect};

#[derive(Debug, PartialEq, Clone)]
pub struct Hitbox<'a> {
    pub cursor: Cursor,
    pub hitbox: Rect,
    pub object: Object<'a>,
    is_selected: bool,
}

#[derive(Debug, PartialEq, Clone)]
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

#[derive(Debug, PartialEq)]
pub enum HitboxError {
    NoSelectedHitbox(String),
    NoHitboxesProvided(String),
}

pub trait AddHitbox {
    fn add_hitbox(&self) -> Hitbox<'_>;
}

impl Hitbox<'_> {
    pub const fn new() -> Self {
        Hitbox {
            cursor: Cursor::new(),
            hitbox: Rect::new(0, 0, 1, 1),
            object: Object::Default,
            is_selected: false,
        }
    }

    pub const fn create(cursor_pos: Position, area: Rect) -> Self {
        Hitbox {
            cursor: Cursor::new().move_to(cursor_pos.x, cursor_pos.y),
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

    fn get_distance(&self, second_pos: Position) -> i32 {
        let diff_x = (self.centered_pos().x as i32 - second_pos.x as i32).abs();
        let diff_y = (self.centered_pos().y as i32 - second_pos.y as i32).abs();

        let distance = diff_x + diff_y;
        distance
    }
}

impl AddHitbox for InputBox {
    fn add_hitbox(&self) -> Hitbox<'_> {
        Hitbox {
            cursor: Cursor::new().move_to(self.area.x + 1, self.area.y + 1),
            hitbox: self.area,
            object: Object::InputBox(&self),
            is_selected: false,
        }
    }
}

pub fn get_closest_hitbox<'a>(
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

    let mut nearest = current_hitbox;
    let mut did_found_nearest = false;
    match direction {
        Direction::Up => {
            // check for hitboxes above current
            for hitbox in hitboxes {
                if hitbox == current_hitbox {
                    continue;
                }
                // centered position of the hitbox
                let centered = hitbox.centered_pos();
                // centered position from the current hitbox
                let centered_current = current_hitbox.centered_pos();

                // Note that y is inverted
                let diff_x = (centered.x as i32 - centered_current.x as i32).abs();
                let diff_y = (centered.y as i32 - centered_current.y as i32).abs();
                if centered_current.y > centered.y && diff_x < diff_y {
                    // check if hitbox is the nearest
                    if current_hitbox.get_distance(centered)
                        < current_hitbox.get_distance(nearest.centered_pos())
                        || current_hitbox == nearest
                    {
                        nearest = hitbox;
                        did_found_nearest = true;
                    }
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
                    if current_hitbox.get_distance(centered)
                        < current_hitbox.get_distance(nearest.centered_pos())
                        || current_hitbox == nearest
                    {
                        nearest = hitbox;
                        did_found_nearest = true;
                    }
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
                    if current_hitbox.get_distance(centered)
                        < current_hitbox.get_distance(nearest.centered_pos())
                        || current_hitbox == nearest
                    {
                        nearest = hitbox;
                        did_found_nearest = true;
                    }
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
                    if current_hitbox.get_distance(centered)
                        < current_hitbox.get_distance(nearest.centered_pos())
                        || current_hitbox == nearest
                    {
                        nearest = hitbox;
                        did_found_nearest = true;
                    }
                }
            }
        }
    }
    if did_found_nearest {
        return Ok(&nearest);
    } else {
        return Ok(current_hitbox);
    }
}

// Test get_next_hitbox
#[test]
fn test_create_new_hitbox() {
    let hitbox = Hitbox::create(Position::new(5, 10), Rect::new(2, 6, 20, 17)).select();
    assert_eq!(hitbox.cursor_pos, Position::new(5, 10));
    assert_eq!(hitbox.hitbox, Rect::new(2, 6, 20, 17));
    assert_eq!(hitbox.is_selected, true);
}

#[test]
fn test_get_next_hitbox() {
    // middle one is selected
    let hitbox1 = Hitbox::create(Position::new(1, 2), Rect::new(10, 5, 5, 5));
    let hitbox2 = Hitbox::create(Position::new(3, 4), Rect::new(10, 10, 5, 5)).select();
    let hitbox3 = Hitbox::create(Position::new(5, 6), Rect::new(5, 10, 5, 5));
    let hitbox4 = Hitbox::create(Position::new(7, 8), Rect::new(15, 10, 5, 5));
    let hitbox5 = Hitbox::create(Position::new(9, 9), Rect::new(10, 15, 5, 5));

    let hitboxes = vec![
        hitbox1.clone(),
        hitbox2.clone(),
        hitbox3.clone(),
        hitbox4.clone(),
        hitbox5.clone(),
    ];

    assert_eq!(get_closest_hitbox(Direction::Up, &hitboxes), Ok(&hitbox1));
    assert_eq!(
        get_closest_hitbox(Direction::Right, &hitboxes),
        Ok(&hitbox4)
    );
    assert_eq!(get_closest_hitbox(Direction::Down, &hitboxes), Ok(&hitbox5));
    assert_eq!(get_closest_hitbox(Direction::Left, &hitboxes), Ok(&hitbox3));

    // left one is selected
    let hitbox1 = Hitbox::create(Position::new(1, 2), Rect::new(10, 5, 5, 5));
    let hitbox2 = Hitbox::create(Position::new(3, 4), Rect::new(10, 10, 5, 5));
    let hitbox3 = Hitbox::create(Position::new(5, 6), Rect::new(5, 10, 5, 5)).select();
    let hitbox4 = Hitbox::create(Position::new(7, 8), Rect::new(15, 10, 5, 5));
    let hitbox5 = Hitbox::create(Position::new(9, 9), Rect::new(10, 15, 5, 5));

    let hitboxes = vec![
        hitbox1.clone(),
        hitbox2.clone(),
        hitbox3.clone(),
        hitbox4.clone(),
        hitbox5.clone(),
    ];

    assert_eq!(get_closest_hitbox(Direction::Up, &hitboxes), Ok(&hitbox3));
    assert_eq!(
        get_closest_hitbox(Direction::Right, &hitboxes),
        Ok(&hitbox2)
    );
    assert_eq!(get_closest_hitbox(Direction::Down, &hitboxes), Ok(&hitbox3));
    assert_eq!(get_closest_hitbox(Direction::Left, &hitboxes), Ok(&hitbox3));

    // lowest one selected
    let hitbox1 = Hitbox::create(Position::new(1, 2), Rect::new(10, 5, 5, 5));
    let hitbox2 = Hitbox::create(Position::new(3, 4), Rect::new(10, 10, 5, 5));
    let hitbox3 = Hitbox::create(Position::new(5, 6), Rect::new(5, 10, 5, 5));
    let hitbox4 = Hitbox::create(Position::new(7, 8), Rect::new(15, 10, 5, 5));
    let hitbox5 = Hitbox::create(Position::new(9, 9), Rect::new(10, 15, 5, 5)).select();

    let hitboxes = vec![
        hitbox1.clone(),
        hitbox2.clone(),
        hitbox3.clone(),
        hitbox4.clone(),
        hitbox5.clone(),
    ];

    assert_eq!(get_closest_hitbox(Direction::Up, &hitboxes), Ok(&hitbox2));
    assert_eq!(
        get_closest_hitbox(Direction::Right, &hitboxes),
        Ok(&hitbox5)
    );
    assert_eq!(get_closest_hitbox(Direction::Down, &hitboxes), Ok(&hitbox5));
    assert_eq!(get_closest_hitbox(Direction::Left, &hitboxes), Ok(&hitbox5));

    // right one is selected + scrambeled vec
    let hitbox1 = Hitbox::create(Position::new(1, 2), Rect::new(10, 5, 5, 5));
    let hitbox2 = Hitbox::create(Position::new(3, 4), Rect::new(10, 10, 5, 5));
    let hitbox3 = Hitbox::create(Position::new(5, 6), Rect::new(5, 10, 5, 5));
    let hitbox4 = Hitbox::create(Position::new(7, 8), Rect::new(15, 10, 5, 5)).select();
    let hitbox5 = Hitbox::create(Position::new(9, 9), Rect::new(10, 15, 5, 5));

    let hitboxes = vec![
        hitbox4.clone(),
        hitbox3.clone(),
        hitbox1.clone(),
        hitbox5.clone(),
        hitbox2.clone(),
    ];

    assert_eq!(get_closest_hitbox(Direction::Up, &hitboxes), Ok(&hitbox4));
    assert_eq!(
        get_closest_hitbox(Direction::Right, &hitboxes),
        Ok(&hitbox4)
    );
    assert_eq!(get_closest_hitbox(Direction::Down, &hitboxes), Ok(&hitbox4));
    assert_eq!(get_closest_hitbox(Direction::Left, &hitboxes), Ok(&hitbox2));

    // upper one is selected + scrambeled vec
    let hitbox1 = Hitbox::create(Position::new(1, 2), Rect::new(10, 5, 5, 5)).select();
    let hitbox2 = Hitbox::create(Position::new(3, 4), Rect::new(10, 10, 5, 5));
    let hitbox3 = Hitbox::create(Position::new(5, 6), Rect::new(5, 10, 5, 5));
    let hitbox4 = Hitbox::create(Position::new(7, 8), Rect::new(15, 10, 5, 5));
    let hitbox5 = Hitbox::create(Position::new(9, 9), Rect::new(10, 15, 5, 5));

    let hitboxes = vec![
        hitbox5.clone(),
        hitbox1.clone(),
        hitbox4.clone(),
        hitbox2.clone(),
        hitbox3.clone(),
    ];

    assert_eq!(get_closest_hitbox(Direction::Up, &hitboxes), Ok(&hitbox1));
    assert_eq!(
        get_closest_hitbox(Direction::Right, &hitboxes),
        Ok(&hitbox1)
    );
    assert_eq!(get_closest_hitbox(Direction::Down, &hitboxes), Ok(&hitbox2));
    assert_eq!(get_closest_hitbox(Direction::Left, &hitboxes), Ok(&hitbox1));

    // upper one is selected + scrambeled vec
    let hitbox1 = Hitbox::create(Position::new(1, 2), Rect::new(10, 5, 5, 5));
    let hitbox2 = Hitbox::create(Position::new(3, 4), Rect::new(10, 10, 5, 5));
    let hitbox3 = Hitbox::create(Position::new(5, 6), Rect::new(5, 10, 5, 5));
    let hitbox4 = Hitbox::create(Position::new(7, 8), Rect::new(15, 10, 5, 5));
    let hitbox5 = Hitbox::create(Position::new(9, 9), Rect::new(10, 15, 5, 5));

    let hitboxes = vec![
        hitbox5.clone(),
        hitbox1.clone(),
        hitbox4.clone(),
        hitbox2.clone(),
        hitbox3.clone(),
    ];

    match get_closest_hitbox(Direction::Up, &hitboxes) {
        Err(e) => match e {
            HitboxError::NoSelectedHitbox(s) => assert!(true, "{}", s),
            _ => assert!(false, "should have been a NoSelectedHitbox Error"),
        },
        _ => assert!(false, "should have not worked"),
    }

    match get_closest_hitbox(Direction::Down, &hitboxes) {
        Err(e) => match e {
            HitboxError::NoSelectedHitbox(s) => assert!(true, "{}", s),
            _ => assert!(false, "should have been a NoSelectedHitbox Error"),
        },
        _ => assert!(false, "should have not worked"),
    }

    match get_closest_hitbox(Direction::Left, &hitboxes) {
        Err(e) => match e {
            HitboxError::NoSelectedHitbox(s) => assert!(true, "{}", s),
            _ => assert!(false, "should have been a NoSelectedHitbox Error"),
        },
        _ => assert!(false, "should have not worked"),
    }

    match get_closest_hitbox(Direction::Right, &hitboxes) {
        Err(e) => match e {
            HitboxError::NoSelectedHitbox(s) => assert!(true, "{}", s),
            _ => assert!(false, "should have been a NoSelectedHitbox Error"),
        },
        _ => assert!(false, "should have not worked"),
    }

    let hitboxes = vec![];

    // Test empty vec
    match get_closest_hitbox(Direction::Up, &hitboxes) {
        Err(e) => match e {
            HitboxError::NoSelectedHitbox(s) => {
                assert!(false, "should have been NoHitboxesProvided Error: {}", s)
            }
            HitboxError::NoHitboxesProvided(s) => assert!(true, "{}", s),
        },
        _ => assert!(false, "should have not worked"),
    }

    let hitbox1 = Hitbox::create(Position::new(1, 2), Rect::new(10, 5, 5, 5)).select();
    let hitboxes = vec![hitbox1.clone()];

    assert_eq!(get_closest_hitbox(Direction::Up, &hitboxes), Ok(&hitbox1));
    assert_eq!(get_closest_hitbox(Direction::Down, &hitboxes), Ok(&hitbox1));
    assert_eq!(get_closest_hitbox(Direction::Left, &hitboxes), Ok(&hitbox1));
    assert_eq!(
        get_closest_hitbox(Direction::Right, &hitboxes),
        Ok(&hitbox1)
    );
}
