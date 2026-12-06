//! Bounded Markdown structure shared by ADR and roadmap validation.
//!
//! Parser source ranges let literal examples disappear without moving diagnostic
//! offsets. This does not render HTML, resolve links, or fetch any destination.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Debug, Clone)]
pub(super) struct CommentBlock {
    pub contents: String,
    pub line: u32,
    pub start: usize,
    pub end: usize,
}

pub(super) struct MarkdownDocument {
    pub visible: String,
    comments: Vec<(String, usize, usize)>,
}

impl MarkdownDocument {
    pub fn new(contents: &str) -> Self {
        let mut visible = contents.as_bytes().to_vec();
        let mut comments = Vec::new();
        for (event, range) in Parser::new_ext(contents, Options::ENABLE_TABLES).into_offset_iter() {
            let html = matches!(event, Event::Start(Tag::HtmlBlock) | Event::InlineHtml(_));
            if html {
                let raw = &contents[range.clone()];
                if raw.trim_start().starts_with("<!--") {
                    let mut cursor = 0;
                    while let Some(relative) = raw[cursor..].find("<!--") {
                        let start = cursor + relative;
                        let body = start + 4;
                        let Some(close) = raw[body..].find("-->") else {
                            break;
                        };
                        let end = body + close + 3;
                        comments.push((
                            raw[body..body + close].trim().to_owned(),
                            range.start + start,
                            range.start + end,
                        ));
                        cursor = end;
                    }
                }
            }
            if html || matches!(event, Event::Start(Tag::CodeBlock(_)) | Event::Code(_)) {
                for byte in &mut visible[range] {
                    if !matches!(byte, b'\n' | b'\r') {
                        *byte = b' ';
                    }
                }
            }
        }
        Self {
            visible: String::from_utf8(visible).expect("masking preserves UTF-8"),
            comments,
        }
    }

    pub fn comments(&self, name: &str, source: &str) -> Vec<CommentBlock> {
        self.comments
            .iter()
            .filter_map(|(raw, start, end)| {
                let body = raw.strip_prefix(name)?;
                if !body.starts_with(char::is_whitespace) {
                    return None;
                }
                Some(CommentBlock {
                    contents: body.trim().to_owned(),
                    line: super::repository_intelligence::line_number(source, *start),
                    start: *start,
                    end: *end,
                })
            })
            .collect()
    }
}

/// Canonical ATX headings, preserving exact levels, identity and source offsets.
pub(super) fn headings(contents: &str) -> Vec<(usize, &str, usize)> {
    let mut offset = 0;
    let mut headings = Vec::new();
    for line in contents.split_inclusive('\n') {
        let trimmed = line.trim_start_matches(' ');
        let indentation = line.len() - trimmed.len();
        let level = trimmed.bytes().take_while(|byte| *byte == b'#').count();
        if indentation <= 3
            && (1..=6).contains(&level)
            && trimmed
                .as_bytes()
                .get(level)
                .is_some_and(u8::is_ascii_whitespace)
        {
            let mut text = trimmed[level..].trim();
            let without_hashes = text.trim_end_matches('#');
            if without_hashes.ends_with(char::is_whitespace) {
                text = without_hashes.trim_end();
            }
            headings.push((level, text, offset));
        }
        offset += line.len();
    }
    headings
}

/// A real field marker may have a code-formatted value; a literal marker cannot.
pub(super) fn field<'a>(source: &'a str, visible: &str, marker: &str) -> Option<&'a str> {
    source
        .lines()
        .zip(visible.lines())
        .find_map(|(raw, rendered)| {
            rendered.strip_prefix(marker)?;
            raw.strip_prefix(marker).map(str::trim)
        })
}

pub(super) fn adr_links(contents: &str) -> Vec<(String, String, u32)> {
    let mut links = Vec::new();
    let mut active: Option<(String, String, usize)> = None;
    for (event, range) in Parser::new_ext(contents, Options::ENABLE_TABLES).into_offset_iter() {
        match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                active = Some((String::new(), dest_url.into_string(), range.start));
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some((label, _, _)) = active.as_mut() {
                    label.push_str(&text);
                }
            }
            Event::End(TagEnd::Link) => {
                if let Some((id, target, start)) = active.take() {
                    if super::repository_intelligence::valid_adr_id(&id) {
                        links.push((
                            id,
                            target,
                            super::repository_intelligence::line_number(contents, start),
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    links
}
