//! Stage the Glowgrid kit files that get compiled into Pixelscale.
//!
//! The kit comes from the design system: `GLOWGRID_DIR` (the Nix build points it at the
//! `pixel_design_system` flake input) or else the pinned copy in `vendor/glowgrid`
//! (refreshed with tools/vendor-glowgrid.sh). Both have the design system's own layout.

use std::path::{Path, PathBuf};
use std::{env, fs};

const FILES: [&str; 3] = [
    "kit/gtk4/tokens.css",
    "kit/gtk4/glowgrid.css",
    "kit/rust/tokens.rs",
];

fn main() {
    println!("cargo:rerun-if-env-changed=GLOWGRID_DIR");
    let kit = env::var_os("GLOWGRID_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new("vendor/glowgrid").to_path_buf());
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));

    for rel in FILES {
        let src = kit.join(rel);
        println!("cargo:rerun-if-changed={}", src.display());
        let text = fs::read_to_string(&src)
            .unwrap_or_else(|e| panic!("Glowgrid kit file {}: {e}", src.display()));
        let name = Path::new(rel).file_name().expect("file name");
        // tokens.rs is written as a module file; its inner attributes and `//!` docs are not
        // allowed where it is include!d, so they are dropped (src/style.rs allows dead code).
        let text = if rel.ends_with(".rs") {
            text.lines()
                .filter(|l| !l.starts_with("#![") && !l.starts_with("//!"))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            text
        };
        fs::write(out.join(name), text).expect("write to OUT_DIR");
    }
}
