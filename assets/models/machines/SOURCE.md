# Machine models made by our own scripts (CC0 1.0)

Every `.glb` here is made by HumanityOS itself: a script in `scripts/blender/models/` describes the
machine in metres, and Blender, running in the background, turns it into the file
(`docs/design/blender-models.md`). No other person's model, picture or scan is in them, and no maker's
name, mark or design: proportions come from the common sizes of the real thing.

- **Licence:** CC0 1.0 Universal, public domain, like the project's other media (`LICENSING.md`).
  Use them anywhere, for anything, with no credit asked.
- **Source:** `scripts/blender/models/<name>.py`, with the shared half in `hos_model.py` and the
  surfaces in `surfaces.json`. Edit those, never the `.glb`, and run `just blender-models <name>`.
- **What each was made from:** `manifest.json`, written by the build.
