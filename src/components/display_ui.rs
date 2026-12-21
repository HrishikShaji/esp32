use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render(frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(frame.area());

    let header =
        Paragraph::new("ESP32 CONTROL PANEL").block(Block::default().borders(Borders::ALL));

    let content = Paragraph::new("WiFi: Connected\nOLED: Active\nFirmware: Rust").block(
        Block::default()
            .title(" System Status ")
            .borders(Borders::ALL),
    );

    let footer = Paragraph::new("ESP32 | Ratatui + Mousefood");

    frame.render_widget(header, chunks[0]);
    frame.render_widget(content, chunks[1]);
    frame.render_widget(footer, chunks[2]);
}
