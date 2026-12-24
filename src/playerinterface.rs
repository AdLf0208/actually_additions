//! The Player Interface (`actuallyadditions:player_interface`, slice 34 / 0.2.36) — the
//! minimal bound-to-online-player subset.
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityPlayerInterface.java`,
//! `BlockPlayerInterface.java`, `PlayerInterfaceHud.java`, the jar's blockstate, models,
//! texture, loot table and craft; gate log in the evidence dir). Upstream the tile has
//! **no inventory of its own**: `setPlacedBy` (`BlockPlayerInterface:48-60`) binds it to
//! the placer (`connectedPlayer` UUID + name, only while unbound), `getPlayer`
//! (`TileEntityPlayerInterface:46-56`) finds that player in the same level within
//! `range` (32, doubled per Phantom Booster above), and `getItemHandler` (`:59-73`)
//! then fronts the player's whole inventory (`PlayerInvWrapper`) on every face —
//! automation inserts and extracts go straight into the player. While unbound, offline
//! or out of range the handler is null and nothing moves. The tile also carries a
//! 30,000/50/0 FE buffer (`:34`) whose server tick (`:81-117`) charges each count-1
//! stack in the bound player's inventory that accepts item energy, spending the buffer
//! by exactly what the items received. The binding is saved to the world but never onto
//! the broken item (the `SAVE_BLOCK` exclusion, `:124-139`), so a broken interface
//! comes back unbound; its loot is a plain self-drop.
//!
//! The gate at pin `11cd443` (gate log): the placed-by hook names the placer
//! (`hook:on_block_placed_by`, the rftoolsutility tank precedent), `online_players` +
//! `PlayerRef::uuid` find the bound player (the `getPlayerByUUID` same-level list),
//! `EntityRef::position` feeds the range rule, and the `ENTITY_ITEMS` capability
//! answers a player's inventory to `insert_any` in a transaction (the toolbelt /
//! refined-storage precedents) — all open. Presenting the player's slots as the block's
//! own automation handler through a forwarding provider is unverified at slice scope
//! (`blocked(no-player-interface-proxy-provider)`), so this subset fronts the player
//! through one pass-through slot, as slice 33 did for the Item Interface: items fed
//! into the slot (click or automation insert) are forwarded into the bound player's
//! inventory on the tick while the player is online and in range, and held while
//! unbound, offline or away. The charge leg rides the same tick: while bound and in
//! range, each count-1 slot is offered the buffer through the pin's item-energy
//! capability at its `ItemPlace::PlayerSlot`, and the saved buffer is spent by exactly
//! what the items took. No energy item ships in this package, so that leg is proven by
//! its pure rules only (`blocked(no-energy-item-shipped)` in game).
//!
//! Deviations, each recorded in `notes.md`: one pass-through slot instead of the
//! player's slots presented directly (no proxy provider, and no extract leg back out
//! of the player); the range compared squared — upstream compares squared distance to
//! the bare range (`:50`, effective radius ~5.66) where its sibling phantom face
//! squares both sides (`TileEntityPhantomface:169`), the internal inconsistency this
//! port fixes rather than reproduces (`runtime::player_in_range`); no Phantom Booster
//! doubling (`blocked(no-phantom-booster)`, unshipped); no GUI
//! (`blocked(no-single-player-mod-screen)`): a right click inserts or reads the status.
//! A broken interface keeps nothing (upstream's plain self-drop; the binding never
//! travels). Its own craft keys `ender_casing`, `advanced_coil` and
//! `empowered_diamatine_crystal`, none of which this package ships, so it is not carried.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, ENTITY_ITEMS, Host,
    HostTransaction, ITEM_ENERGY, InteractionResult, ItemPlace, ItemResource, ItemStack, LevelRef,
    LevelSide, ModContainer, ModEnergyBuffer, OnBlockPlacedByEvent, PlayerRef, Registrar,
    ServerHost, Tag, Text,
};

use crate::runtime::{
    PLAYER_INTERFACE_RANGE, PlayerInterface, charge_eligible, player_in_range,
    player_interface_bound, player_slot_number, player_uuid_parts, restored_player_interface,
};

/// The Player Interface block (`ActuallyBlocks.PLAYER_INTERFACE`).
pub(crate) const PLAYER_INTERFACE: &str = "actuallyadditions:player_interface";
/// Its block entity type, qualified by the mod's namespace at registration.
const PLAYER_ENTITY: &str = "player_interface_block_entity";
/// The one pass-through slot (upstream fronts the player's slots directly; this subset
/// fronts them through a single slot of its own).
const SLOTS: usize = 1;
/// The buffer energy key in the saved compound (the pin's block-energy amount).
const ENERGY_KEY: &str = "energy";

/// Declare the block: a block entity type and Part, the one automation-fed pass-through
/// slot, the 30,000/50/0 FE buffer, and the item Part that binds the placer on placement.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(PLAYER_ENTITY)
        .blocks(&["player_interface"])
        .build();
    let block = r.block_key(PLAYER_INTERFACE);
    r.block_container(&block, player_container());
    r.block_energy(&block, player_battery());
    let item = r.item_key(PLAYER_INTERFACE);
    r.item_part(item, PlayerInterfacePart);
    if let Err(error) = r.block_entity_part(&kind, PlayerInterfacePart) {
        let _ = error;
    }
}

/// The pass-through slot: automation inserts from every face and takes nothing out (the
/// extract-through-proxy direction has no provider surface in this subset).
#[must_use]
pub fn player_container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| vec![0]),
        inputs: vec![0],
        outputs: Vec::new(),
        menu: None,
        facing: None,
    }
}

/// The buffer: upstream's `CustomEnergyStorage(30000, 50, 0)`.
#[must_use]
pub fn player_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: 30_000,
        max_insert: 50,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
        facing: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (the bound player as two Longs, the name, the buffer int)
// ---------------------------------------------------------------------------

/// A saved `Long`, `None` when absent or of another type.
fn long_opt(saved: &Tag, key: &str) -> Option<i64> {
    match saved.get(key) {
        Some(Tag::Long(value)) => Some(*value),
        _ => None,
    }
}

/// A saved int, `None` when absent or of another type.
fn int_opt(saved: &Tag, key: &str) -> Option<i32> {
    match saved.get(key) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// The interface a saved compound holds. A fresh compound (no keys) reads upstream's
/// default: unbound (no placer yet).
pub(crate) fn read_pi(saved: &Tag) -> PlayerInterface {
    restored_player_interface(
        long_opt(saved, "pphi").unwrap_or(0),
        long_opt(saved, "pplo").unwrap_or(0),
    )
}

/// The bound player's saved name (the HUD's readout; empty while unbound).
pub(crate) fn read_pi_name(saved: &Tag) -> String {
    match saved.get("pname") {
        Some(Tag::String(name)) => name.to_string_lossy().to_owned(),
        _ => String::new(),
    }
}

/// The saved buffer amount (the block-energy int, clamped at zero).
pub(crate) fn read_pi_energy(saved: &Tag) -> u32 {
    int_opt(saved, ENERGY_KEY).unwrap_or(0).max(0) as u32
}

/// Write the binding into a saved compound: the uuid's two halves and the name.
/// An unbound state writes zeroes, so a cleared binding reads unbound on restore.
pub(crate) fn write_pi(saved: &mut Tag, state: &PlayerInterface, name: &str) {
    let (hi, lo) = match state.bound {
        Some(uuid) => player_uuid_parts(uuid),
        None => (0, 0),
    };
    if let Tag::Compound(nbt) = saved {
        nbt.insert("pphi".into(), Tag::Long(hi));
        nbt.insert("pplo".into(), Tag::Long(lo));
        nbt.insert("pname".into(), Tag::String(name.into()));
    }
}

/// Write the buffer amount back without touching the binding keys beside it.
fn write_pi_energy(saved: &mut Tag, energy: u32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(
            ENERGY_KEY.into(),
            Tag::Int(energy.min(i32::MAX as u32) as i32),
        );
    }
}

/// Whether the bound player can be reached right now, upstream's `getPlayer` answer:
/// unbound (no placer), offline (not in this level's player list), away (online but
/// past the range), or live.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlayerReach {
    /// No placer bound yet: nothing moves.
    Unbound,
    /// A player is bound but not online in this level: nothing moves.
    Offline,
    /// The bound player is online but out of range: nothing moves.
    Away,
    /// The bound player is online and in range: transfers run.
    Live(PlayerRef),
}

/// Resolve the bound player in `level` (`getPlayerByUUID` over `online_players`, then
/// the range rule over the player's position).
pub(crate) fn resolve(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    bound: Option<u128>,
) -> PlayerReach {
    let Some(uuid) = bound else {
        return PlayerReach::Unbound;
    };
    let Some(players) = level.online_players(&*host) else {
        return PlayerReach::Offline;
    };
    let Some(player) = players.into_iter().find(|p| p.uuid() == uuid) else {
        return PlayerReach::Offline;
    };
    let in_reach = player
        .entity()
        .position(&*host)
        .is_some_and(|feet| player_in_range(feet, pos, PLAYER_INTERFACE_RANGE));
    if in_reach {
        PlayerReach::Live(player)
    } else {
        PlayerReach::Away
    }
}

/// The report line the harness parses: the pass-through slot as `item xN@0`, the reach
/// state (`bound <name>` while live, else the hold reason), the buffer and the tick.
pub(crate) fn line(
    pos: [i32; 3],
    _state: &PlayerInterface,
    name: &str,
    energy: u32,
    slot: Option<(&str, u32)>,
    reach: PlayerReach,
    t: i64,
) -> String {
    let inv = match slot {
        Some((item, count)) => format!("{item} x{count}@0"),
        None => "empty".to_owned(),
    };
    let who = match reach {
        PlayerReach::Live(_) => {
            if name.is_empty() {
                "bound".to_owned()
            } else {
                format!("bound {name}")
            }
        }
        PlayerReach::Unbound => "unbound".to_owned(),
        PlayerReach::Offline => "offline".to_owned(),
        PlayerReach::Away => "away".to_owned(),
    };
    format!(
        "Player Interface at {},{},{}: inv {inv} ({who}, energy {energy}, t={t})",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The tick: forward into the bound player, then charge the count-1 stacks
// ---------------------------------------------------------------------------

/// Forward the pass-through slot into the bound player's inventory
/// (`PlayerInvWrapper.insertItem` on the switched handler): as much of the held stack
/// as the inventory takes, in one transaction, and the slot shrinks by exactly what
/// moved. True when anything moved.
fn forward(host: &mut dyn ServerHost, player: PlayerRef, items: &mut [Option<ItemStack>]) -> bool {
    let Some(stack) = items.first().and_then(Option::as_ref) else {
        return false;
    };
    if stack.count() == 0 {
        return false;
    }
    let Some(handler) = player.entity().capability(&mut *host, &ENTITY_ITEMS, ()) else {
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

/// The charging leg (`serverTick`, `:89-106`): while the buffer holds energy, each
/// inventory slot holding exactly one stack that accepts item energy is charged, in
/// slot order, until the buffer is spent; the saved buffer drops by exactly what the
/// items received, inside the same accounting (the items' writes ride the transaction;
/// an aborted transaction spends nothing). True when anything was charged.
fn charge(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128, saved: &mut Tag) -> bool {
    let mut remaining = read_pi_energy(saved);
    if remaining == 0 {
        return false;
    }
    let Some(handler) = player.entity().capability(&mut *host, &ENTITY_ITEMS, ()) else {
        return false;
    };
    let size = handler.size(&mut *host);
    let spent = host
        .transaction(|host, tx| -> Result<u32, ()> {
            let mut left = remaining;
            let mut spent = 0u32;
            for index in 0..size {
                if left == 0 {
                    break;
                }
                if !charge_eligible(handler.amount(&mut *host, index)) {
                    continue;
                }
                let Some(slot) = player_slot_number(index) else {
                    continue;
                };
                let place = ItemPlace::PlayerSlot { player: uuid, slot };
                let Some(item_energy) = place.capability(&mut *host, &ITEM_ENERGY) else {
                    continue;
                };
                let got = item_energy.insert(&mut *host, tx, left);
                if got == 0 {
                    continue;
                }
                let taken = left.checked_sub(got).ok_or(())?;
                left = taken;
                spent += got;
            }
            Ok(spent)
        })
        .unwrap_or(0);
    if spent == 0 {
        return false;
    }
    remaining -= spent;
    write_pi_energy(saved, remaining);
    true
}

/// One server tick: resolve the bound player, forward the slot into their inventory
/// while live, then run the charging leg. Unbound, offline or away, nothing moves and
/// the stack is held. True when the slot or the buffer changed.
fn tick_pi(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let state = read_pi(saved);
    let slot_before = crate::breakerplacer::slot_text(&*host, items, 0);
    let energy_before = read_pi_energy(saved);
    if let (Some(level), Some(uuid)) = (level, state.bound)
        && let PlayerReach::Live(player) = resolve(host, level, pos, Some(uuid))
    {
        let _ = forward(host, player, items);
        let _ = charge(host, player, uuid, saved);
    }
    let slot_after = crate::breakerplacer::slot_text(&*host, items, 0);
    slot_after != slot_before || read_pi_energy(saved) != energy_before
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
    if kind != PLAYER_INTERFACE {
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
    crate::iteminterface::insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

/// The shared Part behaviour for the block and its item.
pub(crate) struct PlayerInterfacePart;

#[mod_api::horizon_part]
impl BlockPart for PlayerInterfacePart {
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
impl BlockEntityPart for PlayerInterfacePart {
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
        let changed = tick_pi(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[mod_api::horizon_part]
impl mod_api::ItemPart for PlayerInterfacePart {
    /// Bind the placer (`BlockPlayerInterface.setPlacedBy`): only while unbound, and
    /// only for a player placement (a dispenser leaves it unbound, as upstream's null
    /// placer does). The binding is written into the fresh block entity's compound,
    /// where the world save keeps it and the broken item never carries it.
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(placer) = event.placer else {
            return;
        };
        let Some(level) = placer.level(&*host) else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(data) = entity.data(&*host) else {
            return;
        };
        let mut tag = Tag::Compound(data);
        let existing = read_pi(&tag);
        let bound = player_interface_bound(existing.bound, placer.uuid());
        if bound == existing.bound {
            return;
        }
        let name = placer
            .profile(&*host)
            .map_or_else(String::new, |profile| profile.name);
        write_pi(&mut tag, &PlayerInterface { bound }, &name);
        if let Tag::Compound(inner) = tag {
            let _ = entity.replace_data(&mut *host, inner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_player_interface_declares_one_automation_fed_slot_and_its_buffer() {
        let container = player_container();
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
        // CustomEnergyStorage(30000, 50, 0): takes 50 a call, gives nothing out.
        let battery = player_battery();
        assert_eq!(battery.capacity, 30_000);
        assert_eq!(battery.max_insert, 50);
        assert_eq!(battery.max_extract, 0);
        assert!(battery.insert_faces.iter().all(|face| *face));
        assert!(battery.extract_faces.iter().all(|face| !*face));
    }

    #[test]
    fn the_player_state_reads_back_from_its_compound() {
        // A fresh compound (no keys) is upstream's default: no placer, unbound.
        assert_eq!(
            read_pi(&Tag::Compound(Compound::new())),
            PlayerInterface::default()
        );
        assert_eq!(read_pi_energy(&Tag::Compound(Compound::new())), 0);
        let uuid = 0x1234_5678_9abc_def0_1111_2222_3333_4444u128;
        let bound = PlayerInterface { bound: Some(uuid) };
        let mut tag = Tag::Compound(Compound::new());
        write_pi(&mut tag, &bound, "Steve");
        write_pi_energy(&mut tag, 1234);
        assert_eq!(read_pi(&tag), bound);
        assert_eq!(read_pi_name(&tag), "Steve");
        assert_eq!(read_pi_energy(&tag), 1234);
        write_pi(&mut tag, &PlayerInterface::default(), "");
        assert_eq!(
            read_pi(&tag),
            PlayerInterface::default(),
            "the cleared halves unbind (the placed-by only-if-null rule's saved shape)"
        );
        let live = line(
            [4, 100, 0],
            &bound,
            "Steve",
            1234,
            Some(("minecraft:coal", 4)),
            PlayerReach::Offline,
            51,
        );
        assert!(live.contains("Player Interface at 4,100,0: inv minecraft:coal x4@0"));
        assert!(live.contains("offline, energy 1234, t=51"));
        let unbound = line(
            [4, 100, 0],
            &PlayerInterface::default(),
            "",
            0,
            None,
            PlayerReach::Unbound,
            52,
        );
        assert!(unbound.contains("Player Interface at 4,100,0: inv empty (unbound, energy 0"));
    }
}
