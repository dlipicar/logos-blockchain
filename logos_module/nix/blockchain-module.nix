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
# - packages.logos-blockchain-c-static-test: the same with the `ci-release`
#   profile (LTO off) and the `lcn-test-hooks` feature, for test builds only.
#   The spike's F3 measured its crate rebuild 2.9 times faster on
#   framework.lan and 2.5 times on the Mac. The feature adds
#   `lb_test_stop_services` (T8) and the marker `lcn_test_hooks_blockchain_c`,
#   which no deployment output may hold;
# - checks.logos-blockchain-c-cargo-tests: the c-bindings crate's cargo tests,
#   the embedded start's and the test hooks' among them (§3.9).
{
  pkgs,
  crane,
  rustVersion,
  commonArgs,
}:
let
  lib = pkgs.lib;

  # rustc and cargo alone: the static library and the tests need no clippy or
  # rustfmt. Its own dependency builds, since the library's package uses the
  # `default` toolchain.
  toolchain = pkgs.rust-bin.stable.${rustVersion}.minimal;
  craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;

  argsFor =
    profile:
    commonArgs
    // {
      pname = "logos-blockchain-c-static";
      CARGO_PROFILE = profile;
    };

  # commonArgs' preBuild names the flake's commit for lb-version's build
  # script, a workspace crate the dependency build never compiles. Left in,
  # it would rebuild the dependencies at every commit.
  depsFor = profile: craneLib.buildDepsOnly (argsFor profile // { preBuild = ""; });

  # The feature names no dependency, so the dependency build is the same with
  # it and without it.
  testFeatures = "--features lcn-test-hooks";

  mkStatic =
    profile: features: passthru:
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
              ${features} --crate-type staticlib -- --print native-static-libs \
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

  static = mkStatic "release" "" { tests = checks; };
  staticTest = mkStatic "ci-release" testFeatures { };

  # The cargo tests read the standalone configs at run time, and the
  # deployment the era schedule it includes; the library's source filter
  # leaves them out.
  testSrc = lib.cleanSourceWith {
    src = commonArgs.src.origSrc;
    filter =
      path: type:
      commonArgs.src.filter path type
      || type == "directory"
      || lib.hasSuffix "/nodes/node/standalone-node-config.yaml" path
      || lib.hasSuffix "/nodes/node/standalone-deployment-config.yaml" path
      || lib.hasInfix "/nodes/node/era/" path;
  };

  cargoTests = craneLib.mkCargoDerivation (
    argsFor "ci-release"
    // {
      pname = "logos-blockchain-c-cargo-tests";
      src = testSrc;
      cargoArtifacts = depsFor "ci-release";
      doInstallCargoArtifacts = false;
      # No test sends NTP to a public server (stepN-3 plan §6). The lifecycle
      # tests start nodes from the standalone config, which names
      # pool.ntp.org; the Mac builds without a sandbox, so that request would
      # leave the machine. The embedded tests set the server themselves.
      postPatch = ''
        sed -i 's|^\(    server: \)pool\.ntp\.org:123$|\1127.0.0.1:9|' \
          nodes/node/standalone-node-config.yaml
        grep -q '^    server: 127\.0\.0\.1:9$' nodes/node/standalone-node-config.yaml
        if grep -rn 'ntp\.org' nodes/node/standalone-*.yaml; then
          echo "a test config still names a public NTP server" >&2
          exit 1
        fi
      '';
      buildPhaseCargoCommand = ''
        set -o pipefail
        cargo test --locked --profile ci-release -p logos-blockchain-c ${testFeatures} 2>&1 \
          | tee cargo-test.log
      '';
      installPhaseCommand = ''
        mkdir -p $out
        cp cargo-test.log $out/
      '';
    }
  );

  checks = {
    logos-blockchain-c-cargo-tests = cargoTests;
  };
in
{
  packages = {
    logos-blockchain-c-static = static;
    logos-blockchain-c-static-test = staticTest;
  };
  inherit checks;
}
