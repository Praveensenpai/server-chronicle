use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::domain::models::{EventRecord, ServerActivityEvent};
use crate::tui::theme::{
    COLOR_BORDER, COLOR_DANGER, COLOR_MUTED, COLOR_PRIMARY, COLOR_SECONDARY, COLOR_SUCCESS,
    COLOR_WARNING,
};

pub fn render_chronicle(
    frame: &mut Frame,
    area: Rect,
    events: &[EventRecord],
    search_query: &str,
    is_searching: bool,
    scroll_offset: usize,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(8)])
        .split(area);

    render_search_bar(frame, chunks[0], search_query, is_searching);
    render_events_list(frame, chunks[1], events, search_query, scroll_offset);
}

fn render_search_bar(frame: &mut Frame, area: Rect, query: &str, is_searching: bool) {
    let border_style = if is_searching {
        Style::default().fg(COLOR_PRIMARY)
    } else {
        Style::default().fg(COLOR_BORDER)
    };

    let title = if is_searching {
        " 🔍 Search Filter (Press Enter or Esc to finish) "
    } else {
        " 🔍 Filter Timeline (Press '/' to search) "
    };

    let p = Paragraph::new(format!(" {query}"))
        .style(Style::default().fg(if is_searching {
            COLOR_PRIMARY
        } else {
            COLOR_MUTED
        }))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(border_style)
                .title(title),
        );
    frame.render_widget(p, area);
}

fn event_list_item(e: &EventRecord) -> ListItem<'static> {
    let time = e.timestamp.format("%H:%M:%S").to_string();
    let (badge, badge_color) = get_event_badge(&e.event);
    ListItem::new(ratatui::text::Line::from(vec![
        ratatui::text::Span::styled(format!(" [{time}] "), Style::default().fg(COLOR_MUTED)),
        ratatui::text::Span::styled(
            format!("{badge} "),
            Style::default()
                .fg(badge_color)
                .add_modifier(Modifier::BOLD),
        ),
        ratatui::text::Span::raw(e.event.summary()),
    ]))
}

fn render_events_list(
    frame: &mut Frame,
    area: Rect,
    events: &[EventRecord],
    query: &str,
    scroll: usize,
) {
    let q_lower = query.to_lowercase();
    let filtered: Vec<&EventRecord> = events
        .iter()
        .filter(|e| q_lower.is_empty() || e.event.summary().to_lowercase().contains(&q_lower))
        .collect();
    let visible = area.height.saturating_sub(2) as usize;
    let clamped = scroll.min(filtered.len().saturating_sub(visible.min(filtered.len())));
    let items: Vec<ListItem> = filtered
        .iter()
        .rev()
        .skip(clamped)
        .take(visible)
        .map(|e| event_list_item(e))
        .collect();
    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(COLOR_BORDER))
            .title(format!(
                " Daily Timeline ({}/{}) ",
                filtered.len(),
                events.len()
            )),
    );
    frame.render_widget(list, area);
}

fn get_event_badge(e: &ServerActivityEvent) -> (&'static str, ratatui::style::Color) {
    match e {
        ServerActivityEvent::SystemStartup { .. } => ("[🚀 STARTUP]", COLOR_PRIMARY),
        ServerActivityEvent::SystemHeartbeat { .. } => ("[💓 HEALTH]", COLOR_SECONDARY),
        ServerActivityEvent::BatteryStateChanged { .. } => ("[⚡ POWER]", COLOR_PRIMARY),
        ServerActivityEvent::BatteryBracketCompleted { .. } => ("[⏱ BRACKET]", COLOR_SUCCESS),
        ServerActivityEvent::PowerOutageAlert { .. } => ("[🚨 OUTAGE]", COLOR_DANGER),
        ServerActivityEvent::PowerRestoredAlert { .. } => ("[✨ RESTORED]", COLOR_SUCCESS),
        ServerActivityEvent::ThermalAlert { .. } => ("[🌡️ THERMAL]", COLOR_DANGER),
        ServerActivityEvent::DiskMilestone { .. } => ("[💾 DISK]", COLOR_WARNING),
        ServerActivityEvent::SshLogin { .. } => ("[👤 LOGIN]", COLOR_PRIMARY),
        ServerActivityEvent::SshLogout { .. } => ("[👤 LOGOUT]", COLOR_MUTED),
        ServerActivityEvent::ContainerStateChanged { .. } => ("[🐳 DOCKER]", COLOR_SECONDARY),
        ServerActivityEvent::TorrentCompleted { .. } => ("[📥 TORRENT]", COLOR_SUCCESS),
        ServerActivityEvent::ResourceSpike { .. } => ("[⚠️ SPIKE]", COLOR_WARNING),
        ServerActivityEvent::GenericNote { .. } => ("[ℹ️ NOTE]", COLOR_MUTED),
    }
}
