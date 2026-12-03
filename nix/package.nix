{
  lib,
  rustPlatform,
  pkg-config,
  wrapGAppsHook4,
  gtk4,
  gtk4-layer-shell,
  glowgrid, # the Glowgrid design system (flake input pixel_design_system)
}:

rustPlatform.buildRustPackage {
  pname = "pixelscale";
  version = (lib.importTOML ../Cargo.toml).package.version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../build.rs
      ../src
      ../data
    ];
  };

  cargoLock.lockFile = ../Cargo.lock;

  # build.rs compiles the kit in from here instead of vendor/glowgrid
  env.GLOWGRID_DIR = "${glowgrid}";

  nativeBuildInputs = [ pkg-config wrapGAppsHook4 ];
  buildInputs = [ gtk4 gtk4-layer-shell ];

  # The fonts are the system's: a Glowgrid desktop installs the design system's fonts/ and
  # 50-glowgrid.conf (see the README).
  postInstall = ''
    install -Dm644 data/io.github.maxmaster55.Pixelscale.desktop -t $out/share/applications
    install -Dm644 data/io.github.maxmaster55.Pixelscale.svg -t $out/share/icons/hicolor/scalable/apps
  '';

  meta = {
    description = "A Tailscale panel in the Glowgrid pixel style";
    homepage = "https://github.com/maxmaster55/pixelscale";
    license = lib.licenses.gpl3Plus;
    mainProgram = "pixelscale";
    platforms = lib.platforms.linux;
  };
}
