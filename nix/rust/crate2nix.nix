{ config, lib, ... }:
let
  inherit (config) cargo turbo;
  root = ../..;
  members = lib.listToAttrs (
    map (member: lib.nameValuePair member.name member) cargo.members
  );
in
{
  perSystem =
    {
      config,
      pkgs,
      inputs',
      ...
    }:
    let
      cfg = config.rust;
      crate2nix = inputs'.crate2nix.packages.default;

      lockedCrates = lib.unique (
        lib.catAttrs "name" (lib.importTOML (root + "/Cargo.lock")).package
      );

      # Overrides for crates that read the given mode's member sources.
      crateOverridesFor =
        mode: p:
        lib.genAttrs lockedCrates (
          name: attrs:
          removeAttrs (cfg.crate2nixCrateAttributes {
            inherit attrs mode;
            pkgs = p;
            crate = {
              inherit name mode;
              isMember = members ? ${name};
            };
          }) [ "_module" ]
        );

      # Musl targets link with crt-static, as the old RUSTFLAGS did.
      crtStatic = "-C target-feature=+crt-static";
      # Static builds abort on panic, but not proc-macros.
      abortOnPanic =
        crate: lib.optional (!(crate.procMacro or false)) "-C panic=abort";
      staticOptions =
        p: crate:
        lib.optionals p.stdenv.hostPlatform.isStatic (
          [ crtStatic ] ++ abortOnPanic crate
        );

      # Wild links ELF only, and cross builds use it only for the binary.
      usesWild =
        p: crate:
        cfg.wild
        && p.stdenv.hostPlatform.isLinux
        && (
          p.stdenv.hostPlatform.config == p.stdenv.buildPlatform.config
          || crate.crateName == "turboshard"
        );

      mkBuildRustCrate =
        p:
        let
          toolchain = config.rustToolchain;
          plain = p.buildRustCrate.override {
            rustc = toolchain;
            cargo = toolchain;
            clippy = toolchain;
            defaultCrateOverrides = crateOverridesFor "build" p;
          };
          wild = plain.override { stdenv = p.useWildLinker p.stdenv; };
        in
        crate:
        let
          staticFor = staticOptions p;
        in
        (if usesWild p crate then wild else plain) (
          crate
          // {
            extraRustcOpts = crate.extraRustcOpts or [ ] ++ staticFor crate;
            codegenUnits = 1;
          }
        );

      # Compares platforms, since == on package sets walks every attribute.
      sameTargets =
        p:
        p.stdenv.hostPlatform.config == pkgs.stdenv.hostPlatform.config
        && p.stdenv.buildPlatform.config == pkgs.stdenv.buildPlatform.config;

      # crate2nix calls this per package set, so one native builder is shared.
      nativeBuilder = mkBuildRustCrate pkgs;
      buildRustCrateFor =
        p: if sameTargets p then nativeBuilder else mkBuildRustCrate p;

      cargoNixFor =
        p:
        p.callPackage (root + "/Cargo.nix") {
          buildRustCrateForPkgs = buildRustCrateFor;
        };

      # A dev dependency on itself, for a feature, is a cycle: tests enable it.
      selfDevelopment =
        crates: name:
        lib.filter (dependency: dependency.packageId == name) (
          crates.${name}.devDependencies or [ ]
        );

      # Nix resolves looser than cargo, so external edges pin cargo's features.
      pinnedToCargo =
        crates:
        let
          resolved = id: crates.${id}.resolvedDefaultFeatures or [ ];
          pinEdge =
            edge:
            if members ? ${edge.packageId} then
              edge
            else
              edge
              // {
                features = resolved edge.packageId;
                usesDefaultFeatures = false;
              };
          kinds = [
            "dependencies"
            "buildDependencies"
            "devDependencies"
          ];
        in
        lib.mapAttrs (
          _: crate:
          crate
          // lib.mapAttrs (_: map pinEdge) (
            lib.getAttrs (lib.filter (k: crate ? ${k}) kinds) crate
          )
        ) crates;

      # Features resolve once per member and mode, then checks share them.
      builtOn =
        p:
        let
          base = pinnedToCargo (cargoNixFor p).internal.crates;
          inherit (cargoNixFor p) internal;
          selfOf = selfDevelopment base;
          extra = n: lib.concatMap (d: d.features or [ ]) (selfOf n);
          testOnly = mode: xs: if mode == "test" then xs else [ ];
          configsOf = mode: n: if mode == "test" then withoutSelf n else base;
          withoutSelf =
            name:
            base
            // {
              ${name} = base.${name} // {
                devDependencies = lib.subtractLists (selfOf name) (
                  base.${name}.devDependencies or [ ]
                );
              };
            };
        in
        lib.mapAttrs (
          name: _:
          lib.genAttrs [ "build" "test" ] (
            mode:
            internal.builtRustCratesWithFeatures {
              packageId = name;
              runTests = mode == "test";
              crateConfigs = configsOf mode name;
              features = [ "default" ] ++ testOnly mode (extra name);
              buildRustCrateForPkgsFunc = buildRustCrateFor;
            }
          )
        ) members;

      native = builtOn pkgs;

      builtFor = p: if sameTargets p then native else builtOn p;

      buildMember =
        {
          p ? pkgs,
          name,
          mode ? "build",
        }:
        let
          built = builtFor p;
          graph = if mode == "build" then "build" else "test";
          crate = built.${name}.${graph}.crates.${name};
        in
        if mode != "build" then
          crate.override { crateOverrides = crateOverridesFor mode p; }
        else
          crate;

      sha256Of = path: builtins.hashFile "sha256" path;

      # The turbo lines of Cargo.nix.inputs, which the script writes verbatim.
      turboInputLines = lib.concatLines [
        "${sha256Of turbo.toolchain}  rust-toolchain.toml"
        "${turbo.narHash}  turborepo"
      ];
      patchLines = map (
        patch: "${sha256Of patch}  patches/turborepo/${baseNameOf patch}"
      ) turbo.patches;
      manifestLine =
        member:
        let
          manifest = "${member.directory}/Cargo.toml";
        in
        "${sha256Of (root + "/${manifest}")}  ${manifest}";

      # What Cargo.nix is generated from, which the check recomputes.
      cargoNixInputs = lib.concatLines (
        [
          "${sha256Of (root + "/Cargo.lock")}  Cargo.lock"
          "${sha256Of (root + "/Cargo.toml")}  Cargo.toml"
        ]
        ++ map manifestLine (
          lib.sort (
            a: b: "${a.directory}/Cargo.toml" < "${b.directory}/Cargo.toml"
          ) cargo.members
        )
        ++ [ (lib.removeSuffix "\n" turboInputLines) ]
        ++ patchLines
        ++ [ "crate2nix ${lib.getVersion crate2nix}" ]
      );
    in
    {
      rust = {
        inherit crate2nix buildMember;

        buildTests =
          { name }:
          (buildMember {
            inherit name;
            mode = "test";
          }).override
            { buildTests = true; };
      };

      packages.regenerate-cargo-nix = config.scripts.executable {
        name = "regenerate-cargo-nix";
        file = ./regenerate-cargo-nix.sh;
        runtimeInputs = [
          crate2nix
          config.rustToolchain
          pkgs.coreutils
          pkgs.git
        ];
        runtimeEnv.TURBO_INPUT_LINES = turboInputLines;
      };

      checks.cargo-nix-up-to-date = config.scripts.run {
        name = "cargo-nix-up-to-date";
        file = ./cargo-nix-up-to-date.sh;
        runtimeInputs = [ pkgs.diffutils ];
        args = [
          "${root + "/Cargo.nix.inputs"}"
          "${builtins.toFile "cargo-nix-inputs" cargoNixInputs}"
        ];
      };
    };
}
