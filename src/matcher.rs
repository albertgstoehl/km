use anyhow::Result;
use crate::index::Index;

/// Fuzzy note matching with three strategies:
/// 1. Exact ID match
/// 2. Prefix match (shortest unambiguous prefix)
/// 3. Full-text search fallback
pub fn find_note(index: &Index, query: &str) -> Result<String> {
    // Strategy 1: Exact match
    if let Some(_) = index.get_note(query)? {
        return Ok(query.to_string());
    }

    // Strategy 2: Prefix match
    let prefix_matches = index.find_by_prefix(query)?;
    if prefix_matches.len() == 1 {
        return Ok(prefix_matches[0].clone());
    } else if prefix_matches.len() > 1 {
        anyhow::bail!(
            "Ambiguous prefix '{}': matches {} notes ({}...)",
            query,
            prefix_matches.len(),
            prefix_matches[..2.min(prefix_matches.len())].join(", ")
        );
    }

    // Strategy 3: Content search
    let search_results = index.search(query)?;
    if search_results.len() == 1 {
        return Ok(search_results[0].id.clone());
    } else if search_results.len() > 1 {
        anyhow::bail!(
            "Ambiguous search '{}': matches {} notes ({}...)",
            query,
            search_results.len(),
            search_results.iter()
                .take(2)
                .map(|r| r.id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    anyhow::bail!("No note found matching '{}'", query)
}
