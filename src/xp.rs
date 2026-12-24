//! The XP Solidifier (`actuallyadditions:xp_solidifier`, slice 25 / 0.2.27) and the
//! Solidified Experience item (`actuallyadditions:solidified_experience`).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityXPSolidifier.java`,
//! `ItemSolidifiedExperience.java`, `BlockXPSolidifier.java`, `ActuallyBlocks.java:78`, the
//! jar's blockstate, models, loot table and recipe). Two slots and no FE storage: slot 0 is
//! the solidified-XP output, slot 1 the melt input (the only slot automation may feed,
//! `getAcceptor`). Each server tick it banks `amount` into slot 0, then — while it is not
//! redstone-powered — absorbs every experience orb in the ±5 box, banking their points into
//! whole items at 8 points each, then melts slot-1 items back into the bank. The item, used
//! standing or sneaking, grants its points directly (upstream's default `solidXPOrbs` is
//! false, so no orb is ever spawned for the machine to refuse).
//!
//! The gate at pin `11cd443` (notes.md): every surface is open — orb enumeration in a box
//! (`LevelRef::entities_in`, the reconstructor's item half), the orb's type
//! (`EntityRef::kind`), its value (the entity NBT's `Value`, there is no typed orb read),
//! removal (`EntityRef::discard`), the powered stop (`LevelRef::has_neighbor_signal`), slot
//! reads/writes in the tick and the parsed `/actuallyadditions info`/`take` readout.
//!
//! Deviations, each recorded in `notes.md`: slot 0 grows only a solidified stack (upstream
//! grows whatever stack stands there); the GUI button that converts a player's own XP into
//! banked items is `blocked(no-single-player-mod-screen)` like every machine's screen; the
//! `solidXPOrbs` config (spawn a marked orb instead of granting points) has no config
//! surface here and its default is the granted-points path; a broken solidifier does not
//! carry its bank on its item (the break allowlist covers only the earlier machines); its
//! own craft keys on `advanced_coil` and `empowered_diamatine_crystal_block`, which this
//! package does not ship, so it is not carried.

use std::sync::OnceLock;

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, HostSide,
    HostTransaction, InteractionResult, ItemKey, ItemPart, ItemPlace, ItemResource, ItemStack,
    LevelHost, LevelRef, LevelSide, ModContainer, OnBlockPlacedByEvent, Registrar, ServerHost, Tag,
    Text, UseItemEvent,
};

use crate::runtime::{
    XP_SOLIDIFIER_RANGE, XpSolidifier, inventory_signal, restored_xp_solidifier, solidified_use,
};

/// The solidifier block (`ActuallyBlocks.XP_SOLIDIFIER`).
pub(crate) const XP_SOLIDIFIER: &str = "actuallyadditions:xp_solidifier";
/// The item it makes and melts (`ActuallyItems.SOLIDIFIED_EXPERIENCE`).
pub(crate) const SOLIDIFIED_EXPERIENCE: &str = "actuallyadditions:solidified_experience";
/// Its block entity type, qualified by the mod's namespace at registration.
const XP_ENTITY: &str = "xp_solidifier_block_entity";
/// Slot 0: the solidified-XP output.
const OUTPUT_SLOT: usize = 0;
/// Slot 1: the melt input, the one automation acceptor.
const MELT_SLOT: usize = 1;
/// The entity type of the orbs it absorbs.
const EXPERIENCE_ORB: &str = "minecraft:experience_orb";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare the solidifier: its block entity type and Part, its two-slot container (slot 1
/// the only automation input, slot 0 the output), the placed-clamp Part on its block item
/// and the use Part on the solidified item. No energy buffer: upstream declares none.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(XP_ENTITY)
        .blocks(&["xp_solidifier"])
        .build();
    let block = r.block_key(XP_SOLIDIFIER);
    r.block_container(&block, container());

    let block_item = r.item_key(XP_SOLIDIFIER);
    r.item_part(block_item, XpItemPart);
    let solidified = r.item_key(SOLIDIFIED_EXPERIENCE);
    r.item_part(solidified, SolidifiedPart);
    let _ = SOLIDIFIED_ITEM.set(solidified);

    if let Err(error) = r.block_entity_part(&kind, XpPart) {
        let _ = error;
    }
}

