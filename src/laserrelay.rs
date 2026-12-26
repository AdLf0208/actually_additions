//! The Laser Relay network (`actuallyadditions:laser_relay`,
//! `laser_relay_advanced`, `laser_relay_extreme`, slice 69 / 0.2.69; the
//! `laser_relay_item` pair, the Item Laser Relays, added later; `laser_relay_fluids`,
//! the Fluid Laser Relay, 0.2.73).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityLaserRelayEnergy.java`,
//! `TileEntityLaserRelay.java`, `TileEntityLaserRelayEnergyAdvanced/Extreme.java`,
//! `TileEntityLaserRelayItem.java`, `TileEntityLaserRelayFluids.java`,
//! `ItemLaserWrench.java`, `LaserRelayConnectionHandler.java`, `Network.java`,
//! `BlockLaserRelay.java`, `WorldUtil.doFluidInteraction`): a relay is a node with a
//! per-tier energy buffer (`CAP` 1,000 / 10,000 / 100,000, the loss 5 / 8 / 10 %), a link
//! table shared with the other relays of its network, and an insert-only energy handler on
//! all six faces. Energy offered to any relay is split over the energy
//! acceptors beside every relay of the network, capped by the lower of the two
//! tiers' caps and paying the higher of their losses. The Laser Wrench links two
//! relays within the shorter relay's range (15 blocks) by clicking one and then
//! the other; a pair already linked is unlinked by the same two clicks.
//!
//! The fluid relay is the same graph with a fluid-handler network instead: its own
//! handler is a fill-only tank, and what it holds is split over the fluid handlers
//! beside every fluid relay of its network (`transferFluidToReceiverInNeed`). An
//! input-only fluid relay drains the handlers beside it (`serverTick`'s
//! `doFluidInteraction`, at the 10,000 mB rate) and forwards them.
//!
//! Deviations, each recorded in `notes.md`: the link table lives in each
//! relay's own saved compound (upstream keeps one world-level network set);
//! the transfer runs at `level_tick_post` from the relay's stored buffer, one
//! tick after the insert (upstream forwards the energy inside the insert call
//! and stores none), and the side the energy entered from is not excluded;
//! the upgrade slot is reached by a click (an upgrade item in, an empty main
//! hand out) instead of the GUI's slot; the fluid relay stages its transfer in
//! a 10,000 mB tank (upstream has none and forwards synchronously); no GUI,
//! HUD or connection particles (`blocked(no-single-player-mod-screen)`).

use std::collections::BTreeMap;
use std::sync::Mutex;

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityShapes, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Direction, ENERGY, FLUIDS,
    FluidResource, FluidStack, Host, HostTransaction, ITEMS, InteractionResult, ItemPlace,
    ItemResource, ItemStack, LevelRef, LevelSide, ModContainer, ModEnergyBuffer, ModFluidTanks,
    Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    FLUID_RELAY, FLUID_RELAY_CAPACITY, FLUID_RELAY_RATE, ITEM_RELAY_ADVANCED, ITEM_RELAY_BLOCKS,
    RELAY_NETWORK_MAX, RELAY_UPGRADE_RANGE, RelayKind, RelayMode, RelayTier, fluid_relay_pull,
    fluid_relay_share, relay_can_link, relay_effective_cap, relay_effective_loss,
    relay_filter_allows, relay_loss, relay_network, relay_out_of_range, relay_priority_order,
    relay_range, relay_same_type, relay_share,
};

/// The Laser Wrench (`ActuallyItems.LASER_WRENCH`): stores one relay position and
/// links it to the next relay clicked.
pub(crate) const LASER_WRENCH: &str = "actuallyadditions:laser_wrench";
/// The relay configure item (`CommonConfig.Other.relayConfigureItem`, a redstone torch
/// by default): a click with it cycles the relay's transfer mode.
pub(crate) const RELAY_CONFIGURE: &str = "minecraft:redstone_torch";
/// The saved link table: a list of `[x, y, z]` int arrays, one per linked relay.
const LINKS: &str = "links";
/// The saved transfer mode int (`RelayMode::saved`).
const MODE: &str = "relay_mode";
/// The saved range at the last check (`TileEntityLaserRelay.lastRange`, in memory
/// upstream): when it differs from the slot's range, the out-of-range links are pruned.
const RANGE: &str = "range";
/// The facing the exact shape was published for: the marker that keeps a tick from
/// re-publishing it (0.2.72).
const SHAPE_FACING: &str = "shape_facing";
/// The saved item transfer priority (`TileEntityLaserRelayItem.priority`): the advanced relay
/// adds ten to it. Upstream keeps it in sync NBT only; here it rides the relay's compound so a
/// restart keeps it (a deviation recorded in `notes.md`).
const PRIORITY: &str = "relay_priority";
/// The advanced relay's input whitelist (`FilterSettings leftFilter`), as item ids.
const LEFT_FILTER: &str = "left_filter";
/// The advanced relay's output whitelist (`FilterSettings rightFilter`), as item ids.
const RIGHT_FILTER: &str = "right_filter";
/// The relay's one slot (`TileEntityLaserRelay`'s `super(…, 1)`): the range/invisibility upgrade.
const SLOT: usize = 0;
/// One slot, as the container declares.
const SLOT_COUNT: usize = 1;
/// The slot's stack limit (`TileEntityInventoryBase.getMaxStackSize`).
const SLOT_LIMIT: u32 = 64;
/// The stack component the wrench stores its position in (the phantom connector's route).
const CUSTOM_DATA: &str = "minecraft:custom_data";
/// The fluid relay's one tank (`ModFluidTanks`): the staging buffer a fill lands in.
const TANK: usize = 0;

/// Whether a block id is one of the six Laser Relays (three energy, two item, one fluid).
pub(crate) fn is_relay(kind: &str) -> bool {
    RelayKind::from_block_id(kind).is_some()
}

/// Whether a block id is one of the three energy relays (the FE buffer's owners).
pub(crate) fn is_energy_relay(kind: &str) -> bool {
    RelayTier::from_block_id(kind).is_some()
}

/// Whether a block id is one of the two item relays.
pub(crate) fn is_item_relay(kind: &str) -> bool {
    matches!(RelayKind::from_block_id(kind), Some(RelayKind::Item { .. }))
}

