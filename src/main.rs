mod input;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io,
    process::ExitCode,
};

#[derive(Default)]
struct Function<'a> {
    calls: BTreeSet<&'a str>,
    effects: BTreeSet<&'a str>,
}

fn parse(input: &str) -> Result<BTreeMap<&str, Function<'_>>, String> {
    let mut functions: BTreeMap<&str, Function<'_>> = BTreeMap::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<_> = line.split_ascii_whitespace().collect();
        match parts.as_slice() {
            ["fn", name] => {
                functions.entry(name).or_default();
            }
            ["calls", caller, callee] => {
                functions.entry(caller).or_default().calls.insert(callee);
                functions.entry(callee).or_default();
            }
            ["effect", function, cause @ ("alloc" | "suspend" | "io" | "mutate")] => {
                functions.entry(function).or_default().effects.insert(cause);
            }
            _ => {
                return Err(format!(
                    "line {}: expected fn NAME, calls CALLER CALLEE or effect FUNCTION KIND",
                    index + 1
                ))
            }
        }
    }
    Ok(functions)
}

fn explain<'a>(
    functions: &BTreeMap<&'a str, Function<'a>>,
    root: &'a str,
) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut found = BTreeMap::new();
    let mut parents = BTreeMap::from([(root, root)]);
    let mut pending = VecDeque::from([root]);
    while let Some(current) = pending.pop_front() {
        let function = &functions[current];
        for &effect in &function.effects {
            found.entry(effect).or_insert_with(|| {
                let mut node = current;
                let mut chain = vec![node];
                while node != root {
                    node = parents[node];
                    chain.push(node);
                }
                chain.reverse();
                chain
            });
        }
        for &next in &function.calls {
            if let std::collections::btree_map::Entry::Vacant(entry) = parents.entry(next) {
                entry.insert(current);
                pending.push_back(next);
            }
        }
    }
    found
}

const EFFECTS: [&str; 4] = ["alloc", "suspend", "io", "mutate"];

/// Check a closed, explicitly declared fact graph. Bounds are upper bounds,
/// not runtime capabilities. Unknown targets are not assumed pure.
type InferredRows = BTreeMap<String, BTreeSet<&'static str>>;

fn check_bounds(input: &str, root: &str) -> Result<InferredRows, String> {
    let mut declared = BTreeSet::new();
    let mut bounds: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut facts = String::new();
    let mut references = BTreeSet::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<_> = line.split_ascii_whitespace().collect();
        match parts.as_slice() {
            ["fn", name] => {
                if !declared.insert(*name) {
                    return Err(format!("line {}: duplicate function {name}", index + 1));
                }
            }
            ["calls", caller, callee] => {
                references.extend([*caller, *callee]);
            }
            ["effect", name, _] => {
                references.insert(*name);
            }
            ["allow", name, effects @ ..] => {
                let mut row = BTreeSet::new();
                for &effect in effects {
                    if !EFFECTS.contains(&effect) || !row.insert(effect) {
                        return Err(format!(
                            "line {}: invalid or duplicate bound effect {effect}",
                            index + 1
                        ));
                    }
                }
                if bounds.insert(*name, row).is_some() {
                    return Err(format!("line {}: duplicate bound for {name}", index + 1));
                }
                references.insert(*name);
                continue;
            }
            _ => return Err(format!("line {}: invalid closed graph fact", index + 1)),
        }
        facts.push_str(line);
        facts.push('\n');
    }
    if let Some(name) = references.difference(&declared).next() {
        return Err(format!("unknown function {name} in closed graph"));
    }
    if !declared.contains(root) {
        return Err(format!("unknown entry {root}"));
    }
    for name in &declared {
        if !bounds.contains_key(name) {
            return Err(format!("missing effect bound for {name}"));
        }
    }

    let functions = parse(&facts)?;
    let mut callers: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (&name, function) in &functions {
        for &callee in &function.calls {
            callers.entry(callee).or_default().push(name);
        }
    }
    let mut rows: InferredRows = declared
        .iter()
        .map(|&name| (name.to_owned(), BTreeSet::new()))
        .collect();
    // Least fixed point for each supported effect via reverse reachability.
    // Each function is visited at most once per effect, including recursive SCCs.
    for effect in EFFECTS {
        let mut reached = BTreeSet::new();
        let mut pending = VecDeque::new();
        for (&name, function) in &functions {
            if function.effects.contains(effect) && reached.insert(name) {
                pending.push_back(name);
            }
        }
        while let Some(name) = pending.pop_front() {
            if !bounds[name].contains(effect) {
                let witness = explain(&functions, name);
                return Err(format!(
                    "effect bound exceeded for {name}: {effect}: {}",
                    witness[effect].join(" -> ")
                ));
            }
            rows.get_mut(name)
                .expect("closed graph function must have a row")
                .insert(effect);
            if let Some(previous) = callers.get(name) {
                for &caller in previous {
                    if reached.insert(caller) {
                        pending.push_back(caller);
                    }
                }
            }
        }
    }
    Ok(rows)
}

