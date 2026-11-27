{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
  pins = ../../../pins;
in
{
  perSystem =
    { config, ... }:
    {
      # The newest pin's lock is a link to the root one, so they cannot differ.
      checks.newest-pin-is-root = config.scripts.run {
        name = "newest-pin-is-root";
        file = ./check.sh;
        args = [
          "${lib.fileset.toSource {
            root = pins;
            fileset = pins;
          }}"
          newest.version
        ];
      };
    };
}