/// The relay a position holds, `None` for any other block.
fn kind_at(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Option<RelayKind> {
    crate::support::block_id(host, level, at).and_then(|kind| RelayKind::from_block_id(&kind))
}

/// A relay's effective item priority: its saved priority plus the advanced relay's ten
/// (`TileEntityLaserRelayItem.getPriority`, overridden as `super + 10`).
fn priority_at(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> i32 {
    let Some(kind) = kind_at(host, level, at) else {
        return 0;
    };
    let saved = host
        .block_entity(level, at)
        .and_then(|entity| entity.data(host))
        .map_or(0, |saved| int(&Tag::Compound(saved), PRIORITY));
    kind.priority() + saved
}

/// A saved item filter: the item ids in a string list, empty when absent (upstream's
/// `FilterSettings` with an empty filter inventory is the default).
fn read_filter(saved: &Tag, key: &str) -> Vec<String> {
    let Some(Tag::List(entries)) = saved.get(key) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| match entry {
            Tag::String(value) => Some(value.to_string_lossy()),
            _ => None,
        })
        .collect()
}

/// Write an item filter back into a saved compound.
fn write_filter(saved: &mut Tag, key: &str, filter: &[String]) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(
            key.into(),
            Tag::List(
                filter
                    .iter()
                    .map(|entry| Tag::String(entry.as_str().into()))
                    .collect(),
            ),
        );
    }
}

/// Whether a relay admits `item`: the advanced item relay's input whitelist
/// (`isWhitelisted(stack, output = false)`), and everything on every other relay.
pub(crate) fn relay_allows(host: &dyn Host, level: LevelRef, relay: [i32; 3], item: &str) -> bool {
    match kind_at(host, level, relay) {
        Some(RelayKind::Item { advanced: true }) => {
            let saved = host
                .block_entity(level, relay)
                .and_then(|entity| entity.data(host))
                .unwrap_or_default();
            relay_filter_allows(&read_filter(&Tag::Compound(saved), LEFT_FILTER), item)
        }
        _ => true,
    }
}

/// Declare the three energy relays, the two item relays and the fluid relay: one block entity
/// type and Part each, the energy tiers' insert-only buffer, the fluid relay's tank and every
/// relay's one upgrade slot.
pub(crate) fn declare(r: &mut dyn Registrar) {
    for (index, id) in ITEM_RELAY_BLOCKS.iter().enumerate() {
        let id: &str = id;
        let short = id.strip_prefix("actuallyadditions:").unwrap_or(id);
        let entity = format!("{short}_block_entity");
        let kind = r.block_entity_type(&entity).blocks(&[short]).build();
        let block = r.block_key(id);
        r.block_container(&block, container());
        let attached = if index == 0 {
            r.block_entity_part(&kind, ItemRelayPart)
        } else {
            r.block_entity_part(&kind, AdvancedItemRelayPart)
        };
        if let Err(error) = attached {
            // There is no `context` here; a refusal is raised at load by the registrar itself.
            let _ = error;
        }
    }
    for tier in RelayTier::ALL {
        let short = tier
            .block_id()
            .strip_prefix("actuallyadditions:")
            .unwrap_or(tier.block_id());
        let entity = format!("{short}_block_entity");
        let kind = r.block_entity_type(&entity).blocks(&[short]).build();
        let block = r.block_key(tier.block_id());
        r.block_container(&block, container());
        r.block_energy(&block, buffer(tier));
        let attached = match tier {
            RelayTier::Basic => r.block_entity_part(&kind, BasicRelayPart),
            RelayTier::Advanced => r.block_entity_part(&kind, AdvancedRelayPart),
            RelayTier::Extreme => r.block_entity_part(&kind, ExtremeRelayPart),
        };
        if let Err(error) = attached {
            // There is no `context` here; a refusal is raised at load by the registrar itself.
            let _ = error;
        }
    }
    // The fluid relay: the third LaserType. Its tank is the port's staging buffer, fill-only
    // on every face (upstream's six fake handlers forward a fill through the network and
    // answer an empty drain).
    let kind = r
        .block_entity_type("laser_relay_fluids_block_entity")
        .blocks(&["laser_relay_fluids"])
        .build();
    let block = r.block_key(FLUID_RELAY);
    r.block_container(&block, container());
    r.block_fluids(&block, fluid_buffer());
    if let Err(error) = r.block_entity_part(&kind, FluidRelayPart) {
        let _ = error;
    }
}

/// One upgrade slot on every face, named by no input or output list: upstream's relay
/// answers `null` for its item handler, so nothing inserts or extracts by automation, and
/// the click is the only route to the slot (as the reconstructor's lens slot).
#[must_use]
pub fn container() -> ModContainer {
    ModContainer {
        slots: SLOT_COUNT,
        faces: std::array::from_fn(|_| vec![SLOT]),
        inputs: Vec::new(),
        outputs: Vec::new(),
        menu: None,
    }
}

/// One relay's buffer: the tier's `CAP`, insert-only, every face (upstream's relay handler
/// takes energy on any side and gives none out).
#[must_use]
pub fn buffer(tier: RelayTier) -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: tier.cap(),
        max_insert: tier.cap(),
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The fluid relay's tank: 10,000 mB on every face, filled by a bucket, a pipe or another
/// machine and never drained by the outside - what it holds leaves through the network.
#[must_use]
pub fn fluid_buffer() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![FLUID_RELAY_CAPACITY];
    tanks.faces = std::array::from_fn(|_| vec![TANK]);
    tanks.inputs = vec![TANK];
    tanks
}

// ---------------------------------------------------------------------------
// The saved compound
// ---------------------------------------------------------------------------

/// A saved int, 0 when absent or of another type.
fn int(saved: &Tag, key: &str) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// The link table a saved compound holds: one `[x, y, z]` int array per linked relay.
fn read_links(saved: &Tag) -> Vec<[i32; 3]> {
    let Some(Tag::List(entries)) = saved.get(LINKS) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| match entry {
            Tag::IntArray(xyz) if xyz.len() == 3 => Some([xyz[0], xyz[1], xyz[2]]),
            _ => None,
        })
        .collect()
}

/// Write the link table back into a saved compound.
fn write_links(saved: &mut Tag, links: &[[i32; 3]]) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(
            LINKS.into(),
            Tag::List(
                links
                    .iter()
                    .map(|at| Tag::IntArray(vec![at[0], at[1], at[2]]))
                    .collect(),
            ),
        );
    }
}

