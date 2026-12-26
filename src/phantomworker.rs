//! The Phantom Placer and the Phantom Breaker (`actuallyadditions:phantom_placer` /
//! `phantom_breaker`, slice 38 / 0.2.40) — the remaining phantom variants after the
//! Itemface (slice 35), Liquiface (slice 36) and Energyface (slice 37).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityPhantomPlacer.java`,
//! `TileEntityPhantomBreaker.java`, `TileEntityPhantomface.java`,
//! `WorldUtil.useItemAtSide`/`getDirectionBySidesInOrder`, the jar's
//! blockstates, models, textures, loot tables and crafts; gate log in
//! `evidence/actuallyadditions-placerbreaker/gate40/gate.log`). One shared
//! nine-slot tile with `isBreaker` as the variant bit: a base range of 3 doubled
//! per Phantom Booster directly above (`:47`, `upgradeRange`), a `currentTime`
//! cycle that reloads to 30 and fires `doWork` on the bound cell while in range
//! and unpowered (`:118-128`), and the shared redstone toggle — pulse mode fires
//! once per rising edge (`activateOnPulse`, `:226-228`). The breaker breaks the
//! bound block when its slots hold the drops and collects them (`:154-165`); the
//! placer spends its first filled slot's block item at `boundPosition.relative(side)`
//! (`:167-172`, `WorldUtil.useItemAtSide:174`), the side cycling 0 (up) … 5 (west)
//! from the GUI button (`onButtonPressed:231-239`). The placer's acceptor takes
//! automation too and its remover refuses it (`:211-218`); the breaker's acceptor
//! is manual-only and its remover takes everything
//! (`TileEntityPhantomBreaker:31-38`). Neither tile has an FE buffer. The binding
//! clears itself when the target is a phantom tile or the tile itself (`:141-150`).
//! There is no comparator override on either tile: the signal is the nine-slot
//! inventory fill (`TileEntityInventoryBase.getComparatorStrength`).
//!
//! The gate at pin `7ec3f5b`: both work legs ride the primitives the Auto pair
//! proved in game at a faced cell, here at an explicit cell — `LevelRef::destroy_block`
//! with `collect` and the `block_drops` preview for the room check (breaker), and
//! `item_block` + `block_state_default` + `LevelRef::set_block` into a replaceable
//! cell (placer). The connector binding, booster reads and comparator mirror are
//! slices 35/14's routes unchanged, extended to these two blocks.
//!
//! Deviations, each recorded in `notes.md`: the placer's fake-player `useItemOn`
//! (which orients stateful blocks, returns crafting remainders and has the
//! redstone-dust special case) has no fake-player creation surface at this pin
//! (`blocked(no-fake-player-creation)`, slice 26's deviation carried): the port
//! places the item's block at its default state and spends one item. The side
//! button is GUI-only (`blocked(no-single-player-mod-screen)`), so the side stays
//! at the upstream default 0 (up), saved. The binding is saved behind slice 35's
//! explicit flag (upstream keeps it sync-only). Upstream computes the breaker's
//! drops with `Block.getDrops(state, level, worldPosition, be)` — no tool — so
//! tool-gated drops roll empty; the port passes the netherite pickaxe as slice 26
//! does, so the promised drop is the collected one. There is no GUI: a right click
//! inserts (or toggles pulse mode with the redstone configurator), the connector
//! binds, and `/actuallyadditions info` plus `/actuallyadditions take` are the
//! readouts. A broken tile keeps nothing (upstream's loot is a plain self-drop).
//! Both crafts (the auto tile + the phantom itemface) resolve now that both key
//! blocks ship, so both are carried.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, InteractionResult,
    ItemPlace, ItemStack, LevelHost, LevelSide, ModContainer, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    PhantomFace, PhantomWorker, inventory_fill_signal, phantom_binding_valid, phantom_in_range,
    phantom_worker_range, phantom_worker_side_offset, restored_phantom_worker,
};

