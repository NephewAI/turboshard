{ config, lib, ... }:
let
  inherit (config) cargo;
  newest = lib.last config.turboPins;
  root = ../../..;
  optional = path: lib.fileset.maybeMissing (root + "/${path}");

  # What the tests read besides the member: fixtures, examples and the action.
  sharedFiles = lib.fileset.unions (
    map optional [
      ".github/actions"
      "action"
      "examples"
      "schema"
      "tests/e2e"
      "tests/fixtures"
    ]
  );

  # Crates whose derive macros read a file of the action.
  entrypoints.turboshard = "action/index.ts";
  entrypointOf =
    member:
    lib.fileset.unions (
      lib.optional (entrypoints ? ${member.name}) (
        root + "/${entrypoints.${member.name}}"
      )
    );

  testFiles = lib.fileset.unions (map (member: member.testFiles) cargo.members);

  # Members that read turbo's tree through a link beside the sources.
  readsTurborepo = [
    "turboshard-parity"
    "turboshard-turbo"
  ];
in
{
  perSystem =
    { config, ... }:
    let
      # Dependents leave out the tests, so a test edit rebuilds only the member.
      buildSource =
        member:
        lib.fileset.toSource {
          inherit root;
          fileset = lib.fileset.difference (lib.fileset.unions [
            member.path
            (entrypointOf member)
          ]) testFiles;
        };

      testSource =
        member:
        lib.fileset.toSource {
          inherit root;
          fileset = lib.fileset.unions [
            member.path
            sharedFiles
          ];
        };

      withTurborepo =
        pin: member: source:
        config.scripts.run {
          inherit (source) name;
          file = ./link-turborepo.sh;
          args = [
            "${source}"
            "${config.turborepoFor pin}"
            (if member.name == "turboshard-parity" then "copy" else "link")
          ];
        };

      # The tests read the action.yml that the derive wrote while building.
      withActionYml =
        pin: source:
        let
          built =
            (config.rust.buildMember {
              inherit pin;
              name = "turboshard";
            }).overrideAttrs
              (old: {
                postInstall = lib.concatStringsSep "\n" [
                  (old.postInstall or "")
                  "install -D action/action.yml $out/share/action/action.yml"
                ];
              });
        in
        config.scripts.run {
          inherit (source) name;
          file = ./add-action-yml.sh;
          args = [
            "${source}"
            "${built}/share/action/action.yml"
          ];
        };

      sourceOf =
        pin: mode: member:
        let
          source = (if mode == "build" then buildSource else testSource) member;
          withAction =
            if mode == "test" && entrypoints ? ${member.name} then
              withActionYml pin source
            else
              source;
        in
        if lib.elem member.name readsTurborepo then
          withTurborepo pin member withAction
        else
          withAction;

      members = lib.listToAttrs (
        map (member: lib.nameValuePair member.name member) cargo.members
      );
    in
    {
      rust.testSourceOf = sourceOf newest "test";

      rust.crate2nixCrateAttributes =
        {
          crate,
          pin,
          ...
        }:
        let
          member = members.${crate.name};
          src = sourceOf pin crate.mode member;
        in
        lib.mkIf (members ? ${crate.name}) {
          inherit src;
          workspace_member = member.directory;
          preBuild = lib.concatStringsSep "\n" (
            # ghactions' derive reads its entrypoint relative to the crate.
            lib.optional (
              entrypoints ? ${member.name}
            ) "mkdir -p action; cp ../../${entrypoints.${member.name}} action/"
            # The tests read their files beside this directory at run time.
            ++ lib.optional (
              crate.mode == "test"
            ) "export CARGO_MANIFEST_DIR=${src}/${member.directory}"
          );
        };
    };
}
