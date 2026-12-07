use crate::app::{App, Focus};
use crate::device;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

const ACCENT: Color = Color::Rgb(80, 210, 235);
const DIM: Color = Color::DarkGray;
const OK: Color = Color::Green;
const ERR: Color = Color::Red;
const WARN: Color = Color::Yellow;

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(area);

    draw_header(frame, rows[0], app);
    draw_body(frame, rows[1], app);
    draw_footer(frame, rows[2], app);
}

fn panel(title: &str, focused: bool) -> Block<'_> {
    let color = if focused { ACCENT } else { DIM };
    Block::default()
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(color))
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let connection = if let Some(device) = &app.device {
        if app.connected {
            Span::styled(
                format!(" ● {}", device.port_name),
                Style::default().fg(OK).add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(
                format!(" ◌ Bağlanıyor: {}", device.port_name),
                Style::default().fg(WARN),
            )
        }
    } else {
        Span::styled(" ○ Bağlı değil", Style::default().fg(DIM))
    };

    let line = Line::from(vec![
        Span::styled(
            " ◈ UNIVERSAL MONITOR ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        connection,
        Span::styled(format!("  |  {} baud", app.baud), Style::default().fg(WARN)),
        Span::styled("  |  READ ONLY", Style::default().fg(DIM)),
    ]);

    frame.render_widget(
        Paragraph::new(line).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(ACCENT)),
        ),
        area,
    );
}

fn draw_body(frame: &mut Frame, area: Rect, app: &App) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
        .split(area);

    draw_ports(frame, columns[0], app);
    draw_monitor(frame, columns[1], app);
}

fn draw_ports(frame: &mut Frame, area: Rect, app: &App) {
    let items = if app.ports.is_empty() {
        vec![ListItem::new(Span::styled(
            "Cihaz bulunamadı\nr: yeniden tara",
            Style::default().fg(DIM),
        ))]
    } else {
        app.ports
            .iter()
            .enumerate()
            .map(|(index, port)| {
                let selected = index == app.port_selected && app.focus == Focus::Ports;
                let connected = app.connected
                    && app
                        .device
                        .as_ref()
                        .is_some_and(|device| device.port_name == port.port_name);
                let marker = if connected {
                    Span::styled("● ", Style::default().fg(OK))
                } else if selected {
                    Span::styled("› ", Style::default().fg(ACCENT))
                } else {
                    Span::raw("  ")
                };
                let style = if selected {
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
                } else if connected {
                    Style::default().fg(OK)
                } else {
                    Style::default()
                };

                ListItem::new(Line::from(vec![
                    marker,
                    Span::styled(port.port_name.clone(), style),
                    Span::styled(
                        format!(" [{}]", device::port_kind(port)),
                        Style::default().fg(DIM),
                    ),
                ]))
            })
            .collect()
    };

    frame.render_widget(
        List::new(items).block(panel("SERİ PORTLAR", app.focus == Focus::Ports)),
        area,
    );
}

fn draw_monitor(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel("TELEMETRİ / LOG", app.focus == Focus::Monitor);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let visible = inner.height as usize;
    let end = app.log.len().saturating_sub(app.log_scroll);
    let start = end.saturating_sub(visible);
    let lines: Vec<Line> = app.log[start..end]
        .iter()
        .map(|entry| {
            let style =
                if entry.contains("HATA") || entry.contains("açılamadı") || entry.contains("koptu")
                {
                    Style::default().fg(ERR)
                } else if entry.contains("BAĞLANDI") {
                    Style::default().fg(OK)
                } else if entry.contains("←") {
                    Style::default().fg(ACCENT)
                } else {
                    Style::default().fg(Color::Gray)
                };
            Line::from(Span::styled(entry.as_str(), style))
        })
        .collect();

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel("KONTROLLER", false);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let line = if let Some(message) = app.current_status() {
        Line::from(vec![
            Span::styled("⚠ ", Style::default().fg(WARN)),
            Span::styled(message, Style::default().fg(WARN)),
            Span::styled(
                "  |  Tab: panel  Enter: bağlan/kes  r: tara  b: baud  q: çıkış",
                Style::default().fg(DIM),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled("› ", Style::default().fg(ACCENT)),
            Span::styled(
                "Tab: panel  ↑↓: seç/gez  PgUp/PgDn: log  Enter: bağlan/kes  r: tara  b: baud  q: çıkış",
                Style::default().fg(DIM),
            ),
        ])
    };

    frame.render_widget(Paragraph::new(line).wrap(Wrap { trim: true }), inner);
}