/// The Phantom Placer block (`ActuallyBlocks.PHANTOM_PLACER`).
pub(crate) const PHANTOM_PLACER: &str = "actuallyadditions:phantom_placer";
/// The Phantom Breaker block (`ActuallyBlocks.PHANTOM_BREAKER`).
pub(crate) const PHANTOM_BREAKER: &str = "actuallyadditions:phantom_breaker";
const PLACER_ENTITY: &str = "phantom_placer_block_entity";
const BREAKER_ENTITY: &str = "phantom_breaker_block_entity";
/// `TileEntityPhantomPlacer`'s nine slots.
const SLOTS: usize = 9;
/// Upstream's `redstoneConfigureItem` default, the click that toggles pulse mode.
const REDSTONE_CONFIGURATOR: &str = "minecraft:redstone_torch";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare the pair: a block entity type and Part each, nine slots each (the
/// breaker's manual-only acceptor, the placer's automation-fed acceptor; the
/// breaker gives every slot out, the placer none — upstream's remover rules).
pub(crate) fn declare(r: &mut dyn Registrar) {
    let placer = r
        .block_entity_type(PLACER_ENTITY)
        .blocks(&["phantom_placer"])
        .build();
    let breaker = r
        .block_entity_type(BREAKER_ENTITY)
        .blocks(&["phantom_breaker"])
        .build();
    let placer_block = r.block_key(PHANTOM_PLACER);
    r.block_container(&placer_block, phantom_placer_container());
    let breaker_block = r.block_key(PHANTOM_BREAKER);
    r.block_container(&breaker_block, phantom_breaker_container());
    if let Err(error) = r.block_entity_part(&placer, PhantomPlacerPart) {
        let _ = error;
    }
    if let Err(error) = r.block_entity_part(&breaker, PhantomBreakerPart) {
        let _ = error;
    }
}

/// The phantom placer's nine slots: automation feeds every slot, takes none back
/// out (`getRemover: !automation`).
#[must_use]
pub fn phantom_placer_container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: all,
        outputs: Vec::new(),
        menu: None,
    }
}

/// The phantom breaker's nine slots: automation takes from every slot but feeds
/// none (the manual-only acceptor); a player inserts by right click.
#[must_use]
pub fn phantom_breaker_container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: Vec::new(),
        outputs: all,
        menu: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (slice 35's binding keys plus the worker's own ints)
// ---------------------------------------------------------------------------

/// The worker a saved compound holds. `breaker` is the block's own bit, never
/// saved; the binding rides slice 35's flag/coordinates so the shared connector
/// pass writes this tile exactly as it writes a face.
pub(crate) fn read_pw(saved: &Tag, breaker: bool) -> PhantomWorker {
    let face = crate::phantomface::read_pf(saved);
    let mut state = restored_phantom_worker(
        breaker,
        face.bound,
        crate::breakerplacer::int(saved, "wcycle"),
        crate::breakerplacer::int(saved, "wpulse") != 0,
        crate::breakerplacer::int(saved, "wside"),
    );
    state.signal = crate::runtime::Signal::of(crate::breakerplacer::int(saved, "wsignal") != 0);
    state
}

/// Write the worker back into a saved compound (binding through slice 35's shape).
pub(crate) fn write_pw(saved: &mut Tag, state: &PhantomWorker) {
    crate::phantomface::write_pf(saved, &PhantomFace { bound: state.bound });
    crate::breakerplacer::set_int(saved, "wcycle", state.cycle as i32);
    crate::breakerplacer::set_int(saved, "wpulse", i32::from(state.pulse));
    crate::breakerplacer::set_int(
        saved,
        "wsignal",
        i32::from(state.signal == crate::runtime::Signal::On),
    );
    crate::breakerplacer::set_int(saved, "wside", state.side as i32);
}

// ---------------------------------------------------------------------------
// The reach: binding validity and the boosted range 3
// ---------------------------------------------------------------------------

