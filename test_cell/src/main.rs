use color_eyre::Result;
use crossterm::event;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Style, Modifier};
use ratatui::widgets::{Block, BorderType, Paragraph, Wrap};

mod fps;
use crate::fps::Fps;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut clock = Fps::from(60);
    ratatui::run(|terminal| {
        loop {
            terminal.draw(render)?;
            if event::read()?.is_key_press() {
                break Ok(());
            }
            clock.tick(60.0);
        }
    })
}

fn render(frame: &mut Frame) {
    let layout = Layout::new(
        Direction::Horizontal,
        [Constraint::Percentage(50), Constraint::Percentage(50)],
    )
    .split(frame.area());
    let (left, right) = (layout[0], layout[1]);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().dark_gray())
        .title("Hello, World!");
    let block2 = Block::bordered()
        .border_type(BorderType::QuadrantInside)
        .border_style(Style::new().blue())
        .title("ABC");
    let paragraph = Paragraph::new(
        "Hello, World! ABCDEFGHIJKLMNOPQRSTUVWXYZ
fslkdfjlsökjfklajsdfölkjsödlkfjölkj",
    )
    .block(Block::bordered().title("A paragraph"))
    .style(Style::new().blue().on_red())
    .wrap(Wrap { trim: true });
    //let paragraph_area1 = Layout::default()
    //    .direction(Direction::Horizontal)
    //    .constraints([Constraint::Ratio(1, 3), Constraint::Ratio(1, 3), Constraint::Ratio(1, 3)])
    //    .split(left)[1];
    //let _paragraph_area2 = Layout::default()
    //    .direction(Direction::Vertical)
    //    .constraints([Constraint::Percentage(20), Constraint::Percentage(60), Constraint::Percentage(20)])
    //    .split(paragraph_area1)[1];
    let paragraph_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(60),
            Constraint::Percentage(20),
        ])
        .split(
            Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Ratio(1, 3),
                    Constraint::Ratio(1, 3),
                    Constraint::Ratio(1, 3),
                ])
                .split(left)[1],
        )[1];

    //let paragraph_area = Layout::default()
    //    .direction(Direction::Vertical)
    //    .constraints([Constraint::Ratio(1, 3), Constraint::Ratio(1, 3), Constraint::Ratio(1, 3)])
    //    .split(left)[1];

    frame.render_widget(block, left);
    frame.render_widget(block2, right);
    frame.render_widget(paragraph, paragraph_area);

    // Test Cell
    frame.buffer_mut()[(5, 5)]
        .set_char('H')
        .set_style(Style::new().light_blue().on_gray().slow_blink());
}

// Note: Using termux, rapid_blink modifier wont work
