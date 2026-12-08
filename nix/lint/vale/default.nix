{
  inputs,
  lib,
  flake-parts-lib,
  ...
}:
{
  options.perSystem = flake-parts-lib.mkPerSystemOption {
    options.vale.package = lib.mkOption {
      type = lib.types.package;
      readOnly = true;
      description = "Vale bundled with the Microsoft, Slop and STE styles.";
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      styles = config.scripts.run {
        name = "vale-styles";
        file = ./styles.sh;
        args = [
          "${inputs.vale-llm-slop}"
          "${./vocab}"
        ];
      };

      vale-check = config.scripts.executable {
        name = "vale-check";
        file = ./check.sh;
        runtimeInputs = [ config.vale.package ];
      };
    in
    {
      vale.package = pkgs.vale.withStyles (valeStyles: [
        valeStyles.microsoft
        styles
      ]);

      treefmt.settings.formatter.vale = {
        command = lib.getExe vale-check;
        includes = [
          "*.rs"
          "*.md"
          "*.yml"
          "*.yaml"
        ];
        # Rule tests hold code that breaks the rules on purpose.
        excludes = [ ".ast-grep/rule-tests/**" ];
      };
    };
}
