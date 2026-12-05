use color_eyre::Result;
use crossterm::event;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::Style;
use ratatui::widgets::{Block, BorderType};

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
    let layout = Layout::new(Direction::Horizontal,
        [Constraint::Percentage(50), Constraint::Percentage(50)]).split(frame.area());
    let (left, right) = (layout[0], layout[1]);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().dark_gray())
        .title("Hello, World!");
    let block2 = Block::bordered()
        .border_type(BorderType::QuadrantInside)
        .border_style(Style::new().blue())
        .title("ABC");
    frame.render_widget(block, left);
    frame.render_widget(block2, right);
}
