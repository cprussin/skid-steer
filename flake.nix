{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    mkCli.url = "github:cprussin/mkCli";
    # Keeps its own nixpkgs, whose Python packages ESP-IDF is pinned to.
    nixpkgs-esp-dev.url = "github:mirrexagon/nixpkgs-esp-dev";
  };

  outputs = {
    nixpkgs,
    flake-utils,
    mkCli,
    nixpkgs-esp-dev,
    ...
  }: let
    controller-paired-mac-overlay = final: _: {
      controller-paired-mac = final.rustPlatform.buildRustPackage {
        pname = "controller-paired-mac";
        version = "0.0.1";
        src = final.lib.fileset.toSource {
          root = ./.;
          fileset = final.lib.fileset.unions [./Cargo.toml ./Cargo.lock ./packages];
        };
        cargoBuildFlags = ["--package=get_controller_paired_mac" "--package=set_controller_paired_mac"];
        cargoTestFlags = ["--workspace"];
        buildInputs = [final.udev];
        nativeBuildInputs = [final.pkg-config];
        meta.mainProgram = "get_controller_paired_mac";
        cargoLock.lockFile = ./Cargo.lock;
      };
    };

    # Espressif's Rust fork is only packaged for x86_64 Linux here.
    firmware-overlay = final: _: {
      esp-rust = final.callPackage ./nix/esp-rust.nix {};
      control-library = final.callPackage ./nix/control-library.nix {};
      skid-steer-firmware = final.callPackage ./nix/firmware.nix {
        esp-idf = nixpkgs-esp-dev.packages.${final.stdenv.hostPlatform.system}.esp-idf-xtensa;
      };
      flash = final.writeShellApplication {
        name = "flash";
        runtimeInputs = [final.esptool];
        runtimeEnv.FIRMWARE = final.skid-steer-firmware;
        text = builtins.readFile ./nix/flash.sh;
      };
      monitor = final.writeShellApplication {
        name = "monitor";
        runtimeInputs = [final.picocom];
        text = builtins.readFile ./nix/monitor.sh;
      };
    };

    project-shell-overlay = nixpkgs.lib.composeManyExtensions [
      controller-paired-mac-overlay
      firmware-overlay
      mkCli.overlays.default
      (final: _: {
        cli = final.lib.mkCli "cli" {
          _noAll = true;

          test = {
            rust = {
              dependencies = "cargo deny --all-features check";
              format = "cargo fmt --all --check";
              lint = "cargo clippy --workspace --all-targets --locked -- --deny warnings";
              mutants = "cargo mutants --jobs 2 --package control --package firmware --output target";
              unit = "cargo test --workspace --locked";
              unused-dependencies = "cargo machete";
            };
            c = {
              format = "clang-format --dry-run --Werror packages/firmware/esp-idf/main/*.[ch]";
              lint = "cppcheck --enable=warning,style,performance,portability --inconclusive --suppress=constParameterCallback --error-exitcode=1 --quiet packages/firmware/esp-idf/main";
            };
            nix = {
              lint = "statix check .";
              dead-code = "deadnix --fail .";
              format = "alejandra --check .";
            };
            repo = {
              spelling = "typos";
              toml = "taplo fmt --check";
              shell = "shellcheck --shell=bash nix/*.sh";
              workflows = "actionlint";
              workflow-security = "zizmor --offline .github/workflows";
            };
          };

          fix = {
            rust = {
              format = "cargo fmt --all";
              lint = "cargo clippy --workspace --all-targets --fix --allow-dirty";
            };
            c.format = "clang-format -i packages/firmware/esp-idf/main/*.[ch]";
            nix = {
              lint = "statix fix .";
              dead-code = "deadnix --edit .";
              format = "alejandra .";
            };
            repo = {
              spelling = "typos --write-changes";
              toml = "taplo fmt";
            };
          };
        };

        project-shell = final.mkShell {
          name = "project-shell";
          inputsFrom = [final.controller-paired-mac];
          packages = with final; [
            cli
            git
            actionlint
            alejandra
            cargo
            cargo-deny
            cargo-machete
            cargo-mutants
            clang-tools
            clippy
            cppcheck
            deadnix
            rust-analyzer
            rustc
            rustfmt
            shellcheck
            statix
            taplo
            typos
            zizmor
          ];
        };
      })
    ];
  in
    (flake-utils.lib.eachDefaultSystem
      (
        system: let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [project-shell-overlay];
            config = {};
          };
          inherit (pkgs) lib;
          app = description: package: {
            type = "app";
            program = lib.getExe package;
            meta = {inherit description;};
          };
          hasFirmware = system == "x86_64-linux";
        in {
          apps =
            {
              default = app "Print the MAC address a DualShock 4 is paired to" pkgs.controller-paired-mac;
              cli = app "Run the repository's checks" pkgs.cli;
            }
            // lib.optionalAttrs hasFirmware {
              flash = app "Build the firmware and flash it to an ESP32 over USB" pkgs.flash;
              monitor = app "Show the ESP32's serial log" pkgs.monitor;
            };
          packages =
            {
              inherit (pkgs) cli;
              default = pkgs.controller-paired-mac;
            }
            // lib.optionalAttrs hasFirmware {
              inherit (pkgs) control-library flash;
              firmware = pkgs.skid-steer-firmware;
            };
          devShells.default = pkgs.project-shell;
        }
      ))
    // {
      overlays = {
        default = controller-paired-mac-overlay;
        project-shell = project-shell-overlay;
      };
    };
}
