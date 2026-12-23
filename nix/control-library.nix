# `packages/firmware` as a static library for the ESP32, and its C header.
{
  lib,
  stdenv,
  esp-rust,
  rust-cbindgen,
  rustPlatform,
  symlinkJoin,
}: let
  # Building `core` from source needs the standard library's own dependencies
  # beside the workspace's.
  vendor = symlinkJoin {
    name = "firmware-vendor";
    paths = [
      (rustPlatform.importCargoLock {lockFile = ../Cargo.lock;})
      "${esp-rust}/lib/rustlib/src/rust/library/vendor"
    ];
  };
in
  stdenv.mkDerivation {
    pname = "control-library";
    version = "0.0.1";

    src = lib.fileset.toSource {
      root = ../.;
      fileset = lib.fileset.unions [
        ../Cargo.toml
        ../Cargo.lock
        ../packages/control
        ../packages/firmware/Cargo.toml
        ../packages/firmware/cbindgen.toml
        ../packages/firmware/src
        ../packages/get_controller_paired_mac
        ../packages/set_controller_paired_mac
      ];
    };

    nativeBuildInputs = [esp-rust rust-cbindgen];

    buildPhase = ''
      runHook preBuild
      export CARGO_HOME=$(mktemp -d)
      cat > "$CARGO_HOME/config.toml" <<EOF
      [source.crates-io]
      replace-with = "vendor"
      [source.vendor]
      directory = "${vendor}"
      EOF
      cargo rustc --package firmware --lib --crate-type staticlib \
        --release --locked --offline \
        --target xtensa-esp32-none-elf -Z build-std=core
      cbindgen packages/firmware --config packages/firmware/cbindgen.toml \
        --output control.h
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      install -Dm644 -t $out/lib target/xtensa-esp32-none-elf/release/libfirmware.a
      install -Dm644 -t $out/include control.h
      runHook postInstall
    '';

    dontFixup = true;
  }
