# Explain transitive effects in a call graph

Given declared calls and effects, show one shortest witness path from the entry function to each reachable effect. Recursive calls terminate through visited-node tracking.

## Input

Use `fn NAME`, `calls CALLER CALLEE` and `effect FUNCTION KIND` records. Supported effect kinds are `alloc`, `suspend`, `io` and `mutate`.

## Run

```sh
cargo run --locked -- entry < examples/calls.txt
```

Expected stdout:

```text
alloc: entry -> decode -> reserve
io: entry -> send
suspend: entry -> send
```

A valid explanation exits 0. Invalid input and unknown entry names exit 2.

Run the Rust tests with `cargo test --locked`.

## Future work

The tool reasons over supplied call facts. Compiler fact extraction and source-level effect inference are future work.

## Input limits

Standard input is limited to 1 MiB.

## Closed-graph effect-bound checking (candidate v1)

```sh
cargo run --locked -- --check entry <<'FACTS'
fn entry
fn worker
allow entry io
allow worker io
calls entry worker
effect worker io
FACTS
```

The check validates the **whole supplied graph** (including disconnected functions); ENTRY must exist. Each function must have exactly one explicit declaration and one upper bound, where an empty `allow NAME` means an empty effect row. Every call endpoint and effect fact must refer to a declared function. Direct effects propagate by the least fixed point over reverse call edges, including recursive components. The four existing effect labels are unchanged. A failed bound prints a shortest witness and exits 2 without partial stdout.

This is an executable fact-level admission tool, not an Atto source checker. It assumes the compiler supplies a complete, closed graph; omitted indirect calls or implicit effects cannot be detected from these facts. Unknown targets, unresolved dispatch, latent effects, effect polymorphism and typed failure effects require a later compiler-owned schema and trusted summaries. An allowed effect does **not** grant runtime authority. No guest/compiler parity or language syntax is implied. Align with atto-spec chapter 23; preserve the existing explanation mode.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang effect-system analysis CLI.

### Responsibilities

Analyze suspension, host I/O, allocation and callable effects.

### Command-line interface

Target launcher interface:

```bash
atto effect-analyze --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-effect-analyzer.rs |
| Language | Rust |
| Category | static-analysis |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, static-analysis |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
