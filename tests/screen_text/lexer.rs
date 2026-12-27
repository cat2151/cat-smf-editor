//! Just enough of Rust's lexical grammar to find string literals outside comments and test code.
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum Token {
    Ident(String),
    Punct(char),
    /// A string or char literal, with escapes left as written.
    Text(String),
    Lifetime,
}

pub struct Spanned {
    pub token: Token,
    pub line: usize,
}

/// Files that only build under `cfg(test)`, by the naming the repo follows.
pub fn is_test_file(relative: &Path) -> bool {
    let name = relative.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let test_dir = relative
        .parent()
        .into_iter()
        .flat_map(|p| p.iter())
        .any(|d| {
            let d = d.to_str().unwrap_or("");
            d == "tests" || d.ends_with("_tests")
        });
    name == "tests.rs" || name.ends_with("_tests.rs") || test_dir
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn lex(source: &str) -> Vec<Spanned> {
    let s: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let (mut i, mut line) = (0, 1);
    let push = |tokens: &mut Vec<Spanned>, token, line| tokens.push(Spanned { token, line });
    while i < s.len() {
        let c = s[i];
        let next = s.get(i + 1).copied();
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '/' && next == Some('/') {
            while i < s.len() && s[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            loop {
                if s[i] == '/' && s.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if s[i] == '*' && s.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    line += usize::from(s[i] == '\n');
                    i += 1;
                }
            }
        } else if c == '"' {
            let start = line;
            let (text, end) = quoted(&s, i + 1, &mut line);
            push(&mut tokens, Token::Text(text), start);
            i = end;
        } else if c == '\'' {
            if next == Some('\\') {
                let mut end = i + 2;
                while s[end] != '\'' {
                    end += 1;
                }
                push(
                    &mut tokens,
                    Token::Text(s[i + 1..end].iter().collect()),
                    line,
                );
                i = end + 1;
            } else if s.get(i + 2) == Some(&'\'') {
                push(&mut tokens, Token::Text(s[i + 1].to_string()), line);
                i += 3;
            } else {
                i += 1;
                while i < s.len() && is_ident(s[i]) {
                    i += 1;
                }
                push(&mut tokens, Token::Lifetime, line);
            }
        } else if is_ident(c) {
            let start = i;
            while i < s.len() && is_ident(s[i]) {
                i += 1;
            }
            let word: String = s[start..i].iter().collect();
            let raw = matches!(word.as_str(), "r" | "br" | "cr");
            if raw && matches!(s.get(i), Some('"' | '#')) {
                let hashes = s[i..].iter().take_while(|&&c| c == '#').count();
                if s.get(i + hashes) == Some(&'"') {
                    let begin = i + hashes + 1;
                    let close = vec!['#'; hashes];
                    let mut end = begin;
                    while !(s[end] == '"' && s[end + 1..].starts_with(&close)) {
                        end += 1;
                    }
                    let text: String = s[begin..end].iter().collect();
                    push(&mut tokens, Token::Text(text.clone()), line);
                    line += text.matches('\n').count();
                    i = end + 1 + hashes;
                    continue;
                }
            }
            if matches!(word.as_str(), "b" | "c") && s.get(i) == Some(&'"') {
                let start = line;
                let (text, end) = quoted(&s, i + 1, &mut line);
                push(&mut tokens, Token::Text(text), start);
                i = end;
                continue;
            }
            if word == "b" && s.get(i) == Some(&'\'') {
                // A byte literal; the quote is lexed as a char literal next.
                continue;
            }
            push(&mut tokens, Token::Ident(word), line);
        } else {
            push(&mut tokens, Token::Punct(c), line);
            i += 1;
        }
    }
    tokens
}

/// Reads to the closing quote; returns the text and the index after the quote.
fn quoted(s: &[char], mut i: usize, line: &mut usize) -> (String, usize) {
    let mut text = String::new();
    while s[i] != '"' {
        if s[i] == '\\' {
            text.push(s[i]);
            i += 1;
        }
        *line += usize::from(s[i] == '\n');
        text.push(s[i]);
        i += 1;
    }
    (text, i + 1)
}

fn punct(t: &Spanned, c: char) -> bool {
    t.token == Token::Punct(c)
}

fn ident(t: &Spanned, word: &str) -> bool {
    matches!(&t.token, Token::Ident(w) if w == word)
}

/// `#[cfg(test)]` or `#[cfg(all(test, …))]` starting at `i`; returns the index after `]`.
fn test_attribute(t: &[Spanned], i: usize) -> Option<usize> {
    let head = t.get(i..i + 4)?;
    if !(punct(&head[0], '#') && punct(&head[1], '[') && ident(&head[2], "cfg")) {
        return None;
    }
    let rest = t.get(i + 4..i + 6)?;
    let test = ident(&rest[0], "test") || (ident(&rest[0], "all") && ident(t.get(i + 6)?, "test"));
    if !test || !punct(&head[3], '(') {
        return None;
    }
    let mut j = i + 1;
    let mut depth = 0;
    loop {
        match &t.get(j)?.token {
            Token::Punct('[' | '(') => depth += 1,
            Token::Punct(']' | ')') => {
                depth -= 1;
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
}

/// Drops each item or statement that only builds under `cfg(test)`.
pub fn without_test_code(t: Vec<Spanned>) -> Vec<Spanned> {
    let mut skip = vec![false; t.len()];
    let mut i = 0;
    while i < t.len() {
        let Some(start) = test_attribute(&t, i) else {
            i += 1;
            continue;
        };
        let mut j = start;
        let mut depth = 0i32;
        while j < t.len() {
            match t[j].token {
                Token::Punct('(' | '[' | '{') => depth += 1,
                Token::Punct(c @ (')' | ']' | '}')) => {
                    depth -= 1;
                    if depth == 0 && c == '}' {
                        j += 1;
                        break;
                    }
                }
                Token::Punct(';') if depth == 0 => {
                    j += 1;
                    break;
                }
                _ => {}
            }
            j += 1;
        }
        skip[i..j].fill(true);
        i = j;
    }
    t.into_iter()
        .zip(skip)
        .filter_map(|(t, skip)| (!skip).then_some(t))
        .collect()
}
