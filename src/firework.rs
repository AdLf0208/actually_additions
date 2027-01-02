//! The Firework Box (`actuallyadditions:firework_box`, slice 80 / 0.2.80).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityFireworkBox.java`, `BlockFireworkBox.java`,
//! `TileEntityBase`, `BlockContainerBase.updateRedstoneState`, `ActuallyBlocks.FIREWORK_BOX`,
//! `VoxelShapes.FIREWORKS_BOX_SHAPE`, the jar's blockstate/model/textures/loot/recipe): a block
//! entity with a 20,000 FE buffer that takes 200 FE a call and gives none
//! (`CustomEnergyStorage(20000, 200, 0)`), no slots, and `USE_PER_SHOT = 500` FE a firework.
//! While unpowered and not in pulse mode, `timeUntilNextFirework` reloads to 100 when 0 and
//! counts down; the tick it reaches 0 calls `doWork()`, which with at least 500 FE spawns a
//! `minecraft:firework_rocket` at `y + 1` with a random x/z offset inside `areaOfEffect = 2`
//! and extracts 500 FE. The rocket's item carries a generated `minecraft:fireworks` component:
//! 1..=4 explosions (`getRandomWithPlay(chargeAmount = 2, play = 2)` clamped 1..=6), each with
//! 1..=5 dye colours, trail/flicker against 0.65/0.25 and the weighted shape (default
//! `small_ball`) — `new Fireworks(1, explosions)`.
//!
//! Redstone gates the timer (a held signal freezes it) and the box is a redstone toggle: a
//! right click holding the redstone configurator (`minecraft:redstone_torch`) flips pulse mode,
//! where the timer never runs and each rising neighbour edge calls `activateOnPulse` (one
//! shot). The shape is published by the block entity once (`shapes_from_block_entity`; the
//! declaration holds a 16-box subset of the jar's 22 boxes).
//!
//! Deviations, recorded in `notes.md`: there is no GUI (`blocked(no-single-player-mod-screen)`),
//! so a click reads the status and `/actuallyadditions info` is the readout; the timer, pulse
//! mode and a shot counter are saved in the block entity's compound (upstream keeps the timer
//! sync-only); the rocket's entity random draws (its lifetime rolls and tiny launch velocity)
//! are drawn from the level random, with a fixed upward 0.05 motion; the comparator is the base
//! class's constant 0 and is not declared.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityShapes, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, InteractionResult,
    ItemStack, LegacyRandom, LevelRef, LevelSide, ModEnergyBuffer, RandomSource, Registrar,
    ServerHost, Tag, Text,
};

use crate::runtime::{
    FIREWORK_AREA_OF_EFFECT, FIREWORK_CAPACITY, FIREWORK_MAX_EXTRACT, FIREWORK_MAX_INSERT,
    FIREWORK_SHAPES, FIREWORK_TIMER_TICKS, FireworkBox, FireworkExplosion, FireworkRandom,
    GeneratedFirework, Signal, clamp_energy, firework_aoe, firework_item, firework_rocket_lifetime,
    firework_shape_boxes,
};

/// The Firework Box block (`ActuallyBlocks.FIREWORK_BOX`).
pub(crate) const FIREWORK: &str = "actuallyadditions:firework_box";
/// Its block entity type, qualified by the mod's namespace at registration.
const FIREWORK_ENTITY: &str = "firework_box_block_entity";
/// The saved marker the shape publish leaves in the block entity's compound.
const SHAPE_MARKER: &str = "shape_published";
/// Upstream's `redstoneConfigureItem` default (`CommonConfig.Other`).
const REDSTONE_CONFIGURATOR: &str = "minecraft:redstone_torch";
/// The entity kind upstream's `new FireworkRocketEntity(...)` creates.
const ROCKET: &str = "minecraft:firework_rocket";

/// Declare the Firework Box: its block entity type and Part, and its insert-only buffer.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(FIREWORK_ENTITY)
        .blocks(&["firework_box"])
        .build();
    let block = r.block_key(FIREWORK);
    r.block_energy(&block, buffer());
    if let Err(error) = r.block_entity_part(&kind, FireworkPart) {
        // There is no `context` here; a refusal is raised at load by the registrar itself.
        let _ = error;
    }
}

/// Upstream's `CustomEnergyStorage(20000, 200, 0)`: takes 200 FE a call, gives none out.
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: FIREWORK_CAPACITY,
        max_insert: FIREWORK_MAX_INSERT,
        max_extract: FIREWORK_MAX_EXTRACT,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The level random the generator draws from (`Level.random`), as [`FireworkRandom`].
impl FireworkRandom for LegacyRandom {
    fn next_float(&mut self) -> f32 {
        RandomSource::next_float(self)
    }

