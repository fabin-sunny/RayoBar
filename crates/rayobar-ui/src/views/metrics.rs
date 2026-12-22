//! Display rates only after two samples. A missing sensor must look different from an idle one.
use crate::{Bar, Message, sparkline::Sparkline};
use iced::{
    Element, Fill, Theme,
    widget::{Column, button, canvas, column, container, row, scrollable, text},
};
use rayobar_metrics::{Panel, Snapshot, percent};

pub const TABS: [(Panel, &str); 7] = [
    (Panel::Overview, "Overview"),
    (Panel::Cores, "CPU"),
    (Panel::Disks, "Disks"),
    (Panel::Network, "Network"),
    (Panel::Gpu, "GPU"),
    (Panel::Sensors, "Sensors"),
    (Panel::Processes, "Processes"),
];
fn pct(v: Option<f32>) -> String {
    v.map_or_else(|| "n/a".into(), |n| format!("{n:.1}%"))
}
fn temp(v: Option<f32>) -> String {
    v.map_or_else(|| "n/a".into(), |n| format!("{n:.0} °C"))
}
fn size(v: u64) -> String {
    let mut n = v as f64;
    for unit in ["B", "KiB", "MiB", "GiB", "TiB"] {
        if n < 1024. || unit == "TiB" {
            return format!("{n:.1} {unit}");
        }
        n /= 1024.;
    }
    "n/a".into()
}
fn rate(v: Option<u64>) -> String {
    v.map_or_else(|| "n/a".into(), |n| format!("{}/s", size(n)))
}
fn usage(pair: (u64, u64)) -> String {
    if pair.1 == 0 {
        return "n/a".into();
    }
    format!("{} / {}", size(pair.0), size(pair.1))
}
fn line<'a>(name: impl Into<String>, value: impl Into<String>) -> Element<'a, Message> {
    row![
        text(name.into()).width(Fill).size(14),
        text(value.into()).size(14)
    ]
    .spacing(12)
    .into()
}

fn processes(bar: &Bar, s: &Snapshot, compact: bool) -> Element<'static, Message> {
    let mut items: Vec<_> = s.processes.iter().collect();
    let sort = if compact { 0 } else { bar.sort };
    let mut header = row![text("Process").width(Fill).size(14)];
    for (i, key) in ["CPU", "Memory", "Disk /s", "Net /s"]
        .into_iter()
        .enumerate()
    {
        if compact {
            header = header.push(text(key).width(92).size(13));
            continue;
        }
        let style = if sort == i {
            button::primary
        } else {
            button::text
        };
        header = header.push(
            button(text(key).size(12))
                .width(92)
                .padding([4, 6])
                .style(style)
                .on_press(Message::Sort(i)),
        );
    }
    match sort {
        1 => items.sort_by_key(|p| std::cmp::Reverse(p.memory)),
        2 => items.sort_by_key(|p| std::cmp::Reverse(p.io)),
        3 => items.sort_by_key(|p| std::cmp::Reverse(p.network)),
        _ => {}
    }
    if !compact {
        header = header.push(text("Review").width(66).size(12));
    }
    let mut rows = column![header].spacing(7);
    if items.is_empty() {
        rows = rows.push(text("n/a"));
    }
    for p in items.into_iter().take(if compact { 4 } else { 50 }) {
        let name: String = p
            .name
            .chars()
            .filter(|c| !c.is_control())
            .take(23)
            .collect();
        let mut entry = row![
            text(format!("{name} · {}", p.pid)).size(13).width(Fill),
            text(pct(p.cpu)).width(92).size(13),
            text(size(p.memory)).width(92).size(13),
            text(p.io.map_or_else(|| "n/a".into(), size))
                .width(92)
                .size(13),
            text(p.network.map_or_else(|| "n/a".into(), size))
                .width(92)
                .size(13)
        ];
        if !compact {
            entry = entry.push(
                button(text("End…").size(12))
                    .width(66)
                    .style(button::secondary)
                    .on_press_maybe(
                        (p.pid > 1 && p.pid != std::process::id())
                            .then_some(Message::Terminate(p.pid)),
                    ),
            );
        }
        rows = rows.push(entry);
    }
    rows.into()
}

