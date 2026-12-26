//! The Fluid Collector and the Fluid Placer (`actuallyadditions:fluid_collector` /
//! `actuallyadditions:fluid_placer`, slice 23 / 0.2.25).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityFluidCollector.java`,
//! `TileEntityFluidPlacer.java`, `BlockFluidCollector.java`, the jar's blockstates, models,
//! loot tables and recipes). One shared tile class: a single 8,000 mB tank (`AATank(8 *
//! BUCKET_VOLUME)`), a 15-tick `currentTime` cycle that fires `doWork` on the faced cell, and
//! the redstone toggle both machines share (`isRedstoneToggle() = true`). The placer variant
//! sets `isPlacer`; its tank takes fills and never drains to the outside, the collector's
//! drains and never takes fills (`fill`/`drain` overrides), while `fillInternal`/`drainInternal`
//! bypass both inside `doWork` — which is why either machine drains a full cauldron. Neither
//! machine has an energy buffer upstream: the tile extends `TileEntityBase`, implements no
//! `ISharingEnergyProvider`, and `getEnergyStorage` answers null, so a firing costs no FE.
//!
//! The gate at pin `11cd443` measured for this slice (notes.md): every world-fluid surface is
//! open — `LevelRef::fluid_state` names the faced cell's fluid and whether it is a source,
//! `LevelRef::set_block` removes a collected source and writes a placed one (the reconstructor
//! and `industrialforegoing`'s collector write blocks from a block-entity tick the same way),
//! `host.block_states().replaceable` answers the placer's replaceable test, and the level's
//! dimension type carries `water_evaporates` for the ultra-warm hiss. Tank insert/drain rides
//! the declared `horizon:fluids` capability, as for the press (drain-only) and the oil
//! generator (fill-only).
//!
//! Deviations, each recorded in `notes.md`: there is no GUI (the pin cannot show a
//! single-player mod screen), so an empty-hand click reads the status, a held bucket is left
//! to the engine's capability route (upstream's `FluidUtil.interactWithFluidHandler`), and
//! `/actuallyadditions info` is the readout; the placer's world form is found by the tank
//! fluid's own id as a block (`minecraft:water`/`minecraft:lava` are their own source blocks),
//! so a tank-only fluid or a foreign fluid whose block carries another id places nothing and
//! keeps its fluid (upstream asks `createLegacyBlock`, whose numeric state this pin does not
//! hand back as a writable `BlockState`); the replaceable test reads the faced cell's live
//! state where upstream reads the block's default state; the cauldron and evaporation sounds
//! are not played; a broken machine does not carry its tank or pulse mode on its item (the
//! break allowlist in `support::on_block_drops` covers only the earlier machines, as for
//! press/coffee/barrel/oil); and the collector's upstream fluid *sharing* to neighbours
//! (`ISharingFluidHandler`, tank/6 a tick) is left to each neighbour's own drain through the
//! capability, as for the press's oil.

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, BlockUpdateFlags, Compound, FLUIDS, FluidResource,
    FluidStack, HostBlockStates, HostTransaction, InteractionResult, ItemKey, ItemPart, LevelHost,
    LevelSide, ModFluidTanks, OnBlockPlacedByEvent, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{FLUID_TANK_CAPACITY_MB, FluidMachine, FluidPlace, restored_fluid_machine};

/// The collector block (`ActuallyBlocks.FLUID_COLLECTOR`).
pub(crate) const COLLECTOR: &str = "actuallyadditions:fluid_collector";
/// The placer block (`ActuallyBlocks.FLUID_PLACER`).
pub(crate) const PLACER: &str = "actuallyadditions:fluid_placer";
/// Their block entity types, qualified by the mod's namespace at registration.
const COLLECTOR_ENTITY: &str = "fluid_collector_block_entity";
const PLACER_ENTITY: &str = "fluid_placer_block_entity";
/// The collector's one tank.
const TANK: usize = 0;
/// Upstream's `redstoneConfigureItem` default (`CommonConfig.Other`), the click that toggles
/// pulse mode. This port has no config surface, so the default is the one it accepts, exactly
/// as for the reconstructor (`support::REDSTONE_CONFIGURATOR`).
const REDSTONE_CONFIGURATOR: &str = "minecraft:redstone_torch";

