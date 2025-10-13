use km::types::{NoteId, NoteIdExt, generate_timestamp_id};
use chrono::NaiveDateTime;

#[test]
fn test_generate_timestamp_id() {
    let id = generate_timestamp_id();

    // Should be 14 digits
    assert_eq!(id.len(), 14);

    // Should be parseable as YYYYMMDDHHmmss
    let parsed = NaiveDateTime::parse_from_str(&id, "%Y%m%d%H%M%S");
    assert!(parsed.is_ok());
}

#[test]
fn test_note_id_to_filename() {
    let id = NoteId::from("20251013143022");
    assert_eq!(id.to_filename(), "20251013143022.md");
}

#[test]
fn test_note_id_from_filename() {
    let id = NoteId::from_filename("20251013143022.md").unwrap();
    assert_eq!(id.as_str(), "20251013143022");

    let invalid = NoteId::from_filename("invalid.md");
    assert!(invalid.is_none());
}
