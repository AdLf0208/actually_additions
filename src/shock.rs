//! The Shock Suppressor (`actuallyadditions:shock_suppressor`, slice 76 / 0.2.76).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityShockSuppressor.java`,
//! `BlockShockSuppressor.java`, `ActuallyBlocks.SHOCK_SUPPRESSOR`): a block entity with a
//! 300,000 FE buffer that takes 400 FE a call and gives none (`CustomEnergyStorage(300000, 400, 0)`),
//! no slots, and the jar's 22-box `SUPPRESSOR_SHAPE`. Its `serverTick` registers the loaded
//! suppressor in a static list; `BlockShockSuppressor.onExplosion` (NeoForge
//! `ExplosionEvent.Detonate`) walks every loaded suppressor that is not redstone-powered and, for
//! every affected block position and entity within `RANGE = 5` blocks, spends `USE_PER = 300` FE
//! from the storage directly (`extractEnergyInternal`, so the buffer's own extract cap of 0 does
//! not block it) and removes the position/entity from the blast's lists. The loop stops as soon
//! as the buffer holds less than 300 FE.
//!
//! The pin's `explosion_detonate` hook hands the same two lists (`blocks` is `toBlow`, the ray
//! cells including air; `entities` is the box `getEntities` walk), so this port filters both
//! lists by the suppressor's reach and pays per listed position or entity, as upstream does.
//! Upstream shuffles the in-range positions and entities with `Collections.shuffle` before paying
//! (so an underfunded suppressor spares a random subset); the port walks the event's own order
//! deterministically and records that deviation in `notes.md`.
//!
//! The shape is published by the block entity once (`shapes_from_block_entity` in the block
//! declaration holds a 16-box subset; the union is 22 boxes), at `level_tick_post` through the
//! push queue, the Laser Relay's route.

use std::sync::Mutex;

use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityShapes, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, ExplosionDetonateEvent, Host,
    LevelRef, LevelSide, ModEnergyBuffer, Registrar, ServerHost, Tag,
};

use crate::runtime::{
    SHOCK_CAPACITY, SHOCK_MAX_EXTRACT, SHOCK_MAX_INSERT, SHOCK_USE_PER, shock_affordable,
    shock_block_in_range, shock_entity_in_range, shock_shape_boxes,
};

/// The Shock Suppressor block (`ActuallyBlocks.SHOCK_SUPPRESSOR`).
pub(crate) const SHOCK: &str = "actuallyadditions:shock_suppressor";
/// Its block entity type, qualified by the mod's namespace at registration.
const SHOCK_ENTITY: &str = "shock_suppressor_block_entity";
/// The saved marker the shape publish leaves in the block entity's compound.
const SHAPE_MARKER: &str = "shape_published";

/// Loaded suppressors, by level: upstream's `TileEntityShockSuppressor.SUPPRESSORS` static list.
/// The server tick adds each loaded suppressor; a stale entry (its block gone) is dropped the
/// next time an explosion walks the list.
static SUPPRESSORS: Mutex<Vec<(LevelRef, [i32; 3])>> = Mutex::new(Vec::new());

/// Drop every loaded suppressor (a world closed: its positions belong to it).
pub(crate) fn clear_suppressors() {
    SUPPRESSORS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clear();
}

/// Add a ticking suppressor to the loaded list, once.
fn register(level: LevelRef, pos: [i32; 3]) {
    let mut list = SUPPRESSORS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !list
        .iter()
        .any(|(queued, at)| *queued == level && *at == pos)
    {
        list.push((level, pos));
    }
}

/// Declare the Shock Suppressor: its block entity type and Part, and its insert-only buffer.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(SHOCK_ENTITY)
        .blocks(&["shock_suppressor"])
        .build();
    let block = r.block_key(SHOCK);
    r.block_energy(&block, buffer());
    if let Err(error) = r.block_entity_part(&kind, ShockPart) {
        // There is no `context` here; a refusal is raised at load by the registrar itself.
        let _ = error;
    }
}

/// Upstream's `CustomEnergyStorage(300000, 400, 0)`: takes 400 FE a call, gives none out.
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: SHOCK_CAPACITY,
        max_insert: SHOCK_MAX_INSERT,
        max_extract: SHOCK_MAX_EXTRACT,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// A saved int from the block entity's compound, 0 when absent or of another type.
fn compound_int(nbt: &Compound, name: &str) -> i32 {
    // `Compound`'s key type is not exported, so the key comes from a string tag's payload
    // (the same conversion `laserrelay`'s shape marker uses).
    let Tag::String(key) = Tag::String(name.into()) else {
        return 0;
    };
    match nbt.get(&key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// Whether the shape publish already ran, from the block entity's saved compound.
fn saved_shape_published(nbt: &Compound) -> bool {
    let Tag::String(key) = Tag::String(SHAPE_MARKER.into()) else {
        return false;
    };
    matches!(nbt.get(&key), Some(Tag::Byte(1)))
}

/// The report line the harness parses: the buffer and the redstone state.
pub(crate) fn line(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], t: i64) -> String {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let energy = compound_int(&saved, "energy").clamp(0, SHOCK_CAPACITY);
    let powered = level.has_neighbor_signal(&*host, pos);
    format!(
        "Shock Suppressor at {},{},{}: {energy}/{SHOCK_CAPACITY} FE (powered {powered}, t={t})",
        pos[0], pos[1], pos[2]
    )
}

/// The body of `/actuallyadditions shape <pos>` for the suppressor: its live collision boxes and
/// the union's volume, the readout that proves the 22-box shape replaced the 16-box declaration.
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
            "{SHOCK} at {},{},{} has no collision shape",
            pos[0], pos[1], pos[2]
        );
    };
    let volume = crate::runtime::shape_voxels(&boxes);
    let sum: f64 = boxes.iter().flat_map(|b| b.iter()).sum();
    format!(
        "{SHOCK} at {},{},{}: facing none, collision {} box(es), {volume} voxel(s), box sum {sum:.3}",
        pos[0],
        pos[1],
        pos[2],
        boxes.len(),
    )
}

