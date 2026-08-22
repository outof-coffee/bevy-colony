# Components

The component and enum vocabulary of the game, drawn from `src/components.rs`
and `src/objects.rs`, plus markers defined alongside the systems that use
them. One line per item: what carrying/holding it means for an entity.

All sprite-bearing enums (`TileType`, `ItemType`, `ActorType`, `StrikeType`)
follow the same convention: `sprite_row_and_col()` returns `(row, col)` into
a 64-column texture atlas, and `sprite_index()` computes `row * 64 + col`.
See [Rendering](rendering.md#texture-atlas) for the atlas setup itself.

## Actors and bodies

| Component | Defined at | Meaning |
|---|---|---|
| `Position { x, y, z }` | `src/components.rs:7-30` | Integer tile-grid coordinates plus a logical z (always `0` for every spawn site in the codebase). `to_transform()` / `to_transform_layer(layer)` convert to a pixel-space `Transform`; see [Rendering](rendering.md#z-layers). |
| `ActorType` (enum) | `src/components.rs:72-130` | Which sprite an actor uses (dwarf, elf, rat, spider, cyclops, ...). `sprite_row_and_col()` at `src/components.rs:99-125`. |
| `PhysicalBody` | `src/components.rs:416-471` | The stat block of a living entity: three optional `Need`s (food/entertainment/sleep), `crisis`, `danger`, `injured`, `afflictions`, `skillset`, `attributes`, and a rotating `index` used by `status_display_system`. Provides `info_panel_needs/attributes/skills()`. |
| `Attributeset` | `src/components.rs:258-280` | health/strength/dexterity/constitution/intelligence/wisdom/charisma. Default gives 100 health and 1 in every other stat. |
| `Skillset` / `Skill` | `src/components.rs:242-256`, `364-397` | Thirteen named skills, each an `experience`/`exp_lost` pair. `Skill::level()` derives a level from experience via two different curves (below/above 10000 xp). |
| `Affliction` / `AfflictionType` / `AfflictionLocation` | `src/components.rs:283-361` | A wound or condition (`affliction_type`) at a body location (`affliction_location`), with `duration`, `severity`, `worsening`. Populated at unit creation by `UnitTemplate::random_afflictions_humanoid()` ([Gameplay systems](gameplay-systems.md#unit-and-monster-generation)); nothing currently reads or updates `Affliction` after that. |
| `Danger` / `DangerType` | `src/components.rs:399-410` | Held on `PhysicalBody.danger`. `DangerType` is `Attacked`, `Fire`, `Freezing`, or `Overheating`; only `Attacked` is ever produced (by melee combat). |
| `Attacked { attacker }` | `src/components.rs:472-475` | One-frame marker inserted on the victim of a melee hit; consumed and removed by `attacked_entities_system`. |
| `Dying` | `src/components.rs:476-477` | Query marker for `death_system`. Never inserted anywhere; see [Known rough edges](gameplay-systems.md#known-rough-edges). |
| `HasName { name }` | `src/components.rs:209-212` | An entity has a display name. Set by `namegiving_system` or directly by a `UnitTemplate` component builder. |
| `HasNameShown` | `src/components.rs:217-218` | Marks that `names_system` has already spawned the floating name-tag child for this entity, so it doesn't spawn a second one. |
| `TextName` | `src/components.rs:220-221` | Marker on the `Text2d` child spawned by `names_system`; read back by `status_display_system` to write rotating status text into it. |
| `IsName` | `src/components.rs:214-215` | Inserted alongside the name-tag text (`src/names_system.rs:20`) but never queried anywhere. |
| `GiveMeAName` | `src/components.rs:599-600` | Request marker; `namegiving_system` replaces it with `HasName`. |
| `SizeXYZ { width, height, depth }` | `src/components.rs:776-804` | Bounding-box size. Constructors `cube()`, `flat()`, `flat_2()`. Inserted on map tiles and the monster-generator cave sprite; not read by any system. |
| `Player`, `Viewshed`, `Renderable` | `src/components.rs:696-707`, `687-691` | Defined but never inserted or queried anywhere in the codebase. |

## Needs and motivation

| Component | Defined at | Meaning |
|---|---|---|
| `Need { current, max, rate, low, normal, high }` | `src/components.rs:808-816` | One motivational meter (food, entertainment, or sleep). `rate` is the per-tick decay `needs_status_system` applies; `low` is the threshold `thinking_system` checks. |
| `Brain` | `src/components.rs:513-565` | The decision-making state of an actor: `motivation`, `task`, `order`, a `personality` trait list, and `last_considered_personality_trait` (round-robin cursor for `get_next_personality_trait()`). `remotivate()` clears motivation/task/order. |
| `Motivation` (enum) | `src/components.rs:658-661` | `Crisis, Rage, Order, Danger, Hunger, Thirst, Tired, Injured, Sick, Bored, Happy, Sad, Angry, Lonely, Love, Fear, Hate, Work, Personality, Meander, Idle`, sorted in priority order per the comment. Only `Crisis, Danger, Hunger, Injured, Tired, Bored, Order, Personality, Meander, Rage` are ever actually assigned by any system; see [Thinking and motivation](gameplay-systems.md#thinking-and-motivation). |
| `Order` (enum) | `src/components.rs:479-511` | `Eat, Hospital, Follow, Stay, Guard, Patrol, Wander, Work, Sleep, Drink, Play, Party, Socialize, Fight, Flee, Doctor, Forage, Plant, Harvest, Mine, Chop, Construct, Hunt, Milk, Cook, Fish, Craft, Clean, Haul, None`. `Brain.order` is read in several places but never written anywhere in the codebase, so it is always `None` at runtime; see [Known rough edges](gameplay-systems.md#known-rough-edges). |
| `PersonalityTrait` (enum) | `src/components.rs:568-577` | Two informal groups in one enum: traits for people (`Human`, `Friendly`, `Greedy`, ...) and traits for creatures (`Creature`, `Social`, `Vicious`, `Territorial`, `Docile`). Only `Human`, `Vicious`, `Territorial`, and `Creature` are read by any system (see `src/task_system/personality.rs:38-55`); the rest are stored but have no behavioral effect. |

## Tasks and work

| Component | Defined at | Meaning |
|---|---|---|
| `Task` (enum) | `src/components.rs:648-656` | `Crisis, Flee, Fight, Eat, Hospital, Sleep, Sleeping, Play, Order, Work, Personality, Meander, Idle, Doctor, Forage, Plant, Harvest, Mine, Chop, Construct, Hunt, Milk, Cook, Fish, Craft, Clean, Pickup, Carrying`, sorted in prioritization order per the comment. `is_zone_task()` (`src/components.rs:653-655`) is true for `Plant` and `Construct`. Of these, `Fight`, `Eat`, `Sleep`, `Sleeping`, `Play`, `Order`, `Work`, `Personality`, `Meander`, `Forage`, `Plant`, `Construct`, `Chop` are assigned by some system and have a matching task system. `Hospital` is assigned (`src/thinking_system.rs:197`) but no task system ever reads it. `Crisis` is never assigned to `brain.task` by any system (the `Motivation::Crisis` branch that would set it is a comment-only stub); see [Known rough edges](gameplay-systems.md#known-rough-edges). |
| `WorkTarget` | `src/components.rs:613-614` | Marks an entity (plant, object) as selected for work by the player; the `select_*` systems in `src/selection_systems.rs` add it. |
| `WorkMarker` | `src/components.rs:616-617` | Marks the floating "X" `Text2d` child spawned over a `WorkTarget`; `remove_x_markers` (`src/task_system.rs:74-84`) despawns it once the work completes. |
| `Targeting { target: Entity }` | `src/components.rs:738-741` | An actor's current target entity, set by the eat/forage/chop/plant/sleep/combat task systems. |
| `Pathing { path, destination, unreachable, moving_target }` | `src/components.rs:743-760` | A queued path (list of `Position`s to walk, popped from the back) toward `destination`. `unreachable` is set by `movement_path_generating` when A* finds no path; `moving_target` requests a repath in `PostUpdate`. See [Movement](gameplay-systems.md#movement). |
| `MoveTowardsTarget` | `src/components.rs:767-768` | Defined, exported via the prelude, never inserted or queried anywhere. |
| `MoveTowardsNearestAttackable` | `src/components.rs:770-771` | Query filter for `movement_toward_attackable` (`src/movetoward_system.rs:25-46`). Never inserted on any entity, so that system never matches anything. |
| `Attackable` | `src/components.rs:773-774` | Query filter for the same system; also never inserted anywhere. |
| `MoveRandom` | `src/components.rs:709-710` | Query filter for `movement_random` (`src/moverandom_system.rs`). Never inserted on any entity; see [Known rough edges](gameplay-systems.md#known-rough-edges). |
| `Carryable`, `Foragable`, `Choppable`, `Huntable`, `Mineable` | `src/components.rs:586-594` | Work-eligibility markers on plants/objects. `Carryable` and `Choppable`/`Foragable` are inserted by `ItemType::add_components()` and the seasons/startup spawn code respectively. `Huntable` and `Mineable` are wired into the menu, `Dragging`, and the `select_huntables`/`select_mineables` systems, but are never inserted on any entity; see [Known rough edges](gameplay-systems.md#known-rough-edges). |
| `ForageType` (enum) | `src/components.rs:663-666` | `Once` (the plant despawns after one harvest) or `Repeat` (it just loses `Foragable` and can regrow it). Returned by `ItemType::is_forageable()`. |
| `StrikeType` (enum) | `src/components.rs:56-70` | Currently only `Hit`; the melee-strike visual effect's sprite. |
| `TemporaryVisualElement { duration }` | `src/components.rs:762-765` | Self-despawning visual (the melee strike flash); ticked down by `temporary_visual_elements_system`. |
| `GeneratedBy { entity }` | `src/components.rs:734-737` | Marks a monster as spawned by a given `MonsterGenerator` entity, so the generator can tell whether its one live spawn is still around. |
| `MonsterGenerator { monsters: Vec<(UnitTemplate, u8)> }` | `src/components.rs:712-732` | A weighted table of `UnitTemplate`s; `pick()` rolls a weighted random choice. See [Unit and monster generation](gameplay-systems.md#unit-and-monster-generation). |
| `Nest { position }` | `src/components.rs:580-582` | An animal's home position, used by the `Territorial` personality to judge intrusions. Set by `nest_system` from `SetNest`. |
| `SetNest` | `src/components.rs:596-597` | Request marker consumed by `nest_system`, which turns it into `Nest { position: <current position> }`. |
| `Logs` | `src/components.rs:818-820` | Marker on log items dropped by chopping. Not otherwise queried. |
| `Plant { growth, plant_type }` | `src/components.rs:602-611` | A growable `Object`. `growth` is driven by `seasons_system`; `hover_note()` shows `growth` as a percentage. |

## World and tiles

| Component | Defined at | Meaning |
|---|---|---|
| `TileType` (enum) | `src/components.rs:132-173` | `Grass, Cave, Dirt, Gravel, Sand, Stone, Water, WallBrick, WallGame, WallMetal, WallStone, WallWood`. `is_wall()` (`src/components.rs:169-172`) marks the five `Wall*` variants as impassable for pathing. |
| `MapTile` | `src/components.rs:706-707` | Marks a spawned ground tile entity; used to distinguish tiles from everything else with a `Position` (e.g. in `remove_bad_positions`, `movement_path_generating`'s obstacle scan). |
| `Object { itemtype, remaining_resources, under_construction }` | `src/objects.rs:4-18` | The general "world item" component: trees, statues, walls, food, buildings. `remaining_resources` is populated but never drained by any system. |
| `ItemType` (enum) | `src/objects.rs:94-171` | The catalog of spawnable item/plant/statue/wall types. Per-variant behavior methods: `growth_speed()`, `is_forageable()`, `is_choppable()`, `nutrition()`, `spoilage_rate()`, `carryable()`, `passable()`, `construction_needs()`, `potential_replacements()`. `add_components()` (`src/objects.rs:319-326`) inserts `Carryable` if `carryable()` is true. |
| `ItemReplacements { replacements }` | `src/objects.rs:20-23` | Defined, exported, never inserted or read anywhere. |
| `NearestEntity { entity, position, distance }` | `src/components.rs:635-639` | Not a component (no derive) - a plain struct used as a scratch value inside forage/plant task-finding loops. |

## Zones

| Component | Defined at | Meaning |
|---|---|---|
| `Zone { zone_type, item_type }` | `src/components.rs:620-633` | Inserted on a `MapTile` entity to mark it as zoned (farm plot, construction site, storage, ...). `item_type` is what to plant/build there. |
| `ZoneMarker` | `src/components.rs:616-617` (see also `620`) | Marks the translucent overlay sprite child spawned over a zoned tile; despawned by `select_unzoning`. |
| `ZoneType` (enum) | `src/components.rs:642-644` | `Farm, Pasture, Storage, Fishing, Hospital, Party, Meeting, Construction, Avoid`. Only `Farm`, `Construction`, `Storage`, and `Avoid` are read by any system; `Avoid` zones are added to the pathing obstacle set (`src/movetoward_system.rs:72-76`, `297-301`). `Pasture`, `Fishing`, `Hospital`, `Party`, `Meeting` are declared but never produced by the UI or read by any system. |

## Selection and UI markers

| Component | Defined at | Meaning |
|---|---|---|
| `Highlighted` | `src/components.rs:226-228` | An entity inside the current drag-select rectangle; added/removed every frame by `mouse_drag_system`. |
| `HighlightBox` | `src/components.rs:223-224` | Marks the translucent child sprite drawn over a `Highlighted` entity. |
| `ClickedOn` | `src/components.rs:230-231` | The single entity last left-clicked; set by `object_finder_system`, read by `info_system` to populate the info panel. |
| `InGameButton` | `src/components.rs:233-234` | Marks the bottom button-bar buttons so `update_game_ui` can find them by `ButtonSlot`. |
| `SelectableType` (enum) | `src/components.rs:668-681` | What `Dragging.looking_for` is currently set to: `Carryable, Choppable, Constructable, Foragable, Harvestable, Huntable, Mineable, Nothing, Unselecting, Unzoning, Zoning`. `Constructable` and `Harvestable` are declared but never produced by the UI or matched by any `select_*` system. |
| `PauseOverlay` | `src/components.rs:175-176` | Marks the translucent overlay spawned by `on_pause` and despawned by `on_unpause`. |
| `MainMenuOverlay` | `src/components.rs:178-179` | Marks the main-menu screen spawned by `open_main_menu` / despawned by `close_main_menu`. Dead in practice since `GameState::MainMenu` is unreachable (see [Architecture](architecture.md#state-machines)). |
| `InfoPanel` (trait) | `src/components.rs:412-414` | `fn info_panel(&self) -> Vec<String>`. Implemented by `Brain` (`src/components.rs:554-565`). |
| `HoverNote` (trait) | `src/components.rs:181-183` | `fn hover_note(&self) -> String`. Implemented by `Food` and `Plant`, read by `mouse_move_system` to build hover text. |

## See also

- [Architecture](architecture.md) for how `GameState` and `MenuStates` drive scheduling.
- [Resources](resources.md) for the resources these components are read/written alongside.
- [Gameplay systems](gameplay-systems.md) for the motivation -> task -> target -> path -> work flow.
- [Interface](interface.md) for how selection and UI markers get attached.
- [Rendering](rendering.md) for the sprite-index / z-layer conventions.
