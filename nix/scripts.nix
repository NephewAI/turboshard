{ lib, flake-parts-lib, ... }:
let
  inherit (lib) mkOption types;
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption (
    { config, pkgs, ... }:
    let
      inherit (pkgs) writeShellApplication;
    in
    {
      options.scripts = {
        executable = mkOption {
          type = types.functionTo types.package;
          readOnly = true;
          description = ''
            Shellchecked executable from a script file, with gum on its PATH for
            logging:
            `{ name, file, runtimeInputs ? [ ], runtimeEnv ? { } }`.
          '';
        };

        run = mkOption {
          type = types.functionTo types.package;
          readOnly = true;
          description = ''
            Derivation that runs a script file with its output path as the first
            argument:
            `{ name, file, runtimeInputs ? [ ], env ? { }, args ? [ ] }`.
          '';
        };
      };

      config.scripts = {
        executable = lib.extendMkDerivation {
          constructDrv = fixedPoint: writeShellApplication (lib.fix fixedPoint);
          excludeDrvArgNames = [ "file" ];
          extendDrvArgs =
            _:
            {
              file,
              runtimeInputs ? [ ],
              ...
            }:
            {
              # Every script logs through gum.
              runtimeInputs = [ pkgs.gum ] ++ runtimeInputs;
              text = builtins.readFile file;
            };
        };

        run = lib.extendMkDerivation {
          constructDrv =
            fixedPoint:
            let
              attrs = lib.fix fixedPoint;
            in
            pkgs.runCommand attrs.name { inherit (attrs) env; } attrs.script;
          excludeDrvArgNames = [
            "file"
            "runtimeInputs"
            "args"
          ];
          extendDrvArgs =
            _:
            {
              name,
              file,
              runtimeInputs ? [ ],
              env ? { },
              args ? [ ],
            }:
            let
              cli = config.scripts.executable {
                inherit name file runtimeInputs;
              };
            in
            {
              inherit env;
              script = "${lib.getExe cli} \"$out\" ${lib.escapeShellArgs args}";
            };
        };
      };
    }
  );
}
