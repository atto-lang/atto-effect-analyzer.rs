use std::io::Write;
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_atto-effect-analyzer"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch tool");
    if let Err(error) = child
        .stdin
        .take()
        .expect("pipe stdin")
        .write_all(input.as_bytes())
    {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().expect("collect output")
}

fn check(args: &[&str], input: &str, code: i32, expected: &str) {
    let result = invoke(args, input);
    let stderr = String::from_utf8(result.stderr).expect("UTF-8 diagnostics");
    assert_eq!(result.status.code(), Some(code), "{stderr}");
    if code == 2 {
        assert!(
            result.stdout.is_empty(),
            "invalid input published partial stdout"
        );
        assert!(
            stderr.contains(expected),
            "expected {expected:?} in {stderr:?}"
        );
    } else {
        assert!(stderr.is_empty(), "{stderr}");
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
}

#[test]
fn reports_no_effects_for_pure_cycle() {
    check(
        &["main"],
        "calls main cycle\ncalls cycle main\n",
        0,
        "no declared effects reachable\n",
    );
}

#[test]
fn rejects_unknown_entry() {
    check(&["missing"], "fn present\n", 2, "unknown entry");
}

#[test]
fn rejects_oversized_standard_input_before_parsing() {
    check(
        &["entry"],
        &" ".repeat(1024 * 1024 + 1),
        2,
        "input exceeds 1048576 bytes",
    );
}

#[test]
fn closed_graph_accepts_recursive_upper_bounds_and_pure_cycle() {
    check(
        &["--check", "entry"],
        "fn entry\nfn cycle\nfn pure\nallow entry io suspend\nallow cycle io\nallow pure\ncalls entry cycle\ncalls cycle entry\neffect cycle io\ncalls pure pure\n",
        0,
        "closed graph effect bounds satisfied\n",
    );
}

#[test]
fn closed_graph_rejects_transitive_effect_with_witness() {
    check(
        &["--check", "entry"],
        "fn entry\nfn worker\nfn leaf\nallow entry\nallow worker io\nallow leaf io\ncalls entry worker\ncalls worker leaf\ncalls worker entry\neffect leaf io\n",
        2,
        "effect bound exceeded for entry: io: entry -> worker -> leaf",
    );
}

#[test]
fn closed_graph_rejects_unknown_callee_and_missing_bounds() {
    check(
        &["--check", "entry"],
        "fn entry\nallow entry\ncalls entry external\n",
        2,
        "unknown function external",
    );
    check(
        &["--check", "entry"],
        "fn entry\nfn other\nallow entry\n",
        2,
        "missing effect bound for other",
    );
}

#[test]
fn closed_graph_rejects_invalid_duplicate_and_unreachable_facts() {
    for (facts, diagnostic) in [
        ("fn entry\nfn entry\nallow entry\n", "duplicate function"),
        ("fn entry\nallow entry\nallow entry\n", "duplicate bound"),
        (
            "fn entry\nallow entry io io\n",
            "invalid or duplicate bound effect",
        ),
        (
            "fn entry\nallow entry network\n",
            "invalid or duplicate bound effect",
        ),
        (
            "fn entry\nallow entry\neffect entry unknown\n",
            "expected fn NAME",
        ),
        (
            "fn entry\nallow entry\nfn unused\nallow unused\neffect unused alloc\n",
            "effect bound exceeded for unused: alloc",
        ),
    ] {
        check(&["--check", "entry"], facts, 2, diagnostic);
    }
}

#[test]
fn inference_cli_rows_are_minimal_and_order_independent() {
    let rows = [
        "fn z",
        "fn a",
        "fn m",
        "allow z io mutate suspend",
        "allow a io mutate",
        "allow m alloc",
        "calls a z",
        "calls z a",
        "effect z io",
        "effect a mutate",
    ];
    let forward = rows.join("\n");
    let reverse = rows.iter().rev().copied().collect::<Vec<_>>().join("\n");
    let expected = "inferred a io mutate\ninferred m\ninferred z io mutate\n";
    check(&["--infer", "a"], &forward, 0, expected);
    check(&["--infer", "z"], &reverse, 0, expected);
}

#[test]
fn inference_cli_never_publishes_rows_on_failed_admission() {
    for (facts, diagnostic) in [
        (
            "fn a\nallow a\nfn z\nallow z\neffect z io\n",
            "effect bound exceeded for z: io",
        ),
        (
            "fn a\nallow a\ncalls a unknown\n",
            "unknown function unknown",
        ),
        (
            "fn a\nallow a\nfn z\n",
            "missing effect bound for z",
        ),
    ] {
        check(&["--infer", "a"], facts, 2, diagnostic);
    }
}
