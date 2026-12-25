//! The look: the Glowgrid design system's GTK kit, one pixel design with no themes.
//! https://github.com/maxmaster55/pixel_design_system
//!
//! The kit's files are compiled in (see build.rs). A Glowgrid desktop also places the kit's GTK
//! colour tokens in ~/.config/gtk-4.0/glowgrid-tokens.css; when that file is there and complete,
//! Pixelscale follows it, so the panel matches the desktop it runs on.

use crate::config::Fonts;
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

/// The whole stylesheet: the system's tokens when usable, the kit, then the configured fonts.
pub fn stylesheet(fonts: &Fonts) -> String {
    let system = std::fs::read_to_string(system_tokens_file()).ok();
    format!(
        "{}\n{}\n{}",
        pick_tokens(system.as_deref()),
        KIT,
        font_css(fonts)
    )
}

/// Rules that replace the kit's pixel faces with the configured fonts. The kit's sizes are
/// multiples of each pixel face's grid (8 px labels, 20 px body), which are too small or too
/// large in an outline font, so sizes change with the face. The kit also fakes bold with a 1 px
/// text shadow, because its faces have one weight; outline fonts get a real weight instead.
fn font_css(fonts: &Fonts) -> String {
    let mut css = String::new();
    if !fonts.ui.trim().is_empty() {
        let ui = css_string(fonts.ui.trim());
        css += &format!(
            "window.glowgrid, tooltip {{ font-family: {ui}, sans-serif; font-size: 14px; }}\n\
             .state, .message .big {{ font-family: {ui}, sans-serif; font-size: 20px; font-weight: 600; text-shadow: none; }}\n\
             .name {{ font-weight: 600; text-shadow: none; }}\n\
             .dropzone .big {{ font-family: {ui}, sans-serif; font-size: 14px; font-weight: 600; text-shadow: none; }}\n\
             button.text {{ font-family: {ui}, sans-serif; font-size: 13px; }}\n\
             button.text.primary {{ font-weight: 600; text-shadow: none; }}\n\
             button.tab, .group, .tag, .pill {{ font-family: {ui}, sans-serif; font-size: 11px; letter-spacing: 0; }}\n"
        );
    }
    if !fonts.mono.trim().is_empty() {
        let mono = css_string(fonts.mono.trim());
        css += &format!(
            ".sub, .count, .addr, .meta, .foot {{ font-family: {mono}, monospace; font-size: 13px; }}\n"
        );
    }
    css
}

/// A quoted CSS string. Font names come from the settings file and must not end the string early.
fn css_string(s: &str) -> String {
    let safe: String = s
        .chars()
        .filter(|c| !c.is_control())
        .flat_map(|c| match c {
            '"' | '\\' => vec!['\\', c],
            _ => vec![c],
        })
        .collect();
    format!("\"{safe}\"")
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
        let system = TOKENS.replace("#e8b83c", "#d9a93a");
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
    fn fonts_replace_the_pixel_faces_only_when_set() {
        assert_eq!(font_css(&Fonts::default()), "");
        let ui_only = font_css(&Fonts {
            ui: "Lexend".into(),
            mono: " ".into(),
        });
        assert!(ui_only.contains("\"Lexend\", sans-serif"));
        assert!(!ui_only.contains(".addr"));
        // every class the kit gives a face of its own is covered when both are set
        let both = font_css(&Fonts {
            ui: "Lexend".into(),
            mono: "JetBrains Mono".into(),
        });
        for line in KIT
            .lines()
            .filter(|l| l.contains("font-family") && l.starts_with(['.', 'b']))
        {
            let selector = line.split('{').next().unwrap().trim();
            assert!(both.contains(selector), "no font rule for {selector}");
        }
    }

    #[test]
    fn font_names_are_escaped() {
        assert_eq!(css_string("a\"b\\c\n"), "\"a\\\"b\\\\c\"");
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
