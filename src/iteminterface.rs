//! The Item Interface and the Hopping Item Interface (`actuallyadditions:item_interface`,
//! `actuallyadditions:hopping_item_interface`, slice 33 / 0.2.35) — the minimal
//! bound-inventory subset.
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityItemInterface.java`,
//! `TileEntityItemInterfaceHopping.java`, `BlockItemInterface{,Hopping}.java`, the jar's
//! blockstates, models, textures, loot tables and crafts; gate log in the evidence dir).
//! Artefact correction to the dispatch shorthand: the interface does **not** bind to a
//! chest by position. It has no inventory of its own — it is a remote access point onto a
//! Laser Relay Item network. `saveDataOnChangeOrWorldStart` (`:245-268`) finds the one
//! adjacent `TileEntityLaserRelayItem` (a second adjacent relay clears the binding), the
//! relay network reports every inventory handler around every relay in the network
//! (`TileEntityLaserRelayItem.getItemHandlersInNetwork`, `:122-147`), and the interface
//! exposes those slots as its own item handler: slot *i* of the interface is slot *i* of
//! the bound handler, insert/extract/getStack forwarded (`:49-112`), with the relays'
//! whitelist checked on every transfer (`:270-278`). The Hopping variant adds an automatic
//! transfer tick (`TileEntityItemInterfaceHopping.serverTick`, `:49-103`): every tenth
//! tick it pulls up to 4 items from the handler above into the proxy, or — with nothing
//! above — every twentieth tick collects the item entities in the column
//! `AABB(x, y+0.5, z, x+1, y+2, z+1)` into the proxy, and pushes up to 4 items from the
//! proxy into the handler its `FACING_HOPPER` faces.
//!
//! Once the Item Laser Relays ship (0.2.71), the interface keeps upstream's exactly-one
//! binding rule: one adjacent item relay is its network (a second relay clears the
//! binding), and the relay network's item handlers are visited in the relays' priority
//! order. With no relay beside it the slice-33 stand-in remains: the one neighbour that
//! answers the pin's `horizon:items` capability (`runtime::interface_binding`). Presenting
//! the network's slots as the interface's own handler through a dynamic proxy provider is
//! still unverified at slice scope (`blocked(no-item-interface-proxy-provider)`), so the
//! interface fronts them through a single pass-through slot: items fed into the slot (by
//! click or automation insert) are forwarded on the next tick into the first network
//! handler that takes them (inventory or relay order), and an unbound interface holds its
//! stack. Remote slot access itself is open at the pin —
//! `LevelRef::capability(&ITEMS, pos, side)` answers a vanilla chest's `WorldlyContainer`
//! sides as readily as a mod container's (the Modern Dynamics / Ender IO conduit
//! precedents), so the bound scan and the insert both run through it. The advanced relay's
//! whitelist filters are empty without its GUI, so the whitelist admits everything. The
//! hopping collect rides the same binding: on its twenty-tick beat it sweeps its column
//! for item entities and adds each whole stack to the slot (the Ranged Collector's route),
//! which the forward leg then puts into the bound inventory; unbound, it collects nothing
//! (the upstream proxy has zero slots then). The pull-from-above, push-to-facing and
//! extract-through-proxy legs have open surfaces (the same capability) but are deferred
//! from this minimal subset.
//!
//! Deviations, each recorded in `notes.md`: with no relay beside it the interface falls
//! back to the one inventory-bearing neighbour (the slice-33 stand-in, kept for the
//! relay-less rigs); the interface holds a one-item pass-through slot instead of
//! presenting the network's slots (no proxy provider, so upstream's per-slot whitelist
//! check and its pull leg are not carried, and the push visits the handlers in priority
//! order); the binding is re-scanned every tick and saved in the compound for the readout
//! (upstream re-finds its relay on change and world start and saves nothing); there is no
//! GUI
//! (`blocked(no-single-player-mod-screen)`): a right click inserts or reads the status.
//! A broken interface keeps nothing (upstream's loot is a plain self-drop on both blocks).
//! Its own craft keys `basic_coil` and `restonia_crystal` (both shipped) and the
//! `#c:dusts/redstone` / `#c:chests/wooden` tags, so it is carried; the hopping craft is
//! the shapeless interface upgrade.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Direction, Host,
    HostTransaction, ITEMS, InteractionResult, ItemPlace, ItemResource, ItemStack, LevelRef,
    LevelSide, ModContainer, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    ItemInterface, hopping_collect_box, hopping_collect_due, interface_binding, restored_interface,
};

