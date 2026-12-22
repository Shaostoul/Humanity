//! Parsers and formatters lifted out of the dev IPC and the socket pump so they can be tested
//! alone: screenshot request and done file, screen status, notification prefs, planet tooltip.
//! Also the five-number camera pose the station camera verb reads.
/// Parsed screenshot request size (v0.810).
/// - Any non-JSON content, or JSON without width/height: window-size capture
///   (the original v0.639 "any content" contract).
/// - Both `width` and `height` as positive integers: hi-res offscreen capture.
/// - Anything half-given or non-positive: Invalid, reported via done.json.
#[derive(Debug, PartialEq)]
pub(crate) enum ScreenshotSize {
    Window,
    Custom(u32, u32),
    Invalid(String),
}

pub(crate) fn parse_screenshot_request(text: &str) -> ScreenshotSize {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return ScreenshotSize::Window;
    };
    match (v.get("width"), v.get("height")) {
        (None, None) => ScreenshotSize::Window,
        (Some(w), Some(h)) => {
            // as_u64 is None for negatives, floats, and strings -- all invalid.
            let (Some(w), Some(h)) = (w.as_u64(), h.as_u64()) else {
                return ScreenshotSize::Invalid(
                    "width and height must be positive integers".to_string(),
                );
            };
            if w == 0 || h == 0 {
                return ScreenshotSize::Invalid("width and height must be nonzero".to_string());
            }
            if w > u32::MAX as u64 || h > u32::MAX as u64 {
                return ScreenshotSize::Invalid("width/height out of range".to_string());
            }
            ScreenshotSize::Custom(w as u32, h as u32)
        }
        _ => ScreenshotSize::Invalid(
            "give BOTH width and height, or neither for a window-size capture".to_string(),
        ),
    }
}

/// The drawn text a screenshot request asks the captured frame to find, `{"find": "<text>"}`
/// (2026-11-21, engine/capture_find.rs): None for any other content, an empty drop included.
pub(crate) fn parse_screenshot_find(text: &str) -> Option<String> {
    let v = serde_json::from_str::<serde_json::Value>(text).ok()?;
    let f = v.get("find")?.as_str()?.trim();
    (!f.is_empty()).then(|| f.to_string())
}

/// Monotonic-per-session output path for a captured screenshot. Pulled out of
/// `poll_screenshot_request` so the naming is directly testable without a GPU.
pub(crate) fn screenshot_output_path(counter: u32) -> String {
    format!("debug/screenshot_{counter}.png")
}

/// The `debug/screenshot_done.json` body for a capture attempt: `{"ok":true,"path":...}` on
/// success (plus `width`/`height` when the capture was a sized offscreen render, v0.810),
/// `{"ok":false,"error":...}` on failure. Pulled out of `poll_screenshot_request` so
/// the shape is directly testable without a GPU.
pub(crate) fn screenshot_done_json(
    result: &Result<Option<(u32, u32)>, String>,
    path: &str,
) -> serde_json::Value {
    match result {
        Ok(None) => serde_json::json!({"ok": true, "path": path}),
        Ok(Some((w, h))) => {
            serde_json::json!({"ok": true, "path": path, "width": w, "height": h})
        }
        Err(e) => serde_json::json!({"ok": false, "error": e}),
    }
}

/// Merge a screen provider's `status()` fields into a `debug/screen_done.json`
/// body (`complete_screen_request`), so the rig can wait for a stream's
/// `connected` or a camera's `renders > 0` on a wall the same way it waits
/// for a page. Two rules, both about not lying in the done file:
///
/// - A provider key never shadows one of the IPC's own fixed keys (`ok`,
///   `screen`, `error`, ...): the first writer wins.
/// - A NULL-valued provider field is skipped, not written. The IPC's own
///   failure schema is `{"ok": false, "error": "..."}`; a successful request
///   that wrote a provider's `"error": null` next to `"ok": true` would hand
///   a rig two contradicting answers about whether something went wrong.
///   Absent means "nothing to report"; a value means a report.
///
/// Pure (no engine state), so the rules are pinned by a test.
pub(crate) fn merge_provider_status(done: &mut serde_json::Value, extra: &serde_json::Value) {
    let Some(extra) = extra.as_object() else { return };
    for (k, v) in extra {
        if v.is_null() {
            continue;
        }
        if done.get(k).is_none() {
            done[k.as_str()] = v.clone();
        }
    }
}

