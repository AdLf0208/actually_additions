//! The Feeder (`actuallyadditions:feeder`, slice 32 / 0.2.34) — the minimal
//! wheat-fed-cow subset.
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityFeeder.java`, `BlockFeeder.java`,
//! `ContainerFeeder.java`, the jar's blockstate, models, textures, loot table and craft).
//! One slot and **no FE storage**: the tile extends the shared inventory tile with a
//! single stack and never touches an energy buffer, and its server tick never reads
//! redstone either — there is no FE cost and no powered gate to port. Every tick its
//! timer climbs toward 100; once full, and only while the slot holds something, it
//! surveys the animals in `AABB(pos).inflate(5)` and, while at least two but fewer
//! than thirty stand in range, feeds the first feedable one: `Animal.setInLove(null)`
//! (the love timer to 600, heart particles) and one item shrunk from the slot, the
//! timer reset to 0. `canBeFed` is an adult (`getAge() == 0`), not-in-love animal
//! whose food the held item is (`animal.isFood(stack)`), with a tamed-horse
//! golden-apple/carrot branch. The comparator output lerps the last scan's animal
//! count over the threshold of 30 into 0..15. Automation may insert into the slot
//! but never extract (`getRemover` is `!automation`); a player may take by hand.
//!
//! The gate at pin `11cd443` (gate log in the evidence dir): the survey rides
//! `LevelRef::entities_in` over the inflated box (`xp.rs` precedent), narrowed to
//! the pin's own vanilla `Animal` kind list (`runtime::feeder_animal_kind`, from
//! `entity_nbt::is_animal`) because the pin has no animal-class query —
//! `blocked(no-animal-class-enumeration)` for modded animals. Age and love read
//! from the entity's saved compound (`EntityRef::nbt`, the XP orb precedent; the
//! pin saves `Age`/`InLove` on every Animal). There is no typed `setInLove` in
//! the SDK — `blocked(no-set-in-love-surface)` as a typed call — so the feed
//! writes `InLove = 600` through `EntityRef::merge_nbt` (the pin reloads the mob
//! from the merged compound, `/data merge entity` semantics) and broadcasts
//! entity event 18 for the hearts, which is exactly `setInLove`'s saved effect.
//! The general `isFood` test likewise has no pin surface
//! (`blocked(no-animal-is-food-surface)`), so the subset names its own pair: a cow
//! fed wheat. One correction to the dispatch shorthand: upstream's feed sets love
//! and spawns hearts — it does **not** heal, so health is parsed unchanged in the
//! e2e and the exact rise proved is `InLove` 0 -> 600 on exactly one cow.
//!
//! Deviations, each recorded in `notes.md`: only cows fed wheat (sheep/pig/chicken
//! foods, the tamed-horse branch and modded animals are not ported); the animal
//! count is saved in the block entity compound (upstream saves it only in the sync
//! payload, so a reloaded feeder restarts its count there and resumes it here);
//! there is no GUI (`blocked(no-single-player-mod-screen)`): a right click inserts
//! or reads the status, and `/actuallyadditions take` is the harness slot route.
//! A broken feeder keeps nothing (upstream's loot is a plain self-drop: no energy
//! component exists to copy and the slot spills as usual). Its own craft keys
//! `wood_casing`, which this package does not ship, so it is not carried.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, HostTransaction,
    InteractionResult, ItemPlace, ItemResource, ItemStack, LevelHost, LevelRef, LevelSide,
    ModContainer, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    FEEDER_LOVE_TICKS, FEEDER_RANGE, Feeder, feeder_animal_kind, feeder_comparator,
    feeder_count_gate, feeder_feedable, restored_feeder,
};

/// The feeder block (`ActuallyBlocks.FEEDER`, "Automatic Feeder").
pub(crate) const FEEDER: &str = "actuallyadditions:feeder";
/// Its block entity type, qualified by the mod's namespace at registration.
const FEEDER_ENTITY: &str = "feeder_block_entity";
/// `TileEntityFeeder`'s one slot (`super(..., 1)`, `:50`).
const SLOTS: usize = 1;
/// The animal in the minimal subset (`canBeFed`'s `isFood` narrowed to cow+wheat
/// in `runtime::feeder_feedable`).
const COW: &str = "minecraft:cow";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare it: a block entity type and Part, the one automation-fed slot (automation
/// never extracts — `getRemover` returns `!automation`), and **no energy buffer**
/// (the tile has no FE storage upstream).
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(FEEDER_ENTITY)
        .blocks(&["feeder"])
        .build();
    let block = r.block_key(FEEDER);
    r.block_container(&block, feeder_container());
    if let Err(error) = r.block_entity_part(&kind, FeederPart) {
        let _ = error;
    }
}

/// The feeder's one slot: automation inserts from every face and takes nothing out
/// (`getRemover` `(slot, automation) -> !automation`, `:110-112`).
#[must_use]
pub fn feeder_container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| vec![0]),
        inputs: vec![0],
        outputs: Vec::new(),
        menu: None,
        facing: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (timer and last animal count as ints, the stack in items)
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

/// The feeder a saved compound holds, clamped as a restored state must be. A fresh
/// compound (no keys) reads as upstream's defaults: no timer, no animals counted.
pub(crate) fn read_fd(saved: &Tag) -> Feeder {
    restored_feeder(
        int_opt(saved, "timer").unwrap_or(0),
        int_opt(saved, "animals").unwrap_or(0),
    )
}

/// Write the feeder back into a saved compound.
pub(crate) fn write_fd(saved: &mut Tag, state: &Feeder) {
    set_int(saved, "timer", state.timer);
    set_int(saved, "animals", state.animals);
}

/// The report line the harness parses: the one filled slot as `item xN@0`, the
/// animals-over-threshold comparator, the last scan's count and the timer the
/// next scan waits on.
pub(crate) fn line(pos: [i32; 3], state: &Feeder, slot: Option<(&str, u32)>, t: i64) -> String {
    let inv = match slot {
        Some((item, count)) => format!("{item} x{count}@0"),
        None => "empty".to_owned(),
    };
    format!(
        "Feeder at {},{},{}: inv {inv} (comparator {}, animals {}, timer {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        feeder_comparator(state.animals),
        state.animals,
        state.timer,
    )
}

// ---------------------------------------------------------------------------
// The tick: one survey every hundredth tick while the slot holds food
// ---------------------------------------------------------------------------

/// One int out of an entity's saved compound (`Age` / `InLove` on an Animal).
fn entity_int(host: &mut dyn ServerHost, entity: mod_api::EntityRef, key: &str) -> Option<i32> {
    let nbt = entity.nbt(&mut *host)?;
    // `Compound` is keyed by JavaString; `Tag::get(&str)` is the string-keyed read.
    match Tag::Compound(nbt).get(key) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// Feed one cow into love (`feedAnimal`, `:114-122`): write the love timer through
/// the entity's saved data and broadcast the hearts event. True when the write took.
fn feed_cow(host: &mut dyn ServerHost, entity: mod_api::EntityRef) -> bool {
    let mut patch = Compound::new();
    patch.insert("InLove".into(), Tag::Int(FEEDER_LOVE_TICKS));
    if !entity.merge_nbt(&mut *host, patch) {
        return false;
    }
    // `Animal.setInLove`'s entity event 18 is the hearts burst in the client.
    let _ = entity.broadcast_event(&mut *host, 18);
    true
}

/// One server tick (`serverTick`, `:82-107`): the timer climbs; on a full timer with
/// food in the slot, survey the inflated box, refresh the count, and — inside the
/// count gate — feed the first feedable cow with wheat, shrinking the slot by one
/// and resetting the timer. True when the saved state or the slot changed.
fn tick_fd(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_fd(saved);
    let mut state = before;
    let slot_before = crate::breakerplacer::slot_text(&*host, items, 0);
    state.tick_timer();
    if state.scan_due()
        && let Some(level) = level
        && let Some(stack) = items.first().and_then(Option::as_ref)
        && stack.count() > 0
    {
        let item_id = stack.item().id(&*host);
        let range = f64::from(FEEDER_RANGE);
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
        if let Some(entities) = level.entities_in(&*host, min, max) {
            let mut kinds: Vec<(mod_api::EntityRef, String)> = Vec::new();
            for entity in entities {
                if let Some(kind) = entity.kind(&*host).map(|kind| kind.id(&*host)) {
                    kinds.push((entity, kind));
                }
            }
            state.animals = kinds
                .iter()
                .filter(|(_, kind)| feeder_animal_kind(kind))
                .count() as i32;
            if feeder_count_gate(state.animals) {
                for (entity, kind) in &kinds {
                    if *kind != COW {
                        continue;
                    }
                    let age = entity_int(&mut *host, *entity, "Age");
                    let in_love = entity_int(&mut *host, *entity, "InLove");
                    if !feeder_feedable(kind, &item_id, age, in_love) {
                        continue;
                    }
                    if feed_cow(&mut *host, *entity)
                        && let Some(held) = items.get_mut(0).and_then(Option::take)
                    {
                        items[0] = held.shrink(1);
                        state.reset_after_feed();
                    }
                    break;
                }
            }
        }
    }
    if let Some(level) = level {
        crate::support::publish_analog_value(host, level, pos, feeder_comparator(state.animals));
    }
    let slot_after = crate::breakerplacer::slot_text(&*host, items, 0);
    let changed = state != before || slot_after != slot_before;
    write_fd(saved, &state);
    changed
}

/// Insert `held` into the one slot, keeping the caller's own stack (components
/// included) and taking the amount from the hand first so the slot never gains
/// items that were not paid for (the manual route: the slot accepts any stack,
/// as upstream's GUI slot does — the acceptor is ACCEPT_TRUE upstream).
fn insert_from_hand_feeder(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let limit = host
            .max_stack_size(held.item())
            .unwrap_or(DEFAULT_STACK)
            .min(DEFAULT_STACK);
        let existing = entity.item_slot(&*host, 0).map_err(|_| ())?;
        let (inserted, after) = match existing {
            None => {
                let count = held.count().min(limit);
                if count == 0 {
                    return Ok(0);
                }
                let mut after = held.clone();
                after.set_count(count).map_err(|_| ())?;
                (count, after)
            }
            Some(existing) if existing.is_stackable_with(held) => {
                let room = limit.saturating_sub(existing.count());
                let count = held.count().min(room);
                if count == 0 {
                    return Ok(0);
                }
                let mut after = existing;
                let merged = after.count().saturating_add(count);
                after.set_count(merged).map_err(|_| ())?;
                (count, after)
            }
            Some(_) => return Ok(0),
        };
        let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), inserted);
        if taken != inserted {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, 0, Some(after))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(inserted)
    })
    .unwrap_or(0)
}

/// The click: any held stack inserts into the one slot (the food is spent by the
/// tick, never by the click); an empty hand reads the status. There is no GUI at
/// this pin (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != FEEDER {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    insert_from_hand_feeder(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The feeder's Part surface: the click (insert or status) and the
/// animals-over-threshold comparator.
pub(crate) struct FeederPart;

#[mod_api::horizon_part]
impl BlockPart for FeederPart {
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
        if level.state_block(event.state) == Some(FEEDER) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(FEEDER) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FeederPart {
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
        let changed = tick_fd(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_feeder_declares_one_automation_fed_slot_and_no_output() {
        let container = feeder_container();
        assert_eq!(container.slots, SLOTS);
        assert_eq!(
            container.inputs,
            vec![0],
            "automation feeds the one slot (:50)"
        );
        assert!(
            container.outputs.is_empty(),
            "automation never takes food back (getRemover !automation, :110-112)"
        );
        assert!(container.faces.iter().all(|face| face == &vec![0]));
    }

    #[test]
    fn the_feeder_state_reads_back_from_its_compound_and_clamps() {
        // A fresh compound (no keys) is upstream's defaults: no timer, no scan yet.
        assert_eq!(read_fd(&Tag::Compound(Compound::new())), Feeder::default());
        let state = Feeder {
            timer: 37,
            animals: 2,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_fd(&mut tag, &state);
        assert_eq!(read_fd(&tag), state);
        let mut stale = Tag::Compound(Compound::new());
        write_fd(
            &mut stale,
            &Feeder {
                timer: 999,
                animals: -4,
            },
        );
        assert_eq!(
            read_fd(&stale),
            Feeder {
                timer: 100,
                animals: 0
            },
            "an edited compound cannot start past the scan period"
        );
        let line = line([1, 100, 2], &state, Some(("minecraft:wheat", 4)), 51);
        assert!(line.contains("Feeder at 1,100,2: inv minecraft:wheat x4@0"));
        assert!(line.contains("comparator 1"));
        assert!(line.contains("animals 2"));
        assert!(line.contains("timer 37"));
        assert!(line.contains("t=51"));
    }
}
