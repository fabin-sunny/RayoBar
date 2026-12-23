//! A web response can only display text or open an indexed search result.
//! No links or actions are constructed from model text.
use super::{Event, Flow};
use crate::{Message, glass};
use iced::{
    Center, Element, Fill, Font, Padding,
    widget::{button, column, container, row, scrollable, text},
};
use rayobar_web::{Overview, Page};
use serde_json::Value;

fn short(value: &str, limit: usize) -> String {
    let clean = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some((i, _)) = clean.char_indices().nth(limit) {
        let prefix = &clean[..i];
        let cut = if clean[i..].starts_with(' ') {
            prefix
        } else {
            prefix
                .rsplit_once(' ')
                .map(|(words, _)| words)
                .filter(|words| words.len() > i / 2)
                .unwrap_or(prefix)
        };
        format!("{}…", cut.trim_end_matches([' ', '-', '|', '·', ',']))
    } else {
        clean
    }
}

fn heading(label: &str) -> iced::widget::Text<'_> {
    text(label)
        .font(glass::MEDIUM)
        .size(13)
        .style(glass::accent)
}

fn results<'a>(f: &Flow, page: &'a Page) -> Element<'a, Message> {
    let id = f.id;
    let msg = move |e| Message::Review(id, e);
    let mut body = column![].spacing(7);
    match &page.overview {
        Overview::Answer(answer) => {
            let card = column![
                heading("AI overview"),
                text(answer).size(14).line_height(1.4)
            ]
            .spacing(6);
            body = body.push(
                container(card)
                    .style(glass::card)
                    .width(Fill)
                    .padding([11, 14]),
            );
        }
        Overview::Unavailable(reason) => {
            body = body.push(
                container(
                    row![
                        column![
                            heading("Overview unavailable").style(glass::note),
                            text(reason).size(13)
                        ]
                        .spacing(4)
                        .width(Fill),
                        glass::action("Retry")
                            .style(glass::quiet)
                            .on_press(msg(Event::RetryWeb))
                    ]
                    .align_y(Center)
                    .spacing(10),
                )
                .style(glass::card)
                .padding([9, 12])
                .width(Fill),
            );
        }
        Overview::Off => {}
    }
    body = body.push(
        row![
            text(if page.sources.len() == 1 {
                "1 source".into()
            } else {
                format!("{} sources", page.sources.len())
            })
            .size(13)
            .font(glass::MEDIUM)
            .width(Fill),
            button(
                text(if f.detailed {
                    "Compact"
                } else {
                    "Full details"
                })
                .size(12)
            )
            .padding([5, 9])
            .style(glass::flat)
            .on_press(msg(Event::Details))
        ]
        .align_y(Center),
    );
    for (i, source) in page.sources.iter().enumerate() {
        let title = if f.detailed {
            source.title.clone()
        } else {
            short(&source.title, 55)
        };
        let mut info = column![
            text(title)
                .font(glass::MEDIUM)
                .size(14)
                .style(|t: &iced::Theme| text::Style {
                    color: Some(t.palette().text)
                }),
            text(if f.detailed {
                source.url.clone()
            } else {
                source.domain()
            })
            .size(12)
            .style(glass::accent)
        ]
        .spacing(3)
        .width(Fill);
        if !source.snippet.is_empty() {
            let snippet = if f.detailed {
                source.snippet.clone()
            } else {
                short(&source.snippet, 65)
            };
            info = info.push(text(snippet).size(13).style(glass::secondary));
        }
        let number = container(text((i + 1).to_string()).size(12).font(glass::MEDIUM))
            .center(24)
            .style(glass::card);
        body = body.push(
            button(row![number, info, text("↗").size(15).style(glass::secondary)].spacing(10))
                .width(Fill)
                .style(glass::flat)
                .padding([6, 8])
                .on_press(msg(Event::Link(i))),
        );
    }
    scrollable(body.width(Fill).padding(Padding::from([3, 0]).right(15)))
        .height(Fill)
        .into()
}

pub(super) fn is_overview(request: &str) -> bool {
    request
        .lines()
        .next()
        .is_some_and(|s| s.starts_with("POST ") && s.ends_with("/chat/completions"))
}