/// The links stored at one position, read from its block entity's saved compound. A
/// position holding no relay (a stale link after a break) reads as no links.
fn links_at(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Vec<[i32; 3]> {
    if !crate::support::block_id(host, level, at).is_some_and(|kind| is_relay(&kind)) {
        return Vec::new();
    }
    let Some(entity) = host.block_entity(level, at) else {
        return Vec::new();
    };
    let Some(saved) = entity.data(host) else {
        return Vec::new();
    };
    read_links(&Tag::Compound(saved))
}

/// Add or remove one link on both relays (`addConnection`/`removeConnection`): each side's
/// table is its own saved compound, so both are written. True when either side changed.
fn edit_link(
    host: &mut dyn ServerHost,
    level: LevelRef,
    first: [i32; 3],
    second: [i32; 3],
    add: bool,
) -> bool {
    let mut changed = false;
    for (at, other) in [(first, second), (second, first)] {
        let Some(entity) = host.block_entity(level, at) else {
            continue;
        };
        let Some(saved) = entity.data(&*host) else {
            continue;
        };
        let mut tag = Tag::Compound(saved);
        let mut links = read_links(&tag);
        let had = links.contains(&other);
        if add && !had {
            links.push(other);
        } else if !add && had {
            links.retain(|entry| *entry != other);
        } else {
            continue;
        }
        write_links(&mut tag, &links);
        if let Tag::Compound(nbt) = tag {
            let _ = entity.replace_data(&mut *host, nbt);
            let _ = entity.set_changed(&mut *host);
            changed = true;
        }
    }
    changed
}

/// Whether two relays are directly linked in `first`'s table.
fn linked(host: &dyn Host, level: LevelRef, first: [i32; 3], second: [i32; 3]) -> bool {
    links_at(host, level, first).contains(&second)
}

// ---------------------------------------------------------------------------
// The upgrade slot
// ---------------------------------------------------------------------------

/// The stack in a relay's one slot, `None` when empty.
fn slot_stack(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<ItemStack> {
    host.block_entity(level, pos)
        .and_then(|entity| entity.item_slot(&*host, SLOT as u32).ok().flatten())
}

/// A relay's link reach now, from the upgrade in its slot (`getMaxRange`).
fn range_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> i32 {
    let upgrade = slot_stack(host, level, pos).map(|stack| stack.item().id(&*host));
    relay_range(upgrade.as_deref())
}

/// The game time of each player's last upgrade insert. The port's own guard, not upstream
/// state: one click arrives as a use-on-block plus an air use (the akashictome fact at this
/// pin), and the air use's empty hand would take the upgrade straight back out.
static LAST_INSERT: Mutex<BTreeMap<u128, i64>> = Mutex::new(BTreeMap::new());

/// When a player last inserted an upgrade (`None` before the first one).
fn last_insert(player: u128) -> Option<i64> {
    LAST_INSERT
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .get(&player)
        .copied()
}

/// Remember an insert for [`last_insert`].
fn note_insert(player: u128, now: i64) {
    LAST_INSERT
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .insert(player, now);
}

/// Remove this relay's links that its current range cannot hold (`serverTick`'s
/// prune after a range change): each drops from both relays' tables.
fn prune_links(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let range = range_at(host, level, pos);
    let links = links_at(&*host, level, pos);
    for other in relay_out_of_range(&links, pos, range) {
        edit_link(host, level, pos, other, false);
    }
}

// ---------------------------------------------------------------------------
// The wrench (the position stored on the stack)
// ---------------------------------------------------------------------------

/// The position and dimension a wrench stack carries, `None` while nothing is stored.
fn stored_relay(stack: &ItemStack) -> Option<([i32; 3], String)> {
    let patch = stack.components()?;
    let Tag::Compound(data) = patch.as_nbt().get(&CUSTOM_DATA.into())? else {
        return None;
    };
    let int = |key: &str| match data.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    };
    let dim = match data.get(&"rdim".into()) {
        Some(Tag::String(value)) => value.to_string_lossy(),
        _ => return None,
    };
    Some(([int("rx")?, int("ry")?, int("rz")?], dim))
}

/// A patch carrying `stored`, or an empty custom_data while clearing it.
fn relay_patch(stored: Option<([i32; 3], &str)>) -> Compound {
    let mut data = Compound::new();
    if let Some(([x, y, z], dim)) = stored {
        data.insert("rx".into(), Tag::Int(x));
        data.insert("ry".into(), Tag::Int(y));
        data.insert("rz".into(), Tag::Int(z));
        data.insert("rdim".into(), Tag::String(dim.into()));
    }
    let mut patch = Compound::new();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    patch
}

/// Rewrite the held wrench's stored position (or clear it).
fn write_stored(
    host: &mut dyn ServerHost,
    player: u128,
    hand: mod_api::Hand,
    stored: Option<([i32; 3], &str)>,
) -> bool {
    let place = ItemPlace::PlayerHand { player, hand };
    let patch = relay_patch(stored);
    host.transaction(|host, tx| -> Result<bool, ()> {
        Ok(place.edit(host, tx, |stack| {
            let _ = stack.apply_components(&patch);
        }))
    })
    .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// The transfer
// ---------------------------------------------------------------------------

/// What a neighbour would take of `amount` right now: an insert rolled back. The pin has no
/// simulate call, and a receiver that refuses must neither be counted in the split nor pay
/// a loss (upstream's `receiveEnergy(…, true)`).
fn would_take(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    side: Direction,
    amount: u32,
) -> u32 {
    let run = host.transaction(|host, tx| -> Result<(), u32> {
        let Some(handler) = level.capability(host, &ENERGY, at, Some(side.opposite())) else {
            return Err(0);
        };
        Err(handler.insert(host, tx, amount))
    });
    match run {
        Err(taken) => taken,
        Ok(()) => 0,
    }
}

/// The transfer mode saved on one relay (`RelayMode::Both` for a fresh compound).
fn mode_at(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> RelayMode {
    host.block_entity(level, at)
        .and_then(|entity| entity.data(host))
        .map_or(RelayMode::Both, |saved| {
            RelayMode::from_saved(int(&Tag::Compound(saved), MODE))
        })
}

/// After a level's tick: the queued relay moves its buffer over its network. A block entity
/// is out of the world during its own tick, so the receivers and the link table are read
/// here, where every block entity is in the world again.
pub(crate) fn transfer(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(kind) = kind_at(&*host, level, pos) else {
        return;
    };
    // `serverTick`'s prune: a relay whose range shrank drops the links it can no
    // longer hold before anything is moved over them.
    prune_links(host, level, pos);
    match kind {
        RelayKind::Energy(tier) => transfer_energy(host, level, pos, tier),
        RelayKind::Fluid => transfer_fluid(host, level, pos),
        // An item relay has no buffer of its own: its network is read by the Item Interface.
        RelayKind::Item { .. } => {}
    }
}

/// The energy relay's move over its network (`transmitEnergy`).
fn transfer_energy(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    origin_tier: RelayTier,
) {
    // `transmitEnergy`: an output-only relay does not forward what it received.
    if mode_at(&*host, level, pos) == RelayMode::OutputOnly {
        return;
    }
    let origin_energy = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .map_or(0, |saved| int(&Tag::Compound(saved), "energy"));
    if origin_energy <= 0 {
        return;
    }
    let network = {
        let reader: &dyn Host = &*host;
        relay_network(pos, RELAY_NETWORK_MAX, &|at| links_at(reader, level, at))
    };
    // Every energy acceptor beside a relay of the network that would take FE now, once,
    // with the relay that fronts it.
    let mut receivers: Vec<([i32; 3], Direction, RelayTier)> = Vec::new();
    for at in &network {
        let Some(owner) = crate::support::block_id(&*host, level, *at)
            .and_then(|kind| RelayTier::from_block_id(&kind))
        else {
            continue;
        };
        // `transferEnergyToReceiverInNeed`: an input-only relay does not serve the
        // blocks beside it.
        if mode_at(&*host, level, *at) == RelayMode::InputOnly {
            continue;
        }
        for side in Direction::ALL {
            let [dx, dy, dz] = side.normal();
            let next = [at[0] + dx, at[1] + dy, at[2] + dz];
            if receivers.iter().any(|(seen, _, _)| *seen == next) {
                continue;
            }
            if crate::support::block_id(&*host, level, next).is_some_and(|kind| is_relay(&kind)) {
                continue;
            }
            if would_take(host, level, next, side, 1) > 0 {
                receivers.push((next, side, owner));
            }
        }
    }
    if receivers.is_empty() {
        return;
    }
    let share = relay_share(origin_energy, receivers.len());
    // What each receiver would really take of its share, simulated before any write: the
    // loss is deducted from that, not from the offered amount.
    let mut planned: Vec<([i32; 3], Direction, i32, i32)> = Vec::new();
    for (next, side, owner) in &receivers {
        let cap = relay_effective_cap(origin_tier, *owner);
        let loss = relay_effective_loss(origin_tier, *owner);
        let offer = u32::try_from(share.min(cap)).unwrap_or(0);
        let theoretical = would_take(host, level, *next, *side, offer);
        if theoretical == 0 {
            continue;
        }
        let theoretical = i32::try_from(theoretical).unwrap_or(i32::MAX);
        let deduct = relay_loss(theoretical, loss);
        planned.push((*next, *side, theoretical - deduct, deduct));
    }
    if planned.is_empty() {
        return;
    }
    let moved = host
        .transaction(|host, tx| -> Result<i32, ()> {
            let mut transmitted = 0;
            for (next, side, wanted, deduct) in &planned {
                if transmitted >= origin_energy {
                    break;
                }
                let Ok(wanted) = u32::try_from(*wanted) else {
                    continue;
                };
                let Some(handler) =
                    level.capability(&mut *host, &ENERGY, *next, Some(side.opposite()))
                else {
                    continue;
                };
                let got = handler.insert(&mut *host, tx, wanted);
                transmitted += i32::try_from(got).unwrap_or(i32::MAX) + deduct;
            }
            let entity = host.block_entity(level, pos).ok_or(())?;
            let mut saved = entity.data(&*host).unwrap_or_default();
            saved.insert(
                "energy".into(),
                Tag::Int((origin_energy - transmitted).max(0)),
            );
            entity.merge_data(&mut *host, saved).map_err(|_| ())?;
            let _ = entity.set_changed(&mut *host);
            Ok(transmitted)
        })
        .unwrap_or(0);
    let _ = moved;
}

// ---------------------------------------------------------------------------
// The fluid network (0.2.73)
// ---------------------------------------------------------------------------

/// The relay's tank from its saved compound: the fluid id and its mB (`fluids` is the pin's
/// tank list, one `{Fluid, Amount}` entry per tank).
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
    (fluid, mb.clamp(0, FLUID_RELAY_CAPACITY))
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
    entry.insert("Amount".into(), Tag::Int(mb.clamp(0, FLUID_RELAY_CAPACITY)));
    if let Tag::Compound(nbt) = saved {
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
    }
}

/// What one fluid handler beside a relay would take of `resource` right now: an insert rolled
/// back. The pin has no simulate call, and a receiver that refuses must neither be counted in
/// the split nor receive a fill.
fn would_take_fluid(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    side: Direction,
    resource: &FluidResource,
    amount: u32,
) -> u32 {
    let run = host.transaction(|host, tx| -> Result<(), u32> {
        let Some(handler) = level.capability(host, &FLUIDS, at, Some(side.opposite())) else {
            return Err(0);
        };
        Err(handler.insert_any(host, tx, resource, amount))
    });
    match run {
        Err(taken) => taken,
        Ok(()) => 0,
    }
}

/// Every fluid handler beside a fluid relay of `start`'s network that would take `resource`
/// now, in the walk's order, each position once. A relay is never a receiver, an input-only
/// relay serves no neighbour (`transferFluidToReceiverInNeed`), and the side the fluid enters
/// from is skipped on the origin relay (upstream's `facing != from`).
fn fluid_receivers(
    host: &mut dyn ServerHost,
    level: LevelRef,
    start: [i32; 3],
    resource: &FluidResource,
    exclude: Option<Direction>,
    probe: u32,
) -> Vec<([i32; 3], Direction)> {
    let network = {
        let reader: &dyn Host = &*host;
        relay_network(start, RELAY_NETWORK_MAX, &|at| links_at(reader, level, at))
    };
    let mut receivers: Vec<([i32; 3], Direction)> = Vec::new();
    for at in network {
        if !matches!(kind_at(&*host, level, at), Some(RelayKind::Fluid)) {
            continue;
        }
        if mode_at(&*host, level, at) == RelayMode::InputOnly {
            continue;
        }
        for side in Direction::ALL {
            if at == start && Some(side) == exclude {
                continue;
            }
            let [dx, dy, dz] = side.normal();
            let next = [at[0] + dx, at[1] + dy, at[2] + dz];
            if receivers.iter().any(|(seen, _)| *seen == next) {
                continue;
            }
            if crate::support::block_id(&*host, level, next).is_some_and(|kind| is_relay(&kind)) {
                continue;
            }
            if would_take_fluid(host, level, next, side, resource, probe) > 0 {
                receivers.push((next, side));
            }
        }
    }
    receivers
}

/// Fill each receiver with its even share of `amount` (`fluid_relay_share`), in one
/// transaction. How much moved.
fn fill_receivers(
    host: &mut dyn ServerHost,
    level: LevelRef,
    receivers: &[([i32; 3], Direction)],
    resource: &FluidResource,
    amount: u32,
) -> u32 {
    if receivers.is_empty() || amount == 0 {
        return 0;
    }
    let share = fluid_relay_share(amount, receivers.len());
    host.transaction(|host, tx| -> Result<u32, ()> {
        let mut moved = 0;
        for (next, side) in receivers {
            if moved >= amount {
                break;
            }
            let offer = share.min(amount - moved);
            let Some(handler) = level.capability(&mut *host, &FLUIDS, *next, Some(side.opposite()))
            else {
                continue;
            };
            moved += handler.insert_any(&mut *host, tx, resource, offer);
        }
        Ok(moved)
    })
    .unwrap_or(0)
}

/// The fluid relay's move over its network: the input mode drains the handlers beside it and
/// forwards them (`serverTick`'s `doFluidInteraction` at the 10,000 mB rate), then what the
/// relay's own tank holds travels the same split (`transferFluidToReceiverInNeed`).
fn transfer_fluid(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let mode = mode_at(&*host, level, pos);
    // The tank's contents bound what the input mode may stage: what it drains has to fit.
    let held_mb = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .map_or(0, |saved| read_tank(&Tag::Compound(saved)).1);
    if mode == RelayMode::InputOnly {
        for side in Direction::ALL {
            let [dx, dy, dz] = side.normal();
            let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            if crate::support::block_id(&*host, level, next).is_some_and(|kind| is_relay(&kind)) {
                continue;
            }
            let resource = {
                let Some(handler) =
                    level.capability(&mut *host, &FLUIDS, next, Some(side.opposite()))
                else {
                    continue;
                };
                handler.resource(&mut *host, TANK)
            };
            let Some(resource) = resource else {
                continue;
            };
            // Upstream drains exactly what the network filled: no receiver, no drain. The
            // probe is the whole rate, as upstream simulates the whole stack.
            let receivers =
                fluid_receivers(host, level, pos, &resource, Some(side), FLUID_RELAY_RATE);
            if receivers.is_empty() {
                continue;
            }
            let want = fluid_relay_pull(held_mb, FLUID_RELAY_CAPACITY, FLUID_RELAY_RATE);
            if want == 0 {
                continue;
            }
            let drained = host
                .transaction(|host, tx| -> Result<u32, ()> {
                    let Some(handler) =
                        level.capability(host, &FLUIDS, next, Some(side.opposite()))
                    else {
                        return Ok(0);
                    };
                    Ok(handler.extract(host, tx, TANK, &resource, want))
                })
                .unwrap_or(0);
            if drained == 0 {
                continue;
            }
            let moved = fill_receivers(host, level, &receivers, &resource, drained);
            if moved < drained {
                // What the network refused goes back, so the source keeps it.
                let left = drained - moved;
                let _ = host.transaction(|host, tx| -> Result<u32, ()> {
                    let Some(handler) =
                        level.capability(host, &FLUIDS, next, Some(side.opposite()))
                    else {
                        return Ok(0);
                    };
                    Ok(handler.insert(host, tx, TANK, &resource, left))
                });
            }
        }
    }
    if mode == RelayMode::OutputOnly {
        return;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let mut tag = Tag::Compound(saved);
    let (fluid, mb) = read_tank(&tag);
    if mb <= 0 || fluid == "minecraft:empty" {
        return;
    }
    let Some(key) = host.fluid_key(&fluid) else {
        return;
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    let amount = u32::try_from(mb).unwrap_or(0);
    let receivers = fluid_receivers(host, level, pos, &resource, None, amount);
    let moved = fill_receivers(host, level, &receivers, &resource, amount);
    if moved == 0 {
        return;
    }
    write_tank(&mut tag, &fluid, mb - i32::try_from(moved).unwrap_or(mb));
    if let Tag::Compound(nbt) = tag {
        let _ = entity.replace_data(&mut *host, nbt);
        let _ = entity.set_changed(&mut *host);
    }
}

// ---------------------------------------------------------------------------
// The item network
// ---------------------------------------------------------------------------

/// One item handler beside an item relay of a network: where it is, the side the relay
/// reaches it from, and the relay that fronts it (its priority and whitelist govern the
/// transfer).
pub(crate) struct NetworkHandler {
    pub at: [i32; 3],
    pub side: Direction,
    pub relay: [i32; 3],
}

/// Every item handler beside every item relay of `start`'s network, in the Item Interface's
/// order (`getItemHandlersInNetwork` + the priority sort): the relays highest priority first,
/// each relay's six sides in `Direction::ALL` order, each handler position once. A relay or an
/// Item Interface beside a relay is never a handler (upstream skips both).
pub(crate) fn item_handlers(
    host: &mut dyn ServerHost,
    level: LevelRef,
    start: [i32; 3],
) -> Vec<NetworkHandler> {
    let network = {
        let reader: &dyn Host = &*host;
        relay_network(start, RELAY_NETWORK_MAX, &|at| links_at(reader, level, at))
    };
    // `getItemHandlersInNetwork` visits only item relays: another LaserType in the same
    // (upstream-merged) network contributes no item handler.
    let relays: Vec<([i32; 3], RelayKind)> = network
        .iter()
        .filter_map(|at| match kind_at(&*host, level, *at) {
            Some(kind @ RelayKind::Item { .. }) => Some((*at, kind)),
            Some(RelayKind::Energy(_)) | Some(RelayKind::Fluid) | None => None,
        })
        .collect();
    let mut handlers: Vec<NetworkHandler> = Vec::new();
    for at in relay_priority_order(&relays) {
        for side in Direction::ALL {
            let [dx, dy, dz] = side.normal();
            let next = [at[0] + dx, at[1] + dy, at[2] + dz];
            if handlers.iter().any(|seen| seen.at == next) {
                continue;
            }
            if crate::support::block_id(&*host, level, next).is_some_and(|kind| {
                is_relay(&kind)
                    || kind == crate::iteminterface::INTERFACE
                    || kind == crate::iteminterface::HOPPING
            }) {
                continue;
            }
            if level
                .capability(&mut *host, &ITEMS, next, Some(side.opposite()))
                .is_some_and(|handler| handler.size(&mut *host) > 0)
            {
                handlers.push(NetworkHandler {
                    at: next,
                    side,
                    relay: at,
                });
            }
        }
    }
    handlers
}

// ---------------------------------------------------------------------------
// The readout
// ---------------------------------------------------------------------------

/// The report line the harness parses: the buffer, the link count, the upgrade in the slot
/// and the mode.
pub(crate) fn line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    tier: RelayTier,
    t: i64,
) -> String {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let tag = Tag::Compound(saved);
    let energy = int(&tag, "energy").clamp(0, tier.cap());
    let links = read_links(&tag).len();
    let mode = RelayMode::from_saved(int(&tag, MODE));
    let upgrade = slot_stack(host, level, pos)
        .map(|stack| format!("{} x{}", stack.item().id(&*host), stack.count()))
        .unwrap_or_else(|| "none".to_owned());
    format!(
        "{} at {},{},{}: {}/{} FE (links {}, upgrade {upgrade}, mode {}, t={t})",
        tier.name(),
        pos[0],
        pos[1],
        pos[2],
        energy,
        tier.cap(),
        links,
        mode.name()
    )
}

/// The item relay's report line: the link count, the effective priority, the upgrade in the
/// slot and the item handlers its network reaches.
pub(crate) fn item_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    kind: RelayKind,
    t: i64,
) -> String {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let links = read_links(&Tag::Compound(saved)).len();
    let priority = priority_at(&*host, level, pos);
    let upgrade = slot_stack(host, level, pos)
        .map(|stack| format!("{} x{}", stack.item().id(&*host), stack.count()))
        .unwrap_or_else(|| "none".to_owned());
    let handlers = item_handlers(host, level, pos).len();
    format!(
        "{} at {},{},{}: links {} (priority {priority}, upgrade {upgrade}, handlers {handlers}, t={t})",
        kind.name(),
        pos[0],
        pos[1],
        pos[2],
        links
    )
}

/// The fluid relay's report line: its staged fluid, the link count and the mode.
pub(crate) fn fluid_line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    kind: RelayKind,
    t: i64,
) -> String {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let tag = Tag::Compound(saved);
    let (fluid, mb) = read_tank(&tag);
    let links = read_links(&tag).len();
    let mode = RelayMode::from_saved(int(&tag, MODE));
    let tank = if mb <= 0 {
        format!("empty/{FLUID_RELAY_CAPACITY}mB")
    } else {
        format!("{fluid} x{mb}mB/{FLUID_RELAY_CAPACITY}mB")
    };
    format!(
        "{} at {},{},{}: tank {tank} (links {links}, mode {}, t={t})",
        kind.name(),
        pos[0],
        pos[1],
        pos[2],
        mode.name()
    )
}

/// The body of `/actuallyadditions unlink <pos> <other>`: remove one link from both
/// relays (the wrench's second click toggles it; this is the harness route without one).
pub(crate) fn unlink(host: &mut dyn ServerHost, first: [i32; 3], second: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return crate::support::NO_MACHINE.to_owned();
    };
    for at in [first, second] {
        if !crate::support::block_id(&*host, level, at).is_some_and(|kind| is_relay(&kind)) {
            return format!("no Laser Relay at {},{},{}", at[0], at[1], at[2]);
        }
    }
    if edit_link(host, level, first, second, false) {
        format!(
            "unlinked {},{},{} from {},{},{}",
            first[0], first[1], first[2], second[0], second[1], second[2]
        )
    } else {
        format!(
            "no link between {},{},{} and {},{},{}",
            first[0], first[1], first[2], second[0], second[1], second[2]
        )
    }
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// A wrench click on a relay: store it, or link/unlink the stored one to this one.
fn wrench_click(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    click: &BlockClick<'_>,
    held: &ItemStack,
) -> InteractionResult {
    let dim = level.dimension().id(&*host).unwrap_or_default();
    let message = match stored_relay(held) {
        None => {
            let _ = write_stored(host, click.player, click.hand, Some((pos, dim.as_str())));
            "Laser stored!".to_owned()
        }
        Some((at, stored_dim)) => {
            // `ItemLaserWrench.useOn`: the same LaserType on both ends, and the shorter of the
            // two relays' reaches is the limit.
            let same_type = match (kind_at(&*host, level, at), kind_at(&*host, level, pos)) {
                (Some(first), Some(second)) => relay_same_type(first, second),
                _ => false,
            };
            let range_here = range_at(host, level, pos);
            let range_stored = range_at(host, level, at);
            let in_range =
                stored_dim == dim && same_type && relay_can_link(at, pos, range_stored, range_here);
            let answer = if !in_range {
                None
            } else if linked(&*host, level, at, pos) {
                edit_link(host, level, at, pos, false).then_some("Laser connection modified!")
            } else {
                edit_link(host, level, at, pos, true).then_some("Laser connection modified!")
            };
            let _ = write_stored(host, click.player, click.hand, None);
            answer.unwrap_or("Can't connect!").to_owned()
        }
    };
    if let Some(player) = host.player(click.player) {
        let _ = player.action_bar(host, Text::literal(message));
    }
    InteractionResult::Success
}

/// A right click on a relay: the wrench links, the configure item cycles the mode, the
/// range upgrade goes into the slot, an empty main hand takes it out (or reads the status),
/// anything else falls through to the game (placement).
fn relay_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    if !crate::support::block_id(&*host, level, pos).is_some_and(|kind| is_relay(&kind)) {
        return None;
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        // The slot's upgrade comes back out on an empty-hand click; an empty slot
        // reads the status line instead.
        if slot_stack(host, level, pos).is_some() {
            let now = level.game_time(&*host).unwrap_or(0);
            let main_hand = click.hand == mod_api::Hand::Main;
            if crate::runtime::take_hand_allowed(main_hand, now, last_insert(click.player)) {
                take_upgrade(host, level, pos, &hand);
            }
            return Some(InteractionResult::Success);
        }
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let item = held.item().id(&*host);
    if item == LASER_WRENCH {
        return Some(wrench_click(host, level, pos, click, held));
    }
    if item == RELAY_CONFIGURE {
        match kind_at(&*host, level, pos) {
            Some(RelayKind::Energy(_) | RelayKind::Fluid) => toggle_mode(host, level, pos),
            Some(RelayKind::Item { .. }) => bump_priority(host, level, pos),
            None => {}
        }
        return Some(InteractionResult::Success);
    }
    if item == RELAY_UPGRADE_RANGE {
        let taken = insert_upgrade(host, level, pos, held, &hand);
        if taken > 0
            && let Some(now) = level.game_time(&*host)
        {
            note_insert(click.player, now);
        }
        return Some(InteractionResult::Success);
    }
    None
}

/// Put the hand's upgrade into the relay's slot (merging up to its stack limit), taking it
/// from the hand first so the slot never gains what the player did not pay.
fn insert_upgrade(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let current = entity.item_slot(&*host, SLOT as u32).map_err(|_| ())?;
        let space = match &current {
            None => held.count(),
            Some(stack) if stack.is_stackable_with(held) => {
                held.count().min(SLOT_LIMIT.saturating_sub(stack.count()))
            }
            Some(_) => 0,
        };
        if space == 0 {
            return Ok(0);
        }
        let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), space);
        if taken == 0 {
            return Err(());
        }
        let after = match current {
            Some(mut stack) => {
                stack.set_count(stack.count() + taken).map_err(|_| ())?;
                stack
            }
            None => {
                let mut stack = held.clone();
                stack.set_count(taken).map_err(|_| ())?;
                stack
            }
        };
        entity
            .set_item_slot(&mut *host, tx, SLOT as u32, Some(after))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(taken)
    })
    .unwrap_or(0)
}

