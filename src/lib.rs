//! Actually Additions for Horizon — slice 1, the Coal Generator and the Crusher.
//!
//! One flat SDK package (mod API 0.2): the carried blocks, items, models, textures, lang, loot
//! tables, the two machine recipes, the 49 `actuallyadditions:crushing` recipes and the two
//! advancements are this package's `assets/` and `data/`, and the behaviour is the one
//! `impl mod_api::Hooks` below plus the two block-entity Parts in [`support`]. The rules
//! themselves live in [`runtime`], byte-identical to the retired `.hnmod` bundle's `runtime.rs`.
//!
//! # Where the retired container's hooks went
//!
//! The 2026-11-17 mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`: the plan, the
//! injection points and the per-hook helper files are gone. A hook is a typed method here, a
//! moment that belongs to one block or block entity is a **Part** attached to it, and what
//! upstream registers as a capability is a `Registrar` declaration.
//!
//! | `.hnmod` injection (API) | here |
//! |---|---|
//! | `embedded-content` (`content_root` HEAD) | gone: one flat `.hmod` carries `assets/` and `data/` itself |
//! | `block-entity` (15) | the two block entity **types** declared in [`Mod::register`] |
//! | `block-entity-ticks` (15) | `BlockEntityPart::block_entity_ticks` on both Parts |
//! | `block-entity-container` (16) | `Registrar::block_container` (1 fuel slot / 3 crusher slots) |
//! | `block-entity-energy` (142) | `Registrar::block_energy` (upstream's two `CustomEnergyStorage`s) |
//! | `block-entity-tick` (17) | `BlockEntityPart::block_entity_tick` on both Parts |
//! | `level-tick-post` (23) | [`Mod::level_tick_post`] → the queued generator→crusher push |
//! | `right-click-block` (21) | `BlockPart::use_item_on` + `use_without_item` on both Parts |
//! | `register-commands` (8) | [`Mod::register_commands`] |
//! | `perform-command` (8) | [`Mod::run_mod_command`] (typed `CommandInvocation`) |
//! | `world-lifecycle` (v1) | [`Mod::world_lifecycle`] (drop the recipe cache, the push queue and the comparator mirror) |
//! | comparator output (hook 64) | `BlockPart::has_analog_output` + `BlockPart::analog_output` on the three machines, mirroring the artefact's formulas from their saved buffers |
use mod_api::{
    self, BlockDropsEvent, CanEatEvent, ClientHost, ClientTickPreEvent, CraftingRecipeChoiceEvent,
    ExplosionDetonateEvent, Flow, Hooks, Host, HostSide, LevelHost, LevelTickPostEvent,
    LivingEntityUseItemFinishEvent, LoopContext, RegisterCommandsEvent, Registrar,
    RegistrationContext, RightClickBlockEvent, RunModCommandEvent, ScreenClosingEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, ServerHost, WorldLifecycleEvent,
};

