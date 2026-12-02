{ lib, ... }:
{
  perSystem =
    { config, ... }:
    let
      # The crates that the dev shell links for Cargo.toml's path dependencies.
      sources = {
        bolero = config.packages.patched-bolero;
        ghactions-core = config.packages.patched-ghactions-core;
        ghactions-derive = config.packages.patched-ghactions-derive;
      };
      marker = ".enter-the-dev-shell/turborepo-patched/";
    in
    {
      rust.crate2nixCrateAttributes =
        {
          attrs,
          crate,
          pin,
          ...
        }:
        let
          origin = toString (attrs.src.origSrc or "");
        in
        lib.mkMerge [
          (lib.mkIf (sources ? ${crate.name}) { src = sources.${crate.name}; })
          # Turbo's crates build from its tree, as they inherit its workspace.
          (lib.mkIf (lib.hasInfix marker origin) {
            src = config.turborepoFor pin;
            workspace_member = lib.last (lib.splitString marker origin);
          })
        ];
    };
}
