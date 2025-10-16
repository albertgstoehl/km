use km::config::Config;
use km::index::Index;
use km::scanner::Scanner;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

pub struct GraphFixture {
    _temp_dir: TempDir,
    #[allow(dead_code)]
    config: Config,
    index: Index,
}

struct NoteData {
    id: String,
    content: String,
}

pub struct GraphFixtureBuilder {
    notes: Vec<NoteData>,
}

impl GraphFixtureBuilder {
    pub fn new() -> Self {
        Self { notes: Vec::new() }
    }

    pub fn with_note(mut self, id: &str, content: &str) -> Self {
        self.notes.push(NoteData {
            id: id.to_string(),
            content: content.to_string(),
        });
        self
    }

    pub fn build(self) -> GraphFixture {
        let temp_dir = TempDir::new().unwrap();
        let notes_path = temp_dir.path().join("notes");
        fs::create_dir_all(&notes_path).unwrap();

        // Write note files
        for note in &self.notes {
            let file_path = notes_path.join(format!("{}.md", note.id));
            fs::write(file_path, &note.content).unwrap();
        }

        let config = Config::new(notes_path.to_str().unwrap()).unwrap();
        config.ensure_directories().unwrap();

        // Build index
        let mut index = Index::init(&config).unwrap();
        let scanner = Scanner::new(&config);
        scanner.rebuild_index(&mut index).unwrap();

        GraphFixture {
            _temp_dir: temp_dir,
            config,
            index,
        }
    }
}

impl GraphFixture {
    pub fn new() -> GraphFixtureBuilder {
        GraphFixtureBuilder::new()
    }

    pub fn index(&self) -> &Index {
        &self.index
    }

    #[allow(dead_code)]
    pub fn notes_path(&self) -> PathBuf {
        self.config.notes_path.clone().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_fixture_creates_notes_with_links() {
        let fixture = GraphFixture::new()
            .with_note("20251013143000", "# Note A\n\nSome content")
            .with_note("20251013143100", "# Note B\n\nLinks to [[20251013143000]]")
            .build();

        let index = fixture.index();

        // Should have 2 notes
        assert_eq!(index.count_notes().unwrap(), 2);

        // Should have 1 link
        let links = index.get_outgoing_links("20251013143100").unwrap();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].0, "20251013143000");
    }
}
