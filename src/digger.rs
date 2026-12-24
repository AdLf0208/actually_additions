//! The Vertical Digger (`actuallyadditions:vertical_digger`, slice 29 / 0.2.31).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityVerticalDigger.java`,
//! `BlockVerticalDigger.java`, `TileEntityPhantomface.upgradeRange`, the jar's
//! blockstate, models, loot table and recipe, and the booklet's `miner` chapter).
//! Nine slots and a 200,000 FE buffer (2,000 a call in, nothing out): every fifth
//! server tick while no neighbour signal powers it, `mine()` visits one cell of the
//! shaft below — a `(2*range+1)` square starting at the layer under the machine and
//! walking x, then z, then down — removes it when it is breakable, minable, its
//! harvest chance passes and the slots hold its drops, and charges 650 FE for that
//! block alone (1,950 FE in ore-only mode). Air, unbreakable and refused cells are
//! stepped over with no charge; an unpayable call or a cell whose drops fit nowhere
//! stalls the walk on that cell. The default half-width is 2; a Phantom Booster in
//! each of the cells directly above (up to three) doubles it per booster. There is
//! no pulse mode on this tile: it does not override `isRedstoneToggle`, so a
//! neighbour signal simply freezes the walk.
//!
//! The gate at pin `11cd443` (notes.md slice 29): the non-player break surface
//! slice 26 proved (`LevelRef::destroy_block` with `collect`,
//! `LevelRef::block_drops` preview, `BlockStates::destroy_speed`) reused per mined
//! cell, the FE buffer declared through `Registrar::block_energy`, the powered read
//! (`LevelRef::has_neighbor_signal`) and the ore check
//! (`Host::block_in_tag` on `c:ores` and `minecraft:ores` — at 26.3 the merged
//! `c:ores` block tag carries only mod ores while the vanilla ores live in
//! `minecraft:ores`), in-port fluid precedent at this pin. The
//! walk, its FE cost and the range upgrade are `runtime::digger_mine` /
//! `digger_range` over the `VerticalDigger` cursor.
//!
//! Deviations, each recorded in `notes.md`: upstream computes each cell's drops
//! with `Block.getDrops(state, level, pos, be)` — no tool — so tool-gated drops
//! roll empty while its own fake-AIOT harvest gate promises them; the port passes
//! the netherite pickaxe (the AIOT's mining half) as the tool, so the promised
//! drop is the collected one, exactly as slice 26 fixed for the Auto-Breaker.
//! Liquids are left standing (slice 26's deviation). The walk cursor is saved in
//! the block entity compound here; upstream's is sync-only, so a reloaded digger
//! restarts at its top layer upstream and resumes here. The mining cadence reads
//! the level's game time (`% 5`) instead of a per-tile tick counter. There is no
//! GUI (`blocked(no-single-player-mod-screen)`): a right click inserts, an empty
//! hand reads the status, `/actuallyadditions ores` flips ore-only mode (the GUI
//! button's stand-in) and `/actuallyadditions take` is the harness slot route. A
//! broken digger keeps nothing on its item — upstream's loot table for this block
//! is a plain self-drop — so its FE and cursor are lost on break, upstream's own
//! behaviour; the restored clamp below is unit-tested and ready. Its own craft
//! keys on `empowered_void_crystal` and the `actuallyadditions:drills` tag, which
//! this package does not ship, so it is not carried.

use std::sync::OnceLock;

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, HostBlockStates,
    InteractionResult, ItemKey, ItemPart, ItemStack, LevelHost, LevelRef, LevelSide,
    ModEnergyBuffer, OnBlockPlacedByEvent, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    DiggerCell, VERTICAL_DIGGER_CAPACITY, VERTICAL_DIGGER_INTERVAL, VERTICAL_DIGGER_MAX_INSERT,
    VERTICAL_DIGGER_NOT_STARTED, VerticalDigger, clamp_energy, digger_energy_use, digger_mine,
    digger_range, inventory_fill_signal, restored_vertical_digger,
};

