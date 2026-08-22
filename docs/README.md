# Colony developer docs

Colony (`Cargo.toml:2`) is a 2D tile-based colony-sim prototype built on
Bevy 0.19. A fixed-size tile map is populated with a forest biome's plants
and objects; a handful of colonist units (human/elf/dwarf) and a cave
`MonsterGenerator` spawn on it. Each unit has needs (food, entertainment,
sleep) and a personality-driven brain that picks a motivation, turns it into
a task, finds a target, paths to it with A*, and does the work - eating,
foraging, chopping, planting/building on player-designated zones, or
fighting. The player interacts through mouse drag-selection, a bottom
button bar, and an icon bar to mark work targets and zone tiles.

This is reference material for someone about to read the code, not a
tutorial. Each document below cites `file:line` for anything specific.

| Doc | Covers |
|---|---|
| [architecture.md](architecture.md) | How `src/main.rs` builds the `App`: plugin list, schedules, the `GameState`/`MenuStates` state machines, and run conditions (timers, state gates, `resource_changed` gates). |
| [components.md](components.md) | The component and enum vocabulary from `src/components.rs` and `src/objects.rs`, grouped by domain, with the sprite-index convention. |
| [resources.md](resources.md) | Every `Resource` in `src/resources.rs`: what inserts it, what writes it, what reads it. |
| [gameplay-systems.md](gameplay-systems.md) | The simulation: thinking/motivation, the task system, personalities, needs, combat, movement/pathfinding, seasons, spoilage, nests, unit and monster generation, and a "Known rough edges" list. |
| [interface.md](interface.md) | Input and UI: the click path and its coordinate-space conversions, drag selection, the info panel and hover text, the bottom button bar and icon bar, keyboard/scroll input, pause. |
| [rendering.md](rendering.md) | The texture atlas, the manual z-layer convention, the camera, and the UI text stack. |

## How the app is assembled

Everything starts in `fn main()` in `src/main.rs`. See
[architecture.md](architecture.md) for the full plugin-by-plugin,
schedule-by-schedule breakdown.