/// Declare the pair: a block entity type and Part each, and one 8,000 mB tank on every face —
/// drain-only on the collector (upstream's `fill` answers 0), fill-only on the placer
/// (upstream's `drain` answers EMPTY). No energy buffer on either: upstream declares none.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let collector = r
        .block_entity_type(COLLECTOR_ENTITY)
        .blocks(&["fluid_collector"])
        .build();
    let placer = r
        .block_entity_type(PLACER_ENTITY)
        .blocks(&["fluid_placer"])
        .build();
    let collector_block = r.block_key(COLLECTOR);
    r.block_fluids(&collector_block, collector_fluids());
    let placer_block = r.block_key(PLACER);
    r.block_fluids(&placer_block, placer_fluids());

    let collector_item = r.item_key(COLLECTOR);
    r.item_part(collector_item, CollectorItemPart);
    let _ = COLLECTOR_ITEM.set(collector_item);
    let placer_item = r.item_key(PLACER);
    r.item_part(placer_item, PlacerItemPart);
    let _ = PLACER_ITEM.set(placer_item);

    if let Err(error) = r.block_entity_part(&collector, CollectorPart) {
        let _ = error;
    }
    if let Err(error) = r.block_entity_part(&placer, PlacerPart) {
        let _ = error;
    }
}

/// Resolved once in `register`: `block_drops` runs with a read-only host that cannot name an item.
static COLLECTOR_ITEM: OnceLock<ItemKey> = OnceLock::new();
/// The placer's item key, resolved the same way.
static PLACER_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// The collector's tank shared to all six faces: drained (a bucket or a neighbour), never
/// filled from the outside.
#[must_use]
pub fn collector_fluids() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![FLUID_TANK_CAPACITY_MB];
    tanks.faces = std::array::from_fn(|_| vec![TANK]);
    tanks.outputs = vec![TANK];
    tanks
}

/// The placer's tank shared to all six faces: filled (a bucket or a neighbour), never drained.
#[must_use]
pub fn placer_fluids() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![FLUID_TANK_CAPACITY_MB];
    tanks.faces = std::array::from_fn(|_| vec![TANK]);
    tanks.inputs = vec![TANK];
    tanks
}

// ---------------------------------------------------------------------------
// The saved state (cycle/pulse/signal as ints, the tank in the engine's `fluids` list)
// ---------------------------------------------------------------------------

/// A saved int, 0 when absent or of another type.
fn int(saved: &Tag, key: &str) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// Write one int into a saved compound.
fn set_int(saved: &mut Tag, key: &str, value: i32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// The one tank from the entity's `fluids` (the pin's shape: one `{Fluid, Amount}`).
fn read_tank(saved: &Tag) -> (String, i32) {
    let Some(Tag::List(entries)) = saved.get("fluids") else {
        return ("minecraft:empty".to_owned(), 0);
    };
    let Some(Tag::Compound(entry)) = entries.first() else {
        return ("minecraft:empty".to_owned(), 0);
    };
    let fluid = match entry.get(&"Fluid".into()) {
        Some(Tag::String(fluid)) if fluid.to_string_lossy() != "minecraft:empty" => {
            fluid.to_string_lossy()
        }
        _ => return ("minecraft:empty".to_owned(), 0),
    };
    let mb = match entry.get(&"Amount".into()) {
        Some(Tag::Int(amount)) => *amount,
        _ => 0,
    };
    (fluid, mb.clamp(0, FLUID_TANK_CAPACITY_MB))
}

/// The tank back in the pin's shape.
fn write_tank(saved: &mut Tag, fluid: &str, mb: i32) {
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(if mb <= 0 {
            "minecraft:empty".into()
        } else {
            fluid.into()
        }),
    );
    entry.insert(
        "Amount".into(),
        Tag::Int(mb.clamp(0, FLUID_TANK_CAPACITY_MB)),
    );
    if let Tag::Compound(nbt) = saved {
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
    }
}