    fn next_int_bound(&mut self, bound: u32) -> u32 {
        let bound = i32::try_from(bound).unwrap_or(i32::MAX);
        let draw = RandomSource::next_int_bound(self, bound).unwrap_or(0);
        u32::try_from(draw.max(0)).unwrap_or(0)
    }

    fn next_double(&mut self) -> f64 {
        RandomSource::next_double(self)
    }
}

// ---------------------------------------------------------------------------
// The saved state (energy, timer, pulse, redstone and shots as ints)
// ---------------------------------------------------------------------------

/// A saved int, 0 when absent or of another type.
fn int(saved: &Tag, key: &str) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// Write one int into a saved compound.
fn set_int(saved: &mut Tag, key: &str, value: i32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// The Firework Box a saved compound holds (`energy`, `timer`, `pulse`, `redstone`, `shots`).
pub(crate) fn read_firework(saved: &Tag) -> FireworkBox {
    FireworkBox {
        energy: clamp_energy(int(saved, "energy"), FIREWORK_CAPACITY),
        timer: u32::try_from(int(saved, "timer").clamp(0, FIREWORK_TIMER_TICKS as i32))
            .unwrap_or(0),
        pulse: int(saved, "pulse") != 0,
        signal: Signal::of(int(saved, "redstone") != 0),
        shots: int(saved, "shots").max(0),
    }
}

/// Write the box back into a saved compound.
pub(crate) fn write_firework(saved: &mut Tag, state: &FireworkBox) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "timer", state.timer as i32);
    set_int(saved, "pulse", i32::from(state.pulse));
    set_int(saved, "redstone", i32::from(state.signal == Signal::On));
    set_int(saved, "shots", state.shots);
}

/// Whether the shape publish already ran, from the block entity's saved compound.
fn saved_shape_published(nbt: &Compound) -> bool {
    let Tag::String(key) = Tag::String(SHAPE_MARKER.into()) else {
        return false;
    };
    matches!(nbt.get(&key), Some(Tag::Byte(1)))
}

// ---------------------------------------------------------------------------
// The firework item and the rocket entity's NBT
// ---------------------------------------------------------------------------

/// One generated explosion as the `minecraft:fireworks` component's `explosions` entry.
fn explosion_tag(explosion: &FireworkExplosion) -> Tag {
    let shape = FIREWORK_SHAPES
        .get(explosion.shape)
        .copied()
        .unwrap_or(FIREWORK_SHAPES[0]);
    let mut fields = Compound::new();
    fields.insert("shape".into(), Tag::String(shape.into()));
    if !explosion.colors.is_empty() {
        fields.insert(
            "colors".into(),
            Tag::List(
                explosion
                    .colors
                    .iter()
                    .map(|color| Tag::Int(*color))
                    .collect(),
            ),
        );
    }
    if explosion.trail {
        fields.insert("has_trail".into(), Tag::Byte(1));
    }
    if explosion.flicker {
        fields.insert("has_twinkle".into(), Tag::Byte(1));
    }
    Tag::Compound(fields)
}

/// The `minecraft:firework_rocket` item stack compound with its `minecraft:fireworks`
/// component (`makeFirework`'s `firework.set(DataComponents.FIREWORKS, fireworks)`).
fn firework_stack_tag(firework: &GeneratedFirework) -> Tag {
    let mut fireworks = Compound::new();
    if firework.flight_duration != 0 {
        fireworks.insert(
            "flight_duration".into(),
            Tag::Byte(firework.flight_duration as i8),
        );
    }
    if !firework.explosions.is_empty() {
        fireworks.insert(
            "explosions".into(),
            Tag::List(firework.explosions.iter().map(explosion_tag).collect()),
        );
    }
    let mut components = Compound::new();
    components.insert("minecraft:fireworks".into(), Tag::Compound(fireworks));
    let mut stack = Compound::new();
    stack.insert("id".into(), Tag::String(ROCKET.into()));
    stack.insert("count".into(), Tag::Int(1));
    stack.insert("components".into(), Tag::Compound(components));
    Tag::Compound(stack)
}

/// The rocket entity's compound (`/summon`'s NBT): its lifetime, the upward launch motion and
/// the firework item stack (`FireworksItem`).
fn rocket_tag(firework: &GeneratedFirework, lifetime: i32) -> Compound {
    let mut nbt = Compound::new();
    nbt.insert("LifeTime".into(), Tag::Int(lifetime));
    nbt.insert(
        "Motion".into(),
        Tag::List(vec![
            Tag::Double(0.0f64.to_bits()),
            Tag::Double(0.05f64.to_bits()),
            Tag::Double(0.0f64.to_bits()),
        ]),
    );
    nbt.insert("FireworksItem".into(), firework_stack_tag(firework));
    nbt
}

