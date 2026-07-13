{
  lib,
  clang,
  rustPlatform,
  stdenv,
  wild ? null,
}: let
  inherit (lib.attrsets) optionalAttrs;
  inherit (lib.fileset) toSource unions;
  inherit (lib.lists) optionals;
  inherit (lib.trivial) importTOML;
  inherit (rustPlatform) buildRustPackage;
  inherit (stdenv.hostPlatform) isAarch64 isLinux isx86_64;

  rootPath = ../.;

  cargoToml = importTOML /${rootPath}/Cargo.toml;

  hasWild = isLinux && (isx86_64 || isAarch64);
in
  buildRustPackage (finalAttrs: {
    pname = "nunc";
    inherit (cargoToml.package) version;

    src = toSource {
      root = rootPath;
      fileset = unions [
        /${rootPath}/Cargo.lock
        /${rootPath}/Cargo.toml
        /${rootPath}/src
      ];
    };
    cargoLock.lockFile = finalAttrs.src + /Cargo.lock;

    nativeBuildInputs = optionals hasWild [clang wild];
    env = optionalAttrs hasWild {RUSTFLAGS = "-Clinker=clang -Clink-arg=--ld-path=wild";};

    doCheck = false;

    meta = {
      inherit (cargoToml.package) description;
      mainProgram = finalAttrs.pname;
    };
  })
