{
  description = "Pixelscale: a Tailscale panel in the Glowgrid pixel style";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    # The Glowgrid design system: its GTK kit (colour tokens and stylesheet) is compiled into
    # Pixelscale. A system config that has this input too can make it follow its own:
    #   pixelscale.inputs.pixel_design_system.follows = "pixel_design_system";
    pixel_design_system = {
      url = "github:maxmaster55/pixel_design_system/noita";
      flake = false;
    };
  };

  outputs = { self, nixpkgs, pixel_design_system }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAll (pkgs: rec {
        pixelscale = pkgs.callPackage ./nix/package.nix { glowgrid = pixel_design_system; };
        default = pixelscale;
      });

      # `nix develop`, then `cargo run` (builds with the pinned copy in vendor/glowgrid).
      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [ cargo rustc clippy rustfmt pkg-config ];
          buildInputs = with pkgs; [ gtk4 gtk4-layer-shell ];
        };
      });
    };
}