/// Move the slot's upgrade into the player's hand (or their inventory when the hand is
/// full, vanilla's `ItemAccess.insert` rule), emptying the slot.
fn take_upgrade(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let Some(stack) = entity.item_slot(&*host, SLOT as u32).map_err(|_| ())? else {
            return Ok(0);
        };
        let taken = hand.insert(&mut *host, tx, &ItemResource::of(&stack), stack.count());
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

/// Raise a relay's saved item priority by one (`TileEntityLaserRelayItem.onCompassAction`
/// without crouch: the pin's click carries no sneaking flag, so the decrement is not carried).
fn bump_priority(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let mut tag = Tag::Compound(saved);
    let value = int(&tag, PRIORITY).saturating_add(1);
    if let Tag::Compound(nbt) = &mut tag {
        nbt.insert(PRIORITY.into(), Tag::Int(value));
    }
    if let Tag::Compound(nbt) = tag {
        let _ = entity.replace_data(&mut *host, nbt);
        let _ = entity.set_changed(&mut *host);
    }
}

/// The body of `/actuallyadditions relayfilter <pos> <item>`: set an advanced item relay's
/// input and output whitelists to exactly one item - its whitelist GUI is
/// `blocked(no-single-player-mod-screen)`, so this harness command is the route to it (as
/// `filter` is for the Ranged Collector).
pub(crate) fn filter_block(host: &mut dyn ServerHost, pos: [i32; 3], item: &str) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return "no level".to_owned();
    };
    let Some(kind) = crate::support::block_id(&*host, level, pos) else {
        return "no block".to_owned();
    };
    if kind != ITEM_RELAY_ADVANCED {
        return format!("{kind} at {},{},{} has no filter", pos[0], pos[1], pos[2]);
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return "no block entity".to_owned();
    };
    let Some(data) = entity.data(&*host) else {
        return "no saved data".to_owned();
    };
    let mut saved = Tag::Compound(data);
    let filter = [item.to_owned()];
    write_filter(&mut saved, LEFT_FILTER, &filter);
    write_filter(&mut saved, RIGHT_FILTER, &filter);
    let Tag::Compound(nbt) = saved else {
        return "no saved data".to_owned();
    };
    match entity.replace_data(host, nbt) {
        Ok(_) => format!(
            "filter {kind} at {},{},{}: whitelist {item}",
            pos[0], pos[1], pos[2]
        ),
        Err(_) => format!(
            "could not set the filter on {kind} at {},{},{}",
            pos[0], pos[1], pos[2]
        ),
    }
}

