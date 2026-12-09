use color_eyre::Result;
use crossterm::event::{self, KeyCode};
use ratatui::layout::Rect;
use ratatui::style::{Style, Color};
use ratatui::widgets::{Block, BorderType, Tabs};
use ratatui::{Frame};
use ratatui::prelude::Stylize;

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
    //let area = Rect::new(3, 3, screen_size.width - 6, screen_size.height - 5);
    let tab_area = Rect::new(3, 3, tab_width.try_into().unwrap(), 1);
    render_tabs(frame, tab_area, tab_id, tab_names);
}

//fn check_vocab_tab(frame: &mut Frame, area: Rect) {
//    // check vocab screen
//}

fn render_tabs(frame: &mut Frame, area: Rect, tab_id: usize, tab_names: &Vec<&str>) {
    let tab = Tabs::new(tab_names.clone())
        .style(Style::new().black().bg(Color::Blue))
        .highlight_style(Style::default().white().bold().bg(Color::LightBlue))
        .select(tab_id)
        .divider(" ".bg(Color::Black))
        .padding("", "");
    frame.render_widget(tab, area);
}
