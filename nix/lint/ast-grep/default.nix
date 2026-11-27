{ lib, ... }:
let
  root = ../../..;
in
{
  perSystem =
    { config, pkgs, ... }:
    {
      treefmt.settings.formatter.ast-grep = {
        command = lib.getExe pkgs.ast-grep;
        options = [ "scan" ];
        includes = [
          "*.rs"
          "*.nix"
          "*.sh"
        ];
      };

      # Every rule's valid and invalid cases, and the snapshots of what matches.
      checks.ast-grep-test = config.scripts.run {
        name = "ast-grep-test";
        file = ./test.sh;
        runtimeInputs = [ pkgs.ast-grep ];
        args = [
          "${lib.fileset.toSource {
            inherit root;
            fileset = lib.fileset.unions [
              (root + "/sgconfig.yml")
              (root + "/ast-grep-rules")
              (root + "/rule-tests")
            ];
          }}"
        ];
      };
    };
}
