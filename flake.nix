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
    # tier5-plans/stepN-3-plan.md §4.1; stepSDK-plan §7.3 Offer 2).
    # Local validation overrides them with checkouts (--override-input).
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/acbae8c170d7485008c27a725edd342b4a0fde24";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/93bb892ffd04d2389d912c24069659ac9a1c6eb1";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-core-nim = {
      url = "github:logos-co/logos-core-nim/e35ac5bf049ae93f2849d9071311e5ae782f1665";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:logos-co/logosd-nim/d91df1a3784488bd267f5a31662e01eed2d3d546";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logos-core-nim.follows = "logos-core-nim";
    };
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/2e9b2faff01967b6953cd1a3b98e7c9207d84c61";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logosd-nim.follows = "logosd-nim";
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
      logos-sdk-rust,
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
            ".map"
            ".exports"
            "nodes/node/binary/src/config/deployment/settings.yaml"
          ];
          # Directories whose files are embedded too: the era files the
          # default deployment includes, the constants of the era rulesets,
          # and the settings and era files of the testnet deployment.
          assetDirs = [
            "nodes/node/binary/src/config/deployment/era/"
            "nodes/node/binary/src/config/deployment/testnet/"
          ];
          src = pkgs.lib.cleanSourceWith {
            src = craneLib.path ./.;
            filter = path: type:
              (pkgs.lib.any (suffix: pkgs.lib.hasSuffix suffix path) assetSuffixes) ||
              (pkgs.lib.any (dir: pkgs.lib.hasInfix dir path) assetDirs) ||
              (craneLib.filterCargoSources path type);
          };
          crateName = craneLib.crateNameFromCargoToml { inherit src; };

          # Source `logos-sdk` directly from the `logos-sdk-rust` flake input so
          # `--override-input logos-sdk-rust ...` builds against the overridden
          # SDK without fetching from GitHub (the crate's rev is still checked
          # against `logos-sdk-rust.rev` in `blockchain-module.nix`).
          logosSdkGitOverride =
            ps: drv:
            if builtins.length ps == 1 && (builtins.head ps).name == "logos-sdk" then
              let
                p = builtins.head ps;
                vendoredName = "${p.name}-${p.version}";
              in
              pkgs.runCommand "logos-sdk-from-flake-${p.version}"
                {
                  nativeBuildInputs = [
                    craneLib.craneUtils
                    rustToolchain
                  ];
                }
                ''
                  mkdir -p "$out/${vendoredName}"
                  cp -r ${logos-sdk-rust}/crates/logos-sdk/. "$out/${vendoredName}/"
                  chmod -R u+w "$out/${vendoredName}"
                  crane-resolve-workspace-inheritance "${logos-sdk-rust}/crates/logos-sdk/Cargo.toml" \
                    > "$out/${vendoredName}/Cargo.toml"
                  test -s "$out/${vendoredName}/Cargo.toml"
                  echo '{"files":{}, "package":null}' > "$out/${vendoredName}/.cargo-checksum.json"
                ''
            else
              drv;

          cargoVendorDir = craneLib.vendorCargoDeps {
            inherit src;
            overrideVendorGitCheckout = logosSdkGitOverride;
          };

          commonArgs = {
            pname = "logos-blockchain-c";
            cargoExtraArgs = "-p logos-blockchain-c";
            version = crateName.version;
            doCheck = false;

            inherit src cargoVendorDir;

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

          # The blockchain module (logos_module/; stepSDK-plan §7.3 Offer 2).
          blockchainModule = import ./logos_module/nix/blockchain-module.nix {
            inherit pkgs crane rustVersion commonArgs;
            logosSdkCommon = logos-sdk-common;
            logosSdk = logos-sdk-nim;
            logosSdkRust = logos-sdk-rust;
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

      # The blockchain module's checks, reached through its package
      # (logos_module/nix/blockchain-module.nix).
      checks = forAll (system: self.packages.${system}.blockchain-module.passthru.tests);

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
