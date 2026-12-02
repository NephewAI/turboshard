{ config, lib, ... }:
let
  inherit (config.turboshard) bannedCrates crateDependencies;
  newest = lib.last config.turboPins;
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
          (config.rustToolchainFor newest)
          pkgs.jq
        ];
        env = {
          BANNED = builtins.toJSON bannedCrates;
          ALLOWED = builtins.toJSON crateDependencies;
          PROGRAM = "${./check.jq}";
        };
        args = [ "${config.rust.workspace.manifestsFor newest}" ];
      };
    };
}
