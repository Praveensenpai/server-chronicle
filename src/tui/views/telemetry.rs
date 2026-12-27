use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph, Row, Table},
    Frame,
};

use super::render_compact_gauge;
use super::services::render_containers_and_ssh;
use crate::domain::battery_types::BatterySnapshot;
use crate::domain::models::{ProcessSortMode, ServerSnapshot};
use crate::tui::theme::{
    COLOR_BORDER, COLOR_DANGER, COLOR_MUTED, COLOR_PRIMARY, COLOR_SECONDARY, COLOR_SUCCESS,
    COLOR_WARNING,
};

pub fn render_telemetry(
    frame: &mut Frame,
    area: Rect,
    snapshot: &ServerSnapshot,
    battery: &BatterySnapshot,
    selected_proc_idx: usize,
    sort_mode: ProcessSortMode,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),  // Gauges
            Constraint::Length(10), // Containers & SSH
            Constraint::Min(8),     // Top Processes
        ])
        .split(area);

    render_gauges(frame, chunks[0], snapshot, battery);
    render_containers_and_ssh(frame, chunks[1], snapshot);
    render_processes(frame, chunks[2], snapshot, selected_proc_idx, sort_mode);
}

fn render_gauges(
    frame: &mut Frame,
    area: Rect,
    snapshot: &ServerSnapshot,
    battery: &BatterySnapshot,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(25); 4])
        .split(area);
    let sys = &snapshot.system;
    render_cpu_gauge(frame, cols[0], sys);
    let ram_pct = sys.mem_percent();
    render_compact_gauge(
        frame,
        cols[1],
        " Memory (RAM) ".to_string(),
        if ram_pct > 85.0 {
            COLOR_DANGER
        } else {
            COLOR_SECONDARY
        },
        ram_pct.min(100.0) as u16,
        format!(
            "{ram_pct:.1}% ({:.1}G)",
            sys.mem_used_bytes as f64 / 1_073_741_824.0
        ),
    );
    let disk_pct = sys.disk_percent();
    render_compact_gauge(
        frame,
        cols[2],
        " Root Disk (/) ".to_string(),
        if disk_pct > 85.0 {
            COLOR_DANGER
        } else {
            COLOR_SUCCESS
        },
        disk_pct.min(100.0) as u16,
        format!(
            "{disk_pct:.1}% ({:.0}G)",
            sys.disk_used_bytes as f64 / 1_000_000_000.0
        ),
    );
    render_battery_gauge(frame, cols[3], battery);
}

fn render_battery_gauge(frame: &mut Frame, area: Rect, battery: &BatterySnapshot) {
    let bat_color = if battery.capacity > 50 {
        COLOR_SUCCESS
    } else if battery.capacity > 20 {
        COLOR_WARNING
    } else {
        COLOR_DANGER
    };
    let ac_label = if battery.ac_online { "AC" } else { "UPS" };
    render_compact_gauge(
        frame,
        area,
        format!(" Battery ({ac_label}) "),
        bat_color,
        battery.capacity as u16,
        format!("{}% ({})", battery.capacity, battery.state.as_str()),
    );
}

fn render_cpu_details(frame: &mut Frame, inner: Rect, sys: &crate::domain::models::SystemMetrics) {
    if inner.height <= 2 {
        return;
    }
    let temp_color = sys.cpu_temp_c.map_or(COLOR_MUTED, |t| {
        if t >= 90.0 {
            COLOR_DANGER
        } else if t >= 70.0 {
            COLOR_WARNING
        } else {
            COLOR_SUCCESS
        }
    });
    let temp_str = sys
        .cpu_temp_c
        .map_or_else(|| "N/A".to_string(), |t| format!("{t:.1}°C"));
    let mut lines = vec![Line::from(vec![
        Span::styled(" temp: ", Style::default().fg(COLOR_MUTED)),
        Span::styled(
            temp_str,
            Style::default().fg(temp_color).add_modifier(Modifier::BOLD),
        ),
        Span::styled("   fan: ", Style::default().fg(COLOR_MUTED)),
        Span::styled(sys.fan_display(), Style::default().fg(COLOR_MUTED)),
    ])];
    if !sys.cpu_core_temps_c.is_empty() {
        let cores_str = sys
            .cpu_core_temps_c
            .iter()
            .map(|t| format!("{t:.0}°"))
            .collect::<Vec<_>>()
            .join("  ");
        lines.push(Line::from(vec![
            Span::styled(" cores: ", Style::default().fg(COLOR_MUTED)),
            Span::styled(cores_str, Style::default().fg(COLOR_MUTED)),
        ]));
    }
    let details_area = Rect::new(
        inner.x,
        inner.y + 2,
        inner.width,
        (lines.len() as u16).min(inner.height.saturating_sub(2)),
    );
    frame.render_widget(Paragraph::new(lines), details_area);
}

fn render_cpu_gauge(frame: &mut Frame, area: Rect, sys: &crate::domain::models::SystemMetrics) {
    let color = if sys.cpu_percent > 85.0 {
        COLOR_DANGER
    } else {
        COLOR_PRIMARY
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER))
        .title(" CPU Load ");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.is_empty() {
        return;
    }
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color))
        .percent(sys.cpu_percent.min(100.0) as u16)
        .label(Span::styled(
            format!("{:.1}%", sys.cpu_percent),
            Style::default()
                .fg(ratatui::style::Color::Black)
                .bg(color)
                .add_modifier(Modifier::BOLD),
        ));
    frame.render_widget(gauge, Rect::new(inner.x, inner.y, inner.width, 1));
    render_cpu_details(frame, inner, sys);
}

fn process_row(p: &crate::domain::models::ProcessItem, is_sel: bool) -> Row<'static> {
    let cursor = if is_sel { "▶ " } else { "  " };
    let style = if is_sel {
        Style::default()
            .fg(COLOR_PRIMARY)
            .add_modifier(Modifier::BOLD | Modifier::REVERSED)
    } else {
        Style::default()
    };
    Row::new(vec![
        format!("{cursor}{}", p.pid),
        p.name.clone(),
        format!("{:.1}%", p.cpu_percent),
        p.mem_summary(),
    ])
    .style(style)
}

fn render_processes(
    frame: &mut Frame,
    area: Rect,
    snapshot: &ServerSnapshot,
    selected: usize,
    sort_mode: ProcessSortMode,
) {
    let total_procs = snapshot.top_processes.len();
    let visible = (area.height.saturating_sub(3) as usize).max(1);
    let offset = selected.saturating_sub(visible - 1);
    let rows: Vec<Row> = snapshot
        .top_processes
        .iter()
        .enumerate()
        .skip(offset)
        .take(visible)
        .map(|(i, p)| process_row(p, i == selected))
        .collect();
    let pos_hint = if total_procs > 0 {
        format!(" ({}/{})", selected + 1, total_procs)
    } else {
        String::new()
    };
    let table = Table::new(
        rows,
        [
            Constraint::Length(10),
            Constraint::Percentage(50),
            Constraint::Length(10),
            Constraint::Length(18),
        ],
    )
    .header(
        Row::new(vec!["  PID", "Process Name", "CPU %", "Memory (RAM)"]).style(
            Style::default()
                .fg(COLOR_SECONDARY)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(COLOR_BORDER))
            .title(format!(
                " Top Resource Processes [Sort: {} ▼]{pos_hint} (Press 's' to sort, 'K' to kill) ",
                sort_mode.label()
            )),
    );
    frame.render_widget(table, area);
}
