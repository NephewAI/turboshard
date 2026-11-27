{ config, lib, ... }:
let
  inherit (config) turboPins;
in
{
  perSystem =
    { config, ... }:
    let
      inherit (config.rust) workspace;

      checkFor =
        pin:
        config.scripts.run {
          name = "pin-lock-${pin.version}";
          file = ./check.sh;
          runtimeInputs = [ (config.rustToolchainFor pin) ];
          args = [
            "${workspace.srcFor pin}"
            "${(workspace.argsFor pin).cargoVendorDir}"
            pin.version
          ];
        };
    in
    {
      # Each pin's lock must resolve its own turbo, whichever pin is newest.
      checks = lib.listToAttrs (
        map (pin: {
          name = "pin-lock-${lib.replaceStrings [ "." ] [ "_" ] pin.version}";
          value = checkFor pin;
        }) turboPins
      );
    };
}
