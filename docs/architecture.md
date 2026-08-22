# Architecture

How `src/main.rs` assembles the `App`, and the schedule/state machinery the
rest of the game hangs off of.

## App construction

`fn main()` in `src/main.rs:47` builds the app in this order:

1. `DefaultPlugins`, `BiomePlugin`, `StartupPlugin` (`src/main.rs:50`).
2. `PreStartup` systems: `load_sprites`, `load_font`, `load_sfx` (`src/main.rs:52`).
3. Resources inserted directly: `SelectedObjectInformation::default()`,
   `InfoPanelInformation::default()`, `MenuState { state: MenuStates::Home }`
   (`src/main.rs:54-58`).
4. `Startup` systems: `generate_map`, `setup_camera`, `text_test`,
   `set_window_title`, `set_window_maximized` (`src/main.rs:60`).
5. `init_state::<GameState>()` (`src/main.rs:62`).
6. `MainMenusPlugin`, `ButtonPlugin` (`src/main.rs:63`).
7. `movement_random`, gated on a 0.1s timer and `GameState::InGame`
   (`src/main.rs:64-69`).
8. The bulk of the gameplay plugins: `SelectionPlugin`, `MonsterGeneratorPlugin`,
   `MovementPlugin`, `SeasonsPlugin`, `NeedsPlugin`, `GameUiPlugin`,
   `InfoPanelPlugin`, `ThinkingPlugin`, `TaskPlugin`, `CombatPlugin`,
   `SpoilagePlugin`, `ClickPlugin` (`src/main.rs:70-72`).
9. `status_display_system`, gated on a 0.5s timer and `GameState::InGame`
   (`src/main.rs:73-78`).
10. A loose bundle of `Update` systems with no plugin wrapper: `text_system`
    (gated on `resource_changed::<SelectedObjectInformation>`),
    `remove_bad_positions`, `namegiving_system`, `names_system`,
    `movement_toward_attackable`, `keyboard_input`, `scrollwheel_input`,
    `nest_system` (`src/main.rs:79-89`).
11. `add_message::<FoodNotifEvent>()` (`src/main.rs:90`).
12. `OnEnter(GameState::Paused)` -> `on_pause`, `OnExit(GameState::Paused)` ->
    `on_unpause` (`src/main.rs:91-98`).

`remove_bad_positions` (`src/main.rs:115`) despawns any entity that has a
`Position` but no `MapTile`, if that position is missing from `TileHash` or
is a wall tile. It runs every `Update` frame with no gate.

## Plugin registry

