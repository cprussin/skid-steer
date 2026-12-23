# Espressif's Rust fork. Mainline Rust cannot target the ESP32's Xtensa cores.
{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  zlib,
}: let
  version = "1.100.0.0";
  release = "https://github.com/esp-rs/rust-build/releases/download/v${version}";
in
  stdenv.mkDerivation {
    pname = "esp-rust";
    inherit version;

    srcs = [
      (fetchurl {
        url = "${release}/rust-${version}-x86_64-unknown-linux-gnu.tar.xz";
        hash = "sha256-Wp+tPi+ELdcnGeR+ONWNdt+44mB0xkEIPgLX9mo0Cgw=";
      })
      (fetchurl {
        url = "${release}/rust-src-${version}.tar.xz";
        hash = "sha256-vsSi59kUwjc5H53aH1MJddkv2m+xWzx8zDBTyxFvnU4=";
      })
    ];
    sourceRoot = ".";

    nativeBuildInputs = [autoPatchelfHook];
    buildInputs = [stdenv.cc.cc.lib zlib];

    installPhase = ''
      runHook preInstall
      patchShebangs .
      ./rust-nightly-x86_64-unknown-linux-gnu/install.sh \
        --prefix=$out --disable-ldconfig \
        --components=rustc,cargo,clippy-preview,rust-std-x86_64-unknown-linux-gnu
      ./rust-src-nightly/install.sh --prefix=$out --disable-ldconfig
      runHook postInstall
    '';

    # The standard library's archives hold Xtensa sources and host objects.
    dontStrip = true;

    meta = {
      description = "Rust with support for Espressif's Xtensa chips";
      platforms = ["x86_64-linux"];
      license = with lib.licenses; [mit asl20];
    };
  }
