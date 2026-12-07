use color_eyre::Result;
use crossterm::event::{self, KeyCode};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, BorderType, Tabs};
use ratatui::{Frame, symbols};

fn main() -> Result<()> {
    color_eyre::install()?;

    let mut tab_id = 0;
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| render(frame, tab_id))?;
            if let Some(key) = event::read()?.as_key_press_event() {
                match key.code {
                    KeyCode::Left => tab_id = (tab_id + 3) % 4,
                    KeyCode::Right => tab_id = (tab_id + 1) % 4,
                    KeyCode::Char('q') => break Ok(()),
                    _ => break Ok(()),
                }
            }
        }
    })
}

fn render(frame: &mut Frame, tab: usize) {
    let vocab_trainer_border = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().yellow())
        .title("Vocab Trainer");
    frame.render_widget(vocab_trainer_border, frame.area());
    let screen_size = frame.area();
    let area = Rect::new(3, 3, screen_size.width - 6, screen_size.height - 5);
    render_tabs(frame, tab, area);
}

//fn check_vocab_tab(frame: &mut Frame, area: Rect) {
//    // check vocab screen
//}

fn render_tabs(frame: &mut Frame, tab_id: usize, area: Rect) {
    let tab = Tabs::new(vec!["Tab1", "Tab2", "Tab3", "Tab4"])
        .block(Block::bordered().title("Tabs"))
        .style(Style::default().white())
        .highlight_style(Style::default().yellow())
        .select(tab_id)
        .divider(symbols::DOT)
        .padding("->", "<-");
    frame.render_widget(tab, area);
}
