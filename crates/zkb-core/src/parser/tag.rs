//! Tag parser for #hashtag extraction

use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

#[allow(clippy::expect_used)]
static EXTRACT_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[\s\(])#([a-zA-Z][a-zA-Z0-9_-]*)").expect("static regex"));

#[allow(clippy::expect_used)]
static STRIP_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[\s])#[a-zA-Z][a-zA-Z0-9_-]*").expect("static regex"));

#[allow(clippy::expect_used)]
static VALID_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z][a-zA-Z0-9_-]*$").expect("static regex"));

/// Extract all #tags from content
///
/// Tags must:
/// - Start with # followed by a letter
/// - Contain only alphanumeric characters, hyphens, and underscores
/// - Be preceded by whitespace or start of line
pub fn extract_tags(content: &str) -> Vec<String> {
    let mut tags: HashSet<String> = HashSet::new();

    for cap in EXTRACT_TAG_RE.captures_iter(content) {
        if let Some(tag_match) = cap.get(1) {
            tags.insert(tag_match.as_str().to_lowercase());
        }
    }

    let mut result: Vec<String> = tags.into_iter().collect();
    result.sort();
    result
}

/// Rewrite complete inline tags using the same boundaries as extraction.
/// Return `None` for notes that only carry the tag in their metadata.
pub fn rename_inline_tag(content: &str, old: &str, new: &str) -> Option<String> {
    let mut result = String::new();
    let mut start = 0;
    for tag in EXTRACT_TAG_RE
        .captures_iter(content)
        .filter_map(|cap| cap.get(1))
    {
        if tag.as_str().eq_ignore_ascii_case(old) {
            result.push_str(&content[start..tag.start()]);
            result.push_str(new);
            start = tag.end();
        }
    }
    if start == 0 {
        return None;
    }
    result.push_str(&content[start..]);
    Some(result)
}

/// Check if content contains a specific tag
pub fn has_tag(content: &str, tag: &str) -> bool {
    let normalized = tag.trim().to_lowercase();
    let normalized = normalized.strip_prefix('#').unwrap_or(&normalized);

    extract_tags(content).contains(&normalized.to_string())
}

/// Strip all tags from content
pub fn strip_tags(content: &str) -> String {
    STRIP_TAG_RE.replace_all(content, " ").trim().to_string()
}

/// Validate a tag name
pub fn is_valid_tag(tag: &str) -> bool {
    let tag = tag.strip_prefix('#').unwrap_or(tag);
    VALID_TAG_RE.is_match(tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_simple_tags() {
        let content = "This is about #rust and #programming";
        let tags = extract_tags(content);

        assert_eq!(tags.len(), 2);
        assert!(tags.contains(&"rust".to_string()));
        assert!(tags.contains(&"programming".to_string()));
    }

    #[test]
    fn test_extract_tags_normalized() {
        let content = "#Rust #RUST #rust";
        let tags = extract_tags(content);

        // Should deduplicate to single "rust"
        assert_eq!(tags.len(), 1);
        assert!(tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_extract_tags_with_special_chars() {
        let content = "#valid-tag #also_valid #tag123";
        let tags = extract_tags(content);

        assert_eq!(tags.len(), 3);
        assert!(tags.contains(&"valid-tag".to_string()));
        assert!(tags.contains(&"also_valid".to_string()));
        assert!(tags.contains(&"tag123".to_string()));
    }

    #[test]
    fn test_ignore_invalid_tags() {
        let content = "#valid but #123invalid and not#attached";
        let tags = extract_tags(content);

        assert_eq!(tags.len(), 1);
        assert!(tags.contains(&"valid".to_string()));
    }

    #[test]
    fn test_tags_in_parentheses() {
        let content = "Some text (#tag1) and more (#tag2)";
        let tags = extract_tags(content);

        assert_eq!(tags.len(), 2);
    }

    #[test]
    fn test_has_tag() {
        let content = "Post about #rust programming";
        assert!(has_tag(content, "rust"));
        assert!(has_tag(content, "#rust"));
        assert!(has_tag(content, "RUST"));
        assert!(!has_tag(content, "python"));
    }

    #[test]
    fn test_strip_tags() {
        let content = "Hello #world this is #rust code";
        let stripped = strip_tags(content);
        assert!(!stripped.contains('#'));
    }

    #[test]
    fn test_is_valid_tag() {
        assert!(is_valid_tag("rust"));
        assert!(is_valid_tag("#rust"));
        assert!(is_valid_tag("my-tag"));
        assert!(is_valid_tag("tag_123"));

        assert!(!is_valid_tag("123tag"));
        assert!(!is_valid_tag("tag with space"));
        assert!(!is_valid_tag(""));
        assert!(!is_valid_tag("#"));
    }

    #[test]
    fn test_empty_content() {
        let tags = extract_tags("");
        assert!(tags.is_empty());
    }

    #[test]
    fn test_no_tags() {
        let tags = extract_tags("Just plain text without any hashtags");
        assert!(tags.is_empty());
    }

    #[test]
    fn test_tag_at_line_start() {
        let content = "#starttag at the beginning";
        let tags = extract_tags(content);
        assert!(tags.contains(&"starttag".to_string()));
    }
}
