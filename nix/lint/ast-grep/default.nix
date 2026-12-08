{ lib, ... }:
let
  root = ../../..;
  rules = [
    (root + "/sgconfig.yml")
    (root + "/.ast-grep/rules")
  ];
  sourceOf =
    extra:
    "${lib.fileset.toSource {
      inherit root;
      fileset = lib.fileset.unions (rules ++ extra);
    }}";
in
{
  perSystem =
    { config, pkgs, ... }:
    {
      treefmt.settings.formatter.ast-grep = {
        command = lib.getExe pkgs.ast-grep;
        options = [ "scan" ];
        priority = 100;
        includes = [
          "*.rs"
          "*.nix"
          "*.sh"
        ];
        # The scoping fixtures break rules on purpose.
        excludes = [
          ".ast-grep/rule-tests/**"
          "Cargo.nix"
          "**/Cargo.nix"
        ];
      };

      # Every rule's valid and invalid cases, and the snapshots of what matches.
      checks.ast-grep-test = config.scripts.run {
        name = "ast-grep-test";
        file = ./test.sh;
        runtimeInputs = [ pkgs.ast-grep ];
        args = [
          (sourceOf [
            (root + "/.ast-grep/rule-tests")
          ])
        ];
      };

      # Scans a fixture tree, so the rules' files and ignores are exercised.
      checks.ast-grep-scoping = config.scripts.run {
        name = "ast-grep-scoping";
        file = ./scoping.sh;
        runtimeInputs = [
          pkgs.ast-grep
          pkgs.jq
          pkgs.diffutils
        ];
        args = [
          (sourceOf [
            (root + "/.ast-grep/rule-tests/scoping")
          ])
        ];
      };
    };
}
