//! Wiki-link and citation parser
//!
//! Parses [[target]], [[target|display text]], and [[^citation]] syntax

use std::sync::LazyLock;

use nom::{
    IResult,
    bytes::complete::{tag, take_until, take_while1},
    combinator::{map, opt},
    sequence::{delimited, tuple},
};

use crate::link::{LinkType, WikiLink};

/// Parsed wiki-link structure (before creating WikiLink)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WikiLinkParsed {
    pub target: String,
    pub display_text: Option<String>,
    pub is_citation: bool,
}

#[allow(clippy::expect_used)]
static LINK_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"\[\[(\^)?([^\]\|]+)(?:\|([^\]]+))?\]\]").expect("static regex")
});

#[allow(clippy::expect_used)]
static STRIP_LINK_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"\[\[\^?([^\]\|]+)(?:\|([^\]]+))?\]\]").expect("static regex")
});

/// Parse a single wiki-link: [[target]], [[target|display text]], or [[^citation]]
fn parse_wikilink_inner(input: &str) -> IResult<&str, WikiLinkParsed> {
    // Match optional ^ prefix for citations
    let citation_prefix = opt(tag("^"));

    // Match content that doesn't contain | or ]
    let target_chars = take_while1(|c: char| c != '|' && c != ']' && c != '\n');

    // Match the optional |display_text part
    let display_part = opt(tuple((tag("|"), take_until("]]"))));

    let inner = tuple((citation_prefix, target_chars, display_part));

    let parser = delimited(tag("[["), inner, tag("]]"));

    map(
        parser,
        |(caret, target, display_opt): (Option<&str>, &str, Option<(&str, &str)>)| WikiLinkParsed {
            target: target.trim().to_string(),
            display_text: display_opt.map(|(_, text)| text.trim().to_string()),
            is_citation: caret.is_some(),
        },
    )(input)
}

/// Parse a wiki-link that might appear anywhere in a string
/// Returns (remaining, parsed_link)
pub fn parse_wikilink(input: &str) -> IResult<&str, WikiLinkParsed> {
    parse_wikilink_inner(input)
}

/// Extract all wiki-links and citations from content with line numbers and context
pub fn extract_wikilinks(content: &str) -> Vec<WikiLink> {
    let mut results = Vec::new();

    // Use regex for extraction - captures optional ^ prefix for citations
    // Group 1: optional ^ (citation marker)
    // Group 2: target slug
    // Group 3: optional display text
    for (line_num, line) in content.lines().enumerate() {
        for cap in LINK_RE.captures_iter(line) {
            let is_citation = cap.get(1).is_some();
            let Some(target_match) = cap.get(2) else {
                continue;
            };
            let target = target_match.as_str().trim();
            let display_text = cap.get(3).map(|m| m.as_str().trim().to_string());

            let link_type = if is_citation {
                LinkType::Citation
            } else {
                LinkType::Reference
            };

            let mut link = WikiLink::new(target, line_num as u32 + 1).with_link_type(link_type);

            if let Some(text) = display_text {
                link = link.with_display_text(text);
            }
            link = link.with_context(line.to_string());

            results.push(link);
        }
    }

    results
}

/// Extract only citation links from content
pub fn extract_citations(content: &str) -> Vec<WikiLink> {
    extract_wikilinks(content)
        .into_iter()
        .filter(|l| l.is_citation())
        .collect()
}

/// Extract only wiki-links (not citations) from content
pub fn extract_reference_links_only(content: &str) -> Vec<WikiLink> {
    extract_wikilinks(content)
        .into_iter()
        .filter(|l| l.is_reference())
        .collect()
}

/// Check if a string contains any wiki-links or citations
pub fn has_wikilinks(content: &str) -> bool {
    content.contains("[[") && content.contains("]]")
}

/// Check if a string contains any citations
pub fn has_citations(content: &str) -> bool {
    content.contains("[[^") && content.contains("]]")
}

