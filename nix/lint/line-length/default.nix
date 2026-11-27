{ lib, ... }:
{
  perSystem =
    { pkgs, ... }:
    {
      treefmt.settings.formatter.line-length = {
        command = lib.getExe pkgs.editorconfig-checker;
        # Applies to every file; limits and exemptions live in `.editorconfig`.
        includes = [ "*" ];
      };
    };
}
