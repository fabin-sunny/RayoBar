//! Tokenize without invoking a shell. Operator tokens survive chaining and pipelines.
//! Retain uncertainty for substitutions and malformed syntax instead of assuming safety.
use crate::plan::Shell;

#[derive(Debug, Default)]
pub struct Tokens {
    pub words: Vec<String>,
    pub dynamic: bool,
    pub redirect: bool,
}
pub fn tokenize(shell: Shell, raw: &str) -> Tokens {
    let mut out = Tokens::default();
    let cmd = shell == Shell::Cmd;
    let ps = shell == Shell::Powershell;
    let escape = if cmd {
        '^'
    } else if ps {
        '`'
    } else {
        '\\'
    };
    let mut quote = None;
    let mut buf = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == escape && quote != Some('\'') {
            if let Some(next) = chars.next() {
                if next != '\n' {
                    buf.push(next);
                }
            } else {
                out.dynamic = true;
            }
            continue;
        }
        if Some(c) == quote {
            if (ps || cmd) && chars.peek() == Some(&c) {
                chars.next();
                buf.push(c);
            } else {
                quote = None;
            }
            continue;
        }
        if quote.is_none() && (c == '"' || (!cmd && c == '\'')) {
            quote = Some(c);
            continue;
        }
        if quote != Some('\'') && (matches!(c, '$' | '`') || (cmd && matches!(c, '%' | '!'))) {
            out.dynamic = true;
        }
        let op = matches!(
            c,
            ';' | '|' | '&' | '<' | '>' | '(' | ')' | '{' | '}' | '\n'
        );
        if quote.is_none() && (c.is_whitespace() || op) {
            if !buf.is_empty() {
                out.words.push(std::mem::take(&mut buf));
            }
            if op {
                if c == '>' {
                    out.redirect = true;
                }
                out.words.push(c.to_string());
            }
        } else {
            buf.push(c);
        }
    }
    if !buf.is_empty() {
        out.words.push(buf);
    }
    out.dynamic |= quote.is_some();
    out
}