/// The Vertical Digger block (`ActuallyBlocks.VERTICAL_DIGGER`, "Vertical Digger").
pub(crate) const VERTICAL_DIGGER: &str = "actuallyadditions:vertical_digger";
/// Its block entity type, qualified by the mod's namespace at registration.
const VERTICAL_DIGGER_ENTITY: &str = "vertical_digger_block_entity";
/// `TileEntityVerticalDigger`'s nine slots (the shared inventory tile).
const SLOTS: usize = 9;
/// The ore tags ore-only mode admits. Upstream reads NeoForge's `c:ores` (item and
/// block), which at 1.21.1 carries every vanilla ore; at 26.3 in Horizon the merged
/// `c:ores` block tag carries only mod ores (this package's black-quartz tag) and the
/// vanilla ores live in `minecraft:ores`, so both tags are admitted (recorded in
/// notes.md).
const ORES_TAGS: [&str; 2] = ["c:ores", "minecraft:ores"];
/// The block whose cells above the digger double its range (`PHANTOM_BOOSTER`). The
/// booster block itself is a later family; the upgrade rule reads for it regardless.
const PHANTOM_BOOSTER: &str = "actuallyadditions:phantom_booster";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare it: a block entity type and Part, the breaker's nine manual-only slots,
/// the 200,000 FE buffer (2,000 a call in, nothing out, every face — upstream's
/// `CustomEnergyStorage(200000, 2000, 0)`), the placed-clamp Part on its item, and
/// the AIOT's mining half resolved for the mined cell's tool.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(VERTICAL_DIGGER_ENTITY)
        .blocks(&["vertical_digger"])
        .build();
    let block = r.block_key(VERTICAL_DIGGER);
    r.block_container(&block, crate::breakerplacer::breaker_container());
    r.block_energy(&block, digger_battery());
    let item = r.item_key(VERTICAL_DIGGER);
    r.item_part(item, DiggerItemPart);
    let _ = PICKAXE_ITEM.set(r.item_key("minecraft:netherite_pickaxe"));
    if let Err(error) = r.block_entity_part(&kind, DiggerPart) {
        let _ = error;
    }
}

/// The buffer declaration: upstream's `CustomEnergyStorage(200000, 2000, 0)`.
#[must_use]
pub fn digger_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: VERTICAL_DIGGER_CAPACITY,
        max_insert: VERTICAL_DIGGER_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
        facing: None,
    }
}

/// Resolved once in `register`: the mined cell breaks with this tool in the fake
/// player's hand (upstream's `NETHERITE_AIOT`, `WorldUtil.fireFakeHarvestEventsForDropChance`).
static PICKAXE_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The saved state (the walk cursor, the ore flag and the `energy` int)
// ---------------------------------------------------------------------------

