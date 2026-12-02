{
  lib,
  config,
  flake-parts-lib,
  ...
}:
let
  inherit (lib) mkOption types;
  members = lib.listToAttrs (
    map (member: lib.nameValuePair member.name member) config.cargo.members
  );

  # The check a crate check adds for one member, keyed `<check>-<member>`.
  pairFor =
    checkName: crateCheck: name: member:
    lib.nameValuePair "${checkName}-${name}" (crateCheck.check member);

  crateCheckType = types.submodule {
    options = {
      enable = mkOption {
        type = types.bool;
        default = true;
        description = "Whether to generate this check.";
      };
      appliesTo = mkOption {
        type = types.functionTo types.bool;
        default = _: true;
        description = "Selects the members that get this check.";
      };
      check = mkOption {
        type = types.functionTo types.package;
        description = "Builds the check for one member.";
      };
    };
  };
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption (
    { config, ... }:
    let
      cfg = config.rust;
    in
    {
      options.rust = {
        wild = mkOption {
          type = types.bool;
          default = true;
          description = "Whether crate builds link with wild.";
        };

        crate2nix = mkOption {
          type = types.package;
          readOnly = true;
          description = "The crate2nix that generates Cargo.nix.";
        };

        buildMember = mkOption {
          type = types.functionTo types.package;
          readOnly = true;
          description = ''
            A member's crate:
            `{ pin ? newest, p ? pkgs, name, mode ? "build" }`,
            where the mode `test` builds with the dev dependencies that its
            tests and doc tests need.
          '';
        };

        buildTests = mkOption {
          type = types.functionTo types.package;
          readOnly = true;
          description = ''
            A member's test binaries, built against the cached dependency
            derivations, in `tests/`: `{ name }`.
          '';
        };

        testSourceOf = mkOption {
          type = types.functionTo types.package;
          readOnly = true;
          description = ''
            The sources a member's tests are built and run from: the member
            and the files they read, for the newest pin.
          '';
        };

        workspaceMetadata = mkOption {
          type = types.package;
          readOnly = true;
          description = ''
            cargo metadata of the workspace, built from manifests and empty
            entry points so code edits keep it cached.
          '';
        };

        crateChecks = mkOption {
          type = types.attrsOf crateCheckType;
          default = { };
          description = ''
            Checks generated for each workspace member, named
            `<check>-<member>`.
          '';
        };
      };

      config.checks = lib.pipe cfg.crateChecks [
        (lib.filterAttrs (_: crateCheck: crateCheck.enable))
        (lib.mapAttrsToList (
          checkName: crateCheck:
          lib.pipe members [
            (lib.filterAttrs (_: crateCheck.appliesTo))
            (lib.mapAttrs' (pairFor checkName crateCheck))
          ]
        ))
        lib.mergeAttrsList
      ];
    }
  );
}
