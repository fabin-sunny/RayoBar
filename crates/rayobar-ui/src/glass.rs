//! Tinted glass keeps desktop colors visible through the bar. The panel is
//! denser behind results and commands so a busy wallpaper never dominates text.
use crate::Message;
use iced::{
    Color, Element, Point, Size, Theme,
    widget::{button, canvas, container, text},
};

pub fn dark(t: &Theme) -> bool {
    t.extended_palette().is_dark
}

pub fn secondary(t: &Theme) -> text::Style {
    text::Style {
        color: Some(t.palette().text.scale_alpha(0.76)),
    }
}

pub fn key(label: &'static str) -> Element<'static, Message> {
    text(label).size(12).style(secondary).into()
}

pub fn card(t: &Theme) -> container::Style {
    let ink = t.palette().text;
    container::Style::default()
        .background(ink.scale_alpha(0.045))
        .border(
            iced::border::rounded(10)
                .width(1)
                .color(ink.scale_alpha(0.105)),
        )
}

pub fn selection(t: &Theme, status: button::Status) -> button::Style {
    let ink = t.palette().text;
    let opacity = if status == button::Status::Hovered {
        0.15
    } else {
        0.11
    };
    button::Style {
        text_color: ink,
        background: Some(t.palette().primary.scale_alpha(opacity).into()),
        border: iced::border::rounded(9),
        ..button::text(t, status)
    }
}

pub struct Surface;
impl canvas::Program<Message> for Surface {
    type State = ();
    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        t: &Theme,
        b: iced::Rectangle,
        _: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        use canvas::{Gradient, Path, Stroke, gradient::Linear};
        let (w, h) = (b.width, b.height);
        if w < 4. || h < 4. {
            return vec![];
        }
        let mut frame = canvas::Frame::new(renderer, b.size());
        let shape =
            Path::rounded_rectangle(Point::new(1., 1.), Size::new(w - 2., h - 2.), 15.into());
        let single = h <= crate::app::INPUT_HEIGHT;
        let tint = t.palette().background;
        let opacity = if single { 0.86 } else { 0.94 };
        frame.fill(&shape, tint.scale_alpha(opacity));
        // Short vertical reflections preserve a straight, quiet glass edge.
        let white = Color::WHITE;
        let sheen = Linear::new(Point::ORIGIN, Point::new(0., h.min(82.)))
            .add_stop(0., white.scale_alpha(if dark(t) { 0.055 } else { 0.42 }))
            .add_stop(0.12, white.scale_alpha(0.035))
            .add_stop(1., white.scale_alpha(0.));
        frame.fill(&shape, Gradient::Linear(sheen));
        let edge = if dark(t) {
            crate::theme::TEAL
        } else {
            Color::BLACK
        };
        let rim = Linear::new(Point::ORIGIN, Point::new(0., h))
            .add_stop(
                0.,
                if dark(t) {
                    crate::theme::CYAN.scale_alpha(0.8)
                } else {
                    white.scale_alpha(0.64)
                },
            )
            .add_stop(0.24, edge.scale_alpha(if dark(t) { 0.9 } else { 0.22 }))
            .add_stop(1., edge.scale_alpha(if dark(t) { 0.58 } else { 0.15 }));
        frame.stroke(
            &shape,
            Stroke {
                style: Gradient::Linear(rim).into(),
                width: 1.,
                ..Stroke::default()
            },
        );
        if !single {
            let y = crate::app::INPUT_HEIGHT - 1.;
            frame.stroke(
                &Path::line(Point::new(16., y), Point::new(w - 16., y)),
                Stroke::default()
                    .with_color(t.palette().text.scale_alpha(0.12))
                    .with_width(1.),
            );
        }
        vec![frame.into_geometry()]
    }
}

pub const MEDIUM: iced::Font = iced::Font {
    weight: iced::font::Weight::Semibold,
    ..iced::Font::DEFAULT
};

pub fn accent(t: &Theme) -> text::Style {
    text::Style {
        color: Some(if dark(t) {
            crate::theme::CYAN
        } else {
            Color::from_rgb8(0, 100, 123)
        }),
    }
}

pub fn note(t: &Theme) -> text::Style {
    text::Style {
        color: Some(t.palette().warning),
    }
}

pub fn action(label: &str) -> button::Button<'_, Message> {
    button(text(label).size(13).font(MEDIUM))
        .padding([8, 15])
        .style(primary)
}

pub fn primary(t: &Theme, status: button::Status) -> button::Style {
    let mut style = button::primary(t, status);
    if dark(t) && status != button::Status::Disabled {
        style.text_color = t.palette().background;
        let tint = match status {
            button::Status::Hovered => crate::theme::CYAN,
            button::Status::Pressed => t.palette().primary,
            _ => Color::from_rgb8(110, 213, 226),
        };
        style.background = Some(tint.into());
    }
    style.border = iced::border::rounded(9);
    style
}

pub fn quiet(t: &Theme, status: button::Status) -> button::Style {
    let ink = t.palette().text;
    let alpha = match status {
        button::Status::Hovered => 0.12,
        button::Status::Pressed => 0.16,
        _ => 0.052,
    };
    button::Style {
        background: Some(ink.scale_alpha(alpha).into()),
        border: iced::border::rounded(9)
            .width(1)
            .color(ink.scale_alpha(0.12)),
        text_color: ink.scale_alpha(if status == button::Status::Disabled {
            0.4
        } else {
            0.93
        }),
        ..Default::default()
    }
}

pub fn flat(t: &Theme, status: button::Status) -> button::Style {
    let mut s = quiet(t, status);
    s.border.width = 0.;
    if status == button::Status::Active {
        s.background = None;
        s.text_color = t.palette().text.scale_alpha(0.78);
    }
    s
}

pub fn tab(t: &Theme, status: button::Status) -> button::Style {
    let color = accent(t).color.unwrap_or(t.palette().primary);
    button::Style {
        text_color: color,
        border: iced::border::rounded(9)
            .width(1)
            .color(color.scale_alpha(0.22)),
        ..selection(t, status)
    }
}

pub fn danger(t: &Theme, status: button::Status) -> button::Style {
    button::Style {
        border: iced::border::rounded(9),
        ..button::danger(t, status)
    }
}

pub fn field(
    t: &Theme,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style {
    use iced::widget::text_input::{self, Status};
    let ink = t.palette().text;
    let outline = match status {
        Status::Focused { .. } => t.palette().primary,
        Status::Hovered => ink.scale_alpha(0.34),
        _ => ink.scale_alpha(0.15),
    };
    text_input::Style {
        background: ink.scale_alpha(0.045).into(),
        border: iced::border::rounded(8).width(1).color(outline),
        placeholder: ink.scale_alpha(0.6),
        value: ink,
        ..text_input::default(t, status)
    }
}
