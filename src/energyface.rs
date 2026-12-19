//! The Phantom Energyface (`actuallyadditions:phantom_energyface`, slice 37 /
//! 0.2.39) — the minimal bound-buffer transfer subset, both share directions.
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityPhantomEnergyface.java`,
//! `ISharingEnergyProvider.java`, `TileEntityBase.java`'s energy branch,
//! `WorldUtil.doEnergyInteraction`, `TileEntityPhantomface.java`, the jar's
//! blockstate/model/texture/loot/craft; gate log
//! `evidence/actuallyadditions/repin-11cd443/gate-energyface-0.2.39.log`). The
//! face tile has **zero slots and no buffer of its own**
//! (`TileEntityPhantomface:39`): upstream it is a proxy — `getEnergyStorage`
//! (`TileEntityPhantomEnergyface:58-66`) forwards the bound block's energy
//! handler on every face while the bound thing is live (base reach rule plus a
//! bound tile answering `Capabilities.EnergyStorage.BLOCK` on some facing,
//! `:43-55`). It also implements `ISharingEnergyProvider` with an unbounded
//! total (`Integer.MAX_VALUE`, `:69-71`), all six share sides (`:79-81`),
//! sharing always on (`:74-76`) and `canShareTo` always true (`:84-86`).
//!
//! The split-share rule (from `TileEntityBase.serverTick:153-172` and
//! `WorldUtil.doEnergyInteraction:117-132`): every tick, a sharing handler
//! computes `amount = total / sides.length` over its share sides (a
//! non-positive quotient moves the whole total, `:161-163`) and, per side,
//! simulates extracting `amount` from its own handler, receives into the
//! neighbour's handler, then extracts exactly what was received — source
//! decrease equals destination increase, per tick. For the energyface as a
//! *source* the total is `Integer.MAX_VALUE`, so the bound buffer (its
//! handlerFrom through the proxy) drains into adjacent neighbours effectively
//! unbounded. For a *neighbour source* sharing into the energyface, the
//! source's own total drives it — the shipped Coal Generator shares its
//! stored FE (`TileEntityCoalGenerator:153-155`), so the bound buffer fills
//! by `stored/6` a tick.
//!
//! The gate at pin `11cd443`: the bound buffer's handler is reachable from
//! the face's tick at any distance (`LevelRef::capability(&ENERGY, bound,
//! side)` answering the game's `GameEnergy` default for a declared mod
//! buffer — the `ITEMS` call slice 35 and the `FLUIDS` call slice 36 proved
//! over energy), and `move_energy` (the pin primitive the generator's own
//! adjacency push already uses, `support.rs`) moves an exact amount between
//! two arbitrary handles in one transaction, capped by each buffer's
//! declared per-call extract/insert answers. Both directions are therefore
//! **tick-driven** here: R1 (bound -> adjacent sinks, the energyface's own
//! initiated share) and R2 (adjacent sources -> bound, the source's share).
//! What has no verified surface is presenting the bound handler as the
//! face's own (`blocked(no-phantom-proxy-provider)`, slices 33-36): so this
//! subset declares no buffer and no container on the face, and cables or
//! other mods cannot pull/push through the face position — only the face
//! tick's own initiated transfers cross. The binding rides slice 35's
//! connector store/pass routes unchanged; boosters are the same three block
//! reads above; the comparator rides the slice-14 mirror. The redstoneface
//! stays `blocked(no-bound-block-signal-read)`; the phantom placer/breaker
//! stay deferred.
//!
//! Deviations, each recorded in `notes.md`: no own buffer presented (the
//! proxy surface above) — energy crosses only by the face tick's initiated
//! shares, never by automation into the face; the face's own share runs
//! before the neighbours' fill shares in the same tick (upstream runs the
//! face's share on its tick and the sources' on theirs — the orders differ
//! only when a transfer's endpoints coincide, and the bound cell is skipped
//! as a neighbour in both directions here, as in slice 36); the binding is
//! saved behind the explicit flag slice 35 established (upstream keeps it
//! sync-only); the comparator mirrors the bound buffer's fill
//! (`comparator_strength` over its handler's amount/capacity) rather than
//! reading the bound block's own analog hook; no GUI/HUD/particles
//! (`blocked(no-single-player-mod-screen)`). A broken face keeps nothing
//! (upstream's loot is a plain self-drop). Its craft (empowered Restonia
//! crystal cross around the Phantom Itemface) resolves now that both key
//! items ship, so it is carried.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Direction, ENERGY, Host,
    HostTransaction, InteractionResult, LevelHost, LevelSide, Registrar, ServerHost, Tag, Text,
    move_energy,
};

use crate::runtime::{
    PhantomFace, comparator_strength, energyface_drain_share, energyface_share_amount,
    phantom_binding_valid, phantom_in_range, phantom_range,
};

