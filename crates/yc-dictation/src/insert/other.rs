use yc_core::Result;

use super::{Access, Placement};
use crate::AppKind;

pub fn access() -> Access {
    Access::Unsupported
}

pub fn request_access() {}

pub fn refresh_layout() {}

pub fn front_app() -> Option<AppKind> {
    None
}

pub fn before_cursor() -> Option<char> {
    None
}

/// The window puts the text on the clipboard itself.
#[derive(Default)]
pub struct Inserter;

impl Inserter {
    pub fn insert(&mut self, _: &str) -> Result<Placement> {
        Ok(Placement::Copied)
    }

    pub fn keep(&mut self, _: &str) -> Result<Placement> {
        Ok(Placement::Copied)
    }
}