/// `TileEntityFireworkBox.spawnFireworks`: build the firework, draw the x/z offset in
/// `[-area, area)` and the rocket's lifetime, then spawn it at `y + 1` when the target chunk
/// is loaded (`Host::summon` refuses an unloaded chunk, as `world.hasChunkAt` skips the spawn).
fn spawn_fireworks(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let dimension = level.dimension().id(&*host).unwrap_or_default();
    let Some((firework, x, z, lifetime)) = level.with_random(&mut *host, |random| {
        let firework = firework_item(&mut *random);
        let x = f64::from(pos[0]) + firework_aoe(&mut *random, FIREWORK_AREA_OF_EFFECT);
        let z = f64::from(pos[2]) + firework_aoe(&mut *random, FIREWORK_AREA_OF_EFFECT);
        let lifetime = firework_rocket_lifetime(&mut *random, firework.flight_duration);
        (firework, x, z, lifetime)
    }) else {
        return;
    };
    let at = [x, f64::from(pos[1]) + 1.0, z];
    let _ = host.summon(&dimension, ROCKET, at, rocket_tag(&firework, lifetime));
}

// ---------------------------------------------------------------------------
// The tick, the readout and the shape
// ---------------------------------------------------------------------------

/// One server tick: the timer/pulse decision, then a shot (spawn + 500 FE) when `doWork` runs.
/// True when the saved state changed.
fn tick_firework(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
) -> bool {
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let before = read_firework(saved);
    let mut state = before.clone();
    let fired = state.tick(Signal::of(powered));
    if fired
        && state.take_shot()
        && let Some(level) = level
    {
        spawn_fireworks(host, level, pos);
    }
    write_firework(saved, &state);
    state != before
}

/// The report line the harness parses: the buffer, the timer, the shot counter, the redstone
/// mode and the powered read.
pub(crate) fn line(pos: [i32; 3], state: &FireworkBox, powered: bool, t: i64) -> String {
    let mode = if state.pulse { "Pulse" } else { "Deactivation" };
    format!(
        "Firework Box at {},{},{}: {}/{} FE (timer {}/{}, shots {}, mode {mode}, powered {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        FIREWORK_CAPACITY,
        state.timer,
        FIREWORK_TIMER_TICKS,
        state.shots,
        if powered { "on" } else { "off" },
    )
}

/// The body of `/actuallyadditions shape <pos>` for the Firework Box: its live collision boxes
/// and the union's volume, the readout that proves the published 22-box shape replaced the
/// 16-box declaration.
pub(crate) fn shape_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return crate::support::NO_MACHINE.to_owned();
    };
    let Some(state) = level.block_state(&*host, pos) else {
        return crate::support::NO_MACHINE.to_owned();
    };
    let Some(boxes) = level.block_shape(&*host, state, pos, mod_api::BlockShapeKind::Collision)
    else {
        return format!(
            "{FIREWORK} at {},{},{} has no collision shape",
            pos[0], pos[1], pos[2]
        );
    };
    let volume = crate::runtime::shape_voxels(&boxes);
    let sum: f64 = boxes.iter().flat_map(|b| b.iter()).sum();
    format!(
        "{FIREWORK} at {},{},{}: facing none, collision {} box(es), {volume} voxel(s), box sum {sum:.3}",
        pos[0],
        pos[1],
        pos[2],
        boxes.len(),
    )
}

/// Publishes the exact 22-box Firework Box shape, once: the content declaration holds a
/// 16-box subset, so the block entity is where the jar's full union lives
/// (`shapes_from_block_entity` in the block file). The saved marker keeps later ticks quiet.
pub(crate) fn publish_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    if saved_shape_published(&saved) {
        return;
    }
    let boxes = firework_shape_boxes();
    let shapes = BlockEntityShapes::new(boxes.clone(), boxes);
    if entity.set_shapes(host, Some(shapes)).is_ok() {
        let mut marker = Compound::new();
        marker.insert(SHAPE_MARKER.into(), Tag::Byte(1));
        let _ = entity.merge_data(host, marker);
    }
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// `BlockContainerBase.tryToggleRedstone`: flip the pulse mode and write it back through the
/// block entity's own saved data, keeping the energy, timer and shot count.
fn toggle_pulse(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let mut state = read_firework(&saved);
    state.pulse = !state.pulse;
    write_firework(&mut saved, &state);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(state.pulse)
}

