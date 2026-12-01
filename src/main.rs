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

fn run() -> Result<(), String> {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>()?;
    let [root] = args.as_slice() else {
        return Err("usage: atto-effect-analyzer ENTRY".into());
    };
    let input = input::text(io::stdin().lock(), 1024 * 1024).map_err(|e| e.to_string())?;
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
}