fn overview<'a>(bar: &'a Bar, s: &'a Snapshot) -> Element<'a, Message> {
    let mut tiles = row![].spacing(7);
    for (i, title) in ["CPU", "Memory", "Disk full", "Network", "GPU"]
        .iter()
        .enumerate()
    {
        let values: Vec<_> = bar.history.0.iter().map(|v| v[i]).collect();
        let last = values.last().copied().flatten();
        let scale = if i == 3 {
            values.iter().flatten().copied().fold(1., f32::max)
        } else {
            100.
        };
        let value = if i == 3 {
            rate(last.map(|n| n as u64))
        } else {
            pct(last)
        };
        let tile = column![
            text(*title).size(13),
            text(value).size(if i == 3 { 14 } else { 18 }),
            canvas(Sparkline(values, scale)).width(Fill).height(28)
        ]
        .spacing(5);
        tiles = tiles.push(container(tile).padding(10).width(Fill).height(96).style(
            |t: &Theme| {
                container::Style::default()
                    .background(t.extended_palette().background.weak.color)
                    .border(iced::border::rounded(10))
            },
        ));
    }
    let uptime = s.uptime.map_or_else(
        || "n/a".into(),
        |v| format!("{}d {}h {}m", v / 86400, v / 3600 % 24, v / 60 % 60),
    );
    let battery = s
        .battery
        .map_or_else(String::new, |v| format!("    Battery {v}%"));
    column![
        tiles,
        line("RAM", usage(s.memory)),
        line("Swap", usage(s.swap)),
        line("Uptime", format!("{uptime}{battery}")),
        processes(bar, s, true)
    ]
    .spacing(11)
    .into()
}

fn details<'a>(bar: &'a Bar, s: &'a Snapshot) -> Element<'a, Message> {
    let mut lines = Column::new().spacing(12);
    match bar.panel {
        Panel::Overview => return overview(bar, s),
        Panel::Processes => return processes(bar, s, false),
        Panel::Cores => {
            lines = lines.push(line("Total CPU", pct(s.cpu)));
            for (i, (busy, mhz)) in s.cores.iter().enumerate() {
                let freq = if *mhz == 0 {
                    "n/a".into()
                } else {
                    format!("{mhz} MHz")
                };
                lines = lines.push(line(
                    format!("Core {}", i + 1),
                    format!("{freq}     {}", pct(s.cpu.map(|_| *busy))),
                ));
            }
        }
        Panel::Disks => {
            for d in &s.disks {
                lines = lines
                    .push(line(
                        &d.mount,
                        format!(
                            "{}   {}",
                            usage((d.used, d.total)),
                            pct(percent(d.used, d.total))
                        ),
                    ))
                    .push(line(
                        "Read / Write",
                        format!("{}   {}", rate(d.read), rate(d.write)),
                    ));
            }
        }
        Panel::Network => {
            for n in &s.network {
                lines = lines.push(line(
                    &n.name,
                    format!("Down {}     Up {}", rate(n.down), rate(n.up)),
                ));
            }
        }
        Panel::Gpu => {
            for g in &s.gpus {
                lines = lines
                    .push(line(
                        &g.name,
                        format!("{}     {}", pct(g.usage), temp(g.temperature)),
                    ))
                    .push(line(
                        "VRAM",
                        format!(
                            "{} / {}",
                            g.used.map_or_else(|| "n/a".into(), size),
                            g.total.map_or_else(|| "n/a".into(), size)
                        ),
                    ));
            }
        }
        Panel::Sensors => {
            if let Some(b) = s.battery {
                lines = lines.push(line("Battery", format!("{b}%")));
            }
            for (name, reading) in &s.sensors {
                lines = lines.push(line(name, temp(*reading)));
            }
        }
    }
    if match bar.panel {
        Panel::Gpu => s.gpus.is_empty(),
        Panel::Disks => s.disks.is_empty(),
        Panel::Network => s.network.is_empty(),
        Panel::Sensors => s.battery.is_none() && s.sensors.is_empty(),
        _ => false,
    } {
        lines = lines.push(text("n/a"));
    }
    lines.into()
}
pub fn view(bar: &Bar) -> Element<'_, Message> {
    let mut tabs = row![].spacing(5);
    for (panel, label) in TABS {
        tabs = tabs.push(
            button(text(label).size(13))
                .padding([6, 10])
                .on_press(Message::Panel(panel))
                .style(if panel == bar.panel {
                    button::primary
                } else {
                    button::text
                }),
        );
    }
    let body = bar
        .snapshot
        .as_deref()
        .map_or_else(|| text("Sampling…").into(), |s| details(bar, s));
    column![
        tabs,
        scrollable(container(body).width(Fill).padding([4, 10])).height(Fill)
    ]
    .height(420)
    .spacing(12)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unavailable_is_distinct_from_zero() {
        assert_eq!(temp(None), "n/a");
        assert_eq!(pct(None), "n/a");
        assert_eq!(rate(None), "n/a");
        assert_eq!(pct(Some(0.)), "0.0%");
    }
}
