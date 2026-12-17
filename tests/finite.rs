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


#[test]
fn all_thirteen_components_obey_closure_laws() {
    use atto_toolchain_core::COMPONENTS;
    let ids: Vec<_> = COMPONENTS.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids.len(), 13);
    let deps = [("build", "compiler"), ("index", "runtime"), ("run", "wasm-compiler")];
    let rows: String = ids.iter().map(|&id| {
        let dependency = deps.iter().find(|(consumer, _)| *consumer == id)
            .map_or("-", |(_, backend)| *backend);
        format!("{id}\t{dependency}\n")
    }).collect::<Vec<_>>().concat();
    let limit = 1usize << ids.len();
    let mut closures = vec![Vec::new(); limit];
    for mask in 1..limit {
        let requested: Vec<_> = ids.iter().copied().enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0).map(|(_, id)| id).collect();
        let actual = plan(&rows, &requested).unwrap();
        let mut expected = requested.clone();
        for (consumer, backend) in deps {
            if requested.contains(&consumer) && !expected.contains(&backend) {
                expected.push(backend);
            }
        }
        expected.sort_unstable();
        assert_eq!(actual, expected, "minimal closure for mask {mask}");
        assert_eq!(plan(&rows, &actual).unwrap(), actual, "idempotence");
        let reversed: Vec<_> = requested.iter().copied().rev().collect();
        assert_eq!(plan(&rows, &reversed).unwrap(), actual, "order independence");
        closures[mask] = actual;
    }
    let mut edges = 0;
    // Checking all cover relations implies monotonicity for every subset pair.
    for mask in 1..limit {
        for bit in 0..ids.len() {
            if mask & (1 << bit) != 0 { continue; }
            let larger = mask | (1 << bit);
            assert!(closures[mask].iter().all(|id| closures[larger].contains(id)));
            edges += 1;
        }
    }
    assert_eq!(limit - 1, 8191);
    assert_eq!(edges, 53235);
}
