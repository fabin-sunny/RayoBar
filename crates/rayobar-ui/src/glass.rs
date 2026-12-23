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
