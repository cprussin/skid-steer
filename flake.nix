{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
    mkCli.url = "github:cprussin/mkCli";
  };

  outputs = {
    nixpkgs,
    flake-utils,
    mkCli,
    ...
  }: let
    get-controller-paired-mac-overlay = final: _: {
      get-controller-paired-mac = final.rustPlatform.buildRustPackage {
        name = "get_controller_paired_mac";
        version = "0.0.1";
        src = final.lib.cleanSource ./.;
        buildInputs = [final.udev];
        nativeBuildInputs = [final.pkg-config];
        meta.mainProgram = "get_controller_paired_mac";
        cargoLock = {
          lockFile = ./Cargo.lock;
          allowBuiltinFetchGit = true;
        };
      };
    };

    project-shell-overlay = nixpkgs.lib.composeManyExtensions [
      get-controller-paired-mac-overlay
      mkCli.overlays.default
      (final: prev: {
        cargo-with = plugins:
          prev.symlinkJoin {
            name = "cargo-with-plugins";
            paths = [prev.cargo];
            buildInputs = [prev.makeWrapper];
            meta.mainProgram = "cargo";
            postBuild = ''
              wrapProgram $out/bin/cargo \
                --prefix PATH : ${prev.lib.makeBinPath ([prev.cargo] ++ plugins)}
            '';
          };

        cli = final.lib.mkCli "cli" {
          _noAll = true;

          run = "${final.lib.getExe final.cargo} run";

          test = {
            rust = {
              audit = "${final.lib.getExe (final.cargo-with [final.cargo-audit])} audit";
              check = "${final.lib.getExe final.cargo} check";
              format = "${final.lib.getExe (final.cargo-with [final.rustfmt])} fmt --check";
              lint = "${final.lib.getExe (final.cargo-with [final.clippy])} clippy -- --deny warnings";
              unit = "${final.lib.getExe final.cargo} test";
              version-check = "${final.lib.getExe (final.cargo-with [final.cargo-outdated])} outdated";
            };
            nix = {
              lint = "${final.lib.getExe final.statix} check --ignore node_modules .";
              dead-code = "${final.lib.getExe final.deadnix} --exclude ./node_modules .";
              format = "${final.lib.getExe final.alejandra} --exclude ./node_modules --check .";
            };
          };

          fix = {
            rust = {
              format = "${final.lib.getExe (final.cargo-with [final.rustfmt])} fmt";
              lint = "${final.lib.getExe (final.cargo-with [final.clippy])} clippy --fix";
            };
            nix = {
              lint = "${final.lib.getExe final.statix} fix --ignore node_modules .";
              dead-code = "${final.lib.getExe final.deadnix} --exclude ./node_modules -e .";
              format = "${final.lib.getExe final.alejandra} --exclude ./node_modules .";
            };
          };
        };

        project-shell = final.mkShell {
          name = "project-shell";
          inputsFrom = [final.get-controller-paired-mac];
          buildInputs = [
            final.cli
            final.git
            final.rust-analyzer
            final.cargo
            final.arduino-cli
            final.python3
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
        in {
          apps = {
            default = {
              type = "app";
              program = pkgs.lib.getExe pkgs.get-controller-paired-mac;
            };
            cli = {
              type = "app";
              program = pkgs.lib.getExe pkgs.cli;
            };
          };
          packages = {
            inherit (pkgs) cli project-shell;
            default = pkgs.get-controller-paired-mac;
          };
          devShells.default = pkgs.project-shell;
        }
      ))
    // {
      overlays = {
        default = get-controller-paired-mac-overlay;
        project-shell = project-shell-overlay;
      };
    };
}
