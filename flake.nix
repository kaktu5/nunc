{
  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";

    fenix = {
      url = "github:nix-community/fenix";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-analyzer-src.follows = "";
      };
    };
  };

  outputs = {
    self,
    nixpkgs,
    fenix,
  }: let
    inherit (nixpkgs) lib;
    inherit (lib.attrsets) mapAttrs zipAttrsWith;
    inherit (lib.lists) foldl';

    mapSystems = systems: f:
      systems
      |> map (s: f s |> mapAttrs (_: v: {${s} = v;}))
      |> zipAttrsWith (_: foldl' (a: b: a // b) {});
  in
    mapSystems ["aarch64-linux" "x86_64-linux"] (system: let
      pkgs = nixpkgs.legacyPackages.${system};
      rustfmt = fenix.packages.${system}.latest.rustfmt;

      inherit (pkgs) callPackage;
    in {
      devShells.default = import ./nix/flake/devshell.nix {inherit lib pkgs rustfmt;};

      formatter = import ./nix/flake/formatter.nix {inherit lib pkgs rustfmt;};

      packages = {
        nunc = callPackage ./nix/package.nix {};
        default = self.packages.${system}.nunc;
      };
    });
}
