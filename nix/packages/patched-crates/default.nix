{
  perSystem =
    { config, pkgs, ... }:
    {
      # What Cargo.toml's patched path dependencies point at, one link each.
      packages.patched-crates = pkgs.linkFarm "patched-crates" [
        {
          name = "bolero-0.13.4-patched";
          path = config.packages.patched-bolero;
        }
        {
          name = "ghactions-core-0.20.0-patched";
          path = config.packages.patched-ghactions-core;
        }
        {
          name = "ghactions-derive-0.20.0-patched";
          path = config.packages.patched-ghactions-derive;
        }
        {
          name = "turborepo-patched";
          path = config.packages.patched-turborepo;
        }
      ];
    };
}