/// A right click on the Firework Box: a held redstone configurator flips the pulse mode
/// (`tryToggleRedstone`) and the click is claimed, so the torch is never placed; any other
/// click reads the status line (this slice has no GUI, `blocked(no-single-player-mod-screen)`).
fn firework_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if crate::support::block_id(&*host, level, click.pos).as_deref() != Some(FIREWORK) {
        return None;
    }
    let held = held.filter(|stack| stack.count() > 0);
    if let Some(stack) = held
        && stack.item().id(&*host) == REDSTONE_CONFIGURATOR
    {
        if let Some(pulse) = toggle_pulse(host, level, click.pos)
            && let Some(player) = host.player(click.player)
        {
            let mode = if pulse { "Pulse" } else { "Deactivation" };
            let _ = player.action_bar(host, Text::literal(format!("Redstone Mode: {mode}")));
        }
        return Some(InteractionResult::Success);
    }
    let line = crate::support::status_line(host, click.pos);
    if let Some(player) = host.player(click.player) {
        let _ = player.action_bar(host, Text::literal(line));
    }
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Firework Box: it ticks, toggles pulse mode on a redstone-torch click, reads its status
/// on any other click, and publishes its one shape.
pub(crate) struct FireworkPart;

#[mod_api::horizon_part]
impl BlockPart for FireworkPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        firework_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        firework_click(host, event.click, None)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FireworkPart {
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
        let Some(level) = crate::support::in_place_level(host) else {
            return;
        };
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_firework(host, Some(level), pos, &mut saved);
        let pending = if let Tag::Compound(nbt) = &saved {
            !saved_shape_published(nbt)
        } else {
            true
        };
        if pending {
            crate::support::queue_push(level, pos);
        }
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
    fn the_firework_box_buffer_is_upstreams_storage() {
        let buffer = buffer();
        assert_eq!(buffer.capacity, FIREWORK_CAPACITY);
        assert_eq!(buffer.capacity, 20_000);
        assert_eq!(buffer.max_insert, FIREWORK_MAX_INSERT);
        assert_eq!(buffer.max_insert, 200);
        assert_eq!(buffer.max_extract, FIREWORK_MAX_EXTRACT);
        assert_eq!(buffer.max_extract, 0);
        assert_eq!(buffer.insert_faces, [true; 6]);
        assert_eq!(buffer.extract_faces, [false; 6]);
    }

    #[test]
    fn the_firework_box_state_reads_and_writes_its_saved_compound() {
        let mut saved = Tag::Compound(Compound::new());
        assert_eq!(read_firework(&saved), FireworkBox::default());
        let state = FireworkBox {
            energy: 1_500,
            timer: 100,
            pulse: true,
            signal: Signal::On,
            shots: 3,
        };
        write_firework(&mut saved, &state);
        assert_eq!(read_firework(&saved), state);
        let mut stale = Compound::new();
        stale.insert("energy".into(), Tag::Int(25_000));
        stale.insert("timer".into(), Tag::Int(-4));
        stale.insert("shots".into(), Tag::Int(-2));
        let clamped = read_firework(&Tag::Compound(stale));
        assert_eq!(
            clamped,
            FireworkBox {
                energy: FIREWORK_CAPACITY,
                timer: 0,
                pulse: false,
                signal: Signal::Off,
                shots: 0,
            }
        );
    }

    #[test]
    fn the_rocket_nbt_carries_the_fireworks_component() {
        let firework = GeneratedFirework {
            flight_duration: 1,
            explosions: vec![FireworkExplosion {
                shape: 0,
                colors: vec![0xF0F0F0, 0xB3312C],
                trail: true,
                flicker: false,
            }],
        };
        let tag = Tag::Compound(rocket_tag(&firework, 25));
        assert_eq!(tag.get("LifeTime"), Some(&Tag::Int(25)));
        let Some(item) = tag.get("FireworksItem") else {
            panic!("FireworksItem is present");
        };
        assert_eq!(
            item.get("id"),
            Some(&Tag::String("minecraft:firework_rocket".into()))
        );
        let Some(components) = item.get("components") else {
            panic!("components is present");
        };
        let Some(fireworks) = components.get("minecraft:fireworks") else {
            panic!("the fireworks component is present");
        };
        assert_eq!(fireworks.get("flight_duration"), Some(&Tag::Byte(1)));
        let Some(Tag::List(explosions)) = fireworks.get("explosions") else {
            panic!("explosions is a list");
        };
        assert_eq!(explosions.len(), 1);
        assert_eq!(
            explosions[0].get("shape"),
            Some(&Tag::String("small_ball".into()))
        );
        assert_eq!(explosions[0].get("has_trail"), Some(&Tag::Byte(1)));
        assert_eq!(explosions[0].get("has_twinkle"), None);
        assert_eq!(
            explosions[0].get("colors"),
            Some(&Tag::List(vec![Tag::Int(0xF0F0F0), Tag::Int(0xB3312C)]))
        );
    }
}
