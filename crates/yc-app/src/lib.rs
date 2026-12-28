//! Everything behind the YadaCall window: the [`api::Backend`] over the engine, the calendar and call
//! [`integrations`], permissions and paths. It knows nothing about the UI toolkit.

pub mod adapters;
pub mod api;
pub mod backend;
pub mod bookmark_screenshot;
pub mod demo;
pub mod dictation;
pub mod integrations;
pub mod messages;
mod own_tasks;
pub mod paths;
pub mod permissions;
