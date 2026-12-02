{ config, lib, ... }:
let
  members = lib.listToAttrs (
    map (member: lib.nameValuePair member.name member) config.cargo.members
  );
in
{
  perSystem = _: {
    # The examples mode builds each example as one more binary of the crate.
    rust.crate2nixCrateAttributes =
      { attrs, crate, ... }:
      lib.mkIf (crate.mode == "examples" && crate.isMember) {
        crateBin = (attrs.crateBin or [ ]) ++ members.${crate.name}.examples;
      };
  };
}
