{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
in
{
  perSystem =
    { config, ... }:
    {
      # The root Cargo.lock is the newest pin's, so builds and checks agree.
      checks.newest-pin-is-root = config.scripts.run {
        name = "newest-pin-is-root";
        file = ./check.sh;
        args = [
          "${../../../Cargo.lock}"
          "${newest.lock}"
          newest.version
        ];
      };
    };
}
