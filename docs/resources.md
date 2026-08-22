# Resources

Every `#[derive(Resource)]` type in `src/resources.rs`, what inserts it,
and what reads/writes it afterward.

## TileHash

```
pub struct TileHash {
    pub hash: std::collections::HashMap<Position, TileType>,
}
```

`src/resources.rs:3-6`. The authoritative map-tile lookup: `Position -> TileType`.

- Inserted by `generate_map` (`src/initializations/map.rs:14-35`), a `Startup`
  system, right after it spawns all the tile entities.
- Also inserted (overwritten) by `_update_map_tiles`
  (`src/initializations/map.rs:36-46`), which rebuilds the hash from the
  `MapTile` query instead of generation state. This function is never
  registered as a system anywhere, so it never runs.
- Read by: `remove_bad_positions` (`src/main.rs:118-128`, despawns entities
  whose `Position` is missing from the hash or is a wall);
  `movement_path_generating` and `update_paths_for_moving_targets`
  (`src/movetoward_system.rs:56`, `248`, obstacle/wall lookups for
  pathfinding); `personalities` (`src/task_system/personality.rs:24`, passed
  down into `collect_obstacles` / `human::human`).

## SpriteSheet

```
pub struct SpriteSheet {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}
```

`src/resources.rs:9-13`. The one shared texture atlas handle pair. See
[Rendering](rendering.md#texture-atlas) for the atlas layout itself.

- Inserted by `load_sprites` (`src/initializations/load.rs:3-12`), a
  `PreStartup` system, from `assets/AllSprites.png`.
- Read by every system that spawns a sprite from the atlas: `generate_map`
  and `spawn_tile` (map tiles), `startup` (units, monster generator cave,
  starting plants/objects), `spawn_unit_from_template`
  (`src/unitgenerator_system.rs`), `monster_generator`, `combat_system_melee`
  (strike-effect sprite), and the chop/forage/plant task systems (logs,
  food, grown plants, buildings).

## Biome

```
pub struct Biome {
    pub name: String,
    pub plants: Vec<ItemType>,
    pub plant_scarcity: Vec<u8>,
    pub plant_overall_scarcity: i32,
    pub tiles: Vec<TileType>,
    pub objects: Vec<ItemType>,
    pub objects_scarcity: Vec<u8>,
    pub objects_overall_scarcity: i32,
}
```

`src/resources.rs:15-25`. Describes which tile types, plants, and decorative
objects a map generation pass draws from, and how densely.

- Inserted by `BiomePlugin` (`src/initializations/biome.rs:6-12`), calling
  `starting_biome()` (`src/initializations/biome.rs:14-27`), which hardcodes
  a single "Forest" biome. There is no code path that switches biomes.
- Read by `generate_map` (tile type selection, `src/initializations/map.rs:14-33`)
  and `startup` (plant/object placement and density,
  `src/initializations/startup.rs:19-124`).

Note `plant_scarcity` and `objects_scarcity` are populated but never read by
any system; only `plant_overall_scarcity` / `objects_overall_scarcity`
(used as a divisor for spawn counts) and the flat `plants` / `objects` lists
(indexed uniformly at random) actually affect generation.

## Dragging

```
pub struct Dragging {
    pub dragging: bool,
    pub start_position: Option<Position>,
    pub looking_for: SelectableType,
    pub zone_type: ZoneType,
    pub item_type: ItemType,
}
```

`src/resources.rs:27-46`. The state of the current mouse drag/selection tool:
whether a drag is in progress, where it started, and what kind of thing the
player is currently trying to select (set via the bottom menu bar).

- Inserted by `ClickPlugin` (`src/interface/click.rs:47`) with
  `Default::default()` (`looking_for: SelectableType::Foragable`,
  `zone_type: ZoneType::Farm`, `item_type: ItemType::WallWood`).
- Written by `mouse_click_input` (`dragging` / `start_position`, on mouse
  down/up, `src/interface/click.rs:52-85`), `game_ui_click`
  (`looking_for`/`zone_type`/`item_type`, from bottom-bar button presses,
  `src/interface/game_ui.rs:224-344`), and `icon_bar_click` (`looking_for`,
  from the icon bar, `src/interface/game_ui.rs:103-120`).
- Read by `mouse_drag_system` (`dragging`/`start_position`, to compute the
  highlight rectangle, `src/interface/click.rs:87-134`) and every
  `select_*` system in `src/selection_systems.rs` (`looking_for` decides
  which one, if any, acts on the current `SelectionEvent`).

## MyFont

```
pub struct MyFont(pub Handle<Font>);
```

`src/resources.rs:49-50`. The shared UI font handle.

- Inserted with a default (empty) `Handle<Font>` by `StartupPlugin`'s
  `build()` (`src/initializations/startup.rs:14`), which runs at app
  construction time, before any schedule executes.
- Overwritten with the real handle by `load_font`
  (`src/initializations/load.rs:14-19`, loads `fonts/Helvetica.ttf`), a
  `PreStartup` system. `PreStartup` is the first schedule to run, so no
  system ever observes the default empty handle; `load_font` replaces it
  before `Startup` or `Update` systems run.
- Read by every UI text spawner: `text_system`, `show_info_panel`
  (`text_line`/`info_panel_scene`), `open_main_menu`, and the
  `select_*`/`create_marker` functions in `src/selection_systems.rs`, and
  `start_game_ui` (`src/interface/game_ui.rs:150`).
- Not used by `names_system` (`src/names_system.rs:11`), which loads
  `fonts/FiraSans-Medium.ttf` directly from the asset server instead of
  going through `MyFont`.

## SelectedObjectInformation

```
#[derive(Resource, Default)]
pub struct SelectedObjectInformation {
    pub info: Vec<String>,
}
```

`src/resources.rs:52-55`. The hover-text lines for whatever tile is currently
under the mouse cursor.

- Inserted with `default()` in `src/main.rs:54`.
- Written by `mouse_move_system` (`src/interface/click.rs:136-177`), which
  only assigns through `ResMut` when the computed lines actually differ from
  the current value (to avoid tripping `resource_changed` every frame).
- Read (and its change detected) by `text_system`
  (`src/text_system.rs:3-14`), which is gated on
  `resource_changed::<SelectedObjectInformation>` (`src/main.rs:79-81`) and
  rebuilds the on-screen hover text scene whenever it changes.

## InfoPanelInformation

```
#[derive(Resource, Default)]
pub struct InfoPanelInformation {
    pub name: String,
    pub info: Vec<String>,
    pub needs: Vec<String>,
    pub attributes: Vec<String>,
    pub skills: Vec<String>,
}
```

`src/resources.rs:56-63`. The full info-panel contents for the last
left-clicked actor.

- Inserted with `default()` in `src/main.rs:55`.
- Written by `info_system` (`src/interface/info_panel.rs:79-111`), again
  only assigning through `ResMut` fields that actually changed. Only `name`
  and `info` are currently rendered by `show_info_panel`; `needs`,
  `attributes`, and `skills` are computed and stored but never read back out
  of the resource by any system (`info_panel_scene` only consumes `name` and
  `info`).
- Read by `show_info_panel` (`src/interface/info_panel.rs:21-36`), gated on
  `resource_changed::<InfoPanelInformation>` (`src/interface/info_panel.rs:9-13`).

## MenuState

```
pub struct MenuState {
    pub state: MenuStates,
}
```

`src/resources.rs:65-68`. Which page of the bottom button bar is showing
(`Home`, `Tasks`, `Farm`, `Build`, `Zone`).

- Inserted as `MenuStates::Home` in `src/main.rs:56-58`.
- Written by `game_ui_click` (`src/interface/game_ui.rs:224-344`) on
  bottom-bar button presses.
- Read by `start_game_ui` (initial button labels,
  `src/interface/game_ui.rs:148-191`) and `update_game_ui`
  (`src/interface/game_ui.rs:194-222`), the latter gated on
  `resource_changed::<MenuState>` (`src/interface/game_ui.rs:24`) so the bar
  relabels itself whenever `game_ui_click` changes it.

## See also

- [Architecture](architecture.md) for the plugin build order these `insert_resource` calls happen in.
- [Interface](interface.md) for the click/drag/menu systems that read and write `Dragging` and `MenuState`.
- [Rendering](rendering.md) for `SpriteSheet` and `MyFont` in the rendering pipeline.
