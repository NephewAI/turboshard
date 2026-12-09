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

      # nektos/act#6055: matrix jobs race on act's map of local actions.
      commits = "https://github.com/nektos/act/commit";
      raceFix = pkgs.fetchpatch {
        url = "${commits}/6ea89d909255d97fedddb7b69647f0ad668331b2.patch";
        hash = "sha256-fUB3UPFBeNLmx7Wd8HRarK1ZOeE8YdczGuZ4fSsVDJU=";
      };
      act = pkgs.act.overrideAttrs (old: {
        patches = (old.patches or [ ]) ++ [ raceFix ];
      });

      hostLabel = label: "-P ${label}=-self-hosted";
      browsers = "${pkgs.playwright-driver.browsers}";

      tools = [
        act
        pkgs.bash
        pkgs.coreutils
        pkgs.findutils
        pkgs.gawk
        pkgs.git
        pkgs.gnugrep
        pkgs.gnused
        pkgs.gnutar
        pkgs.jq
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

      # One check per scenario: a workflow runs under act on the host.
      mkExample =
        {
          name,
          example,
          pnpmHash,
          owner,
          runners ? 0,
          runnerStatus ? "online",
          labels,
          extraTools ? [ ],
          needsBrowser ? false,
          expect,
          expectFailure ? false,
          expectSecond ? null,
          matrixChecks ? [ ],
          matrixChecksSecond ? [ ],
          overlay ? null,
          expectMock ? [ ],
          editsSecond ? [ ],
          recentRun ? null,
          durationMs ? null,
          edits ? [ ],
        }:
        let
          source = ../../../examples + "/${example}";
          second = lib.concatLines expectSecond;
          filters = lib.concatLines matrixChecks;
          mockLines = lib.concatLines expectMock;
          editText = lib.concatLines (map editLine edits);
          pnpmDeps = pkgs.pnpm_10.fetchDeps {
            pname = "example-${example}";
            version = "0";
            src = source;
            fetcherVersion = 3;
            hash = pnpmHash;
          };
          editLine = edit: "${edit.file}\t${edit.from}\t${edit.to}";
        in
        config.scripts.run {
          name = "example-${name}";
          file = ./run-example.sh;
          runtimeInputs = tools ++ extraTools;
          env = {
            EXAMPLE_SOURCE = "${source}";
            EXAMPLE_OWNER = owner;
            MOCK_RUNNERS = toString runners;
            MOCK_RUNNER_STATUS = runnerStatus;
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
          // lib.optionalAttrs expectFailure { EXPECT_FAILURE = "1"; }
          // lib.optionalAttrs (expectSecond != null) {
            EXPECT_SECOND = builtins.toFile "second" second;
          }
          // lib.optionalAttrs (matrixChecks != [ ]) {
            MATRIX_CHECKS = builtins.toFile "matrix-checks" filters;
          }
          // lib.optionalAttrs (edits != [ ]) {
            EDITS = builtins.toFile "edits" editText;
          }
          // lib.optionalAttrs (editsSecond != [ ]) {
            EDITS_SECOND = builtins.toFile "edits-second" (
              lib.concatLines (map editLine editsSecond)
            );
          }
          // lib.optionalAttrs (matrixChecksSecond != [ ]) {
            MATRIX_CHECKS_SECOND = builtins.toFile "matrix-checks-second" (
              lib.concatLines matrixChecksSecond
            );
          }
          // lib.optionalAttrs (expectMock != [ ]) {
            EXPECT_MOCK = builtins.toFile "expect-mock" mockLines;
          }
          // lib.optionalAttrs (overlay != null) { OVERLAY = "${overlay}"; }
          // lib.optionalAttrs (recentRun != null) {
            MOCK_RECENT_RUN = toString recentRun;
          }
          // lib.optionalAttrs (durationMs != null) {
            MOCK_DURATION_MS = toString durationMs;
          };
        };

      acme = {
        example = "acme-ui";
        owner = "acme";
        pnpmHash = "sha256-A3YA1anFu3cMWTY+SeWQCE5k2LJhYvqqHjho3gCpLWU=";
        labels = [ "ubuntu-latest" ];
      };

      acmeTasks = taskLines "acme" [
        "button"
        "card"
        "tokens"
      ];

      acmeExpect = acmeTasks ++ [
        "turboshard run · default 1/2 · ubuntu · 7 tasks"
        "turboshard run · default 2/2 · ubuntu · 7 tasks"
      ];

      # A card test that cannot pass.
      failingCard = {
        file = "packages/card/src/index.test.ts";
        from = "<h2>Plan";
        to = "<h2>Wrong";
      };

      orbit = {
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
      };

      orbitTasks = taskLines "orbit" [
        "core"
        "db"
        "web"
      ];

      # Shards per pool in the plan's default matrix.
      shardsOn = pool: "[.default[] | select(.pool == \"${pool}\")] | length";

      gate = "~\\[CI/check *\\] +";

      # A job's log prefix, and what its turboshard step ends as.
      job = name: "~\\[CI/${name} *\\] +";
      ran = "Success - Main nephewai/turboshard@v1";
      failed = "Failure - Main nephewai/turboshard@v1";

      # The matrix's tasks named so, and the shards that hold one.
      named = name: "select(.id | endswith(\"#${name}\"))";
      tasksNamed = name: ".default[].tasks[] | ${named name}";
      dump = task: "node ../../scripts/envdump.mjs ${task}";
      shardsNamed = name: "[.default[] | select(any(.tasks[]; ${named name}))]";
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
            # The mock now holds the first run's artifacts.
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
            expectFailure = true;
            edits = [ failingCard ];
            expect = acmeExpect ++ [
              "[CI/ci                     ]   ❌  Failure - Main Pass when"
            ];
            # No `cancel-on-failure` event matches, so the run is left alone.
            expectMock = [ "!/cancel" ];
          }
        );

        # A failed shard on a listed event asks GitHub to cancel the run.
        example-acme-ui-cancel = mkExample (
          acme
          // {
            name = "acme-ui-cancel";
            expectFailure = true;
            edits = [
              failingCard
              {
                file = ".github/turboshard.yml";
                from = "^pools:";
                to = "cancel-on-failure: [push]\\npools:";
              }
            ];
            expect = acmeExpect ++ [
              "[CI/ci                     ]   ❌  Failure - Main Pass when"
            ];
            expectMock = [
              "~^POST /repos/acme/example/actions/runs/[0-9]+/cancel$"
            ];
          }
        );

        # `force` plans and runs every task again, though the cache holds them.
        example-acme-ui-forced = mkExample (
          acme
          // {
            name = "acme-ui-forced";
            edits = [
              {
                file = ".github/workflows/ci.yml";
                from = "command: plan";
                to = "command: plan\\n          force: true";
              }
              {
                file = ".github/workflows/ci.yml";
                from = "command: run";
                to = "command: run\\n          force: true";
              }
            ];
            expect = acmeExpect ++ [ "!Failure -" ];
            expectSecond = [
              "12 tasks planned · 0 cache hits skipped"
              "cache bypass, force executing"
              "!cache hit, replaying"
              "!Failure -"
            ];
          }
        );

        # A second plan weighs tasks by the durations the first run recorded.
        example-acme-ui-replan = mkExample (
          acme
          // {
            name = "acme-ui-replan";
            recentRun = 1;
            durationMs = 30000;
            # Every hash changes, so all 12 tasks plan again.
            editsSecond = [
              {
                file = "tsconfig.base.json";
                from = "ES2023";
                to = "ES2022";
              }
            ];
            expect = acmeExpect ++ [
              "no recent plan found"
              "!Failure -"
            ];
            matrixChecks = [ "[.default[].seconds] | add < 360" ];
            expectSecond = [
              "12 tasks planned"
              "!no recent plan found"
              "!Failure -"
            ];
            matrixChecksSecond = [ "[.default[].seconds] | add >= 360" ];
          }
        );

        # The plan's profile, max and shards inputs choose the pools and count.
        example-acme-ui-pools = mkExample (
          acme
          // {
            name = "acme-ui-pools";
            overlay = ./scenarios/acme-pools;
            edits = [
              {
                file = ".github/workflows/ci.yml";
                from = "command: plan";
                to = lib.concatStringsSep "\\n          " [
                  "command: plan"
                  "profile: wide"
                  "max: 2"
                  "shards: 2"
                ];
              }
            ];
            expect = acmeTasks ++ [ "!Failure -" ];
            matrixChecks = [
              ".default | length == 2"
              "all(.default[]; .pool != \"unused\")"
              "any(.default[]; .pool == \"big\")"
            ];
          }
        );

        # Scope beats the config's `select.run`, which keeps affected hits.
        example-acme-ui-select = mkExample (
          acme
          // {
            name = "acme-ui-select";
            overlay = ./scenarios/acme-select;
            expect = acmeTasks ++ [
              "12 tasks planned"
              "!Failure -"
            ];
            matrixChecks = [
              "[.default[].tasks[].id] | unique | length == 12"
            ];
            editsSecond = [
              {
                file = ".github/workflows/ci.yml";
                from = "scope: all";
                to = "scope: \"\"";
              }
              {
                file = "packages/card/README.md";
                from = "draft";
                to = "final";
              }
            ];
            expectSecond = [
              "4 tasks planned"
              "cache hit, replaying"
              "!cache miss, executing"
              "Cached:    6 cached, 6 total"
              "!Failure -"
            ];
            matrixChecksSecond = [
              "[.default[].tasks[].id] | unique | length == 4"
              "all(.default[].tasks[]; .id | startswith(\"@acme/card#\"))"
            ];
          }
        );

        # Deferring to the first run leaves out its same-hash tasks as `left`.
        example-acme-ui-defer = mkExample (
          acme
          // {
            name = "acme-ui-defer";
            overlay = ./scenarios/acme-defer;
            expect = acmeTasks ++ [
              "no plan stored for the run to defer to"
              "12 tasks planned · 0 cache hits skipped · 0 deferred"
              "::set-output:: left={\"left-default\":[]}"
              "!Failure -"
            ];
            editsSecond = [
              {
                file = ".github/workflows/ci.yml";
                from = "defer-to: 1";
                to = "defer-to: 1\\n          force: true";
              }
              {
                file = "packages/card/src/index.ts";
                from = "A card's HTML";
                to = "A card's markup";
              }
            ];
            expectSecond = [
              "6 tasks planned · 0 cache hits skipped · 6 deferred"
              "~::set-output:: left=.*@acme/tokens#lint"
              "!no plan stored"
              "!Failure -"
            ];
            # The card's tasks, plus the two builds they wait for.
            matrixChecksSecond = [
              "[.default[].tasks[].id] | unique | length == 6"
              "any(.default[].tasks[]; .id == \"@acme/card#test\")"
              "all(.default[].tasks[]; .id != \"@acme/tokens#lint\")"
            ];
            expectMock = [ "GET /repos/acme/example/actions/runs/1" ];
          }
        );

        # A full fleet on `on-full: fail`, then a refusing pool, stop the plan.
        example-acme-ui-full = mkExample (
          acme
          // {
            name = "acme-ui-full";
            overlay = ./scenarios/acme-full;
            expectFailure = true;
            expect = [
              "is a full fixed fleet (box) and on-full is fail"
              "${job "plan"}❌ +${failed}"
              "!turboshard run ·"
              "!::set-output:: matrices="
            ];
            editsSecond = [
              {
                file = ".github/turboshard.yml";
                from = "on-full: fail";
                to = "on-full: queue";
              }
              {
                file = ".github/turboshard.yml";
                from = "refuses: \\[\\]";
                to = "refuses: [slow]";
              }
            ];
            expectSecond = [
              "no eligible pool for @acme/button#lint"
              "${job "plan"}❌ +${failed}"
              "!turboshard run ·"
              "!::set-output:: matrices="
              "!is a full fixed fleet"
            ];
          }
        );

        # The gate's own word rules: pass passes, fail fails and wins.
        example-acme-ui-gates = mkExample (
          acme
          // {
            name = "acme-ui-gates";
            overlay = ./scenarios/acme-gates;
            expectFailure = true;
            expect = acmeTasks ++ [
              "${job "judged"}✅ +${ran}"
              "${job "ruled-pass"}✅ +${ran}"
              "::notice title=Gate passed::ruled by hand"
              "${job "ruled-fail"}❌ +${failed}"
              "::error::the gate failed: ruled out by hand"
              "${job "fail-wins"}❌ +${failed}"
              "::error::the gate failed: fail wins"
              "!pass should lose"
            ];
          }
        );

        # Setups in order with their outputs, `if:` and posts, tags from turbo.json.
        example-acme-ui-setups = mkExample (
          acme
          // {
            name = "acme-ui-setups";
            overlay = ./scenarios/acme-setups;
            expect = [
              "12 tasks planned"
              "^| setup stamp saw 42"
              "^| setup banner saw 42"
              "^| > @acme/button@1.0.0 lint "
              "^Tasks:    12 successful, 12 total"
              "^| post banner"
              "^| post stamp"
              "^| downstream step read 42"
              "| downstream job read 12 tasks in {\"default\":1}"
              "!ran a skipped step"
            ];
            matrixChecks = [
              ".default | length == 1"
              ".default[0].needs.stamp and .default[0].needs.banner"
            ];
          }
        );

        # Overlays picked by `vars`, pool pins, and the env tasks see.
        example-acme-ui-overlays = mkExample (
          acme
          // {
            name = "acme-ui-overlays";
            overlay = ./scenarios/acme-overlays;
            edits = [
              {
                file = ".github/workflows/ci.yml";
                from = "command: plan";
                to = "command: plan\\n          vars: strict=true";
              }
            ]
            ++
              lib.concatMap
                (
                  task:
                  map
                    (package: {
                      file = "packages/${package}/package.json";
                      from = "\"${task}\": \"";
                      to = "\"${task}\": \"${dump task} ; ";
                    })
                    [
                      "button"
                      "card"
                      "tokens"
                    ]
                )
                [
                  "lint"
                  "typecheck"
                ];
            expect = acmeTasks ++ [
              "12 tasks planned"
              "envdump button lint LEVEL=strict-small MODE=unset POOL=small"
              "envdump card lint LEVEL=strict-small MODE=unset POOL=small"
              "envdump tokens lint LEVEL=unset MODE=unset POOL=small"
              "envdump card typecheck LEVEL=unset MODE=ci POOL=big"
              "!Failure -"
            ];
            matrixChecks = [
              "${shardsNamed "lint"} | all(.pool == \"small\")"
              "${shardsNamed "typecheck"} | all(.pool == \"big\")"
              (
                "[${tasksNamed "lint"} | .env.LEVEL] | sort"
                + " == [null, \"strict-small\", \"strict-small\"]"
              )
              "all(${tasksNamed "typecheck"}; .env == {MODE: \"ci\"})"
              "all(${tasksNamed "build"}; .env == null)"
              "all(${tasksNamed "test"}; .env == null)"
            ];
            # Unselected, the strict overlay sets nothing; the always one stays.
            editsSecond = [
              {
                file = ".github/workflows/ci.yml";
                from = "strict=true";
                to = "strict=false";
              }
              {
                file = ".github/workflows/ci.yml";
                from = "command: plan";
                to = "command: plan\\n          force: true";
              }
              {
                file = ".github/workflows/ci.yml";
                from = "command: run";
                to = "command: run\\n          force: true";
              }
            ];
            expectSecond = [
              "envdump button lint LEVEL=unset MODE=unset POOL=small"
              "envdump card typecheck LEVEL=unset MODE=ci POOL=big"
              "!strict-"
              "!Failure -"
            ];
            matrixChecksSecond = [
              "all(${tasksNamed "lint"}; .env == null)"
              "any(.default[].tasks[]; .env.MODE == \"ci\")"
            ];
          }
        );

        # Cold with an idle box fleet, then warm against the first run.
        example-orbit = mkExample (
          orbit
          // {
            name = "orbit";
            expect = orbitTasks ++ [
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
              "${gate}✅ +Success - Main nephewai/turboshard@v1"
              "!Failure -"
            ];
            expectSecond = [
              "set-output:: empty=true"
              "0 tasks planned"
              "${gate}✅ +Success - Main nephewai/turboshard@v1"
              "!cache miss, executing"
              "!Failure -"
            ];
          }
        );

        # One test fails, so turboshard's gate must fail and name the task.
        example-orbit-failing = mkExample (
          orbit
          // {
            name = "orbit-failing";
            expectFailure = true;
            edits = [
              {
                file = "packages/core/src/index.test.ts";
                from = "Launching today";
                to = "Launching never";
              }
            ];
            expect = orbitTasks ++ [
              "${gate}❗ +::error title=Failed task::@orbit/core#test"
              "${gate}❗ +::error::the gate failed"
              "${gate}❌ +Failure - Main nephewai/turboshard@v1"
            ];
          }
        );

        # A small box fleet and a plan that wants more shards than it has.
        example-orbit-cold = mkExample (
          orbit
          // {
            name = "orbit-cold";
            runners = 3;
            edits = [
              {
                file = ".github/turboshard.yml";
                from = "concurrency: 4";
                to = "concurrency: 1";
              }
            ];
            expect = orbitTasks ++ [
              "${gate}✅ +Success - Main nephewai/turboshard@v1"
              "!Failure -"
            ];
            matrixChecks = [
              "${shardsOn "box"} <= 2"
              "${shardsOn "github"} >= 1"
            ];
          }
        );

        # With the box fleet offline, every shard goes to the overflow pool.
        example-orbit-box-offline = mkExample (
          orbit
          // {
            name = "orbit-box-offline";
            runnerStatus = "offline";
            expect = orbitTasks ++ [
              "${gate}✅ +Success - Main nephewai/turboshard@v1"
              "!Failure -"
            ];
            matrixChecks = [
              "${shardsOn "box"} == 0"
              "${shardsOn "github"} >= 1"
            ];
          }
        );
      };
    };
}
