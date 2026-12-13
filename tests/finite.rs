use atto_toolchain_core::plan;
#[test]
fn finite_dependency_closure_matches_independent_subset_oracle() {
    // Each world includes three consumer rows and three backend rows and one independent component.
    // Build and run need a backend; index can have none.
    let ids = ["build", "compiler", "debug", "index", "run", "runtime", "wasm-compiler"];
    let mut worlds = 0;
    for build in ["compiler", "runtime", "wasm-compiler"] {
        for run in ["compiler", "runtime", "wasm-compiler"] {
            for index in ["-", "compiler", "runtime", "wasm-compiler"] {
                let rows = format!("build\t{build}\nrun\t{run}\nindex\t{index}\ncompiler\t-\nruntime\t-\nwasm-compiler\t-\ndebug\t-\n");
                for request in 1u32..128 {
                    let requested: Vec<_> = ids.iter().copied().enumerate()
                        .filter(|(i, _)| request & (1 << i) != 0).map(|(_, id)| id).collect();
                    let got = plan(&rows, &requested).unwrap();
                    let mut admissible = Vec::new();
                    for candidate in 1u32..128 {
                        let set: Vec<_> = ids.iter().copied().enumerate()
                            .filter(|(i, _)| candidate & (1 << i) != 0).map(|(_, id)| id).collect();
                        if requested.iter().all(|id| set.contains(id))
                            && [("build", build), ("run", run), ("index", index)].iter()
                                .all(|(id, dep)| !set.contains(id) || *dep == "-" || set.contains(dep)) {
                            admissible.push(set);
                        }
                    }
                    assert!(admissible.iter().any(|set| set == &got));
                    assert!(admissible.iter().all(|set| got.iter().all(|id| set.contains(id))));
                    worlds += 1;
                }
            }
        }
    }
    assert_eq!(worlds, 4572);
}