/// Resolved once in `register`: the tick mints output stacks by this key.
static SOLIDIFIED_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// The two slots: automation feeds the melt slot from every face and takes the output;
/// players insert by right click.
#[must_use]
pub fn container() -> ModContainer {
    ModContainer {
        slots: 2,
        faces: std::array::from_fn(|_| vec![MELT_SLOT]),
        inputs: vec![MELT_SLOT],
        outputs: vec![OUTPUT_SLOT],
        menu: None,
        facing: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (banked items and points as ints)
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

/// The XP Solidifier a saved compound holds.
pub(crate) fn read_xp(saved: &Tag) -> XpSolidifier {
    XpSolidifier {
        amount: int(saved, "amount").max(0),
        points: int(saved, "points").max(0),
    }
}

/// Write the solidifier back into a saved compound.
pub(crate) fn write_xp(saved: &mut Tag, state: &XpSolidifier) {
    set_int(saved, "amount", state.amount);
    set_int(saved, "points", state.points);
}

/// The report line the harness parses. The comparator is upstream's inventory signal
/// (`TileEntityInventoryBase.getComparatorStrength`), read from the two slot counts.
pub(crate) fn line(
    pos: [i32; 3],
    state: &XpSolidifier,
    out: Option<(&str, u32)>,
    melt_in: Option<(&str, u32)>,
    powered: bool,
    t: i64,
) -> String {
    let show = |slot: Option<(&str, u32)>| match slot {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    let signal = inventory_signal(
        [
            out.map_or(0, |(_, count)| count),
            melt_in.map_or(0, |(_, count)| count),
        ],
        DEFAULT_STACK,
    );
    format!(
        "Experience Solidifier at {},{},{}: banked {} (comparator {signal}, points {}, out {}, in {}, powered {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.amount,
        state.points,
        show(out),
        show(melt_in),
        if powered { "on" } else { "off" },
    )
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// An experience orb's `Value` from its saved entity NBT (a short at this pin; the int and
/// byte spellings a summon may write read the same).
fn orb_value(saved: &Compound) -> i32 {
    match saved.get(&"Value".into()) {
        Some(Tag::Short(value)) => i32::from(*value),
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        Some(Tag::Long(value)) => i32::try_from(*value).unwrap_or(i32::MAX),
        _ => 0,
    }
}

/// What slot `index` holds, as the readout and the pure rules name it: its item id and count.
fn slot_text(host: &dyn Host, items: &[Option<ItemStack>], index: usize) -> Option<(String, u32)> {
    items
        .get(index)
        .and_then(Option::as_ref)
        .map(|stack| (stack.item().id(host), stack.count()))
}

/// One server tick (`serverTick:141-184`, in upstream's order): bank into slot 0, absorb the
/// box's orbs while unpowered, melt slot 1. True when the saved state or a slot changed.
fn tick_xp(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_xp(saved);
    let mut state = before.clone();
    let slots_before: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| slot_text(&*host, items, index))
        .collect();

    // 1. Banked items stack into slot 0 (only a solidified stack grows; see the module doc).
    let slot0 = slot_text(&*host, items, OUTPUT_SLOT);
    let moved = state.bank_to_output(
        slot0
            .as_ref()
            .map(|(item, count)| (item == SOLIDIFIED_EXPERIENCE, *count)),
    );
    if moved > 0 {
        match items.get_mut(OUTPUT_SLOT).and_then(Option::take) {
            None => {
                if let Some(key) = SOLIDIFIED_ITEM.get()
                    && let Some(stack) = ItemStack::new(*key, moved)
                {
                    items[OUTPUT_SLOT] = Some(stack);
                }
            }
            Some(mut stack) => {
                let _ = stack.grow(moved);
                items[OUTPUT_SLOT] = Some(stack);
            }
        }
    }

    // 2. Absorb the orbs in the ±5 box while not redstone-powered.
    if let Some(level) = level {
        let powered = level.has_neighbor_signal(&*host, pos);
        let range = XP_SOLIDIFIER_RANGE as f64;
        let min = [
            f64::from(pos[0]) - range,
            f64::from(pos[1]) - range,
            f64::from(pos[2]) - range,
        ];
        let max = [
            f64::from(pos[0]) + 1.0 + range,
            f64::from(pos[1]) + 1.0 + range,
            f64::from(pos[2]) + 1.0 + range,
        ];
        let mut values = Vec::new();
        if !powered && let Some(entities) = level.entities_in(&*host, min, max) {
            for entity in entities {
                let is_orb = entity
                    .kind(&*host)
                    .is_some_and(|kind| kind.id(&*host) == EXPERIENCE_ORB);
                if !is_orb {
                    continue;
                }
                let Some(nbt) = entity.nbt(&mut *host) else {
                    continue;
                };
                if entity.discard(&mut *host) {
                    values.push(orb_value(&nbt));
                }
            }
        }
        state.absorb_orbs(powered, &values);

        // The comparator mirror reads the inventory signal from the slots as they now stand.
        let counts = [
            slot_text(&*host, items, OUTPUT_SLOT).map_or(0, |(_, count)| count),
            slot_text(&*host, items, MELT_SLOT).map_or(0, |(_, count)| count),
        ];
        crate::support::publish_analog_value(
            host,
            level,
            pos,
            inventory_signal(counts, DEFAULT_STACK),
        );
    }

    // 3. Melt slot-1 solidified items back into the bank.
    if let Some((item, count)) = slot_text(&*host, items, MELT_SLOT)
        && item == SOLIDIFIED_EXPERIENCE
    {
        let melted = state.melt(count);
        if melted > 0
            && let Some(stack) = items.get_mut(MELT_SLOT).and_then(Option::take)
        {
            items[MELT_SLOT] = stack.shrink(melted);
        }
    }

    write_xp(saved, &state);
    let slots_after: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| slot_text(&*host, items, index))
        .collect();
    state != before || slots_after != slots_before
}

// ---------------------------------------------------------------------------
// The click and the harness take
// ---------------------------------------------------------------------------

/// A right click on the solidifier inserts held Solidified Experience into the melt slot;
/// an empty hand reads the status; anything else is refused and never placed. The click is
/// always claimed, as for the press.
fn xp_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != XP_SOLIDIFIER {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if held.item().id(&*host) != SOLIDIFIED_EXPERIENCE {
        let line = format!(
            "{} does not melt; only Solidified Experience goes in slot 1",
            held.item().id(&*host)
        );
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

/// Insert `held` into the melt slot, keeping the caller's own stack (components included)
/// and taking the whole amount from the hand first so the slot never gains items that were
/// not paid for (the press's route).
fn insert_from_hand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let limit = host.max_stack_size(held.item()).unwrap_or(DEFAULT_STACK);
        let existing = entity.item_slot(&*host, MELT_SLOT as u32).ok().flatten();
        let (inserted, after) = match existing {
            None => {
                let count = held.count().min(limit);
                let mut after = held.clone();
                after.set_count(count).map_err(|_| ())?;
                (count, after)
            }
            Some(existing) if existing.is_stackable_with(held) => {
                let room = limit.saturating_sub(existing.count());
                let count = held.count().min(room);
                let mut after = existing;
                let merged = after.count().saturating_add(count);
                after.set_count(merged).map_err(|_| ())?;
                (count, after)
            }
            Some(_) => (0, held.clone()),
        };
        if inserted == 0 {
            return Ok(0);
        }
        let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), inserted);
        if taken != inserted {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, MELT_SLOT as u32, Some(after))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(inserted)
    })
    .unwrap_or(0)
}