// Render the already redacted fields from the exact serialized body. If its
// shape changes, fall back to the full request instead of guessing.
fn evidence(request: &str) -> Option<Element<'static, Message>> {
    let (_, raw) = request.split_once('\n')?;
    let data: Value = serde_json::from_str(raw).ok()?;
    let input: Value = serde_json::from_str(data["messages"][1]["content"].as_str()?).ok()?;
    let sources = input["untrusted_data"].as_array()?;
    let mut body = column![
        text(input["question"].as_str()?.to_owned())
            .size(14)
            .font(glass::MEDIUM),
        text(format!(
            "{} search results   ·   Titles and snippets",
            sources.len()
        ))
        .size(12)
        .style(glass::secondary),
    ]
    .spacing(7);
    for item in sources {
        body = body
            .push(
                text(format!(
                    "[{}]  {}",
                    item["id"].as_u64()?,
                    item["title"].as_str()?
                ))
                .size(13)
                .font(glass::MEDIUM),
            )
            .push(
                text(item["snippet"].as_str()?.to_owned())
                    .size(13)
                    .style(glass::secondary),
            );
    }
    Some(body.into())
}

pub(super) fn view(f: &Flow) -> Element<'_, Message> {
    let id = f.id;
    let msg = move |e| Message::Review(id, e);
    let height = f.web_height().unwrap_or(342.);
    if let Some(page) = &f.page {
        return container(results(f, page))
            .height(height)
            .width(Fill)
            .into();
    }
    let mut actions = row![].align_y(Center).spacing(8);
    let mut content = column![].spacing(10);
    if let Some((request, tx)) = &f.payload {
        let overview = is_overview(request);
        let target = request.lines().next().unwrap_or_default();
        let name = if overview {
            "Send to AI for an overview?"
        } else {
            "Search the web?"
        };
        content = content.push(
            row![
                heading(name).width(Fill),
                button(
                    text(if f.detailed {
                        "Summary"
                    } else {
                        "Full request"
                    })
                    .size(12)
                )
                .padding([5, 9])
                .style(glass::flat)
                .on_press(msg(Event::Details))
            ]
            .align_y(Center),
        );
        let preview: Element<'_, Message> = match (!f.detailed && overview)
            .then(|| evidence(request))
            .flatten()
        {
            Some(list) => column![text(target).size(12).style(glass::secondary), list]
                .spacing(10)
                .into(),
            None if !overview
                && !f.detailed
                && let Some((endpoint, query)) = rayobar_web::provider::search_preview(request) =>
            {
                column![
                    text(endpoint).size(12).style(glass::secondary),
                    text(query).size(14).font(glass::MEDIUM)
                ]
                .spacing(7)
                .into()
            }
            None => text(request).font(Font::MONOSPACE).size(12).into(),
        };
        content = content.push(
            scrollable(
                container(preview)
                    .width(Fill)
                    .padding(Padding::from([2, 0]).right(15)),
            )
            .height(Fill),
        );
        actions = actions.push(
            text(
                if overview && request.starts_with("POST https://openrouter.ai/") {
                    "OpenRouter · Free models only"
                } else {
                    "One request only"
                },
            )
            .size(12)
            .style(glass::secondary)
            .width(Fill),
        );
        if overview {
            actions = actions.push(
                glass::action("Sources only")
                    .style(glass::quiet)
                    .on_press(msg(Event::SourcesOnly(tx.clone()))),
            );
        } else {
            actions = actions.push(
                glass::action("Cancel")
                    .style(glass::quiet)
                    .on_press(msg(Event::Cancel)),
            );
        }
        actions = actions.push(glass::action("Send once").on_press(msg(Event::Send(tx.clone()))));
    } else {
        let pending = f.cancel.is_some();
        content = content
            .push(heading(if pending {
                "Web search"
            } else {
                "Search unavailable"
            }))
            .push(text(&f.status).size(14).height(Fill));
        actions = actions.push(
            glass::action(if pending { "Cancel" } else { "Back" })
                .style(glass::quiet)
                .on_press(msg(Event::Cancel)),
        );
        if !pending {
            actions = actions.push(
                glass::action("Web settings")
                    .on_press(Message::Prefs(crate::settings::Edit::OpenWeb)),
            );
        }
    }
    content
        .push(actions)
        .height(height)
        .width(Fill)
        .padding([6, 2])
        .into()
}

#[test]
fn compact_text_is_unicode_safe_and_respects_word_boundaries() {
    assert_eq!(short("  A\n  café here", 6), "A café…");
    assert_eq!(short("短い", 3), "短い");
    assert_eq!(short("first second", 8), "first…");
    assert!(!is_overview("GET https://example.org?q=/chat/completions"));
    assert!(evidence("POST https://example.org/chat/completions\n{}").is_none());
}
