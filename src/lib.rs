//! Advisory dependency closure for the launcher's restricted component profile.
//! Input is deliberately NOT an authenticated catalog and grants no authority.
use std::collections::{BTreeMap, BTreeSet};

const IDS: [&str; 10] = ["build", "run", "index", "gen", "test", "coverage",
    "debugger", "compiler", "wasm-compiler", "runtime"];
fn known(id: &str) -> bool { IDS.contains(&id) }
fn backend(id: &str) -> bool { matches!(id, "compiler" | "wasm-compiler" | "runtime") }
fn consumer(id: &str) -> bool { matches!(id, "build" | "run" | "index") }

/// Rows are component TAB dependency-or-dash, one row per component.
/// Plans are sorted sets: not an install order, release or authority.
pub fn plan<'a>(input: &'a str, requested: &[&str]) -> Result<Vec<&'a str>, &'static str> {
    if input.is_empty() || input.len() > 4096 || !input.ends_with('\n')
        || requested.is_empty() || requested.len() > IDS.len() {
        return Err("invalid inventory or request size");
    }
    let mut records = BTreeMap::new();
    for line in input.split_terminator('\n') {
        let (id, dependency) = line.split_once('\t').ok_or("expected two columns")?;
        if !known(id) || (dependency != "-" && (!consumer(id) || !backend(dependency)))
            || (matches!(id, "build" | "run") && dependency == "-")
            || records.insert(id, dependency).is_some() {
            return Err("invalid component record");
        }
    }
    // Validate the entire inventory, not merely requested rows.
    for dependency in records.values() {
        if *dependency != "-" && !records.contains_key(dependency) {
            return Err("missing backend dependency");
        }
    }
    let mut selected = BTreeSet::new();
    for request in requested {
        let (&id, &dependency) = records.get_key_value(*request).ok_or("unknown requested component")?;
        if !selected.insert(id) {
            // Repeated request, or already selected as an earlier dependency:
            // request semantics are set-based and idempotent.
        }
        if dependency != "-" { selected.insert(dependency); }
    }
    Ok(selected.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closure_is_minimal_and_idempotent() {
        let input = "build\twasm-compiler\nindex\t-\nwasm-compiler\t-\nrun\twasm-compiler\n";
        assert_eq!(plan(input, &["build", "run", "build"]).unwrap(),
                   ["build", "run", "wasm-compiler"]);
        assert_eq!(plan(input, &["index"]).unwrap(), ["index"]);
        assert_eq!(plan(input, &["wasm-compiler", "run"]).unwrap(),
                   ["run", "wasm-compiler"]);
    }
    #[test]
    fn rejects_invalid_whole_graph() {
        for input in ["build\t-\n", "index\tcompiler\n",
            "compiler\truntime\nruntime\t-\n", "index\t-\nindex\t-\n",
            "other\t-\n", "index\t-\t-\n", "index\t-"] {
            assert!(plan(input, &["index"]).is_err());
        }
        assert!(plan("index\t-\nrun\tcompiler\n", &["index"]).is_err());
        assert!(plan("index\t-\n", &["run"]).is_err());
    }
}
