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
      examples = config.rust.buildMember {
        name = "turboshard";
        mode = "examples";
      };

      # The schema and the Pkl package, which the config example writes.
      generated = config.scripts.run {
        name = "turboshard-generated";
        file = ./generate.sh;
        args = [ "${examples}/bin/generate" ];
      };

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
      # The files of the repository that lists the action.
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
