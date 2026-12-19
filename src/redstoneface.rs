//! The Phantom Redstoneface (`actuallyadditions:phantom_redstoneface`,
//! slice 41 / 0.2.41) — the bound block's per-facing signal mirror.
//!
//! Read from the artefact at `cd9d9c63`
//! (`TileEntityPhantomRedstoneface.java`, `BlockPhantom.java` signal
//! overrides, `TileEntityPhantomface.java` binding/range). Each server
//! tick, while the bound thing is in range, the face copies the bound
//! block's weak and strong signal on every facing
//! (`boundState.getSignal/getDirectSignal`, `:50-54`) into its provides
//! arrays; the block then answers weak/strong queries per facing from
//! those arrays (`BlockPhantom.getSignal/getDirectSignal:51-71`,
//! signal source only for this variant). Unbound or out of range the
//! arrays stand at their last values (a fresh face provides zero
//! everywhere).
//!
//! The gate at pin `7ec3f5b` (gate log
//! `evidence/actuallyadditions-redstoneface/gate.log`): the read
//! surface slice 35 lacked at `11cd443` now exists —
//! `LevelRef::signal`/`direct_signal` (the game's own
//! `SignalGetter.getSignal/getDirectSignal` reads, mods' `block_signal`
//! parts included) — and the provide side is the pin's `block_signal`
//! listen hook plus `is_signal_source`. The comparator keeps the
//! slice-35 shape (the inherited `getComparatorStrength` forwards the
//! bound analog upstream; with no bound-analog read surface, the tick
//! mirrors the bound handler's container signal where one answers,
//! else 0 — `blocked(no-bound-analog-read)` for the generic case).
//! Binding, boosters and the connector pass ride slice 35 unchanged.
//!
//! Deviations, recorded in `notes.md`: the binding is saved behind
//! slice 35's explicit flag (upstream keeps it sync-only); the
//! provides arrays are mirrored into a tick-published cache the
//! `block_signal` hook answers from (the pin hook must not read the
//! world — the slice-14 analog mirror's pattern), at most one tick
//! old; no GUI/HUD (`blocked(no-single-player-mod-screen)`).

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Direction, Host,
    InteractionResult, ItemStack, LevelHost, LevelSide, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    PhantomFace, phantom_binding_valid, phantom_container_signal, phantom_in_range, phantom_range,
    redstone_mirror, redstone_signal_index,
};

/// The Phantom Redstoneface block (`ActuallyBlocks.PHANTOM_REDSTONEFACE`).
pub(crate) const PHANTOM_REDSTONEFACE: &str = "actuallyadditions:phantom_redstoneface";
/// Its block entity type, qualified by the mod's namespace at registration.
const REDSTONEFACE_ENTITY: &str = "phantom_redstoneface_block_entity";
/// Vanilla `Direction.values()` order (DOWN, UP, NORTH, SOUTH, WEST, EAST),
/// the provides array indices upstream indexes by `side.ordinal()`.
const DIR_ORDER: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

/// Declare the face: a block entity type and Part, nothing else —
/// upstream's face tile has zero slots of its own.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(REDSTONEFACE_ENTITY)
        .blocks(&["phantom_redstoneface"])
        .build();
    if let Err(error) = r.block_entity_part(&kind, RedstonefacePart) {
        let _ = error;
    }
}

// ---------------------------------------------------------------------------
// The provides cache (the block_signal hook answers from the tick mirror,
// slice 14's analog pattern: the hook must not read the world)
// ---------------------------------------------------------------------------

type SignalCache = HashMap<(String, [i32; 3]), ([i32; 6], [i32; 6])>;

static SIGNALS: LazyLock<Mutex<SignalCache>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Drop the signal mirror when a world opens or closes (the analog cache's site).
pub(crate) fn clear_signal_cache() {
    SIGNALS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clear();
}

/// The provides arrays mirrored at `pos` in `dimension`, zero before the
/// first tick published here.
fn signals_at(dimension: &str, pos: [i32; 3]) -> ([i32; 6], [i32; 6]) {
    SIGNALS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&(dimension.to_owned(), pos))
        .copied()
        .unwrap_or(([0; 6], [0; 6]))
}

