//! Community and project links (shown in Help ▸, the About dialog, the start screen and the
//! header's Discord button).

pub const APP_NAME: &str = "SnipeFX";
pub const DISCORD: &str = "https://discord.gg/vs3eh5YhX";
/// The Snipe support forums (General Discussion board; SnipeFX has no dedicated board yet).
pub const FORUM: &str = "https://snipesearch.proboards.com/board/1/general-discussion";
pub const WEBSITE: &str = "https://github.com/steve12345585/snipefx";
pub const APP_PAGE: &str = "https://github.com/steve12345585/snipefx";
pub const GITHUB: &str = "https://github.com/steve12345585/snipefx";
pub const ISSUES: &str = "https://github.com/steve12345585/snipefx/issues";

/// Sibling apps of the Snipe family: (name, what it is, GitHub repo, app page).
pub const SIBLINGS: &[(&str, &str)] = &[
    ("PhotoCraft", "photocraft"),
    ("VectorCraft", "vectorcraft"),
    ("FilmCraft", "filmcraft"),
    ("LightCraft", "lightcraft"),
    ("PdfCraft", "pdfcraft"),
    ("DesignCraft", "designcraft"),
];

pub fn github_of(slug: &str) -> String {
    format!("https://github.com/storytold/{slug}")
}
pub fn page_of(slug: &str) -> String {
    format!("https://snipebrowser.com")
}
