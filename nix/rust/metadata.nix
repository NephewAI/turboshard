{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
  root = ../..;
  inherit (config) cargo;
in
{
  perSystem =
    { config, pkgs, ... }:
    let
      writeCargoMetadata = config.scripts.executable {
        name = "write-cargo-metadata";
        file = ./cargo-metadata.sh;
      };
    in
    {
      # Built from manifests and empty entry points, so edits keep it cached.
      rust.workspaceMetadata = pkgs.stdenv.mkDerivation {
        name = "turboshard-cargo-metadata.json";
        src = lib.fileset.toSource {
          inherit root;
          fileset = lib.fileset.unions (
            [
              (root + "/Cargo.toml")
              (root + "/.cargo/config.toml")
            ]
            ++ map (member: member.path + "/Cargo.toml") cargo.members
          );
        };
        env.ENTRY_POINTS = toString (
          lib.concatMap (member: member.entryPoints) cargo.members
        );
        nativeBuildInputs = [
          (config.rustToolchainFor newest)
          writeCargoMetadata
        ];
        buildPhase = ''write-cargo-metadata "$out"'';
        dontInstall = true;
      };
    };
}