/// The fluid machine a saved compound holds. `placer` is the block's own bit, never saved.
pub(crate) fn read_fluid(saved: &Tag, placer: bool) -> FluidMachine {
    let (fluid, mb) = read_tank(saved);
    FluidMachine {
        placer,
        cycle: int(saved, "cycle").max(0) as u32,
        pulse: int(saved, "pulse") != 0,
        signal: crate::runtime::Signal::of(int(saved, "redstone") != 0),
        fluid,
        mb,
    }
}

/// Write the machine back into a saved compound.
pub(crate) fn write_fluid(saved: &mut Tag, state: &FluidMachine) {
    set_int(saved, "cycle", state.cycle as i32);
    set_int(saved, "pulse", i32::from(state.pulse));
    set_int(
        saved,
        "redstone",
        i32::from(state.signal == crate::runtime::Signal::On),
    );
    write_tank(saved, &state.fluid, state.mb);
}

/// The report line the harness parses: the tank as the capability's own list holds it.
pub(crate) fn line(pos: [i32; 3], state: &FluidMachine, t: i64) -> String {
    let name = if state.placer {
        "Fluid Placer"
    } else {
        "Fluid Collector"
    };
    let tank = if state.mb <= 0 {
        format!("empty/{FLUID_TANK_CAPACITY_MB}mB")
    } else {
        format!("{} x{}mB/{FLUID_TANK_CAPACITY_MB}mB", state.fluid, state.mb)
    };
    format!(
        "{name} at {},{},{}: tank {tank} (comparator {}, cycle {}/{}, mode {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        crate::runtime::comparator_strength(state.mb, FLUID_TANK_CAPACITY_MB),
        state.cycle,
        crate::runtime::FLUID_CYCLE_TICKS,
        if state.pulse { "Pulse" } else { "Deactivation" },
    )
}

// ---------------------------------------------------------------------------
// The tick: one firing against the faced cell (`doWork`)
// ---------------------------------------------------------------------------