/// Whether the bound state of a worker right now: unbound, out-of-range past the
/// boosted range 3, or live (the tick fires).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorkerReach {
    Unbound,
    OutOfRange { range: i64 },
    Live { range: i64, bound: [i32; 3] },
}

/// Resolve the worker's reach in `level`, clearing a stale binding (self or a
/// shipped phantom tile as target, `hasBoundPosition:141-150`) in the returned
/// state.
pub(crate) fn resolve(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    state: PhantomWorker,
) -> (PhantomWorker, WorkerReach) {
    let Some(bound) = state.bound else {
        return (state, WorkerReach::Unbound);
    };
    let range = phantom_worker_range(crate::phantomface::boosters_above(&*host, level, pos));
    let bound_id = level.block(&*host, bound).map(|key| key.id(&*host));
    let bound_is_phantom = matches!(
        bound_id.as_deref(),
        Some(crate::phantomface::PHANTOM_ITEMFACE)
            | Some(crate::liquiface::PHANTOM_LIQUIFACE)
            | Some(crate::energyface::PHANTOM_ENERGYFACE)
            | Some(crate::redstoneface::PHANTOM_REDSTONEFACE)
            | Some(PHANTOM_PLACER)
            | Some(PHANTOM_BREAKER)
    );
    if !phantom_binding_valid(bound, pos, bound_is_phantom) {
        let mut cleared = state;
        cleared.bound = None;
        return (cleared, WorkerReach::Unbound);
    }
    if !phantom_in_range(bound, pos, range) {
        return (state, WorkerReach::OutOfRange { range });
    }
    (state, WorkerReach::Live { range, bound })
}