/// Replace wiki-links and citations with their display text or target
pub fn strip_wikilinks(content: &str) -> String {
    let mut result = content.to_string();
    for cap in STRIP_LINK_RE.captures_iter(content) {
        let Some(full_match) = cap.get(0) else {
            continue;
        };
        let replacement = cap
            .get(2)
            .or_else(|| cap.get(1))
            .map(|m| m.as_str())
            .unwrap_or("");
        result = result.replace(full_match.as_str(), replacement);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_wikilink() {
        let input = "[[my-note]]";
        let (remaining, parsed) = parse_wikilink(input).unwrap();
        assert_eq!(remaining, "");
        assert_eq!(parsed.target, "my-note");
        assert_eq!(parsed.display_text, None);
    }

    #[test]
    fn test_parse_wikilink_with_display() {
        let input = "[[my-note|My Note Title]]";
        let (remaining, parsed) = parse_wikilink(input).unwrap();
        assert_eq!(remaining, "");
        assert_eq!(parsed.target, "my-note");
        assert_eq!(parsed.display_text, Some("My Note Title".to_string()));
    }

    #[test]
    fn test_parse_wikilink_with_spaces() {
        let input = "[[ note with spaces ]]";
        let (remaining, parsed) = parse_wikilink(input).unwrap();
        assert_eq!(remaining, "");
        assert_eq!(parsed.target, "note with spaces");
    }

    #[test]
    fn test_extract_multiple_wikilinks() {
        let content = "This has [[link1]] and also [[link2|Display Text]] in it.";
        let links = extract_wikilinks(content);

        assert_eq!(links.len(), 2);
        assert_eq!(links[0].target_slug.as_str(), "link1");
        assert_eq!(links[0].display_text, None);
        assert_eq!(links[1].target_slug.as_str(), "link2");
        assert_eq!(links[1].display_text, Some("Display Text".to_string()));
    }

    #[test]
    fn test_extract_wikilinks_multiline() {
        let content = "Line 1 with [[first-link]]\nLine 2\nLine 3 with [[second-link]]";
        let links = extract_wikilinks(content);

        assert_eq!(links.len(), 2);
        assert_eq!(links[0].line_number, 1);
        assert_eq!(links[1].line_number, 3);
    }

    #[test]
    fn test_has_wikilinks() {
        assert!(has_wikilinks("Text with [[link]] here"));
        assert!(!has_wikilinks("No links here"));
        assert!(!has_wikilinks("Partial [[ bracket"));
    }

    #[test]
    fn test_strip_wikilinks() {
        assert_eq!(
            strip_wikilinks("Check [[my-note]] for details"),
            "Check my-note for details"
        );
        assert_eq!(
            strip_wikilinks("See [[target|displayed]] text"),
            "See displayed text"
        );
    }

    #[test]
    fn test_empty_content() {
        let links = extract_wikilinks("");
        assert!(links.is_empty());
    }

    #[test]
    fn test_no_links() {
        let links = extract_wikilinks("Just plain text without any links.");
        assert!(links.is_empty());
    }

    #[test]
    fn test_parse_citation() {
        let input = "[[^source-paper]]";
        let (remaining, parsed) = parse_wikilink(input).unwrap();
        assert_eq!(remaining, "");
        assert_eq!(parsed.target, "source-paper");
        assert!(parsed.is_citation);
    }

    #[test]
    fn test_parse_citation_with_display() {
        let input = "[[^source-paper|Vaswani et al.]]";
        let (remaining, parsed) = parse_wikilink(input).unwrap();
        assert_eq!(remaining, "");
        assert_eq!(parsed.target, "source-paper");
        assert_eq!(parsed.display_text, Some("Vaswani et al.".to_string()));
        assert!(parsed.is_citation);
    }

    #[test]
    fn test_extract_mixed_links_and_citations() {
        let content = "This [[wiki-link]] and this [[^citation]] are different.";
        let links = extract_wikilinks(content);

        assert_eq!(links.len(), 2);
        assert!(links[0].is_reference());
        assert_eq!(links[0].target_slug.as_str(), "wiki-link");
        assert!(links[1].is_citation());
        assert_eq!(links[1].target_slug.as_str(), "citation");
    }

    #[test]
    fn test_extract_citations_only() {
        let content = "Has [[wiki]] and [[^cite1]] and [[^cite2]] links.";
        let citations = extract_citations(content);

        assert_eq!(citations.len(), 2);
        assert!(citations.iter().all(|l| l.is_citation()));
    }

    #[test]
    fn test_extract_reference_links_only() {
        let content = "Has [[wiki1]] and [[^cite]] and [[wiki2]] links.";
        let wiki_links = extract_reference_links_only(content);

        assert_eq!(wiki_links.len(), 2);
        assert!(wiki_links.iter().all(|l| l.is_reference()));
    }

    #[test]
    fn test_has_citations() {
        assert!(has_citations("Text with [[^citation]] here"));
        assert!(!has_citations("Text with [[wiki-link]] here"));
        assert!(!has_citations("No links here"));
    }

    #[test]
    fn test_strip_wikilinks_with_citations() {
        assert_eq!(
            strip_wikilinks("Check [[^source]] for details"),
            "Check source for details"
        );
        assert_eq!(
            strip_wikilinks("See [[^target|displayed]] text"),
            "See displayed text"
        );
    }
}