/// A saved int, `None` when absent or of another type.
fn int_opt(saved: &Tag, key: &str) -> Option<i32> {
    match saved.get(key) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// Write one int into a saved compound.
fn set_int(saved: &mut Tag, key: &str, value: i32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// The digger and its buffer a saved compound holds. A fresh compound (no cursor
/// keys) reads as not yet started, upstream's `onLoad` state.
pub(crate) fn read_vd(saved: &Tag) -> (VerticalDigger, i32) {
    let state = VerticalDigger {
        check_x: int_opt(saved, "checkx").unwrap_or(0),
        check_y: int_opt(saved, "checky").unwrap_or(VERTICAL_DIGGER_NOT_STARTED),
        check_z: int_opt(saved, "checkz").unwrap_or(0),
        only_ores: int_opt(saved, "ores").unwrap_or(0) != 0,
    };
    let energy = clamp_energy(
        int_opt(saved, "energy").unwrap_or(0),
        VERTICAL_DIGGER_CAPACITY,
    );
    (state, energy)
}

/// Write the digger and its buffer back into a saved compound.
pub(crate) fn write_vd(saved: &mut Tag, state: &VerticalDigger, energy: i32) {
    set_int(saved, "checkx", state.check_x);
    set_int(saved, "checky", state.check_y);
    set_int(saved, "checkz", state.check_z);
    set_int(saved, "ores", i32::from(state.only_ores));
    set_int(
        saved,
        "energy",
        clamp_energy(energy, VERTICAL_DIGGER_CAPACITY),
    );
}

/// The report line the harness parses: the filled slots as `item xN@slot`, the
/// inventory-fill comparator (`TileEntityInventoryBase.getComparatorStrength`), the
/// walk cursor, the ore-only mode, the powered read and the buffer the walk spends
/// from. A cursor that has not started prints as `-,-,-`.
pub(crate) fn line(
    pos: [i32; 3],
    state: &VerticalDigger,
    energy: i32,
    slots: &[Option<(&str, u32)>],
    powered: bool,
    t: i64,
) -> String {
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
    let counts: Vec<u32> = slots
        .iter()
        .map(|slot| slot.map_or(0, |(_, count)| count))
        .collect();
    let check = if state.check_y == VERTICAL_DIGGER_NOT_STARTED {
        "-,-,-".to_owned()
    } else {
        format!("{},{},{}", state.check_x, state.check_y, state.check_z)
    };
    format!(
        "Vertical Digger at {},{},{}: inv {inv} (comparator {}, check {check}, ores {}, powered {}, energy {}/{} FE, t={t})",
        pos[0],
        pos[1],
        pos[2],
        inventory_fill_signal(&counts, DEFAULT_STACK),
        if state.only_ores { "on" } else { "off" },
        if powered { "on" } else { "off" },
        clamp_energy(energy, VERTICAL_DIGGER_CAPACITY),
        VERTICAL_DIGGER_CAPACITY,
    )
}

// ---------------------------------------------------------------------------
// The tick: one mined cell every fifth tick (`serverTick` + `mine()`)
// ---------------------------------------------------------------------------

/// The digger's current half-width: the cells directly above it surveyed for
/// Phantom Boosters, doubled per consecutive booster (`upgradeRange`, re-read on
/// every mining tick upstream).
fn current_range(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> i32 {
    let above: Vec<bool> = (1..=3)
        .map(|dy| {
            level
                .block(host, [pos[0], pos[1] + dy, pos[2]])
                .is_some_and(|key| key.id(host) == PHANTOM_BOOSTER)
        })
        .collect();
    digger_range(&above)
}

/// `TileEntityVerticalDigger.mine()` for the cursor's one cell: survey it (empty,
/// standing, or breakable with its previewed drops), let the pure rule judge the
/// call, and when it breaks, destroy the cell collecting its drops into the slots
/// and charge the mode's FE cost. True when a block broke or the buffer moved.
fn mine_step(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &mut VerticalDigger,
    items: &mut [Option<ItemStack>],
    energy: &mut i32,
) -> bool {
    // The walk's reset runs on the tick whatever the buffer holds (`:106-110`);
    // only then does `mine()` look at the fee (`:141`). The pure rule re-checks
    // the fee, but the survey's preview roll is spent only on a call that can pay.
    let range = current_range(&*host, level, pos);
    let Some((min_y, _)) = level.height(&*host) else {
        return false;
    };
    state.ensure_started(pos[1], min_y, range);
    if state.finished(min_y) || *energy < digger_energy_use(state.only_ores) {
        return false;
    }
    let Some(tool) = PICKAXE_ITEM.get().and_then(|key| ItemStack::new(*key, 1)) else {
        return false;
    };
    let target = [
        pos[0] + state.check_x,
        state.check_y,
        pos[2] + state.check_z,
    ];
    let block_key = level.block(&*host, target);
    let target_id = block_key.map(|key| key.id(&*host)).unwrap_or_default();
    let mut owned_drops: Vec<(String, u32)> = Vec::new();
    let cell = if target_id.is_empty()
        || target_id == "minecraft:air"
        || target_id == "minecraft:cave_air"
        || target_id == "minecraft:void_air"
    {
        DiggerCell::Empty
    } else {
        let standing = match level.block_state(&*host, target) {
            None => true,
            Some(bstate) => {
                // `getDestroySpeed >= 0` (`:149`): a negative speed never breaks.
                let breakable = host
                    .block_states()
                    .destroy_speed(bstate)
                    .is_some_and(|speed| speed >= 0.0);
                !breakable
                    || target_id == "minecraft:water"
                    || target_id == "minecraft:lava"
                    || target_id == "minecraft:bubble_column"
                    // Ore-only mode admits the ore block tags (`isMinable`, `:182`).
                    || (state.only_ores
                        && block_key.is_some_and(|key| {
                            !ORES_TAGS
                                .iter()
                                .any(|tag| host.block_in_tag(key, tag).unwrap_or(false))
                        }))
            }
        };
        if standing {
            DiggerCell::Standing
        } else {
            match level.block_drops(&mut *host, target, Some(&tool), None) {
                Ok(Some(drops)) => {
                    owned_drops = drops
                        .iter()
                        .map(|stack| (stack.item().id(&*host), stack.count()))
                        .collect();
                    DiggerCell::Drops(&[])
                }
                _ => DiggerCell::Standing,
            }
        }
    };
    let drop_refs: Vec<(&str, u32)> = owned_drops
        .iter()
        .map(|(item, count)| (item.as_str(), *count))
        .collect();
    let cell = match cell {
        DiggerCell::Drops(_) => DiggerCell::Drops(&drop_refs),
        other => other,
    };
    let held: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let held_refs: Vec<Option<(&str, u32)>> = held
        .iter()
        .map(|slot| slot.as_ref().map(|(item, count)| (item.as_str(), *count)))
        .collect();
    let step = digger_mine(*energy, state.only_ores, &held_refs, cell, DEFAULT_STACK);
    let mut broke_any = false;
    if step.broke {
        // A refused destroy spends nothing and does not advance (the long-range
        // walk's rule): the cell is retried on the next fifth tick.
        let Ok(Some(collected)) = level.destroy_block(&mut *host, target, true, Some(&tool), true)
        else {
            return false;
        };
        let leftovers = crate::breakerplacer::add_drops(&*host, items, collected);
        for stack in leftovers {
            let _ = level.spawn_item(
                &mut *host,
                f64::from(target[0]) + 0.5,
                f64::from(target[1]) + 0.5,
                f64::from(target[2]) + 0.5,
                stack,
                10,
            );
        }
        *energy = clamp_energy(*energy - step.spent, VERTICAL_DIGGER_CAPACITY);
        broke_any = true;
    }
    if step.advanced {
        state.advance(range);
    }
    broke_any
}

/// One server tick (`serverTick`, `:98-135`): while a neighbour signal powers the
/// digger it rests; on every fifth level tick it mines one cell. True when the
/// saved state, a slot or the buffer changed.
fn tick_vd(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let (before, energy_before) = read_vd(saved);
    let mut state = before;
    let mut energy = energy_before;
    let slots_before: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    if !powered
        && let Some(level) = level
        && let Some(t) = level.game_time(&*host)
        && t % VERTICAL_DIGGER_INTERVAL == 0
    {
        mine_step(host, level, pos, &mut state, items, &mut energy);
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
    let changed = state != before || energy != energy_before || slots_after != slots_before;
    write_vd(saved, &state, energy);
    changed
}

/// `/actuallyadditions ores <pos>`: flip ore-only mode (the GUI button's stand-in,
/// `blocked(no-single-player-mod-screen)`; the auto-split and filter commands'
/// precedent). Answers the new mode.
pub(crate) fn ores_block(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return "no level".to_owned();
    };
    let Some(kind) = level.block(&*host, pos).map(|key| key.id(&*host)) else {
        return "no block".to_owned();
    };
    if kind != VERTICAL_DIGGER {
        return format!(
            "{kind} at {},{},{} has no ore-only mode",
            pos[0], pos[1], pos[2]
        );
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return "no block entity".to_owned();
    };
    let Some(data) = entity.data(&*host) else {
        return "no saved data".to_owned();
    };
    let mut saved = Tag::Compound(data);
    let (mut state, energy) = read_vd(&saved);
    state.only_ores = !state.only_ores;
    write_vd(&mut saved, &state, energy);
    let Tag::Compound(nbt) = saved else {
        return "no saved data".to_owned();
    };
    match entity.replace_data(host, nbt) {
        Ok(_) => format!(
            "ores {kind} at {},{},{}: {}",
            pos[0],
            pos[1],
            pos[2],
            if state.only_ores { "on" } else { "off" }
        ),
        Err(_) => format!(
            "could not set ore-only mode on {kind} at {},{},{}",
            pos[0], pos[1], pos[2]
        ),
    }
}

/// The click: any held stack inserts into the first slot that takes it (the
/// manual-only acceptor: a player may feed, automation may not); an empty hand
/// reads the status. There is no GUI at this pin
/// (`blocked(no-single-player-mod-screen)`) and no redstone toggle on this tile —
/// upstream has no pulse mode here, so a torch is just another held stack.
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != VERTICAL_DIGGER {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let hand = mod_api::ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    crate::breakerplacer::insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Vertical Digger's Part surface: the click, the inventory-fill comparator,
/// and the tick that walks the shaft below.
pub(crate) struct DiggerPart;

#[mod_api::horizon_part]
impl BlockPart for DiggerPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click, None)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(VERTICAL_DIGGER) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(VERTICAL_DIGGER) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for DiggerPart {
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
        if event.entity.items.len() != SLOTS {
            event.entity.items.resize(SLOTS, None);
        }
        let pos = event.pos;
        let level = crate::support::in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_vd(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The digger item's Part: clamp the cursor and buffer an edited item tries to
/// restore (upstream's plain loot carries neither, so this guards a carried
/// compound only).
pub(crate) struct DiggerItemPart;

#[mod_api::horizon_part]
impl ItemPart for DiggerItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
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
        if kind != VERTICAL_DIGGER {
            return;
        }
        let mut saved = Tag::Compound(data);
        let (current, energy) = read_vd(&saved);
        let restored = restored_vertical_digger(
            current.check_x,
            current.check_y,
            current.check_z,
            current.only_ores,
        );
        let restored_energy = clamp_energy(energy, VERTICAL_DIGGER_CAPACITY);
        if restored != current || restored_energy != energy {
            write_vd(&mut saved, &restored, restored_energy);
            if let Tag::Compound(data) = saved {
                let _ = entity.replace_data(host, data);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vertical_digger_declares_nine_manual_slots_and_a_200000_fe_buffer() {
        let battery = digger_battery();
        assert_eq!(battery.capacity, VERTICAL_DIGGER_CAPACITY);
        assert_eq!(battery.max_insert, VERTICAL_DIGGER_MAX_INSERT);
        assert_eq!(battery.max_extract, 0);
        assert!(battery.insert_faces.iter().all(|face| *face));
        assert!(battery.extract_faces.iter().all(|face| !*face));
        let container = crate::breakerplacer::breaker_container();
        assert_eq!(container.slots, SLOTS);
        assert!(
            container.inputs.is_empty(),
            "the acceptor is manual-only (getAcceptor: !automation)"
        );
        assert_eq!(container.outputs, (0..SLOTS).collect::<Vec<_>>());
    }

    #[test]
    fn the_vertical_digger_state_and_buffer_read_back_from_its_compound() {
        // A fresh compound (no keys) is upstream's onLoad state: not started, no FE.
        assert_eq!(
            read_vd(&Tag::Compound(Compound::new())),
            (VerticalDigger::default(), 0)
        );
        let state = VerticalDigger {
            check_x: -1,
            check_y: 87,
            check_z: 2,
            only_ores: true,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_vd(&mut tag, &state, 1950);
        assert_eq!(read_vd(&tag), (state, 1950));
        let mut stale = Tag::Compound(Compound::new());
        write_vd(&mut stale, &state, 999_999);
        assert_eq!(read_vd(&stale).1, VERTICAL_DIGGER_CAPACITY);
        let slots: [Option<(&str, u32)>; SLOTS] = [
            Some(("minecraft:cobblestone", 3)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let line = line([1, 100, 2], &state, 1300, &slots, false, 51);
        assert!(line.contains("Vertical Digger at 1,100,2: inv minecraft:cobblestone x3@0"));
        assert!(line.contains("comparator 1"));
        assert!(line.contains("check -1,87,2"));
        assert!(line.contains("ores on"));
        assert!(line.contains("energy 1300/200000 FE"));
        assert!(line.contains("t=51"));
    }
}