/// Publish the mirror; true when a neighbour wake is due (value changed).
fn publish_signals(dimension: String, pos: [i32; 3], arrays: ([i32; 6], [i32; 6])) -> bool {
    let mut map = SIGNALS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    map.insert((dimension, pos), arrays) != Some(arrays)
}

// ---------------------------------------------------------------------------
// The saved provides arrays (weak0..5/strong0..5 beside the binding keys)
// ---------------------------------------------------------------------------

/// The stored provides arrays (absent keys read 0, upstream's fresh arrays).
pub(crate) fn read_provides(saved: &Tag) -> ([i32; 6], [i32; 6]) {
    let get = |key: &str| match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    (
        std::array::from_fn(|i| get(&format!("weak{i}"))),
        std::array::from_fn(|i| get(&format!("strong{i}"))),
    )
}

/// Write the provides arrays into a saved compound.
fn write_provides(saved: &mut Tag, weak: [i32; 6], strong: [i32; 6]) {
    const WEAK_KEYS: [&str; 6] = ["weak0", "weak1", "weak2", "weak3", "weak4", "weak5"];
    const STRONG_KEYS: [&str; 6] = [
        "strong0", "strong1", "strong2", "strong3", "strong4", "strong5",
    ];
    if let Tag::Compound(nbt) = saved {
        for (key, value) in WEAK_KEYS.iter().zip(weak.iter()) {
            nbt.insert((*key).into(), Tag::Int(*value));
        }
        for (key, value) in STRONG_KEYS.iter().zip(strong.iter()) {
            nbt.insert((*key).into(), Tag::Int(*value));
        }
    }
}

// ---------------------------------------------------------------------------
// The reach: binding validity + booster range (no handler requirement —
// any bound block's signals mirror)
// ---------------------------------------------------------------------------

/// Whether the bound-facing state of a face right now: unbound,
/// stale-cleared, out-of-range, or live (the tick mirrors signals).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RedstoneReach {
    Unbound,
    OutOfRange { range: i64 },
    Live { range: i64, bound: [i32; 3] },
}

/// The bound block ids that are shipped phantom tiles (a binding to one
/// clears, `hasBoundPosition:140-150`).
fn bound_is_phantom(id: Option<&str>) -> bool {
    matches!(
        id,
        Some(crate::phantomface::PHANTOM_ITEMFACE)
            | Some(crate::liquiface::PHANTOM_LIQUIFACE)
            | Some(crate::energyface::PHANTOM_ENERGYFACE)
            | Some(crate::phantomworker::PHANTOM_PLACER)
            | Some(crate::phantomworker::PHANTOM_BREAKER)
            | Some(PHANTOM_REDSTONEFACE)
    )
}

/// Resolve the face's reach in `level`, clearing a stale binding in the
/// returned state.
pub(crate) fn resolve(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    state: PhantomFace,
) -> (PhantomFace, RedstoneReach) {
    let Some(bound) = state.bound else {
        return (state, RedstoneReach::Unbound);
    };
    let range = phantom_range(crate::phantomface::boosters_above(&*host, level, pos));
    let bound_id = level.block(&*host, bound).map(|key| key.id(&*host));
    if !phantom_binding_valid(bound, pos, bound_is_phantom(bound_id.as_deref())) {
        return (PhantomFace::default(), RedstoneReach::Unbound);
    }
    if !phantom_in_range(bound, pos, range) {
        return (state, RedstoneReach::OutOfRange { range });
    }
    (state, RedstoneReach::Live { range, bound })
}

