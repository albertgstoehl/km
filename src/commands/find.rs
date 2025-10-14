use anyhow::Result;
use crate::{config, index, scanner};

pub fn execute(query: &str) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    // Check if index needs rebuilding (lazy indexing)
    if index.count_notes()? == 0 {
        println!("Building index...");
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    let results = index.search(query)?;

    if results.is_empty() {
        println!("No notes found matching '{}'", query);
        return Ok(());
    }

    println!("Found {} notes:\n", results.len());

    for (i, result) in results.iter().enumerate() {
        // Extract clean title (first # heading)
        let title = extract_title(&result.content);

        // Clean snippet (remove markdown formatting)
        let clean_snippet = clean_markdown_snippet(&result.snippet);

        println!("{}. [{}] {}", i + 1, result.id, title);
        println!("   {}...\n", clean_snippet);
    }

    Ok(())
}

fn extract_title(content: &str) -> String {
    // Find first # heading
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            return trimmed.trim_start_matches("# ").to_string();
        }
    }
    "Untitled".to_string()
}

fn clean_markdown_snippet(snippet: &str) -> String {
    // Remove markdown formatting: **, __, #, etc.
    let mut cleaned = snippet.to_string();

    // Remove bold
    cleaned = cleaned.replace("**", "");

    // Remove italic
    cleaned = cleaned.replace("__", "");
    cleaned = cleaned.replace("_", "");

    // Remove headings
    cleaned = cleaned.replace("# ", "");
    cleaned = cleaned.replace("## ", "");
    cleaned = cleaned.replace("### ", "");

    // Collapse multiple spaces
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    let result = words.join(" ");

    // Truncate if too long
    if result.len() > 80 {
        format!("{}...", &result[..77])
    } else {
        result
    }
}
