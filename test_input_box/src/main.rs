use color_eyre::Result;
use crossterm::event;
use ratatui::Frame;
use ratatui::style::Style;
use ratatui::widgets::{Block, BorderType};

mod input_box;
use crate::input_box::InputBox;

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
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().dark_gray())
        .title("Hello, World!");
    frame.render_widget(block, frame.area());
    
    let mut input_box = InputBox::default();
    input_box.select();
    input_box.render(frame);
}
