{
  perSystem =
    { config, ... }:
    {
      # Every doc example runs, against the library build's cached dependencies.
      rust.crateChecks.doctest = {
        appliesTo = member: member.hasLibrary;
        check =
          member:
          (config.rust.buildMember {
            inherit (member) name;
            mode = "test";
          }).overrideAttrs
            { postBuild = "source ${../../rust/rustdoc-hook.sh} --test"; };
      };
    };
}
