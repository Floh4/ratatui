use color_eyre::Result;
use crossterm::event;
use ratatui::{Frame, symbols};
use ratatui::layout::{Rect};
use ratatui::widgets::{Tabs};
use ratatui::style::{Color, Style};

fn main() -> Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| {
        loop {
            terminal.draw(render)?;
            if event::read()?.is_key_press() {
                break Ok(());
            }
        }
    })
}

fn render(frame: &mut Frame) {
    let area = Rect::new(10, 10, 50, 20);
    let tabs = Tabs::new(vec!["Tab 1", "Tab 2", "Tab 3"])
        .style(Color::White)
        .highlight_style(Style::default().magenta().on_black().bold())
        .select(1)
        .divider(symbols::DOT)
        .padding(" ", " ");
    frame.render_widget(tabs, area);

}
