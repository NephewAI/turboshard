{
  perSystem =
    { pkgs, ... }:
    let
      # A crate as published, plus its one patch.
      patched =
        {
          pname,
          hash,
          patch,
        }:
        pkgs.applyPatches {
          name = "${pname}-0.20.0-patched";
          src = pkgs.fetchCrate {
            inherit pname hash;
            version = "0.20.0";
          };
          patches = [ patch ];
        };
      "sha256-G7vLvZB5YADiQiV2oOOvGSpguqDLsdXBwGZW88+YUTA=" = pkgs.lib.fakeHash;
    in
    {
      # A composite action's run step gets INPUT_* env and its outputs.
      packages.patched-ghactions-core = patched {
        pname = "ghactions-core";
        hash = "sha256-G7vLvZB5YADiQiV2oOOvGSpguqDLsdXBwGZW88+YUTA=";
        patch = ./core-input-env.patch;
      };
      packages.patched-ghactions-derive = patched {
        pname = "ghactions-derive";
        hash = "sha256-WV/ILgoRmBw1D1MHA0BqCl7df3EFWQvGsLyb6bEN+p0=";
        patch = ./derive-input-env.patch;
      };
    };
}
