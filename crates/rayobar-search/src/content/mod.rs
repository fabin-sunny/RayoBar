//! Content search runs only for an explicit prefix and a folder allowlist.
//! A RAM index avoids leaving terms on disk when the user removes a grant.
use crate::{
    Hit, Kind,
    index::{exclude::Rules, store::name, walker::walk},
};
use std::{
    io::Read,
    path::Path,
    time::{Duration, Instant},
};
use tantivy::{
    Index, IndexWriter, TantivyDocument,
    collector::TopDocs,
    doc,
    query::QueryParser,
    schema::{Field, STORED, Schema, TEXT, Value},
};
const LIMIT: u64 = 512 * 1024;
fn read(path: &Path) -> Option<String> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    if !matches!(
        extension.as_str(),
        "md" | "txt" | "rs" | "toml" | "csv" | "json" | "log" | "rst"
    ) {
        return None;
    }
    let info = path.symlink_metadata().ok()?;
    if !info.is_file() || info.len() > LIMIT {
        return None;
    }
    let mut s = String::new();
    std::fs::File::open(path)
        .ok()?
        .take(LIMIT + 1)
        .read_to_string(&mut s)
        .ok()?;
    (s.len() <= LIMIT as usize && !s.contains('\0')).then_some(s)
}
struct Data {
    index: Index,
    path: Field,
    body: Field,
    built: Instant,
}
#[derive(Default)]
pub struct Content(Option<Data>);
impl Content {
    pub fn search(
        &mut self,
        rules: &Rules,
        q: &str,
        cancel: impl Fn() -> bool,
    ) -> tantivy::Result<Vec<Hit>> {
        if q.trim().is_empty() {
            return Ok(vec![]);
        }
        if self
            .0
            .as_ref()
            .is_none_or(|i| i.built.elapsed() > Duration::from_secs(60))
        {
            let mut schema = Schema::builder();
            let path = schema.add_text_field("path", STORED);
            let body = schema.add_text_field("body", TEXT);
            let index = Index::create_in_ram(schema.build());
            let mut writer: IndexWriter = index.writer_with_num_threads(1, 18_000_000)?;
            let mut total = 0;
            'roots: for root in &rules.roots {
                if root.is_symlink() {
                    continue;
                }
                for (file, dir) in walk(root, rules, |_| {}) {
                    if cancel() {
                        return Ok(vec![]);
                    }
                    if dir {
                        continue;
                    }
                    if let Some(content) = read(Path::new(&file)) {
                        total += content.len();
                        if total > 64 * 1024 * 1024 {
                            break 'roots;
                        }
                        writer.add_document(doc!(path=>file,body=>content))?;
                    }
                }
            }
            writer.commit()?;
            self.0 = Some(Data {
                index,
                path,
                body,
                built: Instant::now(),
            });
        }
        let Some(data) = &self.0 else {
            return Ok(vec![]);
        };
        let searcher = data.index.reader()?.searcher();
        let parser = QueryParser::for_index(&data.index, vec![data.body]);
        let query = parser.parse_query(q)?;
        let mut hits = vec![];
        for (score, address) in searcher.search(&query, &TopDocs::with_limit(7).order_by_score())? {
            let doc: TantivyDocument = searcher.doc(address)?;
            if let Some(path) = doc.get_first(data.path).and_then(|v| v.as_str())
                && Path::new(path).is_file()
            {
                hits.push(Hit {
                    path: path.into(),
                    name: name(path).into(),
                    kind: Kind::File,
                    score: (score * 1000.) as u64,
                });
            }
        }
        Ok(hits)
    }
}
#[test]
fn restricts_types_sizes_and_folders() {
    use std::fs;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("allowed");
    fs::create_dir(&root).unwrap();
    for p in [
        root.join("keep.md"),
        root.join("reject.bin"),
        dir.path().join("outside.txt"),
    ] {
        fs::write(p, "quokka").unwrap()
    }
    fs::write(root.join("large.txt"), "quokka ".repeat(90000)).unwrap();
    let mut config = rayobar_core::config::Config::parse("").unwrap().search;
    config.roots = vec![root];
    let rules = Rules::new(&config, &rayobar_core::paths::Paths::discover().unwrap());
    let hits = Content::default()
        .search(&rules, "quokka", || false)
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].name, "keep.md");
}
