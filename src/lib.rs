//! Open work that a person and their assistant share.

mod error;
mod request;
mod root;
mod schedule;
mod store;
mod task;
mod tasks;
mod text;

pub use error::*;
pub use request::{Call, Request, parse, take_text};
pub use root::directory;
pub use tasks::{Moment, Tasks};
pub use text::render;