| Plugin | Defined at | Registers |
|---|---|---|
| `BiomePlugin` | `src/initializations/biome.rs:4` | Inserts the `Biome` resource (`starting_biome()`). |
| `StartupPlugin` | `src/initializations/startup.rs:8` | `Startup` system `startup` (spawns starting units, the cave monster generator, plants, objects); inserts `MyFont` with a default (empty) handle. |
| `MainMenusPlugin` | `src/interface/main_menu.rs:3` | `OnEnter(GameState::MainMenu)` -> `open_main_menu`; `OnExit(GameState::MainMenu)` -> `close_main_menu`. |
| `ButtonPlugin` | `src/button_system.rs:5` | `Update` system `button_system`, gated on `in_state(GameState::MainMenu)`. |
| `SelectionPlugin` | `src/selection_systems.rs:4` | `add_message::<SelectionEvent>()`; the `select_*` systems (`select_unselecting`, `select_foragables`, `select_choppables`, `select_zoning`, `select_unzoning`, `select_nothing`, `select_huntables`, `select_mineables`, `select_carryables`), all gated on `in_state(GameState::InGame)`. |
| `MonsterGeneratorPlugin` | `src/monstergenerator_system.rs:4` | `Update` system `monster_generator`, gated on a 0.5s timer only (no `in_state` gate). |
| `MovementPlugin` | `src/movetoward_system.rs:5` | `Update`: `movement_path_generating`, `clear_unreachable_paths` (ungated); `movement_along_path` (0.5s timer + `InGame`). `PostUpdate`: `update_paths_for_moving_targets` (ungated). |
| `SeasonsPlugin` | `src/seasons.rs:4` | `Update` system `seasons_system`, gated on a 2.0s timer and `InGame`. Despite the name, it only drives plant growth; there is no other weather/season concept anywhere in the codebase. |
| `NeedsPlugin` | `src/needs.rs:4` | `Update` system `needs_status_system`, gated on a 2.0s timer and `InGame`. |
| `GameUiPlugin` | `src/interface/game_ui.rs:4` | `Startup`: `initialize_game_ui`. `OnEnter(GameState::InGame)`: `start_game_ui`. `Update` (gated `InGame`): `game_ui_click`, `icon_bar_click`, and `update_game_ui` (also gated on `resource_changed::<MenuState>`). |
| `InfoPanelPlugin` | `src/interface/info_panel.rs:4` | `Update`: `show_info_panel` (gated on `resource_changed::<InfoPanelInformation>`), `info_system` (ungated). |
| `ThinkingPlugin` | `src/thinking_system.rs:4` | `Update`: `thinking_system` (0.5s timer + `InGame`), `remotivate_system` (2.5s timer + `InGame`). |
| `TaskPlugin` | `src/task_system.rs:14` | Adds `PersonalityPlugin`; registers the nine `task_system_*` systems (eat, sleep, sleeping, playing, meander, work, forage, chop, plant's `task_system_zone`), all on a 0.5s timer + `InGame`. |
| `CombatPlugin` | `src/combat_system.rs:7` | `Update`: `combat_system_melee`, `combat_system_ranged` (both 0.5s timer + `InGame`); `attacked_entities_system`, `temporary_visual_elements_system` (both `InGame`, no timer); `death_system` (no gate at all). |
| `SpoilagePlugin` | `src/spoilage_system.rs:4` | `Update` system `spoilage_system`, gated on a 2.0s timer and `InGame`. |
| `ClickPlugin` | `src/interface/click.rs:5` | `add_message::<ObjectFinderEvent>()`; `Update`: `mouse_click_input`, `mouse_drag_system`, `object_finder_system`, `mouse_move_system` (all `InGame`); inserts the `Dragging` resource. |
| `PersonalityPlugin` | `src/task_system/personality.rs:7` | `Update` system `personalities`, gated on a 0.5s timer and `InGame`. Added by `TaskPlugin`, not listed directly in `main.rs`. |

Two plugin-shaped types exist but are never added to the `App`:
`UnitGeneratorPlugin` (`src/unitgenerator_system.rs:4`, whose `build` is
empty) and the unused `MainMenuPlugin` in `main_menu_plugin.rs` (see
[Known rough edges](gameplay-systems.md#known-rough-edges)).

## Schedule labels in use

| Schedule | Systems |
|---|---|
| `PreStartup` | `load_sprites`, `load_font`, `load_sfx` (`src/main.rs:52`) |
| `Startup` | `startup` (`StartupPlugin`), `generate_map`, `setup_camera`, `text_test`, `set_window_title`, `set_window_maximized` (`main.rs`), `initialize_game_ui` (`GameUiPlugin`) |
| `Update` | Everything else: input, UI, thinking, tasks, combat, movement, needs, seasons, spoilage, selection |
| `PostUpdate` | `update_paths_for_moving_targets` (`MovementPlugin`) |
| `OnEnter(GameState::InGame)` | `start_game_ui` |
| `OnEnter(GameState::MainMenu)` | `open_main_menu` |
| `OnExit(GameState::MainMenu)` | `close_main_menu` |
| `OnEnter(GameState::Paused)` | `on_pause` |
| `OnExit(GameState::Paused)` | `on_unpause` |

## State machines

`GameState` (`src/components.rs:32-38`) is a `#[derive(States)]` enum:
`InGame` (`#[default]`), `MainMenu`, `Paused`. `init_state::<GameState>()` is
called at `src/main.rs:62`, so the app starts in `GameState::InGame`.

Nothing in the codebase ever calls `NextState<GameState>::set(GameState::MainMenu)`.
The only two `NextState<GameState>` writers are `keyboard_input`
(`src/interface/input.rs:9-19`, Space toggles `InGame` <-> `Paused`) and
`button_system` (`src/button_system.rs:35-46`, sets `InGame` on any button
press). Since the state starts at `InGame` and nothing ever requests
`MainMenu`, `GameState::MainMenu` is unreachable at runtime: `open_main_menu` /
`close_main_menu` (`MainMenusPlugin`) and `button_system`'s
`in_state(GameState::MainMenu)` gate never fire.

`MenuStates` (`src/components.rs:41-55`) is a plain enum (not a bevy
`States` type), held inside the `MenuState` resource
(`src/resources.rs:65-68`) and driven entirely by `game_ui_click`
(`src/interface/game_ui.rs:224-344`): `Home`, `Tasks`, `Farm`, `Build`,
`Zone`. It gates which labels the bottom button bar shows
(`src/interface/game_ui.rs:130-144`) and what `Dragging.looking_for` /
`Dragging.zone_type` / `Dragging.item_type` get set to on each button press.

Note: the enum's doc comment claims `Home, Tasks, Farm, Build, Zone` is
"sorted in order of display" (`src/components.rs:41`), but
`MenuStates::to_index` (`src/components.rs:45-54`) maps `Zone` to index 3 and
`Build` to index 4, i.e. actual display order is `Home, Tasks, Farm, Zone,
Build`.

## Run conditions

Two kinds of run condition are used throughout, always via
`bevy::time::common_conditions::on_timer` and `in_state`/`resource_changed`
from `bevy::ecs::schedule::common_conditions`. No system in this codebase
uses `.chain()`, `.before()`, `.after()`, or a `SystemSet` to order itself
relative to another system; ordering within a schedule is whatever bevy's
default scheduling produces.

Timer cadences in use:

| Interval | Systems |
|---|---|
| 0.1s | `movement_random` (`src/main.rs:67`) |
| 0.5s | `status_display_system`; `thinking_system`; all nine `task_system_*` systems; `personalities`; `monster_generator`; `combat_system_melee`; `combat_system_ranged`; `movement_along_path` |
| 2.0s | `needs_status_system`; `seasons_system`; `spoilage_system` |
| 2.5s | `remotivate_system` |

`resource_changed` gates:

| System | Gated on |
|---|---|
| `text_system` | `SelectedObjectInformation` |
| `show_info_panel` | `InfoPanelInformation` |
| `update_game_ui` | `MenuState` |

`in_state(GameState::InGame)` gates the large majority of gameplay systems.
`in_state(GameState::MainMenu)` gates only `button_system`, which (per
above) never runs. `monster_generator` is the one timer-gated system with no
`in_state` gate at all, so it keeps spawning monsters regardless of
`GameState`. `death_system`, `attacked_entities_system`,
`temporary_visual_elements_system`, `movement_path_generating`,
`clear_unreachable_paths`, `update_paths_for_moving_targets`, and
`info_system` have no run condition beyond being registered in `Update` /
`PostUpdate`.

## See also

- [Components](components.md) for the component and enum vocabulary referenced above.
- [Resources](resources.md) for `MenuState`, `TileHash`, `SpriteSheet`, and the rest.
- [Gameplay systems](gameplay-systems.md) for what `ThinkingPlugin`, `TaskPlugin`, and `CombatPlugin` actually do frame to frame.
