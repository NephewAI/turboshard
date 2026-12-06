{
  perSystem =
    { pkgs, ... }:
    {
      # bolero as published, plus the patch below.
      packages.patched-bolero = pkgs.applyPatches {
        name = "bolero-0.13.4-patched";
        src = pkgs.fetchCrate {
          pname = "bolero";
          version = "0.13.4";
          hash = "sha256-d2XZV6ITkZWuV1h3FX+Y24CqBQanSTO/OeADCr3Pp/g=";
        };
        # A pinned seed seeds each iteration; with_iterations caps env.
        patches = [ ./bolero.patch ];
      };
    };
}