/// The report line the harness parses: the filled slots as `item xN@slot`, the
/// bound target and reach state, the boosted range, the inventory-fill
/// comparator, the cycle, the mode and the tick.
pub(crate) fn line(
    pos: [i32; 3],
    state: &PhantomWorker,
    slots: &[Option<(&str, u32)>],
    reach: WorkerReach,
    powered: bool,
    t: i64,
) -> String {
    let name = if state.breaker {
        "Phantom Breaker"
    } else {
        "Phantom Placer"
    };
    let inv = if slots.iter().all(Option::is_none) {
        "empty".to_owned()
    } else {
        slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| {
                slot.map(|(item, count)| format!("{item} x{count}@{index}"))
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let range = match reach {
        WorkerReach::Live { range, .. } | WorkerReach::OutOfRange { range } => range,
        WorkerReach::Unbound => phantom_worker_range([false; 3]),
    };
    let who = match (state.bound, reach) {
        (Some([x, y, z]), WorkerReach::Live { .. }) => format!("bound {x},{y},{z}"),
        (Some([x, y, z]), WorkerReach::OutOfRange { .. }) => {
            format!("bound {x},{y},{z} out-of-range")
        }
        _ => "unbound".to_owned(),
    };
    let counts: Vec<u32> = slots
        .iter()
        .map(|slot| slot.map_or(0, |(_, count)| count))
        .collect();
    format!(
        "{name} at {},{},{}: inv {inv} ({who}, range {range}, comparator {}, cycle {}/{}, mode {}, powered {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        inventory_fill_signal(&counts, DEFAULT_STACK),
        state.cycle,
        crate::runtime::PHANTOM_WORKER_CYCLE_TICKS,
        if state.pulse { "Pulse" } else { "Deactivation" },
        if powered { "on" } else { "off" },
    )
}

// ---------------------------------------------------------------------------
// The tick: the cycle/pulse decision, then doWork on the bound cell
// ---------------------------------------------------------------------------

/// One server tick: resolve the binding (clearing a stale one), run the
/// cycle/pulse decision, fire `doWork` on the bound cell when it lands (the
/// breaker collects the bound block, the placer places beside the bound cell at
/// its side), and publish the inventory-fill comparator. True when the saved
/// state or a slot changed.
fn tick_pw(
    host: &mut dyn ServerHost,
    level: Option<mod_api::LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
    breaker: bool,
) -> bool {
    let before = read_pw(saved, breaker);
    let mut state = before.clone();
    let slots_before: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let (live, bound) = match level {
        Some(level) => {
            let (resolved, reach) = resolve(host, level, pos, state.clone());
            state = resolved;
            match reach {
                WorkerReach::Live { bound, .. } => (true, Some(bound)),
                _ => (false, None),
            }
        }
        None => (false, None),
    };
    let fired = state.tick(crate::runtime::Signal::of(powered), live);
    if fired && let (Some(level), Some(bound)) = (level, bound) {
        if breaker {
            crate::breakerplacer::break_at(host, level, bound, items);
        } else {
            let step = phantom_worker_side_offset(state.side);
            let target = [bound[0] + step[0], bound[1] + step[1], bound[2] + step[2]];
            crate::breakerplacer::place_at(host, level, target, items);
        }
    }
    if let Some(level) = level {
        let counts: Vec<u32> = (0..items.len())
            .map(|index| {
                crate::breakerplacer::slot_text(&*host, items, index).map_or(0, |(_, count)| count)
            })
            .collect();
        crate::support::publish_analog_value(
            host,
            level,
            pos,
            inventory_fill_signal(&counts, DEFAULT_STACK),
        );
    }
    let slots_after: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let changed = state != before || slots_after != slots_before;
    write_pw(saved, &state);
    changed
}

/// Flip the pulse mode through the tile's own saved data (slice 26's toggle).
/// Answers the mode now in force.
fn toggle_pulse(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    breaker: bool,
) -> Option<bool> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let mut state = read_pw(&saved, breaker);
    state.pulse = !state.pulse;
    write_pw(&mut saved, &state);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(state.pulse)
}

// ---------------------------------------------------------------------------
// The clicks: connector pass, pulse toggle, insert, status
// ---------------------------------------------------------------------------

/// The click both tiles share: a held connector passes its stored target to the
/// tile (slice 35's shared pass); a held redstone configurator flips the pulse
/// mode and the click is claimed; any other held stack inserts into the first
/// slot that takes it (the placer's feed, the breaker's manual acceptor); an
/// empty hand reads the status. There is no GUI at this pin
/// (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    let breaker = match kind.as_str() {
        PHANTOM_BREAKER => true,
        PHANTOM_PLACER => false,
        _ => return None,
    };
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if held.item().id(&*host) == crate::phantomface::PHANTOM_CONNECTOR {
        return crate::phantomface::pass_to_face(host, level, pos, held, click.player, click.hand);
    }
    if held.item().id(&*host) == REDSTONE_CONFIGURATOR {
        if let Some(pulse) = toggle_pulse(host, level, pos, breaker)
            && let Some(player) = host.player(click.player)
        {
            let mode = if pulse { "Pulse" } else { "Deactivation" };
            let _ = player.action_bar(host, Text::literal(format!("Redstone Mode: {mode}")));
        }
        return Some(InteractionResult::Success);
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    crate::breakerplacer::insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// Shared surface: the click, the comparator (the inventory fill signal the tick
/// publishes), and the tick itself.
fn pw_use_item_on(
    host: &mut dyn ServerHost,
    event: &mut mod_api::UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    click(host, event.click, event.click.stack)
}

fn pw_use_without_item(
    host: &mut dyn ServerHost,
    event: &mut mod_api::UseWithoutItemEvent<'_>,
) -> Option<InteractionResult> {
    click(host, event.click, None)
}

fn pw_has_analog_output(
    kind: &str,
    level: &dyn LevelHost,
    event: &mut mod_api::HasAnalogOutputEvent,
) {
    if level.state_block(event.state) == Some(kind) {
        event.output = true;
    }
}

fn pw_analog_output(kind: &str, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
    if level.state_block(event.state) == Some(kind) {
        event.output = crate::support::analog_at(
            event.dimension.key().id(),
            [event.pos.x, event.pos.y, event.pos.z],
        );
    }
}

fn pw_block_entity_tick(
    host: &mut dyn ServerHost,
    breaker: bool,
    event: &mut BlockEntityTickEvent<'_>,
) {
    if event.entity.items.len() != SLOTS {
        event.entity.items.resize(SLOTS, None);
    }
    let pos = event.pos;
    let level = crate::support::in_place_level(host);
    let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let changed = tick_pw(
        host,
        level,
        pos,
        &mut saved,
        &mut event.entity.items,
        breaker,
    );
    if let Tag::Compound(nbt) = saved {
        event.entity.nbt = nbt;
    }
    if !changed {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// The Phantom Placer: it ticks, binds through the connector, toggles on a held
/// redstone torch, and publishes its inventory-fill comparator signal.
pub(crate) struct PhantomPlacerPart;

#[mod_api::horizon_part]
impl BlockPart for PhantomPlacerPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        pw_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        pw_use_without_item(host, event)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        pw_has_analog_output(PHANTOM_PLACER, level, event);
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        pw_analog_output(PHANTOM_PLACER, level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PhantomPlacerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        pw_block_entity_tick(host, false, event);
    }
}

/// The Phantom Breaker: the same surface with the breaker's `doWork` branch.
pub(crate) struct PhantomBreakerPart;

#[mod_api::horizon_part]
impl BlockPart for PhantomBreakerPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        pw_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        pw_use_without_item(host, event)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        pw_has_analog_output(PHANTOM_BREAKER, level, event);
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        pw_analog_output(PHANTOM_BREAKER, level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PhantomBreakerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        pw_block_entity_tick(host, true, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phantom_placer_takes_automation_and_the_breaker_only_by_hand() {
        let placer = phantom_placer_container();
        assert_eq!(placer.slots, SLOTS);
        assert_eq!(placer.inputs, (0..SLOTS).collect::<Vec<_>>());
        assert!(
            placer.outputs.is_empty(),
            "the placer's remover refuses automation"
        );
        assert!(placer.faces.iter().all(|face| face.len() == SLOTS));
        let breaker = phantom_breaker_container();
        assert_eq!(breaker.slots, SLOTS);
        assert!(
            breaker.inputs.is_empty(),
            "the breaker's acceptor is manual-only"
        );
        assert_eq!(breaker.outputs, (0..SLOTS).collect::<Vec<_>>());
        assert!(breaker.faces.iter().all(|face| face.len() == SLOTS));
    }

    #[test]
    fn the_phantom_worker_state_reads_back_from_its_compound() {
        let state = PhantomWorker {
            breaker: false,
            bound: Some([4, 100, 0]),
            cycle: 7,
            pulse: true,
            signal: crate::runtime::Signal::On,
            side: 3,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_pw(&mut tag, &state);
        assert_eq!(read_pw(&tag, false), state);
        assert_eq!(
            crate::phantomface::read_pf(&tag),
            PhantomFace {
                bound: Some([4, 100, 0])
            },
            "the binding rides slice 35's keys, so the shared connector pass writes it"
        );
        let slots: [Option<(&str, u32)>; SLOTS] = [
            Some(("minecraft:stone", 1)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let live_line = line(
            [1, 100, 2],
            &state,
            &slots,
            WorkerReach::Live {
                range: 3,
                bound: [4, 100, 0],
            },
            false,
            51,
        );
        assert!(live_line.contains("Phantom Placer at 1,100,2: inv minecraft:stone x1@0"));
        assert!(live_line.contains("bound 4,100,0, range 3"));
        assert!(live_line.contains("comparator 1"));
        assert!(live_line.contains("cycle 7/30"));
        assert!(live_line.contains("mode Pulse"));
        assert!(live_line.contains("t=51"));
        let unbound = line(
            [1, 100, 2],
            &PhantomWorker::breaker(),
            &slots,
            WorkerReach::Unbound,
            false,
            52,
        );
        assert!(unbound.contains("Phantom Breaker at 1,100,2: inv minecraft:stone x1@0"));
        assert!(unbound.contains("(unbound, range 3"));
    }
}