/// Cycle the relay's transfer mode (`Mode.getNext`), saved in its compound.
fn toggle_mode(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let mut tag = Tag::Compound(saved);
    let mode = RelayMode::from_saved(int(&tag, MODE)).next();
    if let Tag::Compound(nbt) = &mut tag {
        nbt.insert(MODE.into(), Tag::Int(mode.saved()));
    }
    if let Tag::Compound(nbt) = tag {
        let _ = entity.replace_data(&mut *host, nbt);
        let _ = entity.set_changed(&mut *host);
    }
}

// ---------------------------------------------------------------------------
// The Part
// ---------------------------------------------------------------------------

/// One relay's tick, shared by the energy and the item Parts: keep the one slot, notice a
/// range change from the upgrade in it (`serverTick`'s `lastRange`), save it, and queue the
/// relay for the level tick's end when it has energy to move or links to prune.
fn relay_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    if event.entity.items.len() != SLOT_COUNT {
        event.entity.items.resize(SLOT_COUNT, None);
    }
    let upgrade = event.entity.items[SLOT]
        .as_ref()
        .map(|stack| stack.item().id(&*host));
    let range = relay_range(upgrade.as_deref());
    let mut state = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let energy = int(&state, "energy");
    let tank = read_tank(&state).1;
    let mode = RelayMode::from_saved(int(&state, MODE));
    // `serverTick` prunes when the range changed since the last check; the
    // saved value is upstream's in-memory `lastRange`, here across restarts too.
    let range_changed = int(&state, RANGE) != range;
    if range_changed && let Tag::Compound(nbt) = &mut state {
        nbt.insert(RANGE.into(), Tag::Int(range));
    }
    if let Tag::Compound(nbt) = state {
        event.entity.nbt = nbt;
    }
    // (0.2.72) The declared fallback shape is a 16-box subset of the jar's union; the
    // block entity publishes the exact 23-box shape, once per facing, at the end of the
    // level tick (a block entity is out of the world during its own tick). The saved
    // facing is the marker that publish writes.
    let shape_pending = host.level(host.dimension()).is_some_and(|level| {
        level
            .block_property(&*host, event.pos, "facing")
            .unwrap_or_else(|| "up".to_owned())
            != saved_shape_facing(&event.entity.nbt)
    });
    if (energy > 0 || tank > 0 || mode == RelayMode::InputOnly || range_changed || shape_pending)
        && let Some(level) = host.level(host.dimension())
    {
        crate::support::queue_push(level, event.pos);
    }
    if !range_changed {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// The facing the relay's shape was last published for, from its saved compound: empty
/// until the first publish.
fn saved_shape_facing(nbt: &Compound) -> String {
    // `Compound`'s key type is not exported, so the key comes from a string tag's payload
    // (the same conversion `support`'s NBT helpers use).
    let Tag::String(key) = Tag::String(SHAPE_FACING.into()) else {
        return String::new();
    };
    match nbt.get(&key) {
        Some(Tag::String(facing)) => facing.to_string_lossy(),
        _ => String::new(),
    }
}

/// Publishes the exact Laser Relay shape for the relay's facing, once: a content declaration
/// holds at most 16 boxes, so the block entity is where the jar's 23-box union lives
/// (`shapes_from_block_entity` in the block file). The saved facing is the marker that keeps
/// the next tick from publishing it again.
pub(crate) fn publish_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(facing) = level.block_property(&*host, pos, "facing") else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let saved = entity.data(&*host).map(|data| saved_shape_facing(&data));
    if saved.as_deref() == Some(facing.as_str()) {
        return;
    }
    let boxes = crate::runtime::relay_shape_boxes(&facing);
    let shapes = BlockEntityShapes::new(boxes.clone(), boxes);
    if entity.set_shapes(host, Some(shapes)).is_ok() {
        let mut marker = Compound::new();
        marker.insert(SHAPE_FACING.into(), Tag::String(facing.as_str().into()));
        let _ = entity.merge_data(host, marker);
    }
}

