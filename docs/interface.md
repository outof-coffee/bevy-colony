# Interface

Input handling and UI: the click path, drag selection, the info panel and
hover text, the bottom button bar and icon bar, keyboard/scroll input, and
pause.

## Coordinate spaces

Three distinct coordinate spaces show up across `src/interface/`:

1. **Window/cursor space.** `Window::cursor_position()` returns pixels with
   the origin at the window's top-left, y increasing downward. Everywhere
   this code wants "distance from the bottom of the screen" it inverts this
   manually: `let y = window.height() - wc.y;` (`src/interface/click.rs:66`,
   `src/interface/game_ui.rs:234`).
2. **World space.** Bevy world units, where one tile is `TILE_SIZE = 32.0`
   (`src/constants.rs:9`) units, and `Position { x, y, z }` is that world
   position divided by `TILE_SIZE` and truncated to an integer tile
   coordinate.
3. **Bevy UI space.** The `Node`/`Val::Px` layout space used by the info
   panel, hover text, icon bar, and button bar - screen-anchored, not
   affected by the camera at all.

`mouse_to_position` (`src/interface/click.rs:204-240`) converts window space
to a tile `Position`:

1. Flip the window-space y: `screen_pos.y = window_height - wc.y`.
2. Normalize to NDC: `ndc = (screen_pos / window_size) * 2 - 1` (range
   `[-1, 1]` on both axes).
3. Build `ndc_to_world = camera_transform.to_matrix() *
   camera.clip_from_view().inverse()` and project the NDC point through it
   to get a world-space `Vec3`, then truncate to `Vec2`.
4. Add `TILE_SIZE / 2.0` to both axes (centers the pick on a tile rather than
   its corner).
5. Divide by `TILE_SIZE` and cast to `i32` for the final `Position { x, y, z: 0 }`.

This function is the only bridge from window space to world space; every
system below that needs "which tile is under the cursor" goes through it.

## The click path

`ClickPlugin` (`src/interface/click.rs:5-50`). Four systems, all gated on
`GameState::InGame`:

- **`mouse_click_input`** (`src/interface/click.rs:52-85`). On left mouse
  down: if the cursor's window-space y (from the bottom) is under `164.0`
  pixels, the click is inside the bottom UI strip (icon bar + button bar)
  and is ignored for world purposes. Otherwise it converts the cursor to a
  `Position` via `mouse_to_position`, fires `ObjectFinderEvent { position }`,
  and starts a drag (`Dragging.dragging = true`,
  `Dragging.start_position = Some(position)`). On left mouse up: stops the
  drag and fires `SelectionEvent`.
- **`mouse_drag_system`** (`src/interface/click.rs:87-134`). Runs every
  frame but no-ops immediately unless `Dragging.dragging` is true. While
  dragging, it recomputes the current cursor tile every frame and, for every
  entity with a `Position`, marks it `Highlighted` (spawning a translucent
  `HighlightBox` child sprite) if it falls inside the rectangle between
  `start_position` and the current position, or un-marks it (despawning the
  box) otherwise.
- **`object_finder_system`** (`src/interface/click.rs:179-197`). Reads
  `ObjectFinderEvent`. For each event, it walks every entity that has a
  `Brain`: any entity that already has `ClickedOn` has it removed (and is
  skipped for the rest of that iteration); an entity without `ClickedOn`
  whose `Position` matches the click, and that has a `PhysicalBody`, gets
  `ClickedOn` inserted. Net effect: clicking a different selectable actor
  reassigns the single `ClickedOn`; clicking the currently-selected actor a
  second time clears it (deselects) without reselecting it in the same pass.
