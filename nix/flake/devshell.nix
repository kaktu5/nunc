{
  lib,
  pkgs,
  rustfmt,
}: let
  inherit (lib.attrsets) attrValues;
  inherit (pkgs) clangStdenv mkShell useWildLinker;
in
  mkShell.override {stdenv = useWildLinker clangStdenv;} {
    name = "nunc-devshell";

    packages = attrValues {
      # nix
      inherit (pkgs) alejandra nixd;

      # rust
      inherit rustfmt;
      inherit (pkgs) cargo clippy rust-analyzer rustc;

      # toml
      inherit (pkgs) taplo;

      # testing
      inherit (pkgs) nushell;
    };
  }