/// The body of `/actuallyadditions shape <pos>`: the relay's live collision boxes, their
/// union's volume and their facing - the readout that proves the block entity's published
/// shape replaced the 16-box declaration.
pub(crate) fn shape_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return crate::support::NO_MACHINE.to_owned();
    };
    let Some(kind) = level.block(&*host, pos).map(|block| block.id(&*host)) else {
        return crate::support::NO_MACHINE.to_owned();
    };
    if RelayKind::from_block_id(&kind).is_none() {
        return format!(
            "{kind} at {},{},{} has no relay shape",
            pos[0], pos[1], pos[2]
        );
    }
    let Some(state) = level.block_state(&*host, pos) else {
        return crate::support::NO_MACHINE.to_owned();
    };
    let Some(boxes) = level.block_shape(&*host, state, pos, mod_api::BlockShapeKind::Collision)
    else {
        return format!(
            "{kind} at {},{},{} has no collision shape",
            pos[0], pos[1], pos[2]
        );
    };
    let facing = level
        .block_property(&*host, pos, "facing")
        .unwrap_or_else(|| "none".to_owned());
    let volume = crate::runtime::shape_voxels(&boxes);
    let sum: f64 = boxes.iter().flat_map(|b| b.iter()).sum();
    format!(
        "{kind} at {},{},{}: facing {facing}, collision {} box(es), {volume} voxel(s), box sum {sum:.3}",
        pos[0],
        pos[1],
        pos[2],
        boxes.len(),
    )
}

