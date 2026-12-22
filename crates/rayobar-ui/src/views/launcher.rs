//! Keep the brand and keyboard hints outside the editable text. The same
//! glass surface surrounds search, settings, metrics and approval cards.
use crate::{Bar, Message, glass};
use iced::{
    Background, Border, Color, Element, Fill, Theme, theme,
    widget::{canvas, column, container, image, row, stack, text, text_input},
};
use rayobar_core::events::Mode;
use std::sync::OnceLock;

pub fn style(theme: &Theme) -> theme::Style {
    theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: theme.palette().text,
    }
}

fn logo() -> image::Handle {
    static HANDLE: OnceLock<image::Handle> = OnceLock::new();
    HANDLE
        .get_or_init(|| {
            image::Handle::from_rgba(
                64,
                64,
                &include_bytes!("../../../../assets/icons/rayobar-64.rgba")[..],
            )
        })
        .clone()
}

pub fn view(bar: &Bar) -> Element<'_, Message> {
    let label = if bar.query == "/settings" {
        "Settings"
    } else if bar.query.starts_with("/mcp ") {
        "Extension"
    } else {
        match Mode::detect(&bar.query) {
            Mode::Search => "",
            Mode::Command => "Command",
            Mode::Web => "Web",
            Mode::Metrics => "System",
            Mode::Explain => "Explain",
        }
    };
    let field = text_input("Search apps, files and folders…", &bar.query)
        .id("query")
        .on_input(Message::Edit)
        .size(21)
        .padding(5)
        .style(|theme, status| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            placeholder: glass::secondary(theme)
                .color
                .unwrap_or(theme.palette().text),
            ..text_input::default(theme, status)
        });
    let mut line = row![image(logo()).width(39).height(39), field]
        .spacing(10)
        .align_y(iced::Center);
    if !label.is_empty() {
        line = line.push(
            container(text(label).size(13))
                .style(|t: &Theme| glass::chip(t).color(glass::accent(t)))
                .padding([4, 10]),
        );
    }
    let line = line.push(glass::key("Esc"));
    let body = if let Some(d) = bar.settings.as_ref().filter(|_| bar.query == "/settings") {
        crate::settings::view(d)
    } else if bar.flow.active() {
        crate::review::view(&bar.flow)
    } else if bar.metrics() {
        crate::metrics::view(bar)
    } else {
        crate::results::view(bar)
    };
    let content = container(column![
        container(line).height(72).center_y(72).padding([0, 5]),
        body
    ])
    .width(Fill)
    .height(Fill)
    .padding([0, 16]);
    stack![canvas(glass::Surface).width(Fill).height(Fill), content]
        .width(Fill)
        .height(Fill)
        .into()
}
