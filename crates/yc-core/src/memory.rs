//! What the assistant knows about the person who asks.

/// Goes to the model beside a question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Memo {
    pub notes: Vec<String>,
    /// The question asked to remember or to forget something; whether that changed the memory.
    pub asked: Option<bool>,
}

impl Memo {
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty() && self.asked.is_none()
    }
}
