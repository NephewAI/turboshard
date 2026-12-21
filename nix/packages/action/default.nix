{ lib, ... }:
let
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
      binariesOf =
        host: cross:
        {
          x86_64-linux = [
            {
              name = "linux-x64";
              build = host;
            }
            {
              name = "linux-arm64";
              build = cross arm;
            }
          ];
        }
        .${system} or [ ];
      arm = pkgs.pkgsCross.aarch64-multiplatform-musl.pkgsStatic;

      assemble =
        name: host: cross:
        config.scripts.run {
          inherit name;
          file = ./assemble.sh;
          runtimeInputs = [ pkgs.brotli ];
          args = [
            "${host}/share/action/action.yml"
            "${root + "/action/index.ts"}"
            "${root + "/action/README.md"}"
            "${config.packages.expressions-helper}"
            (lib.optionalString hasGenerator "${generated}")
            "${config.packages.trace-shims}"
          ]
          ++ lib.concatMap (binary: [
            binary.name
            (lib.getExe binary.build)
          ]) (binariesOf host cross);
        };
    in
    {
      # The files a release commits as the action.
      packages.action =
        assemble "turboshard-action" config.turboshardStatic
          config.turboshardCrossFor;

      # The same files from the quick binaries, for test builds.
      packages.action-quick =
        assemble "turboshard-action-quick" config.turboshardQuickStatic
          config.turboshardQuickCrossFor;
    };
}
