{
  perSystem =
    { config, pkgs, ... }:
    let
      root = ../../..;
      registry = "https://registry.npmjs.org/@actions/expressions/-";
      # GitHub's own expression library, as published to npm.
      library = pkgs.fetchurl {
        url = "${registry}/expressions-0.3.62.tgz";
        hash = builtins.concatStringsSep "" [
          "sha512-z3cIOc3phey4kAUZeVQaAlphewdR3UGp68wyC9KKypMGS4RYTi+jr/qxTz"
          "KGV+CI5HIb7WwJn/8yuORNyOuV2w=="
        ];
      };
    in
    {
      # The helper script beside its node_modules, as the action ships it.
      packages.expressions-helper = config.scripts.run {
        name = "turboshard-expressions";
        file = ./helper.sh;
        runtimeInputs = [
          pkgs.gnutar
          pkgs.gzip
        ];
        args = [
          "${library}"
          "${root + "/action/expressions.mjs"}"
        ];
      };
    };
}
