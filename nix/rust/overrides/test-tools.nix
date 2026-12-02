{ lib, ... }:
{
  perSystem =
    { config, ... }:
    {
      # The tests bake in the build's PATH, so the tools they spawn come too.
      rust.crate2nixCrateAttributes =
        { crate, ... }:
        lib.mkIf (crate.mode == "test" && crate.isMember) {
          nativeBuildInputs = config.rust.nextest.testInputs;
        };
    };
}
