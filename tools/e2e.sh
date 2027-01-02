#!/usr/bin/env bash
# In-game check for Actually Additions: the Coal Generator and the Crusher, the state a broken machine
# keeps on its own item, and (0.2.4) the crafting chain's first two pieces, so the Coal Generator's own
# recipe crafts.
#
# 0.2.2 is one flat SDK package (mod API 0.2), built by the launcher, so the game carries the
# package itself and there is no `--dev-mod` folder any more.
#
# The arena is built in the Overworld at y=100 (a stone floor, clear air), so every block read and
# right click is in the player's own dimension.
#
# `--offscreen`, not `--headless`: the crafting phase clicks the table's grid slots, and a slot click
# needs the screen's rendered layout (`horizon-ctl click-slot` answers "no renderer yet" under
# `--headless`). Nothing else in the scenario depends on the renderer.
#
# Default run:
#  - a generator with no fuel makes no FE for 40 ticks (control);
#  - coal in its fuel slot starts the burn, the coal stack shrinks by one and FE rises;
#  - the adjacent crusher receives the generator's FE (the energy capability move);
#  - coal ore fed to the crusher becomes 3 coal after ~100 ticks and the input is consumed;
#  - a crusher away from any generator crushes nothing and has 0 FE (differential control);
#  - stone is refused as fuel by the generator and as an input by the crusher, and is not placed
#    on either (the click is claimed);
#  - a *broken* generator keeps its FE, burn and burn maximum on its own item: mined in survival,
#    picked up and placed again, the machine reads the same buffer and burn (slice 2, upstream's
#    `actuallyadditions:energy` component); a machine given fresh by the harness starts at 0 (the
#    differential).
#  - a *loaded* crusher keeps its FE and progress and never its stacks (0.2.3): mined in survival
#    with a coal ore inside and an operation under way, the drop's `Item` tag carries `energy` and
#    `progress`, carries no `Items`, and the input spills as its own plain drop; placed again the
#    machine reads its FE back and its container is empty (the engine's spill, not the payload);
#    an empty crusher's payload is zeros (the differential).
#  - the machines keep their FE/burn and the crusher's output survives `save` + quit + relaunch;
#  - (0.2.4) the Coal Generator's own recipe unlocks and crafts in a vanilla crafting table from four
#    cobblestone (via the `c:cobblestones` tag, including its mossy member), two iron casings and a
#    coal, all nine items consumed; the same grid with iron ingots in the casing cells and with
#    stone in the cobblestone cells stays empty, and the Crusher's recipe is still absent from the
#    recipe manager (blocked on `restonia_crystal`, whose only upstream source is the
#    Atomic Reconstructor's laser conversion, which this port does not ship);
#  - (0.2.5) the Black Quartz Ore's data path: placed and read back, mined in survival from 3.5
#    blocks it drops `actuallyadditions:black_quartz` from its own carried loot table, stone mined
#    the same way drops cobblestone (the differential), silk touch drops the ore block and no gem,
#    it smelts and blasts into one Black Quartz each and crushes into two, and the Iron Casing's
#    own recipe (`#c:ingots/iron` + `#c:rods/wooden` + the gem) crafts one from the tag members
#    with all nine items consumed, its two tag keys each proved not to be a wildcard. The ore's
#    *generation* (0.2.42): the configured feature ships under 26.3's canonical
#    `worldgen/feature/` folder (the loader admits no other folder), registers in
#    `minecraft:worldgen/feature`, and `/place feature` generates ore that drops the gem;
#  - (0.2.6) the Atomic Reconstructor: a placed one faces away from the player who placed it; a
#    generator beside it charges its 300,000 CF buffer through the energy push; one 1,040 CF shot
#    (the 1,000 CF `ENERGY_USE` gate plus redstone dust's 40 CF conversion) turns the redstone
#    wire in its beam into a `restonia_crystal` drop, removes the block and leaves the buffer
#    empty; the same shot at stone spends its 1,000 CF and converts nothing; 1,039 CF pays the
#    gate but not the conversion; the beam reaches a block ten away and not one eleven away; a
#    shot converts every convertible block of the 3x3 plane it hits (two wires both go at
#    1,120 CF, one goes at 1,040) in upstream's order; a redstone block freezes the cycle and its
#    removal resumes it; a broken one keeps its buffer on its item; and the jar's other two
#    block-reachable `laser/` recipes convert and empty the buffer (sands → soul sand at 20,000
#    CF, red mushroom → a nether wart crop at 150,000 CF; both results are blocks, so the beam
#    places them, as upstream's `BlockItem` branch does). The Crusher's recipe, uncraftable until the beam
#    could make a crystal, now crafts (tools/craft_check.py);
#  - (0.2.7) the beam's item half: a dropped redstone item in the beam becomes a Restonia Crystal
#    (count conserved, the buffer paying the 1,000 CF gate plus the recipe's 40 CF, and the output
#    entity carrying upstream's `aa_cnv` marker so a later beam step cannot convert it again); the
#    same item two blocks across the beam stays redstone (the differential); a stack of three
#    converts exactly one and leaves two, the remainder unmarked; a west-facing beam converts its
#    item too (upstream's box is inverted on that facing); and the two `laser/` recipes whose terms
#    only ever match a dropped item convert at their own energy (rotten flesh -> leather at 20,000
#    CF, quartz -> prismarine shard at 30,000 CF);
#  - (0.2.8) the reconstructor's redstone mode: a fresh machine reads `pulse off` and a click with
#    any other item leaves it there; a click holding `minecraft:redstone_torch` (upstream's
#    `redstoneConfigurator` default) switches it to `pulse on` and the torch is never placed; in
#    pulse mode the cycle does not run and no shot is paid without a signal; a redstone block beside
#    it fires exactly one 1,040 CF shot per rising edge (two edges, two shots, a 2,080 CF buffer
#    emptied, the cycle untouched and the torch's cell still air); the differential — the same
#    machine without the toggle — keeps its cycle frozen on the same signal and spends nothing;
#  - (0.2.10) the lens items and the slot: the crafted lens (eight `#c:glass_blocks` members and a
#    Black Quartz, all nine consumed) fills the reconstructor's empty lens slot on a right click and
#    `info` reads `lens actuallyadditions:lens x1`; a non-lens and a second lens are refused; and a
#    dropped lens in the beam becomes `lens_of_color` for the 1,000 CF gate plus the 5,000 CF
#    conversion, while a dropped non-lens stays and the shot spends only its gate;
#  - (0.2.11) the miner lens's own beam effect: the harness-given miner lens (its craft needs
#    crystals this package does not carry) fills the slot, and a 61,000 CF shot at a stone block
#    (1,000 gate + the lens's 60,000) replaces it with one of the nine mining-lens ores, read back
#    with `ctl block`, while a fresh machine with the default lens keeps its stone and spends only
#    the 1,000 CF gate;
#  - (0.2.12) the detonator lens's own beam effect: the harness-given detonator lens fills the slot
#    and the readout names its 250,000 CF price; a 251,000 CF shot sets off the real sourceless
#    radius-10 blast (`fire=true`), spending 250,000 CF and lighting fire in the arena, while the
#    sighted stone STAYS — upstream's `ExplosionInteraction.NONE` keeps blocks at this pin, so the
#    brief's proposed crater is not artefact-true. The default-lens differential keeps 250,000 CF,
#    starts no fire and keeps its stone;
#  - (0.2.13) the killer lens's own beam effect: the harness-given `lens_of_the_killer` (NOT
#    `lens_of_certain_death`, which is plain LensDeath) makes a 3,500 CF shot hurt a NoAI cow in the
#    sighted air cell for 20 damage through a fake player's `player_attack` at 2,500 CF, killing it
#    (health 0, still briefly listed by `ctl entities` at this pin, so the parsed assertion is on
#    health > 0) and emptying the buffer, while the readout names `killer @ 2500 CF` at a solid
#    sight; the default-lens differential keeps its cow and spends only the 1,000 CF gate;
#  - (0.2.15) the three machines drive a vanilla comparator: a coal-charged generator (32,000 FE)
#    and a 30,000 FE crusher read floor(FE / 60000 * 15), and a 40,000 CF reconstructor reads
#    clamp(CF / 20000, 0, 15), from the
#    comparator's own `power` block-state property (it has no block entity at this pin); plain
#    stone and a fresh uncharged machine both read 0;
#  - (0.2.17) the Powered Furnace: two smelt tracks share one 30,000 FE buffer, each spending 25
#    FE a tick for 80 ticks against the vanilla smelting table. Two raw-iron inputs become two
#    ingots and spend all 4,000 FE; a second furnace with one input makes one ingot and spends
#    2,000 (the differential); the auto-split button halves a stack between slots 0 and 2;
#  - (0.2.18) the Canola Press: one input slot, one 40,000 FE buffer (100 FE a call), one drain-only
#    2,000 mB tank and the mod's own `actuallyadditions:pressing` recipe. Two canola inputs make two
#    portions of canola oil (80 mB each) and spend all 2,100 FE; a second press with one input makes
#    one portion and spends 1,050 (the differential); a charged press with no recipe input fills no
#    tank and spends nothing; SELFEST=press inverts the tank assertion to `EXIT:1`;
#  - (0.2.19) the Coffee Machine: beans become cache, a fill-only 4,000 mB tank takes only water,
#    150 FE/tick for 500 ticks turns 500 mB and an empty cup into one coffee cup. The brewed one
#    reads one cup, 500 mB left and 0 FE; a no-water one, a lava-filled one and a fresh one stay
#    empty and keep their FE; SELFTEST=coffee inverts the cup assertion to `EXIT:1`;
#  - (0.2.22) the Fermenting Barrel: two 2,000 mB tanks and the `actuallyadditions:fermenting`
#    recipe (80 mB canola oil -> 80 mB refined canola oil in 100 ticks). At pin 11cd443 the
#    `horizon:fluids` handler takes mod fluids, so the input seeds through the real capability;
#    an unseeded barrel and a water-filled one stay inert; SELFTEST=ferment inverts the output
#    assertion to `EXIT:1`;
#  - (0.2.24) the Oil Generator: a fill-only 2,000 mB tank and a 50,000 FE buffer (0 in /
#    500 out). The jar's liquid_fuel recipes spend a 50 mB charge up front and pay its rate a
#    tick (canola oil 40 FE/t over 100 ticks = 4,000 FE; refined canola oil 80 FE/t over 120 =
#    9,600). Seeded through the real `horizon:fluids` capability via `/actuallyadditions fill`;
#    an unseeded generator, one seeded with water, one with 49 mB (less than one charge) and
#    one beside a redstone block stay inert and keep their fuel; SELFTEST=oil-generator
#    inverts the FE assertion to `EXIT:1`;
#  - (0.2.25) the Fluid Collector / Fluid Placer: one shared 8,000 mB tank, a 15-tick cycle
#    firing against the faced cell, and no FE buffer at all upstream. The collector takes a
#    source block whole for 1,000 mB (the cell becomes air) and drains a full cauldron the
#    same way; the placer spends 1,000 mB placing a source back. Facing air, flowing water
#    or a redstone signal (which freezes the cycle) both stay inert; the placer's tank seeds
#    through the real `horizon:fluids` capability and the collector's drain-only tank refuses
#    the same fill; SELFTEST=fluid-collector inverts the bucket assertion to `EXIT:1`;
#  - (0.2.26) the Lava Factory Controller: a 300,000 FE buffer (2,000 in, none out), no tank.
#    With four lava_factory_casing blocks around the cell above it and that cell empty, the
#    200th tick at >= 150,000 FE spends exactly 150,000 FE and sets a lava block above; a
#    missing casing, lava already above, or 149,000 FE zeroes the counter and spends nothing;
#    SELFTEST=lava-factory inverts the FE assertion to `EXIT:1`;
#  - (0.2.27) the XP Solidifier: no FE, two slots. While unpowered it absorbs every
#    experience orb in the ±5 box, banking points into whole Solidified Experience items
#    at 8 points each (a sub-threshold orb banks points only); outside orbs and a
#    redstone-powered machine's orbs stay. Slot 1 melts back into the bank, a foreign
#    item is refused, and using one solidified item grants exactly 8 points;
#    SELFTEST=xp-solidifier inverts the absorption assertion to `EXIT:1`;
#  - (0.2.28) the Auto-Breaker / Auto-Placer: one shared nine-slot tile, no FE. In level
#    mode the breaker removes its faced stone within a 16-tick cycle and collects its
#    cobblestone drop into slot 0 (the take readout proves the exact stack); a powered
#    breaker and a west-facing breaker beside stone stay inert. Torch-clicked into pulse
#    mode it breaks nothing until a redstone rising edge — twice, the second merging to
#    x2 — while the placer sets its one fed stone block in the faced cell and spends it,
#    and an occupied faced cell keeps its fed dirt; SELFTEST=breaker-placer inverts the
#    drop assertion to `EXIT:1`;
#  - (0.2.31) the Vertical Digger: every fifth tick while unpowered it mines one cell of
#    the 5x5 shaft below at 650 FE a block (1,950 in ore-only mode), top layer
#    raster-first, then down. Uncharged it stalls on its first cell; charged to exactly
#    15,600 FE it removes the whole top layer (24 breakable cells past the bedrock
#    centre, the coal ore's coal among the cobblestone) and stops at 0 FE with the
#    next layer untouched and the out-of-range cells standing; a powered rig freezes
#    (this tile has no pulse mode) and resumes unpowered; ore-only mode steps over
#    stone for free and breaks only the ore at triple cost; SELFTEST=vertical-digger
#    inverts the charged-shaft assertion to `EXIT:1`;
#  - (0.2.32) the Automatic Precision Dropper: nine slots, no FE, a 5-tick reload
#    firing every sixth tick while unpowered, dropping one item (a count-1 copy of
#    the first filled slot's stack) at the faced cell centre. A fed count-1 stack
#    drops whole and empties its slot; a neighbour signal freezes the cycle and
#    unpowering resumes it; in pulse mode (torch toggle) each rising edge drops
#    exactly one item — a dirt x3 stack steps x3 -> x2 -> x1 across two edges with
#    the held signal inert, then the dirt ahead of a cobblestone behind it, then
#    the cobblestone; SELFTEST=dropper inverts the level-drop assertion to `EXIT:1`;
#  - (0.2.33) the Farmer (minimal wheat subset): twelve slots, a 100,000 FE buffer, a
#    six-tick-per-cell area walk ahead of its facing. Charged to 950 FE it harvests
#    exactly its mature wheat (wheat x1@6, 250 FE) and replants one seed from its seed
#    side (350 FE) in the same cell visit (950 -> 350 FE); immature and out-of-area wheat
#    stands; an uncharged rig holds; on dirt it tills first (700 FE gate and spend); a
#    powered rig freezes and, unpowered at 600 FE, harvests without replanting (600 ->
#    350 FE); a compass click cycles the area 9 -> 1 and the walk follows it;
#    SELFTEST=farmer inverts the harvest assertion to `EXIT:1`;
#  - (0.2.29) the Long-Range Breaker: a 10,000 FE buffer, an eight-cell walk at 5 FE a
#    block behind a 40 FE firing gate. Charged to 100 FE it breaks five stones past a
#    bedrock and an air gap (100 -> 75 FE, x5@0); at 39 FE nothing fires, and at exactly
#    40 FE a pulse rising edge breaks three stones (40 -> 25); cell 8 breaks, cell 9
#    stands; SELFTEST=long-range-breaker inverts the charged-walk assertion to `EXIT:1`;
#  - (0.2.21) the Coffee Machine's start gate, read from the jar at `cd9d9c63`:
#    `serverTick` calls `brew()` only when a brew is already under way or a neighbour signal
#    powers the machine, so the brewed/no-water/lava machines below stand beside a redstone
#    block, and a fifth machine with beans, a cup, water and FE but no signal stays empty,
#    keeping all 75,000 FE and 1,000 mB;
#  - (0.2.35) the Item Interface pair: the bound interface forwards its fed coal x4 into
#    the chest beside it (chest coal x2 -> x6 parsed, its slot empty, bound named in its
#    line) while an unbound interface and a two-chest interface hold their x4;
#    SELFTEST=item-interface inverts the forward assertion to `EXIT:1`;
#  - (0.2.36) the Player Interface: placement binds the placer; a hopper-fed coal x4 is
#    forwarded into that player's inventory (parsed ctl inventory rise, slot spent) while
#    they stand in range, held untouched while away (40 blocks) or unbound;
#    SELFTEST=player-interface inverts the forward assertion to `EXIT:1`;
#  - (0.2.37) the Phantom Itemface: the Phantom Connector stores a chest, then binds
#    the face to it; a hopper-fed coal x4 is forwarded into that chest (parsed chest
#    rise, slot spent, bound named) while an unbound face and a face whose chest stands
#    20 blocks away (past the 16 reach) hold their x4, and a Phantom Booster above the
#    face doubles the reach to 32 and the held four cross; the face's comparator mirrors
#    the bound chest's signal; SELFTEST=phantomface inverts the forward assertion;
#  - (0.2.38) the Phantom Liquiface: bound to a Fluid Placer tank, it shares an
#    adjacent Fluid Collector's water into that tank a sixth of the source total a
#    tick until the source empties (parsed mB exact at both ends: 1000 lost, 1000
#    gained), holding the full source while unbound and while its bound tank stands
#    20 blocks away past the 16 reach until a Phantom Booster doubles it to 32; its
#    comparator mirrors the bound tank's signal; SELFTEST=liquiface inverts the
#    transfer assertion to `EXIT:1`;
#  - (0.2.39) the Phantom Energyface: bound to a charged Coal Generator, it drains
#    the generator into the crusher beside the face at the gated 80 FE/tick (its
#    MAX/6 share capped by the generator's 80/call extract — sink gain and source
#    loss both parsed exact against their own windows, generation accounted by
#    burn ticks), fills a bound crusher from an adjacent generator at the same
#    gated share, and mirrors the bound buffer's comparator signal, holding the
#    source exact with the sink at 0 while unbound and while its bound generator
#    stands 20 blocks away past the 16 reach until a Phantom Booster doubles it
#    to 32; SELFTEST=energyface inverts the transfer assertion to `EXIT:1`;
#  - (0.2.47) the rice products: the crafting table legs are in tools/craft_check.py
#    (shapeless 3 rice -> 2 dough with three rice consumed and a two-rice control,
#    the two slimeball crosses from four dough around a water bucket or a potion
#    with the bucket returning empty, and a stick-in-a-dough-cell control); here the
#    smelting recipe turns rice dough into bread in a vanilla furnace (the dough
#    slot empties) and the crushing recipe never exercised before turns one rice
#    into 2 sugar through the Crusher (the input is consumed); an undeclared id is
#    refused; SELFTEST=riceprod inverts the sugar assertion to `EXIT:1`;
#  - (0.2.48) the remaining rice recipes: the table legs are in tools/craft_check.py
#    (the diagonal three rice -> 3 paper with the three rice consumed and an
#    off-diagonal control, and a shapeless one rice -> one rice_seeds with a
#    stick control); here the seeds crafted from rice are planted on farmland and
#    read back as `actuallyadditions:rice[age=0]`, closing rice -> seeds -> crop;
#    SELFTEST=ricepaper inverts the paper assertion to `EXIT:1`;
#  - (0.2.49) the Empowerer chain: the Display Stand is now its own block, so the
#    Empowerer's four stands are real display stands (one slot, an 80,000 FE buffer
#    charged through the declared energy capability) instead of copies of the
#    machine; the carried Restonia empowering recipe runs to completion as before,
#    and the differential - one ring modifier wrong - leaves the timer at 0, makes
#    no output and keeps every stand's item and FE (an empty-hand click takes a
#    stand's item back, and the right one is fed again). The iron-ingot laser
#    conversion makes the Enori Crystal in the beam's item half, and
#    tools/craft_check.py crafts the Advanced Coil and the Canola Press, Double
#    Crusher and Powered Furnace recipes that named the two chain items as keys;
#  - (0.2.50) the Empowerer's second carried row: an Enori Crystal plus gray dye
#    (#c:dyes/gray), a snowball, a stone button and a cobblestone (#c:cobblestones)
#    -> one Empowered Enori Crystal on the same Display Stand rig, with the
#    wrong-ring differential (a white dye: the timer stays 0, no output, the
#    modifiers kept and no FE spent) and the item given and read back;
#  - (0.2.51) the Empowerer's third carried row, the first whose modifiers repeat:
#    a Diamatine Crystal plus a light-blue dye (#c:dyes/light_blue), two clay
#    balls and a clay block -> one Empowered Diamatine Crystal. The differential
#    swaps one clay ball for a stick, so only one stand holds the item two slots
#    need: the timer stays 0, no output, the remaining modifiers kept and no FE
#    spent. The diamond laser conversion makes the Diamatine Crystal in the
#    beam's item half (60 CF + the gate);
#  - (0.2.52) the Empowerer's fourth carried row, the first whose SAME modifier
#    repeats in three slots: a Palis Crystal plus a cyan dye (#c:dyes/cyan) and
#    three prismarine shards -> one Empowered Palis Crystal on the same Display
#    Stand rig. The differential swaps one shard for a stick, so only two stands
#    hold the item three slots need: the timer stays 0, no output, the remaining
#    modifiers kept and no FE spent. The lapis laser conversion makes the Palis
#    Crystal in the beam's item half (40 CF + the gate), and the item is given
#    and read back.
#  - (0.2.53) the Empowerer's fifth carried row, the first whose modifiers mix
#    plain items and tags: an Emeradic Crystal plus a lime dye (#c:dyes/lime),
#    short grass, a sapling (#minecraft:saplings) and a slime ball
#    (#c:slimeballs) -> one Empowered Emeradic Crystal on the same Display Stand
#    rig. The differential swaps the slime ball for a stick, so a tag slot stays
#    unclaimed: the timer stays 0, no output, the remaining modifiers kept and no
#    FE spent. The emerald laser conversion makes the Emeradic Crystal in the
#    beam's item half (100 CF + the gate), and the item is given and read back.
#  - (0.2.54) the Empowerer's sixth (last) carried row, the first whose laser
#    ingredient is a vanilla tag and whose row names two of them: a Void Crystal
#    plus a black dye (#c:dyes/black), a coal (#minecraft:coals), a flint and a
#    stone (#c:stones) -> one Empowered Void Crystal on the same Display Stand
#    rig. The differential swaps the flint for a stick, so a slot stays
#    unclaimed: the timer stays 0, no output, the remaining modifiers kept and no
#    FE spent. The coal laser conversion makes the Void Crystal in the beam's
#    item half (60 CF + the gate), and the item is given and read back.
#    SELFTEST=empower inverts the void output assertion to `EXIT:1`;
#  - (0.2.55) the Restonia crystal block family: both crystal blocks place and read back,
#    both drop themselves from their carried loot tables when mined in survival, and the
#    jar's 9-to-1 ladder crafts in a table (nine shards -> one crystal -> one block, each
#    block back to nine, and a crystal into nine shards) with the eight-shard and
#    stick-in-the-ninth-cell controls empty; SELFTEST=restonia inverts the compress
#    assertion to `EXIT:1`;
#  - (0.2.56) the same for the Palis crystal block family (`palis_crystal_block`,
#    `empowered_palis_crystal_block`, `palis_crystal_shard`); SELFTEST=palis inverts
#    its compress assertion;
#  - (0.2.57) the same for the Diamatine crystal block family (`diamatine_crystal_block`,
#    `empowered_diamatine_crystal_block`, `diamatine_crystal_shard`); SELFTEST=diamatine
#    inverts its compress assertion;
#  - (0.2.58) the same for the Void crystal block family (`void_crystal_block`,
#    `empowered_void_crystal_block`, `void_crystal_shard`); SELFTEST=void inverts its
#    compress assertion;
#  - (0.2.59) the same for the Emeradic crystal block family (`emeradic_crystal_block`,
#    `empowered_emeradic_crystal_block`, `emeradic_crystal_shard`); SELFTEST=emeradic
#    inverts its compress assertion;
#  - (0.2.60) the same for the Enori crystal block family (`enori_crystal_block`,
#    `empowered_enori_crystal_block`, `enori_crystal_shard`), the sixth and last;
#    SELFTEST=enori inverts its compress assertion;
#  - (0.2.61) the Enori crystal cluster: a six-facing block with its own shape that
#    stands on a sturdy face, reads back, and breaks in survival into 2-8 Enori
#    Crystal Shards from its carried loot table (silk touch takes the block);
#    SELFTEST=cluster inverts the shard assertion;
#  - (0.2.62) the Restonia crystal cluster: the same block class one colour over,
#    its own 2-8 Restonia Crystal Shards, then the block under silk touch; the
#    control cell above stays air; SELFTEST=restonia-cluster inverts it;
#  - (0.2.63) the Palis crystal cluster: the same rule again, its own 2-8 Palis
#    Crystal Shards, then the block under silk touch; the control cell above
#    stays air; SELFTEST=palis-cluster inverts it;
#  - (0.2.64) the Diamatine crystal cluster: the same rule again, its own 2-8
#    Diamatine Crystal Shards, then the block under silk touch; the control
#    cell above stays air; SELFTEST=diamatine-cluster inverts it;
#  - (0.2.65) the Void crystal cluster: the same rule again, its own 2-8 Void
#    Crystal Shards, then the block under silk touch; the control cell above
#    stays air; SELFTEST=void-cluster inverts it;
#  - (0.2.66) the Emeradic crystal cluster: the same rule again, its own 2-8
#    Emeradic Crystal Shards, then the block under silk touch; the control cell
#    above stays air; SELFTEST=emeradic-cluster inverts it;
#  - (0.2.67) the Energizer and the Enervator: the Energizer charges the battery in
#    its slot from its 4,000 FE buffer (read back from `ctl inventory`'s components
#    after a take), a stick in the same slot leaves the buffer full and the output
#    empty, the Enervator drains that battery into a neighbouring Crusher (all
#    4,000 FE arrive), and a generator-charged second Energizer hands exactly its
#    stable buffer to a battery; SELFTEST=energizer inverts the charge assertion;
#  - (0.2.69) the Energy Laser Relay network: the Laser Wrench links two relays, a
#    100 FE charge crosses to the far Crusher as exactly 95 (the basic 5% loss), an
#    unlinked relay keeps its 100 with the Crusher unchanged, the advanced tier
#    delivers 92 (8%) and the extreme 90 (10%), the three caps read exactly
#    1,000 / 10,000 / 100,000, and a fuelled generator feeds a linked network whose
#    far Crusher stays empty until the link exists; SELFTEST=laser-relay inverts
#    the first delivered delta;
#  - (0.2.70) the relay's range upgrade: at 20 blocks the pair does not link at the
#    base 15, one upgrade still does not (the shorter relay's reach is the limit),
#    both upgraded link, a 100 FE charge crosses as exactly 95, and taking A's
#    upgrade out prunes the link (both ends read links 0) so a second charge stays;
#    SELFTEST=laser-range inverts the both-upgraded link assertion;
#  - (0.2.73) the Fluid Laser Relay: an input-mode fluid relay beside a water cauldron
#    drains it through a linked pair into the cauldron beside the far relay (the
#    source emptied, the far one filled), an unlinked pair holds both, and a dropped
#    energy relay in the beam becomes a fluid relay for the 2,000 CF laser
#    conversion plus the gate; SELFTEST=laser-fluid inverts the far-tank assertion;
#  - (0.2.76) the Shock Suppressor: its block entity publishes the jar's exact 22-box
#    union (1,596 voxels, not the 16-box declaration's 1,512), and a 3x4x5 stone cube
#    around it is the explosion rig. A charged (30,000 FE), unpowered suppressor keeps
#    all 56 cube blocks and an in-range cow at 4 HP and spends 300 FE per in-range
#    listed position plus the entity; the same rig uncharged and one redstone-powered
#    lose blocks and spend nothing, TNT 14 blocks away destroys its witness cube and
#    spends nothing, and 600 FE pays for exactly two positions before the cube loses
#    blocks; SELFTEST=shock inverts the "blocks stand" assertion to `EXIT:1`;
#  - (0.2.77) the Heat Collector: a 30,000 FE buffer (nothing in, 80 a call out) that
#    makes 40 FE a tick while at least four of its five counted neighbour cells (DOWN,
#    NORTH, EAST, SOUTH, WEST; the cell above is not counted) hold lava or magma, stops
#    at the cap, and shares a sixth of its buffer to all six neighbours each tick. Rig A
#    (four horizontal lava sources, air above) makes exactly 40 FE/tick over its t=
#    window and fills to 30,000 FE; rig B (three lava, west air) makes 0 FE and keeps its
#    timer 0; rig C (four lava plus a Crusher above) holds the collector near 200 FE
#    while the crusher gains exactly 40 FE/tick; its block entity publishes the jar's
#    38-box shape (the host's 34-box canonical union, 1,400 voxels, box sum 108.500), and
#    its own craft (four iron bars, a repeater, two
#    Advanced Coils, an Enori Crystal and an Iron Casing) crafts in a vanilla table;
#    SELFTEST=heat-collector inverts the four-lava FE assertion to `EXIT:1`;
#  - (0.2.78) the Leaf Generator: a 35,000 FE buffer (nothing in, 450 a call out) that
#    harvests one oak leaf in its 7x7x7 cube every sixth tick for 300 FE while unpowered and
#    shares a sixth of its buffer to all six neighbours each tick. Rig A (six leaves, no
#    sink) reads 1800/35000 FE with the leaves gone; rig B (a redstone block beside it)
#    freezes at 0 FE with the leaves standing and resumes at 900 FE once removed; rig C
#    (six leaves and a Crusher above) leaves the generator at 0 and the Crusher holding the
#    whole 1800 FE; rig D (leaves only at +/-4) and rig E (a stone-only box) make 0 FE with
#    every block standing; rig F (a full leaf cube) stops at 34,800 FE with 79 leaves left
#    because 300 FE no longer fits under the cap; rig G (a survival break) proves the item
#    carries its FE back; SELFTEST=leaf-generator inverts the leaf-consumed/FE assertion to
#    `EXIT:1`;
#  - (0.2.79) the Bio Reactor: eight slots and a 200,000 FE buffer (nothing in, 800 a call out)
#    burning distinct organic fuel types (Food component or a bonemealable block item) for
#    (amount * 2)^2 FE/t over 200 - (int) 1.8^amount ticks while unpowered and below the cap,
#    sharing a sixth of its buffer to all six neighbours each tick and reporting
#    floor(FE / 200000 * 15) to a comparator. Rig A (bread, carrot, apple; 2 each, loaded beside
#    a redstone block then freed) makes exactly 36 FE/tick over its t= window with each stack
#    shrunk by one, burns both charges to 14,040 FE and drives a wired comparator at 1; rig B
#    (one bread) makes 4 FE/t for 199 ticks (796 FE); rig C (a redstone block) freezes at 0 FE
#    with the foods standing and resumes once removed; rig D (a refused stone click, then a
#    seeded stone and stick) makes 0 FE and takes nothing; rig E (three foods + a Crusher above)
#    ends with the reactor at 0 and the Crusher holding the whole 7,020 FE; SELFTEST=bio-reactor
#    inverts the three-food FE assertion to `EXIT:1`;
#  - (0.2.80) the Firework Box: a 20,000 FE buffer (200 a call in, none out) and a 100-tick timer
#    (`timeUntilNextFirework`: 0 loads 100, the 100th decrement fires). Rig A (default mode):
#    held by a redstone block while charging to 1,000 FE (its timer frozen, no shot), then
#    freed — the timer runs the 100 ticks and fires at 0, spawning a `minecraft:firework_rocket` at
#    y+1 within areaOfEffect 2 (read via `data get entity`; ctl entities does not list rockets
#    at this pin) carrying the generated `minecraft:fireworks` component (1..4 small_ball
#    explosions of 1..5 dye colours, flight_duration 1, LifeTime 20..31) and leaving 500 FE;
#    a second cycle empties it to 0 FE with a second rocket; a third cycle at 0 FE fires
#    nothing; rig B (pulse mode): a redstone-torch click flips the mode and is never placed,
#    130 unpowered ticks keep timer 0 with no shot, each rising edge fires exactly one rocket
#    for 500 FE, a held signal and a falling edge fire nothing, and a rising edge at 0 FE
#    fires nothing; rig C: the collision shape is the jar's 3,152-voxel 22-box union;
#    SELFTEST=firework-box inverts the rocket/500 FE assertion to `EXIT:1`;
#  - (0.2.81) the Lamp Controller and the sixteen colored lamps: a lamp_controller at
#    20,100,-760 facing north starts its flood at the faced cell 20,100,-761 (north is -z):
#    with a redstone block at 19,100,-760 the white lamp at -761, the lime lamp above it, the
#    red lamp at -762, the blue lamp at -763 and the cyan branch at 21,100,-761 all read
#    lit=true, while the green lamp past a one-block gap at -765, the yellow lamp behind the
#    controller at -759 and the far orange lamp at -768 stay lit=false; removing the redstone
#    block flips all five back to lit=false, and re-placing it lights them again; an empty-hand
#    click toggles the white lamp's lit state while the controller is unpowered (a second click
#    toggles it back), a stick click changes nothing and keeps the stick, a survival red dye
#    click recolours the white lamp to lamp_red keeping lit=true and spends one of two red dye,
#    a creative blue dye click turns it into lamp_blue keeping lit=true without spending the dye,
#    the recoloured lamp still joins the powered flood and goes dark when the signal leaves;
#    rig B player-places a controller from the north looking south and reads facing=north
#    (`getNearestLookingDirection().getOpposite()`), and its north lamp lights and darkens with
#    the redstone block; SELFTEST=lamp inverts the powered lit=true assertion to `EXIT:1`;
#  - with CONTROL_GAME set, an unmodded game on the same scratch home knows neither id
#    (`setblock` answers `Unknown block type`), so the ids are the package's.
#
# SELFTEST=1 flips the "the placed generator kept its FE" assertion (it must FAIL), proving the
# scenario can fail; SELFTEST=drops flips the payload assertion ("the container's `Items` travel"),
# which passes only on the defect this version fixes, so it must fail too; SELFTEST=ore flips the
# ore's drop assertion ("the generated ore drops nothing"), which the carried table makes false, so
# it must fail; SELFTEST=laser flips the beam's crystal assertion ("the beam makes nothing"), which
# the restonia conversion makes false, so it must fail; SELFTEST=item flips the item half's assertion
# ("the beam converts no dropped item"), which the drop makes false, so it must fail; SELFTEST=pulse
# flips the pulse phase's first assertion ("a rising edge fires nothing"), which the toggle makes
# false, so it must fail; SELFTEST=lens flips the lens-slot assertion ("the slot stays empty"), which
# the right-click makes false, so it must fail too; SELFTEST=lens-effect flips the miner assertion
# ("the stone stays"), which the 60,000 CF ore swap makes false; SELFTEST=detonation flips the
# blast assertion ("nothing was spent and no fire was lit"), which the 250,000 CF blast makes
# false; SELFTEST=killer flips the kill assertion ("the cow survives and only the gate is spent"),
# which the 2,500 CF fake-player hit makes false; SELFTEST=disenchant flips the move assertion
# ("both items stay unchanged and only the gate is spent"), which the 250,000 CF enchantment move
# makes false; SELFTEST=comparator flips the charged generator's signal assertion ("it reads 0"),
# which the wired hook makes false; SELFTEST=double flips the Double Crusher's second-output
# assertion ("out1 stays empty"), which two independent tracks make false; SELFTEST=furnace flips
# the Powered Furnace's second-output assertion the same way, which its two smelt tracks make
# false; SELFTEST=press flips the Canola Press's tank assertion ("the tank stays empty"), which the
# pressing recipe's two portions make false; SELFTEST=coffee flips the brewed cup assertion ("the
# output stays empty"), which beans + water + 75,000 FE make false; SELFTEST=ferment flips the
# barrel's output assertion ("the output stays empty"), which 80 mB of fermented oil makes false; SELFTEST=coffee-ingredient flips the brewed-cup
# effects assertion ("the cup carries none"), which the fermented spider eye's invisibility makes
# false; SELFTEST=oil-generator flips the Oil Generator's FE assertion ("the buffer stays at 0"),
# which one burned 50 mB charge (4,000 FE) makes false; SELFTEST=fluid-collector flips the
# Fluid Collector's tank assertion ("the tank stays empty"), which one collected source
# bucket (1,000 mB) makes false; SELFTEST=lava-factory flips the Lava Factory's FE assertion
# ("the buffer still holds 150000 FE"), which one fired cycle's 150,000 FE spend makes false;
# SELFTEST=xp-solidifier flips the absorption assertion ("the output stays empty"), which an
# absorbed 16-point bank makes false; SELFTEST=breaker-placer flips the breaker drop assertion
# ("the inventory stays empty"), which the collected cobblestone makes false;
# SELFTEST=long-range-breaker flips the charged-walk drop assertion ("the inventory stays
# empty"), which the five collected cobblestone make false; SELFTEST=ranged-collector
# flips the whitelisted-drop assertion ("the inventory stays empty"), which the collected
# cobblestone makes false; SELFTEST=dropper flips the dropper level-drop assertion ("the stack stays"), which the faced-cell drop makes false, so it must fail; SELFTEST=vertical-digger flips the charged-shaft assertion
# ("the inventory stays empty"), which the mined layer makes false; SELFTEST=farmer flips
# the harvest assertion ("the inventory holds only the fed seeds"), which the collected
# wheat makes false; SELFTEST=liquiface flips the bound-tank transfer assertion
# ("the source still holds its 1000 mB"), which the completed share makes false;
# SELFTEST=energyface flips the bound-generator transfer assertion ("nothing
# moved"), which the gated 80 FE/tick drain makes false.
# SELFTEST=laser-range flips the both-upgraded link assertion ("the pair stays
# unlinked"), which the 35-block reach makes false, so it must fail.
# SELFTEST=laser-item flips the item relay's arrival assertion ("the far chest
# stays empty"), which the linked network makes false, so it must fail.
# SELFTEST=screen flips the Double Crusher screen's button assertion ("the flag
# stays off"), which the press makes false, so it must fail.
# SELFTEST=shape flips the relay shape assertion ("the collision is still the
# 16-box declaration's 464 voxels"), which the published union makes false.
# SELFTEST=riceprod flips the rice-products crushing assertion ("the crusher makes
# no sugar"), which the carried crushing/rice recipe makes false, so it must fail.
# SELFTEST=ricepaper flips the rice-paper table assertion ("the diagonal makes no
# paper"), which the carried rice_paper recipe makes false, so it must fail.
# SELFTEST=restonia flips the crystal-block family's compress assertion ("nine shards
# make no crystal"), which the carried compress recipe makes false, so it must fail.
# SELFTEST=palis flips the Palis family's compress assertion the same way.
# SELFTEST=diamatine flips the Diamatine family's compress assertion the same way.
# SELFTEST=void flips the Void family's compress assertion the same way.
# SELFTEST=emeradic flips the Emeradic family's compress assertion the same way.
# SELFTEST=enori flips the Enori family's compress assertion the same way.
# SELFTEST=cluster flips the Enori cluster's shard assertion ("the break drops no
# shard"), which the carried loot table makes false, so it must fail; SELFTEST=restonia-cluster
# flips the Restonia cluster's the same way (0.2.62); SELFTEST=palis-cluster the Palis one
# (0.2.63); SELFTEST=diamatine-cluster the Diamatine one (0.2.64); SELFTEST=void-cluster
# the Void one (0.2.65).
# SELFTEST=crush flips the first crushing-sweep row's output assertion ("the
# crusher makes nothing from its input"), which the carried recipe makes false, so it must fail.
# NEGATIVE=1 flips the crafting phase's recipe-book assertion ("the Coal Generator's recipe
# is not unlocked"), which is
# the pre-0.2.4 state, so it must fail on this package.
#
#   GAME=<launcher-built horizon-client> [CTL=<horizon-ctl>] [CONTROL_GAME=<unmodded game>] \
#       [SELFTEST=1|drops|ore|laser|item|pulse|lens|lens-effect|detonation|killer|disenchant|comparator|double|furnace|press|coffee|ferment|coffee-ingredient|oil-generator|fluid-collector|lava-factory|xp-solidifier|breaker-placer|long-range-breaker|ranged-collector|vertical-digger|dropper|farmer|feeder|item-interface|player-interface|phantomface|liquiface|energyface|phantomplacer|phantomworker|redstoneface|oregen|cropgen|coffee-crop|flaxgen|ricegen|riceprod|ricepaper|empower|crush|restonia|palis|diamatine|void|emeradic|enori|cluster|restonia-cluster|palis-cluster|diamatine-cluster|void-cluster|emeradic-cluster|energizer|battery-box|laser-range|laser-item|screen|shape|shock|heat-collector|leaf-generator|bio-reactor|firework-box|lamp] [NEGATIVE=1] tools/e2e.sh
set -euo pipefail
export LC_ALL=C

# The port directory is this script's parent (`tools/e2e.sh`): on the campaign box that is
# `ports/<mod>`, on a hosted runner the repository root, where the port's own files sit.
PORT=${PORT:-$(cd "$(dirname "$0")/.." && pwd)}
CLONE=${CLONE:-$(cd "$PORT/../.." && pwd)}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/actuallyadditions-e2e.sock}
GSOCK=${GSOCK:-/tmp/opencode/actuallyadditions-e2e-guest.sock}
SELFTEST=${SELFTEST:-0}
NEGATIVE=${NEGATIVE:-0}
KEEP=${KEEP:-0}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
CTL=${CTL:-$PORT/target/horizon-cargo/fast/horizon-ctl}
WORLD=ActuallyAdditionsE2E
CONTROL_WORLD=ActuallyAdditionsE2EControl
# Where the broken generator is placed again, clear of the working pair.
RESTORE_X=6
RESTORE_Z=-2

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL (set CTL=)" >&2; exit 1; }
if [ -z "$GAME" ]; then
    echo "missing GAME: this package's game is built by the launcher" >&2
    echo "  ports/tools/launcher-game.sh build actuallyadditions   # then GAME=<that horizon-client>" >&2
    exit 1
fi
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH_ROOT=${E2E_TMP:-/tmp/opencode}
mkdir -p "$SCRATCH_ROOT"
SCRATCH=$(mktemp -d "$SCRATCH_ROOT/actuallyadditions-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

# A failing ctl call names itself before the ERR trap fires (the trap only sees the
# function's inner line).
ctl() { "$CTL" --socket "$SOCK" "$@" || { local rc=$?; echo "ctl failed ($rc): $*" >&2; return $rc; }; }
# The LAN guest's own control client (its own socket and home): a guest's command runs on the
# server at the guest's own permission level, which is 0 with guest commands off (`lan open 0`).
gctl() { "$CTL" --socket "$GSOCK" "$@" || { local rc=$?; echo "gctl failed ($rc): $*" >&2; return $rc; }; }
# The centre of a block coordinate, for a teleport.
centre() { awk -v v="$1" 'BEGIN { printf "%.1f", v + 0.5 }'; }
# stand_at X Y Z: put the player at a stance through the raw server command (the
# measured-reliable route; a `ctl tp` once left the player where it was) and
# assert it from `ctl state`, retrying once. A stance read while the player is
# falling - the break legs switch to survival with no floor under them - is a
# harness race, not a product result (measured: the empowered Palis break
# answered 7.8 blocks away, run 50550045551).
stand_at() { # stand_at X Y Z
    local x=$1 y=$2 z=$3 sq=""
    for _ in 1 2; do
        ctl command "tp @s $x $y $z" >/dev/null
        ctl wait 6
        sq=$(ctl state | jq -r --argjson x "$x" --argjson y "$y" --argjson z "$z" \
            '.player.position | ((.[0]-$x)*(.[0]-$x) + (.[1]-$y)*(.[1]-$y) + (.[2]-$z)*(.[2]-$z))' 2>/dev/null || echo 9999)
        [ "${sq%.*}" -le 20 ] 2>/dev/null && { echo "  stance $x,$y,$z (squared distance ${sq})"; return 0; }
    done
    fail "could not stand at $x,$y,$z (squared distance ${sq})"
}
say() { ctl chat "/$1" >/dev/null; }
fail() { echo "FAIL: $*" >&2; ctl logs --lines 80 >&2 || true; echo "FAIL: $*" >&2; exit 1; }
# place_crop_feature ID Y BLOCK: place a crop patch at the rig's three origins, retrying while
# find-block sees none. The configured features are stochastic (a count of trapezoid offsets
# filtered by an air predicate), so one call can place nothing at all; the assertion stays
# "at least one block generated", the retry only removes the flake (measured: the coffee leg
# placed none in run 6915fcf3 and four in run 6beb2c02). Sets FOUND_LINE to the last reply.
place_crop_feature() { # place_crop_feature ID Y BLOCK
    local id=$1 y=$2 block=$3 reply cox round
    for round in 1 2 3 4; do
        for cox in 18 20 22; do
            reply=$(ctl command "place feature $id $cox $y -8" 2>&1)
            echo "  place feature $id @$cox (round $round): $reply"
            case "$reply" in
                *"Can't find element"*) fail "the $id configured feature did not register in minecraft:worldgen/feature: $reply" ;;
            esac
        done
        ctl wait 10 >/dev/null
        FOUND_LINE=$(ctl find-block "$block" 16)
        echo "  find-block generated $block: $(jq -c '{block, count, nearest: (.nearest[0] // null)}' <<<"$FOUND_LINE")"
        [ "$(jq -r '.count' <<<"$FOUND_LINE")" -ge 1 ] && return 0
    done
    return 1
}

# The harness reads a machine through `/actuallyadditions info` (a mod block entity's slots
# live in the mod's own view, not in the engine's vanilla container, so `ctl container` does
# not reach them). `field_of LINE NAME` answers "item xN" or "empty" for input/out0/out1.
field_of() { # field_of LINE NAME
    sed -nE "s/.*[ ,(] *$2 ([a-z0-9_:]+ x[0-9]+|empty).*/\1/p" <<<"$1"
}
# The Canola Press's tank, parsed from its own `info` line: "fluid xNNmB" or "empty".
tank_of() {
    sed -nE 's/.* tank ([a-z0-9_:.]+) x([0-9]+)mB.*/\1 x\2/p; s/.* tank empty.*/empty/p' <<<"$1"
}
# has X Y Z ITEM COUNT: the machine holds exactly COUNT of ITEM in input, out0, out1 or fuel.
has() { # has X Y Z ITEM COUNT
    local line field
    line=$(info "$1" "$2" "$3")
    for field in input out0 out1 fuel; do
        if [ "$(field_of "$line" "$field")" = "$4 x$5" ]; then
            echo "  has($1,$2,$3) $4 x$5: ok ($field)"
            return 0
        fi
    done
    fail "expected $5 x $4 at $1,$2,$3; got $line"
}
# no_item X Y Z ITEM: the machine holds none of ITEM anywhere.
no_item() { # no_item X Y Z ITEM
    local line field
    line=$(info "$1" "$2" "$3")
    for field in input out0 out1 fuel; do
        case "$(field_of "$line" "$field")" in
            "$4 x"*) fail "$4 is in the machine at $1,$2,$3 ($field): $line" ;;
        esac
    done
    echo "  no $4 at $1,$2,$3: ok"
}
# feed X Y Z ITEM: stand beside the machine and right-click it with ITEM in hand, the
# player's own insertion path.
feed() { # feed X Y Z ITEM [COUNT]
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(( $3 - 2 )).5" >/dev/null
    ctl wait 6
    ctl command "item replace entity @s hotbar.0 with $4 ${5:-1}" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2
    ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
    ctl wait 4
}
# feed_slot X Y Z ITEM [COUNT]: seed a Display Stand's one mod-container slot directly.
# At 26.4.1 non-full-block items (buttons, saplings, grass, clay) are placed by the
# item's own useOn against a solid stand before the stand's use_item_on hook runs, so
# the click path cannot deliver them; the pin's mod-container command is the route.
feed_slot() { # feed_slot X Y Z ITEM [COUNT]
    ctl command "item replace block $1 $2 $3 container.0 with $4 ${5:-1}" >/dev/null
    ctl wait 4
}
info() { # info X Y Z: this machine's status line, after a fresh reply arrives
    local out line before
    # No earlier reply for this position is not an error: `grep` exits 1 when it finds none, and
    # `pipefail` would make the assignment fatal.
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "(Coal Generator|Crusher|Atomic Reconstructor|Powered Furnace|Canola Press|Coffee Machine|Empowerer|Display Stand|Fermenting Barrel|Oil Generator|Fluid Collector|Fluid Placer|Experience Solidifier|Auto-Breaker|Auto-Placer|Long-Range Breaker|Ranged Collector|Vertical Digger|Automatic Precision Dropper|Farmer|Feeder|Item Interface|Hopping Item Interface|Phantom Itemface|Phantom Liquiface|Phantom Energyface|Phantom Placer|Phantom Breaker|Phantom Redstoneface|Energizer|Enervator|Battery Box|Shock Suppressor|Heat Collector|Leaf Generator|Bio Reactor|Firework Box|Energy Laser Relay|Item Laser Relay|Fluid Laser Relay) at $1,$2,$3:" | head -1 || true)
    say "actuallyadditions info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "(Coal Generator|Crusher|Atomic Reconstructor|Powered Furnace|Canola Press|Coffee Machine|Empowerer|Display Stand|Fermenting Barrel|Oil Generator|Fluid Collector|Fluid Placer|Experience Solidifier|Auto-Breaker|Auto-Placer|Long-Range Breaker|Ranged Collector|Vertical Digger|Automatic Precision Dropper|Farmer|Feeder|Item Interface|Hopping Item Interface|Phantom Itemface|Phantom Liquiface|Phantom Energyface|Phantom Placer|Phantom Breaker|Phantom Redstoneface|Energizer|Enervator|Battery Box|Shock Suppressor|Heat Collector|Leaf Generator|Bio Reactor|Firework Box|Energy Laser Relay|Item Laser Relay|Fluid Laser Relay) at $1,$2,$3:|No Actually Additions machine" | head -1)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-INFO $(jq -c '{chat,action_bar}' <<<"$out")"
}
expect_info() { # expect_info X Y Z SUBSTRING
    local line
    line=$(info "$1" "$2" "$3")
    echo "  info($1,$2,$3): $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected /actuallyadditions info to say '$4', got '$line'" ;;
    esac
}

# The energy in an info line: the number before "/60000" or "/300000".
energy_of() { sed -nE 's/.*(Coal Generator|Crusher|Atomic Reconstructor|Powered Furnace|Canola Press|Coffee Machine|Display Stand|Oil Generator|Lava Factory Controller|Energizer|Enervator|Battery Box|Shock Suppressor|Heat Collector|Leaf Generator|Bio Reactor|Firework Box) at [-0-9]+,[-0-9]+,[-0-9]+: ([0-9]+)\/[0-9]+ (FE|CF).*/\2/p' <<<"$1"; }
heat_counted_of() { sed -nE 's/.*counted ([0-9]+)\/5,.*/\1/p' <<<"$1"; }
heat_timer_of() { sed -nE 's/.*timer ([0-9]+)\/1000,.*/\1/p' <<<"$1"; }
heat_t_of() { sed -nE 's/.*t=([0-9]+).*/\1/p' <<<"$1"; }
leaf_leaves_of() { sed -nE 's/.*leaves ([0-9]+),.*/\1/p' <<<"$1"; }
leaf_cooldown_of() { sed -nE 's/.*cooldown ([0-9]+)\/[0-9]+,.*/\1/p' <<<"$1"; }
# The Bio Reactor's parsed fields: "produce N/t" and the eight-slot list between "slots " and ", t=".
bio_produce_of() { sed -nE 's/.*produce ([0-9]+)\/t,.*/\1/p' <<<"$1"; }
bio_slots_of() { sed -nE 's/.*slots (.*), t=[0-9]+\)$/\1/p' <<<"$1"; }
bio_t_of() { sed -nE 's/.*t=([0-9]+).*/\1/p' <<<"$1"; }
bio_comparator_of() { sed -nE 's/.*comparator ([0-9]+),.*/\1/p' <<<"$1"; }
burning_of() { sed -nE 's/.*burning ([0-9]+)\/([0-9]+).*/\1/p' <<<"$1"; }
burn_max_of() { sed -nE 's/.*burning [0-9]+\/([0-9]+).*/\1/p' <<<"$1"; }
progress_of() { sed -nE 's/.*progress ([0-9]+)\/[0-9]+.*/\1/p' <<<"$1"; }
cycle_of() { sed -nE 's/.*cycle ([0-9]+)\/[0-9]+.*/\1/p' <<<"$1"; }
pulse_of() { sed -nE 's/.*pulse (on|off),.*/\1/p' <<<"$1"; }
facing_of() { sed -nE 's/.*facing ([a-z]+),.*/\1/p' <<<"$1"; }
sight_of() { sed -nE 's/.*sight (.*), t=[0-9]+.*/\1/p' <<<"$1"; }
block_state_of() { ctl block "$1" "$2" "$3" | jq -r '.state // .name // .block // empty'; }
# The parsed power of a redstone wire (0..15) placed in front of a comparator — at this pin a
# comparator's own state only carries `powered`, and it has no block entity for `data get block`.
comparator_power() { # comparator_power X Y Z  (the WIRE in front of the comparator)
    block_state_of "$1" "$2" "$3" | sed -nE 's/.*power=([0-9]+).*/\1/p'
}
# expect_block X Y Z ID: the state at that position is ID (its properties, if any, follow).
expect_block() { # expect_block X Y Z ID
    local got
    got=$(block_state_of "$1" "$2" "$3")
    case "$got" in
        "$4"*) echo "  block($1,$2,$3) = $got" ;;
        *) fail "expected $4 at $1,$2,$3, got '$got'" ;;
    esac
}
# expect_air X Y Z: nothing stands there any more.
expect_air() { # expect_air X Y Z
    local got
    got=$(block_state_of "$1" "$2" "$3")
    case "$got" in
        "minecraft:air"|"minecraft:cave_air"|"") echo "  block($1,$2,$3) = air" ;;
        *) fail "expected air at $1,$2,$3, got '$got'" ;;
    esac
}
# charge X Y Z AMOUNT: fill the machine's buffer through its energy capability, the way a cable
# would (`/actuallyadditions charge`, a harness addition this slice adds: a single-player world has
# no charger). Prints the command's own reply.
charge() { # charge X Y Z AMOUNT
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "charged .* at $1,$2,$3:" | head -1 || true)
    say "actuallyadditions charge $1 $2 $3 $4"
    for _ in $(seq 1 20); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        # A brand-new position has no earlier charge reply, so grep may find nothing on the first
        # poll; under `pipefail` that would kill the leg before the reply arrives (the `info`
        # helper carries the same `|| true`).
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "charged .* at $1,$2,$3:" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-CHARGE $(jq -c '{chat,action_bar}' <<<"$out")"
}
# charge_stands: 5,000 FE is 50 ticks at 100 FE a tick from each of the four stands,
# 8,000 charged gives room to spare (`charge` tops up to the target, never overfills).
charge_stands() {
    local sx sz
    for sx in "$EMPX" "$((EMPX-3))" "$((EMPX+3))"; do
        for sz in "$EMPZ" "$((EMPZ+3))" "$((EMPZ-3))"; do
            if [ "$sx" = "$EMPX" ] && [ "$sz" = "$EMPZ" ]; then
                continue
            fi
            charge "$sx" 100 "$sz" 8000 >/dev/null
        done
    done
}
# take X Y Z: stand beside the block with an empty hand and click it - the stand hands
# its one item to the player (upstream `BlockDisplayStand.useItemOn`'s empty-hand branch).
take() { # take X Y Z
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(( $3 - 2 )).5" >/dev/null
    ctl wait 6
    ctl command "clear @s" >/dev/null
    ctl wait 4
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2
    ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
    ctl wait 4
}
# The Palis Empowerer rig: the first carried empowering row whose SAME modifier
# fills three slots (three prismarine shards), with its own differential (one
# shard swapped for a stick) and its SELFTEST=empower inversion. Defined here so
# the inversion can run FIRST (see the early hook after the arena): the full
# script reaches the Empowerer after ~40 minutes, past the hosted inverted
# leg's 2400 s step budget.
palis_empowerer_phase() {
    EMPZ=-8; EMPX=0
    ctl command "fill -12 99 -15 20 99 0 minecraft:stone" >/dev/null
    ctl command "fill -12 100 -15 20 106 0 minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock $EMPX 100 $EMPZ actuallyadditions:empowerer" >/dev/null
    ctl command "setblock $EMPX 100 $((EMPZ+3)) actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $((EMPX-3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $EMPX 100 $((EMPZ-3)) actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $((EMPX+3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
    ctl wait 8
    feed $EMPX 100 $EMPZ actuallyadditions:palis_crystal 1
    feed $EMPX 100 $((EMPZ+3)) minecraft:cyan_dye 1
    feed $((EMPX-3)) 100 $EMPZ minecraft:prismarine_shard 1
    feed $EMPX 100 $((EMPZ-3)) minecraft:prismarine_shard 1
    feed $((EMPX+3)) 100 $EMPZ minecraft:prismarine_shard 1
    EMP_PALIS=$(info $EMPX 100 $EMPZ)
    echo "  palis empowerer loaded: $EMP_PALIS"
    case "$EMP_PALIS" in
        *"actuallyadditions:palis_crystal x1"*) ;;
        *) fail "the empowerer did not take the palis base item: $EMP_PALIS" ;;
    esac
    case "$EMP_PALIS" in
        *"stands [minecraft:cyan_dye, minecraft:prismarine_shard, minecraft:prismarine_shard, minecraft:prismarine_shard]"*) ;;
        *) fail "the four stands do not read the palis modifiers: $EMP_PALIS" ;;
    esac
    case "$EMP_PALIS" in
        *"progress 0/"*) ;;
        *) fail "the palis recipe advanced before the differential (a stand kept FE): $EMP_PALIS" ;;
    esac
    # The differential proves the *triply repeated* modifier: one prismarine shard
    # becomes a stick, so only two stands hold the item three modifier slots need.
    # The matcher claims one slot per stand, so the third shard slot stays
    # unclaimed and no row matches: the timer stays 0, no output appears, the
    # remaining modifiers stay, no FE is spent.
    take $((EMPX+3)) 100 $EMPZ
    feed $((EMPX+3)) 100 $EMPZ minecraft:stick 1
    charge_stands
    ctl wait 100 >/dev/null
    EMP_PALIS_WRONG=$(info $EMPX 100 $EMPZ)
    echo "  palis empowerer with one shard swapped: $EMP_PALIS_WRONG"
    case "$EMP_PALIS_WRONG" in
        *"stands [minecraft:cyan_dye, minecraft:prismarine_shard, minecraft:prismarine_shard, minecraft:stick]"*) ;;
        *) fail "the swapped ring item did not sit on its stand (or a modifier was lost): $EMP_PALIS_WRONG" ;;
    esac
    case "$EMP_PALIS_WRONG" in
        *"progress 0/"*) ;;
        *) fail "a ring with two shards still advanced the palis timer: $EMP_PALIS_WRONG" ;;
    esac
    case "$EMP_PALIS_WRONG" in
        *": actuallyadditions:empowered_palis_crystal x1"*) fail "a ring with two shards still made the palis output: $EMP_PALIS_WRONG" ;;
        *) ;;
    esac
    # Put the shard back; the stands keep the FE the failed match did not spend.
    take $((EMPX+3)) 100 $EMPZ
    feed $((EMPX+3)) 100 $EMPZ minecraft:prismarine_shard 1
    charge_stands
    ctl wait 100 >/dev/null
    ctl wait 100 >/dev/null
    EMP_PALIS_DONE=$(info $EMPX 100 $EMPZ)
    echo "  palis empowerer finished: $EMP_PALIS_DONE"
    if [ "$SELFTEST" = empower ]; then
        case "$EMP_PALIS_DONE" in
            *": actuallyadditions:empowered_palis_crystal x1"*) fail "SELFTEST empower: the machine empowered its palis base (the real assertion); the flipped assertion 'the base stays a plain crystal' fails, so the real one can fail (selftest: must fail)" ;;
        esac
        fail "SELFTEST empower: the flipped assertion passed (no output), so it proves nothing"
    fi
    case "$EMP_PALIS_DONE" in
        *"actuallyadditions:empowered_palis_crystal x1"*) ;;
        *) fail "a powered, loaded empowerer should produce one empowered palis crystal: $EMP_PALIS_DONE" ;;
    esac
    case "$EMP_PALIS_DONE" in
        *"stands [empty, empty, empty, empty]"*) ;;
        *) fail "the finished palis recipe did not consume one modifier from each stand: $EMP_PALIS_DONE" ;;
    esac
    echo "  one empowered palis crystal was crafted from a palis crystal and four modifiers (three of them the same prismarine shard); every stand was drained and lost its item"
    ctl command "clear @s" >/dev/null
    ctl give actuallyadditions:empowered_palis_crystal 1 >/dev/null
    ctl wait 4
    PALIS_HELD=$(ctl inventory | jq -r '.held.item // empty')
    echo "  the empowered palis crystal item: $PALIS_HELD"
    [ "$PALIS_HELD" = "actuallyadditions:empowered_palis_crystal" ] || fail "the empowered palis crystal item did not read back: $PALIS_HELD"
}
# The Emeradic Empowerer rig: the first carried row whose modifiers mix plain
# items and tags (lime dye tag, short grass, saplings tag, slimeballs tag), with
# its own differential (the slime ball swapped for a stick) and its
# SELFTEST=empower inversion. Defined here so the inversion can run FIRST: the
# full script reaches the Empowerer after ~40 minutes, past the hosted inverted
# leg's 2400 s step budget.
emeradic_empowerer_phase() {
    EMPZ=-8; EMPX=0
    ctl command "fill -12 99 -15 20 99 0 minecraft:stone" >/dev/null
    ctl command "fill -12 100 -15 20 106 0 minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock $EMPX 100 $EMPZ actuallyadditions:empowerer" >/dev/null
    ctl command "setblock $EMPX 100 $((EMPZ+3)) actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $((EMPX-3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $EMPX 100 $((EMPZ-3)) actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $((EMPX+3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
    ctl wait 8
    feed $EMPX 100 $EMPZ actuallyadditions:emeradic_crystal 1
    feed $EMPX 100 $((EMPZ+3)) minecraft:lime_dye 1
    feed_slot $((EMPX-3)) 100 $EMPZ minecraft:short_grass 1
    feed_slot $EMPX 100 $((EMPZ-3)) minecraft:oak_sapling 1
    feed $((EMPX+3)) 100 $EMPZ minecraft:slime_ball 1
    EMP_EMERADIC=$(info $EMPX 100 $EMPZ)
    echo "  emeradic empowerer loaded: $EMP_EMERADIC"
    case "$EMP_EMERADIC" in
        *"actuallyadditions:emeradic_crystal x1"*) ;;
        *) fail "the empowerer did not take the emeradic base item: $EMP_EMERADIC" ;;
    esac
    case "$EMP_EMERADIC" in
        *"stands [minecraft:lime_dye, minecraft:short_grass, minecraft:oak_sapling, minecraft:slime_ball]"*) ;;
        *) fail "the four stands do not read the emeradic modifiers: $EMP_EMERADIC" ;;
    esac
    case "$EMP_EMERADIC" in
        *"progress 0/"*) ;;
        *) fail "the emeradic recipe advanced before the differential (a stand kept FE): $EMP_EMERADIC" ;;
    esac
    # The differential proves the slimeballs tag slot: the slime ball becomes a
    # stick, so one stand holds an item no modifier accepts. The matcher claims
    # one slot per stand, the slimeballs slot stays unclaimed and no row matches:
    # the timer stays 0, no output appears, the remaining modifiers stay, no FE
    # is spent.
    take $((EMPX+3)) 100 $EMPZ
    feed $((EMPX+3)) 100 $EMPZ minecraft:stick 1
    charge_stands
    ctl wait 100 >/dev/null
    EMP_EMERADIC_WRONG=$(info $EMPX 100 $EMPZ)
    echo "  emeradic empowerer with the slime ball swapped: $EMP_EMERADIC_WRONG"
    case "$EMP_EMERADIC_WRONG" in
        *"stands [minecraft:lime_dye, minecraft:short_grass, minecraft:oak_sapling, minecraft:stick]"*) ;;
        *) fail "the swapped ring item did not sit on its stand (or a modifier was lost): $EMP_EMERADIC_WRONG" ;;
    esac
    case "$EMP_EMERADIC_WRONG" in
        *"progress 0/"*) ;;
        *) fail "a ring with a stick still advanced the emeradic timer: $EMP_EMERADIC_WRONG" ;;
    esac
    case "$EMP_EMERADIC_WRONG" in
        *": actuallyadditions:empowered_emeradic_crystal x1"*) fail "a ring with a stick still made the emeradic output: $EMP_EMERADIC_WRONG" ;;
        *) ;;
    esac
    # Put the slime ball back; the stands keep the FE the failed match did not spend.
    take $((EMPX+3)) 100 $EMPZ
    feed $((EMPX+3)) 100 $EMPZ minecraft:slime_ball 1
    charge_stands
    ctl wait 100 >/dev/null
    ctl wait 100 >/dev/null
    EMP_EMERADIC_DONE=$(info $EMPX 100 $EMPZ)
    echo "  emeradic empowerer finished: $EMP_EMERADIC_DONE"
    if [ "$SELFTEST" = empower ]; then
        case "$EMP_EMERADIC_DONE" in
            *": actuallyadditions:empowered_emeradic_crystal x1"*) fail "SELFTEST empower: the machine empowered its emeradic base (the real assertion); the flipped assertion 'the base stays a plain crystal' fails, so the real one can fail (selftest: must fail)" ;;
        esac
        fail "SELFTEST empower: the flipped assertion passed (no output), so it proves nothing"
    fi
    case "$EMP_EMERADIC_DONE" in
        *"actuallyadditions:empowered_emeradic_crystal x1"*) ;;
        *) fail "a powered, loaded empowerer should produce one empowered emeradic crystal: $EMP_EMERADIC_DONE" ;;
    esac
    case "$EMP_EMERADIC_DONE" in
        *"stands [empty, empty, empty, empty]"*) ;;
        *) fail "the finished emeradic recipe did not consume one modifier from each stand: $EMP_EMERADIC_DONE" ;;
    esac
    echo "  one empowered emeradic crystal was crafted from an emeradic crystal and four modifiers (a lime dye, short grass, a sapling and a slime ball, two of them tags); every stand was drained and lost its item"
    ctl command "clear @s" >/dev/null
    ctl give actuallyadditions:empowered_emeradic_crystal 1 >/dev/null
    ctl wait 4
    EMERADIC_HELD=$(ctl inventory | jq -r '.held.item // empty')
    echo "  the empowered emeradic crystal item: $EMERADIC_HELD"
    [ "$EMERADIC_HELD" = "actuallyadditions:empowered_emeradic_crystal" ] || fail "the empowered emeradic crystal item did not read back: $EMERADIC_HELD"
}
# The Void Empowerer rig (slice 53, the ring's last row): the first carried row
# that names two vanilla tags (`minecraft:coals`, and `minecraft:saplings` came
# before), with its own differential (the flint swapped for a stick) and its
# SELFTEST=empower inversion. Defined here so the inversion can run FIRST: the
# full script reaches the Empowerer after ~40 minutes, past the hosted inverted
# leg's 2400 s step budget.
void_empowerer_phase() {
    EMPZ=-8; EMPX=0
    ctl command "fill -12 99 -15 20 99 0 minecraft:stone" >/dev/null
    ctl command "fill -12 100 -15 20 106 0 minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock $EMPX 100 $EMPZ actuallyadditions:empowerer" >/dev/null
    ctl command "setblock $EMPX 100 $((EMPZ+3)) actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $((EMPX-3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $EMPX 100 $((EMPZ-3)) actuallyadditions:display_stand" >/dev/null
    ctl command "setblock $((EMPX+3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
    ctl wait 8
    feed $EMPX 100 $EMPZ actuallyadditions:void_crystal 1
    feed $EMPX 100 $((EMPZ+3)) minecraft:black_dye 1
    feed $((EMPX-3)) 100 $EMPZ minecraft:coal 1
    feed $EMPX 100 $((EMPZ-3)) minecraft:flint 1
    feed $((EMPX+3)) 100 $EMPZ minecraft:stone 1
    EMP_VOID=$(info $EMPX 100 $EMPZ)
    echo "  void empowerer loaded: $EMP_VOID"
    case "$EMP_VOID" in
        *"actuallyadditions:void_crystal x1"*) ;;
        *) fail "the empowerer did not take the void base item: $EMP_VOID" ;;
    esac
    case "$EMP_VOID" in
        *"stands [minecraft:black_dye, minecraft:coal, minecraft:flint, minecraft:stone]"*) ;;
        *) fail "the four stands do not read the void modifiers: $EMP_VOID" ;;
    esac
    case "$EMP_VOID" in
        *"progress 0/"*) ;;
        *) fail "the void recipe advanced before the differential (a stand kept FE): $EMP_VOID" ;;
    esac
    # The differential proves the flint slot: flint becomes a stick, an item no
    # modifier accepts. The matcher claims one slot per stand, the flint slot
    # stays unclaimed and no row matches: the timer stays 0, no output appears,
    # the remaining modifiers stay, no FE is spent.
    take $EMPX 100 $((EMPZ-3))
    feed $EMPX 100 $((EMPZ-3)) minecraft:stick 1
    charge_stands
    ctl wait 100 >/dev/null
    EMP_VOID_WRONG=$(info $EMPX 100 $EMPZ)
    echo "  void empowerer with the flint swapped: $EMP_VOID_WRONG"
    case "$EMP_VOID_WRONG" in
        *"stands [minecraft:black_dye, minecraft:coal, minecraft:stick, minecraft:stone]"*) ;;
        *) fail "the swapped ring item did not sit on its stand (or a modifier was lost): $EMP_VOID_WRONG" ;;
    esac
    case "$EMP_VOID_WRONG" in
        *"progress 0/"*) ;;
        *) fail "a ring with a stick still advanced the void timer: $EMP_VOID_WRONG" ;;
    esac
    case "$EMP_VOID_WRONG" in
        *": actuallyadditions:empowered_void_crystal x1"*) fail "a ring with a stick still made the void output: $EMP_VOID_WRONG" ;;
        *) ;;
    esac
    # Put the flint back; the stands keep the FE the failed match did not spend.
    take $EMPX 100 $((EMPZ-3))
    feed $EMPX 100 $((EMPZ-3)) minecraft:flint 1
    charge_stands
    ctl wait 100 >/dev/null
    ctl wait 100 >/dev/null
    EMP_VOID_DONE=$(info $EMPX 100 $EMPZ)
    echo "  void empowerer finished: $EMP_VOID_DONE"
    if [ "$SELFTEST" = empower ]; then
        case "$EMP_VOID_DONE" in
            *": actuallyadditions:empowered_void_crystal x1"*) fail "SELFTEST empower: the machine empowered its void base (the real assertion); the flipped assertion 'the base stays a plain crystal' fails, so the real one can fail (selftest: must fail)" ;;
        esac
        fail "SELFTEST empower: the flipped assertion passed (no output), so it proves nothing"
    fi
    case "$EMP_VOID_DONE" in
        *"actuallyadditions:empowered_void_crystal x1"*) ;;
        *) fail "a powered, loaded empowerer should produce one empowered void crystal: $EMP_VOID_DONE" ;;
    esac
    case "$EMP_VOID_DONE" in
        *"stands [empty, empty, empty, empty]"*) ;;
        *) fail "the finished void recipe did not consume one modifier from each stand: $EMP_VOID_DONE" ;;
    esac
    echo "  one empowered void crystal was crafted from a void crystal and four modifiers (a black dye, a coal, a flint and a stone, two of them vanilla tags); every stand was drained and lost its item"
    ctl command "clear @s" >/dev/null
    ctl give actuallyadditions:empowered_void_crystal 1 >/dev/null
    ctl wait 4
    VOID_HELD=$(ctl inventory | jq -r '.held.item // empty')
    echo "  the empowered void crystal item: $VOID_HELD"
    [ "$VOID_HELD" = "actuallyadditions:empowered_void_crystal" ] || fail "the empowered void crystal item did not read back: $VOID_HELD"
}
# fill X Y Z FLUID AMOUNT: seed a block's fluid tank through its real `horizon:fluids`
# capability (the route a water bucket or a neighbour uses), not a bespoke NBT write. Its reply
# names the machine and its new status line, so a stale reply can never pass.
fill() { # fill X Y Z FLUID AMOUNT
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "filled .* at $1,$2,$3:" | head -1 || true)
    say "actuallyadditions fill $1 $2 $3 $4 $5"
    for _ in $(seq 1 20); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "filled .* at $1,$2,$3:" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-FILL $(jq -c '{chat,action_bar}' <<<"$out")"
}
# take_slot X Y Z SLOT: move a machine's whole stack into the player's inventory through
# `/actuallyadditions take` (the GUI's output slot, which blocked(no-single-player-mod-screen)
# keeps closed), waiting for a fresh reply naming that machine and slot. The reply names the
# stack and, for a coffee cup, the effects it carries: "took <id> xN (effects ...) from ...".
take_slot() { # take_slot X Y Z SLOT
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "^took .* at $1,$2,$3 slot $4 " | head -1 || true)
    say "actuallyadditions take $1 $2 $3 $4"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "^took .* at $1,$2,$3 slot $4 |^slot $4 at $1,$2,$3 is empty|could not take slot $4 at $1,$2,$3" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-TAKE $(jq -c '{chat,action_bar}' <<<"$out")"
}
# The Coffee Machine's water, parsed from its own `info` line: "fluid xNNmB" or "empty".
coffee_water_of() {
    sed -nE 's/.* water ([a-z0-9_:.]+) x([0-9]+)mB.*/\1 x\2/p; s/.* water empty.*/empty/p' <<<"$1"
}
# The Fermenting Barrel's tanks, parsed from its own `info` line: "fluid xNNmB" or "empty".
barrel_in_of() {
    sed -nE 's/.* input ([a-z0-9_:.]+) x([0-9]+)mB.*/\1 x\2/p; s/.* input empty.*/empty/p' <<<"$1"
}
barrel_out_of() {
    sed -nE 's/.* output ([a-z0-9_:.]+) x([0-9]+)mB.*/\1 x\2/p; s/.* output empty.*/empty/p' <<<"$1"
}
# The Oil Generator's tank and rate, parsed from its own `info` line.
oil_tank_of() {
    sed -nE 's/.* tank ([a-z0-9_:.]+) x([0-9]+)mB.*/\1 x\2/p; s/.* tank empty.*/empty/p' <<<"$1"
}
oil_produce_of() { sed -nE 's/.*produce ([0-9]+) FE\/t.*/\1/p' <<<"$1"; }
# The Fluid Collector/Placer tank, parsed from its own `info` line: "fluid xNNNmB/8000mB" or "empty".
fluid_tank_of() {
    sed -nE 's/.* tank ([a-z0-9_:.]+) x([0-9]+)mB.*/\1 x\2/p; s/.* tank empty.*/empty/p' <<<"$1"
}
# The Lava Factory's work counter and shape, parsed from its own `info` line.
lava_work_of() { sed -nE 's/.*work ([0-9]+)\/200.*/\1/p' <<<"$1"; }
lava_shape_of() { sed -nE 's/.*shape ([A-Za-z]+).*/\1/p' <<<"$1"; }
# The newest Lava Factory info line inside an `info` reply — which, when the poll budget runs
# out under load, is a NO-INFO blob whose chat array holds several replies newest-first. The
# line-scoped parsers above must only ever see that one line (greedy matches over the whole
# blob pick up stale replies — measured on the first 0.2.26 runs).
lava_line_of() { # lava_line_of X Z INPUT: the newest info line for the controller at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Lava Factory Controller at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Lava Factory Controller at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
lava_t_of() { sed -nE 's/.*t=([0-9]+).*/\1/p' <<<"$1"; }
# The XP Solidifier's parsed fields: "banked N (comparator C, points P, out X, in Y, powered on|off, t=T)".
xp_banked_of() { sed -nE 's/.*banked ([0-9]+) \(.*/\1/p' <<<"$1"; }
xp_comparator_of() { sed -nE 's/.*comparator ([0-9]+),.*/\1/p' <<<"$1"; }
xp_points_of() { sed -nE 's/.*points ([0-9]+),.*/\1/p' <<<"$1"; }
xp_out_of() { sed -nE 's/.*out ([^,]*), in .*/\1/p' <<<"$1"; }
xp_in_of() { sed -nE 's/.*in ([^,]*), powered.*/\1/p' <<<"$1"; }
xp_powered_of() { sed -nE 's/.*powered (on|off),.*/\1/p' <<<"$1"; }
# The newest Experience Solidifier info line, exactly as lava_line_of scopes its machine's.
xp_line_of() { # xp_line_of X Z INPUT: the newest info line for the solidifier at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Experience Solidifier at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Experience Solidifier at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
xp_info() { xp_line_of "$1" "$3" "$(info "$1" "$2" "$3")"; }
# The Auto-Breaker/Auto-Placer's parsed fields: "inv X (comparator C, cycle N/15, mode M, powered on|off, t=T)".
bp_inv_of() { sed -nE 's/.*: inv (.*) \(comparator .*/\1/p' <<<"$1"; }
bp_comparator_of() { sed -nE 's/.*comparator ([0-9]+),.*/\1/p' <<<"$1"; }
bp_mode_of() { sed -nE 's/.*mode ([A-Za-z]+),.*/\1/p' <<<"$1"; }
bp_powered_of() { sed -nE 's/.*powered (on|off),.*/\1/p' <<<"$1"; }
bp_line_of() { # bp_line_of X Z INPUT: the newest info line for the breaker/placer at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Auto-(Breaker|Placer) at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Auto-(Breaker|Placer) at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
bp_info() { bp_line_of "$1" "$3" "$(info "$1" "$2" "$3")"; }
# The Long-Range Breaker's parsed fields: the same inv/comparator/mode spellings as the
# breaker's line, plus its buffer ("energy E/10000 FE").
lb_energy_of() { sed -nE 's/.*energy ([0-9]+)\/10000 FE.*/\1/p' <<<"$1"; }
lb_line_of() { # lb_line_of X Z INPUT: the newest info line for the long-range breaker at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Long-Range Breaker at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Long-Range Breaker at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
lb_info() { lb_line_of "$1" "$3" "$(info "$1" "$2" "$3")"; }
# The Ranged Collector's parsed fields: the breaker's inv/comparator/mode/powered spellings
# (bp_* above), plus its filter ("filter whitelist <ids|none>, t=T").
rc_filter_of() { sed -nE 's/.*filter ((whitelist|blacklist) [^,]*), t=.*/\1/p' <<<"$1"; }
rc_line_of() { # rc_line_of X Z INPUT: the newest info line for the collector at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Ranged Collector at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Ranged Collector at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
rc_info() { rc_line_of "$1" "$3" "$(info "$1" "$2" "$3")"; }
# filter_cmd X Y Z ITEM: whitelist one item on the collector at X,Y,Z through the harness
# command (the filter screen's stand-in), waiting for a fresh reply.
filter_cmd() { # filter_cmd X Y Z ITEM
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "filter .* at $1,$2,$3:" | head -1 || true)
    say "actuallyadditions filter $1 $2 $3 $4"
    for _ in $(seq 1 20); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "filter .* at $1,$2,$3:" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-FILTER $(jq -c '{chat,action_bar}' <<<"$out")"
}
# The Vertical Digger's parsed fields: the same inv/comparator/powered spellings as the
# breaker's line, plus its walk cursor ("check X,Y,Z"), its ore-only mode ("ores on|off")
# and its buffer ("energy E/200000 FE").
vd_energy_of() { sed -nE 's/.*energy ([0-9]+)\/200000 FE.*/\1/p' <<<"$1"; }
vd_check_of() { sed -nE 's/.*check ([^,]*,[^,]*,[^,]*),.*/\1/p' <<<"$1"; }
vd_ores_of() { sed -nE 's/.* ores (on|off),.*/\1/p' <<<"$1"; }
vd_line_of() { # vd_line_of X Z INPUT: the newest info line for the digger at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Vertical Digger at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Vertical Digger at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
vd_info() { vd_line_of "$1" "$3" "$(info "$1" "$2" "$3")"; }
# The Automatic Precision Dropper's parsed fields: the breaker's inv/comparator/mode/powered
# spellings (bp_* above) over its own line.
dr_line_of() { # dr_line_of X Z INPUT: the newest info line for the dropper at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Automatic Precision Dropper at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Automatic Precision Dropper at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
dr_info() { dr_line_of "$1" "$3" "$(info "$1" "$2" "$3")"; }
# The Farmer's parsed fields: the breaker's inv/comparator/powered spellings, plus its area
# ("area NxN"), walk cursor ("check X,Z") and buffer ("energy E/100000 FE"); fm_seed_of is
# the seed-side count at slot 0 (or empty when no wheat seeds stand there).
fm_energy_of() { sed -nE 's/.*energy ([0-9]+)\/100000 FE.*/\1/p' <<<"$1"; }
fm_area_of() { sed -nE 's/.*area ([0-9]+)x[0-9]+,.*/\1/p' <<<"$1"; }
fm_seed_of() { sed -nE 's/.*minecraft:wheat_seeds x([0-9]+)@0.*/\1/p' <<<"$1"; }
fm_line_of() { # fm_line_of X Z INPUT: the newest info line for the farmer at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Farmer at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Farmer at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
fm_info() { fm_line_of "$1" "$2" "$(info "$1" 100 "$2")"; }
# The Feeder's parsed fields: the breaker's inv/comparator spellings, plus its animal
# count ("animals N") and scan timer ("timer N"); fd_love reads one cow's InLove
# from its whole-entity data (empty when the save omits a zero), fd_health_at the
# parsed health of the cow standing at a cell.
fd_wheat_of() { sed -nE 's/.*minecraft:wheat x([0-9]+)@0.*/\1/p' <<<"$1"; }
fd_animals_of() { sed -nE 's/.*animals ([0-9]+),.*/\1/p' <<<"$1"; }
fd_line_of() { # fd_line_of X Z INPUT: the newest info line for the feeder at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^Feeder at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "Feeder at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
fd_info() { fd_line_of "$1" "$2" "$(info "$1" 100 "$2")"; }
# fd_love X Z: the InLove of the cow standing at cell X,Z, read whole-entity after
# teleporting onto its cell (this pin's name= and x/y/z/distance selectors match no
# entity — measured in the probe — while sort=nearest does). Empty when unparsable.
fd_love() {
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $2.5" >/dev/null
    ctl wait 3 >/dev/null
    ctl command "data get entity @e[type=minecraft:cow,limit=1,sort=nearest,distance=..3]" 2>&1 | grep -oE 'InLove: -?[0-9]+' | grep -oE -- '-?[0-9]+' | head -1 || true
}
fd_health_at() { ctl entities 40 cow | jq -r --argjson x "$1" --argjson z "$2" '[.entities[] | select(.pos[0] >= ($x - 0.6) and .pos[0] <= ($x + 0.6) and .pos[2] >= ($z - 0.6) and .pos[2] <= ($z + 0.6))] | first | (.health // empty) | if . == 4 then "4" else . end'; }
# The Item Interface pair's parsed fields (slice 33): the pass-through slot as
# `minecraft:coal xN@0` or `inv empty`, the bound neighbour ("bound X,Y,Z" or "unbound"),
# and a vanilla chest's coal total read through its own container.
ii_coal_of() { sed -nE 's/.*minecraft:coal x([0-9]+)@0.*/\1/p' <<<"$1"; }
ii_inv_empty() { case "$1" in *"inv empty"*) echo yes ;; *) echo no ;; esac; }
ii_unbound() { case "$1" in *"unbound,"*) echo yes ;; *) echo no ;; esac; }
ii_bound_of() { sed -nE 's/.*\(bound ([-0-9]+),([-0-9]+),([-0-9]+),.*/\1,\2,\3/p' <<<"$1"; }
ii_chest_coal() { ctl container "$1" 100 "$2" | jq -r '[.slots[]? | select((.item // .id) == "minecraft:coal") | (.count // 0)] | add // 0'; }
ii_line_of() { # ii_line_of X Z INPUT KIND: the newest info line for the interface at X,100,Z
    local line input=${3#NO-INFO }
    line=$(jq -r '.chat[]?' <<<"$input" 2>/dev/null | grep -E "^$4 at $1,100,$2:" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(printf '%s\n' "$input" | grep -oE "$4 at $1,100,$2: [^\"]*" | head -1 || true)
    fi
    printf '%s' "$line"
}
ii_info() { ii_line_of "$1" "$2" "$(info "$1" 100 "$2")" "$3"; }
# The Player Interface's parsed fields (slice 34): the player's coal total through
# `ctl inventory` counts, and a hopper's coal total through its own container.
pi_coal_total() { ctl inventory | jq -r '.counts["minecraft:coal"] // 0'; }
pi_hopper_coal() { ctl container "$1" 101 "$2" | jq -r '[.slots[]? | select((.item // .id) == "minecraft:coal") | (.count // 0)] | add // 0'; }
pi_bound() { case "$1" in *"(bound "*) echo yes ;; *) echo no ;; esac; }
pi_away() { case "$1" in *"away,"*) echo yes ;; *) echo no ;; esac; }
# The Phantom Itemface's parsed fields (slice 35): a hopper's coal total at X Y Z, the
# bound target in the line, and the out-of-range token.
pf_hopper_coal() { ctl container "$1" "$2" "$3" | jq -r '[.slots[]? | select((.item // .id) == "minecraft:coal") | (.count // 0)] | add // 0'; }
pf_bound_of() { sed -nE 's/.*\(bound ([-0-9]+,[-0-9]+,[-0-9]+).*/\1/p' <<<"$1"; }
pf_out_of_range() { case "$1" in *"out-of-range"*) echo yes ;; *) echo no ;; esac; }
# pw_inv_of: the phantom placer/breaker's inv field (its line puts bound/range before comparator, so bp_inv_of does not fit).
pw_inv_of() { sed -nE 's/.*: inv (.*) \((bound|unbound).*/\1/p' <<<"$1"; }
# pf_store_connector X Y Z: put a fresh Phantom Connector in hand and sneak-click the
# block, storing that block's position on the stack. The store rides the mod's
# right_click_block pre-hook (measured: a chest consumes the click before the item
# phase at this pin, so ItemPart::use_on alone can never store a chest); the sneak
# no-face-arg interact is the route the probe proved reaches both hooks.
pf_store_connector() {
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(centre "$(( $3 - 2 ))")" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "item replace entity @s hotbar.0 with actuallyadditions:phantom_connector 1" >/dev/null
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 3 >/dev/null
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2 >/dev/null
    ctl interact "$1" "$2" "$3" --sneak >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
}
# pf_pass_connector X Y Z: sneak-click the face with the connector still in hand,
# passing the stored target to it (no fresh replace: that would wipe the storage).
pf_pass_connector() {
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(centre "$(( $3 - 2 ))")" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2 >/dev/null
    ctl interact "$1" "$2" "$3" --sneak >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
}
# dp_at ITEM FX FZ: total count of ITEM item entities inside the faced cell FX,FZ, summed
# over every entity there (dropped singles may merge into one stack).
dp_at() { ctl entities 40 item | jq --arg i "$1" --argjson fx "$2" --argjson fz "$3" '[.entities[] | select(.item.item == $i) | select(.pos[0] >= $fx and .pos[0] < ($fx + 1) and .pos[2] >= $fz and .pos[2] < ($fz + 1)) | (.item.count // 1)] | add // 0'; }
# ores_cmd X Y Z: flip the digger's ore-only mode through the harness command (the GUI
# button's stand-in), waiting for a fresh reply.
ores_cmd() { # ores_cmd X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "ores .* at $1,$2,$3:" | head -1 || true)
    say "actuallyadditions ores $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "ores .* at $1,$2,$3:" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-ORES $(jq -c '{chat,action_bar}' <<<"$out")"
}
# rc_items ITEM CX CZ: item entities of ITEM inside the ±6 box centred at CX,100,CZ (the
# collector's own box), counted from the player's entity list.
rc_items() { ctl entities 40 item | jq --arg i "$1" --argjson cx "$2" --argjson cz "$3" '[.entities[] | select(.item.item == $i) | select(.pos[0] >= ($cx - 6) and .pos[0] <= ($cx + 6) and .pos[2] >= ($cz - 6) and .pos[2] <= ($cz + 6))] | length'; }
# rc_items_at ITEM X Z: item entities of ITEM within 1 block of X,Z (a spot outside every box).
rc_items_at() { ctl entities 40 item | jq --arg i "$1" --argjson cx "$2" --argjson cz "$3" '[.entities[] | select(.item.item == $i) | select((.pos[0] - $cx | fabs) <= 1 and (.pos[2] - $cz | fabs) <= 1)] | length'; }
# Experience orbs near the player (`ctl entities` type filter; the leg keeps the player
# outside orb attraction range of every orb it summons).
orbs_present() { ctl entities 40 minecraft:experience_orb | jq '[.entities[] | select(.type == "minecraft:experience_orb")] | length'; }
# autosplit X Y Z: flip the Double Crusher's auto-split button through the harness command,
# waiting for a fresh reply (the position's `info` line changes, so a stale line cannot pass).
autosplit() { # autosplit X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "auto-split on the Double Crusher at $1,$2,$3:" | head -1 || true)
    say "actuallyadditions autosplit $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "auto-split on the Double Crusher at $1,$2,$3:" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-AUTOSPLIT $(jq -c '{chat,action_bar}' <<<"$out")"
}
# The Powered Furnace's own auto-split button: the harness command is shared with the Double
# Crusher, but this machine's reply names it, so a stale Double Crusher reply cannot pass.
furnace_autosplit() {
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "auto-split on the Powered Furnace at $1,$2,$3:" | head -1 || true)
    say "actuallyadditions autosplit $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "auto-split on the Powered Furnace at $1,$2,$3:" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-AUTOSPLIT $(jq -c '{chat,action_bar}' <<<"$out")"
}
# The two timers of a Double Crusher info line.
timer_one_of() { sed -nE 's/.*first ([0-9]+)\/[0-9]+.*/\1/p' <<<"$1"; }
timer_two_of() { sed -nE 's/.*second ([0-9]+)\/[0-9]+.*/\1/p' <<<"$1"; }
# ground ITEM: how many of ITEM lie as item entities near the player (the beam's drops).
ground() { ctl entities 12 item | jq --arg i "$1" '[.entities[] | select(.item.item == $i) | (.item.count // 1)] | add // 0'; }
# The Energizer / Enervator rig (slice 67) on its own row. Every leg reads the parsed `info`
# line; the battery's own FE is the item capability's number the line names, and after a take
# it is read again from `ctl inventory`'s components.
CHGZ=-192
chg_energy_of() { sed -nE 's/.*(Energizer|Enervator) at [-0-9]+,[-0-9]+,[-0-9]+: ([0-9]+)\/[0-9]+ FE.*/\2/p' <<<"$1"; }
chg_slot0_of() { sed -nE 's/.*slot0 (.*), slot1 .*/\1/p' <<<"$1"; }
chg_slot1_of() { sed -nE 's/.*slot1 (.*), t=[0-9]+.*/\1/p' <<<"$1"; }
chg_battery_of() { sed -nE 's/.*single_battery x[0-9]+ ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
# feed_held X Y Z: right-click the machine with whatever the selected hotbar slot holds.
feed_held() {
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(( $3 - 2 )).5" >/dev/null
    ctl wait 6
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2
    ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
    ctl wait 4
}
# The battery at player inventory slot S, as inventory JSON.
inv_slot() { jq -c --argjson s "$1" '(if $s < 9 then .hotbar[$s] else .main[$s-9] end) // empty' <<<"$2"; }
energizer_phase() { # [ROW]: the rig's z row (default CHGZ; the early SELFTEST run uses a free arena row)
    local row=${1:-$CHGZ}
    local line buffer battery x slot reply inv
    ctl command "fill -8 99 $((row-4)) 40 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 40 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock 0 100 $row actuallyadditions:energizer" >/dev/null
    ctl command "setblock 8 100 $row actuallyadditions:enervator" >/dev/null
    ctl command "setblock 9 100 $row actuallyadditions:crusher" >/dev/null
    ctl command "setblock 16 100 $row actuallyadditions:energizer" >/dev/null
    ctl command "setblock 15 100 $row actuallyadditions:coal_generator" >/dev/null
    ctl wait 8
    expect_block 0 100 $row actuallyadditions:energizer
    expect_block 8 100 $row actuallyadditions:enervator
    expect_block 9 100 $row actuallyadditions:crusher
    expect_block 16 100 $row actuallyadditions:energizer

    # The inert differential: a stick has no item energy capability, so a charged buffer
    # stays charged and nothing reaches the output slot.
    charge 0 100 $row 4000
    feed 0 100 $row minecraft:stick 1
    ctl wait 20
    line=$(info 0 100 $row)
    echo "  stick energizer: $line"
    [ "$(chg_energy_of "$line")" = 4000 ] || fail "a stick drained the Energizer's buffer: $line"
    [ "$(chg_slot1_of "$line")" = empty ] || fail "a stick was handed to the Energizer's output: $line"
    take_slot 0 100 $row 0 >/dev/null

    # The battery charges from the buffer, and the whole 4,000 moves.
    charge 0 100 $row 4000
    feed 0 100 $row actuallyadditions:single_battery 1
    ctl wait 20
    line=$(info 0 100 $row)
    echo "  charged energizer: $line"
    buffer=$(chg_energy_of "$line")
    battery=$(chg_battery_of "$line")
    if [ "$SELFTEST" = energizer ]; then
        [ "$battery" = 0 ] || fail "SELFTEST energizer: the battery was charged (the real assertion); the flipped assertion 'it stays empty' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST energizer: the flipped assertion passed (the battery stayed empty), so it proves nothing"
    fi
    [ "$buffer" = 0 ] || fail "the Energizer kept its buffer after charging the battery: $line"
    [ "$battery" = 4000 ] || fail "the battery did not take the Energizer's 4,000 FE: $line"

    # The taken battery's own component is the charge (the brief's ctl inventory read).
    ctl command "clear @s" >/dev/null
    ctl wait 2
    reply=$(take_slot 0 100 $row 0)
    echo "  $reply"
    slot=$(sed -nE 's/.*into player slot ([0-9]+).*/\1/p' <<<"$reply")
    ctl select $((slot + 1)) >/dev/null
    ctl wait 4
    inv=$(ctl inventory)
    echo "  taken battery: $(inv_slot "$slot" "$inv")"
    case "$(jq -r --argjson s "$slot" '(if $s < 9 then .hotbar[$s] else .main[$s-9] end).components // empty' <<<"$inv")" in
        # SNBT writes a key holding a colon quoted: {"actuallyadditions:energy":4000}
        *'"actuallyadditions:energy":4000'*) ;;
        *) fail "the taken battery does not carry actuallyadditions:energy:4000: $(inv_slot "$slot" "$inv")" ;;
    esac

    # The Enervator drains it into the Crusher beside it: all 4,000 arrives.
    feed_held 8 100 $row
    ctl wait 80
    line=$(info 8 100 $row)
    echo "  drained enervator: $line"
    [ "$(chg_slot0_of "$line")" = empty ] || fail "the Enervator kept the drained battery in its input: $line"
    case "$(chg_slot1_of "$line")" in
        *"actuallyadditions:single_battery"*) ;;
        *) fail "the drained battery is not in the Enervator's output: $line" ;;
    esac
    [ "$(chg_energy_of "$line")" = 0 ] || fail "the Enervator kept FE after the push: $line"
    line=$(info 9 100 $row)
    echo "  the crusher beside it: $line"
    [ "$(energy_of "$line")" = 4000 ] || fail "the Crusher did not receive exactly the battery's 4,000 FE: $line"

    # The generator charges the second Energizer through its energy capability; the buffer is
    # then stable, and a battery takes exactly it.
    feed 15 100 $row minecraft:coal 1
    x=0
    for _ in $(seq 1 30); do
        ctl wait 6
        x=$(chg_energy_of "$(info 16 100 $row)" || true)
        case "$x" in ''|*[!0-9]*) x=0 ;; esac
        if [ "$x" -gt 0 ]; then break; fi
    done
    [ "$x" -gt 0 ] || fail "the Coal Generator did not charge the Energizer beside it"
    ctl command "setblock 15 100 $row minecraft:air" >/dev/null
    ctl wait 40
    line=$(info 16 100 $row)
    x=$(chg_energy_of "$line")
    echo "  stable generator-fed energizer: $line"
    [ "$x" -gt 0 ] || fail "the Energizer's buffer read 0 after the generator was removed"
    feed 16 100 $row actuallyadditions:single_battery 1
    ctl wait 30
    line=$(info 16 100 $row)
    echo "  after the battery: $line"
    [ "$(chg_battery_of "$line")" = "$x" ] || fail "the battery took $(chg_battery_of "$line") FE, not the buffer's $x: $line"
    [ "$(chg_energy_of "$line")" = 0 ] || fail "the Energizer kept FE after the battery took it: $line"

    ctl screenshot "$SHOT_DIR/energizer.png" >/dev/null 2>&1 || true
    echo "  screenshot: energizer.png (read-open by the agent, never committed)"
}

# The Battery Box rig (slice 68) on its own row: a charged battery taken from the
# Energizer goes into box A, a fresh one into box B beside it, a redstone pulse
# enables A's, and B gains exactly what A loses; a stick in the slot moves nothing
# and a lone box keeps its charge. Every leg reads the parsed `info` line; the
# batteries' own components are read from `ctl inventory` after a take.
BBZ=-200
bb_battery_of() { sed -nE 's/.*single_battery x[0-9]+ ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
bb_enabled_of() { sed -nE 's/.*enabled=(true|false).*/\1/p' <<<"$1"; }
# charge_battery X Y Z: charge the Energizer there to 4,000 FE, feed it one battery and
# leave the charged battery in the player's hand (selected). Prints its inventory JSON;
# the diagnostics go to stderr so the captured stdout stays the JSON alone.
charge_battery() { # charge_battery X Y Z
    local line reply slot inv
    charge "$1" "$2" "$3" 4000 >/dev/null
    feed "$1" "$2" "$3" actuallyadditions:single_battery 1 >/dev/null
    ctl wait 20 >/dev/null
    line=$(info "$1" "$2" "$3")
    echo "  charged energizer: $line" >&2
    [ "$(chg_battery_of "$line")" = 4000 ] || fail "the Energizer did not charge the battery to 4,000: $line"
    ctl command "clear @s" >/dev/null
    ctl wait 2 >/dev/null
    reply=$(take_slot "$1" "$2" "$3" 0)
    echo "  $reply" >&2
    slot=$(sed -nE 's/.*into player slot ([0-9]+).*/\1/p' <<<"$reply")
    [ -n "$slot" ] || fail "the take reply named no player slot: $reply"
    ctl select $((slot + 1)) >/dev/null
    ctl wait 4 >/dev/null
    inv=$(ctl inventory)
    jq -r --argjson s "$slot" '(if $s < 9 then .hotbar[$s] else .main[$s-9] end).components // empty' <<<"$inv"
}
# take_json X Y Z SLOT: take a slot through the command and print the taken stack's
# component patch (the brief's ctl inventory read of the battery's component).
take_json() { # take_json X Y Z SLOT
    local reply slot inv
    reply=$(take_slot "$1" "$2" "$3" "$4")
    echo "  $reply" >&2
    slot=$(sed -nE 's/.*into player slot ([0-9]+).*/\1/p' <<<"$reply")
    [ -n "$slot" ] || fail "the take reply named no player slot: $reply"
    ctl select $((slot + 1)) >/dev/null
    ctl wait 4 >/dev/null
    inv=$(ctl inventory)
    jq -r --argjson s "$slot" '(if $s < 9 then .hotbar[$s] else .main[$s-9] end).components // empty' <<<"$inv"
}
battery_box_phase() { # [ROW]: the rig's z row (default BBZ; the early SELFTEST run uses a free arena row)
    local row=${1:-$BBZ}
    local line inv before_a after_a before_b after_b
    ctl command "fill -8 99 $((row-4)) 40 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 40 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock 4 100 $row actuallyadditions:energizer" >/dev/null
    ctl command "setblock 0 100 $row actuallyadditions:battery_box" >/dev/null
    ctl command "setblock 1 100 $row actuallyadditions:battery_box" >/dev/null
    ctl command "setblock 8 100 $row actuallyadditions:battery_box" >/dev/null
    ctl wait 8
    expect_block 0 100 $row actuallyadditions:battery_box
    expect_block 1 100 $row actuallyadditions:battery_box
    expect_block 8 100 $row actuallyadditions:battery_box

    # A charged battery from the Energizer goes into A, a fresh one into B.
    inv=$(charge_battery 4 100 $row)
    echo "  taken battery: $inv"
    case "$inv" in
        *'"actuallyadditions:energy":4000'*) ;;
        *) fail "the taken battery does not carry actuallyadditions:energy:4000: $inv" ;;
    esac
    feed_held 0 100 $row
    ctl wait 4
    feed 1 100 $row actuallyadditions:single_battery 1
    ctl wait 4
    line=$(info 0 100 $row)
    echo "  box A: $line"
    [ "$(bb_battery_of "$line")" = 4000 ] || fail "box A did not keep the charged battery's 4,000: $line"
    before_a=$(bb_battery_of "$line")
    line=$(info 1 100 $row)
    echo "  box B: $line"
    [ "$(bb_battery_of "$line")" = 0 ] || fail "box B's fresh battery is not empty: $line"
    before_b=$(bb_battery_of "$line")

    # A redstone pulse enables A's battery (a disabled one never pushes). The push runs
    # from the rising edge on, so the before-values above are read before it starts.
    ctl command "setblock 0 101 $row minecraft:redstone_block" >/dev/null
    ctl wait 6
    ctl command "setblock 0 101 $row minecraft:air" >/dev/null
    ctl wait 4
    line=$(info 0 100 $row)
    echo "  pulsed box A: $line"
    [ "$(bb_enabled_of "$line")" = true ] || fail "the pulse did not enable box A's battery: $line"

    ctl wait 20
    line=$(info 0 100 $row)
    echo "  after the push, box A: $line"
    after_a=$(bb_battery_of "$line")
    line=$(info 1 100 $row)
    echo "  after the push, box B: $line"
    after_b=$(bb_battery_of "$line")
    if [ "$SELFTEST" = battery-box ]; then
        [ "$after_b" = 0 ] || fail "SELFTEST battery-box: the battery was pushed (the real assertion); the flipped assertion 'it stays empty' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST battery-box: the flipped assertion passed (the target stayed empty), so it proves nothing"
    fi
    case "$before_a$after_a$before_b$after_b" in
        ''|*[!0-9]*) fail "the battery readout did not parse: A $before_a -> $after_a, B $before_b -> $after_b" ;;
    esac
    [ $((after_b - before_b)) -gt 0 ] || fail "nothing was pushed into box B"
    [ $((before_a - after_a)) = $((after_b - before_b)) ] || fail "box B gained $((after_b - before_b)) while box A lost $((before_a - after_a)): energy was not conserved"

    # The batteries' own components, from ctl inventory after a take.
    ctl command "clear @s" >/dev/null
    ctl wait 2
    inv=$(take_json 0 100 $row 0)
    echo "  taken from A: $inv"
    case "$inv" in
        ''|*'"actuallyadditions:energy":0'*) ;;
        *) fail "the battery taken from A does not read 0 FE: $inv" ;;
    esac
    ctl command "clear @s" >/dev/null
    ctl wait 2
    inv=$(take_json 1 100 $row 0)
    echo "  taken from B: $inv"
    case "$inv" in
        *'"actuallyadditions:energy":'"$after_b"*) ;;
        *) fail "the battery taken from B does not read $after_b FE: $inv" ;;
    esac

    # A lone box has no box beside it: its battery keeps its charge.
    feed_held 8 100 $row
    ctl wait 4
    ctl command "setblock 8 101 $row minecraft:redstone_block" >/dev/null
    ctl wait 6
    ctl command "setblock 8 101 $row minecraft:air" >/dev/null
    ctl wait 30
    line=$(info 8 100 $row)
    echo "  lone box C: $line"
    [ "$(bb_battery_of "$line")" = "$after_b" ] || fail "a lone box lost its battery's charge: $line"

    # A stick in the source slot has no energy handler: nothing moves.
    ctl container 0 100 $row minecraft:stick 1 >/dev/null
    ctl wait 4
    line=$(info 0 100 $row)
    echo "  stick in A: $line"
    case "$line" in
        *"minecraft:stick"*) ;;
        *) fail "the stick did not land in box A's slot: $line" ;;
    esac
    feed 1 100 $row actuallyadditions:single_battery 1
    ctl wait 20
    line=$(info 1 100 $row)
    echo "  stick in A, fresh battery in B: $line"
    [ "$(bb_battery_of "$line")" = 0 ] || fail "a stick in the source slot pushed energy: $line"

    ctl screenshot "$SHOT_DIR/battery-box.png" >/dev/null 2>&1 || true
    echo "  screenshot: battery-box.png (read-open by the agent, never committed)"
}

# ---------------------------------------------------------------------------
# The Energy Laser Relay network (0.2.69)
# ---------------------------------------------------------------------------
LRZ=-208
# The relay's own fields: its buffer, link count and mode.
lr_energy_of() { sed -nE 's/.*(Energy Laser Relay|Advanced Energy Laser Relay|Extreme Energy Laser Relay) at [-0-9]+,[-0-9]+,[-0-9]+: ([0-9]+)\/[0-9]+ FE.*/\2/p' <<<"$1"; }
lr_links_of() { sed -nE 's/.*links ([0-9]+),.*/\1/p' <<<"$1"; }
lr_mode_of() { sed -nE 's/.*mode ([a-z-]+), t=.*/\1/p' <<<"$1"; }
# lr_delta BEFORE AFTER: the numeric difference, refusing an unparsed read.
lr_delta() {
    case "$1$2" in
        ''|*[!0-9]*) fail "the relay energy readout did not parse: '$1' -> '$2'" ;;
    esac
    echo $(( $2 - $1 ))
}
# lr_wrench_store X Y Z: put a fresh Laser Wrench in hand and click the relay, storing it.
lr_wrench_store() {
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(centre "$(( $3 - 2 ))")" >/dev/null
    ctl wait 6
    ctl command "item replace entity @s hotbar.0 with actuallyadditions:laser_wrench 1" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2
    ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
    ctl wait 6
}
# lr_wrench_pass X Y Z: click the second relay with the same wrench (no fresh replace).
lr_wrench_pass() {
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(centre "$(( $3 - 2 ))")" >/dev/null
    ctl wait 6
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2
    ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
    ctl wait 6
}
# The relay's upgrade slot, parsed from its info line: "ITEM xN" or "none".
lr_upgrade_of() { sed -nE 's/.*upgrade ([a-z0-9_:]+ x[0-9]+|none),.*/\1/p' <<<"$1"; }
# lr_hand_click X Y Z ITEM|empty: put ITEM in hand (or empty it) and right-click the relay.
lr_hand_click() { # lr_hand_click X Y Z ITEM|empty
    local reply
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(centre "$(( $3 - 2 ))")" >/dev/null
    ctl wait 6
    if [ "$4" = empty ]; then
        ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
    else
        ctl command "item replace entity @s hotbar.0 with $4 1" >/dev/null
    fi
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    echo "  held: $(ctl inventory | jq -c '.held | {item, count}')"
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2
    reply=$(ctl interact "$1" "$2" "$3" 2>&1 | head -1 || true)
    echo "  interact($1,$2,$3 $4): $reply"
    ctl wait 6
}
# lr_unlink X Y Z X2 Y2 Z2: clear one link through the harness command, fresh reply.
lr_unlink() {
    local before out line
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "^(unlinked|no link)" | head -1 || true)
    say "actuallyadditions unlink $1 $2 $3 $4 $5 $6"
    for _ in $(seq 1 20); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "^(unlinked|no link)" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-UNLINK $(jq -c '{chat,action_bar}' <<<"$out")"
}
laser_relay_phase() { # [ROW]: the rig's z row (default LRZ)
    local row=${1:-$LRZ}
    local line before after delta
    ctl command "fill -8 99 $((row-4)) 48 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 48 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6

    # Rig 1 (basic): relay A at 0, relay B at 3, the crusher at 4.
    ctl command "setblock 0 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl command "setblock 3 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl command "setblock 4 100 $row actuallyadditions:crusher" >/dev/null
    ctl wait 8
    expect_block 0 100 $row actuallyadditions:laser_relay
    expect_block 3 100 $row actuallyadditions:laser_relay
    expect_block 4 100 $row actuallyadditions:crusher
    line=$(info 0 100 $row)
    echo "  unlinked relay A: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "a fresh relay has links: $line"

    # The Laser Wrench links the pair.
    lr_wrench_store 0 100 $row
    lr_wrench_pass 3 100 $row
    line=$(info 0 100 $row)
    echo "  linked relay A: $line"
    [ "$(lr_links_of "$line")" = 1 ] || fail "the Laser Wrench did not link relay A: $line"

    # The basic tier's 5% loss: a 100 FE charge delivers exactly 95 to the far crusher.
    before=$(energy_of "$(info 4 100 $row)")
    charge 0 100 $row 100 >/dev/null
    ctl wait 10
    line=$(info 0 100 $row)
    echo "  relay A after the transfer: $line"
    after=$(energy_of "$(info 4 100 $row)")
    delta=$(lr_delta "$before" "$after")
    echo "  crusher gained $delta from a 100 FE charge over one basic relay"
    if [ "$SELFTEST" = laser-relay ]; then
        [ "$delta" = 0 ] || fail "SELFTEST laser-relay: the relay delivered $delta FE to the far crusher (the real assertion); the flipped assertion 'it stays empty' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST laser-relay: the flipped assertion passed (nothing delivered), so it proves nothing"
    fi
    [ "$delta" = 95 ] || fail "a 100 FE charge over one basic relay should deliver 95 (5% loss), got $delta"
    [ "$(lr_energy_of "$line")" = 0 ] || fail "the relay kept energy after the transfer: $line"

    # The differential: the same rig with the link cleared delivers nothing and keeps the FE.
    echo "  $(lr_unlink 0 100 $row 3 100 $row)"
    line=$(info 0 100 $row)
    echo "  unlinked relay A: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "the unlink left a link: $line"
    before=$(energy_of "$(info 4 100 $row)")
    charge 0 100 $row 100 >/dev/null
    ctl wait 10
    line=$(info 0 100 $row)
    echo "  unlinked relay A after a 100 FE charge: $line"
    after=$(energy_of "$(info 4 100 $row)")
    [ "$(lr_delta "$before" "$after")" = 0 ] || fail "an unlinked relay delivered $((after-before)) FE"
    [ "$(lr_energy_of "$line")" = 100 ] || fail "an unlinked relay should hold its 100 FE: $line"

    # Rig 2 (advanced): the 8% loss, 100 -> 92.
    ctl command "setblock 10 100 $row actuallyadditions:laser_relay_advanced" >/dev/null
    ctl command "setblock 13 100 $row actuallyadditions:laser_relay_advanced" >/dev/null
    ctl command "setblock 14 100 $row actuallyadditions:crusher" >/dev/null
    ctl wait 8
    expect_block 10 100 $row actuallyadditions:laser_relay_advanced
    lr_wrench_store 10 100 $row
    lr_wrench_pass 13 100 $row
    line=$(info 10 100 $row)
    echo "  linked advanced relay: $line"
    [ "$(lr_links_of "$line")" = 1 ] || fail "the Laser Wrench did not link the advanced relay: $line"
    before=$(energy_of "$(info 14 100 $row)")
    charge 10 100 $row 100 >/dev/null
    ctl wait 10
    after=$(energy_of "$(info 14 100 $row)")
    delta=$(lr_delta "$before" "$after")
    echo "  advanced relay delivered $delta from 100"
    [ "$delta" = 92 ] || fail "a 100 FE charge over an advanced relay should deliver 92 (8% loss), got $delta"

    # Rig 3 (extreme): the 10% loss, 100 -> 90.
    ctl command "setblock 20 100 $row actuallyadditions:laser_relay_extreme" >/dev/null
    ctl command "setblock 23 100 $row actuallyadditions:laser_relay_extreme" >/dev/null
    ctl command "setblock 24 100 $row actuallyadditions:crusher" >/dev/null
    ctl wait 8
    expect_block 20 100 $row actuallyadditions:laser_relay_extreme
    lr_wrench_store 20 100 $row
    lr_wrench_pass 23 100 $row
    line=$(info 20 100 $row)
    echo "  linked extreme relay: $line"
    [ "$(lr_links_of "$line")" = 1 ] || fail "the Laser Wrench did not link the extreme relay: $line"
    before=$(energy_of "$(info 24 100 $row)")
    charge 20 100 $row 100 >/dev/null
    ctl wait 10
    after=$(energy_of "$(info 24 100 $row)")
    delta=$(lr_delta "$before" "$after")
    echo "  extreme relay delivered $delta from 100"
    [ "$delta" = 90 ] || fail "a 100 FE charge over an extreme relay should deliver 90 (10% loss), got $delta"

    # The tiers' caps, read from unlinked relays (no receiver to drain them).
    ctl command "setblock 30 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl command "setblock 31 100 $row actuallyadditions:laser_relay_advanced" >/dev/null
    ctl command "setblock 32 100 $row actuallyadditions:laser_relay_extreme" >/dev/null
    ctl wait 6
    charge 30 100 $row 2000 >/dev/null
    line=$(info 30 100 $row)
    echo "  basic relay at 2,000: $line"
    [ "$(lr_energy_of "$line")" = 1000 ] || fail "the basic relay's cap is not 1,000: $line"
    charge 31 100 $row 20000 >/dev/null
    line=$(info 31 100 $row)
    echo "  advanced relay at 20,000: $line"
    [ "$(lr_energy_of "$line")" = 10000 ] || fail "the advanced relay's cap is not 10,000: $line"
    charge 32 100 $row 200000 >/dev/null
    line=$(info 32 100 $row)
    echo "  extreme relay at 200,000: $line"
    [ "$(lr_energy_of "$line")" = 100000 ] || fail "the extreme relay's cap is not 100,000: $line"

    # A fuelled generator feeds the relay network: unlinked, the far crusher stays empty;
    # linked, the FE crosses.
    ctl command "setblock 34 100 $row actuallyadditions:coal_generator" >/dev/null
    ctl command "setblock 35 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl command "setblock 38 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl command "setblock 39 100 $row actuallyadditions:crusher" >/dev/null
    ctl wait 8
    feed 34 100 $row minecraft:coal 1
    ctl wait 40
    line=$(info 39 100 $row)
    echo "  generator rig, unlinked: crusher $line"
    [ "$(energy_of "$line")" = 0 ] || fail "an unlinked relay fed the crusher: $line"
    lr_wrench_store 35 100 $row
    lr_wrench_pass 38 100 $row
    ctl wait 40
    line=$(info 39 100 $row)
    echo "  generator rig, linked: crusher $line"
    [ "$(energy_of "$line")" -gt 0 ] || fail "the generator-fed relay network delivered nothing: $line"

    ctl screenshot "$SHOT_DIR/laser-relay.png" >/dev/null 2>&1 || true
    echo "  screenshot: laser-relay.png (read-open by the agent, never committed)"
}

# The relay's upgrade slot (0.2.70): the range upgrade is the 35-block reach, and taking it
# out prunes the links the base 15 no longer covers.
laser_range_phase() { # [ROW]: the rig's z row (default LRZ)
    local row=${1:-$LRZ}
    local line before after delta links
    ctl command "fill -8 99 $((row-4)) 48 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 48 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock 0 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl command "setblock 20 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl command "setblock 21 100 $row actuallyadditions:crusher" >/dev/null
    ctl wait 8
    expect_block 0 100 $row actuallyadditions:laser_relay
    expect_block 20 100 $row actuallyadditions:laser_relay
    expect_block 21 100 $row actuallyadditions:crusher

    # Twenty blocks apart is past the base 15: the wrench pair makes no link.
    lr_wrench_store 0 100 $row
    lr_wrench_pass 20 100 $row
    line=$(info 0 100 $row)
    echo "  unupgraded pair at 20: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "a 20-block pair linked at the base range: $line"

    # One upgrade is not enough: the shorter relay's reach is the limit (upstream lowestRange).
    lr_hand_click 0 100 $row actuallyadditions:laser_upgrade_range
    line=$(info 0 100 $row)
    echo "  relay A with the range upgrade: $line"
    echo "  container A: $(ctl container 0 100 $row 2>&1 | head -1 || true)"
    [ "$(lr_upgrade_of "$line")" = "actuallyadditions:laser_upgrade_range x1" ] \
        || fail "the range upgrade did not land in slot 0: $line"
    lr_wrench_store 0 100 $row
    lr_wrench_pass 20 100 $row
    line=$(info 0 100 $row)
    echo "  one upgrade, pair at 20: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "one upgraded relay linked past the other's 15: $line"

    # Both upgraded: 20 is inside the 35 the pair reaches.
    lr_hand_click 20 100 $row actuallyadditions:laser_upgrade_range
    line=$(info 20 100 $row)
    echo "  relay B with the range upgrade: $line"
    [ "$(lr_upgrade_of "$line")" = "actuallyadditions:laser_upgrade_range x1" ] \
        || fail "the range upgrade did not land in B's slot 0: $line"
    lr_wrench_store 0 100 $row
    lr_wrench_pass 20 100 $row
    line=$(info 0 100 $row)
    echo "  linked pair at 20, both upgraded: $line"
    links=$(lr_links_of "$line")
    if [ "$SELFTEST" = laser-range ]; then
        [ "$links" = 0 ] || fail "SELFTEST laser-range: the pair linked ($links) at 20 with both upgrades (the real assertion); the flipped assertion 'it stays unlinked' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST laser-range: the flipped assertion passed (no link), so it proves nothing"
    fi
    [ "$links" = 1 ] || fail "the upgraded pair did not link at 20: $line"

    # 100 FE crosses the 20-block link as 95 (the basic tier's 5% loss).
    before=$(energy_of "$(info 21 100 $row)")
    charge 0 100 $row 100 >/dev/null
    ctl wait 10
    after=$(energy_of "$(info 21 100 $row)")
    delta=$(lr_delta "$before" "$after")
    echo "  crusher gained $delta across the 20-block upgraded link"
    [ "$delta" = 95 ] || fail "a 100 FE charge over the upgraded link should deliver 95, got $delta"

    # Taking A's upgrade out prunes the link (upstream serverTick's lastRange prune).
    lr_hand_click 0 100 $row empty
    ctl wait 10
    line=$(info 0 100 $row)
    echo "  relay A after taking the upgrade out: $line"
    [ "$(lr_upgrade_of "$line")" = none ] || fail "the upgrade stayed in A's slot: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "the out-of-range link was not pruned: $line"
    line=$(info 20 100 $row)
    echo "  relay B after the prune: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "the prune left B's half of the link: $line"

    # ... and a second charge stays in the relay.
    before=$(energy_of "$(info 21 100 $row)")
    charge 0 100 $row 100 >/dev/null
    ctl wait 10
    line=$(info 0 100 $row)
    after=$(energy_of "$(info 21 100 $row)")
    echo "  relay A after a second 100 FE charge: $line"
    [ "$(lr_delta "$before" "$after")" = 0 ] || fail "an unlinked relay delivered $((after-before)) FE"
    [ "$(lr_energy_of "$line")" = 100 ] || fail "the unlinked relay should hold its 100 FE: $line"

    ctl screenshot "$SHOT_DIR/laser-range.png" >/dev/null 2>&1 || true
    echo "  screenshot: laser-range.png (read-open by the agent, never committed)"
}

# The Item Laser Relay (0.2.71): the relay graph carries item handlers, and the Item
# Interface bound to a relay pushes its slot into that network.
LRIZ=-232
li_links_of() { sed -nE 's/.*links ([0-9]+) \(.*/\1/p' <<<"$1"; }
li_priority_of() { sed -nE 's/.*priority ([-0-9]+),.*/\1/p' <<<"$1"; }
li_handlers_of() { sed -nE 's/.*handlers ([0-9]+),.*/\1/p' <<<"$1"; }
laser_item_phase() { # [ROW]: the rig's z row (default LRIZ)
    local row=${1:-$LRIZ}
    local line chest other before
    ctl command "fill -8 99 $((row-4)) 48 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 48 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    # The transfer rig: the interface at -1, relay A at 0, relay B at 10, a chest at 11.
    ctl command "setblock -1 100 $row actuallyadditions:item_interface" >/dev/null
    ctl command "setblock 0 100 $row actuallyadditions:laser_relay_item" >/dev/null
    ctl command "setblock 10 100 $row actuallyadditions:laser_relay_item" >/dev/null
    ctl command "setblock 11 100 $row minecraft:chest" >/dev/null
    # The priority rig: the interface at 19, a basic relay at 20 (chest 21), an advanced
    # relay at 30 (chest 31), linked into one network.
    ctl command "setblock 19 100 $row actuallyadditions:item_interface" >/dev/null
    ctl command "setblock 20 100 $row actuallyadditions:laser_relay_item" >/dev/null
    ctl command "setblock 21 100 $row minecraft:chest" >/dev/null
    ctl command "setblock 30 100 $row actuallyadditions:laser_relay_item_advanced" >/dev/null
    ctl command "setblock 31 100 $row minecraft:chest" >/dev/null
    # An energy relay for the type check: the wrench never links the two LaserTypes.
    ctl command "setblock 40 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl wait 8
    expect_block -1 100 $row actuallyadditions:item_interface
    expect_block 0 100 $row actuallyadditions:laser_relay_item
    expect_block 10 100 $row actuallyadditions:laser_relay_item
    expect_block 11 100 $row minecraft:chest
    expect_block 20 100 $row actuallyadditions:laser_relay_item
    expect_block 30 100 $row actuallyadditions:laser_relay_item_advanced
    expect_block 40 100 $row actuallyadditions:laser_relay

    line=$(info 0 100 $row)
    echo "  unlinked item relay A: $line"
    [ "$(li_links_of "$line")" = 0 ] || fail "a fresh item relay has links: $line"
    [ "$(li_handlers_of "$line")" = 0 ] || fail "an unlinked relay reached a handler: $line"

    lr_wrench_store 0 100 $row
    lr_wrench_pass 10 100 $row
    line=$(info 0 100 $row)
    echo "  linked item relay A: $line"
    [ "$(li_links_of "$line")" = 1 ] || fail "the Laser Wrench did not link the item relays: $line"
    [ "$(li_handlers_of "$line")" = 1 ] || fail "the linked network did not reach the far chest: $line"

    # The interface bound to relay A forwards its fed coal through the network to the
    # chest beside relay B.
    feed -1 100 $row minecraft:coal 1
    chest=0
    for _ in $(seq 1 60); do
        chest=$(ii_chest_coal 11 $row)
        line=$(ii_info -1 $row "Item Interface")
        if [ "$chest" = 1 ] && [ "$(ii_inv_empty "$line")" = yes ]; then break; fi
        ctl wait 6 >/dev/null
    done
    echo "  interface beside A: $line | far chest coal x$chest"
    if [ "$SELFTEST" = laser-item ]; then
        [ "$chest" = 0 ] || fail "SELFTEST laser-item: the far chest received the coal ($chest) through the linked relays (the real assertion); the flipped assertion 'it stays empty' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST laser-item: the flipped assertion passed (the chest stayed empty), so it proves nothing"
    fi
    [ "$chest" = 1 ] || fail "the far chest did not receive the coal through the linked relays: x$chest"
    [ "$(ii_bound_of "$line")" = "0,100,$row" ] || fail "the interface did not bind relay A: $line"

    # Unlink: the network is gone, so the same feed stays in the interface.
    lr_wrench_store 0 100 $row
    lr_wrench_pass 10 100 $row
    line=$(info 0 100 $row)
    echo "  unlinked item relay A: $line"
    [ "$(li_links_of "$line")" = 0 ] || fail "the wrench pair did not unlink the item relays: $line"
    [ "$(li_handlers_of "$line")" = 0 ] || fail "the unlinked relay still reached a handler: $line"
    feed -1 100 $row minecraft:coal 1
    ctl wait 40
    line=$(ii_info -1 $row "Item Interface")
    other=$(ii_chest_coal 11 $row)
    echo "  interface beside the unlinked A: $line | far chest coal x$other"
    [ "$(ii_coal_of "$line")" = 1 ] || fail "the interface did not hold its coal after the unlink: $line"
    [ "$other" = 1 ] || fail "the unlinked relay delivered: the chest moved to x$other"

    # Priority: with a chest beside each relay of one network, the advanced relay's +10
    # is served first.
    lr_wrench_store 20 100 $row
    lr_wrench_pass 30 100 $row
    line=$(info 30 100 $row)
    echo "  advanced item relay D: $line"
    [ "$(li_priority_of "$line")" = 10 ] || fail "the advanced relay's priority is not 10: $line"
    line=$(info 20 100 $row)
    [ "$(li_handlers_of "$line")" = 2 ] || fail "the linked network should reach both chests: $line"
    # The advanced relay's whitelist is empty by default and an empty whitelist admits
    # nothing (FilterSettings.check returns !whitelist): the basic relay's chest takes the
    # coal even though the advanced relay has the higher priority.
    feed 19 100 $row minecraft:coal 1
    ctl wait 40
    echo "  empty advanced whitelist: advanced chest x$(ii_chest_coal 31 $row), basic chest x$(ii_chest_coal 21 $row)"
    [ "$(ii_chest_coal 31 $row)" = 0 ] || fail "the advanced relay admitted an item with an empty whitelist: x$(ii_chest_coal 31 $row)"
    [ "$(ii_chest_coal 21 $row)" = 1 ] || fail "the basic relay's chest did not take the item the advanced relay refused: x$(ii_chest_coal 21 $row)"
    # Whitelist the coal through the harness route (the whitelist GUI is blocked): now the
    # advanced relay's +10 priority is served first.
    say "actuallyadditions relayfilter 30 100 $row minecraft:coal"
    ctl wait 6
    feed 19 100 $row minecraft:coal 1
    ctl wait 40
    echo "  whitelisted advanced relay: advanced chest x$(ii_chest_coal 31 $row), basic chest x$(ii_chest_coal 21 $row)"
    [ "$(ii_chest_coal 31 $row)" = 1 ] || fail "the advanced relay's chest did not take the whitelisted coal first: x$(ii_chest_coal 31 $row)"
    [ "$(ii_chest_coal 21 $row)" = 1 ] || fail "the basic relay's chest moved on the second feed: x$(ii_chest_coal 21 $row)"

    # A wrench click cannot link an item relay to an energy relay.
    lr_wrench_store 10 100 $row
    lr_wrench_pass 40 100 $row
    line=$(info 40 100 $row)
    echo "  energy relay after an item relay click: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "the wrench linked an item relay to an energy relay: $line"

    ctl screenshot "$SHOT_DIR/laser-item.png" >/dev/null 2>&1 || true
    echo "  screenshot: laser-item.png (read-open by the agent, never committed)"
}

# The Fluid Laser Relay (0.2.73): the third LaserType. An input-mode relay drains the fluid
# handler beside it and forwards it over the link graph to the handlers beside the network's
# other fluid relays; a plain relay forwards what is inserted into its own tank.
LFLZ=-236
# lf_state X Y Z: the block state at a cauldron, as the game reads it.
lf_state() { block_state_of "$1" "$2" "$3"; }
# lf_drop ITEM X Y Z: clear item entities and summon one item stack that never gets picked up.
lf_drop() { # lf_drop ITEM X Y Z
    ctl command "kill @e[type=item]" >/dev/null
    ctl command "summon minecraft:item $2 $3 $4 {Item:{id:\"$1\",count:1},PickupDelay:32767s}" >/dev/null
    ctl wait 10
}
# lf_items: every item entity's id, comma-joined.
lf_items() { ctl entities 12 item | jq -r '[.entities[] | .item.item] | join(",")'; }
laser_fluid_phase() { # [ROW]: the rig's z row (default LFLZ)
    local row=${1:-$LFLZ}
    local line source far far_before
    ctl command "fill -8 99 $((row-4)) 48 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 48 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    # The transfer rig: relay A at 0, relay B at 10, a cauldron beside each at x+1.
    ctl command "setblock 0 100 $row actuallyadditions:laser_relay_fluids" >/dev/null
    ctl command "setblock 10 100 $row actuallyadditions:laser_relay_fluids" >/dev/null
    ctl command "setblock 2 100 $row actuallyadditions:laser_relay" >/dev/null
    ctl wait 8
    expect_block 0 100 $row actuallyadditions:laser_relay_fluids
    expect_block 10 100 $row actuallyadditions:laser_relay_fluids
    line=$(info 0 100 $row)
    echo "  unlinked fluid relay A: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "a fresh fluid relay has links: $line"
    [ "$(fluid_tank_of "$line")" = empty ] || fail "a fresh fluid relay holds fluid: $line"

    lr_wrench_store 0 100 $row
    lr_wrench_pass 10 100 $row
    line=$(info 0 100 $row)
    echo "  linked fluid relay A: $line"
    [ "$(lr_links_of "$line")" = 1 ] || fail "the Laser Wrench did not link the fluid relays: $line"

    # The wrench never links a fluid relay to an energy relay (a different LaserType); the
    # energy relay stands two blocks away, inside the 15-block reach.
    lr_wrench_store 0 100 $row
    lr_wrench_pass 2 100 $row
    line=$(info 2 100 $row)
    echo "  energy relay after a fluid relay click: $line"
    [ "$(lr_links_of "$line")" = 0 ] || fail "the wrench linked a fluid relay to an energy relay: $line"

    # The input mode is upstream's pull path (`serverTick`'s doFluidInteraction): two
    # configure-item clicks take both -> output-only -> input-only.
    lr_hand_click 0 100 $row minecraft:redstone_torch
    lr_hand_click 0 100 $row minecraft:redstone_torch
    line=$(info 0 100 $row)
    echo "  relay A in the input mode: $line"
    [ "$(lr_mode_of "$line")" = input-only ] || fail "the configure clicks did not reach the input mode: $line"

    # The source tank (a water cauldron) beside A drains into the far cauldron beside B.
    ctl command "setblock 1 100 $row minecraft:water_cauldron[level=1]" >/dev/null
    ctl command "setblock 11 100 $row minecraft:cauldron" >/dev/null
    ctl wait 4
    echo "  before: source $(lf_state 1 100 $row) | far $(lf_state 11 100 $row)"
    for _ in $(seq 1 30); do
        source=$(lf_state 1 100 $row)
        far=$(lf_state 11 100 $row)
        case "$source" in
            *water_cauldron*) ;;
            *)
                case "$far" in
                    *water_cauldron*) break ;;
                esac
                ;;
        esac
        ctl wait 6 >/dev/null
    done
    source=$(lf_state 1 100 $row)
    far=$(lf_state 11 100 $row)
    echo "  after the transfer: source $source | far $far"
    if [ "$SELFTEST" = laser-fluid ]; then
        case "$far" in
            *water_cauldron*) fail "SELFTEST laser-fluid: the far cauldron took the fluid ($far) through the linked relays (the real assertion); the flipped assertion 'it stays empty' fails, so the real one can fail (selftest: must fail)" ;;
        esac
        fail "SELFTEST laser-fluid: the flipped assertion passed (the far cauldron stayed empty), so it proves nothing"
    fi
    case "$far" in
        *water_cauldron*) ;;
        *) fail "the far cauldron did not take the fluid through the linked relays: $far" ;;
    esac
    case "$source" in
        *water_cauldron*) fail "the source cauldron was not drained: $source" ;;
    esac
    line=$(info 0 100 $row)
    echo "  relay A after the transfer: $line"
    far_before=$(lf_state 11 100 $row)

    # Unlinked: with no receiver the pull does not drain (upstream drains exactly what it filled),
    # so both tanks hold.
    lr_wrench_store 0 100 $row
    lr_wrench_pass 10 100 $row
    ctl command "setblock 1 100 $row minecraft:water_cauldron[level=1]" >/dev/null
    ctl wait 60
    source=$(lf_state 1 100 $row)
    far=$(lf_state 11 100 $row)
    echo "  after the unlink: source $source | far $far"
    case "$source" in
        *water_cauldron*) ;;
        *) fail "an unlinked fluid relay drained its source: $source" ;;
    esac
    [ "$far" = "$far_before" ] || fail "the far cauldron moved after the unlink: $far_before -> $far"

    # The relay item's own source: the jar's 2,000 CF laser conversion from an energy relay.
    ctl command "setblock 20 100 $row actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
    ctl wait 6
    lf_drop actuallyadditions:laser_relay 22.5 100 "$(centre "$row")"
    ctl tp 26.5 100 "$(centre "$row")" >/dev/null
    charge 20 100 $row 3040 >/dev/null
    ctl wait 140
    echo "  the dropped relay after the beam: $(lf_items)"
    [ "$(lf_items)" = "actuallyadditions:laser_relay_fluids" ] \
        || fail "the beam did not convert the dropped energy relay into a fluid relay: $(lf_items)"

    ctl screenshot "$SHOT_DIR/laser-fluid.png" >/dev/null 2>&1 || true
    echo "  screenshot: laser-fluid.png (read-open by the agent, never committed)"
}

# The basic Item Laser Relay's own laser recipe (0.2.74): the jar's
# `data/actuallyadditions/recipe/laser/laser_relay_item.json` converts a dropped fluid relay
# into `actuallyadditions:laser_relay_item` for 2,000 CF on top of the 1,000 CF shot gate;
# 3,040 CF leaves 40 CF of margin so the shot fires and spends the whole buffer.
LIRZ=-264
laser_item_recipe_phase() { # [ROW]: the rig's z row (default LIRZ)
    local row=${1:-$LIRZ} line got
    ctl command "fill -8 99 $((row-4)) 48 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 48 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock 20 100 $row actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
    ctl wait 6
    lf_drop actuallyadditions:laser_relay_fluids 22.5 100 "$(centre "$row")"
    ctl tp 26.5 100 "$(centre "$row")" >/dev/null
    charge 20 100 $row 3040 >/dev/null
    ctl wait 140
    got=$(lf_items)
    echo "  dropped fluid relay after the beam: $got"
    if [ "$SELFTEST" = laser-item ]; then
        [ "$got" = "actuallyadditions:laser_relay_fluids" ] \
            || fail "SELFTEST laser-item: the beam converted the dropped fluid relay into an item relay ($got) (the real assertion); the flipped assertion 'it stays a fluid relay' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST laser-item: the flipped assertion passed (the fluid relay stayed), so it proves nothing"
    fi
    [ "$got" = "actuallyadditions:laser_relay_item" ] \
        || fail "the beam did not convert the dropped fluid relay into a basic item relay: $got"
    line=$(info 20 100 $row)
    echo "  reconstructor after the 3,040 CF shot: $line"
    [ "$(energy_of "$line")" = 40 ] \
        || fail "the 2,000 CF conversion plus the 1,000 CF gate was not spent (40 of 3,040 left): $line"
    # Differential: a dropped stick in the same beam cell stays a stick and leaves 2,000 CF.
    ctl command "setblock 30 100 $row actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
    ctl wait 6
    lf_drop minecraft:stick 32.5 100 "$(centre "$row")"
    ctl tp 36.5 100 "$(centre "$row")" >/dev/null
    charge 30 100 $row 3040 >/dev/null
    ctl wait 140
    got=$(lf_items)
    echo "  differential stick after the beam: $got"
    [ "$got" = "minecraft:stick" ] || fail "the differential stick was converted by the beam: $got"
    line=$(info 30 100 $row)
    echo "  differential reconstructor after its 3,040 CF charge: $line"
    [ "$(energy_of "$line")" = 2040 ] \
        || fail "the differential shot did not spend only the 1,000 CF gate (2040 of 3,040 left): $line"
    ctl screenshot "$SHOT_DIR/laser-item-recipe.png" >/dev/null 2>&1 || true
    echo "  screenshot: laser-item-recipe.png (read-open by the agent, never committed)"
}

# The relay's exact shape (0.2.72): the block entity publishes SHAPE_U's 23-box union, which a
# content declaration cannot hold (16 boxes), so the collision reads 472 voxels, not 464.
RSZ=-244
shape_of() { # shape X Y Z: the shape readout line, after a fresh reply arrives
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "collision .* box" | head -1 || true)
    say "actuallyadditions shape $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "collision .* box" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-SHAPE $(jq -c '{chat}' <<<"$out")"
}
shape_boxes_of() { sed -nE 's/.*collision ([0-9]+) box.*/\1/p' <<<"$1"; }
shape_voxels_of() { sed -nE 's/.* ([0-9]+) voxel.*/\1/p' <<<"$1"; }
shape_sum_of() { sed -nE 's/.*box sum ([-0-9.]+).*/\1/p' <<<"$1"; }
shape_facing_of() { sed -nE 's/.*facing ([a-z]+),.*/\1/p' <<<"$1"; }
relay_shape_phase() { # [ROW]: the rig's z row (default RSZ)
    local row=${1:-$RSZ}
    local line up north voxels
    ctl command "fill -8 99 $((row-4)) 48 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 48 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock 0 100 $row actuallyadditions:laser_relay[facing=up]" >/dev/null
    ctl command "setblock 8 100 $row actuallyadditions:laser_relay[facing=north]" >/dev/null
    ctl wait 12
    expect_block 0 100 $row actuallyadditions:laser_relay
    expect_block 8 100 $row actuallyadditions:laser_relay
    up=$(shape_of 0 100 $row)
    echo "  relay facing up: $up"
    [ "$(shape_facing_of "$up")" = up ] || fail "the up relay does not read facing up: $up"
    voxels=$(shape_voxels_of "$up")
    if [ "$SELFTEST" = shape ]; then
        [ "$voxels" = 464 ] || fail "SELFTEST shape: the relay's collision covers $voxels voxels, the exact union (the real assertion); the flipped assertion 'it is still the 16-box declaration's 464' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST shape: the flipped assertion passed (464 voxels), so it proves nothing"
    fi
    [ "$voxels" = 472 ] || fail "the up relay's collision should be the jar's 472-voxel union, got $voxels: $up"
    # The same union turned to north: the same volume, a different box set (a shape that
    # never rotated would read the up boxes here).
    north=$(shape_of 8 100 $row)
    echo "  relay facing north: $north"
    [ "$(shape_facing_of "$north")" = north ] || fail "the north relay does not read facing north: $north"
    [ "$(shape_voxels_of "$north")" = 472 ] || fail "the north relay lost the union's volume: $north"
    [ "$(shape_sum_of "$north")" != "$(shape_sum_of "$up")" ] || fail "north reads the same boxes as up: the shape did not turn ($up | $north)"
    ctl screenshot "$SHOT_DIR/relay-shape.png" >/dev/null 2>&1 || true
    echo "  screenshot: relay-shape.png (read-open by the agent, never committed)"
}

# The Double Crusher's screen (0.2.72): the mod's own screen opens with mod_screen_open, and
# its auto-split button flips the same flag the `/actuallyadditions autosplit` command does.
DSZ=-256
as_of() { sed -nE 's/.*autosplit (on|off).*/\1/p' <<<"$1"; }
double_crusher_screen_phase() { # [ROW]: the rig's z row (default DSZ)
    local row=${1:-$DSZ}
    local line out
    ctl command "fill -8 99 $((row-4)) 48 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 48 110 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock 10 100 $row actuallyadditions:crusher_double" >/dev/null
    ctl wait 8
    expect_block 10 100 $row actuallyadditions:crusher_double
    line=$(info 10 100 $row)
    echo "  screen rig, before: $line"
    [ "$(as_of "$line")" = off ] || fail "a fresh Double Crusher reads auto-split on: $line"
    # The command route flips the flag (the button's server body).
    say "actuallyadditions autosplit 10 100 $row"
    ctl wait 8
    line=$(info 10 100 $row)
    echo "  after the command: $line"
    [ "$(as_of "$line")" = on ] || fail "the autosplit command did not flip the flag: $line"
    say "actuallyadditions autosplit 10 100 $row"
    ctl wait 8
    line=$(info 10 100 $row)
    [ "$(as_of "$line")" = off ] || fail "the autosplit command did not flip it back: $line"
    # The mod screen opens and the button does the same flip.
    say "actuallyadditions screen 10 100 $row"
    ctl wait 20
    out=$(ctl screen)
    echo "  ctl screen: $(jq -c '{screen, buttons}' <<<"$out" 2>/dev/null || echo "$out")"
    [ "$(jq -r '.screen' <<<"$out" 2>/dev/null)" = mod ] || fail "the mod's screen did not open: $out"
    ctl click-at 16 16
    ctl wait 20
    line=$(info 10 100 $row)
    echo "  after the screen click: $line"
    if [ "$SELFTEST" = screen ]; then
        [ "$(as_of "$line")" = off ] || fail "SELFTEST screen: the button flipped the flag to on (the real assertion); the flipped assertion 'it stays off' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST screen: the flipped assertion passed (the button changed nothing), so it proves nothing"
    fi
    [ "$(as_of "$line")" = on ] || fail "the screen's button did not flip the flag: $line"
    ctl screenshot "$SHOT_DIR/double-crusher-screen.png" >/dev/null 2>&1 || true
    echo "  screenshot: double-crusher-screen.png (read-open by the agent, never committed)"
    # A second press flips it back, so the button is a toggle, not a one-way switch.
    ctl click-at 16 16
    ctl wait 20
    line=$(info 10 100 $row)
    echo "  after the second click: $line"
    [ "$(as_of "$line")" = off ] || fail "the second press did not flip it back: $line"
    ctl key esc tap >/dev/null
    ctl wait 6
    out=$(ctl screen)
    [ "$(jq -r '.screen' <<<"$out" 2>/dev/null)" = playing ] || fail "escape did not close the mod's screen: $out"
}

# Texture compliance (0.2.75): the Black Quartz Ore model layers its own transparent ore spots
# over minecraft:block/stone (layer0 stone, layer1 ore), and the Oil Generator's top animation
# is the port's own four-frame oil painting. The frame shows both beside a stone control.
TXZ=-272
texture_compliance_phase() { # [ROW]: the rig's z row (default TXZ)
    local row=${1:-$TXZ}
    ctl command "fill -8 99 $((row-4)) 16 99 $((row+4)) minecraft:stone" >/dev/null
    ctl command "fill -8 100 $((row-4)) 16 102 $((row+4)) minecraft:air" >/dev/null
    ctl wait 6
    ctl command "setblock -2 100 $row minecraft:stone" >/dev/null
    ctl command "setblock 0 100 $row actuallyadditions:black_quartz_ore" >/dev/null
    ctl command "setblock 3 100 $row actuallyadditions:oil_generator[facing=north]" >/dev/null
    ctl wait 10
    expect_block -2 100 $row minecraft:stone
    expect_block 0 100 $row actuallyadditions:black_quartz_ore
    expect_block 3 100 $row actuallyadditions:oil_generator
    echo "  texture rig: stone at -2, black_quartz_ore at 0, oil_generator at 3 (row $row)"
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "tp @s 0.5 100 $((row + 4)).5 180 20" >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/textures-0.2.75.png" >/dev/null 2>&1 || true
    echo "  screenshot: textures-0.2.75.png (read-open by the agent, never committed)"
    ctl command "tp @s 0.5 100 3.5" >/dev/null
    ctl wait 6
}

# The Shock Suppressor (0.2.76): a 300,000 FE buffer (400 a call in, none out) and
# `USE_PER = 300` FE per listed explosion position/entity within `RANGE = 5` blocks
# while unpowered. Each rig is a 3x4x5 stone cube (x 20..22, y 100..103, z row-2..row+2)
# with the suppressor at (20,100,row) (its west face exposed for the frame), a cleared
# TNT cell at (22,100,row) two blocks away and (for A/B) a cow pocket at (20,100..101,
# row-1) holding a NoAI cow. Rig B is the uncharged differential: its blast destroys
# cube stone (the drop D) and hurts the cow, and its stone drop measures how many cube
# blocks the blast lists. Rig A is charged to 30,000 FE (100 positions): every cube
# block stands, the cow stays at 4 HP, and the spent FE is 300 per in-range listed
# position plus the one entity (k >= D + 1 and k <= 100). Rig C is charged and
# redstone-powered: the blast destroys blocks and spends nothing. Rig D lights TNT 14
# blocks from a charged suppressor (outside reach 5 plus the blast's ~7-block rays):
# its witness cube is destroyed and the suppressor spends nothing. Rig E charges only
# 600 FE (two positions): the buffer empties and the cube still loses blocks.
SHKZ=-280
shock_prepare_row() { # shock_prepare_row ROW: load the row's chunk, obsidian floor, clear air, stand on it
    local row=$1
    ctl command "tp @s 20.5 110 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
    ctl command "fill 12 99 $((row - 8)) 38 99 $((row + 11)) minecraft:obsidian" >/dev/null
    ctl command "fill 12 100 $((row - 8)) 38 106 $((row + 11)) minecraft:air" >/dev/null
    ctl command "tp @s 20.5 100 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
}
shock_cube_counts() { # shock_cube_counts ROW: the cube's stone and suppressor counts
    local row=$1
    ctl blocks 20 100 $((row - 2)) 22 103 $((row + 2)) \
        | jq -r '[(.counts["minecraft:stone"] // 0), (.counts["actuallyadditions:shock_suppressor"] // 0)] | @tsv'
}
shock_powered_of() { sed -nE 's/.*powered (true|false), t=.*/\1/p' <<<"$1"; }
shock_cows_full_at() { # shock_cows_full_at X Z: cows in the rig's ±3 box still at 4 HP
    ctl entities 40 cow | jq --argjson x "$1" --argjson z "$2" '[.entities[] | select(.type == "minecraft:cow") | select((.pos[0] - $x | fabs) <= 3 and (.pos[2] - $z | fabs) <= 3) | select((.health // 0) >= 4)] | length'
}
shock_build_cube() { # shock_build_cube ROW [cow]: the stone cube, the suppressor, the cleared TNT cell (and cow pocket)
    local row=$1 cow=${2:-0}
    ctl command "fill 20 100 $((row - 2)) 22 103 $((row + 2)) minecraft:stone" >/dev/null
    ctl command "setblock 20 100 $row actuallyadditions:shock_suppressor" >/dev/null
    ctl command "setblock 22 100 $row minecraft:air" >/dev/null
    if [ "$cow" = 1 ]; then
        ctl command "setblock 20 100 $((row - 1)) minecraft:air" >/dev/null
        ctl command "setblock 20 101 $((row - 1)) minecraft:air" >/dev/null
    fi
}
shock_suppressor_phase() { # [ROW]: the rig's z row (default SHKZ; the early SELFTEST run uses a free arena row)
    local row=${1:-$SHKZ}
    local rb=$((row - 20)) rc=$((row - 40)) rd=$((row - 60)) re=$((row - 80))
    local line stone_a supp_a stone_b stone_c stone_d stone_e after spent k diff shape
    ctl command "gamemode creative @s" >/dev/null
    ctl command "kill @e[type=!minecraft:player]" >/dev/null
    ctl wait 4

    # Rig B: the uncharged differential. Its blast destroys cube stone and hurts the cow;
    # the drop is D, the number of affected cube blocks (all within reach 5 of the centre).
    shock_prepare_row "$rb"
    shock_build_cube "$rb" 1
    ctl command "summon minecraft:cow 20.5 100 $(centre "$((rb - 1))") {NoAI:1b,Silent:1b,PersistenceRequired:1b,Health:4.0f}" >/dev/null
    ctl wait 10
    expect_block 20 100 "$rb" actuallyadditions:shock_suppressor
    line=$(info 20 100 "$rb")
    echo "  differential rig B, before the blast: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the uncharged suppressor should read 0 FE: $line"
    [ "$(shock_cows_full_at 20.5 "$(centre "$((rb - 1))")")" = 1 ] || fail "rig B's cow did not read 4 HP before the blast"
    ctl command "summon minecraft:tnt 22.5 100 $(centre "$rb") {fuse:20s}" >/dev/null
    ctl wait 40
    IFS=$'\t' read -r stone_b _ <<<"$(shock_cube_counts "$rb")"
    diff=$((56 - stone_b))
    echo "  differential rig B, after the blast: cube stone $stone_b/56 (D=$diff destroyed), cows at 4 HP: $(shock_cows_full_at 20.5 "$(centre "$((rb - 1))")")"
    [ "$diff" -gt 0 ] || fail "the uncharged differential's TNT destroyed no cube stone (stone=$stone_b), so the blast never listed the cube"
    [ "$(shock_cows_full_at 20.5 "$(centre "$((rb - 1))")")" = 0 ] || fail "the uncharged differential's cow still reads 4 HP (it should be hurt)"
    line=$(info 20 100 "$rb")
    echo "  differential rig B, after the blast: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the uncharged suppressor spent FE: $line"

    # Rig A: the same rig charged to 30,000 FE (100 positions). Every cube block stands,
    # the cow survives at 4 HP, and the buffer pays 300 FE per in-range position + entity.
    shock_prepare_row "$row"
    shock_build_cube "$row" 1
    ctl command "summon minecraft:cow 20.5 100 $(centre "$((row - 1))") {NoAI:1b,Silent:1b,PersistenceRequired:1b,Health:4.0f}" >/dev/null
    ctl wait 10
    expect_block 20 100 "$row" actuallyadditions:shock_suppressor
    shape=$(shape_of 20 100 "$row")
    echo "  suppressor shape: $shape"
    [ "$(sed -nE 's/.*collision ([0-9]+) box.*/\1/p' <<<"$shape")" = 22 ] || fail "the suppressor's collision should be the jar's 22-box union: $shape"
    [ "$(shape_voxels_of "$shape")" = 1596 ] || fail "the suppressor's collision should cover 1,596 voxels: $shape"
    line=$(info 20 100 "$row")
    echo "  rig A, before the charge: $line"
    [ "$(shock_powered_of "$line")" = false ] || fail "the unpowered suppressor reads powered true: $line"
    charge 20 100 "$row" 30000 >/dev/null
    line=$(info 20 100 "$row")
    echo "  rig A, charged: $line"
    [ "$(energy_of "$line")" = 30000 ] || fail "the charge did not reach 30,000 FE: $line"
    ctl command "summon minecraft:tnt 22.5 100 $(centre "$row") {fuse:20s}" >/dev/null
    ctl wait 40
    IFS=$'\t' read -r stone_a supp_a <<<"$(shock_cube_counts "$row")"
    line=$(info 20 100 "$row")
    echo "  rig A, after the blast: cube stone $stone_a/56, suppressor x$supp_a; $line; cows at 4 HP: $(shock_cows_full_at 20.5 "$(centre "$((row - 1))")")"
    if [ "$SELFTEST" = shock ]; then
        [ "$stone_a" != 56 ] || fail "SELFTEST shock: the charged suppressor kept all 56 cube blocks standing (the real assertion); the flipped assertion 'the blocks are destroyed' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST shock: the flipped assertion passed (the blocks were destroyed), so it proves nothing"
    fi
    [ "$stone_a" = 56 ] || fail "the charged suppressor did not keep all 56 cube stone blocks standing (got $stone_a): $line"
    [ "$supp_a" = 1 ] || fail "the Shock Suppressor itself did not stand after the blast: $line"
    [ "$(shock_cows_full_at 20.5 "$(centre "$((row - 1))")")" = 1 ] || fail "the charged suppressor did not spare the in-range cow at 4 HP: $line"
    after=$(energy_of "$line")
    case "$after" in ''|*[!0-9]*) fail "the suppressor's energy readout did not parse: $line" ;; esac
    spent=$((30000 - after))
    [ "$spent" -gt 0 ] || fail "the charged suppressor protected the cube but spent no FE: $line"
    [ $((spent % 300)) = 0 ] || fail "the spent FE ($spent) is not a multiple of USE_PER 300: $line"
    k=$((spent / 300))
    [ "$k" -ge $((diff + 1)) ] || fail "the suppressor spent for $k positions but the blast destroyed $diff cube blocks and hurt 1 cow (expected at least $((diff + 1))): $line"
    [ "$k" -le 100 ] || fail "the suppressor paid for $k positions from 30,000 FE (at most 100 at 300 each): $line"
    echo "  rig A spent $spent FE = 300 x $k positions/entities (cube drop D=$diff plus air positions plus 1 cow); buffer $after/300000 FE"

    # Rig C: charged and redstone-powered. The blast destroys blocks and the buffer stays full.
    shock_prepare_row "$rc"
    shock_build_cube "$rc" 0
    ctl command "setblock 19 100 $rc minecraft:redstone_block" >/dev/null
    ctl wait 10
    expect_block 20 100 "$rc" actuallyadditions:shock_suppressor
    charge 20 100 "$rc" 30000 >/dev/null
    line=$(info 20 100 "$rc")
    echo "  powered rig C, charged: $line"
    [ "$(shock_powered_of "$line")" = true ] || fail "the redstone block beside the suppressor did not read powered true: $line"
    ctl command "summon minecraft:tnt 22.5 100 $(centre "$rc") {fuse:20s}" >/dev/null
    ctl wait 40
    IFS=$'\t' read -r stone_c supp_c <<<"$(shock_cube_counts "$rc")"
    line=$(info 20 100 "$rc")
    echo "  powered rig C, after the blast: cube stone $stone_c/58, suppressor x$supp_c; $line"
    [ "$stone_c" -lt 58 ] || fail "the powered rig's blast destroyed no cube stone (stone=$stone_c)"
    [ "$supp_c" = 1 ] || fail "the powered rig's suppressor block did not stand: $line"
    [ "$(energy_of "$line")" = 30000 ] || fail "the redstone-powered suppressor spent FE: $line"

    # Rig D: TNT 14 blocks from a charged suppressor. The witness cube beside the TNT is
    # destroyed; nothing is within reach 5 of the suppressor, so it spends nothing.
    shock_prepare_row "$rd"
    ctl command "setblock 20 100 $rd actuallyadditions:shock_suppressor" >/dev/null
    ctl command "fill 33 100 $((rd - 1)) 35 102 $((rd + 1)) minecraft:stone" >/dev/null
    ctl command "setblock 34 100 $rd minecraft:air" >/dev/null
    ctl wait 10
    expect_block 20 100 "$rd" actuallyadditions:shock_suppressor
    charge 20 100 "$rd" 30000 >/dev/null
    line=$(info 20 100 "$rd")
    echo "  far-TNT rig D, charged: $line"
    [ "$(energy_of "$line")" = 30000 ] || fail "rig D's charge did not reach 30,000 FE: $line"
    ctl command "summon minecraft:tnt 34.5 100 $(centre "$rd") {fuse:20s}" >/dev/null
    ctl wait 40
    stone_d=$(ctl blocks 33 100 $((rd - 1)) 35 102 $((rd + 1)) | jq -r '.counts["minecraft:stone"] // 0')
    line=$(info 20 100 "$rd")
    echo "  far-TNT rig D, after the blast: witness stone $stone_d/26; $line"
    [ "$stone_d" -lt 26 ] || fail "rig D's TNT 14 blocks away destroyed no witness stone (stone=$stone_d), so the blast did not happen"
    [ "$(energy_of "$line")" = 30000 ] || fail "the suppressor spent FE on a blast 14 blocks away: $line"

    # Rig E: only 600 FE (two positions). The loop stops after two payments, the buffer
    # empties, and the cube still loses blocks (a 1 FE-per-position cost would spare it all).
    shock_prepare_row "$re"
    shock_build_cube "$re" 0
    ctl wait 10
    expect_block 20 100 "$re" actuallyadditions:shock_suppressor
    charge 20 100 "$re" 600 >/dev/null
    line=$(info 20 100 "$re")
    echo "  underfunded rig E, charged: $line"
    [ "$(energy_of "$line")" = 600 ] || fail "rig E's charge did not reach 600 FE: $line"
    ctl command "summon minecraft:tnt 22.5 100 $(centre "$re") {fuse:20s}" >/dev/null
    ctl wait 40
    IFS=$'\t' read -r stone_e _ <<<"$(shock_cube_counts "$re")"
    line=$(info 20 100 "$re")
    echo "  underfunded rig E, after the blast: cube stone $stone_e/58; $line"
    [ "$stone_e" -lt 58 ] || fail "the 600 FE suppressor spared the whole cube (stone=$stone_e): the per-position cost is not 300 FE"
    [ "$(energy_of "$line")" = 0 ] || fail "the 600 FE suppressor did not spend exactly its two 300 FE payments: $line"
    echo "  the Shock Suppressor (0.2.76): the 30,000 FE rig kept all 56 cube blocks and its cow standing and paid 300 FE per in-range position/entity (D=$diff cube blocks + air + 1 cow = $k), the uncharged and redstone-powered rigs lost blocks and spent nothing, TNT 14 blocks away was never protected, and 600 FE paid for exactly two positions before the cube lost blocks"

    # One frame of the placed suppressor and its protected cube, from the open west face.
    ctl command "tp @s 16.5 100 $(centre "$row") -90 10" >/dev/null
    ctl wait 10
    ctl look-at-block 20 100 "$row" up >/dev/null
    ctl wait 4
    ctl screenshot "$SHOT_DIR/shock-suppressor.png" >/dev/null 2>&1 || true
    echo "  screenshot: shock-suppressor.png (read-open by the agent, never committed)"
}

# The Heat Collector (0.2.77): `TileEntityHeatCollector` (`cd9d9c63`): a 30,000 FE buffer
# (`CustomEnergyStorage(30000, 0, 80)`), `ENERGY_PRODUCE = 40` FE a tick and `BLOCKS_NEEDED = 4`
# over the five counted cells `WorldUtil.getDirectionBySidesInOrder(1..=5)` (DOWN, NORTH, EAST,
# SOUTH, WEST; the cell above is not counted) that hold `#minecraft:lava` fluid or
# `minecraft:magma_block`, and the 38-box `HEAT_COLLECTOR_SHAPE`; the base class's
# `ISharingEnergyProvider` offers a sixth of the buffer to all six neighbours each tick.
# Rig A: 4 horizontal lava sources, air above, obsidian floor -> 40 FE/t to the 30,000 cap.
# Rig B: 3 horizontal lava sources (west cell air, stone-blocked diagonals) -> 0 FE (control).
# Rig C: 4 horizontal lava sources with a Crusher above (the uncounted cell) -> the collector
# stays at its share equilibrium (~200 FE) and the crusher gains exactly 40 FE/t over its t=
# window.
HTCZ=-380
heat_prepare_row() { # heat_prepare_row ROW: load the chunk, obsidian floor, clear air, stand on it
    local row=$1
    ctl command "tp @s 20.5 110 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
    ctl command "fill 12 99 $((row - 8)) 38 99 $((row + 11)) minecraft:obsidian" >/dev/null
    ctl command "fill 12 100 $((row - 8)) 38 106 $((row + 11)) minecraft:air" >/dev/null
    ctl command "tp @s 20.5 100 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
}
heat_lava_cross() { # heat_lava_cross ROW: lava at the four horizontal neighbours of 20,100,ROW
    local row=$1
    ctl command "setblock 19 100 $row minecraft:lava" >/dev/null
    ctl command "setblock 21 100 $row minecraft:lava" >/dev/null
    ctl command "setblock 20 100 $((row - 1)) minecraft:lava" >/dev/null
    ctl command "setblock 20 100 $((row + 1)) minecraft:lava" >/dev/null
}
heat_collector_phase() { # [ROW]: the rig's base z row (default HTCZ; the early SELFTEST run uses a free arena row)
    local row=${1:-$HTCZ}
    local rb=$((row - 20)) rc=$((row - 40))
    local line line1 line2 linec1 linec2 c1 c2 shape
    local t1 t2 tc1 tc2 e1 e2 c1e c2e col_e timer got value
    ctl command "gamemode creative @s" >/dev/null
    ctl command "kill @e[type=!minecraft:player]" >/dev/null
    ctl wait 4

    # Rig A: the four-lava collector with no energy sink; air above, obsidian floor below.
    heat_prepare_row "$row"
    ctl command "setblock 20 100 $row actuallyadditions:heat_collector" >/dev/null
    heat_lava_cross "$row"
    ctl wait 10
    expect_block 20 100 "$row" actuallyadditions:heat_collector
    shape=$(shape_of 20 100 "$row")
    echo "  heat collector shape: $shape"
    # The jar lists 38 Block.box entries (VoxelShapes.HEAT_COLLECTOR_SHAPE); the block entity
    # publishes all 38, and the host's VoxelShape OR-join reports the canonical union as 34 boxes
    # with the same 1,400 voxels and box sum 108.500 (measured in run 53168457413).
    [ "$(shape_boxes_of "$shape")" = 34 ] || fail "the heat collector's collision should be the host's 34-box canonical union of the jar's 38 boxes: $shape"
    [ "$(shape_voxels_of "$shape")" = 1400 ] || fail "the heat collector's collision should cover 1,400 voxels: $shape"
    [ "$(shape_sum_of "$shape")" = "108.500" ] || fail "the heat collector's collision box sum should be 108.500: $shape"
    line=$(info 20 100 "$row")
    echo "  rig A, start: $line"
    [ "$(heat_counted_of "$line")" = 4 ] || fail "rig A's four horizontal lava sources should count 4 of 5 cells: $line"
    line1=$(info 20 100 "$row")
    ctl wait 40 >/dev/null
    line2=$(info 20 100 "$row")
    t1=$(heat_t_of "$line1"); t2=$(heat_t_of "$line2")
    e1=$(energy_of "$line1"); e2=$(energy_of "$line2")
    for value in "$t1" "$t2" "$e1" "$e2"; do
        case "$value" in ''|*[!0-9]*) fail "rig A's info lines did not parse: $line1 -> $line2" ;; esac
    done
    echo "  rig A, window: [$line1] -> [$line2] (energy +$((e2 - e1)) FE over $((t2 - t1)) ticks)"
    if [ "$SELFTEST" = heat-collector ]; then
        [ "$e2" = "$e1" ] || fail "SELFTEST heat-collector: the four-lava Heat Collector made $((e2 - e1)) FE over $((t2 - t1)) ticks (the real assertion: 40 FE/t); the flipped assertion 'it makes no FE' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST heat-collector: the flipped assertion passed (no FE), so it proves nothing"
    fi
    [ "$e1" -gt 0 ] && [ $((e1 % 40)) = 0 ] || fail "the four-lava Heat Collector's buffer should be a positive multiple of 40 FE: $line1"
    [ "$((e2 - e1))" = "$((40 * (t2 - t1)))" ] || fail "the four-lava Heat Collector should make exactly 40 FE/tick: $e1 -> $e2 over $((t2 - t1)) ticks: $line1 -> $line2"
    # Fill to the 30,000 FE cap (750 ticks from empty); the buffer then stops counting/producing.
    for _ in $(seq 1 40); do
        line=$(info 20 100 "$row")
        if [ "$(energy_of "$line")" = 30000 ]; then break; fi
        ctl wait 30 >/dev/null
    done
    echo "  rig A, filled: $line"
    [ "$(energy_of "$line")" = 30000 ] || fail "the four-lava Heat Collector did not reach its 30,000 FE cap: $line"
    ctl wait 40 >/dev/null
    line2=$(info 20 100 "$row")
    echo "  rig A, at the cap 40 ticks later: $line2"
    [ "$(energy_of "$line2")" = 30000 ] || fail "the full Heat Collector changed its buffer (it should stop producing at the cap): $line2"
    timer=$(heat_timer_of "$line2")
    case "$timer" in ''|*[!0-9]*) fail "rig A's timer did not parse: $line2" ;; esac
    [ "$timer" -gt 0 ] && [ "$timer" -lt 1000 ] || fail "the Heat Collector's disappear timer should have climbed while producing (under 1,000): $line2"
    for at in "19 $row" "21 $row" "20 $((row - 1))" "20 $((row + 1))"; do
        set -- $at
        got=$(block_state_of "$1" 100 "$2")
        case "$got" in *"minecraft:lava"*) ;; *) fail "rig A's lava source at $1,100,$2 disappeared before the 1,000-tick roll: $got" ;; esac
    done

    # Rig B: the three-lava control (west cell air): 3 < BLOCKS_NEEDED 4, so no FE and no timer.
    # The two stone diagonals west of the north/south sources keep flowing lava out of the west
    # cell (the flow would otherwise reach it in two steps).
    heat_prepare_row "$rb"
    ctl command "setblock 19 100 $((rb - 1)) minecraft:stone" >/dev/null
    ctl command "setblock 19 100 $((rb + 1)) minecraft:stone" >/dev/null
    ctl command "setblock 20 100 $rb actuallyadditions:heat_collector" >/dev/null
    ctl command "setblock 19 100 $rb minecraft:air" >/dev/null
    ctl command "setblock 21 100 $rb minecraft:lava" >/dev/null
    ctl command "setblock 20 100 $((rb - 1)) minecraft:lava" >/dev/null
    ctl command "setblock 20 100 $((rb + 1)) minecraft:lava" >/dev/null
    ctl wait 10
    expect_block 20 100 "$rb" actuallyadditions:heat_collector
    line=$(info 20 100 "$rb")
    echo "  rig B (three lava, west air): $line"
    [ "$(heat_counted_of "$line")" = 3 ] || fail "rig B's three lava sources should count 3 of 5 cells: $line"
    ctl wait 80 >/dev/null
    line2=$(info 20 100 "$rb")
    echo "  rig B, 80 ticks later: $line2"
    [ "$(energy_of "$line2")" = 0 ] || fail "a Heat Collector with only three counted neighbours made FE: $line2"
    [ "$(heat_timer_of "$line2")" = 0 ] || fail "a Heat Collector with only three counted neighbours advanced its timer: $line2"

    # Rig C: the sharing rig: four horizontal lava sources and a Crusher above (the uncounted
    # cell), so the collector still makes 40 FE/t and shares a sixth of its buffer to the
    # crusher every tick; the collector stays around 200 FE and the crusher gains 40 FE/t.
    heat_prepare_row "$rc"
    ctl command "setblock 20 100 $rc actuallyadditions:heat_collector" >/dev/null
    ctl command "setblock 20 101 $rc actuallyadditions:crusher" >/dev/null
    heat_lava_cross "$rc"
    ctl wait 10
    expect_block 20 100 "$rc" actuallyadditions:heat_collector
    expect_block 20 101 "$rc" actuallyadditions:crusher
    line=$(info 20 100 "$rc")
    echo "  rig C, start: $line"
    [ "$(heat_counted_of "$line")" = 4 ] || fail "rig C's four horizontal lava sources should count 4 of 5 cells (the crusher above is not counted): $line"
    # Let the collector reach its share equilibrium (~200 FE) before the measured window.
    ctl wait 60 >/dev/null
    linec1=$(info 20 100 "$rc")
    c1=$(info 20 101 "$rc")
    ctl wait 40 >/dev/null
    linec2=$(info 20 100 "$rc")
    c2=$(info 20 101 "$rc")
    tc1=$(heat_t_of "$c1"); tc2=$(heat_t_of "$c2")
    c1e=$(energy_of "$c1"); c2e=$(energy_of "$c2")
    col_e=$(energy_of "$linec2")
    echo "  rig C, collector window: [$linec1] -> [$linec2]"
    echo "  rig C, crusher window: [$c1] -> [$c2]"
    for value in "$tc1" "$tc2" "$c1e" "$c2e" "$col_e"; do
        case "$value" in ''|*[!0-9]*) fail "rig C's info lines did not parse: $linec1 -> $linec2 | $c1 -> $c2" ;; esac
    done
    [ "$col_e" -ge 180 ] && [ "$col_e" -le 260 ] || fail "the sharing Heat Collector should hold its sixth-share equilibrium near 200 FE: $linec2"
    [ "$c2e" -gt "$c1e" ] || fail "the crusher above the Heat Collector did not receive its shared FE: $c1 -> $c2"
    [ "$((c2e - c1e))" = "$((40 * (tc2 - tc1)))" ] || fail "the crusher above the Heat Collector should gain exactly 40 FE/tick (a sixth of the buffer shared each tick): $c1e -> $c2e over $((tc2 - tc1)) ticks"
    echo "  the Heat Collector (0.2.77): the four-lava rig made exactly 40 FE/tick and filled to 30,000 FE (timer $timer/1000), the three-lava control made 0 FE with timer 0, and the sharing rig held the collector near 200 FE while the Crusher above gained exactly 40 FE/tick"

    # One frame of the four-lava collector rig from the open south-west side.
    ctl command "tp @s 16.5 100 $(centre "$((row + 3))")" >/dev/null
    ctl wait 10
    ctl look-at-block 20 100 "$row" up >/dev/null
    ctl wait 4
    ctl screenshot "$SHOT_DIR/heat-collector.png" >/dev/null 2>&1 || true
    echo "  screenshot: heat-collector.png (read-open by the agent, never committed)"
}

# The Leaf Generator (0.2.78): `TileEntityLeafGenerator` (`cd9d9c63`): a 35,000 FE buffer
# (`CustomEnergyStorage(35000, 0, 450)`), no slots, `LEAF_GENERATOR_COOLDOWN = 5` (five idle
# ticks, one leaf every sixth tick), `LEAF_GENERATOR_CF_PER_LEAF = 300`, `LEAF_GENERATOR_AREA =
# 7` (the documented 7x7x7 cube, +/-3; upstream's raw `pos.offset(-range..=range)` would be
# 15x15x15), the `#minecraft:leaves` pick and break to air, and the base class's
# `ISharingEnergyProvider` (a sixth of the buffer to all six neighbours each tick, capped by the
# 450 FE extract a call).
# Rig A: six oak leaves in the cube, no sink -> 1800/35000 FE (6 x 300) and the leaves gone.
# Rig B: a redstone block beside it freezes the counter and the leaves; removing it resumes.
# Rig C: six leaves and a Crusher above -> the generator drains to 0 and the Crusher holds 1800.
# Rig D: five leaves at +/-4 (outside the 7x7x7 cube, inside upstream's buggy +/-7 scan) stay.
# Rig E: a stone-only 7x7x7 box makes 0 FE.
# Rig F: a full leaf cube stops at 34,800 FE (116 leaves; 300 FE no longer fits) with 79 left.
# Rig G: a broken generator keeps its FE on its item and comes back with it.
LGZ=-440
leaf_prepare_row() { # leaf_prepare_row ROW: load the chunk, stone floor, clear air, stand on it
    local row=$1
    ctl command "tp @s 20.5 110 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
    ctl command "fill 10 99 $((row - 10)) 30 99 $((row + 10)) minecraft:stone" >/dev/null
    ctl command "fill 10 100 $((row - 10)) 30 108 $((row + 10)) minecraft:air" >/dev/null
    ctl command "tp @s 20.5 100 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
}
leaf_generator_phase() { # [ROW]: the rig's base z row (default LGZ; the early SELFTEST run uses a free arena row)
    local row=${1:-$LGZ}
    local rb=$((row - 20)) rc=$((row - 40)) rd=$((row - 60))
    local re=$((row - 80)) rf=$((row - 100)) rg=$((row - 120))
    local line line2 e leaves before after placed drop held
    ctl command "gamemode creative @s" >/dev/null
    ctl command "kill @e[type=!minecraft:player]" >/dev/null
    ctl wait 4

    # Rig A: six oak leaves inside the 7x7x7 cube, no energy sink.
    leaf_prepare_row "$row"
    for at in "17 100 $row" "23 100 $row" "20 100 $((row - 3))" "20 100 $((row + 3))" "20 103 $row" "17 103 $((row - 3))"; do
        set -- $at
        ctl command "setblock $1 $2 $3 minecraft:oak_leaves[persistent=true]" >/dev/null
    done
    ctl command "setblock 20 100 $row actuallyadditions:leaf_generator" >/dev/null
    ctl wait 6
    expect_block 20 100 "$row" actuallyadditions:leaf_generator
    line=$(info 20 100 "$row")
    echo "  rig A, start: $line"
    for _ in $(seq 1 30); do
        line=$(info 20 100 "$row")
        [ "$(leaf_leaves_of "$line")" = 0 ] && break
        ctl wait 8 >/dev/null
    done
    leaves=$(leaf_leaves_of "$line")
    e=$(energy_of "$line")
    echo "  rig A, after six leaves: $line"
    if [ "$SELFTEST" = leaf-generator ]; then
        [ "$e" = 0 ] && [ "$leaves" = 6 ] || fail "SELFTEST leaf-generator: the Leaf Generator consumed $((6 - leaves)) leaves and made $e FE (the real assertion: 300 FE per leaf); the flipped assertion 'it consumes no leaves and makes no FE' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST leaf-generator: the flipped assertion passed (no leaves consumed, 0 FE), so it proves nothing"
    fi
    [ "$leaves" = 0 ] || fail "rig A's six leaves were not all harvested: $line"
    [ "$e" = 1800 ] || fail "rig A should hold 1800/35000 FE (six leaves x 300): $line"
    for at in "17 100 $row" "23 100 $row" "20 100 $((row - 3))" "20 100 $((row + 3))" "20 103 $row" "17 103 $((row - 3))"; do
        set -- $at
        expect_air "$1" "$2" "$3"
    done

    # Rig B: a redstone block beside the generator freezes it; removing it resumes.
    leaf_prepare_row "$rb"
    for at in "17 100 $rb" "23 100 $rb" "20 100 $((rb - 3))"; do
        set -- $at
        ctl command "setblock $1 $2 $3 minecraft:oak_leaves[persistent=true]" >/dev/null
    done
    ctl command "setblock 19 100 $rb minecraft:redstone_block" >/dev/null
    ctl command "setblock 20 100 $rb actuallyadditions:leaf_generator" >/dev/null
    ctl wait 40
    expect_block 20 100 "$rb" actuallyadditions:leaf_generator
    line=$(info 20 100 "$rb")
    echo "  rig B, powered 40 ticks: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a redstone-powered Leaf Generator made FE: $line"
    [ "$(leaf_leaves_of "$line")" = 3 ] || fail "a redstone-powered Leaf Generator took a leaf: $line"
    [ "$(leaf_cooldown_of "$line")" = 0 ] || fail "a redstone-powered Leaf Generator advanced its counter: $line"
    for at in "17 100 $rb" "23 100 $rb" "20 100 $((rb - 3))"; do
        set -- $at
        expect_block "$1" "$2" "$3" minecraft:oak_leaves
    done
    ctl command "setblock 19 100 $rb minecraft:air" >/dev/null
    for _ in $(seq 1 30); do
        line=$(info 20 100 "$rb")
        [ "$(leaf_leaves_of "$line")" = 0 ] && break
        ctl wait 8 >/dev/null
    done
    echo "  rig B, unpowered: $line"
    [ "$(leaf_leaves_of "$line")" = 0 ] || fail "the unpowered Leaf Generator did not resume harvesting: $line"
    [ "$(energy_of "$line")" = 900 ] || fail "rig B should hold 900/35000 FE (three leaves x 300): $line"

    # Rig C: six leaves and a Crusher above: the generator shares its FE away and the Crusher
    # holds the whole 1800 FE (conservation).
    leaf_prepare_row "$rc"
    for at in "17 100 $rc" "23 100 $rc" "20 100 $((rc - 3))" "20 100 $((rc + 3))" "17 103 $rc" "23 103 $rc"; do
        set -- $at
        ctl command "setblock $1 $2 $3 minecraft:oak_leaves[persistent=true]" >/dev/null
    done
    ctl command "setblock 20 101 $rc actuallyadditions:crusher" >/dev/null
    ctl command "setblock 20 100 $rc actuallyadditions:leaf_generator" >/dev/null
    ctl wait 6
    expect_block 20 100 "$rc" actuallyadditions:leaf_generator
    expect_block 20 101 "$rc" actuallyadditions:crusher
    for _ in $(seq 1 30); do
        line=$(info 20 100 "$rc")
        [ "$(leaf_leaves_of "$line")" = 0 ] && break
        ctl wait 8 >/dev/null
    done
    [ "$(leaf_leaves_of "$line")" = 0 ] || fail "rig C's six leaves were not all harvested: $line"
    for _ in $(seq 1 20); do
        line=$(info 20 100 "$rc")
        [ "$(energy_of "$line")" = 0 ] && break
        ctl wait 8 >/dev/null
    done
    line2=$(info 20 101 "$rc")
    echo "  rig C, generator: $line"
    echo "  rig C, crusher above: $line2"
    [ "$(energy_of "$line")" = 0 ] || fail "the sharing Leaf Generator should drain its buffer into the Crusher: $line"
    [ "$(energy_of "$line2")" = 1800 ] || fail "the Crusher above the Leaf Generator should hold the whole 1800 FE (six leaves x 300): $line2"

    # Rig D: five leaves at +/-4 (outside the documented 7x7x7 cube, inside upstream's raw +/-7
    # scan): none is taken and the buffer stays 0 (the defect fix).
    leaf_prepare_row "$rd"
    for at in "20 100 $((rd - 4))" "20 100 $((rd + 4))" "16 100 $rd" "24 100 $rd" "20 104 $rd"; do
        set -- $at
        ctl command "setblock $1 $2 $3 minecraft:oak_leaves[persistent=true]" >/dev/null
    done
    ctl command "setblock 20 100 $rd actuallyadditions:leaf_generator" >/dev/null
    ctl wait 50
    line=$(info 20 100 "$rd")
    echo "  rig D (leaves only at +/-4): $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the Leaf Generator harvested a leaf outside its 7x7x7 cube: $line"
    [ "$(leaf_leaves_of "$line")" = 0 ] || fail "rig D's info should count no leaves inside the cube: $line"
    for at in "20 100 $((rd - 4))" "20 100 $((rd + 4))" "16 100 $rd" "24 100 $rd" "20 104 $rd"; do
        set -- $at
        expect_block "$1" "$2" "$3" minecraft:oak_leaves
    done
    # One frame of rig D from the side: the generator standing among the five untouched leaves
    # at +/-4 (the 7x7x7 boundary that keeps them). Same 5-block stance as the heat rig
    # (look-at-block fails beyond reach: 16.5,100,row+3.5 worked in run 53190516724).
    ctl command "tp @s 16.5 100 $(centre "$((rd + 3))")" >/dev/null
    ctl wait 10
    ctl look-at-block 20 100 "$rd" up >/dev/null
    ctl wait 4
    ctl screenshot "$SHOT_DIR/leaf-generator.png" >/dev/null 2>&1 || true
    echo "  screenshot: leaf-generator.png (read-open by the agent, never committed)"

    # Rig E: a stone-only 7x7x7 box makes 0 FE and loses no stone.
    leaf_prepare_row "$re"
    ctl command "fill 17 100 $((re - 3)) 23 103 $((re + 3)) minecraft:stone" >/dev/null
    ctl command "setblock 20 100 $re actuallyadditions:leaf_generator" >/dev/null
    ctl wait 50
    line=$(info 20 100 "$re")
    echo "  rig E (stone-only box): $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a Leaf Generator in a stone-only box made FE: $line"
    expect_block 17 100 "$re" minecraft:stone
    expect_block 23 103 "$((re + 3))" minecraft:stone

    # Rig F: a full leaf cube stops at 34,800 FE: 116 leaves x 300 fit under the 35,000 cap
    # (300 more would pass it), so 79 of the 195 leaves stay and the buffer stops growing.
    leaf_prepare_row "$rf"
    ctl command "fill 17 100 $((rf - 3)) 23 103 $((rf + 3)) minecraft:oak_leaves[persistent=true]" >/dev/null
    ctl command "setblock 20 100 $rf actuallyadditions:leaf_generator" >/dev/null
    ctl wait 6
    line=""
    for _ in $(seq 1 90); do
        line=$(info 20 100 "$rf")
        [ "$(energy_of "$line")" = 34800 ] && break
        ctl wait 12 >/dev/null
    done
    echo "  rig F, at the room gate: $line"
    [ "$(energy_of "$line")" = 34800 ] || fail "the full leaf cube should stop at 34,800 FE (116 leaves; 300 more would pass the 35,000 cap): $line"
    [ "$(leaf_leaves_of "$line")" = 79 ] || fail "rig F should have 79 of 195 leaves left (116 x 300 = 34,800 FE): $line"
    ctl wait 40
    line2=$(info 20 100 "$rf")
    echo "  rig F, 40 ticks later: $line2"
    [ "$(energy_of "$line2")" = 34800 ] || fail "the Leaf Generator passed its room gate (34,800 FE, 200 room < 300): $line2"
    [ "$(leaf_leaves_of "$line2")" = 79 ] || fail "the Leaf Generator took a leaf with only 200 FE of room: $line2"

    # Rig G: a broken Leaf Generator keeps its FE on its item (upstream's dropKeepEnergy) and
    # comes back with it when placed again; a fresh machine reads 0.
    leaf_prepare_row "$rg"
    ctl command "setblock 17 100 $rg minecraft:oak_leaves[persistent=true]" >/dev/null
    ctl command "setblock 23 100 $rg minecraft:oak_leaves[persistent=true]" >/dev/null
    ctl command "setblock 20 100 $rg actuallyadditions:leaf_generator" >/dev/null
    for _ in $(seq 1 30); do
        line=$(info 20 100 "$rg")
        [ "$(leaf_leaves_of "$line")" = 0 ] && break
        ctl wait 8 >/dev/null
    done
    echo "  rig G, before the break: $line"
    before=$(energy_of "$line")
    [ "$before" = 600 ] || fail "rig G should hold 600/35000 FE before the break (two leaves): $line"
    # A raw `ctl tp` across the generator cell trips the server's moved-wrongly collision
    # check and pulls the player back (run 53216820122); stand_at uses the server /tp and
    # asserts the stance. The inventory is cleared so the pickup lands in the hotbar.
    ctl command "clear @s" >/dev/null
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    stand_at 20.5 100 "$(centre "$((rg - 3))")"
    BREAK=$(ctl break 20 100 "$rg" --timeout 60) || fail "the charged Leaf Generator did not break"
    echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$BREAK")"
    ctl wait 30
    GONE=$(block_state_of 20 100 "$rg")
    [ "$GONE" = "minecraft:air" ] || fail "the Leaf Generator was not broken ($GONE)"
    jq -e '((.drops["actuallyadditions:leaf_generator"] // 0) + (.picked_up["actuallyadditions:leaf_generator"] // 0)) >= 1' \
        <<<"$BREAK" >/dev/null || fail "the broken Leaf Generator did not drop itself: $BREAK"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
    stand_at 20.5 100 "$(centre "$rg")"
    ctl wait 40
    for _ in 1 2 3; do
        ctl select actuallyadditions:leaf_generator >/dev/null 2>&1 && break
        drop=$(ctl entities 12 item | jq -r '[.entities[] | select(.item.item == "actuallyadditions:leaf_generator") | .position] | first // empty | @csv')
        [ -n "$drop" ] || break
        echo "  the drop lies at $drop"
        IFS=, read -r dx dy dz <<<"$drop"
        ctl tp "$dx" "$dy" "$dz" >/dev/null
        ctl wait 20
    done
    held=$(ctl inventory | jq -r '.held.item // empty')
    echo "  held after the walk: ${held:-none}"
    [ "$held" = "actuallyadditions:leaf_generator" ] || fail "the broken Leaf Generator was not picked up: $(ctl inventory | jq -c '.counts')"
    stand_at 20.5 100 "$(centre "$((rg + 2))")"
    ctl place 20 100 "$rg" >/dev/null || fail "the Leaf Generator could not be placed again"
    ctl wait 10
    expect_block 20 100 "$rg" actuallyadditions:leaf_generator
    after=$(energy_of "$(info 20 100 "$rg")")
    echo "  rig G, after placing it again: $after FE (was $before)"
    [ "$after" = "$before" ] || fail "the broken Leaf Generator lost its FE on its item ($before -> $after)"
    ctl command "setblock 22 100 $rg actuallyadditions:leaf_generator" >/dev/null
    ctl wait 8
    line=$(info 22 100 "$rg")
    [ "$(energy_of "$line")" = 0 ] || fail "a fresh Leaf Generator has FE: $line"
    echo "  the Leaf Generator (0.2.78): six leaves in the 7x7x7 cube made 1800/35000 FE and are gone, a redstone block froze it at 0 FE and it resumed at 900 FE once removed, a Crusher above received the whole 1800 FE while the generator drained to 0, five leaves at +/-4 and a stone-only box made 0 FE with every block standing, the full cube stopped at 34,800 FE with 79 leaves left, and a broken generator kept its 600 FE on its item"
}

# The Bio Reactor (0.2.79): `TileEntityBioReactor` (`cd9d9c63`): eight slots, a 200,000 FE buffer
# (`CustomEnergyStorage(200000, 0, 800)`), `producePerTick = (amount * 2)^2`,
# `maxBurnTime = 200 - (int) 1.8^amount`, one item from each occupied slot holding a valid
# organic fuel type not already counted (`Food` component or a bonemealable block item), the
# `ISharingEnergyProvider` sixth to all six neighbours each tick, and comparator
# `floor(FE / 200000 * 15)`.
# Rig A: three foods (bread, carrot, apple; 2 each) loaded beside a redstone block, then freed:
#        36 FE/t for 195 ticks, each stack shrinks by one on ignition, 36 * (195 - burn) FE at
#        any tick, the window delta 36 * (t2 - t1), both charges to 14,040 FE, comparator 1.
# Rig B: one bread: 4 FE/t for 199 ticks = 796 FE.
# Rig C: a redstone block freezes refuelling (foods untouched, 0 FE); removing it resumes.
# Rig D: a stone click is refused and a seeded stone and stick are never taken (0 FE).
# Rig E: three foods and a Crusher above: the whole 7,020 FE ends in the Crusher.
BZ=-580
bio_prepare_row() { # bio_prepare_row ROW: load the chunk, stone floor, clear air, stand on it
    local row=$1
    ctl command "tp @s 20.5 110 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
    ctl command "fill 10 99 $((row - 10)) 30 99 $((row + 10)) minecraft:stone" >/dev/null
    ctl command "fill 10 100 $((row - 10)) 30 108 $((row + 10)) minecraft:air" >/dev/null
    ctl command "tp @s 20.5 100 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
}
bio_reactor_phase() { # [ROW]: the rig's base z row (default BZ; the early SELFTEST run uses a free arena row)
    local row=${1:-$BZ}
    local rb=$((row - 20)) rc=$((row - 40)) rd=$((row - 60)) re=$((row - 80))
    local line line1 line2 b1 b2 p1 e1 e2 t1 t2 signal
    ctl command "gamemode creative @s" >/dev/null
    ctl command "kill @e[type=!minecraft:player]" >/dev/null
    ctl wait 4

    # Rig A: three distinct foods (bread, carrot, apple; 2 each) loaded while a redstone block
    # beside the reactor holds refuelling, then the block is removed and all three are counted.
    bio_prepare_row "$row"
    ctl command "setblock 20 100 $row actuallyadditions:bio_reactor" >/dev/null
    ctl command "setblock 21 100 $row minecraft:redstone_block" >/dev/null
    ctl wait 6
    expect_block 20 100 "$row" actuallyadditions:bio_reactor
    feed 20 100 "$row" minecraft:bread 2
    feed 20 100 "$row" minecraft:carrot 2
    feed 20 100 "$row" minecraft:apple 2
    line=$(info 20 100 "$row")
    echo "  rig A, powered and loaded: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a redstone-powered Bio Reactor made FE: $line"
    [ "$(burning_of "$line")" = 0 ] || fail "a redstone-powered Bio Reactor took fuel: $line"
    [ "$(bio_slots_of "$line")" = "minecraft:bread x2 | minecraft:carrot x2 | minecraft:apple x2 | empty | empty | empty | empty | empty" ] \
        || fail "the three foods were not in slots 0..2: $line"
    ctl command "setblock 21 100 $row minecraft:air" >/dev/null
    ctl wait 20 >/dev/null
    line1=$(info 20 100 "$row")
    echo "  rig A, burning: $line1"
    e1=$(energy_of "$line1"); b1=$(burning_of "$line1"); p1=$(bio_produce_of "$line1")
    for value in "$e1" "$b1" "$p1"; do
        case "$value" in ''|*[!0-9]*) fail "rig A's info line did not parse: $line1" ;; esac
    done
    [ "$(burn_max_of "$line1")" = 195 ] || fail "three distinct foods should set maxBurnTime 195: $line1"
    [ "$p1" = 36 ] || fail "three distinct foods should set producePerTick 36: $line1"
    if [ "$SELFTEST" = bio-reactor ]; then
        [ "$e1" = 0 ] && [ "$b1" = 195 ] || fail "SELFTEST bio-reactor: the three-food Bio Reactor made $e1 FE and burned $((195 - b1)) ticks at $p1 FE/t (the real assertion: 36 FE/t for 195 ticks); the flipped assertion 'it makes no FE' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST bio-reactor: the flipped assertion passed (no FE, no burn), so it proves nothing"
    fi
    [ "$e1" = "$((36 * (195 - b1)))" ] || fail "the three-food Bio Reactor should hold 36 * (195 - burn) FE: $line1"
    [ "$(bio_slots_of "$line1")" = "minecraft:bread x1 | minecraft:carrot x1 | minecraft:apple x1 | empty | empty | empty | empty | empty" ] \
        || fail "the three food stacks should each have shrunk by one: $line1"
    ctl wait 30 >/dev/null
    line2=$(info 20 100 "$row")
    echo "  rig A, window: [$line1] -> [$line2]"
    e2=$(energy_of "$line2"); b2=$(burning_of "$line2"); t1=$(bio_t_of "$line1"); t2=$(bio_t_of "$line2")
    for value in "$e2" "$b2" "$t1" "$t2"; do
        case "$value" in ''|*[!0-9]*) fail "rig A's window lines did not parse: $line1 -> $line2" ;; esac
    done
    [ "$t2" -gt "$t1" ] || fail "rig A's tick window did not advance: $t1 -> $t2"
    [ "$((e2 - e1))" = "$((36 * (t2 - t1)))" ] || fail "the three-food Bio Reactor should make exactly 36 FE/tick: $e1 -> $e2 over $((t2 - t1)) ticks: $line1 -> $line2"
    [ "$e2" = "$((36 * (195 - b2)))" ] || fail "the three-food Bio Reactor broke its 36 * (195 - burn) invariant: $line2"
    # The comparator reads floor(14040 / 200000 * 15) = 1; the wire in front of it carries that.
    # Place it while the reactor still burns so the 0 -> 1 step at 13,334 FE wakes the comparator.
    ctl command "setblock 21 100 $row minecraft:comparator[facing=west]" >/dev/null
    ctl command "setblock 22 100 $row minecraft:redstone_wire" >/dev/null
    # Both 195-tick charges (two foods of each type) burn to 36 * 195 * 2 = 14,040 FE.
    line=""
    for _ in $(seq 1 40); do
        line=$(info 20 100 "$row")
        [ "$(energy_of "$line")" = 14040 ] && [ "$(burning_of "$line")" = 0 ] && break
        ctl wait 30 >/dev/null
    done
    echo "  rig A, burned out: $line"
    [ "$(energy_of "$line")" = 14040 ] || fail "two three-food charges should make 14,040 FE (2 x 36 x 195): $line"
    [ "$(burning_of "$line")" = 0 ] || fail "the Bio Reactor still burns with every slot empty: $line"
    [ "$(bio_produce_of "$line")" = 0 ] || fail "the idle Bio Reactor kept a produce rate: $line"
    [ "$(bio_slots_of "$line")" = "empty | empty | empty | empty | empty | empty | empty | empty" ] \
        || fail "the six foods were not all consumed: $line"
    ctl wait 20 >/dev/null
    line=$(info 20 100 "$row")
    signal=$(comparator_power 22 100 "$row")
    echo "  rig A, comparator: info [$line] wire power $signal"
    [ "$(bio_comparator_of "$line")" = 1 ] || fail "a 14,040 FE Bio Reactor should report comparator 1: $line"
    [ "$signal" = 1 ] || fail "a wire in front of the Bio Reactor's comparator should read power 1, got '$signal'"
    # One frame from the north (the model's front face) showing the reactor and its comparator.
    ctl command "tp @s 20.5 100 $(centre "$((row - 3))")" >/dev/null
    ctl wait 10
    ctl look-at-block 20 100 "$row" up >/dev/null
    ctl wait 4
    ctl screenshot "$SHOT_DIR/bio-reactor.png" >/dev/null 2>&1 || true
    echo "  screenshot: bio-reactor.png (read-open by the agent, never committed)"

    # Rig B: one bread: 4 FE/t for 199 ticks = 796 FE.
    bio_prepare_row "$rb"
    ctl command "setblock 20 100 $rb actuallyadditions:bio_reactor" >/dev/null
    ctl command "setblock 21 100 $rb minecraft:redstone_block" >/dev/null
    ctl wait 6
    feed 20 100 "$rb" minecraft:bread 1
    line=$(info 20 100 "$rb")
    [ "$(bio_slots_of "$line")" = "minecraft:bread x1 | empty | empty | empty | empty | empty | empty | empty" ] \
        || fail "rig B's one bread was not in slot 0: $line"
    ctl command "setblock 21 100 $rb minecraft:air" >/dev/null
    ctl wait 10 >/dev/null
    line1=$(info 20 100 "$rb")
    echo "  rig B, one bread: $line1"
    e1=$(energy_of "$line1"); b1=$(burning_of "$line1")
    [ "$(burn_max_of "$line1")" = 199 ] || fail "one fuel type should set maxBurnTime 199: $line1"
    [ "$(bio_produce_of "$line1")" = 4 ] || fail "one fuel type should set producePerTick 4: $line1"
    [ "$e1" = "$((4 * (199 - b1)))" ] || fail "the one-bread Bio Reactor should hold 4 * (199 - burn) FE: $line1"
    [ "$(bio_slots_of "$line1")" = "empty | empty | empty | empty | empty | empty | empty | empty" ] \
        || fail "the one bread was not consumed on ignition: $line1"
    ctl wait 30 >/dev/null
    line2=$(info 20 100 "$rb")
    echo "  rig B, window: [$line1] -> [$line2]"
    e2=$(energy_of "$line2"); t1=$(bio_t_of "$line1"); t2=$(bio_t_of "$line2")
    [ "$((e2 - e1))" = "$((4 * (t2 - t1)))" ] || fail "the one-bread Bio Reactor should make exactly 4 FE/tick: $e1 -> $e2 over $((t2 - t1)) ticks"
    line=""
    for _ in $(seq 1 30); do
        line=$(info 20 100 "$rb")
        [ "$(energy_of "$line")" = 796 ] && break
        ctl wait 30 >/dev/null
    done
    echo "  rig B, burned out: $line"
    [ "$(energy_of "$line")" = 796 ] || fail "one bread should burn to 4 x 199 = 796 FE: $line"

    # Rig C: a redstone block freezes refuelling (0 FE, the three foods standing); removing it
    # resumes the burn.
    bio_prepare_row "$rc"
    ctl command "setblock 20 100 $rc actuallyadditions:bio_reactor" >/dev/null
    ctl command "setblock 21 100 $rc minecraft:redstone_block" >/dev/null
    ctl wait 6
    feed 20 100 "$rc" minecraft:bread 1
    feed 20 100 "$rc" minecraft:carrot 1
    feed 20 100 "$rc" minecraft:apple 1
    ctl wait 40 >/dev/null
    line=$(info 20 100 "$rc")
    echo "  rig C, powered 40 ticks: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a redstone-powered Bio Reactor made FE: $line"
    [ "$(burning_of "$line")" = 0 ] || fail "a redstone-powered Bio Reactor burned fuel: $line"
    [ "$(bio_slots_of "$line")" = "minecraft:bread x1 | minecraft:carrot x1 | minecraft:apple x1 | empty | empty | empty | empty | empty" ] \
        || fail "a redstone-powered Bio Reactor consumed its foods: $line"
    ctl command "setblock 21 100 $rc minecraft:air" >/dev/null
    ctl wait 10 >/dev/null
    line=$(info 20 100 "$rc")
    echo "  rig C, unpowered: $line"
    [ "$(bio_produce_of "$line")" = 36 ] || fail "the unpowered Bio Reactor did not resume with three foods: $line"
    [ "$(energy_of "$line")" -gt 0 ] || fail "the unpowered Bio Reactor made no FE: $line"
    [ "$(bio_slots_of "$line")" = "empty | empty | empty | empty | empty | empty | empty | empty" ] \
        || fail "the unpowered Bio Reactor did not consume its foods: $line"

    # Rig D: a stone click is refused (not placed, not taken) and a seeded stone and stick are
    # never organic fuel: 0 FE, both stacks standing.
    bio_prepare_row "$rd"
    ctl command "setblock 20 100 $rd actuallyadditions:bio_reactor" >/dev/null
    ctl wait 6
    feed 20 100 "$rd" minecraft:stone 1
    expect_block 20 100 "$rd" actuallyadditions:bio_reactor
    line=$(info 20 100 "$rd")
    [ "$(bio_slots_of "$line")" = "empty | empty | empty | empty | empty | empty | empty | empty" ] \
        || fail "the stone click was inserted into the Bio Reactor: $line"
    ctl command "item replace block 20 100 $rd container.0 with minecraft:stone 1" >/dev/null
    ctl command "item replace block 20 100 $rd container.1 with minecraft:stick 1" >/dev/null
    ctl wait 40 >/dev/null
    line=$(info 20 100 "$rd")
    echo "  rig D (stone and stick): $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a Bio Reactor with only stone and a stick made FE: $line"
    [ "$(burning_of "$line")" = 0 ] || fail "a Bio Reactor with only stone and a stick took fuel: $line"
    [ "$(bio_slots_of "$line")" = "minecraft:stone x1 | minecraft:stick x1 | empty | empty | empty | empty | empty | empty" ] \
        || fail "the stone and stick were taken by the Bio Reactor: $line"

    # Rig E: three foods and a Crusher above: the reactor shares its FE away and the Crusher
    # holds the whole 36 x 195 = 7,020 FE (energy conserved).
    bio_prepare_row "$re"
    ctl command "setblock 20 100 $re actuallyadditions:bio_reactor" >/dev/null
    ctl command "setblock 21 100 $re minecraft:redstone_block" >/dev/null
    ctl command "setblock 20 101 $re actuallyadditions:crusher" >/dev/null
    ctl wait 6
    expect_block 20 100 "$re" actuallyadditions:bio_reactor
    expect_block 20 101 "$re" actuallyadditions:crusher
    # Seed the three foods into slots 0..2 while the redstone block holds refuelling (the
    # Crusher above covers the reactor's top face, so a right-click look-at has no clear
    # target there; the mod-container route is the same one rig D proves for the non-fuels).
    ctl command "item replace block 20 100 $re container.0 with minecraft:bread 1" >/dev/null
    ctl command "item replace block 20 100 $re container.1 with minecraft:carrot 1" >/dev/null
    ctl command "item replace block 20 100 $re container.2 with minecraft:apple 1" >/dev/null
    ctl command "setblock 21 100 $re minecraft:air" >/dev/null
    line=""
    for _ in $(seq 1 40); do
        line=$(info 20 100 "$re")
        line2=$(info 20 101 "$re")
        [ "$(energy_of "$line")" = 0 ] && [ "$(energy_of "$line2")" = 7020 ] && break
        ctl wait 30 >/dev/null
    done
    echo "  rig E, reactor: $line"
    echo "  rig E, crusher above: $line2"
    [ "$(energy_of "$line")" = 0 ] || fail "the sharing Bio Reactor should drain its buffer into the Crusher: $line"
    [ "$(energy_of "$line2")" = 7020 ] || fail "the Crusher above the Bio Reactor should hold the whole 7,020 FE (36 x 195): $line2"
    echo "  the Bio Reactor (0.2.79): three distinct foods made exactly 36 FE/tick over its t= window (36 * (195 - burn) at every tick) with each stack shrunk by one, two charges burned to 14,040 FE with comparator 1, one bread made 4 FE/t for 199 ticks (796 FE), a redstone block froze it at 0 FE with the foods standing and it resumed once removed, stone and stick made 0 FE and were never taken, and a Crusher above received the whole 7,020 FE while the reactor drained to 0"
}

# The Firework Box (slice 80 / 0.2.80, `TileEntityFireworkBox`, `BlockFireworkBox`): a
# 20,000 FE buffer (200 FE a call in, none out) and a 100-tick timer (`timeUntilNextFirework`:
# 0 loads 100, the 100th decrement fires) that, with at least 500 FE, spawns a
# `minecraft:firework_rocket` at y+1 within `areaOfEffect = 2` of the box carrying a generated
# `minecraft:fireworks` component (1..4 explosions of 1..5 dye colours, trail/flicker at
# 0.65/0.25, the weighted `small_ball` shape, flight duration 1) and extracts 500 FE. A held
# redstone signal freezes the timer; a redstone-torch click flips pulse mode, where the timer
# never runs and each rising edge fires exactly one shot (`activateOnPulse`). `ctl entities`
# does not list rockets at this pin, so the rocket entity is read with `data get entity`.
FWBZ=-680
fw_prepare_row() { # fw_prepare_row ROW: load the chunk, stone floor, clear air, stand on it
    local row=$1
    ctl command "tp @s 20.5 110 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
    ctl command "fill 10 99 $((row - 10)) 30 99 $((row + 10)) minecraft:stone" >/dev/null
    ctl command "fill 10 100 $((row - 10)) 30 122 $((row + 10)) minecraft:air" >/dev/null
    ctl command "tp @s 20.5 100 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
}
# fw_click_with ITEM X Y Z: stand beside the box and right-click its top face with ITEM in hand
# (the player's own click, as `click_with` does for the reconstructor).
fw_click_with() { # fw_click_with ITEM X Y Z
    ctl command "execute in minecraft:overworld run tp @s $2.5 100 $(( $4 - 2 )).5" >/dev/null
    ctl wait 6
    ctl command "item replace entity @s hotbar.0 with $1 1" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block "$2" "$3" "$4" up >/dev/null
    ctl wait 2
    ctl interact "$2" "$3" "$4" >/dev/null 2>&1 || true
    ctl wait 4
}
# The Firework Box's parsed fields: timer T/100, shots N, mode Pulse|Deactivation, powered on|off.
fw_timer_of() { sed -nE 's/.*timer ([0-9]+)\/[0-9]+,.*/\1/p' <<<"$1"; }
fw_shots_of() { sed -nE 's/.*shots ([0-9]+),.*/\1/p' <<<"$1"; }
fw_mode_of() { sed -nE 's/.*mode (Pulse|Deactivation),.*/\1/p' <<<"$1"; }
fw_powered_of() { sed -nE 's/.*powered (on|off),.*/\1/p' <<<"$1"; }
# fw_catch_rocket TRIES: poll for a live `minecraft:firework_rocket` entity (2 ticks between
# polls) and print its `data get entity` reply. A flight-1 rocket lives LifeTime 20..31 ticks.
fw_catch_rocket() { # fw_catch_rocket TRIES
    local tries=${1:-120} reply=""
    for _ in $(seq 1 "$tries"); do
        reply=$(ctl command "data get entity @e[type=minecraft:firework_rocket,limit=1,sort=nearest]" 2>&1 || true)
        case "$reply" in
            *"following entity data"*)
                echo "$reply"
                return 0
                ;;
        esac
        ctl wait 2 >/dev/null
    done
    echo "$reply"
    return 1
}
# fw_rocket_pos REPLY: the rocket's Pos as "x y z" (the pretty-printed NBT has
# `Pos: [20.5d, 101.0d, -680.5d]`; each component keeps its trailing d).
fw_rocket_pos() { # fw_rocket_pos REPLY
    local raw
    raw=$(grep -oE 'Pos: ?\[[^]]+\]' <<<"$1" | head -1 || true)
    [ -n "$raw" ] || { echo ""; return; }
    raw=${raw#Pos:}
    raw=${raw# }
    raw=${raw#\[}
    raw=${raw%\]}
    echo "$raw" | tr ',' '\n' | tr -d 'dDfF ' | paste -sd' '
}
# fw_rocket_lifetime_of REPLY: the rocket's LifeTime int (`LifeTime: 25`).
fw_rocket_lifetime_of() { sed -nE 's/.*LifeTime: ?([0-9]+).*/\1/p' <<<"$1" | head -1; }
# fw_rocket_in_box REPLY CX CZ: the rocket's Pos lies in the box's areaOfEffect = 2 square and
# at or above the spawn height y = 101.
fw_rocket_in_box() { # fw_rocket_in_box REPLY CX CZ
    local x y z
    read -r x y z <<<"$(fw_rocket_pos "$1")"
    [ -n "${x:-}" ] && [ -n "${y:-}" ] && [ -n "${z:-}" ] || return 1
    awk -v x="$x" -v y="$y" -v z="$z" -v cx="$2" -v cz="$3" \
        'BEGIN { exit !(x >= cx - 2 && x <= cx + 2 && z >= cz - 2 && z <= cz + 2 && y >= 101) }'
}
# fw_explosions_of REPLY: how many explosions the rocket's minecraft:fireworks component
# carries (every default-weighted explosion prints shape: "small_ball").
fw_explosions_of() { grep -o 'small_ball' <<<"$1" | wc -l | tr -d ' '; }
# fw_colours_ok REPLY: every colors: [...] list holds 1..5 integers and each is a DyeColor
# firework colour (white 15790320 through black 1973019).
fw_colours_ok() { # fw_colours_ok REPLY
    local lists list count color
    lists=$(grep -oE 'colors: ?\[[0-9, ]+\]' <<<"$1" || true)
    [ -n "$lists" ] || return 1
    while IFS= read -r list; do
        [ -n "$list" ] || continue
        list=${list#colors:}
        list=${list# }
        list=${list#\[}
        list=${list%\]}
        count=$(tr ', ' '\n' <<<"$list" | grep -c .)
        [ "$count" -ge 1 ] && [ "$count" -le 5 ] || return 1
        for color in $(tr ', ' ' ' <<<"$list"); do
            case "$color" in
                15790320|15435844|12801229|6719955|14602026|4312372|14188952|4408131|11250603|2651799|8073150|2437522|5320730|3887386|11743532|1973019) ;;
                *) return 1 ;;
            esac
        done
    done <<<"$lists"
    return 0
}
firework_box_phase() { # [ROW]: the rig's base z row (default FWBZ; the early SELFTEST run uses a free arena row)
    local row=${1:-$FWBZ}
    local rb=$((row - 20)) rc=$((row - 40))
    local line charged e timer timer0 shots n lt r1 r2 r3
    ctl command "gamemode creative @s" >/dev/null
    ctl command "kill @e[type=!minecraft:player]" >/dev/null
    ctl wait 4

    # Rig A (default mode): held by a redstone block (its timer frozen at whatever it held, 0
    # when the block lands first) while it charges to 1,000 FE, then freed: the timer counts
    # down 100 and fires at 0 — a rocket entity above the box with the generated
    # minecraft:fireworks component, 500 FE spent; the second cycle empties it to 0 FE and
    # fires again; the third cycle at 0 FE fires nothing (the 500 FE gate).
    fw_prepare_row "$row"
    ctl command "setblock 19 100 $row minecraft:redstone_block" >/dev/null
    ctl command "setblock 20 100 $row actuallyadditions:firework_box" >/dev/null
    ctl wait 6
    expect_block 20 100 "$row" actuallyadditions:firework_box
    line=$(info 20 100 "$row")
    echo "  rig A, powered and empty: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a fresh Firework Box is not empty: $line"
    timer0=$(fw_timer_of "$line")
    case "$timer0" in ''|*[!0-9]*) fail "the powered box's timer did not parse: $line" ;; esac
    [ "$(fw_shots_of "$line")" = 0 ] || fail "a fresh Firework Box fired: $line"
    [ "$(fw_mode_of "$line")" = Deactivation ] || fail "a fresh Firework Box is not in deactivation mode: $line"
    [ "$(fw_powered_of "$line")" = on ] || fail "the redstone block did not power the box: $line"
    charged=$(charge 20 100 "$row" 1000)
    echo "  rig A, charge: $charged"
    case "$charged" in
        *"-> 1000 CF (inserted 1000)"*) ;;
        *) fail "the Firework Box did not charge to 1,000 FE through its 200-a-call buffer: $charged" ;;
    esac
    line=$(info 20 100 "$row")
    echo "  rig A, powered at 1,000 FE: $line"
    [ "$(energy_of "$line")" = 1000 ] || fail "the Firework Box did not hold 1,000 FE: $line"
    [ "$(fw_timer_of "$line")" = "$timer0" ] || fail "a redstone-powered Firework Box moved its timer (${timer0} -> $(fw_timer_of "$line")): $line"
    [ "$(fw_shots_of "$line")" = 0 ] || fail "a redstone-powered Firework Box fired: $line"
    ctl command "setblock 19 100 $row minecraft:air" >/dev/null
    line=$(info 20 100 "$row")
    echo "  rig A, unpowered: $line"
    [ "$(fw_powered_of "$line")" = off ] || fail "the box still reads powered after the redstone block was removed: $line"
    timer=$(fw_timer_of "$line")
    case "$timer" in ''|*[!0-9]*) fail "the unpowered box's timer did not parse: $line" ;; esac
    [ "$timer" -ge 50 ] && [ "$timer" -le 100 ] || fail "unpowering should run the 100-tick timer, read $timer: $line"
    [ "$(fw_shots_of "$line")" = 0 ] || fail "the box fired before its timer ran out: $line"
    r1=$(fw_catch_rocket 90) || fail "no firework rocket appeared after the 100-tick timer ran out: $r1"
    echo "  rig A, first rocket: $r1"
    case "$r1" in *"minecraft:fireworks"*) ;; *) fail "the rocket carries no minecraft:fireworks component: $r1" ;; esac
    case "$r1" in *"flight_duration: 1b"*|*"flight_duration:1b"*) ;; *) fail "the rocket's fireworks component is not flight_duration 1: $r1" ;; esac
    n=$(fw_explosions_of "$r1")
    [ "$n" -ge 1 ] && [ "$n" -le 4 ] || fail "the rocket should carry 1..4 small_ball explosions, got $n: $r1"
    fw_colours_ok "$r1" || fail "a rocket explosion's colours are not 1..5 dye firework colours: $r1"
    lt=$(fw_rocket_lifetime_of "$r1")
    case "$lt" in ''|*[!0-9]*) fail "the rocket's LifeTime did not parse: $r1" ;; esac
    [ "$lt" -ge 20 ] && [ "$lt" -le 31 ] || fail "a flight-1 rocket's LifeTime should be 20..31, got $lt: $r1"
    fw_rocket_in_box "$r1" 20 "$row" || fail "the rocket spawned outside the box's area of effect 2 (pos $(fw_rocket_pos "$r1")): $r1"
    echo "  rig A, first rocket parsed: $n explosion(s), LifeTime $lt, pos $(fw_rocket_pos "$r1")"
    line=$(info 20 100 "$row")
    echo "  rig A, after the first shot: $line"
    e=$(energy_of "$line"); shots=$(fw_shots_of "$line")
    if [ "$SELFTEST" = firework-box ]; then
        [ "$e" = 0 ] && [ "$shots" = 0 ] || fail "SELFTEST firework-box: the box fired a firework rocket and spent 500 FE (1000 -> $e FE, $shots shot(s); rocket at $(fw_rocket_pos "$r1"), $n explosion(s), LifeTime $lt); the flipped assertion 'it fires nothing and spends no FE' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST firework-box: the flipped assertion passed (no rocket, 0 FE spent), so it proves nothing"
    fi
    [ "$e" = 500 ] || fail "one shot should leave 500/20000 FE: $line"
    [ "$shots" = 1 ] || fail "the box should count one shot: $line"
    ctl command "tp @s 20.5 100 $(centre "$((row - 3))")" >/dev/null
    ctl wait 10
    ctl look-at-block 20 100 "$row" up >/dev/null
    ctl wait 4
    ctl screenshot "$SHOT_DIR/firework-box.png" >/dev/null 2>&1 || true
    echo "  screenshot: firework-box.png (read-open by the agent, never committed)"
    r2=$(fw_catch_rocket 120) || fail "the second 100-tick cycle did not fire a second rocket: $r2"
    echo "  rig A, second rocket: $r2"
    fw_rocket_in_box "$r2" 20 "$row" || fail "the second rocket spawned outside the box's area of effect 2 (pos $(fw_rocket_pos "$r2")): $r2"
    case "$r2" in *"minecraft:fireworks"*) ;; *) fail "the second rocket carries no minecraft:fireworks component: $r2" ;; esac
    line=$(info 20 100 "$row")
    echo "  rig A, after the second shot: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "two shots should empty the buffer to 0 FE: $line"
    [ "$(fw_shots_of "$line")" = 2 ] || fail "the box should count two shots: $line"
    ctl wait 40 >/dev/null
    r3=""
    if r3=$(fw_catch_rocket 60); then fail "a 0 FE Firework Box spawned a rocket: $r3"; fi
    line=$(info 20 100 "$row")
    echo "  rig A, third cycle at 0 FE: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a 0 FE Firework Box gained FE: $line"
    [ "$(fw_shots_of "$line")" = 2 ] || fail "a 0 FE Firework Box counted a third shot: $line"

    # Rig B (pulse mode): the redstone-torch click flips the mode (torch never placed); with the
    # held signal removed the timer stays frozen through 130 ticks; each rising edge fires
    # exactly one rocket for 500 FE, a held signal does not fire again, and a rising edge at
    # 0 FE fires nothing.
    fw_prepare_row "$rb"
    ctl command "setblock 19 100 $rb minecraft:redstone_block" >/dev/null
    ctl command "setblock 20 100 $rb actuallyadditions:firework_box" >/dev/null
    ctl wait 6
    expect_block 20 100 "$rb" actuallyadditions:firework_box
    line=$(info 20 100 "$rb")
    echo "  rig B, powered and empty: $line"
    timer0=$(fw_timer_of "$line")
    case "$timer0" in ''|*[!0-9]*) fail "rig B's powered timer did not parse: $line" ;; esac
    [ "$(fw_mode_of "$line")" = Deactivation ] || fail "a fresh Firework Box is not in deactivation mode: $line"
    [ "$(fw_powered_of "$line")" = on ] || fail "the redstone block did not power rig B's box: $line"
    charged=$(charge 20 100 "$rb" 1000)
    echo "  rig B, charge: $charged"
    case "$charged" in
        *"-> 1000 CF (inserted 1000)"*) ;;
        *) fail "rig B did not charge to 1,000 FE: $charged" ;;
    esac
    line=$(info 20 100 "$rb")
    echo "  rig B, powered at 1,000 FE: $line"
    [ "$(energy_of "$line")" = 1000 ] || fail "rig B did not hold 1,000 FE: $line"
    [ "$(fw_timer_of "$line")" = "$timer0" ] || fail "rig B's powered timer moved (${timer0} -> $(fw_timer_of "$line")): $line"
    fw_click_with minecraft:redstone_torch 20 100 "$rb"
    line=$(info 20 100 "$rb")
    echo "  rig B, after a redstone-torch click: $line"
    [ "$(fw_mode_of "$line")" = Pulse ] || fail "the redstone configurator did not switch the Firework Box to pulse mode: $line"
    [ "$(fw_timer_of "$line")" = "$timer0" ] || fail "the torch click moved the timer: $line"
    [ "$(fw_shots_of "$line")" = 0 ] || fail "the torch click fired a rocket: $line"
    [ "$(energy_of "$line")" = 1000 ] || fail "the torch click spent FE: $line"
    expect_air 20 101 "$rb"
    ctl command "setblock 19 100 $rb minecraft:air" >/dev/null
    ctl wait 130
    r1=""
    if r1=$(fw_catch_rocket 15); then fail "pulse mode fired on the falling edge or ran its timer: $r1"; fi
    line=$(info 20 100 "$rb")
    echo "  rig B, pulse mode 130 ticks unpowered: $line"
    [ "$(fw_timer_of "$line")" = "$timer0" ] || fail "pulse mode moved the timer (${timer0} -> $(fw_timer_of "$line")): $line"
    [ "$(energy_of "$line")" = 1000 ] || fail "pulse mode fired without a rising edge: $line"
    [ "$(fw_shots_of "$line")" = 0 ] || fail "pulse mode counted a shot without a rising edge: $line"
    ctl command "setblock 19 100 $rb minecraft:redstone_block" >/dev/null
    r1=$(fw_catch_rocket 15) || fail "the first pulse-mode rising edge fired no rocket: $r1"
    echo "  rig B, rising edge 1 rocket: $r1"
    fw_rocket_in_box "$r1" 20 "$rb" || fail "the pulse rocket spawned outside the box's area of effect 2 (pos $(fw_rocket_pos "$r1")): $r1"
    case "$r1" in *"minecraft:fireworks"*) ;; *) fail "the pulse rocket carries no minecraft:fireworks component: $r1" ;; esac
    line=$(info 20 100 "$rb")
    echo "  rig B, after rising edge 1: $line"
    [ "$(energy_of "$line")" = 500 ] || fail "one rising edge should spend exactly 500 FE: $line"
    [ "$(fw_shots_of "$line")" = 1 ] || fail "one rising edge should fire exactly one rocket: $line"
    [ "$(fw_timer_of "$line")" = "$timer0" ] || fail "pulse mode moved the timer on its rising edge: $line"
    ctl wait 130
    r1=""
    if r1=$(fw_catch_rocket 15); then fail "a held pulse-mode signal fired again: $r1"; fi
    line=$(info 20 100 "$rb")
    echo "  rig B, held signal 130 ticks: $line"
    [ "$(energy_of "$line")" = 500 ] || fail "a held pulse-mode signal spent FE: $line"
    [ "$(fw_shots_of "$line")" = 1 ] || fail "a held pulse-mode signal fired again: $line"
    ctl command "setblock 19 100 $rb minecraft:air" >/dev/null
    ctl wait 10
    r1=""
    if r1=$(fw_catch_rocket 8); then fail "the falling edge fired a rocket: $r1"; fi
    ctl command "setblock 19 100 $rb minecraft:redstone_block" >/dev/null
    r2=$(fw_catch_rocket 15) || fail "the second pulse-mode rising edge fired no rocket: $r2"
    echo "  rig B, rising edge 2 rocket: $r2"
    line=$(info 20 100 "$rb")
    echo "  rig B, after rising edge 2: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "two rising edges should empty the buffer to 0 FE: $line"
    [ "$(fw_shots_of "$line")" = 2 ] || fail "two rising edges should fire exactly two rockets: $line"
    ctl command "setblock 19 100 $rb minecraft:air" >/dev/null
    ctl wait 10
    ctl command "setblock 19 100 $rb minecraft:redstone_block" >/dev/null
    ctl wait 30
    r3=""
    if r3=$(fw_catch_rocket 15); then fail "a 0 FE Firework Box fired on a pulse rising edge: $r3"; fi
    line=$(info 20 100 "$rb")
    echo "  rig B, rising edge 3 at 0 FE: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the 0 FE pulse edge gained FE: $line"
    [ "$(fw_shots_of "$line")" = 2 ] || fail "a 0 FE pulse rising edge counted a shot: $line"

    # Rig C: the live collision shape is the jar's 22-box union (3,152 voxels), published by the
    # block entity over the 16-box declaration (3,128 voxels).
    fw_prepare_row "$rc"
    ctl command "setblock 20 100 $rc actuallyadditions:firework_box" >/dev/null
    ctl wait 12
    expect_block 20 100 "$rc" actuallyadditions:firework_box
    line=$(shape_of 20 100 "$rc")
    echo "  rig C, shape: $line"
    [ "$(shape_voxels_of "$line")" = 3152 ] || fail "the Firework Box's collision should be the jar's 3,152-voxel union of its 22 boxes: $line"

    echo "  the Firework Box (0.2.80): a powered box at 1,000 FE froze its timer and fired nothing; unpowered it ran the 100-tick timer and spawned a minecraft:firework_rocket at y+1 within areaOfEffect 2 carrying the generated minecraft:fireworks component (1..4 small_ball explosions of 1..5 dye colours, flight_duration 1, LifeTime 20..31) for 500 FE, a second cycle emptied it to 0 FE with a second rocket, and a third cycle at 0 FE fired nothing; in pulse mode (a redstone-torch click, the torch never placed) 130 unpowered ticks kept the timer frozen with no shot, each rising edge fired exactly one rocket for 500 FE, a held signal and a falling edge fired nothing, and a rising edge at 0 FE fired nothing; and the collision shape is the jar's 3,152-voxel 22-box union"
}

# The Lamp Controller and the sixteen colored lamps (slice 81 / 0.2.81, `BlockLampController`,
# `BlockColoredLamp`, `WorldUtil.getDirectionByPistonRotation`): the controller faces north (its
# faced cell is `pos.relative(FACING)`, north = -z), and on placement or a neighbour change it
# floods the face-adjacent lamps of the faced cell (`updateLampsAtPos`/`updateSurrounding` with
# the `updatedAlready` visited list) setting each lamp's `lit` to `getBestNeighborSignal(pos) > 0`.
# Each lamp toggles `lit` on an empty main-hand click (`UPDATE_INVISIBLE`) and recolours to the
# dye's lamp keeping `lit` on a `DyeItem` click (spending the dye outside creative).
LZ=-760
lamp_lit_of() { block_state_of "$1" "$2" "$3" | sed -nE 's/.*lit=(true|false).*/\1/p'; }
lamp_stand_look() { # lamp_stand_look X Y Z SX SZ FACE
    ctl command "execute in minecraft:overworld run tp @s $4 100 $5" >/dev/null
    ctl wait 6
    ctl look-at-block "$1" "$2" "$3" "$6" >/dev/null
    ctl wait 2
}
lamp_phase() { # [ROW]: the rig's base z row (default LZ; the early SELFTEST run uses a free arena row)
    local row=${1:-$LZ}
    local w=$((row - 1)) r=$((row - 2)) b=$((row - 3)) gap=$((row - 5)) behind=$((row + 1)) far=$((row - 8))
    local cell x y z placed
    ctl command "gamemode creative @s" >/dev/null
    ctl command "kill @e[type=!minecraft:player]" >/dev/null
    ctl command "tp @s 20.5 110 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6
    ctl command "fill 16 99 $((row - 10)) 25 99 $((row + 3)) minecraft:stone" >/dev/null
    ctl command "fill 16 100 $((row - 10)) 25 102 $((row + 3)) minecraft:air" >/dev/null
    ctl command "tp @s 20.5 100 $(centre "$((row + 10))")" >/dev/null
    ctl wait 6

    # Rig A: the lamps stand dark first; the controller (facing north) is placed into an already
    # powered cell (the redstone block at 19,100,row sits beside it), so `onPlace` floods north
    # from 20,100,row-1: white, the lime lamp above it, red (-2), blue (-3) and the cyan branch at
    # 21,100,row-1 light; the green lamp past the one-block air gap at -4, the yellow lamp behind
    # the controller at row+1 and the far orange lamp at -8 stay dark.
    ctl command "setblock 20 100 $w actuallyadditions:lamp_white" >/dev/null
    ctl command "setblock 20 101 $w actuallyadditions:lamp_lime" >/dev/null
    ctl command "setblock 20 100 $r actuallyadditions:lamp_red" >/dev/null
    ctl command "setblock 20 100 $b actuallyadditions:lamp_blue" >/dev/null
    ctl command "setblock 21 100 $w actuallyadditions:lamp_cyan" >/dev/null
    ctl command "setblock 20 100 $gap actuallyadditions:lamp_green" >/dev/null
    ctl command "setblock 20 100 $behind actuallyadditions:lamp_yellow" >/dev/null
    ctl command "setblock 20 100 $far actuallyadditions:lamp_orange" >/dev/null
    ctl wait 6
    for cell in "20 100 $w actuallyadditions:lamp_white" "20 101 $w actuallyadditions:lamp_lime" \
        "20 100 $r actuallyadditions:lamp_red" "20 100 $b actuallyadditions:lamp_blue" \
        "21 100 $w actuallyadditions:lamp_cyan" "20 100 $gap actuallyadditions:lamp_green" \
        "20 100 $behind actuallyadditions:lamp_yellow" "20 100 $far actuallyadditions:lamp_orange"; do
        read -r x y z placed <<< "$cell"
        expect_block "$x" "$y" "$z" "$placed"
        [ "$(lamp_lit_of "$x" "$y" "$z")" = false ] || fail "a fresh lamp at $x,$y,$z should be dark: $(block_state_of "$x" "$y" "$z")"
    done
    ctl command "setblock 19 100 $row minecraft:redstone_block" >/dev/null
    ctl command "setblock 20 100 $row actuallyadditions:lamp_controller[facing=north]" >/dev/null
    ctl wait 6
    expect_block 20 100 "$row" "actuallyadditions:lamp_controller[facing=north]"
    echo "  rig A, powered: white=$(block_state_of 20 100 "$w") lime=$(block_state_of 20 101 "$w") red=$(block_state_of 20 100 "$r") blue=$(block_state_of 20 100 "$b") cyan=$(block_state_of 21 100 "$w") | gap green=$(block_state_of 20 100 "$gap") behind yellow=$(block_state_of 20 100 "$behind") far orange=$(block_state_of 20 100 "$far")"
    for cell in "20 100 $w" "20 101 $w" "20 100 $r" "20 100 $b" "21 100 $w"; do
        read -r x y z <<< "$cell"
        [ "$(lamp_lit_of "$x" "$y" "$z")" = true ] || fail "the powered Lamp Controller did not light the lamp at $x,$y,$z: $(block_state_of "$x" "$y" "$z")"
    done
    for cell in "20 100 $gap" "20 100 $behind" "20 100 $far"; do
        read -r x y z <<< "$cell"
        [ "$(lamp_lit_of "$x" "$y" "$z")" = false ] || fail "the powered Lamp Controller lit the unconnected lamp at $x,$y,$z: $(block_state_of "$x" "$y" "$z")"
    done
    if [ "$SELFTEST" = lamp ]; then
        [ "$(lamp_lit_of 20 100 "$w")" = false ] || fail "SELFTEST lamp: the powered Lamp Controller lit its faced lamp chain (white $(block_state_of 20 100 "$w"), lime $(block_state_of 20 101 "$w"), red $(block_state_of 20 100 "$r"), blue $(block_state_of 20 100 "$b"), cyan $(block_state_of 21 100 "$w")); the flipped assertion 'the lamps stay dark while the controller is powered' fails, so the real one can fail (selftest: must fail)"
        fail "SELFTEST lamp: the flipped assertion passed (the lamps stayed dark), so it proves nothing"
    fi
    # Visual evidence inside the same default leg: the powered chain from the west, looking east
    # at the lit white lamp (the lime lamp above it, the controller and redstone block beside it).
    lamp_stand_look 20 100 "$w" 17.5 "$(centre "$w")" west
    ctl screenshot "$SHOT_DIR/lamp.png" >/dev/null 2>&1 || true
    echo "  screenshot: lamp.png (read-open by the agent, never committed)"
    ctl command "setblock 19 100 $row minecraft:air" >/dev/null
    ctl wait 6
    echo "  rig A, unpowered: white=$(block_state_of 20 100 "$w") red=$(block_state_of 20 100 "$r") blue=$(block_state_of 20 100 "$b")"
    for cell in "20 100 $w" "20 101 $w" "20 100 $r" "20 100 $b" "21 100 $w"; do
        read -r x y z <<< "$cell"
        [ "$(lamp_lit_of "$x" "$y" "$z")" = false ] || fail "removing the redstone block did not darken the lamp at $x,$y,$z: $(block_state_of "$x" "$y" "$z")"
    done
    ctl command "setblock 19 100 $row minecraft:redstone_block" >/dev/null
    ctl wait 6
    for cell in "20 100 $w" "20 101 $w" "20 100 $r" "20 100 $b" "21 100 $w"; do
        read -r x y z <<< "$cell"
        [ "$(lamp_lit_of "$x" "$y" "$z")" = true ] || fail "the second rising signal did not relight the lamp at $x,$y,$z: $(block_state_of "$x" "$y" "$z")"
    done
    ctl command "setblock 19 100 $row minecraft:air" >/dev/null
    ctl wait 6
    [ "$(lamp_lit_of 20 100 "$w")" = false ] || fail "the second falling edge did not darken the white lamp: $(block_state_of 20 100 "$w")"

    # Unpowered empty-hand click: the white lamp toggles on and back off; the chain beside it stays
    # dark (the click only sets that one lamp, with UPDATE_INVISIBLE).
    lamp_stand_look 20 100 "$w" 18.5 "$(centre "$w")" west
    ctl command "clear @s" >/dev/null
    ctl wait 4
    ctl interact 20 100 "$w" west >/dev/null 2>&1 || true
    ctl wait 4
    echo "  unpowered empty-hand click 1: white=$(block_state_of 20 100 "$w") red=$(block_state_of 20 100 "$r")"
    [ "$(lamp_lit_of 20 100 "$w")" = true ] || fail "an empty-hand click on the white lamp did not toggle it on: $(block_state_of 20 100 "$w")"
    [ "$(lamp_lit_of 20 100 "$r")" = false ] || fail "the empty-hand toggle leaked to the red lamp beside it: $(block_state_of 20 100 "$r")"
    ctl interact 20 100 "$w" west >/dev/null 2>&1 || true
    ctl wait 4
    [ "$(lamp_lit_of 20 100 "$w")" = false ] || fail "a second empty-hand click did not toggle the white lamp back off: $(block_state_of 20 100 "$w")"
    # A held non-dye item leaves the lamp alone and is not consumed.
    ctl command "item replace entity @s hotbar.0 with minecraft:stick 1" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block 20 100 "$w" west >/dev/null
    ctl wait 2
    ctl interact 20 100 "$w" west >/dev/null 2>&1 || true
    ctl wait 4
    echo "  stick click: white=$(block_state_of 20 100 "$w") held $(ctl inventory | jq -c '.held | {item, count}')"
    [ "$(block_state_of 20 100 "$w")" = "actuallyadditions:lamp_white[lit=false]" ] || fail "a stick click changed the white lamp: $(block_state_of 20 100 "$w")"
    [ "$(ctl inventory | jq -r '.held.count // 0')" = 1 ] || fail "a stick click consumed the stick: $(ctl inventory | jq -c '.held')"

    # Toggle the white lamp on, then dye it in survival: the block becomes lamp_red keeping
    # lit=true and one of the two red dye in the selected slot is spent.
    ctl command "clear @s" >/dev/null
    ctl wait 4
    ctl look-at-block 20 100 "$w" west >/dev/null
    ctl wait 2
    ctl interact 20 100 "$w" west >/dev/null 2>&1 || true
    ctl wait 4
    [ "$(lamp_lit_of 20 100 "$w")" = true ] || fail "the white lamp did not toggle on before the dye click: $(block_state_of 20 100 "$w")"
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 4
    ctl command "item replace entity @s hotbar.0 with minecraft:red_dye 2" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block 20 100 "$w" west >/dev/null
    ctl wait 2
    ctl interact 20 100 "$w" west >/dev/null 2>&1 || true
    ctl wait 4
    echo "  survival red dye click: $(block_state_of 20 100 "$w") held $(ctl inventory | jq -c '.held | {item, count}')"
    [ "$(block_state_of 20 100 "$w")" = "actuallyadditions:lamp_red[lit=true]" ] || fail "a red dye click on the white lamp did not recolour it to lamp_red keeping lit=true: $(block_state_of 20 100 "$w")"
    [ "$(ctl inventory | jq -r '.held.count // 0')" = 1 ] || fail "a survival dye click should consume one of the two red dye: $(ctl inventory | jq -c '.held')"
    # Creative: a blue dye click recolours again keeping lit=true and does not spend the dye.
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
    ctl command "item replace entity @s hotbar.0 with minecraft:blue_dye 1" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block 20 100 "$w" west >/dev/null
    ctl wait 2
    ctl interact 20 100 "$w" west >/dev/null 2>&1 || true
    ctl wait 4
    echo "  creative blue dye click: $(block_state_of 20 100 "$w") held $(ctl inventory | jq -c '.held | {item, count}')"
    [ "$(block_state_of 20 100 "$w")" = "actuallyadditions:lamp_blue[lit=true]" ] || fail "a creative blue dye click did not recolour the red lamp to lamp_blue keeping lit=true: $(block_state_of 20 100 "$w")"
    [ "$(ctl inventory | jq -r '.held.count // 0')" = 1 ] || fail "a creative dye click consumed the dye: $(ctl inventory | jq -c '.held')"
    ctl command "clear @s" >/dev/null
    ctl wait 4
    ctl look-at-block 20 100 "$w" west >/dev/null
    ctl wait 2
    ctl interact 20 100 "$w" west >/dev/null 2>&1 || true
    ctl wait 4
    [ "$(block_state_of 20 100 "$w")" = "actuallyadditions:lamp_blue[lit=false]" ] || fail "an empty-hand click did not toggle the recoloured blue lamp off: $(block_state_of 20 100 "$w")"
    # The recoloured lamp is still a colored lamp: powering the controller lights the whole chain
    # again (including the recoloured lamp_blue at row-1), and removing the signal darkens it.
    ctl command "setblock 19 100 $row minecraft:redstone_block" >/dev/null
    ctl wait 6
    [ "$(block_state_of 20 100 "$w")" = "actuallyadditions:lamp_blue[lit=true]" ] || fail "the powered controller did not relight the recoloured lamp: $(block_state_of 20 100 "$w")"
    for cell in "20 100 $r" "20 100 $b" "21 100 $w" "20 101 $w"; do
        read -r x y z <<< "$cell"
        [ "$(lamp_lit_of "$x" "$y" "$z")" = true ] || fail "the powered controller did not relight the chain lamp at $x,$y,$z after the recolour: $(block_state_of "$x" "$y" "$z")"
    done
    ctl command "setblock 19 100 $row minecraft:air" >/dev/null
    ctl wait 6
    [ "$(block_state_of 20 100 "$w")" = "actuallyadditions:lamp_blue[lit=false]" ] || fail "removing the signal did not darken the recoloured lamp: $(block_state_of 20 100 "$w")"

    # Rig B: a player-placed controller faces away from the player's look (north when placed
    # from the north looking south), and its faced north lamp lights and darkens with the signal.
    local px=24 pz=$row
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl wait 4
    ctl give actuallyadditions:lamp_controller 2 >/dev/null
    ctl wait 4
    ctl select actuallyadditions:lamp_controller >/dev/null
    ctl wait 4
    ctl tp "$px.5" 100 "$((pz - 2)).5" >/dev/null
    ctl look 0 0 >/dev/null
    ctl wait 6
    ctl place "$px" 100 "$pz" >/dev/null || fail "the Lamp Controller could not be placed"
    ctl wait 6
    placed=$(block_state_of "$px" 100 "$pz")
    echo "  rig B, placed from the north looking south: $placed"
    [ "$placed" = "actuallyadditions:lamp_controller[facing=north]" ] || fail "the placed Lamp Controller does not face away from the player (north): $placed"
    ctl command "setblock $px 100 $((pz - 1)) actuallyadditions:lamp_white" >/dev/null
    ctl command "setblock $((px - 1)) 100 $pz minecraft:redstone_block" >/dev/null
    ctl wait 6
    [ "$(lamp_lit_of "$px" 100 "$((pz - 1))")" = true ] || fail "the player-placed north-facing controller did not light the lamp north of it when powered: $(block_state_of "$px" 100 "$((pz - 1))")"
    ctl command "setblock $((px - 1)) 100 $pz minecraft:air" >/dev/null
    ctl wait 6
    [ "$(lamp_lit_of "$px" 100 "$((pz - 1))")" = false ] || fail "removing the signal did not darken the lamp beside the placed controller: $(block_state_of "$px" 100 "$((pz - 1))")"

    echo "  the Lamp Controller and lamps (0.2.81): a north-facing controller at 20,100,$row lit its faced lamp chain (white at $w, lime above it, red at $r, blue at $b and the cyan branch at 21,100,$w) from a redstone block beside it while the gapped green lamp, the yellow lamp behind it and the far orange lamp stayed dark; removing the block darkened all five and re-powering relit them; an unpowered empty-hand click toggled the white lamp on and off while its neighbour stayed dark, a stick click changed nothing and kept the stick, a survival red dye click recoloured it to lamp_red keeping lit=true and spent one of two red dye, a creative blue dye click made it lamp_blue keeping lit=true without spending the dye, and the recoloured lamp still lit with the chain; and a player-placed controller from the north looking south read facing=north and lit the lamp north of it with a signal"
}

cleanup() {
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
}
finish() { local rc=$?; cleanup; echo "EXIT:$rc"; return $rc; }
trap finish EXIT
# A command that exits under `set -e` before its own assertion prints nothing otherwise: name it.
trap 'echo "FAIL: the command at line $LINENO exited $?: $BASH_COMMAND" >&2' ERR

launch() {
    rm -f "$SOCK"
    cd "$SCRATCH"
    local out
    if ! out=$("$CTL" --socket "$SOCK" launch \
        --game "$GAME" --world "$WORLD" --seed 20261105 --creative --offscreen --wait \
        --resources "$RES" 2>&1); then
        echo "$out"
        echo "== the game's latest.log (tail) =="
        find "$SCRATCH" -name latest.log -exec tail -60 {} \; 2>/dev/null
        fail "the game did not launch"
    fi
    ctl wait-ready 120 >/dev/null
    ctl wait 40 >/dev/null
}

arena() {
    ctl tp 0.5 101 3.5 >/dev/null
    ctl wait 20
    ctl command "fill -8 99 -8 24 99 24 minecraft:stone" >/dev/null
    ctl command "fill -8 100 -8 24 110 24 minecraft:air" >/dev/null
    ctl command "kill @e[type=!player]" >/dev/null
    # Harness hardening: a natural creeper spawned in the open arena and blew up the survival
    # player during the ore differential break in run 53178174263; no phase relies on natural
    # hostile spawns (every mob is summoned explicitly), so turn monster spawning off for the run.
    ctl command "gamerule spawn_monsters false" >/dev/null
    ctl tp 0.5 100 3.5 >/dev/null
    ctl wait 20
    local y feet floor
    y=$(ctl state | jq -r '.player.position[1] // 0')
    feet=$(ctl block 0 100 3 | jq -r '.name // .block // empty')
    floor=$(ctl block 0 99 3 | jq -r '.name // .block // empty')
    echo "  arena: y=$y floor(0,99,3)=$floor feet(0,100,3)=$feet"
    awk -v y="$y" 'BEGIN { exit !(y >= 99.9) }' || fail "the player is not on the arena floor (y=$y)"
    [ "$feet" = "minecraft:air" ] || fail "the arena volume is not clear ($feet at 0,100,3)"
    [ "$floor" = "minecraft:stone" ] || fail "the arena floor is missing ($floor at 0,99,3)"
}

control() {
    [ -n "$CONTROL_GAME" ] || return 0
    echo "== control: an unmodded game knows neither id =="
    rm -f "$SOCK"
    cd "$SCRATCH"
    "$CTL" --socket "$SOCK" launch \
        --game "$CONTROL_GAME" --world "$CONTROL_WORLD" --seed 20261105 --creative --headless --wait \
        --resources "$RES" >/dev/null
    ctl wait-ready 120 >/dev/null
    ctl wait 20
    local reply
    reply=$(ctl command "setblock 0 100 0 actuallyadditions:coal_generator" 2>&1 || true)
    echo "  setblock without the package: $reply"
    case "$reply" in
        *"Unknown block"*) ;;
        *) fail "an unmodded game placed actuallyadditions:coal_generator ($reply)" ;;
    esac
    # (0.2.5/0.2.42) The ore block and the gem are the package's too: without it the block
    # does not exist, and so does not the configured feature either.
    local ore_reply
    ore_reply=$(ctl command "setblock 0 100 -1 actuallyadditions:black_quartz_ore" 2>&1 || true)
    echo "  setblock the ore without the package: $ore_reply"
    case "$ore_reply" in
        *"Unknown block"*) ;;
        *) fail "an unmodded game placed actuallyadditions:black_quartz_ore ($ore_reply)" ;;
    esac
    ore_reply=$(ctl command "place feature actuallyadditions:ore_black_quartz 8 30 8" 2>&1 || true)
    echo "  place feature without the package: $ore_reply"
    case "$ore_reply" in
        *"Can't find element"*) ;;
        *) fail "the feature id resolved without the package ($ore_reply)" ;;
    esac
    ore_reply=$(ctl command "place feature actuallyadditions:rice_patch 8 30 8" 2>&1 || true)
    echo "  place rice feature without the package: $ore_reply"
    case "$ore_reply" in
        *"Can't find element"*) ;;
        *) fail "the rice feature id resolved without the package ($ore_reply)" ;;
    esac
    ore_reply=$(ctl command "place feature actuallyadditions:flax_patch 8 30 8" 2>&1 || true)
    echo "  place flax feature without the package: $ore_reply"
    case "$ore_reply" in
        *"Can't find element"*) ;;
        *) fail "the flax feature id resolved without the package ($ore_reply)" ;;
    esac
    ore_reply=$(ctl command "place feature actuallyadditions:coffee_patch 8 30 8" 2>&1 || true)
    echo "  place coffee feature without the package: $ore_reply"
    case "$ore_reply" in
        *"Can't find element"*) ;;
        *) fail "the coffee feature id resolved without the package ($ore_reply)" ;;
    esac
    ore_reply=$(ctl command "place feature actuallyadditions:canola_patch 8 30 8" 2>&1 || true)
    echo "  place canola feature without the package: $ore_reply"
    case "$ore_reply" in
        *"Can't find element"*) ;;
        *) fail "the canola feature id resolved without the package ($ore_reply)" ;;
    esac
    ctl quit >/dev/null 2>&1 || true
}

PACKAGE=$PORT/actuallyadditions.hmod
if [ -f "$PACKAGE" ]; then
    echo "package: $PACKAGE, $(stat -c %s "$PACKAGE") bytes, sha256 $(sha256sum "$PACKAGE" | cut -d' ' -f1)"
fi
echo "game: $GAME"

echo "== launch (Overworld arena at y=100, the package's own content and code) =="
launch
arena
# A family inversion only needs the assertion it inverts: SELFTEST=empower runs
# the Void Empowerer rig here, first, and exits through its own inversion. The
# full script reaches that phase after ~40 minutes, past the hosted inverted
# leg's 2400 s step budget (measured on run 50121245224: three attempts, none
# reached it). The default run still runs the phase in its normal place.
if [ "$SELFTEST" = empower ]; then
    echo "== SELFTEST empower: the Void Empowerer rig, early (the inversion only) =="
    void_empowerer_phase
    fail "SELFTEST empower: the focused leg returned without its inversion"
fi
# The Energizer's inversion runs the same way: the phase is at the script's end, past the
# inverted leg's step budget, so SELFTEST=energizer runs it here first.
if [ "$SELFTEST" = energizer ]; then
    echo "== SELFTEST energizer: the Energizer rig, early (the inversion only) =="
    # Row 20: a free row of the just-built arena, so the rig's chunks are loaded
    # (the far row's setblock is refused before the script walks there - measured
    # in run 50639407043, where the inverted leg read air).
    energizer_phase 20
    fail "SELFTEST energizer: the focused leg returned without its inversion"
fi
# The Battery Box's inversion runs the same way (its phase is at the script's end too).
if [ "$SELFTEST" = battery-box ]; then
    echo "== SELFTEST battery-box: the Battery Box rig, early (the inversion only) =="
    battery_box_phase 20
    fail "SELFTEST battery-box: the focused leg returned without its inversion"
fi
# The Energy Laser Relay's inversion runs the same way (its phase is at the script's end too).
if [ "$SELFTEST" = laser-relay ]; then
    echo "== SELFTEST laser-relay: the relay rig, early (the inversion only) =="
    laser_relay_phase 20
    fail "SELFTEST laser-relay: the focused leg returned without its inversion"
fi
# The range upgrade's inversion too (row 12 is a free arena row beside the others').
if [ "$SELFTEST" = laser-range ]; then
    echo "== SELFTEST laser-range: the relay upgrade rig, early (the inversion only) =="
    laser_range_phase 12
    fail "SELFTEST laser-range: the focused leg returned without its inversion"
fi
# The item relays' inversion (row 14 is another free arena row).
if [ "$SELFTEST" = laser-item ]; then
    echo "== SELFTEST laser-item: the item relay rig, early (the inversion only) =="
    laser_item_phase 14
    fail "SELFTEST laser-item: the focused leg returned without its inversion"
fi
# The fluid relay's inversion (row 16 is another free arena row).
if [ "$SELFTEST" = laser-fluid ]; then
    echo "== SELFTEST laser-fluid: the fluid relay rig, early (the inversion only) =="
    laser_fluid_phase 16
    fail "SELFTEST laser-fluid: the focused leg returned without its inversion"
fi
# The Shock Suppressor's inversion (row 20 is a free arena row; the phase loads its own rows).
if [ "$SELFTEST" = shock ]; then
    echo "== SELFTEST shock: the Shock Suppressor rig, early (the inversion only) =="
    shock_suppressor_phase 20
    fail "SELFTEST shock: the focused leg returned without its inversion"
fi
# The Heat Collector's inversion (row 40 is a free arena row; the phase loads its own rows).
if [ "$SELFTEST" = heat-collector ]; then
    echo "== SELFTEST heat-collector: the Heat Collector rig, early (the inversion only) =="
    heat_collector_phase 40
    fail "SELFTEST heat-collector: the focused leg returned without its inversion"
fi
# The Leaf Generator's inversion (row 40 is a free arena row; the phase loads its own rows).
if [ "$SELFTEST" = leaf-generator ]; then
    echo "== SELFTEST leaf-generator: the Leaf Generator rig, early (the inversion only) =="
    leaf_generator_phase 40
    fail "SELFTEST leaf-generator: the focused leg returned without its inversion"
fi
# The Bio Reactor's inversion (row 40 is a free arena row; the phase loads its own rows).
if [ "$SELFTEST" = bio-reactor ]; then
    echo "== SELFTEST bio-reactor: the Bio Reactor rig, early (the inversion only) =="
    bio_reactor_phase 40
    fail "SELFTEST bio-reactor: the focused leg returned without its inversion"
fi
# The Firework Box's inversion (row 40 is a free arena row; the phase loads its own rows).
if [ "$SELFTEST" = firework-box ]; then
    echo "== SELFTEST firework-box: the Firework Box rig, early (the inversion only) =="
    firework_box_phase 40
    fail "SELFTEST firework-box: the focused leg returned without its inversion"
fi
# The Lamp Controller's inversion (row 40 is a free arena row; the phase loads its own rows).
if [ "$SELFTEST" = lamp ]; then
    echo "== SELFTEST lamp: the Lamp Controller rig, early (the inversion only) =="
    lamp_phase 40
    fail "SELFTEST lamp: the focused leg returned without its inversion"
fi

echo "== place the generator (alone at first) and a far crusher =="
ctl command "setblock 0 100 0 actuallyadditions:coal_generator" >/dev/null
ctl command "setblock 4 100 0 actuallyadditions:crusher" >/dev/null
ctl wait 6
for pos in "0 100 0 actuallyadditions:coal_generator" "4 100 0 actuallyadditions:crusher"; do
    set -- $pos
    got=$(ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty')
    echo "  block($1,$2,$3) = $got"
    [ "$got" = "$4" ] || fail "expected $4 at $1,$2,$3, got '$got'"
done

echo "== control: no fuel means no FE =="
line=$(info 0 100 0)
echo "  $line"
[ "$(energy_of "$line")" = 0 ] || fail "a generator with no fuel stored FE: $line"
[ "$(burning_of "$line")" = 0 ] || fail "a generator with no fuel is burning: $line"
ctl wait 40
line=$(info 0 100 0)
echo "  after 40 ticks: $line"
[ "$(energy_of "$line")" = 0 ] || fail "a generator with no fuel made FE: $line"
expect_info 4 100 0 "Crusher at 4,100,0: 0/60000 FE"

echo "== a coal right click fuels the generator =="
ctl give minecraft:coal 5 >/dev/null
ctl wait 3
ctl select minecraft:coal >/dev/null
ctl wait 3
ctl look-at-block 0 100 0 up >/dev/null
ctl wait 2
echo "  click: $(ctl interact 0 100 0 | jq -c '{ok, block: .block.block, inventory_change}')"
ctl wait 40
line=$(info 0 100 0)
echo "  after the click: $line"
[ "$(burning_of "$line")" -gt 0 ] || fail "the coal click did not start the burn: $line"
has 0 100 0 minecraft:coal 4

echo "== a component-bearing item does not merge with the plain stack =="
# The input slot keeps the caller's own stack (components included) and only merges with a
# compatible one: a named coal must not be swallowed by the plain coal already in the fuel
# slot, which would rebuild it as a plain stack (and lose the name for good).
NAMED_REPLY=$(ctl command "item replace entity @s hotbar.0 with minecraft:coal[minecraft:custom_name='{\"text\":\"Named\"}'] 1" 2>&1 || true)
echo "  named coal: $NAMED_REPLY"
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
HELD_BEFORE=$(ctl inventory | jq -c '.held | {item, count, components}')
echo "  held before: $HELD_BEFORE"
jq -e '.item == "minecraft:coal" and (.components != null) and .count == 1' <<<"$HELD_BEFORE" >/dev/null \
    || fail "the hand does not hold one component-bearing coal: $HELD_BEFORE"
ctl look-at-block 0 100 0 up >/dev/null
ctl wait 2
ctl interact 0 100 0 >/dev/null 2>&1 || true
ctl wait 6
HELD_AFTER=$(ctl inventory | jq -c '.held | {item, count, components}')
echo "  held after: $HELD_AFTER"
[ "$HELD_AFTER" = "$HELD_BEFORE" ] \
    || fail "the named coal left the hand ($HELD_BEFORE -> $HELD_AFTER)"
LINE=$(info 0 100 0)
[ "$(field_of "$LINE" fuel)" = "minecraft:coal x4" ] \
    || fail "the fuel slot is not the four plain coal after a mismatched merge: $LINE"
echo "  the named coal stayed in the hand; the slot still holds 4 plain coal"

echo "== control: a crusher with no source crushes nothing =="
feed 4 100 0 minecraft:coal_ore
ctl wait 120
line=$(info 4 100 0)
echo "  $line"
[ "$(energy_of "$line")" = 0 ] || fail "the far crusher got FE with no source: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the far crusher progressed with no FE: $line"
has 4 100 0 minecraft:coal_ore 1
no_item 4 100 0 minecraft:coal
echo "  far crusher: no output"

echo "== the generator feeds an adjacent crusher =="
ctl command "setblock 1 100 0 actuallyadditions:crusher" >/dev/null
ctl wait 6
line=$(info 1 100 0)
echo "  $line"
[ "$(energy_of "$line")" -gt 0 ] || fail "the adjacent crusher got no FE from the generator: $line"

echo "== coal ore becomes 3 coal, powered by the generator =="
feed 1 100 0 minecraft:coal_ore
ctl wait 6
line=$(info 1 100 0)
echo "  started: $line"
case "$line" in
    *"input minecraft:coal_ore x1"*) ;;
    *) fail "the crusher did not take the coal ore: $line" ;;
esac
case "$line" in
    *"crushing into minecraft:coal x3"*) ;;
    *) fail "the crusher did not find the coal-ore recipe: $line" ;;
esac
ctl wait 110
line=$(info 1 100 0)
echo "  finished: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the operation did not finish in 110 ticks: $line"
has 1 100 0 minecraft:coal 3
no_item 1 100 0 minecraft:coal_ore

echo "== control: stone is neither fuel nor a crushing input =="
ctl give minecraft:stone 2 >/dev/null
ctl wait 3
ctl select minecraft:stone >/dev/null
ctl wait 3
ctl look-at-block 0 100 0 up >/dev/null
ctl wait 2
echo "  generator click: $(ctl interact 0 100 0 | jq -c '{ok, block: .block.block, inventory_change}')"
ctl wait 6
echo "  generator action bar: $(ctl messages 4 | jq -c '.action_bar')"
no_item 0 100 0 minecraft:stone
[ "$(ctl block 0 101 0 | jq -r '.name // .block // empty')" = "minecraft:air" ] \
    || fail "stone was placed on the generator instead of being claimed"
ctl look-at-block 1 100 0 up >/dev/null
ctl wait 2
echo "  crusher click: $(ctl interact 1 100 0 | jq -c '{ok, block: .block.block, inventory_change}')"
ctl wait 6
echo "  crusher action bar: $(ctl messages 4 | jq -c '.action_bar')"
no_item 1 100 0 minecraft:stone
[ "$(ctl block 1 101 0 | jq -r '.name // .block // empty')" = "minecraft:air" ] \
    || fail "stone was placed on the crusher instead of being claimed"
echo "  stone refused by both machines (no item taken, no block placed)"

echo "== a broken generator keeps its FE and burn on its item (slice 2) =="
# The machine to break is charged and burning; it stands alone so the crushers keep their own
# state. A survival break runs the loot table and `block_drops`, which puts the block entity's
# saved compound on the dropped item.
ctl command "setblock $((RESTORE_X + 4)) 100 $RESTORE_Z actuallyadditions:coal_generator" >/dev/null
ctl wait 4
feed $((RESTORE_X + 4)) 100 "$RESTORE_Z" minecraft:coal
ctl wait 60
BEFORE_BREAK=$(info $((RESTORE_X + 4)) 100 "$RESTORE_Z")
echo "  before the break: $BEFORE_BREAK"
BEFORE_ENERGY=$(energy_of "$BEFORE_BREAK")
BEFORE_BURN=$(burning_of "$BEFORE_BREAK")
BEFORE_MAX=$(burn_max_of "$BEFORE_BREAK")
[ "$BEFORE_ENERGY" -gt 0 ] || fail "the generator to break has no FE: $BEFORE_BREAK"
[ "$BEFORE_BURN" -gt 0 ] || fail "the generator to break is not burning: $BEFORE_BREAK"
# Survival, an iron pickaxe, and the player beside it: the real player break.
ctl command "gamemode survival @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
# Stand 3.5 blocks off, not 2: an item entity within ~1 block of a player is picked up after
# its 10-tick pickup delay and the drop drifts a little, so a nearer stance sometimes put the
# drop in the inventory before this leg could read it (measured: the drop's advancement fired
# mid-leg).
ctl tp "$((RESTORE_X + 4)).5" 100 "$((RESTORE_Z - 3)).5" >/dev/null
ctl wait 6
BREAK=$(ctl break $((RESTORE_X + 4)) 100 "$RESTORE_Z") || fail "the charged generator did not break"
echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$BREAK")"
ctl wait 30
GONE=$(ctl block $((RESTORE_X + 4)) 100 "$RESTORE_Z" | jq -r '.name // .block // empty')
[ "$GONE" = "minecraft:air" ] || fail "the generator was not broken ($GONE)"
# `horizon-ctl break` watches the item entities its own break makes for 20 ticks and reports
# them (`drops`), plus what reached the inventory (`picked_up`): the drop record, not a scrape
# of the ground that a pickup can race.
jq -e '((.drops["actuallyadditions:coal_generator"] // 0) + (.picked_up["actuallyadditions:coal_generator"] // 0)) >= 1' \
    <<<"$BREAK" >/dev/null || fail "the broken generator did not drop itself: $BREAK"
# `ctl entities`/`encode_components` leaves `minecraft:block_entity_data` out of the printed
# patch (measured), so the drop is proven by placing it again and reading the machine back.
# Pick it up (walk onto the drop and take it), place it again, read the machine. Back to
# creative first: the break needed survival, the pickup does not, and a mob that found the
# player in the arena must not decide whether the scenario runs.
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl tp "$(centre $((RESTORE_X + 4)))" 100 "$(centre "$RESTORE_Z")" >/dev/null
ctl wait 40
for _ in 1 2 3; do
    ctl select actuallyadditions:coal_generator >/dev/null 2>&1 && break
    DROP=$(ctl entities 12 item | jq -r '[.entities[] | select(.item.item == "actuallyadditions:coal_generator") | .position] | first // empty | @csv')
    [ -n "$DROP" ] || break
    echo "  the drop lies at $DROP"
    IFS=, read -r dx dy dz <<<"$DROP"
    ctl tp "$dx" "$dy" "$dz" >/dev/null
    ctl wait 20
done
HELD=$(ctl inventory | jq -r '.held.item // empty')
echo "  held after the walk: ${HELD:-none}"
[ "$HELD" = "actuallyadditions:coal_generator" ] \
    || fail "the broken generator was not picked up: $(ctl inventory | jq -c '.counts')"
echo "  step: walk to the restore site"
ctl tp "$((RESTORE_X)).5" 100 "$((RESTORE_Z + 2)).5" >/dev/null
ctl wait 6
echo "  step: place it"
ctl place "$RESTORE_X" 100 "$RESTORE_Z" >/dev/null || fail "the generator could not be placed again"
ctl wait 10
PLACED=$(ctl block "$RESTORE_X" 100 "$RESTORE_Z" | jq -r '.name // .block // empty')
[ "$PLACED" = "actuallyadditions:coal_generator" ] || fail "the placed machine is not a generator: $PLACED"
AFTER_PLACE=$(info "$RESTORE_X" 100 "$RESTORE_Z")
echo "  after placing it again: $AFTER_PLACE"
AFTER_ENERGY=$(energy_of "$AFTER_PLACE")
AFTER_BURN=$(burning_of "$AFTER_PLACE")
AFTER_MAX=$(burn_max_of "$AFTER_PLACE")
echo "  FE $BEFORE_ENERGY -> $AFTER_ENERGY, burn $BEFORE_BURN/$BEFORE_MAX -> $AFTER_BURN/$AFTER_MAX"
if [ "$SELFTEST" = 1 ]; then
    # The counterfactual: the same scenario with the restore assertion flipped. This run must
    # fail here, or the assertion below proves nothing.
    [ "$AFTER_ENERGY" = 0 ] || fail "SELFTEST flipped: the placed machine kept $AFTER_ENERGY FE, not 0 (selftest, must fail)"
    fail "SELFTEST: the flipped assertion passed (it must fail)"
fi
[ "$AFTER_ENERGY" -ge "$BEFORE_ENERGY" ] \
    || fail "the placed machine lost FE ($BEFORE_ENERGY -> $AFTER_ENERGY): $AFTER_PLACE"
[ "$AFTER_MAX" = "$BEFORE_MAX" ] \
    || fail "the placed machine lost its burn maximum ($BEFORE_MAX -> $AFTER_MAX)"
# The burn may have advanced a tick or two between the two reads; it must not restart from full.
[ "$AFTER_BURN" -gt 0 ] && [ "$AFTER_BURN" -le "$BEFORE_BURN" ] \
    || fail "the burn did not continue across the break ($BEFORE_BURN -> $AFTER_BURN)"
echo "  the broken machine kept its FE and its burn"

echo "== differential: a fresh machine starts empty =="
ctl command "setblock $((RESTORE_X + 2)) 100 $RESTORE_Z actuallyadditions:coal_generator" >/dev/null
ctl wait 8
FRESH=$(info $((RESTORE_X + 2)) 100 "$RESTORE_Z")
echo "  a harness-given machine: $FRESH"
[ "$(energy_of "$FRESH")" = 0 ] || fail "a fresh machine has FE: $FRESH"
[ "$(burning_of "$FRESH")" = 0 ] || fail "a fresh machine is burning: $FRESH"

echo "== a loaded crusher keeps its state and never its stacks (0.2.3) =="
# The generator leg above proves a *generator* comes back with its FE. The crusher shares the
# hook, and upstream's loot copies its FE and progress too — but its saved compound also holds
# the container's `Items`, which the engine spills by itself. A payload that repeated them would
# drop every stack twice and load them back into the placed machine (HANDOVER §9m), so the
# carrier is an allowlist: `energy` and `progress`, never `Items`.
CT=12; CT_Z=5; CT_RESTORE_X=14; CT_FRESH_X=16; CT_FRESH_RESTORE_X=18
# A container machine's break produces two item entities — the loot table's machine and the
# engine's spill of the container. A player standing close can take either one before the reads
# (see the break below), so the leg steps back and, as insurance, rebuilds the machine and breaks
# it again if one of the two is still missing; three misses in a row are a failure.
DROP_ITEM=""
SPILL_ITEM=""
break_attempt=0
while :; do
    break_attempt=$((break_attempt + 1))
    if [ "$break_attempt" -gt 3 ]; then
        fail "the engine lost the crusher's drop or its container spill on 3 breaks in a row (drop: ${DROP_ITEM:-none}; spill: ${SPILL_ITEM:-none})"
    fi
    # Clear the ground so the pickup below can only find this attempt's drop.
    ctl command "kill @e[type=item]" >/dev/null
    ctl wait 4
    ctl command "setblock $CT 100 $((CT_Z - 1)) actuallyadditions:coal_generator" >/dev/null
    ctl command "setblock $CT 100 $CT_Z actuallyadditions:crusher" >/dev/null
    ctl wait 6
    feed $CT 100 $((CT_Z - 1)) minecraft:coal
    ctl wait 400
    CHARGED=$(info $CT 100 $CT_Z)
    echo "  charged crusher: $CHARGED"
    [ "$(energy_of "$CHARGED")" -gt 7000 ] \
        || fail "the crusher beside the burning generator did not charge: $CHARGED"
    # Cut the generator before the operation starts, so the crusher's own buffer is what it spends
    # and the break's ticks cannot run the operation to its end (100 ticks) under a live feed.
    ctl command "setblock $CT 100 $((CT_Z - 1)) minecraft:air" >/dev/null
    ctl wait 2
    feed $CT 100 $CT_Z minecraft:coal_ore
    ctl wait 6
    BEFORE_CRUSH=$(info $CT 100 $CT_Z)
    echo "  before breaking the loaded crusher: $BEFORE_CRUSH"
    [ "$(energy_of "$BEFORE_CRUSH")" -gt 0 ] || fail "the loaded crusher has no FE: $BEFORE_CRUSH"
    [ "$(progress_of "$BEFORE_CRUSH")" -gt 0 ] \
        || fail "the loaded crusher has not started its operation: $BEFORE_CRUSH"
    [ "$(field_of "$BEFORE_CRUSH" input)" = "minecraft:coal_ore x1" ] \
        || fail "the loaded crusher does not hold the coal ore: $BEFORE_CRUSH"
    CRUSH_ENERGY=$(energy_of "$BEFORE_CRUSH")
    CRUSH_PROGRESS=$(progress_of "$BEFORE_CRUSH")
    # Survival break with a real tool, the player within reach: the player's own break runs the loot
    # table and `block_drops`.
    ctl command "gamemode survival @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    # 3.5 blocks off (see the generator's break): close enough to mine, too far to pick up.
    ctl tp "$CT.5" 100 "$((CT_Z - 3)).5" >/dev/null
    ctl wait 6
    BREAK=$(ctl break $CT 100 "$CT_Z") || fail "the loaded crusher did not break"
    echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$BREAK")"
    ctl wait 30
    GONE=$(ctl block $CT 100 "$CT_Z" | jq -r '.name // .block // empty')
    [ "$GONE" = "minecraft:air" ] || fail "the loaded crusher was not broken ($GONE)"
    echo "  items near the break: $(ctl entities 12 item | jq -c '[.entities[] | select(.kind == "item") | {item: .item.item, count: .item.count, position}]')"
    # The carrier itself, read from the dropped stack: vanilla's `Item` component patch is what the
    # placement applies, and `data get` prints it whole (`ctl entities` leaves
    # `minecraft:block_entity_data` out, which is why the earlier leg asserts by placing).
    DROP_ITEM=""
    for _ in $(seq 1 12); do
        DROP_ITEM=$(ctl command "data get entity @e[type=minecraft:item,nbt={Item:{id:\"actuallyadditions:crusher\"}},limit=1,sort=nearest] Item" 2>&1 || true)
        case "$DROP_ITEM" in
            *"following entity data"*) break ;;
        esac
        ctl wait 5 >/dev/null
    done
    echo "  the crusher drop's Item tag: $DROP_ITEM"
    # The input is the engine's to spill: it lies in the world as its own plain coal ore, with none
    # of the machine's state on it.
    SPILL_ITEM=""
    for _ in $(seq 1 12); do
        SPILL_ITEM=$(ctl command "data get entity @e[type=minecraft:item,nbt={Item:{id:\"minecraft:coal_ore\"}},limit=1,sort=nearest] Item" 2>&1 || true)
        case "$SPILL_ITEM" in
            *"minecraft:coal_ore"*) break ;;
        esac
        ctl wait 5 >/dev/null
    done
    # The break's own reply is the drop record; the entity reads above add the payload tag.
    if jq -e '(.drops["actuallyadditions:crusher"] // 0) >= 1 and (.drops["minecraft:coal_ore"] // 0) >= 1' \
            <<<"$BREAK" >/dev/null; then
        case "$DROP_ITEM" in
            *"following entity data"*)
                case "$SPILL_ITEM" in *"minecraft:coal_ore"*) break ;; esac ;;
        esac
    fi
    echo "  attempt $break_attempt: the drop record or the reads were incomplete; rebuilding the machine"
done
case "$DROP_ITEM" in
    *"following entity data"*) ;;
    *) fail "could not read the crusher drop's Item tag: $DROP_ITEM" ;;
esac
grep -qE 'energy: *[0-9]+' <<<"$DROP_ITEM" || fail "the crusher drop carries no energy: $DROP_ITEM"
grep -qE 'progress: *[0-9]+' <<<"$DROP_ITEM" || fail "the crusher drop carries no progress: $DROP_ITEM"
PAYLOAD_ENERGY=$(sed -nE 's/.*energy: *([0-9]+).*/\1/p' <<<"$DROP_ITEM")
PAYLOAD_PROGRESS=$(sed -nE 's/.*progress: *([0-9]+).*/\1/p' <<<"$DROP_ITEM")
echo "  payload: energy $PAYLOAD_ENERGY (machine $CRUSH_ENERGY), progress $PAYLOAD_PROGRESS (machine $CRUSH_PROGRESS)"
# The generator beside it keeps pushing FE until the block is gone, and the operation keeps
# ticking, so the payload's numbers are the machine's own at the moment of the break, not the
# values read a second earlier; the empty machine's zero payload below is the differential.
[ "$PAYLOAD_ENERGY" -gt 0 ] && [ "$PAYLOAD_ENERGY" -le 60000 ] \
    || fail "the payload's FE is not a charged machine's own ($PAYLOAD_ENERGY): $DROP_ITEM"
[ "$PAYLOAD_PROGRESS" -ge "$CRUSH_PROGRESS" ] && [ "$PAYLOAD_PROGRESS" -lt 100 ] \
    || fail "the payload's progress is not the operation's own ($PAYLOAD_PROGRESS vs $CRUSH_PROGRESS): $DROP_ITEM"
# The counterfactual: the flipped assertion ("the container's `Items` ride the payload") passes
# only on the defect, so it must fail on this package.
if [ "$SELFTEST" = drops ]; then
    grep -q 'Items' <<<"$DROP_ITEM" \
        || fail "SELFTEST drops: the payload carries no Items (the fixed behaviour); the flipped assertion 'Items travel' fails, so the real assertion can fail"
    fail "SELFTEST drops: the payload carried the container's Items, which is the defect this version fixes"
fi
grep -q 'Items' <<<"$DROP_ITEM" \
    && fail "the payload carries the container's Items, which the engine spills by itself: $DROP_ITEM"
echo "  the drop carries energy and progress and no Items"
echo "  the spilled input's Item tag: $SPILL_ITEM"
case "$SPILL_ITEM" in
    *"minecraft:coal_ore"*) ;;
    *) fail "the crushed input did not spill as its own drop: $SPILL_ITEM" ;;
esac
grep -q 'block_entity_data\|energy' <<<"$SPILL_ITEM" \
    && fail "the spilled input carried the machine's state: $SPILL_ITEM"
# Place it back: the FE comes back with it, and the container is empty because the contents
# spilled instead of riding the payload.
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl tp "$CT.5" 100 "$(centre "$CT_Z")" >/dev/null
ctl wait 40
for _ in 1 2 3; do
    HELD=$(ctl inventory | jq -r '.held.item // empty')
    [ "$HELD" = "actuallyadditions:crusher" ] && break
    DROP=$(ctl entities 12 item | jq -r '[.entities[] | select(.item.item == "actuallyadditions:crusher") | .position] | first // empty | @csv')
    [ -n "$DROP" ] || break
    IFS=, read -r dx dy dz <<<"$DROP"
    ctl tp "$dx" "$dy" "$dz" >/dev/null
    ctl wait 20
done
HELD=$(ctl inventory | jq -r '.held.item // empty')
echo "  held after the walk: ${HELD:-none}"
[ "$HELD" = "actuallyadditions:crusher" ] \
    || fail "the broken crusher was not picked up: $(ctl inventory | jq -c '.counts')"
ctl tp "$CT_RESTORE_X.5" 100 "$((CT_Z - 1)).5" >/dev/null
ctl wait 6
ctl place $CT_RESTORE_X 100 "$CT_Z" >/dev/null || fail "the crusher could not be placed again"
ctl wait 10
PLACED=$(ctl block $CT_RESTORE_X 100 "$CT_Z" | jq -r '.name // .block // empty')
[ "$PLACED" = "actuallyadditions:crusher" ] || fail "the placed machine is not a crusher: $PLACED"
AFTER_CRUSH=$(info $CT_RESTORE_X 100 "$CT_Z")
echo "  after placing it again: $AFTER_CRUSH"
AFTER_CRUSH_ENERGY=$(energy_of "$AFTER_CRUSH")
echo "  crusher FE $CRUSH_ENERGY -> $AFTER_CRUSH_ENERGY"
[ "$AFTER_CRUSH_ENERGY" -gt 0 ] \
    || fail "the placed crusher lost its FE ($CRUSH_ENERGY -> $AFTER_CRUSH_ENERGY): $AFTER_CRUSH"
for field in input out0 out1; do
    [ "$(field_of "$AFTER_CRUSH" "$field")" = "empty" ] \
        || fail "the placed crusher restored its container ($field): $AFTER_CRUSH"
done
# Progress rides the payload (asserted above) and is cleared by the machine's own rule the moment
# it ticks with an empty input (`runtime::Crusher::tick`), so an empty placed machine reads 0; the
# point of the assertion is that the *stacks* did not ride along.
echo "  the placed crusher kept its FE and came back with an empty container"

echo "== differential: an empty crusher's payload is zeros =="
# The same break on a machine that holds nothing: its payload carries energy 0 and progress 0, so
# the values restored above are the broken machine's own and not a default the placement invents.
ctl command "setblock $CT_FRESH_X 100 $CT_Z actuallyadditions:crusher" >/dev/null
ctl wait 8
FRESH_CRUSH=$(info $CT_FRESH_X 100 $CT_Z)
echo "  a harness-given crusher: $FRESH_CRUSH"
[ "$(energy_of "$FRESH_CRUSH")" = 0 ] || fail "the fresh crusher has FE: $FRESH_CRUSH"
[ "$(progress_of "$FRESH_CRUSH")" = 0 ] || fail "the fresh crusher has progress: $FRESH_CRUSH"
# Clear the ground first: an empty machine's drop is the only item entity this phase needs to
# find, so the nearest item is unambiguous.
ctl command "kill @e[type=item]" >/dev/null
ctl wait 4
ctl command "gamemode survival @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
# 3.5 blocks off (see the generator's break): close enough to mine, too far to pick up.
ctl tp "$CT_FRESH_X.5" 100 "$((CT_Z - 3)).5" >/dev/null
ctl wait 6
BREAK=$(ctl break $CT_FRESH_X 100 "$CT_Z") || fail "the empty crusher did not break"
echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$BREAK")"
jq -e '((.drops["actuallyadditions:crusher"] // 0) + (.picked_up["actuallyadditions:crusher"] // 0)) >= 1' \
    <<<"$BREAK" >/dev/null || fail "the empty crusher did not drop itself: $BREAK"
ctl wait 30
FRESH_GONE=$(ctl block $CT_FRESH_X 100 "$CT_Z" | jq -r '.name // .block // empty')
[ "$FRESH_GONE" = "minecraft:air" ] || fail "the empty crusher was not broken ($FRESH_GONE)"
echo "  items near the empty break: $(ctl entities 12 item | jq -c '[.entities[] | select(.kind == "item") | .item.item]')"
# The drop may lie in the world or have been taken into the inventory before the step-back
# above (a player within ~1 block picks an item up after its 10-tick delay). Both outcomes prove
# the same thing; a world drop additionally lets the raw `Item` tag be read, and a picked-up
# stack is proven by placing it again below.
FRESH_DROP=""
FRESH_IN_HAND=false
for _ in $(seq 1 16); do
    FRESH_DROP=$(ctl command "data get entity @e[type=minecraft:item,limit=1,sort=nearest,distance=..8] Item" 2>&1 || true)
    case "$FRESH_DROP" in
        *"following entity data"*) break ;;
    esac
    if [ "$(ctl inventory | jq -r '.counts["actuallyadditions:crusher"] // 0')" -ge 1 ]; then
        FRESH_IN_HAND=true
        break
    fi
    ctl wait 5 >/dev/null
done
if [ "$FRESH_IN_HAND" = true ]; then
    echo "  the empty crusher's drop went into the inventory, not the ground: $FRESH_DROP"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
else
    echo "  the empty crusher's Item tag: $FRESH_DROP"
    case "$FRESH_DROP" in
        *"following entity data"*) ;;
        *) fail "the empty crusher neither dropped nor was picked up: $FRESH_DROP" ;;
    esac
    # An idle machine writes nothing back (`BlockEntityTickReply::Unchanged`), so its saved
    # compound holds no state keys at all and the allowlist carries only the `id`: a zero payload
    # either way.
    grep -qE 'energy: *[1-9]' <<<"$FRESH_DROP" \
        && fail "an empty crusher's payload carries FE: $FRESH_DROP"
    grep -qE 'progress: *[1-9]' <<<"$FRESH_DROP" \
        && fail "an empty crusher's payload carries progress: $FRESH_DROP"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl wait 2
    ctl tp "$CT_FRESH_X.5" 100 "$(centre "$CT_Z")" >/dev/null
    ctl wait 40
    for _ in 1 2 3; do
        HELD=$(ctl inventory | jq -r '.held.item // empty')
        [ "$HELD" = "actuallyadditions:crusher" ] && break
        DROP=$(ctl entities 12 item | jq -r '[.entities[] | select(.item.item == "actuallyadditions:crusher") | .position] | first // empty | @csv')
        [ -n "$DROP" ] || break
        IFS=, read -r dx dy dz <<<"$DROP"
        ctl tp "$dx" "$dy" "$dz" >/dev/null
        ctl wait 20
    done
fi
HELD=$(ctl inventory | jq -r '.held.item // empty')
if [ "$HELD" != "actuallyadditions:crusher" ]; then
    ctl select actuallyadditions:crusher >/dev/null 2>&1 \
        || fail "the empty crusher's drop is in neither the world nor the hand: $(ctl inventory | jq -c '.counts')"
    ctl wait 3
fi
ctl tp "$CT_FRESH_RESTORE_X.5" 100 "$((CT_Z - 1)).5" >/dev/null
ctl wait 6
ctl place $CT_FRESH_RESTORE_X 100 "$CT_Z" >/dev/null || fail "the empty crusher could not be placed again"
ctl wait 10
PLACED=$(ctl block $CT_FRESH_RESTORE_X 100 "$CT_Z" | jq -r '.name // .block // empty')
[ "$PLACED" = "actuallyadditions:crusher" ] || fail "the placed machine is not a crusher: $PLACED"
FRESH_AFTER=$(info $CT_FRESH_RESTORE_X 100 "$CT_Z")
echo "  the empty crusher placed again: $FRESH_AFTER"
[ "$(energy_of "$FRESH_AFTER")" = 0 ] || fail "an empty crusher came back with FE: $FRESH_AFTER"
echo "  a broken empty crusher comes back empty"

echo "== the readout is operator-only: a level-0 LAN guest is refused, level-0 commands answer =="

# `/actuallyadditions info` names a crusher's input and recipe anywhere in the level, so it is a
# level-2 command. `op`/`deop` cannot make a non-operator on an integrated server (both are
# dedicated-only: `commands/profiles.rs`, `dedicated_lists`), and the refusal text alone is
# ambiguous — an earlier version grepped for it and matched the failed `deop`'s own refusal,
# proving nothing (HANDOVER §9d 6). The route that works is a LAN guest at permission level 0 and
# a differential: the same guest must be able to run level-0 commands, and only then is its
# refusal of the level-2 command evidence.
line=$(info 1 100 0)
echo "  as the world's owner: $line"
case "$line" in
    "Crusher at 1,100,0:"*) ;;
    *) fail "the owner could not read the crusher: $line" ;;
esac
LAN_PORT=$(ctl lan open 0 | jq -r '.port')
[ "$LAN_PORT" != "null" ] || fail "the host did not open its world to LAN"
echo "  LAN port $LAN_PORT (guest commands off: a guest joins at level 0)"
rm -f "$GSOCK"
HORIZON_HOME=$SCRATCH/guest "$CTL" --socket "$GSOCK" launch \
    --game "$GAME" --headless --resources "$RES" --no-pause >/dev/null
sleep 3
CONNECT=$(gctl connect "127.0.0.1:$LAN_PORT" Guest 2>&1 || true)
echo "  guest connect: $CONNECT"
JOINED=false
for _ in $(seq 1 60); do
    if [ "$(gctl status 2>/dev/null | jq -r '.server.joined // false')" = true ] \
        && [ "$(gctl status 2>/dev/null | jq -r '.server.loaded // false')" = true ]; then
        JOINED=true
        break
    fi
    sleep 2
done
[ "$JOINED" = true ] || fail "the guest never joined the LAN world"
gctl command "/help" >/dev/null
HELP_REPLY=""
for _ in $(seq 1 20); do
    HELP_REPLY=$(gctl messages 12 | jq -r '.chat[]' 2>/dev/null | grep -m1 '^/' || true)
    [ -n "$HELP_REPLY" ] && break
    sleep 1
done
echo "  the level-0 guest runs /help: ${HELP_REPLY:-<none>}"
[ -n "$HELP_REPLY" ] \
    || fail "the level-0 guest cannot run /help, so a refusal below would prove nothing"
# The second level-0 differential was /list ("players online") until pin
# 7ec3f5b: there the guest answers "Unknown or incomplete command" for it
# (hosted run 49532156660 diagnostic dump, remote forwarded leg identical) —
# the guest tree no longer carries /list at this pin. /tell to self is the
# same proof (a level-0 command executing and echoing back), so it stands in.
gctl command "/tell Guest aa-guest-probe" >/dev/null
LIST_REPLY=""
for _ in $(seq 1 60); do
    LIST_REPLY=$(gctl messages 12 | jq -r '.chat[]' 2>/dev/null | grep -m1 'aa-guest-probe' || true)
    [ -n "$LIST_REPLY" ] && break
    sleep 1
done
echo "  the level-0 guest runs /tell (ex-/list differential): ${LIST_REPLY:-<none>}"
if [ -z "$LIST_REPLY" ]; then
    echo "  guest messages after /tell (diagnostic): $(gctl messages 20 2>/dev/null | jq -c '.chat[]?' 2>/dev/null | head -20)"
fi
[ -n "$LIST_REPLY" ] || fail "the level-0 guest cannot run /tell either (the ex-/list differential)"
gctl command "/actuallyadditions info 1 100 0" >/dev/null
GUEST_WINDOW=""
for _ in $(seq 1 20); do
    GUEST_WINDOW=$(gctl messages 4 | jq -r '.chat[]' 2>/dev/null || true)
    grep -qiE 'unknown or incomplete command|permission|incorrect argument' <<<"$GUEST_WINDOW" && break
    sleep 1
done
echo "  as a level-0 guest: $(tr '\n' ' ' <<<"$GUEST_WINDOW")"
grep -qiE 'unknown or incomplete command|permission|incorrect argument' <<<"$GUEST_WINDOW" \
    || fail "a level-0 guest was not refused: $GUEST_WINDOW"
if grep -qE 'Crusher at 1,100,0:' <<<"$GUEST_WINDOW"; then
    fail "a level-0 guest received the readout: $GUEST_WINDOW"
fi
gctl quit >/dev/null 2>&1 || true
sleep 1
ctl lan close >/dev/null 2>&1 || true
line=$(info 1 100 0)
echo "  as the owner after the guest left: $line"
case "$line" in
    "Crusher at 1,100,0:"*) ;;
    *) fail "the owner lost the readout after the guest leg: $line" ;;
esac

echo "== the machines survive save + quit + relaunch =="
before=$(info 0 100 0)
echo "  before: $before"
ctl save >/dev/null
ctl wait 5
ctl quit >/dev/null 2>&1 || true
sleep 3
launch
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 20
after=$(info 0 100 0)
echo "  after relaunch: $after"
[ "$(burning_of "$after")" -gt 0 ] || fail "the generator lost its burn across a relaunch: $after"
has 1 100 0 minecraft:coal 3
line=$(info 1 100 0)
echo "  crusher after relaunch: $line"
[ "$(energy_of "$line")" -gt 0 ] || fail "the crusher lost its FE across a relaunch: $line"

echo "== the Coal Generator's own recipe crafts (slice 3, 0.2.4) =="
# The recipe is carried from the jar (`data/actuallyadditions/recipe/coal_generator.json`,
# `CIC / CAC / CIC`). Until 0.2.4 the loader dropped it — `#c:cobblestones` and
# `actuallyadditions:iron_casing` did not resolve — so the machine had no recipe at all. The table,
# the grid fill, the tag members and the two controls live in tools/craft_check.py (the same tool
# shape bigreactors uses for its nine recipes).
CRAFT_X=20; CRAFT_Z=8
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
NEGATIVE_FLAG=""
if [ "$NEGATIVE" = 1 ]; then NEGATIVE_FLAG="--negative"; fi
PAPER_FLAG=""
if [ "$SELFTEST" = ricepaper ]; then PAPER_FLAG="--selftest-ricepaper"; fi
RESTONIA_FLAG=""
if [ "$SELFTEST" = restonia ]; then RESTONIA_FLAG="--selftest-restonia"; fi
PALIS_FLAG=""
if [ "$SELFTEST" = palis ]; then PALIS_FLAG="--selftest-palis"; fi
DIAMATINE_FLAG=""
if [ "$SELFTEST" = diamatine ]; then DIAMATINE_FLAG="--selftest-diamatine"; fi
VOID_FLAG=""
if [ "$SELFTEST" = void ]; then VOID_FLAG="--selftest-void"; fi
EMERADIC_FLAG=""
if [ "$SELFTEST" = emeradic ]; then EMERADIC_FLAG="--selftest-emeradic"; fi
ENORI_FLAG=""
if [ "$SELFTEST" = enori ]; then ENORI_FLAG="--selftest-enori"; fi
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" $CRAFT_X 100 $CRAFT_Z $NEGATIVE_FLAG $PAPER_FLAG $RESTONIA_FLAG $PALIS_FLAG $DIAMATINE_FLAG $VOID_FLAG $EMERADIC_FLAG $ENORI_FLAG \
    || fail "the Coal Generator's recipe phase failed (see the FAIL line above)"

# (0.2.48) The rice_seeds crafted from one rice plant on farmland: the last table
# phase leaves exactly one in the inventory (its grid was cleared, one rice given).
ctl command "gamemode creative @s" >/dev/null
ctl command "setblock 18 99 -6 minecraft:farmland" >/dev/null
ctl command "setblock 18 100 -6 minecraft:air" >/dev/null
ctl wait 4
ctl tp 18.5 100 -3.5 >/dev/null
ctl wait 4
ctl select actuallyadditions:rice_seeds >/dev/null \
    || fail "the rice_seeds crafted in the table are not in the inventory"
ctl look-at-block 18 99 -6 up >/dev/null
ctl interact 18 99 -6 >/dev/null || fail "planting the crafted rice seeds failed"
ctl wait 6
PLANTED_CRAFTED=$(ctl block 18 100 -6 | jq -r '.name // .block // empty')
echo "  planted crafted rice_seeds: $PLANTED_CRAFTED ($(ctl block 18 100 -6 | jq -c '{state, name, block}'))"
[ "$PLANTED_CRAFTED" = "actuallyadditions:rice" ] \
    || fail "the crafted rice_seeds planted '$PLANTED_CRAFTED', not actuallyadditions:rice"
echo "  the crafted seeds planted rice on farmland (the loop closes)"
ctl screenshot "$SHOT_DIR/rice-seeds-planted.png" >/dev/null 2>&1 || true
echo "  screenshot: rice-seeds-planted.png (read-open by the agent, never committed)"
ctl command "setblock 18 99 -6 minecraft:stone" >/dev/null
ctl command "setblock 18 100 -6 minecraft:air" >/dev/null

# ---------------------------------------------------------------------------
# M: the lens items and the lens slot (0.2.10)
# ---------------------------------------------------------------------------
echo "== the lens items and the lens slot (0.2.10) =="
# click_with and the dropped-item summon are used by later phases too; the definitions here are
# identical to those further down (bash redefinition is harmless) and keep this phase self-contained.
click_with() { # click_with ITEM X Y Z
    ctl command "execute in minecraft:overworld run tp @s $2.5 100 $(( $4 - 2 )).5" >/dev/null
    ctl wait 6
    ctl command "item replace entity @s hotbar.0 with $1 1" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block "$2" "$3" "$4" up >/dev/null
    ctl wait 2
    ctl interact "$2" "$3" "$4" >/dev/null 2>&1 || true
    ctl wait 4
}
lens_drop() { # lens_drop ITEM COUNT X Y Z
    ctl command "kill @e[type=item]" >/dev/null
    ctl command "summon minecraft:item $3 $4 $5 {Item:{id:\"$1\",count:$2},PickupDelay:32767s}" >/dev/null
    ctl wait 10
}
LENS_Z=40
ctl command "fill -8 99 36 24 99 48 minecraft:stone" >/dev/null
ctl command "fill -8 100 36 24 110 48 minecraft:air" >/dev/null
LENS_X=0
ctl command "setblock $LENS_X 100 $LENS_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl tp "$((LENS_X + 4)).5" 100 "$(centre "$LENS_Z")" >/dev/null
ctl wait 20
line=$(info "$LENS_X" 100 "$LENS_Z")
echo "  the machine as placed: $line"
case "$line" in
    *"lens default"*) ;;
    *) fail "a fresh reconstructor does not read lens default: $line" ;;
esac

# M1: the lens crafted by craft_check.py (left in the inventory) fills the empty slot.
click_with actuallyadditions:lens "$LENS_X" 100 "$LENS_Z"
line=$(info "$LENS_X" 100 "$LENS_Z")
echo "  after the lens click: $line"
if [ "$SELFTEST" = lens ]; then
    # The flipped assertion says the slot stays empty. It passes only on a package without the
    # acceptance rule, so this run must fail.
    case "$line" in
        *"lens default"*) ;;
        *) fail "SELFTEST lens: the slot accepted the lens (the real assertion); the flipped assertion 'it stays empty' fails, so the real one can fail" ;;
    esac
    fail "SELFTEST lens: the flipped assertion passed (the slot refused the lens), so it proves nothing"
fi
case "$line" in
    *"lens actuallyadditions:lens x1"*) ;;
    *) fail "the lens click did not fill the slot: $line" ;;
esac

# M2: a non-lens is refused, leaving the installed lens in place.
click_with minecraft:stick "$LENS_X" 100 "$LENS_Z"
line=$(info "$LENS_X" 100 "$LENS_Z")
echo "  after a stick click: $line"
case "$line" in
    *"lens actuallyadditions:lens x1"*) ;;
    *) fail "a non-lens replaced the installed lens: $line" ;;
esac

# M3: a second lens is refused by the occupied slot, not stacked and not swapped.
ctl command "give @s actuallyadditions:lens 1" >/dev/null
ctl wait 4
click_with actuallyadditions:lens "$LENS_X" 100 "$LENS_Z"
line=$(info "$LENS_X" 100 "$LENS_Z")
echo "  after a second lens click: $line"
case "$line" in
    *"lens actuallyadditions:lens x1"*) ;;
    *) fail "the occupied slot took a second lens: $line" ;;
esac
SECOND_HELD=$(ctl inventory | jq -r '.held.item // empty')
echo "  the refused lens is still in hand: $SECOND_HELD"
[ "$SECOND_HELD" = actuallyadditions:lens ] || fail "the occupied slot consumed the second lens: $SECOND_HELD"

# M4: a dropped lens in the beam becomes lens_of_color. 6,040 CF pays the 1,000 CF gate (5,040
# left) and the 5,000 CF ring conversion, leaving 40 — the item half the port already ships.
ctl command "give @s actuallyadditions:lens 1" >/dev/null
ctl wait 4
lens_drop actuallyadditions:lens 1 "$(centre "$((LENS_X + 2))")" 100 "$(centre "$LENS_Z")"
ctl tp "$((LENS_X + 6)).5" 100 "$(centre "$LENS_Z")" >/dev/null
charge "$LENS_X" 100 "$LENS_Z" 6040 >/dev/null
ctl wait 120
COLOUR=$(ground actuallyadditions:lens_of_color)
LEFT_LENS=$(ground actuallyadditions:lens)
line=$(info "$LENS_X" 100 "$LENS_Z")
echo "  a dropped lens in the beam: $COLOUR lens_of_color, $LEFT_LENS lens left; $line"
[ "$COLOUR" = 1 ] || fail "the dropped lens did not convert to lens_of_color ($COLOUR)"
[ "$LEFT_LENS" = 0 ] || fail "the converted lens is still on the ground ($LEFT_LENS)"
[ "$(energy_of "$line")" = 40 ] || fail "6,040 CF is not the gate plus the 5,000 CF lens conversion: $line"

# M5: the differential — a dropped non-lens stays and the shot spends only its gate.
DIFF_LENS_X=8
ctl command "setblock $DIFF_LENS_X 100 $LENS_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
lens_drop minecraft:stick 1 "$(centre "$((DIFF_LENS_X + 2))")" 100 "$(centre "$LENS_Z")"
ctl tp "$((DIFF_LENS_X + 6)).5" 100 "$(centre "$LENS_Z")" >/dev/null
charge "$DIFF_LENS_X" 100 "$LENS_Z" 1040 >/dev/null
ctl wait 120
[ "$(ground minecraft:stick)" = 1 ] || fail "a non-lens in the beam was converted"
# `lens_drop` clears item entities first, so the earlier M4 output is gone: any lens_of_color
# here would be this shot's, and the non-lens recipe must produce none.
COLOUR_AFTER=$(ground actuallyadditions:lens_of_color)
[ "$COLOUR_AFTER" = 0 ] || fail "the differential made a lens_of_color ($COLOUR_AFTER)"
line=$(info "$DIFF_LENS_X" 100 "$LENS_Z")
echo "  the differential after its shot: $line"
[ "$(energy_of "$line")" = 40 ] || fail "the differential's shot did not spend exactly its gate: $line"

ctl command "clear @s" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
# Restore the arena stance: the block legs after this one break blocks at negative z from here.
ctl command "tp @s 0.5 100 3.5" >/dev/null
ctl wait 6

ctl command "clear @s" >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4

echo "== the Iron Casing block places, reads back and drops itself =="
# The jar's `iron_casing` is a block (`Blocks.IRON_CASING`, `ActuallyBlocks.java:42`), not just the
# item the Coal Generator recipe keys on: it must place, read back, refuse an id the package does
# not declare, and drop itself from its carried loot table.
CASING_X=22; CASING_Z=-6
ctl command "clear @s" >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "setblock $CASING_X 100 $CASING_Z actuallyadditions:iron_casing" >/dev/null
ctl wait 6
CASING_AT=$(ctl block "$CASING_X" 100 "$CASING_Z" | jq -r '.name // .block // empty')
echo "  block($CASING_X,100,$CASING_Z) = $CASING_AT"
[ "$CASING_AT" = "actuallyadditions:iron_casing" ] || fail "the Iron Casing block did not place: $CASING_AT"
ctl give actuallyadditions:iron_casing 1 >/dev/null
ctl wait 4
GIVEN=$(ctl inventory | jq -c '.counts')
echo "  given: $GIVEN"
case "$GIVEN" in
    *"actuallyadditions:iron_casing"*) ;;
    *) fail "the Iron Casing item was not given: $GIVEN" ;;
esac
UNKNOWN=$(ctl give actuallyadditions:does_not_exist 1 2>&1 || true)
echo "  give an unknown id: $UNKNOWN"
case "$UNKNOWN" in
    *"unknown item"*) ;;
    *) fail "an id the package does not declare was accepted: $UNKNOWN" ;;
esac
# Break it in survival with a real tool: the carried loot table drops the block itself.
ctl command "clear @s" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
# 3.5 blocks off (see the generator's break above): close enough to mine, too far to pick up.
# It stands at z=$CASING_Z, clear of the crafting table at (20, 100, 8): a block between the eye and
# the target is what `ctl break`'s aim refuses ("... is in the way").
ctl tp "$CASING_X.5" 100 "$((CASING_Z + 3)).5" >/dev/null
ctl wait 6
echo "  at $(ctl state | jq -c '.player.position')"
BREAK=$(ctl break $CASING_X 100 "$CASING_Z") || fail "the Iron Casing did not break: $BREAK"
echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$BREAK")"
jq -e '((.drops["actuallyadditions:iron_casing"] // 0) + (.picked_up["actuallyadditions:iron_casing"] // 0)) >= 1' \
    <<<"$BREAK" >/dev/null || fail "the Iron Casing did not drop itself: $BREAK"
ctl wait 20
CASING_GONE=$(ctl block "$CASING_X" 100 "$CASING_Z" | jq -r '.name // .block // empty')
[ "$CASING_GONE" = "minecraft:air" ] || fail "the Iron Casing was not broken ($CASING_GONE)"
echo "  the Iron Casing dropped itself (asserted from the break's own drop record)"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== the Restonia crystal blocks place, read back and drop themselves (0.2.55) =="
# `BlockCrystal` is a plain full block (`defaultPickProps().sound(AMETHYST)`) whose
# carried loot table drops itself; the same stance as the Iron Casing leg: 3.5
# blocks off, close enough to mine, too far to pick the drop up.
CRYSTAL_X=24; CRYSTAL_Z=-6
ctl command "clear @s" >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:restonia_crystal_block" >/dev/null
ctl command "setblock $((CRYSTAL_X + 2)) 100 $CRYSTAL_Z actuallyadditions:empowered_restonia_crystal_block" >/dev/null
ctl wait 6
for offset in 0 2; do
    CRYSTAL_AT=$(ctl block $((CRYSTAL_X + offset)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    echo "  block($((CRYSTAL_X + offset)),100,$CRYSTAL_Z) = $CRYSTAL_AT"
done
[ "$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:restonia_crystal_block" ] \
    || fail "the Restonia Crystal Block did not place"
[ "$(ctl block $((CRYSTAL_X + 2)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:empowered_restonia_crystal_block" ] \
    || fail "the Empowered Restonia Crystal Block did not place"
# A floor under the stance and the asserted raw tp: the stance is set in
# creative, the leg then switches to survival, and without ground the player
# falls while the breaks run (see stand_at). The platform spans the stance's
# block column: a player at z=-3.5 occupies block z=-4, so one block beside it
# is not under it (measured: 13.6 blocks away at the break, run 50561653898).
ctl command "fill $((CRYSTAL_X - 1)) 99 $((CRYSTAL_Z + 2)) $((CRYSTAL_X + 1)) 99 $((CRYSTAL_Z + 4)) minecraft:stone" >/dev/null
stand_at "$CRYSTAL_X.5" 100 "$((CRYSTAL_Z + 3)).5"
ctl screenshot "$SHOT_DIR/restonia-crystal-blocks.png" >/dev/null 2>&1 || true
echo "  screenshot: restonia-crystal-blocks.png (read-open by the agent, never committed)"
ctl command "gamemode survival @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
# Re-assert the stance after the survival switch: a tp under load can land late, and the
# break's reach check reads the server's position (measured flake, run 50672230893: the
# stance read 0 away, the first break then answered 6.0 blocks away). One re-assert here
# covers the whole crystal-block family below, which shares this stance.
stand_at "$CRYSTAL_X.5" 100 "$((CRYSTAL_Z + 3)).5"
for crystal_block in restonia_crystal_block empowered_restonia_crystal_block; do
    ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:$crystal_block" >/dev/null
    ctl wait 6
    # Re-assert the stance before every break: run 52011140186 measured the player 13.2 blocks
    # away mid-family (the survival fall the family-start re-assert alone did not cover).
    stand_at "$CRYSTAL_X.5" 100 "$((CRYSTAL_Z + 3)).5" >/dev/null
    CRYSTAL_BREAK=$(ctl break "$CRYSTAL_X" 100 "$CRYSTAL_Z") || fail "the $crystal_block did not break: $CRYSTAL_BREAK"
    echo "  break ($crystal_block): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$CRYSTAL_BREAK")"
    jq -e --arg id "actuallyadditions:$crystal_block" \
        '((.drops[$id] // 0) + (.picked_up[$id] // 0)) >= 1' <<<"$CRYSTAL_BREAK" >/dev/null \
        || fail "the $crystal_block did not drop itself: $CRYSTAL_BREAK"
    ctl wait 20
    CRYSTAL_GONE=$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    [ "$CRYSTAL_GONE" = "minecraft:air" ] || fail "the $crystal_block was not broken ($CRYSTAL_GONE)"
done
echo "  both crystal blocks dropped themselves (asserted from each break's own drop record)"

echo "== the Palis crystal blocks place, read back and drop themselves (0.2.56) =="
# The same `BlockCrystal` shape and stance as the Restonia leg above (3.5 blocks
# off, survival, an iron pickaxe); the coordinates are free again because that
# leg broke its blocks.
ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:palis_crystal_block" >/dev/null
ctl command "setblock $((CRYSTAL_X + 2)) 100 $CRYSTAL_Z actuallyadditions:empowered_palis_crystal_block" >/dev/null
ctl wait 6
for offset in 0 2; do
    PALIS_AT=$(ctl block $((CRYSTAL_X + offset)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    echo "  block($((CRYSTAL_X + offset)),100,$CRYSTAL_Z) = $PALIS_AT"
done
[ "$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:palis_crystal_block" ] \
    || fail "the Palis Crystal Block did not place"
[ "$(ctl block $((CRYSTAL_X + 2)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:empowered_palis_crystal_block" ] \
    || fail "the Empowered Palis Crystal Block did not place"
ctl screenshot "$SHOT_DIR/palis-crystal-blocks.png" >/dev/null 2>&1 || true
echo "  screenshot: palis-crystal-blocks.png (read-open by the agent, never committed)"
for palis_block in palis_crystal_block empowered_palis_crystal_block; do
    ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:$palis_block" >/dev/null
    ctl wait 6
    stand_at "$CRYSTAL_X.5" 100 "$((CRYSTAL_Z + 3)).5" >/dev/null
    PALIS_BREAK=$(ctl break "$CRYSTAL_X" 100 "$CRYSTAL_Z") || fail "the $palis_block did not break: $PALIS_BREAK"
    echo "  break ($palis_block): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$PALIS_BREAK")"
    jq -e --arg id "actuallyadditions:$palis_block" \
        '((.drops[$id] // 0) + (.picked_up[$id] // 0)) >= 1' <<<"$PALIS_BREAK" >/dev/null \
        || fail "the $palis_block did not drop itself: $PALIS_BREAK"
    ctl wait 20
    PALIS_GONE=$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    [ "$PALIS_GONE" = "minecraft:air" ] || fail "the $palis_block was not broken ($PALIS_GONE)"
done
echo "  both Palis crystal blocks dropped themselves (asserted from each break's own drop record)"

echo "== the Diamatine crystal blocks place, read back and drop themselves (0.2.57) =="
# The same `BlockCrystal` shape and stance as the Restonia/Palis legs above (3.5
# blocks off, survival, an iron pickaxe); the coordinates are free again because
# those legs broke their blocks.
ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:diamatine_crystal_block" >/dev/null
ctl command "setblock $((CRYSTAL_X + 2)) 100 $CRYSTAL_Z actuallyadditions:empowered_diamatine_crystal_block" >/dev/null
ctl wait 6
for offset in 0 2; do
    DIAMATINE_AT=$(ctl block $((CRYSTAL_X + offset)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    echo "  block($((CRYSTAL_X + offset)),100,$CRYSTAL_Z) = $DIAMATINE_AT"
done
[ "$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:diamatine_crystal_block" ] \
    || fail "the Diamatine Crystal Block did not place"
[ "$(ctl block $((CRYSTAL_X + 2)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:empowered_diamatine_crystal_block" ] \
    || fail "the Empowered Diamatine Crystal Block did not place"
ctl screenshot "$SHOT_DIR/diamatine-crystal-blocks.png" >/dev/null 2>&1 || true
echo "  screenshot: diamatine-crystal-blocks.png (read-open by the agent, never committed)"
for diamatine_block in diamatine_crystal_block empowered_diamatine_crystal_block; do
    ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:$diamatine_block" >/dev/null
    ctl wait 6
    stand_at "$CRYSTAL_X.5" 100 "$((CRYSTAL_Z + 3)).5" >/dev/null
    DIAMATINE_BREAK=$(ctl break "$CRYSTAL_X" 100 "$CRYSTAL_Z") || fail "the $diamatine_block did not break: $DIAMATINE_BREAK"
    echo "  break ($diamatine_block): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$DIAMATINE_BREAK")"
    jq -e --arg id "actuallyadditions:$diamatine_block" \
        '((.drops[$id] // 0) + (.picked_up[$id] // 0)) >= 1' <<<"$DIAMATINE_BREAK" >/dev/null \
        || fail "the $diamatine_block did not drop itself: $DIAMATINE_BREAK"
    ctl wait 20
    DIAMATINE_GONE=$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    [ "$DIAMATINE_GONE" = "minecraft:air" ] || fail "the $diamatine_block was not broken ($DIAMATINE_GONE)"
done
echo "  both Diamatine crystal blocks dropped themselves (asserted from each break's own drop record)"

echo "== the Void crystal blocks place, read back and drop themselves (0.2.58) =="
# The same `BlockCrystal` shape and stance as the Restonia/Palis/Diamatine legs
# above (3.5 blocks off, survival, an iron pickaxe); the coordinates are free
# again because those legs broke their blocks.
ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:void_crystal_block" >/dev/null
ctl command "setblock $((CRYSTAL_X + 2)) 100 $CRYSTAL_Z actuallyadditions:empowered_void_crystal_block" >/dev/null
ctl wait 6
for offset in 0 2; do
    VOID_AT=$(ctl block $((CRYSTAL_X + offset)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    echo "  block($((CRYSTAL_X + offset)),100,$CRYSTAL_Z) = $VOID_AT"
done
[ "$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:void_crystal_block" ] \
    || fail "the Void Crystal Block did not place"
[ "$(ctl block $((CRYSTAL_X + 2)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:empowered_void_crystal_block" ] \
    || fail "the Empowered Void Crystal Block did not place"
ctl screenshot "$SHOT_DIR/void-crystal-blocks.png" >/dev/null 2>&1 || true
echo "  screenshot: void-crystal-blocks.png (read-open by the agent, never committed)"
for void_block in void_crystal_block empowered_void_crystal_block; do
    ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:$void_block" >/dev/null
    ctl wait 6
    stand_at "$CRYSTAL_X.5" 100 "$((CRYSTAL_Z + 3)).5" >/dev/null
    VOID_BREAK=$(ctl break "$CRYSTAL_X" 100 "$CRYSTAL_Z") || fail "the $void_block did not break: $VOID_BREAK"
    echo "  break ($void_block): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$VOID_BREAK")"
    jq -e --arg id "actuallyadditions:$void_block" \
        '((.drops[$id] // 0) + (.picked_up[$id] // 0)) >= 1' <<<"$VOID_BREAK" >/dev/null \
        || fail "the $void_block did not drop itself: $VOID_BREAK"
    ctl wait 20
    VOID_GONE=$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    [ "$VOID_GONE" = "minecraft:air" ] || fail "the $void_block was not broken ($VOID_GONE)"
done
echo "  both Void crystal blocks dropped themselves (asserted from each break's own drop record)"

echo "== the Emeradic crystal blocks place, read back and drop themselves (0.2.59) =="
# The same `BlockCrystal` shape and stance as the Restonia/Palis/Diamatine/Void
# legs above (3.5 blocks off, survival, an iron pickaxe); the coordinates are
# free again because those legs broke their blocks.
ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:emeradic_crystal_block" >/dev/null
ctl command "setblock $((CRYSTAL_X + 2)) 100 $CRYSTAL_Z actuallyadditions:empowered_emeradic_crystal_block" >/dev/null
ctl wait 6
for offset in 0 2; do
    EMERADIC_AT=$(ctl block $((CRYSTAL_X + offset)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    echo "  block($((CRYSTAL_X + offset)),100,$CRYSTAL_Z) = $EMERADIC_AT"
done
[ "$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:emeradic_crystal_block" ] \
    || fail "the Emeradic Crystal Block did not place"
[ "$(ctl block $((CRYSTAL_X + 2)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:empowered_emeradic_crystal_block" ] \
    || fail "the Empowered Emeradic Crystal Block did not place"
ctl screenshot "$SHOT_DIR/emeradic-crystal-blocks.png" >/dev/null 2>&1 || true
echo "  screenshot: emeradic-crystal-blocks.png (read-open by the agent, never committed)"
for emeradic_block in emeradic_crystal_block empowered_emeradic_crystal_block; do
    ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:$emeradic_block" >/dev/null
    ctl wait 6
    stand_at "$CRYSTAL_X.5" 100 "$((CRYSTAL_Z + 3)).5" >/dev/null
    EMERADIC_BREAK=$(ctl break "$CRYSTAL_X" 100 "$CRYSTAL_Z") || fail "the $emeradic_block did not break: $EMERADIC_BREAK"
    echo "  break ($emeradic_block): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$EMERADIC_BREAK")"
    jq -e --arg id "actuallyadditions:$emeradic_block" \
        '((.drops[$id] // 0) + (.picked_up[$id] // 0)) >= 1' <<<"$EMERADIC_BREAK" >/dev/null \
        || fail "the $emeradic_block did not drop itself: $EMERADIC_BREAK"
    ctl wait 20
    EMERADIC_GONE=$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    [ "$EMERADIC_GONE" = "minecraft:air" ] || fail "the $emeradic_block was not broken ($EMERADIC_GONE)"
done
echo "  both Emeradic crystal blocks dropped themselves (asserted from each break's own drop record)"

echo "== the Enori crystal blocks place, read back and drop themselves (0.2.60) =="
# The same `BlockCrystal` shape and stance as the Restonia/Palis/Diamatine/Void/
# Emeradic legs above (3.5 blocks off, survival, an iron pickaxe); the
# coordinates are free again because those legs broke their blocks.
ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:enori_crystal_block" >/dev/null
ctl command "setblock $((CRYSTAL_X + 2)) 100 $CRYSTAL_Z actuallyadditions:empowered_enori_crystal_block" >/dev/null
ctl wait 6
for offset in 0 2; do
    ENORI_AT=$(ctl block $((CRYSTAL_X + offset)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    echo "  block($((CRYSTAL_X + offset)),100,$CRYSTAL_Z) = $ENORI_AT"
done
[ "$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:enori_crystal_block" ] \
    || fail "the Enori Crystal Block did not place"
[ "$(ctl block $((CRYSTAL_X + 2)) 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')" = "actuallyadditions:empowered_enori_crystal_block" ] \
    || fail "the Empowered Enori Crystal Block did not place"
ctl screenshot "$SHOT_DIR/enori-crystal-blocks.png" >/dev/null 2>&1 || true
echo "  screenshot: enori-crystal-blocks.png (read-open by the agent, never committed)"
for enori_block in enori_crystal_block empowered_enori_crystal_block; do
    ctl command "setblock $CRYSTAL_X 100 $CRYSTAL_Z actuallyadditions:$enori_block" >/dev/null
    ctl wait 6
    stand_at "$CRYSTAL_X.5" 100 "$((CRYSTAL_Z + 3)).5" >/dev/null
    ENORI_BREAK=$(ctl break "$CRYSTAL_X" 100 "$CRYSTAL_Z") || fail "the $enori_block did not break: $ENORI_BREAK"
    echo "  break ($enori_block): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$ENORI_BREAK")"
    jq -e --arg id "actuallyadditions:$enori_block" \
        '((.drops[$id] // 0) + (.picked_up[$id] // 0)) >= 1' <<<"$ENORI_BREAK" >/dev/null \
        || fail "the $enori_block did not drop itself: $ENORI_BREAK"
    ctl wait 20
    ENORI_GONE=$(ctl block "$CRYSTAL_X" 100 "$CRYSTAL_Z" | jq -r '.name // .block // empty')
    [ "$ENORI_GONE" = "minecraft:air" ] || fail "the $enori_block was not broken ($ENORI_GONE)"
done
echo "  both Enori crystal blocks dropped themselves (asserted from each break's own drop record)"

echo "== the crystal clusters place, read back and drop their shards (0.2.61-0.2.64) =="
# `CrystalClusterBlock` is a six-facing block with its own shape that stands on
# a sturdy face; each carried loot table has two alternatives (the block under
# silk touch, else 2-8 shards of its own colour). Same survival stance as the
# crystal block legs above: 3.5 blocks off with an iron pickaxe, too far to pick
# the drops up. One loop, one colour at a time: Enori first (0.2.61), Restonia
# second (0.2.62), Palis third (0.2.63), Diamatine fourth (0.2.64), Void fifth
# (0.2.65), Emeradic sixth (0.2.66) - the same block class, one data set swapped.
CLUSTER_X=$CRYSTAL_X; CLUSTER_Z=$CRYSTAL_Z
# SELFTEST=cluster inverts the Enori shard assertion, SELFTEST=restonia-cluster
# the Restonia one, SELFTEST=palis-cluster the Palis one,
# SELFTEST=diamatine-cluster the Diamatine one, SELFTEST=void-cluster the
# Void one and SELFTEST=emeradic-cluster the Emeradic one; the other colours
# still run their real assertions in that run.
CLUSTER_INVERT=""
case "$SELFTEST" in
    cluster) CLUSTER_INVERT=enori ;;
    restonia-cluster) CLUSTER_INVERT=restonia ;;
    palis-cluster) CLUSTER_INVERT=palis ;;
    diamatine-cluster) CLUSTER_INVERT=diamatine ;;
    void-cluster) CLUSTER_INVERT=void ;;
    emeradic-cluster) CLUSTER_INVERT=emeradic ;;
esac
for CLUSTER_COLOUR in enori restonia palis diamatine void emeradic; do
CLUSTER_ID="actuallyadditions:${CLUSTER_COLOUR}_crystal_cluster"
CLUSTER_SHARD_ID="actuallyadditions:${CLUSTER_COLOUR}_crystal_shard"
# each colour starts from the plain stance: survival, one plain iron pickaxe
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
ctl command "setblock $CLUSTER_X 100 $CLUSTER_Z $CLUSTER_ID" >/dev/null
# The stance is asserted, not assumed: the break legs run in survival, and a
# stance that was dropped (or a player that is falling for want of a floor)
# measures out of reach later - the platform spans the stance's block column
# because a player at z=-3.5 occupies block z=-4. stand_at raw-tps, checks,
# retries once.
ctl command "fill $((CLUSTER_X - 1)) 99 $((CLUSTER_Z + 2)) $((CLUSTER_X + 1)) 99 $((CLUSTER_Z + 4)) minecraft:stone" >/dev/null
stand_at "$CLUSTER_X.5" 100 "$((CLUSTER_Z + 3)).5"
CLUSTER_READ=$(ctl block "$CLUSTER_X" 100 "$CLUSTER_Z")
CLUSTER_AT=$(jq -r '.name // .block // empty' <<<"$CLUSTER_READ")
CLUSTER_STATE=$(jq -r '.state // empty' <<<"$CLUSTER_READ")
echo "  block($CLUSTER_X,100,$CLUSTER_Z) = $CLUSTER_AT ($CLUSTER_STATE)"
[ "$CLUSTER_AT" = "$CLUSTER_ID" ] || fail "the $CLUSTER_COLOUR crystal cluster did not place: $CLUSTER_READ"
case "$CLUSTER_STATE" in
    *"facing=up"*) ;;
    *) fail "the placed $CLUSTER_COLOUR cluster does not read facing=up: $CLUSTER_STATE" ;;
esac
ctl screenshot "$SHOT_DIR/$CLUSTER_COLOUR-crystal-cluster.png" >/dev/null 2>&1 || true
echo "  screenshot: $CLUSTER_COLOUR-crystal-cluster.png (read-open by the agent, never committed)"
echo "  at $(ctl state | jq -c '.player.position')"
stand_at "$CLUSTER_X.5" 100 "$((CLUSTER_Z + 3)).5" >/dev/null
CLUSTER_BREAK=$(ctl break "$CLUSTER_X" 100 "$CLUSTER_Z") || fail "the $CLUSTER_COLOUR crystal cluster did not break: $CLUSTER_BREAK"
echo "  break ($CLUSTER_COLOUR cluster): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$CLUSTER_BREAK")"
CLUSTER_SHARDS=$(jq -r --arg id "$CLUSTER_SHARD_ID" '.drops[$id] // 0' <<<"$CLUSTER_BREAK")
if [ "$CLUSTER_INVERT" = "$CLUSTER_COLOUR" ]; then
    [ "$CLUSTER_SHARDS" = 0 ] \
        || fail "SELFTEST $SELFTEST: the break dropped $CLUSTER_SHARDS $CLUSTER_COLOUR Crystal Shard(s) (the real assertion); the flipped assertion 'it drops none' fails, so the real one can fail (selftest: must fail)"
    fail "SELFTEST $SELFTEST: the flipped assertion passed (no shard dropped), so it proves nothing (selftest: must fail)"
fi
{ [ "$CLUSTER_SHARDS" -ge 2 ] && [ "$CLUSTER_SHARDS" -le 8 ]; } \
    || fail "the $CLUSTER_COLOUR cluster dropped $CLUSTER_SHARDS shard(s), not its loot table's 2-8: $CLUSTER_BREAK"
jq -e --arg id "$CLUSTER_ID" '(.drops[$id] // 0) == 0' <<<"$CLUSTER_BREAK" >/dev/null \
    || fail "the non-silk break dropped the $CLUSTER_COLOUR cluster block itself: $CLUSTER_BREAK"
ctl wait 20
CLUSTER_GONE=$(ctl block "$CLUSTER_X" 100 "$CLUSTER_Z" | jq -r '.name // .block // empty')
[ "$CLUSTER_GONE" = "minecraft:air" ] || fail "the $CLUSTER_COLOUR cluster was not broken ($CLUSTER_GONE)"
CLUSTER_CONTROL=$(ctl block "$CLUSTER_X" 101 "$CLUSTER_Z" | jq -r '.name // .block // empty')
[ "$CLUSTER_CONTROL" = "minecraft:air" ] || fail "the control cell above the $CLUSTER_COLOUR cluster is not air ($CLUSTER_CONTROL)"
echo "  the shard drop is the table's; the control cell above stays air"
# Silk touch: the table's first alternative takes the block and no shard. The
# cluster is re-placed at the SAME cell the plain break proved (a teleport to a
# second cell measured out of reach in run 50476293862), so the stance is the
# one already validated.
ctl command "setblock $CLUSTER_X 100 $CLUSTER_Z $CLUSTER_ID" >/dev/null
ctl command "clear @s" >/dev/null
ctl command 'give @s minecraft:iron_pickaxe[minecraft:enchantments={"minecraft:silk_touch":1}]' >/dev/null
ctl wait 4
# The give lands on the next tick; wait for the pickaxe to be selectable instead of
# assuming one wait is enough (a hosted run died here with no FAIL line).
for _ in $(seq 1 5); do
    if ctl select minecraft:iron_pickaxe >/dev/null 2>&1; then break; fi
    ctl wait 6
done
ctl select minecraft:iron_pickaxe >/dev/null
ctl wait 8
SILK_HELD=$(ctl inventory)
echo "  held: $(jq -c '.held' <<<"$SILK_HELD")"
grep -q "silk_touch" <<<"$SILK_HELD" || fail "the pickaxe given for the silk-touch leg has no enchantment: $SILK_HELD"
echo "  at $(ctl state | jq -c '.player.position')"
stand_at "$CLUSTER_X.5" 100 "$((CLUSTER_Z + 3)).5" >/dev/null
CLUSTER_SILK=$(ctl break "$CLUSTER_X" 100 "$CLUSTER_Z") || fail "the silk-touch $CLUSTER_COLOUR cluster did not break: $CLUSTER_SILK"
echo "  break ($CLUSTER_COLOUR cluster, silk touch): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$CLUSTER_SILK")"
jq -e --arg id "$CLUSTER_ID" \
    '((.drops[$id] // 0) + (.picked_up[$id] // 0)) >= 1' <<<"$CLUSTER_SILK" >/dev/null \
    || fail "silk touch did not drop the $CLUSTER_COLOUR cluster block: $CLUSTER_SILK"
jq -e --arg id "$CLUSTER_SHARD_ID" '(.drops[$id] // 0) == 0' <<<"$CLUSTER_SILK" >/dev/null \
    || fail "silk touch dropped $CLUSTER_COLOUR shards as well: $CLUSTER_SILK"
echo "  silk touch took the $CLUSTER_COLOUR cluster and no shard (the table's other alternative)"
done
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4

echo "== the ore's generation: the configured feature registers and places ore (0.2.42) =="
# Gate at 7ec3f5b (evidence/actuallyadditions-blackquartzore/gate.log): the loader admits
# only 26.3's canonical folder `worldgen/feature/` into `worldgen/features.json` and the
# `minecraft:worldgen/feature` command registry (`worldgen_entry` returns None for
# `configured_feature`); this package shipped the 1.21.1 folder name, so its configured
# feature never merged (the slice-4 gap, measured at 0a875da). Rig: /place feature into
# natural stone underground (the ore feature declines an origin above every column's
# ocean-floor height), find-block the generated ore, mine that exact cell.
GEN_Z=-170
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl tp 8.5 41 "$GEN_Z.5" >/dev/null
ctl wait 20
FEATURE_REPLY=$(ctl command "place feature actuallyadditions:ore_black_quartz 8 40 $GEN_Z" 2>&1)
echo "  place feature: $FEATURE_REPLY"
case "$FEATURE_REPLY" in
    *"Can't find element"*) fail "the configured feature did not register in minecraft:worldgen/feature: $FEATURE_REPLY" ;;
esac
GEN_FOUND=$(ctl find-block actuallyadditions:black_quartz_ore 16)
echo "  find-block generated ore: $(jq -c '{block, count, nearest: (.nearest[0] // null)}' <<<"$GEN_FOUND")"
GEN_COUNT=$(jq -r '.count' <<<"$GEN_FOUND")
if [ "$SELFTEST" = oregen ]; then
    [ "$GEN_COUNT" = 0 ] \
        || fail "SELFTEST oregen: the feature generated $GEN_COUNT ore block(s) (the real assertion); the flipped assertion 'it generates none' fails, so the real one can fail"
    fail "SELFTEST oregen: the flipped assertion passed (no ore generated), so it proves nothing"
fi
[ "$GEN_COUNT" -ge 1 ] || fail "place feature generated no black quartz ore near 8,40,$GEN_Z: $GEN_FOUND"
GEN_POS=$(jq -r '.nearest[0].pos | @tsv' <<<"$GEN_FOUND")
GEN_OX=$(cut -f1 <<<"$GEN_POS"); GEN_OY=$(cut -f2 <<<"$GEN_POS"); GEN_OZ=$(cut -f3 <<<"$GEN_POS")
echo "  generated ore at $GEN_OX,$GEN_OY,$GEN_OZ (count $GEN_COUNT in radius 16)"
# Carve the stance pocket along +x or -x toward the feature origin (at 26.4.1 the
# nearest generated ore can be on either side of the origin, not always +z), with a
# stone floor under the stance. The target cell itself is never carved.
if [ "$GEN_OX" -lt 8 ]; then GEN_DX=1; else GEN_DX=-1; fi
for GEN_STEP in 1 2 3 4; do
    GEN_CX=$((GEN_OX + GEN_DX * GEN_STEP))
    ctl command "fill $GEN_CX $((GEN_OY - 1)) $((GEN_OZ - 1)) $GEN_CX $((GEN_OY - 1)) $((GEN_OZ + 1)) minecraft:stone" >/dev/null
    ctl command "fill $GEN_CX $GEN_OY $((GEN_OZ - 1)) $GEN_CX $((GEN_OY + 2)) $((GEN_OZ + 1)) minecraft:air" >/dev/null
done
ctl wait 6
GEN_AT=$(ctl block "$GEN_OX" "$GEN_OY" "$GEN_OZ" | jq -r '.name // .block // empty')
echo "  block($GEN_OX,$GEN_OY,$GEN_OZ) = $GEN_AT"
[ "$GEN_AT" = "actuallyadditions:black_quartz_ore" ] || fail "the generated ore cell did not read back: $GEN_AT"
ctl command "gamemode survival @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
echo "  stance reply: $(ctl tp "$((GEN_OX + GEN_DX * 4)).5" "$GEN_OY" "$GEN_OZ.5")"
ctl wait 6
echo "  at $(ctl state | jq -c '.player.position')"
GEN_BREAK=$(ctl break "$GEN_OX" "$GEN_OY" "$GEN_OZ") || fail "the generated ore did not break: $GEN_BREAK"
echo "  break (generated ore): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$GEN_BREAK")"
jq -e '(.drops["actuallyadditions:black_quartz"] // 0) == 1' <<<"$GEN_BREAK" >/dev/null \
    || fail "the generated ore did not drop exactly one Black Quartz: $GEN_BREAK"
echo "  the generated ore dropped Black Quartz x1 (asserted from the break's own drop record)"
ctl wait 15
GEN_GONE=$(ctl block "$GEN_OX" "$GEN_OY" "$GEN_OZ" | jq -r '.name // .block // empty')
[ "$GEN_GONE" = "minecraft:air" ] || fail "the generated ore was not broken ($GEN_GONE)"
# Restore the arena stance: the placed-ore leg's setblock needs its chunk loaded.
ctl command "gamemode creative @s" >/dev/null
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 20

echo "== canola generation, loot and planting (0.2.43) =="
# The jar's 1.21.1 `random_patch` configured feature ships in 26.3's
# `simple_random_selector` shape (the pin's feature decoder has no
# `random_patch` arm); the placed feature and the `vegetal_decoration`
# biome modifier ride the ore's proven merge. Rig: a farmland strip in the
# arena air volume, /place feature over it, find-block the generated crop,
# then a deterministic mature crop setblock broken for its loot table, and
# the seeds item planting on farmland.
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "fill 13 99 -15 27 99 -1 minecraft:farmland" >/dev/null
ctl command "setblock 12 99 -8 minecraft:water" >/dev/null
ctl tp 20.5 100 -8.5 >/dev/null
ctl wait 20
place_crop_feature actuallyadditions:canola_patch 101 actuallyadditions:canola || true
CROP_FOUND=$FOUND_LINE
CROP_COUNT=$(jq -r '.count' <<<"$CROP_FOUND")
if [ "$SELFTEST" = cropgen ]; then
    [ "$CROP_COUNT" = 0 ] \
        || fail "SELFTEST cropgen: the feature generated $CROP_COUNT canola block(s) (the real assertion); the flipped assertion 'it generates none' fails, so the real one can fail"
    fail "SELFTEST cropgen: the flipped assertion passed (no canola generated), so it proves nothing"
fi
[ "$CROP_COUNT" -ge 1 ] || fail "place feature generated no canola near 20,101,-8: $CROP_FOUND"
# Deterministic mature crop on the farmland strip, broken for its loot table:
# age 7 drops canola x2-5 (first alternatives entry) plus canola_seeds x1-2.
# The deterministic cell sits within the water's 4-block hydration reach:
# dry farmland reverts to dirt on a random tick and pops the crop
# (measured run 49700141868: generation passed, the x=20 setblock read air).
CROP_REPLY2=$(ctl command "setblock 14 100 -8 actuallyadditions:canola[age=7]" 2>&1)
echo "  setblock mature canola: $CROP_REPLY2"
ctl wait 6
CROP_AT=$(ctl block 14 100 -8 | jq -r '.name // .block // empty')
echo "  block(14,100,-8) = $CROP_AT"
[ "$CROP_AT" = "actuallyadditions:canola" ] || fail "the mature canola crop did not place: $CROP_AT"
# A feature-planted crop in the line of sight would block the break aim (run
# 53226206506 hit exactly that in the flax leg): clear the two cells between.
ctl command "fill 14 100 -7 14 100 -6 minecraft:air" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
ctl tp 14.5 100 -4.5 >/dev/null
ctl wait 6
CROP_BREAK=$(ctl break 14 100 -8) || fail "the mature canola did not break: $CROP_BREAK"
echo "  break (mature canola): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$CROP_BREAK")"
jq -e '(.drops["actuallyadditions:canola"] // 0) >= 2' <<<"$CROP_BREAK" >/dev/null \
    || fail "mature canola did not drop at least 2 canola from its carried loot table: $CROP_BREAK"
jq -e '(.drops["actuallyadditions:canola_seeds"] // 0) >= 1' <<<"$CROP_BREAK" >/dev/null \
    || fail "mature canola dropped no canola_seeds (second loot pool): $CROP_BREAK"
echo "  mature canola dropped canola x>=2 and canola_seeds x>=1 (asserted from the break's own drop record)"
ctl wait 15
# The seeds item plants the crop on farmland (wheat_seeds template bound to
# the canola block). The water cell hydrates the farmland so it cannot revert.
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "setblock 16 100 -8 minecraft:air" >/dev/null
ctl wait 4
ctl give actuallyadditions:canola_seeds 2 >/dev/null || fail "cannot give canola seeds"
ctl wait 4
ctl select actuallyadditions:canola_seeds >/dev/null || fail "cannot select canola seeds"
ctl wait 2
# The raw command is the measured-reliable route (slice 60: a `ctl tp` left the
# player where it was while the raw `tp @s` shows in the next frame); stand_at
# wraps it with a parsed-position assertion and one retry, because under load the
# tp once landed late and the next look-at-block failed with no FAIL line
# (0.2.67's hosted run 50627264105, the coffee leg).
ctl command "fill 16 100 -7 16 100 -6 minecraft:air" >/dev/null
stand_at 16.5 100 -5.5
ctl look-at-block 16 99 -8 up >/dev/null || fail "cannot look at the canola farmland"
echo "  at $(ctl state | jq -c '.player.position') before planting canola"
CANOLA_INTERACT=$(ctl interact 16 99 -8 2>&1) || fail "planting canola seeds failed: $CANOLA_INTERACT"
ctl wait 6
PLANTED=$(ctl block 16 100 -8 | jq -r '.name // .block // empty')
echo "  planted canola readout: $PLANTED ($(ctl block 16 100 -8 | jq -c '{state, name, block}'))"
[ "$PLANTED" = "actuallyadditions:canola" ] || fail "canola_seeds planted '$PLANTED', not actuallyadditions:canola"
echo "  canola_seeds planted canola on farmland"
# Restore the arena floor the strip replaced: later legs (the comparator
# rig at z=-5) place wires on this row, and a wire on farmland does not
# survive the long charge waits (measured run 49705421796: the stone
# control wire read air). Ctrl: the generation/break/plant assertions above
# already passed on farmland; this only hands the arena back.
ctl command "fill 13 99 -15 27 99 -1 minecraft:stone" >/dev/null
ctl command "fill 13 100 -15 27 100 -1 minecraft:air" >/dev/null
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 10

echo "== coffee generation, loot and planting (0.2.44) =="
# Same proven route as canola (0.2.43): transformed configured feature under
# worldgen/feature/, placed feature, re-typed vegetal_decoration modifier.
# The crop's seed is the coffee_beans item itself (upstream AACrops), whose
# declaration is now bound to the crop block. tries is 6 (canola's was 10),
# so the feature is placed at three origins before find-block.
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "fill 13 99 -15 27 99 -1 minecraft:farmland" >/dev/null
ctl command "setblock 12 99 -8 minecraft:water" >/dev/null
ctl tp 20.5 100 -8.5 >/dev/null
ctl wait 20
place_crop_feature actuallyadditions:coffee_patch 101 actuallyadditions:coffee || true
COFFEE_FOUND=$FOUND_LINE
COFFEE_COUNT=$(jq -r '.count' <<<"$COFFEE_FOUND")
if [ "$SELFTEST" = coffee-crop ]; then
    [ "$COFFEE_COUNT" = 0 ] \
        || fail "SELFTEST coffee-crop: the feature generated $COFFEE_COUNT coffee block(s) (the real assertion); the flipped assertion 'it generates none' fails, so the real one can fail"
    fail "SELFTEST coffee-crop: the flipped assertion passed (no coffee generated), so it proves nothing"
fi
[ "$COFFEE_COUNT" -ge 1 ] || fail "place feature generated no coffee near 20,101,-8: $COFFEE_FOUND"
ctl command "setblock 14 100 -8 actuallyadditions:coffee[age=7]" >/dev/null
ctl wait 6
COFFEE_AT=$(ctl block 14 100 -8 | jq -r '.name // .block // empty')
echo "  block(14,100,-8) = $COFFEE_AT"
[ "$COFFEE_AT" = "actuallyadditions:coffee" ] || fail "the mature coffee crop did not place: $COFFEE_AT"
ctl command "fill 14 100 -7 14 100 -6 minecraft:air" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
ctl tp 14.5 100 -4.5 >/dev/null
ctl wait 6
COFFEE_BREAK=$(ctl break 14 100 -8) || fail "the mature coffee did not break: $COFFEE_BREAK"
echo "  break (mature coffee): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$COFFEE_BREAK")"
BEANS=$(jq -r '.drops["actuallyadditions:coffee_beans"] // 0' <<<"$COFFEE_BREAK")
# Jar arithmetic is 3-6 (pool1 2-4 alt 1, pool2 1-2), but the pin measured 7
# (run 49722339055: 4+1+2) — its alternatives/fortune evaluation exceeds the
# jar sum. Assert the falsifiable floor (>=2 beans from mature coffee; a
# young/no-loot break drops at most 1) and record the deviation in notes.
jq -e '(.drops["actuallyadditions:coffee_beans"] // 0) >= 2' <<<"$COFFEE_BREAK" >/dev/null \
    || fail "mature coffee dropped $BEANS coffee_beans, below the jar table's floor (pool1 2-4 alt 1, pool2 1-2): $COFFEE_BREAK"
echo "  mature coffee dropped coffee_beans x$BEANS (jar floor >=2; pin measured up to 7, deviation recorded)"
ctl wait 15
# Beans plant coffee on farmland (the beans declaration is bound to the crop).
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "setblock 16 100 -8 minecraft:air" >/dev/null
ctl wait 4
ctl give actuallyadditions:coffee_beans 2 >/dev/null || fail "cannot give coffee beans"
ctl wait 4
ctl select actuallyadditions:coffee_beans >/dev/null || fail "cannot select coffee beans"
ctl wait 2
ctl command "fill 16 100 -7 16 100 -6 minecraft:air" >/dev/null
stand_at 16.5 100 -5.5
ctl look-at-block 16 99 -8 up >/dev/null || fail "cannot look at the coffee farmland"
echo "  at $(ctl state | jq -c '.player.position') before planting coffee"
COFFEE_INTERACT=$(ctl interact 16 99 -8 2>&1) || fail "planting coffee beans failed: $COFFEE_INTERACT"
ctl wait 6
PLANTED_COFFEE=$(ctl block 16 100 -8 | jq -r '.name // .block // empty')
echo "  planted coffee readout: $PLANTED_COFFEE ($(ctl block 16 100 -8 | jq -c '{state, name, block}'))"
[ "$PLANTED_COFFEE" = "actuallyadditions:coffee" ] || fail "coffee_beans planted '$PLANTED_COFFEE', not actuallyadditions:coffee"
echo "  coffee_beans planted coffee on farmland"
ctl command "fill 13 99 -15 27 99 -1 minecraft:stone" >/dev/null
ctl command "fill 13 100 -15 27 100 -1 minecraft:air" >/dev/null
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 10

echo "== flax generation, loot and planting (0.2.45) =="
# Same proven route as canola/coffee: transformed configured feature under
# worldgen/feature/, placed feature, re-typed vegetal_decoration modifier.
# tries is 8, so the feature is placed at three origins before find-block.
# The mature loot's produce is vanilla string (no flax item upstream):
# pool 1 gives string x2-6 (or flax_seeds x1 on the alternatives fallback),
# pool 2 gives flax_seeds x1-2.
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "fill 13 99 -15 27 99 -1 minecraft:farmland" >/dev/null
ctl command "setblock 12 99 -8 minecraft:water" >/dev/null
ctl tp 20.5 100 -8.5 >/dev/null
ctl wait 20
place_crop_feature actuallyadditions:flax_patch 101 actuallyadditions:flax || true
FLAX_FOUND=$FOUND_LINE
FLAX_COUNT=$(jq -r '.count' <<<"$FLAX_FOUND")
if [ "$SELFTEST" = flaxgen ]; then
    [ "$FLAX_COUNT" = 0 ] \
        || fail "SELFTEST flaxgen: the feature generated $FLAX_COUNT flax block(s) (the real assertion); the flipped assertion 'it generates none' fails, so the real one can fail"
    fail "SELFTEST flaxgen: the flipped assertion passed (no flax generated), so it proves nothing"
fi
[ "$FLAX_COUNT" -ge 1 ] || fail "place feature generated no flax near 20,101,-8: $FLAX_FOUND"
ctl command "setblock 14 100 -8 actuallyadditions:flax[age=7]" >/dev/null
ctl wait 6
FLAX_AT=$(ctl block 14 100 -8 | jq -r '.name // .block // empty')
echo "  block(14,100,-8) = $FLAX_AT"
[ "$FLAX_AT" = "actuallyadditions:flax" ] || fail "the mature flax crop did not place: $FLAX_AT"
ctl command "fill 14 100 -7 14 100 -6 minecraft:air" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
ctl tp 14.5 100 -4.5 >/dev/null
ctl wait 6
FLAX_BREAK=$(ctl break 14 100 -8) || fail "the mature flax did not break: $FLAX_BREAK"
echo "  break (mature flax): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$FLAX_BREAK")"
# Jar table: pool1 string x2-6 (alternatives fallback seeds x1) + pool2 seeds
# x1-2. The pin's alternatives evaluation measured on coffee (run
# 49722339055) can also add the fallback, so assert the falsifiable envelope
# both semantics share: seeds >=1, string <=6, seeds <=3, and produce present.
jq -e '(.drops["actuallyadditions:flax_seeds"] // 0) >= 1 and (.drops["actuallyadditions:flax_seeds"] // 0) <= 3 and (.drops["minecraft:string"] // 0) <= 6 and (((.drops["minecraft:string"] // 0) >= 2) or ((.drops["actuallyadditions:flax_seeds"] // 0) >= 2))' <<<"$FLAX_BREAK" >/dev/null \
    || fail "mature flax drops outside the jar table envelope (string x2-6 + seeds x1-2, or seeds x2-3 on the fallback): $FLAX_BREAK"
echo "  mature flax dropped the jar loot (string/seeds within the table ranges, asserted from the break's own drop record)"
ctl wait 15
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "setblock 16 100 -8 minecraft:air" >/dev/null
ctl wait 4
ctl give actuallyadditions:flax_seeds 2 >/dev/null || fail "cannot give flax seeds"
ctl wait 4
ctl select actuallyadditions:flax_seeds >/dev/null || fail "cannot select flax seeds"
ctl wait 2
# The stance is asserted and retried (stand_at): a raw tp under load once left
# the player where they were and the next look-at-block failed with no FAIL line.
ctl command "fill 16 100 -7 16 100 -6 minecraft:air" >/dev/null
stand_at 16.5 100 -5.5
ctl look-at-block 16 99 -8 up >/dev/null || { ctl wait 6; ctl look-at-block 16 99 -8 up >/dev/null; }
ctl interact 16 99 -8 >/dev/null || fail "planting flax seeds failed"
ctl wait 6
PLANTED_FLAX=$(ctl block 16 100 -8 | jq -r '.name // .block // empty')
echo "  planted flax readout: $PLANTED_FLAX ($(ctl block 16 100 -8 | jq -c '{state, name, block}'))"
[ "$PLANTED_FLAX" = "actuallyadditions:flax" ] || fail "flax_seeds planted '$PLANTED_FLAX', not actuallyadditions:flax"
echo "  flax_seeds planted flax on farmland"
ctl command "fill 13 99 -15 27 99 -1 minecraft:stone" >/dev/null
ctl command "fill 13 100 -15 27 100 -1 minecraft:air" >/dev/null
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 10

echo "== rice generation, loot and planting (0.2.46) =="
# The last crop patch. Its configured feature keeps the jar's
# water-adjacency predicate verbatim (air + any horizontal neighbour one
# below holding water; fluids filtered to minecraft:water — flowing_water
# is not a 26.3 fluid and the pin's fluid-set resolver rejects it whole,
# gate in notes). Rig: farmland plane with a water channel row in it, so
# cells beside the channel satisfy the predicate; y_spread is 0.
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "fill 13 99 -15 27 99 -1 minecraft:farmland" >/dev/null
ctl command "fill 13 99 -8 27 99 -8 minecraft:water" >/dev/null
ctl tp 20.5 100 -8.5 >/dev/null
ctl wait 20
place_crop_feature actuallyadditions:rice_patch 100 actuallyadditions:rice || true
RICE_FOUND=$FOUND_LINE
RICE_COUNT=$(jq -r '.count' <<<"$RICE_FOUND")
if [ "$SELFTEST" = ricegen ]; then
    [ "$RICE_COUNT" = 0 ] \
        || fail "SELFTEST ricegen: the feature generated $RICE_COUNT rice block(s) (the real assertion); the flipped assertion 'it generates none' fails, so the real one can fail"
    fail "SELFTEST ricegen: the flipped assertion passed (no rice generated), so it proves nothing"
fi
[ "$RICE_COUNT" -ge 1 ] || fail "place feature generated no rice near 20,100,-8: $RICE_FOUND"
ctl command "setblock 14 100 -7 actuallyadditions:rice[age=7]" >/dev/null
ctl wait 6
RICE_AT=$(ctl block 14 100 -7 | jq -r '.name // .block // empty')
echo "  block(14,100,-7) = $RICE_AT"
[ "$RICE_AT" = "actuallyadditions:rice" ] || fail "the mature rice crop did not place: $RICE_AT"
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
ctl tp 14.5 100 -3.5 >/dev/null
ctl wait 6
RICE_BREAK=$(ctl break 14 100 -7) || fail "the mature rice did not break: $RICE_BREAK"
echo "  break (mature rice): $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$RICE_BREAK")"
jq -e '(.drops["actuallyadditions:rice_seeds"] // 0) >= 1 and (.drops["actuallyadditions:rice_seeds"] // 0) <= 3 and (.drops["actuallyadditions:rice"] // 0) <= 3 and (((.drops["actuallyadditions:rice"] // 0) >= 1) or ((.drops["actuallyadditions:rice_seeds"] // 0) >= 2))' <<<"$RICE_BREAK" >/dev/null \
    || fail "mature rice drops outside the jar envelope (rice x1-3 + seeds x1-2, or seeds x2-3 on the fallback): $RICE_BREAK"
echo "  mature rice dropped the jar loot (rice/seeds within the table ranges, asserted from the break's own drop record)"
ctl wait 15
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "setblock 16 100 -6 minecraft:air" >/dev/null
ctl wait 4
ctl give actuallyadditions:rice_seeds 2 >/dev/null || fail "cannot give rice seeds"
ctl wait 4
ctl select actuallyadditions:rice_seeds >/dev/null || fail "cannot select rice seeds"
ctl wait 2
stand_at 16.5 100 -3.5
ctl look-at-block 16 99 -6 up >/dev/null || { ctl wait 6; ctl look-at-block 16 99 -6 up >/dev/null; }
ctl interact 16 99 -6 >/dev/null || fail "planting rice seeds failed"
ctl wait 6
PLANTED_RICE=$(ctl block 16 100 -6 | jq -r '.name // .block // empty')
echo "  planted rice readout: $PLANTED_RICE ($(ctl block 16 100 -6 | jq -c '{state, name, block}'))"
[ "$PLANTED_RICE" = "actuallyadditions:rice" ] || fail "rice_seeds planted '$PLANTED_RICE', not actuallyadditions:rice"
echo "  rice_seeds planted rice on farmland"
ctl command "fill 13 99 -15 27 99 -1 minecraft:stone" >/dev/null
ctl command "fill 13 100 -15 27 100 -1 minecraft:air" >/dev/null
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 10

echo "== the placed ore, its loot table and its recipes (0.2.5) =="
# The data path the gap does not block: place the ore (a generated ore is what the worldgen
# assertion would use), mine it in survival from 3.5 blocks and read the break's own drop record.
ORE_X=10; ORE_Z=-4
SILK_X=14; STONE_X=12
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "setblock $ORE_X 100 $ORE_Z actuallyadditions:black_quartz_ore" >/dev/null
ctl wait 6
ORE_AT=$(ctl block "$ORE_X" 100 "$ORE_Z" | jq -r '.name // .block // empty')
echo "  block($ORE_X,100,$ORE_Z) = $ORE_AT"
[ "$ORE_AT" = "actuallyadditions:black_quartz_ore" ] || fail "the Black Quartz Ore block did not place: $ORE_AT"
ctl command "gamemode survival @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
# The block centre is z+0.5; standing at z+4 is exactly 3.5 blocks off (the campaign's stance:
# within reach, outside the ~1-block pickup radius).
ctl tp "$ORE_X.5" 100 "$((ORE_Z + 4))" >/dev/null
ctl wait 6
echo "  at $(ctl state | jq -c '.player.position')"
ORE_BREAK=$(ctl break "$ORE_X" 100 "$ORE_Z") || fail "the Black Quartz Ore did not break: $ORE_BREAK"
echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$ORE_BREAK")"
jq -e '(.drops["actuallyadditions:black_quartz"] // 0) >= 1' <<<"$ORE_BREAK" >/dev/null \
    || fail "the ore did not drop Black Quartz from its carried loot table: $ORE_BREAK"
echo "  the ore dropped Black Quartz (asserted from the break's own drop record)"
if [ "$SELFTEST" = ore ]; then
    jq -e '(.drops["actuallyadditions:black_quartz"] // 0) == 0' <<<"$ORE_BREAK" >/dev/null \
        || fail "SELFTEST ore: the ore dropped Black Quartz (the real assertion); the flipped assertion 'it drops nothing' fails, so the real one can fail"
    fail "SELFTEST ore: the flipped assertion passed (the ore dropped nothing), so it proves nothing"
fi
ctl wait 15
ORE_GONE=$(ctl block "$ORE_X" 100 "$ORE_Z" | jq -r '.name // .block // empty')
[ "$ORE_GONE" = "minecraft:air" ] || fail "the ore was not broken ($ORE_GONE)"

# Differential: plain stone, mined the same way from the same stance, drops vanilla cobblestone —
# so the drop above is the ore's own table, not the harness.
ctl command "setblock $STONE_X 100 $ORE_Z minecraft:stone" >/dev/null
ctl wait 6
ctl tp "$STONE_X.5" 100 "$((ORE_Z + 4))" >/dev/null
ctl wait 6
STONE_BREAK=$(ctl break "$STONE_X" 100 "$ORE_Z") || fail "the differential stone did not break: $STONE_BREAK"
echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$STONE_BREAK")"
jq -e '(.drops["minecraft:cobblestone"] // 0) >= 1' <<<"$STONE_BREAK" >/dev/null \
    || fail "the same break on stone did not drop cobblestone: $STONE_BREAK"
echo "  stone at the same depth dropped cobblestone (the same break path, a vanilla table)"

# Silk touch: the jar's table has two alternatives, and the first is the ore itself, so an
# enchanted pickaxe must drop the ore block and no gem. The enchantment is given *with* the tool
# (`give …[minecraft:enchantments=…]`), not added by `ctl enchant`: measured on this pin, `ctl
# enchant` shows the component in `ctl inventory` but the break's own tool snapshot has lost it,
# and the same break through a fresh `give` keeps it (the drop below is the proof).
ctl command "kill @e[type=item]" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "setblock $SILK_X 100 $ORE_Z actuallyadditions:black_quartz_ore" >/dev/null
ctl wait 6
ctl command 'give @s minecraft:iron_pickaxe[minecraft:enchantments={"minecraft:silk_touch":1}]' >/dev/null
# `ctl give`/`give` lands on the next tick: `select` reads the inventory immediately and answers
# "no minecraft:iron_pickaxe" without the wait (measured 2026-11-23).
ctl wait 4
ctl select minecraft:iron_pickaxe >/dev/null
ctl tp "$SILK_X.5" 100 "$((ORE_Z + 4))" >/dev/null
ctl wait 8
SILK_HELD=$(ctl inventory)
echo "  held: $(jq -c '.held' <<<"$SILK_HELD")"
grep -q "silk_touch" <<<"$SILK_HELD" || fail "the pickaxe given for the silk-touch leg has no enchantment: $SILK_HELD"
SILK_BREAK=$(ctl break "$SILK_X" 100 "$ORE_Z") || fail "the silk-touch ore did not break: $SILK_BREAK"
echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$SILK_BREAK")"
jq -e '(.drops["actuallyadditions:black_quartz_ore"] // 0) >= 1' <<<"$SILK_BREAK" >/dev/null \
    || fail "silk touch did not drop the ore block: $SILK_BREAK"
jq -e '(.drops["actuallyadditions:black_quartz"] // 0) == 0' <<<"$SILK_BREAK" >/dev/null \
    || fail "silk touch dropped the gem as well: $SILK_BREAK"
echo "  silk touch dropped the ore block and no gem (the table's other alternative)"

echo "== the ore smelts and blasts into Black Quartz (the carried recipes) =="
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl tp 17.5 100 -3.5 >/dev/null
ctl wait 20
SMELT_X=16; BLAST_X=18; FURN_Z=-6
ctl command "setblock $SMELT_X 100 $FURN_Z minecraft:furnace" >/dev/null
ctl command "setblock $BLAST_X 100 $FURN_Z minecraft:blast_furnace" >/dev/null
ctl wait 6
ctl container $SMELT_X 100 $FURN_Z actuallyadditions:black_quartz_ore 1 >/dev/null
ctl container $SMELT_X 100 $FURN_Z minecraft:coal 1 >/dev/null
ctl container $BLAST_X 100 $FURN_Z actuallyadditions:black_quartz_ore 1 >/dev/null
ctl container $BLAST_X 100 $FURN_Z minecraft:coal 1 >/dev/null
echo "  furnace before: $(ctl container $SMELT_X 100 $FURN_Z | jq -c '.slots')"
echo "  blast furnace before: $(ctl container $BLAST_X 100 $FURN_Z | jq -c '.slots')"
ctl wait 240
SMELTED=$(ctl container $SMELT_X 100 $FURN_Z)
BLASTED=$(ctl container $BLAST_X 100 $FURN_Z)
echo "  furnace after 240 ticks: $(jq -c '.slots' <<<"$SMELTED")"
echo "  blast furnace after 240 ticks: $(jq -c '.slots' <<<"$BLASTED")"
jq -e '.slots[0] == null and .slots[2].item == "actuallyadditions:black_quartz" and .slots[2].count >= 1' \
    <<<"$SMELTED" >/dev/null || fail "the ore did not smelt into Black Quartz: $SMELTED"
jq -e '.slots[0] == null and .slots[2].item == "actuallyadditions:black_quartz" and .slots[2].count >= 1' \
    <<<"$BLASTED" >/dev/null || fail "the ore did not blast into Black Quartz: $BLASTED"
echo "  both cooking recipes produced one Black Quartz from one ore (the ore slot emptied)"

echo "== the crusher's black_quartz_ore recipe yields 2 Black Quartz =="
# The carried `crushing/black_quartz_ore.json` could not run before this slice: its input did
# not exist. A fresh crusher beside the generator takes its FE, and one ore becomes two gems.
ctl command "setblock 0 100 -1 actuallyadditions:crusher" >/dev/null
ctl wait 6
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 6
ctl command "item replace entity @s hotbar.0 with minecraft:coal 1" >/dev/null
ctl wait 3
feed 0 100 0 minecraft:coal
# The generator's own buffer reads 0 while it burns: it gives its 20 FE a tick away to both
# adjacent crushers, so the charge to wait for is the new crusher's, not the generator's.
CHARGE_LINE=""
for _ in $(seq 1 30); do
    CHARGE_LINE=$(info 0 100 -1)
    [ "$(energy_of "$CHARGE_LINE")" -ge 4000 ] && break
    ctl wait 20
done
echo "  fresh crusher: $CHARGE_LINE"
[ "$(energy_of "$CHARGE_LINE")" -ge 4000 ] || fail "the generator did not charge the fresh crusher: $CHARGE_LINE"
feed 0 100 -1 actuallyadditions:black_quartz_ore
has 0 100 -1 actuallyadditions:black_quartz_ore 1
CRUSH_LINE=""
for _ in $(seq 1 20); do
    CRUSH_LINE=$(info 0 100 -1)
    [ "$(field_of "$CRUSH_LINE" out0)" = "actuallyadditions:black_quartz x2" ] && break
    ctl wait 20
done
echo "  crusher: $CRUSH_LINE"
[ "$(field_of "$CRUSH_LINE" out0)" = "actuallyadditions:black_quartz x2" ] \
    || fail "one ore did not crush into 2 Black Quartz: $CRUSH_LINE"
no_item 0 100 -1 actuallyadditions:black_quartz_ore
echo "  one crushed ore became 2 Black Quartz and the input was consumed"
ctl command "clear @s" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl wait 4

echo "== the rice products: smelting and crushing (0.2.47) =="
# The two rice recipes the crafting table cannot run: rice_dough_smelting (200 ticks, 0.35 xp,
# result minecraft:bread) and crushing/rice (carried since 0.2.21, one rice -> 2 sugar). The
# table legs (3 rice -> 2 dough, the two slimeball crosses) are in tools/craft_check.py above.
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl wait 4
# Fresh cells: `setblock` over a cell that already holds the same machine keeps its block
# entity (measured in the first hosted run: the furnace read a pre-existing bread and the
# crusher still held Black Quartz in out0, so neither leg could pass honestly). Clear to air,
# then place, then assert the machine starts empty.
RF_X=20; RF_Z=-2
ctl command "setblock $RF_X 100 $RF_Z minecraft:air" >/dev/null
ctl wait 4
ctl command "setblock $RF_X 100 $RF_Z minecraft:furnace" >/dev/null
ctl wait 6
FRESH_FURNACE=$(ctl container $RF_X 100 $RF_Z)
echo "  fresh furnace: $(jq -c '.slots' <<<"$FRESH_FURNACE")"
jq -e '.slots == [null,null,null]' <<<"$FRESH_FURNACE" >/dev/null \
    || fail "the furnace cell was not fresh: $FRESH_FURNACE"
ctl give actuallyadditions:rice_dough 2 >/dev/null
ctl wait 4
ctl container $RF_X 100 $RF_Z actuallyadditions:rice_dough 1 >/dev/null
ctl container $RF_X 100 $RF_Z minecraft:coal 1 >/dev/null
# No intermediate "fed" assertion: the engine's furnace consumes the input fast enough that
# by the next read the dough may already be bread (measured: the fed read of the first GH run
# showed the bread and an empty input). The fresh read above is what makes the end read
# non-vacuous - any bread after it came from the dough inserted here.
ctl wait 240
DOUGH_SMELTED=$(ctl container $RF_X 100 $RF_Z)
echo "  furnace after 240 ticks: $(jq -c '.slots' <<<"$DOUGH_SMELTED")"
jq -e '.slots[0] == null and .slots[2].item == "minecraft:bread" and .slots[2].count == 1' \
    <<<"$DOUGH_SMELTED" >/dev/null || fail "the rice dough did not smelt into exactly one bread: $DOUGH_SMELTED"
echo "  rice dough smelted into bread (the dough slot emptied)"
ctl command "setblock $RF_X 100 $RF_Z minecraft:air" >/dev/null

# The crushing leg, the recipe never exercised: one rice through the Crusher into two sugar.
# The Crusher goes east of the generator, in a cell cleared to air first.
ctl command "setblock 1 100 0 minecraft:air" >/dev/null
ctl wait 4
ctl command "setblock 1 100 0 actuallyadditions:crusher" >/dev/null
ctl wait 6
ctl tp 1.5 100 3.5 >/dev/null
ctl wait 6
ctl command "item replace entity @s hotbar.0 with minecraft:coal 1" >/dev/null
ctl wait 3
feed 0 100 0 minecraft:coal
CRUSHER_CHARGE=""
for _ in $(seq 1 30); do
    CRUSHER_CHARGE=$(info 1 100 0)
    [ "$(energy_of "$CRUSHER_CHARGE")" -ge 4000 ] && break
    ctl wait 20
done
echo "  fresh crusher: $CRUSHER_CHARGE"
[ "$(energy_of "$CRUSHER_CHARGE")" -ge 4000 ] || fail "the generator did not charge the fresh crusher: $CRUSHER_CHARGE"
feed 1 100 0 actuallyadditions:rice
RICE_CRUSH=""
for _ in $(seq 1 20); do
    RICE_CRUSH=$(info 1 100 0)
    [ "$(field_of "$RICE_CRUSH" out0)" = "minecraft:sugar x2" ] && break
    ctl wait 20
done
echo "  crusher: $RICE_CRUSH"
if [ "$SELFTEST" = riceprod ]; then
    [ "$(field_of "$RICE_CRUSH" out0)" != "minecraft:sugar x2" ] \
        || fail "SELFTEST riceprod: the crusher made 2 sugar from rice (the real assertion); the flipped assertion 'it makes none' fails, so the real one can fail"
    fail "SELFTEST riceprod: the flipped assertion passed (no sugar), so it proves nothing"
fi
[ "$(field_of "$RICE_CRUSH" out0)" = "minecraft:sugar x2" ] \
    || fail "one rice did not crush into 2 sugar: $RICE_CRUSH"
no_item 1 100 0 actuallyadditions:rice
echo "  one rice became 2 sugar and the input was consumed"
UNKNOWN_RICE=$(ctl give actuallyadditions:does_not_exist 1 2>&1 || true)
echo "  give an unknown rice-family id: $UNKNOWN_RICE"
case "$UNKNOWN_RICE" in
    *"unknown item"*) ;;
    *) fail "an id the package does not declare was accepted: $UNKNOWN_RICE" ;;
esac
ctl command "clear @s" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl wait 4
# Visual evidence inside the same default leg (owner ruling 2026-12-15): the two items this
# slice adds, held in the hand, so their carried models/textures are rendered and the PNGs
# can be read-open by the agent. The workflow exports e2e-shots-<runid>; the PNGs are deleted
# locally after the verdict is recorded as text.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl give actuallyadditions:rice_dough 1 >/dev/null
ctl give actuallyadditions:rice_slimeball 1 >/dev/null
ctl wait 6
ctl select actuallyadditions:rice_dough >/dev/null
ctl wait 3
ctl screenshot "$SHOT_DIR/rice-dough.png" >/dev/null 2>&1 || true
ctl select actuallyadditions:rice_slimeball >/dev/null
ctl wait 3
ctl screenshot "$SHOT_DIR/rice-slimeball.png" >/dev/null 2>&1 || true
echo "  screenshots: rice-dough.png, rice-slimeball.png (read-open by the agent, never committed)"
ctl command "clear @s" >/dev/null

echo "== the crushing sweep: every carried recipe through the Crusher (0.2.49) =="
# The Crusher's code path is generic and three machine legs proved it; this sweep proves
# the *carried table*. tools/crush-sweep.tsv lists all 49 jar recipes (written from the
# jar's own files, cross-checked against the tree by tools/check_crush.py) and every row
# marked `sweep` runs here. Per row: a fresh Crusher (cleared to air first - setblock over
# a cell holding the same machine keeps its block entity), charged to 5,000 FE through
# the harness charger, fed its own input by the player's right click; then the parsed
# info line must name exactly the declared output in out0, the input must be gone, and
# the 4,000 FE the 100-tick operation costs must be spent. A chance-bearing second output
# is *bounded*, never required: empty or the declared item with at most its declared
# count (the roll is random, so demanding it would flake). The wrong-input control proves
# the buffer is not spent without work, and SELFTEST=crush flips the first row.
SWEEP_X=30; SWEEP_Z=-2
# Its own floor and clear volume, away from every other machine: the FE assertions below
# read this Crusher's buffer exactly, so no neighbour may charge it.
ctl command "fill 28 99 -6 34 99 0 minecraft:stone" >/dev/null
ctl command "fill 28 100 -6 34 104 0 minecraft:air" >/dev/null
ctl wait 4
SWEEP_ROWS=0
SWEEP_FIRST=1
mapfile -t SWEEP_LINES < "$PORT/tools/crush-sweep.tsv"
for ENTRY in "${SWEEP_LINES[@]}"; do
    IFS=$'\t' read -r RECIPE S_INPUT S_OUT0 S_BONUS S_COVERED <<< "$ENTRY"
    case "$RECIPE" in ''|'#'*) continue ;; esac
    [ "$S_COVERED" = sweep ] || continue
    SWEEP_ROWS=$((SWEEP_ROWS + 1))
    ctl command "setblock $SWEEP_X 100 $SWEEP_Z minecraft:air" >/dev/null
    ctl wait 2
    ctl command "setblock $SWEEP_X 100 $SWEEP_Z actuallyadditions:crusher" >/dev/null
    ctl wait 4
    CHARGED=$(charge $SWEEP_X 100 $SWEEP_Z 5000)
    case "$CHARGED" in
        *"at $SWEEP_X,100,$SWEEP_Z:"*"-> 5000 CF"*) ;;
        *) fail "[$SWEEP_ROWS] $RECIPE: the crusher did not charge to 5,000 FE: $CHARGED" ;;
    esac
    feed $SWEEP_X 100 $SWEEP_Z "$S_INPUT"
    ctl wait 105
    LINE=$(info $SWEEP_X 100 $SWEEP_Z)
    if [ "$(field_of "$LINE" out0)" != "$S_OUT0" ]; then
        ctl wait 25
        LINE=$(info $SWEEP_X 100 $SWEEP_Z)
    fi
    GOT0=$(field_of "$LINE" out0)
    GOT1=$(field_of "$LINE" out1)
    GOT_IN=$(field_of "$LINE" input)
    GOT_FE=$(energy_of "$LINE")
    if [ "$SELFTEST" = crush ] && [ "$SWEEP_FIRST" = 1 ]; then
        [ "$GOT0" != "$S_OUT0" ] \
            || fail "SELFTEST crush: the crusher made $S_OUT0 from $S_INPUT (the real assertion); the flipped assertion 'it makes none' fails, so the real one can fail"
        fail "SELFTEST crush: the flipped assertion passed ($S_INPUT made nothing), so it proves nothing"
    fi
    SWEEP_FIRST=0
    [ "$GOT0" = "$S_OUT0" ] || fail "[$SWEEP_ROWS] $RECIPE: $S_INPUT crushed into '$GOT0', want '$S_OUT0': $LINE"
    [ "$GOT_IN" = empty ] || fail "[$SWEEP_ROWS] $RECIPE: the input was not consumed: $LINE"
    if [ "$S_BONUS" = "-" ]; then
        [ "$GOT1" = empty ] || fail "[$SWEEP_ROWS] $RECIPE: out1 holds '$GOT1' but the recipe declares no chance result: $LINE"
        BONUS_VERDICT="none declared"
    else
        BONUS_ID=${S_BONUS%% x*}
        BONUS_MAX=${S_BONUS#* x}; BONUS_MAX=${BONUS_MAX%@*}
        case "$GOT1" in
            empty) BONUS_VERDICT="not rolled" ;;
            "$BONUS_ID x"*)
                [ "${GOT1##* x}" -le "$BONUS_MAX" ] \
                    || fail "[$SWEEP_ROWS] $RECIPE: out1 holds '$GOT1', over the declared $BONUS_ID x$BONUS_MAX: $LINE"
                BONUS_VERDICT="$GOT1 (rolled)" ;;
            *) fail "[$SWEEP_ROWS] $RECIPE: out1 holds '$GOT1', want empty or $BONUS_ID x<=$BONUS_MAX: $LINE" ;;
        esac
    fi
    [ "$GOT_FE" -le 1000 ] && [ "$GOT_FE" -ge 900 ] \
        || fail "[$SWEEP_ROWS] $RECIPE: after the operation the buffer is $GOT_FE FE, want 1,000 (5,000 charged - 100 x 40): $LINE"
    echo "  [$SWEEP_ROWS] $RECIPE: $S_INPUT -> $GOT0 (bonus: $BONUS_VERDICT), input consumed, FE 5000 -> $GOT_FE"
done
[ "$SWEEP_ROWS" -eq 46 ] || fail "the sweep ran $SWEEP_ROWS row(s), the table has 46 sweep rows"

echo "== control: an item with no crushing recipe makes nothing and spends nothing =="
ctl command "setblock $SWEEP_X 100 $SWEEP_Z minecraft:air" >/dev/null
ctl wait 2
ctl command "setblock $SWEEP_X 100 $SWEEP_Z actuallyadditions:crusher" >/dev/null
ctl wait 4
CHARGED=$(charge $SWEEP_X 100 $SWEEP_Z 5000)
case "$CHARGED" in
    *"-> 5000 CF"*) ;;
    *) fail "the control crusher did not charge: $CHARGED" ;;
esac
feed $SWEEP_X 100 $SWEEP_Z minecraft:stick
ctl wait 40
CONTROL_LINE=$(info $SWEEP_X 100 $SWEEP_Z)
echo "  a charged crusher fed a stick: $CONTROL_LINE"
[ "$(field_of "$CONTROL_LINE" input)" = empty ] || fail "the crusher took a stick as a crushing input: $CONTROL_LINE"
[ "$(field_of "$CONTROL_LINE" out0)" = empty ] || fail "the stick produced an output: $CONTROL_LINE"
[ "$(progress_of "$CONTROL_LINE")" = 0 ] || fail "the stick started an operation: $CONTROL_LINE"
[ "$(energy_of "$CONTROL_LINE")" = 5000 ] || fail "the crusher spent FE on a stick: $CONTROL_LINE"
echo "  the stick was refused, nothing was made and the 5,000 FE stayed"

# Visual evidence inside the same default leg: the Crusher's model and a carried input.
ctl command "clear @s" >/dev/null
ctl give minecraft:wither_rose 1 >/dev/null
ctl wait 4
ctl select minecraft:wither_rose >/dev/null
ctl tp "$(centre $SWEEP_X)" 100 "$(centre $((SWEEP_Z - 2)))" >/dev/null
ctl wait 4
ctl look-at-block "$SWEEP_X" 100 "$SWEEP_Z" up >/dev/null || true
ctl wait 3
ctl screenshot "$SHOT_DIR/crush-sweep.png" >/dev/null 2>&1 || true
echo "  screenshot: crush-sweep.png (read-open by the agent, never committed)"
ctl command "clear @s" >/dev/null
ctl command "setblock $SWEEP_X 100 $SWEEP_Z minecraft:air" >/dev/null

echo "== the Atomic Reconstructor: placement, charge, and the laser conversion (0.2.6) =="
# Every number below is the artefact's, not a guess: 300,000 CF buffer, a 1,000 CF shot gate, the
# converting recipe's own energy on top (40 for redstone dust, 20,000 for sands, 150,000 for a red
# mushroom), a 10-block beam and a 100-tick cycle. A shot that converts nothing still spends the
# 1,000 CF, which is what the stone / distance-11 / 1,039 phases assert.
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl wait 6
# A: `getNearestLookingDirection().getOpposite()` — stand north of the target, look south, and the
# machine faces north (away from the player's look).
PLACE_X=2; PLACE_Z=14
ctl give actuallyadditions:atomic_reconstructor 2 >/dev/null
ctl wait 3
ctl select actuallyadditions:atomic_reconstructor >/dev/null
ctl wait 3
ctl tp "$((PLACE_X)).5" 100 "$((PLACE_Z - 2)).5" >/dev/null
ctl look 0 0 >/dev/null
ctl wait 4
ctl place "$PLACE_X" 100 "$PLACE_Z" >/dev/null || fail "the Atomic Reconstructor could not be placed"
ctl wait 6
PLACED_STATE=$(block_state_of "$PLACE_X" 100 "$PLACE_Z")
echo "  placed at $PLACE_X,100,$PLACE_Z from the north looking south: $PLACED_STATE"
case "$PLACED_STATE" in
    "actuallyadditions:atomic_reconstructor[facing=north]"*) ;;
    *) fail "the placed reconstructor does not face away from the player: $PLACED_STATE" ;;
esac
line=$(info "$PLACE_X" 100 "$PLACE_Z")
echo "  $line"
[ "$(energy_of "$line")" = 0 ] || fail "a fresh reconstructor holds CF: $line"
[ "$(facing_of "$line")" = north ] || fail "the readout does not name the facing: $line"

# B: a generator beside it charges the buffer (the energy push now reaches the reconstructor).
GEN_X=0; GEN_Z=16
ctl command "setblock $GEN_X 100 $GEN_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((GEN_X - 1)) 100 $GEN_Z actuallyadditions:coal_generator" >/dev/null
ctl wait 6
feed $((GEN_X - 1)) 100 "$GEN_Z" minecraft:coal
CHARGE_LINE=""
for _ in $(seq 1 20); do
    CHARGE_LINE=$(info $GEN_X 100 $GEN_Z)
    [ "$(energy_of "$CHARGE_LINE")" -gt 0 ] && break
    ctl wait 10
done
echo "  generator-charged: $CHARGE_LINE"
[ "$(energy_of "$CHARGE_LINE")" -gt 0 ] \
    || fail "the generator beside the reconstructor charged nothing: $CHARGE_LINE"
ctl command "setblock $((GEN_X - 1)) 100 $GEN_Z minecraft:air" >/dev/null
ctl wait 4

# C: one shot at an adjacent redstone wire: 1,000 CF gate + 40 CF conversion = 1,040.
RECON_X=2; RECON_Z=18; DUST_X=$((RECON_X + 1))
ctl command "setblock $RECON_X 100 $RECON_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $DUST_X 100 $RECON_Z minecraft:redstone_wire" >/dev/null
ctl wait 6
expect_block "$DUST_X" 100 "$RECON_Z" minecraft:redstone_wire
CHARGE_REPLY=$(charge "$RECON_X" 100 "$RECON_Z" 1040)
echo "  $CHARGE_REPLY"
line=$(info "$RECON_X" 100 "$RECON_Z")
echo "  charged: $line"
[ "$(energy_of "$line")" = 1040 ] || fail "the buffer did not take 1,040 CF: $line"
case "$(sight_of "$line")" in
    "minecraft:redstone_wire -> actuallyadditions:restonia_crystal @ 40 CF"*) ;;
    *) fail "the readout does not sight the crystal conversion: $line" ;;
esac
ctl tp "$((RECON_X + 7)).5" 100 "$RECON_Z" >/dev/null
ctl wait 120
expect_air "$DUST_X" 100 "$RECON_Z"
CRYSTALS=$(ground actuallyadditions:restonia_crystal)
echo "  restonia crystals on the ground: $CRYSTALS"
if [ "$SELFTEST" = laser ]; then
    # The counterfactual: the flipped assertion says the beam converts nothing. It passes only on
    # a broken machine, so this run must fail.
    [ "$CRYSTALS" = 0 ] || fail "SELFTEST laser: the beam made a crystal (the real assertion); the flipped assertion 'it makes none' fails, so the real one can fail"
    fail "SELFTEST laser: the flipped assertion passed (no crystal), so it proves nothing"
fi
[ "$CRYSTALS" -ge 1 ] || fail "the beam made no restonia crystal ($CRYSTALS); the drop list: $(ctl entities 12 item | jq -c '[.entities[] | .item.item]')"
line=$(info "$RECON_X" 100 "$RECON_Z")
echo "  after the shot: $line"
[ "$(energy_of "$line")" = 0 ] || fail "1,040 CF was not exactly the shot plus one conversion: $line"

# D: the differential — the same shot at stone spends its 1,000 CF and converts nothing.
STONE_X=6; STONE_Z=18
ctl command "setblock $STONE_X 100 $STONE_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((STONE_X + 1)) 100 $STONE_Z minecraft:stone" >/dev/null
ctl wait 6
ctl command "kill @e[type=item]" >/dev/null
charge "$STONE_X" 100 "$STONE_Z" 1040 >/dev/null
line=$(info "$STONE_X" 100 "$STONE_Z")
echo "  stone: $line"
case "$(sight_of "$line")" in
    "minecraft:stone -> nothing"*) ;;
    *) fail "the readout does not see stone as inconvertible: $line" ;;
esac
ctl tp "$((STONE_X + 7)).5" 100 "$STONE_Z" >/dev/null
ctl wait 120
expect_block "$((STONE_X + 1))" 100 "$STONE_Z" minecraft:stone
line=$(info "$STONE_X" 100 "$STONE_Z")
echo "  after the shot: $line"
[ "$(energy_of "$line")" = 40 ] \
    || fail "the shot at stone did not spend exactly its 1,000 CF gate: $line"
[ "$(ground actuallyadditions:restonia_crystal)" = 0 ] || fail "the stone shot dropped a crystal"

# E: 1,039 CF pays the 1,000 CF gate but not the 40 CF conversion.
SHORT_X=10; SHORT_Z=18
ctl command "setblock $SHORT_X 100 $SHORT_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((SHORT_X + 1)) 100 $SHORT_Z minecraft:redstone_wire" >/dev/null
ctl wait 6
charge "$SHORT_X" 100 "$SHORT_Z" 1039 >/dev/null
ctl tp "$((SHORT_X + 5)).5" 100 "$SHORT_Z" >/dev/null
ctl wait 120
expect_block "$((SHORT_X + 1))" 100 "$SHORT_Z" minecraft:redstone_wire
line=$(info "$SHORT_X" 100 "$SHORT_Z")
echo "  1,039 CF after the shot: $line"
[ "$(energy_of "$line")" = 39 ] || fail "1,039 CF did not leave 39 after the gate: $line"

# F: the beam reaches ten blocks and not eleven (an air path in between).
FAR_X=0; FAR_Z=22
ctl command "setblock $FAR_X 100 $FAR_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((FAR_X + 10)) 100 $FAR_Z minecraft:redstone_wire" >/dev/null
ctl wait 6
charge "$FAR_X" 100 "$FAR_Z" 1040 >/dev/null
ctl tp "$((FAR_X + 14)).5" 100 "$FAR_Z" >/dev/null
ctl wait 120
expect_air "$((FAR_X + 10))" 100 "$FAR_Z"
echo "  a block ten away in the beam converted"
TOO_FAR_X=0; TOO_FAR_Z=23
ctl command "setblock $TOO_FAR_X 100 $TOO_FAR_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((TOO_FAR_X + 11)) 100 $TOO_FAR_Z minecraft:redstone_wire" >/dev/null
ctl wait 6
charge "$TOO_FAR_X" 100 "$TOO_FAR_Z" 1040 >/dev/null
ctl tp "$((TOO_FAR_X + 15)).5" 100 "$TOO_FAR_Z" >/dev/null
ctl wait 120
expect_block "$((TOO_FAR_X + 11))" 100 "$TOO_FAR_Z" minecraft:redstone_wire
line=$(info "$TOO_FAR_X" 100 "$TOO_FAR_Z")
echo "  eleven away, after the shot: $line"
[ "$(energy_of "$line")" = 40 ] || fail "the eleven-away shot did not spend its gate: $line"

# G: a shot converts every convertible block of the plane the beam hits, in upstream's order.
PLANE_X=14; PLANE_Z=14; PLANE_AT=$((PLANE_X + 1))
ctl command "setblock $PLANE_X 100 $PLANE_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $PLANE_AT 100 $((PLANE_Z - 1)) minecraft:redstone_wire" >/dev/null
ctl command "setblock $PLANE_AT 100 $((PLANE_Z + 1)) minecraft:redstone_wire" >/dev/null
ctl wait 6
ctl command "kill @e[type=item]" >/dev/null
charge "$PLANE_X" 100 "$PLANE_Z" 1120 >/dev/null
ctl tp "$((PLANE_X + 6)).5" 100 "$PLANE_Z" >/dev/null
ctl wait 120
expect_air "$PLANE_AT" 100 "$((PLANE_Z - 1))"
expect_air "$PLANE_AT" 100 "$((PLANE_Z + 1))"
BOTH=$(ground actuallyadditions:restonia_crystal)
echo "  both plane blocks converted: $BOTH crystal(s)"
[ "$BOTH" -ge 2 ] || fail "1,120 CF did not convert both plane blocks ($BOTH crystals)"
# The same plane with only 1,040 CF: the first block in the order converts and the second stays.
ctl command "kill @e[type=item]" >/dev/null
ctl command "setblock $PLANE_AT 100 $((PLANE_Z - 1)) minecraft:redstone_wire" >/dev/null
ctl command "setblock $PLANE_AT 100 $((PLANE_Z + 1)) minecraft:redstone_wire" >/dev/null
charge "$PLANE_X" 100 "$PLANE_Z" 1040 >/dev/null
ctl wait 120
expect_air "$PLANE_AT" 100 "$((PLANE_Z - 1))"
expect_block "$PLANE_AT" 100 "$((PLANE_Z + 1))" minecraft:redstone_wire

# H: redstone freezes the cycle (upstream's `isRedstonePowered`).
FREEZE_X=18; FREEZE_Z=14
ctl command "setblock $FREEZE_X 100 $FREEZE_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl wait 6
CYCLE_A=$(cycle_of "$(info "$FREEZE_X" 100 "$FREEZE_Z")")
ctl wait 20
CYCLE_B=$(cycle_of "$(info "$FREEZE_X" 100 "$FREEZE_Z")")
echo "  cycle without redstone: $CYCLE_A -> $CYCLE_B"
[ "$CYCLE_A" != "$CYCLE_B" ] || fail "the cycle did not advance without redstone ($CYCLE_A)"
ctl command "setblock $FREEZE_X 100 $((FREEZE_Z - 1)) minecraft:redstone_block" >/dev/null
ctl wait 6
CYCLE_C=$(cycle_of "$(info "$FREEZE_X" 100 "$FREEZE_Z")")
ctl wait 20
CYCLE_D=$(cycle_of "$(info "$FREEZE_X" 100 "$FREEZE_Z")")
echo "  cycle beside a redstone block: $CYCLE_C -> $CYCLE_D"
[ "$CYCLE_C" = "$CYCLE_D" ] || fail "a redstone-powered reconstructor kept cycling ($CYCLE_C -> $CYCLE_D)"
ctl command "setblock $FREEZE_X 100 $((FREEZE_Z - 1)) minecraft:air" >/dev/null
ctl wait 24
CYCLE_E=$(cycle_of "$(info "$FREEZE_X" 100 "$FREEZE_Z")")
echo "  cycle after the redstone was removed: $CYCLE_D -> $CYCLE_E"
[ "$CYCLE_E" != "$CYCLE_D" ] || fail "the cycle did not resume after the redstone was removed"

# I: a broken reconstructor keeps its buffer on its own item.
KEEP_X=22; KEEP_Z=14
ctl command "setblock $KEEP_X 100 $KEEP_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl wait 6
charge "$KEEP_X" 100 "$KEEP_Z" 5000 >/dev/null
KEEP_BEFORE=$(info "$KEEP_X" 100 "$KEEP_Z")
echo "  before the break: $KEEP_BEFORE"
[ "$(energy_of "$KEEP_BEFORE")" -gt 0 ] || fail "the machine to break holds no CF: $KEEP_BEFORE"
ctl command "kill @e[type=item]" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl tp "$KEEP_X.5" 100 "$((KEEP_Z - 3)).5" >/dev/null
ctl wait 6
KEEP_BREAK=$(ctl break "$KEEP_X" 100 "$KEEP_Z") || fail "the reconstructor did not break"
echo "  break: $(jq -c '{drops, picked_up, items_left_on_ground}' <<<"$KEEP_BREAK")"
jq -e '(.drops["actuallyadditions:atomic_reconstructor"] // 0) >= 1' <<<"$KEEP_BREAK" >/dev/null \
    || fail "the reconstructor did not drop itself: $KEEP_BREAK"
KEEP_TAG=""
for _ in $(seq 1 12); do
    KEEP_TAG=$(ctl command "data get entity @e[type=minecraft:item,nbt={Item:{id:\"actuallyadditions:atomic_reconstructor\"}},limit=1,sort=nearest] Item" 2>&1 || true)
    case "$KEEP_TAG" in *"following entity data"*) break ;; esac
    ctl wait 5 >/dev/null
done
echo "  the drop's Item tag: $KEEP_TAG"
grep -qE 'energy: *[1-9]' <<<"$KEEP_TAG" \
    || fail "the broken reconstructor's payload carries no energy: $KEEP_TAG"
PAYLOAD_CF=$(sed -nE 's/.*energy: *([0-9]+).*/\1/p' <<<"$KEEP_TAG")
echo "  payload: $PAYLOAD_CF CF"
[ "$PAYLOAD_CF" -le 5000 ] || fail "the payload's CF is more than the buffer had: $KEEP_TAG"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl tp "$KEEP_X.5" 100 "$(centre "$KEEP_Z")" >/dev/null
ctl wait 40
for _ in 1 2 3; do
    HELD=$(ctl inventory | jq -r '.held.item // empty')
    [ "$HELD" = "actuallyadditions:atomic_reconstructor" ] && break
    DROP=$(ctl entities 12 item | jq -r '[.entities[] | select(.item.item == "actuallyadditions:atomic_reconstructor") | .position] | first // empty | @csv')
    [ -n "$DROP" ] || break
    IFS=, read -r dx dy dz <<<"$DROP"
    ctl tp "$dx" "$dy" "$dz" >/dev/null
    ctl wait 20
done
ctl tp "$((KEEP_X - 3)).5" 100 "$KEEP_Z.5" >/dev/null
ctl wait 4
ctl place "$((KEEP_X - 2))" 100 "$KEEP_Z" --item actuallyadditions:atomic_reconstructor >/dev/null \
    || fail "the reconstructor could not be placed again"
ctl wait 8
KEEP_AFTER=$(info "$((KEEP_X - 2))" 100 "$KEEP_Z")
echo "  placed again: $KEEP_AFTER"
[ "$(energy_of "$KEEP_AFTER")" -gt 0 ] \
    || fail "the reconstructor lost its CF across a break: $KEEP_AFTER"

# J: the two vanilla conversions the jar's `laser/` recipes declare for blocks. Both results are
# `BlockItem`s, so upstream's block branch *places* them (`MethodHandler.invokeConversionLens`):
# the sand becomes soul sand in place, and the mushroom becomes a nether wart crop — which needs
# soul sand under it, so the cell is prepared that way (a crop on stone would pop and drop, which
# is vanilla's outcome but proves less).
SAND_X=2; SAND_Z=10
ctl command "setblock $SAND_X 100 $SAND_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((SAND_X + 1)) 100 $SAND_Z minecraft:sand" >/dev/null
ctl wait 6
ctl command "kill @e[type=item]" >/dev/null
charge "$SAND_X" 100 "$SAND_Z" 21000 >/dev/null
line=$(info "$SAND_X" 100 "$SAND_Z")
echo "  sand: $(sight_of "$line")"
ctl tp "$((SAND_X + 7)).5" 100 "$SAND_Z" >/dev/null
ctl wait 120
expect_block "$((SAND_X + 1))" 100 "$SAND_Z" minecraft:soul_sand
line=$(info "$SAND_X" 100 "$SAND_Z")
[ "$(energy_of "$line")" = 0 ] || fail "the 20,000 CF conversion did not leave an empty buffer: $line"
WART_X=6; WART_Z=10
ctl command "setblock $WART_X 100 $WART_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((WART_X + 1)) 99 $WART_Z minecraft:soul_sand" >/dev/null
ctl command "setblock $((WART_X + 1)) 101 $WART_Z minecraft:stone" >/dev/null
ctl command "setblock $((WART_X + 1)) 100 $WART_Z minecraft:red_mushroom" >/dev/null
ctl wait 6
expect_block "$((WART_X + 1))" 100 "$WART_Z" minecraft:red_mushroom
ctl command "kill @e[type=item]" >/dev/null
charge "$WART_X" 100 "$WART_Z" 151000 >/dev/null
line=$(info "$WART_X" 100 "$WART_Z")
echo "  red mushroom: $(sight_of "$line")"
ctl tp "$((WART_X + 7)).5" 100 "$WART_Z" >/dev/null
ctl wait 120
expect_block "$((WART_X + 1))" 100 "$WART_Z" minecraft:nether_wart
line=$(info "$WART_X" 100 "$WART_Z")
[ "$(energy_of "$line")" = 0 ] || fail "the 150,000 CF conversion did not leave an empty buffer: $line"
# K: the beam's item half (0.2.7). `MethodHandler.invokeConversionLens` converts the blocks of the
# plane first and then the *dropped items* in the box from the machine to the block the beam hit
# (`new AABB(tile, hit + 1).inflate(0.02).expandTowards(facing)`), one entity per beam step, as many
# items as the buffer can pay for, the output marked `aa_cnv` so it is never converted twice. A
# dropped item is summoned with its pickup delay at vanilla's sentinel so the player cannot collect
# the evidence, and the player stands four blocks off (a spawned result has a ten-tick delay).
echo "== the beam's item half: dropped items convert, one entity per step (0.2.7) =="
# `kill @e[type=item]` clears the previous phase's drops; the summon puts one stack where the beam
# looks. `PickupDelay:32767s` is vanilla's "never", so neither the input nor the output is collected.
drop_item() { # drop_item ITEM COUNT X Y Z
    ctl command "kill @e[type=item]" >/dev/null
    ctl command "summon minecraft:item $3 $4 $5 {Item:{id:\"$1\",count:$2},PickupDelay:32767s}" >/dev/null
    ctl wait 10
}
# `data get entity … Tags` is how the marker is read back: upstream's `aa_cnv` persistent-data flag
# is this entity's scoreboard tag here (the pin has no entity persistent-data surface).
tag_of() { # tag_of ITEM
    ctl command "data get entity @e[type=minecraft:item,nbt={Item:{id:\"$1\"}},limit=1,sort=nearest] Tags" 2>&1 || true
}

ITEM_Z1=20
# K1: one dropped redstone in the beam becomes one Restonia Crystal; the buffer pays the 1,000 CF
# gate plus the recipe's 40 CF and the item's count is conserved.
ITEM_X=0
ctl command "setblock $ITEM_X 100 $ITEM_Z1 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:redstone 1 "$(centre "$((ITEM_X + 2))")" 100 "$(centre "$ITEM_Z1")"
ctl tp "$((ITEM_X + 6)).5" 100 "$(centre "$ITEM_Z1")" >/dev/null
SETTLED=$(ctl entities 12 item | jq -c '[.entities[] | {item: .item.item, count: (.item.count // 1), pos, distance}]')
echo "  the dropped item settled: $SETTLED"
[ "$(ground minecraft:redstone)" = 1 ] || fail "the dropped redstone is not in the world: $SETTLED"
charge "$ITEM_X" 100 "$ITEM_Z1" 1040 >/dev/null
ctl wait 120
CONVERTED=$(ground actuallyadditions:restonia_crystal)
LEFT=$(ground minecraft:redstone)
echo "  after the shot: $CONVERTED restonia crystal(s), $LEFT redstone left"
if [ "$SELFTEST" = item ]; then
    # The counterfactual: the flipped assertion says the beam converts no dropped item. It passes
    # only on a machine without the item half, so this run must fail.
    [ "$CONVERTED" = 0 ] || fail "SELFTEST item: the beam converted the dropped item (the real assertion); the flipped assertion 'it converts none' fails, so the real one can fail"
    fail "SELFTEST item: the flipped assertion passed (nothing converted), so it proves nothing"
fi
[ "$CONVERTED" = 1 ] || fail "the beam did not convert the dropped redstone ($CONVERTED crystals; $LEFT redstone; items: $(ctl entities 12 item | jq -c '[.entities[] | .item.item]'))"
[ "$LEFT" = 0 ] || fail "the converted redstone is still on the ground ($LEFT)"
TAGS=$(tag_of actuallyadditions:restonia_crystal)
echo "  the converted item's tags: $TAGS"
case "$TAGS" in
    *aa_cnv*) ;;
    *) fail "the converted item carries no aa_cnv marker, so a later beam step would convert it again: $TAGS" ;;
esac
line=$(info "$ITEM_X" 100 "$ITEM_Z1")
echo "  after the item shot: $line"
[ "$(energy_of "$line")" = 0 ] || fail "1,040 CF was not the gate plus one 40 CF conversion: $line"

# K2: the differential — the same dropped item outside the beam's box stays redstone, and the shot
# still spends its 1,000 CF gate. The item sits two blocks across the beam, outside the box's one.
DIFF_X=6
ctl command "setblock $DIFF_X 100 $ITEM_Z1 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:redstone 1 "$(centre "$((DIFF_X + 2))")" 100 "$(centre "$((ITEM_Z1 + 2))")"
ctl tp "$((DIFF_X + 6)).5" 100 "$(centre "$ITEM_Z1")" >/dev/null
echo "  the differential's item (two blocks across the beam): $(ctl entities 12 item | jq -c '[.entities[] | {item: .item.item, count: (.item.count // 1), pos, distance}]')"
[ "$(ground minecraft:redstone)" = 1 ] || fail "the differential's redstone is not in the world"
charge "$DIFF_X" 100 "$ITEM_Z1" 1040 >/dev/null
ctl wait 120
[ "$(ground minecraft:redstone)" = 1 ] \
    || fail "an item outside the beam's box was converted ($(ctl entities 12 item | jq -c '[.entities[] | .item.item]'))"
[ "$(ground actuallyadditions:restonia_crystal)" = 0 ] || fail "the differential shot made a crystal"
line=$(info "$DIFF_X" 100 "$ITEM_Z1")
echo "  the differential after its shot: $line"
[ "$(energy_of "$line")" = 40 ] \
    || fail "the differential's shot did not spend exactly its 1,000 CF gate: $line"

# K3: a stack of three at 1,040 CF converts exactly one and leaves two — upstream's
# `min(energy / recipe.energy, count)` — and the remainder is never marked.
STACK_X=10
ctl command "setblock $STACK_X 100 $ITEM_Z1 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:redstone 3 "$(centre "$((STACK_X + 2))")" 100 "$(centre "$ITEM_Z1")"
ctl tp "$((STACK_X + 6)).5" 100 "$(centre "$ITEM_Z1")" >/dev/null
charge "$STACK_X" 100 "$ITEM_Z1" 1040 >/dev/null
ctl wait 120
STACK_CRYSTALS=$(ground actuallyadditions:restonia_crystal)
STACK_LEFT=$(ground minecraft:redstone)
echo "  three redstone at 1,040 CF: $STACK_CRYSTALS crystal(s), $STACK_LEFT redstone left"
[ "$STACK_CRYSTALS" = 1 ] || fail "1,040 CF converted $STACK_CRYSTALS of a stack of three, not one"
[ "$STACK_LEFT" = 2 ] || fail "the remainder of the converted stack is $STACK_LEFT, not two"
LEFT_TAGS=$(tag_of minecraft:redstone)
echo "  the leftover input's tags: $LEFT_TAGS"
case "$LEFT_TAGS" in
    *aa_cnv*) fail "the leftover input was marked aa_cnv, so it could never convert: $LEFT_TAGS" ;;
esac

# K4: a west-facing beam converts its dropped item too — upstream's box is inverted on this facing
# and vanilla intersects nothing with it, which the port's ordered box fixes (notes.md, "Upstream
# defects fixed").
WEST_X=14
ctl command "setblock $WEST_X 100 $ITEM_Z1 actuallyadditions:atomic_reconstructor[facing=west]" >/dev/null
drop_item minecraft:redstone 1 "$(centre "$((WEST_X - 2))")" 100 "$(centre "$ITEM_Z1")"
ctl tp "$((WEST_X - 6)).5" 100 "$(centre "$ITEM_Z1")" >/dev/null
charge "$WEST_X" 100 "$ITEM_Z1" 1040 >/dev/null
ctl wait 120
WEST_CRYSTALS=$(ground actuallyadditions:restonia_crystal)
echo "  a west-facing beam's dropped item: $WEST_CRYSTALS crystal(s), $(ground minecraft:redstone) redstone left"
[ "$WEST_CRYSTALS" = 1 ] || fail "a west-facing beam converted no dropped item ($WEST_CRYSTALS crystals)"

# K5/K6: the two `laser/` recipes whose terms only ever match a dropped item, at their own energy on
# top of the 1,000 CF gate: rotten flesh -> leather at 20,000, quartz -> prismarine shard at 30,000.
ITEM_Z2=24
LEATHER_X=0
ctl command "setblock $LEATHER_X 100 $ITEM_Z2 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:rotten_flesh 1 "$(centre "$((LEATHER_X + 2))")" 100 "$(centre "$ITEM_Z2")"
ctl tp "$((LEATHER_X + 6)).5" 100 "$(centre "$ITEM_Z2")" >/dev/null
charge "$LEATHER_X" 100 "$ITEM_Z2" 21000 >/dev/null
ctl wait 120
LEATHER=$(ground minecraft:leather)
echo "  rotten flesh -> leather at 20,000 CF: $LEATHER leather, $(ground minecraft:rotten_flesh) rotten flesh left"
[ "$LEATHER" = 1 ] || fail "the 20,000 CF leather conversion made no leather ($LEATHER)"
line=$(info "$LEATHER_X" 100 "$ITEM_Z2")
[ "$(energy_of "$line")" = 0 ] || fail "the 20,000 CF conversion did not leave an empty buffer: $line"
SHARD_X=8
ctl command "setblock $SHARD_X 100 $ITEM_Z2 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:quartz 1 "$(centre "$((SHARD_X + 2))")" 100 "$(centre "$ITEM_Z2")"
ctl tp "$((SHARD_X + 6)).5" 100 "$(centre "$ITEM_Z2")" >/dev/null
charge "$SHARD_X" 100 "$ITEM_Z2" 31000 >/dev/null
ctl wait 120
SHARDS=$(ground minecraft:prismarine_shard)
echo "  quartz -> prismarine shard at 30,000 CF: $SHARDS shard(s), $(ground minecraft:quartz) quartz left"
[ "$SHARDS" = 1 ] || fail "the 30,000 CF prismarine conversion made no shard ($SHARDS)"
line=$(info "$SHARD_X" 100 "$ITEM_Z2")
[ "$(energy_of "$line")" = 0 ] || fail "the 30,000 CF conversion did not leave an empty buffer: $line"

# K7 (slice 48): `laser/crystalize_enori_crystal` - the iron ingot becomes the white
# Enori Crystal at its own 80 CF on top of the 1,000 CF gate. It is the ingredient of
# the Powered Furnace's and the Canola Press's own recipes.
ENORI_X=16
ctl command "setblock $ENORI_X 100 $ITEM_Z2 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:iron_ingot 1 "$(centre "$((ENORI_X + 2))")" 100 "$(centre "$ITEM_Z2")"
ctl tp "$((ENORI_X + 6)).5" 100 "$(centre "$ITEM_Z2")" >/dev/null
charge "$ENORI_X" 100 "$ITEM_Z2" 1080 >/dev/null
ctl wait 120
ENORI_MADE=$(ground actuallyadditions:enori_crystal)
echo "  iron ingot -> enori crystal at 80 CF + the gate: $ENORI_MADE enori, $(ground minecraft:iron_ingot) iron left"
[ "$ENORI_MADE" = 1 ] || fail "the iron-ingot conversion made no enori crystal ($ENORI_MADE)"
[ "$(ground minecraft:iron_ingot)" = 0 ] || fail "the converted iron ingot is still on the ground"
line=$(info "$ENORI_X" 100 "$ITEM_Z2")
[ "$(energy_of "$line")" = 0 ] || fail "the enori conversion did not leave an empty buffer: $line"

# K8 (slice 50): `laser/crystalize_diamatine_crystal` - a diamond (a `#c:gems/diamond` member)
# becomes the light-blue Diamatine Crystal at its own 60 CF on top of the 1,000 CF gate.
DIAMATINE_X=0; ITEM_Z3=22
ctl command "fill -2 100 21 8 101 23 minecraft:air" >/dev/null
ctl command "setblock $DIAMATINE_X 100 $ITEM_Z3 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:diamond 1 "$(centre "$((DIAMATINE_X + 2))")" 100 "$(centre "$ITEM_Z3")"
ctl tp "$((DIAMATINE_X + 6)).5" 100 "$(centre "$ITEM_Z3")" >/dev/null
charge "$DIAMATINE_X" 100 "$ITEM_Z3" 1060 >/dev/null
ctl wait 120
DIAMATINE_MADE=$(ground actuallyadditions:diamatine_crystal)
echo "  diamond -> diamatine crystal at 60 CF + the gate: $DIAMATINE_MADE diamatine, $(ground minecraft:diamond) diamond left"
[ "$DIAMATINE_MADE" = 1 ] || fail "the diamond conversion made no diamatine crystal ($DIAMATINE_MADE)"
[ "$(ground minecraft:diamond)" = 0 ] || fail "the converted diamond is still on the ground"
line=$(info "$DIAMATINE_X" 100 "$ITEM_Z3")
[ "$(energy_of "$line")" = 0 ] || fail "the diamatine conversion did not leave an empty buffer: $line"

# K9 (slice 51): `laser/crystalize_palis_crystal` - lapis lazuli (a `#c:gems/lapis`
# member) becomes the cyan Palis Crystal at its own 40 CF on top of the 1,000 CF
# gate. The same reconstructor and row as K8; only the dropped gem differs.
ctl command "setblock $DIAMATINE_X 100 $ITEM_Z3 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:lapis_lazuli 1 "$(centre "$((DIAMATINE_X + 2))")" 100 "$(centre "$ITEM_Z3")"
ctl tp "$((DIAMATINE_X + 6)).5" 100 "$(centre "$ITEM_Z3")" >/dev/null
charge "$DIAMATINE_X" 100 "$ITEM_Z3" 1040 >/dev/null
ctl wait 120
PALIS_MADE=$(ground actuallyadditions:palis_crystal)
echo "  lapis -> palis crystal at 40 CF + the gate: $PALIS_MADE palis, $(ground minecraft:lapis_lazuli) lapis left"
[ "$PALIS_MADE" = 1 ] || fail "the lapis conversion made no palis crystal ($PALIS_MADE)"
[ "$(ground minecraft:lapis_lazuli)" = 0 ] || fail "the converted lapis is still on the ground"
line=$(info "$DIAMATINE_X" 100 "$ITEM_Z3")
[ "$(energy_of "$line")" = 0 ] || fail "the palis conversion did not leave an empty buffer: $line"

# K10 (slice 52): `laser/crystalize_emeradic_crystal` - an emerald (a
# `#c:gems/emerald` member) becomes the green Emeradic Crystal at its own 100 CF
# on top of the 1,000 CF gate. The same reconstructor and row as K9; only the
# dropped gem differs.
ctl command "setblock $DIAMATINE_X 100 $ITEM_Z3 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:emerald 1 "$(centre "$((DIAMATINE_X + 2))")" 100 "$(centre "$ITEM_Z3")"
ctl tp "$((DIAMATINE_X + 6)).5" 100 "$(centre "$ITEM_Z3")" >/dev/null
charge "$DIAMATINE_X" 100 "$ITEM_Z3" 1100 >/dev/null
ctl wait 120
EMERADIC_MADE=$(ground actuallyadditions:emeradic_crystal)
echo "  emerald -> emeradic crystal at 100 CF + the gate: $EMERADIC_MADE emeradic, $(ground minecraft:emerald) emerald left"
[ "$EMERADIC_MADE" = 1 ] || fail "the emerald conversion made no emeradic crystal ($EMERADIC_MADE)"
[ "$(ground minecraft:emerald)" = 0 ] || fail "the converted emerald is still on the ground"
line=$(info "$DIAMATINE_X" 100 "$ITEM_Z3")
[ "$(energy_of "$line")" = 0 ] || fail "the emeradic conversion did not leave an empty buffer: $line"

# K11 (slice 53): `laser/crystalize_void_crystal` - coal (a `#minecraft:coals`
# member, the first laser ingredient that is a vanilla tag) becomes the Void
# Crystal at its own 60 CF on top of the 1,000 CF gate. The same reconstructor
# and row as K10; only the dropped item differs.
ctl command "setblock $DIAMATINE_X 100 $ITEM_Z3 actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
drop_item minecraft:coal 1 "$(centre "$((DIAMATINE_X + 2))")" 100 "$(centre "$ITEM_Z3")"
ctl tp "$((DIAMATINE_X + 6)).5" 100 "$(centre "$ITEM_Z3")" >/dev/null
charge "$DIAMATINE_X" 100 "$ITEM_Z3" 1060 >/dev/null
ctl wait 120
VOID_MADE=$(ground actuallyadditions:void_crystal)
echo "  coal -> void crystal at 60 CF + the gate: $VOID_MADE void, $(ground minecraft:coal) coal left"
[ "$VOID_MADE" = 1 ] || fail "the coal conversion made no void crystal ($VOID_MADE)"
[ "$(ground minecraft:coal)" = 0 ] || fail "the converted coal is still on the ground"
line=$(info "$DIAMATINE_X" 100 "$ITEM_Z3")
[ "$(energy_of "$line")" = 0 ] || fail "the void conversion did not leave an empty buffer: $line"

ctl command "clear @s" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 4

# ---------------------------------------------------------------------------
# L: pulse mode and the redstone configurator (0.2.8)
# ---------------------------------------------------------------------------
# Upstream's `TileEntityAtomicReconstructor` is a redstone-toggle machine (`isRedstoneToggle`):
# `serverTick` runs the cycle only under `!isRedstonePowered && !isPulseMode`, and
# `BlockContainerBase.updateRedstoneState` calls `activateOnPulse` — one full shot — on a rising edge
# while `respondsToPulses()`. A click holding `CommonConfig.Other.redstoneConfigurator` (default
# `minecraft:redstone_torch`) flips the mode and claims the click, so the torch is never placed.
# A fresh row of arena, so nothing from the earlier phases can stand in the beam.
echo "== pulse mode and the wrench click (0.2.8) =="
PULSE_Z=30
PULSE_X=0
ctl command "fill -8 99 25 24 99 34 minecraft:stone" >/dev/null
ctl command "fill -8 100 25 24 110 34 minecraft:air" >/dev/null
# click_with ITEM X Y Z: stand beside the machine and right-click its top face with ITEM in hand
# (the player's own click, as `feed` does for a machine input).
click_with() { # click_with ITEM X Y Z
    ctl command "execute in minecraft:overworld run tp @s $2.5 100 $(( $4 - 2 )).5" >/dev/null
    ctl wait 6
    ctl command "item replace entity @s hotbar.0 with $1 1" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block "$2" "$3" "$4" up >/dev/null
    ctl wait 2
    ctl interact "$2" "$3" "$4" >/dev/null 2>&1 || true
    ctl wait 4
}
ctl command "setblock $PULSE_X 100 $PULSE_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((PULSE_X + 1)) 100 $PULSE_Z minecraft:redstone_wire" >/dev/null
ctl tp "$((PULSE_X + 4)).5" 100 "$(centre "$PULSE_Z")" >/dev/null
ctl wait 20
line=$(info "$PULSE_X" 100 "$PULSE_Z")
echo "  the machine as placed: $line"
[ "$(pulse_of "$line")" = "off" ] || fail "a fresh reconstructor is not in pulse mode: $line"

# L1: the differential for the click — any other item is refused and leaves the mode alone.
click_with minecraft:stick "$PULSE_X" 100 "$PULSE_Z"
line=$(info "$PULSE_X" 100 "$PULSE_Z")
echo "  after a stick click: $line"
[ "$(pulse_of "$line")" = "off" ] || fail "a stick toggled the redstone mode: $line"

# L2: the configurator toggles it, and the torch is never placed on the machine.
click_with minecraft:redstone_torch "$PULSE_X" 100 "$PULSE_Z"
line=$(info "$PULSE_X" 100 "$PULSE_Z")
echo "  after a redstone-torch click: $line"
[ "$(pulse_of "$line")" = "on" ] || fail "the redstone configurator did not switch the machine to pulse mode: $line"
PULSE_MODE_ON="$line"
PULSE_BLOCK=$(block_state_of "$PULSE_X" 101 "$PULSE_Z")
echo "  the torch's own cell above the machine: ${PULSE_BLOCK:-air}"
case "$PULSE_BLOCK" in
    ""|"minecraft:air"|"minecraft:cave_air") ;;
    *) fail "the click placed the torch on the machine instead of claiming it: $PULSE_BLOCK" ;;
esac

# Stand clear of the drops before the shots: a player within ~1 block collects an item entity after
# its ten-tick delay (notes.md, harness fact 3), so a crystal that lands at the beam's block would be
# in the player's inventory rather than on the ground, and the shot count would read short.
ctl tp "$((PULSE_X + 8)).5" 100 "$(centre "$PULSE_Z")" >/dev/null
ctl wait 6

# L3: pulse mode never free-runs: with no signal the cycle stands still and no shot is paid. 140
# ticks is more than the machine's own 100-tick cycle, so a machine that ignored the mode (and so
# restarted and ran its cycle) would have fired and spent its 1,000 CF gate by now.
CYCLE_BEFORE=$(cycle_of "$PULSE_MODE_ON")
charge "$PULSE_X" 100 "$PULSE_Z" 2080 >/dev/null
ctl wait 140
line=$(info "$PULSE_X" 100 "$PULSE_Z")
echo "  140 ticks of pulse mode with no signal: $line"
[ "$(cycle_of "$line")" = "$CYCLE_BEFORE" ] || fail "the cycle ran in pulse mode (${CYCLE_BEFORE} -> $(cycle_of "$line")): $line"
[ "$(energy_of "$line")" = 2080 ] || fail "pulse mode fired without a signal: $line"

# L4: one shot per rising edge. A redstone block beside the machine is the edge; it is removed and
# put back for the second shot, with a fresh wire in the beam each time (the beam's own conversion
# removes the wire). 1,000 CF of gate plus redstone dust's 40 CF per shot.
ctl command "kill @e[type=item]" >/dev/null
ctl command "setblock $((PULSE_X - 1)) 100 $PULSE_Z minecraft:redstone_block" >/dev/null
ctl wait 40
line=$(info "$PULSE_X" 100 "$PULSE_Z")
SHOTS=$(ground actuallyadditions:restonia_crystal)
echo "  after the first rising edge: $line; $SHOTS crystal(s)"
if [ "$SELFTEST" = pulse ]; then
    # The counterfactual: the flipped assertion says a rising edge fires nothing. It passes only on
    # a machine without pulse mode, so this run must fail.
    [ "$SHOTS" = 0 ] || fail "SELFTEST pulse: the rising edge fired a shot (the real assertion); the flipped assertion 'it fires none' fails, so the real one can fail"
    fail "SELFTEST pulse: the flipped assertion passed (no shot), so it proves nothing"
fi
[ "$SHOTS" = 1 ] || fail "the first rising edge fired $SHOTS shot(s), not one"
[ "$(energy_of "$line")" = 1040 ] || fail "the first shot did not cost 1,040 CF: $line"
[ "$(cycle_of "$line")" = "$CYCLE_BEFORE" ] || fail "a pulse shot advanced the cycle: $line"
ctl command "setblock $((PULSE_X - 1)) 100 $PULSE_Z minecraft:air" >/dev/null
ctl wait 20
line=$(info "$PULSE_X" 100 "$PULSE_Z")
echo "  after the falling edge: $line"
[ "$(energy_of "$line")" = 1040 ] || fail "the falling edge fired: $line"
ctl command "setblock $((PULSE_X + 1)) 100 $PULSE_Z minecraft:redstone_wire" >/dev/null
echo "  the wire is back in the beam: $(info "$PULSE_X" 100 "$PULSE_Z")"
echo "  items before the second edge: $(ctl entities 12 item | jq -c '[.entities[] | {item: .item.item, count: (.item.count // 1), pos}]')"
ctl command "setblock $((PULSE_X - 1)) 100 $PULSE_Z minecraft:redstone_block" >/dev/null
ctl wait 40
line=$(info "$PULSE_X" 100 "$PULSE_Z")
SHOTS=$(ground actuallyadditions:restonia_crystal)
echo "  after the second rising edge: $line; $SHOTS crystal(s)"
echo "  items after the second edge: $(ctl entities 12 item | jq -c '[.entities[] | {item: .item.item, count: (.item.count // 1), pos}]')"
[ "$SHOTS" = 2 ] || fail "two rising edges fired $SHOTS conversion(s), not two"
[ "$(energy_of "$line")" = 0 ] || fail "two 1,040 CF shots did not empty a 2,080 CF buffer: $line"

# L5: the differential machine — the same arrangement without the toggle. Its cycle runs freely at
# first, then a constant signal freezes it (upstream's `!isRedstonePowered` branch) and it spends
# nothing: the mode, not the signal, is what turns a level into a shot.
DIFF_X=10
ctl command "setblock $DIFF_X 100 $PULSE_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((DIFF_X + 1)) 100 $PULSE_Z minecraft:redstone_wire" >/dev/null
ctl tp "$((DIFF_X + 4)).5" 100 "$(centre "$PULSE_Z")" >/dev/null
ctl wait 30
charge "$DIFF_X" 100 "$PULSE_Z" 2080 >/dev/null
ctl command "kill @e[type=item]" >/dev/null
# The signal first, then a settling wait: both reads below must be taken while it is already on,
# or the "before" sample is one the machine took while it was still running its cycle.
ctl command "setblock $((DIFF_X - 1)) 100 $PULSE_Z minecraft:redstone_block" >/dev/null
ctl wait 60
DIFF_BEFORE=$(info "$DIFF_X" 100 "$PULSE_Z")
ctl wait 140
line=$(info "$DIFF_X" 100 "$PULSE_Z")
echo "  the same machine without the toggle: $DIFF_BEFORE -> $line"
[ "$(pulse_of "$line")" = "off" ] || fail "the differential machine is in pulse mode: $line"
[ "$(energy_of "$line")" = 2080 ] || fail "a machine without pulse mode spent energy on a constant signal: $line"
[ "$(cycle_of "$line")" = "$(cycle_of "$DIFF_BEFORE")" ] || fail "a signal did not freeze the differential's cycle: $line"
[ "$(ground actuallyadditions:restonia_crystal)" = 0 ] || fail "a machine without pulse mode converted a block"

ctl command "clear @s" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl wait 4

# ---------------------------------------------------------------------------
# N: the miner lens's own beam effect (0.2.11)
# ---------------------------------------------------------------------------
echo "== the miner lens's own beam effect (0.2.11) =="
# Upstream `LensMining.invoke` is not a plain break: with 60,000 CF it swaps the sighted
# `stone_ore_replaceables` block for a weighted-random ore from `actuallyadditions:mining_lens`.
# The miner lens item is **given by the harness**, not crafted: its own recipe keys on empowered
# crystals this package does not carry. Nothing here dresses that give up as a craft.
MINER_Z=52
ctl command "fill -8 99 50 24 99 56 minecraft:stone" >/dev/null
ctl command "fill -8 100 50 24 110 56 minecraft:air" >/dev/null
MINER_X=0
MINER_TARGET=$((MINER_X + 2))
ctl command "setblock $MINER_X 100 $MINER_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $MINER_TARGET 100 $MINER_Z minecraft:stone" >/dev/null
ctl command "give @s actuallyadditions:lens_of_the_miner 1" >/dev/null
ctl wait 4
echo "  the miner lens is harness-given (its craft needs crystals this package lacks): $(ctl inventory | jq -c '.held.item // empty')"
click_with actuallyadditions:lens_of_the_miner "$MINER_X" 100 "$MINER_Z"
line=$(info "$MINER_X" 100 "$MINER_Z")
echo "  after the miner-lens click: $line"
case "$line" in
    *"lens actuallyadditions:lens_of_the_miner x1"*) ;;
    *) fail "the miner lens did not fill the slot: $line" ;;
esac

# 61,000 CF = the 1,000 CF shot gate + the miner lens's own 60,000 CF (CommonConfig default).
# The brief's 1,040 CF cannot fire this lens; the artefact's number is the one used here.
ctl tp "$((MINER_X + 6)).5" 100 "$(centre "$MINER_Z")" >/dev/null
charge "$MINER_X" 100 "$MINER_Z" 61000 >/dev/null
# The 100-tick cycle is phase-derived from the machine's placement, so a fixed wait can sample
# either side of a shot: poll until the world changes, then read it back. Both the poll and the
# assertion use `ctl block`, never a command reply's wording.
for _ in $(seq 1 60); do
    ctl wait 4 >/dev/null
    MINER_GOT=$(block_state_of "$MINER_TARGET" 100 "$MINER_Z")
    case "$MINER_GOT" in
        minecraft:stone*) ;;
        *) break ;;
    esac
done
line=$(info "$MINER_X" 100 "$MINER_Z")
echo "  after the miner shot: $line"
echo "  the sighted block after the miner shot: $MINER_GOT"
if [ "$SELFTEST" = lens-effect ]; then
    # The flipped assertion says the stone stays — true only on the old default-beam package.
    case "$MINER_GOT" in
        minecraft:stone*) fail "SELFTEST lens-effect: the stone was replaced (the real assertion); the flipped assertion 'the stone stays' fails, so the real one can fail" ;;
    esac
    fail "SELFTEST lens-effect: the flipped assertion passed (the stone stayed), so it proves nothing"
fi
case "$MINER_GOT" in
    minecraft:stone*) fail "the miner lens left the sighted stone in place: $MINER_GOT" ;;
esac
case "$MINER_GOT" in
    actuallyadditions:black_quartz_ore*|minecraft:coal_ore*|minecraft:copper_ore*|minecraft:diamond_ore*|minecraft:emerald_ore*|minecraft:gold_ore*|minecraft:iron_ore*|minecraft:lapis_ore*|minecraft:redstone_ore*) echo "  the stone became one of the nine stone-tag mining-lens ores" ;;
    *) fail "the miner lens placed an unexpected block (not a mining-lens ore): $MINER_GOT" ;;
esac
[ "$(energy_of "$line")" = 0 ] || fail "61,000 CF did not pay the gate and the miner's 60,000 CF: $line"

# The differential: the same block in front of a fresh reconstructor with the default lens. It
# keeps its stone (no carried laser recipe converts stone) and spends only the 1,000 CF gate.
DIFF_MINER_X=8
DIFF_MINER_TARGET=$((DIFF_MINER_X + 2))
ctl command "setblock $DIFF_MINER_X 100 $MINER_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $DIFF_MINER_TARGET 100 $MINER_Z minecraft:stone" >/dev/null
ctl tp "$((DIFF_MINER_X + 6)).5" 100 "$(centre "$MINER_Z")" >/dev/null
charge "$DIFF_MINER_X" 100 "$MINER_Z" 61000 >/dev/null
# The default lens cannot convert stone, so its block never changes: read the energy once after a
# shot's worth of ticks and once more only if the first sample caught the cycle before its zero.
ctl wait 60 >/dev/null
DIFF_LINE=$(info "$DIFF_MINER_X" 100 "$MINER_Z")
if [ "$(energy_of "$DIFF_LINE")" = 61000 ]; then
    ctl wait 60 >/dev/null
    DIFF_LINE=$(info "$DIFF_MINER_X" 100 "$MINER_Z")
fi
DIFF_GOT=$(block_state_of "$DIFF_MINER_TARGET" 100 "$MINER_Z")
echo "  the plain lens's sighted block: $DIFF_GOT"
case "$DIFF_GOT" in
    minecraft:stone*) ;;
    *) fail "the plain lens changed the stone: $DIFF_GOT" ;;
esac
echo "  the plain lens's shot: $DIFF_LINE"
[ "$(energy_of "$DIFF_LINE")" = 60000 ] || fail "the plain lens spent more than the 1,000 CF gate: $DIFF_LINE"

ctl command "clear @s" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl wait 4

# ---------------------------------------------------------------------------
# O: the detonator lens's own beam effect (0.2.12)
# ---------------------------------------------------------------------------
echo "== the detonator lens's own beam effect (0.2.12) =="
# Upstream `LensDetonation.invoke` (cd9d9c6, LensDetonation.java:22-48): ENERGY_USE 250,000 CF
# on top of the shot's 1,000 CF gate, `explode(null, hit + 0.5, 10F, true,
# ExplosionInteraction.NONE)`, reach 30, and `return true` for any non-air sight. The artefact's
# `NONE` keeps blocks at this pin (the pin's own docs: "Blocks stay; entities are hurt and pushed"):
# the sighted stone therefore stays, and the blast is proved by the 250,000 CF it spends and the
# fire `fire=true` lights in the air over the stone floor. The brief's proposed crater is not
# artefact-true and is deliberately not asserted. The harness gives the lens: its own craft needs
# crystals this package does not carry.
DET_Z=60
ctl command "fill -10 99 55 22 99 65 minecraft:stone" >/dev/null
ctl command "fill -10 100 55 22 110 65 minecraft:air" >/dev/null
DET_X=0
DET_TARGET=$((DET_X + 2))
ctl command "setblock $DET_X 100 $DET_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $DET_TARGET 100 $DET_Z minecraft:stone" >/dev/null
ctl command "give @s actuallyadditions:lens_of_detonation 1" >/dev/null
ctl wait 4
echo "  the detonator lens is harness-given (its craft needs crystals this package lacks): $(ctl inventory | jq -c '.held.item // empty')"
click_with actuallyadditions:lens_of_detonation "$DET_X" 100 "$DET_Z"
line=$(info "$DET_X" 100 "$DET_Z")
echo "  after the detonator-lens click: $line"
case "$line" in
    *"lens actuallyadditions:lens_of_detonation x1"*) ;;
    *) fail "the detonator lens did not fill the slot: $line" ;;
esac
case "$(sight_of "$line")" in
    *"detonation @ 250000 CF"*) ;;
    *) fail "the readout did not name the detonation's price: $(sight_of "$line")" ;;
esac

ctl tp "$((DET_X + 6)).5" 100 "$(centre "$DET_Z")" >/dev/null
fire_in_box() { ctl blocks -10 100 55 22 104 65 | jq -r '.counts["minecraft:fire"] // 0'; }
DET_FIRE_BEFORE=$(fire_in_box)
charge "$DET_X" 100 "$DET_Z" 251000 >/dev/null
# The blast keeps blocks, so poll the buffer: a shot spends the 1,000 CF gate and the lens's
# 250,000 CF. The 100-tick cycle is phase-derived, so a fixed wait can sample either side.
for _ in $(seq 1 60); do
    ctl wait 4 >/dev/null
    DET_LINE=$(info "$DET_X" 100 "$DET_Z")
    [ "$(energy_of "$DET_LINE")" = 251000 ] || break
done
DET_ENERGY=$(energy_of "$DET_LINE")
DET_FIRE=$(fire_in_box)
DET_BLOCK=$(block_state_of "$DET_TARGET" 100 "$DET_Z")
echo "  after the detonation shot: $DET_LINE"
echo "  the sighted block after the shot: $DET_BLOCK"
echo "  fire in the blast box before and after: $DET_FIRE_BEFORE -> $DET_FIRE"
if [ "$SELFTEST" = detonation ]; then
    # The flipped assertion says nothing happened — true only on a package without the blast.
    if [ "$DET_ENERGY" = 250000 ] && [ "$DET_FIRE" = 0 ]; then
        fail "SELFTEST detonation: the flipped assertion passed (no blast), so it proves nothing"
    fi
    fail "SELFTEST detonation: the shot spent 250000 CF and lit $DET_FIRE fire block(s) (the real assertion); the flipped assertion 'nothing happened' fails, so the real one can fail"
fi
[ "$DET_ENERGY" = 0 ] || fail "the detonator did not spend its 250,000 CF: $DET_LINE"
[ "$DET_FIRE" -gt 0 ] || fail "the detonator set off no blast (no fire in the arena): before=$DET_FIRE_BEFORE after=$DET_FIRE"
case "$DET_BLOCK" in
    minecraft:stone*) echo "  the sighted stone stayed (the artefact's ExplosionInteraction.NONE keeps blocks)" ;;
    *) fail "the detonator broke the sighted stone (the artefact uses NONE, which keeps blocks): $DET_BLOCK" ;;
esac

# The differential: a fresh default-lens machine with the same charge keeps 250,000 CF (only the
# 1,000 CF gate is spent), sights the same stone, and sets off no blast at all.
DIFF_DET_X=14
DIFF_DET_TARGET=$((DIFF_DET_X + 2))
ctl command "setblock $DIFF_DET_X 100 $DET_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $DIFF_DET_TARGET 100 $DET_Z minecraft:stone" >/dev/null
ctl tp "$((DIFF_DET_X + 6)).5" 100 "$(centre "$DET_Z")" >/dev/null
DIFF_FIRE_BEFORE=$(fire_in_box)
charge "$DIFF_DET_X" 100 "$DET_Z" 251000 >/dev/null
ctl wait 60 >/dev/null
DIFF_DET_LINE=$(info "$DIFF_DET_X" 100 "$DET_Z")
if [ "$(energy_of "$DIFF_DET_LINE")" = 251000 ]; then
    ctl wait 60 >/dev/null
    DIFF_DET_LINE=$(info "$DIFF_DET_X" 100 "$DET_Z")
fi
DIFF_DET_FIRE=$(fire_in_box)
echo "  the plain lens's shot: $DIFF_DET_LINE"
echo "  the plain lens's fire before and after: $DIFF_FIRE_BEFORE -> $DIFF_DET_FIRE"
echo "  the plain lens's sighted block: $(block_state_of "$DIFF_DET_TARGET" 100 "$DET_Z")"
[ "$(energy_of "$DIFF_DET_LINE")" = 250000 ] || fail "the plain lens spent more than the 1,000 CF gate: $DIFF_DET_LINE"
# Fire burns out between the two reads (the differential waits 120+ ticks), so the count may
# fall; only a rise of more than one would be a blast. A real blast lights ~50 cells, so the
# assertion still fails if the plain lens set one off.
[ "$DIFF_DET_FIRE" -le "$((DIFF_FIRE_BEFORE + 1))" ] || fail "the plain lens set off a blast: $DIFF_FIRE_BEFORE -> $DIFF_DET_FIRE"
case "$(block_state_of "$DIFF_DET_TARGET" 100 "$DET_Z")" in
    minecraft:stone*) ;;
    *) fail "the plain lens changed its sighted stone" ;;
esac

ctl command "kill @e[type=minecraft:cow]" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl wait 4

# ---------------------------------------------------------------------------
# P: the killer lens's own beam effect (0.2.13)
# ---------------------------------------------------------------------------
echo "== the killer lens's own beam effect (0.2.13) =="
# `LensKiller extends LensDeath` (cd9d9c6, LensKiller.java:21-30, LensDeath.java:29-60): the cell
# `AABB(hit.x, hit.y, hit.z, hit.x+1, hit.y+1, hit.z+1)` is asked for living entities BEFORE the
# `!hitState.isAir()` return, each is hurt for 20 from `playerAttack(FakePlayerFactory.getMinecraft)`
# at 2,500 CF, reach 15. The pin has no DamageSource object; `EntityRef::hurt` with the string
# `minecraft:player_attack` and a connectionless fake player as `causing` is the artefact's source.
# The item is `lens_of_the_killer` — `lens_of_certain_death` is plain LensDeath (350 CF) — and its
# craft needs an enchanted book, so the rig gives it.
KILL_Z=70
ctl command "fill -10 99 65 22 99 75 minecraft:stone" >/dev/null
ctl command "fill -10 100 65 22 110 75 minecraft:air" >/dev/null
cows() { ctl entities 12 cow | jq '[.entities[] | select(.type == "minecraft:cow")] | length'; }
# A dead cow stays in the entity list for a while at this pin (its health reads 0.0), so "gone"
# is asserted as "no cow with health > 0" — a parsed value, not the absence of a chat message.
cows_alive() { ctl entities 12 cow | jq '[.entities[] | select(.type == "minecraft:cow") | select((.health // 0) > 0)] | length'; }

# First the readout, with a solid sight and no cow: it proves the killer lens id selects its own
# rule and names the artefact's price. (A cow in an air cell makes the sight read "nothing", so the
# price cannot be asserted in the kill phase itself.)
READ_X=0
ctl command "setblock $READ_X 100 $KILL_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((READ_X + 2)) 100 $KILL_Z minecraft:stone" >/dev/null
ctl command "give @s actuallyadditions:lens_of_the_killer 1" >/dev/null
ctl wait 4
echo "  the killer lens is harness-given (its craft needs an enchanted book): $(ctl inventory | jq -c '.held.item // empty')"
click_with actuallyadditions:lens_of_the_killer "$READ_X" 100 "$KILL_Z"
line=$(info "$READ_X" 100 "$KILL_Z")
echo "  after the killer-lens click: $line"
case "$line" in
    *"lens actuallyadditions:lens_of_the_killer x1"*) ;;
    *) fail "the killer lens did not fill the slot: $line" ;;
esac
case "$(sight_of "$line")" in
    *"killer @ 2500 CF"*) ;;
    *) fail "the readout did not name the killer's price: $(sight_of "$line")" ;;
esac
ctl command "setblock $READ_X 100 $KILL_Z minecraft:air" >/dev/null
ctl command "setblock $((READ_X + 2)) 100 $KILL_Z minecraft:air" >/dev/null
ctl command "clear @s" >/dev/null

# The kill: a NoAI cow hovering in the sighted AIR cell (feet at y=100, body y=100..101.4), so the
# cell box intersects it. Upstream hurts entities in air cells too, then lets the beam walk on.
KILL_X=4
KILL_TARGET=$((KILL_X + 2))
ctl command "setblock $KILL_X 100 $KILL_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "summon minecraft:cow $((KILL_TARGET)).5 100 $(centre "$KILL_Z") {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 6
COW_BEFORE=$(cows)
[ "$COW_BEFORE" -ge 1 ] || fail "the cow to kill was not found"
echo "  cows before the killer shot: $COW_BEFORE : $(ctl entities 12 cow | jq -c '[.entities[] | {id, type, pos, health}]')"
ctl tp "$((KILL_X + 6)).5" 100 "$(centre "$KILL_Z")" >/dev/null
click_with actuallyadditions:lens_of_the_killer "$KILL_X" 100 "$KILL_Z"
line=$(info "$KILL_X" 100 "$KILL_Z")
case "$line" in
    *"lens actuallyadditions:lens_of_the_killer x1"*) ;;
    *) fail "the killer lens did not fill the kill machine's slot: $line" ;;
esac
charge "$KILL_X" 100 "$KILL_Z" 3500 >/dev/null
# A 100-tick cycle is position-phased, so a fixed wait can sample either side of the shot.
for _ in $(seq 1 60); do
    ctl wait 4 >/dev/null
    KILL_LINE=$(info "$KILL_X" 100 "$KILL_Z")
    [ "$(energy_of "$KILL_LINE")" = 3500 ] || break
done
KILL_ENERGY=$(energy_of "$KILL_LINE")
KILL_COWS=$(cows_alive)
echo "  after the killer shot: $KILL_LINE"
echo "  cows after the killer shot: $KILL_COWS alive (before $COW_BEFORE) : $(ctl entities 12 cow | jq -c '[.entities[] | {id, type, pos, health}]')"
if [ "$SELFTEST" = killer ]; then
    # The flipped assertion is the differential's outcome: cow alive, only the 1,000 CF gate spent.
    if [ "$KILL_COWS" -ge 1 ] && [ "$KILL_ENERGY" = 2500 ]; then
        fail "SELFTEST killer: the flipped assertion passed (no kill), so it proves nothing"
    fi
    fail "SELFTEST killer: the cow's health is 0 and the buffer read 0 (the real assertion); the flipped assertion 'the cow survives and 2500 CF is left' fails, so the real one can fail"
fi
[ "$KILL_COWS" -eq 0 ] || fail "the killer lens did not kill the cow ($KILL_COWS still alive)"
[ "$KILL_ENERGY" = 0 ] || fail "the killer did not spend its 2,500 CF: $KILL_LINE"

# Differential: the same rig with the plain lens keeps the cow and spends only the gate.
DIFF_KILL_X=10
DIFF_KILL_TARGET=$((DIFF_KILL_X + 2))
ctl command "setblock $DIFF_KILL_X 100 $KILL_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "summon minecraft:cow $((DIFF_KILL_TARGET)).5 100 $(centre "$KILL_Z") {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 6
DIFF_COW_BEFORE=$(cows_alive)
[ "$DIFF_COW_BEFORE" -ge 1 ] || fail "the differential cow was not found"
ctl tp "$((DIFF_KILL_X + 6)).5" 100 "$(centre "$KILL_Z")" >/dev/null
charge "$DIFF_KILL_X" 100 "$KILL_Z" 3500 >/dev/null
ctl wait 60 >/dev/null
DIFF_KILL_LINE=$(info "$DIFF_KILL_X" 100 "$KILL_Z")
if [ "$(energy_of "$DIFF_KILL_LINE")" = 3500 ]; then
    ctl wait 60 >/dev/null
    DIFF_KILL_LINE=$(info "$DIFF_KILL_X" 100 "$KILL_Z")
fi
DIFF_COW_AFTER=$(cows_alive)
echo "  the plain lens's shot: $DIFF_KILL_LINE"
echo "  cows alive after the plain lens's shot: $DIFF_COW_BEFORE -> $DIFF_COW_AFTER : $(ctl entities 12 cow | jq -c '[.entities[] | {id, type, pos, health}]')"
[ "$DIFF_COW_AFTER" -eq "$DIFF_COW_BEFORE" ] || fail "the plain lens killed the cow ($DIFF_COW_BEFORE -> $DIFF_COW_AFTER)"
[ "$(energy_of "$DIFF_KILL_LINE")" = 2500 ] || fail "the plain lens spent more than the 1,000 CF gate: $DIFF_KILL_LINE"

ctl command "tp @s 0.5 100 3.5" >/dev/null
ctl wait 6

# ---------------------------------------------------------------------------
# Q: the disenchanting lens's own beam effect (0.2.14)
# ---------------------------------------------------------------------------
echo "== the disenchanting lens's own beam effect (0.2.14) =="
# `LensDisenchanting.invoke` (cd9d9c6, LensDisenchanting.java:29-77) spends its own 250,000 CF on a
# book + enchanted-item pair in the hit cell's AABB(x,y,z,x+1,y+1,z+1) (no inflation), reaches 5, and
# returns true only when a disenchant happened. The artefact's item is `lens_of_disenchanting` —
# its craft needs eight empowered crystals this package lacks, so the rig gives it. The pin's
# `minecraft:stored_enchantments` / `minecraft:enchantments` components are the book/item halves.
DIS_Z=82
ctl command "fill -10 99 78 22 99 86 minecraft:stone" >/dev/null
ctl command "fill -10 100 78 22 110 86 minecraft:air" >/dev/null

# Q1: the readout, with a solid sight and no items, proves the lens id selects its own rule.
READ_X=0
ctl command "setblock $READ_X 100 $DIS_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "setblock $((READ_X + 2)) 100 $DIS_Z minecraft:stone" >/dev/null
ctl command "give @s actuallyadditions:lens_of_disenchanting 1" >/dev/null
ctl wait 4
ctl select actuallyadditions:lens_of_disenchanting >/dev/null
echo "  the disenchanting lens is harness-given (its craft needs empowered crystals): $(ctl inventory | jq -c '.held.item // empty')"
click_with actuallyadditions:lens_of_disenchanting "$READ_X" 100 "$DIS_Z"
line=$(info "$READ_X" 100 "$DIS_Z")
echo "  after the disenchanting-lens click: $line"
case "$line" in
    *"lens actuallyadditions:lens_of_disenchanting x1"*) ;;
    *) fail "the disenchanting lens did not fill the slot: $line" ;;
esac
case "$(sight_of "$line")" in
    *"disenchanting @ 250000 CF"*) ;;
    *) fail "the readout did not name the disenchanting price: $(sight_of "$line")" ;;
esac
ctl command "setblock $READ_X 100 $DIS_Z minecraft:air" >/dev/null
ctl command "setblock $((READ_X + 2)) 100 $DIS_Z minecraft:air" >/dev/null
ctl command "clear @s" >/dev/null

# Q2: a plain book and an enchanted diamond sword as item entities in the sighted AIR cell. Both
# sit in the same cell (x 6..7, y 100..101, z 82..83) with a never-expiring pickup delay, so the
# beam's box holds them; they are placed at different x so they do not shove each other out.
DIS_X=4
DIS_CELL=$((DIS_X + 2))
ctl command "setblock $DIS_X 100 $DIS_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl command "summon minecraft:item 6.2 100 $(centre "$DIS_Z") {Item:{id:\"minecraft:book\",count:1},PickupDelay:32767s}" >/dev/null
ctl command "summon minecraft:item 6.8 100 $(centre "$DIS_Z") {Item:{id:\"minecraft:diamond_sword\",count:1,components:{\"minecraft:enchantments\":{\"minecraft:sharpness\":1}}},PickupDelay:32767s}" >/dev/null
ctl wait 10
BOOK_NBT() { ctl command "data get entity @e[type=minecraft:item,nbt={Item:{id:\"minecraft:book\"}},limit=1,sort=nearest] Item" 2>&1 || true; }
SWORD_NBT() { ctl command "data get entity @e[type=minecraft:item,nbt={Item:{id:\"minecraft:diamond_sword\"}},limit=1,sort=nearest] Item" 2>&1 || true; }
BEFORE_BOOK=$(BOOK_NBT)
BEFORE_SWORD=$(SWORD_NBT)
echo "  the book before the shot: $BEFORE_BOOK"
echo "  the enchanted sword before the shot: $BEFORE_SWORD"
case "$BEFORE_SWORD" in
    *sharpness*) ;;
    *) fail "the summoned sword did not carry sharpness before the shot: $BEFORE_SWORD" ;;
esac
ctl tp "$((DIS_X + 6)).5" 100 "$(centre "$DIS_Z")" >/dev/null
click_with actuallyadditions:lens_of_disenchanting "$DIS_X" 100 "$DIS_Z"
line=$(info "$DIS_X" 100 "$DIS_Z")
case "$line" in
    *"lens actuallyadditions:lens_of_disenchanting x1"*) ;;
    *) fail "the disenchanting lens did not fill the shot machine's slot: $line" ;;
esac
charge "$DIS_X" 100 "$DIS_Z" 251000 >/dev/null
# A 100-tick cycle is position-phased, so a fixed wait can sample either side of the shot.
for _ in $(seq 1 60); do
    ctl wait 4 >/dev/null
    DIS_LINE=$(info "$DIS_X" 100 "$DIS_Z")
    [ "$(energy_of "$DIS_LINE")" = 251000 ] || break
done
DIS_ENERGY=$(energy_of "$DIS_LINE")
AFTER_BOOK=$(BOOK_NBT)
AFTER_SWORD=$(SWORD_NBT)
echo "  after the disenchant shot: $DIS_LINE"
echo "  the book after the shot: $AFTER_BOOK"
echo "  the sword after the shot: $AFTER_SWORD"
if [ "$SELFTEST" = disenchant ]; then
    # The flipped assertion is the differential's outcome: no stored enchantment moved and only
    # the 1,000 CF gate was spent. This package makes that false.
    if [ "$DIS_ENERGY" = 250000 ] && ! grep -q stored_enchantments <<<"$AFTER_BOOK"; then
        fail "SELFTEST disenchant: the flipped assertion passed (no disenchant), so it proves nothing"
    fi
    fail "SELFTEST disenchant: the book gained stored_enchantments and the buffer read 0 (the real assertion); the flipped assertion 'both unchanged, only the gate spent' fails, so the real one can fail"
fi
grep -q stored_enchantments <<<"$AFTER_BOOK" || fail "the enchantment did not move onto the book: $AFTER_BOOK"
grep -q sharpness <<<"$AFTER_BOOK" || fail "the book's stored enchantments do not name sharpness: $AFTER_BOOK"
! grep -q sharpness <<<"$AFTER_SWORD" || fail "the sword kept the moved enchantment: $AFTER_SWORD"
[ "$DIS_ENERGY" = 0 ] || fail "the disenchanting lens did not spend its 250,000 CF: $DIS_LINE"

# Q3: differential — the same rig with the plain lens leaves both items and spends only the gate.
DIFF_DIS_X=10
ctl command "setblock $DIFF_DIS_X 100 $DIS_Z actuallyadditions:atomic_reconstructor[facing=east]" >/dev/null
ctl command "kill @e[type=item]" >/dev/null
ctl command "summon minecraft:item 12.2 100 $(centre "$DIS_Z") {Item:{id:\"minecraft:book\",count:1},PickupDelay:32767s}" >/dev/null
ctl command "summon minecraft:item 12.8 100 $(centre "$DIS_Z") {Item:{id:\"minecraft:diamond_sword\",count:1,components:{\"minecraft:enchantments\":{\"minecraft:sharpness\":1}}},PickupDelay:32767s}" >/dev/null
ctl wait 10
ctl tp "$((DIFF_DIS_X + 6)).5" 100 "$(centre "$DIS_Z")" >/dev/null
charge "$DIFF_DIS_X" 100 "$DIS_Z" 251000 >/dev/null
ctl wait 120 >/dev/null
DIFF_DIS_LINE=$(info "$DIFF_DIS_X" 100 "$DIS_Z")
if [ "$(energy_of "$DIFF_DIS_LINE")" = 251000 ]; then
    ctl wait 60 >/dev/null
    DIFF_DIS_LINE=$(info "$DIFF_DIS_X" 100 "$DIS_Z")
fi
DIFF_BOOK=$(ctl command "data get entity @e[type=minecraft:item,nbt={Item:{id:\"minecraft:book\"}},limit=1,sort=nearest] Item" 2>&1 || true)
DIFF_SWORD=$(ctl command "data get entity @e[type=minecraft:item,nbt={Item:{id:\"minecraft:diamond_sword\"}},limit=1,sort=nearest] Item" 2>&1 || true)
echo "  the plain lens's shot: $DIFF_DIS_LINE"
echo "  the plain lens's book: $DIFF_BOOK"
echo "  the plain lens's sword: $DIFF_SWORD"
! grep -q stored_enchantments <<<"$DIFF_BOOK" || fail "the plain lens moved an enchantment onto the book: $DIFF_BOOK"
grep -q sharpness <<<"$DIFF_SWORD" || fail "the plain lens stripped the sword's enchantment: $DIFF_SWORD"
[ "$(energy_of "$DIFF_DIS_LINE")" = 250000 ] || fail "the plain lens spent more than the 1,000 CF gate: $DIFF_DIS_LINE"

echo "== the three machines drive a vanilla comparator (0.2.15) =="
# The artefact's own formulas: the generator and the crusher report floor(FE / 60000 * 15), the
# Atomic Reconstructor clamp(CF / 20000, 0, 15). At this pin a comparator's own block state only
# carries `powered`, so the readable signal is the `power` of a redstone wire placed in front of it
# (never `data get block`: a comparator has no block entity here).
# A fresh row at z=-5 is clear of every earlier phase; the fuel feed stands at z=-7.5, which is
# still over the arena floor (z >= -8) and can look at the machine.
COMP_Z=-5
GEN_C=0; CRUSH_C=4; RECON_C=8; STONE_C=12; FRESH_C=16
GEN_W=2; CRUSH_W=6; RECON_W=10; STONE_W=14; FRESH_W=18
ctl command "fill -2 100 -5 18 100 -5 minecraft:air" >/dev/null
ctl wait 6
ctl command "setblock $GEN_C 100 $COMP_Z actuallyadditions:coal_generator" >/dev/null
ctl command "setblock $CRUSH_C 100 $COMP_Z actuallyadditions:crusher" >/dev/null
ctl command "setblock $RECON_C 100 $COMP_Z actuallyadditions:atomic_reconstructor[facing=north]" >/dev/null
# Redstone freezes the reconstructor's 100-tick cycle, so its buffer cannot drift between the
# charge and the comparator read (the 0.2.8 freeze assertion proved this surface).
ctl command "setblock $RECON_C 100 $((COMP_Z + 1)) minecraft:redstone_block" >/dev/null
ctl command "setblock $STONE_C 100 $COMP_Z minecraft:stone" >/dev/null
ctl command "setblock $FRESH_C 100 $COMP_Z actuallyadditions:coal_generator" >/dev/null
for c in "$((GEN_C + 1))" "$((CRUSH_C + 1))" "$((RECON_C + 1))" "$((STONE_C + 1))" "$((FRESH_C + 1))"; do
    # This engine reads the block in the comparator's `facing` direction, so face it back at the
    # machine (west); the wire one cell further east reads the comparator's output.
    ctl command "setblock $c 100 $COMP_Z minecraft:comparator[facing=west]" >/dev/null
done
# One redstone wire per comparator, in the direction it faces. Its `power` is the comparator's
# analogue output; the five cells are four apart, so no wire picks up another's signal.
for w in "$GEN_W" "$CRUSH_W" "$RECON_W" "$STONE_W" "$FRESH_W"; do
    ctl command "setblock $w 100 $COMP_Z minecraft:redstone_wire" >/dev/null
done
ctl wait 20
# The generator's buffer takes no inserts, so it is charged with one coal: 1,600 ticks × 20 FE/t
# gives a stable 32,000 FE once the burn ends (floor(32000/60000*15) = 8). The crusher and the
# reconstructor accept inserts: 30,000 FE gives 7 and 40,000 CF gives clamp(40000/20000,0,15) = 2.
# All three differ from the other formula and from the unwired vanilla 0.
# The crusher's buffer inserts at most 100 FE per call, so a single `/charge` tops out at 6,400;
# repeat it until 30,000 (the reconstructor's 5,000-a-call buffer reaches 40,000 in one go).
for _ in $(seq 1 8); do
    CRUSH_LINE=$(info "$CRUSH_C" 100 "$COMP_Z")
    [ "$(energy_of "$CRUSH_LINE")" -ge 30000 ] && break
    charge "$CRUSH_C" 100 "$COMP_Z" 30000 >/dev/null
done
charge "$RECON_C" 100 "$COMP_Z" 40000 >/dev/null
feed "$GEN_C" 100 "$COMP_Z" minecraft:coal
for _ in $(seq 1 25); do
    ctl wait 100 >/dev/null
    GEN_LINE=$(info "$GEN_C" 100 "$COMP_Z")
    [ "$(energy_of "$GEN_LINE")" -ge 32000 ] && break
done
ctl wait 40 >/dev/null
GEN_LINE=$(info "$GEN_C" 100 "$COMP_Z")
CRUSH_LINE=$(info "$CRUSH_C" 100 "$COMP_Z")
RECON_LINE=$(info "$RECON_C" 100 "$COMP_Z")
GEN_SIGNAL=$(comparator_power "$GEN_W" 100 "$COMP_Z")
CRUSH_SIGNAL=$(comparator_power "$CRUSH_W" 100 "$COMP_Z")
RECON_SIGNAL=$(comparator_power "$RECON_W" 100 "$COMP_Z")
STONE_SIGNAL=$(comparator_power "$STONE_W" 100 "$COMP_Z")
FRESH_SIGNAL=$(comparator_power "$FRESH_W" 100 "$COMP_Z")
echo "  generator: $GEN_LINE"
echo "  crusher: $CRUSH_LINE"
echo "  reconstructor: $RECON_LINE"
echo "  wire states: gen=$(block_state_of "$GEN_W" 100 "$COMP_Z") crush=$(block_state_of "$CRUSH_W" 100 "$COMP_Z") recon=$(block_state_of "$RECON_W" 100 "$COMP_Z") stone=$(block_state_of "$STONE_W" 100 "$COMP_Z") fresh=$(block_state_of "$FRESH_W" 100 "$COMP_Z")"
echo "  parsed signals: generator=$GEN_SIGNAL crusher=$CRUSH_SIGNAL reconstructor=$RECON_SIGNAL stone=$STONE_SIGNAL uncharged=$FRESH_SIGNAL"
if [ "$SELFTEST" = comparator ]; then
    [ "$GEN_SIGNAL" = 0 ] || fail "SELFTEST comparator: the generator's comparator read $GEN_SIGNAL (the real assertion); the flipped assertion 'it reads 0' fails, so the real one can fail"
    fail "SELFTEST comparator: the flipped assertion passed (no signal), so it proves nothing"
fi
[ "$(energy_of "$GEN_LINE")" = 32000 ] || fail "one coal did not leave 32,000 FE in the generator: $GEN_LINE"
[ "$(energy_of "$CRUSH_LINE")" = 30000 ] || fail "the charged crusher did not hold 30,000 FE: $CRUSH_LINE"
[ "$(energy_of "$RECON_LINE")" = 40000 ] || fail "the charged reconstructor did not hold 40,000 CF: $RECON_LINE"
[ "$GEN_SIGNAL" = 8 ] || fail "a 32,000 FE generator should read 8 (floor(32000/60000*15)), got '$GEN_SIGNAL'"
[ "$CRUSH_SIGNAL" = 7 ] || fail "a 30,000 FE crusher should read 7 (floor(30000/60000*15)), got '$CRUSH_SIGNAL'"
[ "$RECON_SIGNAL" = 2 ] || fail "a 40,000 CF reconstructor should read 2 (clamp(40000/20000,0,15)), got '$RECON_SIGNAL'"
[ "$STONE_SIGNAL" = 0 ] || fail "a comparator reading plain stone should read 0, got '$STONE_SIGNAL'"
[ "$FRESH_SIGNAL" = 0 ] || fail "a comparator reading an uncharged generator should read 0, got '$FRESH_SIGNAL'"
echo "  the three machines' buffers drive their comparators; stone and an uncharged machine read zero"

echo "== the Double Crusher: two inputs, two outputs, one shared FE buffer (0.2.16) =="
# The artefact (`cd9d9c63`): six slots (input 0/3, outputs 1/2/4/5), one 60,000 FE buffer that
# takes 100 FE a call, 40 FE per tick per track and a 150-tick operation. Two right clicks feed
# slots 0 and 3 (first the empty one), two tracks then fill outputs 1 and 4, and the single
# crusher beside it with one input is the differential (one output).
DC=0; SC=5; DC2=10; DZ=-4
# The comparator phase left a coal-fuelled generator at (0,100,-5), directly adjacent to
# (0,100,-4). The generator→crusher FE link is part of this port, so it must be removed before
# asserting this machine's own FE spend (otherwise the buffer rises while both tracks drain it).
ctl command "fill -2 100 -5 18 100 -5 minecraft:air" >/dev/null
ctl command "fill -2 100 $DZ 24 100 $DZ minecraft:air" >/dev/null
ctl wait 8
ctl command "setblock $DC 100 $DZ actuallyadditions:crusher_double" >/dev/null
ctl command "setblock $SC 100 $DZ actuallyadditions:crusher" >/dev/null
# A second Double Crusher, left uncharged, is the auto-split rig: no FE means no crushing, so
# only the button's redistribution can change its two input slots.
ctl command "setblock $DC2 100 $DZ actuallyadditions:crusher_double" >/dev/null
ctl wait 12
expect_block "$DC" 100 "$DZ" actuallyadditions:crusher_double
expect_block "$SC" 100 "$DZ" actuallyadditions:crusher
# `/charge` inserts at most 100 FE per call (64 calls per command), so two commands reach the
# 12,000 FE that two complete 150-tick operations cost.
for _ in $(seq 1 6); do
    DLINE=$(info "$DC" 100 "$DZ")
    [ "$(energy_of "$DLINE")" -ge 12000 ] && break
    charge "$DC" 100 "$DZ" 12000 >/dev/null
done
charge "$SC" 100 "$DZ" 4000 >/dev/null
echo "  charged double crusher: $(info "$DC" 100 "$DZ")"
echo "  charged single crusher: $(info "$SC" 100 "$DZ")"
# Both right clicks carry coal ore, so slot 0 gets one and the empty slot 3 gets the other.
feed "$DC" 100 "$DZ" minecraft:coal_ore
feed "$DC" 100 "$DZ" minecraft:coal_ore
feed "$SC" 100 "$DZ" minecraft:coal_ore
DLINE=$(info "$DC" 100 "$DZ")
SLINE=$(info "$SC" 100 "$DZ")
echo "  fed double crusher: $DLINE"
echo "  fed single crusher: $SLINE"
[ "$(field_of "$DLINE" in0)" = "minecraft:coal_ore x1" ] || [ "$(field_of "$DLINE" out0)" = "minecraft:coal x3" ] \
    || fail "the first coal ore did not land in slot 0: $DLINE"
[ "$(field_of "$DLINE" in1)" = "minecraft:coal_ore x1" ] || [ "$(field_of "$DLINE" out1)" = "minecraft:coal x3" ] \
    || fail "the second coal ore did not land in slot 3: $DLINE"
# 150 ticks at 20 tps; 220 gives both tracks room to finish even if a charge read cost a tick.
ctl wait 220 >/dev/null
DLINE=$(info "$DC" 100 "$DZ")
SLINE=$(info "$SC" 100 "$DZ")
echo "  finished double crusher: $DLINE"
echo "  finished single crusher: $SLINE"
echo "  parsed: d_out0=$(field_of "$DLINE" out0) d_out1=$(field_of "$DLINE" out1) d_in0=$(field_of "$DLINE" in0) d_in1=$(field_of "$DLINE" in1) d_fe=$(energy_of "$DLINE") d_first=$(timer_one_of "$DLINE") d_second=$(timer_two_of "$DLINE") s_out0=$(field_of "$SLINE" out0) s_out1=$(field_of "$SLINE" out1) s_fe=$(energy_of "$SLINE")"
if [ "$SELFTEST" = double ]; then
    [ "$(field_of "$DLINE" out1)" = empty ] || fail "SELFTEST double: the second track filled its output (the real assertion); the flipped assertion 'out1 stays empty' fails, so the real one can fail"
    fail "SELFTEST double: the flipped assertion passed (no second output), so it proves nothing"
fi
[ "$(energy_of "$DLINE")" = 0 ] || fail "two 150-tick operations should spend all 12,000 FE, got $(energy_of "$DLINE"): $DLINE"
[ "$(field_of "$DLINE" out0)" = "minecraft:coal x3" ] || fail "the first track did not make 3 coal: $DLINE"
[ "$(field_of "$DLINE" out1)" = "minecraft:coal x3" ] || fail "the second track did not make 3 coal: $DLINE"
[ "$(field_of "$DLINE" in0)" = empty ] || fail "the first input was not consumed: $DLINE"
[ "$(field_of "$DLINE" in1)" = empty ] || fail "the second input was not consumed: $DLINE"
[ "$(energy_of "$SLINE")" = 0 ] || fail "the single crusher's 100-tick operation should spend 4,000 FE: $SLINE"
[ "$(field_of "$SLINE" out0)" = "minecraft:coal x3" ] || fail "the single crusher did not make 3 coal: $SLINE"
[ "$(field_of "$SLINE" out1)" = empty ] || fail "the single crusher's second output should stay empty: $SLINE"
echo "  both tracks made 3 coal and spent 12,000 FE; one single-crusher input made one output"

# The auto-split button: a fresh Double Crusher, a stack of eight in slot 0 and the harness
# toggle. With no FE the tracks are starved, so only the redistribution can halve the stack.
ctl command "execute in minecraft:overworld run tp @s $(centre "$DC2") 100 $(centre "$((DZ - 2))")" >/dev/null
ctl wait 8
ctl command "item replace entity @s hotbar.0 with minecraft:coal_ore 8" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
ctl look-at-block "$DC2" 100 "$DZ" up >/dev/null
ctl wait 2
ctl interact "$DC2" 100 "$DZ" >/dev/null 2>&1 || true
ctl wait 4
echo "  auto-split rig before the button: $(info "$DC2" 100 "$DZ")"
echo "  button: $(autosplit "$DC2" 100 "$DZ")"
ctl wait 30 >/dev/null
ASLINE=$(info "$DC2" 100 "$DZ")
echo "  auto-split rig after the button: $ASLINE"
echo "  parsed: in0=$(field_of "$ASLINE" in0) in1=$(field_of "$ASLINE" in1)"
[ "$(field_of "$ASLINE" in0)" = "minecraft:coal_ore x4" ] || fail "slot 0 should keep ceil(8/2)=4 after auto-split: $ASLINE"
[ "$(field_of "$ASLINE" in1)" = "minecraft:coal_ore x4" ] || fail "slot 3 should get floor(8/2)=4 after auto-split: $ASLINE"
echo "  the button halved the input stack between the two tracks"

echo "== the Powered Furnace: two smelt tracks, one 30,000 FE buffer (0.2.17) =="
# The artefact (`cd9d9c63`): four slots (input 0 / output 1 / input 2 / output 3), one
# `CustomEnergyStorage(30000, 150, 0)`, 25 FE per tick per track, a fixed 80-tick operation, and
# the *vanilla* smelting table (no custom recipe type, so `LevelRef::recipe_for` matches it).
# Two inputs must make two outputs and spend all 4,000 FE; one input in a second machine makes
# one output and leaves 2,000 FE (the differential). The generator row is cleared first so its
# FE push cannot pay for this machine's work.
PF=0; PF_ONE=5; PF_SPLIT=10; PFZ=-4
ctl command "fill -2 100 -5 18 100 -5 minecraft:air" >/dev/null
ctl command "fill -2 100 $PFZ 24 100 $PFZ minecraft:air" >/dev/null
ctl wait 8
ctl command "setblock $PF 100 $PFZ actuallyadditions:powered_furnace" >/dev/null
ctl command "setblock $PF_ONE 100 $PFZ actuallyadditions:powered_furnace" >/dev/null
ctl command "setblock $PF_SPLIT 100 $PFZ actuallyadditions:powered_furnace" >/dev/null
ctl wait 12
expect_block "$PF" 100 "$PFZ" actuallyadditions:powered_furnace
expect_block "$PF_ONE" 100 "$PFZ" actuallyadditions:powered_furnace
# `/charge` inserts at most 150 FE per call (64 calls a command), so one command reaches 4,000.
charge "$PF" 100 "$PFZ" 4000 >/dev/null
charge "$PF_ONE" 100 "$PFZ" 4000 >/dev/null
echo "  charged furnace: $(info "$PF" 100 "$PFZ")"
echo "  charged one-input furnace: $(info "$PF_ONE" 100 "$PFZ")"
# Two right clicks fill inputs 0 and 2 (the empty one first); the second furnace gets one.
feed "$PF" 100 "$PFZ" minecraft:raw_iron
feed "$PF" 100 "$PFZ" minecraft:raw_iron
feed "$PF_ONE" 100 "$PFZ" minecraft:raw_iron
FLINE=$(info "$PF" 100 "$PFZ")
F1LINE=$(info "$PF_ONE" 100 "$PFZ")
echo "  fed furnace: $FLINE"
echo "  fed one-input furnace: $F1LINE"
# Two right clicks plus an `info` poll cost ~160 ticks here, so the first track may already
# have finished by the time this line arrives: slot 0 is then empty and out0 holds its ingot.
# Assert the input *or* its product, not the transient pre-smelt state.
[ "$(field_of "$FLINE" in0)" = "minecraft:raw_iron x1" ] || [ "$(field_of "$FLINE" out0)" = "minecraft:iron_ingot x1" ] || fail "the first input never entered slot 0: $FLINE"
[ "$(field_of "$FLINE" in1)" = "minecraft:raw_iron x1" ] || [ "$(field_of "$FLINE" out1)" = "minecraft:iron_ingot x1" ] || fail "the second input never entered slot 2: $FLINE"
[ "$(field_of "$F1LINE" in0)" = "minecraft:raw_iron x1" ] || [ "$(field_of "$F1LINE" out0)" = "minecraft:iron_ingot x1" ] || fail "the differential input never entered slot 0: $F1LINE"
# 80 ticks at 20 tps; 120 leaves room for the second input fed ~19 ticks after the first.
ctl wait 120 >/dev/null
FLINE=$(info "$PF" 100 "$PFZ")
F1LINE=$(info "$PF_ONE" 100 "$PFZ")
echo "  finished furnace: $FLINE"
echo "  finished one-input furnace: $F1LINE"
echo "  parsed: p_out0=$(field_of "$FLINE" out0) p_out1=$(field_of "$FLINE" out1) p_in0=$(field_of "$FLINE" in0) p_in1=$(field_of "$FLINE" in1) p_fe=$(energy_of "$FLINE") s_out0=$(field_of "$F1LINE" out0) s_out1=$(field_of "$F1LINE" out1) s_fe=$(energy_of "$F1LINE")"
if [ "$SELFTEST" = furnace ]; then
    [ "$(field_of "$FLINE" out1)" = empty ] || fail "SELFTEST furnace: the second smelt track filled its output (the real assertion); the flipped assertion 'out1 stays empty' fails, so the real one can fail"
    fail "SELFTEST furnace: the flipped assertion passed (no second output), so it proves nothing"
fi
[ "$(energy_of "$FLINE")" = 0 ] || fail "two 80-tick smelts should spend all 4,000 FE, got $(energy_of "$FLINE"): $FLINE"
[ "$(field_of "$FLINE" out0)" = "minecraft:iron_ingot x1" ] || fail "the first track did not smelt one ingot: $FLINE"
[ "$(field_of "$FLINE" out1)" = "minecraft:iron_ingot x1" ] || fail "the second track did not smelt one ingot: $FLINE"
[ "$(field_of "$FLINE" in0)" = empty ] || fail "the first raw iron was not consumed: $FLINE"
[ "$(field_of "$FLINE" in1)" = empty ] || fail "the second raw iron was not consumed: $FLINE"
[ "$(energy_of "$F1LINE")" = 2000 ] || fail "one 80-tick smelt should spend 2,000 FE of 4,000, got $(energy_of "$F1LINE"): $F1LINE"
[ "$(field_of "$F1LINE" out0)" = "minecraft:iron_ingot x1" ] || fail "the one-input furnace did not smelt one ingot: $F1LINE"
[ "$(field_of "$F1LINE" out1)" = empty ] || fail "the one-input furnace's second output should stay empty: $F1LINE"
echo "  both tracks made one ingot and spent 4,000 FE; one input made one ingot and spent 2,000"

# The auto-split button uses slots 0 and 2 here (the Double Crusher uses 0 and 3). Uncharged,
# so the smelt tracks cannot consume the stack and only the redistribution can change it.
ctl command "execute in minecraft:overworld run tp @s $(centre "$PF_SPLIT") 100 $(centre "$((PFZ - 2))")" >/dev/null
ctl wait 8
ctl command "item replace entity @s hotbar.0 with minecraft:raw_iron 8" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 3
ctl look-at-block "$PF_SPLIT" 100 "$PFZ" up >/dev/null
ctl wait 2
ctl interact "$PF_SPLIT" 100 "$PFZ" >/dev/null 2>&1 || true
ctl wait 4
echo "  auto-split rig before the button: $(info "$PF_SPLIT" 100 "$PFZ")"
echo "  button: $(furnace_autosplit "$PF_SPLIT" 100 "$PFZ")"
ctl wait 30 >/dev/null
FSLINE=$(info "$PF_SPLIT" 100 "$PFZ")
echo "  auto-split rig after the button: $FSLINE"
echo "  parsed: in0=$(field_of "$FSLINE" in0) in1=$(field_of "$FSLINE" in1)"
[ "$(field_of "$FSLINE" in0)" = "minecraft:raw_iron x4" ] || fail "slot 0 should keep ceil(8/2)=4 after auto-split: $FSLINE"
[ "$(field_of "$FSLINE" in1)" = "minecraft:raw_iron x4" ] || fail "slot 2 should get floor(8/2)=4 after auto-split: $FSLINE"
echo "  the button halved the input between the Powered Furnace's two tracks"

echo "== the Canola Press: one 40,000 FE buffer and a drain-only 2,000 mB tank (0.2.18) =="
# The artefact (`cd9d9c63`): one input slot, `CustomEnergyStorage(40000, 100, 0)`, one
# `OutputOnlyFluidTank(2000)`, 35 FE/tick for 30 ticks, and the `actuallyadditions:pressing`
# recipe `actuallyadditions:canola -> 80 mB actuallyadditions:canola_oil`. Two inputs spend
# 2,100 FE and make 160 mB; one input spends 1,050 and makes 80 mB; an uncharged press makes
# nothing and keeps its input. The generator row is cleared so its push cannot pay for this.
PR=0; PR_ONE=5; PR_NONE=10; PRZ=-3
ctl command "fill -2 100 -5 24 100 -5 minecraft:air" >/dev/null
ctl command "fill -2 100 $PRZ 24 100 $PRZ minecraft:air" >/dev/null
ctl wait 8
for at in "$PR" "$PR_ONE" "$PR_NONE"; do
    ctl command "setblock $at 100 $PRZ actuallyadditions:canola_press" >/dev/null
done
ctl wait 12
for at in "$PR" "$PR_ONE" "$PR_NONE"; do
    expect_block "$at" 100 "$PRZ" actuallyadditions:canola_press
done
# `/charge` inserts at most 100 FE per call, so 21 calls reach 2,100 FE.
charge "$PR" 100 "$PRZ" 2100 >/dev/null
charge "$PR_ONE" 100 "$PRZ" 2100 >/dev/null
echo "  charged press: $(info "$PR" 100 "$PRZ")"
feed "$PR" 100 "$PRZ" actuallyadditions:canola
feed "$PR" 100 "$PRZ" actuallyadditions:canola
feed "$PR_ONE" 100 "$PRZ" actuallyadditions:canola
feed "$PR_NONE" 100 "$PRZ" actuallyadditions:canola
PLINE=$(info "$PR" 100 "$PRZ")
P1LINE=$(info "$PR_ONE" 100 "$PRZ")
PNLINE=$(info "$PR_NONE" 100 "$PRZ")
echo "  fed press: $PLINE"
# Two right clicks plus an `info` poll cost ~200 ticks here, so both inputs may already have
# become oil: accept the input or any oil here; the final state below is the real proof.
if [ "$(tank_of "$PLINE")" = empty ] && [ "$(field_of "$PLINE" input)" != "actuallyadditions:canola x1" ]; then
    fail "the canola never entered slot 0: $PLINE"
fi
# 30 ticks an operation; 100 gives both inputs room to finish.
ctl wait 100 >/dev/null
PLINE=$(info "$PR" 100 "$PRZ")
P1LINE=$(info "$PR_ONE" 100 "$PRZ")
PNLINE=$(info "$PR_NONE" 100 "$PRZ")
echo "  finished press: $PLINE"
echo "  finished one-input press: $P1LINE"
echo "  uncharged press: $PNLINE"
echo "  parsed: p_tank=$(tank_of "$PLINE") p_fe=$(energy_of "$PLINE") p_in=$(field_of "$PLINE" input) s_tank=$(tank_of "$P1LINE") s_fe=$(energy_of "$P1LINE") n_tank=$(tank_of "$PNLINE") n_fe=$(energy_of "$PNLINE")"
if [ "$SELFTEST" = press ]; then
    [ "$(tank_of "$PLINE")" = empty ] || fail "SELFTEST press: the press filled its tank (the real assertion); the flipped assertion 'the tank stays empty' fails, so the real one can fail"
    fail "SELFTEST press: the flipped assertion passed (no oil), so it proves nothing"
fi
[ "$(tank_of "$PLINE")" = "actuallyadditions:canola_oil x160" ] || fail "two 30-tick presses should make 160 mB of oil, got '$(tank_of "$PLINE")': $PLINE"
[ "$(energy_of "$PLINE")" = 0 ] || fail "two 30-tick presses should spend all 2,100 FE, got $(energy_of "$PLINE"): $PLINE"
[ "$(field_of "$PLINE" input)" = empty ] || fail "both canola inputs were not consumed: $PLINE"
[ "$(tank_of "$P1LINE")" = "actuallyadditions:canola_oil x80" ] || fail "one press should make 80 mB of oil, got '$(tank_of "$P1LINE")': $P1LINE"
[ "$(energy_of "$P1LINE")" = 1050 ] || fail "one press should spend 1,050 FE of 2,100, got $(energy_of "$P1LINE"): $P1LINE"
[ "$(tank_of "$PNLINE")" = empty ] || fail "an uncharged press made oil: $PNLINE"
[ "$(energy_of "$PNLINE")" = 0 ] || fail "an uncharged press spent FE: $PNLINE"
[ "$(field_of "$PNLINE" input)" = "actuallyadditions:canola x1" ] || fail "the uncharged press did not keep its input: $PNLINE"
echo "  two inputs made 160 mB of canola oil and spent 2,100 FE; one made 80 mB and spent 1,050; an uncharged press made nothing"

echo "== the Coffee Machine: water-only fill tank, cache and a 500-tick brew (0.2.19, start gate 0.2.21) =="
# The artefact (`cd9d9c63`): beans → 2 cache each (max 300), an empty cup in slot 1, a fill-only
# 4,000 mB tank whose isFluidValid is `Fluids.WATER`, 150 FE/tick for 500 ticks and 500 mB of
# water per cup. Five machines: a brewed cup, one with no water, one with lava, a fresh one
# that only proves the tank can be filled, and one fully fed but unpowered — upstream
# `serverTick` calls `brew()` only when `brewTime > 0 || isRedstonePowered`, so the first
# three stand beside a redstone block and the fifth must never start. The generator row is
# cleared so its FE push cannot pay for any of them, and the row is z=-4 so the right-click
# stand (z=-6.5) stays on the floor.
COF=0; COF_NONE=5; COF_WRONG=10; COF_FRESH=15; COF_OFF=20; COFZ=-4
ctl command "fill -2 100 -5 24 100 -5 minecraft:air" >/dev/null
ctl command "fill -2 100 $COFZ 24 100 $COFZ minecraft:air" >/dev/null
ctl wait 8
for at in "$COF" "$COF_NONE" "$COF_WRONG" "$COF_FRESH" "$COF_OFF"; do
    ctl command "setblock $at 100 $COFZ actuallyadditions:coffee_machine" >/dev/null
done
ctl wait 12
for at in "$COF" "$COF_NONE" "$COF_WRONG" "$COF_FRESH" "$COF_OFF"; do
    expect_block "$at" 100 "$COFZ" actuallyadditions:coffee_machine
done
# The neighbour signal that lets `brew()` start (`isRedstonePowered`): a redstone block on
# the +x side of the brewed, no-water and lava machines — and deliberately not of COF_OFF.
for at in "$COF" "$COF_NONE" "$COF_WRONG"; do
    ctl command "setblock $((at + 1)) 100 $COFZ minecraft:redstone_block" >/dev/null
done
ctl wait 6
for at in "$COF" "$COF_NONE" "$COF_WRONG"; do
    expect_block "$((at + 1))" 100 "$COFZ" minecraft:redstone_block
done
# 500 ticks x 150 FE = 75,000 FE. One harness charge inserts at most 64 x 250 = 16,000, so five
# calls reach the target (a full buffer takes no more). All four fed machines are charged; the
# fresh one is deliberately left at 0.
for i in 1 2 3 4 5; do
    charge "$COF" 100 "$COFZ" 75000 >/dev/null
    charge "$COF_NONE" 100 "$COFZ" 75000 >/dev/null
    charge "$COF_WRONG" 100 "$COFZ" 75000 >/dev/null
    charge "$COF_OFF" 100 "$COFZ" 75000 >/dev/null
done
echo "  charged coffee machines: $(info "$COF" 100 "$COFZ")"
# Seed the fill-only tanks through the real fluid capability (a bucket empty takes this route).
# The brewed machine gets 1,000 mB of water, the wrong-fluid one gets lava; the unfilled one gets
# nothing. The fresh one gets water but no beans, cup or FE, so it proves nothing was assumed.
fill "$COF" 100 "$COFZ" minecraft:water 1000
FILL_LINE=$(info "$COF" 100 "$COFZ")
echo "  filled: $FILL_LINE"
[ "$(coffee_water_of "$FILL_LINE")" = "minecraft:water x1000" ] || fail "the water insert did not fill the tank: $FILL_LINE"
fill "$COF_WRONG" 100 "$COFZ" minecraft:lava 1000 >/dev/null
fill "$COF_OFF" 100 "$COFZ" minecraft:water 1000 >/dev/null
# 18 beans give 36 cache points (>= 35 for one cup). One feed inserts the whole stack.
feed "$COF" 100 "$COFZ" actuallyadditions:coffee_beans 18
feed "$COF_NONE" 100 "$COFZ" actuallyadditions:coffee_beans 18
feed "$COF_WRONG" 100 "$COFZ" actuallyadditions:coffee_beans 18
feed "$COF_OFF" 100 "$COFZ" actuallyadditions:coffee_beans 18
feed "$COF" 100 "$COFZ" actuallyadditions:empty_cup 1
feed "$COF_NONE" 100 "$COFZ" actuallyadditions:empty_cup 1
feed "$COF_WRONG" 100 "$COFZ" actuallyadditions:empty_cup 1
feed "$COF_OFF" 100 "$COFZ" actuallyadditions:empty_cup 1
CFED=$(info "$COF" 100 "$COFZ")
echo "  fed: $CFED"
# 18 ticks to turn the beans into cache, then 500 ticks to brew; 700 gives room for the polls.
ctl wait 200 >/dev/null
ctl wait 200 >/dev/null
ctl wait 300 >/dev/null
CLINE=$(info "$COF" 100 "$COFZ")
CNLINE=$(info "$COF_NONE" 100 "$COFZ")
CWLINE=$(info "$COF_WRONG" 100 "$COFZ")
CFLINE=$(info "$COF_FRESH" 100 "$COFZ")
COFFLINE=$(info "$COF_OFF" 100 "$COFZ")
echo "  brewed: $CLINE"
echo "  no water: $CNLINE"
echo "  lava (wrong fluid): $CWLINE"
echo "  fresh (no beans/cup/FE): $CFLINE"
echo "  unpowered (fed, water, FE, no signal): $COFFLINE"
echo "  parsed: output=$(field_of "$CLINE" output) water=$(coffee_water_of "$CLINE") fe=$(energy_of "$CLINE") | none=$(field_of "$CNLINE" output) | lava=$(field_of "$CWLINE" output) | fresh=$(field_of "$CFLINE" output) | off=$(field_of "$COFFLINE" output)"
if [ "$SELFTEST" = coffee ]; then
    [ "$(field_of "$CLINE" output)" = empty ] || fail "SELFTEST coffee: the machine brewed a cup (the real assertion); the flipped assertion 'the output stays empty' fails, so the real one can fail"
    fail "SELFTEST coffee: the flipped assertion passed (no cup), so it proves nothing"
fi
[ "$(field_of "$CLINE" output)" = "actuallyadditions:coffee_cup x1" ] || fail "a water-filled, charged coffee machine should brew one cup, got '$(field_of "$CLINE" output)': $CLINE"
[ "$(coffee_water_of "$CLINE")" = "minecraft:water x500" ] || fail "one cup should spend 500 mB of water, got '$(coffee_water_of "$CLINE")': $CLINE"
[ "$(energy_of "$CLINE")" = 0 ] || fail "500 ticks x 150 FE should spend the whole buffer, got $(energy_of "$CLINE"): $CLINE"
[ "$(field_of "$CNLINE" output)" = empty ] || fail "a coffee machine with no water brewed a cup: $CNLINE"
[ "$(energy_of "$CNLINE")" = 75000 ] || fail "a coffee machine with no water spent FE: $CNLINE"
[ "$(field_of "$CWLINE" output)" = empty ] || fail "a coffee machine filled with lava brewed a cup: $CWLINE"
[ "$(energy_of "$CWLINE")" = 75000 ] || fail "a coffee machine filled with lava spent FE: $CWLINE"
[ "$(field_of "$CFLINE" output)" = empty ] || fail "a fresh coffee machine brewed a cup: $CFLINE"
[ "$(field_of "$COFFLINE" output)" = empty ] || fail "an unpowered coffee machine brewed a cup (upstream starts only on a signal or a running brew): $COFFLINE"
[ "$(energy_of "$COFFLINE")" = 75000 ] || fail "an unpowered coffee machine spent FE: $COFFLINE"
[ "$(coffee_water_of "$COFFLINE")" = "minecraft:water x1000" ] || fail "an unpowered coffee machine spent water: $COFFLINE"
echo "  one cup was brewed from beans, water and 75,000 FE under a neighbour signal; 500 mB of water and all FE were spent; no-water, lava, fresh and unpowered machines stayed empty and spent nothing"

# ---------------------------------------------------------------------------
# (0.2.20) The Empowerer: one base slot, no buffer of its own, and four stands three blocks out
# that each pay energy_per_stand/time FE per tick.
#
# Upstream `TileEntityEmpowerer`: the machine reads the four `TileEntityDisplayStand`s at
# `Direction.from2DDataValue(0..=3)` three blocks away (south, west, north, east), matches the
# jar's `actuallyadditions:empowering` recipe against the base and the four modifiers, requires
# every stand to hold `energy_per_stand / time` FE, and at the recipe's time replaces the base
# with the output while each stand loses one modifier. The carried recipe is a Restonia Crystal
# plus red dye, a nether brick, redstone dust and a brick -> an Empowered Restonia Crystal, 5,000
# FE per stand over 50 ticks (100 FE/tick each, 20,000 FE in total).
#
# This package now ships the Display Stand as its own block (slice 48): a stand is
# `actuallyadditions:display_stand` three blocks out, charged through its declared
# `horizon:energy` capability - the same route a cable uses, and the block upstream's
# `getNearbyStands` reads (`instanceof TileEntityDisplayStand`). The row is z=-8 so the
# right-click stand (z=-6.5) reaches the machine.
EMPZ=-8; EMPX=0
ctl command "fill -12 99 -15 20 99 0 minecraft:stone" >/dev/null
ctl command "fill -12 100 -15 20 106 0 minecraft:air" >/dev/null
ctl wait 6
# The machine and its four stands, in direction order: south (+z), west (-x), north (-z), east (+x).
ctl command "setblock $EMPX 100 $EMPZ actuallyadditions:empowerer" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ+3)) actuallyadditions:display_stand" >/dev/null
ctl command "setblock $((EMPX-3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ-3)) actuallyadditions:display_stand" >/dev/null
ctl command "setblock $((EMPX+3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
ctl wait 8
echo "  empowerer placed: $(info $EMPX 100 $EMPZ)"

# The base item on the machine (upstream's `getMaxStackSize` is 1).
feed $EMPX 100 $EMPZ actuallyadditions:restonia_crystal 1
# The four modifiers on the four stands, one each.
feed $EMPX 100 $((EMPZ+3)) minecraft:brick 1
feed $((EMPX-3)) 100 $EMPZ minecraft:nether_brick 1
feed $EMPX 100 $((EMPZ-3)) minecraft:redstone 1
feed $((EMPX+3)) 100 $EMPZ minecraft:red_dye 1
EMP_BASE=$(info $EMPX 100 $EMPZ)
echo "  empowerer loaded: $EMP_BASE"
case "$EMP_BASE" in
    *"actuallyadditions:restonia_crystal x1"*) ;;
    *) fail "the empowerer did not take its base item: $EMP_BASE" ;;
esac
case "$EMP_BASE" in
    *"stands [minecraft:brick, minecraft:nether_brick, minecraft:redstone, minecraft:red_dye]"*) ;;
    *) fail "the four stands do not read their modifier items: $EMP_BASE" ;;
esac
# Starved: no stand holds FE, so nothing progresses and the timer stays 0.
ctl wait 20
EMP_STARVED=$(info $EMPX 100 $EMPZ)
echo "  empowerer unpowered: $EMP_STARVED"
case "$EMP_STARVED" in
    *"progress 0/"*) ;;
    *) fail "an unpowered empowerer advanced its timer: $EMP_STARVED" ;;
esac
case "$EMP_STARVED" in
    *": actuallyadditions:empowered_restonia_crystal x1"*) fail "an unpowered empowerer produced its output: $EMP_STARVED" ;;
    *) ;;
esac

# charge_stands and take are defined with the other helpers beside `charge()`
# (the Palis phase runs before this section under SELFTEST=empower).

# The differential: one ring item wrong (blue dye on the east stand, where red dye
# belongs). Every stand is charged anyway: no recipe matches, so no stand may be
# drained and no output may appear, and the four modifier items stay in their stands.
take $((EMPX+3)) 100 $EMPZ
feed $((EMPX+3)) 100 $EMPZ minecraft:blue_dye 1
charge_stands
ctl wait 100 >/dev/null
EMP_WRONG=$(info $EMPX 100 $EMPZ)
echo "  empowerer with the wrong ring item: $EMP_WRONG"
case "$EMP_WRONG" in
    *"stands [minecraft:brick, minecraft:nether_brick, minecraft:redstone, minecraft:blue_dye]"*) ;;
    *) fail "the wrong ring item did not sit on its stand (or a modifier was lost): $EMP_WRONG" ;;
esac
case "$EMP_WRONG" in
    *"progress 0/"*) ;;
    *) fail "a wrong ring item still advanced the timer: $EMP_WRONG" ;;
esac
case "$EMP_WRONG" in
    *": actuallyadditions:empowered_restonia_crystal x1"*) fail "a wrong ring item still made the output: $EMP_WRONG" ;;
    *) ;;
esac
# Put the right modifier back (take the blue dye, feed the red one); the stands keep
# the FE the failed match did not spend.
take $((EMPX+3)) 100 $EMPZ
feed $((EMPX+3)) 100 $EMPZ minecraft:red_dye 1
charge_stands
# 50 ticks of work; 200 gives room for the polls.
ctl wait 100 >/dev/null
ctl wait 100 >/dev/null
EMP_DONE=$(info $EMPX 100 $EMPZ)
echo "  empowerer finished: $EMP_DONE"
case "$EMP_DONE" in
    *"actuallyadditions:empowered_restonia_crystal x1"*) ;;
    *) fail "a powered, loaded empowerer should produce one empowered crystal: $EMP_DONE" ;;
esac
# Each stand lost exactly one modifier and the machine cleared its timer.
case "$EMP_DONE" in
    *"stands [empty, empty, empty, empty]"*) ;;
    *) fail "the finished recipe did not consume one modifier from each stand: $EMP_DONE" ;;
esac
echo "  one empowered crystal was crafted from a restonia crystal and four modifiers; every stand was drained and lost its item; an unpowered machine stayed at progress 0"

# (0.2.50) The Enori row on the same rig: an Enori Crystal plus gray dye (#c:dyes/gray),
# a snowball, a stone button and a cobblestone (#c:cobblestones) -> one Empowered Enori
# Crystal. The machine AND the four stands are cleared to air and placed again: the
# Restonia run left its output in the machine and ~3,000 FE in every stand, and a stand
# with FE lets the enori recipe tick to completion while the differential swaps its ring
# item (measured: progress 32/50 on load, finished mid-swap). Fresh stands start at 0 FE,
# exactly as the Restonia phase starts.
ctl command "setblock $EMPX 100 $EMPZ minecraft:air" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ+3)) minecraft:air" >/dev/null
ctl command "setblock $((EMPX-3)) 100 $EMPZ minecraft:air" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ-3)) minecraft:air" >/dev/null
ctl command "setblock $((EMPX+3)) 100 $EMPZ minecraft:air" >/dev/null
ctl wait 4
ctl command "setblock $EMPX 100 $EMPZ actuallyadditions:empowerer" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ+3)) actuallyadditions:display_stand" >/dev/null
ctl command "setblock $((EMPX-3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ-3)) actuallyadditions:display_stand" >/dev/null
ctl command "setblock $((EMPX+3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
ctl wait 8
feed $EMPX 100 $EMPZ actuallyadditions:enori_crystal 1
feed $EMPX 100 $((EMPZ+3)) minecraft:gray_dye 1
feed $((EMPX-3)) 100 $EMPZ minecraft:snowball 1
feed_slot $EMPX 100 $((EMPZ-3)) minecraft:stone_button 1
feed $((EMPX+3)) 100 $EMPZ minecraft:mossy_cobblestone 1
EMP_ENORI=$(info $EMPX 100 $EMPZ)
echo "  enori empowerer loaded: $EMP_ENORI"
case "$EMP_ENORI" in
    *"actuallyadditions:enori_crystal x1"*) ;;
    *) fail "the empowerer did not take the enori base item: $EMP_ENORI" ;;
esac
case "$EMP_ENORI" in
    *"stands [minecraft:gray_dye, minecraft:snowball, minecraft:stone_button, minecraft:mossy_cobblestone]"*) ;;
    *) fail "the four stands do not read the enori modifiers: $EMP_ENORI" ;;
esac
# Fresh stands hold no FE, so the matched recipe may not have advanced yet - the same
# unpowered state the Restonia phase asserts. A non-zero timer here means a stand kept FE.
case "$EMP_ENORI" in
    *"progress 0/"*) ;;
    *) fail "the enori recipe advanced before the differential (a stand kept FE): $EMP_ENORI" ;;
esac
# The differential: a stick where the cobblestone belongs (the east stand - the
# same stand the Restonia differential swaps, whose take position is proven).
# No row matches, so the timer stays 0, no output appears, the four modifiers
# stay and no stand is drained.
take $((EMPX+3)) 100 $EMPZ
feed $((EMPX+3)) 100 $EMPZ minecraft:stick 1
charge_stands
ctl wait 100 >/dev/null
EMP_ENORI_WRONG=$(info $EMPX 100 $EMPZ)
echo "  enori empowerer with the wrong ring item: $EMP_ENORI_WRONG"
case "$EMP_ENORI_WRONG" in
    *"stands [minecraft:gray_dye, minecraft:snowball, minecraft:stone_button, minecraft:stick]"*) ;;
    *) fail "the wrong ring item did not sit on its stand (or a modifier was lost): $EMP_ENORI_WRONG" ;;
esac
case "$EMP_ENORI_WRONG" in
    *"progress 0/"*) ;;
    *) fail "a wrong ring item still advanced the enori timer: $EMP_ENORI_WRONG" ;;
esac
case "$EMP_ENORI_WRONG" in
    *": actuallyadditions:empowered_enori_crystal x1"*) fail "a wrong ring item still made the enori output: $EMP_ENORI_WRONG" ;;
    *) ;;
esac
# Put the cobblestone back; the stands keep the FE the failed match did not spend.
take $((EMPX+3)) 100 $EMPZ
feed $((EMPX+3)) 100 $EMPZ minecraft:mossy_cobblestone 1
charge_stands
ctl wait 100 >/dev/null
ctl wait 100 >/dev/null
EMP_ENORI_DONE=$(info $EMPX 100 $EMPZ)
echo "  enori empowerer finished: $EMP_ENORI_DONE"
case "$EMP_ENORI_DONE" in
    *"actuallyadditions:empowered_enori_crystal x1"*) ;;
    *) fail "a powered, loaded empowerer should produce one empowered enori crystal: $EMP_ENORI_DONE" ;;
esac
case "$EMP_ENORI_DONE" in
    *"stands [empty, empty, empty, empty]"*) ;;
    *) fail "the finished enori recipe did not consume one modifier from each stand: $EMP_ENORI_DONE" ;;
esac
echo "  one empowered enori crystal was crafted from an enori crystal and four modifiers (a cobblestone tag member among them); every stand was drained and lost its item"
# The item as an item: give it and read it back.
ctl command "clear @s" >/dev/null
ctl give actuallyadditions:empowered_enori_crystal 1 >/dev/null
ctl wait 4
ENORI_HELD=$(ctl inventory | jq -r '.held.item // empty')
echo "  the empowered enori crystal item: $ENORI_HELD"
[ "$ENORI_HELD" = "actuallyadditions:empowered_enori_crystal" ] || fail "the empowered enori crystal item did not read back: $ENORI_HELD"

# (0.2.51) The Diamatine row - the first carried row whose modifiers repeat (two clay
# balls). Same fresh rig as the enori phase: air everywhere, place again, so every
# stand starts at 0 FE and the differential cannot race a running recipe.
ctl command "setblock $EMPX 100 $EMPZ minecraft:air" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ+3)) minecraft:air" >/dev/null
ctl command "setblock $((EMPX-3)) 100 $EMPZ minecraft:air" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ-3)) minecraft:air" >/dev/null
ctl command "setblock $((EMPX+3)) 100 $EMPZ minecraft:air" >/dev/null
ctl wait 4
ctl command "setblock $EMPX 100 $EMPZ actuallyadditions:empowerer" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ+3)) actuallyadditions:display_stand" >/dev/null
ctl command "setblock $((EMPX-3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ-3)) actuallyadditions:display_stand" >/dev/null
ctl command "setblock $((EMPX+3)) 100 $EMPZ actuallyadditions:display_stand" >/dev/null
ctl wait 8
feed $EMPX 100 $EMPZ actuallyadditions:diamatine_crystal 1
feed $EMPX 100 $((EMPZ+3)) minecraft:light_blue_dye 1
feed $((EMPX-3)) 100 $EMPZ minecraft:clay_ball 1
feed $EMPX 100 $((EMPZ-3)) minecraft:clay_ball 1
feed_slot $((EMPX+3)) 100 $EMPZ minecraft:clay 1
EMP_DIA=$(info $EMPX 100 $EMPZ)
echo "  diamatine empowerer loaded: $EMP_DIA"
case "$EMP_DIA" in
    *"actuallyadditions:diamatine_crystal x1"*) ;;
    *) fail "the empowerer did not take the diamatine base item: $EMP_DIA" ;;
esac
case "$EMP_DIA" in
    *"stands [minecraft:light_blue_dye, minecraft:clay_ball, minecraft:clay_ball, minecraft:clay]"*) ;;
    *) fail "the four stands do not read the diamatine modifiers: $EMP_DIA" ;;
esac
case "$EMP_DIA" in
    *"progress 0/"*) ;;
    *) fail "the diamatine recipe advanced before the differential (a stand kept FE): $EMP_DIA" ;;
esac
# The differential proves the *repeated* modifier: one clay ball becomes a stick,
# so only one stand holds the item two modifier slots need. The matcher claims one
# slot per stand, so the second clay slot stays unclaimed and no row matches: the
# timer stays 0, no output appears, the remaining modifiers stay, no FE is spent.
take $EMPX 100 $((EMPZ-3))
feed $EMPX 100 $((EMPZ-3)) minecraft:stick 1
charge_stands
ctl wait 100 >/dev/null
EMP_DIA_WRONG=$(info $EMPX 100 $EMPZ)
echo "  diamatine empowerer with one clay ball swapped: $EMP_DIA_WRONG"
case "$EMP_DIA_WRONG" in
    *"stands [minecraft:light_blue_dye, minecraft:clay_ball, minecraft:stick, minecraft:clay]"*) ;;
    *) fail "the swapped ring item did not sit on its stand (or a modifier was lost): $EMP_DIA_WRONG" ;;
esac
case "$EMP_DIA_WRONG" in
    *"progress 0/"*) ;;
    *) fail "a ring with one clay ball still advanced the diamatine timer: $EMP_DIA_WRONG" ;;
esac
case "$EMP_DIA_WRONG" in
    *": actuallyadditions:empowered_diamatine_crystal x1"*) fail "a ring with one clay ball still made the diamatine output: $EMP_DIA_WRONG" ;;
    *) ;;
esac
# Put the clay ball back; the stands keep the FE the failed match did not spend.
take $EMPX 100 $((EMPZ-3))
feed $EMPX 100 $((EMPZ-3)) minecraft:clay_ball 1
charge_stands
ctl wait 100 >/dev/null
ctl wait 100 >/dev/null
EMP_DIA_DONE=$(info $EMPX 100 $EMPZ)
echo "  diamatine empowerer finished: $EMP_DIA_DONE"
case "$EMP_DIA_DONE" in
    *"actuallyadditions:empowered_diamatine_crystal x1"*) ;;
    *) fail "a powered, loaded empowerer should produce one empowered diamatine crystal: $EMP_DIA_DONE" ;;
esac
case "$EMP_DIA_DONE" in
    *"stands [empty, empty, empty, empty]"*) ;;
    *) fail "the finished diamatine recipe did not consume one modifier from each stand: $EMP_DIA_DONE" ;;
esac
echo "  one empowered diamatine crystal was crafted from a diamatine crystal and four modifiers (two of them the same clay ball); every stand was drained and lost its item"
ctl command "clear @s" >/dev/null
ctl give actuallyadditions:empowered_diamatine_crystal 1 >/dev/null
ctl wait 4
DIAMATINE_HELD=$(ctl inventory | jq -r '.held.item // empty')
echo "  the empowered diamatine crystal item: $DIAMATINE_HELD"
[ "$DIAMATINE_HELD" = "actuallyadditions:empowered_diamatine_crystal" ] || fail "the empowered diamatine crystal item did not read back: $DIAMATINE_HELD"

# (0.2.52) The Palis row - the first carried row whose SAME modifier repeats in
# three slots (three prismarine shards). The rig, its differential and its
# SELFTEST=empower inversion live in `palis_empowerer_phase` (defined with the
# helpers near `charge()` because the inversion runs it early - see the hook
# after the arena).
[ "$SELFTEST" = empower ] || palis_empowerer_phase
[ "$SELFTEST" = empower ] || emeradic_empowerer_phase
[ "$SELFTEST" = empower ] || void_empowerer_phase

# The Display Stand as an item (0.2.49): the block above was placed by setblock; its
# item comes from the block declaration and is give-able like any carried item.
ctl command "clear @s" >/dev/null
ctl give actuallyadditions:display_stand 1 >/dev/null
ctl wait 4
STAND_HELD=$(ctl inventory | jq -r '.held.item // empty')
echo "  the display stand item: $STAND_HELD"
[ "$STAND_HELD" = "actuallyadditions:display_stand" ] \
    || fail "the display stand item did not arrive in the hand: $STAND_HELD"
ctl command "clear @s" >/dev/null

echo "== the Fermenting Barrel: 80 mB of canola oil becomes 80 mB refined in 100 ticks (0.2.22) =="
# The artefact (`cd9d9c63`): two 2,000 mB tanks (input fills only with a fermenting recipe's
# fluid, output drains), no slots, no FE, and the one carried recipe
# `actuallyadditions:refined_canola`: 80 mB canola oil -> 80 mB refined canola oil in 100
# ticks. At pin 11cd443 the `horizon:fluids` handler takes mod fluids into a mod block's
# tanks (`game_holds`), so the input seeds through the real capability. Three barrels: a
# seeded one, an unseeded differential, and one seeded with water (wrong fluid).
FB=0; FB_NONE=5; FB_WRONG=10; FBZ=-12
ctl command "fill -2 100 $FBZ 24 100 $FBZ minecraft:air" >/dev/null
ctl wait 8
for at in "$FB" "$FB_NONE" "$FB_WRONG"; do
    ctl command "setblock $at 100 $FBZ actuallyadditions:fermenting_barrel" >/dev/null
done
ctl wait 12
for at in "$FB" "$FB_NONE" "$FB_WRONG"; do
    expect_block "$at" 100 "$FBZ" actuallyadditions:fermenting_barrel
done
fill "$FB" 100 "$FBZ" actuallyadditions:canola_oil 80
FBFILL=$(info "$FB" 100 "$FBZ")
echo "  seeded: $FBFILL"
[ "$(barrel_in_of "$FBFILL")" = "actuallyadditions:canola_oil x80" ] || fail "the canola oil insert did not seed the input tank: $FBFILL"
fill "$FB_WRONG" 100 "$FBZ" minecraft:water 80 >/dev/null
# 100 ticks of fermenting; 200 gives room for the polls.
ctl wait 200 >/dev/null
FBLINE=$(info "$FB" 100 "$FBZ")
FBNLINE=$(info "$FB_NONE" 100 "$FBZ")
FBWLINE=$(info "$FB_WRONG" 100 "$FBZ")
echo "  fermented: $FBLINE"
echo "  unseeded: $FBNLINE"
echo "  wrong fluid: $FBWLINE"
echo "  parsed: out=$(barrel_out_of "$FBLINE") in=$(barrel_in_of "$FBLINE") | none_out=$(barrel_out_of "$FBNLINE") none_in=$(barrel_in_of "$FBNLINE") | wrong_out=$(barrel_out_of "$FBWLINE") wrong_in=$(barrel_in_of "$FBWLINE")"
if [ "$SELFTEST" = ferment ]; then
    [ "$(barrel_out_of "$FBLINE")" = empty ] || fail "SELFTEST ferment: the barrel produced refined oil (the real assertion); the flipped assertion 'the output stays empty' fails, so the real one can fail"
    fail "SELFTEST ferment: the flipped assertion passed (no output), so it proves nothing"
fi
[ "$(barrel_out_of "$FBLINE")" = "actuallyadditions:refined_canola_oil x80" ] || fail "100 ticks should turn 80 mB of canola oil into 80 mB of refined oil, got '$(barrel_out_of "$FBLINE")': $FBLINE"
[ "$(barrel_in_of "$FBLINE")" = empty ] || fail "the fermented input was not spent: $FBLINE"
[ "$(barrel_out_of "$FBNLINE")" = empty ] || fail "an unseeded barrel produced output: $FBNLINE"
[ "$(barrel_in_of "$FBNLINE")" = empty ] || fail "an unseeded barrel gained input: $FBNLINE"
[ "$(barrel_out_of "$FBWLINE")" = empty ] || fail "a water-filled barrel produced output: $FBWLINE"
[ "$(barrel_in_of "$FBWLINE")" = "minecraft:water x80" ] || fail "the wrong-fluid barrel spent its water: $FBWLINE"
echo "  80 mB of canola oil fermented into 80 mB of refined canola oil in 100 ticks with the input spent; unseeded and water-filled barrels stayed inert"

echo "== the Coffee Machine's ingredient slots: a fermented spider eye rides the cup (0.2.23) =="
# The artefact (`cd9d9c63`): slots 3-10 take `coffee_ingredient` items; at the brew finish every
# such slot's recipe adds its effects to the output cup (`MethodHandler.addRecipeEffectToStack`:
# a fermented spider eye -> minecraft:invisibility, 25 s, amplifier 0, max_amplifier 2) and is
# spent only when the merge worked (`TileEntityCoffeeMachine.brew`, `StackUtil.shrinkForContainer`).
# Drinking (`ItemCoffee.finishUsingItem`) applies each stored effect at duration x 20 ticks and
# damages the cup (three drinks to an empty cup). Two machines on a fresh row, fed identically;
# only the eye differs, so the plain machine is the differential.
CI=0; CI_PLAIN=5; CIZ=-20
ctl command "fill -2 99 -23 8 99 -19 minecraft:stone" >/dev/null
ctl command "fill -2 100 -23 8 110 -19 minecraft:air" >/dev/null
ctl command "fill -2 100 $CIZ 8 100 $CIZ minecraft:air" >/dev/null
ctl wait 8
for at in "$CI" "$CI_PLAIN"; do
    ctl command "setblock $at 100 $CIZ actuallyadditions:coffee_machine" >/dev/null
    ctl command "setblock $((at + 1)) 100 $CIZ minecraft:redstone_block" >/dev/null
done
ctl wait 12
for at in "$CI" "$CI_PLAIN"; do
    expect_block "$at" 100 "$CIZ" actuallyadditions:coffee_machine
done
for i in 1 2 3 4 5; do
    charge "$CI" 100 "$CIZ" 75000 >/dev/null
    charge "$CI_PLAIN" 100 "$CIZ" 75000 >/dev/null
done
fill "$CI" 100 "$CIZ" minecraft:water 1000 >/dev/null
fill "$CI_PLAIN" 100 "$CIZ" minecraft:water 1000 >/dev/null
feed "$CI" 100 "$CIZ" actuallyadditions:coffee_beans 18
feed "$CI_PLAIN" 100 "$CIZ" actuallyadditions:coffee_beans 18
feed "$CI" 100 "$CIZ" minecraft:fermented_spider_eye 1
feed "$CI" 100 "$CIZ" actuallyadditions:empty_cup 1
feed "$CI_PLAIN" 100 "$CIZ" actuallyadditions:empty_cup 1
ctl wait 200 >/dev/null
ctl wait 200 >/dev/null
ctl wait 300 >/dev/null
CILINE=$(info "$CI" 100 "$CIZ")
CIPLINE=$(info "$CI_PLAIN" 100 "$CIZ")
echo "  eye machine: $CILINE"
echo "  plain machine: $CIPLINE"
[ "$(field_of "$CILINE" output)" = "actuallyadditions:coffee_cup x1" ] || fail "the eye-fed machine should brew one cup, got '$(field_of "$CILINE" output)': $CILINE"
[ "$(field_of "$CIPLINE" output)" = "actuallyadditions:coffee_cup x1" ] || fail "the plain machine should brew one cup, got '$(field_of "$CIPLINE" output)': $CIPLINE"
# The eye is spent by the brew: its ingredient slot reads empty afterwards.
EMPTY3=$(take_slot "$CI" 100 "$CIZ" 3)
echo "  ingredient slot after brewing: $EMPTY3"
case "$EMPTY3" in
    *"is empty"*) ;;
    *) fail "the fermented spider eye was not spent by the brew: $EMPTY3" ;;
esac
# Empty the hotbar so the taken cup lands in hotbar slot 0 (take inserts slots 0..36 in order),
# then take the eye cup: its readout names the effects it carries.
for s in 0 1 2 3 4 5 6 7 8; do
    ctl command "item replace entity @s hotbar.$s with minecraft:air" >/dev/null
done
ctl wait 4
TAKE_EYE=$(take_slot "$CI" 100 "$CIZ" 2)
echo "  took: $TAKE_EYE"
case "$TAKE_EYE" in
    *"actuallyadditions:coffee_cup x1"*) ;;
    *) fail "taking the eye machine's output should give one coffee cup: $TAKE_EYE" ;;
esac
case "$TAKE_EYE" in
    *"into player slot 0"*) ;;
    *) fail "the taken cup should land in hotbar slot 0 for the drink below: $TAKE_EYE" ;;
esac
EYE_EFFECTS=$(sed -nE 's/.*\(effects ([^)]*)\).*/\1/p' <<<"$TAKE_EYE")
if [ "$SELFTEST" = coffee-ingredient ]; then
    [ "$EYE_EFFECTS" = none ] || fail "SELFTEST coffee-ingredient: the cup carries invisibility (the real assertion); the flipped assertion 'it carries none' fails, so the real one can fail"
    fail "SELFTEST coffee-ingredient: the flipped assertion passed (the cup carries nothing), so it proves nothing"
fi
[ "$EYE_EFFECTS" = "minecraft:invisibility 25s amp0" ] || fail "the brewed cup should carry minecraft:invisibility 25s amp0, got '$EYE_EFFECTS': $TAKE_EYE"
# Drink the eye cup in survival: the 32-tick use applies the stored effect at 25 x 20 = 500 ticks.
ctl command "gamemode survival @s" >/dev/null
ctl command "effect clear @s" >/dev/null
# Aim at the sky, not at the machine: a right click on a block is that block's useItemOn, and
# the cup's own long use starts only on an air click (the pin's use_hand gate).
ctl command "tp @s 2.5 100 -22.5 0 -90" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 4
if ! reply=$(ctl use-item --hold 2); then
    fail "use-item refused the held cup: $reply"
fi
ctl wait 10
EYE_EFF=$(ctl effects)
echo "  effects after drinking the eye cup: $EYE_EFF"
EYE_DUR=$(jq -r '[.effects.active[] | select(.id | contains("invisibility")) | .duration] | first // empty' <<<"$EYE_EFF")
[ -n "$EYE_DUR" ] || fail "drinking the eye cup applied no invisibility: $EYE_EFF"
awk -v d="$EYE_DUR" 'BEGIN { exit !(d > 400 && d <= 500) }' || fail "invisibility should run 25x20=500 ticks (read back $EYE_DUR ticks after the drink): $EYE_EFF"
EYE_AMP=$(jq -r '[.effects.active[] | select(.id | contains("invisibility")) | .amplifier] | first // empty' <<<"$EYE_EFF")
[ "$EYE_AMP" = 0 ] || fail "invisibility should be amplifier 0, got '$EYE_AMP': $EYE_EFF"
echo "  drank the eye cup in survival: invisibility $EYE_DUR ticks amp $EYE_AMP (25 s x 20)"
# The plain differential: its cup carries nothing, and drinking it applies nothing.
ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
ctl wait 4
TAKE_PLAIN=$(take_slot "$CI_PLAIN" 100 "$CIZ" 2)
echo "  took: $TAKE_PLAIN"
PLAIN_EFFECTS=$(sed -nE 's/.*\(effects ([^)]*)\).*/\1/p' <<<"$TAKE_PLAIN")
[ "$PLAIN_EFFECTS" = none ] || fail "the no-ingredient cup should carry no effects, got '$PLAIN_EFFECTS': $TAKE_PLAIN"
ctl command "effect clear @s" >/dev/null
ctl command "tp @s 2.5 100 -22.5 0 -90" >/dev/null
ctl wait 4
ctl select 1 >/dev/null
ctl wait 4
if ! reply=$(ctl use-item --hold 2); then
    fail "use-item refused the plain cup: $reply"
fi
ctl wait 10
PLAIN_EFF=$(ctl effects)
echo "  effects after drinking the plain cup: $PLAIN_EFF"
case "$PLAIN_EFF" in
    *invisibility*) fail "the no-ingredient cup applied invisibility: $PLAIN_EFF" ;;
esac
ctl command "gamemode creative @s" >/dev/null
echo "  the plain cup carried none and applied nothing; the eye was spent, its invisibility rode the cup, and drinking applied it for 25x20 ticks"

echo "== the Oil Generator: 50 mB charges burn at the jar's rates (0.2.24) =="
# The artefact (`cd9d9c63`, TileEntityOilGenerator.serverTick): a liquid-fuel recipe matching
# the tank's fluid loads when the buffer has room and the tank holds at least the charge
# amount - the 50 mB are spent up front, then produce = total_energy / burn_time FE is paid
# each burning tick (canola_oil 4000/100 = 40 FE/t; refined_canola_oil 9600/120 = 80 FE/t).
# A redstone signal only stops a new charge starting. The tank seeds through the real
# horizon:fluids capability (the route a bucket empty uses), as the Fermenting Barrel proved
# at this pin. Six generators on a fresh row: canola-seeded, refined-seeded, unseeded,
# water-filled (wrong fluid), 49 mB (less than one charge) and redstone-powered.
OG=0; OG_REFINED=5; OG_NONE=10; OG_WRONG=15; OG_SHORT=20; OG_POWERED=25; OGZ=-24
ctl command "fill -2 99 $OGZ 28 99 $OGZ minecraft:stone" >/dev/null
ctl command "fill -2 100 $OGZ 28 101 $OGZ minecraft:air" >/dev/null
ctl wait 8
for at in "$OG" "$OG_REFINED" "$OG_NONE" "$OG_WRONG" "$OG_SHORT" "$OG_POWERED"; do
    ctl command "setblock $at 100 $OGZ actuallyadditions:oil_generator" >/dev/null
done
ctl command "setblock $((OG_POWERED + 1)) 100 $OGZ minecraft:redstone_block" >/dev/null
ctl wait 12
for at in "$OG" "$OG_REFINED" "$OG_NONE" "$OG_WRONG" "$OG_SHORT" "$OG_POWERED"; do
    expect_block "$at" 100 "$OGZ" actuallyadditions:oil_generator
done
fill "$OG" 100 "$OGZ" actuallyadditions:canola_oil 50 >/dev/null
fill "$OG_REFINED" 100 "$OGZ" actuallyadditions:refined_canola_oil 50 >/dev/null
fill "$OG_WRONG" 100 "$OGZ" minecraft:water 50 >/dev/null
fill "$OG_SHORT" 100 "$OGZ" actuallyadditions:canola_oil 49 >/dev/null
fill "$OG_POWERED" 100 "$OGZ" actuallyadditions:canola_oil 50 >/dev/null
# Mid-burn reads: each seeded machine loaded its charge and names its jar rate.
ctl wait 20 >/dev/null
OGMID=$(info "$OG" 100 "$OGZ")
OGRMID=$(info "$OG_REFINED" 100 "$OGZ")
echo "  mid-burn canola: $OGMID"
echo "  mid-burn refined: $OGRMID"
echo "  parsed produce: canola=$(oil_produce_of "$OGMID") refined=$(oil_produce_of "$OGRMID")"
[ "$(oil_produce_of "$OGMID")" = 40 ] || fail "the canola charge should produce 40 FE/t (4000 over 100 ticks): $OGMID"
[ "$(oil_produce_of "$OGRMID")" = 80 ] || fail "the refined charge should produce 80 FE/t (9600 over 120 ticks): $OGRMID"
# Both charges finish (101 and 121 ticks from loading, plus the zeroing tick); 200 more ticks
# of room covers the polls above.
ctl wait 200 >/dev/null
ctl wait 100 >/dev/null
OGLINE=$(info "$OG" 100 "$OGZ")
OGRLINE=$(info "$OG_REFINED" 100 "$OGZ")
OGNLINE=$(info "$OG_NONE" 100 "$OGZ")
OGWLINE=$(info "$OG_WRONG" 100 "$OGZ")
OGSLINE=$(info "$OG_SHORT" 100 "$OGZ")
OGPLINE=$(info "$OG_POWERED" 100 "$OGZ")
echo "  finished canola: $OGLINE"
echo "  finished refined: $OGRLINE"
echo "  unseeded: $OGNLINE"
echo "  wrong fluid: $OGWLINE"
echo "  short charge: $OGSLINE"
echo "  powered: $OGPLINE"
echo "  parsed: canola_fe=$(energy_of "$OGLINE") canola_tank=$(oil_tank_of "$OGLINE") refined_fe=$(energy_of "$OGRLINE") refined_tank=$(oil_tank_of "$OGRLINE") | none_fe=$(energy_of "$OGNLINE") none_tank=$(oil_tank_of "$OGNLINE") | wrong_fe=$(energy_of "$OGWLINE") wrong_tank=$(oil_tank_of "$OGWLINE") | short_fe=$(energy_of "$OGSLINE") short_tank=$(oil_tank_of "$OGSLINE") | powered_fe=$(energy_of "$OGPLINE") powered_tank=$(oil_tank_of "$OGPLINE")"
if [ "$SELFTEST" = oil-generator ]; then
    [ "$(energy_of "$OGLINE")" = 0 ] || fail "SELFTEST oil-generator: one 50 mB canola charge made 4000 FE (the real assertion); the flipped assertion 'the buffer stays at 0' fails, so the real one can fail"
    fail "SELFTEST oil-generator: the flipped assertion passed (no FE), so it proves nothing"
fi
[ "$(energy_of "$OGLINE")" = 4000 ] || fail "one 50 mB canola charge should make exactly 4000 FE, got '$(energy_of "$OGLINE")': $OGLINE"
[ "$(oil_tank_of "$OGLINE")" = empty ] || fail "the canola charge was not spent: $OGLINE"
[ "$(energy_of "$OGRLINE")" = 9600 ] || fail "one 50 mB refined charge should make exactly 9600 FE, got '$(energy_of "$OGRLINE")': $OGRLINE"
[ "$(oil_tank_of "$OGRLINE")" = empty ] || fail "the refined charge was not spent: $OGRLINE"
[ "$(energy_of "$OGNLINE")" = 0 ] || fail "an unseeded generator made FE: $OGNLINE"
[ "$(oil_tank_of "$OGNLINE")" = empty ] || fail "an unseeded generator gained fuel: $OGNLINE"
[ "$(energy_of "$OGWLINE")" = 0 ] || fail "a water-filled generator made FE: $OGWLINE"
[ "$(oil_tank_of "$OGWLINE")" = "minecraft:water x50" ] || fail "the wrong-fluid generator spent its water: $OGWLINE"
[ "$(energy_of "$OGSLINE")" = 0 ] || fail "a 49 mB generator made FE (less than one charge): $OGSLINE"
[ "$(oil_tank_of "$OGSLINE")" = "actuallyadditions:canola_oil x49" ] || fail "the short generator spent part of its 49 mB: $OGSLINE"
[ "$(energy_of "$OGPLINE")" = 0 ] || fail "a redstone-powered generator started a charge: $OGPLINE"
[ "$(oil_tank_of "$OGPLINE")" = "actuallyadditions:canola_oil x50" ] || fail "the powered generator spent its fuel: $OGPLINE"
echo "  one 50 mB canola charge made exactly 4000 FE and one refined charge 9600 FE, both spent; unseeded, water-filled, 49 mB and redstone-powered generators made nothing and kept their fuel"

echo "== the Fluid Collector / Fluid Placer: one bucket a firing, no FE anywhere (0.2.25) =="
# The artefact (`cd9d9c63`, TileEntityFluidCollector): one shared 8,000 mB tank, a 15-tick
# cycle firing doWork against the faced cell, and NO energy buffer (the tile is no
# ISharingEnergyProvider) - a firing costs no FE. The collector takes a source block whole
# for 1,000 mB and the cell becomes air; either machine drains a full cauldron; the placer
# spends 1,000 mB placing a source block in a non-source replaceable cell. A neighbour
# signal freezes the cycle. Seven machines on a fresh row: collector over a water source,
# collector over air, collector over flowing water, redstone-powered collector over a
# source, collector over a full water cauldron, a seeded placer and an empty placer. The
# placer seeds through the real horizon:fluids capability (the route a bucket empty uses);
# the collector's tank is drain-only upstream, so the same fill takes nothing there.
FC=0; FC_DRY=5; FC_FLOW=10; FC_POWERED=15; FC_CAULDRON=20; FP=25; FP_EMPTY=30; FCZ=-25
ctl command "fill -2 99 $FCZ 32 99 $FCZ minecraft:stone" >/dev/null
ctl command "fill -2 100 $FCZ 32 101 $FCZ minecraft:air" >/dev/null
ctl wait 8
# Stone collars keep each source cell from flowing sideways after it is taken (a taken
# source that refilled from a neighbour would hide the removal): east, north and south.
# The flowing cell at 11 is the exception: no east collar, because unsupported flowing
# water dries on its fluid tick - its east neighbour is the source that feeds it at level 7.
for at in 1 16; do
    ctl command "setblock $((at + 1)) 100 $FCZ minecraft:stone" >/dev/null
    ctl command "setblock $at 100 $((FCZ - 1)) minecraft:stone" >/dev/null
    ctl command "setblock $at 100 $((FCZ + 1)) minecraft:stone" >/dev/null
done
ctl command "setblock $((FC_FLOW + 1)) 100 $((FCZ - 1)) minecraft:stone" >/dev/null
ctl command "setblock $((FC_FLOW + 1)) 100 $((FCZ + 1)) minecraft:stone" >/dev/null
# The redstone block lands before any machine: a collector fires 16 ticks after it appears,
# and several setblock commands take longer than that to reach the game, so a signal placed
# afterwards would arrive after the firing it was meant to freeze.
ctl command "setblock $FC_POWERED 100 $((FCZ - 1)) minecraft:redstone_block" >/dev/null
for at in "$FC" "$FC_DRY" "$FC_FLOW" "$FC_POWERED" "$FC_CAULDRON"; do
    ctl command "setblock $at 100 $FCZ actuallyadditions:fluid_collector[facing=east]" >/dev/null
done
for at in "$FP" "$FP_EMPTY"; do
    ctl command "setblock $at 100 $FCZ actuallyadditions:fluid_placer[facing=east]" >/dev/null
done
ctl command "setblock $((FC + 1)) 100 $FCZ minecraft:water" >/dev/null
ctl command "setblock $((FC_FLOW + 2)) 100 $FCZ minecraft:water" >/dev/null
ctl command "setblock $((FC_FLOW + 1)) 100 $FCZ minecraft:water[level=7]" >/dev/null
ctl command "setblock $((FC_POWERED + 1)) 100 $FCZ minecraft:water" >/dev/null
ctl command "setblock $((FC_CAULDRON + 1)) 100 $FCZ minecraft:water_cauldron[level=3]" >/dev/null
ctl wait 12
for at in "$FC" "$FC_DRY" "$FC_FLOW" "$FC_POWERED" "$FC_CAULDRON"; do
    expect_block "$at" 100 "$FCZ" actuallyadditions:fluid_collector
done
expect_block "$FP" 100 "$FCZ" actuallyadditions:fluid_placer
expect_block "$FP_EMPTY" 100 "$FCZ" actuallyadditions:fluid_placer
# The cauldron may already be drained by the time this reads (its collector fired while the
# setblocks above were still landing); either state proves the setblock syntax took, and the
# final assertions below pin which one must stand at the end.
echo "  block($((FC_CAULDRON + 1)),100,$FCZ) = $(block_state_of $((FC_CAULDRON + 1)) 100 "$FCZ")"
# The same timing applies to the source cells: the unpowered collectors may already have
# fired while the setblocks landed (a source cell reading air here is that firing, not a
# failed setblock). The final assertions below pin each cell's required end state.
echo "  source cell: $(block_state_of $((FC + 1)) 100 "$FCZ") | flow cell: $(block_state_of $((FC_FLOW + 1)) 100 "$FCZ") | powered cell: $(block_state_of $((FC_POWERED + 1)) 100 "$FCZ")"
FPFILL=$(fill "$FP" 100 "$FCZ" minecraft:water 1000)
echo "  placer fill: $FPFILL"
FCFILL=$(fill "$FC" 100 "$FCZ" minecraft:water 1000)
echo "  collector fill (drain-only tank): $FCFILL"
case "$FPFILL" in *"1000 mB of minecraft:water"*) ;; *) fail "the placer fill should insert 1000 mB through its capability: $FPFILL" ;; esac
case "$FCFILL" in *"0 mB of minecraft:water"*) ;; *) fail "the collector's drain-only tank should refuse the fill: $FCFILL" ;; esac
# The 15-tick cycle fires within 16 ticks of a placement and of the seed; 80 ticks is five
# cycles of room, so every machine that can work has fired and the rest stayed inert.
ctl wait 80 >/dev/null
FCLINE=$(info "$FC" 100 "$FCZ")
FCDLINE=$(info "$FC_DRY" 100 "$FCZ")
FCFLINE=$(info "$FC_FLOW" 100 "$FCZ")
FCPOWLINE=$(info "$FC_POWERED" 100 "$FCZ")
FCCLINE=$(info "$FC_CAULDRON" 100 "$FCZ")
FPLINE=$(info "$FP" 100 "$FCZ")
FPELINE=$(info "$FP_EMPTY" 100 "$FCZ")
echo "  collector over a source: $FCLINE"
echo "  collector over air: $FCDLINE"
echo "  collector over flowing water: $FCFLINE"
echo "  powered collector: $FCPOWLINE"
echo "  collector over a cauldron: $FCCLINE"
echo "  seeded placer: $FPLINE"
echo "  empty placer: $FPELINE"
echo "  parsed: source_tank=$(fluid_tank_of "$FCLINE") source_cell=$(block_state_of $((FC + 1)) 100 "$FCZ") | dry_tank=$(fluid_tank_of "$FCDLINE") | flow_tank=$(fluid_tank_of "$FCFLINE") flow_cell=$(block_state_of $((FC_FLOW + 1)) 100 "$FCZ") | powered_tank=$(fluid_tank_of "$FCPOWLINE") powered_cell=$(block_state_of $((FC_POWERED + 1)) 100 "$FCZ") | cauldron_tank=$(fluid_tank_of "$FCCLINE") cauldron_cell=$(block_state_of $((FC_CAULDRON + 1)) 100 "$FCZ") | placer_tank=$(fluid_tank_of "$FPLINE") placer_cell=$(block_state_of $((FP + 1)) 100 "$FCZ") empty_tank=$(fluid_tank_of "$FPELINE") empty_cell=$(block_state_of $((FP_EMPTY + 1)) 100 "$FCZ")"
if [ "$SELFTEST" = fluid-collector ]; then
    [ "$(fluid_tank_of "$FCLINE")" = empty ] || fail "SELFTEST fluid-collector: the collector took one 1000 mB bucket from the source (the real assertion); the flipped assertion 'the tank stays empty' fails, so the real one can fail"
    fail "SELFTEST fluid-collector: the flipped assertion passed (no bucket taken), so it proves nothing"
fi
[ "$(fluid_tank_of "$FCLINE")" = "minecraft:water x1000" ] || fail "the collector should hold exactly one 1000 mB bucket from the source: $FCLINE"
case "$(block_state_of $((FC + 1)) 100 "$FCZ")" in *air*) ;; *) fail "the collected source cell should be air: $(block_state_of $((FC + 1)) 100 "$FCZ")" ;; esac
[ "$(fluid_tank_of "$FCDLINE")" = empty ] || fail "a collector facing air took fluid: $FCDLINE"
[ "$(fluid_tank_of "$FCFLINE")" = empty ] || fail "a collector facing flowing water took fluid (only a source counts): $FCFLINE"
case "$(block_state_of $((FC_FLOW + 1)) 100 "$FCZ")" in *"minecraft:water"*) ;; *) fail "the flowing cell changed: $(block_state_of $((FC_FLOW + 1)) 100 "$FCZ")" ;; esac
[ "$(fluid_tank_of "$FCPOWLINE")" = empty ] || fail "a redstone-powered collector collected (its cycle should freeze): $FCPOWLINE"
case "$(block_state_of $((FC_POWERED + 1)) 100 "$FCZ")" in *"minecraft:water"*) ;; *) fail "the powered collector's source changed: $(block_state_of $((FC_POWERED + 1)) 100 "$FCZ")" ;; esac
[ "$(fluid_tank_of "$FCCLINE")" = "minecraft:water x1000" ] || fail "the cauldron collector should hold one drained bucket: $FCCLINE"
case "$(block_state_of $((FC_CAULDRON + 1)) 100 "$FCZ")" in *"minecraft:cauldron"*) ;; *) fail "the drained cauldron should stand empty: $(block_state_of $((FC_CAULDRON + 1)) 100 "$FCZ")" ;; esac
case "$(block_state_of $((FC_CAULDRON + 1)) 100 "$FCZ")" in *"water_cauldron"*) fail "the cauldron was not drained: $FCCLINE" ;; esac
[ "$(fluid_tank_of "$FPLINE")" = empty ] || fail "the placer kept its bucket after placing: $FPLINE"
case "$(block_state_of $((FP + 1)) 100 "$FCZ")" in "minecraft:water"*) ;; *) fail "the placer should have placed a water source in its faced cell: $(block_state_of $((FP + 1)) 100 "$FCZ")" ;; esac
[ "$(fluid_tank_of "$FPELINE")" = empty ] || fail "an empty placer gained fluid: $FPELINE"
case "$(block_state_of $((FP_EMPTY + 1)) 100 "$FCZ")" in *air*) ;; *) fail "an empty placer placed fluid: $(block_state_of $((FP_EMPTY + 1)) 100 "$FCZ")" ;; esac
echo "  the collector took exactly one 1000 mB bucket from its source (the cell is air) and one from the cauldron (the cauldron stands empty), its drain-only tank refused the fill, and the placer spent its 1000 mB placing a water source; facing air, flowing water, an empty tank or a redstone signal, both machines stayed inert - and upstream declares no FE buffer on either, so FE spent is exactly none"

echo "== the Lava Factory Controller: 150,000 FE and 200 ticks for one lava block above (0.2.26) =="
# The artefact (`cd9d9c63`, TileEntityLavaFactoryController): a 300,000 FE buffer taking
# 2,000 FE a call and giving none out, no tank, no redstone mode. Four lava_factory_casing
# blocks at (+-1,+1,0)/(0,+1,+-1) around the cell above complete the shape; while the shape
# is complete, that cell is empty and the buffer holds >= 150,000 FE, the work counter
# climbs, and on the 200th tick the machine spends exactly 150,000 FE and sets a lava block
# above itself. A missing casing, lava already above, or < 150,000 FE zeroes the counter
# every tick and spends nothing. Four controllers on a fresh row: the working one (two
# cycles), one missing a casing, one charged 149,000 FE, one with lava already above.
LF=0; LF_INC=6; LF_LOW=12; LF_FULL=18; LFZ=-26
ctl command "fill -2 99 $LFZ 33 99 $LFZ minecraft:stone" >/dev/null
ctl command "fill -2 100 $LFZ 33 102 $LFZ minecraft:air" >/dev/null
ctl wait 8
for at in "$LF" "$LF_INC" "$LF_LOW" "$LF_FULL"; do
    ctl command "setblock $at 100 $LFZ actuallyadditions:lava_factory_controller" >/dev/null
done
# The complete shape for three of them; the incomplete one keeps only three casings.
for at in "$LF" "$LF_LOW" "$LF_FULL"; do
    ctl command "setblock $((at - 1)) 101 $LFZ actuallyadditions:lava_factory_casing" >/dev/null
    ctl command "setblock $((at + 1)) 101 $LFZ actuallyadditions:lava_factory_casing" >/dev/null
    ctl command "setblock $at 101 $((LFZ - 1)) actuallyadditions:lava_factory_casing" >/dev/null
    ctl command "setblock $at 101 $((LFZ + 1)) actuallyadditions:lava_factory_casing" >/dev/null
done
ctl command "setblock $((LF_INC - 1)) 101 $LFZ actuallyadditions:lava_factory_casing" >/dev/null
ctl command "setblock $((LF_INC + 1)) 101 $LFZ actuallyadditions:lava_factory_casing" >/dev/null
ctl command "setblock $LF_INC 101 $((LFZ - 1)) actuallyadditions:lava_factory_casing" >/dev/null
# The lava-capped rig starts with its lava already in place.
ctl command "setblock $LF_FULL 101 $LFZ minecraft:lava" >/dev/null
ctl wait 12
for at in "$LF" "$LF_INC" "$LF_LOW" "$LF_FULL"; do
    expect_block "$at" 100 "$LFZ" actuallyadditions:lava_factory_controller
done
expect_block $((LF - 1)) 101 "$LFZ" actuallyadditions:lava_factory_casing
expect_block $((LF_INC - 1)) 101 "$LFZ" actuallyadditions:lava_factory_casing
# Exactly one cycle's charge on the working, incomplete and capped rigs; one FE-thousand
# short of it on the underpowered one. Through the real energy capability (`charge`).
charge "$LF" 100 "$LFZ" 150000 >/dev/null
charge "$LF_INC" 100 "$LFZ" 150000 >/dev/null
charge "$LF_LOW" 100 "$LFZ" 149000 >/dev/null
charge "$LF_FULL" 100 "$LFZ" 150000 >/dev/null
LFCHARGE=$(lava_line_of "$LF" "$LFZ" "$(info "$LF" 100 "$LFZ")")
echo "  charged: $LFCHARGE"
[ "$(energy_of "$LFCHARGE")" = 150000 ] || fail "the charge should bring the buffer to exactly 150000 FE: $LFCHARGE"
case "$LFCHARGE" in *"shape HasAir"*) ;; *) fail "a complete rig over an empty cell should read shape HasAir: $LFCHARGE" ;; esac
# Mid-cycle: work has banked but no FE is spent before the firing tick. A fixed wait is racy
# under load (measured on the first 0.2.26 run: the machine banked 48 by the charged read and
# had legitimately fired — FE 0, shape HasLava at t=19938 — before the fixed-wait read landed,
# so the cell read lava and the leg reported an "early" fire that never happened). Instead:
# poll for a newest-line snapshot with FE still full and work banked, read the cell, then
# snapshot again; the cell assertion is sound exactly when work1 + (t2 - t1) < 200 (no firing
# tick can lie between the two game-time snapshots, and the cell read executes between them).
# If the poll latency misses the banking window entirely (the newest line already shows the
# firing), the mid-cycle checks are skipped with a note — the firing poll below is the
# exact-accounting proof, and the pure tick rule is unit-proven.
LFMIDLINE=""; LFWORK=""; LFT1=""
for _ in $(seq 1 40); do
    LFMIDLINE=$(lava_line_of "$LF" "$LFZ" "$(info "$LF" 100 "$LFZ")")
    [ -n "$LFMIDLINE" ] || continue
    LFWORK=$(lava_work_of "$LFMIDLINE")
    if [ "$(energy_of "$LFMIDLINE")" = 150000 ] && [ -n "$LFWORK" ] && [ "$LFWORK" -ge 40 ] && [ "$LFWORK" -lt 200 ]; then
        LFT1=$(lava_t_of "$LFMIDLINE")
        break
    fi
    if [ "$(energy_of "$LFMIDLINE")" = 0 ]; then LFMIDLINE="FIRED-BEFORE-BANKED-SNAPSHOT"; break; fi
    ctl wait 10 >/dev/null
done
echo "  mid-cycle: $LFMIDLINE"
if [ -n "$LFT1" ]; then
    LFCELL=$(block_state_of "$LF" 101 "$LFZ")
    LFMID2LINE=$(lava_line_of "$LF" "$LFZ" "$(info "$LF" 100 "$LFZ")")
    LFT2=$(lava_t_of "$LFMID2LINE")
    echo "  mid-cycle cell: $LFCELL (work $LFWORK at t=$LFT1, second read t=$LFT2: $LFMID2LINE)"
    if [ -n "$LFT2" ] && [ "$LFT2" -gt "$LFT1" ] && [ $((LFWORK + LFT2 - LFT1)) -lt 200 ]; then
        case "$LFCELL" in *air*) ;; *) fail "the cell above fired early: $LFCELL" ;; esac
        echo "  sound mid-cycle window: work $LFWORK + dt $((LFT2 - LFT1)) < 200, FE still 150000 in the banked snapshot, cell air"
    else
        echo "  mid-cycle cell read not asserted: the poll latency crossed the firing tick (work $LFWORK + dt $(( ${LFT2:-0} - LFT1 )) >= 200); the firing poll below is the exact-accounting proof"
    fi
else
    echo "  mid-cycle banking snapshot missed under load (newest line: $LFMIDLINE); the firing poll below is the exact-accounting proof"
fi
# Poll for the first firing: exactly 150,000 FE spent, one lava block above, counter zeroed.
LFFIRED=""
for _ in $(seq 1 40); do
    ctl wait 20 >/dev/null
    LFLINE=$(lava_line_of "$LF" "$LFZ" "$(info "$LF" 100 "$LFZ")")
    if [ "$(energy_of "$LFLINE")" = 0 ]; then LFFIRED=yes; break; fi
done
echo "  after cycle 1: $LFLINE"
echo "  cell above: $(block_state_of "$LF" 101 "$LFZ")"
[ -n "$LFFIRED" ] || fail "the charged complete factory never fired in 800 ticks: $LFLINE"
[ "$(lava_work_of "$LFLINE")" = 0 ] || fail "the work counter should reset when it fires: $LFLINE"
case "$(block_state_of "$LF" 101 "$LFZ")" in "minecraft:lava"*) ;; *) fail "the firing should set a lava block above the controller: $(block_state_of "$LF" 101 "$LFZ")" ;; esac
if [ "$SELFTEST" = lava-factory ]; then
    [ "$(energy_of "$LFLINE")" = 150000 ] || fail "SELFTEST lava-factory: one cycle spent exactly 150000 FE (the real assertion); the flipped assertion 'the buffer still holds 150000 FE' fails, so the real one can fail"
    fail "SELFTEST lava-factory: the flipped assertion passed (no FE spent), so it proves nothing"
fi
# Second cycle: clear the lava, recharge to exactly 150,000, and fire again.
ctl command "setblock $LF 101 $LFZ minecraft:air" >/dev/null
ctl wait 6
charge "$LF" 100 "$LFZ" 150000 >/dev/null
LFREFIRED=""
for _ in $(seq 1 40); do
    ctl wait 20 >/dev/null
    LFLINE2=$(lava_line_of "$LF" "$LFZ" "$(info "$LF" 100 "$LFZ")")
    if [ "$(energy_of "$LFLINE2")" = 0 ]; then LFREFIRED=yes; break; fi
done
echo "  after cycle 2: $LFLINE2"
echo "  cell above: $(block_state_of "$LF" 101 "$LFZ")"
[ -n "$LFREFIRED" ] || fail "the recharged factory never fired its second cycle: $LFLINE2"
case "$(block_state_of "$LF" 101 "$LFZ")" in "minecraft:lava"*) ;; *) fail "the second firing should set lava again: $(block_state_of "$LF" 101 "$LFZ")" ;; esac
# The differentials, read after all that waiting (well past one 200-tick cycle).
LFINCLINE=$(lava_line_of "$LF_INC" "$LFZ" "$(info "$LF_INC" 100 "$LFZ")")
LFLOWLINE=$(lava_line_of "$LF_LOW" "$LFZ" "$(info "$LF_LOW" 100 "$LFZ")")
LFFULLLINE=$(lava_line_of "$LF_FULL" "$LFZ" "$(info "$LF_FULL" 100 "$LFZ")")
echo "  incomplete rig: $LFINCLINE"
echo "  underpowered rig: $LFLOWLINE"
echo "  lava-capped rig: $LFFULLLINE"
echo "  parsed: cycle_fe=$(energy_of "$LFLINE2") cycle_cell=$(block_state_of "$LF" 101 "$LFZ") | inc_fe=$(energy_of "$LFINCLINE") inc_work=$(lava_work_of "$LFINCLINE") inc_shape=$(lava_shape_of "$LFINCLINE") inc_cell=$(block_state_of "$LF_INC" 101 "$LFZ") | low_fe=$(energy_of "$LFLOWLINE") low_work=$(lava_work_of "$LFLOWLINE") low_shape=$(lava_shape_of "$LFLOWLINE") low_cell=$(block_state_of "$LF_LOW" 101 "$LFZ") | full_fe=$(energy_of "$LFFULLLINE") full_work=$(lava_work_of "$LFFULLLINE") full_shape=$(lava_shape_of "$LFFULLLINE") full_cell=$(block_state_of "$LF_FULL" 101 "$LFZ")"
[ "$(energy_of "$LFINCLINE")" = 150000 ] || fail "an incomplete factory spent FE: $LFINCLINE"
[ "$(lava_work_of "$LFINCLINE")" = 0 ] || fail "an incomplete factory banked work: $LFINCLINE"
[ "$(lava_shape_of "$LFINCLINE")" = Incomplete ] || fail "a three-casing rig should read shape Incomplete: $LFINCLINE"
case "$(block_state_of "$LF_INC" 101 "$LFZ")" in *air*) ;; *) fail "an incomplete factory made lava: $(block_state_of "$LF_INC" 101 "$LFZ")" ;; esac
[ "$(energy_of "$LFLOWLINE")" = 149000 ] || fail "an underpowered factory spent FE: $LFLOWLINE"
[ "$(lava_work_of "$LFLOWLINE")" = 0 ] || fail "an underpowered factory banked work: $LFLOWLINE"
[ "$(lava_shape_of "$LFLOWLINE")" = HasAir ] || fail "a complete empty rig should read shape HasAir: $LFLOWLINE"
case "$(block_state_of "$LF_LOW" 101 "$LFZ")" in *air*) ;; *) fail "an underpowered factory made lava: $(block_state_of "$LF_LOW" 101 "$LFZ")" ;; esac
[ "$(energy_of "$LFFULLLINE")" = 150000 ] || fail "a lava-capped factory spent FE: $LFFULLLINE"
[ "$(lava_work_of "$LFFULLLINE")" = 0 ] || fail "a lava-capped factory banked work: $LFFULLLINE"
[ "$(lava_shape_of "$LFFULLLINE")" = HasLava ] || fail "a rig with lava above should read shape HasLava: $LFFULLLINE"
case "$(block_state_of "$LF_FULL" 101 "$LFZ")" in "minecraft:lava"*) ;; *) fail "the capped rig's preset lava changed: $(block_state_of "$LF_FULL" 101 "$LFZ")" ;; esac
echo "  two cycles each spent exactly 150000 FE at the 200th tick and set one lava block above (none before firing); a missing casing, 149000 FE and lava already above kept every FE, banked no work and made no lava"

echo "== the XP Solidifier: orbs in the ±5 box become Solidified Experience (0.2.27) =="
# The artefact (`cd9d9c63`, TileEntityXPSolidifier.serverTick:141-184): no FE, two slots.
# Banked items stack into slot 0; while not redstone-powered every experience orb in the
# box (pos-5 .. pos+1+5) is discarded into points, crossing whole items at 8 points each;
# slot-1 Solidified Experience melts back into the bank. Two machines on a fresh row: the
# working one and one standing beside a redstone block. The player stands at z=-18.5,
# over 8 blocks from every summoned orb, so none is pulled in by attraction.
XP=0; XP_OFF=10; XPZ=-30
ctl command "fill -10 99 $XPZ 33 99 $XPZ minecraft:stone" >/dev/null
ctl command "fill -10 100 $XPZ 33 102 $XPZ minecraft:air" >/dev/null
ctl command "fill -2 99 -20 2 99 -17 minecraft:stone" >/dev/null
ctl command "fill -2 100 -20 2 102 -17 minecraft:air" >/dev/null
# The feed stand (z=-32.5, two blocks south of the working machine) needs its own floor:
# without it the player falls to the terrain and look-at-block fails the leg silently.
ctl command "fill -2 99 -34 2 99 -31 minecraft:stone" >/dev/null
ctl command "fill -2 100 -34 2 102 -31 minecraft:air" >/dev/null
ctl wait 8
ctl command "setblock $XP 100 $XPZ actuallyadditions:xp_solidifier" >/dev/null
ctl command "setblock $XP_OFF 100 $XPZ actuallyadditions:xp_solidifier" >/dev/null
ctl wait 12
expect_block "$XP" 100 "$XPZ" actuallyadditions:xp_solidifier
expect_block "$XP_OFF" 100 "$XPZ" actuallyadditions:xp_solidifier
ctl tp 0.5 100 -18.5 >/dev/null
ctl wait 6
[ "$(orbs_present)" = 0 ] || fail "an experience orb is already loose near the rig: $(orbs_present)"
# A sub-threshold orb (3 points) banks points only: no item, orb gone.
echo "  summon 3-point orb inside: $(ctl command "summon minecraft:experience_orb 2.5 101 $XPZ {Value:3s}")"
XPOK=""
for _ in $(seq 1 40); do
    XPLINE=$(xp_info "$XP" 100 "$XPZ")
    if [ "$(xp_points_of "$XPLINE")" = 3 ] && [ "$(orbs_present)" = 0 ]; then XPOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the 3-point orb: $XPLINE (orbs=$(orbs_present))"
[ -n "$XPOK" ] || fail "the 3-point orb was not absorbed into banked points: $XPLINE"
[ "$(xp_banked_of "$XPLINE")" = 0 ] || fail "three points banked a whole item: $XPLINE"
[ "$(xp_out_of "$XPLINE")" = empty ] || fail "three points made an output item: $XPLINE"
# A crossing orb (13 more points: 16 total) banks exactly two items and resets the points.
echo "  summon 13-point orb inside: $(ctl command "summon minecraft:experience_orb 2.5 101 $XPZ {Value:13s}")"
XPOK=""
for _ in $(seq 1 40); do
    XPLINE=$(xp_info "$XP" 100 "$XPZ")
    if [ "$(xp_out_of "$XPLINE")" = "actuallyadditions:solidified_experience x2" ]; then XPOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the crossing orb: $XPLINE (orbs=$(orbs_present))"
[ -n "$XPOK" ] || fail "3+13 points did not bank two solidified items: $XPLINE"
[ "$(xp_points_of "$XPLINE")" = 0 ] || fail "the crossing orb left points behind: $XPLINE"
[ "$(xp_banked_of "$XPLINE")" = 0 ] || fail "banked items never reached the output slot: $XPLINE"
[ "$(xp_comparator_of "$XPLINE")" = 1 ] || fail "two items in slot 0 should read comparator 1: $XPLINE"
[ "$(orbs_present)" = 0 ] || fail "an absorbed orb was left loose: $(orbs_present)"
if [ "$SELFTEST" = xp-solidifier ]; then
    [ "$(xp_out_of "$XPLINE")" = empty ] || fail "SELFTEST xp-solidifier: the crossing orb banked two items (the real assertion); the flipped assertion 'the output stays empty' fails, so the real one can fail"
    fail "SELFTEST xp-solidifier: the flipped assertion passed (nothing absorbed), so it proves nothing"
fi
# Take the output into the player's inventory through the harness slot.
XPTAKE=$(take_slot "$XP" 100 "$XPZ" 0)
echo "  take: $XPTAKE"
case "$XPTAKE" in *"took actuallyadditions:solidified_experience x2"*) ;; *) fail "the take did not move the two solidified items: $XPTAKE" ;; esac
XPLINE=$(xp_info "$XP" 100 "$XPZ")
echo "  after the take: $XPLINE"
[ "$(xp_out_of "$XPLINE")" = empty ] || fail "the output was not emptied by the take: $XPLINE"
[ "$(xp_comparator_of "$XPLINE")" = 0 ] || fail "an emptied solidifier should read comparator 0: $XPLINE"
# Using one solidified item grants exactly its 8 points (creative keeps the stack). Two
# pin facts shape the measurement: the grant runs Mending first (`ExperienceOrb.playerTouch`
# semantics in its player_give_experience_points), so the inventory is cleared to remove
# that variable; and `xp query points` answers points INTO the current level, not the
# total (`(progress * needed(level)) as i32`, commands/mod.rs in the pin) — the first two
# XP legs measured 3 -> 4 and 1 -> 2, which are exactly +8 total (needed(0) = 7: 3+8=11
# is level 1 + 4, 1+8=9 is level 1 + 2). So: set a known state (0 points, level 0), use
# one item, and read level 1 + 1 progress point back.
echo "  inventory mending scan before clear: $(ctl inventory | grep -o 'minecraft:mending' | wc -l) hit(s)"
say "clear @s"
ctl wait 10 >/dev/null
say "xp set @s 0 points"
ctl wait 10 >/dev/null
ctl command "item replace entity @s hotbar.0 with actuallyadditions:solidified_experience 2" >/dev/null
ctl wait 6 >/dev/null
ctl select actuallyadditions:solidified_experience >/dev/null
ctl wait 4
xp_query() { # xp_query points|levels: the newest reply's number
    say "xp query @s $1"
    ctl wait 8 >/dev/null
    ctl messages 5 | jq -r '.chat[]' | grep -oE '[0-9]+ experience' | head -1 | grep -oE '[0-9]+' || true
}
XPBEFORE=""
for _ in $(seq 1 15); do
    XPBEFORE=$(xp_query points)
    [ "$XPBEFORE" = 0 ] && break
done
LVBEFORE=""
for _ in $(seq 1 15); do
    LVBEFORE=$(xp_query levels)
    [ "$LVBEFORE" = 0 ] && break
done
echo "  before use: level=${LVBEFORE:-?} points=${XPBEFORE:-?} (held: $(ctl inventory | jq -c '.held | {item, count}'))"
[ "$XPBEFORE" = 0 ] && [ "$LVBEFORE" = 0 ] || fail "the xp set/query baseline did not read back as level 0 points 0 ($LVBEFORE/$XPBEFORE)"
ctl use-item >/dev/null 2>&1 || true
ctl wait 12 >/dev/null
XPAFTER=""; LVAFTER=""
for _ in $(seq 1 20); do
    p=$(xp_query points)
    if [ "$p" = 1 ]; then
        l=$(xp_query levels)
        if [ "$l" = 1 ]; then XPAFTER=$p; LVAFTER=$l; break; fi
    fi
    ctl wait 4 >/dev/null
done
echo "  after one use: level=${LVAFTER:-?} points=${XPAFTER:-?} (held: $(ctl inventory | jq -c '.held | {item, count}'))"
[ "$XPAFTER" = 1 ] && [ "$LVAFTER" = 1 ] || fail "one solidified item did not grant exactly 8 points (level 0/0 -> level 1 + 1 point; got level=${LVAFTER:-?} points=${XPAFTER:-?})"
[ "$(ctl inventory | jq -r '.held.count // 0')" = 2 ] || fail "the creative stack was spent by the use: $(ctl inventory | jq -c '.held | {item, count}')"
# An orb outside the ±5 box (eight blocks west) is untouched.
echo "  summon 16-point orb outside: $(ctl command "summon minecraft:experience_orb -8.5 101 $XPZ {Value:16s}")"
ctl wait 30 >/dev/null
echo "  outside orb after 30 ticks: orbs=$(orbs_present)"
[ "$(orbs_present)" = 1 ] || fail "the outside orb did not survive untouched: $(orbs_present) orbs"
XPLINE=$(xp_info "$XP" 100 "$XPZ")
[ "$(xp_points_of "$XPLINE")" = 0 ] && [ "$(xp_out_of "$XPLINE")" = empty ] || fail "the outside orb changed the working solidifier: $XPLINE"
# A redstone-powered solidifier absorbs nothing; unpowering it resumes pickup.
ctl command "setblock $((XP_OFF + 1)) 100 $XPZ minecraft:redstone_block" >/dev/null
ctl wait 10
XPOK=""
for _ in $(seq 1 20); do
    XPOFFLINE=$(xp_info "$XP_OFF" 100 "$XPZ")
    if [ "$(xp_powered_of "$XPOFFLINE")" = on ]; then XPOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  powered rig: $XPOFFLINE"
[ -n "$XPOK" ] || fail "the powered solidifier does not read powered: $XPOFFLINE"
echo "  summon 16-point orb inside the powered box: $(ctl command "summon minecraft:experience_orb 12.5 101 $XPZ {Value:16s}")"
ctl wait 30 >/dev/null
echo "  orbs while powered: $(orbs_present) (the outside one and this one)"
[ "$(orbs_present)" = 2 ] || fail "the powered solidifier absorbed its in-box orb: $(orbs_present) orbs"
XPOFFLINE=$(xp_info "$XP_OFF" 100 "$XPZ")
[ "$(xp_points_of "$XPOFFLINE")" = 0 ] && [ "$(xp_out_of "$XPOFFLINE")" = empty ] || fail "the powered solidifier banked the orb: $XPOFFLINE"
ctl command "setblock $((XP_OFF + 1)) 100 $XPZ minecraft:air" >/dev/null
XPOK=""
for _ in $(seq 1 40); do
    XPOFFLINE=$(xp_info "$XP_OFF" 100 "$XPZ")
    if [ "$(xp_out_of "$XPOFFLINE")" = "actuallyadditions:solidified_experience x2" ] && [ "$(orbs_present)" = 1 ]; then XPOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after unpowering: $XPOFFLINE (orbs=$(orbs_present))"
[ -n "$XPOK" ] || fail "the unpowered solidifier did not absorb the waiting orb: $XPOFFLINE"
[ "$(xp_powered_of "$XPOFFLINE")" = off ] || fail "the unpowered solidifier still reads powered: $XPOFFLINE"
XPTAKE2=$(take_slot "$XP_OFF" 100 "$XPZ" 0)
case "$XPTAKE2" in *"took actuallyadditions:solidified_experience x2"*) ;; *) fail "the powered rig's take did not move its output: $XPTAKE2" ;; esac
# A foreign item is refused by the melt slot; Solidified Experience melts back into the bank.
feed "$XP" 100 "$XPZ" minecraft:stick 1
ctl wait 10 >/dev/null
XPLINE=$(xp_info "$XP" 100 "$XPZ")
echo "  after the stick click: $XPLINE"
[ "$(xp_in_of "$XPLINE")" = empty ] || fail "a stick was accepted by the melt slot: $XPLINE"
feed "$XP" 100 "$XPZ" actuallyadditions:solidified_experience 3
XPOK=""
for _ in $(seq 1 40); do
    XPLINE=$(xp_info "$XP" 100 "$XPZ")
    if [ "$(xp_out_of "$XPLINE")" = "actuallyadditions:solidified_experience x3" ] && [ "$(xp_in_of "$XPLINE")" = empty ]; then XPOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after melting three: $XPLINE (orbs=$(orbs_present))"
[ -n "$XPOK" ] || fail "three melted items did not bank three outputs: $XPLINE"
[ "$(xp_banked_of "$XPLINE")" = 0 ] || fail "melted items never reached the output slot: $XPLINE"
[ "$(xp_comparator_of "$XPLINE")" = 1 ] || fail "three items in slot 0 should read comparator 1: $XPLINE"
[ "$(orbs_present)" = 1 ] || fail "the outside orb did not survive the melt leg untouched: $(orbs_present) orbs"
XPTAKE3=$(take_slot "$XP" 100 "$XPZ" 0)
case "$XPTAKE3" in *"took actuallyadditions:solidified_experience x3"*) ;; *) fail "the melt take did not move its output: $XPTAKE3" ;; esac
echo "  the 3-point orb banked points only, the crossing orb banked exactly two items (comparator 1, taken x2); one use granted exactly 8 points with the creative stack kept; the outside orb survived every leg; the powered machine absorbed nothing until unpowered, then banked x2; a stick was refused and three fed items melted into three outputs (comparator 1, taken x3)"

echo "== the Auto-Breaker / Auto-Placer: a pulsed breaker collects its faced stone's drop, a placer sets its fed block (0.2.28) =="
# The artefact (`cd9d9c63`, TileEntityBreaker.doWork:110-128): one shared nine-slot tile,
# no FE. Level mode fires every 16 ticks while unpowered; pulse mode (a redstone-torch
# click toggles it) fires once per rising edge. The breaker breaks only what its slots
# hold and collects the drops into them; the placer spends its first filled slot's block
# item into a replaceable faced cell. The powered rig's redstone block lands before its
# machine, so its cycle is frozen from the first tick (the fluid leg's timing lesson).
BP=0; BP_PWR=12; BP_WEST=20; BP_PLACE=25; BP_OCC=30; BPZ=-40
ctl command "fill -10 99 $BPZ 33 99 $BPZ minecraft:stone" >/dev/null
ctl command "fill -10 100 $BPZ 33 102 $BPZ minecraft:air" >/dev/null
# The feed/click stand (z=-42.5 for every machine on this row) needs its own floor.
ctl command "fill -2 99 -44 32 99 -41 minecraft:stone" >/dev/null
ctl command "fill -2 100 -44 32 102 -41 minecraft:air" >/dev/null
ctl wait 8
ctl command "setblock $((BP_PWR - 1)) 100 $BPZ minecraft:redstone_block" >/dev/null
ctl command "setblock $BP 100 $BPZ actuallyadditions:breaker[facing=east]" >/dev/null
ctl command "setblock $((BP + 1)) 100 $BPZ minecraft:stone" >/dev/null
ctl command "setblock $BP_PWR 100 $BPZ actuallyadditions:breaker[facing=east]" >/dev/null
ctl command "setblock $((BP_PWR + 1)) 100 $BPZ minecraft:stone" >/dev/null
ctl command "setblock $BP_WEST 100 $BPZ actuallyadditions:breaker[facing=west]" >/dev/null
ctl command "setblock $((BP_WEST + 1)) 100 $BPZ minecraft:stone" >/dev/null
ctl command "setblock $BP_PLACE 100 $BPZ actuallyadditions:placer[facing=east]" >/dev/null
ctl command "setblock $BP_OCC 100 $BPZ actuallyadditions:placer[facing=east]" >/dev/null
ctl command "setblock $((BP_OCC + 1)) 100 $BPZ minecraft:stone" >/dev/null
ctl wait 12
expect_block "$BP" 100 "$BPZ" actuallyadditions:breaker
expect_block "$BP_PLACE" 100 "$BPZ" actuallyadditions:placer
# Level mode: the faced stone is gone and its cobblestone drop sits in slot 0, exactly one.
BPOK=""
for _ in $(seq 1 40); do
    BPLINE=$(bp_info "$BP" 100 "$BPZ")
    if [ "$(bp_inv_of "$BPLINE")" = "minecraft:cobblestone x1@0" ]; then BPOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the level-mode break: $BPLINE | cell=$(block_state_of $((BP + 1)) 100 "$BPZ")"
[ -n "$BPOK" ] || fail "the unpowered breaker did not collect its faced stone's drop into slot 0: $BPLINE"
case "$(block_state_of $((BP + 1)) 100 "$BPZ")" in *air*) ;; *) fail "the faced stone was not removed: $(block_state_of $((BP + 1)) 100 "$BPZ")" ;; esac
[ "$(bp_comparator_of "$BPLINE")" = 1 ] || fail "one item in nine slots should read comparator 1: $BPLINE"
if [ "$SELFTEST" = breaker-placer ]; then
    [ "$(bp_inv_of "$BPLINE")" = empty ] || fail "SELFTEST breaker-placer: the breaker collected its cobblestone drop (the real assertion); the flipped assertion 'the inventory stays empty' fails, so the real one can fail"
    fail "SELFTEST breaker-placer: the flipped assertion passed (nothing collected), so the counterfactual proves nothing"
fi
# Take the drop out through the harness slot: exact id and count, components intact.
BPTAKE=$(take_slot "$BP" 100 "$BPZ" 0)
echo "  take: $BPTAKE"
case "$BPTAKE" in *"took minecraft:cobblestone x1"*) ;; *) fail "the take did not move the breaker's cobblestone: $BPTAKE" ;; esac
BPLINE=$(bp_info "$BP" 100 "$BPZ")
echo "  after the take: $BPLINE"
[ "$(bp_inv_of "$BPLINE")" = empty ] || fail "the take did not empty slot 0: $BPLINE"
# Differentials: the powered breaker (cycle frozen) and the west-facing breaker (its faced
# cell is air behind it) both keep their stones and collect nothing, well past a cycle.
ctl wait 40 >/dev/null
BPPOWLINE=$(bp_info "$BP_PWR" 100 "$BPZ")
BPWESTLINE=$(bp_info "$BP_WEST" 100 "$BPZ")
echo "  powered breaker: $BPPOWLINE | cell=$(block_state_of $((BP_PWR + 1)) 100 "$BPZ")"
echo "  west-facing breaker: $BPWESTLINE | cell=$(block_state_of $((BP_WEST + 1)) 100 "$BPZ")"
[ "$(bp_powered_of "$BPPOWLINE")" = on ] || fail "the powered breaker does not read powered: $BPPOWLINE"
[ "$(bp_inv_of "$BPPOWLINE")" = empty ] || fail "a redstone-powered breaker collected: $BPPOWLINE"
case "$(block_state_of $((BP_PWR + 1)) 100 "$BPZ")" in "minecraft:stone"*) ;; *) fail "the powered breaker's stone changed: $(block_state_of $((BP_PWR + 1)) 100 "$BPZ")" ;; esac
[ "$(bp_inv_of "$BPWESTLINE")" = empty ] || fail "a west-facing breaker collected its east stone: $BPWESTLINE"
case "$(block_state_of $((BP_WEST + 1)) 100 "$BPZ")" in "minecraft:stone"*) ;; *) fail "the east stone of a west-facing breaker changed: $(block_state_of $((BP_WEST + 1)) 100 "$BPZ")" ;; esac
# Pulse mode on the working breaker: a torch click toggles it (never placed), the cycle no
# longer free-runs, and each redstone rising edge breaks exactly one faced stone. The toggle
# lands before the stone: the click's waits span several 16-tick cycles, and a stone placed
# first would be broken in level mode before the toggle took (measured: line at the click
# already held the drop). The faced cell is air for the toggle, so nothing can fire either way.
click_with minecraft:redstone_torch "$BP" 100 "$BPZ"
BPOK=""
for _ in $(seq 1 25); do
    BPLINE=$(bp_info "$BP" 100 "$BPZ")
    if [ "$(bp_mode_of "$BPLINE")" = Pulse ]; then BPOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  after the torch click: $BPLINE"
[ -n "$BPOK" ] || fail "the redstone torch did not switch the breaker to pulse mode: $BPLINE"
case "$(block_state_of $BP 101 "$BPZ")" in ""|"minecraft:air"*) ;; *) fail "the torch click placed the torch instead of claiming it: $(block_state_of $BP 101 "$BPZ")" ;; esac
ctl command "setblock $((BP + 1)) 100 $BPZ minecraft:stone" >/dev/null
ctl wait 40 >/dev/null
BPLINE=$(bp_info "$BP" 100 "$BPZ")
echo "  pulse mode, no signal: $BPLINE | cell=$(block_state_of $((BP + 1)) 100 "$BPZ")"
[ "$(bp_inv_of "$BPLINE")" = empty ] || fail "a pulse-mode breaker free-ran its cycle: $BPLINE"
case "$(block_state_of $((BP + 1)) 100 "$BPZ")" in "minecraft:stone"*) ;; *) fail "a pulse-mode breaker broke without a rising edge: $(block_state_of $((BP + 1)) 100 "$BPZ")" ;; esac
ctl command "setblock $BP 101 $BPZ minecraft:redstone_block" >/dev/null
BPOK=""
for _ in $(seq 1 40); do
    BPLINE=$(bp_info "$BP" 100 "$BPZ")
    if [ "$(bp_inv_of "$BPLINE")" = "minecraft:cobblestone x1@0" ]; then BPOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the first rising edge: $BPLINE | cell=$(block_state_of $((BP + 1)) 100 "$BPZ")"
[ -n "$BPOK" ] || fail "the first rising edge did not break the faced stone into slot 0: $BPLINE"
case "$(block_state_of $((BP + 1)) 100 "$BPZ")" in *air*) ;; *) fail "the first rising edge left the stone standing: $(block_state_of $((BP + 1)) 100 "$BPZ")" ;; esac
ctl command "setblock $BP 101 $BPZ minecraft:air" >/dev/null
ctl command "setblock $((BP + 1)) 100 $BPZ minecraft:stone" >/dev/null
ctl wait 30 >/dev/null
BPLINE=$(bp_info "$BP" 100 "$BPZ")
[ "$(bp_inv_of "$BPLINE")" = "minecraft:cobblestone x1@0" ] || fail "the held-low signal broke the second stone: $BPLINE"
ctl command "setblock $BP 101 $BPZ minecraft:redstone_block" >/dev/null
BPOK=""
for _ in $(seq 1 40); do
    BPLINE=$(bp_info "$BP" 100 "$BPZ")
    if [ "$(bp_inv_of "$BPLINE")" = "minecraft:cobblestone x2@0" ]; then BPOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the second rising edge: $BPLINE | cell=$(block_state_of $((BP + 1)) 100 "$BPZ")"
[ -n "$BPOK" ] || fail "the second rising edge did not merge its drop to x2 in slot 0: $BPLINE"
case "$(block_state_of $((BP + 1)) 100 "$BPZ")" in *air*) ;; *) fail "the second stone was not removed: $(block_state_of $((BP + 1)) 100 "$BPZ")" ;; esac
ctl command "setblock $BP 101 $BPZ minecraft:air" >/dev/null
# The placer: one fed stone block is set in the faced cell and the slot is spent.
feed "$BP_PLACE" 100 "$BPZ" minecraft:stone 1
BPOK=""
for _ in $(seq 1 40); do
    BPLINE=$(bp_info "$BP_PLACE" 100 "$BPZ")
    if [ "$(bp_inv_of "$BPLINE")" = empty ]; then
        case "$(block_state_of $((BP_PLACE + 1)) 100 "$BPZ")" in "minecraft:stone"*) BPOK=yes; break ;; esac
    fi
    ctl wait 10 >/dev/null
done
echo "  placer after feeding: $BPLINE | cell=$(block_state_of $((BP_PLACE + 1)) 100 "$BPZ")"
[ -n "$BPOK" ] || fail "the placer did not set its fed stone in the faced cell and spend it: $BPLINE"
# The occupied differential: a stone already in the faced cell refuses the placement and
# the fed dirt stays in slot 0.
feed "$BP_OCC" 100 "$BPZ" minecraft:dirt 1
ctl wait 40 >/dev/null
BPLINE=$(bp_info "$BP_OCC" 100 "$BPZ")
echo "  occupied placer: $BPLINE | cell=$(block_state_of $((BP_OCC + 1)) 100 "$BPZ")"
[ "$(bp_inv_of "$BPLINE")" = "minecraft:dirt x1@0" ] || fail "the occupied placer spent its fed dirt: $BPLINE"
case "$(block_state_of $((BP_OCC + 1)) 100 "$BPZ")" in "minecraft:stone"*) ;; *) fail "the occupied cell changed: $(block_state_of $((BP_OCC + 1)) 100 "$BPZ")" ;; esac
echo "  the level-mode breaker collected exactly one cobblestone (taken x1, comparator 1 then 0 at the take); the powered and west-facing breakers kept their stones; pulse mode fired once per rising edge and merged to x2; the placer set its fed stone and spent it while the occupied placer kept its dirt"

echo "== the Long-Range Breaker: a charged walk breaks the wall in order at 5 FE a block, an undercharged pulse firing waits for its edge, and the ninth cell is out of range (0.2.29) =="
# TileEntityLongRangeBreaker.doWork (cd9d9c63): RANGE=8, ENERGY_USE=5, buffer
# CustomEnergyStorage(10000,20,0). A firing needs >=40 FE stored first, then visits cells
# 1..8 in order — air and unbreakable cells are stepped over, not stopping points — and
# charges 5 FE per block actually broken. Level mode free-runs the same 15-tick cycle as
# the breaker; pulse mode (a redstone-torch click) fires doWork once per rising edge.
LRB=40; LRB_UNDER=52; LRB_RANGE=64; LRBZ=-40
ctl command "fill 38 99 $LRBZ 75 99 $LRBZ minecraft:stone" >/dev/null
ctl command "fill 38 100 $LRBZ 75 102 $LRBZ minecraft:air" >/dev/null
ctl command "fill 38 99 -44 75 99 -41 minecraft:stone" >/dev/null
ctl command "fill 38 100 -44 75 102 -41 minecraft:air" >/dev/null
ctl command "setblock $LRB 100 $LRBZ actuallyadditions:long_range_breaker[facing=east]" >/dev/null
ctl command "setblock 41 100 $LRBZ minecraft:stone" >/dev/null
ctl command "setblock 42 100 $LRBZ minecraft:stone" >/dev/null
ctl command "setblock 43 100 $LRBZ minecraft:stone" >/dev/null
ctl command "setblock 44 100 $LRBZ minecraft:bedrock" >/dev/null
ctl command "setblock 45 100 $LRBZ minecraft:stone" >/dev/null
ctl command "setblock 47 100 $LRBZ minecraft:stone" >/dev/null
ctl command "setblock $LRB_UNDER 100 $LRBZ actuallyadditions:long_range_breaker[facing=east]" >/dev/null
ctl command "setblock $LRB_RANGE 100 $LRBZ actuallyadditions:long_range_breaker[facing=east]" >/dev/null
ctl command "setblock 72 100 $LRBZ minecraft:stone" >/dev/null
ctl command "setblock 73 100 $LRBZ minecraft:stone" >/dev/null
ctl wait 12
expect_block "$LRB" 100 "$LRBZ" actuallyadditions:long_range_breaker
expect_block "$LRB_UNDER" 100 "$LRBZ" actuallyadditions:long_range_breaker
expect_block "$LRB_RANGE" 100 "$LRBZ" actuallyadditions:long_range_breaker
# Charged to exactly 100 FE: one firing breaks the five stones (cells 1,2,3, the one behind
# the bedrock at cell 4, and the one behind the air gap at cell 6) for 5 FE each — 75 left.
charge "$LRB" 100 "$LRBZ" 100 >/dev/null
LRBOK=""
for _ in $(seq 1 40); do
    LRB_FRAGMENT=$(lb_info "$LRB" 100 "$LRBZ")
    if [ "$(bp_inv_of "$LRB_FRAGMENT")" = "minecraft:cobblestone x5@0" ] && [ "$(lb_energy_of "$LRB_FRAGMENT")" = 75 ]; then LRBOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  charged walk: $LRB_FRAGMENT | cells 41=$(block_state_of 41 100 "$LRBZ") 42=$(block_state_of 42 100 "$LRBZ") 43=$(block_state_of 43 100 "$LRBZ") 44=$(block_state_of 44 100 "$LRBZ") 45=$(block_state_of 45 100 "$LRBZ") 47=$(block_state_of 47 100 "$LRBZ")"
[ -n "$LRBOK" ] || fail "the charged long-range breaker did not break five stones for exactly 25 FE (100 -> 75): $LRB_FRAGMENT"
[ "$(bp_comparator_of "$LRB_FRAGMENT")" = 1 ] || fail "five items in nine slots should read comparator 1: $LRB_FRAGMENT"
for cell in 41 42 43 45 47; do
    case "$(block_state_of $cell 100 "$LRBZ")" in *air*) ;; *) fail "walk cell $cell was not broken: $(block_state_of $cell 100 "$LRBZ")" ;; esac
done
case "$(block_state_of 44 100 "$LRBZ")" in "minecraft:bedrock"*) ;; *) fail "the bedrock at cell 4 changed: $(block_state_of 44 100 "$LRBZ")" ;; esac
if [ "$SELFTEST" = long-range-breaker ]; then
    [ "$(bp_inv_of "$LRB_FRAGMENT")" = empty ] || fail "SELFTEST long-range-breaker: the charged walk collected its five cobblestone drops (the real assertion); the flipped assertion 'the inventory stays empty' fails, so the real one can fail"
    fail "SELFTEST long-range-breaker: the flipped assertion passed (nothing collected), so the counterfactual proves nothing"
fi
# The undercharged differential in pulse mode: at 39 FE the gate (ENERGY_USE*RANGE) holds
# the firing even though 39 FE could pay for seven blocks; at exactly 40 FE it still needs
# a rising edge; the edge then breaks the three-stone wall for 15 FE, leaving 25.
click_with minecraft:redstone_torch "$LRB_UNDER" 100 "$LRBZ"
LRBOK=""
for _ in $(seq 1 25); do
    LRB_FRAGMENT=$(lb_info "$LRB_UNDER" 100 "$LRBZ")
    if [ "$(bp_mode_of "$LRB_FRAGMENT")" = Pulse ]; then LRBOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  after the torch click: $LRB_FRAGMENT"
[ -n "$LRBOK" ] || fail "the redstone torch did not switch the long-range breaker to pulse mode: $LRB_FRAGMENT"
ctl command "setblock 53 100 $LRBZ minecraft:stone" >/dev/null
ctl command "setblock 54 100 $LRBZ minecraft:stone" >/dev/null
ctl command "setblock 55 100 $LRBZ minecraft:stone" >/dev/null
charge "$LRB_UNDER" 100 "$LRBZ" 39 >/dev/null
ctl wait 48 >/dev/null
LRB_FRAGMENT=$(lb_info "$LRB_UNDER" 100 "$LRBZ")
echo "  undercharged at 39 FE: $LRB_FRAGMENT | cell=$(block_state_of 53 100 "$LRBZ")"
[ "$(bp_inv_of "$LRB_FRAGMENT")" = empty ] || fail "a 39 FE long-range breaker collected past upstream's 40 FE gate: $LRB_FRAGMENT"
[ "$(lb_energy_of "$LRB_FRAGMENT")" = 39 ] || fail "the undercharged breaker spent FE: $LRB_FRAGMENT"
case "$(block_state_of 53 100 "$LRBZ")" in "minecraft:stone"*) ;; *) fail "the 39 FE gate let a break happen: $(block_state_of 53 100 "$LRBZ")" ;; esac
charge "$LRB_UNDER" 100 "$LRBZ" 40 >/dev/null
ctl wait 48 >/dev/null
LRB_FRAGMENT=$(lb_info "$LRB_UNDER" 100 "$LRBZ")
echo "  at the 40 FE gate, pulse mode waiting: $LRB_FRAGMENT | cell=$(block_state_of 53 100 "$LRBZ")"
[ "$(bp_inv_of "$LRB_FRAGMENT")" = empty ] || fail "a pulse-mode breaker at the gate fired without a rising edge: $LRB_FRAGMENT"
[ "$(lb_energy_of "$LRB_FRAGMENT")" = 40 ] || fail "the gated pulse breaker spent FE before its edge: $LRB_FRAGMENT"
ctl command "setblock $LRB_UNDER 101 $LRBZ minecraft:redstone_block" >/dev/null
LRBOK=""
for _ in $(seq 1 40); do
    LRB_FRAGMENT=$(lb_info "$LRB_UNDER" 100 "$LRBZ")
    if [ "$(bp_inv_of "$LRB_FRAGMENT")" = "minecraft:cobblestone x3@0" ] && [ "$(lb_energy_of "$LRB_FRAGMENT")" = 25 ]; then LRBOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the rising edge at the gate: $LRB_FRAGMENT | cells 53=$(block_state_of 53 100 "$LRBZ") 54=$(block_state_of 54 100 "$LRBZ") 55=$(block_state_of 55 100 "$LRBZ")"
[ -n "$LRBOK" ] || fail "the rising edge at exactly 40 FE did not break three stones for exactly 15 FE (40 -> 25): $LRB_FRAGMENT"
ctl command "setblock $LRB_UNDER 101 $LRBZ minecraft:air" >/dev/null
# The range boundary: cell 8 (x=72) breaks, cell 9 (x=73) stands.
charge "$LRB_RANGE" 100 "$LRBZ" 100 >/dev/null
LRBOK=""
for _ in $(seq 1 40); do
    LRB_FRAGMENT=$(lb_info "$LRB_RANGE" 100 "$LRBZ")
    if [ "$(bp_inv_of "$LRB_FRAGMENT")" = "minecraft:cobblestone x1@0" ] && [ "$(lb_energy_of "$LRB_FRAGMENT")" = 95 ]; then LRBOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  range boundary: $LRB_FRAGMENT | cell8=$(block_state_of 72 100 "$LRBZ") cell9=$(block_state_of 73 100 "$LRBZ")"
[ -n "$LRBOK" ] || fail "the range rig did not break exactly cell 8 for 5 FE (100 -> 95): $LRB_FRAGMENT"
case "$(block_state_of 72 100 "$LRBZ")" in *air*) ;; *) fail "cell 8 (in range) was not broken: $(block_state_of 72 100 "$LRBZ")" ;; esac
case "$(block_state_of 73 100 "$LRBZ")" in "minecraft:stone"*) ;; *) fail "cell 9 (out of range) changed: $(block_state_of 73 100 "$LRBZ")" ;; esac
echo "  the charged walk broke five stones past a bedrock and an air gap for exactly 25 FE (100 -> 75, cobblestone x5@0, comparator 1); at 39 FE nothing fired, at exactly 40 FE the pulse edge broke three stones for 15 FE (40 -> 25); cell 8 broke and cell 9 stood"

echo "== the Ranged Collector: a clear-delay drop in the ±6 box is collected once the filter whitelists it, the outside drop and the delayed drop wait, and the powered/pulse rigs hold (0.2.30) =="
# TileEntityRangedCollector.activateOnPulse (cd9d9c63): six slots, no FE, RANGE=6. Every tick
# while unpowered in level mode (no cycle counter on this tile) it sweeps AABB(pos-6, pos+6)
# for alive item entities with no pickup delay, adds the whole stack when the filter accepts
# it and the slots hold it, then discards the entity. The filter defaults to an empty
# WHITELIST (FilterSettings(12, true, ...)), so a fresh collector collects nothing until the
# harness filter command (the filter screen's stand-in) whitelists an item. Three rigs: the
# working one, one standing powered from its first tick, and one in pulse mode. The player
# stands south of the row, outside pickup attraction of every summoned drop.
RC=0; RC_OFF=18; RC_PULSE=36; RCZ=-50
ctl command "fill -8 99 $RCZ 44 99 $RCZ minecraft:stone" >/dev/null
ctl command "fill -8 100 $RCZ 44 102 $RCZ minecraft:air" >/dev/null
ctl command "fill -2 99 -58 44 99 -51 minecraft:stone" >/dev/null
ctl command "fill -2 100 -58 44 102 -51 minecraft:air" >/dev/null
ctl wait 8
ctl command "setblock $((RC_OFF - 1)) 100 $RCZ minecraft:redstone_block" >/dev/null
ctl command "setblock $RC 100 $RCZ actuallyadditions:ranged_collector" >/dev/null
ctl command "setblock $RC_OFF 100 $RCZ actuallyadditions:ranged_collector" >/dev/null
ctl command "setblock $RC_PULSE 100 $RCZ actuallyadditions:ranged_collector" >/dev/null
ctl wait 12
expect_block "$RC" 100 "$RCZ" actuallyadditions:ranged_collector
expect_block "$RC_OFF" 100 "$RCZ" actuallyadditions:ranged_collector
expect_block "$RC_PULSE" 100 "$RCZ" actuallyadditions:ranged_collector
ctl tp 0.5 100 -56.5 >/dev/null
ctl wait 6
[ "$(rc_items minecraft:cobblestone "$RC" "$RCZ")" = 0 ] || fail "a cobblestone is already loose in the collector's box: $(rc_items minecraft:cobblestone "$RC" "$RCZ")"
# The fresh collector's empty whitelist accepts nothing: the clear-delay drop waits in the box.
echo "  summon clear-delay cobblestone inside: $(ctl command "summon minecraft:item 2.5 101 $RCZ {Item:{id:\"minecraft:cobblestone\",count:1},PickupDelay:0s}")"
ctl wait 30 >/dev/null
RCLINE=$(rc_info "$RC" 100 "$RCZ")
echo "  before the filter is set: $RCLINE (cobble in box=$(rc_items minecraft:cobblestone "$RC" "$RCZ"))"
[ "$(bp_inv_of "$RCLINE")" = empty ] || fail "a fresh collector (empty whitelist) collected its drop: $RCLINE"
[ "$(rc_items minecraft:cobblestone "$RC" "$RCZ")" = 1 ] || fail "the in-box drop vanished before the filter was set: $(rc_items minecraft:cobblestone "$RC" "$RCZ")"
# Whitelist cobblestone through the harness filter command: the sweep collects it to slot 0
# and the entity is gone.
RCFILTER=$(filter_cmd "$RC" 100 "$RCZ" minecraft:cobblestone)
echo "  filter: $RCFILTER"
case "$RCFILTER" in *"whitelist minecraft:cobblestone"*) ;; *) fail "the harness filter did not whitelist cobblestone: $RCFILTER" ;; esac
RCOK=""
for _ in $(seq 1 40); do
    RCLINE=$(rc_info "$RC" 100 "$RCZ")
    if [ "$(bp_inv_of "$RCLINE")" = "minecraft:cobblestone x1@0" ] && [ "$(rc_items minecraft:cobblestone "$RC" "$RCZ")" = 0 ]; then RCOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the filter: $RCLINE (cobble in box=$(rc_items minecraft:cobblestone "$RC" "$RCZ"))"
[ -n "$RCOK" ] || fail "the whitelisted in-box drop was not collected to slot 0 with its entity gone: $RCLINE"
[ "$(bp_comparator_of "$RCLINE")" = 1 ] || fail "one item in six slots should read comparator 1: $RCLINE"
[ "$(rc_filter_of "$RCLINE")" = "whitelist minecraft:cobblestone" ] || fail "the info line does not name the whitelist filter: $RCLINE"
if [ "$SELFTEST" = ranged-collector ]; then
    [ "$(bp_inv_of "$RCLINE")" = empty ] || fail "SELFTEST ranged-collector: the whitelisted drop was collected to slot 0 (the real assertion); the flipped assertion 'the inventory stays empty' fails, so the real one can fail"
    fail "SELFTEST ranged-collector: the flipped assertion passed (nothing collected), so the counterfactual proves nothing"
fi
RCTAKE=$(take_slot "$RC" 100 "$RCZ" 0)
echo "  take: $RCTAKE"
case "$RCTAKE" in *"took minecraft:cobblestone x1"*) ;; *) fail "the take did not move the collected cobblestone: $RCTAKE" ;; esac
RCLINE=$(rc_info "$RC" 100 "$RCZ")
echo "  after the take: $RCLINE"
[ "$(bp_inv_of "$RCLINE")" = empty ] || fail "the take did not empty slot 0: $RCLINE"
[ "$(bp_comparator_of "$RCLINE")" = 0 ] || fail "an emptied collector should read comparator 0: $RCLINE"
# The filter differential: dirt is not whitelisted, so its in-box drop waits untouched.
ctl command "summon minecraft:item -2.5 101 $RCZ {Item:{id:\"minecraft:dirt\",count:1},PickupDelay:0s}" >/dev/null
ctl wait 40 >/dev/null
RCLINE=$(rc_info "$RC" 100 "$RCZ")
echo "  dirt in the box, unwhitelisted: $RCLINE (dirt in box=$(rc_items minecraft:dirt "$RC" "$RCZ"))"
[ "$(bp_inv_of "$RCLINE")" = empty ] || fail "the collector took an unwhitelisted dirt drop: $RCLINE"
[ "$(rc_items minecraft:dirt "$RC" "$RCZ")" = 1 ] || fail "the unwhitelisted dirt drop was not left standing: $(rc_items minecraft:dirt "$RC" "$RCZ")"
# The outside-box control: a cobblestone drop two blocks past the box edge (x=8.5, box ends
# at 6) is never swept, by this collector or the powered one 18 blocks east (box starts 12).
ctl command "summon minecraft:item 8.5 101 $RCZ {Item:{id:\"minecraft:cobblestone\",count:1},PickupDelay:0s}" >/dev/null
ctl wait 30 >/dev/null
RCLINE=$(rc_info "$RC" 100 "$RCZ")
echo "  outside drop after 30 ticks: $RCLINE (cobble at 8.5=$(rc_items_at minecraft:cobblestone 8 "$RCZ"))"
[ "$(rc_items_at minecraft:cobblestone 8 "$RCZ")" = 1 ] || fail "the outside-box drop did not survive untouched: $(rc_items_at minecraft:cobblestone 8 "$RCZ")"
[ "$(bp_inv_of "$RCLINE")" = empty ] || fail "an outside-box drop reached the collector: $RCLINE"
# The pickup-delay differential: a whitelisted stack still carrying its delay waits; clearing
# the delay (the same write a player's pickup would wait out) lets the next sweep take it.
ctl command "summon minecraft:item -2.5 101 $RCZ {Item:{id:\"minecraft:cobblestone\",count:2},PickupDelay:32767s}" >/dev/null
ctl wait 40 >/dev/null
RCLINE=$(rc_info "$RC" 100 "$RCZ")
echo "  delayed cobblestone x2 in the box: $RCLINE (cobble in box=$(rc_items minecraft:cobblestone "$RC" "$RCZ"))"
[ "$(bp_inv_of "$RCLINE")" = empty ] || fail "the collector took a drop still carrying its pickup delay: $RCLINE"
[ "$(rc_items minecraft:cobblestone "$RC" "$RCZ")" = 1 ] || fail "the delayed drop was not left standing: $(rc_items minecraft:cobblestone "$RC" "$RCZ")"
echo "  clear its delay: $(ctl command "data modify entity @e[type=minecraft:item,nbt={Item:{id:\"minecraft:cobblestone\",count:2}},limit=1,sort=nearest] PickupDelay set value 0s")"
RCOK=""
for _ in $(seq 1 40); do
    RCLINE=$(rc_info "$RC" 100 "$RCZ")
    if [ "$(bp_inv_of "$RCLINE")" = "minecraft:cobblestone x2@0" ] && [ "$(rc_items minecraft:cobblestone "$RC" "$RCZ")" = 0 ]; then RCOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the delay cleared: $RCLINE (cobble in box=$(rc_items minecraft:cobblestone "$RC" "$RCZ"), dirt in box=$(rc_items minecraft:dirt "$RC" "$RCZ"))"
[ -n "$RCOK" ] || fail "the delay-cleared stack was not collected whole to slot 0: $RCLINE"
[ "$(rc_items minecraft:dirt "$RC" "$RCZ")" = 1 ] || fail "the unwhitelisted dirt was swept along with the delayed stack: $(rc_items minecraft:dirt "$RC" "$RCZ")"
# The powered differential: a redstone-powered collector sweeps nothing (level mode), and
# resumes the tick it is unpowered.
filter_cmd "$RC_OFF" 100 "$RCZ" minecraft:cobblestone >/dev/null
RCOK=""
for _ in $(seq 1 25); do
    RCOFFLINE=$(rc_info "$RC_OFF" 100 "$RCZ")
    if [ "$(bp_powered_of "$RCOFFLINE")" = on ]; then RCOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  powered rig: $RCOFFLINE"
[ -n "$RCOK" ] || fail "the powered collector does not read powered: $RCOFFLINE"
ctl command "summon minecraft:item 20.5 101 $RCZ {Item:{id:\"minecraft:cobblestone\",count:1},PickupDelay:0s}" >/dev/null
ctl wait 40 >/dev/null
RCOFFLINE=$(rc_info "$RC_OFF" 100 "$RCZ")
echo "  powered, drop waiting: $RCOFFLINE (cobble in its box=$(rc_items minecraft:cobblestone "$RC_OFF" "$RCZ"))"
[ "$(bp_inv_of "$RCOFFLINE")" = empty ] || fail "a powered collector swept its box: $RCOFFLINE"
[ "$(rc_items minecraft:cobblestone "$RC_OFF" "$RCZ")" = 1 ] || fail "the powered collector's drop was not left standing: $(rc_items minecraft:cobblestone "$RC_OFF" "$RCZ")"
ctl command "setblock $((RC_OFF - 1)) 100 $RCZ minecraft:air" >/dev/null
RCOK=""
for _ in $(seq 1 40); do
    RCOFFLINE=$(rc_info "$RC_OFF" 100 "$RCZ")
    if [ "$(bp_inv_of "$RCOFFLINE")" = "minecraft:cobblestone x1@0" ] && [ "$(bp_powered_of "$RCOFFLINE")" = off ]; then RCOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after unpowering: $RCOFFLINE (cobble in its box=$(rc_items minecraft:cobblestone "$RC_OFF" "$RCZ"))"
[ -n "$RCOK" ] || fail "the unpowered collector did not sweep its waiting drop: $RCOFFLINE"
# The pulse differential: in pulse mode the collector waits for a rising edge, then sweeps once.
filter_cmd "$RC_PULSE" 100 "$RCZ" minecraft:cobblestone >/dev/null
click_with minecraft:redstone_torch "$RC_PULSE" 100 "$RCZ"
RCOK=""
for _ in $(seq 1 25); do
    RCPULSELINE=$(rc_info "$RC_PULSE" 100 "$RCZ")
    if [ "$(bp_mode_of "$RCPULSELINE")" = Pulse ]; then RCOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  after the torch click: $RCPULSELINE"
[ -n "$RCOK" ] || fail "the redstone torch did not switch the collector to pulse mode: $RCPULSELINE"
case "$(block_state_of $RC_PULSE 101 "$RCZ")" in ""|"minecraft:air"*) ;; *) fail "the torch click placed the torch instead of claiming it: $(block_state_of $RC_PULSE 101 "$RCZ")" ;; esac
ctl command "summon minecraft:item 38.5 101 $RCZ {Item:{id:\"minecraft:cobblestone\",count:1},PickupDelay:0s}" >/dev/null
ctl wait 40 >/dev/null
RCPULSELINE=$(rc_info "$RC_PULSE" 100 "$RCZ")
echo "  pulse mode, no signal: $RCPULSELINE (cobble in its box=$(rc_items minecraft:cobblestone "$RC_PULSE" "$RCZ"))"
[ "$(bp_inv_of "$RCPULSELINE")" = empty ] || fail "a pulse-mode collector swept without a rising edge: $RCPULSELINE"
[ "$(rc_items minecraft:cobblestone "$RC_PULSE" "$RCZ")" = 1 ] || fail "the pulse rig's drop was not left standing: $(rc_items minecraft:cobblestone "$RC_PULSE" "$RCZ")"
ctl command "setblock $RC_PULSE 101 $RCZ minecraft:redstone_block" >/dev/null
RCOK=""
for _ in $(seq 1 40); do
    RCPULSELINE=$(rc_info "$RC_PULSE" 100 "$RCZ")
    if [ "$(bp_inv_of "$RCPULSELINE")" = "minecraft:cobblestone x1@0" ]; then RCOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the rising edge: $RCPULSELINE (cobble in its box=$(rc_items minecraft:cobblestone "$RC_PULSE" "$RCZ"))"
[ -n "$RCOK" ] || fail "the rising edge did not sweep the pulse collector's drop into slot 0: $RCPULSELINE"
ctl command "setblock $RC_PULSE 101 $RCZ minecraft:air" >/dev/null
echo "  a fresh collector (empty whitelist) left its in-box drop standing; whitelisting cobblestone collected it whole to slot 0 with the entity gone (taken x1, comparator 1 then 0); unwhitelisted dirt and the outside-box cobblestone waited untouched, a delayed x2 stack waited until its delay cleared and then landed x2@0; the powered rig swept nothing until unpowered, and the pulse rig swept once on its rising edge"

echo "== the Vertical Digger: an uncharged rig stalls on its first cell, a charged one mines the top layer in raster order at 650 FE a block and stops at the layer below, a powered rig freezes (no pulse mode on this tile), and ore-only mode breaks only ores at triple cost (0.2.31) =="
# TileEntityVerticalDigger (cd9d9c63): buffer CustomEnergyStorage(200000,2000,0), nine slots,
# ENERGY_USE_PER_BLOCK=650 (x3 in ore-only mode), DEFAULT_RANGE=2. serverTick mines one cell
# every fifth tick while unpowered: checkY starts at the layer under the machine, checkX/Z at
# -range, advancing x, then z, then down a layer. mine() charges only for a block actually
# broken whose drops fit; air/unbreakable/refused cells are stepped over free, and an
# unpayable call (or drops that fit nowhere) stalls the walk on that cell. The tile overrides
# neither isRedstoneToggle nor activateOnPulse, so a neighbour signal only freezes it — there
# is no pulse mode to toggle. Three rigs on the row z=-60: the working shaft at x=0 (two stone
# layers, a bedrock centre cell, a coal ore as the layer's last cell, stone one block past the
# ±2 boundary on +x and +z), a powered rig at x=36, and an ore-only rig at x=54.
VD=0; VD_PWR=36; VD_ORE=54; VDZ=-60
ctl command "fill -4 98 $VDZ 4 99 $VDZ minecraft:stone" >/dev/null
ctl command "fill -4 98 $((VDZ - 2)) 4 99 $((VDZ + 2)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((VDZ - 4)) 62 102 $((VDZ + 4)) minecraft:air" >/dev/null
ctl command "fill 32 98 $VDZ 40 99 $VDZ minecraft:stone" >/dev/null
ctl command "fill 32 98 $((VDZ - 2)) 40 99 $((VDZ + 2)) minecraft:stone" >/dev/null
ctl command "fill 50 98 $VDZ 58 99 $VDZ minecraft:stone" >/dev/null
ctl command "fill 50 98 $((VDZ - 2)) 58 99 $((VDZ + 2)) minecraft:stone" >/dev/null
ctl command "setblock 0 99 $VDZ minecraft:bedrock" >/dev/null
ctl command "setblock 2 99 $((VDZ + 2)) minecraft:coal_ore" >/dev/null
ctl command "setblock $VD 100 $VDZ actuallyadditions:vertical_digger" >/dev/null
ctl command "setblock $((VD_PWR - 1)) 100 $VDZ minecraft:redstone_block" >/dev/null
ctl command "setblock $VD_PWR 100 $VDZ actuallyadditions:vertical_digger" >/dev/null
ctl command "setblock $VD_ORE 100 $VDZ actuallyadditions:vertical_digger" >/dev/null
ctl command "setblock 53 99 $((VDZ - 2)) minecraft:coal_ore" >/dev/null
ctl wait 12
expect_block "$VD" 100 "$VDZ" actuallyadditions:vertical_digger
expect_block "$VD_PWR" 100 "$VDZ" actuallyadditions:vertical_digger
expect_block "$VD_ORE" 100 "$VDZ" actuallyadditions:vertical_digger
# Uncharged: the walk starts (check at the first cell) and stalls there — every cell stands,
# nothing is collected, no FE exists to spend.
ctl wait 30 >/dev/null
VDLINE=$(vd_info "$VD" 100 "$VDZ")
echo "  uncharged: $VDLINE | first cell=$(block_state_of -2 99 $((VDZ - 2)))"
[ "$(vd_energy_of "$VDLINE")" = 0 ] || fail "the uncharged digger holds FE: $VDLINE"
[ "$(bp_inv_of "$VDLINE")" = empty ] || fail "an uncharged digger collected: $VDLINE"
[ "$(vd_check_of "$VDLINE")" = "-2,99,-2" ] || fail "the uncharged digger's walk did not start at the first cell: $VDLINE"
case "$(block_state_of -2 99 $((VDZ - 2)))" in "minecraft:stone"*) ;; *) fail "the uncharged digger's first cell changed: $(block_state_of -2 99 $((VDZ - 2)))" ;; esac
# Charged to exactly one top layer (24 breakable cells: 25 minus the bedrock centre, at
# 650 FE each = 15,600): the walk removes the layer in raster order — the coal ore is its
# last cell, dropping coal among the cobblestone (the pickaxe tool, slice 26's fix) — and
# stops at 0 FE on the next layer's first cell, which stands.
charge "$VD" 100 "$VDZ" 15600 >/dev/null
VDOK=""
for _ in $(seq 1 80); do
    VDLINE=$(vd_info "$VD" 100 "$VDZ")
    if [ "$(bp_inv_of "$VDLINE")" = "minecraft:cobblestone x23@0, minecraft:coal x1@1" ] && [ "$(vd_energy_of "$VDLINE")" = 0 ]; then VDOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  charged shaft: $VDLINE | first=$(block_state_of -2 99 $((VDZ - 2))) centre=$(block_state_of 0 99 $VDZ) last=$(block_state_of 2 99 $((VDZ + 2))) below=$(block_state_of -2 98 $((VDZ - 2))) outx=$(block_state_of 3 99 $VDZ) outz=$(block_state_of 0 99 $((VDZ + 3)))"
[ -n "$VDOK" ] || fail "the charged digger did not mine its top layer for exactly 15600 FE (cobblestone x23@0, coal x1@1, 0 left): $VDLINE"
[ "$(bp_comparator_of "$VDLINE")" = 1 ] || fail "24 items in nine slots should read comparator 1: $VDLINE"
[ "$(vd_check_of "$VDLINE")" = "-2,98,-2" ] || fail "the spent digger did not stall on the next layer's first cell: $VDLINE"
case "$(block_state_of -2 99 $((VDZ - 2)))" in *air*) ;; *) fail "the first shaft cell was not removed: $(block_state_of -2 99 $((VDZ - 2)))" ;; esac
case "$(block_state_of 0 99 $VDZ)" in "minecraft:bedrock"*) ;; *) fail "the bedrock centre cell changed: $(block_state_of 0 99 $VDZ)" ;; esac
case "$(block_state_of 2 99 $((VDZ + 2)))" in *air*) ;; *) fail "the coal ore cell (the layer's last) was not removed: $(block_state_of 2 99 $((VDZ + 2)))" ;; esac
case "$(block_state_of -2 98 $((VDZ - 2)))" in "minecraft:stone"*) ;; *) fail "the layer below was mined past the buffer: $(block_state_of -2 98 $((VDZ - 2)))" ;; esac
case "$(block_state_of 3 99 $VDZ)" in "minecraft:stone"*) ;; *) fail "the +x out-of-range cell changed: $(block_state_of 3 99 $VDZ)" ;; esac
case "$(block_state_of 0 99 $((VDZ + 3)))" in "minecraft:stone"*) ;; *) fail "the +z out-of-range cell changed: $(block_state_of 0 99 $((VDZ + 3)))" ;; esac
if [ "$SELFTEST" = vertical-digger ]; then
    [ "$(bp_inv_of "$VDLINE")" = empty ] || fail "SELFTEST vertical-digger: the charged digger mined its layer to cobblestone x23@0 and coal x1@1 (the real assertion); the flipped assertion 'the inventory stays empty' fails, so the real one can fail"
    fail "SELFTEST vertical-digger: the flipped assertion passed (nothing mined), so the counterfactual proves nothing"
fi
VDTAKE=$(take_slot "$VD" 100 "$VDZ" 0)
echo "  take: $VDTAKE"
case "$VDTAKE" in *"took minecraft:cobblestone x23"*) ;; *) fail "the take did not move the mined cobblestone: $VDTAKE" ;; esac
VDLINE=$(vd_info "$VD" 100 "$VDZ")
echo "  after the take: $VDLINE"
[ "$(bp_inv_of "$VDLINE")" = "minecraft:coal x1@1" ] || fail "the take did not leave exactly the coal in slot 1: $VDLINE"
# The powered differential: a neighbour signal freezes the walk (this tile has no pulse
# mode — a signal never starts a firing cycle here, it only holds the walk still), and
# removing the signal resumes it on the next fifth tick. Charged to exactly one block's
# fee (650 FE) so the resume is exact: one cell mined, buffer at 0.
charge "$VD_PWR" 100 "$VDZ" 650 >/dev/null
ctl wait 60 >/dev/null
VDPOWLINE=$(vd_info "$VD_PWR" 100 "$VDZ")
echo "  powered digger: $VDPOWLINE | first cell=$(block_state_of $((VD_PWR - 2)) 99 $((VDZ - 2)))"
[ "$(bp_powered_of "$VDPOWLINE")" = on ] || fail "the powered digger does not read powered: $VDPOWLINE"
[ "$(bp_inv_of "$VDPOWLINE")" = empty ] || fail "a powered digger collected: $VDPOWLINE"
[ "$(vd_energy_of "$VDPOWLINE")" = 650 ] || fail "a powered digger spent FE: $VDPOWLINE"
case "$(block_state_of $((VD_PWR - 2)) 99 $((VDZ - 2)))" in "minecraft:stone"*) ;; *) fail "the powered digger's first cell changed: $(block_state_of $((VD_PWR - 2)) 99 $((VDZ - 2)))" ;; esac
ctl command "setblock $((VD_PWR - 1)) 100 $VDZ minecraft:air" >/dev/null
VDOK=""
for _ in $(seq 1 40); do
    VDPOWLINE=$(vd_info "$VD_PWR" 100 "$VDZ")
    if [ "$(bp_inv_of "$VDPOWLINE")" = "minecraft:cobblestone x1@0" ] && [ "$(vd_energy_of "$VDPOWLINE")" = 0 ]; then VDOK=yes; break; fi
    ctl wait 5 >/dev/null
done
echo "  after unpowering: $VDPOWLINE | first cell=$(block_state_of $((VD_PWR - 2)) 99 $((VDZ - 2)))"
[ -n "$VDOK" ] || fail "the unpowered digger did not resume and mine exactly one cell for 650 FE (650 -> 0): $VDPOWLINE"
# Ore-only mode (the harness `ores` command stands in for the blocked GUI button): stone
# cells are stepped over free, the one coal ore breaks at triple cost (1,950 FE), and the
# walk then stalls on the next stone cell with the buffer empty.
VDORES=$(ores_cmd "$VD_ORE" 100 "$VDZ")
echo "  ores: $VDORES"
case "$VDORES" in *"ores actuallyadditions:vertical_digger at $VD_ORE,100,$VDZ: on"*) ;; *) fail "the harness ores command did not switch ore-only mode on: $VDORES" ;; esac
charge "$VD_ORE" 100 "$VDZ" 1950 >/dev/null
VDOK=""
for _ in $(seq 1 40); do
    VDORELINE=$(vd_info "$VD_ORE" 100 "$VDZ")
    if [ "$(bp_inv_of "$VDORELINE")" = "minecraft:coal x1@0" ] && [ "$(vd_energy_of "$VDORELINE")" = 0 ]; then VDOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  ore-only shaft: $VDORELINE | stone=$(block_state_of $((VD_ORE - 2)) 99 $((VDZ - 2))) ore=$(block_state_of $((VD_ORE - 1)) 99 $((VDZ - 2))) next=$(block_state_of $VD_ORE 99 $((VDZ - 2)))"
[ -n "$VDOK" ] || fail "the ore-only digger did not break exactly its coal ore for 1950 FE (coal x1@0, 0 left): $VDORELINE"
[ "$(vd_ores_of "$VDORELINE")" = on ] || fail "the info line does not read ores on: $VDORELINE"
[ "$(vd_check_of "$VDORELINE")" = "0,99,-2" ] || fail "the ore-only digger did not stall on the stone cell after the ore: $VDORELINE"
case "$(block_state_of $((VD_ORE - 2)) 99 $((VDZ - 2)))" in "minecraft:stone"*) ;; *) fail "ore-only mode broke a stone cell: $(block_state_of $((VD_ORE - 2)) 99 $((VDZ - 2)))" ;; esac
case "$(block_state_of $((VD_ORE - 1)) 99 $((VDZ - 2)))" in *air*) ;; *) fail "ore-only mode left its coal ore standing: $(block_state_of $((VD_ORE - 1)) 99 $((VDZ - 2)))" ;; esac
case "$(block_state_of $VD_ORE 99 $((VDZ - 2)))" in "minecraft:stone"*) ;; *) fail "the stone cell after the ore changed: $(block_state_of $VD_ORE 99 $((VDZ - 2)))" ;; esac
echo "  an uncharged digger stalled on its first cell (check -2,99,-2, every cell standing); charged to exactly 15600 FE it mined the whole top layer in raster order past the bedrock centre (cobblestone x23@0, coal x1@1 from the last cell, comparator 1, taken x23) and stalled at 0 FE on the layer below with the ±2 boundary cells standing; the powered rig froze at 650 FE and mined exactly one cell for it once unpowered; ore-only mode stepped over stone and broke only the coal ore for 1950 FE"

echo "== the Automatic Precision Dropper: one item per firing from the first filled slot at the faced cell, held under signal, once per rising edge in pulse mode (0.2.32) =="
# TileEntityDropper (cd9d9c63): nine slots, no FE storage, isRedstoneToggle()=true.
# Level mode: currentTime reloads to 5 and counts down only while unpowered, so it
# fires every sixth tick; doWork drops a count-1 copy of the FIRST filled slot's
# stack at the faced cell's centre with zero velocity and shrinks that slot by one
# — a count-3 stack loses exactly one item per firing, not the whole stack. Pulse
# mode (a redstone-torch click toggles it) fires once per rising edge instead.
# Three rigs facing east on the fresh row z=-70: the level rig at x=0 fed a count-1
# cobblestone (the exact-stack case: dropped whole, slot emptied), a powered rig at
# x=12 whose redstone block lands before the machine (cycle frozen from tick one,
# the fluid leg's timing lesson), and a pulse rig at x=20 fed dirt x3 with a
# cobblestone behind it. The player stands two blocks south of every faced cell,
# outside item pickup reach of the drops.
DRP=0; DRP_PWR=12; DRP_PULSE=20; DRZ=-70
ctl command "kill @e[type=item]" >/dev/null
ctl command "fill -4 99 $DRZ 24 99 $DRZ minecraft:stone" >/dev/null
ctl command "fill -4 100 $DRZ 24 102 $DRZ minecraft:air" >/dev/null
ctl command "fill -4 99 $((DRZ - 4)) 24 99 $((DRZ - 1)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((DRZ - 4)) 24 102 $((DRZ - 1)) minecraft:air" >/dev/null
ctl wait 8
ctl command "setblock $((DRP_PWR - 1)) 100 $DRZ minecraft:redstone_block" >/dev/null
ctl command "setblock $DRP 100 $DRZ actuallyadditions:dropper[facing=east]" >/dev/null
ctl command "setblock $DRP_PWR 100 $DRZ actuallyadditions:dropper[facing=east]" >/dev/null
ctl command "setblock $DRP_PULSE 100 $DRZ actuallyadditions:dropper[facing=east]" >/dev/null
ctl wait 12
expect_block "$DRP" 100 "$DRZ" actuallyadditions:dropper
expect_block "$DRP_PWR" 100 "$DRZ" actuallyadditions:dropper
expect_block "$DRP_PULSE" 100 "$DRZ" actuallyadditions:dropper
# Level mode, count-1 stack: dropped whole at the faced cell within a cycle, slot emptied.
feed "$DRP" 100 "$DRZ" minecraft:cobblestone 1
DROK=""
for _ in $(seq 1 40); do
    DRLINE=$(dr_info "$DRP" 100 "$DRZ")
    if [ "$(bp_inv_of "$DRLINE")" = empty ] && [ "$(dp_at minecraft:cobblestone $((DRP + 1)) "$DRZ")" = 1 ]; then DROK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  level drop: $DRLINE | faced cell items: $(ctl entities 40 item | jq -c --argjson fx $((DRP + 1)) --argjson fz "$DRZ" '[.entities[] | select(.item.item == "minecraft:cobblestone") | select(.pos[0] >= $fx and .pos[0] < ($fx + 1) and .pos[2] >= $fz and .pos[2] < ($fz + 1)) | {item: .item.item, count: (.item.count // 1), pos}]')"
[ -n "$DROK" ] || fail "the fed dropper did not drop its count-1 cobblestone at the faced cell and empty slot 0: $DRLINE (faced=$(dp_at minecraft:cobblestone $((DRP + 1)) "$DRZ"))"
[ "$(bp_comparator_of "$DRLINE")" = 0 ] || fail "an emptied dropper should read comparator 0: $DRLINE"
if [ "$SELFTEST" = dropper ]; then
    [ "$(bp_inv_of "$DRLINE")" = "minecraft:cobblestone x1@0" ] || fail "SELFTEST dropper: the fed dropper dropped its count-1 cobblestone stack at the faced cell and emptied slot 0 (the real assertion); the flipped assertion 'the stack stays in slot 0' fails, so the real one can fail"
    fail "SELFTEST dropper: the flipped assertion passed (the stack stayed), so the counterfactual proves nothing"
fi
# The powered differential: a neighbour signal freezes the free-running cycle; the
# fed stack stays put until the signal goes, then exactly one item drops.
feed "$DRP_PWR" 100 "$DRZ" minecraft:cobblestone 1
ctl wait 40 >/dev/null
DRPOWLINE=$(dr_info "$DRP_PWR" 100 "$DRZ")
echo "  powered dropper: $DRPOWLINE | faced cobble=$(dp_at minecraft:cobblestone $((DRP_PWR + 1)) "$DRZ")"
[ "$(bp_powered_of "$DRPOWLINE")" = on ] || fail "the powered dropper does not read powered: $DRPOWLINE"
[ "$(bp_inv_of "$DRPOWLINE")" = "minecraft:cobblestone x1@0" ] || fail "a powered dropper dropped its stack: $DRPOWLINE"
[ "$(dp_at minecraft:cobblestone $((DRP_PWR + 1)) "$DRZ")" = 0 ] || fail "a powered dropper spawned an item at its faced cell"
ctl command "setblock $((DRP_PWR - 1)) 100 $DRZ minecraft:air" >/dev/null
DROK=""
for _ in $(seq 1 40); do
    DRPOWLINE=$(dr_info "$DRP_PWR" 100 "$DRZ")
    if [ "$(bp_inv_of "$DRPOWLINE")" = empty ] && [ "$(dp_at minecraft:cobblestone $((DRP_PWR + 1)) "$DRZ")" = 1 ]; then DROK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after unpowering: $DRPOWLINE | faced cobble=$(dp_at minecraft:cobblestone $((DRP_PWR + 1)) "$DRZ")"
[ -n "$DROK" ] || fail "the unpowered dropper did not resume and drop its one cobblestone: $DRPOWLINE"
# Pulse mode: the torch toggle lands while the rig is empty, then a fed dirt x3 stack
# waits for its edges — each rising edge drops exactly one dirt from slot 0.
click_with minecraft:redstone_torch "$DRP_PULSE" 100 "$DRZ"
DROK=""
for _ in $(seq 1 25); do
    DRPULSELINE=$(dr_info "$DRP_PULSE" 100 "$DRZ")
    if [ "$(bp_mode_of "$DRPULSELINE")" = Pulse ]; then DROK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  after the torch click: $DRPULSELINE"
[ -n "$DROK" ] || fail "the redstone torch did not switch the dropper to pulse mode: $DRPULSELINE"
case "$(block_state_of $DRP_PULSE 101 "$DRZ")" in ""|"minecraft:air"*) ;; *) fail "the torch click placed the torch instead of claiming it: $(block_state_of $DRP_PULSE 101 "$DRZ")" ;; esac
feed "$DRP_PULSE" 100 "$DRZ" minecraft:dirt 3
ctl wait 40 >/dev/null
DRPULSELINE=$(dr_info "$DRP_PULSE" 100 "$DRZ")
echo "  pulse rig fed: $DRPULSELINE | faced dirt=$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ")"
[ "$(bp_inv_of "$DRPULSELINE")" = "minecraft:dirt x3@0" ] || fail "the pulse rig did not hold its fed dirt x3: $DRPULSELINE"
[ "$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ")" = 0 ] || fail "a pulse-mode dropper free-ran and dropped without a rising edge"
ctl command "setblock $DRP_PULSE 101 $DRZ minecraft:redstone_block" >/dev/null
DROK=""
for _ in $(seq 1 40); do
    DRPULSELINE=$(dr_info "$DRP_PULSE" 100 "$DRZ")
    if [ "$(bp_inv_of "$DRPULSELINE")" = "minecraft:dirt x2@0" ] && [ "$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ")" = 1 ]; then DROK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the first rising edge: $DRPULSELINE | faced dirt=$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ")"
[ -n "$DROK" ] || fail "the first rising edge did not drop exactly one dirt (x3 -> x2): $DRPULSELINE"
ctl wait 30 >/dev/null
DRPULSELINE=$(dr_info "$DRP_PULSE" 100 "$DRZ")
[ "$(bp_inv_of "$DRPULSELINE")" = "minecraft:dirt x2@0" ] || fail "the held-high signal dropped again without a new edge: $DRPULSELINE"
[ "$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ")" = 1 ] || fail "the held-high signal spawned a second dirt"
ctl command "setblock $DRP_PULSE 101 $DRZ minecraft:air" >/dev/null
ctl wait 10 >/dev/null
ctl command "setblock $DRP_PULSE 101 $DRZ minecraft:redstone_block" >/dev/null
DROK=""
for _ in $(seq 1 40); do
    DRPULSELINE=$(dr_info "$DRP_PULSE" 100 "$DRZ")
    if [ "$(bp_inv_of "$DRPULSELINE")" = "minecraft:dirt x1@0" ] && [ "$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ")" = 2 ]; then DROK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the second rising edge: $DRPULSELINE | faced dirt=$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ")"
[ -n "$DROK" ] || fail "the second rising edge did not drop exactly one more dirt (x2 -> x1): $DRPULSELINE"
# First-filled-slot order: a cobblestone fed behind the dirt waits in slot 1 while
# slot 0 still holds dirt; the next edge drops the dirt, the one after the cobblestone.
ctl command "setblock $DRP_PULSE 101 $DRZ minecraft:air" >/dev/null
feed "$DRP_PULSE" 100 "$DRZ" minecraft:cobblestone 1
ctl wait 12 >/dev/null
DRPULSELINE=$(dr_info "$DRP_PULSE" 100 "$DRZ")
echo "  pulse rig re-fed: $DRPULSELINE"
[ "$(bp_inv_of "$DRPULSELINE")" = "minecraft:dirt x1@0, minecraft:cobblestone x1@1" ] || fail "the cobblestone did not land behind the dirt in slot 1: $DRPULSELINE"
ctl command "setblock $DRP_PULSE 101 $DRZ minecraft:redstone_block" >/dev/null
DROK=""
for _ in $(seq 1 40); do
    DRPULSELINE=$(dr_info "$DRP_PULSE" 100 "$DRZ")
    if [ "$(bp_inv_of "$DRPULSELINE")" = "minecraft:cobblestone x1@1" ] && [ "$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ")" = 3 ] && [ "$(dp_at minecraft:cobblestone $((DRP_PULSE + 1)) "$DRZ")" = 0 ]; then DROK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the third rising edge: $DRPULSELINE | faced dirt=$(dp_at minecraft:dirt $((DRP_PULSE + 1)) "$DRZ") faced cobble=$(dp_at minecraft:cobblestone $((DRP_PULSE + 1)) "$DRZ")"
[ -n "$DROK" ] || fail "the third rising edge did not drop the first filled slot's dirt ahead of the cobblestone behind it: $DRPULSELINE"
ctl command "setblock $DRP_PULSE 101 $DRZ minecraft:air" >/dev/null
ctl wait 10 >/dev/null
ctl command "setblock $DRP_PULSE 101 $DRZ minecraft:redstone_block" >/dev/null
DROK=""
for _ in $(seq 1 40); do
    DRPULSELINE=$(dr_info "$DRP_PULSE" 100 "$DRZ")
    if [ "$(bp_inv_of "$DRPULSELINE")" = empty ] && [ "$(dp_at minecraft:cobblestone $((DRP_PULSE + 1)) "$DRZ")" = 1 ]; then DROK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  after the fourth rising edge: $DRPULSELINE | faced cobble=$(dp_at minecraft:cobblestone $((DRP_PULSE + 1)) "$DRZ")"
[ -n "$DROK" ] || fail "the fourth rising edge did not drop the cobblestone once slot 0 emptied: $DRPULSELINE"
ctl command "setblock $DRP_PULSE 101 $DRZ minecraft:air" >/dev/null
echo "  the level rig dropped its count-1 cobblestone whole and emptied (comparator 0); the powered rig held its stack under signal and dropped it once unpowered; the pulse rig dropped exactly one dirt per rising edge (x3 -> x2 -> x1, held-high inert), then the dirt ahead of the cobblestone behind it, then the cobblestone"


echo "== the Farmer: a charged rig harvests exactly its mature wheat at 250 FE and replants from its seed side at 350 FE in the same visit, an uncharged and a powered rig hold, dirt is tilled for 700 FE, and a compass click shrinks the walk to 1x1 (0.2.33, minimal wheat subset) =="
# TileEntityFarmer (cd9d9c63): CustomEnergyStorage(100000,1000,0), twelve slots (seeds
# 0..6 automation-in, output 6..12 automation-out), waitTime reload 5 checked every
# sixth tick while unpowered and charged, centre radius+1 along the horizontal facing
# walked in raster order from (0,0). DefaultFarmerBehavior: harvest mature crop at 250
# FE (drops via the empty-tool loot roll; wheat exactly x1, seeds x1..4 to the seed side
# when they fit), then plant the first seed-side wheat seeds into the now-replaceable
# cell at 350 FE behind a 700 FE gate (+350 to till dirt/grass). Four rigs facing east
# on the fresh row z=-80: the main rig at x=0 (mature wheat at its centre x=5, immature
# at x=6, out-of-area mature at x=10), a till rig at x=20 (dirt under its centre x=25),
# a powered rig at x=36 (redstone block placed first), and an area rig at x=52 whose
# compass click shrinks the walk before any charge. Crop growth is frozen for the phase
# (random_tick_speed 0) so ages are exact.
FM=0; FM_TILL=20; FM_PWR=36; FM_AREA=52; FMZ=-80
ctl command "gamerule random_tick_speed 0" >/dev/null
ctl command "fill -4 99 $((FMZ - 4)) 62 99 $((FMZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((FMZ - 4)) 62 102 $((FMZ + 4)) minecraft:air" >/dev/null
ctl command "setblock 5 99 $FMZ minecraft:farmland" >/dev/null
ctl command "setblock 5 100 $FMZ minecraft:wheat[age=7]" >/dev/null
ctl command "setblock 6 99 $FMZ minecraft:farmland" >/dev/null
ctl command "setblock 6 100 $FMZ minecraft:wheat[age=3]" >/dev/null
ctl command "setblock 10 99 $FMZ minecraft:farmland" >/dev/null
ctl command "setblock 10 100 $FMZ minecraft:wheat[age=7]" >/dev/null
ctl command "setblock 25 99 $FMZ minecraft:dirt" >/dev/null
ctl command "setblock 41 99 $FMZ minecraft:farmland" >/dev/null
ctl command "setblock 41 100 $FMZ minecraft:wheat[age=7]" >/dev/null
ctl command "setblock 53 99 $FMZ minecraft:farmland" >/dev/null
ctl command "setblock 53 100 $FMZ minecraft:wheat[age=7]" >/dev/null
ctl command "setblock 57 99 $FMZ minecraft:farmland" >/dev/null
ctl command "setblock 57 100 $FMZ minecraft:wheat[age=7]" >/dev/null
ctl command "setblock $((FM_PWR - 1)) 100 $FMZ minecraft:redstone_block" >/dev/null
ctl command "setblock $FM 100 $FMZ actuallyadditions:farmer[facing=east]" >/dev/null
ctl command "setblock $FM_TILL 100 $FMZ actuallyadditions:farmer[facing=east]" >/dev/null
ctl command "setblock $FM_PWR 100 $FMZ actuallyadditions:farmer[facing=east]" >/dev/null
ctl command "setblock $FM_AREA 100 $FMZ actuallyadditions:farmer[facing=east]" >/dev/null
ctl wait 12
expect_block "$FM" 100 "$FMZ" actuallyadditions:farmer
expect_block "$FM_TILL" 100 "$FMZ" actuallyadditions:farmer
expect_block "$FM_PWR" 100 "$FMZ" actuallyadditions:farmer
expect_block "$FM_AREA" 100 "$FMZ" actuallyadditions:farmer
# Uncharged: the walk never starts (energy 0 freezes the countdown) — the fed seeds stay
# in slot 0 and the mature wheat at the centre stands.
feed "$FM" 100 "$FMZ" minecraft:wheat_seeds 8
ctl wait 40 >/dev/null
FMLINE=$(fm_info "$FM" "$FMZ")
echo "  uncharged farmer: $FMLINE | centre=$(block_state_of 5 100 "$FMZ")"
[ "$(fm_energy_of "$FMLINE")" = 0 ] || fail "the uncharged farmer holds FE: $FMLINE"
[ "$(bp_inv_of "$FMLINE")" = "minecraft:wheat_seeds x8@0" ] || fail "the uncharged farmer spent or moved its fed seeds: $FMLINE"
[ "$(fm_area_of "$FMLINE")" = 9 ] || fail "a fresh farmer's area is not 9x9: $FMLINE"
case "$(block_state_of 5 100 "$FMZ")" in "minecraft:wheat[age=7]"*) ;; *) fail "the uncharged farmer touched its centre wheat: $(block_state_of 5 100 "$FMZ")" ;; esac
# Charged to exactly harvest + replant (250 + 350): the first cell check (the centre)
# harvests the mature wheat (wheat x1 to slot 6, the 1..4 rolled seeds to slot 0) and
# replants one seed from slot 0 in the same visit, leaving 350 FE. The seed count is
# therefore 8 fed + S harvested - 1 planted, with S in 1..4 (the 26.3 wheat roll).
charge "$FM" 100 "$FMZ" 950 >/dev/null
FMOK=""
for _ in $(seq 1 60); do
    FMLINE=$(fm_info "$FM" "$FMZ")
    if [ "$(fm_energy_of "$FMLINE")" = 350 ] && [ -n "$(fm_seed_of "$FMLINE")" ]; then FMOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  charged farmer: $FMLINE | centre=$(block_state_of 5 100 "$FMZ") immature=$(block_state_of 6 100 "$FMZ") outside=$(block_state_of 10 100 "$FMZ")"
[ -n "$FMOK" ] || fail "the charged farmer did not settle at exactly 350 FE with wheat harvested and a seed side to account: $FMLINE centre=$(block_state_of 5 100 "$FMZ")"
case "$(block_state_of 5 100 "$FMZ")" in "minecraft:wheat[age=0]"*) ;; *) fail "the centre cell was not replanted at age 0: $(block_state_of 5 100 "$FMZ")" ;; esac
case "$(block_state_of 6 100 "$FMZ")" in "minecraft:wheat[age=3]"*) ;; *) fail "the immature wheat beside the centre changed: $(block_state_of 6 100 "$FMZ")" ;; esac
case "$(block_state_of 10 100 "$FMZ")" in "minecraft:wheat[age=7]"*) ;; *) fail "the out-of-area wheat changed: $(block_state_of 10 100 "$FMZ")" ;; esac
FMSEEDS=$(fm_seed_of "$FMLINE")
[ "$FMSEEDS" -ge 8 ] && [ "$FMSEEDS" -le 11 ] || fail "seed accounting is not 8 fed + 1..4 harvested - 1 planted (8..11): slot 0 reads $FMSEEDS in $FMLINE"
case "$(bp_inv_of "$FMLINE")" in *"minecraft:wheat x1@6"*) ;; *) fail "the harvest did not land exactly wheat x1 in the output side (slot 6): $FMLINE" ;; esac
[ "$(bp_comparator_of "$FMLINE")" = 1 ] || fail "a farmer holding seeds and one wheat should read comparator 1: $FMLINE"
if [ "$SELFTEST" = farmer ]; then
    [ "$(bp_inv_of "$FMLINE")" = "minecraft:wheat_seeds x8@0" ] || fail "SELFTEST farmer: the charged farmer harvested its mature wheat to wheat x1@6, replants one seed in the same visit and spends exactly 600 FE (950 -> 350) (the real assertion); the flipped assertion 'the inventory holds only the fed seeds' fails, so the real one can fail"
    fail "SELFTEST farmer: the flipped assertion passed (nothing harvested), so the counterfactual proves nothing"
fi
# Till: an empty cell over dirt, charged to exactly the 700 FE gate — till (350) plus
# plant (350) leaves 0 FE, farmland below, wheat age 0 in the cell, seeds x4 -> x3.
feed "$FM_TILL" 100 "$FMZ" minecraft:wheat_seeds 4
charge "$FM_TILL" 100 "$FMZ" 700 >/dev/null
FMOK=""
for _ in $(seq 1 40); do
    FMTILLINE=$(fm_info "$FM_TILL" "$FMZ")
    if [ "$(fm_energy_of "$FMTILLINE")" = 0 ] && [ "$(bp_inv_of "$FMTILLINE")" = "minecraft:wheat_seeds x3@0" ]; then FMOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  till farmer: $FMTILLINE | cell=$(block_state_of 25 100 "$FMZ") below=$(block_state_of 25 99 "$FMZ")"
[ -n "$FMOK" ] || fail "the till rig did not till and plant for exactly 700 FE (seeds x4 -> x3, 0 FE left): $FMTILLINE cell=$(block_state_of 25 100 "$FMZ") below=$(block_state_of 25 99 "$FMZ")"
case "$(block_state_of 25 100 "$FMZ")" in "minecraft:wheat[age=0]"*) ;; *) fail "the till rig's cell is not a fresh wheat: $(block_state_of 25 100 "$FMZ")" ;; esac
case "$(block_state_of 25 99 "$FMZ")" in "minecraft:farmland"*) ;; *) fail "the till rig did not turn its dirt to farmland: $(block_state_of 25 99 "$FMZ")" ;; esac
# Powered: a neighbour signal freezes the whole walk at 600 FE (nothing harvested, the
# centre wheat stands, the fed seeds untouched); unpowering resumes it — harvest for
# 250 leaves 350 FE, below the 700 FE plant gate, so the cell is left air, unreplanted.
feed "$FM_PWR" 100 "$FMZ" minecraft:wheat_seeds 4
charge "$FM_PWR" 100 "$FMZ" 600 >/dev/null
ctl wait 60 >/dev/null
FMPOWLINE=$(fm_info "$FM_PWR" "$FMZ")
echo "  powered farmer: $FMPOWLINE | centre=$(block_state_of 41 100 "$FMZ")"
[ "$(bp_powered_of "$FMPOWLINE")" = on ] || fail "the powered farmer does not read powered: $FMPOWLINE"
[ "$(fm_energy_of "$FMPOWLINE")" = 600 ] || fail "a powered farmer spent FE: $FMPOWLINE"
[ "$(bp_inv_of "$FMPOWLINE")" = "minecraft:wheat_seeds x4@0" ] || fail "a powered farmer harvested or planted: $FMPOWLINE"
case "$(block_state_of 41 100 "$FMZ")" in "minecraft:wheat[age=7]"*) ;; *) fail "the powered farmer touched its centre wheat: $(block_state_of 41 100 "$FMZ")" ;; esac
ctl command "setblock $((FM_PWR - 1)) 100 $FMZ minecraft:air" >/dev/null
FMOK=""
for _ in $(seq 1 40); do
    FMPOWLINE=$(fm_info "$FM_PWR" "$FMZ")
    if [ "$(fm_energy_of "$FMPOWLINE")" = 350 ]; then FMOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  after unpowering: $FMPOWLINE | centre=$(block_state_of 41 100 "$FMZ")"
[ -n "$FMOK" ] || fail "the unpowered farmer did not harvest exactly once for 250 FE (600 -> 350): $FMPOWLINE"
case "$(block_state_of 41 100 "$FMZ")" in *air*) ;; *) fail "the centre cell should stand unreplanted below the plant gate: $(block_state_of 41 100 "$FMZ")" ;; esac
case "$(bp_inv_of "$FMPOWLINE")" in *"minecraft:wheat x1@6"*) ;; *) fail "the resumed harvest did not land wheat x1@6: $FMPOWLINE" ;; esac
FMPSEEDS=$(fm_seed_of "$FMPOWLINE")
[ "$FMPSEEDS" -ge 5 ] && [ "$FMPSEEDS" -le 8 ] || fail "powered-rig seed accounting is not 4 fed + 1..4 harvested (5..8): slot 0 reads $FMPSEEDS in $FMPOWLINE"
# Compass area: one click cycles 9 -> 1 (cursor reset), and the walk follows — the cell
# one ahead (the 1x1 centre, radius+1 = 1) harvests and replants for 600 FE like the main rig, while
# the cell five ahead (the old 9x9 centre) stands untouched. The compass is claimed.
click_with minecraft:compass "$FM_AREA" 100 "$FMZ"
FMOK=""
for _ in $(seq 1 25); do
    FMAREALINE=$(fm_info "$FM_AREA" "$FMZ")
    if [ "$(fm_area_of "$FMAREALINE")" = 1 ]; then FMOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  after the compass click: $FMAREALINE"
[ -n "$FMOK" ] || fail "the compass click did not cycle the area to 1x1: $FMAREALINE"
case "$(bp_inv_of "$FMAREALINE")" in *compass*) fail "the compass click fed the compass instead of claiming it: $FMAREALINE" ;; esac
feed "$FM_AREA" 100 "$FMZ" minecraft:wheat_seeds 8
charge "$FM_AREA" 100 "$FMZ" 950 >/dev/null
FMOK=""
for _ in $(seq 1 40); do
    FMAREALINE=$(fm_info "$FM_AREA" "$FMZ")
    if [ "$(fm_energy_of "$FMAREALINE")" = 350 ] && [ -n "$(fm_seed_of "$FMAREALINE")" ]; then FMOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  area farmer: $FMAREALINE | centre1=$(block_state_of 53 100 "$FMZ") oldcentre=$(block_state_of 57 100 "$FMZ")"
[ -n "$FMOK" ] || fail "the 1x1 farmer did not harvest and replant its single cell for exactly 600 FE (950 -> 350): $FMAREALINE centre=$(block_state_of 53 100 "$FMZ")"
case "$(block_state_of 53 100 "$FMZ")" in "minecraft:wheat[age=0]"*) ;; *) fail "the 1x1 centre was not replanted: $(block_state_of 53 100 "$FMZ")" ;; esac
case "$(block_state_of 57 100 "$FMZ")" in "minecraft:wheat[age=7]"*) ;; *) fail "the old 9x9 centre (outside the 1x1 area) changed: $(block_state_of 57 100 "$FMZ")" ;; esac
case "$(bp_inv_of "$FMAREALINE")" in *"minecraft:wheat x1@6"*) ;; *) fail "the 1x1 harvest did not land wheat x1@6: $FMAREALINE" ;; esac
echo "  the uncharged farmer held its fed seeds and centre wheat; charged to 950 FE it harvested exactly wheat x1@6 for 250 FE and replants one seed from slot 0 for 350 FE in the same visit (950 -> 350, immature and out-of-area wheat standing); on dirt it tilled and planted for exactly 700 FE (seeds x4 -> x3); powered at 600 FE it froze and, unpowered, harvested once without replanting below the plant gate (600 -> 350, cell left air); a compass click cycled the area to 1x1 and the walk harvested only its single centre cell"

echo "== the Feeder: exactly one of two in-box cows is fed into love for exactly one wheat while the out-of-box cow stands, and the single-animal and crowded (>=30) rigs hold (0.2.34, minimal wheat-fed-cow subset) =="
# TileEntityFeeder (cd9d9c63): one slot, no FE storage and no redstone read anywhere in
# serverTick; the timer (TIME=100) gates a survey of AABB(pos).inflate(5) that feeds the
# first canBeFed animal (adult, not in love, isFood) only while 2 <= animals < 30:
# setInLove (love timer 600 + hearts), one item shrunk, timer 0. Artefact correction to
# the slice shorthand: feedAnimal sets LOVE, it does not heal — so the cows are summoned
# hurt at 4 HP and their health is parsed unchanged while exactly one in-box cow's InLove
# rises from 0. Three rigs on the fresh row z=-100: main at x=0 (FeedA at x=2 and FeedB
# at x=-2 inside its box, FeedC at x=8 outside), single at x=20, crowded at x=40 with
# thirty NoAI cows in its box. InLove counts down a tick a tick even frozen, so the fed
# cow reads 600 minus the ticks since the feed (asserted > 400; the unfed cows read 0).
FD=0; FD_SINGLE=20; FD_CROWD=40; FDZ=-100
fd_cow() { # fd_cow NAME X Z: a hurt, frozen, named cow at X.5,100,Z.5
    ctl command "summon minecraft:cow $2.5 100 $3.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b,Health:4.0f,CustomName:'\"$1\"'}" >/dev/null
}
ctl command "fill -8 99 $((FDZ - 6)) 48 99 $((FDZ + 6)) minecraft:stone" >/dev/null
ctl command "fill -8 100 $((FDZ - 6)) 48 102 $((FDZ + 6)) minecraft:air" >/dev/null
ctl command "setblock $FD 100 $FDZ actuallyadditions:feeder" >/dev/null
ctl command "setblock $FD_SINGLE 100 $FDZ actuallyadditions:feeder" >/dev/null
ctl command "setblock $FD_CROWD 100 $FDZ actuallyadditions:feeder" >/dev/null
ctl wait 12
expect_block "$FD" 100 "$FDZ" actuallyadditions:feeder
expect_block "$FD_SINGLE" 100 "$FDZ" actuallyadditions:feeder
expect_block "$FD_CROWD" 100 "$FDZ" actuallyadditions:feeder
fd_cow FeedA 2 -100
fd_cow FeedB -2 -101
fd_cow FeedC 8 -100
fd_cow SoloA 22 -100
# The crowded thirty stand in the box's west half (x=36..39) so the east lane stays clear
# for the feed click below (a cow between player and feeder intercepts the interact).
for i in $(seq 0 29); do fd_cow "Crowd$i" $((36 + i % 4)) $((-103 + i / 4)); done
ctl wait 20 >/dev/null
FDLOVE_A=$(fd_love 2 -100); FDLOVE_B=$(fd_love -2 -101); FDLOVE_C=$(fd_love 8 -100)
FDHP_A=$(fd_health_at 2 -100); FDHP_B=$(fd_health_at -2 -101); FDHP_C=$(fd_health_at 8 -100)
echo "  before the feed: FeedA InLove='$FDLOVE_A' hp=$FDHP_A, FeedB InLove='$FDLOVE_B' hp=$FDHP_B, FeedC(outside) InLove='$FDLOVE_C' hp=$FDHP_C"
{ [ -z "$FDLOVE_A" ] || [ "$FDLOVE_A" = 0 ]; } || fail "FeedA starts in love: InLove=$FDLOVE_A"
{ [ -z "$FDLOVE_B" ] || [ "$FDLOVE_B" = 0 ]; } || fail "FeedB starts in love: InLove=$FDLOVE_B"
{ [ -z "$FDLOVE_C" ] || [ "$FDLOVE_C" = 0 ]; } || fail "FeedC starts in love: InLove=$FDLOVE_C"
[ "$FDHP_A" = 4 ] && [ "$FDHP_B" = 4 ] && [ "$FDHP_C" = 4 ] || fail "the summoned cows do not read the parsed 4 HP they were summoned with: A=$FDHP_A B=$FDHP_B C=$FDHP_C"
feed "$FD" 100 "$FDZ" minecraft:wheat 4
FDOK=""
for _ in $(seq 1 60); do
    FDLINE=$(fd_info "$FD" "$FDZ")
    if [ "$(fd_wheat_of "$FDLINE")" = 3 ] && [ "$(fd_animals_of "$FDLINE")" = 2 ]; then FDOK=yes; break; fi
    ctl wait 6 >/dev/null
done
FDLOVE_A=$(fd_love 2 -100); FDLOVE_B=$(fd_love -2 -101); FDLOVE_C=$(fd_love 8 -100)
FDHP_A2=$(fd_health_at 2 -100); FDHP_B2=$(fd_health_at -2 -101); FDHP_C2=$(fd_health_at 8 -100)
echo "  main feeder: $FDLINE | FeedA InLove=$FDLOVE_A hp=$FDHP_A2, FeedB InLove=$FDLOVE_B hp=$FDHP_B2, FeedC(outside) InLove=$FDLOVE_C hp=$FDHP_C2"
[ -n "$FDOK" ] || fail "the main feeder did not spend exactly one wheat (x4 -> x3) with two animals counted: $FDLINE"
[ "$(fd_wheat_of "$FDLINE")" = 3 ] || fail "one feed must spend exactly one wheat: $FDLINE"
[ "$(bp_comparator_of "$FDLINE")" = 1 ] || fail "two animals over the threshold of thirty should read comparator 1: $FDLINE"
FDFED=0
case "$FDLOVE_A" in ""|0) ;; *) [ "$FDLOVE_A" -gt 400 ] && FDFED=$((FDFED + 1)) ;; esac
case "$FDLOVE_B" in ""|0) ;; *) [ "$FDLOVE_B" -gt 400 ] && FDFED=$((FDFED + 1)) ;; esac
[ "$FDFED" = 1 ] || fail "exactly one in-box cow must be fed into love (InLove > 400 of 600), the other untouched at 0: FeedA=$FDLOVE_A FeedB=$FDLOVE_B"
{ [ -z "$FDLOVE_C" ] || [ "$FDLOVE_C" = 0 ]; } || fail "the out-of-box cow was fed: InLove=$FDLOVE_C"
[ "$FDHP_A2" = 4 ] && [ "$FDHP_B2" = 4 ] && [ "$FDHP_C2" = 4 ] || fail "feeding sets love, it does not heal (feedAnimal): a parsed health moved: A=$FDHP_A2 B=$FDHP_B2 C=$FDHP_C2"
if [ "$SELFTEST" = feeder ]; then
    [ "$(fd_wheat_of "$FDLINE")" = 4 ] || fail "SELFTEST feeder: exactly one cow was fed into love for exactly one wheat (x4 -> x3, animals 2) while the second in-box cow and the out-of-box cow stayed at InLove 0 (the real assertion); the flipped assertion 'the wheat is untouched' fails, so the real one can fail"
    fail "SELFTEST feeder: the flipped assertion passed (nothing fed), so the counterfactual proves nothing"
fi
# Single animal: the >=2 gate holds the stack for well over one scan period.
feed "$FD_SINGLE" 100 "$FDZ" minecraft:wheat 4
ctl wait 130 >/dev/null
FDSLINE=$(fd_info "$FD_SINGLE" "$FDZ")
echo "  single-animal feeder: $FDSLINE | SoloA InLove=$(fd_love 22 -100)"
[ "$(fd_wheat_of "$FDSLINE")" = 4 ] || fail "the single-animal rig spent wheat below the two-animal gate: $FDSLINE"
[ "$(fd_animals_of "$FDSLINE")" = 1 ] || fail "the single rig should count exactly one animal: $FDSLINE"
FDSLOVE=$(fd_love 22 -100)
{ [ -z "$FDSLOVE" ] || [ "$FDSLOVE" = 0 ]; } || fail "the lone cow was fed: InLove=$FDSLOVE"
# Crowded: thirty animals in range shut the feeder off (the <30 gate), stack intact. Fed
# from the clear east lane (the feed helper's north approach runs into the crowd itself).
ctl command "execute in minecraft:overworld run tp @s 44.5 100 -99.5" >/dev/null
ctl wait 6 >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:wheat 4" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 3 >/dev/null
ctl look-at-block "$FD_CROWD" 100 "$FDZ" up >/dev/null
ctl wait 2 >/dev/null
ctl interact "$FD_CROWD" 100 "$FDZ" >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl wait 130 >/dev/null
FDCLINE=$(fd_info "$FD_CROWD" "$FDZ")
echo "  crowded feeder: $FDCLINE | Crowd0 InLove=$(fd_love 36 -103) Crowd29 InLove=$(fd_love 37 -96)"
[ "$(fd_wheat_of "$FDCLINE")" = 4 ] || fail "the crowded rig spent wheat at thirty animals: $FDCLINE"
[ "$(fd_animals_of "$FDCLINE")" = 30 ] || fail "the crowded rig should count exactly thirty animals: $FDCLINE"
[ "$(bp_comparator_of "$FDCLINE")" = 15 ] || fail "thirty animals should read comparator 15: $FDCLINE"
FDCLOVE=$(fd_love 36 -103)
{ [ -z "$FDCLOVE" ] || [ "$FDCLOVE" = 0 ]; } || fail "a crowded cow was fed at thirty animals: InLove=$FDCLOVE"
echo "  the main feeder fed exactly one of its two in-box cows into love for exactly one wheat (x4 -> x3, animals 2, comparator 1) with every parsed health unchanged at 4 (feedAnimal sets love, it does not heal) and the out-of-box cow at InLove 0; the single-animal rig held its x4 at animals 1 and the crowded rig held its x4 at animals 30 (comparator 15)"

# The Item Interface pair (0.2.35, TileEntityItemInterface{,Hopping} at cd9d9c63): upstream
# the interface has no inventory of its own — it fronts exactly one adjacent Laser Relay
# Item's network (a second relay clears the binding), and the pin has no relay network
# surface (blocked(no-laser-relay-network-surface)), so this subset keeps the exactly-one
# rule over the neighbours answering the pin's item capability and fronts the bound
# inventory through one pass-through slot. Four rigs on the fresh row z=-110: bound at
# x=0 (chest east, seeded coal x2), unbound at x=10, two-chest at x=20 (the >1 rule
# holds), hopping at x=30 (chest east). The fed item is spent at the interface and lands
# in the chest parsed at both ends; unbound holds no transfer.
II=0; II_UNBOUND=10; II_TWO=20; II_HOP=30; IIZ=-110
ctl command "fill -4 99 $((IIZ - 4)) 36 99 $((IIZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((IIZ - 4)) 36 102 $((IIZ + 4)) minecraft:air" >/dev/null
ctl command "setblock $II 100 $IIZ actuallyadditions:item_interface" >/dev/null
ctl command "setblock $((II + 1)) 100 $IIZ minecraft:chest" >/dev/null
ctl command "setblock $II_UNBOUND 100 $IIZ actuallyadditions:item_interface" >/dev/null
ctl command "setblock $((II_TWO - 1)) 100 $IIZ minecraft:chest" >/dev/null
ctl command "setblock $II_TWO 100 $IIZ actuallyadditions:item_interface" >/dev/null
ctl command "setblock $((II_TWO + 1)) 100 $IIZ minecraft:chest" >/dev/null
ctl command "setblock $II_HOP 100 $IIZ actuallyadditions:hopping_item_interface" >/dev/null
ctl command "setblock $((II_HOP + 1)) 100 $IIZ minecraft:chest" >/dev/null
ctl wait 12
expect_block "$II" 100 "$IIZ" actuallyadditions:item_interface
expect_block $((II + 1)) 100 "$IIZ" minecraft:chest
expect_block "$II_UNBOUND" 100 "$IIZ" actuallyadditions:item_interface
expect_block "$II_TWO" 100 "$IIZ" actuallyadditions:item_interface
expect_block "$II_HOP" 100 "$IIZ" actuallyadditions:hopping_item_interface
# Seed the bound chest with exactly coal x2 through its own (vanilla) container.
ctl container $((II + 1)) 100 $IIZ minecraft:coal 2 >/dev/null
ctl wait 6 >/dev/null
IIBEFORE=$(ii_chest_coal $((II + 1)) $IIZ)
echo "  bound chest before: coal x$IIBEFORE"
[ "$IIBEFORE" = 2 ] || fail "the bound chest did not seed to exactly coal x2: x$IIBEFORE"
feed "$II" 100 "$IIZ" minecraft:coal 4
IIOK=""
for _ in $(seq 1 60); do
    IILINE=$(ii_info "$II" "$IIZ" "Item Interface")
    IICHEST=$(ii_chest_coal $((II + 1)) $IIZ)
    if [ "$IICHEST" = 6 ] && [ "$(ii_inv_empty "$IILINE")" = yes ] && [ "$(ii_bound_of "$IILINE")" = "1,100,-110" ]; then IIOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  bound interface: $IILINE | chest coal x$IICHEST"
[ -n "$IIOK" ] || fail "the bound interface did not forward its fed coal x4 into the chest (x2 -> x6) leaving its slot empty and bound 1,100,-110: $IILINE | chest coal x$IICHEST"
[ "$IICHEST" = 6 ] || fail "the bound chest does not hold exactly coal x6 after the forward: x$IICHEST"
if [ "$SELFTEST" = item-interface ]; then
    [ "$(ii_coal_of "$IILINE")" = 4 ] || fail "SELFTEST item-interface: the bound interface forwarded exactly its fed coal x4 into the chest (x2 -> x6, slot empty, bound 1,100,-110) (the real assertion); the flipped assertion 'the slot still holds x4' fails, so the real one can fail"
    fail "SELFTEST item-interface: the flipped assertion passed (nothing forwarded), so the counterfactual proves nothing"
fi
# Unbound: no neighbour answers, so the stack is held untouched.
feed "$II_UNBOUND" 100 "$IIZ" minecraft:coal 4
ctl wait 60 >/dev/null
IILINE=$(ii_info "$II_UNBOUND" "$IIZ" "Item Interface")
echo "  unbound interface: $IILINE"
[ "$(ii_coal_of "$IILINE")" = 4 ] || fail "the unbound interface did not hold its coal x4: $IILINE"
[ "$(ii_unbound "$IILINE")" = yes ] || fail "the lone interface should read unbound: $IILINE"
# Two bound neighbours: the exactly-one rule holds the stack and neither chest moves.
feed "$II_TWO" 100 "$IIZ" minecraft:coal 4
ctl wait 60 >/dev/null
IILINE=$(ii_info "$II_TWO" "$IIZ" "Item Interface")
echo "  two-chest interface: $IILINE"
[ "$(ii_coal_of "$IILINE")" = 4 ] || fail "the two-chest interface did not hold its coal x4 under the exactly-one binding rule: $IILINE"
[ "$(ii_unbound "$IILINE")" = yes ] || fail "the two-chest interface should read unbound: $IILINE"
[ "$(ii_chest_coal $((II_TWO - 1)) $IIZ)" = 0 ] && [ "$(ii_chest_coal $((II_TWO + 1)) $IIZ)" = 0 ] || fail "a two-chest interface moved coal into a chest it does not front"
# Hopping collect: a dropped coal x3 in the column above lands in the bound chest whole,
# the entity gone, the pass-through slot drained by the forward leg.
IIHOPBEFORE=$(ii_chest_coal $((II_HOP + 1)) $IIZ)
[ "$IIHOPBEFORE" = 0 ] || fail "the hopping rig's chest does not start empty: coal x$IIHOPBEFORE"
ctl command "execute in minecraft:overworld run tp @s $((II_HOP + 2)).5 100 $((IIZ + 2)).5" >/dev/null
ctl wait 6 >/dev/null
ctl command "summon minecraft:item $II_HOP.5 101.5 $(centre "$IIZ") {Item:{id:\"minecraft:coal\",count:3},PickupDelay:32767s}" >/dev/null
ctl wait 4 >/dev/null
IIDROP=$(dp_at minecraft:coal "$II_HOP" "$IIZ")
IIHCHEST0=$(ii_chest_coal $((II_HOP + 1)) $IIZ)
echo "  hopping column after the drop: dropped x$IIDROP chest coal x$IIHCHEST0"
IIHOK=""
for _ in $(seq 1 60); do
    IIHLINE=$(ii_info "$II_HOP" "$IIZ" "Hopping Item Interface")
    IIHCHEST=$(ii_chest_coal $((II_HOP + 1)) $IIZ)
    if [ "$IIHCHEST" = 3 ] && [ "$(dp_at minecraft:coal "$II_HOP" "$IIZ")" = 0 ] && [ "$(ii_inv_empty "$IIHLINE")" = yes ]; then IIHOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  hopping interface: $IIHLINE | chest coal x$IIHCHEST dropped x$(dp_at minecraft:coal "$II_HOP" "$IIZ")"
[ -n "$IIHOK" ] || fail "the hopping interface did not collect its dropped coal x3 into the bound chest with the entity gone: $IIHLINE | chest coal x$IIHCHEST"
echo "  the bound interface forwarded its fed coal x4 into its chest (x2 -> x6, slot empty, bound 1,100,-110); the unbound and two-chest interfaces held their x4 with neither chest touched; the hopping interface collected the dropped coal x3 into its chest with the entity gone"

# The Player Interface (0.2.36, TileEntityPlayerInterface at cd9d9c63): placement binds
# the placer by UUID (BlockPlayerInterface.setPlacedBy); while that player is online
# within the 32-block range the tile fronts their inventory, and while unbound, offline
# or away it fronts nothing. This subset fronts the player through one pass-through slot
# (slice 33's shape; the forwarding provider is blocked(no-player-interface-proxy-provider)):
# a hopper feeds the slot from above, and the tick forwards it into the bound player's
# inventory while they are in range. Two rigs on the fresh row z=-120: bound at x=0
# (really placed by the player), unbound at x=12 (setblock, no placer). The away leg
# teleports first and feeds second, so no tick can race the teleport.
PI=0; PI_UNBOUND=12; PIZ=-120
ctl command "fill -4 99 $((PIZ - 4)) 44 99 $((PIZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((PIZ - 4)) 44 102 $((PIZ + 4)) minecraft:air" >/dev/null
ctl give actuallyadditions:player_interface 1 >/dev/null
ctl wait 3 >/dev/null
ctl select actuallyadditions:player_interface >/dev/null
ctl wait 3 >/dev/null
ctl tp "0.5" 100 "$((PIZ - 2)).5" >/dev/null
ctl look 0 0 >/dev/null
ctl wait 4 >/dev/null
ctl place "$PI" 100 "$PIZ" >/dev/null || fail "the player interface could not be placed by the player"
ctl wait 12 >/dev/null
expect_block "$PI" 100 "$PIZ" actuallyadditions:player_interface
PILINE=$(ii_info "$PI" "$PIZ" "Player Interface")
echo "  placed player interface: $PILINE"
[ "$(pi_bound "$PILINE")" = yes ] || fail "the placed player interface did not bind its placer: $PILINE"
PIB0=$(pi_coal_total)
ctl command "setblock $PI 101 $PIZ minecraft:hopper[facing=down]" >/dev/null
ctl tp "40.5" 100 "$(centre "$PIZ")" >/dev/null
ctl wait 6 >/dev/null
ctl container $PI 101 $PIZ minecraft:coal 4 >/dev/null
PIHOK=""
for _ in $(seq 1 40); do
    PILINE=$(ii_info "$PI" "$PIZ" "Player Interface")
    if [ "$(ii_coal_of "$PILINE")" = 4 ] && [ "$(pi_hopper_coal "$PI" "$PIZ")" = 0 ]; then PIHOK=yes; break; fi
    ctl wait 10 >/dev/null
done
PICOAL=$(pi_coal_total)
echo "  away player interface: $PILINE | player coal x$PICOAL (baseline x$PIB0) hopper coal x$(pi_hopper_coal "$PI" "$PIZ")"
[ -n "$PIHOK" ] || fail "the away player interface did not receive and hold the hopper's coal x4 in its slot: $PILINE"
[ "$(pi_away "$PILINE")" = yes ] || fail "the away player interface should read away (bound player past the 32 range): $PILINE"
[ "$PICOAL" = "$PIB0" ] || fail "the away player interface moved coal into the player (x$PIB0 -> x$PICOAL) while its bound player stood 40 blocks away"
ctl tp "2.5" 100 "$(centre "$PIZ")" >/dev/null
PIOK=""
for _ in $(seq 1 40); do
    PILINE=$(ii_info "$PI" "$PIZ" "Player Interface")
    PICOAL=$(pi_coal_total)
    if [ "$PICOAL" = $((PIB0 + 4)) ] && [ "$(ii_inv_empty "$PILINE")" = yes ]; then PIOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  bound player interface after return: $PILINE | player coal x$PICOAL (baseline x$PIB0)"
[ -n "$PIOK" ] || fail "the bound player interface did not forward its held coal x4 into the placing player's inventory (x$PIB0 -> x$PICOAL, slot empty): $PILINE"
[ "$(pi_bound "$PILINE")" = yes ] || fail "the returned-to player interface should read bound: $PILINE"
if [ "$SELFTEST" = player-interface ]; then
    [ "$(ii_coal_of "$PILINE")" = 4 ] || fail "SELFTEST player-interface: the bound interface forwarded exactly its held coal x4 into the placing player (coal x$PIB0 -> x$PICOAL, slot empty, bound) (the real assertion); the flipped assertion 'the slot still holds x4' fails, so the real one can fail"
    fail "SELFTEST player-interface: the flipped assertion passed (nothing forwarded), so the counterfactual proves nothing"
fi
# Unbound: setblock (no placer), the hopper feeds, the stack is held untouched.
ctl command "setblock $PI_UNBOUND 100 $PIZ actuallyadditions:player_interface" >/dev/null
ctl command "setblock $PI_UNBOUND 101 $PIZ minecraft:hopper[facing=down]" >/dev/null
ctl container $PI_UNBOUND 101 $PIZ minecraft:coal 4 >/dev/null
ctl tp "14.5" 100 "$(centre "$PIZ")" >/dev/null
PIUOK=""
for _ in $(seq 1 40); do
    PILINE=$(ii_info "$PI_UNBOUND" "$PIZ" "Player Interface")
    if [ "$(ii_coal_of "$PILINE")" = 4 ] && [ "$(pi_hopper_coal "$PI_UNBOUND" "$PIZ")" = 0 ]; then PIUOK=yes; break; fi
    ctl wait 10 >/dev/null
done
PICOAL=$(pi_coal_total)
echo "  unbound player interface: $PILINE | player coal x$PICOAL (baseline x$PIB0)"
[ -n "$PIUOK" ] || fail "the unbound player interface did not receive and hold the hopper's coal x4: $PILINE"
[ "$(ii_unbound "$PILINE")" = yes ] || fail "the setblock player interface should read unbound: $PILINE"
[ "$PICOAL" = $((PIB0 + 4)) ] || fail "the unbound player interface moved coal into the player (x$PIB0 -> x$PICOAL)"
echo "  the bound player interface forwarded its hopper-fed coal x4 into the placing player's inventory (coal x$PIB0 -> x$((PIB0 + 4)) parsed, slot empty, bound named) once the player returned in range, holding all four in its slot untouched while the player stood 40 blocks away (away) and while unbound"

# The Phantom Itemface (0.2.37, TileEntityPhantomface/Itemface + ItemPhantomConnector at
# cd9d9c63): the connector stores a clicked block's position on its stack, then passes it
# to the face, which fronts that block's inventory through one pass-through slot while the
# target is within its reach (16, doubled per Phantom Booster above). Three rigs on the
# fresh row z=-130: bound at x=0 to a chest at x=4, unbound at x=16 beside an unbound
# chest, and far at x=24 bound to a chest 20 blocks away at x=44 (past the 16 reach until
# a booster above the face doubles it to 32). The connector clicks are sneak-uses, so the
# chest is never opened and the stored position is what the pass carries.
PF=0; PF_UNBOUND=16; PF_FAR=24; PF_FARCHEST=44; PFZ=-130
ctl command "fill -4 99 $((PFZ - 4)) 48 99 $((PFZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((PFZ - 4)) 48 102 $((PFZ + 4)) minecraft:air" >/dev/null
ctl command "setblock $PF 100 $PFZ actuallyadditions:phantom_itemface" >/dev/null
ctl command "setblock 4 100 $PFZ minecraft:chest" >/dev/null
ctl container 4 100 $PFZ minecraft:coal 2 >/dev/null
ctl wait 8 >/dev/null
expect_block "$PF" 100 "$PFZ" actuallyadditions:phantom_itemface
expect_block 4 100 "$PFZ" minecraft:chest
PFB0=$(ii_chest_coal 4 "$PFZ")
pf_store_connector 4 100 "$PFZ"
pf_pass_connector "$PF" 100 "$PFZ"
PFOK=""
for _ in $(seq 1 30); do
    PFLINE=$(ii_info "$PF" "$PFZ" "Phantom Itemface")
    if [ "$(pf_bound_of "$PFLINE")" = "4,100,$PFZ" ]; then PFOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  bound phantom itemface: $PFLINE | chest coal x$PFB0 (baseline)"
[ -n "$PFOK" ] || fail "the phantom connector pass did not bind the face to the chest at 4,100,$PFZ: $PFLINE"
ctl command "setblock $PF 101 $PFZ minecraft:hopper[facing=down]" >/dev/null
ctl container $PF 101 $PFZ minecraft:coal 4 >/dev/null
PFOK=""
for _ in $(seq 1 40); do
    PFLINE=$(ii_info "$PF" "$PFZ" "Phantom Itemface")
    if [ "$(ii_chest_coal 4 "$PFZ")" = $((PFB0 + 4)) ] && [ "$(ii_inv_empty "$PFLINE")" = yes ] && [ "$(pf_hopper_coal "$PF" 101 "$PFZ")" = 0 ]; then PFOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  bound phantom itemface after the hopper feed: $PFLINE | chest coal x$(ii_chest_coal 4 "$PFZ") (baseline x$PFB0) hopper coal x$(pf_hopper_coal "$PF" 101 "$PFZ")"
[ -n "$PFOK" ] || fail "the bound phantom itemface did not forward its hopper-fed coal x4 into the chest at 4,100,$PFZ (chest x$PFB0 -> x$((PFB0 + 4)), slot empty, hopper drained): $PFLINE"
if [ "$SELFTEST" = phantomface ]; then
    [ "$(ii_coal_of "$PFLINE")" = 4 ] || fail "SELFTEST phantomface: the bound itemface forwarded exactly its hopper-fed coal x4 into the chest (chest x$PFB0 -> x$((PFB0 + 4)), slot empty, bound 4,100,$PFZ) (the real assertion); the flipped assertion 'the slot still holds x4' fails, so the real one can fail"
    fail "SELFTEST phantomface: the flipped assertion passed (nothing forwarded), so the counterfactual proves nothing"
fi
# The face's comparator mirrors the bound chest (coal x6 of 27 slots reads signal 1);
# the unbound face below reads 0.
ctl command "setblock $((PF + 1)) 100 $PFZ minecraft:comparator[facing=west]" >/dev/null
ctl command "setblock $((PF + 2)) 100 $PFZ minecraft:redstone_wire" >/dev/null
PFSIG=""
for _ in $(seq 1 20); do
    PFSIG=$(comparator_power $((PF + 2)) 100 "$PFZ")
    [ "$PFSIG" = 1 ] && break
    ctl wait 10 >/dev/null
done
echo "  bound phantom itemface comparator: wire power $PFSIG (chest coal x$(ii_chest_coal 4 "$PFZ"))"
[ "$PFSIG" = 1 ] || fail "the bound phantom itemface comparator should mirror its chest signal 1, got '$PFSIG'"
# Unbound: a setblock face that was never passed a target holds its hopper-fed stack and
# the chest beside it stays untouched; its comparator reads 0.
ctl command "setblock $PF_UNBOUND 100 $PFZ actuallyadditions:phantom_itemface" >/dev/null
ctl command "setblock $((PF_UNBOUND + 4)) 100 $PFZ minecraft:chest" >/dev/null
ctl command "setblock $PF_UNBOUND 101 $PFZ minecraft:hopper[facing=down]" >/dev/null
ctl container $PF_UNBOUND 101 $PFZ minecraft:coal 4 >/dev/null
PFOK=""
for _ in $(seq 1 40); do
    PFLINE=$(ii_info "$PF_UNBOUND" "$PFZ" "Phantom Itemface")
    if [ "$(ii_coal_of "$PFLINE")" = 4 ] && [ "$(pf_hopper_coal "$PF_UNBOUND" 101 "$PFZ")" = 0 ]; then PFOK=yes; break; fi
    ctl wait 10 >/dev/null
done
PFUCHEST=$(ii_chest_coal $((PF_UNBOUND + 4)) "$PFZ")
echo "  unbound phantom itemface: $PFLINE | chest coal x$PFUCHEST"
[ -n "$PFOK" ] || fail "the unbound phantom itemface did not receive and hold the hopper's coal x4: $PFLINE"
[ "$(ii_unbound "$PFLINE")" = yes ] || fail "the unbound phantom itemface should read unbound: $PFLINE"
[ "$PFUCHEST" = 0 ] || fail "the unbound phantom itemface moved coal into the chest beside it (x$PFUCHEST)"
ctl command "setblock $((PF_UNBOUND + 1)) 100 $PFZ minecraft:comparator[facing=west]" >/dev/null
ctl command "setblock $((PF_UNBOUND + 2)) 100 $PFZ minecraft:redstone_wire" >/dev/null
ctl wait 30 >/dev/null
PFSIGU=$(comparator_power $((PF_UNBOUND + 2)) 100 "$PFZ")
echo "  unbound phantom itemface comparator: wire power $PFSIGU"
[ "$PFSIGU" = 0 ] || fail "the unbound phantom itemface comparator should read 0, got '$PFSIGU'"
# Far: bound to a chest 20 blocks away it holds (past the 16 reach) until a Phantom
# Booster directly above the face doubles the reach to 32 and the held four cross.
ctl command "setblock $PF_FAR 100 $PFZ actuallyadditions:phantom_itemface" >/dev/null
ctl command "setblock $PF_FARCHEST 100 $PFZ minecraft:chest" >/dev/null
pf_store_connector "$PF_FARCHEST" 100 "$PFZ"
pf_pass_connector "$PF_FAR" 100 "$PFZ"
PFOK=""
for _ in $(seq 1 30); do
    PFLINE=$(ii_info "$PF_FAR" "$PFZ" "Phantom Itemface")
    if [ "$(pf_bound_of "$PFLINE")" = "$PF_FARCHEST,100,$PFZ" ]; then PFOK=yes; break; fi
    ctl wait 6 >/dev/null
done
[ -n "$PFOK" ] || fail "the far phantom itemface did not bind to the chest at $PF_FARCHEST,100,$PFZ: $PFLINE"
ctl command "setblock $((PF_FAR - 1)) 100 $PFZ minecraft:hopper[facing=east]" >/dev/null
ctl container $((PF_FAR - 1)) 100 $PFZ minecraft:coal 4 >/dev/null
PFOK=""
for _ in $(seq 1 40); do
    PFLINE=$(ii_info "$PF_FAR" "$PFZ" "Phantom Itemface")
    if [ "$(ii_coal_of "$PFLINE")" = 4 ] && [ "$(pf_hopper_coal $((PF_FAR - 1)) 100 "$PFZ")" = 0 ]; then PFOK=yes; break; fi
    ctl wait 10 >/dev/null
done
PFFCHEST=$(ii_chest_coal "$PF_FARCHEST" "$PFZ")
echo "  far phantom itemface before the booster: $PFLINE | chest coal x$PFFCHEST"
[ -n "$PFOK" ] || fail "the far phantom itemface did not receive and hold the hopper's coal x4: $PFLINE"
[ "$(pf_out_of_range "$PFLINE")" = yes ] || fail "the far phantom itemface should read out-of-range (20 blocks past the 16 reach): $PFLINE"
[ "$PFFCHEST" = 0 ] || fail "the out-of-range phantom itemface moved coal into its far chest (x$PFFCHEST)"
ctl command "setblock $PF_FAR 101 $PFZ actuallyadditions:phantom_booster" >/dev/null
ctl wait 12 >/dev/null
expect_block "$PF_FAR" 101 "$PFZ" actuallyadditions:phantom_booster
PFOK=""
for _ in $(seq 1 40); do
    PFLINE=$(ii_info "$PF_FAR" "$PFZ" "Phantom Itemface")
    if [ "$(ii_chest_coal "$PF_FARCHEST" "$PFZ")" = 4 ] && [ "$(ii_inv_empty "$PFLINE")" = yes ]; then PFOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  far phantom itemface after the booster: $PFLINE | chest coal x$(ii_chest_coal "$PF_FARCHEST" "$PFZ")"
[ -n "$PFOK" ] || fail "the boosted phantom itemface did not forward its held coal x4 into the far chest once a Phantom Booster above it doubled the reach to 32: $PFLINE"
echo "  the bound phantom itemface forwarded its hopper-fed coal x4 into its bound chest (chest x$PFB0 -> x$((PFB0 + 4)) parsed, slot empty, bound named, comparator mirroring signal 1) while an unbound itemface held its x4 with its chest untouched and comparator 0, and a far itemface held its x4 out-of-range until a Phantom Booster above it doubled the reach and the four crossed"

# The Phantom Liquiface (0.2.38, TileEntityPhantomLiquiface + ISharingFluidHandler at
# cd9d9c63): zero slots of its own; bound to a Fluid Placer tank, its tick pulls each
# adjacent tank's per-tick share (the source total split six ways, the remainder whole
# under 6 mB) into the bound tank. Rig on the fresh row z=-138: a Fluid Collector at
# x=0 seeded by collecting one water source (exactly 1000 mB), the liquiface above it
# at y=101, and the bound Fluid Placer at x=4 facing a stone wall so it stays inert and
# holds what it receives. The unbound hold is staged first on the same rig (source
# unchanged, bound tank empty), then the connector binds the face and the share runs
# to completion. A far rig repeats it 20 blocks out (past the 16 reach) until a
# Phantom Booster above the far face doubles the reach to 32. The bound placer's
# faced cell is solid stone: `place_outcome` is inert against a non-replaceable cell,
# so its tank only ever changes through the liquiface.
LQ=0; LQ_TARGET=4; LQ_FAR=24; LQ_FARTARGET=44; LQZ=-138
ctl command "fill -4 99 $((LQZ - 4)) 48 99 $((LQZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((LQZ - 4)) 48 102 $((LQZ + 4)) minecraft:air" >/dev/null
ctl command "setblock $LQ 100 $LQZ actuallyadditions:fluid_collector[facing=east]" >/dev/null
ctl command "setblock $((LQ + 1)) 100 $LQZ minecraft:water" >/dev/null
ctl command "setblock $((LQ + 1)) 100 $((LQZ - 1)) minecraft:stone" >/dev/null
ctl command "setblock $((LQ + 1)) 100 $((LQZ + 1)) minecraft:stone" >/dev/null
ctl command "setblock $LQ_TARGET 100 $LQZ actuallyadditions:fluid_placer[facing=east]" >/dev/null
ctl command "setblock $((LQ_TARGET + 1)) 100 $LQZ minecraft:stone" >/dev/null
ctl wait 12 >/dev/null
expect_block "$LQ" 100 "$LQZ" actuallyadditions:fluid_collector
expect_block "$LQ_TARGET" 100 "$LQZ" actuallyadditions:fluid_placer
LQOK=""
for _ in $(seq 1 30); do
    LQLINE=$(info "$LQ" 100 "$LQZ")
    if [ "$(fluid_tank_of "$LQLINE")" = "minecraft:water x1000" ]; then LQOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  liquiface source seeded: $LQLINE"
[ -n "$LQOK" ] || fail "the liquiface rig's collector did not take its 1000 mB bucket: $LQLINE"
# Unbound hold: the face sits above the seeded collector, bound to nothing; the source
# must stay at exactly 1000 and the future bound tank stay empty.
ctl command "setblock $LQ 101 $LQZ actuallyadditions:phantom_liquiface" >/dev/null
ctl wait 12 >/dev/null
expect_block "$LQ" 101 "$LQZ" actuallyadditions:phantom_liquiface
ctl wait 40 >/dev/null
LQALINE=$(info "$LQ" 101 "$LQZ")
LQASLINE=$(info "$LQ" 100 "$LQZ")
LQATLINE=$(info "$LQ_TARGET" 100 "$LQZ")
echo "  unbound phantom liquiface: $LQALINE | source $LQASLINE | bound-side tank $LQATLINE"
[ "$(fluid_tank_of "$LQASLINE")" = "minecraft:water x1000" ] || fail "the unbound liquiface's source should hold its 1000 mB untouched: $LQASLINE"
[ "$(fluid_tank_of "$LQATLINE")" = empty ] || fail "the unbound liquiface's future bound tank should stay empty: $LQATLINE"
case "$LQALINE" in *"(unbound,"*) ;; *) fail "the liquiface should read unbound before the pass: $LQALINE" ;; esac
# Bind the face to the placer tank and let the share run to completion: the collector
# (the R2 source, sharing its tank amount six ways a tick) empties whole and the bound
# tank gains exactly what the source lost — 1000 mB at both ends, parsed.
pf_store_connector "$LQ_TARGET" 100 "$LQZ"
# The pass stance differs from pf_pass_connector's: the liquiface sits ON the collector
# (y=101), and from the south stance (z-2) the collector occludes every face of it —
# `ctl look-at-block` answers "no face of block ... is visible" rc=1, which the helper's
# unguarded call turns into a silent set -e death (probe-liquiface-0.2.38.log). From
# the east the face is visible, so the pass stands there.
ctl command "execute in minecraft:overworld run tp @s $((LQ + 2)).5 100 $(centre "$LQZ")" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$LQ" 101 "$LQZ" east >/dev/null
ctl wait 2 >/dev/null
ctl interact "$LQ" 101 "$LQZ" --sneak >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
LQOK=""
for _ in $(seq 1 30); do
    LQLINE=$(info "$LQ" 101 "$LQZ")
    if [ "$(pf_bound_of "$LQLINE")" = "$LQ_TARGET,100,$LQZ" ]; then LQOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  bound phantom liquiface: $LQLINE"
[ -n "$LQOK" ] || fail "the connector pass did not bind the liquiface to the tank at $LQ_TARGET,100,$LQZ: $LQLINE"
LQOK=""
for _ in $(seq 1 60); do
    LQSRC=$(info "$LQ" 100 "$LQZ")
    LQTGT=$(info "$LQ_TARGET" 100 "$LQZ")
    if [ "$(fluid_tank_of "$LQSRC")" = empty ] && [ "$(fluid_tank_of "$LQTGT")" = "minecraft:water x1000" ]; then LQOK=yes; break; fi
    ctl wait 10 >/dev/null
done
LQBLINE=$(info "$LQ" 101 "$LQZ")
echo "  bound phantom liquiface after the share: $LQBLINE | source $LQSRC | bound tank $LQTGT"
[ -n "$LQOK" ] || fail "the bound liquiface did not share the source's 1000 mB into the bound tank whole (source empty, bound x1000): source $LQSRC | bound $LQTGT"
if [ "$SELFTEST" = liquiface ]; then
    [ "$(fluid_tank_of "$LQSRC")" = "minecraft:water x1000" ] || fail "SELFTEST liquiface: the bound liquiface shared the source's 1000 mB into the bound tank whole (source empty, bound x1000, bound $LQ_TARGET,100,$LQZ) (the real assertion); the flipped assertion 'the source still holds x1000' fails, so the real one can fail"
    fail "SELFTEST liquiface: the flipped assertion passed (nothing shared), so the counterfactual proves nothing"
fi
# The face's comparator mirrors the bound tank (1000 of 8000 mB reads signal 1). The
# wire stands at y=101 beside the face, so it needs its own support stone under it
# (an unsupported wire pops and the power read comes back empty — first 0.2.38 run).
ctl command "setblock $((LQ + 2)) 100 $LQZ minecraft:stone" >/dev/null
ctl command "setblock $((LQ + 1)) 100 $LQZ minecraft:stone" >/dev/null
ctl command "setblock $((LQ + 1)) 101 $LQZ minecraft:comparator[facing=west]" >/dev/null
ctl command "setblock $((LQ + 2)) 101 $LQZ minecraft:redstone_wire" >/dev/null
LQSIG=""
for _ in $(seq 1 20); do
    LQSIG=$(comparator_power $((LQ + 2)) 101 "$LQZ")
    [ "$LQSIG" = 1 ] && break
    ctl wait 10 >/dev/null
done
echo "  bound phantom liquiface comparator: wire power $LQSIG (bound tank $(fluid_tank_of "$LQTGT"))"
[ "$LQSIG" = 1 ] || fail "the bound liquiface comparator should mirror its tank signal 1, got '$LQSIG'"
# Far rig: bound 20 blocks away (past the 16 reach) the share holds — source seeded,
# face bound, nothing moves — until a Phantom Booster above the far face doubles the
# reach to 32 and the same whole 1000 mB crosses.
ctl command "setblock $LQ_FAR 100 $LQZ actuallyadditions:fluid_collector[facing=east]" >/dev/null
ctl command "setblock $((LQ_FAR + 1)) 100 $LQZ minecraft:water" >/dev/null
ctl command "setblock $((LQ_FAR + 1)) 100 $((LQZ - 1)) minecraft:stone" >/dev/null
ctl command "setblock $((LQ_FAR + 1)) 100 $((LQZ + 1)) minecraft:stone" >/dev/null
ctl command "setblock $LQ_FARTARGET 100 $LQZ actuallyadditions:fluid_placer[facing=east]" >/dev/null
ctl command "setblock $((LQ_FARTARGET + 1)) 100 $LQZ minecraft:stone" >/dev/null
ctl command "setblock $LQ_FAR 101 $LQZ actuallyadditions:phantom_liquiface" >/dev/null
ctl wait 12 >/dev/null
expect_block "$LQ_FAR" 100 "$LQZ" actuallyadditions:fluid_collector
expect_block "$LQ_FAR" 101 "$LQZ" actuallyadditions:phantom_liquiface
expect_block "$LQ_FARTARGET" 100 "$LQZ" actuallyadditions:fluid_placer
LQOK=""
for _ in $(seq 1 30); do
    LQFSRC=$(info "$LQ_FAR" 100 "$LQZ")
    if [ "$(fluid_tank_of "$LQFSRC")" = "minecraft:water x1000" ]; then LQOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  far liquiface source seeded: $LQFSRC"
[ -n "$LQOK" ] || fail "the far rig's collector did not take its 1000 mB bucket: $LQFSRC"
pf_store_connector "$LQ_FARTARGET" 100 "$LQZ"
ctl command "execute in minecraft:overworld run tp @s $((LQ_FAR + 2)).5 100 $(centre "$LQZ")" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$LQ_FAR" 101 "$LQZ" east >/dev/null
ctl wait 2 >/dev/null
ctl interact "$LQ_FAR" 101 "$LQZ" --sneak >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
LQOK=""
for _ in $(seq 1 30); do
    LQFLINE=$(info "$LQ_FAR" 101 "$LQZ")
    if [ "$(pf_bound_of "$LQFLINE")" = "$LQ_FARTARGET,100,$LQZ" ]; then LQOK=yes; break; fi
    ctl wait 6 >/dev/null
done
[ -n "$LQOK" ] || fail "the far connector pass did not bind the liquiface to the tank at $LQ_FARTARGET,100,$LQZ: $LQFLINE"
ctl wait 40 >/dev/null
LQFLINE=$(info "$LQ_FAR" 101 "$LQZ")
LQFSRC=$(info "$LQ_FAR" 100 "$LQZ")
LQFTGT=$(info "$LQ_FARTARGET" 100 "$LQZ")
echo "  far phantom liquiface before the booster: $LQFLINE | source $LQFSRC | bound tank $LQFTGT"
[ "$(fluid_tank_of "$LQFSRC")" = "minecraft:water x1000" ] || fail "the out-of-range liquiface's source should hold its 1000 mB: $LQFSRC"
[ "$(fluid_tank_of "$LQFTGT")" = empty ] || fail "the out-of-range liquiface moved fluid into its far tank: $LQFTGT"
[ "$(pf_out_of_range "$LQFLINE")" = yes ] || fail "the far liquiface should read out-of-range (20 blocks past the 16 reach): $LQFLINE"
ctl command "setblock $LQ_FAR 102 $LQZ actuallyadditions:phantom_booster" >/dev/null
ctl wait 12 >/dev/null
expect_block "$LQ_FAR" 102 "$LQZ" actuallyadditions:phantom_booster
LQOK=""
for _ in $(seq 1 60); do
    LQFSRC=$(info "$LQ_FAR" 100 "$LQZ")
    LQFTGT=$(info "$LQ_FARTARGET" 100 "$LQZ")
    if [ "$(fluid_tank_of "$LQFSRC")" = empty ] && [ "$(fluid_tank_of "$LQFTGT")" = "minecraft:water x1000" ]; then LQOK=yes; break; fi
    ctl wait 10 >/dev/null
done
LQFLINE=$(info "$LQ_FAR" 101 "$LQZ")
echo "  far phantom liquiface after the booster: $LQFLINE | source $LQFSRC | bound tank $LQFTGT"
[ -n "$LQOK" ] || fail "the boosted liquiface did not share its source's 1000 mB into the far tank whole once a Phantom Booster above it doubled the reach to 32: source $LQFSRC | bound $LQFTGT"
echo "  the bound phantom liquiface shared its adjacent collector's 1000 mB into its bound placer tank whole (source empty, bound x1000 parsed, bound named, comparator mirroring signal 1) while an unbound liquiface held its source at x1000 with the bound tank empty, and a far liquiface held out-of-range at 20 blocks until a Phantom Booster above it doubled the reach to 32 and the same 1000 mB crossed"

# The Phantom Energyface (0.2.39, TileEntityPhantomEnergyface + ISharingEnergyProvider
# at cd9d9c63): zero slots/buffer of its own; bound to a charged Coal Generator, its
# tick drains the bound buffer into the neighbours beside the face at its unbounded
# MAX/6 share, capped by each buffer's per-call limits in `move_energy` (the
# generator's 80 FE/call extract dominates, so 80 FE/tick while charged), and fills
# the bound buffer from adjacent sources at their stored/6 share (likewise capped
# at 80 here). Rig on the fresh row z=-146: generator at x=8, face at x=0, empty
# crusher sink at x=1 beside the face. FE accounting is t-aligned: every info line
# carries t=, the sink gains exactly 80 FE/tick and the generator's loss over its
# own window is exactly that gain plus its 20 FE/tick generation (burn ticks
# elapsed) — both ends asserted parsed against their own windows. The generator
# is isolated (no crusher beside it), so its own adjacency push never fires; the
# sink crusher is empty, so it spends nothing.
EF=0; EF_GEN=8; EF_FAR=24; EF_FARGEN=44; EF_SRC=16; EF_TGT=20; EFZ=-146
ef_t_of() { sed -nE 's/.*t=([0-9]+).*/\1/p' <<<"$1"; }
# ef_rates LABEL GENAT GENLINE1 GENLINE2 SINKLINE1 SINKLINE2: both ends exact at the
# gated 80 FE/tick over their own parsed t= windows (generation accounted).
ef_rates() {
    local label=$1 g1=$3 g2=$4 s1=$5 s2=$6 tg1 tg2 ts1 ts2 gain loss
    tg1=$(ef_t_of "$g1"); tg2=$(ef_t_of "$g2"); ts1=$(ef_t_of "$s1"); ts2=$(ef_t_of "$s2")
    gain=$(( $(energy_of "$s2") - $(energy_of "$s1") ))
    loss=$(( $(energy_of "$g1") + 20 * ($(burning_of "$g1") - $(burning_of "$g2")) - $(energy_of "$g2") ))
    echo "  $label rates: gen [$g1] -> [$g2] (loss+gen $loss FE over $((tg2 - tg1)) ticks) | sink [$s1] -> [$s2] (gain $gain FE over $((ts2 - ts1)) ticks)"
    [ "$(burning_of "$g2")" -gt 0 ] || fail "$label: the generator stopped burning inside the measured window (its generation accounting would change): $g2"
    [ "$loss" = $((80 * (tg2 - tg1))) ] || fail "$label: the source loss ($loss FE over $((tg2 - tg1)) ticks, generation accounted) is not the gated 80 FE/tick: $g1 -> $g2"
    [ "$gain" = $((80 * (ts2 - ts1))) ] || fail "$label: the sink gain ($gain FE over $((ts2 - ts1)) ticks) is not the gated 80 FE/tick: $s1 -> $s2"
    EFMOVED=$gain
}
# ef_charge X: coal-click the generator at X,100,$EFZ and poll its info line to >=20000 FE
# (probe-energyface-0.2.39.log: at 6000 FE the generator starves mid-window and the
# transfer falls to the generation-limited 20 FE/tick; 20000 keeps the gated 80/tick
# saturated through the bind, hold and measurement reads, with burn to spare).
ef_charge() {
    local line=""
    # Stance $2: south (default) or east — the R2 generator has the face on top of
    # it, which occludes its top face from the south (the slice-36 occlusion).
    if [ "${2:-south}" = east ]; then
        ctl command "execute in minecraft:overworld run tp @s $(centre "$(( $1 + 2))") 100 $(centre "$EFZ")" >/dev/null
        ctl wait 6 >/dev/null
        ctl give minecraft:coal 5 >/dev/null
        ctl wait 3 >/dev/null
        ctl select minecraft:coal >/dev/null
        ctl wait 3 >/dev/null
        ctl look-at-block "$1" 100 "$EFZ" east >/dev/null
    else
        ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(centre "$((EFZ - 2))")" >/dev/null
        ctl wait 6 >/dev/null
        ctl give minecraft:coal 5 >/dev/null
        ctl wait 3 >/dev/null
        ctl select minecraft:coal >/dev/null
        ctl wait 3 >/dev/null
        ctl look-at-block "$1" 100 "$EFZ" up >/dev/null
    fi
    ctl wait 2 >/dev/null
    ctl interact "$1" 100 "$EFZ" >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    for _ in $(seq 1 250); do
        line=$(info "$1" 100 "$EFZ")
        if [ "$(energy_of "$line")" -ge 20000 ] 2>/dev/null; then break; fi
        ctl wait 10 >/dev/null
    done
    echo "  charged generator at $1: $line"
    [ "$(energy_of "$line")" -ge 20000 ] || fail "the energyface rig's generator at $1 did not charge to 20000 FE: $line"
}
ctl command "fill -4 99 $((EFZ - 4)) 48 99 $((EFZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((EFZ - 4)) 48 102 $((EFZ + 4)) minecraft:air" >/dev/null
ctl command "setblock $EF_GEN 100 $EFZ actuallyadditions:coal_generator" >/dev/null
ctl command "setblock $EF 100 $EFZ actuallyadditions:phantom_energyface" >/dev/null
ctl command "setblock $((EF + 1)) 100 $EFZ actuallyadditions:crusher" >/dev/null
ctl wait 12 >/dev/null
expect_block "$EF_GEN" 100 "$EFZ" actuallyadditions:coal_generator
expect_block "$EF" 100 "$EFZ" actuallyadditions:phantom_energyface
expect_block $((EF + 1)) 100 "$EFZ" actuallyadditions:crusher
ef_charge "$EF_GEN"
# Unbound hold: the face was never passed a target, so the sink stays at exactly 0
# and the generator's FE moves only by its own generation (20 FE per burn tick).
EF_G1=$(info "$EF_GEN" 100 "$EFZ")
EF_S1=$(info $((EF + 1)) 100 "$EFZ")
ctl wait 40 >/dev/null
EF_G2=$(info "$EF_GEN" 100 "$EFZ")
EF_S2=$(info $((EF + 1)) 100 "$EFZ")
EF_FLINE=$(info "$EF" 100 "$EFZ")
echo "  unbound phantom energyface: $EF_FLINE | gen $EF_G1 -> $EF_G2 | sink $EF_S1 -> $EF_S2"
[ "$(energy_of "$EF_S1")" = 0 ] && [ "$(energy_of "$EF_S2")" = 0 ] || fail "the unbound energyface's sink should stay at exactly 0 FE: $EF_S1 -> $EF_S2"
[ "$(energy_of "$EF_G2")" = $(( $(energy_of "$EF_G1") + 20 * ($(burning_of "$EF_G1") - $(burning_of "$EF_G2")) )) ] || fail "the unbound energyface's generator should move only by its generation: $EF_G1 -> $EF_G2"
case "$EF_FLINE" in *"(unbound,"*) ;; *) fail "the energyface should read unbound before the pass: $EF_FLINE" ;; esac
# Bind the face to the generator and let its drain share run: the sink beside the
# face gains the gated 80 FE/tick, the bound generator loses exactly that (its
# generation accounted), both ends parsed against their own t= windows.
pf_store_connector "$EF_GEN" 100 "$EFZ"
pf_pass_connector "$EF" 100 "$EFZ"
EFOK=""
for _ in $(seq 1 30); do
    EF_FLINE=$(info "$EF" 100 "$EFZ")
    if [ "$(pf_bound_of "$EF_FLINE")" = "$EF_GEN,100,$EFZ" ]; then EFOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  bound phantom energyface: $EF_FLINE"
[ -n "$EFOK" ] || fail "the connector pass did not bind the energyface to the generator at $EF_GEN,100,$EFZ: $EF_FLINE"
EFOK=""
for _ in $(seq 1 60); do
    EF_SLINE=$(info $((EF + 1)) 100 "$EFZ")
    if [ "$(energy_of "$EF_SLINE")" -gt 0 ] 2>/dev/null; then EFOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  bound phantom energyface sink filling: $EF_SLINE"
[ -n "$EFOK" ] || fail "the bound energyface did not drain its generator into the adjacent crusher: $EF_SLINE"
# The face's comparator mirrors the bound generator (read now, while it is still
# charged past 4000/60000 FE; after the measurement window the drain empties it
# and the mirror correctly reads back down — first 0.2.39 run, EXIT:1 there).
# This engine's comparator reads the block in its `facing` direction (the
# slice-14 rig's measured convention), so it stands north of the face facing
# south at it, with the wire one cell further north reading its output.
ctl command "setblock $EF 100 $((EFZ - 1)) minecraft:comparator[facing=south]" >/dev/null
ctl command "setblock $EF 100 $((EFZ - 2)) minecraft:redstone_wire" >/dev/null
EFSIG=""
for _ in $(seq 1 20); do
    EFSIG=$(comparator_power $EF 100 $((EFZ - 2)))
    case "$EFSIG" in 1|2|3|4|5|6|7|8|9|10|11|12|13|14|15) break ;; esac
    ctl wait 10 >/dev/null
done
echo "  bound phantom energyface comparator: wire power $EFSIG (bound generator $(info "$EF_GEN" 100 "$EFZ"))"
case "$EFSIG" in 1|2|3|4|5|6|7|8|9|10|11|12|13|14|15) ;; *) fail "the bound energyface comparator should mirror its generator signal >= 1, got '$EFSIG'" ;; esac
EF_G1=$(info "$EF_GEN" 100 "$EFZ")
EF_S1=$(info $((EF + 1)) 100 "$EFZ")
ctl wait 40 >/dev/null
EF_G2=$(info "$EF_GEN" 100 "$EFZ")
EF_S2=$(info $((EF + 1)) 100 "$EFZ")
ef_rates "bound phantom energyface (R1 drain-from-bound)" "$EF_GEN" "$EF_G1" "$EF_G2" "$EF_S1" "$EF_S2"
if [ "$SELFTEST" = energyface ]; then
    [ "$EFMOVED" = 0 ] || fail "SELFTEST energyface: the bound energyface drained its generator into the adjacent crusher at the gated 80 FE/tick (moved $EFMOVED FE in the measured window, bound $EF_GEN,100,$EFZ) (the real assertion); the flipped assertion 'nothing moved' fails, so the real one can fail"
    fail "SELFTEST energyface: the flipped assertion passed (nothing moved), so the counterfactual proves nothing"
fi
# R2 rig: the face sits on its source generator (y=101, the liquiface stance),
# bound to an empty crusher 4 blocks east; the generator's stored/6 share (capped
# at its 80/call extract) fills the bound crusher at the same gated 80 FE/tick.
# The face's own R1 share is inert here: its only answering neighbour is the
# generator, whose insert limit is 0.
ctl command "setblock $EF_SRC 100 $EFZ actuallyadditions:coal_generator" >/dev/null
ctl command "setblock $EF_TGT 100 $EFZ actuallyadditions:crusher" >/dev/null
ctl command "setblock $EF_SRC 101 $EFZ actuallyadditions:phantom_energyface" >/dev/null
ctl wait 12 >/dev/null
expect_block "$EF_SRC" 100 "$EFZ" actuallyadditions:coal_generator
expect_block "$EF_SRC" 101 "$EFZ" actuallyadditions:phantom_energyface
expect_block "$EF_TGT" 100 "$EFZ" actuallyadditions:crusher
ef_charge "$EF_SRC" east
pf_store_connector "$EF_TGT" 100 "$EFZ"
ctl command "execute in minecraft:overworld run tp @s $((EF_SRC + 2)).5 100 $(centre "$EFZ")" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$EF_SRC" 101 "$EFZ" east >/dev/null
ctl wait 2 >/dev/null
ctl interact "$EF_SRC" 101 "$EFZ" --sneak >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
EFOK=""
for _ in $(seq 1 30); do
    EF_FLINE=$(info "$EF_SRC" 101 "$EFZ")
    if [ "$(pf_bound_of "$EF_FLINE")" = "$EF_TGT,100,$EFZ" ]; then EFOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  bound phantom energyface (R2 rig): $EF_FLINE"
[ -n "$EFOK" ] || fail "the connector pass did not bind the R2 energyface to the crusher at $EF_TGT,100,$EFZ: $EF_FLINE"
EFOK=""
for _ in $(seq 1 60); do
    EF_SLINE=$(info "$EF_TGT" 100 "$EFZ")
    if [ "$(energy_of "$EF_SLINE")" -gt 0 ] 2>/dev/null; then EFOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  R2 bound crusher filling: $EF_SLINE"
[ -n "$EFOK" ] || fail "the R2 energyface did not fill its bound crusher from the adjacent generator: $EF_SLINE"
EF_G1=$(info "$EF_SRC" 100 "$EFZ")
EF_S1=$(info "$EF_TGT" 100 "$EFZ")
ctl wait 40 >/dev/null
EF_G2=$(info "$EF_SRC" 100 "$EFZ")
EF_S2=$(info "$EF_TGT" 100 "$EFZ")
ef_rates "bound phantom energyface (R2 fill-bound)" "$EF_SRC" "$EF_G1" "$EF_G2" "$EF_S1" "$EF_S2"
# Far rig: bound 20 blocks away (past the 16 reach) nothing moves — sink exact 0,
# generator moving only by its generation — until a Phantom Booster above the far
# face doubles the reach to 32 and the same gated transfer runs.
ctl command "setblock $EF_FARGEN 100 $EFZ actuallyadditions:coal_generator" >/dev/null
ctl command "setblock $EF_FAR 100 $EFZ actuallyadditions:phantom_energyface" >/dev/null
ctl command "setblock $((EF_FAR + 1)) 100 $EFZ actuallyadditions:crusher" >/dev/null
ctl wait 12 >/dev/null
expect_block "$EF_FARGEN" 100 "$EFZ" actuallyadditions:coal_generator
expect_block "$EF_FAR" 100 "$EFZ" actuallyadditions:phantom_energyface
expect_block $((EF_FAR + 1)) 100 "$EFZ" actuallyadditions:crusher
ef_charge "$EF_FARGEN"
pf_store_connector "$EF_FARGEN" 100 "$EFZ"
pf_pass_connector "$EF_FAR" 100 "$EFZ"
EFOK=""
for _ in $(seq 1 30); do
    EF_FLINE=$(info "$EF_FAR" 100 "$EFZ")
    if [ "$(pf_bound_of "$EF_FLINE")" = "$EF_FARGEN,100,$EFZ" ]; then EFOK=yes; break; fi
    ctl wait 6 >/dev/null
done
[ -n "$EFOK" ] || fail "the far connector pass did not bind the energyface to the generator at $EF_FARGEN,100,$EFZ: $EF_FLINE"
EF_G1=$(info "$EF_FARGEN" 100 "$EFZ")
EF_S1=$(info $((EF_FAR + 1)) 100 "$EFZ")
ctl wait 40 >/dev/null
EF_G2=$(info "$EF_FARGEN" 100 "$EFZ")
EF_S2=$(info $((EF_FAR + 1)) 100 "$EFZ")
EF_FLINE=$(info "$EF_FAR" 100 "$EFZ")
echo "  far phantom energyface before the booster: $EF_FLINE | gen $EF_G1 -> $EF_G2 | sink $EF_S1 -> $EF_S2"
[ "$(energy_of "$EF_S1")" = 0 ] && [ "$(energy_of "$EF_S2")" = 0 ] || fail "the out-of-range energyface's sink should stay at exactly 0 FE: $EF_S1 -> $EF_S2"
[ "$(energy_of "$EF_G2")" = $(( $(energy_of "$EF_G1") + 20 * ($(burning_of "$EF_G1") - $(burning_of "$EF_G2")) )) ] || fail "the out-of-range energyface's generator should move only by its generation: $EF_G1 -> $EF_G2"
[ "$(pf_out_of_range "$EF_FLINE")" = yes ] || fail "the far energyface should read out-of-range (20 blocks past the 16 reach): $EF_FLINE"
ctl command "setblock $EF_FAR 101 $EFZ actuallyadditions:phantom_booster" >/dev/null
ctl wait 12 >/dev/null
expect_block "$EF_FAR" 101 "$EFZ" actuallyadditions:phantom_booster
EFOK=""
for _ in $(seq 1 60); do
    EF_SLINE=$(info $((EF_FAR + 1)) 100 "$EFZ")
    if [ "$(energy_of "$EF_SLINE")" -gt 0 ] 2>/dev/null; then EFOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  far phantom energyface sink filling after the booster: $EF_SLINE"
[ -n "$EFOK" ] || fail "the boosted energyface did not drain its far generator into the adjacent crusher once a Phantom Booster above it doubled the reach to 32: $EF_SLINE"
EF_G1=$(info "$EF_FARGEN" 100 "$EFZ")
EF_S1=$(info $((EF_FAR + 1)) 100 "$EFZ")
ctl wait 40 >/dev/null
EF_G2=$(info "$EF_FARGEN" 100 "$EFZ")
EF_S2=$(info $((EF_FAR + 1)) 100 "$EFZ")
EF_FLINE=$(info "$EF_FAR" 100 "$EFZ")
echo "  far phantom energyface after the booster: $EF_FLINE"
ef_rates "boosted far phantom energyface (R1)" "$EF_FARGEN" "$EF_G1" "$EF_G2" "$EF_S1" "$EF_S2"
case "$EF_FLINE" in *"range 32,"*) ;; *) fail "the boosted far energyface should read range 32: $EF_FLINE" ;; esac
echo "  the bound phantom energyface drained its connector-bound generator into the adjacent crusher at the gated 80 FE/tick (both ends parsed exact against their t= windows, generation accounted, comparator mirroring) and filled a bound crusher from an adjacent generator at the same gated share, while an unbound energyface held its generator exact with the sink at 0 and a far energyface held out-of-range at 20 blocks until a Phantom Booster above it doubled the reach to 32 and the same gated transfer ran"

echo "== the Phantom Placer / Phantom Breaker: bound work at range 3 on a 30-tick cycle (0.2.40) =="
# TileEntityPhantomPlacer at cd9d9c63: range 3 (doubled per booster above), a
# currentTime cycle reloading to 30, doWork on the bound cell while in range -
# the placer spends its first fed block at bound+side (side 0 = up, the GUI
# button's default), the breaker breaks the bound block and collects its drops.
# Rig on the fresh row z=-156: bound placer at x=0 to the (then cleared) cell
# x=2, unbound placer at x=8, bound breaker at x=16 to the stone at x=18, and
# unbound breaker at x=24 beside the stone at x=26 that must stay standing.
PW=0; PW_UNBOUND=8; PW_BRK=16; PW_BRK_UNBOUND=24; PWZ=-156
ctl command "fill -4 99 $((PWZ - 4)) 30 99 $((PWZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((PWZ - 4)) 30 102 $((PWZ + 4)) minecraft:air" >/dev/null
ctl command "setblock $PW 100 $PWZ actuallyadditions:phantom_placer" >/dev/null
ctl command "setblock 2 100 $PWZ minecraft:stone" >/dev/null
ctl command "setblock $PW_UNBOUND 100 $PWZ actuallyadditions:phantom_placer" >/dev/null
ctl command "setblock $PW_BRK 100 $PWZ actuallyadditions:phantom_breaker" >/dev/null
ctl command "setblock 18 100 $PWZ minecraft:stone" >/dev/null
ctl command "setblock $PW_BRK_UNBOUND 100 $PWZ actuallyadditions:phantom_breaker" >/dev/null
ctl command "setblock 26 100 $PWZ minecraft:stone" >/dev/null
ctl wait 12 >/dev/null
expect_block "$PW" 100 "$PWZ" actuallyadditions:phantom_placer
expect_block "$PW_BRK" 100 "$PWZ" actuallyadditions:phantom_breaker
# Bind the placer to x=2, then clear that cell: the placer works at bound+up.
pf_store_connector 2 100 "$PWZ"
pf_pass_connector "$PW" 100 "$PWZ"
PWOK=""
for _ in $(seq 1 30); do
    PWLINE=$(info "$PW" 100 "$PWZ")
    if [ "$(pf_bound_of "$PWLINE")" = "2,100,$PWZ" ]; then PWOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  bound phantom placer: $PWLINE"
[ -n "$PWOK" ] || fail "the connector pass did not bind the phantom placer to 2,100,$PWZ: $PWLINE"
ctl command "setblock 2 100 $PWZ minecraft:air" >/dev/null
ctl wait 4 >/dev/null
feed "$PW" 100 "$PWZ" minecraft:stone 1
PWOK=""
for _ in $(seq 1 60); do
    case "$(block_state_of 2 101 "$PWZ")" in *stone*) PWOK=yes; break ;; esac
    ctl wait 10 >/dev/null
done
PWLINE=$(info "$PW" 100 "$PWZ")
echo "  bound phantom placer after its cycle: $PWLINE | bound+up cell=$(block_state_of 2 101 "$PWZ")"
[ -n "$PWOK" ] || fail "the bound phantom placer did not place its fed stone above the bound cell: $PWLINE"
[ "$(pw_inv_of "$PWLINE")" = empty ] || fail "the bound phantom placer should have spent its fed stone: $PWLINE"
case "$(block_state_of 2 100 "$PWZ")" in *air*) ;; *) fail "the bound cell itself should stay air (the placer works at bound+side): $(block_state_of 2 100 "$PWZ")" ;; esac
if [ "$SELFTEST" = phantomplacer ]; then
    [ "$(pw_inv_of "$PWLINE")" = "minecraft:stone x1@0" ] || fail "SELFTEST phantomplacer: the bound placer placed its fed stone above the bound cell and spent it (the real assertion); the flipped assertion 'the stone stays fed' fails, so the real one can fail"
    fail "SELFTEST phantomplacer: the flipped assertion passed (nothing placed), so the counterfactual proves nothing"
fi
# Unbound placer: fed, but nothing is bound, so nothing is placed anywhere.
feed "$PW_UNBOUND" 100 "$PWZ" minecraft:stone 1
ctl wait 40 >/dev/null
PWLINE=$(info "$PW_UNBOUND" 100 "$PWZ")
echo "  unbound phantom placer: $PWLINE | cell above=$(block_state_of $PW_UNBOUND 101 "$PWZ")"
[ "$(pw_inv_of "$PWLINE")" = "minecraft:stone x1@0" ] || fail "the unbound phantom placer should hold its fed stone: $PWLINE"
case "$PWLINE" in *"(unbound,"*) ;; *) fail "the unbound phantom placer should read unbound: $PWLINE" ;; esac
# Bind the breaker to the stone at x=18 and let its cycle break and collect.
pf_store_connector 18 100 "$PWZ"
pf_pass_connector "$PW_BRK" 100 "$PWZ"
PWOK=""
for _ in $(seq 1 30); do
    PWLINE=$(info "$PW_BRK" 100 "$PWZ")
    if [ "$(pf_bound_of "$PWLINE")" = "18,100,$PWZ" ]; then PWOK=yes; break; fi
    ctl wait 6 >/dev/null
done
echo "  bound phantom breaker: $PWLINE"
[ -n "$PWOK" ] || fail "the connector pass did not bind the phantom breaker to 18,100,$PWZ: $PWLINE"
PWOK=""
for _ in $(seq 1 60); do
    PWLINE=$(info "$PW_BRK" 100 "$PWZ")
    if [ "$(pw_inv_of "$PWLINE")" = "minecraft:cobblestone x1@0" ]; then PWOK=yes; break; fi
    ctl wait 10 >/dev/null
done
echo "  bound phantom breaker after its cycle: $PWLINE | bound cell=$(block_state_of 18 100 "$PWZ")"
[ -n "$PWOK" ] || fail "the bound phantom breaker did not break its bound stone and collect the cobblestone: $PWLINE"
case "$(block_state_of 18 100 "$PWZ")" in *air*) ;; *) fail "the bound stone should be gone: $(block_state_of 18 100 "$PWZ")" ;; esac
[ "$(bp_comparator_of "$PWLINE")" = 1 ] || fail "one item in nine slots should read comparator 1: $PWLINE"
if [ "$SELFTEST" = phantomworker ]; then
    [ "$(pw_inv_of "$PWLINE")" = empty ] || fail "SELFTEST phantomworker: the bound breaker broke its bound stone and collected its cobblestone drop into slot 0 (the real assertion); the flipped assertion 'the inventory stays empty' fails, so the real one can fail"
    fail "SELFTEST phantomworker: the flipped assertion passed (nothing collected), so the counterfactual proves nothing"
fi
PWTake=$(take_slot "$PW_BRK" 100 "$PWZ" 0)
echo "  take: $PWTake"
case "$PWTake" in *"took minecraft:cobblestone x1"*) ;; *) fail "the take did not move the breaker's cobblestone: $PWTake" ;; esac
# Unbound breaker: the stone beside it stands through the same window.
ctl wait 40 >/dev/null
PWLINE=$(info "$PW_BRK_UNBOUND" 100 "$PWZ")
echo "  unbound phantom breaker: $PWLINE | stone cell=$(block_state_of 26 100 "$PWZ")"
[ "$(pw_inv_of "$PWLINE")" = empty ] || fail "the unbound phantom breaker should hold nothing: $PWLINE"
case "$(block_state_of 26 100 "$PWZ")" in *stone*) ;; *) fail "the unbound breaker's stone should still stand: $(block_state_of 26 100 "$PWZ")" ;; esac
echo "  the bound phantom placer placed its fed stone above its bound cell and spent it while an unbound placer held its stone, and the bound phantom breaker broke its bound stone collecting cobblestone x1 (taken x1, comparator 1) while an unbound breaker left its stone standing"

echo "== the Phantom Redstoneface: the bound block's per-facing weak/strong signals mirror through the face (0.2.41) =="
# TileEntityPhantomRedstoneface at cd9d9c63: each tick while the bound
# thing is in range, providesWeak/Strong[side] take the bound block's
# getSignal/getDirectSignal on that facing; BlockPhantom then answers
# per-facing queries from those arrays (signal source only here).
# Rig on the fresh row z=-164: lever -> repeater -> wire line decaying
# 15..5 (bound cell = the wire cell reading power 5), face bound to it
# at x=16 with its own output wire at x=17; unbound face at x=20, wire x=21.
RF=16; RF_UNBOUND=20; RFZ=-164
ctl command "fill -4 99 $((RFZ - 4)) 26 99 $((RFZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((RFZ - 4)) 26 102 $((RFZ + 4)) minecraft:air" >/dev/null
# A redstone block feeds the line at 15; the wire decays 15,14,… so a
# power-5 cell exists down the line (found by polling below, not assumed).
ctl command "setblock -1 100 $RFZ minecraft:redstone_block" >/dev/null
for x in 0 1 2 3 4 5 6 7 8 9 10 11 12; do
    ctl command "setblock $x 100 $RFZ minecraft:redstone_wire" >/dev/null
done
ctl command "setblock $RF 100 $RFZ actuallyadditions:phantom_redstoneface" >/dev/null
ctl command "setblock $((RF + 1)) 100 $RFZ minecraft:redstone_wire" >/dev/null
ctl command "setblock $RF_UNBOUND 100 $RFZ actuallyadditions:phantom_redstoneface" >/dev/null
ctl command "setblock $((RF_UNBOUND + 1)) 100 $RFZ minecraft:redstone_wire" >/dev/null
ctl wait 30 >/dev/null
expect_block "$RF" 100 "$RFZ" actuallyadditions:phantom_redstoneface
RFX=""
for _ in $(seq 1 30); do
    for x in 0 1 2 3 4 5 6 7 8 9 10 11 12; do
        if [ "$(comparator_power $x 100 "$RFZ")" = 5 ]; then RFX=$x; break; fi
    done
    [ -n "$RFX" ] && break
    ctl wait 6 >/dev/null
done
[ -n "$RFX" ] || fail "no wire cell in the decay line read power 5 (reads: $(for x in 0 5 10 12; do echo -n "x$x=$(comparator_power $x 100 "$RFZ") "; done); states: block=$(block_state_of -1 100 "$RFZ") w0=$(block_state_of 0 100 "$RFZ"))"
echo "  bound cell: the wire at x=$RFX reads power 5"
pf_store_connector "$RFX" 100 "$RFZ"
pf_pass_connector "$RF" 100 "$RFZ"
rf_weak_of() { sed -nE 's/.*weak ([0-9,]+),.*/\1/p' <<<"$1"; }
rf_strong_of() { sed -nE 's/.*strong ([0-9,]+),.*/\1/p' <<<"$1"; }
RFOK=""
for _ in $(seq 1 40); do
    RFLINE=$(info "$RF" 100 "$RFZ")
    case "$(rf_weak_of "$RFLINE")" in *",5"*|5) RFOK=yes; break;; esac
    ctl wait 6 >/dev/null
done
echo "  bound phantom redstoneface: $RFLINE"
[ -n "$RFOK" ] || fail "the redstoneface did not mirror the bound wire's power 5 into its weak array: $RFLINE"
case "$RFLINE" in *"bound $RFX,100,$RFZ"*) ;; *) fail "the redstoneface should read bound $RFX,100,$RFZ: $RFLINE" ;; esac
# Measured at this pin: an east-west wire cell's own reads are
# weak = strong = [down 0, up 5, north 0, south 0, west 5, east 5] at
# power 5 (the line connects east-west only; the pin's direct read
# returns the same conducted values) — the face mirrors both exactly.
[ "$(rf_weak_of "$RFLINE")" = "0,5,0,0,5,5" ] || fail "the weak mirror should read 0,5,0,0,5,5 for the power-5 wire cell: $RFLINE"
[ "$(rf_strong_of "$RFLINE")" = "0,5,0,0,5,5" ] || fail "the strong mirror should read 0,5,0,0,5,5 for the power-5 wire cell: $RFLINE"
EXPECTED_RF=5
if [ "$SELFTEST" = redstoneface ]; then
    echo "(selftest: asserting the face-powered wire reads 6 instead of the bound cell's 5)"
    EXPECTED_RF=6
fi
RFOUT=""
for _ in $(seq 1 30); do
    RFOUT=$(comparator_power $((RF + 1)) 100 "$RFZ")
    [ "$RFOUT" = "$EXPECTED_RF" ] && break
    ctl wait 6 >/dev/null
done
echo "  face-powered output wire: power $RFOUT (bound cell x$RFX at 5, face weak $(rf_weak_of "$RFLINE"), strong $(rf_strong_of "$RFLINE"))"
[ "$RFOUT" = "$EXPECTED_RF" ] || fail "the wire beside the bound redstoneface reads power '$RFOUT', expected $EXPECTED_RF (the bound wire cell's power 5 mirrored)"
if [ "$SELFTEST" = redstoneface ]; then
    fail "SELFTEST redstoneface: the flipped assertion passed (output wire read the wrong power), so the counterfactual proves nothing"
fi
# Unbound: a fresh face provides zero everywhere and powers nothing.
RFULINE=""
for _ in $(seq 1 20); do
    RFULINE=$(info "$RF_UNBOUND" 100 "$RFZ")
    case "$RFULINE" in *"(unbound,"*"weak 0,0,0,0,0,0"*) break;; esac
    ctl wait 6 >/dev/null
done
echo "  unbound phantom redstoneface: $RFULINE | output wire power $(comparator_power $((RF_UNBOUND + 1)) 100 "$RFZ")"
case "$RFULINE" in *"(unbound,"*"weak 0,0,0,0,0,0, strong 0,0,0,0,0,0"*) ;; *) fail "the unbound redstoneface should read unbound with zero arrays: $RFULINE" ;; esac
[ "$(comparator_power $((RF_UNBOUND + 1)) 100 "$RFZ")" = 0 ] || fail "the unbound redstoneface powered its output wire (power $(comparator_power $((RF_UNBOUND + 1)) 100 "$RFZ")), expected 0"
echo "  the bound phantom redstoneface mirrored its bound wire cell's power 5 per facing (strong all zero) and powered the wire beside it at exactly 5, while an unbound redstoneface provided zero on every facing"

echo "== the Energizer and the Enervator (0.2.67) =="
energizer_phase
echo "== the Battery Box (0.2.68) =="
battery_box_phase
echo "== the Energy Laser Relay network (0.2.69) =="
laser_relay_phase
echo "== the relay's range upgrade (0.2.70) =="
laser_range_phase
echo "== the Item Laser Relay (0.2.71) =="
laser_item_phase
echo "== the Fluid Laser Relay (0.2.73) =="
laser_fluid_phase
echo "== the Item Laser Relay's own laser recipe (0.2.74) =="
laser_item_recipe_phase
echo "== the relay's exact shape (0.2.72) =="
relay_shape_phase
echo "== the Double Crusher's screen (0.2.72) =="
double_crusher_screen_phase
echo "== the own Black Quartz Ore overlay model and Oil Generator top animation (0.2.75) =="
texture_compliance_phase
echo "== the Shock Suppressor: 300 FE per in-range explosion position/entity, 22-box shape, recipe (0.2.76) =="
shock_suppressor_phase
echo "== the Heat Collector: 40 FE/t from four lava neighbours, 30,000 FE cap, 38-box shape, sharing, recipe (0.2.77) =="
heat_collector_phase
echo "== the Leaf Generator: 300 FE per leaf from a 7x7x7 cube, 35,000 FE cap, redstone freeze, sharing, recipe (0.2.78) =="
leaf_generator_phase
echo "== the Bio Reactor: three distinct foods make 36 FE/t for 195 ticks, 200,000 FE buffer, redstone freeze, sharing, comparator, recipe (0.2.79) =="
bio_reactor_phase
echo "== the Firework Box: 100-tick timer, 500 FE a shot, generated firework rocket, redstone freeze, pulse mode, 22-box shape (0.2.80) =="
firework_box_phase
echo "== the Lamp Controller and the sixteen colored lamps: faced flood, signal on/off, empty-hand toggle, dye recolour, placement facing (0.2.81) =="
lamp_phase

ctl command "tp @s 0.5 100 3.5" >/dev/null
ctl wait 6

control

echo "PASS: the rice crop block generated from its configured feature over water-adjacent farmland (place feature + find-block, mature crop breaking to the jar loot envelope: rice x1-3 plus rice_seeds, or the seeds fallback, seeds planting on farmland), the flax crop block generated from its configured feature (place feature + find-block, mature crop breaking to the jar loot envelope: string x2-6 plus flax_seeds, or the seeds fallback, seeds planting on farmland), the coffee crop block generated from its configured feature (place feature + find-block, mature crop breaking to coffee_beans at/above the jar floor, beans planting on farmland), the canola crop block generated from its configured feature (place feature + find-block, mature crop breaking to canola>=2 + seeds>=1, seeds planting on farmland), the adjacent crusher took it and crushed coal ore into 3 coal, an unfuelled generator made nothing, a crusher without FE crushed nothing, stone was refused by both, a broken generator kept its FE and burn on its item and came back with them when placed again (a fresh machine did not), a broken loaded crusher kept its FE and progress without carrying its stacks and came back with an empty container (an empty one came back empty), the machines survived a relaunch, the Coal Generator's own recipe unlocked and crafted one machine from six cobblestone (all c:cobblestones tag members), two iron casings and a coal with every ingredient consumed (iron ingots in the casing cells and stone in the cobblestone cells stayed empty), the Iron Casing's own recipe crafted one from #c:ingots/iron, #c:rods/wooden and one Black Quartz with every item consumed (gold ingots and coal in the tag cells stayed empty), the Black Quartz Ore placed and dropped Black Quartz from its own loot table (stone the same way dropped cobblestone, silk touch dropped the ore block instead), the ore smelted and blasted into one Black Quartz each and crushed into two, the ore's configured feature registers under the 26.3 worldgen/feature folder and /place feature generates black quartz ore that drops black_quartz x1 when mined (stone differential drops cobblestone), the Atomic Reconstructor faced away from the player who placed it, a generator beside it charged its 300,000 CF buffer, one 1,040 CF shot turned the redstone wire in its beam into a restonia crystal drop and left the block gone and the buffer empty (a stone block at the same distance stayed and the shot still spent its 1,000 CF; 1,039 CF converted nothing; the beam reached a block ten away and not one eleven away; two convertible blocks in one plane were both converted by 1,120 CF and only one by 1,040; a redstone block froze its cycle; a broken one kept its buffer on its item), the beam's item half converted a dropped redstone into one Restonia Crystal with its count conserved and its output marked aa_cnv (the same item two blocks across the beam stayed redstone while the shot spent only its 1,000 CF gate; a stack of three converted exactly one and left two, unmarked; a west-facing beam converted its item too), the two item-only laser recipes converted at their own energy (rotten flesh into leather at 20,000 CF and quartz into a prismarine shard at 30,000 CF, each leaving an empty buffer), the reconstructor's redstone mode started off and a stick left it there while a click holding a redstone torch switched it to pulse mode without placing the torch, pulse mode neither ran its cycle nor fired without a signal, a redstone block beside the machine fired exactly one 1,040 CF shot on each of two rising edges (two crystals, a 2,080 CF buffer emptied, the cycle untouched) while the same machine without the toggle stayed frozen on the same signal and spent nothing, and the Crusher's recipe — uncraftable until this slice — now crafts from two restonia crystals, proving the chain closed; the lens (eight glass and a Black Quartz, all nine consumed) crafted and right-clicked into the reconstructor's empty slot (info read lens actuallyadditions:lens x1), a second lens was refused by the occupied slot and a stick was refused by the slot, and a dropped lens in the beam became lens_of_color for the 1,000 CF gate plus the 5,000 CF ring conversion (40 CF left) while a dropped stick stayed and spent only its gate, and the harness-given miner lens in the slot made a 61,000 CF shot swap the sighted stone for one of the nine mining-lens ores (the block read back with ctl block) while a fresh default-lens machine kept its stone and spent only its gate, and the harness-given detonator lens in the slot made a 251,000 CF shot set off the artefact's sourceless radius-10 fiery blast — spending 250,000 CF and lighting fire in the arena while **keeping** the sighted stone, because upstream's ExplosionInteraction.NONE keeps blocks at this pin — whereas a fresh default-lens machine kept its 250,000 CF, started no fire and kept its stone, and the harness-given killer lens made a 3,500 CF shot hurt a NoAI cow in the sighted air cell for 20 damage from a fake player's player_attack at 2,500 CF (the cow's health 0, the buffer 0, the readout naming killer @ 2500 CF at a solid sight) while the default-lens differential kept its cow and spent only the 1,000 CF gate, the harness-given disenchanting lens made a 251,000 CF shot move sharpness from a dropped diamond sword onto a dropped book in the sighted cell (the book's stored_enchantments named sharpness, the sword lost it, the buffer 0, the readout naming disenchanting @ 250000 CF) while the default-lens differential left both items untouched and spent only the 1,000 CF gate, and the three machines drove vanilla comparators whose signals were read as the power of redstone wires in front of them (a coal-charged 32,000 FE generator read 8, a 30,000 FE crusher read 7, a 40,000 CF reconstructor read 2 with a frozen cycle) while plain stone and a fresh uncharged generator read 0, and the Double Crusher took two coal ore inputs into two separate tracks, made 3 coal in each of its two output slots and spent all 12,000 FE across two 150-tick operations while a single crusher with one input made one output and spent 4,000, and its auto-split button halved a stack of eight between the two input slots, and the Powered Furnace turned two raw-iron inputs into two ingots from one shared 30,000 FE buffer (4,000 FE spent across two 80-tick tracks) while a second furnace with one input made one ingot and spent 2,000, and its button halved a stack of eight between slots 0 and 2, and the Canola Press turned two canola inputs into 160 mB of oil from one 40,000 FE buffer while a one-input press made 80 mB and an uncharged one made none, and the Coffee Machine brewed one cup from beans, 1,000 mB of water and 75,000 FE under a neighbour redstone signal (500 mB and all FE spent) while no-water, lava-filled, fresh and fully-fed-but-unpowered machines stayed empty and spent nothing, and the Fermenting Barrel turned 80 mB of canola oil into 80 mB of refined canola oil in 100 ticks (input spent) while an unseeded barrel and a water-filled one stayed inert, and a fermented-spider-eye coffee cup carried invisibility 25 s amp0 in its custom_data (the take readout, the eye spent by the brew) with drinking it in survival applying invisibility for 25x20 ticks by ctl effects, while a no-ingredient cup carried none and applied nothing, and the Oil Generator burned one 50 mB canola charge into exactly 4000 FE at 40 FE/t and one refined canola charge into 9600 FE at 80 FE/t (both charges spent) while an unseeded generator, a water-filled one, one with 49 mB (less than a charge) and one beside a redstone block made nothing and kept their fuel, and the Fluid Collector took exactly one 1000 mB bucket from the water source it faced (the cell left air, the tank read minecraft:water x1000) and one bucket from the full water cauldron beside its twin (the cauldron left standing empty) while collectors facing air or flowing water stayed empty and a redstone-powered collector froze with its source untouched, its drain-only tank refused a harness fill, and the Fluid Placer spent its seeded 1000 mB placing a water source in its faced cell (read back with ctl block, tank empty) while an empty placer placed nothing - neither machine declares an FE buffer upstream, so FE spent is exactly none, and the Lava Factory Controller spent exactly 150,000 FE at the 200th tick of each of two cycles to set one lava block above itself (none spent before firing) while a three-casing rig, a 149,000 FE rig and a rig with lava already above kept every FE with no work banked and no lava made, and the XP Solidifier banked a 3-point orb as points only and a crossing 13-point orb as exactly two Solidified Experience items in its output slot (taken x2, comparator 1 then 0), granted exactly 8 points for one used item with the creative stack kept, left an orb eight blocks outside its ±5 box untouched through every leg, absorbed nothing while redstone-powered and banked the waiting orb (x2) once unpowered, refused a stick at its melt slot and melted three fed items into three outputs (taken x3), and the Auto-Breaker collected its faced stone's cobblestone drop into slot 0 in level mode (taken x1) while a powered breaker and a west-facing one kept their stones, fired once per rising edge in pulse mode merging its drops to x2 in slot 0, and the Auto-Placer set its one fed stone block in the faced cell and spent it while an occupied placer kept its fed dirt, and the Long-Range Breaker charged to 100 FE broke five stones past a bedrock and an air gap for exactly 25 FE (cobblestone x5@0, comparator 1, the bedrock standing) while a 39 FE pulse rig fired nothing, its rising edge at exactly 40 FE broke three stones for 15 FE, cell 8 broke while cell 9 stood, and the Ranged Collector's fresh empty whitelist left its in-box drop standing until the harness filter whitelisted cobblestone, collected it whole to slot 0 with the entity gone (taken x1, comparator 1 then 0) while unwhitelisted dirt, an outside-box cobblestone and a pickup-delayed x2 stack waited untouched (the delayed stack landing x2@0 once its delay cleared), a powered collector swept nothing until unpowered, and a pulse collector swept once on its rising edge, and the Automatic Precision Dropper dropped its fed count-1 cobblestone whole at the faced cell in level mode and emptied slot 0 (comparator 0) while a powered rig held its stack until unpowered, and in pulse mode dropped exactly one dirt per rising edge from its first filled slot (x3 to x2 to x1, the held signal inert, then the dirt ahead of the cobblestone behind it and finally the cobblestone), and the Farmer harvested exactly its mature wheat x1@6 for 250 FE and replants one seed from slot 0 for 350 FE in the same visit (950 -> 350 FE, immature and out-of-area wheat standing) while an uncharged rig held, a dirt rig tilled and planted for exactly 700 FE, a powered rig froze at 600 FE and harvested once unpowered without replanting below the plant gate (600 -> 350 FE), and a compass click shrank its walk to the single 1x1 centre cell, and the Feeder fed exactly one of two in-box cows into love for exactly one wheat (x4 -> x3, animals 2, comparator 1) with every parsed health unchanged at 4 HP (feedAnimal sets love, it does not heal) and the out-of-box cow untouched at InLove 0 while a single-animal rig held its stack at animals 1 and a thirty-animal rig held its stack at animals 30 (comparator 15), and the Item Interface forwarded exactly four coal into its bound chest (x2 -> x6 parsed in the chest, the pass-through slot empty, bound 1,100,-110) while an unbound interface and a two-chest interface held their x4 with neither chest touched, and the Hopping Item Interface collected its dropped coal x3 into its bound chest with the entity gone, and the Player Interface forwarding its hopper-fed coal x4 into the placing player's inventory (parsed ctl inventory rise, slot empty, bound named) once the player returned in range while holding all four untouched at its slot while the player stood 40 blocks away and while unbound, and the Phantom Itemface forwarding its hopper-fed coal x4 into its connector-bound chest (parsed chest rise, slot empty, bound named, its comparator mirroring the chest signal 1) while an unbound itemface held its x4 with its chest untouched and comparator 0 and a far itemface held its x4 out-of-range at 20 blocks until a Phantom Booster above it doubled the reach to 32 and the four crossed, and the Phantom Liquiface sharing its adjacent collector's 1000 mB into its connector-bound placer tank whole (source empty, bound x1000 parsed at both ends, comparator mirroring signal 1) while an unbound liquiface held its source at x1000 with the bound tank empty and a far liquiface held out-of-range at 20 blocks until a Phantom Booster above it doubled the reach to 32 and the same 1000 mB crossed, and the Phantom Energyface draining its connector-bound generator into the adjacent crusher at the gated 80 FE/tick (both ends parsed exact against their t= windows, generation accounted, comparator mirroring) and filling a bound crusher from an adjacent generator at the same gated share, while an unbound energyface held its generator exact with the sink at 0 and a far energyface held out-of-range at 20 blocks until a Phantom Booster above it doubled the reach to 32 and the same gated transfer ran, and the Phantom Placer placing its fed stone above its connector-bound cell at range 3 on its 30-tick cycle (spent, bound cell air) while an unbound placer held its stone, and the Phantom Breaker breaking its bound stone and collecting cobblestone x1 (taken x1, comparator 1) while an unbound breaker left its stone standing, and the Phantom Redstoneface mirroring its connector-bound wire cell's power 5 per facing (strong all zero, the wire beside the face powered at exactly 5) while an unbound redstoneface provided zero on every facing, and the rice products crafted in a table (three rice into two dough with three consumed, the two slimeball crosses from four dough around a water bucket or a potion with the bucket returning empty, and a two-rice and a stick-in-a-dough-cell control staying empty), smelted dough into bread in a furnace, and crushed one rice into 2 sugar in the Crusher with the input consumed and an undeclared id refused, and the 46-row crushing sweep made every carried crushing recipe's declared output (chance bonuses bounded by their roll) with the input consumed and the 4,000 FE spent, while a stick fed to a charged Crusher made nothing and spent nothing, and the Empowerer made its Restonia and Enori crystals from four charged Display Stands (the Enori ring a gray dye, a snowball, a stone button and a cobblestone tag member) with every stand drained and its modifier consumed, while a wrong ring item kept all four modifiers, advanced no timer and made no output, and the Empowerer made its Diamatine and Palis crystals the same way (the Palis row the first with one modifier in three slots: three prismarine shards, every stand drained; two shards plus a stick kept the modifiers, advanced no timer and made no output), and the Restonia crystal block family ladders in a table (nine shards into one crystal, nine crystals into the crystal block, a block back into nine crystals, the empowered block the same pair and a crystal into nine shards, every ingredient consumed and the grid empty, while eight shards and a stick in the ninth shard cell each left the result empty), and both crystal blocks placed, read back and dropped themselves from their carried loot tables when mined in survival, and the Palis family did the same (its two blocks placed, read back and dropped themselves) and its ladder crafted (nine shards into one crystal, nine crystals into the block, a block back into nine crystals, the empowered block the same pair and a crystal into nine shards, every ingredient consumed and the grid empty, while eight shards and a stick in the ninth shard cell each left the result empty), and the Diamatine family did the same (its two blocks placed, read back and dropped themselves) and its ladder crafted (nine shards into one crystal, nine crystals into the block, a block back into nine crystals, the empowered block the same pair and a crystal into nine shards, every ingredient consumed and the grid empty, while eight shards and a stick in the ninth shard cell each left the result empty), and the Void family did the same (its two blocks placed, read back and dropped themselves) and its ladder crafted (nine shards into one crystal, nine crystals into the block, a block back into nine crystals, the empowered block the same pair and a crystal into nine shards, every ingredient consumed and the grid empty, while eight shards and a stick in the ninth shard cell each left the result empty), and the Emeradic family did the same (its two blocks placed, read back and dropped themselves) and its ladder crafted (nine shards into one crystal, nine crystals into the block, a block back into nine crystals, the empowered block the same pair and a crystal into nine shards, every ingredient consumed and the grid empty, while eight shards and a stick in the ninth shard cell each left the result empty), and the Enori family did the same (its two blocks placed, read back and dropped themselves) and its ladder crafted (nine shards into one crystal, nine crystals into the block, a block back into nine crystals, the empowered block the same pair and a crystal into nine shards, every ingredient consumed and the grid empty, while eight shards and a stick in the ninth shard cell each left the result empty), and the Enori crystal cluster placed and read back facing up, then broke in survival into 2-8 Enori Crystal Shards from its own loot table (silk touch took the cluster block instead), the control cell above staying air, and the Restonia crystal cluster did the same (its own 2-8 Restonia Crystal Shards, then the block under silk touch, the control cell above staying air), and so did the Palis one (its own 2-8 Palis Crystal Shards, then the block under silk touch, the control cell above staying air), and the Diamatine one the same (its own 2-8 Diamatine Crystal Shards, then the block under silk touch, the control cell above staying air), and the Void one the same (its own 2-8 Void Crystal Shards, then the block under silk touch, the control cell above staying air), and the Energizer charged the battery in its slot from its 4,000 FE buffer (the taken battery's own components read exactly 4,000), while a stick in the same slot left the buffer full and the output empty, and the Enervator drained that battery into the Crusher beside it, the battery handed to its output slot empty and all 4,000 FE arriving in the Crusher, and a Coal Generator charged a second Energizer through its energy capability until the stable buffer was taken whole by another battery, and the Battery Box pushed its charged enabled battery into the disabled one beside it until the source emptied (the two taken components proving the target gained exactly what the source lost) while a stick in the source slot moved nothing and a lone box kept its charge, and the Energy Laser Relay network moved a 100 FE charge over two linked relays into the crusher at the far end as exactly 95 FE (the basic tier's 5% loss) and kept it at 100 with the link cleared while the crusher stayed empty, the advanced tier delivered 92 (8%) and the extreme 90 (10%), the three tiers held exactly 1,000 / 10,000 / 100,000 FE, and a fuelled generator fed a linked relay network whose far crusher stayed empty until the Laser Wrench linked it, and the relay's range upgrade slotted by a click was read in its info line, one upgraded relay still refused a 20-block link (the shorter reach is the limit), both upgraded linked it, a 100 FE charge crossed it as exactly 95 FE, and taking the upgrade out pruned the link (both ends read links 0) so a second 100 FE charge stayed in the relay, and the Item Laser Relay network carried a coal through the interface into the chest beside the far relay (the interface left empty, bound to the near relay) while the same feed stayed in the interface with the link cleared, the advanced relay's +10 priority was served before the basic relay's chest, and the wrench refused to link an item relay to an energy relay, and the Double Crusher's mod screen opened from the harness command (ctl screen read mod) and its auto-split button flipped the flag exactly as the command does (a second press flipped it back), while the Laser Relay's block entity published the jar's exact 23-box union (the collision read 472 voxels for facing up and north, the north box set turned away from up) instead of the 16-box declaration's 464, and the Fluid Laser Relay drained a water cauldron beside an input-mode relay through a linked pair into the cauldron beside the far relay (the source left empty, the far one filled) and held both tanks after the unlink, while a dropped energy relay in the beam became a fluid relay for the 2,000 CF laser conversion plus the gate, and the Item Laser Relay's own laser recipe converted a dropped fluid relay into a basic item relay for the 2,000 CF conversion plus the 1,000 CF gate (40 left of 3,040) while a dropped stick in the same beam stayed a stick and left 2,040 CF, and the Black Quartz Ore and Oil Generator placed and read back with the own transparent-ore-over-stone model and own oil top animation, and the Shock Suppressor published the jar's exact 22-box union (1,596 voxels), kept all 56 stone blocks of its cube and its in-range cow standing when charged to 30,000 FE while paying 300 FE per in-range listed position and entity, while an uncharged and a redstone-powered suppressor lost blocks and spent nothing, TNT 14 blocks away was never protected, and 600 FE paid for exactly two positions before the cube lost blocks, and the Heat Collector published the jar's exact 38-box shape (the host's 34-box canonical union, 1,400 voxels, box sum 108.500), made exactly 40 FE/tick from four lava neighbours to its 30,000 FE cap while a three-lava control made 0 FE with timer 0, shared a sixth of its buffer per tick into an adjacent Crusher above it (collector held near 200 FE while the crusher gained exactly 40 FE/tick), and its own craft crafts from four iron bars, a repeater, two Advanced Coils, an Enori Crystal and an Iron Casing, and the Leaf Generator harvested six oak leaves in its 7x7x7 cube for 1800/35000 FE with the leaves gone while a redstone block beside it froze it at 0 FE with the leaves standing and it resumed at 900 FE once the block was removed, a Crusher above it received the whole 1800 FE while the generator drained to 0, five leaves at +/-4 outside the cube and a stone-only box made 0 FE with every block standing, a full leaf cube stopped at 34,800 FE with 79 of 195 leaves left because 300 FE no longer fit under the 35,000 cap, a broken generator kept its 600 FE on its item and came back with it when placed again (a fresh one read 0), and its own craft crafts from four Enori Crystals, one Iron Casing, two Empowered Restonia Crystal Blocks, one oak leaf and one Advanced Coil, and the Bio Reactor took one of each of three distinct foods (bread, carrot, apple) and made exactly 36 FE/tick over its t= window (36 * (195 - burn) at every tick) with each stack shrunk by one, burned two charges to 14,040 FE with comparator 1 on a wired comparator, made 4 FE/t for 199 ticks from one bread (796 FE), stayed frozen at 0 FE with its foods untouched beside a redstone block and resumed once removed, made 0 FE and took nothing from a stone click, a seeded stone and a stick, and shared its 7,020 FE to a Crusher above it (reactor 0, crusher 7,020), and its own craft crafts from six Empowered Enori Crystals, two Iron Casings and one oak sapling (#minecraft:saplings), and the Firework Box (0.2.80) kept its timer frozen while redstone-powered at 1,000 FE and fired nothing, then unpowered ran the 100-tick timer and spawned a minecraft:firework_rocket at y+1 within areaOfEffect 2 carrying the generated minecraft:fireworks component (1..4 small_ball explosions of 1..5 dye colours, flight_duration 1, LifeTime 20..31) for 500 FE with a second cycle emptying it to 0 FE with a second rocket and a third cycle at 0 FE firing nothing, and in pulse mode (a redstone-torch click, the torch never placed) 130 unpowered ticks kept the timer frozen with no shot while each rising edge fired exactly one rocket for 500 FE (a held signal, a falling edge and a rising edge at 0 FE fired nothing), and its collision shape is the jar's 3,152-voxel 22-box union, and its own craft crafts from two gunpowder (#c:gunpowders), one firework rocket, two sticks (#c:rods/wooden), one Iron Casing and three Enori Crystals (all consumed), and the Lamp Controller and sixteen colored lamps (0.2.81): a north-facing controller lit its faced lamp chain (white, the lime lamp above it, red, blue and the cyan branch) from a redstone block beside it while a gapped lamp, a lamp behind it and a far lamp stayed dark, removing the block darkened all five and re-powering relit them, an unpowered empty-hand click toggled one lamp on and off, a stick click changed nothing and kept the stick, a survival red dye click recoloured the white lamp to lamp_red keeping lit=true and spent one of two red dye, a creative blue dye click made it lamp_blue keeping lit=true without spending the dye, the recoloured lamp still joined the powered flood, a player-placed controller from the north looking south read facing=north and lit its north lamp with a signal, and all sixteen lamp recipes and the Lamp Controller recipe (any lamp in the centre) unlocked and crafted in a vanilla table with every ingredient consumed (a stick in a dye cell or the controller centre stayed empty)"
