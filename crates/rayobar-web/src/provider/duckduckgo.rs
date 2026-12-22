//! Extract text only. Never follow HTML redirects or load embedded resources.
use super::{Error, Source, Url, source};
use scraper::{Html, Selector};
pub fn parse(html: &str) -> Result<Vec<Source>, Error> {
    let sel = |s: &str| Selector::parse(s).map_err(|_| Error::Unavailable);
    let (result, anchor, desc) = (
        sel(".result")?,
        sel(".result__a")?,
        sel(".result__snippet")?,
    );
    let document = Html::parse_document(html);
    Ok(document
        .select(&result)
        .filter_map(|item| {
            let a = item.select(&anchor).next()?;
            let href = a.attr("href")?;
            let u = Url::parse("https://duckduckgo.com").ok()?.join(href).ok()?;
            let url = u
                .query_pairs()
                .find(|(k, _)| k == "uddg")
                .map_or_else(|| u.to_string(), |(_, v)| v.into_owned());
            source(
                &a.text().collect::<String>(),
                &url,
                &item
                    .select(&desc)
                    .next()
                    .map(|s| s.text().collect::<String>())
                    .unwrap_or_default(),
            )
        })
        .take(6)
        .collect())
}
#[test]
fn strips_markup_and_blocks_shell_links() {
    let rows=parse(r#"<div class="result"><a class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fexample.org">A</a><span class="result__snippet">B</span></div><div class="result"><a class="result__a" href="file:///tmp">bad</a></div>"#).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].url, "https://example.org/");
}
