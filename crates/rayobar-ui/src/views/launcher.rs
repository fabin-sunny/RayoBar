//! Keep the shortcut surface to one focused input. Prefixes remain editable
//! and sufficient to identify a mode without a separate badge or toolbar.
use crate::{Bar, Message, app::INPUT_HEIGHT, glass};
use iced::{
    Background, Border, Color, Element, Fill, Point, Theme, theme,
    widget::{canvas, column, container, row, stack, text_input},
};

pub fn style(theme: &Theme) -> theme::Style {
    theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: theme.palette().text,
    }
}

struct SearchIcon;
impl canvas::Program<Message> for SearchIcon {
    type State = ();
    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        t: &Theme,
        b: iced::Rectangle,
        _: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, b.size());
        let stroke = canvas::Stroke::default()
            .with_color(if glass::dark(t) {
                crate::theme::CYAN
            } else {
                t.palette().text.scale_alpha(0.78)
            })
            .with_width(1.7)
            .with_line_cap(canvas::LineCap::Round);
        frame.stroke(&canvas::Path::circle(Point::new(8.5, 8.5), 6.5), stroke);
        frame.stroke(
            &canvas::Path::line(Point::new(13.2, 13.2), Point::new(18.5, 18.5)),
            stroke,
        );
        vec![frame.into_geometry()]
    }
}

pub fn view(bar: &Bar) -> Element<'_, Message> {
    let field = text_input("Search…", &bar.query)
        .id("query")
        .on_input(Message::Edit)
        .size(18)
        .padding([6, 0])
        .style(|theme: &Theme, status| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            placeholder: theme.palette().text.scale_alpha(0.72),
            value: theme.palette().text,
            selection: theme.palette().primary.scale_alpha(0.32),
            ..text_input::default(theme, status)
        });
    let line = row![canvas(SearchIcon).width(21).height(21), field]
        .spacing(13)
        .align_y(iced::Center);
    let settings = bar.settings.as_ref().filter(|_| bar.query == "/settings");
    let header: Element<'_, Message> = match settings {
        Some(d) => crate::settings::header(d),
        None => line.into(),
    };
    let mut content = column![container(header).center_y(INPUT_HEIGHT).padding([0, 18])];
    if let Some(d) = settings {
        content = content.push(container(crate::settings::view(d)).padding([8, 16]));
    } else if bar.flow.active() {
        content = content.push(container(crate::review::view(&bar.flow)).padding([8, 16]));
    } else if bar.metrics() {
        content = content.push(container(crate::metrics::view(bar)).padding([8, 16]));
    } else if !bar.query.trim().is_empty() {
        content = content.push(container(crate::results::view(bar)).padding([4, 8]));
    }
    stack![
        canvas(glass::Surface).width(Fill).height(Fill),
        content.width(Fill).height(Fill)
    ]
    .width(Fill)
    .height(Fill)
    .into()
}
