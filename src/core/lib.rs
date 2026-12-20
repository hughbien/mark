//! Pure application logic. The shell supplies inputs and handles I/O.

#![forbid(unsafe_code)]
#![deny(
    clippy::disallowed_macros,
    clippy::disallowed_methods,
    clippy::disallowed_types
)]

/// The recipient used when the caller omits a name.
pub const DEFAULT_NAME: &str = "World";

/// Build a greeting without a trailing newline.
pub fn greeting(name: &str) -> String {
    format!("Hello {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_the_supplied_name() {
        assert_eq!(greeting("Zoë"), "Hello Zoë!");
    }
}
