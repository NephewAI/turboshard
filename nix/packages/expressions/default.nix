{
  perSystem =
    { config, pkgs, ... }:
    let
      root = ../../..;
      # The helper's npm packages, from its one lockfile.
      nodeModules = pkgs.importNpmLock.buildNodeModules {
        npmRoot = root + "/action";
        nodejs = pkgs.nodejs_24;
      };
    in
    {
      # The helper script beside its node_modules, as the action ships it.
      packages.expressions-helper = config.scripts.run {
        name = "turboshard-expressions";
        file = ./helper.sh;
        args = [
          "${nodeModules}/node_modules"
          "${root + "/action/expressions.ts"}"
        ];
      };

      # The helper and launcher type-check under strict TypeScript.
      checks.expressions-types = config.scripts.run {
        name = "expressions-types";
        file = ./typecheck.sh;
        runtimeInputs = [ pkgs.typescript ];
        args = [
          "${root + "/action/tsconfig.json"}"
          "${root + "/action/package.json"}"
          "${nodeModules}/node_modules"
          "expressions.ts"
          "${root + "/action/expressions.ts"}"
          "index.ts"
          "${root + "/action/index.ts"}"
          "contract-js.ts"
          "${root + "/.github/actions/contract/js/index.ts"}"
          "contract-post.ts"
          "${root + "/.github/actions/contract/post/index.ts"}"
        ];
      };
    };
}