/// Write the block `id`'s default state at `pos` (`Level.setBlockAndUpdate`/`setBlock`).
fn set_block_id(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    id: &str,
) -> bool {
    let Some(state) = host.block_state_id(id) else {
        return false;
    };
    level
        .set_block(host, pos, state, BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

/// `TileEntityFluidCollector.doWork`: the faced cell (`WorldUtil.getDirectionByPistonRotation`
/// is the block's `facing`) gives up a full cauldron's bucket to either machine, a source
/// block's bucket to the collector, or takes a placed source block from the placer. True when
/// the tank changed.
fn do_work(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    state: &mut FluidMachine,
) -> bool {
    let Some(facing) = level
        .block_property(&*host, pos, "facing")
        .and_then(|name| crate::runtime::Facing::from_name(&name))
    else {
        return false;
    };
    let step = facing.offset();
    let target = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
    let target_id = level
        .block(&*host, target)
        .map(|key| key.id(&*host))
        .unwrap_or_default();

    // The cauldron branch first, either machine: a full water cauldron (level 3) or a lava
    // cauldron (always full) becomes an empty cauldron and a bucket in the tank. A tank that
    // cannot take the bucket leaves the cauldron standing.
    let cauldron_fluid = match target_id.as_str() {
        "minecraft:water_cauldron"
            if level.block_property(&*host, target, "level").as_deref() == Some("3") =>
        {
            Some("minecraft:water")
        }
        "minecraft:lava_cauldron" => Some("minecraft:lava"),
        _ => None,
    };
    if let Some(fluid) = cauldron_fluid {
        if state.collect_cauldron(fluid) {
            set_block_id(host, level, target, "minecraft:cauldron");
            return true;
        }
        return false;
    }

    if !state.placer {
        // The collector: a liquid block's source (`LiquidBlock` with `isSource()`) is taken
        // whole for one bucket and the cell becomes air. The `level` property is the pin's
        // spelling of that liquid-block test: a waterlogged block's fluid state is a source
        // too, but its block is no `LiquidBlock` upstream, so it stays.
        let Some(fluid_state) = level.fluid_state(&*host, target) else {
            return false;
        };
        if fluid_state.is_empty()
            || !fluid_state.is_source()
            || level.block_property(&*host, target, "level").is_none()
        {
            return false;
        }
        let fluid = fluid_state.fluid.id(&*host);
        if state.collect_source(&fluid) {
            set_block_id(host, level, target, "minecraft:air");
            return true;
        }
        return false;
    }

    // The placer: a non-source, replaceable cell takes a source block of the tank's fluid.
    let fluid_state = level.fluid_state(&*host, target);
    let is_source = fluid_state.is_some_and(|state| state.is_source());
    let replaceable = level
        .block_state(&*host, target)
        .and_then(|state| host.block_states().replaceable(state))
        .unwrap_or(false);
    let evaporates = !state.fluid.is_empty()
        && state.mb > 0
        && level
            .dimension_type(&*host)
            .is_some_and(|kind| kind.water_evaporates)
        && host
            .fluid_in_tag(&state.fluid, "minecraft:water")
            .unwrap_or(false);
    // A fluid with no world block under its own id (a tank-only fluid) places nothing and
    // keeps its fluid; upstream's null legacy block is the same refusal.
    let world_form = evaporates || host.block_state_id(&state.fluid).is_some();
    if !world_form || state.place_outcome(is_source, replaceable, evaporates) == FluidPlace::Inert {
        return false;
    }
    let placed_fluid = state.fluid.clone();
    match state.place(is_source, replaceable, evaporates) {
        FluidPlace::Placed => {
            set_block_id(host, level, target, &placed_fluid);
            true
        }
        FluidPlace::Evaporated => true,
        FluidPlace::Inert => false,
    }
}

/// One server tick of either machine: the cycle/pulse decision, then `doWork` when it fires.
/// True when the saved state changed.
fn tick_fluid(
    host: &mut dyn ServerHost,
    level: Option<mod_api::LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    placer: bool,
) -> bool {
    let before = read_fluid(saved, placer);
    let mut state = before.clone();
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let fired = state.tick(crate::runtime::Signal::of(powered));
    if fired && let Some(level) = level {
        do_work(host, level, pos, &mut state);
    }
    // The cycle and the remembered signal move on most ticks, firing or not (the countdown
    // is saved state, upstream's `currentTime`/`isRedstonePowered`): answering `Unchanged`
    // on a quiet tick would discard the countdown and the machine would never fire.
    let changed = state != before;
    write_fluid(saved, &state);
    changed
}

/// `BlockContainerBase.tryToggleRedstone` on this machine: flip the pulse mode and write it
/// back through the block entity's own saved data. Answers the mode now in force.
fn toggle_pulse(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    placer: bool,
) -> Option<bool> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let mut state = read_fluid(&saved, placer);
    state.pulse = !state.pulse;
    write_fluid(&mut saved, &state);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(state.pulse)
}

/// The click both machines share (`BlockFluidCollector.useItemOn`): a held redstone
/// configurator flips the pulse mode and the click is claimed; any other held stack is left
/// to the engine (a bucket empties through the fluid capability, as upstream's
/// `FluidUtil.interactWithFluidHandler` runs after the toggle check).
fn click(
    host: &mut dyn ServerHost,
    placer: bool,
    click: &mod_api::BlockClick<'_>,
    held: Option<&mod_api::ItemStack>,
) -> Option<InteractionResult> {
    let held = held.filter(|stack| stack.count() > 0)?;
    if held.item().id(&*host) != REDSTONE_CONFIGURATOR {
        return None;
    }
    let level = host.level(click.dimension.key().id())?;
    if let Some(pulse) = toggle_pulse(host, level, click.pos, placer)
        && let Some(player) = host.player(click.player)
    {
        let mode = if pulse { "Pulse" } else { "Deactivation" };
        let _ = player.action_bar(host, Text::literal(format!("Redstone Mode: {mode}")));
    }
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The harness fill command (the real `horizon:fluids` insert, not a direct NBT write)
// ---------------------------------------------------------------------------

/// `/actuallyadditions fill <pos> <fluid> <amount>` on a fluid machine: seed its tank through
/// its declared `horizon:fluids` capability, exactly as a bucket empty or a neighbour would.
/// The collector's tank is drain-only upstream, so the capability takes nothing there and the
/// reply says so in its count.
pub(crate) fn fill_block(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    fluid: &str,
    amount: i32,
) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return "no level".to_owned();
    };
    let Some(kind) = level.block(&*host, pos).map(|key| key.id(&*host)) else {
        return "no block".to_owned();
    };
    if kind != COLLECTOR && kind != PLACER {
        return format!(
            "{kind} at {},{},{} has no fill tank",
            pos[0], pos[1], pos[2]
        );
    }
    let Some(key) = host.fluid_key(fluid) else {
        return format!("unknown fluid {fluid}");
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    let mut inserted = 0u32;
    for _ in 0..16 {
        if inserted >= want {
            break;
        }
        let took = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(tanks) = level.capability(host, &FLUIDS, pos, None) else {
                    return Ok(0);
                };
                Ok(tanks.insert(host, tx, TANK, &resource, want - inserted))
            })
            .unwrap_or(0);
        if took == 0 {
            break;
        }
        inserted += took;
    }
    let line = crate::support::status_line(host, pos);
    format!(
        "filled {kind} at {},{},{}: {inserted} mB of {fluid}; {line}",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// Shared BlockPart surface: the redstone-configurator click, the status read, and the
/// comparator (`(int)(tank / capacity * 15)`, `TileEntityFluidCollector.getComparatorStrength`).
fn fluid_use_item_on(
    host: &mut dyn ServerHost,
    placer: bool,
    event: &mut mod_api::UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    click(host, placer, event.click, event.click.stack)
}

fn fluid_use_without_item(
    host: &mut dyn ServerHost,
    event: &mut mod_api::UseWithoutItemEvent<'_>,
) -> Option<InteractionResult> {
    let line = crate::support::status_line(host, event.click.pos);
    if let Some(player) = host.player(event.click.player) {
        let _ = player.action_bar(host, Text::literal(line));
    }
    Some(InteractionResult::Success)
}

fn fluid_has_analog_output(level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
    if level
        .state_block(event.state)
        .and_then(crate::runtime::ComparatorMachine::from_block)
        .is_some()
    {
        event.output = true;
    }
}

fn fluid_analog_output(level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
    if level
        .state_block(event.state)
        .and_then(crate::runtime::ComparatorMachine::from_block)
        .is_some()
    {
        event.output = crate::support::analog_at(
            event.dimension.key().id(),
            [event.pos.x, event.pos.y, event.pos.z],
        );
    }
}

fn fluid_block_entity_tick(
    host: &mut dyn ServerHost,
    placer: bool,
    event: &mut BlockEntityTickEvent<'_>,
) {
    let pos = event.pos;
    let level = crate::support::in_place_level(host);
    let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let changed = tick_fluid(host, level, pos, &mut saved, placer);
    if let Some(level) = level {
        let machine = if placer {
            crate::runtime::ComparatorMachine::FluidPlacer
        } else {
            crate::runtime::ComparatorMachine::FluidCollector
        };
        crate::support::publish_analog(host, level, pos, machine, &saved);
    }
    if let Tag::Compound(nbt) = saved {
        event.entity.nbt = nbt;
    }
    if !changed {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// The Fluid Collector: it ticks, publishes its comparator strength, and toggles on a held
/// redstone torch. A held bucket is left to the engine's fluid capability.
pub(crate) struct CollectorPart;

#[mod_api::horizon_part]
impl BlockPart for CollectorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        fluid_use_item_on(host, false, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        fluid_use_without_item(host, event)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        fluid_has_analog_output(level, event);
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        fluid_analog_output(level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CollectorPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        fluid_block_entity_tick(host, false, event);
    }
}

/// The Fluid Placer: the same surface with the placer's tank direction and tick branch.
pub(crate) struct PlacerPart;

#[mod_api::horizon_part]
impl BlockPart for PlacerPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        fluid_use_item_on(host, true, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        fluid_use_without_item(host, event)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        fluid_has_analog_output(level, event);
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        fluid_analog_output(level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PlacerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        fluid_block_entity_tick(host, true, event);
    }
}

/// One machine item's Part: clamp the cycle and tank an edited item tries to restore.
fn fluid_on_block_placed_by(
    host: &mut dyn ServerHost,
    placer: bool,
    kind_wanted: &str,
    event: &mut OnBlockPlacedByEvent<'_>,
) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(entity) = host.block_entity(level, event.pos) else {
        return;
    };
    let Some(data) = entity.data(&*host) else {
        return;
    };
    let kind = level
        .block(&*host, event.pos)
        .map(|key| key.id(&*host))
        .unwrap_or_default();
    if kind != kind_wanted {
        return;
    }
    let mut saved = Tag::Compound(data);
    let current = read_fluid(&saved, placer);
    let restored = restored_fluid_machine(
        placer,
        current.cycle as i32,
        current.pulse,
        &current.fluid,
        current.mb,
    );
    if restored != current {
        write_fluid(&mut saved, &restored);
        if let Tag::Compound(data) = saved {
            let _ = entity.replace_data(host, data);
        }
    }
}

// The collector item's Part.
pub(crate) struct CollectorItemPart;

#[mod_api::horizon_part]
impl ItemPart for CollectorItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        fluid_on_block_placed_by(host, false, COLLECTOR, event);
    }
}

