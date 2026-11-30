{
  description = "Development environment for Logos blockchain node.";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    rust-overlay = {
      url = "github:oxalica/rust-overlay/8bbfc858c7b85f5e6ed6d6cc201ffcee1bb08a9b";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    crane.url = "github:ipetkov/crane";

    # Must stay in sync with the lbc-* tags in Cargo.toml.
    logos-blockchain-circuits = {
      url = "github:logos-blockchain/logos-blockchain-circuits/v0.5.7";
    };

    # Must stay in sync with the rust-rapidsnark rev in Cargo.toml.
    rust-rapidsnark = {
      url = "github:logos-blockchain/logos-blockchain-rust-rapidsnark/e91187f8ccb5bbfc7bb00dac88169112428da78f";
    };

    # The blockchain module's split Logos Core SDK, core, and daemon inputs
    # (logos_module/nix/blockchain-module.nix; logos-core-nim's
    # tier5-plans/stepN-3-plan.md §4.1).
    # Local validation overrides them with checkouts (--override-input).
    logos-sdk-common.url = "github:dlipicar/logos-sdk-common/d8006f6d67f0e5746e92ab98dfc67342a82f51a7";
    logos-sdk-nim = {
      url = "github:dlipicar/logos-sdk-nim/4aa9e58a6373ea086e491ae4ef3cd916349f364c";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-core-nim = {
      url = "github:dlipicar/logos-core-nim/13df97abe98c8a8b7e2f87e0e33fc24d2faafc30";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:dlipicar/logosd-nim/618123eb7b67a14d3c7a0d625c5862391522a1b9";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      crane,
      logos-blockchain-circuits,
      rust-rapidsnark,
      logos-sdk-common,
      logos-sdk-nim,
      logos-core-nim,
      logosd-nim,
      ...
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
        "x86_64-darwin"
      ];

      forAll = nixpkgs.lib.genAttrs systems;

      mkPkgs =
        system:
        import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

      rustVersion = "1.100.0";
    in
    {
      packages = forAll (
        system:
        let
          pkgs = mkPkgs system;
          rustToolchain = pkgs.rust-bin.stable.${rustVersion}.default;
          craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;
          # `craneLib.filterCargoSources` keeps only *.rs, *.toml, Cargo.lock and
          # .cargo/config, so any non-Rust file pulled in with include_str!/
          # include_bytes! has to be allowed through explicitly or the build
          # fails with "couldn't read ...: No such file or directory".
          assetSuffixes = [
            ".hex"
            "nodes/node/binary/src/config/deployment/settings.yaml"
          ];
          # Directories whose files are embedded too: the era files the
          # default deployment includes.
          assetDirs = [
            "nodes/node/binary/src/config/deployment/era/schedule/"
          ];
          src = pkgs.lib.cleanSourceWith {
            src = craneLib.path ./.;
            filter = path: type:
              (pkgs.lib.any (suffix: pkgs.lib.hasSuffix suffix path) assetSuffixes) ||
              (pkgs.lib.any (dir: pkgs.lib.hasInfix dir path) assetDirs) ||
              (craneLib.filterCargoSources path type);
          };
          crateName = craneLib.crateNameFromCargoToml { inherit src; };

          commonArgs = {
            pname = "logos-blockchain-c";
            cargoExtraArgs = "-p logos-blockchain-c";
            version = crateName.version;
            doCheck = false;

            inherit src;

            buildInputs = [ pkgs.openssl ]
              ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [ pkgs.libiconv ];
            nativeBuildInputs = [
              pkgs.pkg-config
              pkgs.clang
              pkgs.llvmPackages.libclang.lib
              pkgs.git
            ];
            # The source is a git-less snapshot; give `git rev-parse HEAD` the flake's rev.
            preBuild = pkgs.lib.optionalString (self ? rev) ''
              if [ ! -e .git ]; then
                git init -q
                echo ${self.rev} > .git/HEAD
              fi
            '';
            LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
            LBC_ROOT_DIR = logos-blockchain-circuits.packages.${system}.default;
            RAPIDSNARK_LIB_DIR = rust-rapidsnark.packages.${system}.rapidsnark;
          } // pkgs.lib.optionalAttrs pkgs.stdenv.isDarwin {
            RUSTFLAGS = "-L ${pkgs.libiconv}/lib";
          };

          logosBlockchainDependencies = craneLib.buildDepsOnly commonArgs;

          # The blockchain module (logos_module/; logos-core-nim's
          # tier5-plans/stepN-3-plan.md §4.1).
          blockchainModule = import ./logos_module/nix/blockchain-module.nix {
            inherit pkgs crane rustVersion commonArgs;
            logosSdkCommon = logos-sdk-common;
            logosSdk = logos-sdk-nim;
            logosCore = logos-core-nim;
            logosdNim = logosd-nim;
          };

          logosBlockChainC = craneLib.buildPackage (
            commonArgs
            // {
              cargoArtifacts = logosBlockchainDependencies;

              postInstall = ''
                mkdir -p $out/include
                cp c-bindings/logos_blockchain.h $out/include/
              '' + pkgs.lib.optionalString pkgs.stdenv.isDarwin ''
                install_name_tool -id @rpath/liblogos_blockchain.dylib $out/lib/liblogos_blockchain.dylib
              '';
            }
          );
        in
        {
          logos-blockchain-c = logosBlockChainC;
          default = logosBlockChainC;
        }
        // blockchainModule.packages
      );

      # The blockchain module's checks, reached through its static package
      # (logos_module/nix/blockchain-module.nix).
      checks = forAll (system: self.packages.${system}.logos-blockchain-c-static.passthru.tests);

      devShells = forAll (
        system:
        let
          pkgs = mkPkgs system;
        in
        {
          research = pkgs.mkShell {
            name = "research";
            buildInputs = [
              pkgs.pkg-config
              pkgs.rust-bin.stable.${rustVersion}.default
              pkgs.clang
              pkgs.llvmPackages.libclang
              pkgs.openssl.dev
            ];
            shellHook = ''
              export LIBCLANG_PATH="${pkgs.llvmPackages.libclang.lib}/lib"
              export LBC_ROOT_DIR=${logos-blockchain-circuits.packages.${system}.default}
              export RAPIDSNARK_LIB_DIR=${rust-rapidsnark.packages.${system}.rapidsnark}
            '';
          };
        }
      );
    };
}
