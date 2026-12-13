use color_eyre::Result;
use crossterm::event;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::prelude::{Line, Span, Text};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};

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

    let rect1 = Rect::new(5, 5, 30, 3);
    let p1 = Paragraph::new("Hello, World!")
        .style(Style::default().fg(Color::Yellow))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Paragraph 1")
                .border_type(BorderType::Rounded),
        );

    let rect2 = Rect::new(5, 9, 30, 3);
    let p2 = Paragraph::new("A very long text that might not fit the container...")
        .wrap(Wrap { trim: true });

    //let mut p3 = Paragraph::new("Lorem ipsum ...")
    //.scroll((1, 0));  // Scroll down by one line
    //let rect3 = Rect::new(5, 16, 30, 5);

    let mut lines = vec![];
    lines.push(Line::from(vec![
        Span::styled("Hello ", Style::default().fg(Color::Yellow)),
        Span::styled("World", Style::default().fg(Color::Blue).bg(Color::White)),
    ]));
    lines.push(Line::from(vec![
        Span::styled("Goodbye ", Style::default().fg(Color::Yellow)),
        Span::styled("World", Style::default().fg(Color::Blue).bg(Color::White)),
    ]));
    let text = Text::from(lines);
    let p4 = Paragraph::new(text);
    let rect4 = Rect::new(50, 6, 40, 10);

    frame.render_widget(block, frame.area());
    frame.render_widget(p1, rect1);
    frame.render_widget(p2, rect2);
    //frame.render_widget(p3, rect3);
    frame.render_widget(p4, rect4);
}
