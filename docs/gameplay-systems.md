# Gameplay systems

The simulation: how an actor decides what to do, does it, and what happens
when things fight, grow, spoil, or get born.

## The overall flow

An actor (any entity with `Brain` + `PhysicalBody`) goes through the same
loop every tick:

1. **`thinking_system`** (every 0.5s) looks at `Brain.motivation`. If it's
   `None`, it picks one, in priority order: crisis, danger, hunger, injury,
   tiredness, boredom, an outstanding `Order`, or falls through to
   `Personality`. It then maps that `Motivation` straight to a `Task`
   (`Hunger` -> `Task::Eat`, `Tired` -> `Task::Sleep`, etc.) and writes it
   into `Brain.task`.
2. One of the `task_system_*` systems in `src/task_system/` (also every
   0.5s) matches on `Brain.task`. If the actor has no `Targeting` yet, it
   scans the relevant entity query (food, foragable plants, choppable trees,
   zones, ...), skips anything already targeted by someone else, and picks
   the nearest free one. It inserts `Targeting { target }` and a `Pathing`
   toward that target's `Position`.
3. **`movement_path_generating`** (`MovementPlugin`, every `Update`) sees the
   new `Pathing` with an empty `path` and runs A* (`generate_path`,
   `src/movetoward_system.rs:156-232`) from the actor's position to
   `Pathing.destination`, filling `Pathing.path`. If no path exists,
   `Pathing.unreachable` is set and `clear_unreachable_paths` drops the
   `Pathing` component next frame.
4. **`movement_along_path`** (every 0.5s) pops one `Position` off the back
   of `Pathing.path` per tick and moves the actor there, removing `Pathing`
   once the path is empty.
5. Once the actor is back in its task system's query with no `Pathing` and
   within one tile of its `Targeting.target`, the task system does the work
   directly (eat the food, chop the tree, forage the plant, plant/build on
   the zone) instead of moving, then clears `Targeting` and either
   re-motivates (`Brain::remotivate()`, clearing motivation/task/order) or
   chains into a follow-up task (e.g. foraging while hungry chains into
   `Task::Eat`).
6. **`remotivate_system`** (every 2.5s) force-clears `Work`, `Play`, and
   `Meander` tasks back to `None` so idle actors periodically re-roll what
   to do next via `thinking_system`.

## Thinking and motivation

