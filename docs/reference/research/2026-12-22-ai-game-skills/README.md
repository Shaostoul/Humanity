# Fifteen AI game-making projects from a list on X: what fits us (2026-12-22)

The operator, passing on a post that lists 15 projects for making games with AI coding agents:
"Someone posted this big list of AI skills, anything useful to us?" Read on 2026-12-22: each
project's GitHub record (licence, stars, dates), the readmes of seven, eleven skill files of the
second, and ACE-Step's model page. Nothing was installed or downloaded to run. Stars show attention,
not fit.

**Answer: install none of them.** Most drive Unity, Godot or Unreal, and HumanityOS has an engine of
its own. One idea is worth taking (how a hit feels), and two are worth remembering (ACE-Step, MCP for
Blender).

| Project | Licence | For us |
|---|---|---|
| Donchitos/Claude-Code-Game-Studios | MIT | No. 49 agent roles and 75 workflows built around web, Godot, Unity and Unreal projects. We have our own agents, skills and lanes, which know this repo |
| gamedev-skills/awesome-gamedev-agent-skills | Apache-2.0 | **The ideas in one file.** Of 82 skills, most are per engine; 16 are about a craft in general. `game-feel` covers something we have not designed (below) |
| rehan-remade/universal-modder | MIT | No. Mods other companies' games, with art from a paid service (fal). Our own game is moddable with a text editor |
| htdt/godogen | MIT | No. Its engine guide covers Godot, Bevy, Babylon.js and three.js |
| nexu-io/opengame | Apache-2.0 | No. Unity and Unreal |
| CoplayDev/unity-mcp | MIT | No. Unity |
| hi-godot/godot-ai | MIT | No. Godot |
| EpicGames/unreal-engine-skills-for-claude-code-plugin | MIT | No. Unreal |
| ZSeven-W/dsh-game-studio | MIT | No. Small games from templates |
| ahujasid/mcp-for-blender | GPL-3.0 | Not needed: Blender follows our scripts without it (below) |
| arjun988/blender-skills | MIT | Later, only together with the one above |
| scenario-labs/skills | MIT | No. The skills are open, the service that makes the pictures and models is paid |
| ACE-Music/ACE-Step-1.5 | MIT | **Worth remembering** (below) |
| microsoft/playwright | Apache-2.0 | Not needed now. Our scripts already drive a headless Chromium (`scripts/browser-webrtc.js`, `scripts/phone-web.js`), and `docs/ai/mcp.md` covers playing the desktop game |
| op7418/guizang-game-skill | AGPL-3.0 | No. Builds 3D action games for a browser; our 3D game is the desktop app |

## How a hit feels

`docs/design/creatures-and-combat.md` lists what fights lack today: box figures with no animation or
sound. A search of `src/`, `crates/` and `data/` found no camera shake, recoil or hit flash either. The
`game-feel` skill sets out the usual parts and their traps:

- Feedback comes in sizes: a footstep gets almost nothing, a normal hit some, a death the most. The
  same size for everything hides the hits that matter.
- Shake the camera's offset, never the body, or aim and collision go out of step. Use smooth noise that
  dies away, not a new random offset each frame.
- Nothing may block the player's controls or fail to come back to rest.
- Bright flashes stay at three a second or fewer.

For HumanityOS, written fresh in Rust (the examples are Godot and Unity code): the sizes are rows in a
data file, Reduce motion turns the shake off, and every cue has a second form (sound, picture or
words). Freezing time for a moment on a hit, which the skill also covers, cannot work in a shared
world, where one player's hit must not stop another's clock.

## ACE-Step 1.5, music on your own computer

MIT licence, code and model. Its page says it was trained on licensed, royalty-free or public domain,
and synthetic music, and that what it makes may be used commercially; that is the makers' claim, and
nobody here has checked it. The same makers' readme warns of "unintentional copyright infringement due
to stylistic similarity". The small models run in under 4 GB of video memory.

`docs/design/music.md` section 17 says no to AI-made music in the app and names one openly licensed
model, Magenta RealTime. There is now a second, so "only one is openly licensed" is no longer a reason
by itself. The other reasons stand: a model running live shares the graphics card with the game, and
finished audio cannot follow the place, the danger and the tuning the way the live score does. Nothing
changes unless the operator wants AI-made pieces, which would first need a dated finding.

## MCP for Blender

Lets an AI session work inside a person's own Blender. It would suit models made by hand, beside the
HumanityOS add-on planned in `docs/design/model-inspector.md` (rung 4b). Before anyone uses it: it can run any Python
code in Blender, and it sends a small anonymous usage record unless `DISABLE_TELEMETRY=true` is set.
Its paid tier is not needed.

**Tried the same evening, without it.** The operator: "I'm actually interested in this, let's check it out.
Could drastically improve our available 3D models." Three ways to have an AI model in Blender:

| Way | Needs | Fits us |
|---|---|---|
| Blender in the background, following a script (`--background --python`) | only Blender, which he has (5.3.1) | **Chosen.** No window on his screen, `--offline-mode` keeps it off the internet, and the script is a readable source that can remake the model |
| Blender Lab's own MCP server | Blender 5.1 or newer, an add-on, an open window | Not now. Its page could not be read here (it refuses automated reading); this row is from a search summary |
| MCP for Blender | an add-on, a local server, `uv`, an open window | Not now. Useful if a person wants to model by hand with an AI beside them |

The test made a washing machine for the `washer` row of `data/machines/catalog.ron`: 13,792 triangles, one
1024 px colour picture, 39 seconds, and `scripts/inspect-model.js` found nothing wrong with it. Two facts
came out of it. In that catalogue 73 rows have no model file and 43 do. And the game reads only a model's
colour picture (`decode_base_color_texture` in `src/assets/mod.rs`), so metal and gloss are lost until the
loader reads the other pictures too.

## The post's three rules

One street before a city, grey boxes before art, and say plainly whether a demo is playable or a
recording. We already hold the first ("One working before many", `CLAUDE.md`), use stand-in shapes on
the ship before the finished ones, and say in public copy what is released and what is coming.