/// The Item Interface block (`ActuallyBlocks.ITEM_INTERFACE`).
pub(crate) const INTERFACE: &str = "actuallyadditions:item_interface";
/// The Hopping Item Interface block (`ActuallyBlocks.ITEM_INTERFACE_HOPPING`).
pub(crate) const HOPPING: &str = "actuallyadditions:hopping_item_interface";
/// Their block entity types, qualified by the mod's namespace at registration.
const INTERFACE_ENTITY: &str = "item_interface_block_entity";
const HOPPING_ENTITY: &str = "hopping_item_interface_block_entity";
/// The one pass-through slot (upstream's proxy exposes the bound handler's slots; this
/// subset fronts them through a single slot of its own).
const SLOTS: usize = 1;
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare both blocks: a block entity type and Part each, and the one automation-fed
/// pass-through slot. No energy buffer (neither tile declares FE storage upstream).
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(INTERFACE_ENTITY)
        .blocks(&["item_interface"])
        .build();
    let block = r.block_key(INTERFACE);
    r.block_container(&block, interface_container());
    if let Err(error) = r.block_entity_part(&kind, InterfacePart) {
        let _ = error;
    }
    let kind = r
        .block_entity_type(HOPPING_ENTITY)
        .blocks(&["hopping_item_interface"])
        .build();
    let block = r.block_key(HOPPING);
    r.block_container(&block, interface_container());
    if let Err(error) = r.block_entity_part(&kind, HoppingPart) {
        let _ = error;
    }
}

