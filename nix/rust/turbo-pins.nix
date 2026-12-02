{ lib, ... }:
let
  inherit (lib) mkOption types;
  pins = ../../pins;
  patches = ../../patches/turborepo;

  # The fork's patches for one turbo version, applied in sorted order.
  patchesFor =
    version:
    lib.optionals (builtins.pathExists (patches + "/${version}")) (
      lib.pipe (patches + "/${version}") [
        builtins.readDir
        (lib.filterAttrs (n: k: k == "regular" && lib.hasSuffix ".patch" n))
        builtins.attrNames
        (map (name: patches + "/${version}/${name}"))
      ]
    );

  # Only an older pin keeps its own Cargo.nix; the newest uses the root one.
  cargoNixFor =
    version:
    let
      own = pins + "/${version}/Cargo.nix";
    in
    if builtins.pathExists own then own else ../../Cargo.nix;

  readPin = version: {
    inherit version;
    lock = pins + "/${version}/Cargo.lock";
    cargoNix = cargoNixFor version;
    toolchain = pins + "/${version}/rust-toolchain.toml";
    sourceHash = lib.removeSuffix "\n" (
      builtins.readFile (pins + "/${version}/turborepo.hash")
    );
    patches = patchesFor version;
  };
in
{
  options.turboPins = mkOption {
    type = types.listOf types.raw;
    description = ''
      Every supported turbo, oldest first, with its lockfile (a link to the root
      one for the newest), Cargo.nix, toolchain, source hash and the fork's
      patches.
    '';
  };

  config.turboPins = lib.pipe pins [
    builtins.readDir
    (lib.filterAttrs (_: kind: kind == "directory"))
    builtins.attrNames
    (lib.sort (a: b: builtins.compareVersions a b < 0))
    (map readPin)
  ];
}
