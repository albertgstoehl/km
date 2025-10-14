use anyhow::Result;
use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};
use std::sync::{Mutex, Arc};

static EMBEDDING_MODEL: Mutex<Option<Arc<TextEmbedding>>> = Mutex::new(None);

/// Initialize the embedding model (lazy, cached)
fn get_model() -> Result<Arc<TextEmbedding>> {
    let mut model_guard = EMBEDDING_MODEL.lock().unwrap();

    if let Some(ref model) = *model_guard {
        return Ok(Arc::clone(model));
    }

    println!("Loading embedding model (first run may download ~23MB)...");

    let model = TextEmbedding::try_new(
        InitOptions::new(EmbeddingModel::AllMiniLML6V2)
            .with_show_download_progress(true)
    )?;

    println!("Model loaded successfully");
    let model_arc = Arc::new(model);
    *model_guard = Some(Arc::clone(&model_arc));
    Ok(model_arc)
}

/// Generate embedding for a single text
pub fn generate_embedding(text: &str) -> Result<Vec<f32>> {
    let model = get_model()?;

    let embeddings = model.embed(vec![text], None)?;

    if embeddings.is_empty() {
        anyhow::bail!("Failed to generate embedding");
    }

    Ok(embeddings[0].clone())
}

/// Generate embeddings for multiple texts (batched for efficiency)
pub fn generate_embeddings_batch(texts: Vec<&str>) -> Result<Vec<Vec<f32>>> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }

    let model = get_model()?;
    let embeddings = model.embed(texts, None)?;

    Ok(embeddings)
}

/// Cosine similarity between two vectors
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if magnitude_a == 0.0 || magnitude_b == 0.0 {
        return 0.0;
    }

    dot_product / (magnitude_a * magnitude_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_embedding() {
        let embedding = generate_embedding("test text").unwrap();
        assert_eq!(embedding.len(), 384);
        assert!(embedding.iter().all(|&x| x.is_finite()));
    }

    #[test]
    fn test_cosine_similarity() {
        let vec1 = vec![1.0, 0.0, 0.0];
        let vec2 = vec![1.0, 0.0, 0.0];
        let vec3 = vec![0.0, 1.0, 0.0];

        let sim1 = cosine_similarity(&vec1, &vec2);
        let sim2 = cosine_similarity(&vec1, &vec3);

        assert!((sim1 - 1.0).abs() < 0.001);
        assert!((sim2 - 0.0).abs() < 0.001);
    }
}
