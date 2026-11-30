# The blockchain module's Nix (logos-core-nim's tier5-plans/stepN-3-plan.md
# §4.1). flake.nix only calls this file, so logos_module/ moves to the module's
# own repository unchanged.
#
# Returns { packages; checks; }. The checks are also the static package's
# `passthru.tests`, which is how flake.nix, whose package arguments live inside
# `packages`, reaches them for its `checks` output.
#
# - packages.logos-blockchain-c-static: the C binding as a static library
#   (G419), release profile (fat LTO, one codegen unit), for the artifact;
# - packages.logos-blockchain-c-static-test: the same source with the
#   `ci-release` profile (LTO off), for test builds only. The spike's F3
#   measured its crate rebuild 2.9 times faster on framework.lan and 2.5 times
#   on the Mac. The library is upstream's as it is (the owner's rule of
#   2026-11-22), so both archives hold the same entries;
# - checks.logos-blockchain-c-cargo-tests: the c-bindings crate's own cargo
#   tests (§3.9).
#
# With `logosCore` (the logos-core-nim flake input; N-3.2):
# - packages.blockchain-module: the module library (orc, release), linked
#   against the release archive with the kit's export list (§3.8). Its build
#   also checks that generated/ is what lcn-gen writes;
# - checks.blockchain-module-<suite>-<orc|refc|orcrelease>: the module's
#   suites (logos_module/README.md, Tests), each in its own derivation. T1
#   checks the package itself;
# - checks.blockchain-module-lint-callbacks: lcn-gen's callback lint over the
#   module's sources and generated/ (logos-core-nim DECISIONS G467; N-5.4):
#   every C-callable procedure is marked, a kit entry or exempt with a reason.
{
  pkgs,
  crane,
  rustVersion,
  commonArgs,
  logosSdkCommon ? null,
  logosSdk ? null,
  logosCore ? null,
  logosdNim ? null,
}:
let
  lib = pkgs.lib;

  # rustc and cargo alone: the static library and the tests need no clippy or
  # rustfmt. Its own dependency builds, since the library's package uses the
  # `default` toolchain.
  toolchain = pkgs.rust-bin.stable.${rustVersion}.minimal;
  craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;

  # The library's source without this directory, nor the module's own test of
  # the library (utils/tests/, lcnUtilsTests below). crane's filter keeps every
  # directory, empty, so each directory the module gains or loses (tests/,
  # generated/) would change the Rust packages' source and rebuild them. The
  # dependency builds are not affected: crane's dummy source keeps only the
  # directories that hold Cargo files.
  notModule =
    path: type:
    !(
      type == "directory"
      && (lib.hasSuffix "/logos_module" path || lib.hasSuffix "/utils/tests" path)
    );
  rustSrc = lib.cleanSourceWith {
    src = commonArgs.src;
    filter = notModule;
  };

  argsFor =
    profile:
    commonArgs
    // {
      src = rustSrc;
      pname = "logos-blockchain-c-static";
      CARGO_PROFILE = profile;
    };

  # commonArgs' preBuild names the flake's commit for lb-version's build
  # script, a workspace crate the dependency build never compiles. Left in,
  # it would rebuild the dependencies at every commit.
  depsFor = profile: craneLib.buildDepsOnly (argsFor profile // { preBuild = ""; });

  mkStatic =
    profile: passthru:
    let
      args = argsFor profile;
    in
    craneLib.mkCargoDerivation (
      args
      // {
        cargoArtifacts = depsFor profile;
        # The package is the archive, the header and the link line; the
        # cargo target crane would archive beside them (840 MB) stays out.
        doInstallCargoArtifacts = false;
        inherit passthru;
        # `--crate-type staticlib` overrides the manifest's cdylib for this
        # one invocation, so the manifest is unchanged (G419). rustc prints
        # the system libraries a static link needs; they are installed with
        # the archive for the module's link line.
        buildPhaseCargoCommand = ''
          if ! cargo rustc --locked --profile ${profile} -p logos-blockchain-c \
              --crate-type staticlib -- --print native-static-libs \
              2> cargo-stderr.log; then
            cat cargo-stderr.log >&2
            exit 1
          fi
          cat cargo-stderr.log >&2
        '';
        installPhaseCommand = ''
          mkdir -p $out/lib $out/include $out/nix-support
          cp target/${profile}/liblogos_blockchain.a $out/lib/
          cp c-bindings/logos_blockchain.h $out/include/
          grep -o 'native-static-libs: .*' cargo-stderr.log \
            | sed 's/^native-static-libs: //' > $out/nix-support/native-static-libs
          test -s $out/nix-support/native-static-libs
        '';
      }
    );

  static = mkStatic "release" { tests = checks; };
  staticTest = mkStatic "ci-release" { };

  # The cargo tests read the standalone configs at run time, and the
  # deployment the era schedule it includes; the library's source filter
  # leaves them out.
  testSrc = lib.cleanSourceWith {
    src = commonArgs.src.origSrc;
    filter =
      path: type:
      notModule path type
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
      # No test sends NTP to a public server or anything to the LAN's router
      # (stepN-3 plan §6). The library's own lifecycle tests start nodes from
      # the standalone config as it is: pool.ntp.org, the swarm and blend on
      # 0.0.0.0 and NAT traversal (a gateway lookup, and PCP, NAT-PMP or UPnP
      # once autonat fails). The Mac builds without a sandbox, so the copy the
      # tests read is moved to loopback with static NAT.
      postPatch = ''
        f=nodes/node/standalone-node-config.yaml
        sed -i \
          -e 's|^\(    server: \)pool\.ntp\.org:123$|\1127.0.0.1:9|' \
          -e 's|^\(      host: \)0\.0\.0\.0$|\1127.0.0.1|' \
          -e 's|^\(      listening_address: /ip4/\)0\.0\.0\.0/|\1127.0.0.1/|' \
          -e 's|^\(      listening_interface: \)0\.0\.0\.0$|\1127.0.0.1|' \
          -e '/^      nat:$/,/^    initial_peers:/{/^    initial_peers:/!d}' \
          $f
        sed -i 's|^    initial_peers:|      nat:\n        type: static\n        external_address: /ip4/127.0.0.1/udp/3000/quic-v1\n&|' $f
        grep -q '^    server: 127\.0\.0\.1:9$' $f
        grep -q '^      host: 127\.0\.0\.1$' $f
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

  # G441: what the module's rule for a deployment file with `sha256` set
  # stands on, in the library's YAML loader (utils/tests/lcn_deployment.rs):
  # the spellings it resolves as the include tag, and the module's flattened
  # standalone deployment loading as the original. Its own source, so the
  # packages and the cargo tests above stay as they are.
  lcnUtilsSrc = lib.cleanSourceWith {
    src = commonArgs.src.origSrc;
    filter =
      path: type:
      if lib.hasSuffix "/logos_module" path || lib.hasInfix "/logos_module/" path then
        lib.hasSuffix "/logos_module" path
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

  # The module (N-3.2), from the split Logos Core repos: logos-sdk-common (Nim
  # helpers, logos_sdk_common), logos-sdk-nim (Nim, lcn-gen, logos_sdk),
  # logos-core-nim (locked Nim dependencies, core sources/testing), and
  # logosd-nim (logosd, logosctl, daemon sources/support for T9).
  module = lib.optionalAttrs (
    logosSdkCommon != null && logosSdk != null && logosCore != null && logosdNim != null
  ) (
    let
      sdkPkgs = logosSdk.packages.${pkgs.stdenv.hostPlatform.system};
      daemonPkgs = logosdNim.packages.${pkgs.stdenv.hostPlatform.system};
      lcnGen = sdkPkgs.lcn-gen;
      deps = import "${logosSdkCommon}/nix/nimble-deps.nix" {
        inherit (pkgs) lib fetchgit;
        lockFile = "${logosCore}/nimble.lock";
        hashesFile = "${logosCore}/nix/nimble-deps.json";
        overrides = {
          logos_sdk_common = logosSdkCommon;
          logos_sdk = logosSdk;
        };
      };
      nimDerivation = pkgs.callPackage "${logosSdkCommon}/nix/nim-derivation.nix" {
        inherit deps;
        inherit (sdkPkgs) nim;
      };
      ext = if pkgs.stdenv.isDarwin then ".dylib" else ".so";
      exportsFlag =
        if pkgs.stdenv.isDarwin then
          "--passL:-Wl,-exported_symbols_list,generated/blockchain_module_kit.exports"
        else
          "--passL:-Wl,--version-script=generated/blockchain_module_kit.map";
      # The module and what its suites read of the library: the standalone
      # deployment and config, and the era schedule the deployment includes.
      src = lib.fileset.toSource {
        root = ../..;
        fileset = lib.fileset.unions [
          (lib.fileset.difference ../. ./.)
          ../../nodes/node/standalone-node-config.yaml
          ../../nodes/node/standalone-deployment-config.yaml
          ../../nodes/node/era
        ];
      };
      # test_units also checks the module's copies against the library's
      # sources: the environment names its node and C binding declare, and the
      # wallet's refusal texts. Its check alone gets them, so the package's
      # source stays the module's.
      unitsSrc = lib.fileset.toSource {
        root = ../..;
        fileset = lib.fileset.unions [
          (lib.fileset.difference ../. ./.)
          ../../nodes/node/standalone-node-config.yaml
          ../../nodes/node/standalone-deployment-config.yaml
          ../../nodes/node/era
          ../../nodes/node/binary/src
          ../../c-bindings/src
          ../../wallet/src/error.rs
        ];
      };
      env = ''
        export LCN_SDK_COMMON=${logosSdkCommon} LCN_SDK=${logosSdk}
        export LCN_CORE=${logosCore} LCN_DAEMON=${logosdNim}
        export LCN_NIMBLE_PATHS=$PWD/nimble.paths
        export LCN_GEN=${lib.getExe lcnGen}
        cd logos_module
        # No test sends NTP to a public server (stepN-3 plan §6).
        grep -q 'offlineNtp\* = "127.0.0.1:9"' tests/support/loopback.nim
        if grep -rn 'ntp\.org' tests ./*.nim; then
          echo "a suite names a public NTP server" >&2
          exit 1
        fi
      '';

      moduleLib = nimDerivation {
        pname = "blockchain-module";
        version = "0.1.0";
        inherit src;
        buildPhase = ''
          runHook preBuild
          ${env}
          $LCN_GEN kit --confined --async-api --configuration:blockchain_config.cddl \
            --configuration-root:blockchain_config.root --out:$TMPDIR/generated \
            --extends:contracts/v1.cddl blockchain_module.cddl
          diff -r $TMPDIR/generated generated
          nim c --hints:off --app:lib --mm:orc -d:release -d:noSignalHandler \
            --import:logos_sdk_common/base/hostsignals --nimMainPrefix:liblbm \
            -d:lbmLib=${static} ${exportsFlag} --nimcache:$TMPDIR/nimcache \
            -o:build/libblockchain_module${ext} blockchain_impl.nim
          runHook postBuild
        '';
        installPhase = ''
          install -Dm755 build/libblockchain_module${ext} $out/lib/libblockchain_module${ext}
        '';
      };

      suites = [
        "units"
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
        "events_v2"
        "reads"
        "spending"
        "long_calls"
        "channels"
        "two_nodes"
        "keys"
      ];
      variants = {
        orc = "--mm:orc";
        refc = "--mm:refc";
        orcrelease = "--mm:orc -d:release";
      };
      # T9 (N-3.3) runs logosd-nim's packaged programs: an orc release logosd and
      # logosctl, its Module Host and lcn_call. The sandbox cannot build core's
      # test builds, which go into the checkout. The Module Host runs from
      # a copy: the sandbox shows the store as owned by nobody, which G272
      # refuses for a Module Host (daemon's logosd-smoke does the same). Under
      # refc the case skips (G277).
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
        suite: variant:
        nimDerivation {
          pname = "blockchain-module-${suite}-${variant}";
          version = "0.1.0";
          src = if suite == "units" then unitsSrc else src;
          nativeBuildInputs = lib.optionals pkgs.stdenv.isLinux [ pkgs.binutils ];
          buildPhase = ''
            runHook preBuild
            ${env}
            ${lib.optionalString (suite == "hosted") hostedEnv}
            export LBM_LIB_TEST=${staticTest} LBM_ARTIFACT=${moduleLib}/lib/libblockchain_module${ext}
            export LBM_BUILD_DIR=$TMPDIR/kit LBM_SCRATCH=$TMPDIR/scratch
            nim c -r --hints:off ${variants.${variant}} --nimcache:$TMPDIR/nimcache \
              -o:$TMPDIR/test_${suite} tests/test_${suite}.nim
            runHook postBuild
          '';
        };
      # [G464-G467] The suites are not linted: their stubs stand in for the
      # Runtime's side of the bindings.
      lintCallbacks = pkgs.runCommand "blockchain-module-lint-callbacks" { } ''
        cd ${src}/logos_module
        ${lib.getExe lcnGen} lint-callbacks --self-test
        ${lib.getExe lcnGen} lint-callbacks ./*.nim generated
        touch $out
      '';
    in
    {
      packages.blockchain-module = moduleLib;
      checks =
        lib.listToAttrs (
          lib.concatMap (
            suite:
            map (variant: {
              name = "blockchain-module-${suite}-${variant}";
              value = suiteCheck suite variant;
            }) (lib.attrNames variants)
          ) suites
        )
        // {
          blockchain-module-lint-callbacks = lintCallbacks;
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
  packages = {
    logos-blockchain-c-static = static;
    logos-blockchain-c-static-test = staticTest;
  }
  // (module.packages or { });
  inherit checks;
}
