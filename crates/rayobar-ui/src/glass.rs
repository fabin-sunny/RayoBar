//! Paint the glass inside the real transparent window. Compositor blur is
//! optional, so the base tint alone must keep text legible on busy desktops.
//! There is no desktop capture, frame timer or background animation.
use crate::Message;
use iced::{
    Color, Degrees, Element, Point, Size, Theme,
    gradient::Linear,
    widget::{button, canvas, container, text},
};
pub fn dark(t: &Theme) -> bool {
    t.extended_palette().is_dark
}
pub fn accent(t: &Theme) -> Color {
    if dark(t) {
        Color::from_rgb8(126, 240, 251)
    } else {
        Color::from_rgb8(0, 79, 151)
    }
}
pub fn secondary(t: &Theme) -> text::Style {
    text::Style {
        color: Some(if dark(t) {
            Color::from_rgb8(187, 206, 226)
        } else {
            Color::from_rgb8(59, 78, 104)
        }),
    }
}
pub fn tint(t: &Theme) -> Color {
    if dark(t) {
        Color::WHITE
    } else {
        Color::from_rgb8(27, 60, 111)
    }
}
pub fn chip(t: &Theme) -> container::Style {
    container::Style::default()
        .background(tint(t).scale_alpha(0.065))
        .border(
            iced::border::rounded(7)
                .width(1)
                .color(tint(t).scale_alpha(0.15)),
        )
}
pub fn key(label: &'static str) -> Element<'static, Message> {
    container(text(label).size(12).style(secondary))
        .padding([3, 7])
        .style(chip)
        .into()
}
pub fn card(t: &Theme) -> container::Style {
    container::Style::default()
        .background(
            Linear::new(Degrees(142.))
                .add_stop(
                    0.,
                    Color::WHITE.scale_alpha(if dark(t) { 0.108 } else { 0.56 }),
                )
                .add_stop(1., tint(t).scale_alpha(0.035)),
        )
        .border(
            iced::border::rounded(14)
                .width(1)
                .color(tint(t).scale_alpha(0.14)),
        )
}
pub fn selection(t: &Theme, status: button::Status) -> button::Style {
    let mut s = button::text(t, status);
    let opacity = if status == button::Status::Hovered {
        0.32
    } else {
        0.23
    };
    s.background = Some(
        Linear::new(Degrees(105.))
            .add_stop(0., Color::from_rgb8(53, 211, 232).scale_alpha(opacity))
            .add_stop(0.55, Color::from_rgb8(69, 136, 251).scale_alpha(opacity))
            .add_stop(
                1.,
                Color::from_rgb8(146, 116, 242).scale_alpha(opacity * 0.81),
            )
            .into(),
    );
    s.text_color = t.palette().text;
    s.border = iced::border::rounded(13)
        .width(1.)
        .color(accent(t).scale_alpha(0.28));
    s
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
        cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        use canvas::{Gradient, Path, Stroke, gradient::Linear};
        let mut frame = canvas::Frame::new(renderer, b.size());
        let (w, h) = (b.width, b.height);
        if w < 4. || h < 4. {
            return vec![];
        }
        let shape =
            Path::rounded_rectangle(Point::new(1., 1.), Size::new(w - 2., h - 2.), 22.into());
        let rgb = Color::from_rgb8;
        let colors = if dark(t) {
            [
                rgb(23, 72, 88),
                rgb(22, 39, 64),
                rgb(13, 21, 41),
                rgb(35, 35, 69),
                rgb(66, 49, 104),
            ]
        } else {
            [
                rgb(203, 250, 255),
                rgb(232, 246, 255),
                rgb(247, 250, 255),
                rgb(237, 239, 255),
                rgb(220, 211, 255),
            ]
        };
        let mut base = Linear::new(Point::ORIGIN, Point::new(w, h));
        for ((offset, alpha), color) in [
            (0., 0.86),
            (0.19, 0.89),
            (0.52, 0.92),
            (0.84, 0.89),
            (1., 0.84),
        ]
        .into_iter()
        .zip(colors)
        {
            base = base.add_stop(offset, color.scale_alpha(alpha));
        }
        frame.fill(&shape, Gradient::Linear(base));
        let white = Color::WHITE;
        let sheen = Linear::new(Point::ORIGIN, Point::new(0., h.min(156.)))
            .add_stop(0., white.scale_alpha(if dark(t) { 0.13 } else { 0.45 }))
            .add_stop(0.09, white.scale_alpha(0.044))
            .add_stop(0.68, white.scale_alpha(0.0));
        frame.fill(&shape, Gradient::Linear(sheen));
        // A glint moves along the upper lip as the pointer crosses the surface.
        let x = cursor.position_in(b).map_or(w * 0.21, |p| p.x);
        let rim = Linear::new(Point::new(x - w, 0.), Point::new(x + w, h * 0.25))
            .add_stop(0., rgb(96, 205, 255).scale_alpha(0.46))
            .add_stop(0.34, white.scale_alpha(0.21))
            .add_stop(0.48, rgb(177, 252, 255).scale_alpha(0.70))
            .add_stop(0.5, white.scale_alpha(0.98))
            .add_stop(0.62, white.scale_alpha(0.25))
            .add_stop(0.85, rgb(196, 177, 255).scale_alpha(0.56))
            .add_stop(1., white.scale_alpha(0.24));
        frame.stroke(
            &shape,
            Stroke {
                style: Gradient::Linear(rim).into(),
                width: 1.35,
                ..Stroke::default()
            },
        );
        vec![frame.into_geometry()]
    }
}
