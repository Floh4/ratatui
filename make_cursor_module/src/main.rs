use color_eyre::Result;
use crossterm::event::{self, KeyCode};
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::prelude::Stylize;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BorderType, Tabs};

// Input Box
mod input_box;
use crate::input_box::InputBox;

// Cursor
mod cursor;
use crate::cursor::Cursor;

// struct for the App
// - cursor_pos
// - selected_tab_id
// (- colorscheme)
//
//

#[derive(Debug)]
struct App {
    cursor: Cursor,
    selected_tab_id: u32,
    tabs: Vec<String>,
    main_area: Rect,
    cursor_location: CursorLocation,
}

#[derive(Debug)]
enum CursorLocation {
    OnTabBar,
    OnInputBox(InputBox),
}

impl App {
    // create a new app
    const fn new() -> Self {
        Self {
            cursor: Cursor::new(),
            selected_tab_id: 0,
            tabs: vec![],
            main_area: Rect::new(0, 0, 10, 10),
            cursor_location: CursorLocation::OnTabBar,
        }
    }

    fn set_tabs(mut self, tabs: Vec<&str>) -> Self {
        // convert them to string
        self.tabs = tabs.into_iter().map(|s| s.to_string()).collect();
        // add space before and after the tab to look better
        self.tabs = self
            .tabs
            .iter()
            .map(|s| " ".to_string() + &s + " ")
            .collect();
        self
    }

    // run the app
    fn run(mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        self.cursor
            .move_to(10, 10)
            .show()
            .enable_blinking()
            .style_blinking_block();

        // main loop
        loop {
            // draw the screen
            terminal.draw(|frame| self.render(frame))?;

            // render the cursor
            self.cursor.render()?;

            // check user input
            if let Some(key) = event::read()?.as_key_press_event() {
                match self.cursor_location {
                    CursorLocation::OnTabBar => match key.code {
                        KeyCode::Left => {
                            self.selected_tab_id = (self.selected_tab_id + self.tabs.len() as u32
                                - 1)
                                % self.tabs.len() as u32
                        }
                        KeyCode::Right => {
                            self.selected_tab_id =
                                (self.selected_tab_id + 1) % self.tabs.len() as u32
                        }
                        KeyCode::Char('q') => break Ok(()),
                        _ => break Ok(()),
                    },
                    CursorLocation::OnInputBox(_) => {}
                }
            }
        }
    }

    fn render(&mut self, frame: &mut Frame) {
        self.main_area = Rect::new(3, 4, frame.area().width - 6, frame.area().height - 5);
        Self::render_outline(frame);
        self.render_tabs(frame);
        self.render_check_vocab_tab(frame);
    }

    fn render_outline(frame: &mut Frame) {
        let vocab_trainer_border = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().yellow())
            .title("Vocab Trainer");
        frame.render_widget(vocab_trainer_border, frame.area());
    }

    fn render_tabs(&mut self, frame: &mut Frame) {
        // exit if there are no tabs
        if self.tabs.len() == 0 {
            return;
        }
        // width of the tab bar
        let mut tab_width = self.tabs.len() - 1; // add the space between the tabs
        for name in &self.tabs {
            tab_width += name.chars().count(); // add the length of the tab names
        }
        // size of tab bar
        let tab_area = Rect::new(3, 3, tab_width.try_into().unwrap(), 1);

        let tab = Tabs::new(self.tabs.clone())
            .style(Style::new().black().bg(Color::LightBlue))
            .highlight_style(Style::default().white().bold().bg(Color::Blue))
            .select(self.selected_tab_id as usize)
            .divider(" ".reset())
            .padding("", "");
        frame.render_widget(tab, tab_area);
    }

    fn render_check_vocab_tab(&mut self, frame: &mut Frame) {
        let style = Style::new().light_blue().bg(Color::Blue);
        let window = Block::bordered().border_style(style);
        frame.render_widget(window, self.main_area);

        let style = Style::new().light_blue().bold();
        let unsel_style = Style::new().blue();
        let input_box_area = Rect::new(
            self.main_area.x + 5,
            self.main_area.y + 3,
            self.main_area.width - 10,
            self.main_area.height - 6,
        );

        let mut input_box = InputBox::create(input_box_area, style, unsel_style, "Input");
        input_box.select();
        input_box.render(frame);
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let app = App::new().set_tabs(vec!["Check Vocab", "Tab 2", "Tab 3"]);

    ratatui::run(|terminal| app.run(terminal))
}

