//! Which PSOs compile the very same shader, and that both builds let the first of them finish (`SAME_SHADER`, BUG-NEW-29).

use super::*;

/// PSOs that carry a class's entry too, and whose shader is still another one: (label, why).
const THEIR_OWN: &[(&str, &str)] = &[
    ("Patch Batch Render Pipeline", "a pipeline layout of its own, so other registers"),
    ("PBR-lite Skinned Surface Render Pipeline", "built later, on a thread of its own"),
    ("PBR-lite Single Hairs Render Pipeline", "built later, on a thread of its own"),
];

/// The list is what the registry says: the same entry with the same switches is the same shader.
/// Seen red on 2027-01-02: with the water pair missing from the list.
#[test]
fn the_list_of_shared_shaders_is_what_the_registry_says() {
    for (label, why) in THEIR_OWN {
        assert!(PSO_REGISTRY.iter().any(|r| r.label == *label), "{label} ({why}) is no PSO any more");
    }
    let mut first: Vec<&PsoRow> = Vec::new();
    let mut same: Vec<(&str, &str)> = Vec::new();
    for row in PSO_REGISTRY.iter().filter(|r| r.class.is_some() && !THEIR_OWN.iter().any(|(l, _)| *l == r.label)) {
        match first.iter().find(|f| f.fragment == row.fragment && pso_constants(f.label) == pso_constants(row.label)) {
            Some(f) => same.push((row.label, f.label)),
            None => first.push(row),
        }
    }
    assert_eq!(same, SAME_SHADER, "left: what the registry says; right: SAME_SHADER");
}

/// Wherever one of them is built, its worker waits for the first before it starts.
/// Seen red on 2027-01-02: with the see-through people not waiting.
#[test]
fn whoever_shares_a_shader_waits_for_the_first() {
    let source = include_str!("pipeline.rs").replace("\r\n", "\n");
    let mut built = 0;
    for (label, first) in SAME_SHADER {
        let sites: Vec<usize> = [format!("(at(\"{label}\")"), format!("timed(\"{label}\"")]
            .iter()
            .flat_map(|call| source.match_indices(call.as_str()).map(|(at, _)| at).collect::<Vec<_>>())
            .collect();
        assert!(!sites.is_empty(), "{label} is built nowhere");
        for at in sites {
            let worker = source[..at].rfind("spawn_compile(").expect("built on a worker");
            assert!(source[worker..at].contains("_first();"), "{label} starts without waiting for {first}");
            built += 1;
        }
    }
    assert_eq!(built, 7, "four at a start and a reload, three when the lamps' shadows are switched");
}
