# The blockchain module's Nix (stepSDK-plan §7.3 Offer 2; logos-core-nim's
# tier5-plans/stepN-3-plan.md §4.1).
#
# Returns { packages; checks; }. The checks are also `blockchain-module`'s
# `passthru.tests`, which is how flake.nix reaches them for its `checks` output.
#
# - packages.blockchain-module: the native Rust `cdylib` (`liblogos_blockchain_module.{so,dylib}`),
#   release profile (fat LTO, debuginfo stripped while keeping `.symtab` so `t start_lb_node`
#   stays verifiable), canonical `.map`/`.exports` export list enforced with `-Wl,-z,defs` and a
#   linker wrapper stripping rustc's auto-generated version script. Its build also verifies
#   that `logos_module/rust/src/generated/` matches `lcn-common describe` + `logos-sdk-gen render`.
# - packages.blockchain-module-test: the same crate built with `ci-release` + `--features test-hooks`,
#   used by the by-path Nim test suites.
# - checks.blockchain-module-cargo-tests: Rust crate unit tests (`logos_module/rust/src/tests.rs`).
# - checks.blockchain-module-rust-lint: `logos-rust-lint` over `logos_module/rust/src`.
# - checks.blockchain-module-binary-check: `logos-module-check` on the release cdylib.
# - checks.blockchain-module-conform: `lcn-conform check` (probe-free rows) on the release cdylib.
# - checks.logos-blockchain-c-cargo-tests: upstream c-bindings cargo tests.
# - checks.logos-blockchain-utils-lcn-tests: G441 deployment include tests.
# - checks.blockchain-module-<suite>-orc: all 22 by-path Nim integration & hosted suites driven
#   against the native Rust cdylib.
{
  pkgs,
  crane,
  rustVersion,
  commonArgs,
  logosSdkCommon ? null,
  logosSdk ? null,
  logosSdkRust ? null,
  logosCore ? null,
  logosdNim ? null,
}:
let
  lib = pkgs.lib;
  system = pkgs.stdenv.hostPlatform.system;
  isDarwin = pkgs.stdenv.isDarwin;
  ext = if isDarwin then ".dylib" else ".so";

  toolchain = pkgs.rust-bin.stable.${rustVersion}.minimal;
  craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;

  # Strip rustc's auto-generated cdylib export list (`*/list`) so the canonical
  # `.map`/`.exports` passed by `build.rs` is the sole version script (prevents
  # transitive `#[no_mangle]` symbols from `c-bindings` or C++ deps from leaking).
  cdylibLinker = pkgs.writeShellScript "logos-cdylib-cc" ''
    args=()
    for a in "$@"; do
      case "$a" in
        -Wl,--version-script=*/list|-Wl,-exported_symbols_list,*/list) ;;
        *) args+=("$a") ;;
      esac
    done
    exec ${pkgs.stdenv.cc}/bin/cc "''${args[@]}"
  '';

  cdylibRustflags =
    "-C linker=${cdylibLinker}" + lib.optionalString isDarwin " -L ${pkgs.libiconv}/lib";

  # Keep `logos_module/rust` (workspace member) while excluding non-Rust module
  # subdirs (tests, fixtures, contracts, nix) and `utils/tests`
  # so editing Nim tests does not rebuild Rust crates.
  notNonRustModule =
    path: type:
    !(
      type == "directory"
      && (
        lib.hasSuffix "/logos_module/tests" path
        || lib.hasSuffix "/logos_module/fixtures" path
        || lib.hasSuffix "/logos_module/contracts" path
        || lib.hasSuffix "/logos_module/nix" path
        || lib.hasSuffix "/utils/tests" path
      )
    );

  rustSrc = lib.cleanSourceWith {
    src = commonArgs.src.origSrc;
    filter =
      path: type:
      notNonRustModule path type
      && (
        commonArgs.src.filter path type
        || type == "directory"
        || lib.hasSuffix "/logos_module/rust/src/generated/blockchain_module.map" path
        || lib.hasSuffix "/logos_module/rust/src/generated/blockchain_module.exports" path
      );
  };

  argsFor =
    profile:
    commonArgs
    // {
      src = rustSrc;
      pname = "logos-blockchain-module";
      cargoExtraArgs = "-p logos-blockchain-module -p logos-blockchain-c";
      CARGO_PROFILE = profile;
    };

  depsFor = profile: craneLib.buildDepsOnly (argsFor profile // { preBuild = ""; });

  # Upstream c-bindings cargo tests (unchanged).
  testSrc = lib.cleanSourceWith {
    src = commonArgs.src.origSrc;
    filter =
      path: type:
      notNonRustModule path type
      && (
        commonArgs.src.filter path type
        || type == "directory"
        || lib.hasSuffix "/nodes/node/standalone-node-config.yaml" path
        || lib.hasSuffix "/nodes/node/standalone-deployment-config.yaml" path
        || lib.hasInfix "/nodes/node/era/" path
      );
  };

  cargoTests = craneLib.mkCargoDerivation (
    argsFor "ci-release"
    // {
      pname = "logos-blockchain-c-cargo-tests";
      src = testSrc;
      cargoArtifacts = depsFor "ci-release";
      doInstallCargoArtifacts = false;
      postPatch = ''
        f=nodes/node/standalone-node-config.yaml
        sed -i \
          -e 's|^\(    server: \)pool\.ntp\.org:123$|\1127.0.0.1:9|' \
          -e 's|^\(      host: \)0\.0\.0\.0$|\1127.0.0.1|' \
          -e 's|^\(      port: \)3000$|\10|' \
          -e 's|^\(      listening_address: /ip4/\)0\.0\.0\.0/|\1127.0.0.1/|' \
          -e 's|^\(      listening_interface: \)0\.0\.0\.0$|\1127.0.0.1|' \
          -e '/^      nat:$/,/^    initial_peers:/{/^    initial_peers:/!d}' \
          $f
        sed -i 's|^    initial_peers:|      nat:\n        type: static\n        external_address: /ip4/127.0.0.1/udp/3000/quic-v1\n&|' $f
        grep -q '^    server: 127\.0\.0\.1:9$' $f
        grep -q '^      host: 127\.0\.0\.1$' $f
        grep -q '^      port: 0$' $f
        grep -q '^        type: static$' $f
        if grep -n 'ntp\.org\|traversal\|0\.0\.0\.0' nodes/node/standalone-*.yaml; then
          echo "a test config names a public NTP server, NAT traversal or a wildcard" >&2
          exit 1
        fi
      '';
      buildPhaseCargoCommand = ''
        set -o pipefail
        cargo test --locked --profile ci-release -p logos-blockchain-c 2>&1 \
          | tee cargo-test.log
      '';
      installPhaseCommand = ''
        mkdir -p $out
        cp cargo-test.log $out/
      '';
    }
  );

  # G441 deployment include tests in logos-blockchain-utils.
  lcnUtilsSrc = lib.cleanSourceWith {
    src = commonArgs.src.origSrc;
    filter =
      path: type:
      if lib.hasSuffix "/logos_module" path || lib.hasInfix "/logos_module/" path then
        lib.hasSuffix "/logos_module" path
        || lib.hasSuffix "/logos_module/rust" path
        || lib.hasInfix "/logos_module/rust/" path
        || lib.hasSuffix "/logos_module/fixtures" path
        || lib.hasSuffix "/logos_module/fixtures/standalone-deployment-flat.yaml" path
      else
        commonArgs.src.filter path type
        || type == "directory"
        || lib.hasSuffix "/nodes/node/standalone-deployment-config.yaml" path
        || lib.hasInfix "/nodes/node/era/" path;
  };

  lcnUtilsTests = craneLib.mkCargoDerivation (
    argsFor "ci-release"
    // {
      pname = "logos-blockchain-utils-lcn-tests";
      src = lcnUtilsSrc;
      cargoArtifacts = depsFor "ci-release";
      doInstallCargoArtifacts = false;
      buildPhaseCargoCommand = ''
        set -o pipefail
        cargo test --locked --profile ci-release -p logos-blockchain-utils \
          --test lcn_deployment -- --nocapture 2>&1 | tee cargo-test.log
      '';
      installPhaseCommand = ''
        mkdir -p $out
        cp cargo-test.log $out/
      '';
    }
  );

  # Rust unit tests for `logos-blockchain-module` (includes tests/golden & source pins).
  moduleUnitSrc = lib.cleanSourceWith {
    src = commonArgs.src.origSrc;
    filter =
      path: type:
      (notNonRustModule path type && (commonArgs.src.filter path type || type == "directory"))
      || lib.hasSuffix "/logos_module/tests" path
      || lib.hasSuffix "/logos_module/tests/golden" path
      || lib.hasInfix "/logos_module/tests/golden/" path;
  };

  moduleCargoTests = craneLib.mkCargoDerivation (
    argsFor "ci-release"
    // {
      pname = "blockchain-module-cargo-tests";
      src = moduleUnitSrc;
      cargoArtifacts = depsFor "ci-release";
      doInstallCargoArtifacts = false;
      buildPhaseCargoCommand = ''
        set -o pipefail
        cargo test --locked --profile ci-release -p logos-blockchain-module --lib -- --nocapture 2>&1 \
          | tee cargo-test.log
      '';
      installPhaseCommand = ''
        mkdir -p $out
        cp cargo-test.log $out/
      '';
    }
  );

  module = lib.optionalAttrs (
    logosSdkCommon != null
    && logosSdk != null
    && logosSdkRust != null
    && logosCore != null
    && logosdNim != null
  ) (
    let
      commonPkgs = logosSdkCommon.packages.${system};
      sdkPkgs = logosSdk.packages.${system};
      rustSdkPkgs = logosSdkRust.packages.${system};
      daemonPkgs = logosdNim.packages.${system};

      lcnGen = sdkPkgs.lcn-gen;
      lcnCommon = commonPkgs.lcn-common;
      lcnConform = commonPkgs.lcn-conform;
      logosSdkGen = rustSdkPkgs.logos-sdk-gen;
      logosRustLint = rustSdkPkgs.logos-rust-lint;
      logosModuleCheck = rustSdkPkgs.logos-module-check;

      deps = import "${logosSdkCommon}/nix/nimble-deps.nix" {
        inherit (pkgs) lib fetchgit;
        lockFile = "${logosCore}/nimble.lock";
        hashesFile = "${logosCore}/nix/nimble-deps.json";
        overrides = {
          logos_sdk_common = { outPath = logosSdkCommon.outPath; };
          logos_sdk = logosSdk;
        };
      };
      nimDerivation = pkgs.callPackage "${logosSdkCommon}/nix/nim-derivation.nix" {
        inherit deps;
        inherit (sdkPkgs) nim;
      };

      # Source including contract CDDLs + committed Rust generated files for freshness check.
      releaseBuildSrc = lib.cleanSourceWith {
        src = commonArgs.src.origSrc;
        filter =
          path: type:
          (notNonRustModule path type && (commonArgs.src.filter path type || type == "directory"))
          || lib.hasSuffix "/logos_module/blockchain_module.cddl" path
          || lib.hasSuffix "/logos_module/blockchain_config.cddl" path
          || lib.hasSuffix "/logos_module/contracts" path
          || lib.hasSuffix "/logos_module/contracts/v1.cddl" path
          || lib.hasSuffix "/logos_module/contracts/v2.cddl" path
          || lib.hasSuffix "/logos_module/contracts/v3.cddl" path
          || lib.hasSuffix "/logos_module/contracts/blockchain_public_read.cddl" path
          || lib.hasSuffix "/logos_module/contracts/blockchain_public_send.cddl" path
          || lib.hasSuffix "/logos_module/rust/src/generated/blockchain_module.lcnbd" path
          || lib.hasSuffix "/logos_module/rust/src/generated/blockchain_module.map" path
          || lib.hasSuffix "/logos_module/rust/src/generated/blockchain_module.exports" path;
      };

      # Native Rust release module (`liblogos_blockchain_module.{so,dylib}`).
      moduleLib = craneLib.mkCargoDerivation (
        argsFor "release"
        // {
          pname = "blockchain-module";
          src = releaseBuildSrc;
          cargoArtifacts = depsFor "release";
          doInstallCargoArtifacts = false;
          # Keep `.symtab` so `nm` sees local `t start_lb_node` (test_artifact);
          # `.dynsym` is strictly limited to the 53 symbols in `blockchain_module.map`.
          CARGO_PROFILE_RELEASE_STRIP = "debuginfo";
          RUSTFLAGS = cdylibRustflags;
          passthru.tests = checks;
          buildPhaseCargoCommand = ''
            # 0. The crate's logos-sdk is the flake's logos-sdk-rust. Cargo.toml names it by git
            #    rev apart from the flake input (Cargo.lock follows Cargo.toml under --locked), and
            #    the bindings checked below are rendered by the input's logos-sdk-gen.
            ${
              if logosSdkRust ? rev then
                ''
                  grep -qF 'logos-sdk = { git = "https://github.com/logos-co/logos-sdk-rust.git", rev = "${logosSdkRust.rev}" }' \
                    logos_module/rust/Cargo.toml || {
                    echo "logos_module/rust/Cargo.toml: logos-sdk is not at the flake's logos-sdk-rust ${logosSdkRust.rev}" >&2
                    exit 1
                  }
                ''
              else
                ''
                  echo "logos-sdk-rust has no rev (a dirty checkout): the crate's rev is not checked against it" >&2
                ''
            }

            # 1. Verify committed Rust bindings match lcn-common describe + logos-sdk-gen render.
            gen_check="$TMPDIR/gen-check"
            mkdir -p "$gen_check"
            ${lib.getExe lcnCommon} describe \
              --interface:${logosSdkCommon}/logos_sdk_common/contracts/lcn_metrics_source.cddl \
              --interface:logos_module/contracts/blockchain_public_read.cddl \
              --interface:logos_module/contracts/blockchain_public_send.cddl \
              --configuration:logos_module/blockchain_config.cddl \
              --configuration-root:blockchain_config.root \
              --extends:logos_module/contracts/v1.cddl \
              --extends:logos_module/contracts/v2.cddl \
              --extends:logos_module/contracts/v3.cddl \
              --out:"$gen_check" \
              logos_module/blockchain_module.cddl
            ${lib.getExe' logosSdkGen "logos-sdk-gen"} render --async-api \
              --out "$gen_check" \
              "$gen_check/blockchain_module.lcnbd"
            for f in blockchain_module.lcnbd blockchain_module.map blockchain_module.exports \
                     blockchain_module_types.rs blockchain_module_provider.rs blockchain_module_module.rs; do
              diff -u "logos_module/rust/src/generated/$f" "$gen_check/$f"
            done

            # 2. Build native Rust cdylib.
            cargo build --locked --profile release -p logos-blockchain-module --lib
          '';
          installPhaseCommand = ''
            mkdir -p $out/lib $out/share/logos-blockchain-module/contracts
            cp target/release/liblogos_blockchain_module${ext} $out/lib/
            cp logos_module/blockchain_module.cddl $out/share/logos-blockchain-module/
            cp logos_module/blockchain_config.cddl $out/share/logos-blockchain-module/
            # What an operator writes the module record and the rules from.
            cp ${../contracts}/* $out/share/logos-blockchain-module/contracts/
            cp ${../policy-classes.json} $out/share/logos-blockchain-module/policy-classes.json
            cp logos_module/rust/src/generated/blockchain_module.lcnbd $out/share/logos-blockchain-module/
            cp logos_module/rust/src/generated/blockchain_module.map $out/share/logos-blockchain-module/
            cp logos_module/rust/src/generated/blockchain_module.exports $out/share/logos-blockchain-module/
          ''
          + lib.optionalString isDarwin ''
            install_name_tool -id $out/lib/liblogos_blockchain_module.dylib \
              $out/lib/liblogos_blockchain_module.dylib
          '';
        }
      );

      # Test-hooks native Rust module (`ci-release` + `--features test-hooks`), built once
      # and reused by all 22 by-path Nim integration suites.
      moduleTestLib = craneLib.mkCargoDerivation (
        argsFor "ci-release"
        // {
          pname = "blockchain-module-test";
          src = rustSrc;
          cargoArtifacts = depsFor "ci-release";
          doInstallCargoArtifacts = false;
          RUSTFLAGS = cdylibRustflags;
          buildPhaseCargoCommand = ''
            cargo build --locked --profile ci-release -p logos-blockchain-module --lib --features test-hooks
          '';
          installPhaseCommand = ''
            mkdir -p $out/lib
            cp target/ci-release/liblogos_blockchain_module${ext} $out/lib/
          ''
          + lib.optionalString isDarwin ''
            install_name_tool -id $out/lib/liblogos_blockchain_module.dylib \
              $out/lib/liblogos_blockchain_module.dylib
          '';
        }
      );

      # Source tree for the Nim by-path suites.
      src = lib.fileset.toSource {
        root = ../..;
        fileset = lib.fileset.unions [
          (lib.fileset.difference ../. ./.)
          ../../nodes/node/standalone-node-config.yaml
          ../../nodes/node/standalone-deployment-config.yaml
          ../../nodes/node/era
        ];
      };

      env = ''
        export LCN_SDK_COMMON=${logosSdkCommon} LCN_SDK=${logosSdk}
        export LCN_CORE=${logosCore} LCN_DAEMON=${logosdNim}
        export LCN_NIMBLE_PATHS=$PWD/nimble.paths
        export LCN_GEN=${lib.getExe lcnGen}
        export LCN_COMMON=${lib.getExe lcnCommon}
        export LOGOS_SDK_GEN=${lib.getExe' logosSdkGen "logos-sdk-gen"}
        cd logos_module
        # No test sends NTP to a public server (stepN-3 plan §6).
        grep -q 'offlineNtp\* = "127.0.0.1:9"' tests/support/loopback.nim
        if grep -rn 'ntp\.org' tests; then
          echo "a suite names a public NTP server" >&2
          exit 1
        fi
      '';

      suites = [
        "contract"
        "artifact"
        "signals"
        "environment"
        "ports"
        "failure"
        "devnet"
        "threads"
        "lifecycle"
        "hosted"
        "prover_log"
        "contract_v2"
        "contract_v3"
        "contract_v4"
        "public"
        "events_v2"
        "reads"
        "spending"
        "long_calls"
        "channels"
        "two_nodes"
        "keys"
      ];

      hostedEnv = ''
        mkdir -p $TMPDIR/host
        cp ${daemonPkgs.logosd}/libexec/logos-core/logos-module-host $TMPDIR/host/
        chmod 0755 $TMPDIR/host/logos-module-host
        export LCN_LOGOSD=${lib.getExe daemonPkgs.logosd}
        export LCN_LOGOSCTL=${lib.getExe daemonPkgs.logosctl}
        export LCN_TEST_MODULE_HOST=$TMPDIR/host/logos-module-host
        export LCN_CALL_LIBRARY=${daemonPkgs.logosd}/lib/logos-core/liblcn_call${ext}
      '';

      suiteCheck =
        suite:
        nimDerivation {
          pname = "blockchain-module-${suite}-orc";
          version = "0.1.0";
          inherit src;
          # On macOS test_lifecycle's systemDigest runs the system's `shasum`, which is perl's;
          # a Nix build there has no /usr/bin on its PATH.
          nativeBuildInputs =
            lib.optionals pkgs.stdenv.isLinux [ pkgs.binutils ]
            ++ lib.optionals pkgs.stdenv.isDarwin [ pkgs.perl ];
          buildPhase = ''
            runHook preBuild
            ${env}
            ${lib.optionalString (suite == "hosted") hostedEnv}
            export LBM_ARTIFACT=${moduleLib}/lib/liblogos_blockchain_module${ext}
            export LBM_TEST_ARTIFACT=${moduleTestLib}/lib/liblogos_blockchain_module${ext}
            export LBM_SCRATCH=$TMPDIR/scratch
            nim c -r --hints:off --mm:orc --nimcache:$TMPDIR/nimcache \
              -o:$TMPDIR/test_${suite} tests/test_${suite}.nim
            runHook postBuild
          '';
        };

      rustLintCheck = pkgs.runCommand "blockchain-module-rust-lint" {
        nativeBuildInputs = [ pkgs.python3 ];
      } ''
        set -euo pipefail
        ${lib.getExe' logosRustLint "logos-rust-lint"} \
          ${src}/logos_module/rust/src \
          --allow-file sys.rs 2>&1 | tee $out
      '';

      glibcFloor = if pkgs.stdenv.isLinux then pkgs.glibc.version else null;
      floorFlag = lib.optionalString (glibcFloor != null) "--glibc-floor ${glibcFloor}";
      binaryCheck = pkgs.runCommand "blockchain-module-binary-check" {
        nativeBuildInputs = [ pkgs.python3 ] ++ lib.optional pkgs.stdenv.isLinux pkgs.binutils;
      } ''
        set -euo pipefail
        ${lib.getExe' logosModuleCheck "logos-module-check"} \
          ${moduleLib}/lib/liblogos_blockchain_module${ext} \
          --exports ${moduleLib}/share/logos-blockchain-module/blockchain_module.${if isDarwin then "exports" else "map"} \
          --lang rust --placement process --shared-runtime ${floorFlag} \
          --allow-undef-prefix _ZTHN7rocksdb \
          --allow-undef-prefix RocksDbThreadYieldAndCheckAbort \
          --allow-undef-prefix OPENSSL_memory_ \
          --allow-undef-prefix sdallocx 2>&1 | tee $out
      '';

      # lcn-conform check against the release Rust cdylib (probe-free rows).
      # Note: the `init` row starts 4 concurrent instances in one process, whereas
      # blockchain_module enforces one-instance-per-process (G111, tested in test_lifecycle).
      conformCheck = nimDerivation {
        pname = "blockchain-module-conform";
        version = "0.1.0";
        inherit src;
        buildPhase = ''
          runHook preBuild
          ${env}
          cat > ./tests/mkcfg_tmp.nim <<'EOF'
          import std/[os, strutils]
          import results
          import logos_sdk_common/[cbor, commitment]
          import logos_sdk_common/iface/accept
          import logos_sdk_common/contracts/rc_types
          let doc = readFile(paramStr(1))
          let depFile = paramStr(2)
          let m = acceptContractSet(doc).get.primary.model
          let c = LogosNSModuleConfigurationSchemaCommitment(
            schema_root: @(schemaRoot(m)),
            schema_subtree_root: @(declarationRoot(m, m.find("blockchain_config.root").get)),
          )
          let val = encodeCbor(cborMap(
            (cbor("deployment"), cborMap((cbor("file"), cbor(depFile)))),
            (cbor("network"), cborMap(
              (cbor("listen_host"), cbor("127.0.0.1")),
              (cbor("port"), cbor(30000'u64)),
              (cbor("nat"), cbor("static")),
              (cbor("external_address"), cbor("/ip4/127.0.0.1/udp/30000/quic-v1")),
            )),
            (cbor("blend"), cborMap((cbor("port"), cbor(30001'u64)))),
            (cbor("time"), cborMap((cbor("ntp_server"), cbor("127.0.0.1:9")))),
          ))
          let bytes = encode(LogosNSModuleConfigurationConfigurationInput(
            schema_commitment: c,
            value: val,
            value_revision: 1,
          )).get
          for b in bytes:
            stdout.write(toHex(b, 2).toLowerAscii)
          EOF
          CFG_HEX=$(nim c -r --hints:off --mm:orc --nimcache:$TMPDIR/nimcache-cfg -o:$TMPDIR/mkcfg \
            ./tests/mkcfg_tmp.nim \
            ${moduleLib}/share/logos-blockchain-module/blockchain_config.cddl \
            $PWD/fixtures/standalone-deployment-flat.yaml)
          rm -f ./tests/mkcfg_tmp.nim
          STATE_DIR=$TMPDIR/state
          mkdir -m 0700 "$STATE_DIR"
          ${lib.getExe lcnConform} check ${moduleLib}/lib/liblogos_blockchain_module${ext} \
            --module:blockchain_module \
            --desc:${moduleLib}/share/logos-blockchain-module/blockchain_module.lcnbd \
            --config:"$CFG_HEX" \
            --state-dir:"$STATE_DIR" \
            --only:exports,call_surface,dispatch,diagnostics,async_provider 2>&1 | tee $TMPDIR/conform.log
          runHook postBuild
        '';
        installPhase = ''
          cp $TMPDIR/conform.log $out
        '';
      };
    in
    {
      packages = {
        blockchain-module = moduleLib;
        blockchain-module-test = moduleTestLib;
      };
      checks =
        lib.listToAttrs (
          map (suite: {
            name = "blockchain-module-${suite}-orc";
            value = suiteCheck suite;
          }) suites
        )
        // {
          blockchain-module-cargo-tests = moduleCargoTests;
          blockchain-module-rust-lint = rustLintCheck;
          blockchain-module-binary-check = binaryCheck;
          blockchain-module-conform = conformCheck;
        };
    }
  );

  checks = {
    logos-blockchain-c-cargo-tests = cargoTests;
    logos-blockchain-utils-lcn-tests = lcnUtilsTests;
  }
  // (module.checks or { });
in
{
  packages = module.packages or { };
  inherit checks;
}
