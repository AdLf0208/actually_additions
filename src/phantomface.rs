//! The Phantom Itemface, the Phantom Booster and the Phantom Connector
//! (`actuallyadditions:phantom_itemface` / `phantom_booster` / `phantom_connector`,
//! slice 35 / 0.2.37) — the minimal bound-chest itemface subset.
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityPhantomface.java`,
//! `TileEntityPhantomItemface.java`, `TileEntityPhantom{Liquiface,Energyface,
//! Redstoneface,Placer,Breaker}.java`, `BlockPhantom.java`, `BlockPhantomBooster.java`,
//! `ItemPhantomConnector.java`, the jar's blockstates, models, textures, loot tables and
//! crafts; gate log in the evidence dir). Upstream the face tile has **zero slots of its
//! own** (`TileEntityPhantomface:39`): it is a remote access point onto a bound block.
//! The Phantom Connector binds it — `ItemPhantomConnector.useOn` stores the clicked
//! block's position and dimension on the stack, and using the loaded connector on the
//! face sets `boundPosition` and clears the storage (`:57-86`). While the bound block is
//! in range (`distSqr <= range * range`, `:169`, the range doubled per Phantom Booster
//! in the three cells above, `:43-55`) and answers an item handler on some facing
//! (`TileEntityPhantomItemface:49-73`), the face forwards that handler on every face;
//! automation is refused while unbound or out of range. The binding clears itself when
//! the target becomes a phantom tile or the face itself (`:140-150`), and the face's
//! comparator forwards the bound block's own analog signal while in range (`:192-203`).
//! The binding is sync-only upstream (never `SAVE_BLOCK`, `:57-68`).
//!
//! The gate at pin `11cd443` (gate log): the connector's store rides the
//! `right_click_block` pre-hook and its pass rides `ItemPart::use_on`/the face click
//! (measured in game: `use_on` never runs on a consuming block like a chest at this
//! pin, so the store cannot ride it — see `on_right_click_block`), with the stored
//! position in the stack's `minecraft:custom_data` (the coffee cup's component route)
//! written through `ItemPlace::edit` on the held stack; reaching the bound chest's
//! handler is
//! the pin's `ITEMS` capability at the bound position from the tick (slice 33's
//! neighbour scan, at any distance); the booster count is three block reads above the
//! face; the comparator rides slice 14's tick mirror (`publish_analog_value`). The one
//! surface with no verified provider is presenting the bound handler as the face's own
//! handler, so — as in slices 33/34 — this subset fronts the bound inventory through
//! one pass-through slot: items fed into the slot (click or automation) are forwarded
//! into the bound inventory on the tick while the target is live, and held while
//! unbound, out of range, or answering no item handler. Extract back through the face
//! is `blocked(no-phantom-proxy-provider)`. The other variants are not in this subset:
//! liquiface/energyface are capability shapes this port already proves elsewhere but
//! deferred, the redstoneface's per-face bound signal has no read surface
//! (`blocked(no-bound-block-signal-read)`), and the phantom placer/breaker are separate
//! tiles (range 3, their own work legs) deferred with them.
//!
//! Deviations, each recorded in `notes.md`: one pass-through slot instead of the bound
//! handler presented directly (no proxy provider, insert leg only); the binding is
//! saved in the block entity compound with an explicit flag (upstream keeps it
//! sync-only, so a relaunch loses it there and keeps it here — and the origin
//! `(0,0,0)`, upstream's sync sentinel for "no target", binds correctly); the stored
//! connector position rides `minecraft:custom_data` keys instead of the mod's own
//! `POSITION`/`LEVEL` component types; the booster's custom voxel shape is the carried
//! model's, on a full-cube template block (its block entity is commented out upstream,
//! so the block is content-only here too, as upstream); no GUI/HUD
//! (`blocked(no-single-player-mod-screen)`): a right click inserts, the connector
//! binds, and `/actuallyadditions info` is the readout. A broken face keeps nothing
//! (upstream's loot is a plain self-drop; the binding never travels). The itemface and
//! booster crafts key unshipped ids (`ender_casing`, `advanced_coil`,
//! `diamatine_crystal`), so they are not carried; the connector's craft resolves and is.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Direction, Hand, Host,
    HostSide, HostTransaction, ITEMS, InteractionResult, ItemPart, ItemPlace, ItemResource,
    ItemStack, LevelHost, LevelRef, LevelSide, ModContainer, Registrar, ServerHost, Tag, Text,
    UseOnEvent,
};

