//! A block of markdown: a paragraph, a heading, a quote, a list, a code block…

use super::Inline;

// ============================================================================
// Block
// ============================================================================

/// a block of markdown
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    /// `# inlines`, its `level` from 1 to 6
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    /// `> blocks`
    Quote(Vec<Block>),
    /// a list: `start`: the number of its first item when ordered (`1.`),
    /// `None` when not (`-`); `items`: the blocks of each; `loose`: its items
    /// are separated by a blank line
    List {
        start: Option<u64>,
        items: Vec<Vec<Block>>,
        loose: bool,
    },
    /// `---`
    Rule,
    /// a fenced or indented block of code; `lang`: the word after the fence
    /// (`startlang`), `None` without one: startlang too
    Code {
        lang: Option<String>,
        text: String,
    },
    /// html, as written, without the blank at its end
    Html(String),
    /// any other block, as written, without the
    /// blank at its end
    Raw(String),
}

// ============================================================================
// Markdown
// ============================================================================

impl std::fmt::Display for Block {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Block::Paragraph(inlines) => inlines.iter().try_for_each(|i| write!(f, "{i}")),
            Block::Heading { level, inlines } => {
                write!(f, "{} ", "#".repeat(usize::from(*level)))?;
                inlines.iter().try_for_each(|i| write!(f, "{i}"))
            }
            Block::Quote(blocks) => write!(f, "{}", prefixed(&join(blocks, "\n\n"), "> ", "> ")),
            Block::List {
                start,
                items,
                loose,
            } => {
                let sep = if *loose { "\n\n" } else { "\n" };
                let items = items.iter().enumerate().map(|(i, item)| {
                    let marker = match start {
                        Some(n) => format!("{}. ", n + i as u64),
                        None => "- ".to_string(),
                    };
                    prefixed(&join(item, sep), &marker, &" ".repeat(marker.len()))
                });
                write!(f, "{}", items.collect::<Vec<_>>().join(sep))
            }
            Block::Rule => write!(f, "---"),
            Block::Code { lang, text } => {
                let lang = lang.as_deref().unwrap_or("");
                write!(f, "```{lang}\n{}```", text)
            }
            Block::Html(text) | Block::Raw(text) => write!(f, "{text}"),
        }
    }
}

// ============================================================================
// Nesting
// ============================================================================

/// `blocks` written one after the other, apart by `sep`
fn join(blocks: &[Block], sep: &str) -> String {
    blocks
        .iter()
        .map(Block::to_string)
        .collect::<Vec<_>>()
        .join(sep)
}

/// `text` with `first` before its first line, `rest` before the others (only
/// its trimmed end before a blank one)
fn prefixed(text: &str, first: &str, rest: &str) -> String {
    text.lines()
        .enumerate()
        .map(|(i, line)| match (i, line.is_empty()) {
            (0, _) => format!("{first}{line}"),
            (_, true) => rest.trim_end().to_string(),
            (_, false) => format!("{rest}{line}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}