- **`mouse_move_system`** (`src/interface/click.rs:136-177`). Runs every
  frame, independent of any event. Converts the current cursor position to a
  tile and, for every entity sitting exactly on that tile, appends its
  `Food.hover_note()`, `Plant.hover_note()`, and/or `Brain` task/motivation
  text into a local buffer, then writes that buffer into
  `SelectedObjectInformation.info` only if it actually changed (see
  [Resources](resources.md#selectedobjectinformation)).

## Selection

`SelectionPlugin` (`src/selection_systems.rs:4-39`). All nine `select_*`
systems share the same shape: bail out immediately if there's no pending
`SelectionEvent`, or if `Dragging.looking_for` doesn't match what they
handle; otherwise, for every currently `Highlighted` entity that qualifies
(has the right marker component, e.g. `Foragable`/`Choppable`/`Huntable`/
`Mineable`/carryable `Object`), insert `WorkTarget` and spawn a `WorkMarker`
"X" label child (`create_marker`, `src/selection_systems.rs:250-263`); then
call `unhighlight` (`src/selection_systems.rs:186-197`) to clear every
`Highlighted` entity and despawn its `HighlightBox`, regardless of whether
anything actually matched.

`select_zoning` (`src/selection_systems.rs:151-184`) is the odd one out: it
targets `MapTile` entities instead of work-eligible objects, skips tiles
that already have a `Zone`, and inserts `Zone { zone_type, item_type }`
(read from `Dragging`) plus a `ZoneMarker` overlay child.

`select_unselecting` and `select_unzoning` are the inverse operations:
remove `WorkTarget`+despawn `WorkMarker` children, or remove `Zone`+despawn
`ZoneMarker` children, from every currently `Highlighted` entity.
`select_nothing` just clears the highlight with no other effect.

See [Components: selection and UI markers](components.md#selection-and-ui-markers)
for what each marker means, and
[Known rough edges](gameplay-systems.md#known-rough-edges) for the two
`select_*` handlers (`select_huntables`, `select_mineables`) whose target
component is never actually spawned on anything.

## Info panel and hover text

Both `src/interface/info_panel.rs` and `src/text_system.rs` build their UI
the same way: rebuild-from-scratch. `show_info_panel`
(`src/interface/info_panel.rs:21-36`) and `text_system`
(`src/text_system.rs:3-14`) each despawn their single root entity
(`InfoPanelRoot` / `ObjectTextRoot`, found by query) if it exists, then
`commands.spawn_scene(...)` a freshly built scene from the current resource
contents. Both are gated on `resource_changed` for the resource they render
(`InfoPanelInformation` / `SelectedObjectInformation`;
see [Resources](resources.md)), so they only rebuild when the content
actually changed.

The shared building block is `text_line`
(`src/text_system.rs:23-35`, re-exported and called from
`src/interface/info_panel.rs:41-52` as `info_line`): one absolutely
positioned `Text` node. The caller supplies the whole `Node` because the two
users anchor from opposite edges - `info_panel_scene`
(`src/interface/info_panel.rs:56-77`) measures `top` down from the top of
the screen (header at `top: 15px`, each line 20px apart starting at
`top: 45px`); `object_text_scene` (`src/text_system.rs:40-71`) measures
`bottom` up from the bottom of the screen (lines starting at `bottom: 45px`,
20px apart). Both root containers are full width / zero height so their
absolutely-positioned children size to content without wrapping and without
the (empty) container itself intercepting clicks meant for the button bar
below it.

`info_system` (`src/interface/info_panel.rs:79-111`) is the producer for
`InfoPanelInformation`: it reads the single `ClickedOn` entity (or, if more
than one somehow exists, the last one in query order - see
[the click path](#the-click-path)) and writes its position, needs,
brain state, attributes, and skills into the resource, only touching fields
that actually changed. It also enforces single-selection by stripping
`ClickedOn` from every entity except the last one in its own query
iteration, as a second layer on top of `object_finder_system`'s own
single-selection logic.

## Bottom button bar and icon bar

Two independent, differently-implemented UI strips live at the bottom of
the screen, both owned by `GameUiPlugin` (`src/interface/game_ui.rs:4-39`).

**Icon bar.** `initialize_game_ui` (`Startup`,
`src/interface/game_ui.rs:41-76`) spawns a 32px-tall full-width row anchored
to the bottom of the screen, containing one real Bevy UI `Button` per entry
in `ICON_ACTIONS` (`src/interface/game_ui.rs:85-93`; the art files are
`assets/i-0.png` through `i-6.png`, at `left: 32px * index`). Each button
carries `IconSlot(index)`. `icon_bar_click`
(`src/interface/game_ui.rs:103-120`) uses the standard Bevy `Interaction`
component to retint the icon (`ICON_NORMAL`/`ICON_HOVERED`/`ICON_PRESSED`)
and, on press, sets `Dragging.looking_for` to that slot's
`ICON_ACTIONS` entry, if any (slots `0` and `6` - question mark and save
disk - are drawn but have no action).

**Button bar.** `start_game_ui` (`OnEnter(GameState::InGame)`,
`src/interface/game_ui.rs:148-191`) spawns exactly `BUTTON_SLOTS = 7`
button entities once (guarded by checking for any existing `InGameButton`)
at fixed positions `left: 100px + 100px * slot`, `bottom: 30px`, each
`84x64px`, and never despawns them; only their label text and `Visibility`
change afterward. `update_game_ui`
(`resource_changed::<MenuState>`, `src/interface/game_ui.rs:194-222`)
relabels each slot from `MENU_LABELS[MenuStates::to_index()]`
(`src/interface/game_ui.rs:130-136`) and hides slots past the end of the
current menu's label list.

Unlike the icon bar, **`game_ui_click`**
(`src/interface/game_ui.rs:224-344`) does not use `Interaction` at all: on
left mouse down it manually re-derives which button was hit from raw cursor
coordinates - `y = window.height() - wc.y` in `(30.0, 92.0)`, then
`button_index = (cursor.x as i32 - 100) / 100` - duplicating the geometry
`start_game_ui` used to lay the buttons out, rather than reading it back
from the `ButtonSlot`/`Interaction` components already on the entities.
Depending on `MenuState.state` and `button_index`, it sets `MenuState.state`
(navigating menus) and/or `Dragging.looking_for` /
`Dragging.zone_type` / `Dragging.item_type` (selecting a tool). Mutating
`MenuState` here is what trips `update_game_ui`'s `resource_changed` gate.

## Keyboard and scroll input

`keyboard_input` (`src/interface/input.rs:4-42`, registered directly in
`src/main.rs:86`, no plugin wrapper):

- `Space` (`just_pressed`) toggles `GameState` between `InGame` and `Paused`
  via `NextState`.
- Arrow keys / WASD (`any_pressed`, so it repeats every frame the key is
  held) pan the camera by a fixed 16 world units per frame, with no
  delta-time scaling - pan speed is tied to frame rate. A bounds check that
  would clamp the camera to the map area is computed but its body is
  commented out (`src/interface/input.rs:37-39`), so the pan is currently
  unbounded; see [Known rough edges](gameplay-systems.md#known-rough-edges).

`scrollwheel_input` (`src/interface/input.rs:44-78`, also registered
directly in `src/main.rs:87`) reads `MouseWheel` events and adjusts the
camera's `OrthographicProjection.scale` by `+-0.1` per scroll tick, clamped
to `[0.5, 1.5]`.

## Pause

`on_pause` / `on_unpause` (`src/interface/pause.rs`) are the
`OnEnter(GameState::Paused)` / `OnExit(GameState::Paused)` systems
registered directly in `src/main.rs:91-98` (no plugin wrapper). `on_pause`
spawns a full-screen translucent `PauseOverlay` node; `on_unpause` despawns
every `PauseOverlay` entity. Nothing else reacts to `GameState::Paused`
directly - gameplay systems keep running unless they're individually gated
on `in_state(GameState::InGame)` (most are; see
[Architecture: run conditions](architecture.md#run-conditions)).

## See also

- [Architecture](architecture.md) for the state machine `keyboard_input`/`button_system` drive.
- [Components](components.md#selection-and-ui-markers) for the marker components used throughout this file.
- [Resources](resources.md) for `Dragging`, `MenuState`, `SelectedObjectInformation`, `InfoPanelInformation`.
- [Rendering](rendering.md) for the UI text stack (`text_line`, `bsn!` scenes) referenced above.
