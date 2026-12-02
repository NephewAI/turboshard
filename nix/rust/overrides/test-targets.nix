{ config, lib, ... }:
let
  members = lib.listToAttrs (
    map (member: lib.nameValuePair member.name member) config.cargo.members
  );
in
{
  perSystem = _: {
    # buildRustCrate finds only tests/*.rs, so the [[test]] paths build here.
    rust.crate2nixCrateAttributes =
      { crate, ... }:
      let
        targets = members.${crate.name}.manifest.test or [ ];
        build = target: "build_bin_test ${target.name} ${target.path}";
      in
      lib.mkIf (crate.mode == "test" && crate.isMember && targets != [ ]) {
        postBuild = lib.concatStringsSep "\n" (
          [ "if [ -n \"$buildTests\" ]; then mkdir -p target/bin" ]
          ++ map build targets
          ++ [ "fi" ]
        );
      };
  };
}
