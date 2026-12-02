{ lib, ... }:
{
  perSystem =
    { config, ... }:
    let
      relocateBuildMetadata = config.scripts.executable {
        name = "relocate-build-metadata";
        file = ../relocate-build-metadata.sh;
      };
    in
    {
      rust.crate2nixCrateAttributes = _: {
        postInstall = "${lib.getExe relocateBuildMetadata} \"$lib\"";
      };
    };
}
