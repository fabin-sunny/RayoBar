//! A fixed 60-second x-axis preserves time scale while the history fills.
use crate::Message;
use iced::{Point, Theme, widget::canvas};

pub struct Sparkline(pub Vec<Option<f32>>, pub f32, pub usize);
impl canvas::Program<Message> for Sparkline {
    type State = ();
    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        t: &Theme,
        b: iced::Rectangle,
        _: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(renderer, b.size());
        let mut previous = None;
        let step = b.width / 59.;
        let ink = if crate::glass::dark(t) {
            let rgb = iced::Color::from_rgb8;
            [
                rgb(85, 234, 253),
                rgb(197, 168, 255),
                rgb(115, 169, 255),
                rgb(121, 241, 195),
                rgb(248, 163, 218),
            ][self.2]
        } else {
            crate::glass::accent(t)
        };
        let rule = crate::glass::tint(t).scale_alpha(0.12);
        for y in [4., b.height / 2., b.height - 3.] {
            f.stroke(
                &canvas::Path::line(Point::new(0., y), Point::new(b.width, y)),
                canvas::Stroke::default().with_color(rule).with_width(0.8),
            );
        }
        for (i, value) in self.0.iter().rev().enumerate() {
            let Some(value) = value else {
                previous = None;
                continue;
            };
            let p = Point::new(
                b.width - 2. - i as f32 * step,
                2. + (b.height - 4.) * (1. - (value / self.1.max(1.)).clamp(0., 1.)),
            );
            if let Some(last) = previous {
                f.stroke(
                    &canvas::Path::line(last, p),
                    canvas::Stroke::default().with_color(ink).with_width(1.8),
                );
            } else {
                f.fill(&canvas::Path::circle(p, 2.), ink);
            }
            previous = Some(p);
        }
        vec![f.into_geometry()]
    }
}
