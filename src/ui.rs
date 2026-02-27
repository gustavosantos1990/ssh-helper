use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph},
    Frame,
};

use crate::app::{App, Screen};

// Color palette
const COLOR_ACCENT: Color = Color::Rgb(99, 179, 237);   // sky blue
const COLOR_HIGHLIGHT: Color = Color::Rgb(154, 230, 180); // mint green
const COLOR_DIM: Color = Color::Rgb(113, 128, 150);       // slate gray
const COLOR_BG: Color = Color::Rgb(17, 24, 39);           // dark navy
const COLOR_SURFACE: Color = Color::Rgb(31, 41, 55);      // card surface
const COLOR_BORDER: Color = Color::Rgb(55, 65, 81);       // subtle border

pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();

    // Background
    f.render_widget(
        Block::default().style(Style::default().bg(COLOR_BG)),
        area,
    );

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(0),    // VM list
            Constraint::Length(3), // footer
        ])
        .split(area);

    render_header(f, chunks[0]);
    render_vm_list(f, app, chunks[1]);
    render_footer(f, app, chunks[2]);

    // Overlay the popup on top
    if let Screen::ConnectionMenu(_) = &app.screen {
        render_connection_menu(f, app, area);
    }
}

fn render_header(f: &mut Frame, area: Rect) {
    let title = Paragraph::new(Line::from(vec![
        Span::styled("  ⚡ ", Style::default().fg(COLOR_ACCENT)),
        Span::styled(
            "ssh-helper",
            Style::default()
                .fg(COLOR_ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "  —  VM Connection Manager",
            Style::default().fg(COLOR_DIM),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(COLOR_BORDER))
            .style(Style::default().bg(COLOR_SURFACE)),
    )
    .alignment(Alignment::Left);

    f.render_widget(title, area);
}

fn render_vm_list(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .vms
        .iter()
        .enumerate()
        .map(|(i, vm)| {
            let is_selected = i == app.selected;
            let prefix = if is_selected { "▶  " } else { "   " };
            let user = vm.user.as_deref().unwrap_or("root");

            let line = Line::from(vec![
                Span::styled(
                    prefix,
                    Style::default().fg(if is_selected {
                        COLOR_HIGHLIGHT
                    } else {
                        COLOR_DIM
                    }),
                ),
                Span::styled(
                    format!("{:<24}", vm.name),
                    Style::default()
                        .fg(if is_selected { Color::White } else { COLOR_DIM })
                        .add_modifier(if is_selected {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                ),
                Span::styled(
                    format!("{}@{}", user, vm.host),
                    Style::default().fg(if is_selected {
                        COLOR_ACCENT
                    } else {
                        Color::Rgb(75, 85, 99)
                    }),
                ),
            ]);

            if is_selected {
                ListItem::new(line).style(Style::default().bg(Color::Rgb(26, 54, 93)))
            } else {
                ListItem::new(line)
            }
        })
        .collect();

    let vm_count = app.vms.len();
    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(COLOR_BORDER))
                .title(Line::from(vec![
                    Span::styled(" VMs ", Style::default().fg(COLOR_ACCENT).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("({vm_count}) "),
                        Style::default().fg(COLOR_DIM),
                    ),
                ]))
                .style(Style::default().bg(COLOR_SURFACE)),
        );

    let mut state = ListState::default();
    state.select(Some(app.selected));
    f.render_stateful_widget(list, area, &mut state);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let hints = match &app.screen {
        Screen::VmList => vec![
            key_hint("↑↓/jk", "navigate"),
            Span::raw("  "),
            key_hint("Enter", "connect"),
            Span::raw("  "),
            key_hint("q/Esc", "quit"),
        ],
        Screen::ConnectionMenu(_) => vec![
            key_hint("↑↓/jk", "navigate"),
            Span::raw("  "),
            key_hint("Enter/1-3", "select"),
            Span::raw("  "),
            key_hint("Esc", "back"),
        ],
    };

    let footer = Paragraph::new(Line::from(hints))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(COLOR_BORDER))
                .style(Style::default().bg(COLOR_SURFACE)),
        )
        .alignment(Alignment::Center);

    f.render_widget(footer, area);
}

fn key_hint<'a>(key: &'a str, label: &'a str) -> Span<'a> {
    Span::styled(
        format!("[{key}] {label}"),
        Style::default().fg(COLOR_DIM),
    )
}

fn render_connection_menu(f: &mut Frame, app: &App, area: Rect) {
    use crate::app::CONNECTION_OPTIONS;

    let popup_width = 40u16;
    let popup_height = (CONNECTION_OPTIONS.len() as u16) + 4;

    let popup_area = centered_rect(popup_width, popup_height, area);

    // Clear background behind popup
    f.render_widget(Clear, popup_area);

    let vm_name = app
        .selected_vm()
        .map(|v| v.name.as_str())
        .unwrap_or("VM");

    let items: Vec<ListItem> = CONNECTION_OPTIONS
        .iter()
        .enumerate()
        .map(|(i, opt)| {
            let is_sel = i == app.menu_selected;
            let number = format!("{}. ", i + 1);
            let line = Line::from(vec![
                Span::styled(
                    if is_sel { "  ▶ " } else { "    " },
                    Style::default().fg(COLOR_HIGHLIGHT),
                ),
                Span::styled(
                    number,
                    Style::default().fg(COLOR_DIM),
                ),
                Span::styled(
                    *opt,
                    Style::default()
                        .fg(if is_sel { Color::White } else { COLOR_DIM })
                        .add_modifier(if is_sel { Modifier::BOLD } else { Modifier::empty() }),
                ),
            ]);
            if is_sel {
                ListItem::new(line).style(Style::default().bg(Color::Rgb(26, 54, 93)))
            } else {
                ListItem::new(line)
            }
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Double)
            .border_style(Style::default().fg(COLOR_ACCENT))
            .title(Line::from(vec![
                Span::styled(" Connect: ", Style::default().fg(COLOR_DIM)),
                Span::styled(
                    vm_name,
                    Style::default()
                        .fg(COLOR_HIGHLIGHT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" ", Style::default()),
            ]))
            .style(Style::default().bg(Color::Rgb(15, 23, 42))),
    );

    f.render_widget(list, popup_area);
}

/// Returns a centered Rect with the given absolute width and height
fn centered_rect(width: u16, height: u16, r: Rect) -> Rect {
    let x = r.x + r.width.saturating_sub(width) / 2;
    let y = r.y + r.height.saturating_sub(height) / 2;
    Rect {
        x,
        y,
        width: width.min(r.width),
        height: height.min(r.height),
    }
}
