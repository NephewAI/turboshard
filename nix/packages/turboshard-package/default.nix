{
  perSystem =
    { config, pkgs, ... }:
    let
      examples = config.rust.buildMember {
        name = "turboshard";
        mode = "examples";
      };
      pantryPackage = "pkl-pantry/org.json_schema.contrib@1.2.6";
      pantry = "package://pkg.pkl-lang.org/${pantryPackage}";

      # Pantry and what it imports, fetched with a pinned hash.
      pantryCache = config.scripts.run {
        name = "pantry-cache";
        file = ./fetch.sh;
        runtimeInputs = [ pkgs.pkl ];
        env = {
          outputHashMode = "recursive";
          outputHashAlgo = "sha256";
          outputHash = "sha256-8xxUk6/cevtCEgnoW1qkX/ngoobQWdnE07wx2pUvoyw=";
        };
        args = [ pantry ];
      };
    in
    {
      packages.pantry-cache = pantryCache;

      # The schema, the PklProject, and the Pkl modules that wrap them.
      packages.turboshard-package = config.scripts.run {
        name = "turboshard-package";
        file = ./build.sh;
        runtimeInputs = [
          pkgs.pkl
          pkgs.perl
        ];
        args = [
          "${examples}/bin/generate"
          "${pantryCache}"
          "${../../../pkl/TurboShard.pkl}"
          pantry
        ];
      };
    };
}
