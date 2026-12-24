window.BENCHMARK_DATA = {
  "lastUpdate": 1798116760773,
  "repoUrl": "https://github.com/Mattral/guardrail-rs",
  "entries": {
    "Benchmark": [
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "abcc5fdf0fe519164b2ebbccf79fff6ddce59c5c",
          "message": "Update GitHub Actions permissions and token usage",
          "timestamp": "2026-07-04T21:05:29+09:00",
          "tree_id": "74092269aa4285ef0defb630b71a50465fffd768",
          "url": "https://github.com/Mattral/guardrail-rs/commit/abcc5fdf0fe519164b2ebbccf79fff6ddce59c5c"
        },
        "date": 1783166903715,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 368,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 4061,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 15941,
            "range": "± 83",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 31681,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1576,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 15076,
            "range": "± 239",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 58665,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 116913,
            "range": "± 428",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 4114,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 16038,
            "range": "± 183",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a20767d058263d9e216d7d5ca3656b1c83669885",
          "message": "Improve coverage enforcement in CI workflow\n\nUpdated the coverage enforcement script to robustly parse output and handle errors.",
          "timestamp": "2026-07-04T21:09:16+09:00",
          "tree_id": "f63eee70408e341c87afd9cd9ddabe27e3dcb2d5",
          "url": "https://github.com/Mattral/guardrail-rs/commit/a20767d058263d9e216d7d5ca3656b1c83669885"
        },
        "date": 1783167087140,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 332,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3470,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13552,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26829,
            "range": "± 853",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1196,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12165,
            "range": "± 235",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 47373,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 94219,
            "range": "± 388",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3507,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 13282,
            "range": "± 70",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "846a1d3f3ad013edab9ee79a6c3ba4cbb61924fc",
          "message": "Modify coverage command to allow errors\n\nEnsure that the coverage generation step does not fail the CI if it encounters errors.",
          "timestamp": "2026-07-04T21:25:23+09:00",
          "tree_id": "995549141c5640afe05614c339dca2f1d1c28174",
          "url": "https://github.com/Mattral/guardrail-rs/commit/846a1d3f3ad013edab9ee79a6c3ba4cbb61924fc"
        },
        "date": 1783168060148,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 357,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3654,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14343,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28474,
            "range": "± 175",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1372,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 13099,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 50824,
            "range": "± 258",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 100986,
            "range": "± 173",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3705,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14725,
            "range": "± 34",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "e31802db84219a4fb0dedfd397bcb883379203b1",
          "message": "infra: update devcontainer, nextest, issue templates, codecov, contrib configs; align with current CI/CD setup",
          "timestamp": "2026-07-05T02:24:08+09:00",
          "tree_id": "5b17b67d9ef3bc19a3a3f91f317646a5612d8149",
          "url": "https://github.com/Mattral/guardrail-rs/commit/e31802db84219a4fb0dedfd397bcb883379203b1"
        },
        "date": 1783185988196,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 370,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 4041,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 15867,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 31544,
            "range": "± 73",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1542,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 14548,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 56323,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 112164,
            "range": "± 209",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 4090,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 16035,
            "range": "± 41",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "0d946c51e4c459add1a502521e24378a64d7ffef",
          "message": "Created using Colab",
          "timestamp": "2026-07-05T02:33:01+09:00",
          "tree_id": "98263abac3deea7ba780280fefef599a9b650169",
          "url": "https://github.com/Mattral/guardrail-rs/commit/0d946c51e4c459add1a502521e24378a64d7ffef"
        },
        "date": 1783186516352,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 334,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3477,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13557,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26835,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1205,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12028,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 46722,
            "range": "± 96",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 93042,
            "range": "± 1001",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3534,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 13324,
            "range": "± 30",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4a27b5d071105747e82709fde745029a43ac6ce0",
          "message": "Update badges and links in README.md",
          "timestamp": "2026-07-05T03:03:38+09:00",
          "tree_id": "398986bb3e9a855234b00c77c005651d7f6d5617",
          "url": "https://github.com/Mattral/guardrail-rs/commit/4a27b5d071105747e82709fde745029a43ac6ce0"
        },
        "date": 1783188356443,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 298,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3332,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13289,
            "range": "± 276",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26057,
            "range": "± 483",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1044,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12232,
            "range": "± 128",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 47860,
            "range": "± 433",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 95098,
            "range": "± 1037",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3359,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 13529,
            "range": "± 148",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "8a8bc3af70e460fd38f748efbe80e47d267c2f9f",
          "message": "docs+changelog: add entry for benchmark updates; rewrite README anchors and ensure links resolve correctly",
          "timestamp": "2026-07-05T14:26:58+09:00",
          "tree_id": "ccabdf912ae9ee25b226919cbc31bf55ddef8607",
          "url": "https://github.com/Mattral/guardrail-rs/commit/8a8bc3af70e460fd38f748efbe80e47d267c2f9f"
        },
        "date": 1783229354246,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 357,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3652,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14337,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28457,
            "range": "± 223",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1356,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 13102,
            "range": "± 160",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 50691,
            "range": "± 94",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 100739,
            "range": "± 484",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3704,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14653,
            "range": "± 94",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "34e9e982fabc7de9cb459d6aa5dd2b0c9f526a9f",
          "message": "changelog: document benchmark updates and label correction; note pipeline latency snapshot inclusion",
          "timestamp": "2026-07-05T19:34:12+09:00",
          "tree_id": "8a482cce1d9b7db84e5017d88a1465f9c243e538",
          "url": "https://github.com/Mattral/guardrail-rs/commit/34e9e982fabc7de9cb459d6aa5dd2b0c9f526a9f"
        },
        "date": 1783247792674,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 369,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 4042,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 15869,
            "range": "± 238",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 31519,
            "range": "± 104",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1568,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 14650,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 56377,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 112463,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 4105,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 16015,
            "range": "± 34",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d0fb1501d4989a92ecad79a36601684b5e5f3c74",
          "message": "fix: Enhance README badges and add Colab link\n\nUpdated badge styles in README for better visibility and added a link to open in Colab.",
          "timestamp": "2026-07-05T19:44:51+09:00",
          "tree_id": "5843a45d726b02973b7093efc20df66ba894ac79",
          "url": "https://github.com/Mattral/guardrail-rs/commit/d0fb1501d4989a92ecad79a36601684b5e5f3c74"
        },
        "date": 1783248422406,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 358,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3654,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14284,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28442,
            "range": "± 177",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1389,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 13128,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 50747,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 100970,
            "range": "± 473",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3683,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14690,
            "range": "± 40",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "14c1634254223ee0e23f1f66acab4b71fde2f975",
          "message": "fix: Add visitor badge to README",
          "timestamp": "2026-07-05T20:33:39+09:00",
          "tree_id": "25025ab3aa040d900be3d7050b0df584ebcc9b0a",
          "url": "https://github.com/Mattral/guardrail-rs/commit/14c1634254223ee0e23f1f66acab4b71fde2f975"
        },
        "date": 1783251351244,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 356,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3650,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14271,
            "range": "± 334",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28412,
            "range": "± 216",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1415,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 13178,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 50946,
            "range": "± 83",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 101228,
            "range": "± 196",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3699,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14443,
            "range": "± 81",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8843cbde23f5ef2e35b59913c8ddfb1df63d49be",
          "message": "fix: Add visitor badge to README",
          "timestamp": "2026-07-15T21:28:03Z",
          "tree_id": "25025ab3aa040d900be3d7050b0df584ebcc9b0a",
          "url": "https://github.com/Mattral/guardrail-rs/commit/8843cbde23f5ef2e35b59913c8ddfb1df63d49be"
        },
        "date": 1784113347717,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 285,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3142,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12322,
            "range": "± 124",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24486,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1183,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 11333,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 43814,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 87097,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3190,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 12475,
            "range": "± 169",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "14d6fe2708604dc1f074770b86dc8193527e8dd7",
          "message": "chore(ci): update cargo-deny config and apply dependency updates\n\n- Migrated deny.toml to new cargo-deny schema:\n  - Removed deprecated fields (`deny`, `copyleft`, `allow-osi-fsf-free`, `default`)\n  - Cleaned up license allow-list to avoid unmatched warnings\n  - Retained explicit bans for openssl/openssl-sys with wrappers\n\n- Applied cargo update commands to resolve advisories:\n  - Upgraded crossbeam-epoch to >=0.9.20 (RUSTSEC-2026-0204)\n  - Aligned duplicate crate versions via cargo update\n  - Left Cargo.toml untouched for now; overrides will follow separately\n\n- CI: cargo-deny and cargo-audit now pass with updated config and patched deps",
          "timestamp": "2026-07-15T11:18:53Z",
          "tree_id": "658dda88a71cee45bb969fad47a9736bc6e6f2ff",
          "url": "https://github.com/Mattral/guardrail-rs/commit/14d6fe2708604dc1f074770b86dc8193527e8dd7"
        },
        "date": 1784114468100,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 297,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3375,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13227,
            "range": "± 181",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26204,
            "range": "± 356",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1035,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12418,
            "range": "± 145",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 48382,
            "range": "± 761",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 95977,
            "range": "± 1357",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3381,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 13503,
            "range": "± 223",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "525ec3b3b51a1920e7da7cc325e7bea434c0e01e",
          "message": "docs: update with GuardRail Studio",
          "timestamp": "2026-09-13T04:48:14+09:00",
          "tree_id": "0641e24651687bac6a478a26246df1d79509a906",
          "url": "https://github.com/Mattral/guardrail-rs/commit/525ec3b3b51a1920e7da7cc325e7bea434c0e01e"
        },
        "date": 1789242710248,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 273,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3140,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12521,
            "range": "± 224",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24462,
            "range": "± 485",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 985,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 11624,
            "range": "± 345",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 45097,
            "range": "± 802",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 89681,
            "range": "± 1564",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3170,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 12903,
            "range": "± 163",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "37cb5d7e4308f75b99b9a9689dd4b6598d7011a2",
          "message": "fix(ci): patch vulnerable deps, fix clippy 1.99 lints, make nightly audit fail",
          "timestamp": "2026-09-12T19:48:18Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/18/commits/37cb5d7e4308f75b99b9a9689dd4b6598d7011a2"
        },
        "date": 1791987602683,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 350,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3672,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14311,
            "range": "± 214",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28467,
            "range": "± 545",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1278,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12870,
            "range": "± 128",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 49653,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 98712,
            "range": "± 174",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3712,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14373,
            "range": "± 98",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2f98b60cb956d6ab5245f58cf03c6fdfe592b1d7",
          "message": "Merge pull request #18 from Mattral/fix/ci-green\n\nfix(ci): patch vulnerable deps, fix clippy 1.99 lints, make nightly audit fail",
          "timestamp": "2026-10-14T23:39:35+09:00",
          "tree_id": "9cbe950bc2de72eed4daf82eed14b50400907a70",
          "url": "https://github.com/Mattral/guardrail-rs/commit/2f98b60cb956d6ab5245f58cf03c6fdfe592b1d7"
        },
        "date": 1791988935633,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 210,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2425,
            "range": "± 136",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9547,
            "range": "± 576",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18831,
            "range": "± 1134",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 796,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 9365,
            "range": "± 1018",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 36323,
            "range": "± 1057",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 74620,
            "range": "± 4650",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2502,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 10360,
            "range": "± 277",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "a3e32ee56ec3a695ffc38c5367e1ba9f1a4dfd6a",
          "message": "Land #19, #20, #21 on main (merged into the stacked base branch)",
          "timestamp": "2026-10-14T14:39:41Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/24/commits/a3e32ee56ec3a695ffc38c5367e1ba9f1a4dfd6a"
        },
        "date": 1791990380523,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 359,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3639,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14282,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28396,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1321,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12811,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 49296,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 97811,
            "range": "± 130",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3654,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14163,
            "range": "± 45",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "4f2fa153ae0d863f74e950ddabc9ffe9fb954f69",
          "message": "Land #19, #20, #21 on main (merged into the stacked base branch)",
          "timestamp": "2026-10-14T14:39:41Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/24/commits/4f2fa153ae0d863f74e950ddabc9ffe9fb954f69"
        },
        "date": 1791990661737,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 205,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2418,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9538,
            "range": "± 479",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18733,
            "range": "± 669",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 783,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 9330,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 36652,
            "range": "± 597",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 72716,
            "range": "± 974",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2440,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 9828,
            "range": "± 148",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4e52a3c4ca29ea77d96ea3f855a69f7560835181",
          "message": "Merge pull request #24 from Mattral/fix/ci-green\n\nLand #19, #20, #21 on main (merged into the stacked base branch)",
          "timestamp": "2026-10-15T00:14:12+09:00",
          "tree_id": "38cfaa7590d569c7f22c253612d6588df33b9cc1",
          "url": "https://github.com/Mattral/guardrail-rs/commit/4e52a3c4ca29ea77d96ea3f855a69f7560835181"
        },
        "date": 1791990988322,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 360,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3644,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14297,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28431,
            "range": "± 343",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1309,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12883,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 49593,
            "range": "± 369",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 98389,
            "range": "± 394",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3691,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14428,
            "range": "± 117",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "3b09db2140f434b835758481e84ebeeec60b4e46",
          "message": "docs: say that streaming responses skip output redaction (checklist #3)",
          "timestamp": "2026-10-14T15:14:24Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/22/commits/3b09db2140f434b835758481e84ebeeec60b4e46"
        },
        "date": 1791991054208,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 210,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2367,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9357,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18705,
            "range": "± 180",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 752,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 9011,
            "range": "± 387",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 34219,
            "range": "± 1212",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 69717,
            "range": "± 1523",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2405,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 9979,
            "range": "± 132",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "cc8d62842832e1f3b79cc2d1fe7c72afba6b5fa6",
          "message": "fix(ci): declare the real MSRV (1.88) and make the MSRV job actually test it",
          "timestamp": "2026-10-14T15:14:24Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/23/commits/cc8d62842832e1f3b79cc2d1fe7c72afba6b5fa6"
        },
        "date": 1791991184492,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 364,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3640,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14277,
            "range": "± 122",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28405,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1289,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12897,
            "range": "± 152",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 49624,
            "range": "± 203",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 98668,
            "range": "± 284",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3676,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14316,
            "range": "± 55",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "ce82aaecb7d5332073777757d7a878bb668548de",
          "message": "fix(onnx): run the ONNX stages in CI and fix what that found (checklist #2)",
          "timestamp": "2026-10-14T15:14:24Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/25/commits/ce82aaecb7d5332073777757d7a878bb668548de"
        },
        "date": 1791991289410,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 358,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3657,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14344,
            "range": "± 83",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28492,
            "range": "± 76",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1286,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12792,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 49402,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 97955,
            "range": "± 145",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3688,
            "range": "± 360",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14267,
            "range": "± 31",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "80687d39e11c4401a5a9b19b121cd3dceb7d478d",
          "message": "feat(proxy): count stage errors and record fail-open in the audit log (checklist #4)",
          "timestamp": "2026-10-14T15:14:24Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/26/commits/80687d39e11c4401a5a9b19b121cd3dceb7d478d"
        },
        "date": 1791991354681,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 287,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3152,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12319,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24491,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1152,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 11079,
            "range": "± 324",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 42906,
            "range": "± 946",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 85438,
            "range": "± 376",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3215,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 12136,
            "range": "± 45",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "4c55a2e3ffdc41cbf3acd4cbfff639a27ea3ab59",
          "message": "refactor: keep one copy of the bundled injection rules (checklist #11)",
          "timestamp": "2026-10-14T15:14:24Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/27/commits/4c55a2e3ffdc41cbf3acd4cbfff639a27ea3ab59"
        },
        "date": 1791991439697,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 213,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2423,
            "range": "± 147",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9534,
            "range": "± 490",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18961,
            "range": "± 811",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 814,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 9092,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 35492,
            "range": "± 1335",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 70159,
            "range": "± 3228",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2393,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 9962,
            "range": "± 1274",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "68bd582623c884d4ee522cb037bce12619dbb9e7",
          "message": "Merge pull request #23 from Mattral/fix/msrv\n\nfix(ci): declare the real MSRV (1.88) and make the MSRV job actually test it",
          "timestamp": "2026-10-15T00:22:27+09:00",
          "tree_id": "e26fd8124d66bccdf99110726233f6042256bcd9",
          "url": "https://github.com/Mattral/guardrail-rs/commit/68bd582623c884d4ee522cb037bce12619dbb9e7"
        },
        "date": 1791991561306,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 366,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3648,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14301,
            "range": "± 111",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28547,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1274,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12872,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 49720,
            "range": "± 401",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 98054,
            "range": "± 316",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3664,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14262,
            "range": "± 403",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2741aadc299b9715c9d3a4d46ceea3900044527d",
          "message": "Merge pull request #25 from Mattral/fix/onnx-tests\n\nfix(onnx): run the ONNX stages in CI and fix what that found (checklist #2)",
          "timestamp": "2026-10-15T00:34:48+09:00",
          "tree_id": "25d1e56a221ced48d62cc28d86b09358726ab94f",
          "url": "https://github.com/Mattral/guardrail-rs/commit/2741aadc299b9715c9d3a4d46ceea3900044527d"
        },
        "date": 1791992231081,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 346,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3650,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14318,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28459,
            "range": "± 404",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1304,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12872,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 49529,
            "range": "± 620",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 98402,
            "range": "± 1081",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3685,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14578,
            "range": "± 60",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "44aa04c87ced1309ee44760ba57c276b1481ecfe",
          "message": "feat(proxy): count stage errors and record fail-open in the audit log (checklist #4)",
          "timestamp": "2026-10-14T15:34:57Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/26/commits/44aa04c87ced1309ee44760ba57c276b1481ecfe"
        },
        "date": 1791992443580,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 201,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2386,
            "range": "± 130",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9535,
            "range": "± 225",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 19153,
            "range": "± 390",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 765,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 8981,
            "range": "± 201",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 34754,
            "range": "± 879",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 69218,
            "range": "± 889",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2405,
            "range": "± 96",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 9812,
            "range": "± 193",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "465d2534ba98ca8e9e80b1a66c53bb351d3634ed",
          "message": "refactor: keep one copy of the bundled injection rules (checklist #11)",
          "timestamp": "2026-10-14T15:34:57Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/27/commits/465d2534ba98ca8e9e80b1a66c53bb351d3634ed"
        },
        "date": 1791992533163,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 374,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 4094,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 16049,
            "range": "± 283",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 31948,
            "range": "± 518",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1417,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 14269,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 55462,
            "range": "± 433",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 110379,
            "range": "± 338",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 4155,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 15727,
            "range": "± 159",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "baaa7abfe28594938434af02262aa96b9b929874",
          "message": "perf(pii): ~2x faster redaction, scan once per pattern (checklist #7)",
          "timestamp": "2026-10-14T15:34:57Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/28/commits/baaa7abfe28594938434af02262aa96b9b929874"
        },
        "date": 1791992671330,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 324,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3458,
            "range": "± 138",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13516,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26786,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 447,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5147,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 19946,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 27128,
            "range": "± 285",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 39696,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3536,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6357,
            "range": "± 14",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "728a1eda02411f6e348c9bdbeb2568690bb4c319",
          "message": "Merge pull request #27 from Mattral/refactor/single-injection-rules\n\nrefactor: keep one copy of the bundled injection rules (checklist #11)",
          "timestamp": "2026-10-15T00:42:47+09:00",
          "tree_id": "ab7de8caf927d16cd67d0c38fdaa7fa7605ab4c6",
          "url": "https://github.com/Mattral/guardrail-rs/commit/728a1eda02411f6e348c9bdbeb2568690bb4c319"
        },
        "date": 1791992714729,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 351,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3658,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14356,
            "range": "± 138",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28494,
            "range": "± 693",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 1277,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 12819,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 49364,
            "range": "± 144",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 98056,
            "range": "± 151",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3704,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 14141,
            "range": "± 49",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b610ed66d29613547398429ccf9c1df544f52194",
          "message": "Merge pull request #28 from Mattral/perf/pii-single-pass\n\nperf(pii): ~2x faster redaction, scan once per pattern (checklist #7)",
          "timestamp": "2026-10-15T00:48:49+09:00",
          "tree_id": "8b9f7a59c4273ecd0aa4dcd1559c6edf37c98871",
          "url": "https://github.com/Mattral/guardrail-rs/commit/b610ed66d29613547398429ccf9c1df544f52194"
        },
        "date": 1791993127385,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 304,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3208,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12406,
            "range": "± 120",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24712,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 359,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4363,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17274,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24640,
            "range": "± 501",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 34669,
            "range": "± 567",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3199,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5419,
            "range": "± 25",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "37ba5b944b01e26a6af1483ca806b763c725ae45",
          "message": "fix(config): make the remaining documented-but-ignored settings work",
          "timestamp": "2026-10-14T15:48:56Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/29/commits/37ba5b944b01e26a6af1483ca806b763c725ae45"
        },
        "date": 1791993334028,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 364,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3664,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14321,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28500,
            "range": "± 203",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 456,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5492,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21695,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29543,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43500,
            "range": "± 71",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3699,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6948,
            "range": "± 40",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "d1149cc8775046e90e2f1900950e8fc87dc7ce34",
          "message": "docs: measured latency claims, drop vanity badge and 'production-grade' (checklist #6, #9, #10)",
          "timestamp": "2026-10-14T15:48:56Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/30/commits/d1149cc8775046e90e2f1900950e8fc87dc7ce34"
        },
        "date": 1791993911473,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 349,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3687,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14459,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28751,
            "range": "± 319",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 476,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5520,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21707,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29403,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43328,
            "range": "± 208",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3696,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6769,
            "range": "± 112",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "729aa05010d626eeeaf9fe8253d3c1208fa58b05",
          "message": "ci: dry-run publish the whole workspace together",
          "timestamp": "2026-10-14T15:48:56Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/31/commits/729aa05010d626eeeaf9fe8253d3c1208fa58b05"
        },
        "date": 1791993981053,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 346,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3664,
            "range": "± 155",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14324,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28509,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 452,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5516,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 20747,
            "range": "± 493",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29492,
            "range": "± 730",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43501,
            "range": "± 122",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3701,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6889,
            "range": "± 64",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f42e2c78a85f917cac326d334c9fd74ad91b1f07",
          "message": "Merge pull request #29 from Mattral/fix/wire-ignored-config\n\nfix(config): make the remaining documented-but-ignored settings work",
          "timestamp": "2026-10-15T01:04:03+09:00",
          "tree_id": "b845c34f0df4be9b0bd5585f5a8c4a1247c4b91d",
          "url": "https://github.com/Mattral/guardrail-rs/commit/f42e2c78a85f917cac326d334c9fd74ad91b1f07"
        },
        "date": 1791993993445,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 287,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3177,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12419,
            "range": "± 257",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24698,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 369,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4452,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17409,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 23718,
            "range": "± 523",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 34831,
            "range": "± 705",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3212,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5459,
            "range": "± 12",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "e7a1853ebb22834c8e44459a4ca2bb472da56c93",
          "message": "ci: dry-run publish the whole workspace together",
          "timestamp": "2026-10-14T16:04:15Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/31/commits/e7a1853ebb22834c8e44459a4ca2bb472da56c93"
        },
        "date": 1791994249111,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 213,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2382,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9502,
            "range": "± 394",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18779,
            "range": "± 1525",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 275,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3693,
            "range": "± 94",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 14124,
            "range": "± 983",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 19186,
            "range": "± 1216",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 28223,
            "range": "± 1684",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2417,
            "range": "± 136",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4456,
            "range": "± 86",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "68c25b0c8324ebb1bbadb490c77e8c91225746d6",
          "message": "fix(proxy): enforce max_body_size_bytes while reading the body",
          "timestamp": "2026-10-14T16:04:15Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/32/commits/68c25b0c8324ebb1bbadb490c77e8c91225746d6"
        },
        "date": 1791994280928,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 287,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3200,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12415,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24700,
            "range": "± 136",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 360,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4404,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17434,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 23674,
            "range": "± 201",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 34911,
            "range": "± 74",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3213,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5571,
            "range": "± 110",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "d866964d7ec445f472814f70c0568a89cc5119d6",
          "message": "fix(metrics): label request_duration_seconds by decision",
          "timestamp": "2026-10-14T16:04:15Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/33/commits/d866964d7ec445f472814f70c0568a89cc5119d6"
        },
        "date": 1791994424239,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 365,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3746,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14463,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28815,
            "range": "± 107",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 456,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5517,
            "range": "± 136",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21679,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29539,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43533,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3770,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 7119,
            "range": "± 14",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7b58baea06677ede80e705ca1f8b909959f77eaf",
          "message": "Merge pull request #31 from Mattral/ci/workspace-publish-dry-run\n\nci: dry-run publish the whole workspace; remove duplicate example that broke Windows builds",
          "timestamp": "2026-10-15T10:03:25+09:00",
          "tree_id": "b066e6eb18ed07a62beddc6969b4ac91f928e9a9",
          "url": "https://github.com/Mattral/guardrail-rs/commit/7b58baea06677ede80e705ca1f8b909959f77eaf"
        },
        "date": 1792026338580,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 198,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2258,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 8909,
            "range": "± 828",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 17670,
            "range": "± 547",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 263,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3473,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 13450,
            "range": "± 274",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 18171,
            "range": "± 134",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 26744,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2473,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4249,
            "range": "± 158",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "73588f53966a832b13f94e9a0207e5d0bd47481e",
          "message": "docs: measured latency claims, drop vanity badge and 'production-grade' (checklist #6, #9, #10)",
          "timestamp": "2026-10-15T01:03:30Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/30/commits/73588f53966a832b13f94e9a0207e5d0bd47481e"
        },
        "date": 1792026417422,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 200,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2273,
            "range": "± 73",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9214,
            "range": "± 234",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18389,
            "range": "± 1841",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 280,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3651,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 13919,
            "range": "± 550",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 18480,
            "range": "± 377",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 27115,
            "range": "± 335",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2402,
            "range": "± 108",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4479,
            "range": "± 190",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "050766e2e1934d7ae147af37055183560e5e4742",
          "message": "fix(proxy): enforce max_body_size_bytes while reading the body",
          "timestamp": "2026-10-15T01:03:30Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/32/commits/050766e2e1934d7ae147af37055183560e5e4742"
        },
        "date": 1792026454276,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 210,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2432,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9673,
            "range": "± 274",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18754,
            "range": "± 791",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 279,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3709,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 14319,
            "range": "± 130",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 19474,
            "range": "± 431",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 28664,
            "range": "± 281",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2479,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4611,
            "range": "± 122",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "b9ffc283625a05d330a91df85e54ffcadc7479f1",
          "message": "fix(metrics): label request_duration_seconds by decision",
          "timestamp": "2026-10-15T01:03:30Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/33/commits/b9ffc283625a05d330a91df85e54ffcadc7479f1"
        },
        "date": 1792026495374,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 364,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3664,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14312,
            "range": "± 146",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28476,
            "range": "± 257",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 458,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5537,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21847,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29710,
            "range": "± 573",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43763,
            "range": "± 288",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3695,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6753,
            "range": "± 19",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c4fc13cb873675b5e2f555f4c8723ed3421f182a",
          "message": "Merge pull request #33 from Mattral/fix/request-duration-label\n\nfix(metrics): label request_duration_seconds by decision",
          "timestamp": "2026-10-15T10:14:04+09:00",
          "tree_id": "d1ba07876c62a053b0830408529a1acbd4bef6d6",
          "url": "https://github.com/Mattral/guardrail-rs/commit/c4fc13cb873675b5e2f555f4c8723ed3421f182a"
        },
        "date": 1792027055302,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 287,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3175,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12405,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24696,
            "range": "± 224",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 366,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4498,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17582,
            "range": "± 57",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24017,
            "range": "± 472",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 35293,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3207,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5462,
            "range": "± 35",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "name": "Mattral",
            "username": "Mattral"
          },
          "id": "442e50223f71d1b4aaaef1d17c921d5080e5d2ae",
          "message": "release: bump to 0.2.0 (no tag, no publish)",
          "timestamp": "2026-10-15T01:14:10Z",
          "url": "https://github.com/Mattral/guardrail-rs/pull/35/commits/442e50223f71d1b4aaaef1d17c921d5080e5d2ae"
        },
        "date": 1792027229934,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 205,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2313,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9227,
            "range": "± 401",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18383,
            "range": "± 291",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 271,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3534,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 13765,
            "range": "± 618",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 18973,
            "range": "± 1134",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 27122,
            "range": "± 424",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2352,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4428,
            "range": "± 47",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d31b91d926e0ec0e7f32618f8d6f95d58ddcfe4d",
          "message": "Merge pull request #34 from Mattral/ci/bench-push-main-only\n\nci: only save benchmark results from main",
          "timestamp": "2026-10-15T10:18:22+09:00",
          "tree_id": "72670f286ede97bb7dc58b2eb3a24750534bfd04",
          "url": "https://github.com/Mattral/guardrail-rs/commit/d31b91d926e0ec0e7f32618f8d6f95d58ddcfe4d"
        },
        "date": 1792027236934,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 289,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3186,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12428,
            "range": "± 358",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24720,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 363,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4380,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17302,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24488,
            "range": "± 584",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 36177,
            "range": "± 595",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3197,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5556,
            "range": "± 44",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e17c5077ebdce2735c5549260262b3282fcfd12a",
          "message": "Merge pull request #35 from Mattral/release/v0.2.0\n\nrelease: bump to 0.2.0 (no tag, no publish)",
          "timestamp": "2026-10-15T11:38:57+09:00",
          "tree_id": "4e196978954edef72a738b600b130d1ceb6db8f9",
          "url": "https://github.com/Mattral/guardrail-rs/commit/e17c5077ebdce2735c5549260262b3282fcfd12a"
        },
        "date": 1792032080135,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 363,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3665,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14329,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28521,
            "range": "± 169",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 479,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5567,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21865,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29687,
            "range": "± 381",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43732,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3708,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6942,
            "range": "± 20",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "299bf457ccf104153231d99e9c53b375377b75ba",
          "message": "Merge pull request #36 from Mattral/feat/streaming-redaction\n\nfeat: real streaming + incremental PII redaction of streamed responses (checklist #3)",
          "timestamp": "2026-10-15T12:14:42+09:00",
          "tree_id": "5836bc092f0743213fc7552348473d7768ae7a72",
          "url": "https://github.com/Mattral/guardrail-rs/commit/299bf457ccf104153231d99e9c53b375377b75ba"
        },
        "date": 1792034259622,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 353,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3680,
            "range": "± 71",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14408,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28723,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 459,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5284,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21326,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 28976,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 42898,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 206430,
            "range": "± 3204",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 14172,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3727,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6551,
            "range": "± 16",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e4f7470dddaadb9c3485a14b79b33979de273965",
          "message": "Merge pull request #37 from Mattral/release/v0.3.0\n\nrelease: bump to 0.3.0; fix GitHub Release artifact download",
          "timestamp": "2026-10-15T12:28:24+09:00",
          "tree_id": "9cf63c832b16989b2c32b05ab57f7303afaa2520",
          "url": "https://github.com/Mattral/guardrail-rs/commit/e4f7470dddaadb9c3485a14b79b33979de273965"
        },
        "date": 1792035069086,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 358,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3709,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14493,
            "range": "± 44",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28838,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 450,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5298,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21434,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29120,
            "range": "± 462",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 42854,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 215259,
            "range": "± 989",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 14928,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3716,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6846,
            "range": "± 26",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "2f9ad8606f7217bf47287e229d057b447420a8a3",
          "message": "Merge branch 'release/v0.3.1'",
          "timestamp": "2026-10-26T19:19:39+09:00",
          "tree_id": "1cd14febdfb1b53bca8eaafc2d88dbb2ea6c8ee5",
          "url": "https://github.com/Mattral/guardrail-rs/commit/2f9ad8606f7217bf47287e229d057b447420a8a3"
        },
        "date": 1793010368271,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 347,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3633,
            "range": "± 149",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14260,
            "range": "± 3371",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28256,
            "range": "± 117",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 487,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5658,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 20853,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29609,
            "range": "± 186",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43122,
            "range": "± 225",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 213183,
            "range": "± 1768",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 15129,
            "range": "± 230",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3657,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6921,
            "range": "± 24",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "28241b514f803eb530e44bd7c0e0bdccca85fdfb",
          "message": "Merge branch 'docs/roadmap'",
          "timestamp": "2026-10-26T20:39:11+09:00",
          "tree_id": "864f56644ec4b69a43c38b6a9d5cd8d645cede37",
          "url": "https://github.com/Mattral/guardrail-rs/commit/28241b514f803eb530e44bd7c0e0bdccca85fdfb"
        },
        "date": 1793014991832,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 208,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2425,
            "range": "± 242",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9535,
            "range": "± 185",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 19173,
            "range": "± 581",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 285,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3670,
            "range": "± 165",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 14148,
            "range": "± 819",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 18903,
            "range": "± 530",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 27325,
            "range": "± 832",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 131226,
            "range": "± 3286",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 9639,
            "range": "± 188",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2462,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4483,
            "range": "± 114",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "5bf12e47cd8abd2c2a2f99b16c53b738b599ade1",
          "message": "Merge branch 'chore/edition-2024'",
          "timestamp": "2026-10-26T20:45:17+09:00",
          "tree_id": "5ef2caff1085c43cac6f3d45ee563bdc58afcd09",
          "url": "https://github.com/Mattral/guardrail-rs/commit/5bf12e47cd8abd2c2a2f99b16c53b738b599ade1"
        },
        "date": 1793015298101,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 349,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3650,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14256,
            "range": "± 223",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28310,
            "range": "± 211",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 458,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5371,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21708,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29357,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43126,
            "range": "± 456",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 213651,
            "range": "± 615",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 14973,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3663,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6669,
            "range": "± 90",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "be04a7cf8470172100de66ca73f683ebc65a3565",
          "message": "Merge branch 'docs/roadmap-libssl'",
          "timestamp": "2026-10-28T15:12:13+09:00",
          "tree_id": "07f73c861f7c6c0c6da538af753e8a0436b83af7",
          "url": "https://github.com/Mattral/guardrail-rs/commit/be04a7cf8470172100de66ca73f683ebc65a3565"
        },
        "date": 1793174517594,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 200,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2289,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9061,
            "range": "± 156",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 17865,
            "range": "± 691",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 286,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3743,
            "range": "± 113",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 13930,
            "range": "± 216",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 19325,
            "range": "± 1326",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 28311,
            "range": "± 471",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 133252,
            "range": "± 5278",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 9602,
            "range": "± 195",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2301,
            "range": "± 53",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4446,
            "range": "± 214",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "86af2347f66383eb8ecad7e84fb00dd20de08372",
          "message": "Merge branch 'release/v0.4.0'",
          "timestamp": "2026-11-06T11:36:13+09:00",
          "tree_id": "9f2824f6c2ff18efdb72759398c8219f9de29652",
          "url": "https://github.com/Mattral/guardrail-rs/commit/86af2347f66383eb8ecad7e84fb00dd20de08372"
        },
        "date": 1793932784427,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 348,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3658,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14332,
            "range": "± 519",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28377,
            "range": "± 219",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 476,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5505,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21594,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29363,
            "range": "± 1811",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43220,
            "range": "± 177",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 214493,
            "range": "± 1400",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 15150,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3678,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6767,
            "range": "± 88",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "32a3c491d59f743870183b4cb665a93fb83d1134",
          "message": "Merge branch 'docs/evaluation-status'",
          "timestamp": "2026-11-20T13:59:05+09:00",
          "tree_id": "4385567097b92adf567d3623eccda91b188ad5d1",
          "url": "https://github.com/Mattral/guardrail-rs/commit/32a3c491d59f743870183b4cb665a93fb83d1134"
        },
        "date": 1795150943347,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 273,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3137,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12284,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24506,
            "range": "± 159",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 340,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4403,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17362,
            "range": "± 174",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 23533,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 34736,
            "range": "± 491",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 158154,
            "range": "± 1350",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12218,
            "range": "± 185",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3173,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5390,
            "range": "± 129",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "20a8ad93389ff7c190da333007b9a0ff7912af9f",
          "message": "Merge branch 'ci/onnx-windows-target-dirs'",
          "timestamp": "2026-11-20T14:10:42+09:00",
          "tree_id": "67d9aa02269a3993f77cb46f4127289564854b52",
          "url": "https://github.com/Mattral/guardrail-rs/commit/20a8ad93389ff7c190da333007b9a0ff7912af9f"
        },
        "date": 1795151615218,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 327,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3679,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14421,
            "range": "± 168",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 28720,
            "range": "± 168",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 493,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5909,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 23239,
            "range": "± 537",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 31596,
            "range": "± 134",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 46557,
            "range": "± 190",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 213552,
            "range": "± 7030",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 16000,
            "range": "± 69",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3630,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6532,
            "range": "± 68",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "d899646ed2956896668c9816242bfd6e3be13923",
          "message": "Merge branch 'build/ort-rc15'",
          "timestamp": "2026-11-20T14:20:38+09:00",
          "tree_id": "02aa1379c25287c6a3d3ebba7c610da1fe3fc654",
          "url": "https://github.com/Mattral/guardrail-rs/commit/d899646ed2956896668c9816242bfd6e3be13923"
        },
        "date": 1795152246874,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 256,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3229,
            "range": "± 99",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12750,
            "range": "± 142",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25398,
            "range": "± 657",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 339,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4843,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18617,
            "range": "± 159",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 25197,
            "range": "± 265",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 37192,
            "range": "± 126",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 168120,
            "range": "± 4037",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 13057,
            "range": "± 288",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3267,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5856,
            "range": "± 17",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "7fbeecd1c430e28cd96138ec64279e90d524a524",
          "message": "Merge branch 'release/v0.5.0'",
          "timestamp": "2026-11-20T14:25:39+09:00",
          "tree_id": "89e96b9f0fa3a57543afd959ff43e9f3e83932d6",
          "url": "https://github.com/Mattral/guardrail-rs/commit/7fbeecd1c430e28cd96138ec64279e90d524a524"
        },
        "date": 1795152517769,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 309,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3578,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14041,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 27971,
            "range": "± 110",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 409,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5453,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21544,
            "range": "± 334",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 29128,
            "range": "± 189",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 41106,
            "range": "± 467",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 200747,
            "range": "± 4997",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 14943,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3671,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6675,
            "range": "± 52",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "d0ad89a16f5909d79a6a51df07d4417f32583c90",
          "message": "Merge branch 'feat/detection-eval'",
          "timestamp": "2026-11-20T15:26:25+09:00",
          "tree_id": "7ef5f88a6264ffd55280d5d998eecafdf838a44d",
          "url": "https://github.com/Mattral/guardrail-rs/commit/d0ad89a16f5909d79a6a51df07d4417f32583c90"
        },
        "date": 1795156159062,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 275,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3235,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12688,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25192,
            "range": "± 80",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 352,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4373,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17301,
            "range": "± 252",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 23504,
            "range": "± 44",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 34756,
            "range": "± 443",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 151583,
            "range": "± 506",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12216,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3167,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5352,
            "range": "± 8",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "00a97bf8837db861584fe1bfa6148f5bee1f47c0",
          "message": "chore: remove a Python bytecode file and ignore __pycache__",
          "timestamp": "2026-11-20T15:49:05+09:00",
          "tree_id": "fc6316d740248e1f0a95a7beccd46c6740094418",
          "url": "https://github.com/Mattral/guardrail-rs/commit/00a97bf8837db861584fe1bfa6148f5bee1f47c0"
        },
        "date": 1795157523975,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 265,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3140,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12325,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24598,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 339,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4378,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17423,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 23642,
            "range": "± 797",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 34791,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 153433,
            "range": "± 255",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12051,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3168,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5284,
            "range": "± 25",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "0b53c82540d92b3c1347d2aebc41a6933ef5cfde",
          "message": "Merge branch 'docs/rules-process-and-failure-mode'",
          "timestamp": "2026-11-20T15:58:37+09:00",
          "tree_id": "2b0ceab34cc31836e4b9a93c7e906699b5b388c4",
          "url": "https://github.com/Mattral/guardrail-rs/commit/0b53c82540d92b3c1347d2aebc41a6933ef5cfde"
        },
        "date": 1795158112490,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 201,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2584,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 10217,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 20328,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 295,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4087,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 16175,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 21906,
            "range": "± 51",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 32355,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 140999,
            "range": "± 412",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 11193,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2615,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4948,
            "range": "± 28",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "ea00a84088d7c7b4370a9da7356d46489810b126",
          "message": "Merge branch 'fix/url-2.5.9'",
          "timestamp": "2026-11-30T14:42:07+09:00",
          "tree_id": "ef499e9ed5bcfa6366519ced7799355d16469efe",
          "url": "https://github.com/Mattral/guardrail-rs/commit/ea00a84088d7c7b4370a9da7356d46489810b126"
        },
        "date": 1796017524292,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 192,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2431,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9413,
            "range": "± 413",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 19419,
            "range": "± 570",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 268,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3859,
            "range": "± 135",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 14729,
            "range": "± 474",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 20241,
            "range": "± 684",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 30049,
            "range": "± 484",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 127348,
            "range": "± 1246",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 10355,
            "range": "± 734",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2538,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4629,
            "range": "± 93",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "c5ad0ed71eff213c17e90a6053f16e4066e0af79",
          "message": "Merge branch 'feat/pii-eval'",
          "timestamp": "2026-11-30T15:12:43+09:00",
          "tree_id": "2641bf22981c76a153c6fbd35a20aa8d82c2604a",
          "url": "https://github.com/Mattral/guardrail-rs/commit/c5ad0ed71eff213c17e90a6053f16e4066e0af79"
        },
        "date": 1796019348640,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 201,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2570,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 10144,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 20158,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 286,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4081,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 16081,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 21801,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 32076,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 140899,
            "range": "± 241",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 11158,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2607,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4889,
            "range": "± 8",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "29be0236e2edc5c97d279e49a3379c5365b10938",
          "message": "Merge branch 'fix/pii-patterns'",
          "timestamp": "2026-11-30T15:23:41+09:00",
          "tree_id": "bde404ccb052073e9ed5b307dbff94e319992780",
          "url": "https://github.com/Mattral/guardrail-rs/commit/29be0236e2edc5c97d279e49a3379c5365b10938"
        },
        "date": 1796020003041,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 254,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3261,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12863,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25535,
            "range": "± 187",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 337,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4917,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18800,
            "range": "± 113",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 25411,
            "range": "± 488",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 37695,
            "range": "± 310",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 170597,
            "range": "± 1190",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 13127,
            "range": "± 107",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3285,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5962,
            "range": "± 43",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "68c67e31a2625490920a14abe5ec4e41fde893e7",
          "message": "Merge branch 'feat/pii-api-key-context'",
          "timestamp": "2026-11-30T15:32:33+09:00",
          "tree_id": "2b5d147a2f059671b6a1abf9045ee9f381cac47e",
          "url": "https://github.com/Mattral/guardrail-rs/commit/68c67e31a2625490920a14abe5ec4e41fde893e7"
        },
        "date": 1796020536773,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 202,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2575,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 10169,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 20257,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 303,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4246,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 16661,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 22640,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 33257,
            "range": "± 118",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 146482,
            "range": "± 636",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 11517,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2604,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5119,
            "range": "± 10",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "ce0c78ec0bbe24f7b85147e89717690ca95c0dbf",
          "message": "refactor(proxy): box the overload response in take_place\n\nKeeps the Err variant small, as clippy's result_large_err asks, matching\nadmit().",
          "timestamp": "2026-11-30T15:37:06+09:00",
          "tree_id": "0327df17703a05c03c666e4f7d1825f34ed6f3ca",
          "url": "https://github.com/Mattral/guardrail-rs/commit/ce0c78ec0bbe24f7b85147e89717690ca95c0dbf"
        },
        "date": 1796020809107,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 265,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3120,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12224,
            "range": "± 109",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24340,
            "range": "± 281",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 354,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4670,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17881,
            "range": "± 542",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24252,
            "range": "± 83",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 37166,
            "range": "± 436",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 160079,
            "range": "± 866",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12570,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3190,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5765,
            "range": "± 12",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "2b515824632c304551b3d6b48b3ca812a7401d05",
          "message": "Merge branch 'feat/responses-stream-redaction'",
          "timestamp": "2026-11-30T15:46:27+09:00",
          "tree_id": "72fa0f8e28373b814ec75bc06d038f6799a970a6",
          "url": "https://github.com/Mattral/guardrail-rs/commit/2b515824632c304551b3d6b48b3ca812a7401d05"
        },
        "date": 1796021367343,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 259,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3331,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13176,
            "range": "± 80",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26151,
            "range": "± 226",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 353,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5215,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 19859,
            "range": "± 137",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 27014,
            "range": "± 177",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 39741,
            "range": "± 504",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 182124,
            "range": "± 1308",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 13948,
            "range": "± 92",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3347,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6268,
            "range": "± 40",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "10f179f87fab53a98afae8cba00416c3c7951856",
          "message": "Merge branch 'feat/injection-rules-jackhhao'",
          "timestamp": "2026-11-30T16:00:50+09:00",
          "tree_id": "32de97de91169e75c9bac2a0405050a0422188e6",
          "url": "https://github.com/Mattral/guardrail-rs/commit/10f179f87fab53a98afae8cba00416c3c7951856"
        },
        "date": 1796022236722,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 282,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3303,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12942,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26129,
            "range": "± 485",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 362,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4681,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18871,
            "range": "± 256",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 25537,
            "range": "± 639",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 37819,
            "range": "± 262",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 156555,
            "range": "± 323",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 13138,
            "range": "± 96",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3419,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5563,
            "range": "± 19",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "committer": {
            "email": "mattralminn@gmail.com",
            "name": "Mattral",
            "username": "Mattral"
          },
          "distinct": true,
          "id": "1d209d71a387cfb461224485962c3bebde0d7841",
          "message": "Merge branch 'release/v0.6.0'",
          "timestamp": "2026-11-30T16:05:15+09:00",
          "tree_id": "4eaae9d3483e2c853496ce74f75eb8f18e180c76",
          "url": "https://github.com/Mattral/guardrail-rs/commit/1d209d71a387cfb461224485962c3bebde0d7841"
        },
        "date": 1796022493011,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 321,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3780,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14869,
            "range": "± 220",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 29586,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 434,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5614,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21989,
            "range": "± 566",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 28457,
            "range": "± 311",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 43775,
            "range": "± 973",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 205535,
            "range": "± 2800",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 15392,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3807,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6694,
            "range": "± 58",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cbab86fd9e5b6ea6c1aed8b4143779dfea0d4524",
          "message": "Merge pull request #40 from Mattral/test/toxicity-eval\n\ntest: measure the toxicity model on wiki_toxic",
          "timestamp": "2026-12-01T12:27:10+09:00",
          "tree_id": "15d7ccfe6f464e5117b3a84669d237fd5362c3a5",
          "url": "https://github.com/Mattral/guardrail-rs/commit/cbab86fd9e5b6ea6c1aed8b4143779dfea0d4524"
        },
        "date": 1796095807583,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 358,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 4252,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 16746,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 33430,
            "range": "± 166",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 463,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5976,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 23180,
            "range": "± 103",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 31420,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 46188,
            "range": "± 1093",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 202159,
            "range": "± 4049",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 16711,
            "range": "± 597",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 4283,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 7072,
            "range": "± 38",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "219927faf576f35cd8c4fa68b92cd5294244e1c9",
          "message": "Merge pull request #41 from Mattral/docs/roadmap-direction\n\ndocs(roadmap): add a direction section with measurable gates",
          "timestamp": "2026-12-01T13:09:22+09:00",
          "tree_id": "3a6e85a31bcf05b3417a4685154608b5e0bd43ba",
          "url": "https://github.com/Mattral/guardrail-rs/commit/219927faf576f35cd8c4fa68b92cd5294244e1c9"
        },
        "date": 1796098337085,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 277,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3311,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12940,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25829,
            "range": "± 264",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 355,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4650,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17861,
            "range": "± 199",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24361,
            "range": "± 609",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 35734,
            "range": "± 495",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 161014,
            "range": "± 985",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12668,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3328,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5507,
            "range": "± 13",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d9d301a9d0f814bc67be9c9afce54087a637f699",
          "message": "Merge pull request #42 from Mattral/feat/load-defaults\n\nfeat: default request limit of 16 and a queue limit per ONNX stage",
          "timestamp": "2026-12-01T13:27:10+09:00",
          "tree_id": "cbc71b54353cd1a275540cc2909b3786387a136e",
          "url": "https://github.com/Mattral/guardrail-rs/commit/d9d301a9d0f814bc67be9c9afce54087a637f699"
        },
        "date": 1796099400670,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 284,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3357,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13180,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26279,
            "range": "± 373",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 366,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4582,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17874,
            "range": "± 95",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24348,
            "range": "± 692",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 35800,
            "range": "± 629",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 156671,
            "range": "± 957",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12556,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3340,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5490,
            "range": "± 178",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8e8ab4be0ac86f6baf36e0f74ee0d342b27db4f9",
          "message": "Merge pull request #43 from Mattral/release/v0.7.0\n\nrelease: bump workspace to 0.7.0",
          "timestamp": "2026-12-01T13:42:44+09:00",
          "tree_id": "5cf343ce4f26aa23e393c0efd6fd8b8977a1a7e4",
          "url": "https://github.com/Mattral/guardrail-rs/commit/8e8ab4be0ac86f6baf36e0f74ee0d342b27db4f9"
        },
        "date": 1796100342519,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 322,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3821,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14981,
            "range": "± 158",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 29863,
            "range": "± 150",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 444,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5763,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 22450,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 30532,
            "range": "± 313",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 44726,
            "range": "± 170",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 207328,
            "range": "± 3133",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 15607,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3854,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6942,
            "range": "± 53",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ab28a7742c2926c4ad80663048355341278217f0",
          "message": "Merge pull request #44 from Mattral/docs/changelog-0.7.0-date\n\ndocs(changelog): date 0.7.0 2026-12-02",
          "timestamp": "2026-12-02T14:22:10+09:00",
          "tree_id": "00d802f0e66194ad318e9d2ba31910921d37c44a",
          "url": "https://github.com/Mattral/guardrail-rs/commit/ab28a7742c2926c4ad80663048355341278217f0"
        },
        "date": 1796189099623,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 191,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2497,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9799,
            "range": "± 294",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 19200,
            "range": "± 354",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 265,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3665,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 13866,
            "range": "± 165",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 18836,
            "range": "± 653",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 28419,
            "range": "± 701",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 124184,
            "range": "± 1492",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 10000,
            "range": "± 506",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2397,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4294,
            "range": "± 84",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f657c02a335d06a5c924f30757bd905b1d5f37c7",
          "message": "Merge pull request #45 from Mattral/feat/config-stability\n\nfeat(config)!: settle keys and types before 1.0",
          "timestamp": "2026-12-04T14:38:05+09:00",
          "tree_id": "f400a315bac9b6bad756267881c29e5356656aa6",
          "url": "https://github.com/Mattral/guardrail-rs/commit/f657c02a335d06a5c924f30757bd905b1d5f37c7"
        },
        "date": 1796362876324,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 278,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3400,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12991,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25900,
            "range": "± 240",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 358,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4531,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17984,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24301,
            "range": "± 647",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 36405,
            "range": "± 1715",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 157808,
            "range": "± 2504",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12429,
            "range": "± 477",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3349,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5623,
            "range": "± 20",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c8c8f9780ffe5734ea594e76ec39d0f496a68b48",
          "message": "Merge pull request #46 from Mattral/feat/config-reload-docs\n\nfeat(config): reuse loaded ONNX models on reload and warn about startup-only keys",
          "timestamp": "2026-12-04T14:58:12+09:00",
          "tree_id": "a6d3036a445156823766537d265abf332a0c3bb5",
          "url": "https://github.com/Mattral/guardrail-rs/commit/c8c8f9780ffe5734ea594e76ec39d0f496a68b48"
        },
        "date": 1796364068648,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 320,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3830,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 15026,
            "range": "± 301",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 29944,
            "range": "± 219",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 432,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5713,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 22301,
            "range": "± 200",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 30332,
            "range": "± 301",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 44367,
            "range": "± 781",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 208520,
            "range": "± 1268",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 15726,
            "range": "± 238",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3850,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6936,
            "range": "± 64",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f0da7ab9f59fbf1d1a538ed4b9b7341d88ee2ad3",
          "message": "Merge pull request #47 from Mattral/feat/policy-conditions-and\n\nfeat(policy)!: combine a rule's conditions with AND",
          "timestamp": "2026-12-04T15:20:25+09:00",
          "tree_id": "4c8c8f961474273e62c5bd17a43a9cc5f4a64798",
          "url": "https://github.com/Mattral/guardrail-rs/commit/f0da7ab9f59fbf1d1a538ed4b9b7341d88ee2ad3"
        },
        "date": 1796365397799,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 320,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3812,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 15003,
            "range": "± 338",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 29865,
            "range": "± 366",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 452,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5758,
            "range": "± 108",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 21380,
            "range": "± 74",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 30528,
            "range": "± 237",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 42517,
            "range": "± 521",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 207975,
            "range": "± 3550",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 15770,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3842,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6897,
            "range": "± 77",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ced2dbb2162f6989ecad20ce6918a7a4f160b5ac",
          "message": "Merge pull request #48 from Mattral/chore/repo-cleanup\n\nchore: remove an old working note and internal spec references",
          "timestamp": "2026-12-04T15:29:23+09:00",
          "tree_id": "1846e4ed417d2d58ab11da7d9d981bd7973e7c41",
          "url": "https://github.com/Mattral/guardrail-rs/commit/ced2dbb2162f6989ecad20ce6918a7a4f160b5ac"
        },
        "date": 1796365930922,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 276,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3324,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12963,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25793,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 354,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4576,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18032,
            "range": "± 465",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24490,
            "range": "± 182",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 35924,
            "range": "± 503",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 159713,
            "range": "± 779",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12725,
            "range": "± 258",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3351,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5480,
            "range": "± 12",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c34754b6e5e01098f5a54346d8d35b97c97bf028",
          "message": "Merge pull request #50 from Mattral/fix/serde-json-1.0.157\n\nfix(deps): update serde_json, rustix, serde and pin-project-lite",
          "timestamp": "2026-12-11T15:42:58+09:00",
          "tree_id": "930ba9683e1fc146d90f7e76f5da949666e294ed",
          "url": "https://github.com/Mattral/guardrail-rs/commit/c34754b6e5e01098f5a54346d8d35b97c97bf028"
        },
        "date": 1796971584386,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 252,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3162,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12300,
            "range": "± 690",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 24551,
            "range": "± 989",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 322,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4689,
            "range": "± 215",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17732,
            "range": "± 662",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24262,
            "range": "± 1100",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 35729,
            "range": "± 1690",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 162782,
            "range": "± 7275",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12335,
            "range": "± 570",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3179,
            "range": "± 144",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5618,
            "range": "± 212",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "950946c3685043aeb427003bfe3ee74255415f09",
          "message": "Merge pull request #51 from Mattral/feat/injection-text-normalization\n\nfeat(injection): match rules against normalized text as well",
          "timestamp": "2026-12-14T12:14:26+09:00",
          "tree_id": "9bf595b2d3d9351cf882fff165f0d1b9dfd019d8",
          "url": "https://github.com/Mattral/guardrail-rs/commit/950946c3685043aeb427003bfe3ee74255415f09"
        },
        "date": 1797218305433,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 284,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3312,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12973,
            "range": "± 44",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25882,
            "range": "± 290",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3386588,
            "range": "± 13811",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3979019,
            "range": "± 21172",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3526881,
            "range": "± 11722",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 5075243,
            "range": "± 44919",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 9975948,
            "range": "± 84527",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 8840238,
            "range": "± 48770",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 371,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4534,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18678,
            "range": "± 460",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24288,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 35540,
            "range": "± 1112",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 156454,
            "range": "± 1401",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12727,
            "range": "± 104",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3754,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5472,
            "range": "± 48",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "488920610ca017d0f4d7b415e3730da548bb2ba6",
          "message": "Merge pull request #52 from Mattral/feat/onnx-window-interleaving\n\nfeat(onnx): score long input one window at a time",
          "timestamp": "2026-12-14T15:23:20+09:00",
          "tree_id": "ae65f9b3aee9a2cdff92129d0580ebe28deae744",
          "url": "https://github.com/Mattral/guardrail-rs/commit/488920610ca017d0f4d7b415e3730da548bb2ba6"
        },
        "date": 1797229630836,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 286,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3325,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13023,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25934,
            "range": "± 183",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3378681,
            "range": "± 3360",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3954804,
            "range": "± 10551",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3504132,
            "range": "± 6767",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 5061105,
            "range": "± 10808",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 9933507,
            "range": "± 19298",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 8839771,
            "range": "± 75963",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 358,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4708,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 19457,
            "range": "± 410",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 25148,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 36788,
            "range": "± 979",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 157892,
            "range": "± 983",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12490,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3404,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5472,
            "range": "± 30",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "785fad204e7c40edde0636c8547c0653c52f073b",
          "message": "Merge pull request #53 from Mattral/docs/onnx-rust-version\n\ndocs: state the Rust version the onnx feature needs",
          "timestamp": "2026-12-14T15:46:44+09:00",
          "tree_id": "b141e64179cefad2a7e9d57cf256bcf4b39f79c4",
          "url": "https://github.com/Mattral/guardrail-rs/commit/785fad204e7c40edde0636c8547c0653c52f073b"
        },
        "date": 1797231032733,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 285,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3320,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 12979,
            "range": "± 99",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25870,
            "range": "± 224",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3368088,
            "range": "± 10912",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3977939,
            "range": "± 48943",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3513601,
            "range": "± 4680",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 5083423,
            "range": "± 46519",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 9948266,
            "range": "± 61452",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 8830799,
            "range": "± 11308",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 356,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4663,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 17993,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24350,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 36011,
            "range": "± 637",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 158200,
            "range": "± 3500",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12460,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3349,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5488,
            "range": "± 61",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "542ed6b547835babb503db8515a6a19eed9cd598",
          "message": "Merge pull request #54 from Mattral/docs/pre-release-review\n\ndocs: tidy the unreleased changelog before 1.0",
          "timestamp": "2026-12-14T15:56:25+09:00",
          "tree_id": "c9d143cf93be6c3dff5ce8335bd932f4c072b8d5",
          "url": "https://github.com/Mattral/guardrail-rs/commit/542ed6b547835babb503db8515a6a19eed9cd598"
        },
        "date": 1797231619208,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 285,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3326,
            "range": "± 51",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13096,
            "range": "± 275",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 25906,
            "range": "± 425",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3375470,
            "range": "± 40915",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3981839,
            "range": "± 15858",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3543369,
            "range": "± 44379",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 5072566,
            "range": "± 28021",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 10013599,
            "range": "± 290523",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 8847402,
            "range": "± 64399",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 359,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4538,
            "range": "± 385",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18863,
            "range": "± 422",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24260,
            "range": "± 340",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 35699,
            "range": "± 459",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 158115,
            "range": "± 1147",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12515,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3341,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5597,
            "range": "± 90",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "af2fbc1c02136f4ca999d9d0433b087a816a120f",
          "message": "Merge pull request #55 from Mattral/feat/api-surface-1.0\n\nfeat(proxy): narrow the supported API before 1.0",
          "timestamp": "2026-12-14T16:03:28+09:00",
          "tree_id": "09dd7cd2f46923a0d3b39197fd30822aa019a220",
          "url": "https://github.com/Mattral/guardrail-rs/commit/af2fbc1c02136f4ca999d9d0433b087a816a120f"
        },
        "date": 1797232054449,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 330,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3814,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 15004,
            "range": "± 299",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 29922,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3959642,
            "range": "± 12125",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 5017142,
            "range": "± 53718",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 4568137,
            "range": "± 63874",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 6358188,
            "range": "± 67966",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 12390634,
            "range": "± 36782",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 11299386,
            "range": "± 19747",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 458,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5771,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 22655,
            "range": "± 213",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 30865,
            "range": "± 536",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 45114,
            "range": "± 852",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 210910,
            "range": "± 3432",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 15741,
            "range": "± 398",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3860,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6916,
            "range": "± 68",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f53ec308687ec5e8f5229f633be6a8681fba5f45",
          "message": "Merge pull request #56 from Mattral/release/v1.0.0\n\nrelease: 1.0.0",
          "timestamp": "2026-12-14T16:35:08+09:00",
          "tree_id": "7200bd19b5d9e5ae288e8f92956db4e9bca28a66",
          "url": "https://github.com/Mattral/guardrail-rs/commit/f53ec308687ec5e8f5229f633be6a8681fba5f45"
        },
        "date": 1797233946903,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 206,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2682,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 10030,
            "range": "± 329",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 19914,
            "range": "± 797",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 2594928,
            "range": "± 31820",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3304571,
            "range": "± 101499",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 2707739,
            "range": "± 67303",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 3784705,
            "range": "± 408291",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 7696429,
            "range": "± 89722",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 6969522,
            "range": "± 164612",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 263,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3843,
            "range": "± 159",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 14031,
            "range": "± 316",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 19141,
            "range": "± 1840",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 28823,
            "range": "± 1604",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 126841,
            "range": "± 1722",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 10193,
            "range": "± 255",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2663,
            "range": "± 271",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4527,
            "range": "± 377",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "21d67f30da444e71f769ba2806fb18d22fb6ed3d",
          "message": "Merge pull request #57 from Mattral/test/eval-without-normalization\n\ntest(eval): report disguised injections without normalization",
          "timestamp": "2026-12-15T16:35:04+09:00",
          "tree_id": "e1342497ec0194d702e4fe9bb83e4d101503fe46",
          "url": "https://github.com/Mattral/guardrail-rs/commit/21d67f30da444e71f769ba2806fb18d22fb6ed3d"
        },
        "date": 1797320347822,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 324,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3794,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 14934,
            "range": "± 121",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 29755,
            "range": "± 117",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3905024,
            "range": "± 27146",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 4808886,
            "range": "± 14275",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 4299713,
            "range": "± 32793",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 6058154,
            "range": "± 24940",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 12069085,
            "range": "± 33554",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 11128255,
            "range": "± 31106",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 433,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 5666,
            "range": "± 104",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 22123,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 30022,
            "range": "± 286",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 44009,
            "range": "± 969",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 205883,
            "range": "± 1054",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 15383,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3845,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 6939,
            "range": "± 92",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7ed06d151d652c83f82ab8807212a63902ab5c68",
          "message": "Merge pull request #58 from Mattral/test/onnx-threshold-sweep\n\ntest(onnx): sweep the injection model's threshold",
          "timestamp": "2026-12-16T12:36:00+09:00",
          "tree_id": "c49f2064271498eb990feb587a04c6b5caa4f9aa",
          "url": "https://github.com/Mattral/guardrail-rs/commit/7ed06d151d652c83f82ab8807212a63902ab5c68"
        },
        "date": 1797392393262,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 203,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2404,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 9602,
            "range": "± 631",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 18815,
            "range": "± 744",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 2466258,
            "range": "± 75086",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3248843,
            "range": "± 95971",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 2682647,
            "range": "± 44778",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 3577940,
            "range": "± 112008",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 7218847,
            "range": "± 172324",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 6661632,
            "range": "± 198762",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 258,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3750,
            "range": "± 262",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 14447,
            "range": "± 335",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 19368,
            "range": "± 1315",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 28603,
            "range": "± 1061",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 121363,
            "range": "± 3050",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 9757,
            "range": "± 1125",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2351,
            "range": "± 53",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4298,
            "range": "± 64",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7fbef227da9cfa7549a0ded4132f427bc9f7a613",
          "message": "Merge pull request #59 from Mattral/docs/maintenance-mode\n\ndocs: state that guardrail-rs is maintained for security fixes",
          "timestamp": "2026-12-18T14:08:33+09:00",
          "tree_id": "71c1e585eefa5a6dd7118a442dd8b99119c80c48",
          "url": "https://github.com/Mattral/guardrail-rs/commit/7fbef227da9cfa7549a0ded4132f427bc9f7a613"
        },
        "date": 1797570739969,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 287,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3389,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13138,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26210,
            "range": "± 111",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3382418,
            "range": "± 7631",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3994487,
            "range": "± 11774",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3537050,
            "range": "± 9409",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 4839145,
            "range": "± 10476",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 9982826,
            "range": "± 39408",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 8923084,
            "range": "± 50623",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 377,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4814,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18957,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 25878,
            "range": "± 142",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 37998,
            "range": "± 436",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 158190,
            "range": "± 918",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12504,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3384,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5529,
            "range": "± 9",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "46edd81b4b6b72276bb93c43c20bf3e303cf5551",
          "message": "Merge pull request #61 from Mattral/docs/pipeline-latency-1-0\n\ndocs: measure the pipeline latency on the 1.0.1 code",
          "timestamp": "2026-12-18T14:23:55+09:00",
          "tree_id": "2149e9f83be55b288ff9bc81f1b7fbd27d01b228",
          "url": "https://github.com/Mattral/guardrail-rs/commit/46edd81b4b6b72276bb93c43c20bf3e303cf5551"
        },
        "date": 1797571669487,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 292,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3354,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13117,
            "range": "± 358",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26158,
            "range": "± 230",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3388719,
            "range": "± 4557",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3996988,
            "range": "± 6075",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3539755,
            "range": "± 30041",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 4836800,
            "range": "± 14147",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 10001124,
            "range": "± 90347",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 8860129,
            "range": "± 13931",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 358,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4673,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18003,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24518,
            "range": "± 161",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 36052,
            "range": "± 115",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 159613,
            "range": "± 873",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12559,
            "range": "± 207",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3394,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5563,
            "range": "± 74",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "16def3d915b05966f0f4619f58fdc5a6ef13c492",
          "message": "Merge pull request #60 from Mattral/release/1.0.1\n\nrelease: 1.0.1",
          "timestamp": "2026-12-18T14:37:19+09:00",
          "tree_id": "ce25a109d701c2a28a552e8bd61e85fe1f6ffaed",
          "url": "https://github.com/Mattral/guardrail-rs/commit/16def3d915b05966f0f4619f58fdc5a6ef13c492"
        },
        "date": 1797572503367,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 225,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2703,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 10632,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 21118,
            "range": "± 144",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 2814188,
            "range": "± 2928",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3604499,
            "range": "± 6989",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3523396,
            "range": "± 4115",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 4636510,
            "range": "± 7769",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 8893148,
            "range": "± 16869",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 8439920,
            "range": "± 10343",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 303,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4222,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 16585,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 22551,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 33117,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 145701,
            "range": "± 482",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 11530,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2741,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5092,
            "range": "± 33",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d593ee3a780ea2791a91452deaa061afcc211da2",
          "message": "Merge pull request #67 from Mattral/docs/changelog-1-0-2\n\ndocs: add changelog entries for the detection and proxy fixes",
          "timestamp": "2026-12-24T20:55:15+09:00",
          "tree_id": "abba449b0bce517e520fc51a33fcdc6c72220054",
          "url": "https://github.com/Mattral/guardrail-rs/commit/d593ee3a780ea2791a91452deaa061afcc211da2"
        },
        "date": 1798113825790,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 288,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 3386,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 13191,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 26266,
            "range": "± 242",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 3410552,
            "range": "± 15441",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3991494,
            "range": "± 8466",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3511093,
            "range": "± 33485",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 4808654,
            "range": "± 6904",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 9975688,
            "range": "± 85657",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 8862463,
            "range": "± 138992",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 359,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 4683,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 18293,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 24668,
            "range": "± 637",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 37813,
            "range": "± 327",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 159666,
            "range": "± 2500",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 12605,
            "range": "± 160",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 3399,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 5475,
            "range": "± 95",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "88831350+Mattral@users.noreply.github.com",
            "name": "Min Htet Myet",
            "username": "Mattral"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6e6adbce5be407029fce981c40ecf210446a332b",
          "message": "Merge pull request #68 from Mattral/fix/card-then-letter\n\nfix(pii): find a card number with a letter right after it",
          "timestamp": "2026-12-24T21:48:42+09:00",
          "tree_id": "9d3fc4e1c7bc3771b591610ec39c2b6abdb76cba",
          "url": "https://github.com/Mattral/guardrail-rs/commit/6e6adbce5be407029fce981c40ecf210446a332b"
        },
        "date": 1798116760034,
        "tool": "cargo",
        "benches": [
          {
            "name": "regex_injection_scanner/64B",
            "value": 210,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/1024B",
            "value": 2506,
            "range": "± 96",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/4096B",
            "value": 10021,
            "range": "± 793",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner/8192B",
            "value": 19699,
            "range": "± 677",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/english",
            "value": 2630108,
            "range": "± 77481",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/japanese",
            "value": 3393683,
            "range": "± 206835",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/korean",
            "value": 3295143,
            "range": "± 151450",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/russian",
            "value": 4107801,
            "range": "± 64275",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/french",
            "value": 8477868,
            "range": "± 267871",
            "unit": "ns/iter"
          },
          {
            "name": "regex_injection_scanner_1MiB/full_width",
            "value": 7896703,
            "range": "± 377313",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/46B",
            "value": 289,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/742B",
            "value": 3973,
            "range": "± 199",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/2998B",
            "value": 15387,
            "range": "± 587",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/4079B",
            "value": 20922,
            "range": "± 1362",
            "unit": "ns/iter"
          },
          {
            "name": "pii_redactor/6034B",
            "value": 30676,
            "range": "± 191",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_in_4B_deltas",
            "value": 138734,
            "range": "± 11409",
            "unit": "ns/iter"
          },
          {
            "name": "pii_stream/2058B_whole_text_baseline",
            "value": 10715,
            "range": "± 782",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/regex_injection_async_clean",
            "value": 2531,
            "range": "± 157",
            "unit": "ns/iter"
          },
          {
            "name": "stage_evaluate_async/pii_redactor_async_with_pii",
            "value": 4722,
            "range": "± 211",
            "unit": "ns/iter"
          }
        ]
      }
    ]
  }
}