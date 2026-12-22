//! Draw the panel inside a transparent surface to keep its rounded corners on both runners.
use crate::{Bar, Message};
use iced::{
    Background, Border, Color, Element, Fill, Theme, theme,
    widget::{column, container, row, text, text_input},
};
use rayobar_core::events::Mode;

pub fn style(theme: &Theme) -> theme::Style {
    theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: theme.palette().text,
    }
}

pub fn view(bar: &Bar) -> Element<'_, Message> {
    let label = if bar.query == "/settings" {
        "Settings"
    } else if bar.query.starts_with("/mcp ") {
        "Extension"
    } else {
        match Mode::detect(&bar.query) {
            Mode::Search => "RayoBar",
            Mode::Command => "Command",
            Mode::Web => "Web",
            Mode::Metrics => "System",
            Mode::Explain => "Explain",
        }
    };
    let field = text_input("Search apps, files and folders…", &bar.query)
        .id("query")
        .on_input(Message::Edit)
        .size(20)
        .padding(5)
        .style(|theme, status| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            ..text_input::default(theme, status)
        });
    let badge = container(text(label).size(13))
        .padding([5, 9])
        .style(|theme: &Theme| {
            let pair = theme.extended_palette().primary.weak;
            container::Style::default()
                .background(pair.color)
                .color(pair.text)
                .border(iced::border::rounded(7))
        });
    let line = row![badge, field, text("Esc").size(13)]
        .spacing(12)
        .align_y(iced::Center);
    container(column![
        container(line).height(72).center_y(72),
        if let Some(d) = bar.settings.as_ref().filter(|_| bar.query == "/settings") {
            crate::settings::view(d)
        } else if bar.flow.active() {
            crate::review::view(&bar.flow)
        } else if bar.metrics() {
            crate::metrics::view(bar)
        } else {
            crate::results::view(bar)
        }
    ])
    .center_y(Fill)
    .width(Fill)
    .padding([0, 18])
    .style(|theme: &Theme| {
        let p = theme.extended_palette();
        container::Style::default()
            .background(p.background.base.color)
            .border(
                iced::border::rounded(17)
                    .width(1)
                    .color(p.background.strong.color),
            )
    })
    .into()
}
