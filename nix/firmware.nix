# The ESP32 image: the control library, Bluepad32 and the C code that joins
# them, built by ESP-IDF.
{
  stdenv,
  fetchFromGitHub,
  control-library,
  esp-idf,
}: let
  bluepad32 = fetchFromGitHub {
    owner = "ricardoquesada";
    repo = "bluepad32";
    rev = "1e81c8c824913378430e3586f804fccd3fec0f00"; # 5.0.0-beta1
    fetchSubmodules = true;
    hash = "sha256-zJabjlS6Iu44++2y9JJcmc39XFE81XoMR5XpElubt+Y=";
  };
in
  stdenv.mkDerivation {
    pname = "skid-steer-firmware";
    version = "0.0.1";

    src = ../packages/firmware/esp-idf;

    nativeBuildInputs = [esp-idf];

    env = {
      BLUEPAD32_ROOT = "${bluepad32}";
      CONTROL_ROOT = "${control-library}";
      # Every component is already in the store.
      IDF_COMPONENT_MANAGER = "0";
    };

    dontConfigure = true;

    buildPhase = ''
      runHook preBuild
      export HOME=$(mktemp -d)
      idf.py build
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      install -Dm644 -t $out build/flash_args build/skid_steer.bin build/skid_steer.elf
      install -Dm644 -t $out/bootloader build/bootloader/bootloader.bin
      install -Dm644 -t $out/partition_table build/partition_table/partition-table.bin
      runHook postInstall
    '';

    dontFixup = true;
  }