use crate::runtime::{
    PhantomFace, phantom_binding_valid, phantom_container_signal, phantom_in_range, phantom_range,
    restored_phantom_face,
};

/// The Phantom Itemface block (`ActuallyBlocks.PHANTOM_ITEMFACE`).
pub(crate) const PHANTOM_ITEMFACE: &str = "actuallyadditions:phantom_itemface";
/// The Phantom Booster block (`ActuallyBlocks.PHANTOM_BOOSTER`): content-only upstream
/// (its block entity is commented out), counted by block id above a face.
pub(crate) const PHANTOM_BOOSTER: &str = "actuallyadditions:phantom_booster";
/// The Phantom Connector item (`ActuallyItems.PHANTOM_CONNECTOR`): stores a clicked
/// block's position, then passes it to a face.
pub(crate) const PHANTOM_CONNECTOR: &str = "actuallyadditions:phantom_connector";
/// Its block entity type, qualified by the mod's namespace at registration.
const PHANTOM_ENTITY: &str = "phantom_itemface_block_entity";
/// The one pass-through slot (upstream fronts the bound handler's slots directly; this
/// subset fronts them through a single slot of its own).
const SLOTS: usize = 1;
/// The connector storage component (the coffee cup's route; upstream's own POSITION and
/// LEVEL component types have no port-side registration in this subset).
const CUSTOM_DATA: &str = "minecraft:custom_data";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare the face: a block entity type and Part and the one automation-fed
/// pass-through slot. The connector item carries the same Part for its `use_on`.
/// The booster is a plain carried content block (no BE, as upstream).
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(PHANTOM_ENTITY)
        .blocks(&["phantom_itemface"])
        .build();
    let block = r.block_key(PHANTOM_ITEMFACE);
    r.block_container(&block, phantom_container());
    let connector = r.item_key(PHANTOM_CONNECTOR);
    r.item_part(connector, PhantomPart);
    if let Err(error) = r.block_entity_part(&kind, PhantomPart) {
        let _ = error;
    }
}

