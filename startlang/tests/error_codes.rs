//! The name of an error (`LEX-002`) is its tag and its number: no two errors
//! of a tag share a number, and the number is an exit code, from 2 to 255.
//!
//! Read in the sources (`const TAG` gives a literal, in the file of the error
//! or in the `mod.rs` next to it; `fn code` literals): an error is private
//! to its pass, there is no list of them to ask.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// the `.rs` files under `dir`, each with its path
fn sources(dir: &Path, found: &mut Vec<(PathBuf, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(&path).unwrap();
            found.push((path, source));
        }
    }
}

/// the numbers a `fn code` gives in `source`: the literal of its body, or of
/// each arm of its `match`
fn codes(source: &str) -> Vec<u32> {
    let mut codes = Vec::new();
    let mut in_code = false;
    for line in source.lines().map(str::trim) {
        if line.starts_with("fn code(") {
            in_code = line.ends_with("u8 {");
        } else if in_code && line == "}" {
            in_code = false;
        } else if in_code {
            let literal = line
                .rsplit("=>")
                .next()
                .unwrap()
                .trim()
                .trim_end_matches(',');
            codes.extend(literal.parse::<u32>());
        }
    }
    codes
}

/// the tag of the errors of `source`: the `const TAG` of its file, or of the
/// `mod.rs` of its directory
fn tag_of(path: &Path, source: &str) -> String {
    let literal = |text: &str| {
        text.split("const TAG: &str = \"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .map(str::to_string)
    };
    literal(source)
        .or_else(|| literal(&fs::read_to_string(path.with_file_name("mod.rs")).ok()?))
        .unwrap_or_else(|| panic!("no `const TAG` for {}", path.display()))
}

#[test]
fn the_numbers_of_a_tag_are_unique_from_2_to_255() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    sources(&root.join("pass/src"), &mut files);
    sources(&root.join("startlang/src"), &mut files);

    let mut seen: BTreeMap<(String, u32), usize> = BTreeMap::new();
    for (path, source) in &files {
        if !source.contains("fn tag(") {
            continue;
        }
        let tag = tag_of(path, source);
        for code in codes(source) {
            assert!((2..=255).contains(&code), "{tag}-{code:03} out of 2..=255");
            *seen.entry((tag.to_string(), code)).or_default() += 1;
        }
    }

    assert!(seen.len() > 10, "found only {} errors", seen.len());
    for ((tag, code), count) in &seen {
        assert_eq!(*count, 1, "{tag}-{code:03} given {count} times");
    }
}
