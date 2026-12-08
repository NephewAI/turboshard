{ config, ... }:
let
  inherit (config.turboshard) bannedCrates crateDependencies;
in
{
  perSystem =
    { config, pkgs, ... }:
    {
      # The planner names only its allowed crates; no crate names a banned one.
      checks.workspace-dependencies = config.scripts.run {
        name = "workspace-dependencies";
        file = ./check.sh;
        runtimeInputs = [
          config.rustToolchain
          pkgs.jq
        ];
        env = {
          BANNED = builtins.toJSON bannedCrates;
          ALLOWED = builtins.toJSON crateDependencies;
          PROGRAM = "${./check.jq}";
        };
        args = [ "${config.rust.workspace.manifests}" ];
      };
    };
}
