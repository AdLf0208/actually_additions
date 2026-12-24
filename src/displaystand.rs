//! The Display Stand (`actuallyadditions:display_stand`, slice 48 / 0.2.49).
//!
//! Read from `TileEntityDisplayStand.java` and `BlockDisplayStand.java` (upstream
//! `cd9d9c63`). One slot with a stack limit of one and a
//! `CustomEnergyStorage(80000, 1000, 0)` declared through the pin's `horizon:energy`
//! capability; a right click puts one held item in, and an empty hand takes it out.
//! It is the stand the Empowerer reads three blocks out in the four horizontal
//! directions: upstream's `TileEntityEmpowerer.getNearbyStands` tests
//! `instanceof TileEntityDisplayStand`, which is what this block now is (slice 48
//! replaces the earlier deviation where the Empowerer's own block stood in).
//!
//! The `IDisplayStandItem` per-tick behaviour (a displayed item's own update) is
//! not ported, and there is no renderer for the displayed item; both are recorded
//! in `notes.md`. The slot's item is visible in the `/actuallyadditions info`
//! line and to the Empowerer's stand readout.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockPart, Compound, HostTransaction,
    InteractionResult, ItemPlace, ItemResource, ItemStack, LevelRef, LevelSide, ModContainer,
    Registrar, ServerHost, Text,
};

/// The display stand block (`ActuallyBlocks.DISPLAY_STAND`, `BlockDisplayStand(false)`).
pub(crate) const DISPLAY_STAND: &str = "actuallyadditions:display_stand";
/// Its block entity type, qualified by the mod's namespace at registration.
pub(crate) const DISPLAY_STAND_ENTITY: &str = "display_stand_block_entity";
/// `TileEntityDisplayStand`'s one slot (`super(..., 1)`).
const SLOT: usize = 0;
/// Upstream's `super(..., 1)`.
const SLOTS: usize = 1;

/// Declare the Display Stand: its block entity type and Part, the one slot and the
/// stand's own energy buffer (`CustomEnergyStorage(80000, 1000, 0)`).
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(DISPLAY_STAND_ENTITY)
        .blocks(&["display_stand"])
        .build();
    let block = r.block_key(DISPLAY_STAND);
    r.block_container(&block, container());
    // The stand's FE is what the Empowerer's four stands pay their share from.
    r.block_energy(&block, crate::empowerer::stand_battery());
    // A broken stand keeps its FE on its own item (the same carrier as the machines).
    let item = r.item_key(DISPLAY_STAND);
    r.item_part(item, crate::support::MachineItemPart);
    crate::support::note_display_stand_item(item);
    if let Err(error) = r.block_entity_part(&kind, DisplayStandPart) {
        let _ = error;
    }
}

/// One slot every face reaches: upstream's stand has no sided acceptor, and
/// automation may both fill and empty it (`getMaxStackSize` is 1).
#[must_use]
pub fn container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| vec![SLOT]),
        inputs: vec![SLOT],
        outputs: vec![SLOT],
        menu: None,
        facing: None,
    }
}

/// What one click did, for the status line and for a testable readout.
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != DISPLAY_STAND {
        return None;
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let slot = host
        .block_entity(level, pos)
        .and_then(|entity| entity.item_slot(&*host, SLOT as u32).ok().flatten());
    let slot_id = slot.as_ref().map(|stack| stack.item().id(&*host));
    let held = held.filter(|stack| stack.count() > 0);
    let held_id = held.map(|stack| stack.item().id(&*host));
    match crate::runtime::stand_click(slot_id.as_deref(), held_id.as_deref()) {
        crate::runtime::StandClick::Insert => {
            if let Some(held) = held {
                insert_one(host, level, pos, held, &hand);
            }
        }
        crate::runtime::StandClick::Take => {
            take_one(host, level, pos, &hand);
        }
        crate::runtime::StandClick::Read => {
            let line = crate::support::status_line(host, pos);
            if let Some(player) = host.player(click.player) {
                let _ = player.action_bar(host, Text::literal(line));
            }
        }
        crate::runtime::StandClick::Refuse => {}
    }
    Some(InteractionResult::Success)
}

/// Put exactly one item from the hand into the empty slot, taking it from the
/// hand first so the slot never gains what the player did not pay.
fn insert_one(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        if entity
            .item_slot(&*host, SLOT as u32)
            .map_err(|_| ())?
            .is_some()
        {
            return Ok(0);
        }
        let mut one = held.clone();
        one.set_count(1).map_err(|_| ())?;
        if hand.extract(&mut *host, tx, &ItemResource::of(held), 1) != 1 {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, SLOT as u32, Some(one))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(1)
    })
    .unwrap_or(0)
}

/// Move the slot's stack into the player's hand (or their inventory when the
/// hand is full, vanilla's `ItemAccess.insert` rule).
fn take_one(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], hand: &ItemPlace) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let Some(stack) = entity.item_slot(&*host, SLOT as u32).map_err(|_| ())? else {
            return Ok(0);
        };
        let count = stack.count();
        let taken = hand.insert(&mut *host, tx, &ItemResource::of(&stack), count);
        if taken == 0 {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, SLOT as u32, stack.shrink(taken))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(taken)
    })
    .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// The Part
// ---------------------------------------------------------------------------

/// The Display Stand's Part: the click and the block entity.
pub(crate) struct DisplayStandPart;

#[mod_api::horizon_part]
impl BlockPart for DisplayStandPart {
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
}

#[mod_api::horizon_part]
impl BlockEntityPart for DisplayStandPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stand_holds_one_stack_reachable_from_every_face() {
        let container = container();
        assert_eq!(container.slots, 1, "upstream's super(..., 1)");
        assert_eq!(container.inputs, vec![SLOT]);
        assert_eq!(
            container.outputs,
            vec![SLOT],
            "automation may empty it: the slot has no sided remover"
        );
        assert_eq!(container.faces[0], vec![SLOT]);
        assert_eq!(container.faces[5], vec![SLOT], "every face, not just one");
    }
}