/// Resources + status shown in the planet-info tooltip, sourced from
/// `data/planets/tooltips.json` (infinite-of-X: the body list is data, not a
/// match arm). Parsed once and cached. Unlisted bodies fall back to
/// Unknown/Uncharted, exactly as the old hardcoded match did.
pub(crate) fn planet_tooltip_info(name: &str) -> (String, String) {
    use std::collections::HashMap;
    static TABLE: humanity_core::data_words::PerLanguage<HashMap<String, (String, String)>> = humanity_core::data_words::PerLanguage::new();
    let table = TABLE.get(|| {
        let mut m = HashMap::new();
        // Disk first (so an operator can edit it live), embedded fallback for a
        // distributed exe shipped without the data/ folder.
        let text = std::fs::read_to_string("data/planets/tooltips.json").unwrap_or_else(|e| {
            humanity_core::embedded_data::note_builtin_copy(
                "planets/tooltips.json",
                format_args!("data/planets/tooltips.json could not be read ({e})"),
            );
            humanity_core::embedded_data::PLANET_TOOLTIPS_JSON.to_string()
        });
        let text = humanity_core::data_words::text("planets/tooltips.json", text);
        {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(bodies) = v.get("bodies").and_then(|b| b.as_object()) {
                    for (body, info) in bodies {
                        let res = info
                            .get("resources")
                            .and_then(|r| r.as_str())
                            .unwrap_or("Unknown")
                            .to_string();
                        let status = info
                            .get("status")
                            .and_then(|s| s.as_str())
                            .unwrap_or("Uncharted")
                            .to_string();
                        m.insert(body.clone(), (res, status));
                    }
                }
            }
        }
        m
    });
    table
        .get(name)
        .cloned()
        .unwrap_or_else(|| ("Unknown".to_string(), "Uncharted".to_string()))
}

/// A five-number camera pose "x,y,z,yaw,pitch" (the station camera verb's
/// `pose`, 2026-09-27). Exactly five finite numbers or None: a pose with a
/// typo must fail the request, never park at a half-parsed spot.
pub(crate) fn parse_pose5(text: &str) -> Option<([f32; 3], f32, f32)> {
    let v: Vec<f32> = text.split(',').map(|p| p.trim().parse::<f32>()).collect::<Result<_, _>>().ok()?;
    if v.len() != 5 || v.iter().any(|x| !x.is_finite()) {
        return None;
    }
    Some(([v[0], v[1], v[2]], v[3], v[4]))
}

#[cfg(test)]
mod pose_tests {
    use super::parse_pose5;

    #[test]
    fn a_pose_is_exactly_five_finite_numbers() {
        assert_eq!(parse_pose5("6.9,1.5,58.6,-0.55,-0.14"), Some(([6.9, 1.5, 58.6], -0.55, -0.14)));
        assert_eq!(parse_pose5(" 1, 2 ,3,0 ,0"), Some(([1.0, 2.0, 3.0], 0.0, 0.0)));
        assert_eq!(parse_pose5("1,2,3,4"), None, "four numbers");
        assert_eq!(parse_pose5("1,2,3,4,5,6"), None, "six numbers");
        assert_eq!(parse_pose5("1,2,x,4,5"), None, "a typo");
        assert_eq!(parse_pose5("1,2,inf,4,5"), None, "not finite");
        assert_eq!(parse_pose5(""), None);
    }
}

#[cfg(test)]
mod provider_status_merge_tests {
    use super::merge_provider_status;

    /// A provider's fields ride into the done file, a null field is
    /// skipped (so a successful request never carries `"error": null`
    /// beside `"ok": true`), and a provider key never shadows the IPC's
    /// own fixed keys.
    #[test]
    fn null_provider_fields_are_skipped_and_fixed_keys_are_never_shadowed() {
        let mut done = serde_json::json!({"ok": true, "screen": "wall_screen_3", "kind": "camera"});
        // What the camera provider reports on success (its error field is
        // named camera_error; null when there is none).
        let extra = serde_json::json!({
            "camera": "camera_post_1",
            "renders": 4,
            "live": true,
            "camera_error": null,
            // A hostile or careless provider key that collides with a fixed
            // key: the fixed value wins.
            "ok": false,
            "screen": "somewhere_else",
        });
        merge_provider_status(&mut done, &extra);
        assert_eq!(done["camera"], "camera_post_1");
        assert_eq!(done["renders"], 4);
        assert_eq!(done["live"], true);
        assert!(done.get("camera_error").is_none(), "a null field is absent, not null: {done}");
        assert!(done.get("error").is_none(), "no `error` key on a successful request: {done}");
        assert_eq!(done["ok"], true, "the IPC's own ok is never shadowed");
        assert_eq!(done["screen"], "wall_screen_3");
        // A set error field does ride along, under the provider's own name.
        let mut done = serde_json::json!({"ok": true});
        merge_provider_status(&mut done, &serde_json::json!({"camera_error": "No camera post named x is placed", "renders": 0}));
        assert_eq!(done["camera_error"], "No camera post named x is placed");
        assert_eq!(done["renders"], 0);
        assert_eq!(done["ok"], true);
        // A non-object status (a provider with nothing to say) merges nothing.
        let mut done = serde_json::json!({"ok": true});
        merge_provider_status(&mut done, &serde_json::Value::Null);
        assert_eq!(done, serde_json::json!({"ok": true}));
    }
}

