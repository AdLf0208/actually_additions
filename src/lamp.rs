//! The Lamp Controller and the sixteen colored lamps (`actuallyadditions:lamp_controller` and
//! `lamp_white`..`lamp_black`, slice 81 / 0.2.81).
//!
//! Read from the artefact at `cd9d9c63` (`BlockLampController.java`, `BlockColoredLamp.java`,
//! `WorldUtil.getDirectionByPistonRotation`, `ActuallyBlocks.LAMP_CONTROLLER`/`LAMP_*`,
//! `TheColoredLampColors`, the jar's blockstates/models/textures/loot/recipes/tag):
//!
//! - `BlockLampController` is a six-facing `FullyDirectionalBlock` (`defaultPickProps()`: stone
//!   copy hardness 1.5, resistance 10, stone sound, pickaxe) whose `onPlace` and `neighborChanged`
//!   both call `updateLamp`: `getBestNeighborSignal(pos) > 0` and the flood from
//!   `pos.relative(WorldUtil.getDirectionByPistonRotation(state))` (`FACING`) over the six
//!   face-adjacent neighbours (`updateLampsAtPos`/`updateSurrounding` with the `updatedAlready`
//!   visited list), writing each `BlockColoredLamp`'s `lit` (`setBlockAndUpdate`, flags 3).
//! - `BlockColoredLamp` is `Properties.of().mapColor(MapColor.NONE).instrument(HAT).strength(0.5,
//!   3.0)` with a `lit` boolean (light 15 when lit, 0 dark). `useItemOn` with an empty main hand
//!   sets `lit` to its negation (`UPDATE_INVISIBLE`, flag 4) and passes; a `DyeItem` click
//!   recolours the block to that colour's lamp keeping `lit` (`UPDATE_CLIENTS`, flag 2) and
//!   removes one dye from the player's selected slot outside creative.
//!
//! The port keeps both as `BlockPart`s: the controller's `state_for_placement` mirrors
//! `FullyDirectionalBlock.getStateForPlacement` (`getNearestLookingDirection().getOpposite()`),
//! its `on_place`/`neighbor_changed_v2` run the flood with the mutable level host, and the lamps'
//! `use_item_on`/`use_without_item` do the toggle and dye recolour. The jar's
//! `actuallyadditions:color_change` crafting recipes are not carried (the package registers no
//! such recipe type); the right-click dye recolour is the in-world colour change.

use mod_api::{
    self, BlockClick, BlockPart, BlockState, BlockUpdateFlags, Flow, HostBlockStates,
    HostTransaction, InteractionResult, ItemPlace, ItemResource, ItemStack, LevelHost,
    LevelWriteHost, NeighborChangedV2Event, OnPlaceEvent, Registrar, ServerHost,
    StateForPlacementEvent, UseItemOnEvent, UseWithoutItemEvent,
};

use crate::runtime::{
    Facing, LAMP_COLORS, LAMP_CONTROLLER, controller_faced_cell, is_lamp, lamp_block_id,
    lamp_flood, lamp_lit_change, lamp_recolour, lamp_toggled,
};

/// Declare the Lamp Controller and the sixteen colored lamps: one Part on the controller and one
/// shared Part on every lamp block.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let controller = r.block_key(LAMP_CONTROLLER);
    r.block_part(controller, ControllerPart);
    for color in LAMP_COLORS {
        let key = r.block_key(&lamp_block_id(color));
        r.block_part(key, LampPart);
    }
}

// ---------------------------------------------------------------------------
// The controller
// ---------------------------------------------------------------------------

