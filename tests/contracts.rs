use atto_toolchain_core::{executable, selection, COMPONENTS};

#[test]
fn exact_inventory() {
    assert_eq!(COMPONENTS.len(), 13);
    for (id, bin) in COMPONENTS { assert_eq!(executable(id), Some(*bin)); }
    for pair in COMPONENTS.windows(2) { assert!(pair[0].0 < pair[1].0); }
    for invalid in ["", "INDEX", "../index", "index-extra", "--all", "env"] {
        assert_eq!(executable(invalid), None);
    }
}

#[test]
fn finite_selections() {
    for mask in 0..(1usize << COMPONENTS.len()) {
        let names: Vec<_> = COMPONENTS.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, pair)| pair.0).collect();
        if names.is_empty() { assert!(selection(&names).is_err()); continue; }
        let plan = selection(&names).unwrap();
        assert_eq!(plan.len(), names.len());
        for (index, (id, bin)) in plan.iter().enumerate() {
            assert_eq!(*id, names[index]);
            assert_eq!(executable(id), Some(*bin));
        }
    }
    for (id, _) in COMPONENTS { assert!(selection(&[id, id]).is_err()); }
    assert!(selection(&["index", "unknown"]).is_err());
}

#[test]
fn merged_dispatch_identities_are_distinct_from_aliases() {
    for (id, executable_name) in [("debug", "atto-debug"), ("debugger", "atto-debugger"), ("format", "atto-format"), ("replay", "atto-replay")] {
        assert_eq!(executable(id), Some(executable_name));
    }
    for id in ["env", "venv", "develop", "help", "install", "toolchain", "commands"] {
        assert_eq!(executable(id), None);
    }
}
