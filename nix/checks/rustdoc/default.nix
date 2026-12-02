{ lib, ... }:
{
  perSystem =
    { config, ... }:
    {
      # The docs build, and a link to a missing item is an error.
      rust.crateChecks.rustdoc = {
        appliesTo = member: member.hasLibrary;
        check =
          member:
          ((config.rust.buildMember { inherit (member) name; }).override {
            capLints = "forbid";
          }).overrideAttrs
            {
              postBuild = lib.concatStringsSep " " [
                "source ${../../rust/rustdoc-hook.sh}"
                "-D rustdoc::broken_intra_doc_links -o target/doc"
              ];
            };
      };
    };
}
