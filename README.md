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
