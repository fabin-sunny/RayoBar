//! Keep the selected row readable with both a background and an explicit action hint.
use crate::{Bar, Message, glass};
use iced::{
    Center, Element, Fill, Point, Size, Theme,
    widget::canvas,
    widget::{button, column, container, row, text},
};
use rayobar_search::Kind;

fn shorten(s: &str, limit: usize) -> String {
    let clean: String = s
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if clean.chars().count() <= limit {
        return clean;
    }
    format!(
        "{}…{}",
        clean.chars().take(limit / 2).collect::<String>(),
        clean
            .chars()
            .rev()
            .take(limit / 2)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<String>()
    )
}

pub fn view(bar: &Bar) -> Element<'_, Message> {
    let mut rows = column![];
    for (i, hit) in bar.hits.iter().enumerate() {
        let selected = bar.selected == i;
        let body = column![
            text(shorten(&hit.name, 39))
                .size(15)
                .wrapping(text::Wrapping::None),
            text(shorten(&hit.path, 53))
                .size(12)
                .style(glass::secondary)
                .wrapping(text::Wrapping::None)
        ]
        .spacing(1)
        .width(Fill);
        let content = row![
            canvas(Icon(hit.kind)).width(24).height(24),
            body,
            glass::key(if selected { "Enter" } else { "" })
        ]
        .align_y(Center)
        .spacing(12);
        rows = rows.push(
            button(content)
                .width(Fill)
                .height(crate::app::ROW_HEIGHT)
                .padding([4, 10])
                .on_press(Message::Choose(i))
                .style(move |t: &Theme, status| {
                    if selected || status == button::Status::Hovered {
                        glass::selection(t, status)
                    } else {
                        button::Style {
                            text_color: t.palette().text,
                            ..button::text(t, status)
                        }
                    }
                }),
        );
    }
    let note = if bar.hint {
        "Some folders cannot be watched. Rescanning every minute."
    } else if let Some(status) = &bar.status {
        status
    } else if !bar.hits.is_empty() {
        let actions =
            text("Ctrl+Enter  Reveal      Ctrl+Shift+C  Copy path      Shift+Enter  Terminal")
                .style(glass::secondary)
                .size(11);
        rows = rows.push(container(actions).padding([7, 10]));
        ""
    } else {
        ""
    };
    if !note.is_empty() {
        rows = rows.push(container(text(note).size(12).style(glass::secondary)).padding([7, 10]));
    }
    rows.into()
}

struct Icon(Kind);
impl canvas::Program<Message> for Icon {
    type State = ();
    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        theme: &Theme,
        bounds: iced::Rectangle,
        _: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(renderer, bounds.size());
        let color = if glass::dark(theme) {
            match self.0 {
                Kind::App => crate::theme::MAGENTA,
                Kind::Folder => theme.palette().warning,
                _ => theme.palette().primary,
            }
        } else {
            theme.palette().text.scale_alpha(0.76)
        };
        let stroke = canvas::Stroke::default().with_color(color).with_width(1.5);
        match self.0 {
            Kind::App => {
                for (x, y) in [(3., 3.), (13., 3.), (3., 13.), (13., 13.)] {
                    f.stroke_rectangle(Point::new(x, y), Size::new(7., 7.), stroke);
                }
            }
            kind => {
                let coords: &[(f32, f32)] = if kind == Kind::Folder {
                    &[
                        (2., 5.),
                        (9., 5.),
                        (11., 7.),
                        (22., 7.),
                        (22., 20.),
                        (2., 20.),
                    ]
                } else {
                    &[(5., 2.), (14., 2.), (19., 7.), (19., 22.), (5., 22.)]
                };
                let outline = canvas::Path::new(|p| {
                    p.move_to(Point::new(coords[0].0, coords[0].1));
                    for &(x, y) in &coords[1..] {
                        p.line_to(Point::new(x, y));
                    }
                    p.close();
                });
                f.stroke(&outline, stroke);
                if kind == Kind::File {
                    for y in [11., 15.] {
                        f.stroke(
                            &canvas::Path::line(Point::new(8., y), Point::new(16., y)),
                            stroke,
                        );
                    }
                }
            }
        }
        vec![f.into_geometry()]
    }
}
