{ inputs, ... }:
{
  imports = [ inputs.flake-parts.flakeModules.easyOverlay ];

  perSystem =
    { config, ... }:
    {
      # pkgs.turboshard is the binary built against the newest turbo pin.
      overlayAttrs.turboshard = config.packages.default;
    };
}
