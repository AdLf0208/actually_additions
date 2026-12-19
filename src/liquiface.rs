//! The Phantom Liquiface (`actuallyadditions:phantom_liquiface`, slice 36 / 0.2.38) —
//! the minimal bound-tank fill-share subset.
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityPhantomLiquiface.java`,
//! `ISharingFluidHandler.java`, `TileEntityBase.java`'s fluid-share branch,
//! `WorldUtil.doFluidInteraction`, `TileEntityPhantomface.java`, the jar's
//! blockstate/model/textures/loot/craft; gate log
//! `evidence/actuallyadditions/repin-11cd443/gate-liquiface-0.2.38.log`). The face
//! tile has **zero slots of its own** (`TileEntityPhantomface:39`): upstream it is a
//! proxy — `getFluidHandler` (`TileEntityPhantomLiquiface:58-66`) forwards the bound
//! block's fluid handler on every face while the bound thing is live (base reach
//! rule plus a bound tile answering `Capabilities.FluidHandler.BLOCK` on some
//! facing, `:43-55`). It also implements `ISharingFluidHandler` with an unbounded
//! total (`Integer.MAX_VALUE`, `:69-71`), all six share sides (`:79-81`) and sharing
//! always on (`:74-76`).
//!
//! The split-share rule (from `TileEntityBase.serverTick:175-195` and
//! `WorldUtil.doFluidInteraction:134-146`): every tick, a sharing handler computes
//! `amount = total / sides.length` over its share sides (a non-positive quotient
//! moves the whole total, `:183-185`) and, per side, simulates draining `amount`
//! from its own handler, fills the neighbour's handler with that fluid, then drains
//! exactly what filled — source decrease equals destination increase, per tick. For
//! the liquiface as a *source* the total is `Integer.MAX_VALUE`, so the bound tank
//! (its handlerFrom through the proxy) drains into adjacent neighbours effectively
//! unbounded. For a *neighbour source* sharing into the liquiface, the source's own
//! total drives it — the shipped Fluid Collector shares its tank amount
//! (`TileEntityFluidCollector:230-242`), so the bound tank fills by `tank/6` a tick.
//!
//! The gate at pin `11cd443`: the bound tank's handler is reachable from the face's
//! tick at any distance (`LevelRef::capability(&FLUIDS, bound, side)`, the `ITEMS`
//! call slice 35 proved over fluids — `ResourceHandler` reads plus `move_resources`
//! writes in a transaction); the binding rides slice 35's connector store/pass
//! routes unchanged (the `right_click_block` pre-hook store and the face click);
//! boosters are the same three block reads above; the comparator rides the slice-14
//! mirror. What has no verified surface is presenting the bound handler as the
//! face's own (`blocked(no-phantom-proxy-provider)`, slices 33-35): so this subset
//! declares no tank and no container on the face and its tick drives the neighbour
//! source's share into the bound tank itself (R2 of the gate log). The liquiface as
//! an unbounded source draining its bound tank (R1), and automation insert/drain
//! through the face, stay behind that same symbol. The redstoneface stays
//! `blocked(no-bound-block-signal-read)`; energyface and the phantom placer/breaker
//! stay deferred.
//!
//! Deviations, each recorded in `notes.md`: no own tank presented (the proxy surface
//! above) — fluid enters the bound tank only by the face tick's share from an
//! adjacent tank, never by automation into the face; the bound tank is a fill target
//! only here (no drain-from-bound leg); the binding is saved behind the explicit
//! flag slice 35 established (upstream keeps it sync-only); the comparator mirrors
//! the bound tank's fullest tank fill (`comparator_strength` over its handler's
//! amount/capacity) rather than reading the bound block's own analog hook; no
//! GUI/HUD/particles (`blocked(no-single-player-mod-screen)`). A broken face keeps
//! nothing (upstream's loot is a plain self-drop). Its craft (bucket / Phantom
//! Itemface / bucket) resolves now that slice 35 ships the itemface, so it is
//! carried.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Direction, FLUIDS, Host,
    HostTransaction, InteractionResult, LevelHost, LevelSide, Registrar, ServerHost, Tag, Text,
    move_resources,
};

use crate::runtime::{
    PhantomFace, comparator_strength, liquiface_share_amount, phantom_binding_valid,
    phantom_in_range, phantom_range,
};

/// The Phantom Liquiface block (`ActuallyBlocks.PHANTOM_LIQUIFACE`).
pub(crate) const PHANTOM_LIQUIFACE: &str = "actuallyadditions:phantom_liquiface";
/// Its block entity type, qualified by the mod's namespace at registration.
const LIQUIFACE_ENTITY: &str = "phantom_liquiface_block_entity";

/// Declare the face: a block entity type and Part, nothing else — upstream's face has
/// zero slots and no tank of its own, and presenting the bound handler as the face's
/// own has no provider surface at this pin (see the module docs).
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(LIQUIFACE_ENTITY)
        .blocks(&["phantom_liquiface"])
        .build();
    if let Err(error) = r.block_entity_part(&kind, LiquifacePart) {
        let _ = error;
    }
}

// ---------------------------------------------------------------------------
// The reach: binding validity, booster range, bound fluid handler
// ---------------------------------------------------------------------------

/// Whether the bound-facing state of a face right now: unbound, stale-cleared,
/// out-of-range, no fluid handler on the bound block, or live (the tick shares into
/// it). The fluid counterpart of slice 35's `PhantomReach`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LiquifaceReach {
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

/// The first facing on which the bound block answers a fluid handler with tanks
/// (`TileEntityPhantomLiquiface.isBoundThingInRange`'s any-facing check, `:47-51`;
/// the laser-relay exclusion has no shipped relay tile to exclude).
fn bound_side(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    bound: [i32; 3],
) -> Option<Direction> {
    Direction::ALL.into_iter().find(|side| {
        level
            .capability(&mut *host, &FLUIDS, bound, Some(side.opposite()))
            .is_some_and(|handler| handler.size(&mut *host) > 0)
    })
}

/// Resolve the face's reach in `level`, clearing a stale binding (self or a shipped
/// phantom face as target, `hasBoundPosition:140-150`) in the returned state.
pub(crate) fn resolve(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    state: PhantomFace,
) -> (PhantomFace, LiquifaceReach) {
    let Some(bound) = state.bound else {
        return (state, LiquifaceReach::Unbound);
    };
    let range = phantom_range(crate::phantomface::boosters_above(&*host, level, pos));
    let bound_id = level.block(&*host, bound).map(|key| key.id(&*host));
    let bound_is_phantom = matches!(
        bound_id.as_deref(),
        Some(crate::phantomface::PHANTOM_ITEMFACE)
            | Some(PHANTOM_LIQUIFACE)
            | Some(crate::redstoneface::PHANTOM_REDSTONEFACE)
    );
    if !phantom_binding_valid(bound, pos, bound_is_phantom) {
        return (PhantomFace::default(), LiquifaceReach::Unbound);
    }
    if !phantom_in_range(bound, pos, range) {
        return (state, LiquifaceReach::OutOfRange { range });
    }
    match bound_side(host, level, bound) {
        Some(side) => (state, LiquifaceReach::Live { range, bound, side }),
        None => (state, LiquifaceReach::NoHandler { range, bound }),
    }
}

/// The report line the harness parses: the bound target and reach state, the boosted
/// range and the tick (slice 35's line shape, without an inventory).
pub(crate) fn line(pos: [i32; 3], state: &PhantomFace, reach: LiquifaceReach, t: i64) -> String {
    let range = match reach {
        LiquifaceReach::Live { range, .. }
        | LiquifaceReach::OutOfRange { range }
        | LiquifaceReach::NoHandler { range, .. } => range,
        LiquifaceReach::Unbound => phantom_range([false; 3]),
    };
    let who = match (state.bound, reach) {
        (Some([x, y, z]), LiquifaceReach::Live { .. }) => format!("bound {x},{y},{z}"),
        (Some([x, y, z]), LiquifaceReach::OutOfRange { .. }) => {
            format!("bound {x},{y},{z} out-of-range")
        }
        (Some([x, y, z]), LiquifaceReach::NoHandler { .. }) => {
            format!("bound {x},{y},{z} no-handler")
        }
        _ => "unbound".to_owned(),
    };
    format!(
        "Phantom Liquiface at {},{},{}: ({who}, range {range}, t={t})",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The tick: the neighbours' shares into the bound tank, the comparator mirror
// ---------------------------------------------------------------------------

/// The total fluid across one handler (the sharing source's `total`: its tank amount,
/// `TileEntityFluidCollector:230-232`).
fn total_mb(
    host: &mut dyn ServerHost,
    handler: &mod_api::Capability<dyn mod_api::ResourceHandler<mod_api::FluidResource>>,
) -> u32 {
    (0..handler.size(&mut *host))
        .map(|index| handler.amount(&mut *host, index))
        .sum()
}

/// The bound tank's comparator mirror (`getComparatorStrength` forwarding,
/// `TileEntityPhantomface:192-203`): the fullest tank's fill strength over its
/// handler's (amount, capacity) pairs, in the machines' own formula.
fn bound_signal(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    bound: [i32; 3],
    side: Direction,
) -> i32 {
    let Some(handler) = level.capability(&mut *host, &FLUIDS, bound, Some(side.opposite())) else {
        return 0;
    };
    let mut best = 0;
    for index in 0..handler.size(&mut *host) {
        let Some(resource) = handler.resource(&mut *host, index) else {
            continue;
        };
        let amount = i32::try_from(handler.amount(&mut *host, index)).unwrap_or(i32::MAX);
        let capacity =
            i32::try_from(handler.capacity(&mut *host, index, &resource)).unwrap_or(i32::MAX);
        best = best.max(comparator_strength(amount, capacity));
    }
    best
}

/// One tick's share from every adjacent tank into the bound tank: per neighbour side
/// (Direction order, as upstream's loop), the source's total split six ways
/// (`liquiface_share_amount`), moved exactly source->bound in one transaction
/// (`WorldUtil.doFluidInteraction`'s simulate-fill-drain, the pin's
/// `move_resources`). The bound cell itself, when adjacent, is skipped: a tank does
/// not share into itself through its own face. True when anything moved.
fn share_in(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    bound: [i32; 3],
    side: Direction,
) -> bool {
    let Some(to) = level.capability(&mut *host, &FLUIDS, bound, Some(side.opposite())) else {
        return false;
    };
    let mut moved_any = false;
    for dir in Direction::ALL {
        let step = dir.normal();
        let neighbour = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
        if neighbour == bound {
            continue;
        }
        let Some(from) = level.capability(&mut *host, &FLUIDS, neighbour, Some(dir.opposite()))
        else {
            continue;
        };
        let total = total_mb(&mut *host, &from);
        if total == 0 {
            continue;
        }
        let share = liquiface_share_amount(total);
        let moved = host
            .transaction(|host, tx| move_resources(host, &from, &to, |_| true, share, tx))
            .unwrap_or(0);
        moved_any |= moved > 0;
    }
    moved_any
}

/// One server tick: resolve the binding (clearing a stale one), share the adjacent
/// tanks into the bound tank while live, and mirror the bound tank's signal.
/// Unbound, out-of-range or handler-less, nothing moves. True when the saved state
/// or a tank changed.
fn tick_lq(
    host: &mut dyn ServerHost,
    level: Option<mod_api::LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
) -> bool {
    let before = crate::phantomface::read_pf(saved);
    let mut state = before;
    let mut moved = false;
    if let Some(level) = level {
        let (resolved, reach) = resolve(host, level, pos, state);
        state = resolved;
        if let LiquifaceReach::Live { bound, side, .. } = reach {
            moved = share_in(host, level, pos, bound, side);
            let signal = bound_signal(host, level, bound, side);
            crate::support::publish_analog_value(host, level, pos, signal);
        } else {
            crate::support::publish_analog_value(host, level, pos, 0);
        }
    }
    crate::phantomface::write_pf(saved, &state);
    state != before || moved
}

// ---------------------------------------------------------------------------
// The clicks: the connector pass, the status read
// ---------------------------------------------------------------------------

/// The face click: a held connector passes its stored target to the face (slice 35's
/// shared pass); any other held stack is left to the engine (there is no tank here
/// for it to reach — automation through the face is the blocked proxy surface); an
/// empty hand reads the status. There is no GUI at this pin.
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&mod_api::ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != PHANTOM_LIQUIFACE {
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

/// The liquiface's Part behaviour.
pub(crate) struct LiquifacePart;

#[mod_api::horizon_part]
impl BlockPart for LiquifacePart {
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
    /// the face claims an analog output; the tick mirrors the bound tank's signal.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(PHANTOM_LIQUIFACE) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(PHANTOM_LIQUIFACE) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for LiquifacePart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<mod_api::Compound> {
        Some(mod_api::Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = crate::support::in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_lq(host, level, pos, &mut saved);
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
    fn the_liquiface_line_names_its_binding_and_range() {
        let live = line(
            [4, 100, 0],
            &PhantomFace {
                bound: Some([20, 100, 0]),
            },
            LiquifaceReach::Live {
                range: 32,
                bound: [20, 100, 0],
                side: Direction::Down,
            },
            51,
        );
        assert!(live.contains("Phantom Liquiface at 4,100,0: (bound 20,100,0, range 32, t=51"));
        let unbound = line(
            [4, 100, 0],
            &PhantomFace::default(),
            LiquifaceReach::Unbound,
            52,
        );
        assert!(unbound.contains("Phantom Liquiface at 4,100,0: (unbound, range 16, t=52"));
    }
}
