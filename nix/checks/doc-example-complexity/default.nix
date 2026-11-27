{ config, lib, ... }:
let
  inherit (config.turboshard) codeAnalysisLimits docExampleLineLimit;
  libraries = lib.filter (
    member: member.hasLibrary && lib.hasPrefix "crates/" member.directory
  ) config.cargo.members;
  newest = lib.last config.turboPins;
  root = ../../..;
in
{
  perSystem =
    { config, pkgs, ... }:
    let
      # rustdoc leaves cfg(test) modules out, so test files never hold examples.
      sourcesOf =
        member:
        lib.fileset.toSource {
          inherit root;
          fileset = root + "/${member.directory}";
        };

      checkFor =
        member:
        config.scripts.run {
          name = "doc-example-complexity-${member.package.name}";
          file = ./check.sh;
          runtimeInputs = [
            (config.rustToolchainFor newest)
            pkgs.rust-code-analysis
            pkgs.jq
          ];
          env = {
            LIMITS = builtins.toJSON codeAnalysisLimits;
            EXTRACT = "${./examples.jq}";
            OWN = "${./own.jq}";
            OVER_LINE_CAP = "${./over-line-cap.jq}";
            LINE_LIMIT = toString docExampleLineLimit;
            PROGRAM = "${../../lint/rust-code-analysis/check.jq}";
          };
          args = [
            "${sourcesOf member}"
            member.directory
          ];
        };
    in
    {
      # Doc examples meet the code's complexity limits and a line cap.
      checks = lib.listToAttrs (
        map (member: {
          name = "doc-examples-${member.package.name}";
          value = checkFor member;
        }) libraries
      );
    };
}
