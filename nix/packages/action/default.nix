{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
  root = ../../..;
  hasGenerator = builtins.pathExists (
    root + "/crates/turboshard/examples/generate.rs"
  );
in
{
  perSystem =
    {
      config,
      pkgs,
      system,
      ...
    }:
    let
      # The schema and the Pkl package.
      generated = config.packages.turboshard-package;

      # x86_64-linux also cross compiles arm64, as StarSling runs only x64.
      binaries =
        {
          x86_64-linux = [
            {
              name = "linux-x64";
              build = config.turboshardFor newest;
            }
            {
              name = "linux-arm64";
              build = config.turboshardCrossFor arm newest;
            }
          ];
        }
        .${system} or [ ];
      arm = pkgs.pkgsCross.aarch64-multiplatform-musl.pkgsStatic;
    in
    {
      # The files a release commits as the action.
      packages.action = config.scripts.run {
        name = "turboshard-action";
        file = ./assemble.sh;
        args = [
          "${config.turboshardFor newest}/share/action/action.yml"
          "${root + "/action/index.ts"}"
          "${root + "/action/README.md"}"
          "${config.packages.expressions-helper}"
          (lib.optionalString hasGenerator "${generated}")
        ]
        ++ lib.concatMap (binary: [
          binary.name
          (lib.getExe binary.build)
        ]) binaries;
      };
    };
}
