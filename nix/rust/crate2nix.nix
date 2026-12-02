{ config, lib, ... }:
let
  inherit (config) cargo turboPins;
  newest = lib.last turboPins;
  root = ../..;
  members = lib.listToAttrs (
    map (member: lib.nameValuePair member.name member) cargo.members
  );
  isNewest = pin: pin.version == newest.version;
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

      lockedCrates =
        pin: lib.unique (lib.catAttrs "name" (lib.importTOML pin.lock).package);

      # Overrides for crates that read the given mode's member sources.
      crateOverridesFor =
        pin: mode: p:
        lib.genAttrs (lockedCrates pin) (
          name: attrs:
          removeAttrs (cfg.crate2nixCrateAttributes {
            inherit attrs pin mode;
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

      # Cross builds use wild only for the binary, as scripts run natively.
      usesWild =
        p: crate:
        cfg.wild
        && (
          p.stdenv.hostPlatform.config == p.stdenv.buildPlatform.config
          || crate.crateName == "turboshard"
        );

      mkBuildRustCrate =
        pin: p:
        let
          toolchain = config.rustToolchainFor pin;
          plain = p.buildRustCrate.override {
            rustc = toolchain;
            cargo = toolchain;
            clippy = toolchain;
            defaultCrateOverrides = crateOverridesFor pin "build" p;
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

      # crate2nix calls this per package set, so one native builder is shared.
      nativeBuilders = lib.listToAttrs (
        map (pin: {
          name = pin.version;
          value = mkBuildRustCrate pin pkgs;
        }) turboPins
      );
      buildRustCrateFor =
        pin: p:
        if
          p.stdenv.hostPlatform.config == pkgs.stdenv.hostPlatform.config
          && p.stdenv.buildPlatform.config == pkgs.stdenv.buildPlatform.config
        then
          nativeBuilders.${pin.version}
        else
          mkBuildRustCrate pin p;

      cargoNixFor =
        pin: p:
        p.callPackage pin.cargoNix {
          buildRustCrateForPkgs = buildRustCrateFor pin;
        };

      # A dev dependency on itself, for a feature, is a cycle: tests enable it.
      selfDevelopment =
        crates: name:
        lib.filter (dependency: dependency.packageId == name) (
          crates.${name}.devDependencies or [ ]
        );

      # Features resolve once per member and mode, then checks share them.
      builtOn =
        pin: p:
        let
          inherit (cargoNixFor pin p) internal;
          selfOf = selfDevelopment internal.crates;
          extra = n: lib.concatMap (d: d.features or [ ]) (selfOf n);
          testOnly = mode: xs: if mode == "test" then xs else [ ];
          base = internal.crates;
          configsOf = mode: n: if mode == "test" then withoutSelf n else base;
          withoutSelf =
            name:
            internal.crates
            // {
              ${name} = internal.crates.${name} // {
                devDependencies = lib.subtractLists (selfOf name) (
                  internal.crates.${name}.devDependencies or [ ]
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
              buildRustCrateForPkgsFunc = buildRustCrateFor pin;
            }
          )
        ) members;

      native = lib.listToAttrs (
        map (pin: {
          name = pin.version;
          value = builtOn pin pkgs;
        }) turboPins
      );

      builtFor =
        pin: p:
        let
          cached = native.${pin.version};
        in
        if p == pkgs then cached else builtOn pin p;

      buildMember =
        {
          pin ? newest,
          p ? pkgs,
          name,
          mode ? "build",
        }:
        let
          built = builtFor pin p;
          graph = if mode == "build" then "build" else "test";
          crate = built.${name}.${graph}.crates.${name};
        in
        if mode != "build" then
          crate.override { crateOverrides = crateOverridesFor pin mode p; }
        else
          crate;

      sha256Of = path: builtins.hashFile "sha256" path;
      pinDir = pin: root + "/pins/${pin.version}";
      underscored = lib.replaceStrings [ "." ] [ "_" ];
      patchesDir = pin: "patches/turborepo/${pin.version}";
      patchLines =
        pin:
        map (
          patch: "${sha256Of patch}  ${patchesDir pin}/${baseNameOf patch}"
        ) pin.patches;
      manifestLine =
        member:
        let
          manifest = "${member.directory}/Cargo.toml";
        in
        "${sha256Of (root + "/${manifest}")}  ${manifest}";

      # What Cargo.nix is generated from, which the check recomputes.
      inputsFor =
        pin:
        lib.concatLines (
          [
            "${sha256Of pin.lock}  Cargo.lock"
            "${sha256Of (root + "/Cargo.toml")}  Cargo.toml"
          ]
          ++ map manifestLine (
            lib.sort (
              a: b: "${a.directory}/Cargo.toml" < "${b.directory}/Cargo.toml"
            ) cargo.members
          )
          ++ [ "${sha256Of pin.toolchain}  rust-toolchain.toml" ]
          ++ [
            "${sha256Of (pinDir pin + "/turborepo.hash")}  turborepo.hash"
          ]
          ++ patchLines pin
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
          (config.rustToolchainFor newest)
          pkgs.coreutils
          pkgs.git
        ];
        runtimeEnv.NEWEST_PIN = newest.version;
      };

      checks = lib.listToAttrs (
        map (pin: {
          name = "cargo-nix-up-to-date-${underscored pin.version}";
          value = config.scripts.run {
            name = "cargo-nix-up-to-date-${pin.version}";
            file = ./cargo-nix-up-to-date.sh;
            runtimeInputs = [ pkgs.diffutils ];
            args = [
              "${
                if isNewest pin then
                  root + "/Cargo.nix.inputs"
                else
                  root + "/pins/${pin.version}/Cargo.nix.inputs"
              }"
              "${builtins.toFile "cargo-nix-inputs" (inputsFor pin)}"
            ];
          };
        }) turboPins
      );
    };
}
