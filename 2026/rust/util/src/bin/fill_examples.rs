//! Fills a day's example tests from its puzzle page.
//!
//! The pages do not mark examples, so this relies on two habits of theirs: the
//! first preformatted block is the example input, and the last emphasised code
//! in each part is that part's expected answer. Check the result. Only untouched
//! template placeholders are replaced, so edits by hand are never overwritten.
//!
//! Part 2 reuses the part 1 input. A puzzle that gives part 2 its own example
//! needs that one pasted in by hand.

use scraper::{ElementRef, Html, Selector};
use std::{fs, path::Path};

const INPUT_PLACEHOLDER: &str = r###"const EXAMPLE: &str = r#""#;"###;

fn answer_placeholder(part: usize) -> String {
    format!("generate_test!(EXAMPLE, {part}, 0);")
}

struct Examples {
    input: Option<String>,
    /// One entry per part visible on the page.
    answers: Vec<Option<String>>,
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("valid selector")
}

fn text(element: ElementRef) -> String {
    element.text().collect()
}

fn parse_page(page: &str) -> Examples {
    let document = Html::parse_document(page);
    let articles: Vec<_> = document.select(&selector("article")).collect();

    let input = articles.first().and_then(|article| {
        let block = article.select(&selector("pre")).next()?;
        Some(text(block).trim_end_matches('\n').to_string())
    });

    // Emphasis counts only when it covers the whole code span, in either order.
    // This skips highlights inside longer expressions and example blocks.
    let emphasised = selector("code > em, em > code");
    let answers = articles
        .iter()
        .map(|article| {
            article
                .select(&emphasised)
                .filter(|inner| {
                    let outer = inner.parent().and_then(ElementRef::wrap);
                    outer.is_some_and(|outer| text(outer) == text(*inner))
                })
                .last()
                .map(text)
        })
        .collect();

    Examples { input, answers }
}

/// Returns the updated source and a note for each placeholder left in place.
fn fill(source: &str, examples: &Examples) -> (String, Vec<String>) {
    let mut source = source.to_string();
    let mut notes = Vec::new();

    if source.contains(INPUT_PLACEHOLDER) {
        match &examples.input {
            Some(input) => {
                // A raw string needs more hashes than any quote in its body.
                let mut hashes = "#".to_string();
                while input.contains(&format!("\"{hashes}")) {
                    hashes.push('#');
                }
                let literal = format!("const EXAMPLE: &str = r{hashes}\"{input}\"{hashes};");
                source = source.replace(INPUT_PLACEHOLDER, &literal);
            }
            None => notes.push("no example input found".to_string()),
        }
    }

    for part in 1..=2 {
        let placeholder = answer_placeholder(part);
        if !source.contains(&placeholder) {
            continue;
        }
        match examples.answers.get(part - 1) {
            // The template's output type is numeric. Anything else is the
            // solver's call.
            Some(Some(answer)) if answer.parse::<i128>().is_ok() => {
                let filled = format!("generate_test!(EXAMPLE, {part}, {answer});");
                source = source.replace(&placeholder, &filled);
            }
            Some(Some(answer)) => {
                notes.push(format!(
                    "part {part} answer is not a number, add it: {answer}"
                ));
            }
            Some(None) => notes.push(format!("no part {part} answer found")),
            None => notes.push(format!(
                "part {part} is not visible yet, run again after solving part {}",
                part - 1
            )),
        }
    }

    (source, notes)
}

fn main() {
    let day: u32 = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .expect("Usage: fill_examples DAY");

    let root = Path::new(env!("CARGO_WORKSPACE_DIR")).join(util::YEAR.to_string());
    let path = root.join(format!("rust/day{day:02}/src/lib.rs"));
    let source = fs::read_to_string(&path).expect("Day is not scaffolded");

    let complete = !source.contains(INPUT_PLACEHOLDER)
        && (1..=2).all(|part| !source.contains(&answer_placeholder(part)));
    if complete {
        return;
    }

    let url = format!("https://adventofcode.com/{}/day/{day}", util::YEAR);
    let mut request = ureq::agent().get(&url);
    // Without the session cookie the page only ever shows part 1.
    if let Ok(cookie) = fs::read_to_string(root.join("cookie")) {
        request = request.header("Cookie", &format!("session={}", cookie.trim()));
    }
    let page = request
        .call()
        .and_then(|mut response| response.body_mut().read_to_string())
        .expect("Could not fetch the puzzle page");

    let (updated, notes) = fill(&source, &parse_page(&page));
    if updated != source {
        fs::write(&path, updated).expect("Could not write the tests");
        println!("Filled examples in {}", path.display());
    }
    for note in notes {
        println!("day{day:02}: {note}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = r####"
    const EXAMPLE: &str = r#""#;

    generate_test!(EXAMPLE, 1, 0);

    generate_test!(EXAMPLE, 2, 0);
"####;

    const PART1: &str = "<article><pre><code> 1 <em>2</em>\n\"# \n</code></pre>\
        <p><code><em>7</em></code> then <code>a <em>+</em> b</code> \
        giving <em><code>42</code></em>.</p></article>";

    #[test]
    fn fills_what_part_one_shows() {
        let (source, notes) = fill(TEMPLATE, &parse_page(PART1));

        assert!(source.contains("r##\" 1 2\n\"# \"##;"), "{source}");
        assert!(source.contains("generate_test!(EXAMPLE, 1, 42);"));
        assert!(source.contains(&answer_placeholder(2)));
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn adds_part_two_without_touching_edits() {
        let (first, _) = fill(TEMPLATE, &parse_page(PART1));
        let edited = first.replace("1, 42)", "1, 43)");
        let page = format!("{PART1}<article><code><em>99</em></code></article>");

        let (second, notes) = fill(&edited, &parse_page(&page));

        assert_eq!(second, edited.replace("2, 0)", "2, 99)"));
        assert!(notes.is_empty());
    }
}