/// Publishes the exact 22-box Shock Suppressor shape, once: the content declaration holds a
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
    let boxes = shock_shape_boxes();
    let shapes = BlockEntityShapes::new(boxes.clone(), boxes);
    if entity.set_shapes(host, Some(shapes)).is_ok() {
        let mut marker = Compound::new();
        marker.insert(SHAPE_MARKER.into(), Tag::Byte(1));
        let _ = entity.merge_data(host, marker);
    }
}

/// The explosion hook (`BlockShockSuppressor.onExplosion`): every loaded, unpowered suppressor
/// whose buffer holds at least `USE_PER` FE spends 300 FE for each affected position and entity
/// within `RANGE` blocks and removes it from the blast's lists.
pub(crate) fn on_explosion_detonate(
    host: &mut dyn ServerHost,
    event: &mut ExplosionDetonateEvent<'_>,
) {
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let candidates: Vec<[i32; 3]> = {
        let mut list = SUPPRESSORS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut *list)
            .into_iter()
            .partition(|(queued, _)| *queued == level);
        *list = rest;
        mine.into_iter().map(|(_, pos)| pos).collect()
    };
    if candidates.is_empty() {
        return;
    }
    let mut loaded = Vec::with_capacity(candidates.len());
    for suppressor in candidates {
        let kind = level.block(&*host, suppressor).map(|key| key.id(&*host));
        if kind.as_deref() == Some(SHOCK) {
            loaded.push(suppressor);
        }
    }
    if loaded.is_empty() {
        return;
    }
    {
        let mut list = SUPPRESSORS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for suppressor in &loaded {
            if !list
                .iter()
                .any(|(queued, at)| *queued == level && at == suppressor)
            {
                list.push((level, *suppressor));
            }
        }
    }
    let entity_positions: Vec<Option<[f64; 3]>> = event
        .entities
        .iter()
        .map(|entity| entity.position(&*host))
        .collect();
    for suppressor in loaded {
        if level.has_neighbor_signal(&*host, suppressor) {
            continue;
        }
        let Some(entity) = host.block_entity(level, suppressor) else {
            continue;
        };
        let Some(saved) = entity.data(&*host) else {
            continue;
        };
        let before = compound_int(&saved, "energy").clamp(0, SHOCK_CAPACITY);
        let affordable = shock_affordable(before);
        if affordable == 0 {
            continue;
        }
        let mut protected = 0usize;
        let mut spared_blocks: Vec<[i32; 3]> = Vec::new();
        for pos in event.blocks.iter() {
            if protected >= affordable {
                break;
            }
            if shock_block_in_range(*pos, suppressor) {
                protected += 1;
                spared_blocks.push(*pos);
            }
        }
        let mut spared_entities: Vec<u32> = Vec::new();
        for (index, entity_ref) in event.entities.iter().enumerate() {
            if protected >= affordable {
                break;
            }
            let in_range = entity_positions
                .get(index)
                .copied()
                .flatten()
                .is_some_and(|pos| shock_entity_in_range(pos, suppressor));
            if in_range {
                protected += 1;
                spared_entities.push(entity_ref.id());
            }
        }
        if protected == 0 {
            continue;
        }
        if !spared_blocks.is_empty() {
            event.blocks.retain(|pos| !spared_blocks.contains(pos));
        }
        if !spared_entities.is_empty() {
            event
                .entities
                .retain(|entity| !spared_entities.contains(&entity.id()));
        }
        let after = before - SHOCK_USE_PER * i32::try_from(protected).unwrap_or(0);
        let mut patch = Compound::new();
        patch.insert("energy".into(), Tag::Int(after));
        let _ = entity.merge_data(host, patch);
    }
}

/// One suppressor's block entity Part: it registers itself for the explosion hook each tick and
/// queues its one shape publish.
pub(crate) struct ShockPart;

#[mod_api::horizon_part]
impl BlockPart for ShockPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ShockPart {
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
        register(level, event.pos);
        let pending = !saved_shape_published(&event.entity.nbt);
        if pending {
            crate::support::queue_push(level, event.pos);
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shock_suppressor_buffer_is_upstreams_storage() {
        let buffer = buffer();
        assert_eq!(buffer.capacity, SHOCK_CAPACITY);
        assert_eq!(buffer.capacity, 300_000);
        assert_eq!(buffer.max_insert, SHOCK_MAX_INSERT);
        assert_eq!(buffer.max_insert, 400);
        assert_eq!(buffer.max_extract, SHOCK_MAX_EXTRACT);
        assert_eq!(buffer.max_extract, 0);
        assert_eq!(buffer.insert_faces, [true; 6]);
        assert_eq!(buffer.extract_faces, [false; 6]);
    }

    #[test]
    fn the_shape_marker_and_energy_read_from_the_saved_compound() {
        let mut saved = Compound::new();
        assert!(!saved_shape_published(&saved));
        assert_eq!(compound_int(&saved, "energy"), 0);
        saved.insert("energy".into(), Tag::Int(12_900));
        saved.insert(SHAPE_MARKER.into(), Tag::Byte(1));
        assert_eq!(compound_int(&saved, "energy"), 12_900);
        assert!(saved_shape_published(&saved));
        assert_eq!(compound_int(&saved, "missing"), 0);
    }
}