// The placer's item Part.
pub(crate) struct PlacerItemPart;

#[mod_api::horizon_part]
impl ItemPart for PlacerItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        fluid_on_block_placed_by(host, true, PLACER, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_collector_declares_a_drain_only_tank_and_the_placer_a_fill_only_one() {
        let collector = collector_fluids();
        assert_eq!(collector.tanks, vec![FLUID_TANK_CAPACITY_MB]);
        assert_eq!(collector.outputs, vec![TANK]);
        assert!(collector.inputs.is_empty());
        assert!(collector.faces.iter().all(|face| face == &vec![0]));
        let placer = placer_fluids();
        assert_eq!(placer.tanks, vec![FLUID_TANK_CAPACITY_MB]);
        assert_eq!(placer.inputs, vec![TANK]);
        assert!(placer.outputs.is_empty());
        assert!(placer.faces.iter().all(|face| face == &vec![0]));
    }

    #[test]
    fn the_fluid_machine_state_and_tank_read_back_from_its_compound() {
        let state = FluidMachine {
            placer: true,
            cycle: 3,
            pulse: true,
            signal: crate::runtime::Signal::On,
            fluid: "minecraft:water".to_owned(),
            mb: 1_000,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_fluid(&mut tag, &state);
        assert_eq!(read_fluid(&tag, true), state);
        let line = line([1, 100, 2], &state, 51);
        assert!(line.contains("Fluid Placer at 1,100,2: tank minecraft:water x1000mB/8000mB"));
        assert!(line.contains("comparator 1"));
        assert!(line.contains("cycle 3/15"));
        assert!(line.contains("mode Pulse"));
        assert!(line.contains("t=51"));
    }
}
