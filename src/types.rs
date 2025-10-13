use chrono::Local;

pub type NoteId = String;

pub fn generate_timestamp_id() -> NoteId {
    Local::now().format("%Y%m%d%H%M%S").to_string()
}

pub trait NoteIdExt {
    fn to_filename(&self) -> String;
    fn from_filename(filename: &str) -> Option<String>;
}

impl NoteIdExt for NoteId {
    fn to_filename(&self) -> String {
        format!("{}.md", self)
    }

    fn from_filename(filename: &str) -> Option<String> {
        if filename.ends_with(".md") && filename.len() == 17 {
            let id = &filename[..14];
            if id.chars().all(|c| c.is_numeric()) {
                return Some(id.to_string());
            }
        }
        None
    }
}
