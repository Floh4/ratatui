# Plan

### How do i know, when checking for keyboard input, what objects the cursor can move to?

I guess the position is unnecessary, because later in the render function it can render the cursor.

But it needs the exact object the cursor moves to:

 - If not then it could just move to any object if there are more than one on the tab...

### --> The whole cursor move thing needs to be changed

For the cursor to work correctly it needs all objects it can move to **before** checking for keyboard inputs

### How to get all objects on the tab before checking for input?

Maybe make a Struct that holds
 - the position for the cursor when it moves to the object,
 - the object (for example InputBox -> Different behavior when editing)
 - In which direction it can next go to (up, down, left, right): to know what inputs to check...
 - if it is the first object to move to from the tab bar: path...

maybe store in the direction the next object it moves then to...

## Another Idea

struct Hitbox:

- hitbox: Rect
- object: eg. a InputBox

Use a function to get the nearest hitbox from a vec

all Hitboxes are stored inside App in a vec

## Idea 3

App holds vec of objects of the current screen.

Hitbox struct contains:
- cursor position
- object
- is_current_hitbox: bool

impl hitbox:
 
- fn new(object, cursor_pos) 
- fn default: creates a default hitbox
- fn get_next_hitbox(direction, hitboxes)
- fn move_to(new_hitbox)
- fn move_cursor things...

object:

- input box
- default


### Does it make sense to control the cursor just over the Hitbox?

`+` 
- impl also non custom modules: eg. tab
- probably easier to not get bugs, because only the hitbox controls the cursor


`-` 
- less control over the cursor: eg. inputbox when typing and moving cursor around


