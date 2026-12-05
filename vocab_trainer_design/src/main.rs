use color_eyre::Result;
use crossterm::event;
use ratatui::Frame;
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
    let vocab_trainer_border = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().yellow())
        .title("Vocab Trainer");
    frame.render_widget(vocab_trainer_border, frame.area());
    check_vocab(frame);
}

fn check_vocab(frame: &mut Frame) {
    // check vocab screen
}