fn format_rows(rows: &InferredRows) -> String {
    let mut output = String::new();
    for (name, row) in rows {
        output.push_str("inferred ");
        output.push_str(name);
        for effect in row {
            output.push(' ');
            output.push_str(effect);
        }
        output.push('\n');
    }
    output
}

fn run() -> Result<(), String> {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>()?;
    let (root, mode) = match args.as_slice() {
        [root] => (root, ""),
        [flag, root] if flag == "--check" || flag == "--infer" => (root, flag.as_str()),
        _ => return Err("usage: atto-effect-analyzer [--check|--infer] ENTRY".into()),
    };
    let input = input::text(io::stdin().lock(), 1024 * 1024).map_err(|e| e.to_string())?;
    if !mode.is_empty() {
        let rows = check_bounds(&input, root)?;
        if mode == "--infer" {
            print!("{}", format_rows(&rows));
        } else {
            println!("closed graph effect bounds satisfied");
        }
        return Ok(());
    }
    let functions = parse(&input)?;
    if !functions.contains_key(root.as_str()) {
        return Err(format!("unknown entry {root}"));
    }
    let paths = explain(&functions, root);
    if paths.is_empty() {
        println!("no declared effects reachable");
    }
    for (effect, path) in paths {
        println!("{effect}: {}", path.join(" -> "));
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_shortest_witness_despite_recursion() {
        let functions = parse(
            "calls a b\ncalls a c\ncalls c a\ncalls b d\neffect d io\neffect c io\neffect d alloc",
        )
        .unwrap();
        let paths = explain(&functions, "a");
        assert_eq!(paths["io"], ["a", "c"]);
        assert_eq!(paths["alloc"], ["a", "b", "d"]);
    }

    #[test]
    fn rejects_unsupported_effect_names() {
        assert!(parse("effect a wat").is_err());
    }

    #[test]
    fn inference_returns_minimal_rows_including_disconnected_and_pure_functions() {
        let input = "fn a\nfn b\nfn c\nfn d\nallow a io alloc suspend\nallow b io alloc\nallow c mutate\nallow d io\ncalls a b\ncalls b a\neffect b io\neffect a alloc\neffect c mutate";
        let rows = check_bounds(input, "a").unwrap();
        assert_eq!(
            format_rows(&rows),
            "inferred a alloc io\ninferred b alloc io\ninferred c mutate\ninferred d\n"
        );
    }

    #[test]
    fn inference_rejects_disconnected_underdeclared_or_unknown_calls() {
        let input = "fn a\nallow a\nfn b\nallow b\neffect b io";
        assert!(check_bounds(input, "a").is_err());
        let input = "fn a\nallow a\ncalls a unknown";
        assert!(check_bounds(input, "a").is_err());
    }

    #[test]
    fn exhaustive_three_function_graphs_match_forward_closure() {
        let names = ["a", "b", "c"];
        for edges in 0u16..512 {
            // Independent Floyd-Warshall closure (including zero-length paths).
            let mut reach = [[false; 3]; 3];
            let mut calls = String::new();
            for (i, caller) in names.iter().enumerate() {
                for (j, callee) in names.iter().enumerate() {
                    let edge = edges & (1 << (3 * i + j)) != 0;
                    reach[i][j] = i == j || edge;
                    if edge {
                        calls.push_str(&format!("calls {caller} {callee}\n"));
                    }
                }
            }
            for k in 0..3 {
                let via = reach[k];
                for row in &mut reach {
                    if row[k] {
                        for (cell, step) in row.iter_mut().zip(via) {
                            *cell |= step;
                        }
                    }
                }
            }
            for seeds in 0u8..8 {
                let mut inferred = 0u8;
                let mut facts = calls.clone();
                for (i, name) in names.iter().enumerate() {
                    facts.push_str(&format!("fn {name}\n"));
                    if seeds & (1 << i) != 0 {
                        facts.push_str(&format!("effect {name} io\n"));
                    }
                    if (0..3).any(|j| reach[i][j] && seeds & (1 << j) != 0) {
                        inferred |= 1 << i;
                    }
                }
                for allowed in 0u8..8 {
                    let mut input = facts.clone();
                    for (i, name) in names.iter().enumerate() {
                        let row = if allowed & (1 << i) != 0 { " io" } else { "" };
                        input.push_str(&format!("allow {name}{row}\n"));
                    }
                    let result = check_bounds(&input, "a");
                    assert_eq!(
                        result.is_ok(),
                        inferred & !allowed == 0,
                        "edges={edges}, seeds={seeds}, allowed={allowed}"
                    );
                    if let Ok(rows) = result {
                        assert_eq!(rows.len(), names.len());
                        for (i, name) in names.iter().enumerate() {
                            assert_eq!(rows[*name].contains("io"), inferred & (1 << i) != 0);
                            assert_eq!(rows[*name].len(), usize::from(inferred & (1 << i) != 0));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod multi_effect_regressions {
    use super::*;

    #[test]
    fn exhaustive_two_effect_rows_on_three_functions() {
        let names = ["a", "b", "c"];
        for edges in 0u16..512 {
            let mut reach = [[false; 3]; 3];
            let mut facts = String::from("fn a\nfn b\nfn c\n");
            for (i, caller) in names.iter().enumerate() {
                for (j, callee) in names.iter().enumerate() {
                    let edge = edges & (1 << (i * 3 + j)) != 0;
                    reach[i][j] = i == j || edge;
                    if edge {
                        facts.push_str(&format!("calls {caller} {callee}\n"));
                    }
                }
            }
            for k in 0..3 {
                let via = reach[k];
                for row in &mut reach {
                    if row[k] {
                        for (cell, step) in row.iter_mut().zip(via) {
                            *cell |= step;
                        }
                    }
                }
            }
            for seeds in 0u8..64 {
                let mut input = facts.clone();
                let mut expected = BTreeMap::new();
                for (i, name) in names.iter().enumerate() {
                    input.push_str(&format!("allow {name} io suspend\n"));
                    let mut row = BTreeSet::new();
                    for (bit, effect) in ["io", "suspend"].into_iter().enumerate() {
                        if seeds & (1 << (2 * i + bit)) != 0 {
                            input.push_str(&format!("effect {name} {effect}\n"));
                        }
                        if (0..3).any(|j| reach[i][j] && seeds & (1 << (2 * j + bit)) != 0) {
                            row.insert(effect);
                        }
                    }
                    expected.insert((*name).to_owned(), row);
                }
                assert_eq!(check_bounds(&input, "a").unwrap(), expected);
            }
        }
    }

    #[test]
    fn disconnected_suspension_is_not_hidden_by_admitted_io() {
        let input = "fn a\nfn b\nallow a io\nallow b io\neffect a io\neffect b suspend";
        let error = check_bounds(input, "a").unwrap_err();
        assert!(error.contains("b: suspend"));
    }
}
