{ config, lib, ... }:
let
  inherit (config) cargo turboPins;
  inherit (config.turboshard) armTarget;
in
{
  perSystem =
    { config, system, ... }:
    let
      # x86_64-linux also cross compiles arm64, as StarSling runs only x64.
      targets =
        {
          x86_64-linux = [
            {
              name = "linux-x64-musl";
              build = config.turboshardFor;
            }
            {
              name = "linux-arm64-musl";
              build = config.turboshardCrossFor armTarget;
            }
          ];
          # macOS and Windows assets come later, when a user needs them.
        }
        .${system} or [ ];

      assetArgs =
        target: pin:
        let
          version = "${cargo.package.version}+turbo.${pin.version}";
        in
        [
          "turboshard-${version}-${target.name}"
          (lib.getExe (target.build pin))
        ];
    in
    {
      # Every pin's binary per target, gzipped without timestamps.
      packages.release = config.scripts.run {
        name = "turboshard-release-${system}";
        file = ./release.sh;
        args = lib.concatMap (
          target: lib.concatMap (assetArgs target) turboPins
        ) targets;
      };
    };
}