/// The pass-through slot: automation inserts from every face and takes nothing out (the
/// extract-through-proxy direction has no provider surface in this subset).
#[must_use]
pub fn phantom_container() -> ModContainer {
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
// The saved state (the bound position as ints behind an explicit flag)
// ---------------------------------------------------------------------------

/// A saved int, `None` when absent or of another type.
fn int_opt(saved: &Tag, key: &str) -> Option<i32> {
    match saved.get(key) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// Write the face back into a saved compound.
pub(crate) fn write_pf(saved: &mut Tag, state: &PhantomFace) {
    let set = |saved: &mut Tag, key: &str, value: i32| {
        if let Tag::Compound(nbt) = saved {
            nbt.insert(key.into(), Tag::Int(value));
        }
    };
    match state.bound {
        Some([x, y, z]) => {
            set(saved, "bound", 1);
            set(saved, "bx", x);
            set(saved, "by", y);
            set(saved, "bz", z);
        }
        None => set(saved, "bound", 0),
    }
}

/// The face a saved compound holds. A fresh compound (no keys) reads upstream's
/// default: unbound (no connector pass yet).
pub(crate) fn read_pf(saved: &Tag) -> PhantomFace {
    restored_phantom_face(
        int_opt(saved, "bound").unwrap_or(0),
        int_opt(saved, "bx").unwrap_or(0),
        int_opt(saved, "by").unwrap_or(0),
        int_opt(saved, "bz").unwrap_or(0),
    )
}

// ---------------------------------------------------------------------------
// The connector's stored position (on the stack, in minecraft:custom_data)
// ---------------------------------------------------------------------------

/// The position and dimension a connector stack carries (`ItemPhantomConnector
/// .getStoredPosition/.getStoredWorld`), `None` while nothing is stored. The keys are
/// this port's (`ax`/`ay`/`az`/`adim` under the coffee cup's custom_data route).
fn stored_connection(stack: &ItemStack) -> Option<([i32; 3], String)> {
    let patch = stack.components()?;
    let Tag::Compound(data) = patch.as_nbt().get(&CUSTOM_DATA.into())? else {
        return None;
    };
    let int = |key: &str| match data.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    };
    let dim = match data.get(&"adim".into()) {
        Some(Tag::String(value)) => value.to_string_lossy(),
        _ => return None,
    };
    Some(([int("ax")?, int("ay")?, int("az")?], dim))
}

/// A patch component carrying `stored` (or an empty custom_data while clearing, which
/// the reader above reads as nothing stored).
fn connection_patch(stored: Option<([i32; 3], &str)>) -> Compound {
    let mut data = Compound::new();
    if let Some(([x, y, z], dim)) = stored {
        data.insert("ax".into(), Tag::Int(x));
        data.insert("ay".into(), Tag::Int(y));
        data.insert("az".into(), Tag::Int(z));
        data.insert("adim".into(), Tag::String(dim.into()));
    }
    let mut patch = Compound::new();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    patch
}

/// Rewrite the held connector stack's storage in place (`stack.set/remove`, through the
/// pin's held-stack edit): store `stored`, or clear it while `None`.
fn write_connection(
    host: &mut dyn ServerHost,
    player: u128,
    hand: Hand,
    stored: Option<([i32; 3], &str)>,
) -> bool {
    let place = ItemPlace::PlayerHand { player, hand };
    let patch = connection_patch(stored);
    host.transaction(|host, tx| -> Result<bool, ()> {
        Ok(place.edit(host, tx, |stack| {
            let _ = stack.apply_components(&patch);
        }))
    })
    .unwrap_or(false)
}

/// Bind the face at `pos` in `level` to `target` (`setBoundPosition`, `:68`): the
/// target is written into the face's saved compound. True when the write landed.
fn bind_face(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], target: [i32; 3]) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let Some(data) = entity.data(&*host) else {
        return false;
    };
    let mut tag = Tag::Compound(data);
    write_pf(
        &mut tag,
        &PhantomFace {
            bound: Some(target),
        },
    );
    match tag {
        Tag::Compound(inner) => entity.replace_data(&mut *host, inner).is_ok(),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// The reach: binding validity, booster range, bound handler
// ---------------------------------------------------------------------------

/// Whether the bound player-facing state of a face right now: unbound (no connector
/// pass yet), stale (the binding points at a phantom tile or the face itself, so it
/// clears), out-of-range (past the boosted range), no-handler (in range but the bound
/// block answers no item handler), or live (transfers run).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PhantomReach {
    Unbound,
    OutOfRange {
        range: i64,
    },
    NoHandler {
        range: i64,
        bound: [i32; 3],
    },
    Live {
        range: i64,
        bound: [i32; 3],
        side: Direction,
    },
}

