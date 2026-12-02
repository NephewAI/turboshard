{ lib, ... }:
{
  perSystem =
    { pkgs, ... }:
    {
      treefmt.settings.formatter.oxlint = {
        command = lib.getExe pkgs.oxlint;
        options = [ "--deny-warnings" ];
        includes = [ "*.ts" ];
      };
    };
}
