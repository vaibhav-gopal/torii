# torii: design history

Exported from tend's design (`.tend/`) on 2026-12-01, when tend was taken out of this repo. The `.tend/` folder itself stays in git history before that commit. This document holds the design tree with each node's intent and claims, the journal (decisions, missteps, obstacles, pivots, notes), the todos and milestones, and the log of design batches.

## Design tree

### torii (area, building)

A game engine in Rust: a library crate (torii_engine) owning windowing and rendering, and a game binary (torii_game) built on it. Early: the windowing system works, Vulkan setup is being brought up.

#### torii_engine (component, building)

The engine as a library crate: everything a game builds on (windows and their event loop, rendering through Vulkan), exposed as modules a game uses without reaching into their insides.

Code: `{"kind":"path","value":"torii_engine/src/*"}`

- **Library code never panics: no unwrap, expect or panic!; errors propagate with ? to the application, which decides (unwrap_or and defaults are fine).**
  - Why: The engine's README sets it: a library can't know whether an error is fatal, the game can.
- **Each error-prone module has its own Error (thiserror, enum with named fields, #[from]/#[source] to chain other modules' errors) and Result<T> alias, and its fallible functions return Result, Result<()> when they return nothing.**
  - Why: The engine's README sets it, after Sabrina Jewson's and Luca Palmieri's articles on Rust errors: errors stay specific per module rather than erased as with anyhow.
- **How plugins are loaded**
  - Why: From torii_engine/TODO.md: the plugin ecosystem is a primary concern. Performance must be compared native vs dylib vs WASM before choosing.

##### application_handler (component, building)

The application and its windows: owns winit's event loop on the main thread, creates, resumes, suspends and destroys windows (addressed by id or by a bitmask matching several), takes requests from other threads as events through the loop's proxy, and hands errors raised inside the loop to the game's error callback.

Code: `{"kind":"path","value":"torii_engine/src/application_handler/*"}`

- **application_handler doesn't use torii_game: they build on it**

##### vulkan_api (component, building)

Rendering through Vulkan (ash, linked loader): creates the instance with validation layers and a debug messenger when asked, the surface for a winit window, picks a physical device with graphics and present queues, and creates the logical device.

Code: `{"kind":"path","value":"torii_engine/src/vulkan_api/*"}`

#### torii_game (component, building)

The game binary: starts the engine's application handler, sets its error callback, and drives windows by sending it events; for now a test harness for the engine.

Code: `{"kind":"path","value":"torii_game/src/*"}`

## Journal

## Milestones


## Todos

### Open

- [ ] Bring vulkan_api in line with the engine's error conventions (open, 2026-11-14)
- [ ] Finish the windowing system (open, 2026-11-14)
- [ ] Request each queue family once when creating the logical device (open, 2026-11-14)

## Design batches

```text
01a1c465-4f98..30c3  2026-11-10 07:38  user             1 op(s)  start the design of torii
01a1c465-4fe3..4794  2026-11-10 07:38  user             1 op(s)  Extends vg-paradigms (no profile)
01a1c80b-aaad..9b5b  2026-11-11 00:39  user             1 op(s)  Extends vg-paradigms (rust)
01a1c80c-152f..416d  2026-11-11 00:39  user             1 op(s)  Licensed GPL-3.0-only WITH AdditionRef-Open-Project-Exception-1.0 OR LicenseRef-Royalty-Free-1.0 OR LicenseRef-Commercial-1.0
01a1c946-e0cc..c9c3  2026-11-11 06:23  scan:adopt       9 op(s)  The first draft of torii's design, from its code: a part for each folder of code no node owns, linked to it; each still needs its intent (proposal 01a1c80c-aba1-70e4-ac2e-becfce422d2b, proposed by scan:adopt, accepted by user)
01a1dc31-ca0e..24d5  2026-11-14 22:33  agent:claude-code 20 op(s)  Refine torii's first draft (adopt's last step): say what each part is for, read from the code and the engine's README and TODO; nest the two engine modules under the engine crate that holds them; record the layering the code keeps, the README's error-handling conventions as claims, and the TODO's open question and work.; The license check (license.dependencies-known) couldn't judge torii's dependencies: their licenses weren't on disk. Read from cargo metadata after cargo fetch: every direct dependency is MIT OR Apache-2.0, winit Apache-2.0.; Found while making vulkan_api clippy-clean: logical device creation breaks a Vulkan valid-usage rule on most GPUs. (proposal 01a1dc2b-3237-7185-9722-8b53768011ac, proposed by agent:claude-code, accepted by user)
01a1dc31-ca0e..c0ef  2026-11-14 22:33  user             1 op(s)  read 12 item(s), as accepted (proposal 01a1dc2b-3237..11ac)
01a21e09-701f..39ce  2026-11-27 17:24  agent:claude-code 1 op(s)  News reviewed: 5 item(s) (from a hub session)
```
