//! A piece of markdown inside a block: text, code, emphasis, a link, an image…

use std::fmt::{Formatter, Result, Write as _};

// ============================================================================
// Inline
// ============================================================================

/// a piece of markdown inside a block
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    /// `` `code` ``
    Code(String),
    /// `*emphasis*`
    Emphasis(Vec<Inline>),
    /// `**strong**`
    Strong(Vec<Inline>),
    /// `[content](url "title")`
    Link {
        content: Vec<Inline>,
        url: String,
        title: Option<String>,
    },
    /// `![alt](url "title")`
    Image {
        alt: Vec<Inline>,
        url: String,
        title: Option<String>,
    },
    /// html inside a paragraph, as written: `<b>`
    Html(String),
    /// the end of a line inside a paragraph
    SoftBreak,
    /// a line forced to end: two spaces or `\` at its end
    HardBreak,
    /// any other inline, as written
    Raw(String),
}

// ============================================================================
// Markdown
// ============================================================================

impl std::fmt::Display for Inline {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let all = |f: &mut Formatter<'_>, inlines: &[Inline]| {
            inlines.iter().try_for_each(|i| write!(f, "{i}"))
        };
        match self {
            Inline::Text(text) => escaped(f, text, "\\*_`[]<"),
            Inline::Raw(text) => write!(f, "{text}"),
            Inline::Code(code) => {
                // a fence longer than any run of backticks inside, spaced from them
                let run = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
                let fence = "`".repeat(run + 1);
                let pad = if code.starts_with('`') || code.ends_with('`') {
                    " "
                } else {
                    ""
                };
                write!(f, "{fence}{pad}{code}{pad}{fence}")
            }
            Inline::Emphasis(inlines) => {
                write!(f, "*")?;
                all(f, inlines)?;
                write!(f, "*")
            }
            Inline::Strong(inlines) => {
                write!(f, "**")?;
                all(f, inlines)?;
                write!(f, "**")
            }
            Inline::Link {
                content,
                url,
                title,
            } => {
                write!(f, "[")?;
                all(f, content)?;
                destination(f, url, title)
            }
            Inline::Image { alt, url, title } => {
                write!(f, "![")?;
                all(f, alt)?;
                destination(f, url, title)
            }
            Inline::Html(html) => write!(f, "{html}"),
            Inline::SoftBreak => writeln!(f),
            Inline::HardBreak => writeln!(f, "\\"),
        }
    }
}

// ============================================================================
// Escaping
// ============================================================================

/// `text`, a `\` before each of its characters in `special`
fn escaped(f: &mut Formatter<'_>, text: &str, special: &str) -> Result {
    text.chars().try_for_each(|c| {
        if special.contains(c) {
            f.write_char('\\')?;
        }
        f.write_char(c)
    })
}

/// `](url "title")`, what ends a link or an image
fn destination(f: &mut Formatter<'_>, url: &str, title: &Option<String>) -> Result {
    write!(f, "](")?;
    escaped(f, url, "\\()")?;
    if let Some(title) = title {
        write!(f, " \"")?;
        escaped(f, title, "\\\"")?;
        write!(f, "\"")?;
    }
    write!(f, ")")
}
