# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [4.0.1] - 2026-12-18

### Changed

- In Git builds without a matching release tag, `-V` and `--version` include the short WavePeek commit ID.

### Fixed

- WavePeek can read FSDB files where a wire and an enum share a signal ID and use the same value encoding.

## [4.0.0] - 2026-12-04

### Added

- All native CLI builds can open uncompressed GHDL Waveform (GHW) files recorded at 1 fs resolution. WavePeek treats each stored tick as one femtosecond.
- Read Questa WLF files, Xcelium VWDB directories, and Vivado WDB files from Linux x86_64 GNU source builds with the corresponding `wlf`, `vwdb`, or `wdb` feature and a compatible reader. For VWDB, pass the directory that contains `vwdb_info.json`. Use the `shm` feature and pass the companion SHM directory separately to query histories stored there. See the [native reader setup](https://kleverhq.github.io/wavepeek/4.0.0/quickstart/).
- Read recorded real and ASCII string samples in `value`, `change`, and `extract generic` when the reader supplies them. In JSON and JSONL, dispatch on the optional `value_kind` field (`real` or `string`) before parsing `value`, which is still a string. Integral samples retain their Verilog literal format and omit this field. Real and ASCII string samples also work as expression operands when the reader supplies them. VWDB exposes VHDL characters, strings, and supported character arrays as ASCII strings.
- Use `$signal("path")` in expressions to identify a signal explicitly, including names with literal dots or brackets. Update exhaustive matches on `wavepeek::expr::TokenKind` to handle the new `PathIdentifier` variant.

### Changed

- **Output paths default to SystemVerilog.** This affects text, JSON, and JSONL from `scope`, `signal`, `value`, `change`, and `extract`. Use `--path-style logical` for scripts that expect logical spelling or recordings with names that SystemVerilog cannot represent. Check `path`, `relative_path`, leaf `name`, `context.scope`, and paths in protocol `context.mappings` in JSON and JSONL. Keep the terminating ASCII space when reusing an escaped SystemVerilog identifier. Array indices now appear without quotes and can resolve separately from literal brackets. Refresh selectors saved from 3.2.0 using `signal` output, even if you select logical spelling. A trailing `[msb:lsb]` selects bits. Quote or escape a name that contains a literal range suffix.
- **Recursive signal filters match full logical paths.** Replace a leaf-only `^clk$` with `(^|\.)clk$` to find ordinary `clk` names at any depth. Without `--recursive`, filters still match leaf names. The output path style does not change filter syntax.
- **Expression evaluation uses recorded widths and declaration types.** Ordinary vectors with unknown signedness are unsigned, and an unknown logic domain uses four-state evaluation. Use `signed'(value)` or `unsigned'(value)` to select the intended signedness explicitly. Weak logic `L` and `H` are treated as `0` and `1` in expressions, edges, change detection, and output. A transition from `H` to `1` does not count as a value change. Raw enum label matching keeps the recorded state. Named event declarations report `kind: "event"` and `width: 0` when supplied by the reader.
- Human-mode progress and signal lookup suggestions go to stderr. Machine output omits progress messages. Reader diagnostics can still appear on stderr. Use the fatal `code` and exit status to handle failures in scripts.
- `value` reads selected signals together for one or more requested times and preserves order and duplicates. `change`, `property`, and `extract` share an event query and keep their sampling rules and result limits.

### Fixed

- Resolve literal dots and brackets separately from hierarchy separators and array indices, including escaped SHM instance names ([#147](https://github.com/kleverhq/wavepeek/issues/147)). Report ambiguous declarations instead of sampling another signal.
- Reassemble VCD split vectors when range metadata confirms the parts. If the VCD declares only indexed names with no separate ranges, such as `split[0]` and `split[1]`, select `top.split[0]` and `top.split[1]` instead of the former aggregate `top.split`.
- Compare string operands explicitly in `property --eval` and `extract --when`, for example `top.state == "RUN"`. A bare string is rejected as a predicate.
- Preserve matching enum labels when identical branches merge under an unknown condition.
- Decode scalar NUL in SHM strings.
- Preserve reader error causes regardless of file extension. Unsupported signal encodings and non-ASCII string samples report `WPK-F0004`. FSDB diagnostics stay on stderr.
- Identify unsupported waveform content in the browser Playground even when the file extension suggests VCD or FST.

### Removed

- Remove the hidden `change --tune-*` options. Drop them from local scripts.

## [3.2.0] - 2026-10-17

### Added
- Add optional native SHM directory input through Ondas and a local Xcelium reader, with generated regression fixtures and E2E benchmarks.

### Changed
- Update Ondas to 1.1.1 for SHM signal lookup and bounded trace loading improvements.
- Run pre-merge CI only for pull requests.

## [3.1.0] - 2026-10-10

### Added
- Added on-demand VCD end-to-end benchmark captures for release comparisons.
- Added a source-backed large-hierarchy benchmark for global AXI include discovery in VCD, FST, and FSDB.

### Changed
- Replaced the VCD, FST, and optional FSDB readers with Ondas 1.0.2 while retaining the existing CLI and machine-output contracts.

### Fixed
- Preserved FSDB modport and interface-reference scope kinds and candidate descriptions for ambiguous signal paths through the Ondas adapter.
- Kept `info` metadata results independent of `DEBUG` and indexed declarations by scope for global protocol include discovery.

## [3.0.1] - 2026-09-17

### Added
- Added a statically linked x86_64 Linux musl release archive for systems with older glibc, including Rocky Linux 8.

## [3.0.0] - 2026-08-23

### Added
- Added repeated-option syntax to `value --at` and documented the existing append semantics of `value --signals`, `change --signals`, and `extract generic --payload`, including mixed comma-separated values, order, and duplicates ([issue #124](https://github.com/kleverhq/wavepeek/issues/124)).
- Added a framework-free browser Playground at the GitHub Pages root with the native WavePeek parser and engine compiled to WebAssembly, a bundled AXI FST demo, local VCD/FST processing, Surfer handoff, and native/browser parity checks.
- Added flat trailing `[msb:lsb]` projections to `value --signals`, `change --signals`, and `extract generic` payloads, including source-file payloads, projected change detection, and ordered duplicate entries ([issue #94](https://github.com/kleverhq/wavepeek/issues/94)).
- Added result completeness metadata to bounded JSON and JSONL output, plus `--summary` to suppress result rows while retaining available context and diagnostics ([issue #92](https://github.com/kleverhq/wavepeek/issues/92)).
- Added exact scope context and scope-relative paths to scoped `signal`, `value`, `change`, and `extract generic` JSON and JSONL output while retaining canonical paths ([issue #114](https://github.com/kleverhq/wavepeek/issues/114)).
- Added scope-relative paths to `signal` JSON and JSONL entries while retaining leaf names and canonical paths ([issue #82](https://github.com/kleverhq/wavepeek/issues/82)).

### Changed
- Replaced the bundled Wavepeek skill with the v3 package, including task-oriented guides, generated CLI reference, time helper scripts, protocol scoreboard examples, and an output-diff example ([issue #83](https://github.com/kleverhq/wavepeek/issues/83), [pull request #123](https://github.com/kleverhq/wavepeek/pull/123)).
- Changed `change` to emit every selected event with full signal values by default, added independent `--row-mode dense|sparse` and `--row-values full|delta` controls, and provided the version 2 sparse/full row shape through `--row-mode sparse --row-values full`; sparse comparisons now use the previous selected sample rather than the preceding dump timestamp ([issue #85](https://github.com/kleverhq/wavepeek/issues/85)).
- Normalized successful JSON and JSONL results so JSON `data` is always an array, protocol metadata uses `context`, and streamed rows match JSON data elements ([issue #106](https://github.com/kleverhq/wavepeek/issues/106)).
- Replaced the overlapping embedded documentation surfaces with `wavepeek skill <DIRECTORY>`, which extracts a complete version-matched package containing `SKILL.md`, flat offline references with explicit navigation, an examples directory, and a provenance manifest ([issue #77](https://github.com/kleverhq/wavepeek/issues/77)).
- Flattened maintainer and tracking documentation under `docs/`, with branch-local tracked artifacts under `docs/wip/`.

### Fixed
- Included ancestor context up to the root in filtered human-readable scope trees.
- Kept handled fatal errors machine-readable in JSON and JSONL output ([issue #104](https://github.com/kleverhq/wavepeek/issues/104)).
- Normalized scope-relative signal labels in human-readable `value`, `change`, and `extract generic` output regardless of input path spelling, while retaining canonical labels with `--abs` ([issue #113](https://github.com/kleverhq/wavepeek/issues/113)).
- Improved missing-signal errors to distinguish invalid paths from signals absent from the dump ([issue #84](https://github.com/kleverhq/wavepeek/issues/84)).
- Report malformed hexadecimal expression literals at their full token span instead of blaming balanced opening parentheses, and underline expression diagnostic spans ([issue #103](https://github.com/kleverhq/wavepeek/issues/103)).
- Accepted mixed relative and in-scope canonical signal paths across scoped `value`, `change`, `property`, and generic extraction queries ([issue #81](https://github.com/kleverhq/wavepeek/issues/81)).

### Removed
- Removed warning diagnostics for explicitly unlimited bounds and valid empty results; machine summaries retain those states and human empty results use normal stdout output ([issue #102](https://github.com/kleverhq/wavepeek/issues/102)).
- Removed the Codex Web environment bootstrap; the devcontainer is now the supported development environment ([issue #93](https://github.com/kleverhq/wavepeek/issues/93)).
- Removed JSON Schema generation, validation, publication, and the `schema` command while retaining JSON, JSONL, and structured-input behavior ([issue #89](https://github.com/kleverhq/wavepeek/issues/89)).
- Removed the embedded topic browsing, search, display, and export helper command family ([issue #77](https://github.com/kleverhq/wavepeek/issues/77)).

## [2.2.3] - 2026-08-12

### Fixed
- Handled downstream stdout closure without panicking or reporting a fatal error ([issue #78](https://github.com/kleverhq/wavepeek/issues/78)).
- Resolved descendant-relative signal paths consistently across scoped `value`, `change`, `property`, and generic extraction commands ([issue #80](https://github.com/kleverhq/wavepeek/issues/80)).

## [2.2.2] - 2026-08-11

### Fixed
- Accepted exact repeated FSDB scope records emitted within one hierarchy tree by Verdi 2021 while retaining collision checks for distinct raw paths and scope kinds ([issue #87](https://github.com/kleverhq/wavepeek/issues/87)).

## [2.2.1] - 2026-08-09

### Fixed
- Kept FSDB dumps usable when distinct records map to the same canonical signal path by quarantining only ambiguous signals and reporting them without selecting a waveform ([issue #75](https://github.com/kleverhq/wavepeek/issues/75)).

## [2.2.0] - 2026-08-01

### Added
- Added `wavepeek extract ahb` for manager-facing AHB-Lite and AHB5 Issue C pipeline extraction with accepted address, data completion, reset, desynchronization, optional stall/IDLE/BUSY events, lower-bound state warm-up, source-file mode, and human, JSON, and JSONL output ([issue #67](https://github.com/kleverhq/wavepeek/issues/67)).
- Added `wavepeek extract apb` for stateless APB3, APB4, and APB5 Setup, waited Access, and completed Access event extraction with mapped or implicit-HIGH PREADY handling, explicit maps, include-based auto-mapping, source-file mode, and human, JSON, and JSONL output ([issue #66](https://github.com/kleverhq/wavepeek/issues/66)).
- Added `wavepeek extract atb` for stateless AMBA ATB-A, ATB-B, and ATB-C trace-transfer, flush, and synchronization-request event extraction with explicit maps, include-based auto-mapping, source-file mode, and human, JSON, and JSONL output ([issue #68](https://github.com/kleverhq/wavepeek/issues/68)).
- Added `wavepeek extract axistream` for AXI4-Stream and AXI5-Stream transfer extraction with mapped or explicitly omitted `TREADY`, source-file mode, and exact human, JSON, and JSONL contracts ([issue #65](https://github.com/kleverhq/wavepeek/issues/65)).
- Added `wavepeek extract axi` for AXI3, AXI4, AXI4-Lite, AXI5, AXI5-Lite, ACE, ACE-Lite, ACE5, ACE5-Lite, ACE5-LiteDVM, and ACE5-LiteACP ready/valid channel extraction with explicit maps, include-based auto-mapping, source-file mode, and human, JSON, and JSONL output ([issue #49](https://github.com/kleverhq/wavepeek/issues/49), [issue #57](https://github.com/kleverhq/wavepeek/issues/57), [issue #58](https://github.com/kleverhq/wavepeek/issues/58), [issue #59](https://github.com/kleverhq/wavepeek/issues/59)).

### Fixed
- Updated waveform parsing to accept newer Verilator FST `PACK` and `ARRAY` hierarchy attributes ([issue #73](https://github.com/kleverhq/wavepeek/issues/73)).

## [2.1.0] - 2026-07-04

### Added
- Added `wavepeek extract generic` for protocol-neutral synchronous event extraction with pre-edge payload sampling, source-file mode, and human, JSON, and JSONL output ([issue #35](https://github.com/kleverhq/wavepeek/issues/35)).
- Added structured input schema support through `wavepeek schema --input` and the `extract.generic.sources` source-file contract.
- Added DEBUG trace timing counters for profiling `extract generic` candidate collection and row emission.

### Changed
- Improved FSDB expression sampling performance by avoiding per-value random sampling during repeated `change`, `property`, and `extract generic` evaluation ([issue #47](https://github.com/kleverhq/wavepeek/issues/47)).
- Reworked machine-output schemas into stable `wavepeek.output` and `wavepeek.stream-record` families with current snapshots at `schema/output.json` and `schema/stream.json`; JSON and JSONL outputs now reference exact family artifact URLs.
- Moved schema generation to the contract DTO layer shared with runtime JSON and JSONL serialization.

### Removed
- Removed duplicate historical schema snapshot files from the current `schema/` tree; historical schema artifacts remain available through release tags and GitHub Pages.

## [2.0.0] - 2026-06-24

### Added
- Added a public waveform performance guide covering VCD, FST, and FSDB format trade-offs ([issue #17](https://github.com/kleverhq/wavepeek/issues/17)).
- Added waveform-command `--jsonl` streaming output plus `wavepeek schema --stream` for the per-record stream schema ([issue #26](https://github.com/kleverhq/wavepeek/issues/26)).
- Added `change` and `property` `--sample-mode native|pre-edge` for edge-triggered RTL/SVA-style pre-edge value sampling.
- Added `property --max` bounded output with `unlimited` opt-out support ([issue #38](https://github.com/kleverhq/wavepeek/issues/38)).

### Changed
- Updated `change` and `property` JSON/JSONL schemas and output rows to include `sample_time`, while preserving `time` as the selected event timestamp.
- Changed `change` and `property` to require explicit `--on`; use `--on '*' --sample-mode native` for raw tracked-set scans.
- Changed `change` and `property` default sampling to pre-edge for edge-only triggers; use `--sample-mode native` for same-timestamp dump sampling, wildcard triggers, plain-signal triggers, or mixed triggers.
- Moved current JSON schema artifacts to exact major.minor names (`schema/wavepeek_v2.0.json` and `schema/wavepeek-stream-v2.0.json`) and made the v2 schemas extension-friendly for additive object fields.

## [1.0.1] - 2026-06-13

### Fixed
- Fixed GitHub Release publication for immutable-release repositories by creating the release as a draft, uploading assets, then publishing it.
- Fixed downstream docs and crates.io workflow dispatch by passing the target repository explicitly from the tag-triggered release workflow.

### Changed
- Updated the release runbook to document immutable-release retry behavior and patch-version recovery.

## [1.0.0] - 2026-06-13

### Added
- Added a one-shot host setup helper for optional devcontainer GitHub auth env files.
- Added a `src/**` coverage gate to CI with a `90%` minimum on lines, regions, and functions.
- Added an optional FSDB backend for `.fsdb` and `.fsdb.gz` inputs: FSDB-enabled builds support `info`, `scope`, `signal`, `value`, `change`, and `property` for digital bit-vector/integral data, while default builds report the required `fsdb` feature and Verdi SDK; FSDB real and string value decoding remains unsupported.
- Added FSDB benchmark fixtures, catalog generation, baselines, smoke recipes, and FSDB-vs-FST comparison support for Verdi-equipped development environments.
- Added FSDB-aware devcontainer and `just` automation, including Verdi environment probing, fixture preparation, optional quality gates, and container wrappers for Verdi FSDB tools.

### Changed
- `value --at` now accepts comma-separated time points in one argument and emits `change`-style human rows plus snapshot-array JSON data.
- Migrated repository automation from root `Makefile` targets to root `justfile` recipes, including CI, devcontainer, pre-commit, release, Codex, and maintainer documentation entrypoints.
- Reorganized contributor-facing repository maintenance docs into `docs/dev/`, tracking docs into `docs/tracker/`, branch-local tracked WIP artifacts into `docs/tracker/wip/`, and helper automation into grouped `tools/` directories.
- Split environment bootstrap into explicit `just dev-setup`, direct `bash tools/codex/codex_setup.sh`, and `just codex-resume` flows so Codex cloud setup can provision non-dev tooling without requiring local-only helpers such as Surfer.
- Replaced the devcontainer host GitHub CLI config mount with optional zero-secret repo-scoped GitHub authentication via a host env-file.
- Hardened `wavepeek schema` for machine clients: `scope.data[].kind` and `signal.data[].kind` now advertise explicit stable enums, payload `data` fields carry concise descriptions, and schema drift checks now verify that the canonical schema stays aligned with the waveform adapter's stable kind aliases.
- Moved the machine-output schema contract to major-versioned artifacts such as `schema/wavepeek_v1.json`; JSON envelopes now point at the current major schema on `main` instead of a full-semver schema path.
- Updated the v1 machine-output contract so JSON success envelopes use typed `diagnostics` instead of free-form `warnings`, and process-level failures use the `fatal:` stderr prefix.
- Normalized stable `scope.data[].kind` and `signal.data[].kind` JSON output so excluded backend-specific VHDL/GHW spellings such as `vhdl_array`, `std_logic`, and `std_logic_vector` collapse to the curated stable enum surface (`unknown`, `logic`, or `bit_vector`) instead of leaking backend-specific literals into the machine contract.

## [0.5.0] - 2026-05-15

### Added
- Added layered help plus embedded local docs: `wavepeek -h` is now compact, `wavepeek --help` and `wavepeek help <command-path...>` provide the detailed reference layer, and `wavepeek docs` exposes packaged topics, search, and export.
- Expanded the packaged docs corpus with practical command guides for `info`, `scope`, `signal`, `value`, `change`, `property`, and `schema`, plus troubleshooting topics for empty results, scoped versus canonical names, time alignment, and unsupported signal encodings.

### Changed
- Promoted the packaged agent skill from `wavepeek docs skill` to the top-level `wavepeek skill` helper command.
- Refined top-level and per-command help text, and improved `wavepeek docs` topic listing/search behavior for clearer offline discovery and navigation.

## [0.4.0] - 2026-04-05

### Added
- Implemented the `property` command end to end, with `match`/`switch`/`assert`/`deassert` capture modes plus human and `--json` output.

### Changed
- `change --on` now supports typed `iff` expressions at runtime instead of rejecting them, enabling richer trigger conditions.

### Fixed
- Invalid `change` and `property` expressions now fail consistently with deterministic `error: expr:` diagnostics.

## [0.3.0] - 2026-03-07

### Added
- Added fully functional `value` command for deterministic point-in-time signal sampling on both VCD and FST dumps, including scope-relative and full-path signal resolution.
- Added `value --abs` for canonical-path rendering in human mode while keeping compact default display based on requested `--signals` tokens.
- Added strict `value` JSON contract in `schema/wavepeek.json` with compact `valueData` payload (`time`, ordered `signals[{path,value}]`) and conditional command-to-data validation.
- Added fully functional `change` command with unified `--on` event expressions (`*`, named, `posedge`/`negedge`/`edge`, `or`/`,` unions), deterministic delta snapshots, and staged `iff` parsing with explicit deferred-runtime error.
- Added new change-focused fixtures and integration coverage for baseline checkpoint semantics, union deduplication, warning parity, duplicate signal ordering, and default `--max=50` truncation behavior.
- Added a new hyperfine-backed CLI E2E benchmark harness (`bench/e2e/perf.py`) with `run`/`list`/`report`/`compare` modes, a flat explicit test catalog (`bench/e2e/tests.json`), per-test JSON artifacts, and Markdown run reports.
- Added recursive signal listing via `wavepeek signal --recursive` with optional `--max-depth`, deterministic depth-first traversal, depth-0 parity with non-recursive mode, and relative-path human rendering scoped to `--scope`.
- Added recursive `signal` benchmark catalog coverage for SCR1 (`all`, `filter valid`, `max-depth 2`) in `bench/e2e/tests.json`.
- Added explicit `unlimited` literal support for `--max` (`scope`, `signal`, `change`) and `--max-depth` (`scope`, recursive `signal`) with deterministic warning parity in human stderr and JSON envelopes.
- Added CLI help contract integration coverage for top-level/subcommand parity (`-h == --help`), no-args parity with `--help`, and per-command self-descriptive guidance markers.
- Added `tests/change_opt_equivalence.rs` and `tests/change_vcd_fst_parity.rs` to lock optimization invariants (strict previous-timestamp delta semantics) and VCD/FST parity for `change`.

### Changed
- Breaking rename for point-in-time sampling surface: removed `at` command and `--time` flag, and replaced them with `value` and `--at`.
- Breaking rename for event/property surface: removed `when` command and `change --when` flag, and replaced them with `property` and `change --on` (no compatibility aliases).
- Updated CLI help/contracts and JSON schema so `change` is no longer marked as unimplemented and now documents `--on`/`--abs` behavior; `property` remains explicitly unimplemented.
- Aligned design documentation wording from `time_precision` to `time_unit` for normalized timestamp fields.
- Simplified `value` human output to compact form: `@<time>` header and `<display> <value>` signal lines.
- Updated JSON envelope `$schema` URLs from GitHub blob pages to `raw.githubusercontent.com` so schema links resolve as directly consumable raw JSON.
- At this release, help ergonomics were temporarily unified so `-h` and `--help` both rendered the detailed layer everywhere; later work replaced that temporary model with layered help and embedded local docs.
- Expanded command help text to include semantics, defaults/requiredness, boundary rules, normalized error-guidance wording, and output-shape notes without requiring `docs/design/reference/cli.md` for day-to-day usage.
- Accelerated `change` stateless execution with resolved-handle sampling, persistent signal-load caching, timestamp-slice iteration, and candidate-timestamp reduction while preserving strict pre-candidate baseline semantics.
- Added a multi-engine dispatcher for dense and sparse `change` workloads so large dump/window scenarios now complete around ~0.5s in the benchmark matrix while keeping payload parity.
- Added an FST streaming-capable candidate-time path (`wellen::stream` filter pushdown with fallback heuristic) and dense edge-trigger fast path internals while preserving existing `change` contract behavior and output parity.

## [0.2.0] - 2026-02-20

### Added
- Keep a Changelog-based release notes workflow and release runbook updates.
- Added canonical `scope` command with optional `--tree` human renderer for hierarchy inspection.
- Added `signal --abs` for full-path human output while keeping concise short-name default.
- Added dedicated devcontainer fixture provisioning under `/opt/rtl-artifacts` pinned by release version in Dockerfile.
- Added fixture-backed regression coverage for realistic external FST artifacts alongside hand-crafted fixtures.
- Expanded the devcontainer toolset with Surfer (with X11/Mesa runtime support).
- Added canonical schema artifact at `schema/wavepeek.json` with deterministic `wavepeek schema` export and `make update-schema` regeneration workflow.

### Changed
- Switched CLI contract to default human output with explicit `--json` machine contract mode.
- Renamed command surface to singular canonical forms without compatibility aliases: `tree`/`modules` -> `scope`, `signals` -> `signal`, `changes` -> `change`; `--human` remains removed from the CLI surface.
- Updated CLI entry/help/version behavior: no-args now prints top-level help to stdout with exit code `0`, and both short/long help/version flags are covered by integration tests.
- Improved `error: args:` diagnostics to preserve actionable clap context and append deterministic help hints (`wavepeek --help` or `wavepeek <cmd> --help`).
- Removed `time_precision` from `info` output contract; metadata now exposes `time_unit`, `time_start`, and `time_end`.
- Expanded hierarchy output to include all scope kinds with explicit `kind` metadata.
- Enforced container-only `make ci` and `make pre-commit` execution with explicit fail-fast guard when container marker is absent.
- Reworked devcontainer image builds into explicit `base`/`ci`/`dev` Docker targets and switched GitHub Actions to `.devcontainer/.devcontainer.json` so CI skips dev-only tools (`opencode`, `surfer`, GUI dependencies) while keeping local development unchanged.
- Removed extra HDL tooling from local devcontainer/bootstrap requirements.
- **Breaking:** migrated JSON envelope metadata from `schema_version` to `$schema` with versioned URL format `https://github.com/kleverhq/wavepeek/blob/v<version>/schema/wavepeek.json`.
- Simplified `schema` command to an argument-free deterministic contract: `wavepeek schema` always prints exactly one JSON Schema document to stdout.
- Added schema freshness enforcement to quality gates (`make check`, `make ci`, pre-commit) with explicit remediation hint via `make update-schema`.
- Reworked README into a concise, task-oriented format with quick start, command status, agentic-flow roadmap notes, and development workflow sections.
- Moved `schema` to the end of top-level CLI help output to keep waveform commands first.

### Fixed
- Standardized runtime error categories and exit-code mapping: `args`/`scope`/`signal` errors exit with code `1`, while file open/parse errors exit with code `2`.
- Preserved parser-native `signal.kind` aliases across both VCD and FST inputs (for example, `parameter` is no longer collapsed to `unknown`).
- Corrected hierarchy listing semantics on realistic FST data to emit scope entries (not signal leaves).
- Fixed CI devcontainer workspace permissions by enabling remote UID remapping so `cargo clippy` can write target artifacts.
- Fixed CI devcontainer baseline image to include `python3` for schema contract validation during `make ci`.

## [0.1.0] - 2026-02-08

### Added
- Initial public release of `wavepeek` CLI.

[Unreleased]: https://github.com/kleverhq/wavepeek/compare/v4.0.1...HEAD
[4.0.1]: https://github.com/kleverhq/wavepeek/compare/v4.0.0...v4.0.1
[4.0.0]: https://github.com/kleverhq/wavepeek/compare/v3.2.0...v4.0.0
[3.2.0]: https://github.com/kleverhq/wavepeek/releases/tag/v3.2.0
[3.1.0]: https://github.com/kleverhq/wavepeek/releases/tag/v3.1.0
[3.0.1]: https://github.com/kleverhq/wavepeek/releases/tag/v3.0.1
[3.0.0]: https://github.com/kleverhq/wavepeek/releases/tag/v3.0.0
[2.2.3]: https://github.com/kleverhq/wavepeek/releases/tag/v2.2.3
[2.2.2]: https://github.com/kleverhq/wavepeek/releases/tag/v2.2.2
[2.2.1]: https://github.com/kleverhq/wavepeek/releases/tag/v2.2.1
[2.2.0]: https://github.com/kleverhq/wavepeek/releases/tag/v2.2.0
[2.1.0]: https://github.com/kleverhq/wavepeek/releases/tag/v2.1.0
[2.0.0]: https://github.com/kleverhq/wavepeek/releases/tag/v2.0.0
[1.0.1]: https://github.com/kleverhq/wavepeek/releases/tag/v1.0.1
[1.0.0]: https://github.com/kleverhq/wavepeek/releases/tag/v1.0.0
[0.5.0]: https://github.com/kleverhq/wavepeek/releases/tag/v0.5.0
[0.4.0]: https://github.com/kleverhq/wavepeek/releases/tag/v0.4.0
[0.3.0]: https://github.com/kleverhq/wavepeek/releases/tag/v0.3.0
[0.2.0]: https://github.com/kleverhq/wavepeek/releases/tag/v0.2.0
[0.1.0]: https://github.com/kleverhq/wavepeek/releases/tag/v0.1.0
