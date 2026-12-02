{ lib, ... }:
{
  perSystem =
    { config, ... }:
    {
      # The tests read the expression helper where the action is named.
      rust.crate2nixCrateAttributes =
        { crate, ... }:
        lib.mkIf (crate.mode == "test" && crate.isMember) {
          TURBOSHARD_ACTION_DIR = "${config.packages.expressions-helper}";
        };
    };
}