/// The pass-through slot: automation inserts from every face and takes nothing out (the
/// extract-through-proxy direction has no provider surface in this subset).
#[must_use]
pub fn interface_container() -> ModContainer {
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
// The saved state (the bound neighbour as ints, the stack in items)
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

/// The interface a saved compound holds. A fresh compound (no keys) reads upstream's
/// defaults: unbound (no relay found yet).
pub(crate) fn read_ii(saved: &Tag) -> ItemInterface {
    restored_interface(
        int_opt(saved, "bound").unwrap_or(0),
        int_opt(saved, "bx").unwrap_or(0),
        int_opt(saved, "by").unwrap_or(0),
        int_opt(saved, "bz").unwrap_or(0),
    )
}

/// Write the interface back into a saved compound.
pub(crate) fn write_ii(saved: &mut Tag, state: &ItemInterface) {
    match state.bound {
        Some([x, y, z]) => {
            set_int(saved, "bound", 1);
            set_int(saved, "bx", x);
            set_int(saved, "by", y);
            set_int(saved, "bz", z);
        }
        None => set_int(saved, "bound", 0),
    }
}

/// The report line the harness parses: the pass-through slot as `item xN@0` and the bound
/// neighbour (or `unbound` while no transfer can happen).
pub(crate) fn line(
    pos: [i32; 3],
    state: &ItemInterface,
    slot: Option<(&str, u32)>,
    t: i64,
    hopping: bool,
) -> String {
    let name = if hopping {
        "Hopping Item Interface"
    } else {
        "Item Interface"
    };
    let inv = match slot {
        Some((item, count)) => format!("{item} x{count}@0"),
        None => "empty".to_owned(),
    };
    let bound = match state.bound {
        Some([x, y, z]) => format!("bound {x},{y},{z}"),
        None => "unbound".to_owned(),
    };
    format!(
        "{name} at {},{},{}: inv {inv} ({bound}, t={t})",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The binding scan and the legs through it
// ---------------------------------------------------------------------------

/// What one interface is bound to: upstream's exactly-one adjacent item relay, or - when no
/// relay is beside it - the one inventory the pin exposes (the slice-33 stand-in, kept so a
/// relay-less rig still works).
#[derive(Clone, Copy, Debug)]
enum Bound {
    Relay([i32; 3]),
    Inventory([i32; 3], Direction),
}

impl Bound {
    /// The position the readout names.
    fn pos(self) -> [i32; 3] {
        match self {
            Self::Relay(at) | Self::Inventory(at, _) => at,
        }
    }
}

/// The one adjacent item relay (`TileEntityItemInterface.saveDataOnChangeOrWorldStart`,
/// `:245-268`: a second relay clears the binding entirely), else the one inventory-bearing
/// neighbour under the same exactly-one rule: the interface family itself never counts (the
/// hopping tile excludes `TileEntityItemInterface` neighbours the same way, `:113,134`), and
/// a neighbour counts when the pin's `ITEMS` capability reaches a handler with slots there.
fn scan_bound(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Bound> {
    let mut relays: Vec<[i32; 3]> = Vec::new();
    for side in Direction::ALL {
        let [dx, dy, dz] = side.normal();
        let neighbour = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        let kind = level.block(&*host, neighbour).map(|key| key.id(&*host));
        if kind
            .as_deref()
            .is_some_and(crate::laserrelay::is_item_relay)
        {
            relays.push(neighbour);
        }
    }
    match relays.as_slice() {
        [] => {}
        [relay] => return Some(Bound::Relay(*relay)),
        _ => return None,
    }
    let mut candidates: Vec<([i32; 3], Direction)> = Vec::new();
    let mut positions: Vec<Option<[i32; 3]>> = Vec::new();
    for side in Direction::ALL {
        let [dx, dy, dz] = side.normal();
        let neighbour = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        let kind = level.block(&*host, neighbour).map(|key| key.id(&*host));
        if matches!(kind.as_deref(), Some(INTERFACE) | Some(HOPPING)) {
            positions.push(None);
            continue;
        }
        let has_inventory = level
            .capability(&mut *host, &ITEMS, neighbour, Some(side.opposite()))
            .is_some_and(|handler| handler.size(&mut *host) > 0);
        positions.push(has_inventory.then_some(neighbour));
        if has_inventory {
            candidates.push((neighbour, side));
        }
    }
    let bound = interface_binding(&positions)?;
    candidates
        .into_iter()
        .find(|(neighbour, _)| *neighbour == bound)
        .map(|(at, side)| Bound::Inventory(at, side))
}

/// Forward the pass-through slot into what the interface is bound to. True when anything
/// moved.
fn forward(
    host: &mut dyn ServerHost,
    level: LevelRef,
    bound: Bound,
    items: &mut [Option<ItemStack>],
) -> bool {
    match bound {
        Bound::Relay(relay) => forward_network(host, level, relay, items),
        Bound::Inventory(at, side) => forward_inventory(host, level, at, side, items),
    }
}

/// Forward the pass-through slot into the item relay network (`insertItem` on the proxied
/// slots, `:67-78`): the network's handlers in the interface's order, the first that takes
/// any of the held stack. The advanced relay's filters are empty without its GUI, so the
/// whitelist admits everything (`isWhitelisted`'s default).
fn forward_network(
    host: &mut dyn ServerHost,
    level: LevelRef,
    relay: [i32; 3],
    items: &mut [Option<ItemStack>],
) -> bool {
    let Some(stack) = items.first().and_then(Option::as_ref) else {
        return false;
    };
    if stack.count() == 0 {
        return false;
    }
    let resource = ItemResource::of(stack);
    let count = stack.count();
    let item = stack.item().id(&*host);
    for handler in crate::laserrelay::item_handlers(host, level, relay) {
        // `isWhitelisted(info, stack, output = false)`: the advanced relay's input filter.
        if !crate::laserrelay::relay_allows(&*host, level, handler.relay, &item) {
            continue;
        }
        let Some(capability) = level.capability(
            &mut *host,
            &ITEMS,
            handler.at,
            Some(handler.side.opposite()),
        ) else {
            continue;
        };
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> {
                Ok(capability.insert_any(host, tx, &resource, count))
            })
            .unwrap_or(0);
        if moved == 0 {
            continue;
        }
        if let Some(held) = items.get_mut(0).and_then(Option::take) {
            items[0] = held.shrink(moved);
        }
        return true;
    }
    false
}

/// Forward the pass-through slot into the bound inventory (`insertItem` on the switched
/// handler, `:67-78`): as much of the held stack as the bound inventory takes, in one
/// transaction, and the slot shrinks by exactly what moved. True when anything moved.
fn forward_inventory(
    host: &mut dyn ServerHost,
    level: LevelRef,
    bound: [i32; 3],
    side: Direction,
    items: &mut [Option<ItemStack>],
) -> bool {
    let Some(stack) = items.first().and_then(Option::as_ref) else {
        return false;
    };
    if stack.count() == 0 {
        return false;
    }
    let Some(handler) = level.capability(&mut *host, &ITEMS, bound, Some(side.opposite())) else {
        return false;
    };
    let resource = ItemResource::of(stack);
    let count = stack.count();
    let moved = host
        .transaction(|host, tx| -> Result<u32, ()> {
            Ok(handler.insert_any(host, tx, &resource, count))
        })
        .unwrap_or(0);
    if moved == 0 {
        return false;
    }
    if let Some(held) = items.get_mut(0).and_then(Option::take) {
        items[0] = held.shrink(moved);
    }
    true
}

/// The hopping collect (`:58-95`, narrowed to the bound subset): every alive item entity
/// in the column above whose whole stack the pass-through slot can hold is added to the
/// slot and its entity discarded (the Ranged Collector's whole-stack route, components
/// included). The forward leg then puts it into the bound inventory.
fn collect(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
) {
    let (min, max) = hopping_collect_box(pos);
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return;
    };
    for entity in entities {
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(&*host) else {
            continue;
        };
        if stack.count() == 0 {
            continue;
        }
        let before: Vec<Option<ItemStack>> = items.to_vec();
        let mut trial: Vec<Option<ItemStack>> = before.clone();
        if !crate::breakerplacer::add_drops(&*host, &mut trial, vec![stack]).is_empty() {
            continue;
        }
        if entity.discard(&mut *host) {
            items.clone_from_slice(&trial);
        } else {
            items.clone_from_slice(&before);
        }
    }
}

/// One server tick: re-scan the binding (upstream re-finds its relay on change; the subset
/// re-scans every tick and saves the answer for the readout), collect on the hopping beat
/// while bound, then forward the slot into the bound inventory. Unbound, nothing moves and
/// the stack is held. True when the saved state or the slot changed.
fn tick_ii(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
    hopping: bool,
) -> bool {
    let before = read_ii(saved);
    let mut state = before;
    let slot_before = crate::breakerplacer::slot_text(&*host, items, 0);
    if let Some(level) = level {
        let scanned = scan_bound(host, level, pos);
        state.bound = scanned.map(Bound::pos);
        if hopping
            && state.bound.is_some()
            && hopping_collect_due(level.game_time(&*host).unwrap_or(0))
        {
            collect(host, level, pos, items);
        }
        if let Some(bound) = scanned {
            let _ = forward(host, level, bound, items);
        }
    }
    let slot_after = crate::breakerplacer::slot_text(&*host, items, 0);
    let changed = state != before || slot_after != slot_before;
    write_ii(saved, &state);
    changed
}

/// Insert `held` into the pass-through slot, keeping the caller's own stack (components
/// included) and taking the amount from the hand first so the slot never gains items that
/// were not paid for (the manual route, as the feeder slice does it).
pub(crate) fn insert_from_hand(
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

/// The click: any held stack inserts into the pass-through slot (the tick forwards it,
/// never the click); an empty hand reads the status. There is no GUI at this pin
/// (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != INTERFACE && kind != HOPPING {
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
    insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The shared Part behaviour for both variants; `hopping` gates the collect leg.
fn tick_part(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>, hopping: bool) {
    if event.entity.items.len() != SLOTS {
        event.entity.items.resize(SLOTS, None);
    }
    let pos = event.pos;
    let level = crate::support::in_place_level(host);
    let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let changed = tick_ii(
        host,
        level,
        pos,
        &mut saved,
        &mut event.entity.items,
        hopping,
    );
    if let Tag::Compound(nbt) = saved {
        event.entity.nbt = nbt;
    }
    if !changed {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// The Item Interface's Part surface: the click (insert or status).
pub(crate) struct InterfacePart;

#[mod_api::horizon_part]
impl BlockPart for InterfacePart {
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
impl BlockEntityPart for InterfacePart {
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
        tick_part(host, event, false);
    }
}

/// The Hopping Item Interface's Part surface: the same click, plus the collect beat.
pub(crate) struct HoppingPart;

#[mod_api::horizon_part]
impl BlockPart for HoppingPart {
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
impl BlockEntityPart for HoppingPart {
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
        tick_part(host, event, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interfaces_declare_one_automation_fed_pass_through_slot() {
        let container = interface_container();
        assert_eq!(container.slots, SLOTS);
        assert_eq!(
            container.inputs,
            vec![0],
            "automation feeds the pass-through slot"
        );
        assert!(
            container.outputs.is_empty(),
            "automation takes nothing back out (no proxy provider in this subset)"
        );
        assert!(container.faces.iter().all(|face| face == &vec![0]));
    }

    #[test]
    fn the_interface_state_reads_back_from_its_compound() {
        // A fresh compound (no keys) is upstream's default: no relay found, unbound.
        assert_eq!(
            read_ii(&Tag::Compound(Compound::new())),
            ItemInterface::default()
        );
        let bound = ItemInterface {
            bound: Some([5, 100, 0]),
        };
        let mut tag = Tag::Compound(Compound::new());
        write_ii(&mut tag, &bound);
        assert_eq!(read_ii(&tag), bound);
        write_ii(&mut tag, &ItemInterface::default());
        assert_eq!(
            read_ii(&tag),
            ItemInterface::default(),
            "the cleared flag unbinds (the two-relay rule's saved shape)"
        );
        let text = line([4, 100, 0], &bound, Some(("minecraft:coal", 4)), 51, false);
        assert!(text.contains("Item Interface at 4,100,0: inv minecraft:coal x4@0"));
        assert!(text.contains("bound 5,100,0"));
        assert!(text.contains("t=51"));
        let unbound = line([4, 100, 0], &ItemInterface::default(), None, 52, true);
        assert!(unbound.contains("Hopping Item Interface at 4,100,0: inv empty (unbound"));
    }
}