pub mod barrel;
pub mod batterybox;
pub mod bio;
pub mod breakerplacer;
pub mod charger;
pub mod coffee;
pub mod collector;
pub mod digger;
pub mod displaystand;
pub mod dropper;
pub mod empowerer;
pub mod energyface;
pub mod farmer;
pub mod feeder;
pub mod firework;
pub mod fluid;
pub mod heat;
pub mod iteminterface;
pub mod lamp;
pub mod laserrelay;
pub mod lavafactory;
pub mod leaf;
pub mod liquiface;
pub mod longbreaker;
pub mod oil;
pub mod phantomface;
pub mod phantomworker;
pub mod playerinterface;
pub mod press;
pub mod redstoneface;
pub mod runtime;
pub mod shock;
pub mod support;
pub mod xp;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare both machines: a block entity type each with its Part, the container and the energy
    /// buffer. Keyed by the block, so another mod's machine is another key.
    fn register(&self, registrar: &mut dyn Registrar, context: &RegistrationContext) {
        support::declare(registrar, context);
        // Slice 17 (0.2.18): the Canola Press — one item slot, a 40,000 FE buffer, a drain-only
        // 2,000 mB tank and the `actuallyadditions:pressing` recipe type.
        press::declare(registrar);
        // Slice 18 (0.2.19): the Coffee Machine — eleven slots, a 300,000 FE buffer and a
        // fill-only 4,000 mB tank that accepts the pin's water insert.
        coffee::declare(registrar);
        // Slice 19 (0.2.20): the Empowerer — one base slot, no buffer of its own, and the four
        // display stands three blocks out that pay 100 FE each per tick.
        empowerer::declare(registrar);
        // Slice 48 (0.2.49): the Display Stand itself — one slot, a 80,000 FE buffer
        // (1,000 in) and the click that fills or empties it. It is the stand the
        // Empowerer reads three blocks out.
        displaystand::declare(registrar);
        // Slice 20 (0.2.22): the Fermenting Barrel — two 2,000 mB tanks (fill input, drain
        // output), no slots, no FE buffer, and the `actuallyadditions:fermenting` recipe type.
        barrel::declare(registrar);
        // Slice 22 (0.2.24): the Oil Generator — a fill-only 2,000 mB fuel tank, a 50,000 FE
        // buffer (0 in / 500 out), and the `actuallyadditions:liquid_fuel` recipe type.
        oil::declare(registrar);
        // Slice 23 (0.2.25): the Fluid Collector / Fluid Placer — one shared 8,000 mB tank
        // (drain-only collector, fill-only placer), no FE buffer, a 15-tick cycle firing
        // against the faced cell.
        fluid::declare(registrar);
        // Slice 24 (0.2.26): the Lava Factory Controller — a 300,000 FE buffer (2,000 in /
        // nothing out), no tank and no slots, spending 150,000 FE every 200 ticks of complete
        // four-casing shape to set one lava block above itself.
        lavafactory::declare(registrar);
        // Slice 25 (0.2.27): the XP Solidifier — two slots (solidified output, melt input),
        // no FE buffer, absorbing experience orbs in a ±5 box into solidified items.
        xp::declare(registrar);
        // Slice 26 (0.2.28): the Auto-Breaker / Auto-Placer — nine slots each, no FE buffer,
        // one shared tile firing on a 15-tick cycle or on redstone rising edges after the
        // torch toggle.
        breakerplacer::declare(registrar);
        // Slice 27 (0.2.29): the Long-Range Breaker — the same nine slots and redstone
        // toggle, an eight-cell range walk, and a 10,000 FE buffer (20 in / nothing out)
        // charging 5 FE per block broken behind a 40 FE firing gate.
        longbreaker::declare(registrar);
        // Slice 28 (0.2.30): the Ranged Collector — six slots, no FE buffer, sweeping the
        // ±6 box for clear-delay item entities its filter accepts (whitelist empty by
        // default) every tick unpowered, or once per redstone rising edge in pulse mode.
        collector::declare(registrar);
        // Slice 29 (0.2.31): the Vertical Digger — the breaker's nine slots and a
        // 200,000 FE buffer (2,000 in / nothing out), mining one cell of the shaft
        // below every fifth tick at 650 FE a block (1,950 in ore-only mode) over a
        // half-width of 2, doubled per Phantom Booster above.
        digger::declare(registrar);
        // Slice 30 (0.2.32): the Automatic Precision Dropper — nine slots no FE buffer
        // touches, automation-fed, dropping one item from its first filled slot at the
        // faced cell every sixth tick unpowered, or once per redstone rising edge in
        // pulse mode after the torch toggle.
        dropper::declare(registrar);
        // Slice 31 (0.2.33): the Farmer — twelve slots (seeds 0..6 in, output 6..12 out) and
        // a 100,000 FE buffer (1,000 in / nothing out), walking its hinge area every sixth
        // tick: mature wheat harvested at 250 FE into the output side (seeds routed to the
        // seed side), replants from that side at 350 FE (700 FE stored, +350 to till).
        farmer::declare(registrar);
        // Slice 32 (0.2.34): the Feeder — one slot, no FE buffer and no redstone gate
        // upstream, surveying the animals in its ±5 box every hundredth tick and
        // feeding one adult cow wheat (into love) while 2..30 animals stand in range.
        feeder::declare(registrar);
        // Slice 33 (0.2.35): the Item Interface pair — one pass-through slot each, no FE
        // buffer; the interface fronts exactly one inventory-bearing neighbour (upstream's
        // exactly-one-relay rule over the pin's item capability) and forwards its slot into
        // it, and the hopping variant collects the column above on its twenty-tick beat.
        iteminterface::declare(registrar);
        // Slice 34 (0.2.36): the Player Interface — one pass-through slot and a
        // 30,000/50/0 FE buffer; placement binds the placer by UUID and the tick
        // forwards the slot into that player's inventory while they are online and
        // in range, holding while unbound, offline or away.
        playerinterface::declare(registrar);
        // Slice 35 (0.2.37): the Phantom Itemface — one pass-through slot, no FE buffer;
        // the Phantom Connector binds it to a target block and the tick forwards the
        // slot into that block's inventory while in boosted range, holding while
        // unbound, out-of-range or handler-less. The Phantom Booster beside it is the
        // carried content block the range count reads.
        phantomface::declare(registrar);
        // Slice 36 (0.2.38): the Phantom Liquiface — zero slots and no tank of its
        // own; the Phantom Connector binds it to a tank block and the tick shares
        // each adjacent tank into that bound tank (the source's total split six
        // ways a tick) while in boosted range, holding while unbound,
        // out-of-range or handler-less.
        liquiface::declare(registrar);
        // Slice 37 (0.2.39): the Phantom Energyface — zero slots and no buffer
        // of its own; the Phantom Connector binds it to a charged block and
        // the tick runs both initiated shares (bound buffer into adjacent
        // sinks at its unbounded MAX/6 share, adjacent sources into the bound
        // buffer at their stored/6 share) while in boosted range, holding
        // while unbound, out-of-range or handler-less.
        energyface::declare(registrar);
        // Slice 38 (0.2.40): the Phantom Placer / Phantom Breaker — nine slots
        // each, no FE buffer; the Phantom Connector binds them to a cell within
        // their boosted range 3, and the 30-tick cycle (or one pulse per rising
        // edge after the torch toggle) places the fed block beside the bound
        // cell at the placer's side, or breaks the bound block and collects it.
        phantomworker::declare(registrar);
        // Slice 41 (0.2.41): the Phantom Redstoneface — zero slots; the
        // Phantom Connector binds it to any block and the tick mirrors
        // that block's per-facing weak/strong signals (at pin 7ec3f5b's
        // level_signal read) into the face's own per-facing answers.
        redstoneface::declare(registrar);
        // Slice 67 (0.2.67): the Energizer and the Enervator — two slots each, a
        // 50,000 FE block buffer (Energizer 1,000 in / none out; Enervator none in /
        // 1,000 out), and the battery's own item energy capability.
        charger::declare(registrar);
        // Slice 68 (0.2.68): the Battery Box — one slot holding a battery; the block's
        // energy capability is the battery's own 200,000 FE / 1,000 a call buffer, and
        // a charged, enabled battery pushes into the disabled ones around it.
        batterybox::declare(registrar);
        // Slice 69 (0.2.69): the Energy Laser Relay network — the three tiers, each an
        // insert-only buffer, linked by the Laser Wrench and moving FE along the network
        // at the level tick's end with the tier's cap and loss.
        laserrelay::declare(registrar);
        // Slice 76 (0.2.76): the Shock Suppressor — a 300,000 FE buffer (400 in / none out)
        // that spends 300 FE per explosion position/entity within 5 blocks while unpowered.
        shock::declare(registrar);
        // Slice 77 (0.2.77): the Heat Collector — a 30,000 FE buffer (nothing in / 80 a call
        // out) making 40 FE a tick from four lava/magma neighbours and sharing to all six sides.
        heat::declare(registrar);
        // Slice 78 (0.2.78): the Leaf Generator — a 35,000 FE buffer (nothing in / 450 a call
        // out) harvesting one leaf in its 7x7x7 cube every sixth tick for 300 FE while unpowered
        // and sharing to all six sides.
        leaf::declare(registrar);
        // Slice 79 (0.2.79): the Bio Reactor — eight organic-fuel slots and a 200,000 FE buffer
        // (nothing in / 800 a call out) burning distinct fuel types for (amount * 2)^2 FE/t over
        // 200 - (int) 1.8^amount ticks while unpowered, sharing to all six sides.
        bio::declare(registrar);
        // Slice 80 (0.2.80): the Firework Box — a 20,000 FE buffer (200 in / nothing out) and a
        // 100-tick timer that spawns a generated firework rocket above it for 500 FE while
        // unpowered, or once per rising redstone edge in pulse mode, with the jar's 22-box shape.
        firework::declare(registrar);
        // Slice 81 (0.2.81): the Lamp Controller and the sixteen colored lamps — the controller's
        // faced lamp flood on placement and neighbour changes, and each lamp's empty-hand `lit`
        // toggle and dye recolour.
        lamp::declare(registrar);
    }

    /// The components this package registers before content loads: the battery's
    /// stored FE (the item energy capability's payload).
    fn component_types(
        &self,
        _context: &RegistrationContext,
        event: &mut mod_api::ComponentTypesEvent<'_>,
    ) {
        charger::declare_component(event.types);
    }

    /// `/actuallyadditions info <pos>`: the harness readout (there is no GUI in this slice).
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::declare_commands(event.commands);
    }

    /// The command body: the parsed position, then one line about the machine there.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::run_command(host, event)
    }

    /// After a level's tick: the generators queued by their own tick push FE into the crushers
    /// beside them. A block entity is out of the world during its own tick. On the server, a
    /// press on the Double Crusher's screen button is applied through the command's own flag
    /// flip (0.2.72).
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        support::on_level_tick_post(host, event.level);
        support::apply_screen_action(host);
    }

    /// A client tick: a screen the `screen` command asked for opens here, because
    /// `mod_screen_open` is a client call and the command runs on the server (0.2.72).
    fn client_tick_pre(&self, client: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        support::client_tick_post(client);
    }

    /// The Double Crusher's own screen draws itself: a mod screen has no stock drawing, so
    /// the panel and the auto-split button are all here (0.2.72).
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        support::screen_render(host, event);
    }

    /// A press over the mod screen: on the auto-split button it flips the shown flag, records
    /// the machine for the server tick and consumes the press (0.2.72).
    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        support::screen_press(host, event)
    }

    /// The mod screen closed: its state is dropped.
    fn screen_closing(&self, host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        support::screen_closed(host);
    }

    /// A world opened or closed: the recipe table and the push queue belong to that world.
    fn world_lifecycle(&self, _host: &mut dyn ServerHost, _event: &mut WorldLifecycleEvent<'_>) {
        support::reset_recipes();
        press::reset_recipes();
        empowerer::reset_recipes();
        barrel::reset_recipes();
        oil::reset_recipes();
        support::clear_push_queue();
        support::clear_analog_cache();
        redstoneface::clear_signal_cache();
        shock::clear_suppressors();
    }

    /// An explosion is about to break its listed positions and reach its listed entities: every
    /// loaded, unpowered Shock Suppressor within reach spends its FE to spare them.
    fn explosion_detonate(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionDetonateEvent<'_>,
    ) {
        shock::on_explosion_detonate(host, event);
    }

    /// A use ran its time: a drunk coffee cup applies the effects it carries and takes one
    /// of its three damage (`ItemCoffee.finishUsingItem`), server side.
    fn living_entity_use_item_finish(
        &self,
        host: HostSide<'_>,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        let HostSide::Server(host) = host else {
            return;
        };
        coffee::on_use_finish(host, event);
    }

    /// The cup is `alwaysEdible` upstream (`ItemCoffee`'s food): a full player may drink.
    fn can_eat(&self, host: &dyn Host, event: &mut CanEatEvent<'_>) -> Option<bool> {
        let stack = event.stack?;
        (stack.item().id(host) == coffee::COFFEE_CUP).then_some(true)
    }

    /// A grid matched more than one crafting recipe: the jar's shaped rice paper diagonal wins
    /// over its shapeless rice dough, which the first-match rule shadowed (0.2.48).
    fn crafting_recipe_choice(
        &self,
        _context: &dyn LoopContext,
        event: &mut CraftingRecipeChoiceEvent<'_>,
    ) {
        event.choice = runtime::chosen_recipe(event.recipes, event.choice);
    }

    /// A right click anywhere: a held Phantom Connector stores the clicked block on its
    /// stack (the store half of the phantom binding; a chest consumes the click before
    /// the item phase at this pin, so `use_on` alone cannot store it).
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        phantomface::on_right_click_block(host, event)
    }

    /// A block broke: a machine's item keeps its saved state (FE, burn, progress), which vanilla
    /// applies when the item is placed again (upstream's `actuallyadditions:energy` component).
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        support::on_block_drops(level, event)
    }
}
