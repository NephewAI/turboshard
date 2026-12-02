{
  perSystem =
    { config, pkgs, ... }:
    {
      # The YAML configs in the repository satisfy the published schema.
      checks.example-schema = config.scripts.run {
        name = "example-schema";
        file = ./check.sh;
        runtimeInputs = [ pkgs.check-jsonschema ];
        args = [
          "${config.packages.turboshard-package}/turboshard.schema.json"
          "${../../../examples}"
          "${../../../tests/fixtures}"
        ];
      };
    };
}
