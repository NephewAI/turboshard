{ inputs, ... }:
{
  imports = [ inputs.flake-parts.flakeModules.easyOverlay ];

  perSystem =
    { config, ... }:
    {
      # pkgs.turboshard is the binary built against the pinned turbo.
      overlayAttrs.turboshard = config.packages.default;
    };
}
