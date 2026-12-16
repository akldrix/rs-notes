pub type NoteId = u64;

#[derive(Debug, Clone)]
pub struct Note {
    pub id: NoteId,
    pub title: String,
    pub content: String,
}