/// The Phantom Energyface block (`ActuallyBlocks.PHANTOM_ENERGYFACE`).
pub(crate) const PHANTOM_ENERGYFACE: &str = "actuallyadditions:phantom_energyface";
/// Its block entity type, qualified by the mod's namespace at registration.
const ENERGYFACE_ENTITY: &str = "phantom_energyface_block_entity";

/// Declare the face: a block entity type and Part, nothing else — upstream's face has
/// zero slots and no buffer of its own, and presenting the bound handler as the face's
/// own has no provider surface at this pin (see the module docs).
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(ENERGYFACE_ENTITY)
        .blocks(&["phantom_energyface"])
        .build();
    if let Err(error) = r.block_entity_part(&kind, EnergyfacePart) {
        let _ = error;
    }
}

// ---------------------------------------------------------------------------
// The reach: binding validity, booster range, bound energy handler
// ---------------------------------------------------------------------------

/// Whether the bound-facing state of a face right now: unbound, stale-cleared,
/// out-of-range, no energy handler on the bound block, or live (the tick shares).
/// The energy counterpart of slice 36's `LiquifaceReach`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnergyfaceReach {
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

/// The first facing on which the bound block answers an energy handler
/// (`TileEntityPhantomEnergyface.isBoundThingInRange`'s any-facing check,
/// `:47-51`; the laser-relay exclusion has no shipped relay tile to exclude).
fn bound_side(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    bound: [i32; 3],
) -> Option<Direction> {
    Direction::ALL.into_iter().find(|side| {
        level
            .capability(&mut *host, &ENERGY, bound, Some(side.opposite()))
            .is_some()
    })
}

/// Resolve the face's reach in `level`, clearing a stale binding (self or a shipped
/// phantom face as target, `hasBoundPosition:140-150`) in the returned state.
pub(crate) fn resolve(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    state: PhantomFace,
) -> (PhantomFace, EnergyfaceReach) {
    let Some(bound) = state.bound else {
        return (state, EnergyfaceReach::Unbound);
    };
    let range = phantom_range(crate::phantomface::boosters_above(&*host, level, pos));
    let bound_id = level.block(&*host, bound).map(|key| key.id(&*host));
    let bound_is_phantom = matches!(
        bound_id.as_deref(),
        Some(crate::phantomface::PHANTOM_ITEMFACE)
            | Some(crate::liquiface::PHANTOM_LIQUIFACE)
            | Some(PHANTOM_ENERGYFACE)
            | Some(crate::redstoneface::PHANTOM_REDSTONEFACE)
    );
    if !phantom_binding_valid(bound, pos, bound_is_phantom) {
        return (PhantomFace::default(), EnergyfaceReach::Unbound);
    }
    if !phantom_in_range(bound, pos, range) {
        return (state, EnergyfaceReach::OutOfRange { range });
    }
    match bound_side(host, level, bound) {
        Some(side) => (state, EnergyfaceReach::Live { range, bound, side }),
        None => (state, EnergyfaceReach::NoHandler { range, bound }),
    }
}

/// The report line the harness parses: the bound target and reach state, the boosted
/// range and the tick (slice 35's line shape).
pub(crate) fn line(pos: [i32; 3], state: &PhantomFace, reach: EnergyfaceReach, t: i64) -> String {
    let range = match reach {
        EnergyfaceReach::Live { range, .. }
        | EnergyfaceReach::OutOfRange { range }
        | EnergyfaceReach::NoHandler { range, .. } => range,
        EnergyfaceReach::Unbound => phantom_range([false; 3]),
    };
    let who = match (state.bound, reach) {
        (Some([x, y, z]), EnergyfaceReach::Live { .. }) => format!("bound {x},{y},{z}"),
        (Some([x, y, z]), EnergyfaceReach::OutOfRange { .. }) => {
            format!("bound {x},{y},{z} out-of-range")
        }
        (Some([x, y, z]), EnergyfaceReach::NoHandler { .. }) => {
            format!("bound {x},{y},{z} no-handler")
        }
        _ => "unbound".to_owned(),
    };
    format!(
        "Phantom Energyface at {},{},{}: ({who}, range {range}, t={t})",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The tick: the face's own drain share, the neighbours' fill shares, comparator
// ---------------------------------------------------------------------------

/// The bound buffer's comparator mirror (`getComparatorStrength` forwarding,
/// `TileEntityPhantomface:192-203`): the bound handler's fill strength over its
/// (amount, capacity) pair, in the machines' own formula.
fn bound_signal(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    bound: [i32; 3],
    side: Direction,
) -> i32 {
    let Some(handler) = level.capability(&mut *host, &ENERGY, bound, Some(side.opposite())) else {
        return 0;
    };
    let amount = i32::try_from(handler.amount(&mut *host)).unwrap_or(i32::MAX);
    let capacity = i32::try_from(handler.capacity(&mut *host)).unwrap_or(i32::MAX);
    comparator_strength(amount, capacity)
}

/// R1, the energyface's own share: the bound buffer drains into every adjacent
/// neighbour that answers an energy handler, `energyface_drain_share()` a side
/// (`TileEntityBase:153-172` with the face's unbounded total; `move_energy`
/// lands what the buffers' per-call extract/insert answers allow — source
/// decrease equals destination increase, `WorldUtil.doEnergyInteraction
/// :127-130`). The bound cell itself, when adjacent, is skipped. True when
/// anything moved.
fn drain_out(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    bound: [i32; 3],
    side: Direction,
) -> bool {
    let mut moved_any = false;
    for dir in Direction::ALL {
        let step = dir.normal();
        let neighbour = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
        if neighbour == bound {
            continue;
        }
        // Handles are re-read inside the transaction (the move_energy route
        // support.rs's generator push uses).
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(from) =
                    level.capability(&mut *host, &ENERGY, bound, Some(side.opposite()))
                else {
                    return Ok(0);
                };
                let Some(to) =
                    level.capability(&mut *host, &ENERGY, neighbour, Some(dir.opposite()))
                else {
                    return Ok(0);
                };
                Ok(move_energy(&mut *host, &from, &to, energyface_drain_share(), tx).unwrap_or(0))
            })
            .unwrap_or(0);
        moved_any |= moved > 0;
    }
    moved_any
}

