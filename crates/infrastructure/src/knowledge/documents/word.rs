//! [`text_of_word`].

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Cursor, Read};

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use zip::ZipArchive;

use super::plain;

/// A small file may hold a very large one.
const LARGEST: u64 = 64 * 1024 * 1024;

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

/// The paragraphs of a document of Word, with its titles as in Markdown and a line for each row of
/// a table. None when it has no text or cannot be read.
pub fn text_of_word(bytes: &[u8]) -> Option<String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    let body = part(&mut archive, "word/document.xml")?;
    let levels = part(&mut archive, "word/styles.xml").map(|own| levels(&own)).unwrap_or_default();
    let text = written(&body, &levels)?;
    (!text.trim().is_empty()).then_some(text)
}

fn part(archive: &mut Archive<'_>, name: &str) -> Option<String> {
    let mut text = String::new();
    archive.by_name(name).ok()?.take(LARGEST).read_to_string(&mut text).ok()?;
    Some(text)
}

fn value(tag: &BytesStart<'_>, name: &str) -> Option<String> {
    let own = tag.attributes().flatten().find(|own| own.key.as_ref() == name)?;
    Some(own.value.into_owned())
}

/// How deep a title is, by the id of its style. The names are the same in every language.
fn levels(styles: &str) -> HashMap<String, usize> {
    let mut reader = Reader::from_str(styles);
    let mut all = HashMap::new();
    let mut id = String::new();
    while let Ok(event) = reader.read_event() {
        let (Event::Start(tag) | Event::Empty(tag)) = event else {
            if matches!(event, Event::Eof) {
                break;
            }
            continue;
        };
        match tag.name().as_ref() {
            "w:style" => id = value(&tag, "w:styleId").unwrap_or_default(),
            "w:name" => {
                let name = value(&tag, "w:val").unwrap_or_default().to_lowercase();
                let level = name
                    .strip_prefix("heading ")
                    .map_or_else(|| (name == "title").then_some(1), |own| own.parse().ok());
                if let Some(level) = level.filter(|own| (1..=6).contains(own)) {
                    all.insert(id.clone(), level);
                }
            }
            _ => {}
        }
    }
    all
}

#[derive(Default)]
struct Page {
    all: String,
    line: String,
    level: usize,
    /// Cells of each row that is open: a table may have another inside.
    rows: Vec<Vec<String>>,
}

impl Page {
    fn end_paragraph(&mut self) {
        let line = plain(&std::mem::take(&mut self.line));
        let level = std::mem::take(&mut self.level);
        if line.is_empty() {
            return;
        }
        if let Some(cell) = self.rows.last_mut().and_then(|row| row.last_mut()) {
            if !cell.is_empty() {
                cell.push(' ');
            }
            cell.push_str(&line);
        } else {
            let mark = if level > 0 { format!("{} ", "#".repeat(level)) } else { String::new() };
            let _ = write!(self.all, "{mark}{line}\n\n");
        }
    }

    fn end_row(&mut self) {
        let row = self.rows.pop().unwrap_or_default().join(" | ");
        if row.trim_matches([' ', '|']).is_empty() {
            return;
        }
        if let Some(cell) = self.rows.last_mut().and_then(|row| row.last_mut()) {
            cell.push_str(&row);
        } else {
            let _ = writeln!(self.all, "{row}");
        }
    }
}

fn written(body: &str, levels: &HashMap<String, usize>) -> Option<String> {
    let mut reader = Reader::from_str(body);
    let mut page = Page::default();
    let mut is_text = false;
    loop {
        match reader.read_event().ok()? {
            Event::Eof => return Some(page.all),
            Event::Start(tag) | Event::Empty(tag) if tag.name().as_ref() == "w:pStyle" => {
                let own = value(&tag, "w:val").and_then(|own| levels.get(&own).copied());
                page.level = own.unwrap_or_default();
            }
            Event::Start(tag) => match tag.name().as_ref() {
                "w:t" => is_text = true,
                "w:tr" => page.rows.push(Vec::new()),
                "w:tc" => {
                    if let Some(row) = page.rows.last_mut() {
                        row.push(String::new());
                    }
                }
                _ => {}
            },
            Event::Empty(tag) if matches!(tag.name().as_ref(), "w:tab" | "w:br" | "w:cr") => {
                page.line.push(' ');
            }
            Event::End(tag) => match tag.name().as_ref() {
                "w:t" => is_text = false,
                "w:p" => page.end_paragraph(),
                "w:tr" => page.end_row(),
                "w:tbl" if page.rows.is_empty() => page.all.push('\n'),
                _ => {}
            },
            Event::Text(text) if is_text => page.line.push_str(&text),
            Event::GeneralRef(name) if is_text => {
                let name = name.into_inner();
                match quick_xml::escape::unescape(&format!("&{name};")) {
                    Ok(own) => page.line.push_str(&own),
                    Err(_) => page.line.push(' '),
                }
            }
            _ => {}
        }
    }
}