/// The report line the harness parses: binding and reach, the provides
/// arrays in vanilla Direction order, boosted range, tick.
pub(crate) fn line(
    pos: [i32; 3],
    state: &PhantomFace,
    weak: [i32; 6],
    strong: [i32; 6],
    reach: RedstoneReach,
    t: i64,
) -> String {
    let range = match reach {
        RedstoneReach::Live { range, .. } | RedstoneReach::OutOfRange { range } => range,
        RedstoneReach::Unbound => phantom_range([false; 3]),
    };
    let who = match (state.bound, reach) {
        (Some([x, y, z]), RedstoneReach::Live { .. }) => format!("bound {x},{y},{z}"),
        (Some([x, y, z]), RedstoneReach::OutOfRange { .. }) => {
            format!("bound {x},{y},{z} out-of-range")
        }
        _ => "unbound".to_owned(),
    };
    let join = |values: [i32; 6]| {
        values
            .iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "Phantom Redstoneface at {},{},{}: ({who}, range {range}, weak {}, strong {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        join(weak),
        join(strong),
    )
}

// ---------------------------------------------------------------------------
// The tick: mirror the bound block's per-facing signals, mirror comparator
// ---------------------------------------------------------------------------

/// The bound handler's container signal where the bound block answers an
/// item handler on some facing (the slice-35 comparator deviation shape);
/// 0 when it answers none (a wire bound block's analog is 0 upstream too).
fn bound_container_signal(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    bound: [i32; 3],
) -> i32 {
    for side in DIR_ORDER {
        let face = side.opposite();
        let Some(handler) = level.capability(&mut *host, &mod_api::ITEMS, bound, Some(face)) else {
            continue;
        };
        let size = handler.size(&mut *host);
        if size == 0 {
            continue;
        }
        let mut slots: Vec<(u32, u32)> = Vec::with_capacity(size);
        for index in 0..size {
            let place = mod_api::ItemPlace::BlockEntity {
                level,
                pos: bound,
                side: Some(face),
                slot: index,
            };
            let limit = place
                .stack(&mut *host)
                .and_then(|stack| host.max_stack_size(stack.item()))
                .unwrap_or(64);
            slots.push((handler.amount(&mut *host, index), limit));
        }
        return phantom_container_signal(&slots);
    }
    0
}

/// One server tick: resolve the binding, mirror the bound block's
/// per-facing signals while live (upstream `:45-57`), publish the cache
/// and wake neighbours on change, mirror the comparator. True when the
/// saved state or provides changed.
fn tick_rf(
    host: &mut dyn ServerHost,
    level: Option<mod_api::LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
) -> bool {
    let before = crate::phantomface::read_pf(saved);
    let previous = read_provides(saved);
    let mut state = before;
    let mut now = previous;
    if let Some(level) = level {
        let (resolved, reach) = resolve(host, level, pos, state);
        state = resolved;
        let bound = match reach {
            RedstoneReach::Live { bound, .. } => Some(bound),
            _ => None,
        };
        let read = bound.map(|bound| {
            let weak =
                std::array::from_fn(|i| level.signal(&*host, bound, DIR_ORDER[i]).unwrap_or(0));
            let strong = std::array::from_fn(|i| {
                level
                    .direct_signal(&*host, bound, DIR_ORDER[i])
                    .unwrap_or(0)
            });
            (weak, strong)
        });
        now = redstone_mirror(bound.is_some(), read, previous);
        let dimension = level.dimension().id(&*host).unwrap_or_default();
        if publish_signals(dimension, pos, now)
            && let Some(block_state) = level.block_state(&*host, pos)
        {
            let _ = level.update_neighbors(
                host,
                pos,
                block_state,
                mod_api::NeighbourUpdate::Neighbours,
            );
        }
        let signal = bound.map_or(0, |bound| bound_container_signal(host, level, bound));
        crate::support::publish_analog_value(host, level, pos, signal);
    }
    let changed = state != before || now != previous;
    crate::phantomface::write_pf(saved, &state);
    write_provides(saved, now.0, now.1);
    changed
}

