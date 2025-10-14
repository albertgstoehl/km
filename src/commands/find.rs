use anyhow::Result;
use crate::{config, index, scanner};

pub fn execute(query: Option<&str>, orphaned: bool, top_level: bool, starter: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let mut index = index::Index::init(&config)?;

    // Check if index needs rebuilding (lazy indexing)
    if index.count_notes()? == 0 {
        println!("Building index...");
        let scanner = scanner::Scanner::new(&config);
        scanner.rebuild_index(&mut index)?;
    }

    // Handle structure queries
    if orphaned {
        let notes = index.find_orphaned()?;
        display_structure_results("orphaned notes", &notes);
        return Ok(());
    } else if top_level {
        let notes = index.find_top_level()?;
        display_structure_results("top-level notes", &notes);
        return Ok(());
    } else if starter {
        let notes = index.find_starter()?;
        display_structure_results("starter notes", &notes);
        return Ok(());
    }

    // Handle search query
    let query = match query {
        Some(q) => q,
        None => {
            anyhow::bail!("Provide a search query or use --orphaned, --top-level, or --starter");
        }
    };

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

fn display_structure_results(category: &str, notes: &[(String, String)]) {
    if notes.is_empty() {
        println!("No {} found", category);
        return;
    }

    println!("Found {} {}:\n", notes.len(), category);

    for (i, (id, content)) in notes.iter().enumerate() {
        let title = extract_title(content);
        println!("{}. [{}] {}", i + 1, id, title);
    }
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
