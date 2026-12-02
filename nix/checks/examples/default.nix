{ lib, ... }:
{
  perSystem =
    { config, pkgs, ... }:
    let
      fetchAction =
        owner: repo: rev: hash:
        pkgs.fetchFromGitHub {
          inherit
            owner
            repo
            rev
            hash
            ;
        };

      checkout =
        fetchAction "actions" "checkout" "v7.0.1"
          "sha256-IJzAkGKXJjw8ejj0uOmXR/O0F+Ag+uBkGsmcFNB5/vw=";
      setupNode =
        fetchAction "actions" "setup-node" "v7.2.0"
          "sha256-d6Cr9QgZwqQURu/QRAg/0xgyeyydb5MyfgjiQ1VP8S0=";

      hostLabel = label: "-P ${label}=-self-hosted";
      browsers = "${pkgs.playwright-driver.browsers}";

      tools = [
        pkgs.act
        pkgs.bash
        pkgs.coreutils
        pkgs.findutils
        pkgs.gawk
        pkgs.git
        pkgs.gnugrep
        pkgs.gnused
        pkgs.gnutar
        pkgs.nodejs_24
        pkgs.pnpm_10
        pkgs.which
        pkgs.zstd
      ];

      # Every task of a package in the log, as turbo prints it.
      taskLines =
        scope: packages:
        lib.concatMap (
          package:
          map (task: "> @${scope}/${package}@1.0.0 ${task} ") [
            "build"
            "lint"
            "test"
            "typecheck"
          ]
        ) packages;

      # One check per example: its workflow runs under act on the host.
      mkExample =
        {
          name,
          example,
          pnpmHash,
          owner,
          runners ? 0,
          labels,
          extraTools ? [ ],
          needsBrowser ? false,
          expect,
          breakLine ? null,
          expectSecond ? null,
        }:
        let
          source = ../../../examples + "/${example}";
          second = lib.concatLines expectSecond;
          pnpmDeps = pkgs.pnpm_10.fetchDeps {
            pname = "example-${example}";
            version = "0";
            src = source;
            fetcherVersion = 3;
            hash = pnpmHash;
          };
        in
        config.scripts.run {
          name = "example-${name}";
          file = ./run-example.sh;
          runtimeInputs = tools ++ extraTools;
          env = {
            EXAMPLE_SOURCE = "${source}";
            EXAMPLE_OWNER = owner;
            MOCK_RUNNERS = toString runners;
            MOCK_SERVER = "${./mock-server.ts}";
            PNPM_STORE = "${pnpmDeps}/pnpm-store.tar.zst";
            ACTION = "${config.packages.action}";
            CHECKOUT = "${checkout}";
            SETUP_NODE = "${setupNode}";
            PNPM_SETUP = "${./pnpm-stub}";
            NODE_VERSION = pkgs.nodejs_24.version;
            NODE_BIN = "${pkgs.nodejs_24}/bin";
            SSL_CERT_FILE = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
            LABELS = lib.concatMapStringsSep " " hostLabel labels;
            BROWSERS = lib.optionalString needsBrowser browsers;
            EXPECT = builtins.toFile "expect-${name}" (lib.concatLines expect);
          }
          // lib.optionalAttrs (expectSecond != null) {
            EXPECT_SECOND = builtins.toFile "second" second;
          }
          // lib.optionalAttrs (breakLine != null) {
            EXPECT_FAILURE = "1";
            BREAK_FILE = breakLine.file;
            BREAK_FROM = breakLine.from;
            BREAK_TO = breakLine.to;
          };
        };

      acme = {
        example = "acme-ui";
        owner = "acme";
        pnpmHash = "sha256-A3YA1anFu3cMWTY+SeWQCE5k2LJhYvqqHjho3gCpLWU=";
        labels = [ "ubuntu-latest" ];
      };

      acmeExpect =
        taskLines "acme" [
          "button"
          "card"
          "tokens"
        ]
        ++ [
          "turboshard run · default 1/2 · ubuntu · 7 tasks"
          "turboshard run · default 2/2 · ubuntu · 7 tasks"
        ];
    in
    {
      checks = {
        example-acme-ui = mkExample (
          acme
          // {
            name = "acme-ui";
            expect = acmeExpect ++ [
              "12 tasks planned"
              "[CI/ci                     ]   ✅  Success - Main Pass when"
              "!Failure -"
            ];
            expectSecond = [
              "set-output:: empty=true"
              "0 tasks planned · 12 cache hits skipped"
              "Success - Main Pass when the plan passed"
              "!cache miss, executing"
              "!Failure -"
            ];
          }
        );

        # The same example with a test that cannot pass.
        example-acme-ui-failing = mkExample (
          acme
          // {
            name = "acme-ui-failing";
            breakLine = {
              file = "packages/card/src/index.test.ts";
              from = "<h2>Plan";
              to = "<h2>Wrong";
            };
            expect = acmeExpect ++ [
              "[CI/ci                     ]   ❌  Failure - Main Pass when"
            ];
          }
        );

        example-orbit = mkExample {
          name = "orbit";
          example = "orbit";
          owner = "orbit";
          runners = 6;
          pnpmHash = "sha256-EKUHTQUBJDsrLcytca219Ku3oJsNtZb8fitiz56J+iI=";
          labels = [
            "ubuntu-latest"
            "self-hosted"
            "linux"
            "orbit"
          ];
          extraTools = [ pkgs.postgresql ];
          needsBrowser = true;
          expect =
            taskLines "orbit" [
              "core"
              "db"
              "web"
            ]
            ++ [
              "13 tasks planned"
              "> @orbit/e2e@1.0.0 lint "
              "> @orbit/e2e@1.0.0 test:e2e "
              "turboshard run · default 1/1 · box · 14 tasks"
              "0.0 s  setup  browser, postgres"
              "server started"
              "server stopped"
              "post   postgres"
              "✔ the launch page renders its countdown in a real browser"
              "✔ a saved launch is listed once under its slug"
              "Tasks:    14 successful, 14 total"
              "[CI/check             ]   ✅  Success - Main nephewai"
              "!Failure -"
            ];
        };
      };
    };
}