/// A relay's Part: its block and block-entity moments. One type per relay, because a Part
/// type attaches to one block entity type (the charger slice's rule).
fn relay_use_item_on(
    host: &mut dyn ServerHost,
    event: &mut mod_api::UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    relay_click(host, event.click, event.click.stack)
}

fn relay_use_without_item(
    host: &mut dyn ServerHost,
    event: &mut mod_api::UseWithoutItemEvent<'_>,
) -> Option<InteractionResult> {
    relay_click(host, event.click, None)
}

fn relay_block_entity() -> Option<Compound> {
    Some(Compound::new())
}

fn relay_block_entity_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    relay_tick(host, event);
}

pub(crate) struct BasicRelayPart;

#[mod_api::horizon_part]
impl BlockPart for BasicRelayPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_without_item(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BasicRelayPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        relay_block_entity()
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        relay_block_entity_tick(host, event);
    }
}

pub(crate) struct AdvancedRelayPart;

#[mod_api::horizon_part]
impl BlockPart for AdvancedRelayPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_without_item(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AdvancedRelayPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        relay_block_entity()
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        relay_block_entity_tick(host, event);
    }
}

pub(crate) struct ExtremeRelayPart;

#[mod_api::horizon_part]
impl BlockPart for ExtremeRelayPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_without_item(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ExtremeRelayPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        relay_block_entity()
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        relay_block_entity_tick(host, event);
    }
}

