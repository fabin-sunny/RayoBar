//! A fixed 60-second x-axis preserves time scale while the history fills.
use crate::Message;
use iced::{Point, Theme, widget::canvas};

pub struct Sparkline(pub Vec<Option<f32>>, pub f32);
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
        let ink = t.extended_palette().primary.strong.color;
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
