//! Source-observed component inventory, not an approved release catalog.
#![forbid(unsafe_code)]

pub const LAUNCHER_BASELINE: &str = "d0b687afb793dad0aebe69ed79eddb0df5551f3f";
pub const COMPONENTS: &[(&str, &str)] = &[
    ("build", "atto-build"),
    ("compiler", "attoc"),
    ("coverage", "atto-coverage"),
    ("debug", "atto-debug"),
    ("debugger", "atto-debugger"),
    ("format", "atto-format"),
    ("gen", "atto-gen"),
    ("index", "atto-index"),
    ("replay", "atto-replay"),
    ("run", "atto-run"),
    ("runtime", "oreslang-compiler"),
    ("test", "atto-test"),
    ("wasm-compiler", "attoc"),
];

pub fn executable(id: &str) -> Option<&'static str> {
    COMPONENTS.iter().find(|(name, _)| *name == id).map(|(_, bin)| *bin)
}

/// Validate a selection without resolving versions or installing anything.
/// Reject duplicate and unknown identifiers rather than silently ignoring them.
pub fn selection<'a>(ids: &'a [&'a str]) -> Result<Vec<(&'a str, &'static str)>, &'static str> {
    if ids.is_empty() { return Err("expected at least one component"); }
    let mut result = Vec::new();
    for &id in ids {
        let bin = executable(id).ok_or("unknown component identifier")?;
        if result.iter().any(|(name, _)| *name == id) {
            return Err("duplicate component identifier");
        }
        result.push((id, bin));
    }
    Ok(result)
}

mod planner;
pub use planner::plan;
