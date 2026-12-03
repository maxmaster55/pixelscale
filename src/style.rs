//! The look: the Glowgrid design system's GTK kit, one pixel design with no themes.
//! https://github.com/maxmaster55/pixel_design_system
//!
//! The kit's files are compiled in (see build.rs). A Glowgrid desktop also places the kit's GTK
//! colour tokens in ~/.config/gtk-4.0/glowgrid-tokens.css; when that file is there and complete,
//! Pixelscale follows it, so the panel matches the desktop it runs on.

use std::collections::BTreeSet;
use std::path::PathBuf;

/// The kit's colour tokens (`@define-color gg_*`), as built in.
pub const TOKENS: &str = include_str!(concat!(env!("OUT_DIR"), "/tokens.css"));
/// The kit's widget stylesheet; it uses the tokens above.
pub const KIT: &str = include_str!(concat!(env!("OUT_DIR"), "/glowgrid.css"));

/// The kit's palette and type scale as Rust constants, for what CSS cannot reach (the tray icon,
/// Pango markup).
#[allow(dead_code)]
pub mod tokens {
    include!(concat!(env!("OUT_DIR"), "/tokens.rs"));
}

/// Where a Glowgrid desktop places the kit's GTK tokens.
pub fn system_tokens_file() -> PathBuf {
    crate::config::config_home().join("gtk-4.0/glowgrid-tokens.css")
}

/// The whole stylesheet: the system's tokens when usable, then the kit.
pub fn stylesheet() -> String {
    let system = std::fs::read_to_string(system_tokens_file()).ok();
    format!("{}\n{}", pick_tokens(system.as_deref()), KIT)
}

/// The system's tokens if they define every colour the kit uses, else the built-in ones: an
/// older or partial file must not leave widgets without a colour.
fn pick_tokens(system: Option<&str>) -> &str {
    match system {
        Some(s) if used_colours(KIT).is_subset(&defined_colours(s)) => s,
        _ => TOKENS,
    }
}

fn defined_colours(css: &str) -> BTreeSet<&str> {
    css.lines()
        .filter_map(|l| l.trim().strip_prefix("@define-color "))
        .filter_map(|rest| rest.split_whitespace().next())
        .collect()
}

fn used_colours(css: &str) -> BTreeSet<&str> {
    css.split('@')
        .skip(1)
        .map(|s| {
            s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .next()
                .unwrap_or("")
        })
        .filter(|name| name.starts_with("gg_"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_tokens_cover_the_kit() {
        let used = used_colours(KIT);
        assert!(used.contains("gg_gold") && used.contains("gg_focus"));
        assert!(used.is_subset(&defined_colours(TOKENS)));
        assert_eq!(pick_tokens(None), TOKENS);
    }

    #[test]
    fn follows_a_complete_system_file_only() {
        let system = TOKENS.replace("#e8b83c", "#e8b83d");
        assert_eq!(pick_tokens(Some(&system)), system);
        let partial: String = TOKENS
            .lines()
            .filter(|l| !l.contains("gg_focus"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(pick_tokens(Some(&partial)), TOKENS);
        assert_eq!(pick_tokens(Some("")), TOKENS);
    }

    #[test]
    fn rust_tokens_match_the_css_tokens() {
        let gold = TOKENS
            .lines()
            .find_map(|l| l.strip_prefix("@define-color gg_gold "))
            .map(|v| v.trim_end_matches(';'));
        assert_eq!(gold, Some(tokens::GOLD));
    }
}
