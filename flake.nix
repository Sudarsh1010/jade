{
  description = "A very basic flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    zig-overlay.url = "github:mitchellh/zig-overlay";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      zig-overlay,
      ...
    }:
    let
      system = "aarch64-darwin";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [
          rust-overlay.overlays.default
        ];
      };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          (rust-bin.stable."1.100.0".default.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
            ];
          })
          rustPlatform.bindgenHook
          zig-overlay.packages.${system}."0.17.1"
          pkg-config
        ];

        shellHook = ''
          echo "command -v cargo rustc zig"
          echo "$(rustc --version) $(zig version)"
          echo "zig $(zig version)"
        '';
      };
    };
}
