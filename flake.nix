{
  description = " A Nix flake for drizzle development";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    crane.url = "github:ipetkov/crane";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-analyzer-src.follows = "";
    };
  };

  outputs = { self, nixpkgs, crane, fenix, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      # Build the Rust toolchain from fenix + rust-analyzer component
      toolchain = fenix.packages.${system}.stable.withComponents[
        "cargo"
        "rustc"
        "rust-src"
        "rust-analyzer"
        "clippy"
        "rustfmt"
      ];

      # Wire crane to use the fenix toolchain instead of nixpkgs rustc
      craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;
    in
  {
    devShells.${system}.default = pkgs.mkShell {
      packages = [
        toolchain
        pkgs.cargo-watch
        pkgs.nil
        pkgs.nixpkgs-fmt
      ];

      # Lets rust-analyzer find the stdlib source
      RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
    };
  };
}
