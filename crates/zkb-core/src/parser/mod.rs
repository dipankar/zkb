//! Content parsers for wiki-links, tags, and frontmatter

pub mod frontmatter;
pub mod tag;
pub mod wikilink;

pub use frontmatter::{extract_frontmatter, Frontmatter};
pub use tag::extract_tags;
pub use wikilink::{extract_wikilinks, WikiLinkParsed};
