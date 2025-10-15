use anyhow::Result;
use crate::{config, embeddings, index};

pub fn execute(query: &str, limit: usize, interactive: bool) -> Result<()> {
    let config = config::Config::from_config_file()?;
    config.ensure_directories()?;

    let index_db = index::Index::init(&config)?;

    // Check if embeddings exist
    let embedding_count = index_db.count_embeddings()?;
    if embedding_count == 0 {
        println!("No embeddings found. Run 'km reindex' to generate embeddings.");
        return Ok(());
    }

    println!("Searching {} notes...", embedding_count);

    // Generate query embedding
    let query_embedding = embeddings::generate_embedding(query)?;

    // Search
    let results = index_db.vector_search(&query_embedding, limit)?;

    if results.is_empty() {
        println!("No notes found");
        return Ok(());
    }

    if interactive {
        // Convert to SearchResult format for TUI
        let search_results: Vec<crate::index::SearchResult> = results
            .iter()
            .map(|r| crate::index::SearchResult {
                id: r.note_id.clone(),
                content: r.content.clone(),
                snippet: r.content.lines().take(3).collect::<Vec<_>>().join(" "),
            })
            .collect();

        crate::commands::find::run_interactive(search_results, &index_db)?;
    } else {
        print_results(&results);
    }

    Ok(())
}

fn similarity_to_percentage(similarity: f32) -> u32 {
    // similarity is negative L2 distance (closer = less negative)
    // Convert to 0-100 percentage where 100 = perfect match
    // Use exponential decay: e^(-distance/scale) * 100
    let distance = similarity.abs();
    let scale = 2.0; // Tuning parameter
    (100.0 * (-distance / scale).exp()) as u32
}

fn print_results(results: &[index::VectorSearchResult]) {
    println!("\nFound {} notes:\n", results.len());

    for (i, result) in results.iter().enumerate() {
        let title = extract_title(&result.content);
        let similarity_pct = similarity_to_percentage(result.similarity);

        println!("{}. [{}] {} ({}% match)",
            i + 1,
            result.note_id,
            title,
            similarity_pct
        );
    }
}

fn extract_title(content: &str) -> String {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            return trimmed.trim_start_matches("# ").to_string();
        }
    }
    "Untitled".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_similarity_to_percentage_in_valid_range() {
        // Test with typical negative L2 distances (negated)
        let test_cases = vec![
            -0.1,  // Very close match
            -1.0,  // Close match
            -5.0,  // Medium match
            -10.0, // Distant match
            -20.0, // Very distant match
        ];

        for similarity in test_cases {
            let pct = similarity_to_percentage(similarity);
            assert!(pct <= 100,
                    "Percentage for similarity {} should be ≤100, got {}",
                    similarity, pct);
        }
    }
}