/// `/actuallyadditions take <pos> <slot>`: move a whole stack out of a solidifier slot into
/// the acting player's inventory, components intact (the GUI output slot, which
/// `blocked(no-single-player-mod-screen)` keeps closed). One transaction: the slot pays the
/// full stack or nothing moves.
pub(crate) fn take_block(host: &mut dyn ServerHost, pos: [i32; 3], slot: u32) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return "no level".to_owned();
    };
    let Some(kind) = level.block(&*host, pos).map(|key| key.id(&*host)) else {
        return "no block".to_owned();
    };
    if kind != XP_SOLIDIFIER {
        return format!(
            "{kind} at {},{},{} has no take slot",
            pos[0], pos[1], pos[2]
        );
    }
    let Some(player) = host.players().acting_player() else {
        return "no acting player".to_owned();
    };
    let source = ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot: slot as usize,
    };
    let Some(resource) = source.resource(&mut *host) else {
        return format!("slot {slot} at {},{},{} is empty", pos[0], pos[1], pos[2]);
    };
    let count = source.amount(&mut *host);
    let taken_id = resource
        .to_stack(1)
        .map(|stack| stack.item().id(&*host))
        .unwrap_or_default();
    let uuid = player.uuid();
    let moved = host.transaction(|host, tx| -> Result<i32, ()> {
        if source.extract(host, tx, &resource, count) != count {
            return Err(());
        }
        for slot in 0..36 {
            let place = ItemPlace::PlayerSlot { player: uuid, slot };
            if place.insert(host, tx, &resource, count) == count {
                return Ok(slot);
            }
        }
        Err(())
    });
    match moved {
        Ok(player_slot) => format!(
            "took {taken_id} x{count} from {kind} at {},{},{} slot {slot} into player slot {player_slot}",
            pos[0], pos[1], pos[2]
        ),
        _ => format!(
            "could not take slot {slot} at {},{},{} into the player's inventory",
            pos[0], pos[1], pos[2]
        ),
    }
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The solidifier: it ticks, a click feeds the melt slot, and a comparator reads its
/// inventory fill.
pub(crate) struct XpPart;

