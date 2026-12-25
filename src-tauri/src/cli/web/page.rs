//! The page, inside the program (WB-D9): built by `pnpm cli:build` from
//! `src/web/`. Without it the program still compiles, and says what to do.

use std::borrow::Cow;

use rust_embed::RustEmbed;

/// What builds the page and the program.
pub const BUILD_COMMAND: &str = "pnpm cli:build";

#[derive(RustEmbed)]
#[folder = "../dist-web"]
#[allow_missing = true]
struct Page;

/// A file of the page, and its type.
pub fn file(path: &str) -> Option<(&'static str, Cow<'static, [u8]>)> {
    let path = match path.trim_start_matches('/') {
        "" => "index.html",
        path => path,
    };
    let file = Page::get(path)?;
    Some((content_type(path), file.data))
}

/// Whether the program was compiled with its page.
pub fn is_there() -> bool {
    file("/").is_some()
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder that is always there, for the way files are embedded.
    #[derive(RustEmbed)]
    #[folder = "src/cli/web"]
    struct Here;

    #[derive(RustEmbed)]
    #[folder = "../no-such-folder"]
    #[allow_missing = true]
    struct Nowhere;

    /// Without `debug-embed`, this debug build would read the disk and own
    /// what it read.
    #[test]
    fn a_debug_build_holds_its_files() {
        let file = Here::get("page.rs").unwrap();
        assert!(matches!(file.data, Cow::Borrowed(_)));
        assert_eq!(file.data.as_ref(), include_bytes!("page.rs"));
    }

    #[test]
    fn a_page_that_was_never_built_does_not_prevent_compiling() {
        assert_eq!(Nowhere::iter().count(), 0);
        assert!(Nowhere::get("index.html").is_none());
    }

    #[test]
    fn every_file_of_the_page_has_a_type() {
        for path in Page::iter() {
            let (kind, _) = file(&path).unwrap();
            assert_ne!(kind, "application/octet-stream", "{path}");
        }
        assert!(file("/../Cargo.toml").is_none());
    }
}
