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

## Inferred rows for a closed graph (candidate v1)

`--infer ENTRY` takes the same closed-graph input as `--check ENTRY` and performs the same whole-graph admission. On success it prints one `inferred NAME [EFFECT ...]` record per declared function, sorted by function and effect name. Empty rows are explicit. These are the **least inferred rows**, not copies of the declared upper bounds; disconnected functions are included. For example:

```sh
cargo run --locked -- --infer entry <<'FACTS'
fn entry
fn worker
fn pure
allow entry io alloc
allow worker io
allow pure
calls entry worker
calls worker entry
effect worker io
FACTS
```

```text
inferred entry io
inferred pure
inferred worker io
```

No rows are emitted if any declaration, effect, call endpoint or upper bound fails admission. The output is a deterministic fact-level result for a supplied closed graph, not a trusted proof receipt, capability grant, source-derived inventory, or compiler parity claim. An independent compiler adapter must establish graph completeness and account for latent, indirect and compiler-inserted effects before relying on it. Existing `--check` and explanation outputs remain unchanged.
