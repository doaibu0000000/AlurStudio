//! Pure-Rust core domain models, theme tokens, and layout constants for AlurStudio.

pub mod account;
pub mod editor;
pub mod header;
pub mod nav;
pub mod theme;

/// Display name of the desktop video editor application.
pub const APP_NAME: &str = "AlurStudio";

/// Reverse-DNS application identifier used for desktop integration and persistence.
pub const APP_ID: &str = "com.doaibu.alurstudio";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_identity_is_alurstudio() {
        assert_eq!(APP_NAME, "AlurStudio");
        assert_eq!(APP_ID, "com.doaibu.alurstudio");
    }
}
