_:
let
  root = ../../..;
in
{
  perSystem =
    {
      config,
      lib,
      pkgs,
      ...
    }:
    let
      clippyConfig = lib.fileset.toSource {
        inherit root;
        fileset = root + "/clippy.toml";
      };

      # The member's own lints at deny, tests included.
      clippy =
        member: drv:
        (drv.override {
          useClippy = true;
          release = false;
          capLints = "forbid";
          inherit (member) lints;
          extraRustcOpts = [
            "-D"
            "warnings"
          ];
        }).overrideAttrs
          { CLIPPY_CONF_DIR = clippyConfig; };
    in
    {
      rust.crateChecks.clippy.check =
        member:
        let
          args = { inherit (member) name; };
        in
        pkgs.linkFarm "clippy-${member.name}" {
          build = clippy member (config.rust.buildMember args);
          tests = clippy member (config.rust.buildTests args);
        };
    };
}
