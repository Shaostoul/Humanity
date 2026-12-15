//! JSON Merge Patch, RFC 7396 (https://www.rfc-editor.org/rfc/rfc7396): how one program tells
//! another what changed in a JSON document without sending the whole of it.
//!
//! WHY (docs/design/base-service.md, rung 1 piece 1b, 2026-12-15). Since piece 1b the base service is
//! the one writer of config.json. The game and every tool window keep the settings they last knew and
//! send only what they changed, as a merge patch, so a change another program made meanwhile (a tool
//! window's, a person's Notepad edit) is never undone by a whole-file write.
//!
//! THE FORMAT. A patch is a JSON value. An object patch is applied key by key to an object target:
//! a `null` value removes the key, an object value is applied to the key's value the same way
//! (recursively), and any other value replaces it. A patch that is not an object replaces the target
//! whole. So arrays are always replaced whole, and a patch cannot set a value to `null` (the RFC's own
//! limit): config.json's optional fields read a missing key as their default.
//!
//! [`diff`] makes the smallest such patch between two documents; [`apply`] applies one. For two
//! objects, `apply(&mut a, &diff(&a, &b).unwrap())` gives `b` whenever `b` holds no `null` (the
//! property the tests pin, `apply_of_diff_gives_the_new_document`).

use serde_json::{Map, Value};

/// Apply `patch` to `target` in place (RFC 7396, section 2, "MergePatch").
pub fn apply(target: &mut Value, patch: &Value) {
    let Value::Object(changes) = patch else {
        *target = patch.clone();
        return;
    };
    if !target.is_object() {
        *target = Value::Object(Map::new());
    }
    let Value::Object(fields) = target else { return };
    for (key, change) in changes {
        if change.is_null() {
            fields.remove(key);
        } else {
            apply(fields.entry(key.clone()).or_insert(Value::Null), change);
        }
    }
}

/// The merge patch that turns `from` into `to`, or `None` when they are the same. Between two
/// objects it names only the keys that differ: a key gone is `null`, a nested object differing is
/// its own patch, anything else is its new value. Between anything else it is `to` itself.
pub fn diff(from: &Value, to: &Value) -> Option<Value> {
    if from == to {
        return None;
    }
    let (Value::Object(old), Value::Object(new)) = (from, to) else {
        return Some(to.clone());
    };
    let mut patch = Map::new();
    for key in old.keys() {
        if !new.contains_key(key) {
            patch.insert(key.clone(), Value::Null);
        }
    }
    for (key, value) in new {
        match old.get(key) {
            Some(was) if was == value => {}
            // A nested object becomes a patch of its own, so a change to one field of it does not
            // carry the rest (an object that was not an object before is replaced whole).
            Some(was @ Value::Object(_)) if value.is_object() => {
                if let Some(inner) = diff(was, value) {
                    patch.insert(key.clone(), inner);
                }
            }
            _ => {
                patch.insert(key.clone(), value.clone());
            }
        }
    }
    Some(Value::Object(patch))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// RFC 7396 APPENDIX A, every example: target, patch, result. Seen red 2026-12-15 with a null
    /// keeping its key as null: `{"a":"b"}` patched with `{"a":null}` gave `{"a":null}`, not `{}`.
    #[test]
    fn the_rfcs_examples() {
        let rows = [
            (json!({"a":"b"}), json!({"a":"c"}), json!({"a":"c"})),
            (json!({"a":"b"}), json!({"b":"c"}), json!({"a":"b","b":"c"})),
            (json!({"a":"b"}), json!({"a":null}), json!({})),
            (json!({"a":"b","b":"c"}), json!({"a":null}), json!({"b":"c"})),
            (json!({"a":["b"]}), json!({"a":"c"}), json!({"a":"c"})),
            (json!({"a":"c"}), json!({"a":["b"]}), json!({"a":["b"]})),
            (json!({"a":{"b":"c"}}), json!({"a":{"b":"d","c":null}}), json!({"a":{"b":"d"}})),
            (json!({"a":[{"b":"c"}]}), json!({"a":[1]}), json!({"a":[1]})),
            (json!(["a","b"]), json!(["c","d"]), json!(["c","d"])),
            (json!({"a":"b"}), json!(["c"]), json!(["c"])),
            (json!({"a":"foo"}), json!(null), json!(null)),
            (json!({"a":"foo"}), json!("bar"), json!("bar")),
            (json!({"e":null}), json!({"a":1}), json!({"e":null,"a":1})),
            (json!([1,2]), json!({"a":"b","c":null}), json!({"a":"b"})),
            (json!({}), json!({"a":{"bb":{"ccc":null}}}), json!({"a":{"bb":{}}})),
        ];
        for (i, (target, patch, result)) in rows.into_iter().enumerate() {
            let mut t = target.clone();
            apply(&mut t, &patch);
            assert_eq!(t, result, "row {}: {target} patched with {patch}", i + 1);
        }
    }

    /// THE DIFF IS SMALL AND EXACT: only the keys that changed, a removed key as null, a nested
    /// object as its own patch, and nothing at all for two equal documents.
    #[test]
    fn the_diff_names_only_what_changed() {
        let a = json!({"fov": 90, "name": "Ada", "levels": {"music": 0.5, "ui": 1.0}, "old": true, "list": [1, 2]});
        let b = json!({"fov": 75, "name": "Ada", "levels": {"music": 0.8, "ui": 1.0}, "list": [1, 2, 3]});
        assert_eq!(diff(&a, &b), Some(json!({"fov": 75, "levels": {"music": 0.8}, "old": null, "list": [1, 2, 3]})));
        assert_eq!(diff(&a, &a.clone()), None, "no change, no patch");
        assert_eq!(diff(&json!({"x": 1}), &json!([1])), Some(json!([1])), "not two objects: the new document whole");
        assert_eq!(diff(&json!({"x": "s"}), &json!({"x": {"y": 1}})), Some(json!({"x": {"y": 1}})), "a value that becomes an object is replaced whole");
    }

    /// APPLY OF DIFF GIVES THE NEW DOCUMENT, and a change made elsewhere survives a patch from a
    /// program that did not know of it: the reason the base service takes patches, not whole files.
    #[test]
    fn apply_of_diff_gives_the_new_document() {
        let a = json!({"fov": 90, "volumes": {"music": 0.5, "ui": 1.0}, "servers": ["a"], "theme": "dark"});
        let b = json!({"fov": 75, "volumes": {"music": 0.5}, "servers": ["a", "b"], "lang": "fr"});
        let mut t = a.clone();
        apply(&mut t, &diff(&a, &b).unwrap());
        assert_eq!(t, b);

        // The file as another program left it (theme changed), and a program that knew only `a`
        // changes the field of view: the theme stays as the other program set it.
        let mut file = json!({"fov": 90, "volumes": {"music": 0.5, "ui": 1.0}, "servers": ["a"], "theme": "light"});
        let mine = json!({"fov": 75, "volumes": {"music": 0.5, "ui": 1.0}, "servers": ["a"], "theme": "dark"});
        apply(&mut file, &diff(&a, &mine).unwrap());
        assert_eq!(file["theme"], json!("light"), "the other program's change was undone");
        assert_eq!(file["fov"], json!(75));
    }
}
