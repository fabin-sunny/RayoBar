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
            text(shorten(&hit.name, 46))
                .size(16)
                .wrapping(text::Wrapping::None),
            text(shorten(&hit.path, 68))
                .size(12)
                .style(glass::secondary)
                .wrapping(text::Wrapping::None)
        ]
        .spacing(2)
        .width(Fill);
        let content = row![
            container(canvas(Icon(hit.kind)).width(24).height(24))
                .padding(5)
                .style(glass::chip),
            body,
            if selected {
                glass::key("Enter")
            } else {
                text(match hit.kind {
                    Kind::Folder => "Folder",
                    Kind::File => "File",
                    Kind::App => "App",
                })
                .size(12)
                .style(glass::secondary)
                .into()
            }
        ]
        .align_y(Center)
        .spacing(12);
        rows = rows.push(
            button(content)
                .width(Fill)
                .height(54)
                .padding([6, 12])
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
        let actions = row![
            glass::key("Ctrl Enter"),
            text("Reveal").size(12),
            glass::key("Ctrl Shift C"),
            text("Copy path").size(12),
            glass::key("Shift Enter"),
            text("Terminal").size(12),
        ]
        .spacing(10)
        .align_y(Center);
        rows = rows.push(container(actions).padding([6, 12]));
        ""
    } else {
        ""
    };
    if !note.is_empty() {
        rows = rows.push(container(text(note).size(12)).padding([8, 12]));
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
        let color = match self.0 {
            Kind::Folder => glass::accent(theme),
            Kind::App if glass::dark(theme) => iced::Color::from_rgb8(195, 176, 255),
            _ => theme.palette().text.scale_alpha(0.86),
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
                f.fill(&outline, color.scale_alpha(0.16));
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