#[mod_api::horizon_part]
impl BlockPart for XpPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        xp_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        xp_click(host, event.click, None)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(XP_SOLIDIFIER) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(XP_SOLIDIFIER) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for XpPart {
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
        if event.entity.items.len() != 2 {
            event.entity.items.resize(2, None);
        }
        let pos = event.pos;
        let level = crate::support::in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_xp(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The solidifier item's Part: clamp the bank and points an edited item tries to restore.
pub(crate) struct XpItemPart;

#[mod_api::horizon_part]
impl ItemPart for XpItemPart {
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
        if kind != XP_SOLIDIFIER {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_xp(&saved);
        let restored = restored_xp_solidifier(current.amount, current.points);
        if restored != current {
            write_xp(&mut saved, &restored);
            if let Tag::Compound(data) = saved {
                let _ = entity.replace_data(host, data);
            }
        }
    }
}

/// The solidified item's Part: a use grants its points (the whole stack's when sneaking),
/// spending the items unless the player is creative (`ItemSolidifiedExperience.use` at the
/// default config, which grants points instead of spawning an orb).
pub(crate) struct SolidifiedPart;

#[mod_api::horizon_part]
impl ItemPart for SolidifiedPart {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let sneaking = player.entity().is_shift_key_down(&*host).unwrap_or(false);
        let creative = player.is_creative(&*host).unwrap_or(false);
        let (points, consumed) = solidified_use(event.stack.count(), sneaking, creative);
        if points <= 0 {
            return None;
        }
        if consumed > 0 {
            let hand = ItemPlace::PlayerHand {
                player: event.player,
                hand: event.hand,
            };
            let resource = ItemResource::of(event.stack);
            let took = host.transaction(|host, tx| -> Result<u32, ()> {
                let taken = hand.extract(&mut *host, tx, &resource, consumed);
                if taken != consumed {
                    Err(())
                } else {
                    Ok(taken)
                }
            });
            if took.is_err() {
                return None;
            }
        }
        let _ = player.give_experience_points(&mut *host, points as u32);
        Some(InteractionResult::Success)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_xp_solidifier_declares_two_slots_with_the_melt_slot_as_the_only_input() {
        let container = container();
        assert_eq!(container.slots, 2);
        assert_eq!(container.inputs, vec![MELT_SLOT]);
        assert_eq!(container.outputs, vec![OUTPUT_SLOT]);
        assert!(container.faces.iter().all(|face| face == &vec![MELT_SLOT]));
        assert_eq!(crate::runtime::SOLID_XP_AMOUNT, 8);
        assert_eq!(XP_SOLIDIFIER_RANGE, 5);
    }

    #[test]
    fn the_xp_solidifier_state_reads_back_from_its_compound() {
        let state = XpSolidifier {
            amount: 2,
            points: 3,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_xp(&mut tag, &state);
        assert_eq!(read_xp(&tag), state);
        let line = line(
            [1, 100, 2],
            &state,
            Some((SOLIDIFIED_EXPERIENCE, 2)),
            None,
            false,
            51,
        );
        assert!(line.contains("Experience Solidifier at 1,100,2: banked 2"));
        assert!(line.contains("comparator 1"));
        assert!(line.contains("points 3"));
        assert!(line.contains("out actuallyadditions:solidified_experience x2"));
        assert!(line.contains("in empty"));
        assert!(line.contains("powered off"));
        assert!(line.contains("t=51"));
    }

    #[test]
    fn an_orb_value_reads_from_its_compound_in_any_integer_spelling() {
        for (tag, want) in [
            (Tag::Short(17), 17),
            (Tag::Int(37), 37),
            (Tag::Byte(3), 3),
            (Tag::Long(1_000), 1_000),
        ] {
            let mut saved = Compound::new();
            saved.insert("Value".into(), tag);
            assert_eq!(orb_value(&saved), want);
        }
        assert_eq!(orb_value(&Compound::new()), 0);
    }
}