/// The boosters in the three cells directly above `pos` (`upgradeRange`'s walk).
pub(crate) fn boosters_above(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> [bool; 3] {
    std::array::from_fn(|i| {
        let above = [pos[0], pos[1] + 1 + i as i32, pos[2]];
        level
            .block(host, above)
            .is_some_and(|key| key.id(host) == PHANTOM_BOOSTER)
    })
}

/// The first facing on which the bound block answers an item handler with slots
/// (`TileEntityPhantomItemface.isBoundThingInRange`'s any-facing check, `:54-58`).
fn bound_side(host: &mut dyn ServerHost, level: LevelRef, bound: [i32; 3]) -> Option<Direction> {
    Direction::ALL.into_iter().find(|side| {
        level
            .capability(&mut *host, &ITEMS, bound, Some(side.opposite()))
            .is_some_and(|handler| handler.size(&mut *host) > 0)
    })
}

/// Resolve the face's reach in `level`. A stale binding (self or phantom target) reads
/// `Unbound` and reports the cleared state in the returned face, so the tick writes the
/// clear once (`hasBoundPosition` nulling it, `:143-145`).
pub(crate) fn resolve(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: PhantomFace,
) -> (PhantomFace, PhantomReach) {
    let Some(bound) = state.bound else {
        return (state, PhantomReach::Unbound);
    };
    let range = phantom_range(boosters_above(&*host, level, pos));
    let bound_is_phantom = level
        .block(&*host, bound)
        .is_some_and(|key| key.id(&*host) == PHANTOM_ITEMFACE);
    if !phantom_binding_valid(bound, pos, bound_is_phantom) {
        return (PhantomFace::default(), PhantomReach::Unbound);
    }
    if !phantom_in_range(bound, pos, range) {
        return (state, PhantomReach::OutOfRange { range });
    }
    match bound_side(host, level, bound) {
        Some(side) => (state, PhantomReach::Live { range, bound, side }),
        None => (state, PhantomReach::NoHandler { range, bound }),
    }
}

/// The bound handler's vanilla container signal (`getComparatorStrength` forwarding,
/// `:192-203`): (amount, item max stack) per slot of the bound inventory.
fn bound_signal(
    host: &mut dyn ServerHost,
    level: LevelRef,
    bound: [i32; 3],
    side: Direction,
) -> i32 {
    let Some(handler) = level.capability(&mut *host, &ITEMS, bound, Some(side.opposite())) else {
        return 0;
    };
    let size = handler.size(&mut *host);
    let mut slots: Vec<(u32, u32)> = Vec::with_capacity(size);
    for index in 0..size {
        let place = ItemPlace::BlockEntity {
            level,
            pos: bound,
            side: Some(side.opposite()),
            slot: index,
        };
        let limit = place
            .stack(&mut *host)
            .and_then(|stack| host.max_stack_size(stack.item()))
            .unwrap_or(DEFAULT_STACK);
        slots.push((handler.amount(&mut *host, index), limit));
    }
    phantom_container_signal(&slots)
}

/// The report line the harness parses: the pass-through slot as `item xN@0`, the bound
/// target and reach state, the boosted range and the tick.
pub(crate) fn line(
    pos: [i32; 3],
    state: &PhantomFace,
    slot: Option<(&str, u32)>,
    reach: PhantomReach,
    t: i64,
) -> String {
    let inv = match slot {
        Some((item, count)) => format!("{item} x{count}@0"),
        None => "empty".to_owned(),
    };
    let range = match reach {
        PhantomReach::Live { range, .. }
        | PhantomReach::OutOfRange { range }
        | PhantomReach::NoHandler { range, .. } => range,
        PhantomReach::Unbound => phantom_range([false; 3]),
    };
    let who = match (state.bound, reach) {
        (Some([x, y, z]), PhantomReach::Live { .. }) => format!("bound {x},{y},{z}"),
        (Some([x, y, z]), PhantomReach::OutOfRange { .. }) => {
            format!("bound {x},{y},{z} out-of-range")
        }
        (Some([x, y, z]), PhantomReach::NoHandler { .. }) => {
            format!("bound {x},{y},{z} no-handler")
        }
        _ => "unbound".to_owned(),
    };
    format!(
        "Phantom Itemface at {},{},{}: inv {inv} ({who}, range {range}, t={t})",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The tick: forward into the bound inventory, mirror its signal
// ---------------------------------------------------------------------------

/// Forward the pass-through slot into the bound inventory (`insertItem` on the
/// forwarded handler): as much of the held stack as it takes, in one transaction, and
/// the slot shrinks by exactly what moved. True when anything moved.
fn forward(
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
    if let Some(handler) = level.capability(&mut *host, &ITEMS, bound, Some(side.opposite())) {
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
        return true;
    }
    false
}

/// One server tick: resolve the binding (clearing a stale one), forward the slot into
/// the bound inventory while live, and mirror the bound inventory's signal for the
/// comparator. Unbound, out-of-range or handler-less, nothing moves and the stack is
/// held. True when the saved state or the slot changed.
fn tick_pf(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_pf(saved);
    let mut state = before;
    let slot_before = crate::breakerplacer::slot_text(&*host, items, 0);
    if let Some(level) = level {
        let (resolved, reach) = resolve(host, level, pos, state);
        state = resolved;
        if let PhantomReach::Live { bound, side, .. } = reach {
            let _ = forward(host, level, bound, side, items);
            let signal = bound_signal(host, level, bound, side);
            crate::support::publish_analog_value(host, level, pos, signal);
        } else {
            crate::support::publish_analog_value(host, level, pos, 0);
        }
    }
    let slot_after = crate::breakerplacer::slot_text(&*host, items, 0);
    let changed = state != before || slot_after != slot_before;
    write_pf(saved, &state);
    changed
}

// ---------------------------------------------------------------------------
// The clicks and the connector
// ---------------------------------------------------------------------------

/// The connector pass on a face (`ItemPhantomConnector.useOn`'s phantom branch,
/// `:65-77`): a stored position in this level binds the face and clears the storage;
/// nothing stored (or another dimension) fails the click. Shared by the face's own
/// click and the connector item's `use_on` so either route binds exactly once.
pub(crate) fn pass_to_face(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    stack: &ItemStack,
    player: u128,
    hand: Hand,
) -> Option<InteractionResult> {
    let Some((target, dim)) = stored_connection(stack) else {
        return Some(InteractionResult::Fail);
    };
    if level.dimension().id(&*host).as_deref() != Some(dim.as_str()) {
        return Some(InteractionResult::Fail);
    }
    if !bind_face(host, level, pos, target) {
        return Some(InteractionResult::Fail);
    }
    let _ = write_connection(host, player, hand, None);
    Some(InteractionResult::Success)
}

/// The face click: a held connector passes its stored target to the face (the bind
/// route above); any other held stack inserts into the pass-through slot (the tick
/// forwards it, never the click); an empty hand reads the status. There is no GUI at
/// this pin (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != PHANTOM_ITEMFACE {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if held.item().id(&*host) == PHANTOM_CONNECTOR {
        return pass_to_face(host, level, pos, held, click.player, click.hand);
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    crate::iteminterface::insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

/// The connector store, on the pin's global right-click pre-hook: measured in game
/// (probe-phantomface-0.2.37.log) that `ItemPart::use_on` never runs when the clicked
/// block consumes the click (a chest opens and the item phase ends), so storing a
/// chest's position cannot ride `use_on` at this pin. `right_click_block` hears the
/// click before the block consumes it (the bibliocraft menu precedent): a connector
/// click on any block but a face stores that block's position and dimension on the
/// held stack and consumes the click (upstream's `useOn` SUCCESS, `:81-85`), so the
/// chest does not open behind it. A face click is left to the pass routes.
pub(crate) fn on_right_click_block(
    host: HostSide<'_>,
    event: &mut mod_api::RightClickBlockEvent<'_>,
) -> mod_api::Flow {
    use mod_api::Flow;
    if event.cancelled {
        return Flow::Continue;
    }
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };
    let click = event.click;
    let Some(stack) = click.stack.filter(|stack| stack.count() > 0) else {
        return Flow::Continue;
    };
    if stack.item().id(&*host) != PHANTOM_CONNECTOR {
        return Flow::Continue;
    }
    let Some(player) = host.player(click.player) else {
        return Flow::Continue;
    };
    let Some(level) = player.level(&*host) else {
        return Flow::Continue;
    };
    let kind = level
        .block(&*host, click.pos)
        .map(|key| key.id(&*host))
        .unwrap_or_default();
    if kind == PHANTOM_ITEMFACE
        || kind == crate::liquiface::PHANTOM_LIQUIFACE
        || kind == crate::energyface::PHANTOM_ENERGYFACE
        || kind == crate::phantomworker::PHANTOM_PLACER
        || kind == crate::phantomworker::PHANTOM_BREAKER
        || kind == crate::redstoneface::PHANTOM_REDSTONEFACE
    {
        return Flow::Continue;
    }
    let Some(dim) = level.dimension().id(&*host) else {
        return Flow::Continue;
    };
    let _ = write_connection(host, click.player, click.hand, Some((click.pos, &dim)));
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

/// The connector's `use_on`: on a face it passes the stored target (the click branch
/// above). The store half of upstream's `useOn` lives in `on_right_click_block` (see
/// there); this arm only ever sees a face, because a consuming block ends the click
/// before the item phase runs. Server side only.
fn connector_use_on(
    host: &mut dyn ServerHost,
    event: &mut UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let player = host.player(event.player)?;
    let level = player.level(&*host)?;
    let kind = level.block(&*host, event.pos).map(|key| key.id(&*host))?;
    if kind == PHANTOM_ITEMFACE
        || kind == crate::liquiface::PHANTOM_LIQUIFACE
        || kind == crate::energyface::PHANTOM_ENERGYFACE
        || kind == crate::phantomworker::PHANTOM_PLACER
        || kind == crate::phantomworker::PHANTOM_BREAKER
        || kind == crate::redstoneface::PHANTOM_REDSTONEFACE
    {
        return pass_to_face(
            host,
            level,
            event.pos,
            event.stack,
            event.player,
            event.hand,
        );
    }
    let dim = level.dimension().id(&*host)?;
    let _ = write_connection(host, event.player, event.hand, Some((event.pos, &dim)));
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Part (face block + block entity + connector item)
// ---------------------------------------------------------------------------

/// The shared Part behaviour for the face and its connector.
pub(crate) struct PhantomPart;

#[mod_api::horizon_part]
impl BlockPart for PhantomPart {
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

    /// `BlockPhantom` analog forwarding (`TileEntityPhantomface.getComparatorStrength`):
    /// the face claims an analog output; the tick mirrors the bound inventory's signal.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(PHANTOM_ITEMFACE) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(PHANTOM_ITEMFACE) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PhantomPart {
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
        let changed = tick_pf(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[mod_api::horizon_part]
impl ItemPart for PhantomPart {
    /// The connector's use on a block: store there, pass at a face. The face's own
    /// click makes the same pass first (upstream's `Item.useOn` runs after the block
    /// lets the click through, and the pin asks the block Part first), so the second
    /// pass finds the storage cleared and fails harmlessly — the bind already landed.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        connector_use_on(host, event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phantom_face_declares_one_automation_fed_pass_through_slot() {
        let container = phantom_container();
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
    fn the_phantom_state_reads_back_from_its_compound() {
        // A fresh compound (no keys) is upstream's default: nothing bound yet.
        assert_eq!(
            read_pf(&Tag::Compound(Compound::new())),
            PhantomFace::default()
        );
        let bound = PhantomFace {
            bound: Some([0, 0, 0]),
        };
        let mut tag = Tag::Compound(Compound::new());
        write_pf(&mut tag, &bound);
        assert_eq!(
            read_pf(&tag),
            bound,
            "the explicit flag binds the origin upstream's sync sentinel cannot name"
        );
        write_pf(&mut tag, &PhantomFace::default());
        assert_eq!(
            read_pf(&tag),
            PhantomFace::default(),
            "the cleared flag unbinds (the hasBoundPosition clear's saved shape)"
        );
        let live = line(
            [4, 100, 0],
            &PhantomFace {
                bound: Some([20, 100, 0]),
            },
            Some(("minecraft:coal", 4)),
            PhantomReach::Live {
                range: 32,
                bound: [20, 100, 0],
                side: Direction::Down,
            },
            51,
        );
        assert!(live.contains("Phantom Itemface at 4,100,0: inv minecraft:coal x4@0"));
        assert!(live.contains("bound 20,100,0, range 32, t=51"));
        let unbound = line(
            [4, 100, 0],
            &PhantomFace::default(),
            None,
            PhantomReach::Unbound,
            52,
        );
        assert!(unbound.contains("Phantom Itemface at 4,100,0: inv empty (unbound"));
    }
}