pub(crate) struct ItemRelayPart;

#[mod_api::horizon_part]
impl BlockPart for ItemRelayPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_without_item(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ItemRelayPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        relay_block_entity()
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        relay_block_entity_tick(host, event);
    }
}

pub(crate) struct AdvancedItemRelayPart;

#[mod_api::horizon_part]
impl BlockPart for AdvancedItemRelayPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_without_item(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AdvancedItemRelayPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        relay_block_entity()
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        relay_block_entity_tick(host, event);
    }
}

pub(crate) struct FluidRelayPart;

#[mod_api::horizon_part]
impl BlockPart for FluidRelayPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        relay_use_without_item(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FluidRelayPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        relay_block_entity()
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        relay_block_entity_tick(host, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_relay_declares_its_tiers_insert_only_buffer() {
        for tier in RelayTier::ALL {
            let buffer = buffer(tier);
            assert_eq!(buffer.capacity, tier.cap());
            assert_eq!(buffer.max_insert, tier.cap());
            assert_eq!(buffer.max_extract, 0, "a relay gives no energy out");
            assert_eq!(buffer.insert_faces, [true; 6]);
            assert_eq!(buffer.extract_faces, [false; 6]);
        }
    }

    #[test]
    fn the_upgrade_slot_is_the_relays_own_and_no_automation_reaches_it() {
        let container = container();
        assert_eq!(container.slots, SLOT_COUNT);
        assert!(
            container.faces.iter().all(|face| face == &vec![SLOT]),
            "every face names the one slot"
        );
        assert!(
            container.inputs.is_empty() && container.outputs.is_empty(),
            "no automation inserts or extracts (upstream's relay handler is null)"
        );
        assert_eq!(container.menu, None, "the GUI is not carried");
    }

    #[test]
    fn the_link_table_round_trips() {
        let mut saved = Tag::Compound(Compound::new());
        assert!(read_links(&saved).is_empty(), "a fresh relay has no links");
        let links = [[0, 100, 0], [-12, 64, 8]];
        write_links(&mut saved, &links);
        assert_eq!(read_links(&saved), links.to_vec());
        write_links(&mut saved, &[]);
        assert!(read_links(&saved).is_empty(), "unlinking clears the table");
    }

    #[test]
    fn the_fluid_relay_declares_a_fill_only_tank_on_every_face() {
        let tanks = fluid_buffer();
        assert_eq!(tanks.tanks, vec![FLUID_RELAY_CAPACITY]);
        assert_eq!(tanks.inputs, vec![TANK], "a fill lands in the one tank");
        assert!(
            tanks.outputs.is_empty(),
            "the outside never drains it: the network moves what it holds"
        );
        assert!(
            tanks.faces.iter().all(|face| face == &vec![TANK]),
            "every face reaches the tank"
        );
    }

    #[test]
    fn the_fluid_relays_tank_round_trips_and_clamps() {
        let mut saved = Tag::Compound(Compound::new());
        assert_eq!(
            read_tank(&saved),
            ("minecraft:empty".to_owned(), 0),
            "a fresh relay has no fluid"
        );
        write_tank(&mut saved, "minecraft:water", 1_000);
        assert_eq!(read_tank(&saved), ("minecraft:water".to_owned(), 1_000));
        write_tank(&mut saved, "minecraft:water", 99_999);
        assert_eq!(
            read_tank(&saved).1,
            FLUID_RELAY_CAPACITY,
            "an over-large amount clamps to the tank"
        );
        write_tank(&mut saved, "minecraft:water", 0);
        assert_eq!(
            read_tank(&saved),
            ("minecraft:empty".to_owned(), 0),
            "an emptied tank names no fluid"
        );
    }
}
