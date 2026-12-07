use color_eyre::Result;
use crossterm::event::{self, KeyCode};
use ratatui::{Frame, symbols};
use ratatui::layout::{Rect};
use ratatui::widgets::{Tabs};
use ratatui::style::{Color, Style};

fn main() -> Result<()> {
    color_eyre::install()?;
    
    let mut tab_id = 0;
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| render(frame, tab_id))?;
            if let Some(key) = event::read()?.as_key_press_event() {
                match key.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Char('l') => tab_id = (tab_id + 1) % 3,
                    KeyCode::Char('h') => tab_id = (tab_id + 2) % 3,
                    _ => break Ok(()),
                }
            }
            //if event::read()?.is_key_press() {
            //    break Ok(());
            //}
        }
    })
}

fn render(frame: &mut Frame, sel: usize) { 
    let area = Rect::new(10, 10, 50, 20);
    let tabs = Tabs::new(vec!["Tab 1", "Tab 2", "Tab 3"])
        .style(Color::White)
        .highlight_style(Style::default().magenta().on_blue().bold())
        .select(sel)
        .divider(symbols::DOT)
        .padding(" ", " ");
    frame.render_widget(tabs, area);

}