/*
fn main() -> Result<()> {
    color_eyre::install()?;

    let mut tab_id = 0;
    let tab_names = vec![" Tab1 ", " Tab2 ", " Tab3 ", " Tab4 "];
    let tab_amount = tab_names.len();
    let mut tab_width = tab_amount - 1;
    for name in &tab_names {
        tab_width += name.chars().count();
    }
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| render(frame, tab_id, &tab_names, tab_width))?;
            if let Some(key) = event::read()?.as_key_press_event() {
                match key.code {
                    KeyCode::Left => tab_id = (tab_id + 3) % tab_amount,
                    KeyCode::Right => tab_id = (tab_id + 1) % tab_amount,
                    KeyCode::Char('q') => break Ok(()),
                    _ => break Ok(()),
                }
            }
        }
    })
}

fn render(frame: &mut Frame, tab_id: usize, tab_names: &Vec<&str>, tab_width: usize) {
    let vocab_trainer_border = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().yellow())
        .title("Vocab Trainer");
    frame.render_widget(vocab_trainer_border, frame.area());
    let screen_size = frame.area();
    if usize::from(screen_size.width) < (tab_width + 6) {
        panic!("\x1b[1;31mError\x1b[33m: Your Screen is to small!");
    }
    let area = Rect::new(3, 4, screen_size.width - 6, screen_size.height - 5);
    let tab_area = Rect::new(3, 3, tab_width.try_into().unwrap(), 1);
    render_tabs(frame, tab_area, tab_id, tab_names);
    match tab_id {
        0 => check_vocab_tab(frame, area),
        1 => one_tab(frame, area),
        2 => two_tab(frame, area),
        3 => three_tab(frame, area),
        _ => check_vocab_tab(frame, area),
    }
}

fn check_vocab_tab(frame: &mut Frame, area: Rect) {
    // check vocab screen
    let style = Style::new().light_blue().bg(Color::Blue);
    let window = Block::bordered().border_style(style);
    frame.render_widget(window, area);

    let style = Style::new().light_blue().bold();
    let unsel_style = Style::new().blue();
    let input_box_area = Rect::new(area.x + 5, area.y + 3, area.width - 10, area.height - 6);

    let mut input_box = InputBox::create(input_box_area, style, unsel_style, "Input");
    input_box.select();
    input_box.render(frame);
}

fn one_tab(frame: &mut Frame, area: Rect) {
    let window = Block::bordered()
        .border_style(Style::new().light_green().bg(Color::Green))
        .title("Second Tab!!!");
    frame.render_widget(window, area);
}

fn two_tab(frame: &mut Frame, area: Rect) {
    let window = Block::bordered()
        .border_style(Style::new().light_red().bg(Color::Red))
        .title("Another Tab!!! :)");
    frame.render_widget(window, area);
}

fn three_tab(frame: &mut Frame, area: Rect) {
    let window = Block::bordered()
        .border_style(Style::new().light_yellow().bg(Color::Yellow))
        .title("The last tab!!!");
    frame.render_widget(window, area);
}

fn render_tabs(frame: &mut Frame, area: Rect, tab_id: usize, tab_names: &Vec<&str>) {
    let tab = Tabs::new(tab_names.clone())
        .style(Style::new().black().bg(Color::LightBlue))
        .highlight_style(Style::default().white().bold().bg(Color::Blue))
        .select(tab_id)
        .divider(" ".bg(Color::Black))
        .padding("", "");
    frame.render_widget(tab, area);
}
*/