/// R2, a neighbour source's share into the bound buffer: per adjacent neighbour
/// (Direction order, as upstream's loop), the source's stored FE split six
/// ways (`energyface_share_amount`), moved exactly source->bound in one
/// transaction (`WorldUtil.doEnergyInteraction`'s shape, the pin's
/// `move_energy`). The bound cell itself, when adjacent, is skipped. True when
/// anything moved.
fn share_in(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    bound: [i32; 3],
    side: Direction,
) -> bool {
    let mut moved_any = false;
    for dir in Direction::ALL {
        let step = dir.normal();
        let neighbour = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
        if neighbour == bound {
            continue;
        }
        let Some(from) = level.capability(&mut *host, &ENERGY, neighbour, Some(dir.opposite()))
        else {
            continue;
        };
        let total = from.amount(&mut *host);
        if total == 0 {
            continue;
        }
        let share = energyface_share_amount(total);
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(from) =
                    level.capability(&mut *host, &ENERGY, neighbour, Some(dir.opposite()))
                else {
                    return Ok(0);
                };
                let Some(to) = level.capability(&mut *host, &ENERGY, bound, Some(side.opposite()))
                else {
                    return Ok(0);
                };
                Ok(move_energy(&mut *host, &from, &to, share, tx).unwrap_or(0))
            })
            .unwrap_or(0);
        moved_any |= moved > 0;
    }
    moved_any
}

/// One server tick: resolve the binding (clearing a stale one), run the face's
/// own drain share then the neighbours' fill shares while live, and mirror the
/// bound buffer's signal. Unbound, out-of-range or handler-less, nothing moves.
/// True when the saved state or a buffer changed.
fn tick_ef(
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
        if let EnergyfaceReach::Live { bound, side, .. } = reach {
            moved = drain_out(host, level, pos, bound, side);
            moved |= share_in(host, level, pos, bound, side);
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

/// The face click: a held connector passes its stored target to the face (slice
/// 35's shared pass); any other held stack is left to the engine (there is no
/// buffer here for it to reach — automation through the face is the blocked
/// proxy surface); an empty hand reads the status. There is no GUI at this pin.
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&mod_api::ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != PHANTOM_ENERGYFACE {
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

/// The energyface's Part behaviour.
pub(crate) struct EnergyfacePart;

#[mod_api::horizon_part]
impl BlockPart for EnergyfacePart {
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
    /// the face claims an analog output; the tick mirrors the bound buffer's signal.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(PHANTOM_ENERGYFACE) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(PHANTOM_ENERGYFACE) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for EnergyfacePart {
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
        let changed = tick_ef(host, level, pos, &mut saved);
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
    fn the_energyface_line_names_its_binding_and_range() {
        let live = line(
            [4, 100, 0],
            &PhantomFace {
                bound: Some([20, 100, 0]),
            },
            EnergyfaceReach::Live {
                range: 32,
                bound: [20, 100, 0],
                side: Direction::Down,
            },
            51,
        );
        assert!(live.contains("Phantom Energyface at 4,100,0: (bound 20,100,0, range 32, t=51"));
        let unbound = line(
            [4, 100, 0],
            &PhantomFace::default(),
            EnergyfaceReach::Unbound,
            52,
        );
        assert!(unbound.contains("Phantom Energyface at 4,100,0: (unbound, range 16, t=52"));
    }
}