/// `BlockLampController.updateLamp`: read the controller's `facing`, the best neighbour signal at
/// its own cell and the lamps of the faced cell's flood, then set each lamp's `lit` to the signal
/// (`setBlockAndUpdate`: flags 3). Only lamps whose `lit` differs are written.
fn update_controller(level: &mut dyn LevelWriteHost, pos: [i32; 3], state: BlockState) {
    let facing = match level.state_property(state, "facing") {
        Some(name) => match Facing::from_name(name) {
            Some(facing) => facing,
            None => return,
        },
        None => return,
    };
    let powered = level.best_neighbor_signal(pos) > 0;
    let start = controller_faced_cell(pos, facing);
    let cells = lamp_flood(start, |cell| {
        let at = level.block_state(cell);
        at.and_then(|at| level.state_block(at).map(is_lamp))
            .unwrap_or(false)
    });
    for cell in cells {
        let Some(at) = level.block_state(cell) else {
            continue;
        };
        let lit = level.state_property(at, "lit") == Some("true");
        let Some(next_lit) = lamp_lit_change(lit, powered) else {
            continue;
        };
        let value = if next_lit { "true" } else { "false" };
        let Some(next) = level.state_with_property(at, "lit", value) else {
            continue;
        };
        let _ = level.set_block(
            cell,
            next,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

/// The Lamp Controller: its placement facing, its `onPlace` and its neighbour-change flood.
pub(crate) struct ControllerPart;

#[mod_api::horizon_part]
impl BlockPart for ControllerPart {
    /// `FullyDirectionalBlock.getStateForPlacement`:
    /// `getNearestLookingDirection().getOpposite()` — the controller faces away from the player.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block = level.state_block(event.state)?;
        if block != LAMP_CONTROLLER {
            return None;
        }
        let facing = crate::support::placement_facing(event.context);
        Some(Some(level.block_state_id(&format!(
            "{block}[facing={}]",
            facing.name()
        ))?))
    }

    /// `BlockLampController.onPlace`: `updateLamp` at placement.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        update_controller(level, [event.pos.x, event.pos.y, event.pos.z], event.state);
        Flow::Continue
    }

    /// `BlockLampController.neighborChanged`: `updateLamp` on every neighbour change.
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        update_controller(level, [event.pos.x, event.pos.y, event.pos.z], event.state);
    }
}

// ---------------------------------------------------------------------------
// The colored lamps
// ---------------------------------------------------------------------------

/// `player.isCreative()`.
fn player_is_creative(host: &dyn ServerHost, uuid: u128) -> bool {
    host.player(uuid)
        .and_then(|player| player.is_creative(host))
        .unwrap_or(false)
}

/// `player.getInventory().selected`: the hotbar slot number `ItemPlace::PlayerSlot` takes.
fn player_selected_slot(host: &dyn ServerHost, uuid: u128) -> Option<i32> {
    let player = host.player(uuid)?;
    let slot = player.selected_slot(host)?;
    i32::try_from(slot).ok()
}

/// `BlockColoredLamp.useItemOn`: an empty main-hand click toggles `lit` (`UPDATE_INVISIBLE`,
/// flags 4) and passes; a dye click recolours to the dye's lamp keeping `lit` (`UPDATE_CLIENTS`,
/// flags 2) and removes one dye from the selected slot outside creative; any other item passes.
fn lamp_click(
    host: &mut dyn ServerHost,
    state: BlockState,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let block = crate::support::block_id(&*host, level, click.pos)?;
    if !is_lamp(&block) {
        return None;
    }
    let lit = {
        let metadata = host.block_states();
        state.property(&metadata, "lit").ok().flatten() == Some("true")
    };
    let held = held.filter(|stack| stack.count() > 0);
    let Some(stack) = held else {
        if click.hand != mod_api::Hand::Main {
            return Some(InteractionResult::Pass);
        }
        let lit_value = if lamp_toggled(lit) { "true" } else { "false" };
        let next_state = {
            let metadata = host.block_states();
            state.with(&metadata, "lit", lit_value).ok()?
        };
        let _ = level.set_block(
            &mut *host,
            click.pos,
            next_state,
            BlockUpdateFlags::INVISIBLE,
        );
        return Some(InteractionResult::Pass);
    };
    let item = stack.item().id(&*host);
    if let Some(new_block) = lamp_recolour(&block, &item) {
        let lit_value = if lit { "true" } else { "false" };
        if let Some(next_state) = host.block_state_id(&format!("{new_block}[lit={lit_value}]")) {
            let _ = level.set_block(&mut *host, click.pos, next_state, BlockUpdateFlags::CLIENTS);
            if !player_is_creative(&*host, click.player)
                && let Some(slot) = player_selected_slot(&*host, click.player)
            {
                let place = ItemPlace::PlayerSlot {
                    player: click.player,
                    slot,
                };
                let resource = ItemResource::of(stack);
                let _ = host.transaction(|host, tx| -> Result<(), ()> {
                    place.extract(&mut *host, tx, &resource, 1);
                    Ok(())
                });
            }
        }
    }
    Some(InteractionResult::Pass)
}

/// One colored lamp: the empty-hand toggle and the dye recolour.
pub(crate) struct LampPart;

#[mod_api::horizon_part]
impl BlockPart for LampPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        lamp_click(host, event.state, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        lamp_click(host, event.state, event.click, None)
    }
}
