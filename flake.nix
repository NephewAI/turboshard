{
  description = "Plan Turborepo tasks into GitHub Actions shards";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };

    crate2nix = {
      url = "github:nix-community/crate2nix/1cb60331b14f15dad145dbd4e207c1ec110e5675";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    turborepo = {
      url = "github:vercel/turborepo/v2.11.13";
      flake = false;
    };

    vale-llm-slop = {
      url = "github:Syntaf/vale-llm-slop/v0.1.0";
      flake = false;
    };

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs:
    inputs.flake-parts.lib.mkFlake { inherit inputs; } (
      { lib, ... }:
      {
        imports = lib.pipe ./nix [
          lib.filesystem.listFilesRecursive
          (lib.filter (lib.hasSuffix ".nix"))
        ];
      }
    );
}
