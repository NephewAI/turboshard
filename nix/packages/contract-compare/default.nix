_: {
  perSystem =
    {
      config,
      lib,
      pkgs,
      ...
    }:
    {
      # Compares the CONTRACT lines of the contract workflow's two jobs.
      apps.contract-compare.program = lib.getExe (
        config.scripts.executable {
          name = "contract-compare";
          file = ../../../tests/e2e/contract/compare.sh;
          runtimeInputs = [
            pkgs.coreutils
            pkgs.diffutils
            pkgs.gh
            pkgs.gnugrep
            pkgs.gnused
          ];
        }
      );
    };
}
