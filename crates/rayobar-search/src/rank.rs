//! Return prefix hits immediately. Complete the fuzzy scan on a worker, keeping only
//! the best rows and checking for superseding input between small batches.
use crate::{
    Hit, Kind,
    frecency::History,
    index::{Index, store::name},
};
use nucleo::{
    Config, Matcher, Utf32Str,
    pattern::{AtomKind, CaseMatching, Normalization, Pattern},
};
use rayobar_platform::apps::Application;

pub fn search(
    query: &str,
    index: &Index,
    apps: &[Application],
    history: &History,
    quick: bool,
    cancel: impl Fn() -> bool,
) -> Vec<Hit> {
    let mut best = Vec::<Hit>::new();
    let q = query.trim();
    if q.is_empty() {
        return best;
    }
    let mut matcher = Matcher::new(Config::DEFAULT.match_paths());
    let pattern = Pattern::new(
        q,
        CaseMatching::Ignore,
        Normalization::Smart,
        AtomKind::Fuzzy,
    );
    let mut scratch = Vec::new();
    let mut consider = |label: &str, path: &str, kind: Kind| {
        let score = if let Some(n) = pattern.score(Utf32Str::new(label, &mut scratch), &mut matcher)
        {
            u64::from(n) * 2
        } else if kind != Kind::App && !quick {
            let Some(s) = pattern.score(Utf32Str::new(path, &mut scratch), &mut matcher) else {
                return;
            };
            u64::from(s)
        } else {
            return;
        };
        let score = score * history.boost(path) * if kind == Kind::App { 3 } else { 1 };
        let pos = best.partition_point(|h| h.score >= score);
        if pos < 7 {
            best.insert(
                pos,
                Hit {
                    name: label.into(),
                    path: path.into(),
                    kind,
                    score,
                },
            );
            best.truncate(7);
        }
    };
    for app in apps {
        if let Some(path) = app.target.to_str() {
            consider(&app.name, path, Kind::App);
        }
    }
    let mut file =
        |p: &str, d: bool| consider(name(p), p, if d { Kind::Folder } else { Kind::File });
    if quick {
        if let Some(store) = &index.base {
            for (p, d) in store.prefix(q).take(256) {
                if !index.changes.contains_key(p) {
                    file(p, d);
                }
            }
        }
        for (p, d) in &index.changes {
            if let Some(d) = d {
                file(p, *d);
            }
        }
    } else {
        for (i, (p, d)) in index.all().enumerate() {
            if i % 512 == 0 && cancel() {
                return Vec::new();
            }
            file(p, d);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apps_history_and_fuzzy_paths() {
        let mut index = Index::default();
        index
            .changes
            .insert("documents/Alpha.txt".into(), Some(false));
        index.changes.insert("other/Alpha.txt".into(), Some(false));
        let app = Application {
            name: "Alpha".into(),
            target: "app.desktop".into(),
            icon: None,
            exec: None,
        };
        let mut history = History::default();
        let found = search("alpha", &index, &[app], &history, false, || false);
        assert_eq!(found[0].kind, Kind::App);
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("usage.json");
        history.record("other/Alpha.txt".into(), &file).unwrap();
        let saved = History::load(&file);
        assert_eq!(
            search("aph", &index, &[], &saved, false, || false)[0].path,
            "other/Alpha.txt"
        );
        assert_eq!(
            search("dcmnts", &index, &[], &saved, false, || false).len(),
            1
        );
    }
}
