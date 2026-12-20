//! Pure rendering and preview selection. The shell supplies paths, file contents, and time.

#![forbid(unsafe_code)]
#![deny(
    clippy::disallowed_macros,
    clippy::disallowed_methods,
    clippy::disallowed_types
)]

mod markdown;
mod preview;
mod template;

pub use markdown::{Document, render_markdown};
pub use preview::{Metadata, Preview, Previews};
pub use template::{DEFAULT_TEMPLATE, render_export, render_page};
