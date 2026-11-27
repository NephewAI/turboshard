{ config, lib, ... }:
let
  inherit (config.turboshard) codeAnalysisLimits;
in
{
  perSystem =
    { config, pkgs, ... }:
    let
      rust-code-analysis-check = config.scripts.executable {
        name = "rust-code-analysis-check";
        file = ./check.sh;
        runtimeInputs = [
          pkgs.rust-code-analysis
          pkgs.jq
        ];
        runtimeEnv = {
          LIMITS = builtins.toFile "rust-code-analysis-limits.json" (
            builtins.toJSON codeAnalysisLimits
          );
          PROGRAM = "${./check.jq}";
        };
      };
    in
    {
      treefmt.settings.formatter.rust-code-analysis = {
        command = lib.getExe rust-code-analysis-check;
        includes = [ "*.rs" ];
      };
    };
}
