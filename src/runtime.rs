// Pure machine logic for Actually Additions slice 2 (Coal Generator, Crusher, and the
// state a broken machine carries on its item).
//
// This file is both the standalone Cargo library and the injected
// `crate::game::actuallyadditions` module. It has no game types: the hook
// glue in `support.rs` converts block entities, item stacks and the engine's
// fuel values into the small values used here.

/// Upstream `CustomEnergyStorage(60000, 0, 80)`.
pub const GENERATOR_CAPACITY: i32 = 60_000;
/// The most one extract call/side moves (upstream `maxExtract`).
pub const GENERATOR_MAX_EXTRACT: i32 = 80;
/// Upstream `ENERGY_PER_TICK`.
pub const GENERATOR_ENERGY_PER_TICK: i32 = 20;
/// Upstream `CustomEnergyStorage(60000, 100, 0)`.
pub const CRUSHER_CAPACITY: i32 = 60_000;
/// The most one insert call/side moves (upstream `maxReceive`).
pub const CRUSHER_MAX_INSERT: i32 = 100;
/// Upstream `ENERGY_USE`, spent each tick while crushing.
pub const CRUSHER_ENERGY_PER_TICK: i32 = 40;
/// Upstream `getMaxCrushTime()` for the single Crusher.
pub const CRUSHER_TICKS: u32 = 100;
/// Upstream `getMaxCrushTime()` for the Double Crusher (`isDouble ? 150 : 100`,
/// `TileEntityCrusher.java:223-227` at `cd9d9c63`).
pub const DOUBLE_CRUSHER_TICKS: u32 = 150;
/// Upstream `TileEntityPoweredFurnace`: `CustomEnergyStorage(30000, 150, 0)`.
pub const POWERED_FURNACE_CAPACITY: i32 = 30_000;
/// The most one insert call moves into a Powered Furnace (`maxReceive`).
pub const POWERED_FURNACE_MAX_INSERT: i32 = 150;
/// Upstream `ENERGY_USE = 25`, spent per tick while a smelt track runs.
pub const POWERED_FURNACE_ENERGY_USE: i32 = 25;
/// Upstream `SMELT_TIME = 80`, the fixed duration of one smelt operation.
pub const POWERED_FURNACE_TICKS: u32 = 80;
/// Upstream `TileEntityCanolaPress`: `CustomEnergyStorage(40000, 100, 0)`.
pub const CANOLA_PRESS_CAPACITY: i32 = 40_000;
/// The most one insert call moves into a Canola Press (`maxReceive`).
pub const CANOLA_PRESS_MAX_INSERT: i32 = 100;
/// Upstream `ENERGY_USE = 35`, spent each tick while pressing.
pub const CANOLA_PRESS_ENERGY_USE: i32 = 35;
/// Upstream `TIME = 30`, the fixed duration of one press operation.
pub const CANOLA_PRESS_TICKS: u32 = 30;
/// Upstream `OutputOnlyFluidTank(2 * FluidType.BUCKET_VOLUME)`: 2,000 mB out.
pub const CANOLA_PRESS_TANK_CAPACITY_MB: i32 = 2_000;

// --- Slice 18 (0.2.19): the Coffee Machine (`TileEntityCoffeeMachine.java`, cd9d9c63) ---
/// Upstream `CustomEnergyStorage(300000, 250, 0)`.
pub const COFFEE_CAPACITY: i32 = 300_000;
/// The most one insert call moves into a Coffee Machine (`maxReceive`).
pub const COFFEE_MAX_INSERT: i32 = 250;
/// Upstream `ENERGY_USED = 150`, spent each tick while brewing.
pub const COFFEE_ENERGY_USE: i32 = 150;
/// Upstream `TIME_USED = 500`, the fixed duration of one cup.
pub const COFFEE_TICKS: u32 = 500;
/// Upstream `WATER_USE = 500` mB of water per cup.
pub const COFFEE_WATER_USE: i32 = 500;
/// Upstream `AATank(4 * FluidType.BUCKET_VOLUME)`: a 4,000 mB fill-only water tank.
pub const COFFEE_TANK_CAPACITY_MB: i32 = 4_000;
/// Upstream `CACHE_USE = 35` coffee points per cup.
pub const COFFEE_CACHE_USE: i32 = 35;
/// Upstream `COFFEE_CACHE_MAX_AMOUNT = 300`.
pub const COFFEE_CACHE_MAX: i32 = 300;
/// Upstream `storeCoffee`: two cache points per coffee bean, once per tick.
pub const COFFEE_PER_BEAN: i32 = 2;

/// Upstream `TileEntityFermentingBarrel`: two tanks of `FluidType.BUCKET_VOLUME * 2`.
pub const FERMENTING_BARREL_TANK_CAPACITY_MB: i32 = 2_000;

/// Upstream `TileEntityOilGenerator`: `CustomEnergyStorage(50000, 0, OIL_GENERATOR_TRANSFER)`.
pub const OIL_GENERATOR_CAPACITY: i32 = 50_000;
/// The extract limit: `CommonConfig.Machines.OIL_GENERATOR_TRANSFER`'s default, 500 FE a call
/// (`CommonConfig.java:55` at `cd9d9c63`).
pub const OIL_GENERATOR_MAX_EXTRACT: i32 = 500;
/// Upstream `FluidTank(2 * FluidType.BUCKET_VOLUME)`: a 2,000 mB fill-only fuel tank.
pub const OIL_GENERATOR_TANK_CAPACITY_MB: i32 = 2_000;

/// Upstream `TileEntityFluidCollector`: one `AATank(8 * FluidType.BUCKET_VOLUME)` shared by the
/// Fluid Collector and the Fluid Placer (`TileEntityFluidPlacer extends TileEntityFluidCollector`).
pub const FLUID_TANK_CAPACITY_MB: i32 = 8_000;
/// Upstream `doWork` moves exactly one bucket (`FluidType.BUCKET_VOLUME`) a firing.
pub const FLUID_WORK_MB: i32 = 1_000;
/// Upstream `currentTime` reloads to 15, so a free-running machine fires every 16th tick.
pub const FLUID_CYCLE_TICKS: u32 = 15;

// ---------------------------------------------------------------------------
// The JSON reader the recipe files need
// ---------------------------------------------------------------------------

/// A JSON value, read here rather than by a crate: the recipe files are the only JSON this
/// package handles, and the registry refuses a package that declares a registry dependency
/// (rule R9 of its `tools/native-subset` checks), so the reader lives in this file.
///
/// A number keeps the digits it was written with, so a `count` stays an integer and a `chance`
/// keeps its exact text; the value is otherwise the usual tree. Key order is file order and a
/// repeated key is kept twice (the first one wins in [`Json::get`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// The literal as written: `3`, `-1`, `0.5`, `1e2`.
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// Read one JSON document; `None` for anything malformed.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut reader = JsonReader {
            bytes: text.as_bytes(),
            at: 0,
        };
        let value = reader.value(0)?;
        reader.skip_whitespace();
        (reader.at == reader.bytes.len()).then_some(value)
    }

    /// The value under `key`, when this is an object that carries it.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Json::Object(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// The text, when this is a string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(text) => Some(text),
            _ => None,
        }
    }

    /// The entries, when this is an array.
    #[must_use]
    pub fn as_array(&self) -> Option<&[Self]> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The number as an integer, when it is written as one (serde_json's `as_i64`).
    #[must_use]
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Number(text) => text.parse().ok(),
            _ => None,
        }
    }

    /// The number as a float, when it is a number (serde_json's `as_f64`).
    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Number(text) => text.parse().ok(),
            _ => None,
        }
    }

    fn write(&self, out: &mut dyn std::fmt::Write) -> std::fmt::Result {
        match self {
            Json::Null => out.write_str("null"),
            Json::Bool(true) => out.write_str("true"),
            Json::Bool(false) => out.write_str("false"),
            Json::Number(text) => out.write_str(text),
            Json::String(text) => write_string(out, text),
            Json::Array(items) => {
                out.write_char('[')?;
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.write_char(',')?;
                    }
                    item.write(out)?;
                }
                out.write_char(']')
            }
            Json::Object(entries) => {
                out.write_char('{')?;
                for (index, (key, value)) in entries.iter().enumerate() {
                    if index > 0 {
                        out.write_char(',')?;
                    }
                    write_string(out, key)?;
                    out.write_char(':')?;
                    value.write(out)?;
                }
                out.write_char('}')
            }
        }
    }
}

/// A JSON value prints as the compact document it was read from (serde_json's `Display`).
impl std::fmt::Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.write(f)
    }
}

/// The deepest nesting [`Json::parse`] accepts: serde_json's own default, and far more than a
/// recipe nested through `components` uses.
const JSON_DEPTH: u32 = 128;

/// One string's JSON form: the two mandatory escapes, the short control escapes, and `\u00XX`
/// for the rest.
fn write_string(out: &mut dyn std::fmt::Write, text: &str) -> std::fmt::Result {
    out.write_char('"')?;
    for character in text.chars() {
        match character {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            '\n' => out.write_str("\\n")?,
            '\r' => out.write_str("\\r")?,
            '\t' => out.write_str("\\t")?,
            control if (control as u32) < 0x20 => write!(out, "\\u{:04x}", control as u32)?,
            other => out.write_char(other)?,
        }
    }
    out.write_char('"')
}

/// A byte cursor over one document. JSON's structure is ASCII, so a byte scan is enough; a
/// multi-byte character inside a string is copied whole.
struct JsonReader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl JsonReader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.at += 1;
        Some(byte)
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn value(&mut self, depth: u32) -> Option<Json> {
        if depth > JSON_DEPTH {
            return None;
        }
        self.skip_whitespace();
        match self.peek()? {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => self.string().map(Json::String),
            b't' => self.literal("true", Json::Bool(true)),
            b'f' => self.literal("false", Json::Bool(false)),
            b'n' => self.literal("null", Json::Null),
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Option<Json> {
        let end = self.at.checked_add(word.len())?;
        if self.bytes.get(self.at..end)? == word.as_bytes() {
            self.at = end;
            Some(value)
        } else {
            None
        }
    }

    /// A number keeps its source text; the scan takes every character a number may hold and
    /// `f64::parse` (which Rust writes to the JSON grammar) rejects a token that is not one.
    fn number(&mut self) -> Option<Json> {
        let start = self.at;
        while matches!(
            self.peek(),
            Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
        ) {
            self.at += 1;
        }
        let text = std::str::from_utf8(self.bytes.get(start..self.at)?).ok()?;
        text.parse::<f64>().ok()?;
        Some(Json::Number(text.to_owned()))
    }

    fn string(&mut self) -> Option<String> {
        self.bump().filter(|byte| *byte == b'"')?;
        let mut out = String::new();
        loop {
            match self.bump()? {
                b'"' => return Some(out),
                b'\\' => self.escape(&mut out)?,
                0x00..=0x1f => return None,
                byte => self.push_byte(byte, &mut out)?,
            }
        }
    }

    /// One byte of a string body: ASCII as itself, a multi-byte sequence copied whole.
    fn push_byte(&mut self, byte: u8, out: &mut String) -> Option<()> {
        if byte < 0x80 {
            out.push(char::from(byte));
            return Some(());
        }
        let width = match byte {
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            _ => return None,
        };
        let start = self.at - 1;
        let end = start.checked_add(width)?;
        out.push_str(std::str::from_utf8(self.bytes.get(start..end)?).ok()?);
        self.at = end;
        Some(())
    }

    fn escape(&mut self, out: &mut String) -> Option<()> {
        match self.bump()? {
            b'"' => out.push('"'),
            b'\\' => out.push('\\'),
            b'/' => out.push('/'),
            b'b' => out.push('\u{8}'),
            b'f' => out.push('\u{c}'),
            b'n' => out.push('\n'),
            b'r' => out.push('\r'),
            b't' => out.push('\t'),
            b'u' => {
                let first = self.hex4()?;
                let scalar = if (0xd800..=0xdbff).contains(&first) {
                    if self.bump()? != b'\\' || self.bump()? != b'u' {
                        return None;
                    }
                    let second = self.hex4()?;
                    if !(0xdc00..=0xdfff).contains(&second) {
                        return None;
                    }
                    0x1_0000 + ((u32::from(first) - 0xd800) << 10) + (u32::from(second) - 0xdc00)
                } else if (0xdc00..=0xdfff).contains(&first) {
                    return None;
                } else {
                    u32::from(first)
                };
                out.push(char::from_u32(scalar)?);
            }
            _ => return None,
        }
        Some(())
    }

    fn hex4(&mut self) -> Option<u16> {
        let mut value = 0u16;
        for _ in 0..4 {
            let nibble = match self.bump()? {
                digit @ b'0'..=b'9' => digit - b'0',
                digit @ b'a'..=b'f' => digit - b'a' + 10,
                digit @ b'A'..=b'F' => digit - b'A' + 10,
                _ => return None,
            };
            value = value * 16 + u16::from(nibble);
        }
        Some(value)
    }

    fn array(&mut self, depth: u32) -> Option<Json> {
        self.at += 1; // '['
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Some(Json::Array(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.skip_whitespace();
            match self.bump()? {
                b',' => self.skip_whitespace(),
                b']' => return Some(Json::Array(items)),
                _ => return None,
            }
        }
    }

    fn object(&mut self, depth: u32) -> Option<Json> {
        self.at += 1; // '{'
        let mut entries = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Some(Json::Object(entries));
        }
        loop {
            self.skip_whitespace();
            let key = self.string()?;
            self.skip_whitespace();
            if self.bump()? != b':' {
                return None;
            }
            entries.push((key, self.value(depth + 1)?));
            self.skip_whitespace();
            match self.bump()? {
                b',' => {}
                b'}' => return Some(Json::Object(entries)),
                _ => return None,
            }
        }
    }
}

#[cfg(test)]
mod json_tests {
    use super::*;

    #[test]
    fn a_number_keeps_the_digits_it_was_written_with() {
        let value =
            Json::parse(r#"{"count": 3, "chance": 0.5, "scaled": 1e2}"#).expect("valid JSON");
        assert_eq!(value.get("count").and_then(Json::as_i64), Some(3));
        assert_eq!(
            value.get("count").and_then(Json::as_f64),
            Some(3.0),
            "an integer is also a float"
        );
        assert_eq!(value.get("chance").and_then(Json::as_f64), Some(0.5));
        assert_eq!(value.get("scaled").and_then(Json::as_f64), Some(100.0));
        assert_eq!(
            value.get("chance").and_then(Json::as_i64),
            None,
            "0.5 is not an integer, as serde_json's as_i64 has it"
        );
        assert_eq!(
            value.to_string(),
            r#"{"count":3,"chance":0.5,"scaled":1e2}"#,
            "the digits survive the round trip"
        );
    }

    #[test]
    fn a_string_reads_escapes_and_unicode_pairs() {
        let value = Json::parse(r#""a\"b\\c\u00e9\ud83d\ude00\n""#).expect("valid JSON");
        assert_eq!(value.as_str(), Some("a\"b\\cé😀\n"));
        assert_eq!(
            Json::parse(&value.to_string()),
            Some(value),
            "the text it writes reads back as the same value"
        );
    }

    #[test]
    fn a_broken_document_is_refused() {
        for text in [
            "",
            "{",
            "[1,]",
            r#"{"a":}"#,
            "tru",
            r#"{"a":1} x"#,
            r#""\ud800""#,
            "{'a':1}",
            "[1 2]",
        ] {
            assert_eq!(Json::parse(text), None, "{text:?} is not JSON");
        }
    }

    #[test]
    fn a_recipe_ingredient_becomes_the_pins_form() {
        let spec = |text: &str| ingredient_json(&Json::parse(text).expect("valid JSON"));
        assert_eq!(
            spec(r#"{"item": "minecraft:coal_ore"}"#),
            Json::String("minecraft:coal_ore".into())
        );
        assert_eq!(spec(r#"{"tag": "c:ores"}"#), Json::String("#c:ores".into()));
        assert_eq!(
            spec(r#"[{"item": "minecraft:gravel"}, {"tag": "minecraft:coals"}]"#),
            Json::Array(vec![
                Json::String("minecraft:gravel".into()),
                Json::String("#minecraft:coals".into())
            ])
        );
        assert_eq!(
            spec(r#""minecraft:stone""#),
            Json::String("minecraft:stone".into())
        );
    }
}

/// Energy clamped into a buffer.
#[must_use]
pub fn clamp_energy(energy: i32, capacity: i32) -> i32 {
    energy.clamp(0, capacity.max(0))
}

/// `floor(energy / capacity * 15)`, as upstream's `getComparatorStrength`.
#[must_use]
pub fn comparator_strength(energy: i32, capacity: i32) -> i32 {
    if capacity <= 0 {
        return 0;
    }
    let strength = (i64::from(energy.max(0)) * 15 / i64::from(capacity)) as i32;
    strength.clamp(0, 15)
}

/// Which of the artefact's two comparator formulas a machine uses: the Coal Generator and the
/// Crusher scale their 60,000 buffer into fifteen steps, the Atomic Reconstructor steps every
/// 20,000 CF. A block id that is not one of the three answers `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparatorMachine {
    Generator,
    Crusher,
    Reconstructor,
    OilGenerator,
    FluidCollector,
    FluidPlacer,
    BatteryBox,
    BioReactor,
}

impl ComparatorMachine {
    /// Resolve a carried machine block id (`actuallyadditions:coal_generator` and friends).
    #[must_use]
    pub fn from_block(id: &str) -> Option<Self> {
        match id {
            "actuallyadditions:coal_generator" => Some(Self::Generator),
            "actuallyadditions:crusher" | "actuallyadditions:crusher_double" => Some(Self::Crusher),
            "actuallyadditions:atomic_reconstructor" => Some(Self::Reconstructor),
            "actuallyadditions:oil_generator" => Some(Self::OilGenerator),
            "actuallyadditions:fluid_collector" => Some(Self::FluidCollector),
            "actuallyadditions:fluid_placer" => Some(Self::FluidPlacer),
            "actuallyadditions:battery_box" => Some(Self::BatteryBox),
            "actuallyadditions:bio_reactor" => Some(Self::BioReactor),
            _ => None,
        }
    }
}

/// The analogue signal a comparator reads from one of the three machines, from the artefact's own
/// formula (`BlockCoalGenerator`/`BlockCrusher`: `floor(energy / 60000 * 15)`;
/// `BlockAtomicReconstructor`: `clamp(energy / 20000, 0, 15)`).
#[must_use]
pub fn analog_strength(machine: ComparatorMachine, energy: i32) -> i32 {
    match machine {
        ComparatorMachine::Generator | ComparatorMachine::Crusher => {
            comparator_strength(energy, GENERATOR_CAPACITY)
        }
        ComparatorMachine::Reconstructor => reconstructor_comparator(energy),
        ComparatorMachine::OilGenerator => comparator_strength(energy, OIL_GENERATOR_CAPACITY),
        // The fluid pair's `energy` argument is the tank amount: `(int)(mb / 8000 * 15)`.
        ComparatorMachine::FluidCollector | ComparatorMachine::FluidPlacer => {
            comparator_strength(energy, FLUID_TANK_CAPACITY_MB)
        }
        ComparatorMachine::BatteryBox => comparator_strength(energy, BATTERY_BOX_CAPACITY),
        ComparatorMachine::BioReactor => comparator_strength(energy, BIO_CAPACITY),
    }
}

/// The Coal Generator's saved state (`energy`, `burn`, `burn_max`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Generator {
    pub energy: i32,
    pub burn: u32,
    pub burn_max: u32,
}

impl Generator {
    /// The empty generator.
    #[must_use]
    #[allow(dead_code, reason = "pure API; the glue fills the state from NBT")]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn burning(&self) -> bool {
        self.burn > 0
    }

    /// Upstream's refuel gate: not redstone-powered, no burn left, room in the
    /// buffer.
    #[must_use]
    pub fn wants_fuel(&self, powered: bool) -> bool {
        !powered && !self.burning() && self.energy < GENERATOR_CAPACITY
    }

    /// Take one fuel item's burn time. False when nothing was taken.
    pub fn load_fuel(&mut self, burn_time: u32) -> bool {
        if self.burning() || !is_fuel(burn_time) {
            return false;
        }
        self.burn = burn_time;
        self.burn_max = burn_time;
        true
    }

    /// One server tick: burn one tick of fuel and make 20 FE. Returns the FE
    /// actually stored (0 when not burning or full).
    pub fn tick(&mut self) -> i32 {
        if !self.burning() {
            return 0;
        }
        self.burn -= 1;
        let produced = GENERATOR_ENERGY_PER_TICK.min(GENERATOR_CAPACITY - self.energy);
        let produced = produced.max(0);
        self.energy += produced;
        produced
    }
}

/// One entry of a crushing recipe's `result` list.
#[derive(Clone, Debug, PartialEq)]
pub struct CrushResult {
    pub item: String,
    pub count: i32,
    /// 0.0..=1.0; the guaranteed (first) result is 1.0 unless the file says so.
    pub chance: f32,
}

/// A `actuallyadditions:crushing` recipe, read from the pin's custom-recipe
/// table.
#[derive(Clone, Debug, PartialEq)]
pub struct CrushingRecipe {
    pub id: String,
    /// The ingredient in the pin's own form (`"id"` / `"#tag"` / a list), which is what
    /// `Host::recipe_ingredient` reads.
    pub ingredient: Json,
    pub results: Vec<CrushResult>,
}

/// Why a crushing recipe's JSON was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeError {
    MissingIngredient,
    MissingResult,
    TooManyResults,
    BadResult,
    BadChance,
}

impl std::fmt::Display for RecipeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            RecipeError::MissingIngredient => "missing ingredient",
            RecipeError::MissingResult => "missing result",
            RecipeError::TooManyResults => "more than two results",
            RecipeError::BadResult => "a result without an item id or a positive count",
            RecipeError::BadChance => "a chance outside 0..=1",
        };
        f.write_str(text)
    }
}

impl std::error::Error for RecipeError {}

impl CrushingRecipe {
    /// Parse a recipe file. The JSON is the pin's custom-recipe JSON, unchanged
    /// from 1.21.1 (the custom table keeps it as written).
    pub fn parse(id: &str, json: &str) -> Result<Self, RecipeError> {
        let value = Json::parse(json).ok_or(RecipeError::MissingIngredient)?;
        let ingredient = value
            .get("ingredient")
            .map(ingredient_json)
            .ok_or(RecipeError::MissingIngredient)?;
        let results = value
            .get("result")
            .and_then(Json::as_array)
            .ok_or(RecipeError::MissingResult)?;
        if results.is_empty() {
            return Err(RecipeError::MissingResult);
        }
        if results.len() > 2 {
            return Err(RecipeError::TooManyResults);
        }
        let mut parsed = Vec::with_capacity(results.len());
        for entry in results {
            let stack = entry.get("result").ok_or(RecipeError::BadResult)?;
            let item = stack
                .get("id")
                .and_then(Json::as_str)
                .ok_or(RecipeError::BadResult)?;
            let count = stack.get("count").and_then(Json::as_i64).unwrap_or(1);
            if item.is_empty() || !(1..=99).contains(&count) {
                return Err(RecipeError::BadResult);
            }
            let chance = entry.get("chance").map_or(Ok(1.0), |chance| {
                chance
                    .as_f64()
                    .map(|c| c as f32)
                    .ok_or(RecipeError::BadChance)
            })?;
            if !(0.0..=1.0).contains(&chance) {
                return Err(RecipeError::BadChance);
            }
            parsed.push(CrushResult {
                item: item.to_owned(),
                count: count as i32,
                chance,
            });
        }
        Ok(CrushingRecipe {
            id: id.to_owned(),
            ingredient,
            results: parsed,
        })
    }

    /// The always-produced first result.
    #[must_use]
    pub fn guaranteed(&self) -> &CrushResult {
        &self.results[0]
    }

    /// The chance-gated second result, when the recipe has one.
    #[must_use]
    pub fn bonus(&self) -> Option<&CrushResult> {
        self.results.get(1)
    }
}

/// Whether `result` fits an output slot holding `slot` (item id and count).
#[must_use]
pub fn output_fits(slot: Option<(&str, i32)>, result: &CrushResult, max_stack: i32) -> bool {
    match slot {
        None => true,
        Some((item, count)) => item == result.item && count + result.count <= max_stack,
    }
}

/// Upstream `canCrushOn`: the guaranteed output must fit slot 1 and the bonus
/// output (when present) must fit slot 2.
#[must_use]
pub fn can_crush(
    recipe: &CrushingRecipe,
    output_one: Option<(&str, i32)>,
    output_two: Option<(&str, i32)>,
    max_stack: impl Fn(&str) -> i32,
) -> bool {
    output_fits(
        output_one,
        recipe.guaranteed(),
        max_stack(&recipe.guaranteed().item),
    ) && recipe
        .bonus()
        .is_none_or(|bonus| output_fits(output_two, bonus, max_stack(&bonus.item)))
}

/// What one tick of the Crusher did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Nothing to crush (a missing recipe or a full output): progress resets.
    Idle,
    /// Out of FE: progress is kept, as upstream keeps the timer.
    Starved,
    /// One tick closer to the operation.
    Working,
    /// The operation finished this tick; progress is back to 0.
    Finished,
}

/// The Crusher's saved state (`energy`, `progress`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Crusher {
    pub energy: i32,
    pub progress: u32,
}

impl Crusher {
    /// The empty crusher.
    #[must_use]
    #[allow(dead_code, reason = "pure API; the glue fills the state from NBT")]
    pub fn new() -> Self {
        Self::default()
    }

    /// One server tick. `has_work` is `can_crush` for this tick's input.
    pub fn tick(&mut self, has_work: bool) -> Step {
        if !has_work {
            self.progress = 0;
            return Step::Idle;
        }
        if self.energy < CRUSHER_ENERGY_PER_TICK {
            return Step::Starved;
        }
        self.energy -= CRUSHER_ENERGY_PER_TICK;
        self.progress += 1;
        if self.progress >= CRUSHER_TICKS {
            self.progress = 0;
            Step::Finished
        } else {
            Step::Working
        }
    }
}

/// Upstream `TileEntityPoweredFurnace.autoSplit(inv, 0, 3)` (`cd9d9c63:69-95`):
/// one redistribution of the two Double Crusher input slots. One side empty and
/// the other holding more than one, or two stackable items differing by more
/// than one (with room in a slot), are combined and split in half: the first
/// slot keeps the odd item (`ceil`), the second gets `floor`. `None` means the
/// artefact would not move anything this tick.
#[must_use]
pub fn auto_split(first: i32, second: i32, same_item: bool, max_stack: i32) -> Option<(i32, i32)> {
    let to_split = if first <= 0 && second > 1 {
        second
    } else if second <= 0 && first > 1 {
        first
    } else if first > 0
        && second > 0
        && same_item
        && (first < max_stack || second < max_stack)
        && (first - second).abs() > 1
    {
        first + second
    } else {
        return None;
    };
    let half = to_split / 2;
    // `split(getCount() / 2)` leaves `ceil(total / 2)` in slot 0.
    Some((to_split - half, half))
}

/// The Double Crusher's saved state: one shared FE buffer and two crush timers
/// (upstream's `Energy`, `FirstCrushTime`, `SecondCrushTime`). `auto_split` is
/// upstream's sync-only `IsAutoSplit` button flag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DoubleCrusher {
    pub energy: i32,
    pub first: u32,
    pub second: u32,
    pub auto_split: bool,
}

impl DoubleCrusher {
    /// One server tick of both crush tracks. Upstream computes both `canCrushOn`
    /// answers first, then runs track one before track two, so the second track
    /// sees the FE the first one spent. Each track takes [`CRUSHER_ENERGY_PER_TICK`]
    /// per tick and finishes after [`DOUBLE_CRUSHER_TICKS`] ticks.
    pub fn tick(&mut self, first_work: bool, second_work: bool) -> (Step, Step) {
        // Both `canCrushOn` answers are computed before either track finishes upstream, and
        // track one is processed first, so track two sees the FE track one just spent.
        let first = Self::tick_track(&mut self.energy, &mut self.first, first_work);
        let second = Self::tick_track(&mut self.energy, &mut self.second, second_work);
        (first, second)
    }

    fn tick_track(energy: &mut i32, progress: &mut u32, has_work: bool) -> Step {
        if !has_work {
            *progress = 0;
            return Step::Idle;
        }
        if *energy < CRUSHER_ENERGY_PER_TICK {
            return Step::Starved;
        }
        *energy -= CRUSHER_ENERGY_PER_TICK;
        *progress += 1;
        if *progress >= DOUBLE_CRUSHER_TICKS {
            *progress = 0;
            Step::Finished
        } else {
            Step::Working
        }
    }
}

/// Clamp a machine restored from its item: the double crusher has two timers,
/// neither of which may start at the operation's end (the saved progress must
/// be `0..DOUBLE_CRUSHER_TICKS-1`, as `restored_crusher` does for one track).
#[must_use]
pub fn restored_double_crusher(energy: i32, first: i32, second: i32) -> DoubleCrusher {
    let clamp_timer = |value: i32| -> u32 {
        if value <= 0 {
            0
        } else {
            (value as u32).min(DOUBLE_CRUSHER_TICKS - 1)
        }
    };
    DoubleCrusher {
        energy: energy.clamp(0, CRUSHER_CAPACITY),
        first: clamp_timer(first),
        second: clamp_timer(second),
        auto_split: false,
    }
}

/// The Powered Furnace's saved state (`TileEntityPoweredFurnace.java:56-58` at `cd9d9c63`):
/// one shared 30,000 FE buffer, two smelt timers and the sync-only auto-split button flag.
/// Its four slots are input 1 / output 1 / input 2 / output 2 (0..3), and its recipe type is
/// vanilla `RecipeType.SMELTING`, so no custom recipe serializer is needed for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PoweredFurnace {
    pub energy: i32,
    pub first: u32,
    pub second: u32,
    pub auto_split: bool,
}

impl PoweredFurnace {
    /// One server tick: both `canSmeltOn` answers are read before either track runs, then
    /// track one is processed before track two against the one shared buffer. Each track that
    /// can work spends [`POWERED_FURNACE_ENERGY_USE`] FE and finishes after
    /// [`POWERED_FURNACE_TICKS`] ticks; a track with no work resets its timer.
    pub fn tick(&mut self, first_work: bool, second_work: bool) -> (Step, Step) {
        // Both `canSmeltOn` answers are read before either track finishes (upstream
        // `TileEntityPoweredFurnace.serverTick:136-165`), and track one is processed first,
        // so track two sees the FE track one just spent from the one shared buffer.
        let first = Self::tick_track(&mut self.energy, &mut self.first, first_work);
        let second = Self::tick_track(&mut self.energy, &mut self.second, second_work);
        (first, second)
    }

    fn tick_track(energy: &mut i32, progress: &mut u32, has_work: bool) -> Step {
        if !has_work {
            *progress = 0;
            return Step::Idle;
        }
        if *energy < POWERED_FURNACE_ENERGY_USE {
            // Upstream holds the timer when the buffer cannot pay this tick.
            return Step::Starved;
        }
        *energy -= POWERED_FURNACE_ENERGY_USE;
        *progress += 1;
        if *progress >= POWERED_FURNACE_TICKS {
            *progress = 0;
            Step::Finished
        } else {
            Step::Working
        }
    }
}

/// Clamp a Powered Furnace restored from its item: buffer to its capacity, both timers to
/// `0..POWERED_FURNACE_TICKS-1` (a restored timer must not begin at the finishing tick).
#[must_use]
pub fn restored_powered_furnace(
    energy: i32,
    first: i32,
    second: i32,
    auto_split: bool,
) -> PoweredFurnace {
    let clamp_timer = |value: i32| -> u32 {
        if value <= 0 {
            0
        } else {
            (value as u32).min(POWERED_FURNACE_TICKS - 1)
        }
    };
    PoweredFurnace {
        energy: energy.clamp(0, POWERED_FURNACE_CAPACITY),
        first: clamp_timer(first),
        second: clamp_timer(second),
        // This port saves the button flag in the compound (unlike upstream's sync-only
        // `IsAutoSplit`), so the harness toggle is durable across a break and a reload.
        auto_split,
    }
}

/// The Canola Press's saved state (`TileEntityCanolaPress.java:49-57` at `cd9d9c63`): one
/// 40,000 FE buffer, one 30-tick timer, and one output-only tank of up to 2,000 mB. Its recipe
/// type is `actuallyadditions:pressing` (item → fluid), so the tank is filled by the machine
/// itself and drained through the pin's `horizon:fluids` capability.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CanolaPress {
    pub energy: i32,
    pub progress: u32,
    /// The fluid id in the tank, or `minecraft:empty` when it holds nothing.
    pub fluid: String,
    pub mb: i32,
}

impl CanolaPress {
    /// One server tick. With a matching input and room in the tank, upstream spends
    /// [`CANOLA_PRESS_ENERGY_USE`] FE and advances the timer; at 30 ticks the operation finishes
    /// (the caller shrinks the input and adds the recipe's fluid). With no work the timer resets;
    /// with work but no FE the timer holds, as in `TileEntityCanolaPress.serverTick`.
    pub fn tick(&mut self, can_work: bool) -> Step {
        if !can_work {
            // Upstream: `if (!recipe.isPresent()) tile.currentProcessTime = 0;`
            self.progress = 0;
            return Step::Idle;
        }
        if self.energy < CANOLA_PRESS_ENERGY_USE {
            // The timer holds when the buffer cannot pay this tick (`serverTick:112-114`).
            return Step::Starved;
        }
        self.energy -= CANOLA_PRESS_ENERGY_USE;
        self.progress += 1;
        if self.progress >= CANOLA_PRESS_TICKS {
            self.progress = 0;
            Step::Finished
        } else {
            Step::Working
        }
    }
}

/// Clamp a Canola Press restored from its item: buffer to its capacity, timer to
/// `0..CANOLA_PRESS_TICKS-1` (a restored timer must not begin at the finishing tick), and the
/// tank to `0..CANOLA_PRESS_TANK_CAPACITY_MB`.
#[must_use]
pub fn restored_canola_press(energy: i32, progress: i32, fluid: &str, mb: i32) -> CanolaPress {
    CanolaPress {
        energy: energy.clamp(0, CANOLA_PRESS_CAPACITY),
        progress: if progress <= 0 {
            0
        } else {
            (progress as u32).min(CANOLA_PRESS_TICKS - 1)
        },
        fluid: if mb <= 0 {
            "minecraft:empty".to_owned()
        } else {
            fluid.to_owned()
        },
        mb: mb.clamp(0, CANOLA_PRESS_TANK_CAPACITY_MB),
    }
}

/// The Coffee Machine's saved state (`TileEntityCoffeeMachine.java:83-88` at `cd9d9c63`): a
/// 300,000 FE buffer, a coffee-point cache, a fill-only water tank and one 500-tick brew timer.
/// The eight ingredient slots carry the `coffee_ingredient` effect recipes (slice 21, 0.2.23:
/// `COFFEE_INGREDIENTS` below); this state covers the core cup: beans → cache, water + cache +
/// FE → coffee cup, started — as upstream `serverTick` requires — by a neighbour signal or an
/// already-running brew.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoffeeMachine {
    pub energy: i32,
    pub cache: i32,
    pub water_mb: i32,
    /// The tank's fluid id, or `minecraft:empty` when it holds nothing.
    pub water_fluid: String,
    pub brew_time: u32,
}

impl CoffeeMachine {
    /// Upstream `brew()`: an empty cup in slot 1, an empty output, a full cache, water, and FE.
    #[must_use]
    pub fn can_brew(&self, has_cup: bool, output_empty: bool) -> bool {
        has_cup
            && output_empty
            && self.cache >= COFFEE_CACHE_USE
            && self.water_fluid == "minecraft:water"
            && self.water_mb >= COFFEE_WATER_USE
            && self.energy >= COFFEE_ENERGY_USE
    }

    /// Upstream `storeCoffee`: one coffee bean feeds `COFFEE_PER_BEAN` points while there is room.
    pub fn store(&mut self, has_beans: bool) -> bool {
        if has_beans && self.cache.saturating_add(COFFEE_PER_BEAN) <= COFFEE_CACHE_MAX {
            self.cache += COFFEE_PER_BEAN;
            return true;
        }
        false
    }

    /// One server tick. Upstream `serverTick` calls `brew()` only when a brew is under way
    /// (`brewTime > 0`) or a neighbour signal powers the machine (`isRedstonePowered`):
    /// an idle, unpowered machine does not start, spend FE or touch its timer. Once called,
    /// with a cup, water, cache and FE `brew()` spends [`COFFEE_ENERGY_USE`] and advances
    /// the timer; at [`COFFEE_TICKS`] the cup finishes, with no work the timer resets, and
    /// with work but no FE it holds.
    pub fn tick(&mut self, can_brew: bool, powered: bool) -> Step {
        if self.brew_time == 0 && !powered {
            return Step::Idle;
        }
        if !can_brew {
            // Upstream `else { this.brewTime = 0; }` when the inputs are not all present.
            self.brew_time = 0;
            return Step::Idle;
        }
        if self.energy < COFFEE_ENERGY_USE {
            // The timer holds when the buffer cannot pay this tick (`brew()` checks FE first).
            return Step::Starved;
        }
        self.energy -= COFFEE_ENERGY_USE;
        self.brew_time += 1;
        if self.brew_time >= COFFEE_TICKS {
            self.brew_time = 0;
            Step::Finished
        } else {
            Step::Working
        }
    }

    /// Pay for a finished cup: spend the cache and the water (upstream `:210-211`).
    pub fn finish(&mut self) {
        self.cache = (self.cache - COFFEE_CACHE_USE).max(0);
        self.water_mb = (self.water_mb - COFFEE_WATER_USE).max(0);
        if self.water_mb <= 0 {
            self.water_fluid = "minecraft:empty".to_owned();
        }
    }
}

/// Clamp a Coffee Machine restored from its item: buffer, cache, water and timer.
#[must_use]
pub fn restored_coffee_machine(
    energy: i32,
    cache: i32,
    fluid: &str,
    mb: i32,
    brew_time: i32,
) -> CoffeeMachine {
    CoffeeMachine {
        energy: energy.clamp(0, COFFEE_CAPACITY),
        cache: cache.clamp(0, COFFEE_CACHE_MAX),
        water_fluid: if mb <= 0 {
            "minecraft:empty".to_owned()
        } else {
            fluid.to_owned()
        },
        water_mb: mb.clamp(0, COFFEE_TANK_CAPACITY_MB),
        brew_time: if brew_time <= 0 {
            0
        } else {
            (brew_time as u32).min(COFFEE_TICKS - 1)
        },
    }
}

/// One effect a `coffee_ingredient` recipe puts on the cup (`EffectInstance` in
/// `CoffeeIngredientRecipe.java`): the effect id, its duration in **seconds** as the jar's
/// recipe files write it, and its amplifier. Drinking multiplies the seconds by 20
/// (`ItemCoffee.applyPotionEffectsFromStack`: `effect.getDuration() * 20` ticks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoffeeEffect {
    pub effect: &'static str,
    pub duration_seconds: i32,
    pub amplifier: i32,
}

/// One carried `recipe/coffee_ingredient/*.json` from the jar (type
/// `actuallyadditions:coffee_ingredient`): an ingredient item, the effects it adds, and
/// `max_amplifier`. The jar's ninth file, `milk_tagged`, keys on the NeoForge `c:milk` tag,
/// which this port does not carry; the `milk_bucket` recipe below covers the same bucket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoffeeIngredientRecipe {
    /// The ingredient item id (`ingredient.item` in the recipe file).
    pub ingredient: &'static str,
    /// The effects it adds (`effects[]`); empty for milk, whose `effect()` spends the
    /// bucket and adds nothing (`ItemCoffee.MilkIngredient`).
    pub effects: &'static [CoffeeEffect],
    /// `max_amplifier` from the recipe file.
    pub max_amplifier: i32,
}

/// The eight item-keyed `coffee_ingredient` recipes the jar ships, byte-derived from
/// `data/actuallyadditions/recipe/coffee_ingredient/*.json`.
pub const COFFEE_INGREDIENTS: &[CoffeeIngredientRecipe] = &[
    CoffeeIngredientRecipe {
        ingredient: "minecraft:blaze_powder",
        effects: &[CoffeeEffect {
            effect: "minecraft:strength",
            duration_seconds: 15,
            amplifier: 0,
        }],
        max_amplifier: 4,
    },
    CoffeeIngredientRecipe {
        ingredient: "minecraft:fermented_spider_eye",
        effects: &[CoffeeEffect {
            effect: "minecraft:invisibility",
            duration_seconds: 25,
            amplifier: 0,
        }],
        max_amplifier: 2,
    },
    CoffeeIngredientRecipe {
        ingredient: "minecraft:ghast_tear",
        effects: &[CoffeeEffect {
            effect: "minecraft:regeneration",
            duration_seconds: 5,
            amplifier: 0,
        }],
        max_amplifier: 3,
    },
    CoffeeIngredientRecipe {
        ingredient: "minecraft:golden_carrot",
        effects: &[CoffeeEffect {
            effect: "minecraft:night_vision",
            duration_seconds: 30,
            amplifier: 0,
        }],
        max_amplifier: 2,
    },
    CoffeeIngredientRecipe {
        ingredient: "minecraft:magma_cream",
        effects: &[CoffeeEffect {
            effect: "minecraft:fire_resistance",
            duration_seconds: 20,
            amplifier: 0,
        }],
        max_amplifier: 2,
    },
    CoffeeIngredientRecipe {
        ingredient: "minecraft:milk_bucket",
        effects: &[],
        max_amplifier: 0,
    },
    CoffeeIngredientRecipe {
        ingredient: "minecraft:pufferfish",
        effects: &[CoffeeEffect {
            effect: "minecraft:water_breathing",
            duration_seconds: 10,
            amplifier: 0,
        }],
        max_amplifier: 2,
    },
    CoffeeIngredientRecipe {
        ingredient: "minecraft:sugar",
        effects: &[CoffeeEffect {
            effect: "minecraft:speed",
            duration_seconds: 30,
            amplifier: 0,
        }],
        max_amplifier: 4,
    },
];

/// The `coffee_ingredient` recipe for an item id, as `ItemCoffee.getIngredientRecipeFromStack`
/// finds the first matching recipe: only the exact ingredient items above qualify.
#[must_use]
pub fn coffee_ingredient_recipe(item: &str) -> Option<&'static CoffeeIngredientRecipe> {
    COFFEE_INGREDIENTS
        .iter()
        .find(|recipe| recipe.ingredient == item)
}

/// An effect as stored on a cup (`MethodHandler.addEffectToStack`): effect id, duration in
/// seconds, amplifier. This is the shape the cup's `minecraft:custom_data` carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredCoffeeEffect {
    pub effect: String,
    pub duration_seconds: i32,
    pub amplifier: i32,
}

/// Add one ingredient's effects to a cup's stored list, upstream
/// `MethodHandler.addRecipeEffectToStack` + `addEffectProperties(stack, effect, false, true)`:
/// a new effect is appended as-is; an effect already present merges only while its amplifier
/// is below `max_amplifier - 1`, gaining `effect.amplifier` (or 1 when that is 0) and keeping
/// its duration. Returns whether the ingredient was spent (`worked` upstream): a merge at the
/// cap is not spent, and milk — no effects — is always spent.
pub fn add_coffee_effects(
    stored: &mut Vec<StoredCoffeeEffect>,
    recipe: &CoffeeIngredientRecipe,
) -> bool {
    let mut worked = recipe.effects.is_empty();
    for effect in recipe.effects {
        match stored.iter_mut().find(|held| held.effect == effect.effect) {
            Some(held) if held.amplifier < recipe.max_amplifier - 1 => {
                held.amplifier += if effect.amplifier > 0 {
                    effect.amplifier
                } else {
                    1
                };
                worked = true;
            }
            Some(_) => {}
            None => {
                stored.push(StoredCoffeeEffect {
                    effect: effect.effect.to_owned(),
                    duration_seconds: effect.duration_seconds,
                    amplifier: effect.amplifier,
                });
                worked = true;
            }
        }
    }
    worked
}

/// What drinking a cup applies (`ItemCoffee.applyPotionEffectsFromStack`): each stored effect
/// with its duration in seconds multiplied by 20 ticks.
#[must_use]
pub fn drink_effects(stored: &[StoredCoffeeEffect]) -> Vec<StoredCoffeeEffect> {
    stored
        .iter()
        .map(|effect| StoredCoffeeEffect {
            effect: effect.effect.clone(),
            duration_seconds: effect.duration_seconds * 20,
            amplifier: effect.amplifier,
        })
        .collect()
}

/// The Fermenting Barrel's saved state (`TileEntityFermentingBarrel.java:207-209` at
/// `cd9d9c63`): two 2,000 mB tanks (input, output) and one process timer. Its recipe type is
/// `actuallyadditions:fermenting` (fluid → fluid, `time` from the file); the one carried
/// recipe turns 80 mB of `canola_oil` into 80 mB of `refined_canola_oil` in 100 ticks. There
/// is no energy buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FermentingBarrel {
    pub progress: u32,
    /// The input tank's fluid id, or `minecraft:empty` when it holds nothing.
    pub input_fluid: String,
    pub input_mb: i32,
    /// The output tank's fluid id, or `minecraft:empty` when it holds nothing.
    pub output_fluid: String,
    pub output_mb: i32,
}

impl Default for FermentingBarrel {
    fn default() -> Self {
        Self {
            progress: 0,
            input_fluid: "minecraft:empty".to_owned(),
            input_mb: 0,
            output_fluid: "minecraft:empty".to_owned(),
            output_mb: 0,
        }
    }
}

impl FermentingBarrel {
    /// Whether a recipe may run against the two tanks, as upstream's `matches(input, output)`
    /// plus the room check in `serverTick:92-95`: the input holds the recipe's fluid in at
    /// least its amount, and the output is empty or holds the recipe's fluid with room.
    #[must_use]
    pub fn can_work(
        &self,
        recipe_input_fluid: &str,
        recipe_input_mb: i32,
        recipe_output_fluid: &str,
        recipe_output_mb: i32,
    ) -> bool {
        self.input_mb >= recipe_input_mb
            && self.input_fluid == recipe_input_fluid
            && (self.output_mb <= 0
                || self.output_fluid == "minecraft:empty"
                || (self.output_fluid == recipe_output_fluid
                    && self.output_mb.saturating_add(recipe_output_mb)
                        <= FERMENTING_BARREL_TANK_CAPACITY_MB))
    }

    /// One server tick. With a matching recipe upstream advances `currentProcessTime` and
    /// finishes at the recipe's `time` (the caller spends the input and adds the output);
    /// with none it resets the timer to 0 (`serverTick:97-107`).
    pub fn tick(&mut self, can_work: bool, time: u32) -> Step {
        if !can_work || time == 0 {
            self.progress = 0;
            return Step::Idle;
        }
        self.progress += 1;
        if self.progress >= time {
            self.progress = 0;
            Step::Finished
        } else {
            Step::Working
        }
    }

    /// Pay for a finished operation: shrink the input by the recipe's amount and add the
    /// recipe's fluid to the output tank (upstream `:101-102`).
    pub fn finish(&mut self, input_mb: i32, output_fluid: &str, output_mb: i32) {
        self.input_mb = (self.input_mb - input_mb).max(0);
        if self.input_mb <= 0 {
            self.input_fluid = "minecraft:empty".to_owned();
        }
        if self.output_mb <= 0 || self.output_fluid == "minecraft:empty" {
            self.output_fluid = output_fluid.to_owned();
            self.output_mb = 0;
        }
        self.output_mb = self.output_mb.saturating_add(output_mb);
    }
}

/// Clamp a Fermenting Barrel restored from its item: timer to `0..time-1` (a restored timer
/// must not begin at the finishing tick), and both tanks to capacity.
#[must_use]
pub fn restored_fermenting_barrel(
    progress: i32,
    input_fluid: &str,
    input_mb: i32,
    output_fluid: &str,
    output_mb: i32,
    time: u32,
) -> FermentingBarrel {
    let tank = |fluid: &str, mb: i32| {
        if mb <= 0 {
            ("minecraft:empty".to_owned(), 0)
        } else {
            (
                fluid.to_owned(),
                mb.clamp(0, FERMENTING_BARREL_TANK_CAPACITY_MB),
            )
        }
    };
    let (input_fluid, input_mb) = tank(input_fluid, input_mb);
    let (output_fluid, output_mb) = tank(output_fluid, output_mb);
    FermentingBarrel {
        progress: if progress <= 0 || time == 0 {
            0
        } else {
            (progress as u32).min(time - 1)
        },
        input_fluid,
        input_mb,
        output_fluid,
        output_mb,
    }
}

/// One `actuallyadditions:liquid_fuel` recipe (`LiquidFuelRecipe.java` at `cd9d9c63`): a fuel
/// fluid, the millibuckets spent per charge (`fuel.amount`, 50 in every jar file), how many ticks
/// the charge burns for (`burn_time`) and the FE it makes in all (`total_energy`). The jar's four
/// rows: canola oil 4000/100, refined canola oil 9600/120, crystallized oil 28000/280, empowered
/// oil 48000/400.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiquidFuel {
    pub fluid: String,
    pub amount_mb: i32,
    pub burn_time: u32,
    pub total_energy: i32,
}

impl LiquidFuel {
    /// Upstream's `currentEnergyProduce = totalEnergy / burnTime` (integer division, paid once
    /// per burning tick).
    #[must_use]
    pub fn per_tick(&self) -> i32 {
        if self.burn_time == 0 {
            return 0;
        }
        self.total_energy / self.burn_time as i32
    }
}

/// The Oil Generator's saved state (`TileEntityOilGenerator.java` at `cd9d9c63`): the FE buffer,
/// the burn countdown, the FE a tick the current charge makes, and the fill-only tank. Upstream
/// spends a whole recipe charge of fuel up front (`tank.getFluid().shrink(fuelUsage)`) and then
/// pays `produce` FE on each burning tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OilGenerator {
    pub energy: i32,
    pub burn: u32,
    pub burn_max: u32,
    /// FE made per burning tick for the charge now in the tank (`currentEnergyProduce`).
    pub produce: i32,
    /// The tank's fluid id, or `minecraft:empty` when it holds nothing.
    pub fluid: String,
    pub mb: i32,
}

impl Default for OilGenerator {
    fn default() -> Self {
        Self {
            energy: 0,
            burn: 0,
            burn_max: 0,
            produce: 0,
            fluid: "minecraft:empty".to_owned(),
            mb: 0,
        }
    }
}

impl OilGenerator {
    /// Whether a charge is burning (`currentBurnTime > 0 && currentEnergyProduce > 0`).
    #[must_use]
    pub fn burning(&self) -> bool {
        self.burn > 0 && self.produce > 0
    }

    /// One server tick, upstream's `serverTick` order exactly: a burning charge ticks down and
    /// pays FE (even under a redstone signal); otherwise, when not redstone-powered, a matching
    /// recipe with room in the buffer and enough fuel in the tank loads a charge (spending its
    /// amount now); otherwise the burn state zeroes. A powered, idle machine is left alone.
    /// `recipe` is the liquid-fuel recipe matching the tank's fluid, when this world has one.
    pub fn tick(&mut self, powered: bool, recipe: Option<&LiquidFuel>) {
        if self.burning() {
            self.burn -= 1;
            self.energy = (self.energy + self.produce).min(OIL_GENERATOR_CAPACITY);
        } else if !powered {
            let loads = recipe.is_some_and(|fuel| {
                fuel.amount_mb > 0
                    && fuel.burn_time > 0
                    && self.fluid == fuel.fluid
                    && self.mb >= fuel.amount_mb
                    && self.energy < OIL_GENERATOR_CAPACITY
            });
            match recipe {
                Some(fuel) if loads => {
                    self.mb -= fuel.amount_mb;
                    if self.mb <= 0 {
                        self.mb = 0;
                        self.fluid = "minecraft:empty".to_owned();
                    }
                    self.produce = fuel.per_tick();
                    self.burn_max = fuel.burn_time;
                    self.burn = fuel.burn_time;
                }
                _ => {
                    self.produce = 0;
                    self.burn = 0;
                    self.burn_max = 0;
                }
            }
        }
        // Powered and not burning: upstream leaves the state exactly as it is.
    }
}

/// Clamp an Oil Generator restored from its item: buffer into capacity, burn into its max, tank
/// into capacity (an empty tank names no fluid).
#[must_use]
pub fn restored_oil_generator(
    energy: i32,
    burn: i32,
    burn_max: i32,
    produce: i32,
    fluid: &str,
    mb: i32,
) -> OilGenerator {
    let burn_max = burn_max.max(0) as u32;
    let (fluid, mb) = if mb <= 0 {
        ("minecraft:empty".to_owned(), 0)
    } else {
        (
            fluid.to_owned(),
            mb.clamp(0, OIL_GENERATOR_TANK_CAPACITY_MB),
        )
    };
    OilGenerator {
        energy: clamp_energy(energy, OIL_GENERATOR_CAPACITY),
        burn: (burn.max(0) as u32).min(burn_max),
        burn_max,
        produce: produce.max(0),
        fluid,
        mb,
    }
}

/// What one firing of the Fluid Placer does to the world (`TileEntityFluidCollector.doWork`'s
/// placer branch): place a source block, hiss the fluid away in an ultra-warm dimension, or
/// nothing at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidPlace {
    /// The target stays as it is and the tank keeps its fluid.
    Inert,
    /// A source block of the tank's fluid goes into the target cell.
    Placed,
    /// The fluid evaporates (ultra-warm dimension, water) and is still spent.
    Evaporated,
}

/// The Fluid Collector's and Fluid Placer's shared saved state
/// (`TileEntityFluidCollector.java` at `cd9d9c63`): one 8,000 mB tank, the `currentTime` cycle,
/// upstream's `isPulseMode` and the signal its last tick saw. Neither machine has an energy
/// buffer upstream (`TileEntityFluidCollector extends TileEntityBase`, which is no
/// `ISharingEnergyProvider`), so a firing costs no FE at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FluidMachine {
    /// `isPlacer`: the placer variant of the shared tile (`TileEntityFluidPlacer`).
    pub placer: bool,
    /// `currentTime`: ticks until the next free-running firing.
    pub cycle: u32,
    /// `isPulseMode`: one firing per rising edge instead of the free-running cycle.
    pub pulse: bool,
    /// The level the previous tick read, so a rising edge can be told from a level.
    pub signal: Signal,
    /// The tank's fluid id, or `minecraft:empty` when it holds nothing.
    pub fluid: String,
    /// The tank's amount in mB.
    pub mb: i32,
}

impl Default for FluidMachine {
    fn default() -> Self {
        Self {
            placer: false,
            cycle: 0,
            pulse: false,
            signal: Signal::Off,
            fluid: "minecraft:empty".to_owned(),
            mb: 0,
        }
    }
}

impl FluidMachine {
    /// The empty collector (`isPlacer = false`).
    #[must_use]
    pub fn collector() -> Self {
        Self::default()
    }

    /// The empty placer (`TileEntityFluidPlacer` sets `isPlacer = true`).
    #[must_use]
    pub fn placer() -> Self {
        Self {
            placer: true,
            ..Self::default()
        }
    }

    /// One server tick. Returns true when the machine fires now.
    ///
    /// Upstream `serverTick` runs the cycle only under `!isRedstonePowered && !isPulseMode`
    /// (`currentTime` counts 15 down to the firing tick, then reloads); a pulse-mode machine
    /// fires from `activateOnPulse` on a rising edge only.
    pub fn tick(&mut self, signal: Signal) -> bool {
        let rose = signal == Signal::On && self.signal == Signal::Off;
        self.signal = signal;
        if self.pulse {
            return rose;
        }
        if signal == Signal::On {
            return false;
        }
        if self.cycle > 0 {
            self.cycle -= 1;
            return self.cycle == 0;
        }
        self.cycle = FLUID_CYCLE_TICKS;
        false
    }

    /// Whether the tank takes one more bucket of `fluid` (`fillInternal` simulate accepting the
    /// whole 1,000 mB: book room and an empty tank or the same fluid).
    #[must_use]
    pub fn tank_accepts(&self, fluid: &str) -> bool {
        FLUID_TANK_CAPACITY_MB - self.mb >= FLUID_WORK_MB && (self.mb <= 0 || self.fluid == fluid)
    }

    /// Collect one source bucket the collector faces: the tank gains 1,000 mB of `fluid`.
    /// A placer never collects a source block upstream (its branch is the cauldron's only).
    pub fn collect_source(&mut self, fluid: &str) -> bool {
        if self.placer || !self.tank_accepts(fluid) {
            return false;
        }
        self.fluid = fluid.to_owned();
        self.mb = (self.mb + FLUID_WORK_MB).min(FLUID_TANK_CAPACITY_MB);
        true
    }

    /// Drain one full cauldron into the tank, either machine: upstream's cauldron branch runs
    /// before the placer/collector split and `fillInternal` bypasses the tank's external
    /// fill/drain overrides, so a placer takes a cauldron too.
    pub fn collect_cauldron(&mut self, fluid: &str) -> bool {
        if !self.tank_accepts(fluid) {
            return false;
        }
        self.fluid = fluid.to_owned();
        self.mb = (self.mb + FLUID_WORK_MB).min(FLUID_TANK_CAPACITY_MB);
        true
    }

    /// What one placer firing against the faced cell would do, without spending (`doWork`'s
    /// placer gates: the placer variant, a whole bucket in the tank, a non-source target
    /// whose block can be replaced).
    #[must_use]
    pub fn place_outcome(
        &self,
        target_is_source: bool,
        target_replaceable: bool,
        evaporates: bool,
    ) -> FluidPlace {
        if !self.placer || self.mb < FLUID_WORK_MB || target_is_source || !target_replaceable {
            return FluidPlace::Inert;
        }
        if evaporates {
            FluidPlace::Evaporated
        } else {
            FluidPlace::Placed
        }
    }

    /// One placer firing against the faced cell: a non-source, replaceable target takes a
    /// source block of the tank's fluid for 1,000 mB, evaporating instead in an ultra-warm
    /// dimension (the fluid is spent either way, upstream drains before the branch).
    pub fn place(
        &mut self,
        target_is_source: bool,
        target_replaceable: bool,
        evaporates: bool,
    ) -> FluidPlace {
        let outcome = self.place_outcome(target_is_source, target_replaceable, evaporates);
        if outcome == FluidPlace::Inert {
            return outcome;
        }
        self.mb -= FLUID_WORK_MB;
        if self.mb <= 0 {
            self.mb = 0;
            self.fluid = "minecraft:empty".to_owned();
        }
        outcome
    }
}

/// Clamp a Fluid Collector/Placer restored from its item: cycle into `0..=15`, tank into
/// capacity (an empty tank names no fluid). The placer bit is the block's own, never restored.
#[must_use]
pub fn restored_fluid_machine(
    placer: bool,
    cycle: i32,
    pulse: bool,
    fluid: &str,
    mb: i32,
) -> FluidMachine {
    let (fluid, mb) = if mb <= 0 {
        ("minecraft:empty".to_owned(), 0)
    } else {
        (fluid.to_owned(), mb.min(FLUID_TANK_CAPACITY_MB))
    };
    FluidMachine {
        placer,
        cycle: (cycle.max(0) as u32).min(FLUID_CYCLE_TICKS),
        pulse,
        signal: Signal::Off,
        fluid,
        mb,
    }
}

/// The Auto-Breaker's and Auto-Placer's shared saved state (`TileEntityBreaker.java`
/// at `cd9d9c63`: nine slots, the same 15-tick `currentTime` cycle and redstone toggle
/// as the fluid pair, and no energy storage at all, so a firing spends no FE).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakerPlacer {
    /// `isPlacer`: the placer variant (`TileEntityPlacer` sets it).
    pub placer: bool,
    /// `currentTime`: ticks until the next free-running firing.
    pub cycle: u32,
    /// `isPulseMode`: one firing per rising edge instead of the free-running cycle.
    pub pulse: bool,
    /// The level the previous tick read, so a rising edge can be told from a level.
    pub signal: Signal,
}

impl Default for BreakerPlacer {
    fn default() -> Self {
        Self {
            placer: false,
            cycle: 0,
            pulse: false,
            signal: Signal::Off,
        }
    }
}

impl BreakerPlacer {
    /// The empty breaker (`TileEntityBreaker`).
    #[must_use]
    pub fn breaker() -> Self {
        Self::default()
    }

    /// The empty placer (`TileEntityPlacer` sets `isPlacer = true`).
    #[must_use]
    pub fn placer() -> Self {
        Self {
            placer: true,
            ..Self::default()
        }
    }

    /// One server tick. Returns true when the machine fires now.
    ///
    /// Upstream `TileEntityBreaker.serverTick` runs the cycle only under
    /// `!isRedstonePowered && !isPulseMode` (`currentTime` counts 15 down to the firing
    /// tick, then reloads); a pulse-mode machine fires from `activateOnPulse` on a rising
    /// edge only (`BlockContainerBase.updateRedstoneState`).
    pub fn tick(&mut self, signal: Signal) -> bool {
        let rose = signal == Signal::On && self.signal == Signal::Off;
        self.signal = signal;
        if self.pulse {
            return rose;
        }
        if signal == Signal::On {
            return false;
        }
        if self.cycle > 0 {
            self.cycle -= 1;
            return self.cycle == 0;
        }
        self.cycle = FLUID_CYCLE_TICKS;
        false
    }
}

/// Clamp a Breaker/Placer restored from its item: the cycle into `0..=15`. The placer
/// bit is the block's own, never restored.
#[must_use]
pub fn restored_breakerplacer(placer: bool, cycle: i32, pulse: bool) -> BreakerPlacer {
    BreakerPlacer {
        placer,
        cycle: (cycle.max(0) as u32).min(FLUID_CYCLE_TICKS),
        pulse,
        signal: Signal::Off,
    }
}

/// Upstream `TileEntityDropper.currentTime` reloads to 5, so a free-running dropper
/// fires every sixth tick (`serverTick`, `cd9d9c63:69-78`) — not the breaker's 15.
pub const DROPPER_CYCLE_TICKS: u32 = 5;

/// The Automatic Precision Dropper's saved state (`TileEntityDropper.java` at
/// `cd9d9c63`: nine slots, no FE storage, `isRedstoneToggle() == true`, and a
/// `currentTime` cycle that reloads to 5).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dropper {
    /// `currentTime`: ticks until the next free-running firing.
    pub cycle: u32,
    /// `isPulseMode`: one firing per rising edge instead of the free-running cycle.
    pub pulse: bool,
    /// The level the previous tick read, so a rising edge can be told from a level.
    pub signal: Signal,
}

impl Dropper {
    /// One server tick. Returns true when the machine fires now: in level mode the
    /// countdown runs only while unpowered (`!isRedstonePowered && !isPulseMode`,
    /// `TileEntityDropper.serverTick:69-78` — reload 5, then 5,4,3,2,1,0 fires); in
    /// pulse mode a rising edge fires once (`activateOnPulse`,
    /// `BlockContainerBase.updateRedstoneState`).
    pub fn tick(&mut self, signal: Signal) -> bool {
        let rose = signal == Signal::On && self.signal == Signal::Off;
        self.signal = signal;
        if self.pulse {
            return rose;
        }
        if signal == Signal::On {
            return false;
        }
        if self.cycle > 0 {
            self.cycle -= 1;
            return self.cycle == 0;
        }
        self.cycle = DROPPER_CYCLE_TICKS;
        false
    }
}

/// The first filled slot `doWork` takes from (`removeFromInventory`, `:93-105`):
/// the lowest index holding a stack; `None` when every slot is empty.
#[must_use]
pub fn dropper_first_filled(slots: &[Option<(&str, u32)>]) -> Option<usize> {
    slots
        .iter()
        .position(|slot| slot.is_some_and(|(_, count)| count > 0))
}

/// Clamp a Dropper restored from its item: the cycle into `0..=5`.
#[must_use]
pub fn restored_dropper(cycle: i32, pulse: bool) -> Dropper {
    Dropper {
        cycle: (cycle.max(0) as u32).min(DROPPER_CYCLE_TICKS),
        pulse,
        signal: Signal::Off,
    }
}

/// The Farmer's buffer (`CustomEnergyStorage(100000, 1000, 0)`,
/// `TileEntityFarmer.java:52` at `cd9d9c63`): 100,000 FE, 1,000 a call in, nothing out.
pub const FARMER_CAPACITY: i32 = 100_000;
/// Its per-call insert limit (the same storage's `maxReceive`).
pub const FARMER_MAX_INSERT: i32 = 1_000;
/// FE one mature crop harvested costs (`DefaultFarmerBehavior`'s `use = 250`, `:104`).
pub const FARMER_HARVEST_USE: i32 = 250;
/// FE one seed planted costs (`use = 350`, `:78`); tilling dirt/grass first costs another 350.
pub const FARMER_PLANT_USE: i32 = 350;
/// The widest farming area (`CommonConfig` `farmerArea` default 9, `:53`).
pub const FARMER_AREA_MAX: i32 = 9;
/// The wait reload between cell checks (`serverTick` sets `waitTime = 5`, so a cell is
/// checked every sixth tick while unpowered and charged, `TileEntityFarmer:106-131`).
pub const FARMER_WAIT_TICKS: u32 = 5;

/// The Farmer's walk state (`TileEntityFarmer`: `waitTime`, `checkX`, `checkY`, `area`).
/// Upstream keeps `waitTime` sync-only and the cursor in the block save only; this port
/// saves all of it in the block entity compound (recorded deviation in notes.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Farmer {
    /// `waitTime`: ticks until the next cell check (5 on reload, firing at 0).
    pub wait: u32,
    /// `checkX`: the current cell's x offset from the area centre.
    pub check_x: i32,
    /// `checkY`: the current cell's z offset from the area centre.
    pub check_y: i32,
    /// `area`: the saved area size (default 9); the tick clamps it to the config maximum
    /// and bumps an even size up by one (`:105-113`).
    pub area: i32,
}

impl Default for Farmer {
    fn default() -> Self {
        Self {
            wait: 0,
            check_x: 0,
            check_y: 0,
            area: FARMER_AREA_MAX,
        }
    }
}

impl Farmer {
    /// The effective area side: clamped into `1..=FARMER_AREA_MAX`, an even side bumped
    /// to the next odd one (`localArea % 2 == 0 -> ++`, `:110-112`).
    #[must_use]
    pub fn effective_area(&self) -> i32 {
        let area = self.area.clamp(1, FARMER_AREA_MAX);
        if area % 2 == 0 { area + 1 } else { area }
    }

    /// The walk's half-width (`radius = localArea / 2`, `:113`).
    #[must_use]
    pub fn radius(&self) -> i32 {
        self.effective_area() / 2
    }

    /// One server tick of the wait cycle (`:104-131`): the whole countdown stands still
    /// while a neighbour signal powers the farmer or its buffer is empty. Returns true
    /// on the tick a cell check is due (the countdown reaching 0; a fresh wait reloads
    /// to 5 first, so checks land every sixth tick).
    pub fn tick_due(&mut self, powered: bool, energy: i32) -> bool {
        if powered || energy <= 0 {
            return false;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return self.wait == 0;
        }
        self.wait = FARMER_WAIT_TICKS;
        false
    }

    /// Move to the next cell (`:120-127`): x first, wrapping to the next z row, and
    /// after the last z row back to the first row.
    pub fn advance(&mut self) {
        let radius = self.radius();
        self.check_x += 1;
        if self.check_x > radius {
            self.check_x = -radius;
            self.check_y += 1;
            if self.check_y > radius {
                self.check_y = -radius;
            }
        }
    }

    /// `cycleArea` (`:210-220`): at the widest area wrap to 1, else grow by two; the
    /// cursor resets to the centre. Returns the new area.
    pub fn cycle_area(&mut self) -> i32 {
        self.area = if self.area >= FARMER_AREA_MAX {
            1
        } else {
            self.area + 2
        };
        self.check_x = 0;
        self.check_y = 0;
        self.area
    }
}

/// What stands below a cell the farmer would plant into (`DefaultFarmerBehavior.defaultPlant`,
/// `:47-64`): farmland plants straight away, dirt/grass is tilled first (another 350 FE),
/// anything else refuses the plant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FarmerBelow {
    /// A `FarmBlock` already under the cell: plant only.
    Farmland,
    /// Dirt or grass block: till to farmland, then plant.
    Tillable,
    /// Anything else (stone, water, ...): the seed cannot survive here.
    Other,
}

/// The verdict of one planting attempt (`tryPlantSeed` + `defaultPlant`): whether a seed
/// was planted, the FE charged (till included when it happened), and whether it tilled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FarmerPlant {
    pub planted: bool,
    pub spent: i32,
    pub tilled: bool,
}

/// One planting as a pure rule: the gate is `energy >= 700` (`use * 2`, `:79`) even on
/// farmland; planting then costs 350, plus another 350 when the ground had to be tilled.
#[must_use]
pub fn farmer_plant(energy: i32, below: FarmerBelow, seed_present: bool) -> FarmerPlant {
    if !seed_present || energy < FARMER_PLANT_USE * 2 {
        return FarmerPlant::default();
    }
    match below {
        FarmerBelow::Farmland => FarmerPlant {
            planted: true,
            spent: FARMER_PLANT_USE,
            tilled: false,
        },
        FarmerBelow::Tillable => FarmerPlant {
            planted: true,
            spent: FARMER_PLANT_USE * 2,
            tilled: true,
        },
        FarmerBelow::Other => FarmerPlant::default(),
    }
}

/// The verdict of one harvest (`doFarmerStuff`, `:123-159`): whether the crop came up,
/// the 250 FE it cost, and whether its seed drops went to the seed side (false sends
/// them to the output side with the rest, when the seed side could not hold them all).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FarmerHarvest {
    pub harvested: bool,
    pub spent: i32,
    pub seeds_to_seed_side: bool,
}

/// One harvest as a pure rule: needs 250 FE stored; the non-seed drops must fit the
/// output side whole or nothing moves; the seed drops go to the seed side when they all
/// fit there, otherwise they join the output side (and must fit there too).
#[must_use]
pub fn farmer_harvest(
    energy: i32,
    seed_slots: &[Option<(&str, u32)>],
    output_slots: &[Option<(&str, u32)>],
    seeds: &[(&str, u32)],
    other: &[(&str, u32)],
    max_stack: u32,
) -> FarmerHarvest {
    if energy < FARMER_HARVEST_USE || max_stack == 0 || (seeds.is_empty() && other.is_empty()) {
        return FarmerHarvest::default();
    }
    if breaker_can_add(seed_slots, seeds, max_stack) {
        if !breaker_can_add(output_slots, other, max_stack) {
            return FarmerHarvest::default();
        }
        return FarmerHarvest {
            harvested: true,
            spent: FARMER_HARVEST_USE,
            seeds_to_seed_side: true,
        };
    }
    let mut combined: Vec<(&str, u32)> = other.to_vec();
    combined.extend_from_slice(seeds);
    if !breaker_can_add(output_slots, &combined, max_stack) {
        return FarmerHarvest::default();
    }
    FarmerHarvest {
        harvested: true,
        spent: FARMER_HARVEST_USE,
        seeds_to_seed_side: false,
    }
}

/// Whether a drop counts as a seed for the routing (`isPlantable`/`getSpecialPlantable`
/// in the minimal wheat subset: wheat seeds only).
#[must_use]
pub fn farmer_is_seed(item: &str) -> bool {
    item == "minecraft:wheat_seeds"
}

/// The first seed-side slot holding a plantable seed (`checkBehaviors`' seed loop,
/// `:159-171`): the lowest index in the seed range holding wheat seeds.
#[must_use]
pub fn farmer_seed_slot(slots: &[Option<(&str, u32)>]) -> Option<usize> {
    slots
        .iter()
        .position(|slot| slot.is_some_and(|(item, count)| count > 0 && farmer_is_seed(item)))
}

/// Whether the surveyed cell is a mature wheat crop in the minimal subset
/// (`CropBlock.isMaxAge`, wheat max age 7).
#[must_use]
pub fn farmer_harvestable(block: &str, age: Option<i32>) -> bool {
    block == "minecraft:wheat" && age == Some(7)
}

/// Clamp a Farmer restored from its item: the area into `1..=9`, the wait into
/// `0..=5`, the cursor into the widest walk (`-4..=4`).
#[must_use]
pub fn restored_farmer(area: i32, wait: i32, check_x: i32, check_y: i32) -> Farmer {
    Farmer {
        wait: (wait.max(0) as u32).min(FARMER_WAIT_TICKS),
        check_x: check_x.clamp(-FARMER_AREA_MAX / 2, FARMER_AREA_MAX / 2),
        check_y: check_y.clamp(-FARMER_AREA_MAX / 2, FARMER_AREA_MAX / 2),
        area: area.clamp(1, FARMER_AREA_MAX),
    }
}

/// Placement facing for the farmer's horizontal-only property (`DirectionalBlock`):
/// opposite the nearest looking direction with the pitch ignored, so a steep look
/// still yields a horizontal facing.
#[must_use]
pub fn farmer_horizontal_facing(yaw: f32) -> Facing {
    // Pitch 0 can never answer a vertical facing (the y magnitude is 0), so the
    // six-way rule reduced to the horizontal axes is this one.
    match facing_for_placement(yaw, 0.0) {
        Facing::Up | Facing::Down => Facing::South,
        facing => facing,
    }
}

/// The Feeder's survey box half-width (`TileEntityFeeder.serverTick` hardcodes
/// `range = 5` and inflates `AABB(pos)` by it, `:87-90` at `cd9d9c63`).
pub const FEEDER_RANGE: i32 = 5;
/// The crowded-pen shutoff (`THRESHOLD = 30`, `:42`): at thirty animals in range the
/// feeder feeds nothing.
pub const FEEDER_THRESHOLD: i32 = 30;
/// The tick period between feeding chances (`TIME = 100`; the timer reloads to 0 only
/// on a feed, `:43,89-99`).
pub const FEEDER_TIME: i32 = 100;
/// What `Animal.setInLove` sets the love timer to (vanilla's 600 ticks; the pin's
/// feeding route sets `in_love = 600` the same way).
pub const FEEDER_LOVE_TICKS: i32 = 600;

/// The Feeder's saved state (`TileEntityFeeder`: `currentTimer`, `currentAnimalAmount`).
/// Upstream saves the timer in the block save and the animal count only in the sync
/// payload; this port saves both in the block entity compound (recorded deviation).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Feeder {
    /// `currentTimer`: clamped at `FEEDER_TIME`, reset to 0 by a feed.
    pub timer: i32,
    /// `currentAnimalAmount`: the count from the last scan (stale between scans,
    /// exactly as upstream's field is).
    pub animals: i32,
}

impl Feeder {
    /// One server tick of the timer (`:85`): increment, then clamp into `0..=100`.
    pub fn tick_timer(&mut self) {
        self.timer = (self.timer + 1).clamp(0, FEEDER_TIME);
    }

    /// Whether a scan is due this tick (`currentTimer >= TIME`, `:89`).
    #[must_use]
    pub fn scan_due(&self) -> bool {
        self.timer >= FEEDER_TIME
    }

    /// The timer reset a feed earns (`currentTimer = 0`, `:97`).
    pub fn reset_after_feed(&mut self) {
        self.timer = 0;
    }
}

/// Whether `animals` passes the count gate (`>= 2 && < THRESHOLD`, `:92`): a lone
/// animal is never fed (it would only approach), and thirty or more shut the feeder off.
#[must_use]
pub fn feeder_count_gate(animals: i32) -> bool {
    (2..FEEDER_THRESHOLD).contains(&animals)
}

/// Whether `kind` is one of the vanilla `Animal` classes at this pin (the pin's own
/// saved-`InLove` list, `entity_nbt::is_animal`): the survey counts these kinds and no
/// others. Modded animals have no pin enumeration surface (recorded gap).
#[must_use]
pub fn feeder_animal_kind(kind: &str) -> bool {
    // The pin's own Animal list (`entity_nbt::is_animal` at 11cd443: the classes that
    // extend vanilla's `Animal` and so save `InLove`).
    matches!(
        kind.strip_prefix("minecraft:").unwrap_or(kind),
        "pig"
            | "cow"
            | "mooshroom"
            | "sheep"
            | "chicken"
            | "rabbit"
            | "horse"
            | "donkey"
            | "mule"
            | "zombie_horse"
            | "skeleton_horse"
            | "llama"
            | "trader_llama"
            | "goat"
            | "panda"
            | "polar_bear"
            | "fox"
            | "wolf"
            | "cat"
            | "ocelot"
            | "parrot"
            | "bee"
            | "turtle"
            | "armadillo"
            | "frog"
            | "axolotl"
            | "hoglin"
            | "strider"
            | "camel"
            | "camel_husk"
            | "sniffer"
            | "happy_ghast"
            | "nautilus"
            | "zombie_nautilus"
    )
}

/// The minimal-subset feedable test (`canBeFed`, `:124-130` narrowed to cow+wheat):
/// an adult (`getAge() == 0`) cow not already in love (`!isInLove()`), with wheat in
/// the slot (`Animal.isFood`). The general `isFood` test and the tamed-horse branch
/// have no pin surface and are not ported (recorded gaps).
#[must_use]
pub fn feeder_feedable(kind: &str, item: &str, age: Option<i32>, in_love: Option<i32>) -> bool {
    kind == "minecraft:cow"
        && item == "minecraft:wheat"
        && age == Some(0)
        && in_love.is_some_and(|love| love <= 0)
}

/// The comparator strength (`getComparatorStrength`, `:133-136`): the animal count
/// lerped over the threshold into `0..=15`.
#[must_use]
pub fn feeder_comparator(animals: i32) -> i32 {
    // `Mth.lerpDiscrete(animals / 30f, 0, 15)` truncated, saturated into 0..=15.
    let amount = animals.max(0) as f32 / FEEDER_THRESHOLD as f32;
    ((amount * 15.0) as i32).clamp(0, 15)
}

/// Clamp a Feeder restored from saved data: the timer into `0..=100`, the count at
/// zero or above (a stale or edited compound must not start past the period).
#[must_use]
pub fn restored_feeder(timer: i32, animals: i32) -> Feeder {
    Feeder {
        timer: timer.clamp(0, FEEDER_TIME),
        animals: animals.max(0),
    }
}

/// The Item Interface's binding rule (`TileEntityItemInterface.saveDataOnChangeOrWorldStart`,
/// `:245-268` at `cd9d9c63`): the tile fronts exactly one adjacent Laser Relay Item — none
/// found leaves it unbound, and a second relay found clears the binding outright. The relay
/// network itself has no pin surface (`blocked(no-laser-relay-network-surface)`); this slice's
/// stand-in names the same exactly-one rule over the inventory-bearing neighbours instead.
/// `candidates` holds one entry per neighbour scan: `Some(pos)` where that neighbour answers
/// an item inventory, `None` where it does not.
#[must_use]
pub fn interface_binding(candidates: &[Option<[i32; 3]>]) -> Option<[i32; 3]> {
    let mut iter = candidates.iter().flatten();
    match (iter.next(), iter.next()) {
        (Some(only), None) => Some(*only),
        _ => None,
    }
}

/// The Hopping Item Interface's collect cadence (`TileEntityItemInterfaceHopping.serverTick`,
/// `:54-58`): with no handler above to pull from, item entities are collected on the
/// twenty-tick beat inside the ten-tick operating beat.
pub const IFACE_HOP_COLLECT_PERIOD: i64 = 20;

/// Whether a collect is due at `game_time` (the `% 20 == 0` beat, `:58`).
#[must_use]
pub fn hopping_collect_due(game_time: i64) -> bool {
    game_time % IFACE_HOP_COLLECT_PERIOD == 0
}

/// The hopping collect box (`:60`): `AABB(x, y+0.5, z, x+1, y+2, z+1)` — the column the
/// interface stands in and the cell above it. Returns `(min, max)` as `entities_in` takes them.
#[must_use]
pub fn hopping_collect_box(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    (
        [
            f64::from(pos[0]),
            f64::from(pos[1]) + 0.5,
            f64::from(pos[2]),
        ],
        [
            f64::from(pos[0]) + 1.0,
            f64::from(pos[1]) + 2.0,
            f64::from(pos[2]) + 1.0,
        ],
    )
}

/// The Item Interface's saved binding (`connectedRelay`'s stand-in): the bound neighbour's
/// position, kept in the block entity compound so the readout can name it. Upstream keeps no
/// such saved field (the relay is re-found on world start); the recomputed scan writes it here
/// every tick, so a restored compound only ever carries the last tick's answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemInterface {
    /// The one bound neighbour, `None` while unbound (no transfer happens then).
    pub bound: Option<[i32; 3]>,
}

/// Restore the saved binding: only the exact flag `1` binds, with its three coordinates as
/// saved; any other flag (absent, edited) reads unbound rather than guessing a neighbour.
#[must_use]
pub fn restored_interface(flag: i32, x: i32, y: i32, z: i32) -> ItemInterface {
    ItemInterface {
        bound: (flag == 1).then_some([x, y, z]),
    }
}

/// The Player Interface's default reach (`TileEntityPlayerInterface.DEFAULT_RANGE`, `:33`):
/// doubled per Phantom Booster above the tile by `TileEntityPhantomface.upgradeRange`
/// (no booster ships in this port, so the default always stands here).
pub const PLAYER_INTERFACE_RANGE: i32 = 32;

/// The Player Interface's saved binding (`connectedPlayer`): the placer player's UUID, kept
/// in the block entity compound in two `Long`s. Upstream saves it to the world
/// (`SAVE_TILE`, `:124-128`) but never onto the broken item (`SAVE_BLOCK` excluded), so a
/// broken interface comes back unbound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerInterface {
    /// The bound player, `None` while unbound (no transfer happens then).
    pub bound: Option<u128>,
}

/// Restore the saved binding from its two `Long` halves: a zero pair (absent keys) reads
/// unbound, exactly upstream's `connectedPlayer == null` (`:51`).
#[must_use]
pub fn restored_player_interface(hi: i64, lo: i64) -> PlayerInterface {
    let uuid = ((hi as u64 as u128) << 64) | u128::from(lo as u64);
    PlayerInterface {
        bound: (uuid != 0).then_some(uuid),
    }
}

/// Split a player UUID into the two saved `Long`s (most-significant half first).
#[must_use]
pub fn player_uuid_parts(uuid: u128) -> (i64, i64) {
    (
        (uuid >> 64) as u64 as i64,
        (uuid & u128::from(u64::MAX)) as u64 as i64,
    )
}

/// The placement binding rule (`BlockPlayerInterface.setPlacedBy`, `:51-56`): the placer
/// binds only while the tile is unbound; an already-bound tile keeps its player.
#[must_use]
pub fn player_interface_bound(existing: Option<u128>, placer: u128) -> Option<u128> {
    Some(existing.unwrap_or(placer))
}

/// Whether `player` (feet position) is within `range` of the block cell, the comparison
/// upstream's `getPlayer` makes (`:50`) against `distanceToSqr` — squared on both sides,
/// as the sibling `TileEntityPhantomface` compares (`distSqr <= range * range`, `:169`).
/// Upstream compares the square distance to the bare range here (`<= this.range`), an
/// effective radius of `sqrt(32)`; that unit mismatch is the defect this port does not
/// reproduce (see `notes.md`).
#[must_use]
pub fn player_in_range(player: [f64; 3], block: [i32; 3], range: i32) -> bool {
    let dx = player[0] - f64::from(block[0]);
    let dy = player[1] - f64::from(block[1]);
    let dz = player[2] - f64::from(block[2]);
    let reach = f64::from(range);
    dx * dx + dy * dy + dz * dz <= reach * reach
}

/// Whether one inventory slot takes part in the charging tick
/// (`TileEntityPlayerInterface.serverTick`, `:94`): only a stack of exactly one is charged.
#[must_use]
pub fn charge_eligible(count: u32) -> bool {
    count == 1
}

/// Map an `ENTITY_ITEMS` index (0..36 main, 36..40 armour feet-to-head, 40 off hand) onto
/// the `ItemPlace::PlayerSlot` numbering for the same slot (armour 100..=103, off hand
/// -106). `None` outside the 41 player slots.
#[must_use]
pub fn player_slot_number(index: usize) -> Option<i32> {
    match index {
        0..=35 => Some(index as i32),
        36..=39 => Some(100 + (index as i32 - 36)),
        40 => Some(-106),
        _ => None,
    }
}

/// The Phantom Face's base reach (`TileEntityPhantomface.RANGE`, `:28`): doubled per
/// Phantom Booster directly above the face, up to three (`upgradeRange`, `:43-55`).
pub const PHANTOM_RANGE: i64 = 16;

/// The Phantom Itemface's saved binding: the target block position the Phantom Connector
/// passed to it (`TileEntityPhantomface.boundPosition`). Upstream keeps it sync-only
/// (never `SAVE_BLOCK`); this port saves it in the block entity compound with an explicit
/// flag, so a bound `(0,0,0)` is a real target and the binding survives a relaunch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhantomFace {
    /// The bound target cell, `None` while unbound (nothing transfers then).
    pub bound: Option<[i32; 3]>,
}

/// Restore the saved binding: only the exact flag `1` binds, with its three coordinates
/// as saved; any other flag (absent, edited) reads unbound rather than guessing a target.
#[must_use]
pub fn restored_phantom_face(flag: i32, x: i32, y: i32, z: i32) -> PhantomFace {
    PhantomFace {
        bound: (flag == 1).then_some([x, y, z]),
    }
}

/// The face's reach from its contiguous Phantom Boosters directly above it
/// (`upgradeRange`, `:43-55`): each of the first three cells above that holds a booster
/// doubles the base range, and the first non-booster stops the count.
#[must_use]
pub fn phantom_range(boosters_above: [bool; 3]) -> i64 {
    let mut range = PHANTOM_RANGE;
    for booster in boosters_above {
        if !booster {
            break;
        }
        range *= 2;
    }
    range
}

/// Whether `bound` may stand as a face's target (`hasBoundPosition`, `:140-150`): a
/// phantom tile as the target, or the face binding itself, clears the binding instead.
#[must_use]
pub fn phantom_binding_valid(bound: [i32; 3], face_pos: [i32; 3], bound_is_phantom: bool) -> bool {
    bound != face_pos && !bound_is_phantom
}

/// Whether the bound cell is within `range` of the face (`isBoundThingInRange`, `:169`):
/// squared distance against squared range — both sides squared, as upstream's phantom
/// face compares (the sibling Player Interface defect fixed in 0.2.36).
#[must_use]
pub fn phantom_in_range(bound: [i32; 3], face_pos: [i32; 3], range: i64) -> bool {
    let dx = i64::from(bound[0]) - i64::from(face_pos[0]);
    let dy = i64::from(bound[1]) - i64::from(face_pos[1]);
    let dz = i64::from(bound[2]) - i64::from(face_pos[2]);
    let reach = range.max(0);
    dx * dx + dy * dy + dz * dz <= reach.saturating_mul(reach)
}

/// The vanilla container comparator signal for a bound inventory (`getComparatorStrength`
/// forwarding the bound block's signal, `TileEntityPhantomface:192-203`): each slot
/// contributes `count / limit`, scaled to 14 over the slot count plus one; an empty
/// inventory reads 0. `slots` is (count, per-slot limit) per handler index.
#[must_use]
pub fn phantom_container_signal(slots: &[(u32, u32)]) -> i32 {
    if slots.is_empty() {
        return 0;
    }
    let fill: f32 = slots
        .iter()
        .map(|&(count, limit)| count as f32 / limit.max(1) as f32)
        .sum();
    if fill <= 0.0 {
        return 0;
    }
    ((fill / slots.len() as f32 * 14.0) as i32 + 1).clamp(0, 15)
}

/// The redstoneface mirror rule (`TileEntityPhantomRedstoneface.serverTick`
/// `:45-57`): while the bound thing is in range, the provides arrays take the
/// bound block's per-facing weak/strong signals (clamped 0..15); unbound or
/// out of range, the previous arrays stand (upstream only writes inside the
/// in-range branch — a fresh face's arrays are all zero).
#[must_use]
pub fn redstone_mirror(
    in_range: bool,
    bound: Option<([i32; 6], [i32; 6])>,
    previous: ([i32; 6], [i32; 6]),
) -> ([i32; 6], [i32; 6]) {
    match bound {
        Some((weak, strong)) if in_range => {
            (weak.map(|v| v.clamp(0, 15)), strong.map(|v| v.clamp(0, 15)))
        }
        _ => previous,
    }
}

/// The array index a `block_signal` answer reads for `face` (the pin hook's
/// face is the opposite of the vanilla-passed direction, so the upstream
/// `provides[side.ordinal()]` index is the face index flipped —
/// DOWN/UP, NORTH/SOUTH, WEST/EAST pairs).
#[must_use]
pub fn redstone_signal_index(face_index: usize) -> usize {
    face_index ^ 1
}

/// The sides a sharing fluid handler splits over (`TileEntityPhantomLiquiface
/// .getFluidShareSides`, `:79-81`: every direction; the Fluid Collector source does the
/// same, `TileEntityFluidCollector:240-242`).
pub const LIQUIFACE_SHARE_SIDES: u32 = 6;

/// One tick's fill share into a bound tank (`TileEntityBase.serverTick`'s fluid branch,
/// `:182-185`): the source neighbour's sharing total — its tank amount
/// (`TileEntityFluidCollector.getMaxFluidAmountToSplitShare`, `:230-232`) — split over
/// its six share sides. A quotient of zero (a remainder under six) moves the whole
/// remainder, so a source drained share by share empties exactly and every mB it loses
/// arrives at the bound tank (`WorldUtil.doFluidInteraction`, `:139-142`).
#[must_use]
pub fn liquiface_share_amount(source_total_mb: u32) -> u32 {
    let share = source_total_mb / LIQUIFACE_SHARE_SIDES;
    if share == 0 { source_total_mb } else { share }
}

/// The sides a sharing energy handler splits over (`TileEntityPhantomEnergyface
/// .getEnergyShareSides`, `:79-81`: every direction; the Coal Generator source does
/// the same).
pub const ENERGYFACE_SHARE_SIDES: u32 = 6;

/// One tick's energy share (`TileEntityBase.serverTick`'s energy branch, `:160-163`):
/// the sharing source's total — its stored FE (`TileEntityCoalGenerator
/// .getEnergyToSplitShare`, `:153-155`) for a neighbour source, `Integer.MAX_VALUE`
/// for the energyface itself (`TileEntityPhantomEnergyface:69-71`) — split over its
/// six share sides. A quotient of zero (a remainder under six) moves the whole
/// remainder, so a source drained share by share empties exactly and every FE it
/// loses arrives at the other buffer (`WorldUtil.doEnergyInteraction`, `:127-130`).
#[must_use]
pub fn energyface_share_amount(source_total_fe: u32) -> u32 {
    let share = source_total_fe / ENERGYFACE_SHARE_SIDES;
    if share == 0 { source_total_fe } else { share }
}

/// The energyface's own sharing total (`TileEntityPhantomEnergyface
/// .getEnergyToSplitShare`, `:69-71`: `Integer.MAX_VALUE`).
pub const ENERGYFACE_DRAIN_TOTAL_FE: u32 = u32::MAX;

/// One tick's drain share out of the bound buffer through a live energyface: its
/// unbounded total split six ways (`TileEntityBase:160-163` over
/// `TileEntityPhantomEnergyface:69-71`). The buffers' per-call insert/extract
/// answers cap the transfer `move_energy` actually makes.
#[must_use]
pub fn energyface_drain_share() -> u32 {
    energyface_share_amount(ENERGYFACE_DRAIN_TOTAL_FE)
}

/// The Phantom Placer's and Phantom Breaker's base reach
/// (`TileEntityPhantomPlacer.RANGE`, `:47`): doubled per Phantom Booster directly
/// above the tile, up to three (`upgradeRange`, `TileEntityPhantomface:43-55`).
pub const PHANTOM_WORKER_RANGE: i64 = 3;

/// The phantom placer/breaker cycle reload (`TileEntityPhantomPlacer.serverTick`,
/// `:120-127`: `currentTime` 0 reloads to 30, then counts down to the firing tick).
pub const PHANTOM_WORKER_CYCLE_TICKS: u32 = 30;

/// The phantom placer/breaker reach from its contiguous Phantom Boosters directly
/// above it: the base 3 doubled per booster, stopping at the first gap.
#[must_use]
pub fn phantom_worker_range(boosters_above: [bool; 3]) -> i64 {
    let mut range = PHANTOM_WORKER_RANGE;
    for booster in boosters_above {
        if !booster {
            break;
        }
        range *= 2;
    }
    range
}

/// The placed cell's offset from the bound cell for a placer side index
/// (`WorldUtil.getDirectionBySidesInOrder`, `:221-239`: 0 up, 1 down, 2 north,
/// 3 east, 4 south, and anything else west). The placer places the fed block at
/// `boundPosition.relative(side)` (`WorldUtil.useItemAtSide`, `:174`).
#[must_use]
pub fn phantom_worker_side_offset(side: u32) -> [i32; 3] {
    match side {
        0 => [0, 1, 0],
        1 => [0, -1, 0],
        2 => [0, 0, -1],
        3 => [1, 0, 0],
        4 => [0, 0, 1],
        _ => [-1, 0, 0],
    }
}

/// The Phantom Placer's and Phantom Breaker's shared saved state
/// (`TileEntityPhantomPlacer.java` at `cd9d9c63`: nine slots, one tile class with
/// `isBreaker` as the variant bit, `boundPosition`, a 30-tick `currentTime` cycle
/// that fires `doWork` on the bound cell while in range and unpowered, and the
/// redstone toggle both share (`isRedstoneToggle() = true`) — pulse mode fires
/// once per rising edge instead). The placer's `side` chooses the cell beside the
/// bound one its block lands in; the GUI button cycles it upstream, and the
/// default (0, up) is what this port keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhantomWorker {
    /// `isBreaker`: the breaker variant (`TileEntityPhantomBreaker` sets it).
    pub breaker: bool,
    /// `boundPosition`: the target cell the Phantom Connector passed to the tile.
    pub bound: Option<[i32; 3]>,
    /// `currentTime`: ticks until the next free-running firing.
    pub cycle: u32,
    /// `isPulseMode`: one firing per rising edge instead of the free-running cycle.
    pub pulse: bool,
    /// The level the previous tick read, so a rising edge can be told from a level.
    pub signal: Signal,
    /// `side`: the placer's placement side index (0 up by default).
    pub side: u32,
}

impl Default for PhantomWorker {
    fn default() -> Self {
        Self {
            breaker: false,
            bound: None,
            cycle: 0,
            pulse: false,
            signal: Signal::Off,
            side: 0,
        }
    }
}

impl PhantomWorker {
    /// The empty phantom breaker (`TileEntityPhantomBreaker`).
    #[must_use]
    pub fn breaker() -> Self {
        Self {
            breaker: true,
            ..Self::default()
        }
    }

    /// The empty phantom placer (`TileEntityPhantomPlacer`).
    #[must_use]
    pub fn placer() -> Self {
        Self::default()
    }

    /// One server tick. Returns true when the tile fires now.
    ///
    /// Upstream `serverTick` (:118-128) runs the cycle only while the bound thing
    /// is in range and `!isRedstonePowered && !isPulseMode` (`currentTime` counts
    /// 30 down to the firing tick, then reloads); a pulse-mode tile fires from
    /// `activateOnPulse` on a rising edge only, and `doWork` itself re-checks the
    /// range, so an edge outside range is spent rather than banked.
    pub fn tick(&mut self, signal: Signal, live: bool) -> bool {
        let rose = signal == Signal::On && self.signal == Signal::Off;
        self.signal = signal;
        if self.pulse {
            return rose && live;
        }
        if !live || signal == Signal::On {
            return false;
        }
        if self.cycle > 0 {
            self.cycle -= 1;
            return self.cycle == 0;
        }
        self.cycle = PHANTOM_WORKER_CYCLE_TICKS;
        false
    }
}

/// Restore a phantom worker from saved fields: the cycle clamps to `0..=30` and
/// the side to the six orders (anything else reads the upstream default, up).
#[must_use]
pub fn restored_phantom_worker(
    breaker: bool,
    bound: Option<[i32; 3]>,
    cycle: i32,
    pulse: bool,
    side: i32,
) -> PhantomWorker {
    PhantomWorker {
        breaker,
        bound,
        cycle: (cycle.max(0) as u32).min(PHANTOM_WORKER_CYCLE_TICKS),
        pulse,
        signal: Signal::Off,
        side: if (0..=5).contains(&side) {
            side as u32
        } else {
            0
        },
    }
}

/// Whether `drops` fit into the breaker's nine slots (`StackUtil.canAddAll` mapped onto
/// (item, count) pairs): same-item stacks merge up to `max_stack`, then empty slots take
/// whole stacks. A drop that fits nowhere refuses the whole break.
#[must_use]
pub fn breaker_can_add(
    slots: &[Option<(&str, u32)>],
    drops: &[(&str, u32)],
    max_stack: u32,
) -> bool {
    if max_stack == 0 {
        return drops.iter().all(|&(_, count)| count == 0);
    }
    // Room is simulated drop by drop: a same-item partial stack tops up first, then
    // empty slots take whole stacks (upstream's `StackUtil.canAddAll` over its handler).
    let mut room_for: Vec<(Option<&str>, u32)> = slots
        .iter()
        .map(|slot| match slot {
            Some((item, count)) => (Some(*item), max_stack.saturating_sub(*count)),
            None => (None, max_stack),
        })
        .collect();
    for &(item, count) in drops {
        let mut remaining = count;
        for (_held, room) in room_for.iter_mut().filter(|(held, _)| *held == Some(item)) {
            let moved = (*room).min(remaining);
            *room -= moved;
            remaining -= moved;
            if remaining == 0 {
                break;
            }
        }
        for (held, room) in room_for.iter_mut().filter(|(held, _)| held.is_none()) {
            if remaining == 0 {
                break;
            }
            let moved = (*room).min(remaining);
            if moved == 0 {
                continue;
            }
            *held = Some(item);
            *room -= moved;
            remaining -= moved;
        }
        if remaining > 0 {
            return false;
        }
    }
    true
}

/// The vanilla inventory-fill comparator signal over any slot count
/// (`ItemHandlerHelper.calcRedstoneFromInventory`, upstream's
/// `TileEntityInventoryBase.getComparatorStrength`): the average fill fraction scaled
/// to 14, plus one, clamped to 15; an empty inventory reads 0.
#[must_use]
pub fn inventory_fill_signal(counts: &[u32], max_stack: u32) -> i32 {
    if counts.is_empty() || max_stack == 0 {
        return 0;
    }
    let fill: f32 = counts
        .iter()
        .map(|&count| count.min(max_stack) as f32 / max_stack as f32)
        .sum();
    if fill <= 0.0 {
        return 0;
    }
    ((fill / counts.len() as f32 * 14.0) as i32 + 1).clamp(0, 15)
}

/// The Long-Range Breaker's range (`TileEntityLongRangeBreaker.RANGE`, `cd9d9c63`): cells
/// 1..=8 in front of the machine. The booklet names the same span ("up to <range> blocks").
pub const LONG_RANGE_BLOCKS: usize = 8;
/// FE one block broken costs (`ENERGY_USE = 5`, charged per block actually broken).
pub const LONG_RANGE_ENERGY_USE: i32 = 5;
/// The firing gate upstream checks before the walk starts (`storage >= ENERGY_USE * RANGE`):
/// below 40 FE the machine fires nothing at all, however many blocks it could afford.
pub const LONG_RANGE_FIRE_ENERGY: i32 = LONG_RANGE_ENERGY_USE * LONG_RANGE_BLOCKS as i32;
/// Its buffer (`CustomEnergyStorage(10000, 20, 0)`): 10,000 FE, 20 a call in, nothing out.
pub const LONG_RANGE_CAPACITY: i32 = 10_000;
/// Its per-call insert limit (the same storage's `maxReceive`).
pub const LONG_RANGE_MAX_INSERT: i32 = 20;

/// One cell of the range walk, as the glue surveyed it (`TileEntityLongRangeBreaker.doWork`):
/// empty (air/fluid-empty), standing (unbreakable, a liquid, or a refused harvest), or
/// breakable carrying the drops its tool preview rolled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LongRangeCell<'a> {
    /// Nothing there to break; the walk steps over it and charges nothing.
    Empty,
    /// A block the walk leaves standing (destroy speed -1, a liquid, no harvest).
    Standing,
    /// A breakable block dropping these (item, count) pairs when it fits the slots.
    Drops(&'a [(&'a str, u32)]),
}

/// The walk's verdict: the cell indices (0-based from the machine) to break, in order, and
/// the FE they cost — exactly `LONG_RANGE_ENERGY_USE` per broken block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LongRangeWalk {
    pub broken: Vec<usize>,
    pub spent: i32,
}

/// The Long-Range Breaker's `doWork` walk as a pure rule (`TileEntityLongRangeBreaker.java:96-121`
/// at `cd9d9c63`): the firing needs `LONG_RANGE_FIRE_ENERGY` stored before anything moves;
/// then cells 1..=8 are visited in order, empty and standing cells are stepped over with no
/// charge, and a breakable cell breaks only while the slots (including this firing's earlier
/// drops) hold its drops, charging `LONG_RANGE_ENERGY_USE` for that block alone.
#[must_use]
pub fn long_range_walk(
    energy: i32,
    slots: &[Option<(&str, u32)>],
    cells: &[LongRangeCell<'_>],
    max_stack: u32,
) -> LongRangeWalk {
    if energy < LONG_RANGE_FIRE_ENERGY || max_stack == 0 {
        return LongRangeWalk::default();
    }
    // The simulated slots evolve as this firing's drops land, so a later cell is judged
    // against the room earlier cells left (upstream's canAddAll over the live inventory).
    let mut room: Vec<Option<(&str, u32)>> = slots.to_vec();
    let mut walk = LongRangeWalk::default();
    for (index, cell) in cells.iter().take(LONG_RANGE_BLOCKS).enumerate() {
        let LongRangeCell::Drops(drops) = cell else {
            continue;
        };
        if !breaker_can_add(&room, drops, max_stack) {
            continue;
        }
        for &(item, count) in *drops {
            let mut remaining = count;
            // Merge into same-item stacks first, then spend empty slots (canAddAll's order).
            for held in room.iter_mut() {
                if remaining == 0 {
                    break;
                }
                if let Some((held_item, held_count)) = held
                    && *held_item == item
                {
                    let moved = max_stack.saturating_sub(*held_count).min(remaining);
                    *held_count += moved;
                    remaining -= moved;
                }
            }
            for held in room.iter_mut() {
                if remaining == 0 {
                    break;
                }
                if held.is_none() {
                    let moved = max_stack.min(remaining);
                    *held = Some((item, moved));
                    remaining -= moved;
                }
            }
            debug_assert_eq!(remaining, 0, "can_add just proved the room for {item}");
        }
        walk.broken.push(index);
        walk.spent += LONG_RANGE_ENERGY_USE;
    }
    walk
}

/// The Long-Range Breaker's restored buffer: clamped into `0..=LONG_RANGE_CAPACITY`.
#[must_use]
pub fn restored_long_range_energy(energy: i32) -> i32 {
    clamp_energy(energy, LONG_RANGE_CAPACITY)
}

/// The Vertical Digger's buffer (`CustomEnergyStorage(200000, 2000, 0)`,
/// `TileEntityVerticalDigger.java:52` at `cd9d9c63`).
pub const VERTICAL_DIGGER_CAPACITY: i32 = 200_000;
/// Its per-call insert limit (the same storage's `maxReceive`).
pub const VERTICAL_DIGGER_MAX_INSERT: i32 = 2_000;
/// FE one block broken costs (`ENERGY_USE_PER_BLOCK = 650`, `:50`); ore-only mode
/// triples it (`ENERGY_USE_PER_BLOCK * 3`, `:138-140`).
pub const VERTICAL_DIGGER_ENERGY_USE: i32 = 650;
/// How often the walk mines (`serverTick`'s `ticksElapsed % 5 == 0` gate, `:102`).
pub const VERTICAL_DIGGER_INTERVAL: i64 = 5;
/// The walk's default half-width (`DEFAULT_RANGE = 2`, `:51`): a 5x5 shaft.
pub const VERTICAL_DIGGER_RANGE: i32 = 2;
/// The widest half-width: three Phantom Boosters above double the range three times
/// (`TileEntityPhantomface.upgradeRange`), 2 -> 16.
pub const VERTICAL_DIGGER_MAX_RANGE: i32 = 16;
/// The cursor value of a digger that has not started its walk in this port's saved
/// compound (upstream's `onLoad` sentinel is `checkY = minBuildHeight - 1`).
pub const VERTICAL_DIGGER_NOT_STARTED: i32 = i32::MIN;

/// The digger's range with the three cells above it surveyed (`upgradeRange`,
/// `TileEntityPhantomface.java:43-55` at `cd9d9c63`): each consecutive Phantom
/// Booster directly above doubles the range, and the first non-booster stops the
/// count. At most three cells are looked at.
#[must_use]
pub fn digger_range(above_is_booster: &[bool]) -> i32 {
    let mut range = VERTICAL_DIGGER_RANGE;
    for booster in above_is_booster.iter().take(3) {
        if !booster {
            break;
        }
        range *= 2;
    }
    range
}

/// FE one mined block costs in the current mode (`mine()`, `:138-141`): 650 FE, or
/// 1,950 FE while ore-only mode is on.
#[must_use]
pub fn digger_energy_use(only_ores: bool) -> i32 {
    if only_ores {
        VERTICAL_DIGGER_ENERGY_USE * 3
    } else {
        VERTICAL_DIGGER_ENERGY_USE
    }
}

/// The Vertical Digger's walk cursor (`checkX/checkY/checkZ`, `:54-56`) and its
/// ore-only flag (`onlyMineOres`, `:53`). Upstream keeps the cursor sync-only (it is
/// not in the block save, so a reloaded digger restarts at the top layer); this port
/// saves it in the block entity compound (recorded deviation in notes.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerticalDigger {
    /// `checkX`: the current cell's x offset from the machine.
    pub check_x: i32,
    /// `checkY`: the current layer's absolute y.
    pub check_y: i32,
    /// `checkZ`: the current cell's z offset from the machine.
    pub check_z: i32,
    /// `onlyMineOres`: ore-only mode (the GUI button this port cannot show).
    pub only_ores: bool,
}

impl Default for VerticalDigger {
    fn default() -> Self {
        Self {
            check_x: 0,
            check_y: VERTICAL_DIGGER_NOT_STARTED,
            check_z: 0,
            only_ores: false,
        }
    }
}

impl VerticalDigger {
    /// Start (or restart) the walk at the top layer's first cell (upstream's
    /// `checkY < minHeight` reset, `:106-110`): the layer directly under the machine,
    /// at the (-range, -range) corner.
    pub fn ensure_started(&mut self, pos_y: i32, min_y: i32, range: i32) {
        if self.check_y < min_y {
            self.check_y = pos_y - 1;
            self.check_x = -range;
            self.check_z = -range;
        }
    }

    /// The walk is done: the cursor reached the bottom layer (`checkY` walks down to
    /// `minHeight` and the outer `checkY != minHeight` gate then idles, `:104,120`).
    #[must_use]
    pub fn finished(&self, min_y: i32) -> bool {
        self.check_y == min_y
    }

    /// Move to the next cell (`:114-122`): x first, wrapping to the next z row, and
    /// after the last z row down one layer.
    pub fn advance(&mut self, range: i32) {
        self.check_x += 1;
        if self.check_x > range {
            self.check_x = -range;
            self.check_z += 1;
            if self.check_z > range {
                self.check_z = -range;
                self.check_y -= 1;
            }
        }
    }
}

/// One cell of the digger's walk, as the glue surveyed it (`TileEntityVerticalDigger.mine`):
/// empty (air), standing (unbreakable, a liquid, not minable in this mode, or a refused
/// harvest), or breakable carrying the drops its tool preview rolled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DiggerCell<'a> {
    /// Nothing there to mine; the walk steps over it and charges nothing.
    Empty,
    /// A block the walk leaves standing but moves past.
    Standing,
    /// A breakable, minable block dropping these (item, count) pairs when they fit.
    Drops(&'a [(&'a str, u32)]),
}

/// The verdict of one `mine()` call: whether a block broke (and its FE was spent),
/// and whether the cursor moves to the next cell. Upstream's `mine()` returns false
/// only when the buffer cannot pay, or a minable cell's drops fit nowhere — the walk
/// then stalls on that cell (`:141,164,169-172`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiggerStep {
    /// A block was removed and `spent` FE were charged for it.
    pub broke: bool,
    /// FE charged this call (one block at the mode's cost, or nothing).
    pub spent: i32,
    /// The cursor moves to the next cell.
    pub advanced: bool,
}

/// One `mine()` call as a pure rule (`TileEntityVerticalDigger.java:137-172` at
/// `cd9d9c63`): without the mode's FE in the buffer nothing moves; an empty or
/// standing cell is stepped over free; a minable cell breaks only while the slots
/// hold its drops, charging the mode's cost for that block alone.
#[must_use]
pub fn digger_mine(
    energy: i32,
    only_ores: bool,
    slots: &[Option<(&str, u32)>],
    cell: DiggerCell<'_>,
    max_stack: u32,
) -> DiggerStep {
    let cost = digger_energy_use(only_ores);
    if energy < cost || max_stack == 0 {
        return DiggerStep::default();
    }
    match cell {
        DiggerCell::Empty | DiggerCell::Standing => DiggerStep {
            broke: false,
            spent: 0,
            advanced: true,
        },
        DiggerCell::Drops(drops) => {
            if !breaker_can_add(slots, drops, max_stack) {
                return DiggerStep::default();
            }
            DiggerStep {
                broke: true,
                spent: cost,
                advanced: true,
            }
        }
    }
}

/// The Vertical Digger's restored cursor: x/z clamped into the widest walk
/// (`-16..=16`), y and the ore flag kept (an edited item must not teleport the walk).
#[must_use]
pub fn restored_vertical_digger(
    check_x: i32,
    check_y: i32,
    check_z: i32,
    only_ores: bool,
) -> VerticalDigger {
    VerticalDigger {
        check_x: check_x.clamp(-VERTICAL_DIGGER_MAX_RANGE, VERTICAL_DIGGER_MAX_RANGE),
        check_y,
        check_z: check_z.clamp(-VERTICAL_DIGGER_MAX_RANGE, VERTICAL_DIGGER_MAX_RANGE),
        only_ores,
    }
}

/// The Lava Factory Controller's buffer (`CustomEnergyStorage(300000, 2000, 0)`,
/// `TileEntityLavaFactoryController.java:32` at `cd9d9c63`).
pub const LAVA_FACTORY_CAPACITY: i32 = 300_000;
/// Its per-call insert limit (the same storage's `maxReceive`).
pub const LAVA_FACTORY_MAX_INSERT: i32 = 2_000;
/// FE one lava block costs (`ENERGY_USE`, `:31`).
pub const LAVA_FACTORY_ENERGY_USE: i32 = 150_000;
/// Ticks of complete-shape work before one lava block is made (`:71`).
pub const LAVA_FACTORY_WORK_TICKS: u32 = 200;

/// What sits in the cell above the controller (`isMultiblock`'s two branches, `:91-99`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactoryAbove {
    /// `level.isEmptyBlock(pos)`: air.
    Air,
    /// A lava block already stands there.
    Lava,
    /// Anything else (a solid block, water, ...).
    Other,
}

/// `TileEntityLavaFactoryController.isMultiblock` (`:86-102`): the four casings above the
/// controller's diagonals (`(±1,+1,0)`, `(0,+1,±1)`) plus the cell state above it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactoryShape {
    /// A casing is missing, or the cell above is neither air nor lava.
    Incomplete,
    /// Complete, and lava already occupies the cell above: no new lava is made.
    HasLava,
    /// Complete, and the cell above is empty: the factory can work.
    HasAir,
}

/// The shape verdict from the casing scan and the cell above.
#[must_use]
pub fn factory_shape(casings_complete: bool, above: FactoryAbove) -> FactoryShape {
    if !casings_complete {
        return FactoryShape::Incomplete;
    }
    match above {
        FactoryAbove::Air => FactoryShape::HasAir,
        FactoryAbove::Lava => FactoryShape::HasLava,
        FactoryAbove::Other => FactoryShape::Incomplete,
    }
}

/// The Lava Factory Controller's saved state: its FE buffer and the work counter
/// (`currentWorkTime`, `:34`). It has no tank and no redstone mode upstream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LavaFactory {
    /// The buffer's FE (`CustomEnergyStorage(300000, 2000, 0)`).
    pub energy: i32,
    /// `currentWorkTime`: qualifying ticks banked toward the next lava block.
    pub work: u32,
}

impl LavaFactory {
    /// One server tick (`serverTick`, `:69-78`): while the buffer holds `ENERGY_USE` and the
    /// shape is `HasAir` the counter climbs and the 200th tick spends the FE and makes the
    /// lava (true); anything else zeroes the counter. Returns true when lava was made.
    pub fn tick(&mut self, shape: FactoryShape) -> bool {
        if self.energy >= LAVA_FACTORY_ENERGY_USE && shape == FactoryShape::HasAir {
            self.work += 1;
            if self.work >= LAVA_FACTORY_WORK_TICKS {
                self.work = 0;
                self.energy -= LAVA_FACTORY_ENERGY_USE;
                return true;
            }
        } else {
            self.work = 0;
        }
        false
    }
}

/// Clamp a Lava Factory restored from its item: the buffer into capacity and the work counter
/// below the firing tick (a restored 200 must not fire at once).
#[must_use]
pub fn restored_lava_factory(energy: i32, work: i32) -> LavaFactory {
    LavaFactory {
        energy: clamp_energy(energy, LAVA_FACTORY_CAPACITY),
        work: (work.max(0) as u32).min(LAVA_FACTORY_WORK_TICKS - 1),
    }
}

/// Experience points one `solidified_experience` item holds
/// (`ItemSolidifiedExperience.SOLID_XP_AMOUNT`, `:26`).
pub const SOLID_XP_AMOUNT: i32 = 8;
/// Half-width of the solidifier's orb-absorption box (`serverTick`'s `range = 5`, `:158`):
/// the AABB runs from `pos - 5` to `pos + 1 + 5` on every axis.
pub const XP_SOLIDIFIER_RANGE: i32 = 5;

/// The XP Solidifier's saved state (`TileEntityXPSolidifier` at `cd9d9c63`): `amount` whole
/// solidified items banked but not yet stacked into slot 0, and `points` (`singlePointAmount`)
/// the sub-item remainder absorbed from orbs. No FE storage upstream (the tile extends
/// `TileEntityInventoryBase` and declares none).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XpSolidifier {
    /// Whole solidified items banked (`amount`, `:50`).
    pub amount: i32,
    /// Absorbed points below one item (`singlePointAmount`, `:52`).
    pub points: i32,
}

impl XpSolidifier {
    /// Move banked items into slot 0, the output (`serverTick:141-155`): an empty slot takes
    /// up to a full stack, a solidified stack grows toward 64. Returns the items moved. A
    /// foreign stack in slot 0 is left untouched: upstream grows any stack there, which would
    /// mint solidified count onto another item (recorded in notes.md as a fixed defect).
    pub fn bank_to_output(&mut self, slot0: Option<(bool, u32)>) -> u32 {
        let room = match slot0 {
            None => 64,
            Some((true, count)) => 64u32.saturating_sub(count),
            Some((false, _)) => 0,
        };
        let moved = (self.amount.max(0) as u32).min(room);
        self.amount -= moved as i32;
        moved
    }

    /// Absorb one experience orb's value (`serverTick:163-170`): points bank until they cover
    /// whole items, which join `amount`; the sub-item remainder is reset, not carried.
    pub fn absorb(&mut self, value: i32) {
        self.points = self.points.saturating_add(value.max(0));
        if self.points >= SOLID_XP_AMOUNT {
            self.amount = self.amount.saturating_add(self.points / SOLID_XP_AMOUNT);
            self.points = 0;
        }
    }

    /// Absorb every orb in the box this tick. A redstone-powered solidifier absorbs none
    /// (`if (!tile.isRedstonePowered)`, `:157`). Returns how many orbs were absorbed.
    pub fn absorb_orbs(&mut self, powered: bool, values: &[i32]) -> u32 {
        if powered {
            return 0;
        }
        for &value in values {
            self.absorb(value);
        }
        values.len() as u32
    }

    /// Melt solidified items from slot 1 back into the bank (`serverTick:176-184`): consumes
    /// as many as the bank's headroom takes. Returns how many items melted.
    pub fn melt(&mut self, in_count: u32) -> u32 {
        // Upstream's `remainingSpace = clamp(MAX - amount, 0, count)`, melting only when the
        // whole remainder fits (`count >= remainingSpace`) and it is not zero (`:178-183`).
        let remaining =
            (i64::from(i32::MAX) - i64::from(self.amount)).clamp(0, i64::from(in_count));
        if remaining == 0 || i64::from(in_count) < remaining {
            return 0;
        }
        self.amount = self.amount.saturating_add(remaining as i32);
        remaining as u32
    }
}

/// Clamp an XP Solidifier restored from its item: both counters are whole counts, so a
/// negative edited value reads as zero (upstream's `setChanged` guard would swing a negative
/// bank to `Integer.MAX_VALUE`; a restored item must not mint items).
#[must_use]
pub fn restored_xp_solidifier(amount: i32, points: i32) -> XpSolidifier {
    XpSolidifier {
        amount: amount.max(0),
        points: points.max(0),
    }
}

/// Half-width of the Ranged Collector's collection box (`TileEntityRangedCollector.RANGE`,
/// `:42`): the AABB runs from `pos - 6` to `pos + 6` on every axis (`activateOnPulse:70`).
pub const RANGED_COLLECTOR_RANGE: i32 = 6;
/// The collector's filter slots (`FilterSettings(12, ...)`, `TileEntityRangedCollector:43`).
pub const RANGED_COLLECTOR_FILTER_SLOTS: usize = 12;

/// The Ranged Collector's saved state (`TileEntityRangedCollector` at `cd9d9c63`): the shared
/// redstone toggle (`isPulseMode`, `isRedstoneToggle() == true`) and the signal its last tick
/// saw, plus its filter (`FilterSettings(12, true, false, false, false)` — twelve slots, a
/// whitelist by default, no mod/damage/NBT matching). No FE storage upstream (the tile extends
/// `TileEntityInventoryBase` and declares none), so collecting costs nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangedCollector {
    /// `isPulseMode`: one collection sweep per rising edge instead of one per tick.
    pub pulse: bool,
    /// The level the previous tick read, so a rising edge can be told from a level.
    pub signal: Signal,
    /// `filter.isWhitelist`: collect listed items (true) or everything but them (false).
    pub whitelist: bool,
    /// The filter slots' item ids (up to [`RANGED_COLLECTOR_FILTER_SLOTS`]).
    pub filter: Vec<String>,
}

impl Default for RangedCollector {
    fn default() -> Self {
        Self {
            pulse: false,
            signal: Signal::Off,
            whitelist: true,
            filter: Vec::new(),
        }
    }
}

impl RangedCollector {
    /// One server tick. Returns true when the collector sweeps now.
    ///
    /// Upstream `serverTick` has no cycle counter: while unpowered and not in pulse mode it
    /// calls `activateOnPulse` every tick (`TileEntityRangedCollector:99-101`); a pulse-mode
    /// collector sweeps from `activateOnPulse` on a rising edge only
    /// (`BlockContainerBase.updateRedstoneState`).
    pub fn tick(&mut self, signal: Signal) -> bool {
        let rose = signal == Signal::On && self.signal == Signal::Off;
        self.signal = signal;
        if self.pulse {
            return rose;
        }
        signal == Signal::Off
    }

    /// Whether the filter accepts an item with this id (`FilterSettings.check:196-207` at the
    /// default flags, which match on the item alone): upstream's `needsCheck` is true when the
    /// filter holds anything or the mode is a whitelist, and a match answers the whitelist
    /// flag while no match answers its negation — a fresh collector (whitelist, empty filter)
    /// accepts nothing, an empty blacklist accepts everything.
    #[must_use]
    pub fn accepts(&self, item: &str) -> bool {
        self.filter.iter().any(|listed| listed == item) == self.whitelist
    }

    /// Set the filter to whitelist exactly this one item (the harness command's stand-in for
    /// the filter screen, `blocked(no-single-player-mod-screen)`).
    pub fn set_filter_item(&mut self, item: &str) {
        self.whitelist = true;
        self.filter.clear();
        if !item.is_empty() {
            self.filter.push(item.to_owned());
        }
    }
}

/// The collector's sweep box at `pos`: upstream's `AABB(pos - RANGE, pos + RANGE)` on every
/// axis (`activateOnPulse:70`) — note the max is `pos + 6`, not `pos + 1 + 6`.
#[must_use]
pub fn ranged_collector_box(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    let range = f64::from(RANGED_COLLECTOR_RANGE);
    (
        [
            f64::from(pos[0]) - range,
            f64::from(pos[1]) - range,
            f64::from(pos[2]) - range,
        ],
        [
            f64::from(pos[0]) + range,
            f64::from(pos[1]) + range,
            f64::from(pos[2]) + range,
        ],
    )
}

/// Whether an item entity carries no pickup delay (`!item.hasPickUpDelay()`,
/// `activateOnPulse:73`): vanilla's predicate is a signed delay of zero or less, so an
/// unreadable delay never collects.
#[must_use]
pub fn collector_delay_clear(delay: Option<i32>) -> bool {
    matches!(delay, Some(delay) if delay <= 0)
}

/// Clamp a Ranged Collector restored from its item: the filter keeps its first twelve
/// non-empty entries (upstream's twelve filter slots); the mode flags pass through.
#[must_use]
pub fn restored_ranged_collector(
    pulse: bool,
    whitelist: bool,
    filter: Vec<String>,
) -> RangedCollector {
    RangedCollector {
        pulse,
        signal: Signal::Off,
        whitelist,
        filter: filter
            .into_iter()
            .filter(|item| !item.is_empty())
            .take(RANGED_COLLECTOR_FILTER_SLOTS)
            .collect(),
    }
}

/// One use of Solidified Experience (`ItemSolidifiedExperience.use`, `:33-58`): a plain use
/// spends one item for `SOLID_XP_AMOUNT` points, a sneak use spends the whole stack for that
/// many times its count; a creative player's stack is never spent. Upstream's default config
/// (`solidXPOrbs`, false) grants the points directly instead of spawning an orb.
///
/// Returns `(points granted, items consumed)`.
#[must_use]
pub fn solidified_use(count: u32, sneaking: bool, creative: bool) -> (i32, u32) {
    if count == 0 {
        return (0, 0);
    }
    let (points, consumed) = if sneaking {
        (SOLID_XP_AMOUNT.saturating_mul(count as i32), count)
    } else {
        (SOLID_XP_AMOUNT, 1)
    };
    (points, if creative { 0 } else { consumed })
}

/// The comparator strength of a two-slot inventory
/// (`TileEntityInventoryBase.getComparatorStrength` → `calcRedstoneFromInventory`): each
/// slot's fill fraction summed, scaled over the slot count, plus one when anything is there.
#[must_use]
pub fn inventory_signal(counts: [u32; 2], max_stack: u32) -> i32 {
    if max_stack == 0 {
        return 0;
    }
    let fill: f32 = counts
        .iter()
        .map(|&count| count.min(max_stack) as f32 / max_stack as f32)
        .sum();
    if fill <= 0.0 {
        return 0;
    }
    ((fill / counts.len() as f32 * 14.0) as i32 + 1).clamp(0, 15)
}

/// The bonus result for a `[0.0, 1.0)` roll: upstream's `roll <= chance`.
#[must_use]
pub fn bonus_for(recipe: &CrushingRecipe, roll: f32) -> Option<&CrushResult> {
    recipe.bonus().filter(|result| roll <= result.chance)
}

/// A 1.21.1 ingredient (`{"item": ...}` / `{"tag": ...}` / a list) as the
/// pin's `recipe_ingredient` names it (`"id"` / `"#tag"` / a list).
#[must_use]
pub fn ingredient_json(value: &Json) -> Json {
    match value {
        Json::Object(_) => {
            if let Some(item) = value.get("item").and_then(Json::as_str) {
                Json::String(item.to_owned())
            } else if let Some(tag) = value.get("tag").and_then(Json::as_str) {
                Json::String(format!("#{tag}"))
            } else {
                value.clone()
            }
        }
        Json::Array(entries) => Json::Array(entries.iter().map(ingredient_json).collect()),
        _ => value.clone(),
    }
}

/// A fuel item's burn time, from the engine's item table (upstream
/// `getBurnTime(RecipeType.SMELTING)`); 0 is "not a fuel".
#[must_use]
pub fn is_fuel(burn_time: u32) -> bool {
    burn_time > 0
}

// ---------------------------------------------------------------------------
// Where the Black Quartz Ore generates (upstream's `add_black_quartz` biome modifier)
// ---------------------------------------------------------------------------

/// Vanilla's generation steps (`GenerationStep.Decoration`), by name, in order. The SDK
/// refuses a modifier whose step is not one of these.
pub const VANILLA_GENERATION_STEPS: [&str; 11] = [
    "raw_generation",
    "lakes",
    "local_modifications",
    "underground_structures",
    "surface_structures",
    "strongholds",
    "underground_ores",
    "underground_decoration",
    "fluid_springs",
    "vegetal_decoration",
    "top_layer_modification",
];

/// A biome modifier as this port declares it, in the platform's vocabulary: which placed
/// feature is added, to which generation step, on which biomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OreGeneration {
    /// The modifier's own id in the mod's namespace.
    pub id: &'static str,
    /// Biome ids or `#tags`.
    pub biomes: &'static [&'static str],
    /// The placed feature to add.
    pub feature: &'static str,
    /// The generation step to append it to.
    pub step: &'static str,
}

/// Upstream 1.3.26's `add_black_quartz` (`ActuallyBiomeModifiers.ADD_BLACK_QUARTZ_ORE_MODIFIER`):
/// `#minecraft:is_overworld`, `underground_ores`, the `actuallyadditions:ore_black_quartz`
/// placed feature. Upstream puts it behind its own `bool_config_feature_modifier` type and the
/// `generateQuartz` flag; the pin reads neither, so the port declares the same addition with
/// the platform's `add_features` operation and the ore always generates (recorded deviation).
#[must_use]
pub fn black_quartz_ore_generation() -> OreGeneration {
    OreGeneration {
        id: "add_black_quartz",
        biomes: &["#minecraft:is_overworld"],
        feature: "actuallyadditions:ore_black_quartz",
        step: "underground_ores",
    }
}

/// Whether `id` is `namespace:path` with both halves non-empty, as NeoForge ids are. The SDK
/// refuses a modifier naming `mymod` or `:thing`, so the declaration is checked here instead.
#[must_use]
pub fn is_namespaced(id: &str) -> bool {
    match id.split_once(':') {
        Some((namespace, path)) => !namespace.is_empty() && !path.is_empty(),
        None => false,
    }
}

// ---------------------------------------------------------------------------
// The state a broken machine carries on its item (upstream's `actuallyadditions:energy`)
// ---------------------------------------------------------------------------

/// What a generator comes back with when its item is placed again. A broken machine's item
/// carries the block entity's saved compound and vanilla applies it whole, so a stale or edited
/// item can name any int: this clamps it into the buffer and the burn the machine declares.
#[must_use]
pub fn restored_generator(energy: i32, burn: i32, burn_max: i32) -> Generator {
    let burn_max = burn_max.max(0) as u32;
    Generator {
        energy: clamp_energy(energy, GENERATOR_CAPACITY),
        burn: (burn.max(0) as u32).min(burn_max),
        burn_max,
    }
}

/// What a crusher comes back with: its buffer clamped, and its progress never at or past the
/// tick that would finish the operation (`Crusher::tick` resets progress at `CRUSHER_TICKS`).
#[must_use]
pub fn restored_crusher(energy: i32, progress: i32) -> Crusher {
    Crusher {
        energy: clamp_energy(energy, CRUSHER_CAPACITY),
        progress: (progress.max(0) as u32).min(CRUSHER_TICKS - 1),
    }
}

// ---------------------------------------------------------------------------
// The Atomic Reconstructor and its laser conversion (upstream
// `TileEntityAtomicReconstructor`, `MethodHandler.invokeReconstructor` /
// `invokeConversionLens`, `LensConversion`, `LaserRecipe`)
// ---------------------------------------------------------------------------

/// Upstream `CommonConfig.Machines.RECONSTRUCTOR_POWER`'s default: the CF buffer.
pub const RECONSTRUCTOR_CAPACITY: i32 = 300_000;
/// `Mth.ceil(power * 0.016666F)` — the most one insert call moves.
pub const RECONSTRUCTOR_MAX_INSERT: i32 = 5_000;
/// Upstream `TileEntityAtomicReconstructor.ENERGY_USE`: one shot's gate, paid before the
/// beam walks and on top of the converting recipe's own energy.
pub const RECONSTRUCTOR_ENERGY_USE: i32 = 1_000;
/// The `currentTime` reset: a shot is attempted about once every hundred ticks.
pub const RECONSTRUCTOR_TICKS: u32 = 100;
/// `LensConversion.getDistance()`: the default conversion lens reaches ten blocks.
pub const RECONSTRUCTOR_LENS_DISTANCE: i32 = 10;
/// `invokeConversionLens`'s `range`: a shot converts the 3x3 plane it hits.
pub const RECONSTRUCTOR_CONVERSION_RANGE: i32 = 1;
/// Upstream's comparator: `clamp(energy / 20000, 0, 15)`, not the buffer's fifteenths.
pub const RECONSTRUCTOR_COMPARATOR_STEP: i32 = 20_000;

/// One of the six block directions, in upstream's `Direction` vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Facing {
    /// The state property's value (`facing=east`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Facing::Down => "down",
            Facing::Up => "up",
            Facing::North => "north",
            Facing::South => "south",
            Facing::West => "west",
            Facing::East => "east",
        }
    }

    /// The facing a state property names, `None` for anything else.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "down" => Some(Facing::Down),
            "up" => Some(Facing::Up),
            "north" => Some(Facing::North),
            "south" => Some(Facing::South),
            "west" => Some(Facing::West),
            "east" => Some(Facing::East),
            _ => None,
        }
    }

    /// `Direction.getOpposite`.
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Facing::Down => Facing::Up,
            Facing::Up => Facing::Down,
            Facing::North => Facing::South,
            Facing::South => Facing::North,
            Facing::West => Facing::East,
            Facing::East => Facing::West,
        }
    }

    /// `BlockPos.relative`'s offset: north is -z, east +x, up +y.
    #[must_use]
    pub fn offset(self) -> [i32; 3] {
        match self {
            Facing::Down => [0, -1, 0],
            Facing::Up => [0, 1, 0],
            Facing::North => [0, 0, -1],
            Facing::South => [0, 0, 1],
            Facing::West => [-1, 0, 0],
            Facing::East => [1, 0, 0],
        }
    }

    /// The axis it lies on: 0 = x, 1 = y, 2 = z.
    #[must_use]
    pub fn axis(self) -> usize {
        match self {
            Facing::Down | Facing::Up => 1,
            Facing::North | Facing::South => 2,
            Facing::West | Facing::East => 0,
        }
    }
}

/// The blocks one shot converts around the block the beam hit: a 3x3 plane across the beam
/// (`invokeConversionLens`'s `range 1`, zero on the facing axis), in upstream's
/// `reachX` → `reachZ` → `reachY` order, the hit block at its centre.
#[must_use]
pub fn conversion_plane(hit: [i32; 3], facing: Facing) -> Vec<[i32; 3]> {
    let reach = |axis: usize| {
        if axis == facing.axis() {
            0
        } else {
            RECONSTRUCTOR_CONVERSION_RANGE
        }
    };
    let (range_x, range_y, range_z) = (reach(0), reach(1), reach(2));
    let mut plane = Vec::with_capacity(9);
    for dx in -range_x..=range_x {
        for dz in -range_z..=range_z {
            for dy in -range_y..=range_y {
                plane.push([hit[0] + dx, hit[1] + dy, hit[2] + dz]);
            }
        }
    }
    plane
}

/// Upstream `MethodHandler.invokeConversionLens`'s `aabb.inflate(0.02, 0.02, 0.02)`: the slack
/// the item box takes on every side.
const ITEM_BOX_INFLATE: f64 = 0.02;
/// Upstream's `aa_cnv` persistent-data flag, as a vanilla scoreboard tag (the pin has no entity
/// persistent-data surface; `Entity.getTags` is saved with the entity and readable in game). A
/// converted item carries it, so the beam never converts the same entity twice.
pub const CONVERTED_MARKER: &str = "aa_cnv";

/// The box a dropped item must be in to be converted by one beam step, from the machine's own
/// block to the block the beam hit plus one, inflated by 0.02 and carried one block further along
/// the facing (`new AABB(tile, hit + 1).inflate(0.02).expandTowards(dir)`).
///
/// Upstream passes the machine as the minimum and `hit + 1` as the maximum, which `AABB` does not
/// order: on a `north`, `west` or `down` beam that box is inverted and vanilla intersects nothing
/// with it, so those three facings convert no dropped item. This one is ordered and extends the
/// end away from the machine — upstream's own numbers for `east`/`south`/`up`, the mirrored,
/// working case for the other three (see `notes.md`, "Upstream defects fixed").
#[must_use]
pub fn item_scan_box(tile: [i32; 3], hit: [i32; 3], facing: Facing) -> ([f64; 3], [f64; 3]) {
    let mut min = [0.0; 3];
    let mut max = [0.0; 3];
    for axis in 0..3 {
        let machine = f64::from(tile[axis]);
        let hit_end = f64::from(hit[axis]) + 1.0;
        min[axis] = machine.min(hit_end) - ITEM_BOX_INFLATE;
        max[axis] = machine.max(hit_end) + ITEM_BOX_INFLATE;
    }
    // `expandTowards`: one more block on the beam's own side, i.e. the far end of the box.
    let step = facing.offset();
    for axis in 0..3 {
        if step[axis] > 0 {
            max[axis] += f64::from(step[axis]);
        } else if step[axis] < 0 {
            min[axis] += f64::from(step[axis]);
        }
    }
    (min, max)
}

/// How many items one beam step converts: `Math.min(tile.getEnergy() / recipe.getEnergy(),
/// stack.getCount())`, with `energy` the buffer left after the shot's gate. A recipe with no cost
/// converts the whole stack — upstream would divide by zero there, which is a defect, not a rule.
#[must_use]
pub fn items_possible(energy: i32, recipe_energy: i32, count: u32) -> u32 {
    let count = u64::from(count);
    let affordable = if recipe_energy <= 0 {
        count
    } else {
        u64::try_from(energy.max(0)).unwrap_or(0) / u64::try_from(recipe_energy).unwrap_or(u64::MAX)
    };
    u32::try_from(affordable.min(count)).unwrap_or(0)
}

/// Whether a scanned dropped stack may be converted: not empty, and not one the beam's own
/// conversion already marked (`!item.getPersistentData().getBoolean("aa_cnv")`).
#[must_use]
pub fn may_convert(tags: &[String], count: u32) -> bool {
    count > 0 && !tags.iter().any(|tag| tag == CONVERTED_MARKER)
}

/// `BlockAtomicReconstructor.getAnalogOutputSignal`: `clamp(energy / 20000, 0, 15)`.
#[must_use]
pub fn reconstructor_comparator(energy: i32) -> i32 {
    (energy.max(0) / RECONSTRUCTOR_COMPARATOR_STEP).clamp(0, 15)
}

/// The redstone level a machine sees this tick: `getBestNeighborSignal(pos) > 0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Signal {
    /// No neighbour drives the machine.
    #[default]
    Off,
    /// A neighbour drives the machine.
    On,
}

impl Signal {
    /// The level of a `has_neighbor_signal` answer.
    #[must_use]
    pub fn of(powered: bool) -> Self {
        if powered { Self::On } else { Self::Off }
    }
}

/// The Atomic Reconstructor's saved state: its CF buffer, the position in its cycle
/// (`TileEntityAtomicReconstructor`'s `Energy` and `CurrentTime`), upstream's `isPulseMode` and the
/// signal its last tick saw (`TileEntityBase`'s `isRedstonePowered`, which is what makes an edge an
/// edge).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reconstructor {
    pub energy: i32,
    pub cycle: u32,
    /// Upstream's `isPulseMode`: one shot per rising edge instead of a free-running cycle.
    pub pulse: bool,
    /// The level the previous tick read, so a rising edge can be told from a level.
    pub signal: Signal,
}

impl Reconstructor {
    /// The empty machine.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// One server tick. Returns true when the machine fires now.
    ///
    /// Upstream `TileEntityAtomicReconstructor.serverTick` runs the cycle only under
    /// `!isRedstonePowered && !isPulseMode`, so a powered machine freezes and a pulse-mode one
    /// never runs its cycle at all; `BlockContainerBase.updateRedstoneState` calls
    /// `activateOnPulse` on a rising edge while `respondsToPulses()`
    /// (`isRedstoneToggle() && isPulseMode`).
    pub fn tick(&mut self, signal: Signal) -> bool {
        let rose = signal == Signal::On && self.signal == Signal::Off;
        self.signal = signal;
        if self.pulse {
            return rose;
        }
        if signal == Signal::On {
            return false;
        }
        if self.cycle > 0 {
            self.cycle -= 1;
            return self.cycle == 0;
        }
        self.cycle = RECONSTRUCTOR_TICKS;
        false
    }

    /// The shot's gate: under 1000 CF nothing goes out; otherwise the gate is paid and the
    /// remaining buffer is the beam's budget (upstream extracts before walking it).
    pub fn fire(&mut self) -> Option<i32> {
        if self.energy < RECONSTRUCTOR_ENERGY_USE {
            return None;
        }
        self.energy -= RECONSTRUCTOR_ENERGY_USE;
        Some(self.energy)
    }

    /// Whether the buffer still covers one conversion's own energy.
    #[must_use]
    pub fn can_afford(&self, energy: i32) -> bool {
        self.energy >= energy
    }

    /// Pay one conversion's energy (`tile.extractEnergy(recipe.getEnergy())`).
    pub fn spend(&mut self, energy: i32) {
        self.energy = (self.energy - energy.max(0)).max(0);
    }
}

/// The lens `ILensItem`s this package carries: the jar's 5,000 CF laser ring
/// (`lens → lens_of_color → lens_of_detonation → lens_of_certain_death → lens`), the miner lens,
/// the killer lens and the disenchanting lens. Every carried item's `getLens()` is honoured by
/// [`LensEffect`]; `lens_of_certain_death` is plain `LensDeath` (350 CF), not `LensKiller`.
pub const LENS_ITEMS: [&str; 7] = [
    "actuallyadditions:lens",
    "actuallyadditions:lens_of_color",
    "actuallyadditions:lens_of_detonation",
    "actuallyadditions:lens_of_certain_death",
    LENS_OF_THE_MINER,
    LENS_OF_THE_KILLER,
    LENS_OF_DISENCHANTING,
];

/// Whether `item` is one of the mod's lens items (`instanceof ILensItem` upstream).
#[must_use]
pub fn is_lens(item: &str) -> bool {
    LENS_ITEMS.contains(&item)
}

/// Upstream `ILensItem`: a right click fills the reconstructor's empty lens slot only with one of
/// 1.3.26's lens items (`TileEntityAtomicReconstructor.getLens`); an occupied slot refuses a second
/// lens, and a non-lens is refused by an empty one.
#[must_use]
pub fn lens_slot_accepts(slot: Option<&str>, item: &str) -> bool {
    slot.is_none() && is_lens(item)
}

/// Upstream `CommonConfig.Machines.MINER_LENS_ENERGY`: the CF the miner lens spends per block it
/// swaps (`CommonConfig.java:56`, default 60,000, on top of the shot's 1,000 CF gate).
pub const MINING_LENS_ENERGY: i32 = 60_000;

/// `LensMining.getDistance` — the same ten blocks as the default conversion lens.
pub const MINING_LENS_DISTANCE: i32 = 10;

/// The behaviour lens whose `ItemLens.getLens()` is upstream's `LensMining` (`LensMining.java`).
/// Its crafting recipe names empowered crystals this package does not carry, so the in-game rig
/// gives the item; the item itself is in the jar and is an `ILensItem`, so the slot accepts it.
pub const LENS_OF_THE_MINER: &str = "actuallyadditions:lens_of_the_miner";

/// `LensDetonation.ENERGY_USE` (`LensDetonation.java:22`): the CF the blast costs **on top of**
/// the shot's 1,000 CF gate, so a shot needs 251,000 CF in the buffer.
pub const DETONATION_LENS_ENERGY: i32 = 250_000;

/// The radius passed to `explode(null, hit + 0.5, 10F, true, ExplosionInteraction.NONE)`
/// (`LensDetonation.java:28`). The beam's reach is separate: [`LensEffect::Detonation`] travels 30.
pub const DETONATION_BLAST_RADIUS: f32 = 10.0;

/// The behaviour lens whose `ItemLens.getLens()` is upstream's `LensDetonation`. Its own craft
/// keys on crystals this package does not carry, so the in-game rig gives it; the jar's item is
/// an `ILensItem` already carried by the package, so the slot accepts it.
pub const LENS_OF_DETONATION: &str = "actuallyadditions:lens_of_detonation";

/// `LensDetonation.invoke` returns `true` for any non-air sight (so the beam stops even if it
/// cannot pay) and `false` for air (so it keeps walking). Upstream's near-null case is the same
/// "keep walking" answer — the beam always calls `invoke` with a positioned block.
#[must_use]
pub fn detonation_stop(air: bool) -> bool {
    !air
}

/// `LensKiller.getUsePerEntity` (`LensKiller.java:28-30`): the CF the killer lens spends **per
/// entity it hits**, on top of the shot's 1,000 CF gate, so a one-cow shot needs 3,500 CF.
pub const KILLER_LENS_ENERGY: i32 = 2_500;

/// The damage `LensKiller.onAttacked` deals (`LensKiller.java:23`), through
/// `entity.damageSources().playerAttack(FakePlayerFactory.getMinecraft(level))`. The pin has no
/// NeoForge `DamageSource` object: the port names the type `minecraft:player_attack` and passes a
/// connectionless fake player as its causing entity (see `support::killer_step`).
pub const KILLER_DAMAGE: f32 = 20.0;

/// `LensKiller.getDistance` is inherited from `LensDeath` (`LensDeath.java:58-60`): the killer's
/// beam walks fifteen blocks, not the default lens's ten.
pub const KILLER_LENS_DISTANCE: i32 = 15;

/// The behaviour lens whose `ItemLens.getLens()` is upstream's `LensKiller`. This is
/// `actuallyadditions:lens_of_the_killer` (`ActuallyItems.java:120` →
/// `ActuallyAdditionsAPI.lensEvenMoarDeath`); `actuallyadditions:lens_of_certain_death` wraps the
/// *plain* `LensDeath` and is deliberately not the killer. Its craft needs an enchanted book, so
/// the in-game rig gives the item, as for the miner and detonator.
pub const LENS_OF_THE_KILLER: &str = "actuallyadditions:lens_of_the_killer";

/// `LensDeath.invoke` returns `true` for any non-air sight (the beam stops even after an empty
/// hit) and `false` for air (it keeps walking). The same rule as the detonator's, kept as its own
/// named pure rule so the killer's stop is pinned independently.
#[must_use]
pub fn killer_stop(air: bool) -> bool {
    !air
}

/// `LensDisenchanting.ENERGY_USE` (`LensDisenchanting.java:20`): the CF it spends on one successful
/// disenchant, on top of the shot's 1,000 CF gate (so the machine needs 251,000 CF to fire it).
/// `canInvoke` asks for `energy - energyUsePerShot >= ENERGY_USE` before the gate is paid.
pub const DISENCHANTING_LENS_ENERGY: i32 = 250_000;

/// `LensDisenchanting.getDistance` (`LensDisenchanting.java:63-65`): the beam walks five blocks.
pub const DISENCHANTING_LENS_DISTANCE: i32 = 5;

/// The behaviour lens whose `ItemLens.getLens()` is upstream's `LensDisenchanting`. This is
/// `actuallyadditions:lens_of_disenchanting` (`ActuallyItems.java:121` →
/// `ActuallyAdditionsAPI.lensDisenchanting`). Its craft needs empowered crystals this package does
/// not carry, so the in-game rig gives the item, as for the miner and killer lenses.
pub const LENS_OF_DISENCHANTING: &str = "actuallyadditions:lens_of_disenchanting";

/// `LensDisenchanting.invoke` returns `true` only when a disenchant actually happened (the beam
/// stops on that cell); every empty, unaffordable or incomplete cell returns `false` and lets the
/// beam walk on — including a solid sight, unlike the miner/detonator/killer lenses.
#[must_use]
pub fn disenchanting_stop(converted: bool) -> bool {
    converted
}

/// The first enchantment (id and level) and the ones left on the item, for the pure move rule.
pub type SplitEnchantments = ((String, i32), Vec<(String, i32)>);

/// The one-enchantment move from a plain item onto a book. Upstream takes
/// `enchants.keySet().iterator().next()` — the first enchantment in `ItemEnchantments` order —
/// and moves only that one; every other entry stays on the item (`ItemUtil.removeEnchantment`
/// removes just that key). The glue reads levels as plain `(id, level)` pairs, so this rule stays
/// free of SDK types.
#[must_use]
pub fn disenchant_split(entries: &[(String, i32)]) -> Option<SplitEnchantments> {
    let (first, rest) = entries.split_first()?;
    Some((first.clone(), rest.to_vec()))
}

/// Which `Lens.invoke` a held lens item selects (`TileEntityAtomicReconstructor.getLens` →
/// `MethodHandler.invokeReconstructor`). The miner, detonator, killer and disenchanting lenses are
/// distinct `invoke` paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LensEffect {
    /// `LensConversion`: the default conversion of the plane and the beam's dropped items.
    Conversion,
    /// `LensMining`: replace the sighted ore-replaceable block with a weighted-random ore.
    Mining,
    /// `LensDetonation`: a sourceless, fiery radius-10 blast at the sighted block.
    Detonation,
    /// `LensKiller`: hurt the living entities in the sighted cell with a fake player's attack.
    Killer,
    /// `LensDisenchanting`: move the first enchantment of a dropped item onto a dropped book.
    Disenchanting,
}

impl LensEffect {
    /// The rule a held lens item selects; an empty slot (no id) is upstream's `lensDefaultConversion`.
    pub fn of(item: &str) -> Self {
        match item {
            LENS_OF_THE_MINER => Self::Mining,
            LENS_OF_DETONATION => Self::Detonation,
            LENS_OF_THE_KILLER => Self::Killer,
            LENS_OF_DISENCHANTING => Self::Disenchanting,
            _ => Self::Conversion,
        }
    }

    /// Upstream `Lens.getDistance`: the default conversion lens and the miner reach ten blocks;
    /// `LensDetonation.getDistance` returns thirty (three times as far), the killer inherits
    /// `LensDeath`'s fifteen and the disenchanting lens reaches five.
    pub fn distance(self) -> i32 {
        match self {
            Self::Conversion => RECONSTRUCTOR_LENS_DISTANCE,
            Self::Mining => MINING_LENS_DISTANCE,
            Self::Detonation => DETONATION_LENS_DISTANCE,
            Self::Killer => KILLER_LENS_DISTANCE,
            Self::Disenchanting => DISENCHANTING_LENS_DISTANCE,
        }
    }
}

/// `LensDetonation.getDistance` — three times the default conversion lens's ten blocks.
pub const DETONATION_LENS_DISTANCE: i32 = 30;

/// What a placed reconstructor comes back with: its buffer clamped and its cycle inside the
/// machine's own range (a stale item can name any int).
#[must_use]
pub fn restored_reconstructor(energy: i32, cycle: i32, pulse: bool) -> Reconstructor {
    Reconstructor {
        energy: clamp_energy(energy, RECONSTRUCTOR_CAPACITY),
        cycle: (cycle.max(0) as u32).min(RECONSTRUCTOR_TICKS),
        pulse,
        signal: Signal::Off,
    }
}

/// The world writes one conversion makes. The block half and the item half each implement it over
/// the level; the unit tests supply a fake that can refuse either write.
///
/// The order is the point: upstream's `invokeConversionLens` spawns the result **before** it removes
/// the source block and ignores `removeBlock`'s answer, so a host that refuses the removal leaves
/// both the input and its output in the world.
pub trait Conversion {
    /// Take the source out of the world: the block (replaced by a block result in the same write),
    /// or the item stack's converted copies. False when the host refused it, with the world as it was.
    fn remove_source(&mut self) -> bool;

    /// Put the result in the world. For a result `remove_source` already wrote (a block placed over
    /// the source, a whole stack rewritten in place) this is a no-op that reports success.
    fn emit_result(&mut self) -> bool;

    /// Put back what [`Conversion::remove_source`] removed, after a refused
    /// [`Conversion::emit_result`], so the world never holds neither. Does nothing when
    /// `remove_source` wrote the result itself.
    fn restore_source(&mut self);
}

/// One conversion: the source goes first, the result arrives only if it did, and the recipe's own
/// energy is owed only when both happened. Returns whether the conversion happened.
pub fn convert(source: &mut impl Conversion, energy: i32, state: &mut Reconstructor) -> bool {
    if !source.remove_source() {
        return false;
    }
    if !source.emit_result() {
        source.restore_source();
        return false;
    }
    state.spend(energy);
    true
}

/// `Block.getStateForPlacement` for upstream's `FullyDirectionalBlock`:
/// `getNearestLookingDirection().getOpposite()`, i.e. the machine faces away from the player.
#[must_use]
pub fn facing_for_placement(yaw: f32, pitch: f32) -> Facing {
    nearest_looking_direction(yaw, pitch).opposite()
}

/// `Direction.orderedByNearest(yaw, pitch)[0]`: the direction the view points at most.
/// The branch structure is the engine's own (`horizon-world/src/level/place.rs`), so a
/// tie resolves the same way vanilla resolves it.
fn nearest_looking_direction(yaw: f32, pitch: f32) -> Facing {
    let pitch_rad = f64::from(pitch) * (std::f64::consts::PI / 180.0);
    let yaw_rad = -f64::from(yaw) * (std::f64::consts::PI / 180.0);
    let (pitch_sin, pitch_cos) = (pitch_rad.sin(), pitch_rad.cos());
    let (yaw_sin, yaw_cos) = (yaw_rad.sin(), yaw_rad.cos());
    let x_pos = yaw_sin > 0.0;
    let y_pos = pitch_sin < 0.0;
    let z_pos = yaw_cos > 0.0;
    let x_yaw = if x_pos { yaw_sin } else { -yaw_sin };
    let y_mag = if y_pos { -pitch_sin } else { pitch_sin };
    let z_yaw = if z_pos { yaw_cos } else { -yaw_cos };
    let x_mag = x_yaw * pitch_cos;
    let z_mag = z_yaw * pitch_cos;
    let ax = if x_pos { Facing::East } else { Facing::West };
    let ay = if y_pos { Facing::Up } else { Facing::Down };
    let az = if z_pos { Facing::South } else { Facing::North };
    // The engine's own branch structure, reduced to its first element: the two pairs of
    // branches that answered the same direction are one branch here.
    if x_yaw > z_yaw {
        if y_mag > x_mag { ay } else { ax }
    } else if y_mag > z_mag {
        ay
    } else {
        az
    }
}

/// Why a laser recipe's JSON was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaserError {
    MissingIngredient,
    MissingResult,
    MissingEnergy,
    BadEnergy,
}

impl std::fmt::Display for LaserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            LaserError::MissingIngredient => "missing ingredient",
            LaserError::MissingResult => "missing result",
            LaserError::MissingEnergy => "missing energy",
            LaserError::BadEnergy => "an energy that is not a non-negative integer",
        };
        f.write_str(text)
    }
}

impl std::error::Error for LaserError {}

/// One `actuallyadditions:laser` recipe (upstream `LaserRecipe`): an ingredient, the result
/// it becomes, and the CF one conversion costs on top of the shot's gate.
#[derive(Clone, Debug, PartialEq)]
pub struct LaserRecipe {
    pub id: String,
    pub energy: i32,
    /// The ingredient as the pin's `recipe_ingredient` names it (`"id"` / `"#tag"` / a list).
    pub ingredient: Json,
    /// The file's own `result` object, for the pin's `recipe_result`.
    pub result: Json,
}

impl LaserRecipe {
    /// Parse a recipe file. The JSON is the pin's custom-recipe JSON, unchanged from
    /// 1.21.1 (the custom table keeps it as written).
    pub fn parse(id: &str, json: &str) -> Result<Self, LaserError> {
        let value = Json::parse(json).ok_or(LaserError::MissingIngredient)?;
        let ingredient = value
            .get("ingredient")
            .ok_or(LaserError::MissingIngredient)?;
        if !matches!(
            ingredient,
            Json::Object(_) | Json::Array(_) | Json::String(_)
        ) {
            return Err(LaserError::MissingIngredient);
        }
        let result = value.get("result").ok_or(LaserError::MissingResult)?;
        if result.get("id").and_then(Json::as_str).is_none() {
            return Err(LaserError::MissingResult);
        }
        let energy = value
            .get("energy")
            .ok_or(LaserError::MissingEnergy)?
            .as_i64()
            .ok_or(LaserError::BadEnergy)?;
        if !(0..=i64::from(i32::MAX)).contains(&energy) {
            return Err(LaserError::BadEnergy);
        }
        Ok(Self {
            id: id.to_owned(),
            energy: energy as i32,
            ingredient: ingredient_json(ingredient),
            result: result.clone(),
        })
    }

    /// The item id the conversion produces.
    #[must_use]
    pub fn result_id(&self) -> Option<&str> {
        self.result.get("id").and_then(Json::as_str)
    }

    /// How many items the conversion produces (1 unless the file says otherwise).
    #[must_use]
    pub fn result_count(&self) -> i32 {
        self.result
            .get("count")
            .and_then(Json::as_i64)
            .unwrap_or(1)
            .clamp(1, 99) as i32
    }
}

/// Why an `actuallyadditions:mining_lens` recipe file was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiningLensError {
    MissingIngredient,
    MissingResult,
    BadWeight,
}

impl std::fmt::Display for MiningLensError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            MiningLensError::MissingIngredient => "missing ingredient",
            MiningLensError::MissingResult => "missing result",
            MiningLensError::BadWeight => "a weight that is not a non-negative integer",
        };
        f.write_str(text)
    }
}

impl std::error::Error for MiningLensError {}

/// One `actuallyadditions:mining_lens` recipe (upstream `MiningLensRecipe`): the ingredient the
/// sighted block's item must match, the block result placed over it, and its random-selection weight.
#[derive(Clone, Debug, PartialEq)]
pub struct MiningLensRecipe {
    pub id: String,
    pub ingredient: Json,
    pub result: Json,
    pub weight: u32,
}

impl MiningLensRecipe {
    /// Parse a recipe file. The custom table keeps 1.21.1's JSON as written.
    pub fn parse(id: &str, json: &str) -> Result<Self, MiningLensError> {
        let value = Json::parse(json).ok_or(MiningLensError::MissingIngredient)?;
        let ingredient = value
            .get("ingredient")
            .ok_or(MiningLensError::MissingIngredient)?;
        if !matches!(
            ingredient,
            Json::Object(_) | Json::Array(_) | Json::String(_)
        ) {
            return Err(MiningLensError::MissingIngredient);
        }
        let result = value.get("result").ok_or(MiningLensError::MissingResult)?;
        if result.get("id").and_then(Json::as_str).is_none() {
            return Err(MiningLensError::MissingResult);
        }
        let weight = value
            .get("weight")
            .and_then(Json::as_i64)
            .ok_or(MiningLensError::BadWeight)?;
        if !(0..=i64::from(u32::MAX)).contains(&weight) {
            return Err(MiningLensError::BadWeight);
        }
        Ok(Self {
            id: id.to_owned(),
            ingredient: ingredient_json(ingredient),
            result: result.clone(),
            weight: weight as u32,
        })
    }

    /// The item id the recipe places.
    pub fn result_id(&self) -> Option<&str> {
        self.result.get("id").and_then(Json::as_str)
    }
}

/// Upstream `WeightedRandom.getRandomItem`: `random.nextInt(totalWeight)` walks the matching recipes
/// in order, each owning a slice of the total. The pure rule takes the drawn `roll` so it is testable.
#[must_use]
pub fn pick_weighted(recipes: &[MiningLensRecipe], roll: i32) -> Option<&MiningLensRecipe> {
    let total: i64 = recipes.iter().map(|recipe| i64::from(recipe.weight)).sum();
    if total <= 0 || roll < 0 || i64::from(roll) >= total {
        return None;
    }
    let mut remaining = i64::from(roll);
    recipes.iter().find(|recipe| {
        if remaining < i64::from(recipe.weight) {
            true
        } else {
            remaining -= i64::from(recipe.weight);
            false
        }
    })
}

// ---------------------------------------------------------------------------
// Slice 67 (0.2.67): the Energizer and the Enervator
// (`TileEntityEnergizer` / `TileEntityEnervator`, cd9d9c63)
// ---------------------------------------------------------------------------

/// The Energizer's block buffer: upstream `new CustomEnergyStorage(50000, 1000, 0)`.
pub const ENERGIZER_CAPACITY: i32 = 50_000;

/// What one insert into the Energizer's buffer may take (`CustomEnergyStorage`'s max receive).
pub const ENERGIZER_MAX_INSERT: i32 = 1_000;

/// The Enervator's block buffer: upstream `new CustomEnergyStorage(50000, 0, 1000)`.
pub const ENERVATOR_CAPACITY: i32 = 50_000;

/// What one extract from the Enervator's buffer may give (`CustomEnergyStorage`'s max extract).
pub const ENERVATOR_MAX_EXTRACT: i32 = 1_000;

/// The single battery's capacity: `new ItemBattery(200000, 1000)` (`ActuallyItems.SINGLE_BATTERY`).
pub const BATTERY_CAPACITY: i32 = 200_000;

/// The battery's per-call transfer, both ways (`ItemEnergy`'s `transfer`).
pub const BATTERY_TRANSFER: i32 = 1_000;

/// How much the Energizer offers the item in slot 0 (`TileEntityEnergizer.serverTick`): the
/// buffer, limited by the item's own room. 0 with an empty buffer, an item with no energy
/// handler (`item_capacity` 0) or an occupied output slot.
#[must_use]
pub fn energizer_offer(energy: i32, item: i32, item_capacity: i32, output_occupied: bool) -> i32 {
    let energy = clamp_energy(energy, ENERGIZER_CAPACITY);
    if output_occupied || item_capacity <= 0 || energy <= 0 {
        return 0;
    }
    energy.min((item_capacity - item.max(0)).max(0))
}

/// The Energizer's hand-off after the move: a full item goes to slot 1 while the buffer holds
/// energy (upstream's `canTakeUp` lives inside its `storage > 0` block).
#[must_use]
pub fn energizer_hands_off(item_after: i32, item_capacity: i32, energy_after: i32) -> bool {
    item_capacity > 0 && item_after >= item_capacity && energy_after > 0
}

/// How much the Enervator pulls from the item in slot 0 (`TileEntityEnervator.serverTick`): the
/// buffer's room, limited by the item's charge. 0 with a full buffer, an item with no energy
/// handler or an occupied output slot.
#[must_use]
pub fn enervator_offer(energy: i32, item: i32, item_capacity: i32, output_occupied: bool) -> i32 {
    let energy = clamp_energy(energy, ENERVATOR_CAPACITY);
    if output_occupied || item_capacity <= 0 || energy >= ENERVATOR_CAPACITY {
        return 0;
    }
    (ENERVATOR_CAPACITY - energy).min(item.max(0))
}

/// The Enervator's hand-off after the move: an empty item goes to slot 1 while the buffer has
/// room (upstream reads `canTakeUp` only inside its `storage < max` block).
#[must_use]
pub fn enervator_hands_off(item_after: i32, energy_before: i32) -> bool {
    item_after <= 0 && energy_before < ENERVATOR_CAPACITY
}

/// A saved buffer clamped into its capacity (the int the energy capability reads).
#[must_use]
pub fn restored_charger(energy: i32, capacity: i32) -> i32 {
    clamp_energy(energy, capacity)
}

// ---------------------------------------------------------------------------
// Slice 68 (0.2.68): the Battery Box (`TileEntityBatteryBox`, cd9d9c63)
// ---------------------------------------------------------------------------

/// The Battery Box's block buffer: the slot battery's own capacity, because upstream's
/// `getEnergyStorage` hands back the battery's item capability (`new ItemBattery(200000, 1000)`).
pub const BATTERY_BOX_CAPACITY: i32 = BATTERY_CAPACITY;

/// The most battery boxes one push walks (`TileEntityBatteryBox.energyPushOffLoop` gives up at
/// fifteen).
pub const BATTERY_BOX_CHAIN_MAX: usize = 15;

/// The battery's charge after the buffer's external IO is applied: `buffer` is the block
/// capability's amount now and `last` its amount at the previous mirror, so their difference is
/// what another mod inserted or took, and it lands on the battery, clamped into `capacity`.
#[must_use]
pub fn battery_box_reconcile(battery: i32, buffer: i32, last: i32, capacity: i32) -> i32 {
    let capacity = capacity.max(0);
    let battery = battery.clamp(0, capacity);
    let delta = buffer.saturating_sub(last);
    battery.saturating_add(delta).clamp(0, capacity)
}

/// How much one target is offered (`TileEntityBatteryBox.serverTick`): the source's charge split
/// evenly over `targets`, the whole charge when the split rounds to zero, and never more than the
/// battery's per-call `transfer`.
#[must_use]
pub fn battery_box_offer(stored: i32, targets: usize, transfer: i32) -> i32 {
    if targets == 0 || stored <= 0 {
        return 0;
    }
    let count = i32::try_from(targets).unwrap_or(i32::MAX);
    let per = stored / count;
    let per = if per <= 0 { stored } else { per };
    per.min(transfer.max(0)).min(stored)
}

/// What one target receives of `offer`: its room, and never more than `transfer`.
#[must_use]
pub fn battery_box_received(
    offer: i32,
    target_stored: i32,
    target_capacity: i32,
    transfer: i32,
) -> i32 {
    let room = target_capacity.max(0).saturating_sub(target_stored.max(0));
    offer.max(0).min(room).min(transfer.max(0))
}

#[cfg(test)]
mod battery_box_tests {
    use super::*;

    #[test]
    fn the_buffers_external_difference_lands_in_the_battery() {
        assert_eq!(
            battery_box_reconcile(1_000, 5_000, 1_000, BATTERY_BOX_CAPACITY),
            5_000,
            "a cable inserted 4,000 into the buffer, so the battery gains 4,000"
        );
        assert_eq!(
            battery_box_reconcile(5_000, 3_000, 5_000, BATTERY_BOX_CAPACITY),
            3_000,
            "a machine took 2,000 from the buffer, so the battery loses 2,000"
        );
        assert_eq!(
            battery_box_reconcile(4_000, 4_000, 4_000, BATTERY_BOX_CAPACITY),
            4_000,
            "an idle buffer changes nothing"
        );
    }

    #[test]
    fn a_reconciled_battery_stays_inside_its_capacity() {
        assert_eq!(
            battery_box_reconcile(199_000, 210_000, 199_000, BATTERY_BOX_CAPACITY),
            BATTERY_BOX_CAPACITY,
            "more inserted than the battery can hold is clamped"
        );
        assert_eq!(
            battery_box_reconcile(1_000, 0, 1_000, BATTERY_BOX_CAPACITY),
            0,
            "taking the whole buffer empties the battery, never below zero"
        );
        assert_eq!(
            battery_box_reconcile(-5, 0, 0, BATTERY_BOX_CAPACITY),
            0,
            "a negative component reads as empty"
        );
    }

    #[test]
    fn the_split_divides_the_source_over_the_targets() {
        assert_eq!(
            battery_box_offer(3_000, 2, BATTERY_TRANSFER),
            BATTERY_TRANSFER,
            "1,500 each is capped by the battery's 1,000 transfer"
        );
        assert_eq!(
            battery_box_offer(400, 2, BATTERY_TRANSFER),
            200,
            "two targets split 400 evenly"
        );
        assert_eq!(
            battery_box_offer(2, 3, BATTERY_TRANSFER),
            2,
            "a split that rounds to zero falls back to the whole charge"
        );
        assert_eq!(
            battery_box_offer(4_000, 1, BATTERY_TRANSFER),
            BATTERY_TRANSFER,
            "one target still takes no more than a transfer a call"
        );
        assert_eq!(
            battery_box_offer(4_000, 0, BATTERY_TRANSFER),
            0,
            "no target, nothing offered"
        );
    }

    #[test]
    fn a_target_takes_only_its_room_and_the_transfer() {
        assert_eq!(
            battery_box_received(1_000, 199_500, BATTERY_CAPACITY, BATTERY_TRANSFER),
            500,
            "a nearly full target takes only its room"
        );
        assert_eq!(
            battery_box_received(333, 0, BATTERY_CAPACITY, BATTERY_TRANSFER),
            333,
            "an empty target takes the whole offer"
        );
        assert_eq!(
            battery_box_received(1_000, BATTERY_CAPACITY, BATTERY_CAPACITY, BATTERY_TRANSFER),
            0,
            "a full target takes nothing, so the source keeps it"
        );
    }

    #[test]
    fn the_battery_box_comparator_steps_its_200000_buffer() {
        assert_eq!(
            analog_strength(ComparatorMachine::BatteryBox, 0),
            0,
            "an empty battery box reads 0"
        );
        assert_eq!(
            analog_strength(ComparatorMachine::BatteryBox, 100_000),
            7,
            "floor(100000 / 200000 * 15) is 7"
        );
        assert_eq!(
            analog_strength(ComparatorMachine::BatteryBox, BATTERY_BOX_CAPACITY),
            15,
            "a full battery box reads 15"
        );
    }
}

#[cfg(test)]
mod reconstructor_tests {
    use super::*;

    #[test]
    fn the_shot_costs_a_thousand_and_the_recipe_its_own() {
        let mut reconstructor = Reconstructor {
            energy: 1_040,
            cycle: 1,
            ..Reconstructor::new()
        };
        assert!(
            reconstructor.tick(Signal::Off),
            "the cycle reaches 0 and fires"
        );
        assert_eq!(
            reconstructor.fire(),
            Some(40),
            "the 1000 CF gate is paid first"
        );
        assert!(
            reconstructor.can_afford(40),
            "redstone dust's recipe costs 40 CF on top"
        );
        reconstructor.spend(40);
        assert_eq!(reconstructor.energy, 0);
        assert!(
            !reconstructor.can_afford(40),
            "an empty buffer converts nothing"
        );

        let mut short = Reconstructor {
            energy: 1_039,
            cycle: 1,
            ..Reconstructor::new()
        };
        assert!(short.tick(Signal::Off));
        assert_eq!(short.fire(), Some(39));
        assert!(
            !short.can_afford(40),
            "39 CF left after the shot is not enough for the 40 CF conversion"
        );

        let mut empty = Reconstructor {
            energy: 0,
            cycle: 1,
            ..Reconstructor::new()
        };
        assert!(empty.tick(Signal::Off));
        assert_eq!(empty.fire(), None, "under 1000 CF the shot does not go out");
    }

    #[test]
    fn the_cycle_is_about_a_hundred_ticks() {
        let mut reconstructor = Reconstructor::new();
        assert!(!reconstructor.tick(Signal::Off));
        assert_eq!(reconstructor.cycle, RECONSTRUCTOR_TICKS);
        for _ in 1..RECONSTRUCTOR_TICKS {
            assert!(!reconstructor.tick(Signal::Off));
        }
        assert_eq!(reconstructor.cycle, 1);
        assert!(reconstructor.tick(Signal::Off), "the hundredth tick fires");
        assert_eq!(reconstructor.cycle, 0);
    }

    #[test]
    fn redstone_freezes_the_cycle() {
        let mut reconstructor = Reconstructor {
            energy: 5_000,
            cycle: 50,
            ..Reconstructor::new()
        };
        for _ in 0..20 {
            assert!(
                !reconstructor.tick(Signal::On),
                "a powered machine does not fire"
            );
        }
        assert_eq!(reconstructor.cycle, 50, "the cycle does not advance");
        assert_eq!(reconstructor.energy, 5_000);
    }

    /// Upstream's `isPulseMode`: `serverTick` only runs the cycle under
    /// `!isRedstonePowered && !isPulseMode`, so a toggle-mode machine never free-runs.
    #[test]
    fn a_pulse_mode_machine_never_runs_its_cycle() {
        let mut reconstructor = Reconstructor {
            energy: 5_000,
            cycle: 50,
            pulse: true,
            ..Reconstructor::new()
        };
        for _ in 0..20 {
            assert!(
                !reconstructor.tick(Signal::Off),
                "no cycle shot in pulse mode"
            );
        }
        assert_eq!(reconstructor.cycle, 50, "the cycle does not advance");
        assert_eq!(reconstructor.energy, 5_000);
    }

    /// `BlockContainerBase.updateRedstoneState` calls `activateOnPulse` on the rising edge of
    /// `getBestNeighborSignal(pos) > 0`, and only while `respondsToPulses()`.
    #[test]
    fn a_pulse_mode_machine_fires_once_for_each_rising_edge() {
        let mut reconstructor = Reconstructor {
            energy: 5_000,
            cycle: 50,
            pulse: true,
            ..Reconstructor::new()
        };
        assert!(!reconstructor.tick(Signal::Off), "a low signal is no edge");
        assert!(reconstructor.tick(Signal::On), "the rising edge fires");
        assert!(
            !reconstructor.tick(Signal::On),
            "the level does not fire again"
        );
        assert!(!reconstructor.tick(Signal::On));
        assert!(
            !reconstructor.tick(Signal::Off),
            "the falling edge fires nothing"
        );
        assert!(
            reconstructor.tick(Signal::On),
            "the second rising edge fires"
        );
        assert_eq!(
            reconstructor.cycle, 50,
            "pulse mode never touches the cycle"
        );
    }

    /// The control: without the toggle the same rising edge does nothing and the cycle freezes,
    /// which is upstream's `!isRedstonePowered` branch and this port's pre-0.2.8 behaviour.
    #[test]
    fn a_machine_without_pulse_mode_never_fires_on_an_edge() {
        let mut reconstructor = Reconstructor {
            energy: 5_000,
            cycle: 50,
            ..Reconstructor::new()
        };
        for _ in 0..20 {
            assert!(
                !reconstructor.tick(Signal::On),
                "a frozen machine never fires"
            );
        }
        assert_eq!(reconstructor.cycle, 50);
        assert!(!reconstructor.tick(Signal::Off));
        assert_eq!(
            reconstructor.cycle, 49,
            "the cycle resumes when the signal drops"
        );
    }

    /// The world writes one conversion makes, in the order [`convert`] requires.
    #[derive(Debug)]
    struct FakeConversion {
        source: bool,
        result: bool,
        refuse_removal: bool,
        refuse_result: bool,
        restores: usize,
    }

    impl FakeConversion {
        fn new() -> Self {
            Self {
                source: true,
                result: false,
                refuse_removal: false,
                refuse_result: false,
                restores: 0,
            }
        }
    }

    impl Conversion for FakeConversion {
        fn remove_source(&mut self) -> bool {
            if self.refuse_removal {
                return false;
            }
            self.source = false;
            true
        }

        fn emit_result(&mut self) -> bool {
            if self.refuse_result {
                return false;
            }
            self.result = true;
            true
        }

        fn restore_source(&mut self) {
            self.restores += 1;
            self.source = true;
        }
    }

    /// The review's refused-removal path: the host refuses to take the source, so no result may
    /// appear and the recipe's energy must stay in the buffer.
    #[test]
    fn a_refused_removal_leaves_no_result_and_charges_nothing() {
        let mut state = Reconstructor {
            energy: 1_040,
            cycle: 0,
            ..Reconstructor::new()
        };
        let mut world = FakeConversion {
            refuse_removal: true,
            ..FakeConversion::new()
        };
        assert!(!convert(&mut world, 40, &mut state));
        assert!(world.source, "the source is still in the world");
        assert!(
            !world.result,
            "a refused removal must not leave the output too"
        );
        assert_eq!(world.restores, 0, "nothing was taken, nothing to put back");
        assert_eq!(
            state.energy, 1_040,
            "a conversion that did not happen is free"
        );
    }

    /// The success path: both writes happened, so the recipe's energy is owed — once.
    #[test]
    fn a_conversion_charges_once_after_both_writes() {
        let mut state = Reconstructor {
            energy: 1_040,
            cycle: 0,
            ..Reconstructor::new()
        };
        let mut world = FakeConversion::new();
        assert!(convert(&mut world, 40, &mut state));
        assert!(!world.source, "the source went");
        assert!(world.result, "the result arrived");
        assert_eq!(state.energy, 1_000, "the recipe's 40 CF, charged once");
        assert_eq!(world.restores, 0);
    }

    /// The third hazard: the source went but the result could not be made. Put the source back and
    /// owe nothing, so the world never holds neither (or both).
    #[test]
    fn a_refused_result_puts_the_source_back_and_charges_nothing() {
        let mut state = Reconstructor {
            energy: 1_040,
            cycle: 0,
            ..Reconstructor::new()
        };
        let mut world = FakeConversion {
            refuse_result: true,
            ..FakeConversion::new()
        };
        assert!(!convert(&mut world, 40, &mut state));
        assert!(world.source, "the source is back");
        assert!(!world.result);
        assert_eq!(world.restores, 1, "the removal was undone exactly once");
        assert_eq!(
            state.energy, 1_040,
            "a conversion that did not finish is free"
        );
    }

    #[test]
    fn the_comparator_steps_every_twenty_thousand() {
        assert_eq!(reconstructor_comparator(0), 0);
        assert_eq!(reconstructor_comparator(19_999), 0);
        assert_eq!(reconstructor_comparator(20_000), 1);
        assert_eq!(reconstructor_comparator(-5), 0);
        assert_eq!(reconstructor_comparator(RECONSTRUCTOR_CAPACITY), 15);
        assert_eq!(reconstructor_comparator(900_000), 15);
    }

    #[test]
    fn the_plane_is_three_by_three_across_the_beam() {
        let hit = [10, 100, 0];
        let east = conversion_plane(hit, Facing::East);
        assert_eq!(east.len(), 9);
        assert!(
            east.iter().all(|at| at[0] == 10),
            "a horizontal beam converts the plane one block deep along its axis"
        );
        assert_eq!(
            east.iter().map(|at| (at[2], at[1])).collect::<Vec<_>>(),
            vec![
                (-1, 99),
                (-1, 100),
                (-1, 101),
                (0, 99),
                (0, 100),
                (0, 101),
                (1, 99),
                (1, 100),
                (1, 101)
            ],
            "upstream's reachZ then reachY order, the centre block in the middle"
        );
        let up = conversion_plane(hit, Facing::Up);
        assert_eq!(up.len(), 9);
        assert!(
            up.iter().all(|at| at[1] == 100),
            "a vertical beam converts the horizontal plane"
        );
        let north = conversion_plane(hit, Facing::North);
        assert!(
            north.iter().all(|at| at[2] == 0),
            "a north beam converts the plane across x and y"
        );
    }

    /// Whether a box holds a point, as vanilla's `AABB.contains` does.
    fn holds(boxes: ([f64; 3], [f64; 3]), at: [f64; 3]) -> bool {
        let (min, max) = boxes;
        (0..3).all(|axis| min[axis] <= at[axis] && at[axis] <= max[axis])
    }

    #[test]
    fn the_item_box_runs_from_the_machine_to_a_block_past_the_hit_block() {
        // `new AABB(tile, hit + 1).inflate(0.02).expandTowards(facing)` plus the ordering fix:
        // the machine at 0, the hit block at 5, so the box spans 0..6 and one further to 7.
        let east = item_scan_box([0, 100, 0], [5, 100, 0], Facing::East);
        assert!(
            holds(east, [2.5, 100.0, 0.5]),
            "an item between the machine and the hit block is in the beam's box: {east:?}"
        );
        assert!(
            holds(east, [6.5, 100.5, 0.5]),
            "the box reaches one block past the hit block (upstream's expandTowards): {east:?}"
        );
        assert!(
            !holds(east, [7.5, 100.5, 0.5]),
            "and no further than that: {east:?}"
        );
        assert!(
            !holds(east, [2.5, 100.0, 2.5]),
            "the box is one block deep across the beam: {east:?}"
        );

        // The three negative facings are where upstream's AABB is inverted and matches nothing;
        // the port's box is ordered and mirrored, so a west beam converts its own items.
        let west = item_scan_box([10, 100, 0], [5, 100, 0], Facing::West);
        assert!(
            (0..3).all(|axis| west.0[axis] <= west.1[axis]),
            "a west beam's box is not inverted: {west:?}"
        );
        assert!(
            holds(west, [7.0, 100.0, 0.5]),
            "an item between a west-facing machine and its hit block: {west:?}"
        );
        assert!(
            holds(west, [5.5, 100.0, 0.5]),
            "a west beam's box reaches a block beyond its hit-side end: {west:?}"
        );
        assert!(!holds(west, [4.5, 100.0, 0.5]), "{west:?}");

        let north = item_scan_box([0, 100, 10], [0, 100, 5], Facing::North);
        assert!(
            (0..3).all(|axis| north.0[axis] <= north.1[axis]),
            "{north:?}"
        );
        assert!(holds(north, [0.5, 100.0, 7.0]), "{north:?}");

        let down = item_scan_box([0, 110, 0], [0, 105, 0], Facing::Down);
        assert!((0..3).all(|axis| down.0[axis] <= down.1[axis]), "{down:?}");
        assert!(holds(down, [0.5, 107.0, 0.5]), "{down:?}");
        let up = item_scan_box([0, 100, 0], [0, 105, 0], Facing::Up);
        assert!((0..3).all(|axis| up.0[axis] <= up.1[axis]), "{up:?}");
        assert!(holds(up, [0.5, 107.0, 0.5]), "{up:?}");
    }

    #[test]
    fn a_shot_converts_as_many_items_as_the_recipe_and_the_buffer_allow() {
        // `Math.min(energy / recipe.getEnergy(), stack.getCount())`, after the 1,000 CF gate.
        assert_eq!(items_possible(40, 40, 1), 1, "one redstone for 40 CF");
        assert_eq!(
            items_possible(40, 40, 3),
            1,
            "40 CF converts one item of a stack of three, not all three"
        );
        assert_eq!(items_possible(120, 40, 3), 3, "120 CF converts the stack");
        assert_eq!(items_possible(39, 40, 1), 0, "39 CF converts nothing");
        assert_eq!(
            items_possible(20_000, 20_000, 1),
            1,
            "rotten flesh at 20,000"
        );
        assert_eq!(
            items_possible(30_000, 30_000, 2),
            1,
            "30,000 CF converts one quartz of two"
        );
        assert_eq!(
            items_possible(1_000_000, 40, 64),
            64,
            "the stack's own count caps the conversion"
        );
        assert_eq!(
            items_possible(0, 0, 5),
            5,
            "a zero-cost recipe converts the stack (upstream would divide by zero)"
        );
        assert_eq!(
            items_possible(-10, 40, 1),
            0,
            "a negative buffer converts nothing"
        );
    }

    #[test]
    fn a_converted_item_carries_the_marker_and_is_not_converted_again() {
        assert_eq!(
            CONVERTED_MARKER, "aa_cnv",
            "upstream's own persistent-data key"
        );
        assert!(may_convert(&[], 1), "a fresh dropped item may convert");
        assert!(
            !may_convert(&["aa_cnv".to_owned()], 1),
            "an item the beam already converted is skipped"
        );
        assert!(
            may_convert(&["other".to_owned()], 1),
            "an unrelated tag does not skip it"
        );
        assert!(!may_convert(&[], 0), "an empty stack is skipped");
    }

    #[test]
    fn a_placed_reconstructor_faces_away_from_the_player() {
        // `getNearestLookingDirection().getOpposite()`: yaw 0 is south, 90 west.
        assert_eq!(facing_for_placement(0.0, 0.0), Facing::North);
        assert_eq!(facing_for_placement(180.0, 0.0), Facing::South);
        assert_eq!(facing_for_placement(90.0, 0.0), Facing::East);
        assert_eq!(facing_for_placement(-90.0, 0.0), Facing::West);
        assert_eq!(facing_for_placement(0.0, -90.0), Facing::Down);
        assert_eq!(facing_for_placement(0.0, 90.0), Facing::Up);
        assert_eq!(
            facing_for_placement(0.0, -45.0),
            Facing::North,
            "a 45 degree look is still the horizontal axis first"
        );
    }

    #[test]
    fn a_laser_recipe_is_read_from_the_jars_json() {
        let recipe = LaserRecipe::parse(
            "actuallyadditions:laser/crystalize_restonia_crystal",
            r#"{"type": "actuallyadditions:laser", "energy": 40,
                "ingredient": {"tag": "c:dusts/redstone"},
                "result": {"id": "actuallyadditions:restonia_crystal"}}"#,
        )
        .expect("the carried recipe parses");
        assert_eq!(recipe.energy, 40);
        assert_eq!(
            recipe.ingredient,
            Json::String("#c:dusts/redstone".into()),
            "the ingredient is the pin's own form, as the crusher's recipes use"
        );
        assert_eq!(
            recipe.ingredient.to_string(),
            r##""#c:dusts/redstone""##,
            "the text handed to recipe_ingredient is the spec, quoted"
        );
        assert_eq!(
            recipe.result_id(),
            Some("actuallyadditions:restonia_crystal")
        );
        assert_eq!(recipe.result_count(), 1);

        assert_eq!(
            LaserRecipe::parse("x:y", r#"{"energy": 40, "ingredient": {"item": "a:b"}}"#),
            Err(LaserError::MissingResult)
        );
        assert_eq!(
            LaserRecipe::parse(
                "x:y",
                r#"{"ingredient": {"item": "a:b"}, "result": {"id": "a:c"}}"#
            ),
            Err(LaserError::MissingEnergy)
        );
        assert_eq!(
            LaserRecipe::parse(
                "x:y",
                r#"{"energy": -1, "ingredient": {"item": "a:b"}, "result": {"id": "a:c"}}"#
            ),
            Err(LaserError::BadEnergy)
        );
        assert_eq!(
            LaserRecipe::parse("x:y", r#"{"energy": 1, "result": {"id": "a:c"}}"#),
            Err(LaserError::MissingIngredient)
        );
    }

    #[test]
    fn a_restored_reconstructor_is_clamped_into_its_buffer_cycle_and_mode() {
        assert_eq!(
            restored_reconstructor(5_000, 40, true),
            Reconstructor {
                energy: 5_000,
                cycle: 40,
                pulse: true,
                ..Reconstructor::new()
            }
        );
        assert_eq!(
            restored_reconstructor(400_000, 900, false),
            Reconstructor {
                energy: RECONSTRUCTOR_CAPACITY,
                cycle: RECONSTRUCTOR_TICKS,
                ..Reconstructor::new()
            }
        );
        // A stale item can name any int, but the buffer, the cycle and the mode come back in range.
        assert_eq!(restored_reconstructor(-1, -7, false), Reconstructor::new());
    }

    #[test]
    fn a_lens_fills_the_empty_slot_and_a_second_lens_is_refused() {
        assert!(
            lens_slot_accepts(None, "actuallyadditions:lens"),
            "a lens fills the empty slot"
        );
        assert!(
            !lens_slot_accepts(Some("actuallyadditions:lens"), "actuallyadditions:lens"),
            "an occupied slot refuses a second lens"
        );
        assert!(
            !lens_slot_accepts(None, "minecraft:stick"),
            "a non-lens is refused by the empty slot"
        );
    }

    #[test]
    fn a_miner_lens_is_accepted_by_the_slot_and_selects_the_mining_effect() {
        assert!(
            lens_slot_accepts(None, LENS_OF_THE_MINER),
            "the miner lens is an ILensItem, so the empty slot accepts it"
        );
        assert_eq!(
            LensEffect::of(LENS_OF_THE_MINER),
            LensEffect::Mining,
            "its getLens() is LensMining"
        );
        assert_eq!(
            LensEffect::of("actuallyadditions:lens"),
            LensEffect::Conversion,
            "the plain lens keeps the default conversion"
        );
        assert_eq!(
            LensEffect::of(""),
            LensEffect::Conversion,
            "an empty slot is the default conversion lens"
        );
    }

    #[test]
    fn the_mining_lens_costs_sixty_thousand_cf_and_reaches_ten_blocks() {
        assert_eq!(
            MINING_LENS_ENERGY, 60_000,
            "CommonConfig's minerLensEnergy default"
        );
        assert_eq!(LensEffect::Mining.distance(), 10, "LensMining.getDistance");
        let mut state = Reconstructor {
            energy: 61_000,
            ..Reconstructor::new()
        };
        assert_eq!(
            state.fire(),
            Some(60_000),
            "the 1,000 CF gate is paid first"
        );
        assert!(
            state.can_afford(MINING_LENS_ENERGY),
            "the gate leaves the miner's 60,000"
        );
        state.spend(MINING_LENS_ENERGY);
        assert_eq!(state.energy, 0, "the miner's own energy is charged on top");
        let mut short = Reconstructor {
            energy: 1_040,
            ..Reconstructor::new()
        };
        assert_eq!(short.fire(), Some(40));
        assert!(
            !short.can_afford(MINING_LENS_ENERGY),
            "a 1,040 CF shot cannot fire the miner lens"
        );
    }

    #[test]
    fn a_weighted_pick_walks_the_recipes_in_order_with_the_roll() {
        let recipes = [
            MiningLensRecipe {
                id: "a".into(),
                ingredient: Json::Null,
                result: Json::Null,
                weight: 2,
            },
            MiningLensRecipe {
                id: "b".into(),
                ingredient: Json::Null,
                result: Json::Null,
                weight: 3,
            },
            MiningLensRecipe {
                id: "c".into(),
                ingredient: Json::Null,
                result: Json::Null,
                weight: 5,
            },
        ];
        let picked = |roll| pick_weighted(&recipes, roll).map(|recipe| recipe.id.as_str());
        assert_eq!(picked(0), Some("a"));
        assert_eq!(picked(1), Some("a"), "a owns rolls 0 and 1");
        assert_eq!(picked(2), Some("b"), "b owns rolls 2, 3 and 4");
        assert_eq!(picked(4), Some("b"));
        assert_eq!(picked(5), Some("c"), "c owns rolls 5 through 9");
        assert_eq!(picked(9), Some("c"));
        assert_eq!(picked(10), None, "a roll past the total picks nothing");
        assert_eq!(
            pick_weighted(&[], 0),
            None,
            "no matching recipe picks nothing"
        );
    }

    #[test]
    fn a_mining_lens_recipe_is_read_from_the_jars_json() {
        let recipe = MiningLensRecipe::parse(
            "actuallyadditions:mining_lens/stone_coal_ore",
            r#"{"type":"actuallyadditions:mining_lens","ingredient":{"tag":"actuallyadditions:stone_ore_replaceables"},"result":{"count":1,"id":"minecraft:coal_ore"},"weight":5000}"#,
        )
        .expect("the jar's own recipe parses");
        assert_eq!(recipe.id, "actuallyadditions:mining_lens/stone_coal_ore");
        assert_eq!(recipe.weight, 5000);
        assert_eq!(recipe.result_id(), Some("minecraft:coal_ore"));
        assert_eq!(
            recipe.ingredient.to_string(),
            "\"#actuallyadditions:stone_ore_replaceables\"",
            "the tag ingredient is normalised to the pin's #tag form"
        );
        assert!(
            MiningLensRecipe::parse(
                "x:y",
                r#"{"ingredient":{"item":"a:b"},"result":{"id":"c:d"}}"#
            )
            .is_err(),
            "a recipe with no weight is refused"
        );
    }

    #[test]
    fn a_detonation_lens_is_accepted_by_the_slot_and_selects_the_detonation_effect() {
        assert!(
            lens_slot_accepts(None, LENS_OF_DETONATION),
            "the detonator lens is an ILensItem, so the empty slot accepts it"
        );
        assert_eq!(
            LensEffect::of(LENS_OF_DETONATION),
            LensEffect::Detonation,
            "its getLens() is LensDetonation, not the default conversion"
        );
        assert_eq!(
            LensEffect::of("actuallyadditions:lens"),
            LensEffect::Conversion,
            "the plain lens keeps the default conversion"
        );
    }

    #[test]
    fn the_detonation_costs_two_hundred_and_fifty_thousand_cf_and_reaches_thirty_blocks() {
        assert_eq!(
            DETONATION_LENS_ENERGY, 250_000,
            "LensDetonation.ENERGY_USE, on top of the shot's 1,000 CF gate"
        );
        assert_eq!(DETONATION_BLAST_RADIUS, 10.0, "explode's radius argument");
        assert_eq!(
            LensEffect::Detonation.distance(),
            30,
            "LensDetonation.getDistance, three times the default lens"
        );
        let mut state = Reconstructor {
            energy: 251_000,
            ..Reconstructor::new()
        };
        assert_eq!(
            state.fire(),
            Some(250_000),
            "the 1,000 CF shot gate is paid before the lens's invoke"
        );
        assert!(
            state.can_afford(DETONATION_LENS_ENERGY),
            "the gate leaves the detonator's own 250,000 CF"
        );
        state.spend(DETONATION_LENS_ENERGY);
        assert_eq!(state.energy, 0, "the blast's own energy is charged");
        let mut short = Reconstructor {
            energy: 250_999,
            ..Reconstructor::new()
        };
        assert_eq!(short.fire(), Some(249_999));
        assert!(
            !short.can_afford(DETONATION_LENS_ENERGY),
            "251,000 CF total is the exact price: one CF short cannot fire"
        );
    }

    #[test]
    fn the_detonation_stops_at_a_solid_sight_and_lets_air_pass() {
        assert!(
            detonation_stop(false),
            "invoke returns true for a non-air block, even when nothing matched"
        );
        assert!(
            !detonation_stop(true),
            "an air sight returns false, so the beam keeps walking"
        );
    }

    #[test]
    fn a_killer_lens_is_accepted_by_the_slot_and_selects_the_killer_effect() {
        assert!(
            lens_slot_accepts(None, LENS_OF_THE_KILLER),
            "the killer lens is an ILensItem, so the empty slot accepts it"
        );
        assert_eq!(
            LensEffect::of(LENS_OF_THE_KILLER),
            LensEffect::Killer,
            "its getLens() is LensKiller, not the default conversion"
        );
        assert_eq!(
            LensEffect::of("actuallyadditions:lens_of_certain_death"),
            LensEffect::Conversion,
            "that item is plain LensDeath (350 CF), not LensKiller"
        );
    }

    #[test]
    fn the_killer_costs_two_thousand_five_hundred_cf_per_entity_and_reaches_fifteen_blocks() {
        assert_eq!(
            LENS_OF_THE_KILLER, "actuallyadditions:lens_of_the_killer",
            "ActuallyItems.LENS_OF_THE_KILLER wraps ActuallyAdditionsAPI.lensEvenMoarDeath"
        );
        assert_eq!(
            KILLER_LENS_ENERGY, 2_500,
            "LensKiller.getUsePerEntity, per entity, on top of the shot's gate"
        );
        assert_eq!(KILLER_DAMAGE, 20.0, "the fake-player playerAttack damage");
        assert_eq!(
            LensEffect::Killer.distance(),
            15,
            "LensDeath.getDistance, inherited by LensKiller"
        );
        let mut state = Reconstructor {
            energy: 3_500,
            ..Reconstructor::new()
        };
        assert_eq!(
            state.fire(),
            Some(2_500),
            "the 1,000 CF shot gate is paid before the lens's invoke"
        );
        assert!(
            state.can_afford(KILLER_LENS_ENERGY),
            "the gate leaves the killer's own 2,500 CF"
        );
        state.spend(KILLER_LENS_ENERGY);
        assert_eq!(state.energy, 0, "the kill's own energy is charged");
        let mut short = Reconstructor {
            energy: 3_499,
            ..Reconstructor::new()
        };
        assert_eq!(short.fire(), Some(2_499));
        assert!(
            !short.can_afford(KILLER_LENS_ENERGY),
            "3,500 CF total is the exact price: one CF short cannot fire"
        );
    }

    #[test]
    fn the_killer_stops_at_a_solid_sight_and_lets_air_pass() {
        assert!(
            killer_stop(false),
            "invoke returns true for a non-air block, even when no entity was hurt"
        );
        assert!(
            !killer_stop(true),
            "an air sight returns false, so the beam keeps walking"
        );
    }

    #[test]
    fn a_disenchanting_lens_is_accepted_by_the_slot_and_selects_its_effect() {
        assert_eq!(
            LENS_OF_DISENCHANTING, "actuallyadditions:lens_of_disenchanting",
            "ActuallyItems.LENS_OF_DISENCHANTING (ActuallyItems.java:121)"
        );
        assert!(
            lens_slot_accepts(None, LENS_OF_DISENCHANTING),
            "the disenchanting lens is an ILensItem, so the empty slot accepts it"
        );
        assert_eq!(
            LensEffect::of(LENS_OF_DISENCHANTING),
            LensEffect::Disenchanting,
            "its getLens() is LensDisenchanting, not the default conversion"
        );
    }

    #[test]
    fn the_disenchanting_lens_costs_250000_cf_and_reaches_five_blocks() {
        assert_eq!(
            DISENCHANTING_LENS_ENERGY, 250_000,
            "LensDisenchanting.ENERGY_USE"
        );
        assert_eq!(
            LensEffect::Disenchanting.distance(),
            5,
            "LensDisenchanting.getDistance"
        );
        let mut state = Reconstructor {
            energy: 251_000,
            ..Reconstructor::new()
        };
        assert_eq!(
            state.fire(),
            Some(250_000),
            "the 1,000 CF gate leaves exactly the lens's own 250,000 CF price"
        );
        assert!(
            state.can_afford(DISENCHANTING_LENS_ENERGY),
            "a 251,000 CF charge can pay the disenchant"
        );
        state.spend(DISENCHANTING_LENS_ENERGY);
        assert_eq!(state.energy, 0, "the disenchant's own energy is charged");
        let mut short = Reconstructor {
            energy: 250_999,
            ..Reconstructor::new()
        };
        assert_eq!(short.fire(), Some(249_999));
        assert!(
            !short.can_afford(DISENCHANTING_LENS_ENERGY),
            "251,000 CF is the exact charge: one CF short cannot disenchant"
        );
    }

    #[test]
    fn the_disenchanting_beam_stops_only_when_a_disenchant_happened() {
        assert!(
            disenchanting_stop(true),
            "invoke returns true only on a successful disenchant, so the beam stops"
        );
        assert!(
            !disenchanting_stop(false),
            "an empty cell (or an unaffordable one) returns false, so the beam walks on"
        );
    }

    #[test]
    fn only_the_first_enchantment_moves_and_the_rest_stay() {
        let entries = vec![
            ("minecraft:sharpness".to_owned(), 1),
            ("minecraft:looting".to_owned(), 2),
        ];
        let ((id, level), rest) =
            disenchant_split(&entries).expect("an enchanted item has a first entry");
        assert_eq!(
            id, "minecraft:sharpness",
            "enchantments' first key in order"
        );
        assert_eq!(level, 1, "the first enchantment's level");
        assert_eq!(
            rest,
            vec![("minecraft:looting".to_owned(), 2)],
            "every other enchantment stays on the item"
        );
        assert!(
            disenchant_split(&[]).is_none(),
            "an item with no enchantments cannot be disenchanted"
        );
    }
}

// ---- slice 19 (0.2.20): the Empowerer -----------------------------------------------------

#[allow(dead_code)]
fn restonia_recipe() -> EmpoweringRecipe {
    EmpoweringRecipe {
        output: "actuallyadditions:empowered_restonia_crystal".to_owned(),
        output_count: 1,
        base: vec!["actuallyadditions:restonia_crystal".to_owned()],
        modifiers: vec![
            vec!["#c:dyes/red".to_owned()],
            vec!["minecraft:nether_brick".to_owned()],
            vec!["#c:dusts/redstone".to_owned()],
            vec!["minecraft:brick".to_owned()],
        ],
        energy_per_stand: 5_000,
        time: 50,
    }
}

#[test]
fn the_empowerer_recipe_matches_every_modifier_once_for_four_distinct_but_any_order() {
    let recipe = restonia_recipe();
    let stands = [
        Some("minecraft:brick"),
        Some("minecraft:nether_brick"),
        Some("#c:dyes/red"),
        Some("#c:dusts/redstone"),
    ];
    assert!(
        recipe.matches("actuallyadditions:restonia_crystal", &stands),
        "the four modifiers in any stand order match (upstream walks the unused list)"
    );
    let repeated = [Some("minecraft:brick"); 4];
    assert!(
        !recipe.matches("actuallyadditions:restonia_crystal", &repeated),
        "four of the same modifier match one slot only, so the recipe must not match"
    );
    let mut missing = stands;
    missing[3] = None;
    assert!(
        !recipe.matches("actuallyadditions:restonia_crystal", &missing),
        "an empty stand means no recipe (upstream returns false on any empty stand)"
    );
    assert!(
        !recipe.matches("minecraft:bone", &stands),
        "the base item must be the recipe's own base"
    );
}

#[test]
fn the_carried_empowering_recipe_matches_when_its_tags_accept_their_members() {
    // The jar's restonia row is tag, item, tag, item (`EmpoweringRecipeGenerator`):
    // modifier 0 is `#c:dyes/red`, modifier 2 is `#c:dusts/redstone`. The accepts closure
    // stands in for the host's `Ingredient.test`, which accepts a tag's members.
    let recipe = carried_empowering_recipes()
        .into_iter()
        .next()
        .expect("the carried table holds the restonia recipe");
    let stands = [
        Some("minecraft:brick"),
        Some("minecraft:nether_brick"),
        Some("minecraft:red_dye"),
        Some("minecraft:redstone"),
    ];
    assert!(
        !recipe.matches("actuallyadditions:restonia_crystal", &stands),
        "bare id equality compares the tag strings themselves against real item ids"
    );
    let accepts = |modifier: usize, _stand: usize, id: &str| match modifier {
        0 => id == "minecraft:red_dye",
        2 => id == "minecraft:redstone",
        _ => recipe.modifiers[modifier].iter().any(|entry| entry == id),
    };
    assert!(
        recipe.matches_accepting("actuallyadditions:restonia_crystal", &stands, &accepts),
        "with its tag modifiers accepting their members, the carried recipe matches the \
         four stand items the rig places"
    );
}

#[test]
fn the_enori_empowering_row_matches_with_its_own_tags() {
    // The jar's enori row: base `enori_crystal`; modifiers `#c:dyes/gray`, snowball,
    // stone button, `#c:cobblestones` (`EmpoweringRecipeGenerator`). The accepts closure
    // stands in for the host's `Ingredient.test`, which accepts a tag's members - here a
    // cobblestone member that is not the tag's first value proves membership, not equality.
    let recipes = carried_empowering_recipes();
    let enori = recipes
        .iter()
        .find(|recipe| recipe.output == "actuallyadditions:empowered_enori_crystal")
        .expect("the carried table holds the enori recipe");
    assert_eq!(
        enori.base,
        vec!["actuallyadditions:enori_crystal".to_owned()],
        "the jar's base is the plain enori crystal"
    );
    assert_eq!(enori.energy_per_stand, 5_000);
    assert_eq!(enori.time, 50);
    let stands = [
        Some("minecraft:gray_dye"),
        Some("minecraft:snowball"),
        Some("minecraft:stone_button"),
        Some("minecraft:mossy_cobblestone"),
    ];
    let accepts = |modifier: usize, _stand: usize, id: &str| match modifier {
        0 => id == "minecraft:gray_dye",
        3 => matches!(
            id,
            "minecraft:cobblestone"
                | "minecraft:mossy_cobblestone"
                | "minecraft:cobbled_deepslate"
                | "minecraft:infested_cobblestone"
        ),
        _ => enori.modifiers[modifier].iter().any(|entry| entry == id),
    };
    assert!(
        enori.matches_accepting("actuallyadditions:enori_crystal", &stands, &accepts),
        "the enori row matches its base and the four modifier items"
    );
    assert!(
        !enori.matches_accepting("actuallyadditions:restonia_crystal", &stands, &accepts),
        "the base item separates the two carried rows"
    );
    let restonia = recipes
        .iter()
        .find(|recipe| recipe.output == "actuallyadditions:empowered_restonia_crystal")
        .expect("the restonia row stays carried");
    assert!(
        !restonia.matches_accepting("actuallyadditions:enori_crystal", &stands, &accepts),
        "the enori ring must not match the restonia row"
    );
}

#[test]
fn the_diamatine_empowering_row_repeats_a_modifier_and_needs_two_stands_for_it() {
    // The jar's diamatine row: base `diamatine_crystal`; modifiers
    // `#c:dyes/light_blue`, clay ball, clay ball, clay - the first carried row
    // that lists one modifier twice. The greedy walk claims one modifier slot
    // per stand, so both clay balls are needed, and one clay ball is not enough.
    let recipes = carried_empowering_recipes();
    let diamatine = recipes
        .iter()
        .find(|recipe| recipe.output == "actuallyadditions:empowered_diamatine_crystal")
        .expect("the carried table holds the diamatine recipe");
    assert_eq!(
        diamatine.base,
        vec!["actuallyadditions:diamatine_crystal".to_owned()],
        "the jar's base is the plain diamatine crystal"
    );
    assert_eq!(diamatine.energy_per_stand, 5_000);
    assert_eq!(diamatine.time, 50);
    let accepts = |modifier: usize, _stand: usize, id: &str| match modifier {
        0 => id == "minecraft:light_blue_dye",
        _ => diamatine.modifiers[modifier]
            .iter()
            .any(|entry| entry == id),
    };
    let stands = [
        Some("minecraft:light_blue_dye"),
        Some("minecraft:clay_ball"),
        Some("minecraft:clay_ball"),
        Some("minecraft:clay"),
    ];
    assert!(
        diamatine.matches_accepting("actuallyadditions:diamatine_crystal", &stands, &accepts),
        "the row matches with a clay ball on two different stands"
    );
    let one_ball = [
        Some("minecraft:light_blue_dye"),
        Some("minecraft:clay_ball"),
        Some("minecraft:clay"),
        Some("minecraft:clay"),
    ];
    assert!(
        !diamatine.matches_accepting("actuallyadditions:diamatine_crystal", &one_ball, &accepts),
        "one clay ball claims one slot; the second clay slot stays unclaimed, so the row must not match"
    );
}

#[test]
fn the_palis_empowering_row_repeats_a_modifier_three_times() {
    // The jar's palis row: base `palis_crystal`; modifiers
    // `#c:dyes/cyan`, prismarine shard, prismarine shard, prismarine shard - the
    // first carried row that lists one modifier three times. The greedy walk
    // claims one modifier slot per stand, so three stands must hold the shard.
    let recipes = carried_empowering_recipes();
    let palis = recipes
        .iter()
        .find(|recipe| recipe.output == "actuallyadditions:empowered_palis_crystal")
        .expect("the carried table holds the palis recipe");
    assert_eq!(
        palis.base,
        vec!["actuallyadditions:palis_crystal".to_owned()],
        "the jar's base is the plain palis crystal"
    );
    assert_eq!(palis.energy_per_stand, 5_000);
    assert_eq!(palis.time, 50);
    let accepts = |modifier: usize, _stand: usize, id: &str| match modifier {
        0 => id == "minecraft:cyan_dye",
        _ => palis.modifiers[modifier].iter().any(|entry| entry == id),
    };
    let three_shards = [
        Some("minecraft:cyan_dye"),
        Some("minecraft:prismarine_shard"),
        Some("minecraft:prismarine_shard"),
        Some("minecraft:prismarine_shard"),
    ];
    assert!(
        palis.matches_accepting("actuallyadditions:palis_crystal", &three_shards, &accepts),
        "the row matches with a prismarine shard on three different stands"
    );
    let two_shards = [
        Some("minecraft:cyan_dye"),
        Some("minecraft:prismarine_shard"),
        Some("minecraft:prismarine_shard"),
        Some("minecraft:brick"),
    ];
    assert!(
        !palis.matches_accepting("actuallyadditions:palis_crystal", &two_shards, &accepts),
        "two shards claim two slots; the third shard slot stays unclaimed, so the row must not match"
    );
}

#[test]
fn the_emeradic_empowering_row_mixes_plain_items_and_tags() {
    // The jar's emeradic row: base `emeradic_crystal`; modifiers
    // `#c:dyes/lime`, short grass, `#minecraft:saplings`, `#c:slimeballs` - the
    // first carried row whose tag modifiers outnumber its plain items, and the
    // first to name a vanilla tag (`minecraft:saplings`, not a `c:` one).
    let recipes = carried_empowering_recipes();
    let emeradic = recipes
        .iter()
        .find(|recipe| recipe.output == "actuallyadditions:empowered_emeradic_crystal")
        .expect("the carried table holds the emeradic recipe");
    assert_eq!(
        emeradic.base,
        vec!["actuallyadditions:emeradic_crystal".to_owned()],
        "the jar's base is the plain emeradic crystal"
    );
    assert_eq!(emeradic.energy_per_stand, 5_000);
    assert_eq!(emeradic.time, 50);
    assert_eq!(
        emeradic.modifiers,
        vec![
            vec!["#c:dyes/lime".to_owned()],
            vec!["minecraft:short_grass".to_owned()],
            vec!["#minecraft:saplings".to_owned()],
            vec!["#c:slimeballs".to_owned()],
        ],
        "the jar's modifier list, in its own order"
    );
    let accepts = |modifier: usize, _stand: usize, id: &str| match modifier {
        0 => id == "minecraft:lime_dye",
        // Two different saplings prove membership of the vanilla tag, not equality.
        2 => matches!(id, "minecraft:oak_sapling" | "minecraft:birch_sapling"),
        3 => id == "minecraft:slime_ball",
        _ => emeradic.modifiers[modifier].iter().any(|entry| entry == id),
    };
    let ring = [
        Some("minecraft:lime_dye"),
        Some("minecraft:short_grass"),
        Some("minecraft:oak_sapling"),
        Some("minecraft:slime_ball"),
    ];
    assert!(
        emeradic.matches_accepting("actuallyadditions:emeradic_crystal", &ring, &accepts),
        "the row matches its base and the four modifier items"
    );
    let swapped = [
        Some("minecraft:lime_dye"),
        Some("minecraft:short_grass"),
        Some("minecraft:birch_sapling"),
        Some("minecraft:stick"),
    ];
    assert!(
        !emeradic.matches_accepting("actuallyadditions:emeradic_crystal", &swapped, &accepts),
        "a stick is neither a sapling nor a slimeball, so a modifier slot stays unclaimed"
    );
}

#[test]
fn the_void_empowering_row_keys_on_vanilla_coals_and_stones() {
    // The jar's void row: base `void_crystal`; modifiers
    // `#c:dyes/black`, `#minecraft:coals`, flint, `#c:stones` - the first
    // carried row that names two vanilla tags (`minecraft:coals` here,
    // `minecraft:saplings` in the emeradic row).
    let recipes = carried_empowering_recipes();
    let void = recipes
        .iter()
        .find(|recipe| recipe.output == "actuallyadditions:empowered_void_crystal")
        .expect("the carried table holds the void recipe");
    assert_eq!(
        void.base,
        vec!["actuallyadditions:void_crystal".to_owned()],
        "the jar's base is the plain void crystal"
    );
    assert_eq!(void.energy_per_stand, 5_000);
    assert_eq!(void.time, 50);
    assert_eq!(
        void.modifiers,
        vec![
            vec!["#c:dyes/black".to_owned()],
            vec!["#minecraft:coals".to_owned()],
            vec!["minecraft:flint".to_owned()],
            vec!["#c:stones".to_owned()],
        ],
        "the jar's modifier list, in its own order"
    );
    let accepts = |modifier: usize, _stand: usize, id: &str| match modifier {
        0 => id == "minecraft:black_dye",
        // Both members of the game's `minecraft:coals` prove it is a tag.
        1 => matches!(id, "minecraft:coal" | "minecraft:charcoal"),
        3 => matches!(id, "minecraft:stone" | "minecraft:deepslate"),
        _ => void.modifiers[modifier].iter().any(|entry| entry == id),
    };
    let ring = [
        Some("minecraft:black_dye"),
        Some("minecraft:coal"),
        Some("minecraft:flint"),
        Some("minecraft:stone"),
    ];
    assert!(
        void.matches_accepting("actuallyadditions:void_crystal", &ring, &accepts),
        "the row matches its base and the four modifier items"
    );
    let swapped = [
        Some("minecraft:black_dye"),
        Some("minecraft:coal"),
        Some("minecraft:stick"),
        Some("minecraft:stone"),
    ];
    assert!(
        !void.matches_accepting("actuallyadditions:void_crystal", &swapped, &accepts),
        "a stick is not the flint modifier, so a slot stays unclaimed"
    );
}

#[test]
fn the_empowerer_spends_five_thousand_over_fifty_ticks_from_each_of_four_stands() {
    let recipe = restonia_recipe();
    assert_eq!(
        recipe.energy_per_tick(),
        100,
        "5000 / 50 per stand each tick"
    );
    assert_eq!(
        recipe.total_energy(),
        20_000,
        "100 FE x 50 ticks x 4 stands"
    );
    let stands = [
        Some("minecraft:brick"),
        Some("minecraft:nether_brick"),
        Some("#c:dyes/red"),
        Some("#c:dusts/redstone"),
    ];
    let mut machine = Empowerer::default();
    let mut pay = [false; 4];
    let energies = [100, 100, 100, 100];
    for _ in 0..49 {
        let pairs: [(Option<String>, i32); 4] =
            std::array::from_fn(|i| (stands[i].map(str::to_owned), energies[i]));
        assert_eq!(
            machine.tick(Some(&recipe), &pairs, &mut pay),
            EmpowerStep::Working,
            "the timer advances while every stand pays its 100 FE"
        );
    }
    let pairs: [(Option<String>, i32); 4] =
        std::array::from_fn(|i| (stands[i].map(str::to_owned), energies[i]));
    assert_eq!(
        machine.tick(Some(&recipe), &pairs, &mut pay),
        EmpowerStep::Finished,
        "the fiftieth tick finishes the crystal"
    );
    assert_eq!(
        machine.base,
        Some("actuallyadditions:empowered_restonia_crystal".to_owned()),
        "the base item is replaced by the output"
    );
}

#[test]
fn a_starved_stand_holds_the_empowerers_timer() {
    let recipe = restonia_recipe();
    let stands = [
        Some("minecraft:brick"),
        Some("minecraft:nether_brick"),
        Some("#c:dyes/red"),
        Some("#c:dusts/redstone"),
    ];
    // One stand holds 99 FE: 1 short of its 100 FE share.
    let energies = [100, 100, 99, 100];
    let mut machine = Empowerer::default();
    let mut pay = [false; 4];
    let pairs: [(Option<String>, i32); 4] =
        std::array::from_fn(|i| (stands[i].map(str::to_owned), energies[i]));
    assert_eq!(
        machine.tick(Some(&recipe), &pairs, &mut pay),
        EmpowerStep::Starved,
        "a stand that cannot pay its share holds the whole machine (hasPower == false)"
    );
    assert_eq!(
        machine.process_time, 0,
        "a starved tick does not advance the timer"
    );
    assert_eq!(
        pay,
        [true, true, false, true],
        "the payable stands are reported so the glue can drain only when it paid"
    );
}

#[test]
fn no_matching_recipe_resets_the_empowerer() {
    let mut machine = Empowerer {
        base: Some("actuallyadditions:restonia_crystal".to_owned()),
        process_time: 17,
        current_recipe: Some("actuallyadditions:empowered_restonia_crystal".to_owned()),
    };
    let pairs: [(Option<String>, i32); 4] = std::array::from_fn(|_| (None, 80_000));
    let mut pay = [false; 4];
    assert_eq!(
        machine.tick(None, &pairs, &mut pay),
        EmpowerStep::Idle,
        "no recipe is upstream's else branch"
    );
    assert_eq!(machine.process_time, 0, "the timer resets");
    assert_eq!(
        machine.current_recipe, None,
        "the current recipe is cleared"
    );
}

#[test]
fn the_four_stands_sit_three_blocks_out_in_direction_order() {
    assert_eq!(
        empowerer_stand_offsets(),
        [[0, 0, 3], [-3, 0, 0], [0, 0, -3], [3, 0, 0]],
        "south, west, north, east at three blocks, as getNearbyStands walks from2DDataValue"
    );
    assert_eq!(DISPLAY_STAND_CAPACITY, 80_000);
    assert_eq!(DISPLAY_STAND_MAX_INSERT, 1_000);
}

#[test]
fn a_restored_empowerer_clamps_its_timer() {
    assert_eq!(
        restored_empowerer(-9).process_time,
        0,
        "a negative timer is zero"
    );
    assert_eq!(
        restored_empowerer(17).process_time,
        17,
        "a live timer survives"
    );
    assert_eq!(
        restored_empowerer(17).current_recipe,
        None,
        "re-matched on the first tick"
    );
}
#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(json: &str) -> CrushingRecipe {
        CrushingRecipe::parse("actuallyadditions:crushing/test", json).unwrap()
    }

    const COAL_ORE: &str = r#"{
        "type": "actuallyadditions:crushing",
        "ingredient": { "item": "minecraft:coal_ore" },
        "result": [ { "result": { "count": 3, "id": "minecraft:coal" } } ]
    }"#;

    const GRAVEL: &str = r#"{
        "type": "actuallyadditions:crushing",
        "ingredient": { "item": "minecraft:gravel" },
        "result": [
            { "result": { "count": 1, "id": "minecraft:flint" } },
            { "chance": 0.5, "result": { "count": 1, "id": "minecraft:flint" } }
        ]
    }"#;

    #[test]
    fn a_parsed_recipe_keeps_its_id_and_results_in_file_order() {
        let recipe = recipe(COAL_ORE);
        assert_eq!(recipe.id, "actuallyadditions:crushing/test");
        assert_eq!(
            recipe.results,
            vec![CrushResult {
                item: "minecraft:coal".into(),
                count: 3,
                chance: 1.0
            }]
        );
        assert_eq!(
            recipe.ingredient,
            Json::String("minecraft:coal_ore".into()),
            "the ingredient is read in the same pass as the results"
        );
        assert_eq!(recipe.ingredient.to_string(), r#""minecraft:coal_ore""#);
        assert!(recipe.bonus().is_none());
    }

    #[test]
    fn a_missing_chance_defaults_to_certain_and_the_second_is_the_chance_one() {
        let recipe = recipe(GRAVEL);
        assert_eq!(recipe.guaranteed().chance, 1.0);
        let bonus = recipe.bonus().expect("gravel has a second result");
        assert_eq!(bonus.item, "minecraft:flint");
        assert_eq!(bonus.chance, 0.5);
    }

    #[test]
    fn a_broken_recipe_is_refused_with_the_reason() {
        assert_eq!(
            CrushingRecipe::parse("x:y", r#"{"result": []}"#),
            Err(RecipeError::MissingIngredient)
        );
        assert_eq!(
            CrushingRecipe::parse("x:y", r#"{"ingredient": {"item": "minecraft:stone"}}"#),
            Err(RecipeError::MissingResult)
        );
        assert_eq!(
            CrushingRecipe::parse(
                "x:y",
                r#"{"ingredient": {"item": "minecraft:stone"},
                    "result": [{"result": {"id": "minecraft:sand", "count": 1}},
                               {"result": {"id": "minecraft:sand", "count": 1}},
                               {"result": {"id": "minecraft:sand", "count": 1}}]}"#
            ),
            Err(RecipeError::TooManyResults)
        );
        assert_eq!(
            CrushingRecipe::parse(
                "x:y",
                r#"{"ingredient": {"item": "minecraft:stone"},
                    "result": [{"result": {"count": 1}}]}"#
            ),
            Err(RecipeError::BadResult)
        );
        assert_eq!(
            CrushingRecipe::parse(
                "x:y",
                r#"{"ingredient": {"item": "minecraft:stone"},
                    "result": [{"result": {"id": "minecraft:sand", "count": 1},
                                "chance": 1.5}]}"#
            ),
            Err(RecipeError::BadChance)
        );
    }

    #[test]
    fn the_generator_makes_twenty_a_tick_while_burning() {
        let mut generator = Generator::new();
        assert_eq!(generator.tick(), 0, "no fuel, no energy");
        assert!(generator.load_fuel(1600));
        assert_eq!(generator.tick(), 20);
        assert_eq!(generator.energy, 20);
        assert_eq!(generator.burn, 1599);
    }

    #[test]
    fn the_generator_stops_fueling_while_it_burns_is_powered_or_full() {
        let mut generator = Generator::new();
        assert!(generator.wants_fuel(false));
        assert!(!generator.wants_fuel(true), "redstone stops refuelling");
        assert!(generator.load_fuel(1600));
        assert!(!generator.wants_fuel(false), "still burning");
        assert!(!generator.load_fuel(1600), "no second item while burning");

        let full = Generator {
            energy: GENERATOR_CAPACITY,
            ..Generator::new()
        };
        assert!(!full.wants_fuel(false), "a full buffer takes no fuel");
    }

    #[test]
    fn a_full_generator_burns_without_storing_more() {
        let mut generator = Generator {
            energy: GENERATOR_CAPACITY - 5,
            burn: 2,
            burn_max: 2,
        };
        assert_eq!(generator.tick(), 5);
        assert_eq!(generator.energy, GENERATOR_CAPACITY);
        assert_eq!(generator.burn, 1);
        assert_eq!(generator.tick(), 0, "the cap eats the production");
        assert_eq!(generator.energy, GENERATOR_CAPACITY);
    }

    #[test]
    fn a_non_fuel_item_has_no_burn_time_and_loads_nothing() {
        assert!(!is_fuel(0));
        assert!(is_fuel(1600));
        let mut generator = Generator::new();
        assert!(!generator.load_fuel(0));
        assert_eq!(generator, Generator::new());
    }

    #[test]
    fn the_comparator_follows_the_buffer_in_fifteen_steps() {
        assert_eq!(comparator_strength(0, GENERATOR_CAPACITY), 0);
        assert_eq!(
            comparator_strength(GENERATOR_CAPACITY, GENERATOR_CAPACITY),
            15
        );
        assert_eq!(comparator_strength(30_000, GENERATOR_CAPACITY), 7);
        assert_eq!(
            comparator_strength(GENERATOR_CAPACITY * 2, GENERATOR_CAPACITY),
            15,
            "a stale over-capacity read still answers 15"
        );
    }

    #[test]
    fn each_machine_reports_its_own_comparator_formula() {
        // The two 60,000 machines scale into fifteen steps; at 30,000 FE that is 7, while the
        // reconstructor's 20,000-CF step gives 1. A single shared formula would fail here.
        assert_eq!(
            ComparatorMachine::from_block("actuallyadditions:coal_generator"),
            Some(ComparatorMachine::Generator)
        );
        assert_eq!(
            ComparatorMachine::from_block("actuallyadditions:crusher"),
            Some(ComparatorMachine::Crusher)
        );
        assert_eq!(
            ComparatorMachine::from_block("actuallyadditions:atomic_reconstructor"),
            Some(ComparatorMachine::Reconstructor)
        );
        assert_eq!(ComparatorMachine::from_block("minecraft:stone"), None);
        assert_eq!(analog_strength(ComparatorMachine::Generator, 0), 0);
        assert_eq!(analog_strength(ComparatorMachine::Generator, 30_000), 7);
        assert_eq!(analog_strength(ComparatorMachine::Generator, 60_000), 15);
        assert_eq!(analog_strength(ComparatorMachine::Crusher, 12_000), 3);
        assert_eq!(analog_strength(ComparatorMachine::Crusher, 30_000), 7);
        assert_eq!(analog_strength(ComparatorMachine::Reconstructor, 19_999), 0);
        assert_eq!(analog_strength(ComparatorMachine::Reconstructor, 30_000), 1);
        assert_eq!(
            analog_strength(ComparatorMachine::Reconstructor, 300_000),
            15
        );
        assert_eq!(
            analog_strength(ComparatorMachine::Generator, 90_000),
            15,
            "a stale over-capacity read still answers 15"
        );
        assert_eq!(analog_strength(ComparatorMachine::Reconstructor, -5), 0);
    }

    #[test]
    fn energy_clamps_to_the_buffer() {
        assert_eq!(clamp_energy(-1, 100), 0);
        assert_eq!(clamp_energy(40, 100), 40);
        assert_eq!(clamp_energy(140, 100), 100);
    }

    #[test]
    fn an_output_fits_only_an_empty_slot_or_the_same_item_with_room() {
        let result = CrushResult {
            item: "minecraft:coal".into(),
            count: 3,
            chance: 1.0,
        };
        assert!(output_fits(None, &result, 64));
        assert!(output_fits(Some(("minecraft:coal", 61)), &result, 64));
        assert!(!output_fits(Some(("minecraft:coal", 62)), &result, 64));
        assert!(!output_fits(Some(("minecraft:stone", 0)), &result, 64));
    }

    #[test]
    fn a_second_result_needs_room_in_the_other_slot() {
        let recipe = recipe(GRAVEL);
        let fits = |slot| output_fits(slot, recipe.guaranteed(), 64);
        assert!(can_crush(&recipe, None, None, |_| 64));
        assert!(
            can_crush(&recipe, Some(("minecraft:flint", 0)), None, |_| 64),
            "slot one holds flint with room"
        );
        assert!(
            !can_crush(&recipe, None, Some(("minecraft:stone", 0)), |_| 64),
            "a stone in the bonus slot stops the operation"
        );
        assert!(!fits(Some(("minecraft:stone", 0))));
    }

    #[test]
    fn one_operation_costs_four_thousand_and_takes_a_hundred_ticks() {
        let mut crusher = Crusher {
            energy: 4_000,
            progress: 0,
        };
        for tick in 1..=CRUSHER_TICKS {
            let step = crusher.tick(true);
            if tick < CRUSHER_TICKS {
                assert_eq!(step, Step::Working, "tick {tick}");
            } else {
                assert_eq!(step, Step::Finished, "tick {tick}");
            }
        }
        assert_eq!(crusher.energy, 0);
        assert_eq!(crusher.progress, 0);
    }

    #[test]
    fn a_starved_crusher_keeps_its_progress_and_an_idle_one_resets() {
        let mut crusher = Crusher {
            energy: CRUSHER_ENERGY_PER_TICK,
            progress: 0,
        };
        assert_eq!(crusher.tick(true), Step::Working);
        assert_eq!(crusher.progress, 1);
        assert_eq!(crusher.tick(true), Step::Starved);
        assert_eq!(crusher.progress, 1, "upstream keeps the timer while short");
        crusher.energy = CRUSHER_ENERGY_PER_TICK;
        assert_eq!(crusher.tick(false), Step::Idle);
        assert_eq!(crusher.progress, 0, "no work resets the timer");
    }

    #[test]
    fn the_bonus_roll_is_inclusive_like_upstream() {
        let gravel = recipe(GRAVEL);
        assert_eq!(
            bonus_for(&gravel, 0.5).map(|r| r.item.as_str()),
            Some("minecraft:flint")
        );
        assert!(bonus_for(&gravel, 0.500_1).is_none());
        assert!(bonus_for(&gravel, 0.0).is_some());
        assert!(
            bonus_for(&recipe(COAL_ORE), 0.0).is_none(),
            "a single-result recipe never rolls"
        );
    }

    #[test]
    fn a_restored_generator_is_clamped_into_its_buffer_and_burn() {
        assert_eq!(
            restored_generator(1_940, 1_503, 1_600),
            Generator {
                energy: 1_940,
                burn: 1_503,
                burn_max: 1_600
            },
            "a machine broken mid-burn comes back exactly as it was"
        );
        assert_eq!(
            restored_generator(70_000, -5, 1_600),
            Generator {
                energy: GENERATOR_CAPACITY,
                burn: 0,
                burn_max: 1_600
            },
            "a stale buffer clamps to capacity and a negative burn is empty"
        );
        assert_eq!(
            restored_generator(100, 2_000, 1_600),
            Generator {
                energy: 100,
                burn: 1_600,
                burn_max: 1_600
            },
            "a burn past its own maximum would burn longer than its fuel allows"
        );
        assert_eq!(
            restored_generator(0, 5, 0),
            Generator::new(),
            "burn without a maximum is no burn"
        );
    }

    // The ore's generation (0.2.5; folder fixed in 0.2.42). The carried `worldgen/feature` and
    // `placed_feature` only generate when a biome modifier attaches them, and 1.3.26's own
    // `add_black_quartz.json` names `actuallyadditions:bool_config_feature_modifier`, a type the
    // pin does not read. The port declares the same addition itself, so these pin the fields the
    // SDK's `declare_biome_modifier` refuses when they are wrong (an id outside the mod's
    // namespace, a name that is not namespaced, a step vanilla does not have, an empty list).
    #[test]
    fn the_black_quartz_ore_generates_in_the_overworlds_underground_ores_step() {
        let generation = black_quartz_ore_generation();
        assert_eq!(generation.id, "add_black_quartz");
        assert_eq!(generation.feature, "actuallyadditions:ore_black_quartz");
        assert_eq!(generation.step, "underground_ores");
        assert_eq!(generation.biomes, &["#minecraft:is_overworld"]);
    }

    #[test]
    fn the_modifier_names_namespaced_ids_and_a_vanilla_generation_step() {
        let generation = black_quartz_ore_generation();
        assert!(
            is_namespaced(generation.feature),
            "feature {:?} is not namespaced",
            generation.feature
        );
        assert!(
            VANILLA_GENERATION_STEPS.contains(&generation.step),
            "step {:?} is not one of vanilla's",
            generation.step
        );
        for biome in generation.biomes {
            let id = biome.strip_prefix('#').unwrap_or(biome);
            assert!(
                is_namespaced(id),
                "biome {biome:?} is neither an id nor a #tag"
            );
        }
    }

    #[test]
    fn a_name_without_a_namespace_is_refused() {
        assert!(is_namespaced("actuallyadditions:black_quartz_ore"));
        assert!(is_namespaced(
            "#minecraft:is_overworld".trim_start_matches('#')
        ));
        assert!(!is_namespaced("black_quartz_ore"));
        assert!(!is_namespaced(":black_quartz_ore"));
        assert!(!is_namespaced("actuallyadditions:"));
    }

    #[test]
    fn a_restored_crusher_cannot_start_at_the_end_of_an_operation() {
        assert_eq!(
            restored_crusher(3_600, 50),
            Crusher {
                energy: 3_600,
                progress: 50
            }
        );
        assert_eq!(
            restored_crusher(70_000, 120),
            Crusher {
                energy: CRUSHER_CAPACITY,
                progress: CRUSHER_TICKS - 1
            },
            "progress starts before the tick that would finish, never at or past it"
        );
        assert_eq!(restored_crusher(-1, -3), Crusher::new());
    }

    #[test]
    fn the_double_crusher_uses_the_artefact_hundred_and_fifty_tick_duration() {
        let mut machine = DoubleCrusher {
            energy: 12_000,
            ..DoubleCrusher::default()
        };
        assert_eq!(DOUBLE_CRUSHER_TICKS, 150);
        // Both tracks run in parallel and share the one 40 FE/tick buffer.
        let mut finished = (Step::Working, Step::Working);
        for tick in 0..DOUBLE_CRUSHER_TICKS {
            finished = machine.tick(true, true);
            if tick + 1 < DOUBLE_CRUSHER_TICKS {
                assert_eq!(finished, (Step::Working, Step::Working));
            }
        }
        assert_eq!(finished, (Step::Finished, Step::Finished));
        assert_eq!(machine.energy, 0, "two tracks x 150 ticks x 40 FE");
        assert_eq!(machine.first, 0);
        assert_eq!(machine.second, 0);
    }

    #[test]
    fn the_double_crusher_starves_the_second_track_after_the_first_spends() {
        let mut machine = DoubleCrusher {
            energy: 40,
            ..DoubleCrusher::default()
        };
        // 40 FE is enough for exactly one track's tick; track two sees 0.
        assert_eq!(machine.tick(true, true), (Step::Working, Step::Starved));
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.first, 1);
        assert_eq!(machine.second, 0);
        // A track with no work resets its timer while the other keeps it.
        assert_eq!(machine.tick(false, true), (Step::Idle, Step::Starved));
        assert_eq!(machine.first, 0);
    }

    #[test]
    fn the_auto_split_rule_carries_the_artefacts_halving_and_room_gate() {
        assert_eq!(auto_split(0, 4, false, 64), Some((2, 2)));
        assert_eq!(auto_split(4, 0, false, 64), Some((2, 2)));
        assert_eq!(auto_split(0, 1, false, 64), None, "one item is not split");
        assert_eq!(
            auto_split(3, 1, true, 64),
            Some((2, 2)),
            "odd keeps in slot 0"
        );
        assert_eq!(
            auto_split(3, 2, true, 64),
            None,
            "a difference of one is even"
        );
        assert_eq!(auto_split(64, 1, true, 64), Some((33, 32)));
        assert_eq!(auto_split(64, 64, true, 64), None, "no room in either slot");
        assert_eq!(
            auto_split(8, 2, false, 64),
            None,
            "different items never split"
        );
    }

    #[test]
    fn a_restored_double_crusher_clamps_both_timers_and_the_buffer() {
        assert_eq!(
            restored_double_crusher(70_000, 149, 150),
            DoubleCrusher {
                energy: CRUSHER_CAPACITY,
                first: 149,
                second: DOUBLE_CRUSHER_TICKS - 1,
                auto_split: false,
            }
        );
        assert_eq!(
            restored_double_crusher(-5, -1, -2),
            DoubleCrusher::default(),
            "a negative buffer or timer restores an empty machine"
        );
        assert_eq!(restored_double_crusher(-5, -1, 4).second, 4);
    }

    #[test]
    fn the_powered_furnace_uses_eighty_ticks_and_two_tracks() {
        let mut machine = PoweredFurnace {
            energy: 4_000,
            ..PoweredFurnace::default()
        };
        assert_eq!(POWERED_FURNACE_TICKS, 80);
        let mut finished = (Step::Working, Step::Working);
        for tick in 0..POWERED_FURNACE_TICKS {
            finished = machine.tick(true, true);
            if tick + 1 < POWERED_FURNACE_TICKS {
                assert_eq!(finished, (Step::Working, Step::Working));
            }
        }
        assert_eq!(finished, (Step::Finished, Step::Finished));
        assert_eq!(machine.energy, 0, "two tracks x 80 ticks x 25 FE");
        assert_eq!(machine.first, 0);
        assert_eq!(machine.second, 0);
    }

    #[test]
    fn the_powered_furnace_shares_one_twenty_five_fe_buffer() {
        let mut machine = PoweredFurnace {
            energy: 25,
            ..PoweredFurnace::default()
        };
        // 25 FE is exactly one track's tick; track two sees the empty buffer.
        assert_eq!(machine.tick(true, true), (Step::Working, Step::Starved));
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.first, 1);
        assert_eq!(machine.second, 0);
        assert_eq!(machine.tick(false, true), (Step::Idle, Step::Starved));
        assert_eq!(machine.first, 0, "a track with no work resets its timer");
        assert_eq!(POWERED_FURNACE_ENERGY_USE, 25);
        assert_eq!(POWERED_FURNACE_CAPACITY, 30_000);
        assert_eq!(POWERED_FURNACE_MAX_INSERT, 150);
    }

    #[test]
    fn a_restored_powered_furnace_clamps_its_buffer_and_both_timers() {
        assert_eq!(
            restored_powered_furnace(40_000, 79, 80, true),
            PoweredFurnace {
                energy: POWERED_FURNACE_CAPACITY,
                first: 79,
                second: POWERED_FURNACE_TICKS - 1,
                auto_split: true,
            }
        );
        assert_eq!(
            restored_powered_furnace(-5, -1, -2, false),
            PoweredFurnace::default()
        );
    }

    #[test]
    fn the_canola_press_spends_35_fe_per_tick_for_30_ticks() {
        let mut press = CanolaPress {
            energy: 1_050,
            ..CanolaPress::default()
        };
        assert_eq!(CANOLA_PRESS_TICKS, 30);
        let mut finished = Step::Working;
        for tick in 0..CANOLA_PRESS_TICKS {
            finished = press.tick(true);
            if tick + 1 < CANOLA_PRESS_TICKS {
                assert_eq!(finished, Step::Working);
            }
        }
        assert_eq!(finished, Step::Finished);
        assert_eq!(press.energy, 0, "30 ticks x 35 FE");
        assert_eq!(press.progress, 0);
        assert_eq!(CANOLA_PRESS_ENERGY_USE, 35);
        assert_eq!(CANOLA_PRESS_CAPACITY, 40_000);
        assert_eq!(CANOLA_PRESS_MAX_INSERT, 100);
        assert_eq!(CANOLA_PRESS_TANK_CAPACITY_MB, 2_000);
    }

    #[test]
    fn a_canola_press_without_fe_or_work_never_fills_its_tank() {
        let mut press = CanolaPress {
            energy: 35,
            progress: 0,
            ..CanolaPress::default()
        };
        // 35 FE is one tick; a second tick with an empty buffer starves and holds the timer.
        assert_eq!(press.tick(true), Step::Working);
        assert_eq!(press.energy, 0);
        assert_eq!(press.tick(true), Step::Starved);
        assert_eq!(press.progress, 1, "a starved press holds its timer");
        // No input resets it, as upstream's `if (!recipe.isPresent()) currentProcessTime = 0`.
        assert_eq!(press.tick(false), Step::Idle);
        assert_eq!(press.progress, 0);
    }

    #[test]
    fn a_restored_canola_press_clamps_its_buffer_timer_and_tank() {
        assert_eq!(
            restored_canola_press(50_000, 30, "actuallyadditions:canola_oil", 5_000),
            CanolaPress {
                energy: CANOLA_PRESS_CAPACITY,
                progress: CANOLA_PRESS_TICKS - 1,
                fluid: "actuallyadditions:canola_oil".to_owned(),
                mb: CANOLA_PRESS_TANK_CAPACITY_MB,
            }
        );
        assert_eq!(
            restored_canola_press(-5, -1, "minecraft:empty", -1),
            CanolaPress {
                fluid: "minecraft:empty".to_owned(),
                ..CanolaPress::default()
            }
        );
    }

    #[test]
    fn a_fermenting_barrel_turns_80_mb_of_canola_oil_into_80_mb_refined_in_100_ticks() {
        let mut barrel = FermentingBarrel {
            input_fluid: "actuallyadditions:canola_oil".to_owned(),
            input_mb: 80,
            ..FermentingBarrel::default()
        };
        let mut finished = Step::Working;
        for tick in 0..100 {
            finished = barrel.tick(true, 100);
            if tick + 1 < 100 {
                assert_eq!(finished, Step::Working);
            }
        }
        assert_eq!(finished, Step::Finished);
        barrel.finish(80, "actuallyadditions:refined_canola_oil", 80);
        assert_eq!(barrel.input_mb, 0);
        assert_eq!(barrel.input_fluid, "minecraft:empty");
        assert_eq!(barrel.output_fluid, "actuallyadditions:refined_canola_oil");
        assert_eq!(barrel.output_mb, 80);
        assert_eq!(barrel.progress, 0);
        assert_eq!(FERMENTING_BARREL_TANK_CAPACITY_MB, 2_000);
    }

    #[test]
    fn a_fermenting_barrel_with_no_or_wrong_input_is_inert() {
        let mut barrel = FermentingBarrel {
            progress: 40,
            input_fluid: "minecraft:water".to_owned(),
            input_mb: 80,
            ..FermentingBarrel::default()
        };
        assert_eq!(barrel.tick(false, 100), Step::Idle);
        assert_eq!(barrel.progress, 0, "no matching recipe resets the timer");
        let work = |state: &FermentingBarrel| {
            state.can_work(
                "actuallyadditions:canola_oil",
                80,
                "actuallyadditions:refined_canola_oil",
                80,
            )
        };
        assert!(!work(&barrel), "water is not the recipe's input fluid");
        let seeded = |input_mb, output_fluid: &str, output_mb| FermentingBarrel {
            input_fluid: "actuallyadditions:canola_oil".to_owned(),
            input_mb,
            output_fluid: output_fluid.to_owned(),
            output_mb,
            ..FermentingBarrel::default()
        };
        assert!(!work(&seeded(79, "minecraft:empty", 0)));
        assert!(!work(&seeded(80, "actuallyadditions:canola_oil", 80)));
        assert!(
            !work(&seeded(80, "actuallyadditions:refined_canola_oil", 1_960)),
            "no room for another 80 mB"
        );
        assert!(work(&seeded(80, "minecraft:empty", 0)));
    }

    #[test]
    fn a_restored_fermenting_barrel_clamps_progress_and_both_tanks() {
        assert_eq!(
            restored_fermenting_barrel(
                100,
                "actuallyadditions:canola_oil",
                5_000,
                "actuallyadditions:refined_canola_oil",
                5_000,
                100
            ),
            FermentingBarrel {
                progress: 99,
                input_fluid: "actuallyadditions:canola_oil".to_owned(),
                input_mb: FERMENTING_BARREL_TANK_CAPACITY_MB,
                output_fluid: "actuallyadditions:refined_canola_oil".to_owned(),
                output_mb: FERMENTING_BARREL_TANK_CAPACITY_MB,
            }
        );
        assert_eq!(
            restored_fermenting_barrel(-1, "minecraft:empty", -1, "minecraft:empty", -1, 100),
            FermentingBarrel::default()
        );
    }

    #[test]
    fn a_liquid_fuels_rate_is_its_total_energy_over_its_burn_time() {
        let fuel = |fluid: &str, total_energy: i32, burn_time: u32| LiquidFuel {
            fluid: fluid.to_owned(),
            amount_mb: 50,
            burn_time,
            total_energy,
        };
        // The jar's four `recipe/liquid_fuel/*.json` rows, byte-derived.
        assert_eq!(
            fuel("actuallyadditions:canola_oil", 4_000, 100).per_tick(),
            40
        );
        assert_eq!(
            fuel("actuallyadditions:refined_canola_oil", 9_600, 120).per_tick(),
            80
        );
        assert_eq!(
            fuel("actuallyadditions:crystallized_oil", 28_000, 280).per_tick(),
            100
        );
        assert_eq!(
            fuel("actuallyadditions:empowered_oil", 48_000, 400).per_tick(),
            120
        );
    }

    #[test]
    fn an_oil_generator_burns_a_fifty_mb_charge_into_four_thousand_fe() {
        let canola = LiquidFuel {
            fluid: "actuallyadditions:canola_oil".to_owned(),
            amount_mb: 50,
            burn_time: 100,
            total_energy: 4_000,
        };
        let mut oil = OilGenerator {
            fluid: "actuallyadditions:canola_oil".to_owned(),
            mb: 50,
            ..OilGenerator::default()
        };
        // Tick 1 loads the charge: the 50 mB are spent up front, nothing is made yet.
        oil.tick(false, Some(&canola));
        assert_eq!(oil.mb, 0, "the charge is spent when it loads");
        assert_eq!(oil.fluid, "minecraft:empty");
        assert_eq!((oil.burn, oil.burn_max, oil.produce), (100, 100, 40));
        assert_eq!(oil.energy, 0);
        // The next 100 ticks pay 40 FE each; the 101st zeroes the spent charge.
        for _ in 0..100 {
            oil.tick(false, Some(&canola));
        }
        assert_eq!(oil.energy, 4_000);
        assert_eq!(oil.burn, 0);
        oil.tick(false, Some(&canola));
        assert_eq!(
            (oil.produce, oil.burn, oil.burn_max),
            (0, 0, 0),
            "an empty tank zeroes the burn state on the tick after the charge ends"
        );
        assert_eq!(
            oil.energy, 4_000,
            "no second charge loads from an empty tank"
        );
    }

    #[test]
    fn an_oil_generator_is_inert_without_its_fuel_and_keeps_burning_under_redstone() {
        let canola = LiquidFuel {
            fluid: "actuallyadditions:canola_oil".to_owned(),
            amount_mb: 50,
            burn_time: 100,
            total_energy: 4_000,
        };
        let seeded = |fluid: &str, mb: i32| OilGenerator {
            fluid: fluid.to_owned(),
            mb,
            ..OilGenerator::default()
        };
        // Wrong fluid: no recipe matches water, so nothing loads and the water stays.
        let mut wrong = seeded("minecraft:water", 50);
        for _ in 0..10 {
            wrong.tick(false, None);
        }
        assert_eq!(
            (wrong.energy, wrong.mb, wrong.fluid.as_str()),
            (0, 50, "minecraft:water")
        );
        // Too little fuel for one charge: 49 mB never loads.
        let mut short = seeded("actuallyadditions:canola_oil", 49);
        for _ in 0..10 {
            short.tick(false, Some(&canola));
        }
        assert_eq!(
            (short.energy, short.mb),
            (0, 49),
            "49 mB is not a 50 mB charge"
        );
        // Redstone-powered and idle: upstream starts no charge while powered.
        let mut powered = seeded("actuallyadditions:canola_oil", 50);
        for _ in 0..10 {
            powered.tick(true, Some(&canola));
        }
        assert_eq!(
            (powered.energy, powered.mb),
            (0, 50),
            "a powered machine does not start"
        );
        // But a charge already burning keeps burning under the same signal.
        let mut burning = seeded("actuallyadditions:canola_oil", 50);
        burning.tick(false, Some(&canola));
        for _ in 0..10 {
            burning.tick(true, Some(&canola));
        }
        assert_eq!(
            burning.energy, 400,
            "10 burning ticks at 40 FE, signal or not"
        );
        assert_eq!(burning.burn, 90);
    }

    #[test]
    fn an_oil_generator_clamps_into_its_buffer_and_refuses_to_load_into_a_full_one() {
        let canola = LiquidFuel {
            fluid: "actuallyadditions:canola_oil".to_owned(),
            amount_mb: 50,
            burn_time: 100,
            total_energy: 4_000,
        };
        // Burning into 10 FE of headroom stores only the 10.
        let mut nearly_full = OilGenerator {
            energy: OIL_GENERATOR_CAPACITY - 10,
            burn: 3,
            burn_max: 100,
            produce: 40,
            fluid: "minecraft:empty".to_owned(),
            mb: 0,
        };
        nearly_full.tick(false, Some(&canola));
        assert_eq!(nearly_full.energy, OIL_GENERATOR_CAPACITY);
        assert_eq!(nearly_full.burn, 2);
        // A full buffer never loads a charge: the fuel stays in the tank.
        let mut full = OilGenerator {
            energy: OIL_GENERATOR_CAPACITY,
            fluid: "actuallyadditions:canola_oil".to_owned(),
            mb: 50,
            ..OilGenerator::default()
        };
        full.tick(false, Some(&canola));
        assert_eq!(
            (full.energy, full.mb, full.burn),
            (OIL_GENERATOR_CAPACITY, 50, 0)
        );
    }

    #[test]
    fn a_restored_oil_generator_clamps_its_buffer_burn_and_tank() {
        assert_eq!(
            restored_oil_generator(99_999, 250, 100, 40, "actuallyadditions:canola_oil", 5_000),
            OilGenerator {
                energy: OIL_GENERATOR_CAPACITY,
                burn: 100,
                burn_max: 100,
                produce: 40,
                fluid: "actuallyadditions:canola_oil".to_owned(),
                mb: OIL_GENERATOR_TANK_CAPACITY_MB,
            }
        );
        assert_eq!(
            restored_oil_generator(-1, -1, -1, -1, "actuallyadditions:canola_oil", -1),
            OilGenerator::default()
        );
        assert_eq!(
            ComparatorMachine::from_block("actuallyadditions:oil_generator"),
            Some(ComparatorMachine::OilGenerator)
        );
        assert_eq!(
            analog_strength(ComparatorMachine::OilGenerator, 25_000),
            7,
            "floor(25000 / 50000 * 15)"
        );
        assert_eq!(
            analog_strength(ComparatorMachine::OilGenerator, OIL_GENERATOR_CAPACITY),
            15
        );
    }

    #[test]
    fn a_fluid_collector_takes_one_source_bucket_per_firing() {
        let mut collector = FluidMachine::collector();
        assert!(collector.collect_source("minecraft:water"));
        assert_eq!(
            (collector.fluid.as_str(), collector.mb),
            ("minecraft:water", FLUID_WORK_MB),
            "one source block is one bucket in the tank"
        );
        // A different fluid cannot join a tank that already holds water.
        assert!(!collector.collect_source("minecraft:lava"));
        assert_eq!(collector.mb, FLUID_WORK_MB);
        // The same fluid keeps filling, bucket by bucket, to the 8,000 mB tank.
        for _ in 0..7 {
            assert!(collector.collect_source("minecraft:water"));
        }
        assert_eq!(collector.mb, FLUID_TANK_CAPACITY_MB);
        assert!(
            !collector.collect_source("minecraft:water"),
            "a full tank refuses the ninth bucket and the source stays"
        );
        // Less than a bucket of room refuses too: upstream needs the whole 1,000 mB.
        let mut nearly = FluidMachine {
            fluid: "minecraft:water".to_owned(),
            mb: FLUID_TANK_CAPACITY_MB - 500,
            ..FluidMachine::collector()
        };
        assert!(!nearly.collect_source("minecraft:water"));
        assert_eq!(nearly.mb, FLUID_TANK_CAPACITY_MB - 500);
        // A placer never collects a source block.
        let mut placer = FluidMachine::placer();
        assert!(!placer.collect_source("minecraft:water"));
        assert_eq!(placer.mb, 0);
    }

    #[test]
    fn either_fluid_machine_drains_a_full_cauldron() {
        // Upstream's cauldron branch runs before the placer/collector split and through
        // `fillInternal`, so both machines take a full cauldron's bucket.
        let mut collector = FluidMachine::collector();
        assert!(collector.collect_cauldron("minecraft:water"));
        assert_eq!(
            (collector.fluid.as_str(), collector.mb),
            ("minecraft:water", FLUID_WORK_MB)
        );
        let mut placer = FluidMachine::placer();
        assert!(placer.collect_cauldron("minecraft:lava"));
        assert_eq!(
            (placer.fluid.as_str(), placer.mb),
            ("minecraft:lava", FLUID_WORK_MB)
        );
        // A cauldron of the wrong fluid into a holding tank changes nothing.
        assert!(!collector.collect_cauldron("minecraft:lava"));
        assert_eq!(collector.mb, FLUID_WORK_MB);
    }

    #[test]
    fn a_fluid_placer_spends_one_bucket_into_a_replaceable_cell() {
        let seeded = |mb| FluidMachine {
            placer: true,
            fluid: "minecraft:water".to_owned(),
            mb,
            ..FluidMachine::placer()
        };
        // A non-source, replaceable cell takes a source block and the bucket is spent.
        let mut placer = seeded(FLUID_WORK_MB);
        assert_eq!(placer.place(false, true, false), FluidPlace::Placed);
        assert_eq!(
            (placer.fluid.as_str(), placer.mb),
            ("minecraft:empty", 0),
            "the placed bucket leaves the tank empty"
        );
        // A source block already there is never overwritten, and nothing is spent.
        let mut at_source = seeded(FLUID_WORK_MB);
        assert_eq!(at_source.place(true, true, false), FluidPlace::Inert);
        assert_eq!(at_source.mb, FLUID_WORK_MB);
        // A solid cell is not replaceable.
        let mut at_stone = seeded(FLUID_WORK_MB);
        assert_eq!(at_stone.place(false, false, false), FluidPlace::Inert);
        assert_eq!(at_stone.mb, FLUID_WORK_MB);
        // Less than a bucket places nothing.
        let mut short = seeded(FLUID_WORK_MB - 1);
        assert_eq!(short.place(false, true, false), FluidPlace::Inert);
        assert_eq!(short.mb, FLUID_WORK_MB - 1);
        // In an ultra-warm dimension water hisses away: spent, but nothing stands.
        let mut boiling = seeded(2 * FLUID_WORK_MB);
        assert_eq!(boiling.place(false, true, true), FluidPlace::Evaporated);
        assert_eq!(boiling.mb, FLUID_WORK_MB);
        // A collector places nothing however full its tank is.
        let mut collector = FluidMachine {
            fluid: "minecraft:water".to_owned(),
            mb: FLUID_WORK_MB,
            ..FluidMachine::collector()
        };
        assert_eq!(collector.place(false, true, false), FluidPlace::Inert);
        assert_eq!(collector.mb, FLUID_WORK_MB);
    }

    #[test]
    fn a_breaker_fires_every_sixteenth_tick_and_freezes_under_redstone() {
        let mut machine = BreakerPlacer::breaker();
        // Tick 1 only reloads the cycle (currentTime 0 -> 15); the firing lands 15 ticks on.
        assert!(!machine.tick(Signal::Off));
        assert_eq!(machine.cycle, FLUID_CYCLE_TICKS);
        for _ in 0..14 {
            assert!(!machine.tick(Signal::Off));
        }
        assert!(machine.tick(Signal::Off), "the sixteenth tick fires");
        assert_eq!(machine.cycle, 0);
        // Powered, the cycle freezes where it stands (TileEntityBreaker.serverTick).
        let mut frozen = BreakerPlacer {
            cycle: 7,
            ..BreakerPlacer::breaker()
        };
        for _ in 0..20 {
            assert!(!frozen.tick(Signal::On));
        }
        assert_eq!(frozen.cycle, 7, "a neighbour signal stops the cycle");
        for _ in 0..6 {
            assert!(!frozen.tick(Signal::Off));
        }
        assert!(frozen.tick(Signal::Off), "unpowering resumes the countdown");
    }

    #[test]
    fn a_pulse_placer_fires_once_per_rising_edge_and_never_free_runs() {
        let mut machine = BreakerPlacer {
            pulse: true,
            ..BreakerPlacer::placer()
        };
        for _ in 0..32 {
            assert!(
                !machine.tick(Signal::Off),
                "pulse mode never free-runs its cycle"
            );
        }
        assert_eq!(machine.cycle, 0, "the cycle is untouched in pulse mode");
        assert!(machine.tick(Signal::On), "the rising edge fires once");
        assert!(!machine.tick(Signal::On), "a held signal does not refire");
        assert!(!machine.tick(Signal::Off), "the falling edge fires nothing");
        assert!(machine.tick(Signal::On), "the next edge fires again");
    }

    #[test]
    fn a_restored_breakerplacer_clamps_its_cycle() {
        assert_eq!(
            restored_breakerplacer(true, 99, true),
            BreakerPlacer {
                placer: true,
                cycle: FLUID_CYCLE_TICKS,
                pulse: true,
                signal: Signal::Off,
            }
        );
        assert_eq!(
            restored_breakerplacer(false, -1, false),
            BreakerPlacer::breaker()
        );
    }

    #[test]
    fn a_dropper_fires_every_sixth_tick_and_freezes_under_redstone() {
        let mut machine = Dropper::default();
        // Tick 1 only reloads the cycle (currentTime 0 -> 5); the firing lands 5 ticks on.
        assert!(!machine.tick(Signal::Off));
        assert_eq!(machine.cycle, DROPPER_CYCLE_TICKS);
        for _ in 0..4 {
            assert!(!machine.tick(Signal::Off));
        }
        assert!(machine.tick(Signal::Off), "the sixth tick fires");
        assert_eq!(machine.cycle, 0);
        // The period repeats exactly: reload, count 5..1, fire.
        assert!(!machine.tick(Signal::Off));
        for _ in 0..4 {
            assert!(!machine.tick(Signal::Off));
        }
        assert!(machine.tick(Signal::Off), "the twelfth tick fires again");
        // Powered, the cycle freezes where it stands (TileEntityDropper.serverTick).
        let mut frozen = Dropper {
            cycle: 3,
            ..Dropper::default()
        };
        for _ in 0..20 {
            assert!(!frozen.tick(Signal::On));
        }
        assert_eq!(frozen.cycle, 3, "a neighbour signal stops the cycle");
        assert!(!frozen.tick(Signal::Off));
        assert!(!frozen.tick(Signal::Off));
        assert!(frozen.tick(Signal::Off), "unpowering resumes the countdown");
    }

    #[test]
    fn a_pulse_dropper_fires_once_per_rising_edge_and_never_free_runs() {
        let mut machine = Dropper {
            pulse: true,
            ..Dropper::default()
        };
        for _ in 0..32 {
            assert!(
                !machine.tick(Signal::Off),
                "pulse mode never free-runs its cycle"
            );
        }
        assert_eq!(machine.cycle, 0, "the cycle is untouched in pulse mode");
        assert!(machine.tick(Signal::On), "the rising edge fires once");
        assert!(!machine.tick(Signal::On), "a held signal does not refire");
        assert!(!machine.tick(Signal::Off), "the falling edge fires nothing");
        assert!(machine.tick(Signal::On), "the next edge fires again");
    }

    #[test]
    fn the_dropper_takes_its_first_filled_slot_only() {
        let empty: [Option<(&str, u32)>; 9] = [None; 9];
        assert_eq!(dropper_first_filled(&empty), None);
        let mut slots = empty;
        slots[4] = Some(("minecraft:dirt", 3));
        slots[1] = Some(("minecraft:cobblestone", 1));
        assert_eq!(
            dropper_first_filled(&slots),
            Some(1),
            "the lowest filled slot wins, whatever is behind it"
        );
        slots[0] = Some(("minecraft:stone", 64));
        assert_eq!(dropper_first_filled(&slots), Some(0));
    }

    #[test]
    fn a_restored_dropper_clamps_its_cycle() {
        assert_eq!(
            restored_dropper(99, true),
            Dropper {
                cycle: DROPPER_CYCLE_TICKS,
                pulse: true,
                signal: Signal::Off,
            }
        );
        assert_eq!(restored_dropper(-1, false), Dropper::default());
    }

    #[test]
    fn the_farmer_waits_six_ticks_per_cell_and_freezes_under_signal_or_without_fe() {
        let mut farmer = Farmer::default();
        // Reload 5 on the first tick, then count down: due on the sixth tick (:106-131).
        for tick in 1..=6 {
            assert_eq!(
                farmer.tick_due(false, 1000),
                tick == 6,
                "cell checks land every sixth tick (tick {tick})"
            );
        }
        // The next check is another six ticks away.
        for tick in 1..=6 {
            assert_eq!(farmer.tick_due(false, 1000), tick == 6);
        }
        // Powered, the countdown freezes where it stands — no due tick, no drift.
        let mut powered = Farmer {
            wait: 3,
            ..Farmer::default()
        };
        for _ in 0..10 {
            assert!(!powered.tick_due(true, 1000));
        }
        assert_eq!(powered.wait, 3);
        // An empty buffer freezes it the same way (:104).
        let mut uncharged = Farmer::default();
        for _ in 0..10 {
            assert!(!uncharged.tick_due(false, 0));
        }
        assert_eq!(uncharged, Farmer::default());
    }

    #[test]
    fn the_farmer_walk_starts_at_the_centre_and_runs_in_raster_order() {
        let mut farmer = Farmer::default();
        assert_eq!(farmer.effective_area(), 9);
        assert_eq!(farmer.radius(), 4);
        assert_eq!(
            (farmer.check_x, farmer.check_y),
            (0, 0),
            "a fresh farmer starts at its centre"
        );
        farmer.advance();
        assert_eq!((farmer.check_x, farmer.check_y), (1, 0));
        farmer.check_x = 4;
        farmer.advance();
        assert_eq!(
            (farmer.check_x, farmer.check_y),
            (-4, 1),
            "x wraps to the next z row"
        );
        farmer.check_x = 4;
        farmer.check_y = 4;
        farmer.advance();
        assert_eq!(
            (farmer.check_x, farmer.check_y),
            (-4, -4),
            "after the last row the walk wraps to its first"
        );
        // An even saved area bumps to the next odd side (:110-112); a 1x1 area never moves.
        let even = Farmer {
            area: 8,
            ..Farmer::default()
        };
        assert_eq!(even.effective_area(), 9);
        let mut single = Farmer {
            area: 1,
            ..Farmer::default()
        };
        assert_eq!(single.radius(), 0);
        single.advance();
        assert_eq!((single.check_x, single.check_y), (0, 0));
    }

    #[test]
    fn the_farmer_area_cycles_nine_to_one_and_resets_the_cursor() {
        let mut farmer = Farmer {
            check_x: 3,
            check_y: -2,
            ..Farmer::default()
        };
        assert_eq!(farmer.cycle_area(), 1, "9 wraps to 1 (:211-212)");
        assert_eq!(
            (farmer.check_x, farmer.check_y),
            (0, 0),
            "the click resets the walk (:216-217)"
        );
        for area in [3, 5, 7, 9] {
            assert_eq!(farmer.cycle_area(), area);
        }
        assert_eq!(
            restored_farmer(99, 99, 99, -99),
            Farmer {
                wait: FARMER_WAIT_TICKS,
                check_x: 4,
                check_y: -4,
                area: FARMER_AREA_MAX,
            }
        );
        assert_eq!(restored_farmer(0, -1, 0, 0).area, 1);
    }

    #[test]
    fn the_feeder_timer_counts_to_its_scan_period_and_clamps() {
        let mut feeder = Feeder::default();
        for _ in 0..99 {
            feeder.tick_timer();
        }
        assert_eq!(feeder.timer, 99);
        assert!(!feeder.scan_due(), "no scan before the period (:89)");
        feeder.tick_timer();
        assert_eq!(feeder.timer, FEEDER_TIME);
        assert!(feeder.scan_due());
        feeder.tick_timer();
        assert_eq!(feeder.timer, FEEDER_TIME, "the timer clamps at TIME (:85)");
        feeder.reset_after_feed();
        assert_eq!(feeder.timer, 0, "a feed resets the timer (:97)");
        assert!(!feeder.scan_due());
    }

    #[test]
    fn the_feeder_count_gate_holds_below_two_and_at_thirty() {
        assert!(!feeder_count_gate(0));
        assert!(!feeder_count_gate(1), "a lone animal is never fed (:92)");
        assert!(feeder_count_gate(2));
        assert!(feeder_count_gate(29));
        assert!(
            !feeder_count_gate(FEEDER_THRESHOLD),
            "thirty animals shut the feeder off (:92)"
        );
        assert!(!feeder_count_gate(45));
    }

    #[test]
    fn only_an_adult_not_in_love_cow_with_wheat_can_be_fed() {
        assert!(feeder_feedable(
            "minecraft:cow",
            "minecraft:wheat",
            Some(0),
            Some(0)
        ));
        assert!(
            !feeder_feedable("minecraft:cow", "minecraft:wheat", Some(-5), Some(0)),
            "a baby (negative age) is not feedable (:129)"
        );
        assert!(
            !feeder_feedable("minecraft:cow", "minecraft:wheat", Some(6000), Some(0)),
            "a breeding cooldown age is not age zero"
        );
        assert!(
            !feeder_feedable("minecraft:cow", "minecraft:wheat", Some(0), Some(300)),
            "an animal already in love is left alone (:129)"
        );
        assert!(
            !feeder_feedable("minecraft:sheep", "minecraft:wheat", Some(0), Some(0)),
            "the minimal subset names the cow only"
        );
        assert!(
            !feeder_feedable("minecraft:cow", "minecraft:wheat_seeds", Some(0), Some(0)),
            "seed is not cow food in this subset (isFood, :129)"
        );
        assert!(!feeder_feedable(
            "minecraft:cow",
            "minecraft:wheat",
            None,
            Some(0)
        ));
        assert!(!feeder_feedable(
            "minecraft:cow",
            "minecraft:wheat",
            Some(0),
            None
        ));
    }

    #[test]
    fn the_feeder_survey_counts_the_pins_vanilla_animal_kinds() {
        for kind in [
            "minecraft:cow",
            "minecraft:mooshroom",
            "minecraft:sheep",
            "minecraft:pig",
            "minecraft:chicken",
            "minecraft:horse",
            "minecraft:rabbit",
            "minecraft:goat",
            "minecraft:bee",
            "minecraft:sniffer",
        ] {
            assert!(feeder_animal_kind(kind), "{kind} is an Animal at this pin");
        }
        for kind in [
            "minecraft:zombie",
            "minecraft:player",
            "minecraft:item",
            "minecraft:villager",
            "minecraft:iron_golem",
            "minecraft:allay",
            "minecraft:cod",
        ] {
            assert!(!feeder_animal_kind(kind), "{kind} is not an Animal");
        }
    }

    #[test]
    fn the_feeder_comparator_lerps_the_count_over_the_threshold() {
        assert_eq!(feeder_comparator(0), 0);
        assert_eq!(feeder_comparator(2), 1, "2/30 lerped to 0..15 (:134)");
        assert_eq!(feeder_comparator(29), 14);
        assert_eq!(feeder_comparator(30), 15);
        assert_eq!(feeder_comparator(999), 15, "the output saturates at 15");
    }

    #[test]
    fn a_restored_feeder_is_clamped_into_its_period() {
        assert_eq!(
            restored_feeder(150, -3),
            Feeder {
                timer: FEEDER_TIME,
                animals: 0
            }
        );
        assert_eq!(restored_feeder(-1, 7).timer, 0);
        assert_eq!(restored_feeder(42, 7).animals, 7);
    }

    #[test]
    fn an_interface_binds_exactly_one_inventory_neighbour() {
        assert_eq!(interface_binding(&[]), None, "no neighbours: unbound");
        assert_eq!(
            interface_binding(&[None, None, None]),
            None,
            "no inventory around it: unbound, and it holds its stack (:176-219)"
        );
        assert_eq!(
            interface_binding(&[None, Some([5, 100, 0]), None]),
            Some([5, 100, 0]),
            "exactly one bound inventory fronts through the interface"
        );
        assert_eq!(
            interface_binding(&[Some([5, 100, 0]), Some([3, 100, 0])]),
            None,
            "a second bound neighbour clears the binding (:257-260, the two-relay rule)"
        );
    }

    #[test]
    fn the_hopping_collect_rides_the_twenty_tick_beat_over_its_column() {
        assert!(hopping_collect_due(0));
        assert!(
            !hopping_collect_due(10),
            "the ten-tick beat only pulls/pushes (:54)"
        );
        assert!(!hopping_collect_due(19));
        assert!(hopping_collect_due(20), "the collect beat (:58)");
        assert!(hopping_collect_due(40));
        assert_eq!(
            hopping_collect_box([4, 100, -2]),
            ([4.0, 100.5, -2.0], [5.0, 102.0, -1.0]),
            "AABB(x, y+0.5, z, x+1, y+2, z+1) (:60)"
        );
    }

    #[test]
    fn a_restored_interface_binds_only_on_its_saved_flag() {
        assert_eq!(
            restored_interface(1, 5, 100, 0),
            ItemInterface {
                bound: Some([5, 100, 0])
            }
        );
        assert_eq!(restored_interface(0, 5, 100, 0), ItemInterface::default());
        assert_eq!(
            restored_interface(7, 5, 100, 0),
            ItemInterface::default(),
            "an edited flag never guesses a neighbour"
        );
    }

    #[test]
    fn a_player_interface_binds_its_placer_once_and_restores_its_uuid() {
        // Placement binds only while unbound (BlockPlayerInterface.setPlacedBy:51-56).
        assert_eq!(player_interface_bound(None, 42), Some(42));
        assert_eq!(
            player_interface_bound(Some(7), 42),
            Some(7),
            "an already-bound interface keeps its player"
        );
        // The uuid survives its two-Long saved split, sign bits included.
        for uuid in [
            1u128,
            42,
            u128::MAX,
            0x8000_0000_0000_0000_0000_0000_0000_0001,
        ] {
            let (hi, lo) = player_uuid_parts(uuid);
            assert_eq!(
                restored_player_interface(hi, lo),
                PlayerInterface { bound: Some(uuid) },
                "uuid {uuid:#x} must round-trip its saved halves"
            );
        }
        // Absent halves (a fresh tile, or the binding cleared upstream): unbound.
        assert_eq!(
            restored_player_interface(0, 0),
            PlayerInterface::default(),
            "a zero pair is upstream's null connectedPlayer"
        );
    }

    #[test]
    fn the_player_interface_reaches_squared_range_in_blocks_not_the_bare_number() {
        // Exactly at the declared range on an axis: in reach (32 blocks away).
        assert!(player_in_range(
            [32.0, 100.0, 0.0],
            [0, 100, 0],
            PLAYER_INTERFACE_RANGE
        ));
        assert!(player_in_range(
            [0.0, 100.0, -32.0],
            [0, 100, 0],
            PLAYER_INTERFACE_RANGE
        ));
        // One block past it: out of reach, so the tile holds (getPlayer null, :46-56).
        assert!(!player_in_range(
            [33.0, 100.0, 0.0],
            [0, 100, 0],
            PLAYER_INTERFACE_RANGE
        ));
        // The defect this pins: upstream's un-squared comparison would hold at 6 blocks
        // (36 > 32); the declared range is 32 blocks, so 6 and 20 are in reach.
        assert!(player_in_range(
            [6.0, 100.0, 0.0],
            [0, 100, 0],
            PLAYER_INTERFACE_RANGE
        ));
        assert!(player_in_range(
            [20.0, 100.0, 0.0],
            [0, 100, 0],
            PLAYER_INTERFACE_RANGE
        ));
        // Diagonal: 22^2 + 22^2 = 968 <= 32^2, but 23^2 + 23^2 = 1058 > 32^2.
        assert!(player_in_range(
            [22.0, 100.0, 22.0],
            [0, 100, 0],
            PLAYER_INTERFACE_RANGE
        ));
        assert!(!player_in_range(
            [23.0, 100.0, 23.0],
            [0, 100, 0],
            PLAYER_INTERFACE_RANGE
        ));
        // Standing on the block: in reach.
        assert!(player_in_range(
            [0.5, 100.0, 0.5],
            [0, 100, 0],
            PLAYER_INTERFACE_RANGE
        ));
    }

    #[test]
    fn only_a_single_stack_is_charged_and_player_slots_map_between_numberings() {
        // The charging tick touches count==1 stacks only (:94).
        assert!(charge_eligible(1));
        assert!(!charge_eligible(0), "an empty slot holds nothing to charge");
        assert!(!charge_eligible(2), "a stack of two is never charged (:94)");
        assert!(!charge_eligible(64));
        // ENTITY_ITEMS numbering onto ItemPlace::PlayerSlot numbering.
        assert_eq!(player_slot_number(0), Some(0));
        assert_eq!(
            player_slot_number(9),
            Some(9),
            "the hotbar keeps its numbers"
        );
        assert_eq!(player_slot_number(35), Some(35));
        assert_eq!(player_slot_number(36), Some(100), "feet armour");
        assert_eq!(player_slot_number(39), Some(103), "head armour");
        assert_eq!(player_slot_number(40), Some(-106), "the off hand");
        assert_eq!(
            player_slot_number(41),
            None,
            "past the off hand there is no slot"
        );
    }

    #[test]
    fn a_phantom_face_doubles_its_range_per_contiguous_booster_capped_at_three() {
        // upgradeRange (:43-55): base 16, doubled per booster in the three cells above,
        // stopping at the first cell that is not a booster.
        assert_eq!(phantom_range([false, false, false]), 16);
        assert_eq!(phantom_range([true, false, false]), 32);
        assert_eq!(phantom_range([true, true, false]), 64);
        assert_eq!(phantom_range([true, true, true]), 128);
        assert_eq!(
            phantom_range([false, true, true]),
            16,
            "a gap stops the doubling: only boosters directly above count"
        );
        assert_eq!(
            phantom_range([true, false, true]),
            32,
            "the first non-booster breaks the run"
        );
    }

    #[test]
    fn redstone_mirror_takes_bound_signals_only_in_range() {
        // In range: the bound block's per-facing arrays replace the stored
        // ones, clamped to 0..15 (TileEntityPhantomRedstoneface :45-57).
        let (weak, strong) = redstone_mirror(
            true,
            Some(([0, 5, 5, 5, 5, 5], [0, 0, 0, 0, 0, 0])),
            ([0; 6], [0; 6]),
        );
        assert_eq!(weak, [0, 5, 5, 5, 5, 5]);
        assert_eq!(strong, [0; 6]);
        let (weak, _) =
            redstone_mirror(true, Some(([99, -3, 5, 5, 5, 5], [0; 6])), ([0; 6], [0; 6]));
        assert_eq!(weak, [15, 0, 5, 5, 5, 5], "signals clamp to 0..15");
        // Out of range or unbound: upstream writes nothing, arrays stand.
        let previous = ([1, 2, 3, 4, 5, 6], [6, 5, 4, 3, 2, 1]);
        assert_eq!(
            redstone_mirror(false, Some(([9; 6], [9; 6])), previous),
            previous
        );
        assert_eq!(redstone_mirror(true, None, previous), previous);
        assert_eq!(
            redstone_mirror(false, None, ([0; 6], [0; 6])),
            ([0; 6], [0; 6]),
            "a fresh unbound face provides zero on every facing"
        );
    }

    #[test]
    fn redstone_signal_index_flips_the_face_pair() {
        // Vanilla ordinal pairs DOWN/UP, NORTH/SOUTH, WEST/EAST: the pin
        // hook's face is the opposite of the vanilla-passed side.
        assert_eq!(redstone_signal_index(0), 1);
        assert_eq!(redstone_signal_index(1), 0);
        assert_eq!(redstone_signal_index(2), 3);
        assert_eq!(redstone_signal_index(3), 2);
        assert_eq!(redstone_signal_index(4), 5);
        assert_eq!(redstone_signal_index(5), 4);
    }

    #[test]
    fn a_phantom_face_reaches_squared_range_and_only_valid_targets() {
        // isBoundThingInRange (:169): distSqr <= range * range, both sides squared.
        assert!(phantom_in_range([16, 100, 0], [0, 100, 0], PHANTOM_RANGE));
        assert!(!phantom_in_range([17, 100, 0], [0, 100, 0], PHANTOM_RANGE));
        // The bare-number comparison (the player-interface defect) would refuse 10 blocks
        // (100 > 16); the phantom face's own rule reaches them.
        assert!(phantom_in_range([10, 100, 0], [0, 100, 0], PHANTOM_RANGE));
        assert!(phantom_in_range([0, 100, -16], [0, 100, 0], PHANTOM_RANGE));
        // Diagonal: 11^2 + 11^2 = 242 <= 256; 12^2 + 12^2 = 288 > 256.
        assert!(phantom_in_range([11, 100, 11], [0, 100, 0], PHANTOM_RANGE));
        assert!(!phantom_in_range([12, 100, 12], [0, 100, 0], PHANTOM_RANGE));
        // With one booster (range 32) the 20-block chest is back in reach.
        let boosted = phantom_range([true, false, false]);
        assert!(phantom_in_range([20, 100, 0], [0, 100, 0], boosted));
        assert!(!phantom_in_range([33, 100, 0], [0, 100, 0], boosted));
        // hasBoundPosition (:140-150): itself or another phantom tile clears the binding.
        assert!(!phantom_binding_valid([0, 100, 0], [0, 100, 0], false));
        assert!(!phantom_binding_valid([4, 100, 0], [0, 100, 0], true));
        assert!(phantom_binding_valid([4, 100, 0], [0, 100, 0], false));
        // The saved shape: only the exact flag binds (a fresh tile reads unbound).
        assert_eq!(
            restored_phantom_face(1, 5, 100, -3),
            PhantomFace {
                bound: Some([5, 100, -3])
            }
        );
        assert_eq!(
            restored_phantom_face(1, 0, 0, 0),
            PhantomFace {
                bound: Some([0, 0, 0])
            },
            "the explicit flag binds the origin upstream's sync sentinel cannot name"
        );
        assert_eq!(restored_phantom_face(0, 5, 100, 0), PhantomFace::default());
        assert_eq!(restored_phantom_face(9, 5, 100, 0), PhantomFace::default());
    }

    #[test]
    fn a_phantom_worker_doubles_its_range_three_per_contiguous_booster() {
        // TileEntityPhantomPlacer.RANGE (:47) is 3; upgradeRange doubles it per
        // booster directly above, stopping at the first gap (TileEntityPhantomface:43-55).
        assert_eq!(phantom_worker_range([false, false, false]), 3);
        assert_eq!(phantom_worker_range([true, false, false]), 6);
        assert_eq!(phantom_worker_range([true, true, false]), 12);
        assert_eq!(phantom_worker_range([true, true, true]), 24);
        assert_eq!(phantom_worker_range([false, true, true]), 3);
        assert!(phantom_in_range(
            [3, 100, 0],
            [0, 100, 0],
            PHANTOM_WORKER_RANGE
        ));
        assert!(!phantom_in_range(
            [4, 100, 0],
            [0, 100, 0],
            PHANTOM_WORKER_RANGE
        ));
    }

    #[test]
    fn a_phantom_worker_side_order_matches_world_util() {
        // WorldUtil.getDirectionBySidesInOrder (:221-239): 0 up, 1 down, 2 north,
        // 3 east, 4 south, anything else west. The placer places at bound + side.
        assert_eq!(phantom_worker_side_offset(0), [0, 1, 0]);
        assert_eq!(phantom_worker_side_offset(1), [0, -1, 0]);
        assert_eq!(phantom_worker_side_offset(2), [0, 0, -1]);
        assert_eq!(phantom_worker_side_offset(3), [1, 0, 0]);
        assert_eq!(phantom_worker_side_offset(4), [0, 0, 1]);
        assert_eq!(phantom_worker_side_offset(5), [-1, 0, 0]);
        assert_eq!(phantom_worker_side_offset(6), [-1, 0, 0]);
        assert_eq!(phantom_worker_side_offset(99), [-1, 0, 0]);
    }

    #[test]
    fn a_phantom_worker_fires_on_its_thirty_tick_cycle_only_in_range() {
        // TileEntityPhantomPlacer.serverTick (:120-127): cycle 0 reloads to 30, then
        // counts down and fires at 0 - a 31-tick period, only while in range and
        // unpowered in level mode.
        let mut worker = PhantomWorker::placer();
        assert!(
            !worker.tick(Signal::Off, true),
            "the reload tick does not fire"
        );
        assert_eq!(worker.cycle, PHANTOM_WORKER_CYCLE_TICKS);
        for tick in 0..PHANTOM_WORKER_CYCLE_TICKS {
            let fired = worker.tick(Signal::Off, true);
            assert_eq!(fired, tick + 1 == PHANTOM_WORKER_CYCLE_TICKS, "tick {tick}");
        }
        assert_eq!(worker.cycle, 0);
        // Out of range the countdown freezes (the in-range gate wraps the cycle).
        let mut held = PhantomWorker::breaker();
        held.cycle = 5;
        for _ in 0..10 {
            assert!(!held.tick(Signal::Off, false));
        }
        assert_eq!(held.cycle, 5, "out of range the cycle does not move");
        // Powered in level mode the cycle freezes too.
        for _ in 0..10 {
            assert!(!held.tick(Signal::On, true));
        }
        assert_eq!(held.cycle, 5, "powered the cycle does not move");
    }

    #[test]
    fn a_phantom_worker_pulse_mode_fires_once_per_rising_edge_in_range() {
        let mut worker = PhantomWorker::placer();
        worker.pulse = true;
        assert!(!worker.tick(Signal::Off, true));
        assert!(worker.tick(Signal::On, true), "the rising edge fires once");
        assert!(
            !worker.tick(Signal::On, true),
            "a held signal does not refire"
        );
        assert!(!worker.tick(Signal::Off, true));
        assert!(
            worker.tick(Signal::On, true),
            "the next rising edge fires again"
        );
        // The edge outside range is spent, not banked: doWork re-checks the range.
        let mut away = PhantomWorker::breaker();
        away.pulse = true;
        assert!(
            !away.tick(Signal::On, false),
            "out of range a pulse does not fire"
        );
        assert!(
            !away.tick(Signal::On, true),
            "and the spent edge does not fire later"
        );
    }

    #[test]
    fn a_restored_phantom_worker_clamps_its_cycle_and_side() {
        let restored = restored_phantom_worker(true, Some([4, 100, 0]), 999, true, 99);
        assert!(restored.breaker);
        assert_eq!(restored.bound, Some([4, 100, 0]));
        assert_eq!(restored.cycle, PHANTOM_WORKER_CYCLE_TICKS);
        assert!(restored.pulse);
        assert_eq!(
            restored.side, 0,
            "an out-of-order side reads the default (up)"
        );
        assert_eq!(restored.signal, Signal::Off);
        let fresh = restored_phantom_worker(false, None, -3, false, 3);
        assert!(!fresh.breaker);
        assert_eq!(fresh.cycle, 0);
        assert_eq!(fresh.side, 3);
        assert_eq!(
            PhantomWorker::placer().side,
            0,
            "the upstream default side is up"
        );
    }

    #[test]
    fn a_phantom_face_forwards_the_bound_containers_vanilla_signal() {
        // getComparatorStrength (:192-203) over a 27-slot chest of coal (limit 64 a slot):
        // empty reads 0; x4 reads int((4/64)/27*14)+1 = 1; a full chest reads 15.
        let mut chest: Vec<(u32, u32)> = vec![(0, 64); 27];
        assert_eq!(phantom_container_signal(&chest), 0);
        chest[0] = (4, 64);
        assert_eq!(phantom_container_signal(&chest), 1);
        chest[0] = (64, 64);
        assert_eq!(phantom_container_signal(&chest), 1, "one full slot of 27");
        for slot in chest.iter_mut() {
            *slot = (64, 64);
        }
        assert_eq!(phantom_container_signal(&chest), 15);
        // A smaller-limit item (ender pearls, 16) fills its slot at x16.
        let pearls: Vec<(u32, u32)> = std::iter::once((16, 16)).chain([(0, 64); 26]).collect();
        assert_eq!(
            phantom_container_signal(&pearls),
            1,
            "the per-slot limit is the item's own max stack"
        );
        assert_eq!(phantom_container_signal(&[]), 0, "no slots, no signal");
    }

    #[test]
    fn a_liquiface_share_is_the_sources_total_split_six_ways() {
        // TileEntityBase.serverTick (:182-185): amount = total / sides.length, and a
        // non-positive quotient falls back to the whole total. The liquiface's source
        // neighbour shares on all six sides (TileEntityFluidCollector:230-242: total is
        // its tank amount), so one adjacent liquiface receives total/6 a tick.
        assert_eq!(liquiface_share_amount(0), 0);
        assert_eq!(liquiface_share_amount(1000), 166);
        assert_eq!(liquiface_share_amount(600), 100);
        assert_eq!(liquiface_share_amount(6), 1);
        assert_eq!(
            liquiface_share_amount(5),
            5,
            "5/6 is 0, so the whole remainder moves in one tick"
        );
        assert_eq!(liquiface_share_amount(1), 1);
        // Run to completion: repeated shares drain the source whole, and what moved
        // sums to exactly the starting amount (WorldUtil:141-142 conservation).
        let mut source: u32 = 1000;
        let mut moved: u32 = 0;
        for _ in 0..200 {
            let share = liquiface_share_amount(source).min(source);
            if share == 0 {
                break;
            }
            source -= share;
            moved += share;
        }
        assert_eq!(source, 0, "the share rule empties the source");
        assert_eq!(
            moved, 1000,
            "every mB the source lost arrived at the bound tank"
        );
    }

    #[test]
    fn an_energyface_share_is_the_sources_total_split_six_ways() {
        // TileEntityBase.serverTick's energy branch (:160-163): amount = total /
        // sides.length, and a non-positive quotient falls back to the whole total.
        // A neighbour source shares on all six sides with its stored FE as the total
        // (TileEntityCoalGenerator:153-155), so the bound buffer receives stored/6 a
        // tick; the energyface's own total is Integer.MAX_VALUE
        // (TileEntityPhantomEnergyface:69-71), so its per-side share is MAX/6.
        assert_eq!(energyface_share_amount(0), 0);
        assert_eq!(energyface_share_amount(600), 100);
        assert_eq!(energyface_share_amount(1000), 166);
        assert_eq!(energyface_share_amount(6), 1);
        assert_eq!(
            energyface_share_amount(5),
            5,
            "5/6 is 0, so the whole remainder moves in one tick"
        );
        assert_eq!(energyface_share_amount(1), 1);
        assert_eq!(
            energyface_drain_share(),
            u32::MAX / 6,
            "the energyface's own share is Integer.MAX_VALUE split six ways"
        );
        // Run to completion: repeated shares drain the source whole, and what moved
        // sums to exactly the starting amount (WorldUtil.doEnergyInteraction:127-130
        // conservation: source decrease == destination increase == filled).
        let mut source: u32 = 6000;
        let mut moved: u32 = 0;
        for _ in 0..500 {
            let share = energyface_share_amount(source).min(source);
            if share == 0 {
                break;
            }
            source -= share;
            moved += share;
        }
        assert_eq!(source, 0, "the share rule empties the source");
        assert_eq!(
            moved, 6000,
            "every FE the source lost arrived at the bound buffer"
        );
    }

    #[test]
    fn the_farmer_harvest_charges_250_and_routes_seeds_with_an_output_fallback() {
        let empty_seed: [Option<(&str, u32)>; 6] = [None; 6];
        let empty_out: [Option<(&str, u32)>; 6] = [None; 6];
        let seeds = [("minecraft:wheat_seeds", 3)];
        let other = [("minecraft:wheat", 1)];
        assert_eq!(
            farmer_harvest(250, &empty_seed, &empty_out, &seeds, &other, 64),
            FarmerHarvest {
                harvested: true,
                spent: FARMER_HARVEST_USE,
                seeds_to_seed_side: true,
            }
        );
        assert!(!farmer_harvest(249, &empty_seed, &empty_out, &seeds, &other, 64).harvested);
        // Seed side full of a foreign item: the seeds ride to the output side instead.
        let full_seed: [Option<(&str, u32)>; 6] = [Some(("minecraft:dirt", 64)); 6];
        assert_eq!(
            farmer_harvest(250, &full_seed, &empty_out, &seeds, &other, 64),
            FarmerHarvest {
                harvested: true,
                spent: FARMER_HARVEST_USE,
                seeds_to_seed_side: false,
            }
        );
        // Output side full: nothing is harvested and nothing is spent (the crop stands).
        let full_out: [Option<(&str, u32)>; 6] = [Some(("minecraft:stone", 64)); 6];
        assert_eq!(
            farmer_harvest(250, &empty_seed, &full_out, &seeds, &other, 64),
            FarmerHarvest::default()
        );
        assert_eq!(
            farmer_harvest(250, &empty_seed, &empty_out, &[], &[], 64),
            FarmerHarvest::default(),
            "an empty loot roll refuses the harvest"
        );
    }

    #[test]
    fn the_farmer_plant_gates_at_700_fe_and_tilling_costs_another_350() {
        assert_eq!(
            farmer_plant(700, FarmerBelow::Farmland, true),
            FarmerPlant {
                planted: true,
                spent: FARMER_PLANT_USE,
                tilled: false,
            }
        );
        assert_eq!(
            farmer_plant(700, FarmerBelow::Tillable, true),
            FarmerPlant {
                planted: true,
                spent: 2 * FARMER_PLANT_USE,
                tilled: true,
            }
        );
        assert_eq!(
            farmer_plant(699, FarmerBelow::Farmland, true),
            FarmerPlant::default(),
            "the 700 FE gate holds even on farmland (:79)"
        );
        assert_eq!(
            farmer_plant(10_000, FarmerBelow::Other, true),
            FarmerPlant::default()
        );
        assert_eq!(
            farmer_plant(10_000, FarmerBelow::Farmland, false),
            FarmerPlant::default()
        );
    }

    #[test]
    fn the_farmer_plants_from_its_first_wheat_seed_slot_and_only_harvests_mature_wheat() {
        assert!(farmer_is_seed("minecraft:wheat_seeds"));
        assert!(!farmer_is_seed("minecraft:wheat"));
        assert!(!farmer_is_seed("minecraft:dirt"));
        let slots: [Option<(&str, u32)>; 6] = [
            Some(("minecraft:dirt", 1)),
            None,
            Some(("minecraft:wheat_seeds", 4)),
            Some(("minecraft:wheat_seeds", 2)),
            None,
            None,
        ];
        assert_eq!(farmer_seed_slot(&slots), Some(2));
        assert_eq!(farmer_seed_slot(&[None; 6]), None);
        assert!(farmer_harvestable("minecraft:wheat", Some(7)));
        assert!(!farmer_harvestable("minecraft:wheat", Some(6)));
        assert!(!farmer_harvestable("minecraft:wheat", None));
        assert!(!farmer_harvestable("minecraft:carrots", Some(7)));
    }

    #[test]
    fn the_farmer_placement_facing_is_horizontal_even_on_a_steep_look() {
        assert_eq!(farmer_horizontal_facing(0.0), Facing::North);
        assert_eq!(farmer_horizontal_facing(180.0), Facing::South);
        assert_eq!(farmer_horizontal_facing(90.0), Facing::East);
        assert_eq!(farmer_horizontal_facing(-90.0), Facing::West);
        assert_eq!(
            facing_for_placement(0.0, -89.0),
            Facing::Down,
            "the six-way rule answers a vertical facing on the same yaw"
        );
        assert_eq!(
            farmer_horizontal_facing(0.0),
            Facing::North,
            "the horizontal rule ignores that pitch entirely"
        );
    }

    #[test]
    fn the_breaker_only_breaks_what_its_slots_can_hold() {
        let empty: [Option<(&str, u32)>; 9] = [None; 9];
        assert!(breaker_can_add(&empty, &[("minecraft:cobblestone", 1)], 64));
        assert!(breaker_can_add(&empty, &[], 64), "no drops always fit");
        // A partial same-item stack tops up before an empty slot is spent.
        let mut partial = empty;
        partial[4] = Some(("minecraft:cobblestone", 63));
        assert!(breaker_can_add(
            &partial,
            &[("minecraft:cobblestone", 10)],
            64
        ));
        // A full inventory of a foreign item refuses the break (upstream leaves the
        // block standing), and a drop larger than the room refuses too.
        let full = [Some(("minecraft:stone", 64)); 9];
        assert!(!breaker_can_add(&full, &[("minecraft:cobblestone", 1)], 64));
        assert!(!breaker_can_add(
            &empty,
            &[("minecraft:cobblestone", 577)],
            64
        ));
        assert!(breaker_can_add(
            &empty,
            &[("minecraft:cobblestone", 576)],
            64
        ));
        // Two drops share one room accounting: with a single empty slot the first 64
        // fills it and the second drop has nowhere to go.
        let mut one_left = [Some(("minecraft:stone", 64)); 9];
        one_left[8] = None;
        assert!(breaker_can_add(
            &one_left,
            &[("minecraft:cobblestone", 64)],
            64
        ));
        assert!(!breaker_can_add(
            &one_left,
            &[("minecraft:cobblestone", 64), ("minecraft:dirt", 64)],
            64
        ));
    }

    #[test]
    fn the_inventory_fill_signal_scales_with_the_mean_fill() {
        assert_eq!(inventory_fill_signal(&[0; 9], 64), 0);
        assert_eq!(
            inventory_fill_signal(&[1, 0, 0, 0, 0, 0, 0, 0, 0], 64),
            1,
            "one item in nine slots already reads one notch (vanilla rounds up)"
        );
        assert_eq!(inventory_fill_signal(&[64; 9], 64), 15);
        assert_eq!(
            inventory_fill_signal(&[32; 9], 64),
            8,
            "half full reads floor(0.5 * 14) + 1"
        );
        assert_eq!(inventory_fill_signal(&[], 64), 0);
        assert_eq!(inventory_fill_signal(&[64; 9], 0), 0);
    }

    #[test]
    fn the_digger_range_doubles_per_consecutive_booster_above() {
        assert_eq!(digger_range(&[]), 2);
        assert_eq!(digger_range(&[false, true, true]), 2);
        assert_eq!(digger_range(&[true]), 4);
        assert_eq!(digger_range(&[true, true]), 8);
        assert_eq!(digger_range(&[true, true, true]), 16);
        assert_eq!(digger_range(&[true, false, true]), 4);
        assert_eq!(digger_range(&[true, true, true, true]), 16);
    }

    #[test]
    fn the_digger_charges_650_fe_or_triple_in_ore_mode() {
        assert_eq!(digger_energy_use(false), 650);
        assert_eq!(digger_energy_use(true), 1950);
        let empty: [Option<(&str, u32)>; 9] = [None; 9];
        let drops = DiggerCell::Drops(&[("minecraft:cobblestone", 1)]);
        assert_eq!(
            digger_mine(649, false, &empty, drops, 64),
            DiggerStep {
                broke: false,
                spent: 0,
                advanced: false,
            }
        );
        assert_eq!(
            digger_mine(650, false, &empty, drops, 64),
            DiggerStep {
                broke: true,
                spent: 650,
                advanced: true,
            }
        );
        assert_eq!(
            digger_mine(1949, true, &empty, drops, 64),
            DiggerStep {
                broke: false,
                spent: 0,
                advanced: false,
            }
        );
        assert_eq!(
            digger_mine(1950, true, &empty, drops, 64),
            DiggerStep {
                broke: true,
                spent: 1950,
                advanced: true,
            }
        );
    }

    #[test]
    fn the_digger_steps_over_empty_and_standing_cells_for_free() {
        let empty: [Option<(&str, u32)>; 9] = [None; 9];
        for cell in [DiggerCell::Empty, DiggerCell::Standing] {
            assert_eq!(
                digger_mine(650, false, &empty, cell, 64),
                DiggerStep {
                    broke: false,
                    spent: 0,
                    advanced: true,
                }
            );
            // Without the FE for one block the walk does not move at all.
            assert_eq!(
                digger_mine(0, false, &empty, cell, 64),
                DiggerStep {
                    broke: false,
                    spent: 0,
                    advanced: false,
                }
            );
        }
    }

    #[test]
    fn the_digger_stalls_on_a_cell_whose_drops_fit_nowhere() {
        let full: [Option<(&str, u32)>; 9] = [Some(("minecraft:dirt", 64)); 9];
        let drops = DiggerCell::Drops(&[("minecraft:cobblestone", 1)]);
        assert_eq!(
            digger_mine(200_000, false, &full, drops, 64),
            DiggerStep {
                broke: false,
                spent: 0,
                advanced: false,
            }
        );
        // One merging slot frees the break.
        let mut roomy = full;
        roomy[0] = Some(("minecraft:cobblestone", 63));
        assert!(digger_mine(200_000, false, &roomy, drops, 64).broke);
    }

    #[test]
    fn the_digger_walk_visits_each_layer_in_raster_order_then_descends() {
        let mut digger = VerticalDigger::default();
        digger.ensure_started(100, -64, 2);
        assert_eq!(
            digger,
            VerticalDigger {
                check_x: -2,
                check_y: 99,
                check_z: -2,
                only_ores: false,
            }
        );
        assert!(!digger.finished(-64));
        // Five cells along x at z=-2, then the cursor wraps to the next z row.
        for expected_x in [-1, 0, 1, 2] {
            digger.advance(2);
            assert_eq!(
                (digger.check_x, digger.check_y, digger.check_z),
                (expected_x, 99, -2)
            );
        }
        digger.advance(2);
        assert_eq!(
            (digger.check_x, digger.check_y, digger.check_z),
            (-2, 99, -1)
        );
        // The rest of the layer (20 cells left), then one layer down at the corner.
        for _ in 0..20 {
            digger.advance(2);
        }
        assert_eq!(
            (digger.check_x, digger.check_y, digger.check_z),
            (-2, 98, -2)
        );
        // ensure_started never disturbs a running walk.
        digger.ensure_started(100, -64, 2);
        assert_eq!(
            (digger.check_x, digger.check_y, digger.check_z),
            (-2, 98, -2)
        );
        // Descending onto the build-height floor finishes the walk.
        let mut last = VerticalDigger {
            check_x: 2,
            check_y: -63,
            check_z: 2,
            only_ores: true,
        };
        last.advance(2);
        assert_eq!(last.check_y, -64);
        assert!(last.finished(-64));
    }

    #[test]
    fn a_restored_digger_cursor_is_clamped_into_the_widest_walk() {
        assert_eq!(
            restored_vertical_digger(999, 42, -999, true),
            VerticalDigger {
                check_x: 16,
                check_y: 42,
                check_z: -16,
                only_ores: true,
            }
        );
        assert_eq!(
            restored_vertical_digger(-1, VERTICAL_DIGGER_NOT_STARTED, 3, false).check_y,
            VERTICAL_DIGGER_NOT_STARTED
        );
    }

    #[test]
    fn the_long_range_walk_needs_forty_fe_before_it_moves() {
        let empty: [Option<(&str, u32)>; 9] = [None; 9];
        let cells = [
            LongRangeCell::Drops(&[("minecraft:cobblestone", 1)]),
            LongRangeCell::Drops(&[("minecraft:cobblestone", 1)]),
            LongRangeCell::Drops(&[("minecraft:cobblestone", 1)]),
        ];
        // 39 FE could afford seven blocks, but upstream's gate is on the whole range:
        // nothing fires (TileEntityLongRangeBreaker.doWork's outer if).
        let walk = long_range_walk(39, &empty, &cells, 64);
        assert!(walk.broken.is_empty(), "39 FE fires nothing: {walk:?}");
        assert_eq!(walk.spent, 0);
        // At the gate the wall breaks in order at 5 FE a block, not 40 up front.
        let walk = long_range_walk(LONG_RANGE_FIRE_ENERGY, &empty, &cells, 64);
        assert_eq!(walk.broken, [0, 1, 2]);
        assert_eq!(walk.spent, 3 * LONG_RANGE_ENERGY_USE);
    }

    #[test]
    fn the_long_range_walk_steps_over_air_and_unbreakable_without_charging() {
        let empty: [Option<(&str, u32)>; 9] = [None; 9];
        let cells = [
            LongRangeCell::Empty,
            LongRangeCell::Standing,
            LongRangeCell::Drops(&[("minecraft:cobblestone", 1)]),
            LongRangeCell::Empty,
            LongRangeCell::Drops(&[("minecraft:cobblestone", 1)]),
        ];
        let walk = long_range_walk(100, &empty, &cells, 64);
        assert_eq!(
            walk.broken,
            [2, 4],
            "the walk does not stop at a gap or a wall it cannot take"
        );
        assert_eq!(walk.spent, 2 * LONG_RANGE_ENERGY_USE);
    }

    #[test]
    fn the_long_range_walk_never_reaches_past_eight_cells() {
        let empty: [Option<(&str, u32)>; 9] = [None; 9];
        let cells = [LongRangeCell::Drops(&[("minecraft:cobblestone", 1)]); 12];
        let walk = long_range_walk(LONG_RANGE_CAPACITY, &empty, &cells, 64);
        assert_eq!(walk.broken.len(), LONG_RANGE_BLOCKS);
        assert_eq!(walk.broken.last(), Some(&(LONG_RANGE_BLOCKS - 1)));
        assert_eq!(walk.spent, 8 * LONG_RANGE_ENERGY_USE);
    }

    #[test]
    fn the_long_range_walk_applies_the_room_gate_as_it_goes() {
        // One empty slot: the first cell's 63 cobblestone fill it partly, the second cell of
        // the same item fits by merging to 64, a foreign drop does not — and indices stay
        // ordered. (A full 64 stack has no merge room: the next cobblestone is refused.)
        let mut slots: [Option<(&str, u32)>; 9] = [Some(("minecraft:stone", 64)); 9];
        slots[8] = None;
        let cells = [
            LongRangeCell::Drops(&[("minecraft:cobblestone", 63)]),
            LongRangeCell::Drops(&[("minecraft:cobblestone", 1)]),
            LongRangeCell::Drops(&[("minecraft:dirt", 1)]),
            LongRangeCell::Drops(&[("minecraft:cobblestone", 1)]),
        ];
        let walk = long_range_walk(100, &slots, &cells, 64);
        assert_eq!(walk.broken, [0, 1]);
        assert_eq!(walk.spent, 2 * LONG_RANGE_ENERGY_USE);
        // A full inventory refuses every cell even fully charged.
        let full = [Some(("minecraft:stone", 64)); 9];
        let walk = long_range_walk(100, &full, &cells, 64);
        assert!(walk.broken.is_empty());
        assert_eq!(walk.spent, 0);
    }

    #[test]
    fn a_restored_long_range_energy_clamps_into_its_buffer() {
        assert_eq!(restored_long_range_energy(-5), 0);
        assert_eq!(restored_long_range_energy(40), 40);
        assert_eq!(restored_long_range_energy(99_999), LONG_RANGE_CAPACITY);
    }

    #[test]
    fn a_fluid_machine_fires_every_sixteenth_tick_and_freezes_under_redstone() {
        let mut machine = FluidMachine::collector();
        // Tick 1 only reloads the cycle (currentTime 0 -> 15); the firing lands 15 ticks on.
        assert!(!machine.tick(Signal::Off));
        assert_eq!(machine.cycle, FLUID_CYCLE_TICKS);
        for _ in 0..14 {
            assert!(!machine.tick(Signal::Off));
        }
        assert!(machine.tick(Signal::Off), "the sixteenth tick fires");
        assert_eq!(machine.cycle, 0);
        // Powered, the cycle freezes where it stands.
        let mut frozen = FluidMachine {
            cycle: 7,
            ..FluidMachine::collector()
        };
        for _ in 0..20 {
            assert!(!frozen.tick(Signal::On));
        }
        assert_eq!(frozen.cycle, 7, "a neighbour signal stops the cycle");
        // Unpowered again, the same countdown resumes and fires.
        for _ in 0..6 {
            assert!(!frozen.tick(Signal::Off));
        }
        assert!(frozen.tick(Signal::Off));
    }

    #[test]
    fn a_pulse_fluid_machine_fires_once_per_rising_edge() {
        let mut machine = FluidMachine {
            pulse: true,
            ..FluidMachine::collector()
        };
        for _ in 0..32 {
            assert!(
                !machine.tick(Signal::Off),
                "pulse mode never free-runs its cycle"
            );
        }
        assert_eq!(machine.cycle, 0, "the cycle is untouched in pulse mode");
        assert!(machine.tick(Signal::On), "the rising edge fires once");
        assert!(!machine.tick(Signal::On), "a held signal does not refire");
        assert!(!machine.tick(Signal::Off));
        assert!(machine.tick(Signal::On), "the next edge fires again");
    }

    #[test]
    fn a_restored_fluid_machine_clamps_its_cycle_and_tank() {
        assert_eq!(
            restored_fluid_machine(true, 99, true, "minecraft:water", 99_999),
            FluidMachine {
                placer: true,
                cycle: FLUID_CYCLE_TICKS,
                pulse: true,
                signal: Signal::Off,
                fluid: "minecraft:water".to_owned(),
                mb: FLUID_TANK_CAPACITY_MB,
            }
        );
        assert_eq!(
            restored_fluid_machine(false, -1, false, "minecraft:water", -1),
            FluidMachine::collector()
        );
        assert_eq!(
            ComparatorMachine::from_block("actuallyadditions:fluid_collector"),
            Some(ComparatorMachine::FluidCollector)
        );
        assert_eq!(
            ComparatorMachine::from_block("actuallyadditions:fluid_placer"),
            Some(ComparatorMachine::FluidPlacer)
        );
        // (int)(mb / 8000 * 15): one bucket reads 1, a full tank reads 15.
        assert_eq!(analog_strength(ComparatorMachine::FluidCollector, 0), 0);
        assert_eq!(analog_strength(ComparatorMachine::FluidPlacer, 1_000), 1);
        assert_eq!(
            analog_strength(ComparatorMachine::FluidCollector, 4_000),
            7,
            "floor(4000 / 8000 * 15)"
        );
        assert_eq!(
            analog_strength(ComparatorMachine::FluidPlacer, FLUID_TANK_CAPACITY_MB),
            15
        );
    }

    #[test]
    fn the_lava_factory_shape_reads_its_four_casings_and_the_cell_above() {
        assert_eq!(factory_shape(true, FactoryAbove::Air), FactoryShape::HasAir);
        assert_eq!(
            factory_shape(true, FactoryAbove::Lava),
            FactoryShape::HasLava
        );
        assert_eq!(
            factory_shape(true, FactoryAbove::Other),
            FactoryShape::Incomplete
        );
        for above in [FactoryAbove::Air, FactoryAbove::Lava, FactoryAbove::Other] {
            assert_eq!(
                factory_shape(false, above),
                FactoryShape::Incomplete,
                "one missing casing makes the whole shape incomplete"
            );
        }
    }

    #[test]
    fn a_lava_factory_cycle_spends_exactly_150000_fe_per_lava_block() {
        assert_eq!(LAVA_FACTORY_CAPACITY, 300_000);
        assert_eq!(LAVA_FACTORY_MAX_INSERT, 2_000);
        assert_eq!(LAVA_FACTORY_ENERGY_USE, 150_000);
        assert_eq!(LAVA_FACTORY_WORK_TICKS, 200);
        // One full buffer is exactly two lava blocks: 200 qualifying ticks a block, 150000 FE
        // spent on the firing tick and none before it.
        let mut factory = LavaFactory {
            energy: LAVA_FACTORY_CAPACITY,
            work: 0,
        };
        for cycle in 0..2 {
            for tick in 0..LAVA_FACTORY_WORK_TICKS {
                let made = factory.tick(FactoryShape::HasAir);
                if tick + 1 < LAVA_FACTORY_WORK_TICKS {
                    assert!(!made, "cycle {cycle} tick {tick} must not fire early");
                    assert_eq!(
                        factory.energy,
                        LAVA_FACTORY_CAPACITY - cycle * 150_000,
                        "no FE is spent before the firing tick"
                    );
                } else {
                    assert!(made, "the 200th qualifying tick makes the lava");
                }
            }
            assert_eq!(factory.work, 0, "the counter resets on firing");
            assert_eq!(
                factory.energy,
                LAVA_FACTORY_CAPACITY - (cycle + 1) * 150_000
            );
        }
        // An empty buffer at a complete shape never fires.
        for _ in 0..LAVA_FACTORY_WORK_TICKS {
            assert!(!factory.tick(FactoryShape::HasAir));
        }
        assert_eq!(factory.energy, 0);
    }

    #[test]
    fn an_incomplete_unpowered_or_lava_capped_lava_factory_stays_inert() {
        // Incomplete shape: the counter is zeroed every tick and no FE is spent.
        let mut factory = LavaFactory {
            energy: 300_000,
            work: 150,
        };
        for _ in 0..250 {
            assert!(!factory.tick(FactoryShape::Incomplete));
        }
        assert_eq!(factory.work, 0, "an incomplete tick zeroes the counter");
        assert_eq!(factory.energy, 300_000, "incomplete spends nothing");
        // Lava already above: equally inert, FE kept.
        let mut factory = LavaFactory {
            energy: 150_000,
            work: 199,
        };
        for _ in 0..250 {
            assert!(!factory.tick(FactoryShape::HasLava));
        }
        assert_eq!(factory.work, 0);
        assert_eq!(
            factory.energy, 150_000,
            "a lava-capped factory spends nothing"
        );
        // Underpowered: one FE short of ENERGY_USE never banks a tick.
        let mut factory = LavaFactory {
            energy: LAVA_FACTORY_ENERGY_USE - 1,
            work: 42,
        };
        for _ in 0..250 {
            assert!(!factory.tick(FactoryShape::HasAir));
        }
        assert_eq!(factory.work, 0);
        assert_eq!(factory.energy, LAVA_FACTORY_ENERGY_USE - 1);
        // Interruption: banked work is lost the tick the shape breaks, so the machine must
        // restart its 200 ticks from zero.
        let mut factory = LavaFactory {
            energy: 150_000,
            work: 0,
        };
        for _ in 0..199 {
            assert!(!factory.tick(FactoryShape::HasAir));
        }
        assert_eq!(factory.work, 199);
        assert!(!factory.tick(FactoryShape::Incomplete));
        assert_eq!(
            factory.work, 0,
            "one incomplete tick throws the banked work away"
        );
        assert!(!factory.tick(FactoryShape::HasAir));
        assert_eq!(factory.work, 1, "and the count starts again from zero");
    }

    #[test]
    fn a_restored_lava_factory_is_clamped_into_its_buffer_and_cycle() {
        assert_eq!(
            restored_lava_factory(999_999, 999),
            LavaFactory {
                energy: LAVA_FACTORY_CAPACITY,
                work: LAVA_FACTORY_WORK_TICKS - 1,
            }
        );
        assert_eq!(restored_lava_factory(-5, -5), LavaFactory::default());
        assert_eq!(
            restored_lava_factory(150_000, 200),
            LavaFactory {
                energy: 150_000,
                work: 199,
            },
            "a restored counter at the firing tick must not begin there"
        );
    }

    #[test]
    fn an_xp_solidifier_banks_points_until_they_cover_whole_items() {
        let mut solidifier = XpSolidifier::default();
        solidifier.absorb(3);
        assert_eq!(
            solidifier,
            XpSolidifier {
                amount: 0,
                points: 3
            },
            "three points are below one solidified item"
        );
        solidifier.absorb(13);
        assert_eq!(
            solidifier,
            XpSolidifier {
                amount: 2,
                points: 0
            },
            "16 points bank exactly two items"
        );
        solidifier.absorb(17);
        assert_eq!(
            solidifier,
            XpSolidifier {
                amount: 4,
                points: 0
            },
            "upstream resets the remainder on conversion (17 points: 2 items, 1 point lost)"
        );
    }

    #[test]
    fn a_powered_xp_solidifier_absorbs_no_orbs() {
        let mut solidifier = XpSolidifier::default();
        assert_eq!(solidifier.absorb_orbs(true, &[16, 37]), 0);
        assert_eq!(solidifier, XpSolidifier::default());
        assert_eq!(solidifier.absorb_orbs(false, &[16, 3]), 2);
        assert_eq!(
            solidifier,
            XpSolidifier {
                amount: 2,
                points: 3
            }
        );
    }

    #[test]
    fn the_xp_solidifier_banks_into_the_output_and_never_grows_a_foreign_stack() {
        // Empty slot 0 takes a full stack's worth at most.
        let mut solidifier = XpSolidifier {
            amount: 70,
            points: 0,
        };
        assert_eq!(solidifier.bank_to_output(None), 64);
        assert_eq!(solidifier.amount, 6);
        // A solidified stack grows toward 64.
        assert_eq!(solidifier.bank_to_output(Some((true, 62))), 2);
        assert_eq!(solidifier.amount, 4);
        // A full output takes none, and a foreign stack is never grown.
        assert_eq!(solidifier.bank_to_output(Some((true, 64))), 0);
        assert_eq!(solidifier.bank_to_output(Some((false, 10))), 0);
        assert_eq!(
            solidifier.amount, 4,
            "nothing moved for a full or foreign slot 0"
        );
    }

    #[test]
    fn the_xp_solidifier_melts_slot_1_into_the_bank_within_its_headroom() {
        let mut solidifier = XpSolidifier::default();
        assert_eq!(solidifier.melt(3), 3);
        assert_eq!(solidifier.amount, 3);
        assert_eq!(solidifier.melt(0), 0);
        let mut nearly_full = XpSolidifier {
            amount: i32::MAX - 2,
            points: 0,
        };
        assert_eq!(nearly_full.melt(5), 2, "only the headroom melts");
        assert_eq!(nearly_full.amount, i32::MAX);
        assert_eq!(nearly_full.melt(5), 0, "a full bank melts nothing");
    }

    #[test]
    fn a_restored_xp_solidifier_clamps_negative_counters_to_zero() {
        assert_eq!(restored_xp_solidifier(-9, -3), XpSolidifier::default());
        assert_eq!(
            restored_xp_solidifier(12, 5),
            XpSolidifier {
                amount: 12,
                points: 5
            }
        );
    }

    #[test]
    fn solidified_experience_use_grants_points_and_spends_unless_creative() {
        assert_eq!(SOLID_XP_AMOUNT, 8);
        assert_eq!(solidified_use(4, false, false), (8, 1));
        assert_eq!(solidified_use(4, true, false), (32, 4));
        assert_eq!(solidified_use(4, true, true), (32, 0));
        assert_eq!(solidified_use(4, false, true), (8, 0));
        assert_eq!(solidified_use(0, true, false), (0, 0));
    }

    #[test]
    fn the_xp_solidifier_comparator_reads_its_inventory_fill() {
        assert_eq!(inventory_signal([0, 0], 64), 0);
        assert_eq!(inventory_signal([64, 0], 64), 8);
        assert_eq!(inventory_signal([64, 64], 64), 15);
        assert_eq!(inventory_signal([2, 0], 64), 1);
        assert_eq!(inventory_signal([32, 0], 64), 4);
    }

    #[test]
    fn the_ranged_collector_sweeps_every_unpowered_tick_in_level_mode_and_never_powered() {
        let mut collector = RangedCollector::default();
        assert!(
            collector.tick(Signal::Off),
            "level mode sweeps on the first tick"
        );
        assert!(
            collector.tick(Signal::Off),
            "level mode sweeps every tick, no cycle"
        );
        assert!(
            !collector.tick(Signal::On),
            "a powered collector sweeps nothing"
        );
        assert!(
            !collector.tick(Signal::On),
            "a held signal still sweeps nothing"
        );
        assert!(collector.tick(Signal::Off), "unpowering resumes the sweep");
    }

    #[test]
    fn the_ranged_collector_in_pulse_mode_sweeps_once_per_rising_edge() {
        let mut collector = RangedCollector {
            pulse: true,
            ..RangedCollector::default()
        };
        assert!(!collector.tick(Signal::Off), "a low signal is no edge");
        assert!(collector.tick(Signal::On), "the rising edge sweeps");
        assert!(
            !collector.tick(Signal::On),
            "a held-low-then-high level does not refire"
        );
        assert!(
            !collector.tick(Signal::Off),
            "the falling edge sweeps nothing"
        );
        assert!(collector.tick(Signal::On), "the next edge sweeps again");
    }

    #[test]
    fn the_ranged_collector_filter_defaults_to_an_empty_whitelist_that_accepts_nothing() {
        let fresh = RangedCollector::default();
        assert!(fresh.whitelist);
        assert!(fresh.filter.is_empty());
        assert!(
            !fresh.accepts("minecraft:cobblestone"),
            "empty whitelist collects nothing"
        );
        let listed = RangedCollector {
            filter: vec!["minecraft:cobblestone".to_owned()],
            ..RangedCollector::default()
        };
        assert!(listed.accepts("minecraft:cobblestone"));
        assert!(!listed.accepts("minecraft:dirt"));
        let blacklist_empty = RangedCollector {
            whitelist: false,
            ..RangedCollector::default()
        };
        assert!(
            blacklist_empty.accepts("minecraft:cobblestone"),
            "empty blacklist accepts all"
        );
        let blacklist = RangedCollector {
            whitelist: false,
            filter: vec!["minecraft:dirt".to_owned()],
            ..RangedCollector::default()
        };
        assert!(!blacklist.accepts("minecraft:dirt"));
        assert!(blacklist.accepts("minecraft:cobblestone"));
    }

    #[test]
    fn the_ranged_collector_harness_filter_whitelists_the_named_item() {
        let mut collector = RangedCollector::default();
        collector.set_filter_item("minecraft:cobblestone");
        assert!(collector.whitelist);
        assert_eq!(collector.filter, vec!["minecraft:cobblestone"]);
        assert!(collector.accepts("minecraft:cobblestone"));
        assert!(!collector.accepts("minecraft:dirt"));
    }

    #[test]
    fn the_ranged_collector_box_is_pos_minus_6_to_pos_plus_6() {
        assert_eq!(RANGED_COLLECTOR_RANGE, 6);
        assert_eq!(
            ranged_collector_box([10, 100, -20]),
            ([4.0, 94.0, -26.0], [16.0, 106.0, -14.0])
        );
    }

    #[test]
    fn only_a_readable_non_positive_pickup_delay_clears_the_collector() {
        assert!(collector_delay_clear(Some(0)));
        assert!(collector_delay_clear(Some(-10)));
        assert!(!collector_delay_clear(Some(1)));
        assert!(!collector_delay_clear(Some(32_767)));
        assert!(!collector_delay_clear(None));
    }

    #[test]
    fn a_restored_ranged_collector_keeps_twelve_non_empty_filter_entries() {
        let mut filter: Vec<String> = (0..15)
            .map(|index| format!("minecraft:item_{index}"))
            .collect();
        filter.insert(0, String::new());
        let restored = restored_ranged_collector(true, false, filter);
        assert!(restored.pulse);
        assert!(!restored.whitelist);
        assert_eq!(restored.filter.len(), RANGED_COLLECTOR_FILTER_SLOTS);
        assert_eq!(restored.filter[0], "minecraft:item_0");
        assert_eq!(restored.filter[11], "minecraft:item_11");
    }

    #[test]
    fn a_coffee_cup_costs_500_ticks_150_fe_and_500_mb_of_water() {
        let mut coffee = CoffeeMachine {
            energy: COFFEE_ENERGY_USE * COFFEE_TICKS as i32,
            cache: COFFEE_CACHE_USE,
            water_fluid: "minecraft:water".to_owned(),
            water_mb: COFFEE_WATER_USE,
            ..CoffeeMachine::default()
        };
        assert!(coffee.can_brew(true, true));
        let mut finished = Step::Working;
        for tick in 0..COFFEE_TICKS {
            finished = coffee.tick(true, true);
            if tick + 1 < COFFEE_TICKS {
                assert_eq!(finished, Step::Working);
            }
        }
        assert_eq!(finished, Step::Finished);
        coffee.finish();
        assert_eq!(coffee.energy, 0, "500 ticks x 150 FE");
        assert_eq!(coffee.cache, 0);
        assert_eq!(coffee.water_mb, 0);
        assert_eq!(coffee.water_fluid, "minecraft:empty");
        assert_eq!(coffee.brew_time, 0);
        assert_eq!(COFFEE_CAPACITY, 300_000);
        assert_eq!(COFFEE_MAX_INSERT, 250);
        assert_eq!(COFFEE_TANK_CAPACITY_MB, 4_000);
    }

    #[test]
    fn a_fermented_spider_eye_is_a_coffee_ingredient_giving_invisibility() {
        let recipe = coffee_ingredient_recipe("minecraft:fermented_spider_eye")
            .expect("the jar's fermented_spider_eye coffee recipe");
        assert_eq!(recipe.max_amplifier, 2);
        assert_eq!(
            recipe.effects,
            &[CoffeeEffect {
                effect: "minecraft:invisibility",
                duration_seconds: 25,
                amplifier: 0,
            }]
        );
        assert!(
            coffee_ingredient_recipe("minecraft:stone").is_none(),
            "an item with no coffee_ingredient recipe is not an ingredient"
        );
        assert!(
            coffee_ingredient_recipe("actuallyadditions:coffee_beans").is_none(),
            "beans feed the cache, they are not an ingredient"
        );
    }

    #[test]
    fn ingredient_effects_merge_by_amplifier_and_stop_at_the_recipe_cap() {
        let eye = coffee_ingredient_recipe("minecraft:fermented_spider_eye").expect("eye recipe");
        let mut stored: Vec<StoredCoffeeEffect> = Vec::new();
        assert!(
            add_coffee_effects(&mut stored, eye),
            "the first eye is spent"
        );
        assert_eq!(
            stored,
            vec![StoredCoffeeEffect {
                effect: "minecraft:invisibility".to_owned(),
                duration_seconds: 25,
                amplifier: 0,
            }]
        );
        assert!(
            add_coffee_effects(&mut stored, eye),
            "the second eye merges"
        );
        assert_eq!(
            stored,
            vec![StoredCoffeeEffect {
                effect: "minecraft:invisibility".to_owned(),
                duration_seconds: 25,
                amplifier: 1,
            }],
            "merging raises the amplifier by one and keeps the duration (addEffectProperties addDur=false, addAmp=true)"
        );
        assert!(
            !add_coffee_effects(&mut stored, eye),
            "at max_amplifier the eye is not spent (amplifier 1 is not < max 2 - 1)"
        );
        assert_eq!(stored[0].amplifier, 1);
    }

    #[test]
    fn a_cup_with_no_ingredient_carries_nothing_and_drinking_multiplies_seconds_by_twenty() {
        assert!(drink_effects(&[]).is_empty(), "no ingredient, no effect");
        let stored = vec![StoredCoffeeEffect {
            effect: "minecraft:invisibility".to_owned(),
            duration_seconds: 25,
            amplifier: 0,
        }];
        assert_eq!(
            drink_effects(&stored),
            vec![StoredCoffeeEffect {
                effect: "minecraft:invisibility".to_owned(),
                duration_seconds: 500,
                amplifier: 0,
            }]
        );
    }

    #[test]
    fn milk_is_consumed_by_the_brew_but_adds_no_effect() {
        let milk = coffee_ingredient_recipe("minecraft:milk_bucket").expect("milk recipe");
        assert_eq!(milk.max_amplifier, 0);
        assert!(milk.effects.is_empty());
        let mut stored: Vec<StoredCoffeeEffect> = Vec::new();
        assert!(
            add_coffee_effects(&mut stored, milk),
            "upstream's MilkIngredient.effect always returns true: the bucket is spent"
        );
        assert!(stored.is_empty(), "milk adds no effect");
    }

    #[test]
    fn coffee_beans_only_feed_the_cache_while_there_is_room() {
        let mut coffee = CoffeeMachine {
            cache: COFFEE_CACHE_MAX - COFFEE_PER_BEAN,
            ..CoffeeMachine::default()
        };
        assert!(coffee.store(true), "one more bean fits");
        assert_eq!(coffee.cache, COFFEE_CACHE_MAX);
        assert!(!coffee.store(true), "a full cache refuses a bean");
        assert_eq!(coffee.cache, COFFEE_CACHE_MAX);
        assert!(!coffee.store(false), "an empty slot feeds nothing");
    }

    #[test]
    fn a_coffee_machine_without_water_or_fe_never_brews() {
        let mut coffee = CoffeeMachine {
            energy: COFFEE_ENERGY_USE,
            cache: COFFEE_CACHE_USE,
            water_fluid: "minecraft:lava".to_owned(),
            water_mb: COFFEE_WATER_USE,
            ..CoffeeMachine::default()
        };
        assert!(!coffee.can_brew(true, true), "a wrong fluid cannot brew");
        assert_eq!(coffee.tick(false, true), Step::Idle);
        assert_eq!(coffee.brew_time, 0);
        coffee.water_fluid = "minecraft:water".to_owned();
        assert_eq!(coffee.tick(true, true), Step::Working);
        assert_eq!(
            coffee.tick(true, true),
            Step::Starved,
            "one tick's FE is spent"
        );
        assert_eq!(coffee.brew_time, 1, "a starved brew holds its timer");
        assert_eq!(coffee.tick(false, true), Step::Idle);
        assert_eq!(coffee.brew_time, 0);
    }

    #[test]
    fn a_coffee_machine_starts_only_when_powered_and_then_brews_on() {
        let mut coffee = CoffeeMachine {
            energy: 1_000,
            cache: COFFEE_CACHE_USE,
            water_fluid: "minecraft:water".to_owned(),
            water_mb: COFFEE_WATER_USE,
            ..CoffeeMachine::default()
        };
        assert!(coffee.can_brew(true, true));
        assert_eq!(
            coffee.tick(true, false),
            Step::Idle,
            "upstream serverTick calls brew() only when brewTime > 0 or a neighbour signal \
             powers the machine"
        );
        assert_eq!(coffee.brew_time, 0);
        assert_eq!(coffee.energy, 1_000, "an unpowered machine spends nothing");
        assert_eq!(
            coffee.tick(true, true),
            Step::Working,
            "a signal starts the brew"
        );
        assert_eq!(
            coffee.tick(true, false),
            Step::Working,
            "once brewing, brew() keeps running without a signal"
        );
        assert_eq!(coffee.brew_time, 2);
        assert_eq!(
            coffee.tick(false, false),
            Step::Idle,
            "losing the cup while brewing resets the timer"
        );
        assert_eq!(coffee.brew_time, 0);
    }

    #[test]
    fn a_restored_coffee_machine_clamps_its_buffer_cache_water_and_timer() {
        assert_eq!(
            restored_coffee_machine(400_000, 900, "minecraft:water", 9_000, 600),
            CoffeeMachine {
                energy: COFFEE_CAPACITY,
                cache: COFFEE_CACHE_MAX,
                water_fluid: "minecraft:water".to_owned(),
                water_mb: COFFEE_TANK_CAPACITY_MB,
                brew_time: COFFEE_TICKS - 1,
            }
        );
        assert_eq!(
            restored_coffee_machine(-5, -1, "minecraft:empty", -1, -1),
            CoffeeMachine {
                water_fluid: "minecraft:empty".to_owned(),
                ..CoffeeMachine::default()
            }
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Slice 19 (0.2.20) — the Empowerer (`actuallyadditions:empowerer`).
//
// Read from `TileEntityEmpowerer.java`, `EmpowererRecipe.java` and `EmpoweringRecipeGenerator.java`
// (upstream `cd9d9c63`). The machine itself has one slot (the base item) and no energy buffer: the
// four `TileEntityDisplayStand`s three blocks away down the four horizontal directions each hold a
// modifier item and a `CustomEnergyStorage(80000, 1000, 0)`, and the crafting spends
// `energy_per_stand / time` FE from **each** stand on every tick it works. Nothing here is invented
// from the name: the numbers are the generator's own `EmpoweringBuilder.builder(result, base,
// energy, time, color).addModifier(...)` rows.
// ---------------------------------------------------------------------------------------------

/// `TileEntityDisplayStand`'s own storage is `new CustomEnergyStorage(80000, 1000, 0)`.
pub const DISPLAY_STAND_CAPACITY: i32 = 80_000;
/// Its insert is 1,000 FE a call and it gives none out.
pub const DISPLAY_STAND_MAX_INSERT: i32 = 1_000;

/// The four horizontal offsets a stand sits at: `Direction.from2DDataValue(i)` for `i` in 0..=3,
/// three blocks out (`TileEntityEmpowerer.getNearbyStands`).
pub const EMPOWERER_STAND_DISTANCE: i32 = 3;

/// `EmpowererRecipe.NAME` — the custom recipe type the jar's `energizing` table declares.
pub const EMPOWERER_RECIPE_TYPE: &str = "actuallyadditions:empowering";

/// The four stand offsets in `Direction.from2DDataValue` order: south, west, north, east.
/// `Direction.from2DDataValue(0..=3)` is `SOUTH, WEST, NORTH, EAST` (the 2D values are the four
/// horizontals in that order), which is the order `getNearbyStands` fills its array in.
#[must_use]
pub fn empowerer_stand_offsets() -> [[i32; 3]; 4] {
    [
        [0, 0, EMPOWERER_STAND_DISTANCE],
        [-EMPOWERER_STAND_DISTANCE, 0, 0],
        [0, 0, -EMPOWERER_STAND_DISTANCE],
        [EMPOWERER_STAND_DISTANCE, 0, 0],
    ]
}

/// One `empowering` recipe as the pure rules need it: the base ingredient's acceptable ids, the
/// output, each of the four modifiers' acceptable ids, the energy **per stand** and the time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmpoweringRecipe {
    pub output: String,
    pub output_count: i32,
    pub base: Vec<String>,
    pub modifiers: Vec<Vec<String>>,
    pub energy_per_stand: i32,
    pub time: i32,
}

impl EmpoweringRecipe {
    /// `EmpowererRecipe.matches`: the base must match and all four stands must hold an item, then
    /// each stand is tried against the modifiers **in order**, taking the first modifier not yet
    /// used that accepts it and marking it used; the recipe matches only when all four were
    /// claimed. This is upstream's greedy `unused[0]`-first walk, including its consequence:
    /// four stands holding the same item match only when a recipe lists that item in four
    /// distinct modifier slots. `accepts(modifier, stand, item)` is the membership test the
    /// caller supplies — bare id equality here, the host's tag-aware `Ingredient.test` in the
    /// glue, where a `#tag` modifier must accept its members.
    #[must_use]
    pub fn matches_accepting(
        &self,
        base: &str,
        stands: &[Option<&str>; 4],
        accepts: &dyn Fn(usize, usize, &str) -> bool,
    ) -> bool {
        if !self.base.iter().any(|id| id == base) {
            return false;
        }
        if stands.iter().any(Option::is_none) {
            return false;
        }
        let mut unused = [true; 4];
        let mut claimed = 0;
        for (stand_index, slot) in stands.iter().enumerate() {
            let Some(slot) = slot else { continue };
            for (index, still_free) in unused.iter_mut().enumerate().take(self.modifiers.len()) {
                if *still_free && accepts(index, stand_index, slot) {
                    *still_free = false;
                    claimed += 1;
                    break;
                }
            }
        }
        // Upstream compares `matches.size() == 4`, where `matches` collects the modifiers it
        // claimed; a stand that accepts nothing lowers the count, so four claims means four
        // stands each accepted a distinct modifier slot.
        claimed == 4
    }

    /// [`Self::matches_accepting`] with bare id equality: a modifier accepts the item ids it
    /// lists (a `#tag` entry therefore accepts only that literal string, which no real item
    /// id is — the glue uses the accepting form with host-resolved ingredients).
    #[must_use]
    pub fn matches(&self, base: &str, stands: &[Option<&str>; 4]) -> bool {
        self.matches_accepting(base, stands, &|modifier, _, id| {
            self.modifiers[modifier].iter().any(|entry| entry == id)
        })
    }

    /// `recipe.getEnergyPerStand() / recipe.getTime()` — the integer division every stand pays
    /// each working tick (`TileEntityEmpowerer.serverTick`).
    #[must_use]
    pub fn energy_per_tick(&self) -> i32 {
        if self.time <= 0 {
            return 0;
        }
        self.energy_per_stand / self.time
    }

    /// The whole recipe's cost across the four stands over its run.
    #[must_use]
    pub fn total_energy(&self) -> i64 {
        i64::from(self.energy_per_tick()) * i64::from(self.time) * 4
    }
}

/// One tick's outcome for the Empowerer, mirroring `CoffeeMachine`'s [`Step`] vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmpowerStep {
    /// No recipe matched: upstream resets `processTime` and clears `currentRecipe`.
    Idle,
    /// The recipe matched but at least one stand cannot pay its share; the timer holds.
    Starved,
    /// The tick advanced the timer without finishing.
    Working,
    /// The timer reached the recipe's time: the output replaces the base and every stand loses one.
    Finished,
}

/// The Empowerer's own state: the base slot's item (read from the container), the timer and the
/// matched recipe's identity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Empowerer {
    pub base: Option<String>,
    pub process_time: u32,
    pub current_recipe: Option<String>,
}

impl Empowerer {
    /// One server tick. `stands` is each stand's `(item, energy)`; `recipe` is the jar recipe the
    /// four stands and the base item matched (the glue looks it up, the rule does not).
    ///
    /// Upstream's order matters and is reproduced: a match sets `currentRecipe` and resets nothing;
    /// with a match, every stand must hold at least `energy_per_stand / time`, else the timer holds
    /// (`hasPower == false`); with power, the timer advances, every stand is drained **and** — at the
    /// end — every stand loses one modifier, and the base is replaced by the output.
    pub fn tick(
        &mut self,
        recipe: Option<&EmpoweringRecipe>,
        stands: &[(Option<String>, i32); 4],
        stands_pay: &mut [bool; 4],
    ) -> EmpowerStep {
        let Some(recipe) = recipe else {
            self.process_time = 0;
            self.current_recipe = None;
            return EmpowerStep::Idle;
        };
        self.current_recipe = Some(recipe.output.clone());
        let share = recipe.energy_per_tick();
        let mut has_power = true;
        for (index, (_, energy)) in stands.iter().enumerate() {
            let can_pay = *energy >= share;
            stands_pay[index] = can_pay;
            has_power &= can_pay;
        }
        if !has_power {
            return EmpowerStep::Starved;
        }
        self.process_time = self.process_time.saturating_add(1);
        if self.process_time >= recipe.time.max(0) as u32 {
            self.process_time = 0;
            self.current_recipe = None;
            self.base = Some(recipe.output.clone());
            return EmpowerStep::Finished;
        }
        EmpowerStep::Working
    }
}

/// What a placed Empowerer restores: the timer clamped inside the shortest recipe's range. The base
/// item is the container's slot 0 and the recipe is re-matched on the first tick, so neither is
/// carried here (upstream saves `ProcessTime` only).
#[must_use]
pub fn restored_empowerer(process_time: i32) -> Empowerer {
    Empowerer {
        base: None,
        process_time: process_time.max(0) as u32,
        current_recipe: None,
    }
}

/// The carried empowering recipes, decoded from `EmpoweringRecipeGenerator.buildRecipes`
/// (upstream `cd9d9c63`): a Restonia Crystal plus red dye, a nether brick, redstone dust and a
/// brick gives the empowered crystal, an Enori Crystal plus gray dye, a snowball, a stone
/// button and a cobblestone gives the empowered enori crystal, a Diamatine Crystal plus
/// light-blue dye, two clay balls and a clay block gives the empowered diamatine crystal,
/// a Palis Crystal plus cyan dye and three prismarine shards gives the empowered palis
/// crystal, and an Emeradic Crystal plus a lime dye, short grass, a sapling and a slime ball
/// gives the empowered emeradic crystal, and a Void Crystal plus a black dye, a coal, a flint and
/// a stone gives the empowered void crystal, 5,000 FE per stand over 50 ticks each. The
/// generator's other rows name crystals and blocks this package does not ship, so they are
/// not carried - the rule table takes whatever rows the content declares.
#[must_use]
pub fn carried_empowering_recipes() -> Vec<EmpoweringRecipe> {
    vec![
        EmpoweringRecipe {
            output: "actuallyadditions:empowered_restonia_crystal".to_owned(),
            output_count: 1,
            base: vec!["actuallyadditions:restonia_crystal".to_owned()],
            modifiers: vec![
                vec!["#c:dyes/red".to_owned()],
                vec!["minecraft:nether_brick".to_owned()],
                vec!["#c:dusts/redstone".to_owned()],
                vec!["minecraft:brick".to_owned()],
            ],
            energy_per_stand: 5_000,
            time: 50,
        },
        EmpoweringRecipe {
            output: "actuallyadditions:empowered_enori_crystal".to_owned(),
            output_count: 1,
            base: vec!["actuallyadditions:enori_crystal".to_owned()],
            modifiers: vec![
                vec!["#c:dyes/gray".to_owned()],
                vec!["minecraft:snowball".to_owned()],
                vec!["minecraft:stone_button".to_owned()],
                vec!["#c:cobblestones".to_owned()],
            ],
            energy_per_stand: 5_000,
            time: 50,
        },
        EmpoweringRecipe {
            output: "actuallyadditions:empowered_diamatine_crystal".to_owned(),
            output_count: 1,
            base: vec!["actuallyadditions:diamatine_crystal".to_owned()],
            modifiers: vec![
                vec!["#c:dyes/light_blue".to_owned()],
                vec!["minecraft:clay_ball".to_owned()],
                vec!["minecraft:clay_ball".to_owned()],
                vec!["minecraft:clay".to_owned()],
            ],
            energy_per_stand: 5_000,
            time: 50,
        },
        EmpoweringRecipe {
            output: "actuallyadditions:empowered_palis_crystal".to_owned(),
            output_count: 1,
            base: vec!["actuallyadditions:palis_crystal".to_owned()],
            modifiers: vec![
                vec!["#c:dyes/cyan".to_owned()],
                vec!["minecraft:prismarine_shard".to_owned()],
                vec!["minecraft:prismarine_shard".to_owned()],
                vec!["minecraft:prismarine_shard".to_owned()],
            ],
            energy_per_stand: 5_000,
            time: 50,
        },
        EmpoweringRecipe {
            output: "actuallyadditions:empowered_emeradic_crystal".to_owned(),
            output_count: 1,
            base: vec!["actuallyadditions:emeradic_crystal".to_owned()],
            modifiers: vec![
                vec!["#c:dyes/lime".to_owned()],
                vec!["minecraft:short_grass".to_owned()],
                vec!["#minecraft:saplings".to_owned()],
                vec!["#c:slimeballs".to_owned()],
            ],
            energy_per_stand: 5_000,
            time: 50,
        },
        EmpoweringRecipe {
            output: "actuallyadditions:empowered_void_crystal".to_owned(),
            output_count: 1,
            base: vec!["actuallyadditions:void_crystal".to_owned()],
            modifiers: vec![
                vec!["#c:dyes/black".to_owned()],
                vec!["#minecraft:coals".to_owned()],
                vec!["minecraft:flint".to_owned()],
                vec!["#c:stones".to_owned()],
            ],
            energy_per_stand: 5_000,
            time: 50,
        },
    ]
}

/// The jar's `data/actuallyadditions/recipe/rice_paper.json`, the shaped diagonal.
const RICE_PAPER_RECIPE: &str = "actuallyadditions:rice_paper";

/// The recipe to craft when one grid matches several: the jar's shaped rice paper wins over its
/// shapeless rice dough.
///
/// Both take three rice, and dough is shapeless, so it matches every grid paper's diagonal does;
/// under the first-match rule the diagonal made dough and `actuallyadditions:rice_paper` was
/// unreachable (measured in game). Paper's pattern matches only its exact diagonal, so choosing it
/// whenever it matches keeps dough for every other three-rice grid.
#[must_use]
pub fn chosen_recipe(recipes: &[String], choice: u32) -> u32 {
    match recipes.iter().position(|id| id == RICE_PAPER_RECIPE) {
        Some(index) => u32::try_from(index).unwrap_or(choice),
        None => choice,
    }
}

#[cfg(test)]
mod recipe_choice_tests {
    use super::*;

    fn ids(recipes: &[&str]) -> Vec<String> {
        recipes.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn the_rice_paper_diagonal_wins_over_the_shapeless_dough() {
        let dough_first = ids(&[
            "actuallyadditions:rice_dough",
            "actuallyadditions:rice_paper",
        ]);
        assert_eq!(
            chosen_recipe(&dough_first, 0),
            1,
            "paper is the second match"
        );
        let paper_first = ids(&[
            "actuallyadditions:rice_paper",
            "actuallyadditions:rice_dough",
        ]);
        assert_eq!(
            chosen_recipe(&paper_first, 1),
            0,
            "whichever order they come in"
        );
    }

    #[test]
    fn a_grid_without_paper_keeps_the_choice_it_was_given() {
        let recipes = ids(&["actuallyadditions:rice_dough", "minecraft:paper"]);
        assert_eq!(chosen_recipe(&recipes, 0), 0);
        assert_eq!(
            chosen_recipe(&recipes, 1),
            1,
            "the engine's choice is not overridden"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Slice 48 (0.2.49) - the Display Stand and the crystal chain items.
//
// Read from `TileEntityDisplayStand.java`, `BlockDisplayStand.java` and
// `EmpoweringRecipeGenerator.java` (upstream `cd9d9c63`). The Display Stand is one slot and a
// `CustomEnergyStorage(80000, 1000, 0)`; its stack limit is one (`getMaxStackSize`), so it holds
// exactly one modifier for the Empowerer. The crystal items are plain items: `enori_crystal` is
// the Atomic Reconstructor's iron-ingot conversion, `advanced_coil` a shaped craft.
// ---------------------------------------------------------------------------------------------

/// `TileEntityDisplayStand.getMaxStackSize` returns 1: one modifier per stand.
pub const DISPLAY_STAND_SLOT_LIMIT: u32 = 1;

/// What a click on a Display Stand does (`BlockDisplayStand.useItemOn`, no GUI half).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandClick {
    /// An empty slot under a held item: one item goes in.
    Insert,
    /// An empty hand over a filled slot: the item goes to the player.
    Take,
    /// Nothing in the hand or the slot: the click only reads the status.
    Read,
    /// The slot already holds something: it never merges or replaces.
    Refuse,
}

/// Decide a Display Stand click from the slot's item and the held item.
#[must_use]
pub fn stand_click(slot: Option<&str>, held: Option<&str>) -> StandClick {
    match (slot, held) {
        (None, None) => StandClick::Read,
        (None, Some(_)) => StandClick::Insert,
        (Some(_), None) => StandClick::Take,
        (Some(_), Some(_)) => StandClick::Refuse,
    }
}

/// What a placed Display Stand restores: its buffer clamped into
/// `CustomEnergyStorage(80000, 1000, 0)`. A stale or edited item can name any int.
#[must_use]
pub fn restored_stand(energy: i32) -> i32 {
    energy.clamp(0, DISPLAY_STAND_CAPACITY)
}

#[cfg(test)]
mod display_stand_tests {
    use super::*;

    #[test]
    fn an_empty_stand_takes_one_item_or_reads_the_status() {
        assert_eq!(
            stand_click(None, Some("minecraft:brick")),
            StandClick::Insert,
            "an empty hand with an item fills the empty slot"
        );
        assert_eq!(
            stand_click(None, None),
            StandClick::Read,
            "nothing in either hand or slot only reads"
        );
    }

    #[test]
    fn a_restored_stand_is_clamped_into_its_buffer() {
        assert_eq!(restored_stand(-5), 0, "a negative buffer is no buffer");
        assert_eq!(restored_stand(12_345), 12_345, "a real buffer survives");
        assert_eq!(
            restored_stand(99_999),
            80_000,
            "an edited item cannot exceed CustomEnergyStorage(80000, ...)"
        );
    }

    #[test]
    fn a_full_stand_refuses_a_second_item_and_an_empty_hand_takes_it() {
        assert_eq!(
            DISPLAY_STAND_SLOT_LIMIT, 1,
            "TileEntityDisplayStand.getMaxStackSize returns 1"
        );
        assert_eq!(
            stand_click(Some("minecraft:brick"), Some("minecraft:brick")),
            StandClick::Refuse,
            "the slot is full at one, even of the same item"
        );
        assert_eq!(
            stand_click(Some("minecraft:brick"), Some("minecraft:nether_brick")),
            StandClick::Refuse,
            "a different item never replaces one"
        );
        assert_eq!(
            stand_click(Some("minecraft:brick"), None),
            StandClick::Take,
            "an empty hand takes the stand's item"
        );
    }
}

#[cfg(test)]
mod charger_tests {
    use super::*;

    #[test]
    fn the_energizer_offers_the_buffer_limited_by_the_items_room() {
        assert_eq!(
            energizer_offer(4_000, 0, BATTERY_CAPACITY, false),
            4_000,
            "an empty battery takes the whole 4,000 buffer"
        );
        assert_eq!(
            energizer_offer(4_000, 198_000, BATTERY_CAPACITY, false),
            2_000,
            "a nearly full battery takes only its room"
        );
        assert_eq!(
            energizer_offer(4_000, BATTERY_CAPACITY, BATTERY_CAPACITY, false),
            0,
            "a full battery takes nothing"
        );
        assert_eq!(
            energizer_offer(0, 0, BATTERY_CAPACITY, false),
            0,
            "an empty buffer offers nothing"
        );
        assert_eq!(
            energizer_offer(4_000, 0, 0, false),
            0,
            "an item with no energy handler takes nothing"
        );
        assert_eq!(
            energizer_offer(4_000, 0, BATTERY_CAPACITY, true),
            0,
            "an occupied output slot stops the charge"
        );
        assert_eq!(
            energizer_offer(70_000, 0, BATTERY_CAPACITY, false),
            ENERGIZER_CAPACITY,
            "an over-capacity buffer is read at its capacity"
        );
    }

    #[test]
    fn a_full_battery_is_handed_off_only_while_the_buffer_holds_energy() {
        assert!(
            energizer_hands_off(BATTERY_CAPACITY, BATTERY_CAPACITY, 1_000),
            "a full battery leaves slot 0 while the buffer is charged"
        );
        assert!(
            !energizer_hands_off(BATTERY_CAPACITY, BATTERY_CAPACITY, 0),
            "upstream's hand-off is inside its storage > 0 block"
        );
        assert!(
            !energizer_hands_off(BATTERY_CAPACITY - 1, BATTERY_CAPACITY, 1_000),
            "a battery one FE short is not full"
        );
    }

    #[test]
    fn the_enervator_offers_the_buffers_room_limited_by_the_battery() {
        assert_eq!(
            enervator_offer(0, 10_000, BATTERY_CAPACITY, false),
            10_000,
            "an empty buffer takes the whole battery"
        );
        assert_eq!(
            enervator_offer(49_500, 10_000, BATTERY_CAPACITY, false),
            500,
            "a nearly full buffer takes only its room"
        );
        assert_eq!(
            enervator_offer(ENERVATOR_CAPACITY, 10_000, BATTERY_CAPACITY, false),
            0,
            "a full buffer takes nothing"
        );
        assert_eq!(
            enervator_offer(0, 0, BATTERY_CAPACITY, false),
            0,
            "an empty battery gives nothing"
        );
        assert_eq!(
            enervator_offer(0, 10_000, 0, false),
            0,
            "an item with no energy handler gives nothing"
        );
        assert_eq!(
            enervator_offer(0, 10_000, BATTERY_CAPACITY, true),
            0,
            "an occupied output slot stops the drain"
        );
    }

    #[test]
    fn an_empty_battery_is_handed_off_only_while_the_buffer_has_room() {
        assert!(
            enervator_hands_off(0, 1_000),
            "an empty battery leaves slot 0 while the buffer has room"
        );
        assert!(
            !enervator_hands_off(0, ENERVATOR_CAPACITY),
            "upstream reads canTakeUp only inside its storage < max block"
        );
        assert!(
            !enervator_hands_off(1, 1_000),
            "a battery holding one FE is not empty"
        );
    }

    #[test]
    fn a_saved_buffer_is_clamped_into_its_capacity() {
        assert_eq!(restored_charger(-5, ENERGIZER_CAPACITY), 0);
        assert_eq!(
            restored_charger(70_000, ENERGIZER_CAPACITY),
            ENERGIZER_CAPACITY
        );
        assert_eq!(restored_charger(1_234, ENERVATOR_CAPACITY), 1_234);
    }
}

// ---------------------------------------------------------------------------
// The Energy Laser Relay network
// ---------------------------------------------------------------------------

/// The three Energy Laser Relay block ids, one per tier (`ActuallyBlocks.LASER_RELAY`,
/// `LASER_RELAY_ADVANCED`, `LASER_RELAY_EXTREME`).
pub const RELAY_BLOCKS: [&str; 3] = [
    "actuallyadditions:laser_relay",
    "actuallyadditions:laser_relay_advanced",
    "actuallyadditions:laser_relay_extreme",
];

/// The energy relay's three tiers (`TileEntityLaserRelayEnergy` and its Advanced/Extreme
/// subclasses): each carries its own buffer and its own transfer loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelayTier {
    Basic,
    Advanced,
    Extreme,
}

impl RelayTier {
    /// Every tier, the jar's block order.
    pub const ALL: [Self; 3] = [Self::Basic, Self::Advanced, Self::Extreme];

    /// The tier a relay block id names, `None` for any other block.
    #[must_use]
    pub fn from_block_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.block_id() == id)
    }

    /// The tier's block id.
    #[must_use]
    pub fn block_id(self) -> &'static str {
        match self {
            Self::Basic => RELAY_BLOCKS[0],
            Self::Advanced => RELAY_BLOCKS[1],
            Self::Extreme => RELAY_BLOCKS[2],
        }
    }

    /// The relay's own energy cap: `CAP` is 1,000 on the basic tile, 10,000 on the advanced and
    /// 100,000 on the extreme one.
    #[must_use]
    pub fn cap(self) -> i32 {
        match self {
            Self::Basic => 1_000,
            Self::Advanced => 10_000,
            Self::Extreme => 100_000,
        }
    }

    /// The transfer loss in percent: `getLossPercentage` answers 5 / 8 / 10.
    #[must_use]
    pub fn loss_percent(self) -> i32 {
        match self {
            Self::Basic => 5,
            Self::Advanced => 8,
            Self::Extreme => 10,
        }
    }

    /// The readout's name, upstream's `block.actuallyadditions.laser_relay*` translation.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Basic => "Energy Laser Relay",
            Self::Advanced => "Advanced Energy Laser Relay",
            Self::Extreme => "Extreme Energy Laser Relay",
        }
    }
}

/// The basic item relay block id (`ActuallyBlocks.LASER_RELAY_ITEM`).
pub const ITEM_RELAY: &str = "actuallyadditions:laser_relay_item";
/// The advanced item relay block id (`ActuallyBlocks.LASER_RELAY_ITEM_ADVANCED`).
pub const ITEM_RELAY_ADVANCED: &str = "actuallyadditions:laser_relay_item_advanced";
/// The two item relay block ids, the item half of the Laser Relay family.
pub const ITEM_RELAY_BLOCKS: [&str; 2] = [ITEM_RELAY, ITEM_RELAY_ADVANCED];
/// The fluid relay block id (`ActuallyBlocks.LASER_RELAY_FLUIDS`).
pub const FLUID_RELAY: &str = "actuallyadditions:laser_relay_fluids";

/// A relay's LaserType (`LaserType`): the energy, item and fluid relays form separate
/// networks, and the Laser Wrench links two relays only of one type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaserKind {
    Energy,
    Item,
    Fluid,
}

/// One relay block: an energy tier, one of the two item relays, or the fluid relay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelayKind {
    Energy(RelayTier),
    Item { advanced: bool },
    Fluid,
}

impl RelayKind {
    /// Every relay block, the jar's order.
    pub const ALL: [Self; 6] = [
        Self::Energy(RelayTier::Basic),
        Self::Energy(RelayTier::Advanced),
        Self::Energy(RelayTier::Extreme),
        Self::Item { advanced: false },
        Self::Item { advanced: true },
        Self::Fluid,
    ];

    /// The relay a block id names, `None` for any other block.
    #[must_use]
    pub fn from_block_id(id: &str) -> Option<Self> {
        if let Some(tier) = RelayTier::from_block_id(id) {
            return Some(Self::Energy(tier));
        }
        match id {
            ITEM_RELAY => Some(Self::Item { advanced: false }),
            ITEM_RELAY_ADVANCED => Some(Self::Item { advanced: true }),
            FLUID_RELAY => Some(Self::Fluid),
            _ => None,
        }
    }

    /// The relay's block id.
    #[must_use]
    pub fn block_id(self) -> &'static str {
        match self {
            Self::Energy(tier) => tier.block_id(),
            Self::Item { advanced: false } => ITEM_RELAY_BLOCKS[0],
            Self::Item { advanced: true } => ITEM_RELAY_BLOCKS[1],
            Self::Fluid => FLUID_RELAY,
        }
    }

    /// The relay's LaserType: the wrench links only two of one type.
    #[must_use]
    pub fn laser_type(self) -> LaserKind {
        match self {
            Self::Energy(_) => LaserKind::Energy,
            Self::Item { .. } => LaserKind::Item,
            Self::Fluid => LaserKind::Fluid,
        }
    }

    /// The relay's item transfer priority (`TileEntityLaserRelayItem.getPriority`): 0 on the
    /// basic item relay, 10 on the advanced one (`super.getPriority() + 10`); the energy
    /// relays move FE and the fluid relay moves mB, so both have none.
    #[must_use]
    pub fn priority(self) -> i32 {
        match self {
            Self::Item { advanced: true } => 10,
            Self::Energy(_) | Self::Item { advanced: false } | Self::Fluid => 0,
        }
    }

    /// The readout's name, upstream's `block.actuallyadditions.laser_relay*` translation.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Energy(tier) => tier.name(),
            Self::Item { advanced: false } => "Item Laser Relay",
            Self::Item { advanced: true } => "Advanced Item Laser Relay",
            Self::Fluid => "Fluid Laser Relay",
        }
    }
}

/// Whether two relays may be linked by one wrench: the same LaserType
/// (`ItemLaserWrench.useOn`'s `savedRelay.type == relay.type`).
#[must_use]
pub fn relay_same_type(first: RelayKind, second: RelayKind) -> bool {
    first.laser_type() == second.laser_type()
}

/// Whether an advanced relay's whitelist admits `item` (`FilterSettings.check` with the
/// default whitelist mode): an entry naming the item admits it; with no match the whitelist
/// refuses (`return !whitelist`). An empty filter therefore admits nothing - the advanced
/// relay's default until its GUI (blocked at this pin) or the harness command sets one. The
/// basic relay has no filter and admits everything.
#[must_use]
pub fn relay_filter_allows(filter: &[String], item: &str) -> bool {
    filter.iter().any(|entry| entry == item)
}

/// The energy relay's transfer mode (`TileEntityLaserRelayEnergy.Mode`), cycled by a click with
/// the relay configure item (a redstone torch by default): `Both`, then `OutputOnly`, then
/// `InputOnly`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelayMode {
    Both,
    OutputOnly,
    InputOnly,
}

impl RelayMode {
    /// The next mode of the cycle (`Mode.getNext`).
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Both => Self::OutputOnly,
            Self::OutputOnly => Self::InputOnly,
            Self::InputOnly => Self::Both,
        }
    }

    /// The readout's word for the mode.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Both => "both",
            Self::OutputOnly => "output-only",
            Self::InputOnly => "input-only",
        }
    }

    /// The mode a saved int names (`0` both is the default of a fresh compound).
    #[must_use]
    pub fn from_saved(value: i32) -> Self {
        match value {
            1 => Self::OutputOnly,
            2 => Self::InputOnly,
            _ => Self::Both,
        }
    }

    /// The int the mode is saved as.
    #[must_use]
    pub fn saved(self) -> i32 {
        match self {
            Self::Both => 0,
            Self::OutputOnly => 1,
            Self::InputOnly => 2,
        }
    }
}

/// How far a link reaches without an upgrade (`TileEntityLaserRelay.MAX_DISTANCE`).
pub const RELAY_RANGE: i32 = 15;

/// The range upgrade's item id (`ActuallyItems.LASER_UPGRADE_RANGE`): the one item the relay's
/// single slot reads for a longer reach.
pub const RELAY_UPGRADE_RANGE: &str = "actuallyadditions:laser_upgrade_range";

/// How far a link reaches with the range upgrade in the relay's slot
/// (`TileEntityLaserRelay.MAX_DISTANCE_RANGED`).
pub const RELAY_RANGE_UPGRADED: i32 = 35;

/// The most relays one network walk visits: the port's guard (upstream's network has no size
/// limit; a cycle in the link table would otherwise walk forever).
pub const RELAY_NETWORK_MAX: usize = 256;

/// The ticks after an upgrade insert during which an empty-hand click must not take it
/// back: one click arrives as a use-on-block plus an air use (the akashictome fact at this
/// pin), and the second half would undo the first.
pub const UPGRADE_TAKE_GUARD: i64 = 5;

/// Whether an empty-hand click may take a relay's upgrade out, given the game time of the
/// last insert at that relay: a take within the guard is the insert click's second half.
#[must_use]
pub fn take_allowed(now: i64, inserted_at: Option<i64>) -> bool {
    match inserted_at {
        None => true,
        Some(at) => now.saturating_sub(at) >= UPGRADE_TAKE_GUARD,
    }
}

/// Whether an empty-hand click may take a relay's upgrade out at all: the **main hand** only,
/// and past the insert guard. One use press is dispatched for both hands (`startUseItem`'s
/// `for hand in Hand::BOTH`), so the off hand's empty click would otherwise take back what
/// the main hand just put in - measured in game: the wrench click after an insert emptied
/// the relay's slot (hosted run 50936522543).
#[must_use]
pub fn take_hand_allowed(main_hand: bool, now: i64, inserted_at: Option<i64>) -> bool {
    main_hand && take_allowed(now, inserted_at)
}

/// Whether two relays may be linked (`ItemLaserWrench.useOn`): different positions, and the
/// distance no more than the shorter of their ranges (`lowestRange`).
#[must_use]
pub fn relay_can_link(
    first: [i32; 3],
    second: [i32; 3],
    first_range: i32,
    second_range: i32,
) -> bool {
    if first == second {
        return false;
    }
    let range = i64::from(first_range.min(second_range).max(0));
    let [dx, dy, dz] = [
        i64::from(first[0]) - i64::from(second[0]),
        i64::from(first[1]) - i64::from(second[1]),
        i64::from(first[2]) - i64::from(second[2]),
    ];
    dx * dx + dy * dy + dz * dz <= range * range
}

/// The relay positions reachable from `start` over the link table, `start` first then
/// breadth-first: the connected component of upstream's `Network` pair set. `links` answers one
/// relay's stored link list; every position is visited once however many pairs name it, and the
/// walk stops at `limit`.
#[must_use]
pub fn relay_network(
    start: [i32; 3],
    limit: usize,
    links: &dyn Fn([i32; 3]) -> Vec<[i32; 3]>,
) -> Vec<[i32; 3]> {
    let mut seen = vec![start];
    let mut index = 0;
    while index < seen.len() && seen.len() < limit {
        let at = seen[index];
        index += 1;
        for next in links(at) {
            if seen.contains(&next) {
                continue;
            }
            seen.push(next);
            if seen.len() >= limit {
                break;
            }
        }
    }
    seen
}

/// The order an item network's relays are visited: highest priority first, ties keeping the
/// walk's order (`TileEntityItemInterface` sorts its `GenericItemHandlerInfo` by
/// `getPriority` descending before exposing the handlers; the advanced relay is +10).
#[must_use]
pub fn relay_priority_order(relays: &[([i32; 3], RelayKind)]) -> Vec<[i32; 3]> {
    let mut ordered = relays.to_vec();
    ordered.sort_by_key(|(_, kind)| std::cmp::Reverse(kind.priority()));
    ordered.into_iter().map(|(pos, _)| pos).collect()
}

/// The share one receiver is offered: the relay's transfer split evenly over `receivers`, and
/// the whole transfer when the split rounds to zero (`transferEnergyToReceiverInNeed`).
#[must_use]
pub fn relay_share(max_transfer: i32, receivers: usize) -> i32 {
    let Ok(count) = i32::try_from(receivers) else {
        return 0;
    };
    if count <= 0 {
        return 0;
    }
    let split = max_transfer / count;
    if split <= 0 { max_transfer } else { split }
}

/// The loss one transfer pays: `Mth.ceil(transferred * percentage / 100)`, waived when it would
/// swallow the whole transfer (upstream's small-number guard).
#[must_use]
pub fn relay_loss(transferred: i32, loss_percent: i32) -> i32 {
    if transferred <= 0 || loss_percent <= 0 {
        return 0;
    }
    // `Mth.ceil(transferred * (loss / 100))`, in integers: the ceiling of the exact product.
    let scaled = i64::from(transferred) * i64::from(loss_percent);
    let loss = i32::try_from((scaled + 99) / 100).unwrap_or(i32::MAX);
    // Upstream's small-number guard: a loss that would swallow the transfer is waived.
    if loss >= transferred { 0 } else { loss }
}

/// The cap one transfer between two relays uses: the lower of the two tiers' caps
/// (`Math.min(theRelay.getEnergyCap(), this.getEnergyCap())`).
#[must_use]
pub fn relay_effective_cap(first: RelayTier, second: RelayTier) -> i32 {
    first.cap().min(second.cap())
}

/// The loss one transfer between two relays pays: the higher of the two tiers' percentages
/// (`Math.max(theRelay.getLossPercentage(), this.getLossPercentage())`).
#[must_use]
pub fn relay_effective_loss(first: RelayTier, second: RelayTier) -> i32 {
    first.loss_percent().max(second.loss_percent())
}

/// A relay's link reach: 15, or 35 while its slot holds the range upgrade
/// (`TileEntityLaserRelay.getMaxRange` reads `inv.getStackInSlot(0)`).
#[must_use]
pub fn relay_range(upgrade: Option<&str>) -> i32 {
    if upgrade == Some(RELAY_UPGRADE_RANGE) {
        RELAY_RANGE_UPGRADED
    } else {
        RELAY_RANGE
    }
}

/// The links of one relay that fall outside its reach and are removed when the range shrinks
/// (`TileEntityLaserRelay.serverTick`: a pair whose squared distance is over the range squared
/// is removed once `lastRange` changes): exactly the positions a link at that range could not
/// have made.
#[must_use]
pub fn relay_out_of_range(links: &[[i32; 3]], at: [i32; 3], range: i32) -> Vec<[i32; 3]> {
    links
        .iter()
        .copied()
        .filter(|other| !relay_can_link(at, *other, range, range))
        .collect()
}

/// The Fluid Laser Relay's transfer rate: `Machines.FLUID_LASER_TRANSFER_RATE`'s default,
/// 10,000 mB a tick (the input mode's pull, `WorldUtil.doFluidInteraction`'s `maxTransfer`).
pub const FLUID_RELAY_RATE: u32 = 10_000;

/// The Fluid Laser Relay's staging tank in this port: upstream forwards synchronously and has
/// no tank, so the buffer is the port's shape and holds one transfer rate.
pub const FLUID_RELAY_CAPACITY: i32 = 10_000;

/// How much an input-only fluid relay may pull from one neighbour this tick: the rate, capped
/// by the room left in its buffer.
#[must_use]
pub fn fluid_relay_pull(buffer: i32, capacity: i32, rate: u32) -> u32 {
    let room = capacity.saturating_sub(buffer.max(0));
    u32::try_from(room).unwrap_or(0).min(rate)
}

/// The share one fluid receiver is offered: upstream's `amount / receivers`, and the whole
/// amount when that split rounds to zero (`transferFluidToReceiverInNeed`).
#[must_use]
pub fn fluid_relay_share(amount: u32, receivers: usize) -> u32 {
    let Ok(count) = u32::try_from(receivers) else {
        return 0;
    };
    if count == 0 {
        return 0;
    }
    let split = amount / count;
    if split == 0 { amount } else { split }
}

// ---------------------------------------------------------------------------
// The relay's exact shape (0.2.72)
// ---------------------------------------------------------------------------

/// Upstream's `VoxelShapes.LaserRelayShapes.SHAPE_U`: the 23 `Block.box` entries the union joins,
/// in 1/16 pixel units, exactly as the artefact lists them. The union covers 472 of the cell's
/// 4,096 unit voxels; a content declaration holds at most 16 boxes, which is why the declared
/// fallback carries a 16-box subset and the block entity publishes this full list.
pub const RELAY_UP_BOXES_PX: [[i32; 6]; 23] = [
    [1, 0, 1, 15, 1, 15],
    [4, 2, 4, 12, 4, 12],
    [6, 4, 6, 7, 5, 7],
    [9, 4, 9, 10, 5, 10],
    [6, 4, 9, 7, 5, 10],
    [3, 1, 12, 4, 5, 13],
    [12, 1, 12, 13, 5, 13],
    [3, 1, 3, 4, 5, 4],
    [12, 1, 3, 13, 5, 4],
    [3, 4, 4, 4, 5, 12],
    [3, 1, 4, 4, 2, 12],
    [12, 4, 4, 13, 5, 12],
    [12, 1, 4, 13, 2, 12],
    [4, 4, 12, 12, 5, 13],
    [4, 4, 3, 12, 5, 4],
    [4, 1, 12, 12, 2, 13],
    [4, 1, 3, 12, 2, 4],
    [9, 4, 6, 10, 5, 7],
    [7, 4, 7, 9, 6, 9],
    [7, 6, 7, 9, 11, 9],
    [6, 5, 6, 10, 6, 10],
    [6, 7, 6, 10, 8, 10],
    [6, 9, 6, 10, 10, 10],
];

/// One box turned as `VoxelShapeUtils.rotate(AABB, Direction)` turns it (the Mekanism code the
/// artefact copies): moved to the block's centre, the axis swap and negation of the direction,
/// then moved back with each axis' min/max put in order.
#[must_use]
fn rotate_box(b: [f64; 6], facing: &str) -> [f64; 6] {
    let [x1, y1, z1, x2, y2, z2] = [
        b[0] - 0.5,
        b[1] - 0.5,
        b[2] - 0.5,
        b[3] - 0.5,
        b[4] - 0.5,
        b[5] - 0.5,
    ];
    let (a, b, c, d, e, f) = match facing {
        "down" => (x1, y1, z1, x2, y2, z2),
        "up" => (x1, -y1, -z1, x2, -y2, -z2),
        "north" => (x1, -z1, y1, x2, -z2, y2),
        "south" => (-x1, -z1, -y1, -x2, -z2, -y2),
        "west" => (y1, -z1, -x1, y2, -z2, -x2),
        _ => (-y1, -z1, x1, -y2, -z2, x2), // east, the direction match's default
    };
    [
        a.min(d) + 0.5,
        b.min(e) + 0.5,
        c.min(f) + 0.5,
        a.max(d) + 0.5,
        b.max(e) + 0.5,
        c.max(f) + 0.5,
    ]
}

/// The exact Laser Relay shape for one facing, as its block entity publishes it: `SHAPE_U` for
/// up, `rotate(SHAPE_U, UP)` for down, and that turned by the side's direction - the six values
/// `BlockLaserRelay.getShape` answers.
#[must_use]
pub fn relay_shape_boxes(facing: &str) -> Vec<[f64; 6]> {
    let up = RELAY_UP_BOXES_PX.map(|b| b.map(|v| f64::from(v) / 16.0));
    let down = up.map(|b| rotate_box(b, "up"));
    match facing {
        "up" => up.to_vec(),
        "down" => down.to_vec(),
        side => down.iter().map(|&b| rotate_box(b, side)).collect(),
    }
}

/// The unit voxels (1/16 each) a list of block-local boxes covers, overlaps counted once: the
/// union's volume. Every box is put on the 1/16 grid, which every shape the relay publishes is.
#[must_use]
pub fn shape_voxels(boxes: &[[f64; 6]]) -> u32 {
    let mut cells = std::collections::BTreeSet::new();
    for b in boxes {
        let [x1, y1, z1, x2, y2, z2] = b.map(|v| (v * 16.0).round() as i32);
        for x in x1..x2 {
            for y in y1..y2 {
                for z in z1..z2 {
                    cells.insert((x, y, z));
                }
            }
        }
    }
    u32::try_from(cells.len()).unwrap_or(u32::MAX)
}

// ---------------------------------------------------------------------------
// The Double Crusher's screen (0.2.72)
// ---------------------------------------------------------------------------

/// The Double Crusher screen's auto-split button, `[x, y, width, height]` in GUI pixels:
/// upstream `CrusherScreen.init` puts a 16x16 "S" button at `leftPos - 10, topPos`; the port's
/// mod screen has no menu panel, so the button sits just inside the window's top-left.
pub const CRUSHER_SCREEN_BUTTON: [f32; 4] = [8.0, 8.0, 16.0, 16.0];

/// Whether `point` is inside `rect` (`[x, y, width, height]`), half-open as a widget's hit test.
#[must_use]
pub fn screen_button_hit(rect: [f32; 4], point: [f32; 2]) -> bool {
    (rect[0]..rect[0] + rect[2]).contains(&point[0])
        && (rect[1]..rect[1] + rect[3]).contains(&point[1])
}

/// The button's label: upstream's "S" tinted dark green when on and red when off; the port
/// spells the state out instead of drawing a coloured glyph.
#[must_use]
pub fn screen_button_label(auto_split: bool) -> &'static str {
    if auto_split {
        "Auto-split: on"
    } else {
        "Auto-split: off"
    }
}

/// The Double Crusher screen's state while it is open: the machine it was opened for and the
/// flag its button shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrusherScreen {
    pub pos: [i32; 3],
    pub auto_split: bool,
}

impl CrusherScreen {
    /// A screen for `pos` showing `auto_split`.
    #[must_use]
    pub fn new(pos: [i32; 3], auto_split: bool) -> Self {
        Self { pos, auto_split }
    }

    /// A press at `point`: on the button it flips the shown flag and answers the machine whose
    /// flag the press applies, `None` off the button.
    pub fn click(&mut self, point: [f32; 2]) -> Option<[i32; 3]> {
        if !screen_button_hit(CRUSHER_SCREEN_BUTTON, point) {
            return None;
        }
        self.auto_split = !self.auto_split;
        Some(self.pos)
    }
}

// ---------------------------------------------------------------------------
// Slice 76 (0.2.76): the Shock Suppressor (`TileEntityShockSuppressor`, cd9d9c63)
// ---------------------------------------------------------------------------

/// The Shock Suppressor's block buffer: upstream `new CustomEnergyStorage(300000, 400, 0)`.
pub const SHOCK_CAPACITY: i32 = 300_000;

/// What one insert into the Shock Suppressor's buffer may take (`CustomEnergyStorage`'s max
/// receive).
pub const SHOCK_MAX_INSERT: i32 = 400;

/// What one extract from the Shock Suppressor's buffer may give: none; its explosion handler
/// spends from the storage directly (`extractEnergyInternal`).
pub const SHOCK_MAX_EXTRACT: i32 = 0;

/// What one protected position or entity costs (`TileEntityShockSuppressor.USE_PER`).
pub const SHOCK_USE_PER: i32 = 300;

/// The reach's root (`TileEntityShockSuppressor.RANGE`): a position or entity within five blocks
/// of the suppressor is in reach.
pub const SHOCK_RANGE: i32 = 5;

/// `VoxelShapes.SUPPRESSOR_SHAPE`, in 1/16 pixel units, exactly as the artefact lists its 22
/// `Block.box` entries. The union covers 1,596 of the cell's 4,096 unit voxels; a content
/// declaration holds at most 16 boxes, which is why the declared fallback carries a 16-box
/// subset and the block entity publishes this full list.
pub const SHOCK_SHAPE_PX: [[i32; 6]; 22] = [
    [0, 0, 0, 1, 1, 16],
    [1, 0, 15, 15, 1, 16],
    [15, 0, 0, 16, 1, 16],
    [1, 0, 0, 15, 1, 1],
    [0, 15, 0, 1, 16, 16],
    [15, 15, 0, 16, 16, 16],
    [1, 15, 0, 15, 16, 1],
    [1, 15, 15, 15, 16, 16],
    [0, 1, 15, 1, 15, 16],
    [15, 1, 15, 16, 15, 16],
    [15, 1, 0, 16, 15, 1],
    [0, 1, 0, 1, 15, 1],
    [1, 14, 1, 15, 15, 15],
    [1, 0, 1, 15, 2, 15],
    [9, 2, 3, 13, 14, 7],
    [9, 15, 3, 13, 16, 7],
    [3, 15, 3, 7, 16, 7],
    [9, 2, 9, 13, 14, 13],
    [9, 15, 9, 13, 16, 13],
    [3, 2, 9, 7, 14, 13],
    [3, 15, 9, 7, 16, 13],
    [3, 2, 3, 7, 14, 7],
];

/// Whether a block position lies within the suppressor's reach: upstream's
/// `pos.distSqr(supPos) <= RANGE * RANGE` over the integer coordinates.
#[must_use]
pub fn shock_block_in_range(pos: [i32; 3], suppressor: [i32; 3]) -> bool {
    let dx = i64::from(pos[0]) - i64::from(suppressor[0]);
    let dy = i64::from(pos[1]) - i64::from(suppressor[1]);
    let dz = i64::from(pos[2]) - i64::from(suppressor[2]);
    dx * dx + dy * dy + dz * dz <= i64::from(SHOCK_RANGE * SHOCK_RANGE)
}

/// Whether an entity at `pos` lies within the suppressor's reach: upstream's
/// `entity.position().distanceToSqr(supPos.getX(), supPos.getY(), supPos.getZ()) <= 25`.
#[must_use]
pub fn shock_entity_in_range(pos: [f64; 3], suppressor: [i32; 3]) -> bool {
    let dx = pos[0] - f64::from(suppressor[0]);
    let dy = pos[1] - f64::from(suppressor[1]);
    let dz = pos[2] - f64::from(suppressor[2]);
    dx * dx + dy * dy + dz * dz <= f64::from(SHOCK_RANGE * SHOCK_RANGE)
}

/// How many positions or entities `energy` pays for at `USE_PER` each: upstream's loop stops as
/// soon as the buffer holds less than `USE_PER`.
#[must_use]
pub fn shock_affordable(energy: i32) -> usize {
    usize::try_from(energy.max(0) / SHOCK_USE_PER).unwrap_or(0)
}

/// The Shock Suppressor's exact shape for its block entity to publish: `SUPPRESSOR_SHAPE` in
/// block units.
#[must_use]
pub fn shock_shape_boxes() -> Vec<[f64; 6]> {
    SHOCK_SHAPE_PX
        .iter()
        .map(|b| b.map(|v| f64::from(v) / 16.0))
        .collect()
}

#[cfg(test)]
mod relay_shape_screen_tests {
    use super::*;

    /// The 16-box subset the content declaration carried before the block entity published the
    /// union (`tools/assemble_content.py` `RELAY_UP_BOXES`): the measured fallback.
    const RELAY_UP_BOXES_16_PX: [[i32; 6]; 16] = [
        [1, 0, 1, 15, 1, 15],
        [3, 0, 3, 4, 2, 13],
        [3, 0, 3, 4, 5, 4],
        [3, 0, 3, 13, 2, 4],
        [3, 0, 12, 4, 5, 13],
        [3, 0, 12, 13, 2, 13],
        [3, 4, 3, 4, 5, 13],
        [3, 4, 3, 13, 5, 4],
        [3, 4, 12, 13, 5, 13],
        [4, 2, 4, 12, 4, 12],
        [6, 5, 6, 10, 6, 10],
        [6, 7, 6, 10, 8, 10],
        [6, 9, 6, 10, 10, 10],
        [7, 2, 7, 9, 11, 9],
        [12, 0, 3, 13, 2, 13],
        [12, 4, 3, 13, 5, 13],
    ];

    #[test]
    fn the_relay_shape_is_the_jars_union_in_every_facing() {
        assert_eq!(
            RELAY_UP_BOXES_PX.len(),
            23,
            "SHAPE_U's 23 Block.box entries"
        );
        assert_eq!(
            shape_voxels(&relay_shape_boxes("up")),
            472,
            "the union's 472 unit voxels"
        );
        for facing in ["up", "down", "north", "south", "east", "west"] {
            assert_eq!(
                shape_voxels(&relay_shape_boxes(facing)),
                472,
                "{facing} keeps the union's volume"
            );
        }
        let subset = RELAY_UP_BOXES_16_PX.map(|b| b.map(|v| f64::from(v) / 16.0));
        assert_eq!(
            shape_voxels(&subset),
            464,
            "the declared 16-box fallback missed exactly eight voxels"
        );
    }

    #[test]
    fn the_sides_are_the_down_shape_turned_and_a_double_flip_is_the_identity() {
        let up = relay_shape_boxes("up");
        assert_ne!(relay_shape_boxes("north"), up, "north is not up");
        assert_ne!(relay_shape_boxes("down"), up, "down is not up");
        for b in &up {
            assert_eq!(
                rotate_box(rotate_box(*b, "up"), "up"),
                *b,
                "flipping a box twice gives it back"
            );
        }
        let down = relay_shape_boxes("down");
        assert_eq!(
            down,
            up.iter().map(|&b| rotate_box(b, "up")).collect::<Vec<_>>(),
            "down is SHAPE_U turned by UP"
        );
        assert_eq!(
            relay_shape_boxes("east"),
            down.iter()
                .map(|&b| rotate_box(b, "east"))
                .collect::<Vec<_>>(),
            "a side is SHAPE_D turned by its direction"
        );
    }

    #[test]
    fn the_screen_button_is_hit_only_inside_it() {
        let rect = CRUSHER_SCREEN_BUTTON;
        assert!(
            screen_button_hit(rect, [rect[0], rect[1]]),
            "the top-left corner is inside"
        );
        assert!(
            screen_button_hit(rect, [rect[0] + rect[2] - 0.5, rect[1] + rect[3] - 0.5]),
            "the far corner is inside"
        );
        assert!(
            !screen_button_hit(rect, [rect[0] - 0.5, rect[1]]),
            "left of it is outside"
        );
        assert!(
            !screen_button_hit(rect, [rect[0] + rect[2], rect[1]]),
            "the right edge is half-open"
        );
        assert!(
            !screen_button_hit(rect, [rect[0], rect[1] + rect[3]]),
            "the bottom edge is half-open"
        );
    }

    #[test]
    fn a_click_on_the_button_flips_the_shown_flag_and_names_its_machine() {
        let mut screen = CrusherScreen::new([3, 100, -7], false);
        assert_eq!(screen_button_label(screen.auto_split), "Auto-split: off");
        assert_eq!(
            screen.click([1.0, 1.0]),
            None,
            "off the button nothing happens"
        );
        assert!(!screen.auto_split, "the flag is untouched");
        assert_eq!(screen.click([12.0, 12.0]), Some([3, 100, -7]));
        assert!(screen.auto_split, "a press on the button flips it");
        assert_eq!(screen_button_label(screen.auto_split), "Auto-split: on");
        assert_eq!(screen.click([12.0, 12.0]), Some([3, 100, -7]));
        assert!(!screen.auto_split, "a second press flips it back");
    }
}

#[cfg(test)]
mod relay_tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn the_tiers_carry_the_jars_buffer_and_loss_numbers() {
        assert_eq!(
            RelayTier::Basic.cap(),
            1_000,
            "TileEntityLaserRelayEnergy.CAP"
        );
        assert_eq!(RelayTier::Advanced.cap(), 10_000, "the advanced tile's CAP");
        assert_eq!(RelayTier::Extreme.cap(), 100_000, "the extreme tile's CAP");
        assert_eq!(RelayTier::Basic.loss_percent(), 5, "getLossPercentage");
        assert_eq!(
            RelayTier::Advanced.loss_percent(),
            8,
            "the advanced tile's loss"
        );
        assert_eq!(
            RelayTier::Extreme.loss_percent(),
            10,
            "the extreme tile's loss"
        );
        for tier in RelayTier::ALL {
            assert_eq!(
                RelayTier::from_block_id(tier.block_id()),
                Some(tier),
                "every relay block id reads back as its tier"
            );
        }
        assert_eq!(RelayTier::from_block_id("actuallyadditives:crusher"), None);
        assert_eq!(
            RelayTier::from_block_id("actuallyadditions:laser_relay_item"),
            None,
            "the item relay is another LaserType, not an energy tier"
        );
        assert_eq!(RelayTier::Basic.name(), "Energy Laser Relay");
        assert_eq!(RelayTier::Advanced.name(), "Advanced Energy Laser Relay");
        assert_eq!(RelayTier::Extreme.name(), "Extreme Energy Laser Relay");
    }

    #[test]
    fn a_link_needs_two_different_relays_within_the_shorter_range() {
        assert!(
            !relay_can_link([0, 100, 0], [0, 100, 0], RELAY_RANGE, RELAY_RANGE),
            "a relay cannot link to itself"
        );
        assert!(
            relay_can_link([0, 100, 0], [15, 100, 0], RELAY_RANGE, RELAY_RANGE),
            "fifteen blocks is exactly the range (225 = 15 squared)"
        );
        assert!(
            !relay_can_link([0, 100, 0], [16, 100, 0], RELAY_RANGE, RELAY_RANGE),
            "sixteen blocks is past it (256 > 225)"
        );
        assert!(
            relay_can_link([0, 100, 0], [8, 100, 0], 8, RELAY_RANGE),
            "the range upgrade's 35 does not reach here, but 8 does: both ranges are at least 8"
        );
        assert!(
            !relay_can_link([0, 100, 0], [9, 100, 0], 8, RELAY_RANGE),
            "the shorter range (8) is the limit: 81 > 64"
        );
    }

    #[test]
    fn the_network_is_the_connected_component_of_the_link_table() {
        let a = [0, 100, 0];
        let b = [1, 100, 0];
        let c = [2, 100, 0];
        let d = [10, 100, 0];
        let e = [11, 100, 0];
        let x = [50, 100, 0];
        let mut table: HashMap<[i32; 3], Vec<[i32; 3]>> = HashMap::new();
        table.insert(a, vec![b]);
        table.insert(b, vec![a, c, x]);
        table.insert(c, vec![b]);
        table.insert(d, vec![e]);
        table.insert(e, vec![d]);
        let links = |at: [i32; 3]| table.get(&at).cloned().unwrap_or_default();
        assert_eq!(
            relay_network(b, RELAY_NETWORK_MAX, &links),
            vec![b, a, c, x],
            "b reaches both its neighbors and the dangling x, breadth-first"
        );
        assert_eq!(
            relay_network(c, RELAY_NETWORK_MAX, &links),
            vec![c, b, a, x],
            "the component is the same from any member"
        );
        assert_eq!(
            relay_network(d, RELAY_NETWORK_MAX, &links),
            vec![d, e],
            "a separate pair is its own network"
        );
        assert_eq!(
            relay_network([99, 100, 0], RELAY_NETWORK_MAX, &links),
            vec![[99, 100, 0]],
            "an unlinked relay is a network of one"
        );
        assert_eq!(
            relay_network(b, 2, &links),
            vec![b, a],
            "the walk stops at the limit"
        );
    }

    #[test]
    fn the_share_splits_evenly_and_falls_back_to_the_whole() {
        assert_eq!(
            relay_share(400, 1),
            400,
            "one receiver takes the whole transfer"
        );
        assert_eq!(relay_share(400, 2), 200, "two split it evenly");
        assert_eq!(
            relay_share(401, 2),
            200,
            "an odd transfer splits down (upstream divides)"
        );
        assert_eq!(
            relay_share(2, 3),
            2,
            "a split that rounds to zero falls back to the whole"
        );
        assert_eq!(relay_share(0, 2), 0, "an empty relay shares nothing");
        assert_eq!(relay_share(400, 0), 0, "no receiver, nothing shared");
    }

    #[test]
    fn the_loss_is_the_ceiling_and_vanishes_when_it_would_swallow_the_transfer() {
        assert_eq!(relay_loss(100, 5), 5, "5% of 100 is exactly 5");
        assert_eq!(relay_loss(20, 5), 1, "ceil(1.0) is 1");
        assert_eq!(relay_loss(99, 5), 5, "ceil(4.95) is 5");
        assert_eq!(relay_loss(10, 8), 1, "ceil(0.8) is 1");
        assert_eq!(relay_loss(10_000, 10), 1_000, "10% of 10,000 is 1,000");
        assert_eq!(
            relay_loss(1, 5),
            0,
            "a loss that would swallow the transfer is waived"
        );
        assert_eq!(relay_loss(0, 5), 0, "nothing transferred, nothing lost");
    }

    #[test]
    fn a_mixed_link_takes_the_lower_cap_and_the_higher_loss() {
        assert_eq!(
            relay_effective_cap(RelayTier::Basic, RelayTier::Extreme),
            1_000,
            "the basic cap bounds a link to an extreme relay"
        );
        assert_eq!(
            relay_effective_cap(RelayTier::Advanced, RelayTier::Extreme),
            10_000,
            "the advanced cap bounds the same link"
        );
        assert_eq!(
            relay_effective_cap(RelayTier::Extreme, RelayTier::Extreme),
            100_000,
            "two extremes take the extreme cap"
        );
        assert_eq!(
            relay_effective_loss(RelayTier::Basic, RelayTier::Extreme),
            10,
            "the extreme loss governs a mixed link"
        );
        assert_eq!(
            relay_effective_loss(RelayTier::Advanced, RelayTier::Basic),
            8,
            "the advanced loss governs it too"
        );
        assert_eq!(
            relay_effective_loss(RelayTier::Basic, RelayTier::Basic),
            5,
            "two basics pay the basic loss"
        );
    }

    #[test]
    fn the_mode_cycles_both_output_input() {
        assert_eq!(RelayMode::Both.next(), RelayMode::OutputOnly);
        assert_eq!(RelayMode::OutputOnly.next(), RelayMode::InputOnly);
        assert_eq!(RelayMode::InputOnly.next(), RelayMode::Both);
        for mode in [RelayMode::Both, RelayMode::OutputOnly, RelayMode::InputOnly] {
            assert_eq!(
                RelayMode::from_saved(mode.saved()),
                mode,
                "every mode reads back from its saved int"
            );
        }
        assert_eq!(
            RelayMode::from_saved(0),
            RelayMode::Both,
            "a fresh compound is both"
        );
        assert_eq!(
            RelayMode::from_saved(99),
            RelayMode::Both,
            "an unknown int is both"
        );
        assert_eq!(RelayMode::Both.name(), "both");
        assert_eq!(RelayMode::OutputOnly.name(), "output-only");
        assert_eq!(RelayMode::InputOnly.name(), "input-only");
    }

    #[test]
    fn the_range_upgrade_extends_a_relays_reach_to_thirty_five() {
        assert_eq!(
            relay_range(None),
            RELAY_RANGE,
            "an empty slot is the base 15"
        );
        assert_eq!(
            relay_range(Some("minecraft:stick")),
            RELAY_RANGE,
            "another item changes nothing"
        );
        assert_eq!(
            relay_range(Some("actuallyadditions:laser_upgrade_invisibility")),
            RELAY_RANGE,
            "the invisibility upgrade is not the range one"
        );
        assert_eq!(
            relay_range(Some(RELAY_UPGRADE_RANGE)),
            RELAY_RANGE_UPGRADED,
            "MAX_DISTANCE_RANGED with the range upgrade in the slot"
        );
    }

    #[test]
    fn the_prune_takes_exactly_the_links_beyond_the_current_range() {
        let at = [0, 100, 0];
        let links = [
            [10, 100, 0],
            [15, 100, 0],
            [20, 100, 0],
            [0, 100, 34],
            [0, 100, 36],
        ];
        assert_eq!(
            relay_out_of_range(&links, at, RELAY_RANGE),
            vec![[20, 100, 0], [0, 100, 34], [0, 100, 36]],
            "15 is exactly in range; 20, 34 and 36 are not"
        );
        assert_eq!(
            relay_out_of_range(&links, at, RELAY_RANGE_UPGRADED),
            vec![[0, 100, 36]],
            "the upgrade keeps 34 but not 36"
        );
        assert!(
            relay_out_of_range(&[], at, RELAY_RANGE).is_empty(),
            "a relay with no links has nothing to prune"
        );
    }

    #[test]
    fn an_upgrade_cannot_be_taken_back_by_the_click_that_inserted_it() {
        assert!(
            take_allowed(100, None),
            "nothing was inserted, nothing to guard"
        );
        assert!(
            !take_allowed(100, Some(100)),
            "the same tick is the insert click's second half"
        );
        assert!(
            !take_allowed(104, Some(100)),
            "four ticks later is still the same click"
        );
        assert!(
            take_allowed(105, Some(100)),
            "the guard expires after five ticks"
        );
        assert!(
            take_allowed(200, Some(100)),
            "a later deliberate click takes it"
        );
        assert!(
            !take_allowed(99, Some(100)),
            "a clock that went backwards cannot open it"
        );
    }

    #[test]
    fn only_the_main_hand_takes_an_upgrade_out() {
        assert!(
            take_hand_allowed(true, 200, Some(100)),
            "a later main-hand click takes it"
        );
        assert!(
            !take_hand_allowed(false, 200, Some(100)),
            "the off hand's empty click of the same press never takes it"
        );
        assert!(
            !take_hand_allowed(false, 100, None),
            "the off hand is refused even with nothing inserted"
        );
        assert!(
            !take_hand_allowed(true, 104, Some(100)),
            "the insert guard still holds on the main hand"
        );
    }

    #[test]
    fn the_item_relays_are_the_item_laser_type_with_the_advanced_priority() {
        let basic = RelayKind::from_block_id("actuallyadditions:laser_relay_item");
        let advanced = RelayKind::from_block_id("actuallyadditions:laser_relay_item_advanced");
        assert_eq!(basic, Some(RelayKind::Item { advanced: false }));
        assert_eq!(advanced, Some(RelayKind::Item { advanced: true }));
        assert_eq!(
            RelayKind::from_block_id("actuallyadditions:laser_relay"),
            Some(RelayKind::Energy(RelayTier::Basic)),
            "the energy tier still reads as its own kind"
        );
        assert_eq!(RelayKind::from_block_id("actuallyadditives:crusher"), None);
        for kind in RelayKind::ALL {
            assert_eq!(
                RelayKind::from_block_id(kind.block_id()),
                Some(kind),
                "every relay block id reads back as its kind"
            );
        }
        assert_eq!(
            basic.map(RelayKind::laser_type),
            Some(LaserKind::Item),
            "LaserType.ITEM"
        );
        assert_eq!(
            RelayKind::Energy(RelayTier::Extreme).laser_type(),
            LaserKind::Energy
        );
        assert_eq!(
            basic.map(RelayKind::priority),
            Some(0),
            "the basic priority"
        );
        assert_eq!(
            advanced.map(RelayKind::priority),
            Some(10),
            "the advanced relay is getPriority() + 10"
        );
        assert_eq!(
            RelayKind::Energy(RelayTier::Basic).priority(),
            0,
            "the energy relay moves FE and has no item priority"
        );
        assert_eq!(
            basic.map(RelayKind::name),
            Some("Item Laser Relay"),
            "the jar's block.actuallyadditions.laser_relay_item"
        );
        assert_eq!(
            advanced.map(RelayKind::name),
            Some("Advanced Item Laser Relay")
        );
    }

    #[test]
    fn a_wrench_links_two_relays_of_one_laser_type_only() {
        let energy = RelayKind::Energy(RelayTier::Basic);
        let extreme = RelayKind::Energy(RelayTier::Extreme);
        let item = RelayKind::Item { advanced: false };
        let advanced = RelayKind::Item { advanced: true };
        let fluid = RelayKind::Fluid;
        assert!(
            relay_same_type(energy, extreme),
            "two energy relays are one type however different their tiers"
        );
        assert!(
            relay_same_type(item, advanced),
            "the two item relays are one type too"
        );
        assert!(
            !relay_same_type(energy, item),
            "an energy relay and an item relay cannot link (LaserType differs)"
        );
        assert!(!relay_same_type(item, extreme));
        assert!(
            relay_same_type(fluid, fluid),
            "two fluid relays are LaserType.FLUID"
        );
        assert!(
            !relay_same_type(fluid, energy) && !relay_same_type(fluid, item),
            "the fluid relay links to neither an energy nor an item relay"
        );
    }

    #[test]
    fn the_fluid_relay_is_the_fluid_laser_type() {
        let fluid = RelayKind::from_block_id("actuallyadditions:laser_relay_fluids");
        assert_eq!(fluid, Some(RelayKind::Fluid));
        assert_eq!(
            fluid.map(RelayKind::laser_type),
            Some(LaserKind::Fluid),
            "LaserType.FLUID"
        );
        assert_eq!(
            fluid.map(RelayKind::priority),
            Some(0),
            "the fluid relay moves mB and has no item priority"
        );
        assert_eq!(
            fluid.map(RelayKind::name),
            Some("Fluid Laser Relay"),
            "the jar's block.actuallyadditions.laser_relay_fluids"
        );
        for kind in RelayKind::ALL {
            assert_eq!(
                RelayKind::from_block_id(kind.block_id()),
                Some(kind),
                "every relay block id reads back as its kind"
            );
        }
    }

    #[test]
    fn an_empty_whitelist_admits_nothing_and_a_named_item_passes() {
        let empty: Vec<String> = Vec::new();
        assert!(
            !relay_filter_allows(&empty, "minecraft:coal"),
            "an empty whitelist is the advanced relay's default and admits nothing"
        );
        let coal = vec!["minecraft:coal".to_owned()];
        assert!(relay_filter_allows(&coal, "minecraft:coal"));
        assert!(
            !relay_filter_allows(&coal, "minecraft:stick"),
            "an item the whitelist does not name is refused"
        );
    }

    #[test]
    fn the_item_network_visits_the_highest_priority_relay_first() {
        let a = [0, 100, 0];
        let b = [10, 100, 0];
        let c = [20, 100, 0];
        let basic = RelayKind::Item { advanced: false };
        let advanced = RelayKind::Item { advanced: true };
        assert_eq!(
            relay_priority_order(&[(a, basic), (b, advanced), (c, basic)]),
            vec![b, a, c],
            "the advanced relay's +10 sorts it first and equal priorities keep their order"
        );
        assert_eq!(
            relay_priority_order(&[(c, basic), (a, basic)]),
            vec![c, a],
            "two basics keep the walk's order"
        );
        assert!(
            relay_priority_order(&[]).is_empty(),
            "an empty network has no relay to visit"
        );
    }

    #[test]
    fn a_fluid_relay_pulls_up_to_its_rate_and_its_room() {
        assert_eq!(
            fluid_relay_pull(0, 10_000, FLUID_RELAY_RATE),
            10_000,
            "an empty relay pulls a whole rate"
        );
        assert_eq!(
            fluid_relay_pull(4_000, 10_000, FLUID_RELAY_RATE),
            6_000,
            "the room left caps the pull"
        );
        assert_eq!(
            fluid_relay_pull(10_000, 10_000, FLUID_RELAY_RATE),
            0,
            "a full relay pulls nothing"
        );
        assert_eq!(
            fluid_relay_pull(0, 10_000, 2_500),
            2_500,
            "a lower rate caps the pull"
        );
        assert_eq!(
            fluid_relay_pull(-5, 10_000, FLUID_RELAY_RATE),
            10_000,
            "a corrupt buffer reads as empty first"
        );
    }

    #[test]
    fn a_fluid_transfer_is_shared_over_its_receivers_and_never_rounds_to_nothing() {
        assert_eq!(fluid_relay_share(3_000, 4), 750);
        assert_eq!(
            fluid_relay_share(3, 4),
            3,
            "a split below one mB is the whole amount"
        );
        assert_eq!(
            fluid_relay_share(1_000, 0),
            0,
            "with no receiver, nothing is offered"
        );
        assert_eq!(fluid_relay_share(1_000, 1), 1_000);
    }

    #[test]
    fn the_item_relays_own_laser_recipe_converts_a_fluid_relay_for_2000_cf() {
        let recipe = LaserRecipe::parse(
            "actuallyadditions:laser/laser_relay_item",
            include_str!("../data/actuallyadditions/recipe/laser/laser_relay_item.json"),
        )
        .expect("the carried recipe parses");
        assert_eq!(recipe.energy, 2_000, "the jar's laser_relay_item energy");
        assert_eq!(
            recipe.ingredient,
            Json::String(FLUID_RELAY.to_owned()),
            "the input is the fluid relay (the 0.2.73 laser result)"
        );
        assert_eq!(recipe.result_id(), Some(ITEM_RELAY));
    }
}

#[cfg(test)]
mod shock_tests {
    use super::*;

    #[test]
    fn the_shock_suppressor_costs_and_range_are_upstreams() {
        assert_eq!(SHOCK_CAPACITY, 300_000);
        assert_eq!(SHOCK_MAX_INSERT, 400);
        assert_eq!(SHOCK_MAX_EXTRACT, 0);
        assert_eq!(SHOCK_USE_PER, 300);
        assert_eq!(SHOCK_RANGE, 5);
        assert_eq!(shock_affordable(0), 0);
        assert_eq!(shock_affordable(299), 0);
        assert_eq!(shock_affordable(300), 1);
        assert_eq!(shock_affordable(30_000), 100);
        assert_eq!(shock_affordable(300_000), 1_000);
        assert_eq!(
            shock_affordable(-600),
            0,
            "a corrupt buffer pays for nothing"
        );
    }

    #[test]
    fn the_shock_reach_is_squared_distance_five() {
        let suppressor = [20, 102, -280];
        assert!(shock_block_in_range(suppressor, suppressor));
        assert!(shock_block_in_range([25, 102, -280], suppressor));
        assert!(
            shock_block_in_range([17, 102, -277], suppressor),
            "3,0,3 is 18 <= 25"
        );
        assert!(!shock_block_in_range([26, 102, -280], suppressor));
        assert!(
            !shock_block_in_range([23, 105, -277], suppressor),
            "3,3,3 is 27 > 25"
        );
        assert!(shock_entity_in_range([20.5, 100.0, -280.5], suppressor));
        assert!(
            shock_entity_in_range([25.0, 102.0, -280.0], suppressor),
            "exactly 25 is in reach"
        );
        assert!(!shock_entity_in_range([25.5, 102.0, -280.0], suppressor));
        assert!(
            !shock_entity_in_range([20.5, 96.9, -280.5], suppressor),
            "5.1 below is out"
        );
    }

    #[test]
    fn the_shock_suppressor_shape_is_the_jars_22_box_union() {
        let boxes = shock_shape_boxes();
        assert_eq!(boxes.len(), SHOCK_SHAPE_PX.len());
        assert_eq!(boxes.len(), 22, "SUPPRESSOR_SHAPE's 22 Block.box entries");
        assert_eq!(
            boxes[0],
            [0.0, 0.0, 0.0, 1.0 / 16.0, 1.0 / 16.0, 1.0],
            "the first base box"
        );
        assert_eq!(
            boxes[21],
            [
                3.0 / 16.0,
                2.0 / 16.0,
                3.0 / 16.0,
                7.0 / 16.0,
                14.0 / 16.0,
                7.0 / 16.0,
            ],
            "the last spring box"
        );
        assert!(
            boxes
                .iter()
                .all(|b| b.iter().all(|v| (0.0..=1.0).contains(v))),
            "every box stays inside the block cell"
        );
        assert_eq!(
            shape_voxels(&boxes),
            1_596,
            "the union's measured unit voxels"
        );
    }
}

// ---------------------------------------------------------------------------
// Slice 77 (0.2.77): the Heat Collector (`TileEntityHeatCollector`, cd9d9c63)
// ---------------------------------------------------------------------------

/// The Heat Collector's block buffer: upstream `new CustomEnergyStorage(30000, 0, 80)`.
pub const HEAT_CAPACITY: i32 = 30_000;

/// What one insert into the Heat Collector's buffer may take (`CustomEnergyStorage`'s max
/// receive): nothing; its tick adds 40 FE internally (`receiveEnergyInternal`).
pub const HEAT_MAX_INSERT: i32 = 0;

/// What one extract from the Heat Collector's buffer may give (`CustomEnergyStorage`'s max
/// extract): 80 FE a call, which caps each side's share.
pub const HEAT_MAX_EXTRACT: i32 = 80;

/// FE a productive tick adds (`TileEntityHeatCollector.ENERGY_PRODUCE`).
pub const HEAT_ENERGY_PRODUCE: i32 = 40;

/// Counted neighbour cells needed (`TileEntityHeatCollector.BLOCKS_NEEDED`).
pub const HEAT_BLOCKS_NEEDED: usize = 4;

/// Productive ticks between a removal roll (`disappearTime >= 1000`).
pub const HEAT_DISAPPEAR_TICKS: u32 = 1_000;

/// The removal roll's range: `level.random.nextInt(200) == 0` is one chance in 200.
pub const HEAT_DISAPPEAR_CHANCE: u32 = 200;

/// The five counted neighbour cells, in upstream's `getDirectionBySidesInOrder(1..=5)` order:
/// DOWN, NORTH, EAST, SOUTH, WEST. Side 0 (UP) is never counted.
pub const HEAT_COUNTED_DIRECTIONS: [[i32; 3]; 5] =
    [[0, -1, 0], [0, 0, -1], [1, 0, 0], [0, 0, 1], [-1, 0, 0]];

/// `VoxelShapes.HEAT_COLLECTOR_SHAPE`, in 1/16 pixel units, exactly as the artefact lists its 38
/// `Block.box` entries. The union covers 1,400 of the cell's 4,096 unit voxels; a content
/// declaration holds at most 16 boxes, which is why the declared fallback carries a 16-box
/// subset and the block entity publishes this full list.
pub const HEAT_SHAPE_PX: [[i32; 6]; 38] = [
    [15, 4, 4, 16, 5, 12],
    [0, 0, 0, 1, 1, 16],
    [1, 0, 15, 15, 1, 16],
    [15, 0, 0, 16, 1, 16],
    [1, 0, 0, 15, 1, 1],
    [0, 15, 0, 1, 16, 16],
    [15, 15, 0, 16, 16, 16],
    [1, 15, 0, 15, 16, 1],
    [1, 15, 15, 15, 16, 16],
    [0, 1, 15, 1, 15, 16],
    [15, 1, 15, 16, 15, 16],
    [15, 1, 0, 16, 15, 1],
    [0, 1, 0, 1, 15, 1],
    [4, 13, 4, 12, 14, 12],
    [15, 10, 4, 16, 11, 12],
    [15, 6, 4, 16, 7, 12],
    [15, 8, 4, 16, 9, 12],
    [4, 10, 15, 12, 11, 16],
    [4, 8, 15, 12, 9, 16],
    [4, 6, 15, 12, 7, 16],
    [4, 4, 15, 12, 5, 16],
    [0, 10, 4, 1, 11, 12],
    [0, 4, 4, 1, 5, 12],
    [0, 6, 4, 1, 7, 12],
    [0, 8, 4, 1, 9, 12],
    [4, 10, 0, 12, 11, 1],
    [4, 8, 0, 12, 9, 1],
    [4, 6, 0, 12, 7, 1],
    [4, 4, 0, 12, 5, 1],
    [2, 14, 2, 5, 15, 14],
    [5, 14, 2, 11, 15, 5],
    [5, 14, 11, 11, 15, 14],
    [11, 14, 2, 14, 15, 14],
    [2, 0, 2, 14, 1, 14],
    [1, 0, 2, 2, 15, 14],
    [14, 0, 2, 15, 15, 14],
    [1, 0, 1, 15, 15, 2],
    [1, 0, 14, 15, 15, 15],
];

/// The Heat Collector's saved state: the FE buffer and `disappearTime`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeatCollector {
    /// The buffer's FE (`CustomEnergyStorage(30000, 0, 80)`).
    pub energy: i32,
    /// `disappearTime`: productive ticks banked toward the next removal roll.
    pub disappear_time: u32,
}

/// One server tick's production and removal rule (`TileEntityHeatCollector.serverTick`): when
/// the buffer has room for `HEAT_ENERGY_PRODUCE` and at least `HEAT_BLOCKS_NEEDED` of the five
/// counted neighbour cells hold lava or magma, the buffer gains 40 FE and `disappear_time`
/// climbs; on reaching 1,000 the timer resets and a 1-in-200 roll picks one counted cell to
/// clear to air, returned as the index into the counted list. `next_int` draws `0..bound` and is
/// called only when the timer reaches 1,000.
pub fn heat_tick(
    state: &mut HeatCollector,
    counted: usize,
    mut next_int: impl FnMut(u32) -> u32,
) -> Option<usize> {
    if HEAT_ENERGY_PRODUCE > HEAT_CAPACITY - state.energy {
        return None;
    }
    if counted < HEAT_BLOCKS_NEEDED {
        return None;
    }
    state.energy += HEAT_ENERGY_PRODUCE;
    state.disappear_time += 1;
    if state.disappear_time < HEAT_DISAPPEAR_TICKS {
        return None;
    }
    state.disappear_time = 0;
    if next_int(HEAT_DISAPPEAR_CHANCE) == 0 {
        let bound = u32::try_from(counted).unwrap_or(u32::MAX);
        let pick = next_int(bound);
        return Some(usize::try_from(pick).unwrap_or(0).min(counted - 1));
    }
    None
}

/// How much the Heat Collector offers each of its six sides per tick (`TileEntityBase.serverTick`
/// over `ISharingEnergyProvider`): a sixth of the buffer, or the whole buffer when that rounds to
/// zero; the buffer's 80 FE extract cap still bounds each move.
#[must_use]
pub fn heat_share_amount(total: i32) -> i32 {
    if total <= 0 {
        return 0;
    }
    let share = total / 6;
    if share > 0 { share } else { total }
}

/// Whether one of the five counted neighbour cells feeds the collector: its fluid state is in
/// `#minecraft:lava`, or its block is `minecraft:magma_block`
/// (`TileEntityHeatCollector.serverTick`).
#[must_use]
pub fn heat_neighbour_counts(lava: bool, block: &str) -> bool {
    lava || block == "minecraft:magma_block"
}

/// The Heat Collector's exact shape for its block entity to publish: `HEAT_COLLECTOR_SHAPE` in
/// block units.
#[must_use]
pub fn heat_shape_boxes() -> Vec<[f64; 6]> {
    HEAT_SHAPE_PX
        .iter()
        .map(|b| b.map(|v| f64::from(v) / 16.0))
        .collect()
}

#[cfg(test)]
mod heat_tests {
    use super::*;

    #[test]
    fn the_heat_collector_constants_are_upstreams() {
        assert_eq!(HEAT_CAPACITY, 30_000);
        assert_eq!(HEAT_MAX_INSERT, 0);
        assert_eq!(HEAT_MAX_EXTRACT, 80);
        assert_eq!(HEAT_ENERGY_PRODUCE, 40);
        assert_eq!(HEAT_BLOCKS_NEEDED, 4);
        assert_eq!(HEAT_DISAPPEAR_TICKS, 1_000);
        assert_eq!(HEAT_DISAPPEAR_CHANCE, 200);
        assert_eq!(
            HEAT_COUNTED_DIRECTIONS,
            [[0, -1, 0], [0, 0, -1], [1, 0, 0], [0, 0, 1], [-1, 0, 0]],
            "getDirectionBySidesInOrder(1..=5): DOWN, NORTH, EAST, SOUTH, WEST (never UP)"
        );
    }

    #[test]
    fn a_heat_collector_makes_forty_fe_a_tick_with_four_counted_neighbours() {
        let mut state = HeatCollector::default();
        let none = heat_tick(&mut state, 4, |_| panic!("no roll before 1,000 ticks"));
        assert_eq!(none, None);
        assert_eq!(state.energy, 40, "one productive tick makes 40 FE");
        assert_eq!(state.disappear_time, 1);
        let mut three = HeatCollector::default();
        assert_eq!(
            heat_tick(&mut three, 3, |_| panic!("no draw below four")),
            None
        );
        assert_eq!(
            three,
            HeatCollector::default(),
            "three counted cells make nothing"
        );
        let mut near_full = HeatCollector {
            energy: 29_960,
            disappear_time: 7,
        };
        assert_eq!(heat_tick(&mut near_full, 5, |_| panic!("no draw")), None);
        assert_eq!(near_full.energy, 30_000);
        assert_eq!(near_full.disappear_time, 8);
        let mut full = HeatCollector {
            energy: 30_000,
            disappear_time: 9,
        };
        assert_eq!(heat_tick(&mut full, 5, |_| panic!("no draw")), None);
        assert_eq!(
            full,
            HeatCollector {
                energy: 30_000,
                disappear_time: 9,
            },
            "a full buffer does not count"
        );
        let mut low = HeatCollector {
            energy: 29_961,
            disappear_time: 9,
        };
        assert_eq!(heat_tick(&mut low, 5, |_| panic!("no draw")), None);
        assert_eq!(
            low,
            HeatCollector {
                energy: 29_961,
                disappear_time: 9,
            },
            "less than 40 FE of room pauses the timer"
        );
    }

    #[test]
    fn the_disappear_timer_rolls_every_thousand_productive_ticks() {
        let mut state = HeatCollector::default();
        for tick in 1..1_000 {
            // A neighbour drains the 40 FE each tick so the buffer keeps room for all 1,000
            // productive ticks (a full buffer pauses production and the timer, as tested above).
            state.energy = 0;
            let removed = heat_tick(&mut state, 4, |_| {
                panic!("rolled before tick 1000 (tick {tick})")
            });
            assert_eq!(removed, None);
        }
        assert_eq!(state.disappear_time, 999);
        let removed = heat_tick(&mut state, 4, |_| 7);
        assert_eq!(removed, None, "roll 7 of 200 removes nothing");
        assert_eq!(
            state.disappear_time, 0,
            "the timer resets at 1,000 either way"
        );
        let mut hit = HeatCollector {
            energy: 0,
            disappear_time: 999,
        };
        let mut bounds = Vec::new();
        let removed = heat_tick(&mut hit, 5, |bound| {
            bounds.push(bound);
            u32::from(bound != 200) * 4
        });
        assert_eq!(removed, Some(4), "the second roll picks the counted index");
        assert_eq!(bounds, vec![200, 5], "nextInt(200) then nextInt(counted)");
        assert_eq!(hit.disappear_time, 0);
        assert_eq!(hit.energy, 40);
        let mut paused = HeatCollector {
            energy: 500,
            disappear_time: 500,
        };
        assert_eq!(heat_tick(&mut paused, 3, |_| panic!("no draw")), None);
        assert_eq!(
            paused.disappear_time, 500,
            "the timer holds while fewer than four count"
        );
    }

    #[test]
    fn the_share_amount_is_a_sixth_or_the_whole_total_under_six() {
        assert_eq!(heat_share_amount(0), 0);
        assert_eq!(heat_share_amount(-40), 0);
        assert_eq!(
            heat_share_amount(5),
            5,
            "below six the whole buffer is offered"
        );
        assert_eq!(heat_share_amount(6), 1);
        assert_eq!(heat_share_amount(120), 20);
        assert_eq!(heat_share_amount(30_000), 5_000);
    }

    #[test]
    fn lava_or_magma_counts_toward_the_four_cells() {
        assert!(heat_neighbour_counts(true, "minecraft:air"));
        assert!(heat_neighbour_counts(true, "minecraft:stone"));
        assert!(heat_neighbour_counts(false, "minecraft:magma_block"));
        assert!(heat_neighbour_counts(true, "minecraft:magma_block"));
        assert!(!heat_neighbour_counts(false, "minecraft:stone"));
        assert!(!heat_neighbour_counts(false, "minecraft:lava"));
        assert!(!heat_neighbour_counts(false, "minecraft:air"));
    }

    #[test]
    fn the_heat_collector_shape_is_the_jars_38_box_union() {
        let boxes = heat_shape_boxes();
        assert_eq!(boxes.len(), HEAT_SHAPE_PX.len());
        assert_eq!(
            boxes.len(),
            38,
            "HEAT_COLLECTOR_SHAPE's 38 Block.box entries"
        );
        assert_eq!(
            boxes[0],
            [
                15.0 / 16.0,
                4.0 / 16.0,
                4.0 / 16.0,
                1.0,
                5.0 / 16.0,
                12.0 / 16.0,
            ],
            "the first side bar box"
        );
        assert_eq!(
            boxes[37],
            [
                1.0 / 16.0,
                0.0,
                14.0 / 16.0,
                15.0 / 16.0,
                15.0 / 16.0,
                15.0 / 16.0,
            ],
            "the last frame box"
        );
        assert!(
            boxes
                .iter()
                .all(|b| b.iter().all(|v| (0.0..=1.0).contains(v))),
            "every box stays inside the block cell"
        );
        assert_eq!(
            shape_voxels(&boxes),
            1_400,
            "the union's measured unit voxels"
        );
    }
}

// ---------------------------------------------------------------------------
// Slice 78 (0.2.78): the Leaf Generator (`TileEntityLeafGenerator`, cd9d9c63)
// ---------------------------------------------------------------------------

/// The Leaf Generator's block buffer: upstream `new CustomEnergyStorage(35000, 0, 450)`.
pub const LEAF_CAPACITY: i32 = 35_000;

/// What one insert into the Leaf Generator's buffer may take (`CustomEnergyStorage`'s max
/// receive): nothing; its tick adds 300 FE internally (`receiveEnergyInternal`).
pub const LEAF_MAX_INSERT: i32 = 0;

/// What one extract from the Leaf Generator's buffer may give (`CustomEnergyStorage`'s max
/// extract): 450 FE a call, which caps each side's share.
pub const LEAF_MAX_EXTRACT: i32 = 450;

/// FE one harvested leaf adds (`LEAF_GENERATOR_CF_PER_LEAF` default 300).
pub const LEAF_ENERGY_PER_LEAF: i32 = 300;

/// Idle ticks between two harvest cycles (`LEAF_GENERATOR_COOLDOWN` default 5): the counter
/// compares `>=` and resets on the cycle tick, so the default cadence is one leaf every sixth
/// tick.
pub const LEAF_COOLDOWN: u32 = 5;

/// The Leaf Generator's harvesting area side (`LEAF_GENERATOR_AREA` default 7, documented as a
/// 7x7x7 odd cube): the harvested box is `pos +/- LEAF_AREA / 2` (3), a 7x7x7 cube.
pub const LEAF_AREA: i32 = 7;

/// The Leaf Generator's saved state: the FE buffer and the harvest cooldown counter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeafGenerator {
    /// The buffer's FE (`CustomEnergyStorage(35000, 0, 450)`).
    pub energy: i32,
    /// `nextUseCounter`: ticks banked toward the next harvest cycle.
    pub cooldown: u32,
}

/// The half-width of the harvesting cube for a side `area`: `area / 2` for the odd side
/// upstream's config documents (7 -> 3, a 7x7x7 cube). Upstream's `TileEntityLeafGenerator`
/// offsets its scan by the raw config value on each side (`pos.offset(-range..=range)`), which
/// for the default 7 is a 15x15x15 cube that contradicts the config's own "7x7x7, must be an
/// odd number" comment; the port follows the documented 7x7x7 cube and records the defect in
/// `notes.md`.
#[must_use]
pub fn leaf_half(area: i32) -> i32 {
    area.max(1) / 2
}

/// Whether an offset from the generator lies inside its harvesting cube of side `area`.
#[must_use]
pub fn leaf_in_area(offset: [i32; 3], area: i32) -> bool {
    let half = leaf_half(area);
    offset.iter().all(|d| d.abs() <= half)
}

/// Whether the buffer has room for a whole leaf's FE (`TileEntityLeafGenerator.serverTick`'s
/// `energyProduced > 0 && energyProduced <= maxEnergyStored - energyStored`).
#[must_use]
pub fn leaf_can_produce(state: &LeafGenerator) -> bool {
    LEAF_ENERGY_PER_LEAF > 0 && LEAF_ENERGY_PER_LEAF <= LEAF_CAPACITY - state.energy
}

/// One server tick (`TileEntityLeafGenerator.serverTick`): a redstone signal freezes the counter
/// and harvests nothing; otherwise the counter climbs to `LEAF_COOLDOWN` (5 idle ticks) and on
/// the cycle tick resets to 0, checks the buffer has room for 300 FE and, when `leaves` candidates
/// stand in the cube, draws `next_int(leaves)` to pick one and adds 300 FE, returning the picked
/// index. `next_int` is called only when a harvest happens.
pub fn leaf_tick(
    state: &mut LeafGenerator,
    powered: bool,
    leaves: usize,
    mut next_int: impl FnMut(u32) -> u32,
) -> Option<usize> {
    if powered {
        return None;
    }
    if state.cooldown < LEAF_COOLDOWN {
        state.cooldown += 1;
        return None;
    }
    state.cooldown = 0;
    if !leaf_can_produce(state) || leaves == 0 {
        return None;
    }
    let bound = u32::try_from(leaves).unwrap_or(u32::MAX);
    let pick = next_int(bound);
    let index = usize::try_from(pick).unwrap_or(0).min(leaves - 1);
    state.energy += LEAF_ENERGY_PER_LEAF;
    Some(index)
}

/// How much the Leaf Generator offers each of its six sides per tick (`TileEntityBase.serverTick`
/// over `ISharingEnergyProvider`): a sixth of the buffer, or the whole buffer when that rounds to
/// zero; the buffer's 450 FE extract cap still bounds each move.
#[must_use]
pub fn leaf_share_amount(total: i32) -> i32 {
    if total <= 0 {
        return 0;
    }
    let share = total / 6;
    if share > 0 { share } else { total }
}

/// The buffer a broken Leaf Generator's item restores (`AABlockItem.BlockEntityEnergyItem`,
/// upstream's `dropKeepEnergy`): clamped into `0..=35000`.
#[must_use]
pub fn restored_leaf_energy(saved: i32) -> i32 {
    clamp_energy(saved, LEAF_CAPACITY)
}

#[cfg(test)]
mod leaf_tests {
    use super::*;

    #[test]
    fn the_leaf_generator_constants_are_upstreams() {
        assert_eq!(LEAF_CAPACITY, 35_000);
        assert_eq!(LEAF_MAX_INSERT, 0);
        assert_eq!(LEAF_MAX_EXTRACT, 450);
        assert_eq!(LEAF_ENERGY_PER_LEAF, 300);
        assert_eq!(LEAF_COOLDOWN, 5);
        assert_eq!(LEAF_AREA, 7);
    }

    #[test]
    fn the_leaf_generator_harvests_one_leaf_every_sixth_tick_and_adds_300_fe() {
        let mut state = LeafGenerator::default();
        for tick in 1..=5 {
            let picked = leaf_tick(&mut state, false, 10, |_| 0);
            assert_eq!(picked, None, "no harvest before the cycle tick {tick}");
            assert_eq!(state.cooldown, tick);
            assert_eq!(state.energy, 0);
        }
        let picked = leaf_tick(&mut state, false, 10, |bound| bound - 1);
        assert_eq!(picked, Some(9), "the pick is an index into the candidates");
        assert_eq!(state.energy, 300);
        assert_eq!(state.cooldown, 0);
        let mut state = LeafGenerator::default();
        let mut picks = 0;
        for _ in 0..30 {
            if leaf_tick(&mut state, false, 4, |_| 0).is_some() {
                picks += 1;
            }
        }
        assert_eq!(picks, 5, "cooldown 5 is one leaf every sixth tick");
        assert_eq!(state.energy, 1_500);
        let mut empty = LeafGenerator {
            energy: 600,
            cooldown: 5,
        };
        let picked = leaf_tick(&mut empty, false, 0, |_| 0);
        assert_eq!(picked, None, "an empty cube harvests nothing");
        assert_eq!(empty.energy, 600);
        assert_eq!(empty.cooldown, 0, "the cycle tick resets the counter");
    }

    #[test]
    fn a_redstone_signal_freezes_the_leaf_generator() {
        let mut state = LeafGenerator {
            energy: 0,
            cooldown: 3,
        };
        for _ in 0..10 {
            let picked = leaf_tick(&mut state, true, 5, |_| 0);
            assert_eq!(picked, None, "a powered generator harvests nothing");
        }
        assert_eq!(state.energy, 0);
        assert_eq!(state.cooldown, 3, "powered ticks leave the counter alone");
        let picked = leaf_tick(&mut state, false, 5, |_| 0);
        assert_eq!(picked, None);
        assert_eq!(state.cooldown, 4);
        let picked = leaf_tick(&mut state, false, 5, |_| 0);
        assert_eq!(picked, None);
        assert_eq!(state.cooldown, 5);
        let picked = leaf_tick(&mut state, false, 5, |_| 2);
        assert_eq!(picked, Some(2));
        assert_eq!(state.energy, 300);
    }

    #[test]
    fn the_leaf_generator_only_harvests_when_300_fe_fits() {
        let almost_full = LeafGenerator {
            energy: 34_701,
            cooldown: 0,
        };
        assert!(
            !leaf_can_produce(&almost_full),
            "299 FE of room is not enough"
        );
        let exact_room = LeafGenerator {
            energy: 34_700,
            cooldown: 0,
        };
        assert!(leaf_can_produce(&exact_room), "exactly 300 FE of room fits");
        let full = LeafGenerator {
            energy: 35_000,
            cooldown: 0,
        };
        assert!(!leaf_can_produce(&full));
        let mut almost = LeafGenerator {
            energy: 34_701,
            cooldown: 5,
        };
        let picked = leaf_tick(&mut almost, false, 5, |_| 0);
        assert_eq!(picked, None, "no leaf is taken without room");
        assert_eq!(almost.energy, 34_701);
        assert_eq!(almost.cooldown, 0, "the cycle tick resets the counter");
        let mut exact = LeafGenerator {
            energy: 34_700,
            cooldown: 5,
        };
        let picked = leaf_tick(&mut exact, false, 5, |_| 1);
        assert_eq!(picked, Some(1));
        assert_eq!(exact.energy, 35_000);
        let mut full = LeafGenerator {
            energy: 35_000,
            cooldown: 5,
        };
        let picked = leaf_tick(&mut full, false, 5, |_| 0);
        assert_eq!(picked, None, "no leaf is taken at the cap");
        assert_eq!(full.energy, 35_000);
    }

    #[test]
    fn the_leaf_generator_harvests_a_seven_by_seven_by_seven_cube() {
        assert_eq!(leaf_half(LEAF_AREA), 3, "area 7 is a 7x7x7 cube, +/-3");
        let inside = [
            [0, 0, 0],
            [3, 0, 0],
            [-3, 0, 0],
            [0, 3, 0],
            [0, -3, 0],
            [0, 0, 3],
            [0, 0, -3],
            [3, -3, 3],
            [-3, 3, -3],
        ];
        for offset in inside {
            assert!(leaf_in_area(offset, LEAF_AREA), "{offset:?} is inside");
        }
        let outside = [
            [4, 0, 0],
            [-4, 0, 0],
            [0, 4, 0],
            [0, -4, 0],
            [0, 0, 4],
            [0, 0, -4],
            [3, 3, 4],
        ];
        for offset in outside {
            assert!(!leaf_in_area(offset, LEAF_AREA), "{offset:?} is outside");
        }
        assert_eq!(leaf_half(1), 0, "area 1 is the generator's own cell");
        assert!(leaf_in_area([0, 0, 0], 1));
        assert!(!leaf_in_area([1, 0, 0], 1));
        assert_eq!(leaf_half(9), 4);
    }

    #[test]
    fn the_leaf_generator_shares_a_sixth_or_the_whole_under_six() {
        assert_eq!(leaf_share_amount(0), 0);
        assert_eq!(leaf_share_amount(-40), 0);
        assert_eq!(leaf_share_amount(5), 5, "under 6: the whole buffer");
        assert_eq!(leaf_share_amount(6), 1);
        assert_eq!(leaf_share_amount(300), 50);
        assert_eq!(leaf_share_amount(450), 75);
        assert_eq!(leaf_share_amount(35_000), 5_833);
    }

    #[test]
    fn a_restored_leaf_generator_clamps_its_energy() {
        assert_eq!(restored_leaf_energy(-5), 0);
        assert_eq!(restored_leaf_energy(0), 0);
        assert_eq!(restored_leaf_energy(1_800), 1_800);
        assert_eq!(restored_leaf_energy(35_000), 35_000);
        assert_eq!(restored_leaf_energy(40_000), 35_000);
    }
}

// Slice 79 (0.2.79): the Bio Reactor (`TileEntityBioReactor`, cd9d9c63)

/// The Bio Reactor's block buffer: upstream `new CustomEnergyStorage(200000, 0, 800)`.
pub const BIO_CAPACITY: i32 = 200_000;
/// What one insert into the Bio Reactor's buffer may take (`CustomEnergyStorage`'s max receive).
pub const BIO_MAX_INSERT: i32 = 0;
/// What one extract from the Bio Reactor's buffer may give (`CustomEnergyStorage`'s max extract).
pub const BIO_MAX_EXTRACT: i32 = 800;
/// `TileEntityBioReactor`'s eight slots (`super(..., 8)`).
pub const BIO_SLOTS: usize = 8;
/// The `200` in `maxBurnTime = 200 - (int) Math.pow(1.8, amount)`.
pub const BIO_BURN_BASE: i32 = 200;

/// The Bio Reactor's saved state: the FE buffer, the burn counter and its maximum, and the FE
/// made per burning tick (`BurnTime`, `MaxBurnTime`, `ProducePerTick` upstream).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BioReactor {
    pub energy: i32,
    pub burn: i32,
    pub burn_max: i32,
    pub produce: i32,
}

impl BioReactor {
    /// The empty Bio Reactor.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a charge is burning (`burnTime > 0`).
    #[must_use]
    pub fn burning(&self) -> bool {
        self.burn > 0
    }
}

/// `(int) Math.pow(amount * 2, 2)`: FE per burning tick for `amount` distinct fuel types
/// (1 type: 4, 2: 16, 3: 36, ...).
#[must_use]
pub fn bio_produce_per_tick(amount: usize) -> i32 {
    let doubled = i32::try_from(amount).unwrap_or(0).saturating_mul(2);
    doubled.saturating_mul(doubled)
}

/// `200 - (int) Math.pow(1.8, amount)`: burn ticks for `amount` distinct fuel types
/// (1 type: 199, 2: 197, 3: 195, ...).
#[must_use]
pub fn bio_max_burn_time(amount: usize) -> i32 {
    let exponent = i32::try_from(amount).unwrap_or(i32::MAX);
    BIO_BURN_BASE - 1.8_f64.powi(exponent) as i32
}

/// Whether a stack is organic fuel: the `minecraft:food` component, or a block item whose block
/// is bonemealable (upstream: `Food` component or a `SpecialPlantable`/`BonemealableBlock`).
#[must_use]
pub fn bio_valid_fuel(food: bool, bonemealable: bool) -> bool {
    food || bonemealable
}

/// One server tick of the Bio Reactor, upstream's `serverTick` order: while `burn <= 0`, if
/// unpowered and below the cap take one item from each occupied slot whose `(item id, valid)`
/// is a valid organic fuel type not already seen (types compare by item id, in slot order) and
/// return those slot indices to shrink; with any taken set `produce = (amount * 2)^2` and
/// `burn = burn_max = 200 - (int) 1.8^amount`, otherwise zero the burn state. While burning,
/// decrement `burn` and add `produce` FE (clamped to the cap); a redstone signal only gates
/// refuelling.
pub fn bio_tick(
    state: &mut BioReactor,
    powered: bool,
    slots: &[Option<(&str, bool)>],
) -> Vec<usize> {
    let mut taken = Vec::new();
    if state.burn <= 0 {
        let mut types: Vec<&str> = Vec::new();
        if !powered && state.energy < BIO_CAPACITY {
            for (index, slot) in slots.iter().enumerate() {
                let Some((item, valid)) = slot else {
                    continue;
                };
                if *valid && !types.contains(item) {
                    types.push(*item);
                    taken.push(index);
                }
            }
        }
        if types.is_empty() {
            state.burn = 0;
            state.burn_max = 0;
            state.produce = 0;
        } else {
            let amount = types.len();
            state.produce = bio_produce_per_tick(amount);
            state.burn_max = bio_max_burn_time(amount);
            state.burn = state.burn_max;
        }
    } else {
        state.burn -= 1;
        state.energy = (state.energy + state.produce).min(BIO_CAPACITY);
    }
    taken
}

/// How much the Bio Reactor offers each of its six sides per tick (`TileEntityBase.serverTick`
/// over `ISharingEnergyProvider`: a sixth of the buffer, or the whole buffer under 6).
#[must_use]
pub fn bio_share_amount(total: i32) -> i32 {
    if total <= 0 {
        return 0;
    }
    let share = total / 6;
    if share > 0 { share } else { total }
}

#[cfg(test)]
mod bio_tests {
    use super::*;

    #[test]
    fn the_bio_reactor_constants_are_upstreams() {
        assert_eq!(BIO_CAPACITY, 200_000);
        assert_eq!(BIO_MAX_INSERT, 0);
        assert_eq!(BIO_MAX_EXTRACT, 800);
        assert_eq!(BIO_SLOTS, 8);
        assert_eq!(BIO_BURN_BASE, 200);
    }

    #[test]
    fn the_bio_reactor_burn_formula_matches_the_artefact() {
        // producePerTick = (int) Math.pow(amount * 2, 2)
        assert_eq!(bio_produce_per_tick(1), 4);
        assert_eq!(bio_produce_per_tick(2), 16);
        assert_eq!(bio_produce_per_tick(3), 36);
        assert_eq!(bio_produce_per_tick(4), 64);
        assert_eq!(bio_produce_per_tick(5), 100);
        assert_eq!(bio_produce_per_tick(6), 144);
        assert_eq!(bio_produce_per_tick(7), 196);
        assert_eq!(bio_produce_per_tick(8), 256);
        // maxBurnTime = 200 - (int) Math.pow(1.8, amount)
        assert_eq!(bio_max_burn_time(1), 199);
        assert_eq!(bio_max_burn_time(2), 197);
        assert_eq!(bio_max_burn_time(3), 195);
        assert_eq!(bio_max_burn_time(4), 190);
        assert_eq!(bio_max_burn_time(5), 182);
        assert_eq!(bio_max_burn_time(6), 166);
        assert_eq!(bio_max_burn_time(7), 139);
        assert_eq!(bio_max_burn_time(8), 90);
    }

    #[test]
    fn bio_fuel_is_food_or_a_bonemealable_block() {
        assert!(bio_valid_fuel(true, false), "a food item");
        assert!(bio_valid_fuel(false, true), "a bonemealable block item");
        assert!(bio_valid_fuel(true, true));
        assert!(!bio_valid_fuel(false, false), "neither");
    }

    #[test]
    fn the_bio_reactor_takes_one_of_each_distinct_fuel_type_in_slot_order() {
        let mut state = BioReactor::default();
        let slots = [
            Some(("minecraft:bread", true)),
            Some(("minecraft:bread", true)),
            Some(("minecraft:carrot", true)),
            Some(("minecraft:stone", false)),
            Some(("minecraft:apple", true)),
            None,
            Some(("minecraft:oak_sapling", true)),
            Some(("minecraft:apple", true)),
        ];
        let taken = bio_tick(&mut state, false, &slots);
        assert_eq!(
            taken,
            vec![0, 2, 4, 6],
            "one from each distinct valid type, in slot order: the second bread, the stone and \
             the second apple are skipped"
        );
        assert_eq!(state.produce, 64, "4 types: (4 * 2)^2");
        assert_eq!(state.burn_max, 190, "4 types: 200 - (int) 1.8^4");
        assert_eq!(state.burn, 190);
        assert_eq!(
            state.energy, 0,
            "the ignition tick sets the burn without producing"
        );
        // While burning it takes nothing more and produces its rate.
        let taken = bio_tick(&mut state, false, &slots);
        assert!(taken.is_empty());
        assert_eq!(state.burn, 189);
        assert_eq!(state.energy, 64);
    }

    #[test]
    fn three_distinct_types_make_36_fe_per_tick_for_195_ticks() {
        let mut state = BioReactor::default();
        let slots = [
            Some(("minecraft:bread", true)),
            Some(("minecraft:carrot", true)),
            Some(("minecraft:apple", true)),
        ];
        let taken = bio_tick(&mut state, false, &slots);
        assert_eq!(taken, vec![0, 1, 2]);
        assert_eq!(state.produce, 36);
        assert_eq!(state.burn_max, 195);
        assert_eq!(state.burn, 195);
    }

    #[test]
    fn a_powered_or_full_bio_reactor_takes_no_fuel_and_zeroes_its_state() {
        let slots = [
            Some(("minecraft:bread", true)),
            Some(("minecraft:carrot", true)),
        ];
        let mut powered = BioReactor {
            energy: 100,
            burn: 0,
            burn_max: 195,
            produce: 36,
        };
        let taken = bio_tick(&mut powered, true, &slots);
        assert!(taken.is_empty(), "a powered reactor takes no fuel");
        assert_eq!(
            powered,
            BioReactor {
                energy: 100,
                burn: 0,
                burn_max: 0,
                produce: 0,
            },
            "an idle powered reactor zeroes its burn state and keeps its buffer"
        );
        let mut full = BioReactor {
            energy: BIO_CAPACITY,
            burn: 0,
            burn_max: 0,
            produce: 0,
        };
        let taken = bio_tick(&mut full, false, &slots);
        assert!(taken.is_empty(), "a full buffer takes no fuel");
        assert_eq!(full.energy, BIO_CAPACITY);
        let mut empty = BioReactor {
            energy: 0,
            burn: 0,
            burn_max: 195,
            produce: 36,
        };
        let taken = bio_tick(&mut empty, false, &[None, Some(("minecraft:stone", false))]);
        assert!(taken.is_empty());
        assert_eq!(
            empty,
            BioReactor::default(),
            "no valid fuel zeroes the burn state"
        );
        // A burning reactor still burns under redstone (the signal only gates refuelling).
        let mut burning = BioReactor {
            energy: 0,
            burn: 2,
            burn_max: 195,
            produce: 36,
        };
        let taken = bio_tick(&mut burning, true, &slots);
        assert!(taken.is_empty());
        assert_eq!(burning.burn, 1);
        assert_eq!(burning.energy, 36);
    }

    #[test]
    fn the_bio_reactor_burns_down_and_adds_produce_per_tick_up_to_the_cap() {
        let mut state = BioReactor {
            energy: 0,
            burn: 195,
            burn_max: 195,
            produce: 36,
        };
        for _ in 0..195 {
            assert!(bio_tick(&mut state, false, &[]).is_empty());
        }
        assert_eq!(state.burn, 0);
        assert_eq!(state.energy, 7_020, "3 types: 36 FE/t for 195 ticks");
        let mut full = BioReactor {
            energy: 199_980,
            burn: 10,
            burn_max: 10,
            produce: 36,
        };
        bio_tick(&mut full, false, &[]);
        assert_eq!(full.energy, BIO_CAPACITY, "the buffer clamps at 200,000 FE");
        assert_eq!(full.burn, 9);
    }

    #[test]
    fn the_bio_reactor_shares_a_sixth_or_the_whole_under_six() {
        assert_eq!(bio_share_amount(0), 0);
        assert_eq!(bio_share_amount(-40), 0);
        assert_eq!(bio_share_amount(5), 5, "under 6: the whole buffer");
        assert_eq!(bio_share_amount(6), 1);
        assert_eq!(bio_share_amount(36), 6);
        assert_eq!(bio_share_amount(360), 60);
        assert_eq!(bio_share_amount(200_000), 33_333);
    }
}

// ---------------------------------------------------------------------------
// Slice 80 (0.2.80): the Firework Box (`TileEntityFireworkBox`, cd9d9c63)
// ---------------------------------------------------------------------------

/// The Firework Box's block buffer: upstream `new CustomEnergyStorage(20000, 200, 0)`.
pub const FIREWORK_CAPACITY: i32 = 20_000;

/// What one insert into the Firework Box's buffer may take: 200 FE a call.
pub const FIREWORK_MAX_INSERT: i32 = 200;

/// What one extract from the Firework Box's buffer may give: nothing (`doWork` spends
/// internally, `extractEnergyInternal`).
pub const FIREWORK_MAX_EXTRACT: i32 = 0;

/// `TileEntityFireworkBox.USE_PER_SHOT`: 500 FE per firework.
pub const FIREWORK_USE_PER_SHOT: i32 = 500;

/// `timeUntilNextFirework = 100`: the reload between shots. A timer of 0 loads 100 without
/// firing; the next 100 ticks count down and the tick reaching 0 fires, so shots are 101 ticks
/// apart.
pub const FIREWORK_TIMER_TICKS: u32 = 100;

/// The GUI's default settings (`TileEntityFireworkBox`'s field initialisers): `intValuePlay`,
/// `chargeAmount`, `flightTime`, `trailOrFlickerChance`, `flickerChance`, `colorAmount`,
/// `typeChance0..4` and `areaOfEffect`.
pub const FIREWORK_PLAY: i32 = 2;
pub const FIREWORK_CHARGE_AMOUNT: i32 = 2;
pub const FIREWORK_FLIGHT_TIME: i32 = 2;
pub const FIREWORK_TRAIL_FLICKER_CHANCE: f32 = 0.65;
pub const FIREWORK_FLICKER_CHANCE: f32 = 0.25;
pub const FIREWORK_COLOR_AMOUNT: i32 = 3;
pub const FIREWORK_TYPE_CHANCES: [f32; 5] = [1.0, 0.0, 0.0, 0.0, 0.0];
pub const FIREWORK_AREA_OF_EFFECT: i32 = 2;

/// The flight duration `makeFirework` writes: `new Fireworks(1, explosions)`. Upstream's
/// `flightTime` field (2) is GUI state `makeFirework` never reads (an upstream defect recorded
/// in `notes.md`); the artefact's hard-coded 1 is what ships.
pub const FIREWORK_FLIGHT_DURATION: u8 = 1;

/// `DyeColor.values()` firework colours (`DyeColor.getFireworkColor`), white through black.
pub const FIREWORK_DYE_COLORS: [i32; 16] = [
    0xF0F0F0, 0xEB8844, 0xC354CD, 0x6689D3, 0xDECF2A, 0x41CD34, 0xD88198, 0x434343, 0xABABAB,
    0x287697, 0x7B2FBE, 0x253192, 0x51301A, 0x3B511A, 0xB3312C, 0x1E1B1B,
];

/// `FireworkExplosion.Shape.byId` names, ids 0..=4.
pub const FIREWORK_SHAPES: [&str; 5] = ["small_ball", "large_ball", "star", "creeper", "burst"];

/// `VoxelShapes.FIREWORKS_BOX_SHAPE`, in 1/16 pixel units, exactly as the artefact lists its 22
/// `Block.box` entries. The union covers 3,152 of the cell's 4,096 unit voxels; a content
/// declaration holds at most 16 boxes, which is why the declared fallback carries a 16-box
/// subset and the block entity publishes this full list.
pub const FIREWORK_SHAPE_PX: [[i32; 6]; 22] = [
    [0, 0, 0, 1, 1, 16],
    [1, 0, 15, 15, 1, 16],
    [15, 0, 0, 16, 1, 16],
    [1, 0, 0, 15, 1, 1],
    [0, 15, 0, 1, 16, 16],
    [15, 15, 0, 16, 16, 16],
    [1, 15, 0, 15, 16, 1],
    [1, 15, 15, 15, 16, 16],
    [0, 1, 15, 1, 15, 16],
    [15, 1, 15, 16, 15, 16],
    [15, 1, 0, 16, 15, 1],
    [0, 1, 0, 1, 15, 1],
    [4, 15, 4, 6, 16, 6],
    [1, 0, 1, 15, 15, 15],
    [7, 15, 4, 9, 16, 6],
    [10, 15, 4, 12, 16, 6],
    [10, 15, 7, 12, 16, 9],
    [7, 15, 7, 9, 16, 9],
    [4, 15, 7, 6, 16, 9],
    [4, 15, 10, 6, 16, 12],
    [7, 15, 10, 9, 16, 12],
    [10, 15, 10, 12, 16, 12],
];

/// The random draws the Firework Box's generator makes, in upstream's order. The game's level
/// random (`LegacyRandom`) implements it in `firework.rs`; tests drive a scripted source.
pub trait FireworkRandom {
    /// An `f32` in `[0, 1)` (`RandomSource.nextFloat`).
    fn next_float(&mut self) -> f32;
    /// An `i32` in `0..bound` (`RandomSource.nextInt(bound)`).
    fn next_int_bound(&mut self, bound: u32) -> u32;
    /// An `f64` in `[0, 1)` (`RandomSource.nextDouble`).
    fn next_double(&mut self) -> f64;
}

/// One generated `FireworkExplosion` (`makeFireworkCharge`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FireworkExplosion {
    /// Index into [`FIREWORK_SHAPES`].
    pub shape: usize,
    /// `DyeColor.getFireworkColor` colours, in draw order.
    pub colors: Vec<i32>,
    /// `has_trail`.
    pub trail: bool,
    /// `has_twinkle`.
    pub flicker: bool,
}

/// The generated firework item (`makeFirework`): its flight duration and explosions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedFirework {
    pub flight_duration: u8,
    pub explosions: Vec<FireworkExplosion>,
}

/// The Firework Box's saved state: its FE buffer, `timeUntilNextFirework`, upstream's
/// `isPulseMode` and the signal its last tick saw, and the shot counter the info line shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FireworkBox {
    pub energy: i32,
    pub timer: u32,
    pub pulse: bool,
    pub signal: Signal,
    pub shots: i32,
}

impl FireworkBox {
    /// The empty box.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// One server tick. Returns true when the box calls `doWork` now.
    ///
    /// Upstream `TileEntityFireworkBox.serverTick` runs the timer only under
    /// `!isRedstonePowered && !isPulseMode`: with the timer 0 it loads 100 (no shot); otherwise
    /// it decrements and fires when the counter reaches 0. `BlockContainerBase.updateRedstoneState`
    /// calls `activateOnPulse` on a rising edge while `respondsToPulses()`
    /// (`isRedstoneToggle() && isPulseMode`), so a pulse-mode box fires once per rising edge and
    /// its timer never runs.
    pub fn tick(&mut self, signal: Signal) -> bool {
        let rose = signal == Signal::On && self.signal == Signal::Off;
        self.signal = signal;
        if self.pulse {
            return rose;
        }
        if signal == Signal::On {
            return false;
        }
        if self.timer > 0 {
            self.timer -= 1;
            return self.timer == 0;
        }
        self.timer = FIREWORK_TIMER_TICKS;
        false
    }

    /// `TileEntityFireworkBox.doWork`'s gate and payment: needs `USE_PER_SHOT` FE, extracts it
    /// and counts the shot. Returns false (and spends nothing) under 500 FE.
    pub fn take_shot(&mut self) -> bool {
        if self.energy < FIREWORK_USE_PER_SHOT {
            return false;
        }
        self.energy -= FIREWORK_USE_PER_SHOT;
        self.shots += 1;
        true
    }
}

/// `Mth.nextInt(random, minimum, maximum)`: inclusive both ends, one bounded draw; `minimum`
/// when the range is empty (no draw).
fn firework_next_int_inclusive(
    random: &mut impl FireworkRandom,
    minimum: i32,
    maximum: i32,
) -> i32 {
    if minimum >= maximum {
        return minimum;
    }
    let width = i64::from(maximum) - i64::from(minimum) + 1;
    let bound = u32::try_from(width).unwrap_or(u32::MAX);
    minimum.wrapping_add(random.next_int_bound(bound) as i32)
}

/// `TileEntityFireworkBox.getRandomWithPlay(value)`: `clamp(nextInt(value - play, value + play),
/// 1, 6)` — one bounded draw of `2 * play + 1` values.
#[must_use]
pub fn firework_random_with_play(random: &mut impl FireworkRandom, value: i32, play: i32) -> usize {
    let drawn = firework_next_int_inclusive(random, value - play, value + play);
    usize::try_from(drawn.clamp(1, 6)).unwrap_or(1)
}

/// `TileEntityFireworkBox.getRandomType`: weights `(int)(chance * 100F)` over the five shapes;
/// total weight <= 0 answers shape 0 without a draw, otherwise one `nextInt(totalWeight)` draw
/// (`WeightedRandom.getRandomItem`).
#[must_use]
pub fn firework_random_shape(random: &mut impl FireworkRandom, chances: [f32; 5]) -> usize {
    let weights: [i32; 5] = std::array::from_fn(|index| (chances[index] * 100.0) as i32);
    let total: i32 = weights.iter().sum();
    if total <= 0 {
        return 0;
    }
    let bound = u32::try_from(total).unwrap_or(1);
    let mut roll = random.next_int_bound(bound) as i32;
    for (index, weight) in weights.iter().enumerate() {
        if roll < *weight {
            return index;
        }
        roll -= *weight;
    }
    0
}

/// `TileEntityFireworkBox.makeFireworkCharge`: the trail/flicker rolls, the dye colours and the
/// weighted shape, in upstream's draw order.
#[must_use]
pub fn firework_charge(random: &mut impl FireworkRandom) -> FireworkExplosion {
    let mut flicker = false;
    let mut trail = false;
    if random.next_float() <= FIREWORK_TRAIL_FLICKER_CHANCE {
        if random.next_float() <= FIREWORK_FLICKER_CHANCE {
            flicker = true;
        } else {
            trail = true;
        }
    }
    let count = firework_random_with_play(random, FIREWORK_COLOR_AMOUNT, FIREWORK_PLAY);
    let mut colors = Vec::with_capacity(count);
    for _ in 0..count {
        let dye = random.next_int_bound(FIREWORK_DYE_COLORS.len() as u32) as usize;
        colors.push(FIREWORK_DYE_COLORS[dye % FIREWORK_DYE_COLORS.len()]);
    }
    let shape = firework_random_shape(random, FIREWORK_TYPE_CHANCES);
    FireworkExplosion {
        shape,
        colors,
        trail,
        flicker,
    }
}

/// `TileEntityFireworkBox.makeFirework`: `getRandomWithPlay(chargeAmount)` explosions and
/// `new Fireworks(1, explosions)`.
#[must_use]
pub fn firework_item(random: &mut impl FireworkRandom) -> GeneratedFirework {
    let count = firework_random_with_play(random, FIREWORK_CHARGE_AMOUNT, FIREWORK_PLAY);
    let mut explosions = Vec::with_capacity(count);
    for _ in 0..count {
        explosions.push(firework_charge(random));
    }
    GeneratedFirework {
        flight_duration: FIREWORK_FLIGHT_DURATION,
        explosions,
    }
}

/// `TileEntityFireworkBox.getRandomAoe`: 0.5 when the area is 0 or less, otherwise
/// `Mth.nextDouble(random, 0, area * 2) - area` — one `nextDouble` draw.
#[must_use]
pub fn firework_aoe(random: &mut impl FireworkRandom, area_of_effect: i32) -> f64 {
    if area_of_effect <= 0 {
        return 0.5;
    }
    let span = f64::from(area_of_effect) * 2.0;
    random.next_double() * span - f64::from(area_of_effect)
}

/// The lifetime `new FireworkRocketEntity(level, x, y, z, stack)` gives a rocket whose firework
/// has flight duration `flight_duration`: `10 * (1 + flight) + nextInt(6) + nextInt(7)`.
#[must_use]
pub fn firework_rocket_lifetime(random: &mut impl FireworkRandom, flight_duration: u8) -> i32 {
    10 * (1 + i32::from(flight_duration))
        + random.next_int_bound(6) as i32
        + random.next_int_bound(7) as i32
}

/// The Firework Box's exact shape for its block entity to publish: `FIREWORKS_BOX_SHAPE` in
/// block units.
#[must_use]
pub fn firework_shape_boxes() -> Vec<[f64; 6]> {
    FIREWORK_SHAPE_PX
        .iter()
        .map(|b| b.map(|v| f64::from(v) / 16.0))
        .collect()
}

#[cfg(test)]
mod firework_tests {
    use super::*;

    /// A scripted random source: floats, bounded ints and doubles from fixed queues, with
    /// each bound recorded so the tests can assert the draw order.
    struct Scripted {
        floats: std::collections::VecDeque<f32>,
        ints: std::collections::VecDeque<u32>,
        doubles: std::collections::VecDeque<f64>,
        bounds: Vec<u32>,
    }

    impl Scripted {
        fn new() -> Self {
            Self {
                floats: std::collections::VecDeque::new(),
                ints: std::collections::VecDeque::new(),
                doubles: std::collections::VecDeque::new(),
                bounds: Vec::new(),
            }
        }

        fn float(mut self, value: f32) -> Self {
            self.floats.push_back(value);
            self
        }

        fn int(mut self, value: u32) -> Self {
            self.ints.push_back(value);
            self
        }

        fn double(mut self, value: f64) -> Self {
            self.doubles.push_back(value);
            self
        }
    }

    impl FireworkRandom for Scripted {
        fn next_float(&mut self) -> f32 {
            self.floats.pop_front().expect("a scripted float draw")
        }

        fn next_int_bound(&mut self, bound: u32) -> u32 {
            self.bounds.push(bound);
            let value = self.ints.pop_front().expect("a scripted int draw");
            assert!(value < bound, "scripted int {value} out of bound {bound}");
            value
        }

        fn next_double(&mut self) -> f64 {
            self.doubles.pop_front().expect("a scripted double draw")
        }
    }

    #[test]
    fn the_firework_box_constants_are_upstreams() {
        assert_eq!(FIREWORK_CAPACITY, 20_000);
        assert_eq!(FIREWORK_MAX_INSERT, 200);
        assert_eq!(FIREWORK_MAX_EXTRACT, 0);
        assert_eq!(FIREWORK_USE_PER_SHOT, 500);
        assert_eq!(FIREWORK_TIMER_TICKS, 100);
        assert_eq!(FIREWORK_PLAY, 2);
        assert_eq!(FIREWORK_CHARGE_AMOUNT, 2);
        assert_eq!(
            FIREWORK_FLIGHT_TIME, 2,
            "the GUI default the artefact stores but never reads"
        );
        assert_eq!(FIREWORK_TRAIL_FLICKER_CHANCE, 0.65);
        assert_eq!(FIREWORK_FLICKER_CHANCE, 0.25);
        assert_eq!(FIREWORK_COLOR_AMOUNT, 3);
        assert_eq!(FIREWORK_TYPE_CHANCES, [1.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(FIREWORK_AREA_OF_EFFECT, 2);
        assert_eq!(
            FIREWORK_FLIGHT_DURATION, 1,
            "makeFirework's new Fireworks(1, ...)"
        );
        assert_eq!(FIREWORK_DYE_COLORS.len(), 16);
        assert_eq!(FIREWORK_DYE_COLORS[0], 0xF0F0F0, "white");
        assert_eq!(FIREWORK_DYE_COLORS[15], 0x1E1B1B, "black");
        assert_eq!(
            FIREWORK_SHAPES,
            ["small_ball", "large_ball", "star", "creeper", "burst"]
        );
    }

    #[test]
    fn the_firework_box_timer_reloads_to_100_and_fires_when_it_reaches_zero() {
        let mut box_state = FireworkBox::default();
        assert_eq!(box_state.timer, 0);
        assert!(
            !box_state.tick(Signal::Off),
            "timer 0 loads 100 without firing"
        );
        assert_eq!(box_state.timer, 100);
        for _ in 0..99 {
            assert!(!box_state.tick(Signal::Off));
        }
        assert_eq!(box_state.timer, 1);
        assert!(
            box_state.tick(Signal::Off),
            "the 100th decrement reaches 0 and fires"
        );
        assert_eq!(box_state.timer, 0);
        assert!(!box_state.tick(Signal::Off));
        assert_eq!(box_state.timer, 100, "the next tick reloads the timer");
    }

    #[test]
    fn a_redstone_signal_freezes_the_timer() {
        let mut box_state = FireworkBox {
            timer: 40,
            ..FireworkBox::default()
        };
        for _ in 0..150 {
            assert!(!box_state.tick(Signal::On));
        }
        assert_eq!(box_state.timer, 40, "a powered box never counts down");
        let mut fresh = FireworkBox::default();
        assert!(!fresh.tick(Signal::On));
        assert_eq!(fresh.timer, 0, "a powered fresh box never loads the timer");
        assert!(!box_state.tick(Signal::Off));
        assert_eq!(box_state.timer, 39, "unpowered resumes the countdown");
    }

    #[test]
    fn pulse_mode_fires_once_per_rising_edge_and_never_runs_the_timer() {
        let mut box_state = FireworkBox {
            pulse: true,
            timer: 40,
            ..FireworkBox::default()
        };
        for _ in 0..50 {
            assert!(!box_state.tick(Signal::Off));
        }
        assert_eq!(box_state.timer, 40, "pulse mode leaves the timer frozen");
        assert!(box_state.tick(Signal::On), "the rising edge fires");
        for _ in 0..50 {
            assert!(
                !box_state.tick(Signal::On),
                "a held signal never fires again"
            );
        }
        assert!(
            !box_state.tick(Signal::Off),
            "the falling edge does not fire"
        );
        assert!(
            box_state.tick(Signal::On),
            "the next rising edge fires again"
        );
        assert_eq!(box_state.timer, 40);
        assert_eq!(
            box_state.shots, 0,
            "tick only asks for doWork; take_shot counts it"
        );
    }

    #[test]
    fn a_shot_needs_500_fe_and_extracts_500() {
        let mut box_state = FireworkBox {
            energy: 499,
            ..FireworkBox::default()
        };
        assert!(!box_state.take_shot());
        assert_eq!(box_state.energy, 499);
        assert_eq!(box_state.shots, 0);
        let mut box_state = FireworkBox {
            energy: 1_000,
            ..FireworkBox::default()
        };
        assert!(box_state.take_shot());
        assert_eq!(box_state.energy, 500);
        assert_eq!(box_state.shots, 1);
        assert!(box_state.take_shot());
        assert_eq!(box_state.energy, 0);
        assert_eq!(box_state.shots, 2);
        assert!(!box_state.take_shot(), "0 FE cannot pay a third shot");
        assert_eq!(box_state.energy, 0);
        assert_eq!(box_state.shots, 2);
    }

    #[test]
    fn get_random_with_play_clamps_to_one_through_six() {
        // chargeAmount 2, play 2: nextInt(0..=4) is one bounded draw of 5, clamped into 1..=6.
        let mut low = Scripted::new().int(0);
        assert_eq!(
            firework_random_with_play(&mut low, 2, 2),
            1,
            "0 clamps up to 1"
        );
        assert_eq!(low.bounds, vec![5]);
        let mut high = Scripted::new().int(4);
        assert_eq!(
            firework_random_with_play(&mut high, 6, 2),
            6,
            "4 + 4 = 8 clamps down to 6"
        );
        assert_eq!(high.bounds, vec![5], "min 4..=8 is five values");
        let mut exact = Scripted::new().int(3);
        assert_eq!(firework_random_with_play(&mut exact, 2, 2), 3);
        let mut empty = Scripted::new();
        assert_eq!(
            firework_random_with_play(&mut empty, 5, 0),
            5,
            "min == max: no draw"
        );
        assert!(empty.bounds.is_empty());
    }

    #[test]
    fn the_firework_shape_is_drawn_by_weight() {
        // Defaults: weight 100 for small_ball, 0 elsewhere; total 100, one nextInt(100) draw.
        let mut random = Scripted::new().int(99);
        assert_eq!(firework_random_shape(&mut random, FIREWORK_TYPE_CHANCES), 0);
        assert_eq!(random.bounds, vec![100]);
        // All-zero chances answer 0 without a draw (WeightedRandom.getTotalWeight <= 0).
        let mut empty = Scripted::new();
        assert_eq!(firework_random_shape(&mut empty, [0.0; 5]), 0);
        assert!(empty.bounds.is_empty());
        // Weights 50 / 25 / 25 / 0 / 0: rolls 0..49 -> 0, 50..74 -> 1, 75..99 -> 2.
        let chances = [0.5, 0.25, 0.25, 0.0, 0.0];
        for (draw, want) in [(0, 0), (49, 0), (50, 1), (74, 1), (75, 2), (99, 2)] {
            let mut random = Scripted::new().int(draw);
            assert_eq!(
                firework_random_shape(&mut random, chances),
                want,
                "draw {draw}"
            );
        }
    }

    #[test]
    fn a_generated_firework_uses_the_artefacts_explosion_rules() {
        // 1 explosion: getRandomWithPlay(2) draws nextInt(5) = 0 -> clamp(0, 1..6) = 1.
        // The charge: trail/flicker 0.5 <= 0.65 passes, 0.1 <= 0.25 -> flicker;
        // colours nextInt(5) = 2 -> 3 colours, nextInt(16) = 0, 14, 15; shape nextInt(100) = 0.
        let mut random = Scripted::new()
            .int(0)
            .float(0.5)
            .float(0.1)
            .int(2)
            .int(0)
            .int(14)
            .int(15)
            .int(0);
        let firework = firework_item(&mut random);
        assert_eq!(firework.flight_duration, 1);
        assert_eq!(firework.explosions.len(), 1);
        assert_eq!(
            firework.explosions[0],
            FireworkExplosion {
                shape: 0,
                colors: vec![0xF0F0F0, 0xB3312C, 0x1E1B1B],
                trail: false,
                flicker: true,
            }
        );
        assert_eq!(random.bounds, vec![5, 5, 16, 16, 16, 100]);
    }

    #[test]
    fn a_charge_rolls_trail_or_flicker_and_colours() {
        // Gate fails (0.9 > 0.65): neither flag, one float draw. Colours draw 4 -> 5 colours.
        let mut random = Scripted::new()
            .float(0.9)
            .int(4)
            .int(15)
            .int(14)
            .int(13)
            .int(12)
            .int(11)
            .int(99);
        let charge = firework_charge(&mut random);
        assert!(!charge.trail, "0.9 > 0.65: neither trail nor flicker");
        assert!(!charge.flicker);
        assert_eq!(
            charge.colors,
            vec![0x1E1B1B, 0xB3312C, 0x3B511A, 0x51301A, 0x253192]
        );
        assert_eq!(charge.shape, 0, "typeChance0 is the only weight");
        assert_eq!(random.bounds, vec![5, 16, 16, 16, 16, 16, 100]);

        // Gate passes (0.2 <= 0.65), flicker fails (0.9 > 0.25) -> trail. Colours draw 0 -> 1.
        let mut random = Scripted::new().float(0.2).float(0.9).int(0).int(0).int(50);
        let charge = firework_charge(&mut random);
        assert!(charge.trail, "0.2 <= 0.65 and 0.9 > 0.25: trail");
        assert!(!charge.flicker);
        assert_eq!(charge.colors, vec![0xF0F0F0], "draw 0 -> clamp(1)");
        assert_eq!(charge.shape, 0);
        assert_eq!(random.bounds, vec![5, 16, 100]);
    }

    #[test]
    fn the_firework_area_offset_is_drawn_around_the_box() {
        let mut random = Scripted::new().double(0.0);
        assert!((firework_aoe(&mut random, FIREWORK_AREA_OF_EFFECT) - (-2.0)).abs() < 1e-12);
        let mut random = Scripted::new().double(0.5);
        assert!(firework_aoe(&mut random, 2).abs() < 1e-12);
        let mut random = Scripted::new().double(0.75);
        assert!((firework_aoe(&mut random, 2) - 1.0).abs() < 1e-12);
        let mut random = Scripted::new().double(0.5);
        assert!(firework_aoe(&mut random, 3).abs() < 1e-12);
        let mut zero = Scripted::new();
        assert_eq!(
            firework_aoe(&mut zero, 0),
            0.5,
            "area <= 0 answers 0.5 with no draw"
        );
        assert!(zero.doubles.is_empty());
    }

    #[test]
    fn the_rocket_lifetime_is_ten_times_flight_plus_two_rolls() {
        let mut random = Scripted::new().int(5).int(6);
        assert_eq!(firework_rocket_lifetime(&mut random, 1), 31, "20 + 5 + 6");
        assert_eq!(random.bounds, vec![6, 7]);
        let mut random = Scripted::new().int(0).int(0);
        assert_eq!(firework_rocket_lifetime(&mut random, 1), 20);
        let mut random = Scripted::new().int(0).int(0);
        assert_eq!(firework_rocket_lifetime(&mut random, 2), 30);
    }

    #[test]
    fn the_firework_box_shape_is_the_jars_22_box_union() {
        let boxes = firework_shape_boxes();
        assert_eq!(boxes.len(), FIREWORK_SHAPE_PX.len());
        assert_eq!(
            boxes.len(),
            22,
            "FIREWORKS_BOX_SHAPE's 22 Block.box entries"
        );
        assert_eq!(
            boxes[0],
            [0.0, 0.0, 0.0, 1.0 / 16.0, 1.0 / 16.0, 1.0],
            "the first base box"
        );
        assert_eq!(
            boxes[13],
            [
                1.0 / 16.0,
                0.0,
                1.0 / 16.0,
                15.0 / 16.0,
                15.0 / 16.0,
                15.0 / 16.0,
            ],
            "the inner cube"
        );
        assert!(
            boxes
                .iter()
                .all(|b| b.iter().all(|v| (0.0..=1.0).contains(v))),
            "every box stays inside the block cell"
        );
        assert_eq!(
            shape_voxels(&boxes),
            3_152,
            "the union's measured unit voxels"
        );
    }
}

// ---------------------------------------------------------------------------
// Slice 81 (0.2.81): the Lamp Controller and the sixteen colored lamps
// (`BlockLampController`, `BlockColoredLamp`, `WorldUtil.getDirectionByPistonRotation`, cd9d9c63)
// ---------------------------------------------------------------------------

/// `ActuallyBlocks.LAMP_CONTROLLER`'s block id.
pub const LAMP_CONTROLLER: &str = "actuallyadditions:lamp_controller";

/// The sixteen colored lamps, in `TheColoredLampColors` / `DyeColor` order.
pub const LAMP_COLORS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// The six `Direction.values()` neighbour offsets, in vanilla's order (DOWN, UP, NORTH, SOUTH,
/// WEST, EAST): north is -z, as `Facing::offset` has it.
pub const LAMP_SIDES: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

/// The block id of one colored lamp: `actuallyadditions:lamp_<colour>`.
#[must_use]
pub fn lamp_block_id(color: &str) -> String {
    format!("actuallyadditions:lamp_{color}")
}

/// The colour of a colored lamp's block id, or `None` for any other block.
#[must_use]
pub fn lamp_color_of(block_id: &str) -> Option<&'static str> {
    let color = block_id.strip_prefix("actuallyadditions:lamp_")?;
    LAMP_COLORS.iter().copied().find(|known| *known == color)
}

/// Whether a block id is one of the sixteen colored lamps (`instanceof BlockColoredLamp`).
#[must_use]
pub fn is_lamp(block_id: &str) -> bool {
    lamp_color_of(block_id).is_some()
}

/// The lamp colour a held item dyes (`DyeItem` → `DyeColor.getColor(stack)`): a
/// `minecraft:<colour>_dye` item, or `None` for every other item.
#[must_use]
pub fn dye_lamp_color(item_id: &str) -> Option<&'static str> {
    let color = item_id.strip_prefix("minecraft:")?.strip_suffix("_dye")?;
    LAMP_COLORS.iter().copied().find(|known| *known == color)
}

/// The lamp block a dye click turns `block_id` into (`BlockColoredLamp.useItemOn`'s
/// `COLOR_TO_LAMP.get(color).get()`), keeping the `lit` state separately; `None` when the block
/// is not a colored lamp or the item is not a dye.
#[must_use]
pub fn lamp_recolour(block_id: &str, item_id: &str) -> Option<String> {
    if !is_lamp(block_id) {
        return None;
    }
    let color = dye_lamp_color(item_id)?;
    Some(lamp_block_id(color))
}

/// The lit state after an empty-hand click: `BlockColoredLamp` sets `LIT` to its negation.
#[must_use]
pub fn lamp_toggled(lit: bool) -> bool {
    !lit
}

/// The lit state a lamp should take for a controller signal, or `None` when it already matches
/// (`updateLampsAtPos`: only a lamp whose `lit` differs is written).
#[must_use]
pub fn lamp_lit_change(lit: bool, powered: bool) -> Option<bool> {
    (lit != powered).then_some(powered)
}

/// The controller's faced cell (`pos.relative(WorldUtil.getDirectionByPistonRotation(state))`:
/// `FACING`).
#[must_use]
pub fn controller_faced_cell(pos: [i32; 3], facing: Facing) -> [i32; 3] {
    let step = facing.offset();
    [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]]
}

/// The cells the controller flood visits from `start`: the faced cell and every lamp reachable
/// from it through the six face-adjacent neighbours (`updateLampsAtPos`/`updateSurrounding`).
/// Upstream's `updatedAlready.add(pos)` quirk can revisit a leaf cell, but the reachable set is
/// exactly this connected component of lamps; a non-lamp `start` floods nothing. The returned
/// cells are unique and sorted.
#[must_use]
pub fn lamp_flood(start: [i32; 3], mut is_lamp: impl FnMut([i32; 3]) -> bool) -> Vec<[i32; 3]> {
    if !is_lamp(start) {
        return Vec::new();
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut stack = vec![start];
    seen.insert(start);
    while let Some(pos) = stack.pop() {
        for step in LAMP_SIDES {
            let next = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
            if !seen.contains(&next) && is_lamp(next) {
                seen.insert(next);
                stack.push(next);
            }
        }
    }
    seen.into_iter().collect()
}

#[cfg(test)]
mod lamp_tests {
    use super::*;

    #[test]
    fn all_sixteen_lamp_colours_map_both_ways() {
        assert_eq!(LAMP_COLORS.len(), 16);
        for color in LAMP_COLORS {
            let id = lamp_block_id(color);
            assert_eq!(id, format!("actuallyadditions:lamp_{color}"));
            assert_eq!(lamp_color_of(&id), Some(color));
            assert!(is_lamp(&id), "{id} is a colored lamp");
        }
        assert_eq!(lamp_color_of(LAMP_CONTROLLER), None);
        assert!(!is_lamp(LAMP_CONTROLLER));
        assert_eq!(lamp_color_of("actuallyadditions:lamp_white_on"), None);
        assert_eq!(lamp_color_of("actuallyadditions:lamp_"), None);
        assert_eq!(lamp_color_of("actuallyadditions:lamp_purple_extra"), None);
        assert_eq!(lamp_color_of("minecraft:lamp_white"), None);
        assert!(!is_lamp("minecraft:redstone_lamp"));
    }

    #[test]
    fn a_dye_item_names_its_lamp_colour() {
        for color in LAMP_COLORS {
            let dye = format!("minecraft:{color}_dye");
            assert_eq!(dye_lamp_color(&dye), Some(color), "{dye}");
        }
        assert_eq!(dye_lamp_color("minecraft:stick"), None);
        assert_eq!(dye_lamp_color("minecraft:white_wool"), None);
        assert_eq!(dye_lamp_color("minecraft:dye_white"), None);
        assert_eq!(dye_lamp_color("actuallyadditions:white_dye"), None);
        assert_eq!(dye_lamp_color("minecraft:redstone"), None);
    }

    #[test]
    fn a_dye_click_recolours_a_lamp_keeping_its_identity() {
        assert_eq!(
            lamp_recolour("actuallyadditions:lamp_white", "minecraft:red_dye"),
            Some("actuallyadditions:lamp_red".to_string())
        );
        assert_eq!(
            lamp_recolour("actuallyadditions:lamp_red", "minecraft:red_dye"),
            Some("actuallyadditions:lamp_red".to_string()),
            "a same-colour dye still selects its lamp (and is spent outside creative)"
        );
        assert_eq!(
            lamp_recolour("actuallyadditions:lamp_black", "minecraft:light_blue_dye"),
            Some("actuallyadditions:lamp_light_blue".to_string())
        );
        assert_eq!(
            lamp_recolour("actuallyadditions:lamp_white", "minecraft:stick"),
            None
        );
        assert_eq!(
            lamp_recolour("minecraft:redstone_lamp", "minecraft:red_dye"),
            None,
            "only a BlockColoredLamp recolours"
        );
    }

    #[test]
    fn the_lit_state_only_changes_when_the_signal_differs() {
        assert_eq!(lamp_lit_change(false, true), Some(true));
        assert_eq!(lamp_lit_change(true, false), Some(false));
        assert_eq!(lamp_lit_change(true, true), None);
        assert_eq!(lamp_lit_change(false, false), None);
        assert!(lamp_toggled(false));
        assert!(!lamp_toggled(true));
    }

    #[test]
    fn the_faced_cell_is_the_controller_relative_to_its_facing() {
        let pos = [20, 100, -760];
        assert_eq!(controller_faced_cell(pos, Facing::North), [20, 100, -761]);
        assert_eq!(controller_faced_cell(pos, Facing::South), [20, 100, -759]);
        assert_eq!(controller_faced_cell(pos, Facing::East), [21, 100, -760]);
        assert_eq!(controller_faced_cell(pos, Facing::West), [19, 100, -760]);
        assert_eq!(controller_faced_cell(pos, Facing::Up), [20, 101, -760]);
        assert_eq!(controller_faced_cell(pos, Facing::Down), [20, 99, -760]);
    }

    #[test]
    fn the_controller_flood_walks_a_straight_chain() {
        let lamps = [[20, 100, -761], [20, 100, -762], [20, 100, -763]];
        let mut expected = lamps.to_vec();
        expected.sort_unstable();
        let cells = lamp_flood(lamps[0], |cell| lamps.contains(&cell));
        assert_eq!(cells, expected);
    }

    #[test]
    fn the_controller_flood_walks_all_six_neighbours() {
        let centre = [20, 100, -761];
        let mut lamps = vec![centre];
        lamps.extend(
            LAMP_SIDES
                .iter()
                .map(|s| [centre[0] + s[0], centre[1] + s[1], centre[2] + s[2]]),
        );
        let cells = lamp_flood(centre, |cell| lamps.contains(&cell));
        assert_eq!(cells.len(), 7);
        for lamp in &lamps {
            assert!(cells.contains(lamp), "the flood reaches {lamp:?}");
        }
    }

    #[test]
    fn the_controller_flood_stops_at_a_gap_and_never_starts_off_a_lamp() {
        let lamps = [[20, 100, -761], [20, 100, -763]];
        assert_eq!(
            lamp_flood([20, 100, -761], |cell| lamps.contains(&cell)),
            vec![[20, 100, -761]],
            "the air cell at -762 stops the flood"
        );
        let with_diagonal = lamp_flood([20, 100, -761], |cell| {
            lamps.contains(&cell) || cell == [21, 100, -762]
        });
        assert_eq!(
            with_diagonal.len(),
            1,
            "a diagonal lamp is not face-adjacent"
        );
        assert!(lamp_flood([20, 100, -760], |cell| lamps.contains(&cell)).is_empty());
        let reached = lamp_flood([20, 100, -761], |cell| lamps.contains(&cell));
        assert!(!reached.contains(&[20, 100, -763]));
    }

    #[test]
    fn the_controller_flood_walks_a_loop_and_a_branch_once() {
        let mut lamps = vec![
            [0, 0, 0],
            [0, 0, 1],
            [1, 0, 1],
            [1, 0, 0],
            [1, 0, -1],
            [2, 0, 0],
        ];
        let cells = lamp_flood([0, 0, 0], |cell| lamps.contains(&cell));
        assert_eq!(cells.len(), lamps.len());
        lamps.sort_unstable();
        assert_eq!(cells, lamps);
        let mut dedup = cells.clone();
        dedup.dedup();
        assert_eq!(dedup.len(), cells.len(), "each cell appears once");
    }
}