// ---------------------------------------------------------------------------
// The clicks: the connector pass, the status read
// ---------------------------------------------------------------------------

/// The face click: a held connector passes its stored target to the face
/// (slice 35's shared pass); any other held stack is left to the engine;
/// an empty hand reads the status. There is no GUI at this pin.
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != PHANTOM_REDSTONEFACE {
        return None;
    }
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
    None
}

// ---------------------------------------------------------------------------
// The Part (the face block + block entity)
// ---------------------------------------------------------------------------

/// The redstoneface's Part behaviour.
pub(crate) struct RedstonefacePart;

/// The vanilla ordinal of a direction (DOWN, UP, NORTH, SOUTH, WEST, EAST).
fn dir_index(dir: Direction) -> usize {
    match dir {
        Direction::Down => 0,
        Direction::Up => 1,
        Direction::North => 2,
        Direction::South => 3,
        Direction::West => 4,
        Direction::East => 5,
    }
}

#[mod_api::horizon_part]
impl BlockPart for RedstonefacePart {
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

    /// `BlockPhantom.isSignalSource`: only the redstoneface is a source.
    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut mod_api::IsSignalSourceEvent) {
        if level.state_block(event.state) == Some(PHANTOM_REDSTONEFACE) {
            event.source = true;
        }
    }

    /// `BlockPhantom.getSignal/getDirectSignal`: answer from the tick
    /// mirror. The pin hook's `face` is the opposite of the
    /// vanilla-passed direction, so the array index flips the pair.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut mod_api::BlockSignalEvent) {
        if level.state_block(event.state) != Some(PHANTOM_REDSTONEFACE) {
            return;
        }
        let (weak, strong) = signals_at(
            event.dimension.key().id(),
            [event.pos.x, event.pos.y, event.pos.z],
        );
        let index = redstone_signal_index(dir_index(event.face));
        event.signal = if event.direct {
            strong[index]
        } else {
            weak[index]
        };
    }

    /// `TileEntityPhantomface.getComparatorStrength` forwarding: the face
    /// claims an analog output; the tick mirrors the bound signal.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(PHANTOM_REDSTONEFACE) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(PHANTOM_REDSTONEFACE) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for RedstonefacePart {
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
        let pos = event.pos;
        let level = crate::support::in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_rf(host, level, pos, &mut saved);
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
    fn the_redstoneface_line_names_binding_arrays_and_range() {
        let live = line(
            [4, 100, 0],
            &PhantomFace {
                bound: Some([20, 100, 0]),
            },
            [0, 5, 5, 5, 5, 5],
            [0; 6],
            RedstoneReach::Live {
                range: 32,
                bound: [20, 100, 0],
            },
            51,
        );
        assert!(live.contains("Phantom Redstoneface at 4,100,0: (bound 20,100,0, range 32, weak 0,5,5,5,5,5, strong 0,0,0,0,0,0, t=51)"));
        let unbound = line(
            [4, 100, 0],
            &PhantomFace::default(),
            [0; 6],
            [0; 6],
            RedstoneReach::Unbound,
            52,
        );
        assert!(
            unbound.contains("Phantom Redstoneface at 4,100,0: (unbound, range 16, weak 0,0,0,0,0,0, strong 0,0,0,0,0,0, t=52")
        );
    }

    #[test]
    fn the_provides_arrays_round_trip_through_the_compound() {
        let mut tag = Tag::Compound(Compound::new());
        assert_eq!(read_provides(&tag), ([0; 6], [0; 6]));
        write_provides(&mut tag, [0, 5, 5, 5, 5, 5], [1, 2, 3, 4, 5, 6]);
        assert_eq!(
            read_provides(&tag),
            ([0, 5, 5, 5, 5, 5], [1, 2, 3, 4, 5, 6])
        );
        assert_eq!(dir_index(Direction::North), 2);
        assert_eq!(dir_index(Direction::East), 5);
    }
}
