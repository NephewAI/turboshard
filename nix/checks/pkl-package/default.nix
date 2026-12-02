{
  perSystem =
    { config, pkgs, ... }:
    let
      # The two examples the check runs.
      examples = config.rust.buildMember {
        name = "turboshard";
        mode = "examples";
      };
    in
    {
      # The Pkl twins render through the package to what the YAML says.
      checks.pkl-package = config.scripts.run {
        name = "pkl-package";
        file = ./check.sh;
        runtimeInputs = [
          pkgs.diffutils
          pkgs.pkl
        ];
        args = [
          "${examples}/bin/generate"
          "${examples}/bin/load"
          "${../../../examples}"
        ];
      };
    };
}