#[cfg(test)]
mod screenshot_command_tests {
    use super::{
        parse_screenshot_request, screenshot_done_json, screenshot_output_path,
        ScreenshotSize,
    };

    #[test]
    fn output_path_is_monotonic_and_collision_free() {
        assert_eq!(screenshot_output_path(1), "debug/screenshot_1.png");
        assert_eq!(screenshot_output_path(2), "debug/screenshot_2.png");
        assert_ne!(screenshot_output_path(1), screenshot_output_path(2));
    }

    #[test]
    fn done_json_success_shape_carries_the_real_path() {
        let v = screenshot_done_json(&Ok(None), "debug/screenshot_3.png");
        assert_eq!(v["ok"], true);
        assert_eq!(v["path"], "debug/screenshot_3.png");
        assert!(v.get("error").is_none(), "a success body must not carry an error key");
        assert!(
            v.get("width").is_none(),
            "a window-size capture must not claim explicit dimensions"
        );
    }

    #[test]
    fn done_json_sized_success_reports_the_actual_dimensions() {
        let v = screenshot_done_json(&Ok(Some((3840, 2160))), "debug/screenshot_5.png");
        assert_eq!(v["ok"], true);
        assert_eq!(v["path"], "debug/screenshot_5.png");
        assert_eq!(v["width"], 3840);
        assert_eq!(v["height"], 2160);
    }

    #[test]
    fn done_json_failure_shape_carries_the_real_error_not_a_path() {
        let err = "swapchain surface has no COPY_SRC usage on this backend -- frame capture unavailable".to_string();
        let v = screenshot_done_json(
            &Err::<Option<(u32, u32)>, _>(err.clone()),
            "debug/screenshot_4.png",
        );
        assert_eq!(v["ok"], false);
        assert_eq!(v["error"], err);
        assert!(v.get("path").is_none(), "a failure body must not carry a path key");
    }

    #[test]
    fn any_content_still_means_window_capture() {
        // The original v0.639 contract: dropping ANY file content triggers a
        // window-size capture. Non-JSON, empty, and sizeless JSON all qualify.
        assert_eq!(parse_screenshot_request(""), ScreenshotSize::Window);
        assert_eq!(parse_screenshot_request("go"), ScreenshotSize::Window);
        assert_eq!(parse_screenshot_request("{}"), ScreenshotSize::Window);
        assert_eq!(
            parse_screenshot_request(r#"{"note":"hello"}"#),
            ScreenshotSize::Window
        );
    }

    #[test]
    fn width_and_height_request_a_custom_capture() {
        assert_eq!(
            parse_screenshot_request(r#"{"width":3840,"height":2160}"#),
            ScreenshotSize::Custom(3840, 2160)
        );
        assert_eq!(
            parse_screenshot_request(r#"{"width":7680,"height":4320}"#),
            ScreenshotSize::Custom(7680, 4320)
        );
    }

    #[test]
    fn malformed_sizes_are_rejected_not_silently_windowed() {
        // Half-given, zero, negative, and non-integer sizes must produce a
        // CLEAR error (Invalid -> ok:false in done.json), never a silent
        // fallback that hands back the wrong resolution.
        for bad in [
            r#"{"width":3840}"#,
            r#"{"height":2160}"#,
            r#"{"width":0,"height":2160}"#,
            r#"{"width":3840,"height":0}"#,
            r#"{"width":-1,"height":2160}"#,
            r#"{"width":1.5,"height":2160}"#,
            r#"{"width":"4k","height":"uhd"}"#,
        ] {
            match parse_screenshot_request(bad) {
                ScreenshotSize::Invalid(_) => {}
                other => panic!("{bad} parsed as {other:?}, expected Invalid"),
            }
        }
    }
}
