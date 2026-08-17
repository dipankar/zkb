//! Human-readable output formatting

use console::Style;

pub struct HumanOutput;

impl HumanOutput {
    /// Format a note for display
    pub fn note_header(title: &str, slug: &str) {
        let title_style = Style::new().bold();
        let slug_style = Style::new().dim();

        println!("{}", title_style.apply_to(title));
        println!("{}", slug_style.apply_to(format!("/{}", slug)));
        println!();
    }

    /// Format tags
    pub fn tags(tags: &[String]) {
        if tags.is_empty() {
            return;
        }

        let tag_style = Style::new().cyan();
        let formatted: Vec<String> = tags.iter().map(|t| format!("#{}", t)).collect();
        println!("{}", tag_style.apply_to(formatted.join(" ")));
    }

    /// Format a table row
    pub fn table_row(columns: &[(&str, usize)]) {
        let row: Vec<String> = columns
            .iter()
            .map(|(text, width)| format!("{:width$}", text, width = width))
            .collect();
        println!("{}", row.join("  "));
    }

    /// Print a divider
    pub fn divider() {
        println!("{}", "-".repeat(60));
    }

    /// Print stats
    pub fn stat(label: &str, value: impl std::fmt::Display) {
        let label_style = Style::new().dim();
        println!("{}: {}", label_style.apply_to(label), value);
    }
}
