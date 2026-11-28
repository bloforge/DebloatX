{
  description = "debloatx: turn off Windows telemetry, ads, and bundled apps, with undo";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        # The tweaks only do anything on Windows. Everywhere else, this build checks the parts
        # that don't touch the system: the catalog, the undo journal, the .reg writer, and the
        # tests. `cargo test` runs as part of the build, so a failing test fails the build.
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "debloatx";
          version = "0.1.1";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          meta = {
            description = "Turn off Windows telemetry, ads, and bundled apps, with undo";
            homepage = "https://github.com/bloforge/debloatx";
            license = pkgs.lib.licenses.gpl3Plus;
            mainProgram = "debloatx";
            platforms = pkgs.lib.platforms.all;
          };
        };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            clippy
            rustfmt
            nodejs
            python3
          ];
        };
      });
}