`src/thinking_system.rs`. `thinking_system` (`src/thinking_system.rs:25-215`)
first runs a preemption check, every tick, before looking at whether the
actor already has a task: if `physical_body.crisis` is `Some` and the
current motivation isn't already `Crisis`, it calls `Brain::remotivate()`
(full reset, including `order`); if `physical_body.danger` is `Some` and the
current motivation isn't already `Danger`, it force-clears `task` and
`motivation` (`src/thinking_system.rs:49-61`). This is what lets a fresh
`physical_body.danger` (set by melee combat, see [Combat](#combat))
interrupt whatever task an actor was already doing.

Only once that preemption is done, and only if the actor now has no `task`,
does the actual priority chain run - each step below only if nothing higher
already set `brain.motivation`:

1. Crisis (`physical_body.crisis.is_some()`) - see
   [Known rough edges](#known-rough-edges); this is never true in practice.
2. Danger (`physical_body.danger.is_some()`) - `Motivation::Order` if an
   `Order` is also set, else `Motivation::Danger`.
3. Hunger - `needs_food.current < needs_food.low`.
4. Injury - `physical_body.injured`.
5. Tiredness - `needs_sleep.current < needs_sleep.low`.
6. Boredom - `needs_entertainment.current < needs_entertainment.low`.
7. Any outstanding `Order` - `Motivation::Order`.
8. Otherwise `Motivation::Personality` (`src/thinking_system.rs:146-158`);
   the `Motivation::Work` branch that would otherwise apply here is
   commented out (`src/thinking_system.rs:150-155`).
9. Final fallback: `Motivation::Meander` if nothing else was ever set.

The motivation -> task mapping is a flat `if`/`else if` chain
(`src/thinking_system.rs:166-209`). See
[Components: needs and motivation](components.md#needs-and-motivation) for
the full `Motivation`/`Task` enums and which variants this chain can
actually produce.

`remotivate_system` (`src/thinking_system.rs:216-229`) only resets tasks that
are `Work`, `Play`, or `Meander`; every other task (including the dead-end
ones described below) is left alone once assigned.

## The task system

`TaskPlugin` (`src/task_system.rs:14-62`) wires up one system per task
family, all on the same 0.5s cadence, gated on `GameState::InGame`:

| Task(s) | Module | System | What it does |
|---|---|---|---|
| `Eat` | `src/task_system/eat.rs` | `task_system_eat` | Finds the nearest untargeted `Food`; eats it (refills `needs_food`) once adjacent, else paths toward it. Falls back to `Task::Forage` if no food exists and the actor is hungry. |
| `Sleep` / `Sleeping` | `src/task_system/sleep.rs` | `task_system_sleep`, `task_system_sleeping` | Looks for the nearest `Bed` to path to; since no entity ever carries `Bed` (see [Known rough edges](#known-rough-edges)), `found_bed` is always false and every actor falls straight into `Sleeping` in place. `task_system_sleeping` then just raises `needs_sleep.current` by 10/tick until full. |
| `Play` | `src/task_system/play.rs` | `task_system_playing` | Raises `needs_entertainment.current` by 10/tick until full, then clears motivation/task. (A commented-out `task_system_play` that would path to a `Bed` also exists but is dead code, `src/task_system/play.rs:3-12`.) |
| `Meander` | `src/task_system/meander.rs` | `task_system_meander` | Steps one tile in a random cardinal direction if that tile exists and isn't a wall. Does not use `Pathing`; moves the `Position`/`Transform` directly. |
| `Work` | `src/task_system/work.rs` | `task_system_work` | Randomly re-rolls `brain.task` to `Forage`, `Chop`, `Plant`, or `Meander`. Unreachable in practice: nothing ever sets `Motivation::Work` (see [Known rough edges](#known-rough-edges)). |
| `Forage` | `src/task_system/forage.rs` | `task_system_forage` | Finds the nearest `Foragable` plant that is either a `WorkTarget` or (if the actor is hungry) any `Foragable`; harvests it once adjacent, spawning two `Food` entities near it and either despawning the plant (`ForageType::Once`) or just removing `Foragable` (`ForageType::Repeat`). |
| `Chop` | `src/task_system/chop.rs` | `task_system_chop` | Finds the nearest `Choppable` plant marked `WorkTarget`; chops it once adjacent, spawning two `Logs` entities and despawning the plant. |
| `Plant` / `Construct` (`Task::is_zone_task()`) | `src/task_system/plant.rs` | `task_system_zone` | Finds the nearest matching `Zone` (`Farm` for `Plant`, `Construction` for `Construct`) that isn't blocked by an obstacle; on arrival spawns a new `Plant`+`Object` (farm) or `Object` (construction, despawning the zone tile's zone marker entity) at that position. Also checks `ZoneType::Storage` against `Task::Carrying`, but nothing ever assigns `Task::Carrying` (see [Known rough edges](#known-rough-edges)). |

Two shared helpers in `src/task_system.rs` are used by several of the
modules above: `set_already_targetted` (collects every `Targeting.target`
currently claimed, so two actors don't converge on the same tree) and
`remove_x_markers` (despawns the `WorkMarker` "X" label once its target is
consumed).

## Personalities

`PersonalityPlugin` (`src/task_system/personality.rs:9-19`), added by
`TaskPlugin`. `personalities` (`src/task_system/personality.rs:21-56`) runs
for every actor whose `Brain.task == Some(Task::Personality)`. It calls
`Brain::get_next_personality_trait()` (round-robins through the actor's
`personality` list) and dispatches on the result:

| Trait | Handler | Behavior |
|---|---|---|
| `PersonalityTrait::Vicious` | `src/task_system/personality/vicious.rs` | Unconditionally sets `Motivation::Rage` / `Task::Fight`, regardless of whether anything is nearby to fight. |
| `PersonalityTrait::Territorial` | `src/task_system/personality/territorial.rs` | Scans other actors within distance 10 of `Nest.position`; if any exist, sets `physical_body.danger` and calls `remotivate()`. Then, unconditionally and regardless of the scan result, overwrites `motivation`/`task` to `Meander`/`None` anyway - see [Known rough edges](#known-rough-edges). |
| `PersonalityTrait::Human` | `src/task_system/personality/human.rs` | Scans all objects/zones within distance 50 for something reachable to do (chop a `WorkTarget` tree, forage a `WorkTarget` plant, work an under-construction `Object`, plant an empty `Farm` zone, or build a `Construction` zone); sets the first reachable match as the new task. Falls back to `Meander` if nothing qualifies. |
| Anything else (including no trait, or a trait not listed above) | `src/task_system/personality/nopersonality.rs` | Unconditionally sets `Motivation::Meander` / `Task::None`. |

Only `Human`, `Vicious`, `Territorial`, and the catch-all matter here; every
other `PersonalityTrait` variant (`Adventurous`, `Friendly`, `Greedy`, ...)
is stored on `Brain.personality` but has no effect on this dispatch.

## Needs

`NeedsPlugin` (`src/needs.rs:4-16`). `needs_status_system`
(`src/needs.rs:18-41`) runs every 2s and decrements `current` on each of
`needs_food`, `needs_entertainment`, `needs_sleep` by that `Need`'s `rate`,
clamped at 0. This is the only system that drains needs; `task_system_playing`
and `task_system_sleeping` are the only systems that refill them (there is
no system that refills `needs_food` outside of `task_system_eat`'s direct
"eat now" branch). `FoodNotifEvent` (`src/needs.rs:43-44`) is registered
with `add_message` in `src/main.rs:90` but never written or read anywhere.

## Combat

`CombatPlugin` (`src/combat_system.rs:7-59`).

- **Melee** (`src/combat_system/melee.rs`). `combat_system_melee`
  (every 0.5s) drives any actor with `Task::Fight`: if it already has a
  `Targeting`, it either strikes (spawns a one-shot `TemporaryVisualElement`
  strike sprite and inserts `Attacked { attacker }` on the target) when
  adjacent, or paths/re-paths toward the target otherwise. If it has no
  `Targeting`, it first checks whether `physical_body.danger` names an
  attacker to retaliate against, and otherwise just targets the nearest
  other entity with a `Brain` (there is no friend/foe distinction; any two
  `Brain`-bearing entities can end up targeting each other, including
  peaceful humans, if something puts them into `Task::Fight`).
  `attacked_entities_system` consumes each `Attacked` marker once per frame
  and calls `do_melee_damage` (`src/combat_system/melee.rs:99-129`), which
  computes `1 + max(0, min(20, attacker.strength - defender.constitution)) +
  max(0, min(20, attacker.brawling_level))` damage, subtracts it from
  `defender.attributes.health`, despawns the defender immediately if health
  drops to 0 or below, and sets `defender.danger` to `Attacked` (so the
  defender's own `thinking_system` pass can retaliate).
  `temporary_visual_elements_system` ticks `TemporaryVisualElement.duration`
  down by `Time::delta_secs()` and despawns it at zero.
- **Ranged** (`src/combat_system/ranged.rs`). `combat_system_ranged` is
  registered on the same 0.5s cadence but its body is entirely commented
  out; it does nothing.
- **Death** (`src/combat_system/death.rs`). `death_system` runs every
  `Update` frame with no gate at all, and despawns any entity matching
  `Query<..., With<Dying>>`. No system ever inserts `Dying`, so this query
  never matches; actual death currently happens directly inside
  `do_melee_damage`'s health check, not through this system.

## Movement

`MovementPlugin` (`src/movetoward_system.rs:5-23`) provides the general
`Pathing`-based movement described in [The overall flow](#the-overall-flow):
`movement_path_generating` (fills empty paths via A*), `clear_unreachable_paths`
(drops `Pathing` that A* couldn't solve), `movement_along_path` (steps along
the path every 0.5s), and `update_paths_for_moving_targets`
(`PostUpdate`, repaths when `Pathing.moving_target` is set, e.g. by melee
combat chasing a moving target).

`generate_path` (`src/movetoward_system.rs:156-232`) is a from-scratch A*
over the four cardinal neighbors, blocked by wall tiles, impassable
`Object`s, and `ZoneType::Avoid` zones (`collect_obstacles`,
`src/movetoward_system.rs:282-308`). A dead, fully commented-out first draft
of the same algorithm is left inline inside `movement_path_generating`
itself (`src/movetoward_system.rs:88-149`).

`movement_toward_attackable` (`src/movetoward_system.rs:25-46`, registered
directly in `src/main.rs:85`, not part of `MovementPlugin`) would path any
`MoveTowardsNearestAttackable` entity toward the nearest `Attackable`
entity, but neither component is ever inserted on anything, so it never
matches.

`moverandom_system.rs`'s `movement_random` (registered in `src/main.rs:64-69`
on a 0.1s timer) steps any `MoveRandom`-tagged entity one random tile if
that tile isn't a wall, entirely independent of `Pathing`/`Brain`. No entity
is ever spawned with `MoveRandom`, so it never matches anything; the actual
random-wander behavior players see comes from `Task::Meander`
(`task_system_meander`) instead.

## Seasons

`SeasonsPlugin` (`src/seasons.rs:4-17`). Despite the name, `seasons_system`
(`src/seasons.rs:19-50`, every 2s) is entirely about individual `Plant`
growth, not a global season/weather cycle - there is no such cycle anywhere
in the codebase. Each `Plant` below `growth < 1.0` gets a random growth
increment (either `3x` or `1x` `ItemType::growth_speed()`, or none); at
`growth >= 0.5` it gains `Foragable`/`Choppable` if the underlying
`ItemType` supports it. Once `growth >= 1.0` it keeps drifting up by 0.01/tick
and, past `1.01`, has a 2% chance per tick to reset `growth` back to `0.01`
(the despawn line that would actually kill the plant is commented out,
`src/seasons.rs:44`, so a "dying" plant currently just regrows from scratch
instead of disappearing).

## Spoilage

`SpoilagePlugin` (`src/spoilage_system.rs:4-17`). `spoilage_system`
(`src/spoilage_system.rs:19-30`, every 2s) decrements every `Food.spoilage`
by its `spoilage_rate` and despawns the entity once `spoilage < 0.0`. The
"alert the player" TODO at `src/spoilage_system.rs:26` is not implemented.

## Nests

`nest_system` (`src/nest.rs:3-9`, registered directly in `src/main.rs:88`,
no plugin wrapper) turns a `SetNest` marker into `Nest { position: <current
position> }`. `SetNest` is inserted by the `rat()` and `spider()`
`UnitTemplate` component builders (`src/unitgenerator_system.rs:162`, `180`).
`Nest` is then read by the `Territorial` personality handler (above) to
judge whether another entity is intruding.

## Unit and monster generation

`src/unitgenerator_system.rs` defines `UnitTemplate`, a data bundle (actor
sprite, need curves, personality, skillset, attributes, afflictions, and a
list of `component_builders` closures) plus `spawn_unit_from_template`
(`src/unitgenerator_system.rs:12-46`), which spawns the sprite, `Position`,
`PhysicalBody`, and `Brain`, then runs each `component_builders` closure to
attach template-specific extras (`GiveMeAName`, a fixed `HasName`,
`SetNest`, ...). Templates provided: `human`, `elf`, `dwarf` (near-identical
humanoid stat blocks, `PersonalityTrait::Human`), `rat`, `spider`
(`Creature` + `Territorial`, nest-forming), `crab` (`Creature`, no nest,
random flavor name), `cyclops` (`Creature` + `Vicious`).
`UnitTemplate::random_afflictions_humanoid()` and
`random_skillset_humanoid()` (`src/unitgenerator_system.rs:222-333`) roll
random starting afflictions/skills for humanoids. `UnitGeneratorPlugin`
(`src/unitgenerator_system.rs:4-9`) has an empty `build()` and is never
added to the `App`.

`MonsterGeneratorPlugin` (`src/monstergenerator_system.rs:4-12`) runs
`monster_generator` every 0.5s (no `GameState` gate - see
[Architecture](architecture.md#run-conditions)). For each `MonsterGenerator`
entity (the cave spawned in `startup`, `src/initializations/startup.rs:45-55`,
configured with a rat/spider/cyclops weight table), it picks a random
adjacent non-wall tile and, if that tile is free and this generator hasn't
already produced a still-alive monster (tracked via `GeneratedBy`), spawns
one from `MonsterGenerator::pick()` (`src/components.rs:716-731`, a weighted
random choice). See [Known rough edges](#known-rough-edges) for a loop-control
bug in this function.

## Known rough edges

Observed while reading the source; listed factually, without guessing at
intent.

**Files that do not compile / are not part of the build.**

- `src/interface/main_menu_plugin.rs` and `src/music_system.rs` are not
  declared in any `mod` tree (`src/interface.rs`, `src/main.rs`), so they
  are not compiled at all. Both use APIs from a pre-0.6-era bevy: `AppBuilder`,
  `CoreStage`, `add_system_set_to_stage`, `.system()`, `spawn_bundle`,
  `SystemSet::new().with_run_criteria(state(...))`, `Text::with_section`,
  `TextAlignment { vertical, horizontal }` (`main_menu_plugin.rs`), and
  `Res<GameState>` with a `.current()` method plus a `GameState::Game`
  variant that doesn't exist in the current `GameState` enum, and an
  undefined `Music` type (`music_system.rs`). Neither matches the bevy 0.19
  API used by the rest of the crate (`Cargo.toml:10`).

**`GameState::MainMenu` is unreachable.** `GameState` defaults to `InGame`
(`src/components.rs:32-38`, `#[default]` on `InGame`). The only two writers
of `NextState<GameState>` in the whole codebase are `keyboard_input`
(`src/interface/input.rs:9-19`, toggles `InGame`/`Paused` on Space) and
`button_system` (`src/button_system.rs:35-46`, always sets `InGame`).
Nothing ever requests `GameState::MainMenu`, so `MainMenusPlugin`'s
`open_main_menu`/`close_main_menu` and `ButtonPlugin`'s
`in_state(GameState::MainMenu)` gate never run.

**Components defined but never inserted anywhere**, so any system that
queries for them never matches: `Dying` (`src/components.rs:476-477`,
intended to drive `death_system`), `Bed` (`src/components.rs:694`, intended
target of `task_system_sleep`), `MoveRandom` (`src/components.rs:709-710`,
intended target of `movement_random`), `MoveTowardsNearestAttackable` and
`Attackable` (`src/components.rs:770-774`, intended targets of
`movement_toward_attackable`), `MoveTowardsTarget`
(`src/components.rs:767-768`, not even queried anywhere), `Huntable` and
`Mineable` (`src/components.rs:592-594`, wired into the Tasks menu and
`select_huntables`/`select_mineables` but nothing ever carries either),
`Player`, `Viewshed`, `Renderable` (`src/components.rs:696-707`, `687-691`),
`ItemReplacements` (`src/objects.rs:20-23`).

**Systems registered but effectively empty.** `combat_system_ranged`
(`src/combat_system/ranged.rs`) is registered every 0.5s but its body is
fully commented out. `load_sfx` (`src/initializations/load.rs:20-31`) and
`text_test` (`src/text_system.rs:86-89`) are registered `PreStartup`/`Startup`
systems with empty bodies. `UnitGeneratorPlugin`
(`src/unitgenerator_system.rs:4-9`) has an empty `build()` and, in addition,
is never added to the `App` at all.

**Dead decision-making pathways.**

- `Brain.order` is read in several places (`src/thinking_system.rs:72`, `83`,
  `97`, `111`, `127`, `141`) but never written anywhere in the codebase, so
  it is always `None`; the `Order` enum, `Motivation::Order`, and
  `Task::Order` are consequently never exercised at runtime.
- `physical_body.crisis` is read at `src/thinking_system.rs:50`, `68`, `168`
  but never set to `Some` anywhere; `Motivation::Crisis` is therefore never
  assigned, and `Task::Crisis` is never assigned to `brain.task` by any
  system (the branch that would set it, `src/thinking_system.rs:166-173`, is
  a comment-only stub).
- `Motivation::Work` is never assigned - the branch that would assign it
  in `thinking_system` is commented out (`src/thinking_system.rs:150-155`,
  replaced unconditionally by `Motivation::Personality`) - so
  `task_system_work` (`src/task_system/work.rs`) never runs for any actor
  reached through normal motivation selection.
- `Task::Hospital` is assigned (`src/thinking_system.rs:197`, from
  `Motivation::Injured`) but no task system ever reads `Task::Hospital`, and
  `remotivate_system` only clears `Work`/`Play`/`Meander`
  (`src/thinking_system.rs:222`), so an injured actor's task never advances
  past `Hospital`.
- `task_system_zone` checks `zone.zone_type == ZoneType::Storage &&
  brain.task != Some(Task::Carrying)` (`src/task_system/plant.rs:20`), but
  nothing in the codebase ever assigns `Task::Carrying` to any `Brain`, so
  this branch never runs. `Task::Pickup` and the `Carryable`/`select_carryables`
  path (`src/selection_systems.rs:130-149`) can mark an object as a
  `WorkTarget`, but no task system ever moves or picks up a `WorkTarget`
  object, so choosing "Carry" from the Tasks menu currently has no visible
  effect beyond spawning the "X" marker.
- `territorial()` (`src/task_system/personality/territorial.rs:16-25`) sets
  `physical_body.danger` and calls `brain.remotivate()` when it finds a
  nearby entity, but then unconditionally sets `brain.motivation =
  Some(Motivation::Meander); brain.task = None;` right after the loop
  regardless of whether that branch ran, overwriting whatever
  `remotivate()` (or the danger flag) just did.

**Loop-control bug.** `monster_generator`
(`src/monstergenerator_system.rs:14-52`) iterates every `MonsterGenerator`
entity in a `for` loop, but the `if !can_generate { return; }` at
`src/monstergenerator_system.rs:44-46` returns from the whole system rather
than `continue`-ing the loop, so once any one generator can't spawn on a
given tick, no later generator in that same query iteration gets evaluated
that frame either.

**Dead/no-op code fragments.** The camera-bounds check in `keyboard_input`
computes a boolean but its body (the clamped assignment) is commented out
(`src/interface/input.rs:37-39`), so camera movement is currently
unbounded. `spawn_logs` (`src/task_system/chop.rs:48-71`) calls
`commands.entity(targetable_entity).despawn()` once per loop iteration of
`for i in 2..4` (i.e. twice) rather than once. `_update_map_tiles`
(`src/initializations/map.rs:36-46`) is defined but never registered as a
system. `AnimateTranslation`, `AnimateRotation`, `AnimateScale`
(`src/text_system.rs:78-84`) are defined but never used.

## See also

- [Architecture](architecture.md) for the schedules and run conditions these systems are registered under.
- [Components](components.md) for the full component/enum reference.
- [Interface](interface.md) for how the player attaches `WorkTarget`/`Zone` in the first place.
