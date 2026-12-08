{ inputs, lib, ... }:
let
  patchDirectory = ../../patches/turborepo;
  lock = builtins.fromJSON (builtins.readFile ../../flake.lock);
  inherit (lock.nodes.turborepo) locked;
  versionFile = builtins.readFile (inputs.turborepo + "/version.txt");
  isPatch = name: kind: kind == "regular" && lib.hasSuffix ".patch" name;
in
{
  options.turbo = lib.mkOption {
    type = lib.types.raw;
    readOnly = true;
    description = ''
      The turbo that the `turborepo` flake input pins: its `version` (the first
      line of `version.txt`), the unpatched `src`, the `toolchain` file that
      names its Rust nightly, the `github` repository it comes from, its
      `narHash` and the fork's `patches` in apply order.
    '';
  };

  config.turbo = {
    src = inputs.turborepo;
    inherit (inputs.turborepo) narHash;
    github = "${locked.owner}/${locked.repo}";
    version = lib.head (lib.splitString "\n" versionFile);
    toolchain = inputs.turborepo + "/rust-toolchain.toml";
    patches = lib.pipe patchDirectory [
      builtins.readDir
      (lib.filterAttrs isPatch)
      builtins.attrNames
      (map (name: patchDirectory + "/${name}"))
    ];
  };
}
