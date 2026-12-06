// Origins as data and the rules that don't need the game: the ten origins of the mod (from its
// `data/origins/origins/*.json`), the powers each has, one small text file of choice per player,
// the `/origin` commands, and what a power does to damage and to breathing.
//
// This file is injected into horizon-core (noise/mod.rs, `pub`) so that every crate the hooks live in
// (horizon-client's game, horizon-client-lib's breathing) reaches the same table of who has which
// origin (`state`), as Classic Farlands shares its settings.

/// `(id, impact 0..=3, powers)`: the origins of the mod in the order of its selection screen.
pub const ORIGINS: &[(&str, u8, &[&str])] = &[
    ("origins:human", 0, &[]),
    ("origins:enderian", 2, &["throw_ender_pearl", "water_vulnerability", "pumpkin_hate", "extra_reach", "ender_particles", "damage_from_potions"]),
    ("origins:merling", 3, &["water_breathing", "water_vision", "aqua_affinity", "swim_speed", "like_water", "aquatic", "conduit_power_on_land", "air_from_potions"]),
    ("origins:phantom", 3, &["phantomize", "translucent", "phasing", "invisibility", "burn_in_daylight", "hunger_over_time", "fragile", "phantomize_overlay"]),
    ("origins:elytrian", 1, &["elytra", "launch_into_air", "aerial_combatant", "light_armor", "claustrophobia", "more_kinetic_damage"]),
    ("origins:blazeborn", 3, &["fire_immunity", "nether_spawn", "burning_wrath", "hotblooded", "water_vulnerability", "flame_particles", "damage_from_snowballs", "damage_from_potions"]),
    ("origins:avian", 1, &["slow_falling", "fresh_air", "like_air", "tailwind", "lay_eggs", "vegetarian"]),
    ("origins:arachnid", 1, &["climbing", "master_of_webs", "carnivore", "fragile", "arthropod"]),
    ("origins:shulk", 1, &["shulker_inventory", "natural_armor", "strong_arms", "strong_arms_break_speed", "no_shield", "more_exhaustion"]),
    ("origins:feline", 2, &["fall_immunity", "sprint_jump", "velvet_paws", "nine_lives", "weak_arms", "scare_creepers", "cat_vision"]),
];

/// The powers this port runs so far. The rest of the 61 are listed by `/origin powers` with a `(not yet)`.
pub const IMPLEMENTED_POWERS: &[&str] = &[
    "water_breathing", "fall_immunity", "fire_immunity", "cat_vision", "hotblooded",
    "fragile", "nine_lives", "natural_armor", "tailwind", "extra_reach",
    "more_kinetic_damage", "damage_from_potions", "carnivore", "vegetarian", "no_shield",
    "slow_falling", "fresh_air", "damage_from_snowballs", "burning_wrath",
    "strong_arms_break_speed", "aqua_affinity", "weak_arms", "water_vision", "master_of_webs", "aerial_combatant",
    "ender_particles", "flame_particles", "water_vulnerability", "lay_eggs",
    "more_exhaustion", "pumpkin_hate", "sprint_jump", "launch_into_air",
    "strong_arms", "light_armor", "nether_spawn", "throw_ender_pearl", "swim_speed", "claustrophobia",
    "elytra",
    "like_air",
    "shulker_inventory",
    "climbing", "arthropod",
    "like_water", "aquatic", "conduit_power_on_land", "air_from_potions",
    "velvet_paws", "scare_creepers",
    "phantomize", "invisibility", "hunger_over_time", "phantomize_overlay",
    "translucent", "phasing", "burn_in_daylight",
];

/// `merling` as `origins:merling`; an id with a namespace is left as it is.
pub fn normalize(name: &str) -> String {
    let lower = name.trim().to_ascii_lowercase();
    if lower.contains(':') {
        lower
    } else {
        format!("origins:{lower}")
    }
}

pub fn find(id: &str) -> Option<&'static (&'static str, u8, &'static [&'static str])> {
    ORIGINS.iter().find(|o| o.0 == id)
}

pub fn has_power(origin: &str, power: &str) -> bool {
    find(origin).is_some_and(|o| o.2.contains(&power))
}

/// `origins:merling` as `Merling`.
pub fn display(id: &str) -> String {
    let short = id.rsplit(':').next().unwrap_or(id);
    let mut chars = short.chars();
    match chars.next() {
        Some(c) => c.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

pub fn impact_name(impact: u8) -> &'static str {
    match impact {
        0 => "none",
        1 => "low",
        2 => "medium",
        _ => "high",
    }
}

// ---- What a power does ----------------------------------------------------------------

/// `minecraft:is_fire`'s damage types, what `origins:fire` matches.
const FIRE_DAMAGE: &[&str] = &["in_fire", "campfire", "on_fire", "lava", "hot_floor", "unattributed_fire"];

/// `minecraft:fall` as `fall`.
fn short(damage_type: &str) -> &str {
    damage_type.rsplit(':').next().unwrap_or(damage_type)
}

/// `origins:invulnerability`: Feline's `fall_immunity` (damage named `fall`) and Blazeborn's
/// `fire_immunity` (fire damage).
pub fn invulnerable_to(origin: &str, damage_type: &str) -> bool {
    let kind = short(damage_type);
    (has_power(origin, "fall_immunity") && kind == "fall")
        || (has_power(origin, "fire_immunity") && FIRE_DAMAGE.contains(&kind))
}

/// `origins:modify_damage_taken`: Elytrian's `more_kinetic_damage`, +50% (`multiply_base` 0.5) of fall and
/// fly-into-wall damage. The number the damage is multiplied by; 1.0 changes nothing.
pub fn damage_taken_factor(origin: &str, damage_type: &str) -> f32 {
    if has_power(origin, "more_kinetic_damage") && matches!(short(damage_type), "fall" | "fly_into_wall") {
        1.5
    } else {
        1.0
    }
}

// ---- Custom hooks: digging, for Merling and Shulk and Feline -----------------------------------------
//
// Horizon's `native_break_speed` (NeoForge's BreakSpeed) is not in the hook catalog, so the bundle attaches
// to it as a raw target. It runs wherever the dig is worked out: single player, a host for each guest, a
// client's own prediction.

/// `origins:natural_stone`: `#minecraft:base_stone_overworld`, `#minecraft:base_stone_nether` and the sandstones.
pub const NATURAL_STONE: &[&str] = &[
    "minecraft:stone",
    "minecraft:granite",
    "minecraft:diorite",
    "minecraft:andesite",
    "minecraft:tuff",
    "minecraft:deepslate",
    "minecraft:netherrack",
    "minecraft:basalt",
    "minecraft:blackstone",
    "minecraft:sandstone",
    "minecraft:smooth_sandstone",
    "minecraft:red_sandstone",
    "minecraft:smooth_red_sandstone",
];

pub fn is_natural_stone(block: &str) -> bool {
    NATURAL_STONE.contains(&block)
}

/// What the game says about a dig, for `break_speed`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BreakContext {
    /// The block is natural stone.
    pub natural_stone: bool,
    /// How many of its six neighbours are natural stone.
    pub natural_stone_neighbours: u8,
    /// The tool in the hand is the right one for the block.
    pub effective_tool: bool,
    /// The player's eyes are in water.
    pub eyes_in_water: bool,
    /// The player is in water and off the ground.
    pub in_water_off_ground: bool,
    /// The player has Strength (not read yet: always false).
    pub strength: bool,
}

/// The break speed a power changes, in the order Apoli applies a modifier: additions, then the totals.
/// - Shulk `strong_arms_break_speed`: +0.06 on natural stone without the effective tool.
/// - Merling `aqua_affinity`: `multiply_total` 4 (x5) under water and, again, in water off the ground:
///   the two slowdowns of vanilla (a fifth each) taken away.
/// - Feline `weak_arms`: `multiply_total` -1 (x0) on natural stone with more than two natural-stone
///   neighbours, unless Strength.
pub fn break_speed(origin: &str, speed: f32, context: &BreakContext) -> f32 {
    let mut speed = speed;
    if has_power(origin, "strong_arms_break_speed") && context.natural_stone && !context.effective_tool {
        speed += 0.06;
    }
    if has_power(origin, "aqua_affinity") {
        if context.eyes_in_water {
            speed *= 5.0;
        }
        if context.in_water_off_ground {
            speed *= 5.0;
        }
    }
    if has_power(origin, "weak_arms")
        && context.natural_stone
        && context.natural_stone_neighbours > 2
        && !context.strength
    {
        speed *= 0.0;
    }
    speed
}

/// A chat line without its legacy colour codes (`\u{a7}6` and the like), for the client's chat.
pub fn plain_text(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{a7}' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

// ---- Custom hooks, part 14: stone by hand, and light armor ---------------------------------------------

/// Shulk's `strong_arms` (`origins:modify_harvest`, allow, on `origins:natural_stone`): whether a dig by a
/// player with the power treats any tool as right for the block.
pub fn harvest_allowed(strong_digger: bool, block: &str) -> bool {
    strong_digger && is_natural_stone(block)
}

/// The armor points of a worn piece, for the slot it is in (`head`, `chest`, `legs`, `feet`): vanilla's
/// leather, golden, chainmail, iron, diamond and netherite sets and the turtle shell. 0 for any other item
/// (a carved pumpkin, a mod's armor) and for a piece in the wrong slot.
pub fn armor_points(slot: &str, item: &str) -> u8 {
    let name = item.rsplit(':').next().unwrap_or(item);
    let (material, piece) = match name.rsplit_once('_') {
        Some(split) => split,
        None => return 0,
    };
    let piece_slot = match piece {
        "helmet" => "head",
        "chestplate" => "chest",
        "leggings" => "legs",
        "boots" => "feet",
        _ => return 0,
    };
    if piece_slot != slot {
        return 0;
    }
    // (head, chest, legs, feet)
    let points = match material {
        "leather" => (1, 3, 2, 1),
        "golden" => (2, 5, 3, 1),
        "chainmail" => (2, 5, 4, 1),
        "iron" => (2, 6, 5, 2),
        "diamond" | "netherite" => (3, 8, 6, 3),
        "turtle" => (2, 0, 0, 0),
        _ => return 0,
    };
    match slot {
        "head" => points.0,
        "chest" => points.1,
        "legs" => points.2,
        _ => points.3,
    }
}

/// Elytrian's `light_armor` (`origins:restrict_armor`): armor above 2 points on the head, 5 on the chest, 4 on
/// the legs and 1 on the feet is not allowed.
pub fn armor_forbidden(origin: &str, slot: &str, item: &str) -> bool {
    if !has_power(origin, "light_armor") {
        return false;
    }
    let limit = match slot {
        "head" => 2,
        "chest" => 5,
        "legs" => 4,
        "feet" => 1,
        _ => return false,
    };
    armor_points(slot, item) > limit
}

/// The `/item` slot name of an armor slot of `on_equip` (`head`, `chest`, `legs`, `feet`): what the game's slot lookup
/// takes, for taking a piece off the owner of a single player world, who has no entity handle. `None` for any other slot.
pub fn armor_slot_name(slot: &str) -> Option<&'static str> {
    match slot {
        "head" => Some("armor.head"),
        "chest" => Some("armor.chest"),
        "legs" => Some("armor.legs"),
        "feet" => Some("armor.feet"),
        _ => None,
    }
}

// ---- Custom hook, part 19: Elytrian `elytra` ---------------------------------------------------------------

/// Elytrian's `elytra` (`origins:elytra_flight`): the origin glides with no elytra worn.
pub fn glides_without_elytra(origin: &str) -> bool {
    has_power(origin, "elytra")
}

// ---- Custom hook, part 20: Avian `like_air` -----------------------------------------------------------------

/// Avian's `like_air` (`origins:attribute_modify_transfer`, class `modify_air_speed`, attribute `movement_speed`,
/// multiplier 1): the speed the body can add to its own in the air (`Player.getFlyingSpeed`: 0.02, 0.026 while
/// sprinting) is raised by the movement speed attribute times the multiplier, so the Avian steers in the air as on the
/// ground. `None` when the origin has not the power.
pub fn like_air_speed(origin: &str, air_speed: f32, movement_speed: f32) -> Option<f32> {
    has_power(origin, "like_air").then(|| air_speed + movement_speed * 1.0)
}

// ---- Arachnid, part 24: wall climbing and the arthropod group ----------------------------------------------

/// The bane of arthropods enchantment.
pub const BANE_OF_ARTHROPODS: &str = "minecraft:bane_of_arthropods";

/// Impaling's name in an item's enchantments.
pub const IMPALING: &str = "minecraft:impaling";

/// Impaling at `level`: its extra damage against an aquatic target (2.5 a level).
pub fn impaling_damage(level: u32) -> f32 {
    2.5 * level as f32
}

/// Merling's `aquatic` (`origins:entity_group`, hidden): the player counts as an aquatic creature, so an Impaling
/// weapon does its extra damage to them, as Bane of Arthropods does to an Arachnid. The extra damage to add.
pub fn aquatic_bonus(origin: &str, impaling_level: u32) -> f32 {
    if has_power(origin, "aquatic") {
        impaling_damage(impaling_level)
    } else {
        0.0
    }
}

/// The most air a player can hold (`Entity.getMaxAirSupply`), and what Merling's `air_from_potions` gives
/// (`origins:gain_air` 60) when a potion is drunk.
pub const MAX_AIR_SUPPLY: i32 = 300;
pub const POTION_AIR: i32 = 60;

/// Merling's `air_from_potions`: the air a player has after drinking a potion (`Apoli GainAirAction`: the air and
/// 60, no more than the most). `None` for anyone else. It never lowers the air.
pub fn air_after_potion(origin: &str, air: i32) -> Option<i32> {
    has_power(origin, "air_from_potions").then(|| (air + POTION_AIR).min(MAX_AIR_SUPPLY).max(air))
}

/// Merling's `like_water` (LikeWaterMixin on `getFluidFallingAdjustedMovement`): a Merling in water does not sink. The
/// mixin zeroes a vertical speed near the sink's own (`gravity / 16`); here gravity reads as 0 while the player is
/// touching water, which is the same: the sink (`- gravity / 16`) is never added, so an idle Merling stays where it
/// is and one that swims keeps the speed it swims at. Whether the game's gravity for the player should read 0.
pub fn floats_in_water(origin: &str, touching_water: bool) -> bool {
    touching_water && has_power(origin, "like_water")
}

/// `ConduitBlockEntity.applyEffects`' reach: a player at `at` is within `frames / 7 * 16` blocks of the conduit at
/// `pos` (`BlockPos.closerThan`: the squared distance, over the block positions, under the range squared).
pub fn conduit_in_range(frames: usize, at: [f64; 3], pos: [i32; 3]) -> bool {
    let range = (frames / 7 * 16) as i64;
    let d: i64 = at
        .map(|v| v.floor() as i64)
        .iter()
        .zip(pos)
        .map(|(a, b)| (a - i64::from(b)).pow(2))
        .sum();
    d < range * range
}

/// Arachnid's `climbing` (`origins:climbing`, with the `origins:toggle` on the primary key): while the toggle is on
/// and the player has run into a wall (`collided_horizontally`), the wall is a ladder.
pub fn wall_climbing(origin: &str, enabled: bool, collided_horizontally: bool) -> bool {
    enabled && collided_horizontally && has_power(origin, "climbing")
}

/// Bane of Arthropods at `level`: its extra damage against an arthropod (`EnchantmentHelper`: 2.5 a level).
pub fn bane_damage(level: u32) -> f32 {
    2.5 * level as f32
}

/// Arachnid's `arthropod` (`origins:entity_group`): the player counts as an arthropod, so a Bane of Arthropods weapon
/// does its extra damage to them. The extra damage to add.
pub fn arthropod_bonus(origin: &str, bane_level: u32) -> f32 {
    if has_power(origin, "arthropod") {
        bane_damage(bane_level)
    } else {
        0.0
    }
}

// ---- Feline, part 28: velvet paws and scaring creepers --------------------------------------------------------

/// A mark of `state::mark_player`: creepers keep away from this player (Feline's `scare_creepers`).
pub const MARK_SCARE: u8 = 1;
/// A mark of `state::mark_player`: this player's movement makes no vibration (Feline's `velvet_paws`).
pub const MARK_VELVET: u8 = 2;

/// What an origin does to others around it, as marks.
pub fn marks_of(origin: &str) -> u8 {
    let mut flags = 0;
    if has_power(origin, "scare_creepers") {
        flags |= MARK_SCARE;
    }
    if has_power(origin, "velvet_paws") {
        flags |= MARK_VELVET;
    }
    flags
}

// ---- The selection menu: a server chest menu standing in for the original's screen ------------------
//
// The original opens a custom screen over custom packets, which Horizon has no equal for. A chest menu of
// two rows shows the ten origins, one icon each, in the order of ORIGINS: slots 2 to 6, then 11 to 15.

pub const MENU_ROWS: u8 = 2;
pub const MENU_TITLE: &str = "Choose your origin";
pub const MENU_SLOTS: [usize; 10] = [2, 3, 4, 5, 6, 11, 12, 13, 14, 15];

/// A read-only chest menu standing in for the View screen where a custom screen cannot be sent (guests).
/// Slot 4 holds the origin, 13 its description, and powers start at 18; four rows leave room for every origin.
pub const VIEW_MENU_ROWS: u8 = 4;
pub const VIEW_MENU_POWER_START: usize = 18;

/// The origin whose icon is in menu slot `slot`.
pub fn origin_in_slot(slot: i32) -> Option<&'static str> {
    let at = MENU_SLOTS.iter().position(|&s| i32::try_from(s).ok() == Some(slot))?;
    ORIGINS.get(at).map(|o| o.0)
}

/// The item that stands for an origin (the `icon` of its data file).
pub fn icon(id: &str) -> &'static str {
    match id.rsplit(':').next().unwrap_or(id) {
        "arachnid" => "minecraft:cobweb",
        "avian" => "minecraft:feather",
        "blazeborn" => "minecraft:blaze_powder",
        "elytrian" => "minecraft:elytra",
        "enderian" => "minecraft:ender_pearl",
        "feline" => "minecraft:orange_wool",
        "human" => "minecraft:player_head",
        "merling" => "minecraft:cod",
        "phantom" => "minecraft:phantom_membrane",
        "shulk" => "minecraft:shulker_shell",
        _ => "minecraft:barrier",
    }
}

/// The name an origin's icon shows in the menu.
pub fn menu_label(id: &str) -> String {
    match find(id) {
        Some(o) => format!("{} (impact: {})", display(o.0), impact_name(o.1)),
        None => display(id),
    }
}

/// Who may pick from the menu: players with no origin yet, and operators (level 2) to change it.
pub fn can_choose(current: Option<&str>, permission: u8) -> bool {
    current.is_none() || permission >= 2
}

// ---- Powers that need the hooks of Horizon's API 384 to 393 ------------------------------------

/// Avian's `fresh_air` (`origins:prevent_sleep`): no sleeping in a bed below this height.
pub const FRESH_AIR_HEIGHT: i32 = 86;

/// Whether the origin's `fresh_air` refuses a bed whose head is at height `y`.
pub fn prevents_sleep(origin: &str, y: i32) -> bool {
    has_power(origin, "fresh_air") && y < FRESH_AIR_HEIGHT
}

/// Blazeborn's `damage_from_snowballs` (`modify_damage_taken` +3 for a snowball): a snowball does no
/// damage to a player, so a hit of `thrown` damage with none left is one, and takes 3 (an egg, which
/// also does none, counts as a snowball: the damage hook doesn't say what was thrown).
pub fn snowball_damage_bonus(origin: &str, damage_type: &str, amount: f32) -> f32 {
    if has_power(origin, "damage_from_snowballs") && short(damage_type) == "thrown" && amount <= 0.0 {
        3.0
    } else {
        0.0
    }
}

/// Blazeborn's `nether_spawn` (`modify_player_spawn`, the Nether at 0.125 of the Overworld's distances).
pub const NETHER_SCALE: f64 = 0.125;
/// The Nether's own ceiling is bedrock at 127: the teleport goes to this height, the landing pass then lowers them.
pub const NETHER_ENTRY_Y: f64 = 90.0;
/// How long to wait for a teleport into another level to happen before giving up on landing them (ticks).
pub const NETHER_WAIT_TICKS: u32 = 200;

/// The Nether column a player at (x, z) in the Overworld goes to.
pub fn nether_column(x: f64, z: f64) -> (i32, i32) {
    ((x * NETHER_SCALE).floor() as i32, (z * NETHER_SCALE).floor() as i32)
}

/// Once the player is in the Nether: vanilla's own safe-spot search (`/spreadplayers`, under the roof, never in
/// liquid or fire) around the column, run in the Nether as that player. None for a name that is not a plain one.
pub fn nether_landing_command(name: &str, x: i32, z: i32) -> Option<String> {
    is_plain_name(name)
        .then(|| format!("execute in minecraft:the_nether as {name} run spreadplayers {x} {z} 0 6 under 120 false @s"))
}

/// A respawn point set by a bed or a respawn anchor (not by a command or a reset).
pub fn is_bed_cause(cause: &str) -> bool {
    matches!(cause, "bed" | "respawn_anchor")
}

/// Blazeborn's `burning_wrath` (`modify_damage_dealt` +3 while on fire): what is added to a hit the
/// player lands.
pub fn burning_wrath_bonus(origin: &str, on_fire: bool) -> f32 {
    if on_fire && has_power(origin, "burning_wrath") {
        3.0
    } else {
        0.0
    }
}

/// Phantom's `phantomize` (`origins:toggle`, primary key) only works above this food level, and ends when it is no longer above.
pub const PHANTOM_MIN_FOOD: i32 = 6;

/// Whether Phantom form can be held at this food level (the jar's `food_level > 6`).
pub fn phantom_food_holds(food: i32) -> bool {
    food > PHANTOM_MIN_FOOD
}

/// What `/origin phantomize` does: the new state, or why it can't. Turning it off always works.
pub fn phantomize_toggle(origin: Option<&str>, food: i32, active: bool) -> Result<bool, &'static str> {
    if !origin.is_some_and(|o| has_power(o, "phantomize")) {
        return Err("Only a Phantom can phantomize.");
    }
    if active {
        Ok(false)
    } else if phantom_food_holds(food) {
        Ok(true)
    } else {
        Err("You are too hungry to phantomize.")
    }
}

/// The commands (without the slash) that hold a phantomized Phantom's form for one second: `invisibility` (the jar's
/// `origins:invisibility`, while `phantomize` is on), `hunger_over_time` (`origins:exhaust`, 0.812 exhaustion a second:
/// the Hunger effect drains 0.005 a tick for each of its levels, so level 8 is 0.8 a second) and, in place of
/// `phantomize_overlay` (a green screen overlay: a client drawing the game does not offer here), a line over the hotbar.
pub fn phantom_commands(origin: Option<&str>, name: &str, phantomized: bool) -> Vec<String> {
    if !phantomized || !is_plain_name(name) || !origin.is_some_and(|o| has_power(o, "phantomize")) {
        return Vec::new();
    }
    vec![
        format!("effect give {name} minecraft:invisibility 2 0 true"),
        format!("effect give {name} minecraft:hunger 2 7 true"),
        format!("title {name} actionbar {{\"text\":\"Phantom form\",\"color\":\"green\"}}"),
    ]
}

/// The vanilla daylight window: night is 12542..23460, the rest of an overworld day is sunlit.
pub const DAY_START: i64 = 12542;
pub const DAY_END: i64 = 23460;

/// Whether this clock (already reduced modulo 24000) is in the sunlit part of the day.
pub fn is_daylight(day_time: i64) -> bool {
    let t = day_time.rem_euclid(24_000);
    t < DAY_START || t >= DAY_END
}

/// Phantom's `phasing`: while phantomized, the player may move through solid blocks. Obsidian and bedrock stay
/// solid; the hooks check the candidate box for those two before they cancel a collision query. The jar's default
/// `phase_down_condition` is applied by the movement hook itself: horizontal movement is always phased, while the
/// vertical part is left to the engine unless the player is sneaking (or moving upward). Checking the fall here
/// would switch phasing off on every other tick: walking leaves a small gravity step, and cancelling that step
/// makes the next tick look like a fall.
pub fn phasing_active(
    origin: Option<&str>,
    phantomized: bool,
    _falling: bool,
    _sneaking: bool,
) -> bool {
    phantomized && origin.is_some_and(|o| has_power(o, "phasing"))
}

/// The window's own player is stored under 0 by its command hooks. A helper injected into
/// `horizon-client-lib` cannot reach `crate::game`, so it reads the form through this core function.
pub const HOST_UUID: u128 = 0;
pub fn host_is_phantomized() -> bool {
    state::is_phantomized(HOST_UUID)
}

/// Phantom's `translucent`: a dimmed ABGR body colour (the alpha is the high byte). Keeps an already more
/// transparent colour, such as a spectator's, as it was.
pub const TRANSLUCENT_ALPHA: u32 = 0x66;
pub fn translucent_color(value: u32, phantom: bool) -> u32 {
    if !phantom {
        return value;
    }
    let alpha = ((value >> 24) & 0xFF).min(TRANSLUCENT_ALPHA);
    (value & 0x00FF_FFFF) | (alpha << 24)
}

/// Phantom's `burn_in_daylight`: sunlit, exposed to the sky, in the overworld, and not invisible (phantomized
/// Phantoms have the invisibility effect). Magic damage ignores armour and still works in Peaceful; two points
/// a second outpace Peaceful regeneration. Fire resistance is not queryable through Horizon's native player
/// state, so this is the one condition of the original power the port cannot check here.
pub fn daylight_damage_command(
    origin: Option<&str>,
    name: &str,
    day_time: i64,
    sky_light: u8,
    phantomized: bool,
    dimension: &str,
) -> Option<String> {
    if !origin.is_some_and(|o| has_power(o, "burn_in_daylight"))
        || phantomized
        || dimension != "minecraft:overworld"
        || sky_light < 15
        || !is_daylight(day_time)
        || !is_plain_name(name)
    {
        return None;
    }
    Some(format!("damage {name} 2 minecraft:magic"))
}

/// The owner of a single player world is kept under 0 by the commands they type in the window, and under their real uuid
/// by everything the server's hub tells (their guest record, their hooks, their menus). `uuid` is the id something was
/// queued under: when it is 0 and the owner is on the server's list of players (`present`), it is that owner, under the
/// real uuid the server's helpers know them by. Any other id comes back as it was.
pub fn guest_uuid(uuid: u128, owner: Option<u128>, present: &[u128]) -> u128 {
    match owner {
        Some(real) if uuid == 0 && present.contains(&real) => real,
        _ => uuid,
    }
}

/// Elytrian's `aerial_combatant` (`modify_damage_dealt` +100% while fall flying): what a hit the player
/// lands is multiplied by.
pub fn aerial_combatant_factor(origin: &str, gliding: bool) -> f32 {
    if gliding && has_power(origin, "aerial_combatant") {
        2.0
    } else {
        1.0
    }
}

// ---- Powers that are rules about items ---------------------------------------------------------

/// The jar's `origins:meat` item tag (`data/origins/tags/item/meat.json`). The `origins:meat` condition of the
/// original (a food property) is not separate here: the game only asks about food (`can_eat`), and an item
/// outside this list counts as not meat.
pub const MEAT: &[&str] = &[
    "minecraft:rotten_flesh", "minecraft:cod", "minecraft:tropical_fish", "minecraft:pufferfish", "minecraft:salmon",
    "minecraft:beef", "minecraft:porkchop", "minecraft:mutton", "minecraft:chicken", "minecraft:rabbit",
    "minecraft:cooked_chicken", "minecraft:cooked_rabbit", "minecraft:rabbit_stew", "minecraft:cooked_porkchop",
    "minecraft:cooked_cod", "minecraft:cooked_beef", "minecraft:cooked_mutton", "minecraft:cooked_salmon",
    "minecraft:spider_eye",
];

pub fn is_meat(item: &str) -> bool {
    MEAT.contains(&item)
}

/// May a player of this origin start eating the food `item`? Arachnid's `carnivore` refuses what is not meat,
/// Avian's `vegetarian` refuses meat (`origins:prevent_item_use`, the `origins:ignore_diet` tag is empty).
pub fn may_eat(origin: &str, item: &str) -> bool {
    // Enderian `pumpkin_hate`, the eating half (`prevent_item_use` of pumpkin pie). The other half hides players
    // wearing a carved pumpkin from the Enderian's view (`prevent_entity_render`): not done.
    if has_power(origin, "pumpkin_hate") && item == "minecraft:pumpkin_pie" {
        return false;
    }
    if has_power(origin, "carnivore") && !is_meat(item) {
        return false;
    }
    if has_power(origin, "vegetarian") && is_meat(item) {
        return false;
    }
    true
}

/// May a player of this origin start using `item` (hold it up, draw it)? Shulk's `no_shield` refuses shields.
pub fn may_use(origin: &str, item: &str) -> bool {
    !(has_power(origin, "no_shield") && item == "minecraft:shield")
}

/// Enderian's `damage_from_potions`: 2 damage (a heart) on drinking a potion, as the command that does it. The
/// original's `origins:hurt_by_water` damage type is not in Horizon; `minecraft:magic` is the nearest, and like it
/// ignores armor.
pub fn potion_damage_command(name: &str) -> Option<String> {
    is_plain_name(name).then(|| format!("damage {name} 2 minecraft:magic"))
}

/// Merling's `water_breathing` (WaterBreathingMixin): the air logic turned round. Under water the
/// air refills, on land it runs out. `vanilla` is whether the game says the player can breathe.
pub fn can_breathe(origin: &str, vanilla: bool) -> bool {
    if has_power(origin, "water_breathing") {
        !vanilla
    } else {
        vanilla
    }
}

// ---- Powers that are status effects ---------------------------------------------------------
//
// Done with the game's own `/effect`, run from the server's tick once a second (`state::due`).
// `/effect` works on any player. The powers that are attribute modifiers are below.

/// Powers that keep a status effect on the player: `(power, effect, seconds, amplifier)`. The effect is
/// given again every second with a duration well past the ten seconds where night vision starts to
/// flicker.
///
/// Approximate: Feline `cat_vision` (origins:night_vision, strength 0.4, off under water) becomes the
/// whole night vision effect with hidden particles, and it is not switched off under water.
pub const EFFECT_POWERS: &[(&str, &str, u32, u32)] = &[
    ("cat_vision", "minecraft:night_vision", 30, 0),
    // Approximate: Avian `slow_falling` (apoli:modify_falling, velocity 0.01, no fall damage) is the game's own
    // slow falling effect, which does the same. The original is switched off by sneaking (and on by sneaking while
    // gliding); the effect cannot be, because the port cannot read whether a player sneaks. Short, so it ends
    // within seconds of changing origin.
    ("slow_falling", "minecraft:slow_falling", 5, 0),
];

/// Powers that remove effects as they appear: `(power, effects)`. Blazeborn `hotblooded`
/// (origins:effect_immunity).
pub const IMMUNITY_POWERS: &[(&str, &[&str])] = &[("hotblooded", &["minecraft:poison", "minecraft:hunger"])];

/// Powers that are particles around the player (`origins:particle`, one every 4 ticks, so five a second):
/// `(power, particle)`. Enderian `ender_particles` and Blazeborn `flame_particles`.
pub const PARTICLE_POWERS: &[(&str, &str)] = &[
    ("ender_particles", "minecraft:portal"),
    ("flame_particles", "minecraft:flame"),
];

/// The commands that show a player's particle powers for one second: five particles around the body, from where
/// the player is (`execute as <name> at @s`). Nothing for no origin, or a name that is not plain.
pub fn particle_commands(origin: Option<&str>, name: &str) -> Vec<String> {
    let Some(origin) = origin else {
        return Vec::new();
    };
    if !is_plain_name(name) {
        return Vec::new();
    }
    PARTICLE_POWERS
        .iter()
        .filter(|(power, _)| has_power(origin, power))
        .map(|(_, particle)| format!("execute as {name} at @s run particle {particle} ~ ~1 ~ 0.3 0.5 0.3 0.05 5"))
        .collect()
}

/// Blazeborn and Enderian `water_vulnerability` (`origins:damage_over_time`: 2 damage every 20 ticks, 1 on Easy, while
/// in water or in rain, `origins:hurt_by_water` ignoring armor, softened by `origins:water_protection`).
///
/// Approximate, and only the water half: the feet are in water (`execute ... if block ~ ~ ~ minecraft:water`), 2
/// damage every second as `minecraft:magic` (which ignores armor too). **Rain is not done**: nothing here can say a
/// player is under open sky, so it would burn them indoors. Easy's 1 damage and the Water Protection enchantment
/// (which `origins` adds) are not applied.
pub fn water_damage_command(origin: Option<&str>, name: &str) -> Option<String> {
    let origin = origin?;
    (is_plain_name(name) && has_power(origin, "water_vulnerability"))
        .then(|| format!("execute as {name} at @s if block ~ ~ ~ minecraft:water run damage {name} 2 minecraft:magic"))
}

/// Avian `lay_eggs` (`origins:action_on_wake_up`: give an egg, play the chicken sound): the commands that do it
/// for one player who woke up.
pub fn egg_commands(name: &str) -> Vec<String> {
    if !is_plain_name(name) {
        return Vec::new();
    }
    vec![
        format!("give {name} minecraft:egg 1"),
        format!("playsound minecraft:entity.chicken.egg player {name}"),
    ]
}

/// Shulk `more_exhaustion` (`origins:modify_exhaustion`, `multiply_base` 0.6: 1.6 times the exhaustion). Horizon lets
/// a mod change the food level a turn ended with (`food_level_changed`) but not the exhaustion behind it, so a drop in
/// food is made 60% bigger on average: `carried` is the part of a point not yet taken (in tenths), and a whole point
/// is taken once it adds up. Returns the extra points to take off the new level and the tenths still carried.
/// Whole tenths, so the totals are exact. Eating, or no drop, changes nothing.
pub fn exhaustion_extra(origin: &str, from: i32, to: i32, carried_tenths: i32) -> (i32, i32) {
    if !has_power(origin, "more_exhaustion") || to >= from {
        return (0, carried_tenths);
    }
    let total = carried_tenths + 6 * (from - to);
    // What the level cannot give (it is already low) is dropped, not saved up: only the part of a point carries.
    let extra = (total / 10).min(to.max(0));
    (extra, total % 10)
}

/// Feline `sprint_jump` (`apoli:modify_jump`, +0.5 `multiply_base` while sprinting): the velocity a guest's sprinting
/// jump should have, from the one the server last had for them. The vertical part is a jump's 0.42 and half again; the
/// sideways parts stay. `None` when it changes nothing. Approximate: the server cannot see the jump's own velocity (the
/// client moves itself), so the jump boost status effect is not counted.
pub fn sprint_jump_velocity(origin: &str, sprinting: bool, current: [f64; 3]) -> Option<[f64; 3]> {
    (sprinting && has_power(origin, "sprint_jump")).then(|| [current[0], 0.42 * 1.5, current[2]])
}

/// Elytrian `launch_into_air` (`origins:launch`, speed 2, cooldown 600 ticks): the kick up, in blocks a tick, and
/// how long before it can be used again.
pub const LAUNCH_SPEED: f32 = 2.0;
pub const LAUNCH_COOLDOWN_MS: u64 = 30_000;

/// Enderian `throw_ender_pearl` (`origins:fire_projectile` of `origins:enderian_pearl`: speed 1.5, divergence 1, a
/// cooldown of 30 ticks): how fast the pearl is thrown, how much it spreads, and how long before the next. The
/// original's pearl is its own entity that does not hurt the thrower; this throws the ordinary pearl, which does.
pub const PEARL_SPEED: f32 = 1.5;
pub const PEARL_DIVERGENCE: f32 = 1.0;
pub const PEARL_COOLDOWN_MS: u64 = 30 * 50;

/// Feline `sprint_jump` for a player whose jump is simulated in the window (the owner of a single player world, or
/// the host of a hosted one): the factor the jump's vertical velocity is multiplied by (`apoli:modify_jump`,
/// `multiply_base` 0.5 while sprinting). Being the real velocity, it keeps the jump boost effect, which the guest
/// path (`sprint_jump_velocity`) cannot see. `None` when it changes nothing.
pub fn sprint_jump_factor(origin: &str, sprinting: bool) -> Option<f64> {
    (sprinting && has_power(origin, "sprint_jump")).then_some(1.5)
}

/// A profile name that is safe to put in a command: 1 to 16 letters, digits and underscores.
pub fn is_plain_name(name: &str) -> bool {
    // `@s`: the owner of the world, whose commands run as themselves.
    name == "@s"
        || (!name.is_empty() && name.len() <= 16 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}

/// Elytrian `claustrophobia` (`stacking_status_effect`): the effects that come on while a block is right over the head.
pub const CLAUSTROPHOBIA_EFFECTS: &[&str] = &["minecraft:weakness", "minecraft:slowness"];

/// The commands (without the slash) that put a player's effect powers in force for one second.
/// Nothing for a player with no origin, or a name that is not plain.
pub fn effect_commands(origin: Option<&str>, name: &str) -> Vec<String> {
    let Some(origin) = origin else {
        return Vec::new();
    };
    if !is_plain_name(name) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (power, effect, seconds, amplifier) in EFFECT_POWERS {
        if has_power(origin, power) {
            out.push(format!("effect give {name} {effect} {seconds} {amplifier} true"));
        }
    }
    for (power, effects) in IMMUNITY_POWERS {
        if has_power(origin, power) {
            for effect in *effects {
                out.push(format!("effect clear {name} {effect}"));
            }
        }
    }
    // Elytrian `claustrophobia`: weakness and slowness while a block is two above the feet, right over the head (the
    // jar's `block_collision` at offset y 1). Origins ramps it up and down over a few seconds; here it is two seconds
    // on, each pass, for as long as the block is there. `#minecraft:replaceable` stands for "not solid" (air, grass...).
    if has_power(origin, "claustrophobia") {
        for effect in CLAUSTROPHOBIA_EFFECTS {
            out.push(format!(
                "execute as {name} at @s unless block ~ ~2 ~ #minecraft:replaceable run effect give @s {effect} 2 0 true"
            ));
        }
    }
    out
}

// ---- Powers that are attribute modifiers ----------------------------------------------------
//
// Done with the game's `/attribute <player> <attribute> modifier add|remove`, from the server's tick
// once a second. Horizon's `/attribute` only reached the host's own player and mobs until
// `horizon-patches/0001-attribute-command-reaches-guests.patch`: without it the commands fail for the
// players of a hosted world or server, and these powers do nothing there.

/// A modifier a power puts on a player. `attribute` is the 26.3 id (the jar's data names the old
/// `generic.*` ones), `operation` the command's word for the jar's `addition` / `multiply_base`.
pub struct AttributeMod {
    pub power: &'static str,
    pub attribute: &'static str,
    /// The modifier's id: ours, so removing it leaves everyone else's alone.
    pub id: &'static str,
    pub value: f64,
    pub operation: &'static str,
}

/// Every modifier any power here puts on a player.
pub const ATTRIBUTE_MODS: &[AttributeMod] = &[
    AttributeMod { power: "fragile", attribute: "minecraft:max_health", id: "origins_legacy:fragile", value: -6.0, operation: "add_value" },
    AttributeMod { power: "nine_lives", attribute: "minecraft:max_health", id: "origins_legacy:nine_lives", value: -2.0, operation: "add_value" },
    AttributeMod { power: "natural_armor", attribute: "minecraft:armor", id: "origins_legacy:natural_armor", value: 8.0, operation: "add_value" },
    AttributeMod { power: "tailwind", attribute: "minecraft:movement_speed", id: "origins_legacy:tailwind", value: 0.2, operation: "add_multiplied_base" },
    AttributeMod { power: "swim_speed", attribute: "minecraft:water_movement_efficiency", id: "origins_legacy:swim_speed", value: 1.0, operation: "add_value" },
    AttributeMod { power: "extra_reach", attribute: "minecraft:block_interaction_range", id: "origins_legacy:extra_reach_block", value: 1.5, operation: "add_value" },
    AttributeMod { power: "extra_reach", attribute: "minecraft:entity_interaction_range", id: "origins_legacy:extra_reach_entity", value: 1.5, operation: "add_value" },
];

fn add_command(name: &str, m: &AttributeMod) -> String {
    format!("attribute {name} {} modifier add {} {} {}", m.attribute, m.id, m.value, m.operation)
}

fn remove_command(name: &str, m: &AttributeMod) -> String {
    format!("attribute {name} {} modifier remove {}", m.attribute, m.id)
}

/// The commands that bring a player's modifiers in line with their origin, and the ids that hold after.
/// `applied` is what this session put on them last time (`None` the first time it sees them: a modifier
/// added by a command is saved with the player, so earlier ones may be there, and every modifier of ours
/// is removed before the right ones are added). A command that finds nothing to do (a modifier already
/// there, one that is not) only fails, which is harmless.
pub fn attribute_commands(
    applied: Option<&std::collections::BTreeSet<String>>,
    origin: Option<&str>,
    name: &str,
) -> (Vec<String>, std::collections::BTreeSet<String>) {
    let wanted: Vec<&AttributeMod> = match origin {
        Some(origin) if is_plain_name(name) => ATTRIBUTE_MODS.iter().filter(|m| has_power(origin, m.power)).collect(),
        _ => Vec::new(),
    };
    let wanted_ids: std::collections::BTreeSet<String> = wanted.iter().map(|m| m.id.to_owned()).collect();
    if !is_plain_name(name) {
        return (Vec::new(), applied.cloned().unwrap_or_default());
    }
    let mut out = Vec::new();
    match applied {
        None => {
            out.extend(ATTRIBUTE_MODS.iter().map(|m| remove_command(name, m)));
            out.extend(wanted.iter().map(|m| add_command(name, m)));
        }
        Some(have) => {
            out.extend(
                ATTRIBUTE_MODS
                    .iter()
                    .filter(|m| have.contains(m.id) && !wanted_ids.contains(m.id))
                    .map(|m| remove_command(name, m)),
            );
            out.extend(wanted.iter().filter(|m| !have.contains(m.id)).map(|m| add_command(name, m)));
        }
    }
    (out, wanted_ids)
}

// ---- Choice, saved per player ----------------------------------------------------------

/// `name=` and `origin=` lines.
pub fn choice_to_text(name: &str, origin: &str) -> String {
    format!("name={name}\norigin={origin}\n")
}

/// The saved origin, if it is one of the mod's.
pub fn choice_from_text(src: &str) -> Option<String> {
    src.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == "origin")
        .map(|(_, v)| v.trim().to_owned())
        .filter(|v| find(v).is_some())
}

// ---- /origin ---------------------------------------------------------------------------

/// The usages the mod registers, with the operator level each needs.
pub const COMMAND_USAGES: &[(&str, u8)] = &[
    ("origin get", 0),
    ("origin list", 0),
    ("origin powers", 0),
    ("origin gui", 0),
    ("origin view", 0),
    ("origin phantomize", 0),
    ("origin set <origin:word>", 2),
    ("origin inventory", 0),
    ("origin inventory store", 0),
    ("origin inventory store <count:word>", 0),
    ("origin inventory take <slot:word>", 0),
    ("origin inventory take <slot:word> <count:word>", 0),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Get,
    List,
    Powers,
    /// Opens the selection menu (the game side answers it; `run_command` gives nothing).
    Gui,
    /// Opens the view-origin screen for the window's own player (the game side answers it).
    View,
    Set(String),
    /// Shulk's `shulker_inventory` (the game side answers it; `run_command` gives nothing).
    Inventory(Inv),
    /// Phantom's `phantomize` toggle (the game side answers it: it needs the player's state; `run_command` gives nothing).
    Phantomize,
}

/// What `/origin inventory` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inv {
    /// List the nine slots.
    Show,
    /// Store the held item: all of it, or this many.
    Store(Option<u32>),
    /// Take from a slot (0 to 8): all of it, or this many.
    Take(usize, Option<u32>),
}

pub fn command_level(command: &Command) -> u8 {
    match command {
        Command::Set(_) => 2,
        _ => 0,
    }
}

/// Reads a command line without its slash. `None`: not ours. `Some(Err(usage))`: ours, wrong arguments.
pub fn parse_command(line: &str) -> Option<Result<Command, String>> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if *words.first()? != "origin" {
        return None;
    }
    if words.get(1) == Some(&"inventory") {
        return Some(parse_inventory(&words[2..]));
    }
    let (sub, arg, extra) = (words.get(1).copied(), words.get(2).copied(), words.get(3).copied());
    let parsed = match (sub, arg, extra) {
        (Some("get"), None, None) => Some(Command::Get),
        (Some("list"), None, None) => Some(Command::List),
        (Some("powers"), None, None) => Some(Command::Powers),
        (Some("gui"), None, None) => Some(Command::Gui),
        (Some("view"), None, None) => Some(Command::View),
        (Some("phantomize"), None, None) => Some(Command::Phantomize),
        (Some("set"), Some(o), None) => Some(Command::Set(normalize(o))),
        _ => None,
    };
    Some(parsed.ok_or_else(|| "Usage: /origin <get|list|powers|gui|view|phantomize|set <origin>|inventory ...>".to_owned()))
}

const INVENTORY_USAGE: &str = "Usage: /origin inventory [store [count] | take <slot 1-9> [count]]";

/// The words after `/origin inventory`.
fn parse_inventory(rest: &[&str]) -> Result<Command, String> {
    let count = |s: &str| s.parse::<u32>().ok().filter(|n| *n > 0);
    let slot = |s: &str| s.parse::<usize>().ok().filter(|n| (1..=SHULKER_SLOTS).contains(n)).map(|n| n - 1);
    let bad = || INVENTORY_USAGE.to_owned();
    match rest {
        [] => Ok(Command::Inventory(Inv::Show)),
        ["store"] => Ok(Command::Inventory(Inv::Store(None))),
        ["store", n] => count(n).map(|n| Command::Inventory(Inv::Store(Some(n)))).ok_or_else(bad),
        ["take", s] => slot(s).map(|s| Command::Inventory(Inv::Take(s, None))).ok_or_else(bad),
        ["take", s, n] => match (slot(s), count(n)) {
            (Some(s), Some(n)) => Ok(Command::Inventory(Inv::Take(s, Some(n)))),
            _ => Err(bad()),
        },
        _ => Err(bad()),
    }
}

const TAG: &str = "\u{a7}6[Origins] \u{a7}f";

/// Runs a command for a player whose origin is `current`. Returns the lines to answer with and the
/// origin to save, if the command chose one.
pub fn run_command(current: Option<&str>, command: &Command) -> (Vec<String>, Option<String>) {
    match command {
        Command::Get => match current.and_then(find) {
            Some(o) => (
                vec![format!("{TAG}Your origin is {} (impact: {})", display(o.0), impact_name(o.1))],
                None,
            ),
            None => (vec![format!("{TAG}You have no origin. /origin list shows them.")], None),
        },
        Command::List => {
            let rows = ORIGINS
                .iter()
                .map(|o| format!("{} ({})", display(o.0), impact_name(o.1)))
                .collect::<Vec<_>>()
                .join(", ");
            (vec![format!("{TAG}{rows}")], None)
        }
        Command::Powers => match current.and_then(find) {
            Some(o) if o.2.is_empty() => (vec![format!("{TAG}{} has no powers.", display(o.0))], None),
            Some(o) => {
                let rows = o
                    .2
                    .iter()
                    .map(|p| {
                        if IMPLEMENTED_POWERS.contains(p) {
                            (*p).to_owned()
                        } else {
                            format!("{p} (not yet)")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                (vec![format!("{TAG}{}: {rows}", display(o.0))], None)
            }
            None => (vec![format!("{TAG}You have no origin.")], None),
        },
        Command::Gui | Command::View | Command::Inventory(_) | Command::Phantomize => (Vec::new(), None),
        Command::Set(origin) => match find(origin) {
            Some(o) => (vec![format!("{TAG}Your origin is now {}", display(o.0))], Some(o.0.to_owned())),
            None => (vec![format!("{TAG}Unknown origin {origin}. /origin list shows them.")], None),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ten_origins_are_there_and_unique() {
        assert_eq!(ORIGINS.len(), 10);
        for (i, a) in ORIGINS.iter().enumerate() {
            assert!(a.0.starts_with("origins:"));
            assert!(ORIGINS.iter().skip(i + 1).all(|b| b.0 != a.0));
        }
    }

    #[test]
    fn implemented_powers_belong_to_an_origin() {
        for p in IMPLEMENTED_POWERS {
            assert!(ORIGINS.iter().any(|o| o.2.contains(p)), "{p}");
        }
    }

    #[test]
    fn normalizing_and_finding() {
        assert_eq!(normalize("Merling"), "origins:merling");
        assert_eq!(normalize("origins:feline"), "origins:feline");
        assert!(find("origins:merling").is_some());
        assert!(find("origins:nope").is_none());
        assert_eq!(display("origins:blazeborn"), "Blazeborn");
    }

    #[test]
    fn feline_ignores_falls_and_blazeborn_fire() {
        assert!(invulnerable_to("origins:feline", "minecraft:fall"));
        assert!(!invulnerable_to("origins:feline", "minecraft:lava"));
        assert!(invulnerable_to("origins:blazeborn", "minecraft:lava"));
        assert!(invulnerable_to("origins:blazeborn", "minecraft:in_fire"));
        assert!(invulnerable_to("origins:blazeborn", "minecraft:on_fire"));
        assert!(!invulnerable_to("origins:blazeborn", "minecraft:fall"));
        assert!(!invulnerable_to("origins:human", "minecraft:fall"));
        assert!(!invulnerable_to("origins:merling", "minecraft:lava"));
    }

    #[test]
    fn merling_breathes_the_other_way_round() {
        assert!(can_breathe("origins:merling", false)); // under water
        assert!(!can_breathe("origins:merling", true)); // on land
        assert!(can_breathe("origins:human", true));
        assert!(!can_breathe("origins:human", false));
    }

    #[test]
    fn choice_round_trips_and_rejects_unknown_origins() {
        let text = choice_to_text("Alex", "origins:avian");
        assert_eq!(choice_from_text(&text), Some("origins:avian".to_owned()));
        assert_eq!(choice_from_text("origin=origins:nope\n"), None);
        assert_eq!(choice_from_text("name=Alex\n"), None);
    }

    #[test]
    fn parses_commands() {
        assert_eq!(parse_command("say hi"), None);
        assert_eq!(parse_command("origin get"), Some(Ok(Command::Get)));
        assert_eq!(parse_command("origin list"), Some(Ok(Command::List)));
        assert_eq!(parse_command("origin powers"), Some(Ok(Command::Powers)));
        assert_eq!(
            parse_command("origin set Merling"),
            Some(Ok(Command::Set("origins:merling".to_owned())))
        );
        assert!(matches!(parse_command("origin set"), Some(Err(_))));
        assert!(matches!(parse_command("origin"), Some(Err(_))));
        assert!(matches!(parse_command("origin get x"), Some(Err(_))));
        assert_eq!(command_level(&Command::Get), 0);
        assert_eq!(command_level(&Command::Set("origins:avian".to_owned())), 2);
    }

    #[test]
    fn setting_an_origin_returns_it_to_save() {
        let (lines, save) = run_command(None, &Command::Set("origins:merling".to_owned()));
        assert_eq!(save.as_deref(), Some("origins:merling"));
        assert!(lines[0].contains("Merling"));
        let (lines, save) = run_command(None, &Command::Set("origins:nope".to_owned()));
        assert!(save.is_none() && lines[0].contains("Unknown"));
    }

    #[test]
    fn powers_marks_what_is_not_done() {
        let (lines, _) = run_command(Some("origins:merling"), &Command::Powers);
        assert!(lines[0].contains("water_breathing"));
        // Every Merling power is done now.
        assert!(!lines[0].contains("(not yet)"));
        let (lines, _) = run_command(Some("origins:phantom"), &Command::Powers);
        assert!(lines[0].contains("phantomize") && lines[0].contains("phasing"));
        assert!(!lines[0].contains("(not yet)"));
        let (lines, _) = run_command(Some("origins:human"), &Command::Powers);
        assert!(lines[0].contains("no powers"));
        let (lines, _) = run_command(None, &Command::Get);
        assert!(lines[0].contains("no origin"));
    }
}

/// Who has which origin, shared by every hook. The game side fills it from the players' files (by uuid)
/// and from the player tick (by entity id, which is all that breathing and damage hooks are given).
// ---- Shulker inventory ---------------------------------------------------------------------------------------------
//
// `origins:inventory` (title `container.shulker_inventory_power`, no `container_type`, so Apoli's default `DROPPER`: nine
// slots; `drop_on_death` false: it is kept when the Shulk dies; opened with the primary ability key). Horizon's menus a mod
// opens move nothing by themselves and only open for the guests of a hosted world, so this one is a command,
// `/origin inventory`, which works for the owner and for guests alike.
//
// **Only plain stacks are stored** (not damaged, enchanted or named): the game's helpers can take and give those
// without losing anything, and a stack with components could not be saved and given back whole.

/// Apoli's `DROPPER` container: three by three.
pub const SHULKER_SLOTS: usize = 9;
/// The screen is a chest menu of one row: nine slots.
pub const SHULKER_MENU_ROWS: u8 = 1;

/// What the nine slots hold: the item id and how many, or nothing. Always `SHULKER_SLOTS` long.
pub type Slots = Vec<Option<(String, u32)>>;

pub fn shulker_empty() -> Slots {
    vec![None; SHULKER_SLOTS]
}

/// What a closed shulker screen leaves. `entries` are its slots (item id, count, whether the stack is plain: nothing
/// but its item and count). A plain stack with an id the file can hold is stored, in the slot it was in; any other
/// stack is `refused`: it stays in the screen, which gives it back to the player.
pub fn shulker_after_menu(entries: &[Option<(String, u32, bool)>]) -> (Slots, Vec<usize>) {
    let mut slots = shulker_empty();
    let mut refused = Vec::new();
    for (i, entry) in entries.iter().enumerate().take(SHULKER_SLOTS) {
        let Some((item, count, plain)) = entry else { continue };
        if *count > 0 && *plain && valid_item_id(item) {
            slots[i] = Some((item.clone(), *count));
        } else {
            refused.push(i);
        }
    }
    (slots, refused)
}

/// An item id the file may hold: lowercase letters, digits and `_ . : / -`, so a line cannot carry anything else.
fn valid_item_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 100
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b':' | b'/' | b'-'))
}

/// The nine lines of a saved inventory (`minecraft:stone 12`, or `-` for an empty slot). A missing, short or damaged file
/// gives empty slots, line by line.
pub fn shulker_decode(text: &str) -> Slots {
    let mut slots = shulker_empty();
    for (slot, line) in slots.iter_mut().zip(text.lines()) {
        let mut parts = line.split_whitespace();
        if let (Some(item), Some(count), None) = (parts.next(), parts.next(), parts.next()) {
            if let Ok(count) = count.parse::<u32>() {
                if count > 0 && valid_item_id(item) {
                    *slot = Some((item.to_owned(), count));
                }
            }
        }
    }
    slots
}

pub fn shulker_encode(slots: &Slots) -> String {
    let mut out = String::new();
    for slot in slots.iter().chain(std::iter::repeat(&None)).take(SHULKER_SLOTS) {
        match slot {
            Some((item, count)) => out.push_str(&format!("{item} {count}\n")),
            None => out.push_str("-\n"),
        }
    }
    out
}

/// Stores up to `count` of `item`, a stack of at most `max_stack` to a slot: onto the slots that already hold it first,
/// then into empty ones. How many went in (0 when there is no room, the id is not valid, or `count` is 0).
pub fn shulker_store(slots: &mut Slots, item: &str, count: u32, max_stack: u32) -> u32 {
    if count == 0 || !valid_item_id(item) {
        return 0;
    }
    slots.resize(SHULKER_SLOTS, None);
    let max = max_stack.max(1);
    let mut left = count;
    for slot in slots.iter_mut() {
        if let Some((held, n)) = slot {
            if held == item && *n < max {
                let add = left.min(max - *n);
                *n += add;
                left -= add;
            }
        }
        if left == 0 {
            return count;
        }
    }
    for slot in slots.iter_mut() {
        if slot.is_none() {
            let add = left.min(max);
            *slot = Some((item.to_owned(), add));
            left -= add;
        }
        if left == 0 {
            break;
        }
    }
    count - left
}

/// What a slot holds.
pub fn shulker_peek(slots: &Slots, slot: usize) -> Option<(String, u32)> {
    slots.get(slot).cloned().flatten()
}

/// Removes up to `n` from a slot, emptying it when it runs out. How many were removed.
pub fn shulker_remove(slots: &mut Slots, slot: usize, n: u32) -> u32 {
    let Some(cell) = slots.get_mut(slot) else {
        return 0;
    };
    let Some((_, held)) = cell else {
        return 0;
    };
    let removed = n.min(*held);
    *held -= removed;
    if *held == 0 {
        *cell = None;
    }
    removed
}

/// The lines that show the nine slots.
pub fn shulker_lines(slots: &Slots) -> Vec<String> {
    let mut out = vec![format!("{TAG}Shulker inventory:")];
    for (i, slot) in slots.iter().chain(std::iter::repeat(&None)).take(SHULKER_SLOTS).enumerate() {
        out.push(match slot {
            Some((item, n)) => format!("  {}: {} x {}", i + 1, n, display_item(item)),
            None => format!("  {}: (empty)", i + 1),
        });
    }
    out
}

/// `minecraft:iron_ingot` as `iron ingot`.
fn display_item(id: &str) -> String {
    id.split(':').next_back().unwrap_or(id).replace('_', " ")
}

// ---- The original GUI: data and state shared by the client screen and the game --------------------
//
// The ten origins and their visible powers as the jar's choose-origin and view-origin screens show them:
// the layer's impact/order sort, the synthetic Random entry, and the English en_us strings. Hidden powers
// are absent here, as `OriginDisplayScreen` skips `isHidden()`.

/// Which of the mod's two screens is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiScreen {
    #[default]
    Choose,
    View,
}

/// An inline badge beside a power name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiBadge {
    None,
    Active,
    Toggle,
    Recipe,
}

/// A visible power line: the exact English name and description, plus its badge.
#[derive(Clone, Copy, Debug)]
pub struct GuiPower {
    pub name: &'static str,
    pub description: &'static str,
    pub badge: GuiBadge,
}

/// One entry of the selection screen, in the order the original draws it.
#[derive(Clone, Copy, Debug)]
pub struct GuiOrigin {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub impact: u8,
    pub powers: &'static [GuiPower],
    pub random: bool,
}

const fn power(name: &'static str, description: &'static str, badge: GuiBadge) -> GuiPower {
    GuiPower { name, description, badge }
}

/// The original selection order: impact ascending, then the origin's JSON `order`, then Random.
pub const GUI_ORIGINS: &[GuiOrigin] = &[
    GuiOrigin {
        id: "origins:human",
        name: "Human",
        description: "A regular human. Your ordinary Minecraft experience awaits.",
        icon: "minecraft:player_head",
        impact: 0,
        powers: &[],
        random: false,
    },
    GuiOrigin {
        id: "origins:avian",
        name: "Avian",
        description: "The Avian race has lost their ability to fly a long time ago. Now these peaceful creatures can be seen gliding from one place to another.",
        icon: "minecraft:feather",
        impact: 1,
        powers: &[
            power("Featherweight", "You fall as gently to the ground as a feather would, unless you sneak.", GuiBadge::None),
            power("Fresh Air", "When sleeping, your bed needs to be at an altitude of at least 86 blocks, so you can breathe fresh air.", GuiBadge::None),
            power("Like Air", "Modifiers to your walking speed also apply while you're airborne.", GuiBadge::None),
            power("Tailwind", "You are a little bit quicker on foot than others.", GuiBadge::None),
            power("Oviparous", "Whenever you wake up in the morning, you will lay an egg.", GuiBadge::None),
            power("Vegetarian", "You can't digest any meat.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:arachnid",
        name: "Arachnid",
        description: "Their climbing abilities and the ability to trap their foes in spiderweb make the Arachnid perfect hunters.",
        icon: "minecraft:cobweb",
        impact: 1,
        powers: &[
            power("Climbing", "You are able to climb up any kind of wall, not just ladders.", GuiBadge::Toggle),
            power("Master of Webs", "You navigate cobweb perfectly, and are able to climb in them. When you hit an enemy in melee, they get stuck in cobweb for a while. Non-arthropods stuck in cobweb will be sensed by you. You are able to craft cobweb from string.", GuiBadge::Recipe),
            power("Carnivore", "Your diet is restricted to meat, you can't eat vegetables.", GuiBadge::None),
            power("Fragile", "You have 3 less hearts of health than humans.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:elytrian",
        name: "Elytrian",
        description: "Often flying around in the winds, Elytrians are uncomfortable when they don't have enough space above their head.",
        icon: "minecraft:elytra",
        impact: 1,
        powers: &[
            power("Winged", "You have Elytra wings without needing to equip any.", GuiBadge::None),
            power("Gift of the Winds", "Every 30 seconds, you are able to launch about 20 blocks up into the air.", GuiBadge::Active),
            power("Aerial Combatant", "You deal substantially more damage while in Elytra flight.", GuiBadge::None),
            power("Need for Mobility", "You can not wear any heavy armor (armor with protection values higher than chainmail).", GuiBadge::None),
            power("Claustrophobia", "Being somewhere with a low ceiling for too long will weaken you and make you slower.", GuiBadge::None),
            power("Brittle Bones", "You take more damage from falling and flying into blocks.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:shulk",
        name: "Shulk",
        description: "Related to Shulkers, the bodies of the Shulk are outfitted with a protective shell-like skin.",
        icon: "minecraft:shulker_shell",
        impact: 1,
        powers: &[
            power("Hoarder", "You have access to an additional 9 slots of inventory, which keep the items on death.", GuiBadge::Active),
            power("Sturdy Skin", "Even without wearing armor, your skin provides natural protection.", GuiBadge::None),
            power("Strong Arms", "You are strong enough to break natural stones without using a pickaxe.", GuiBadge::None),
            power("Unwieldy", "The way your hands are formed provide no way of holding a shield upright.", GuiBadge::None),
            power("Large Appetite", "You exhaust much quicker than others, thus requiring you to eat more.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:feline",
        name: "Feline",
        description: "With their cat-like appearance, the Feline scare creepers away. With the dexterity of cats, they always land safely on their feet.",
        icon: "minecraft:orange_wool",
        impact: 2,
        powers: &[
            power("Acrobatics", "You never take fall damage, no matter from which height you fall.", GuiBadge::None),
            power("Strong Ankles", "You are able to jump higher by jumping while sprinting.", GuiBadge::None),
            power("Velvet Paws", "Your footsteps don't cause any vibrations which could otherwise be picked up by nearby lifeforms.", GuiBadge::None),
            power("Nine Lives", "You have 1 less heart of health than humans.", GuiBadge::None),
            power("Weak Arms", "When not under the effect of a strength potion, you can only mine natural stone if there are at most 2 other natural stone blocks adjacent to it.", GuiBadge::None),
            power("Catlike Appearance", "Creepers are scared of you and will only explode if you attack them first.", GuiBadge::None),
            power("Nocturnal", "You can slightly see in the dark when not in water.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:enderian",
        name: "Enderian",
        description: "Born as children of the Ender Dragon, Enderians are capable of teleporting but are vulnerable to water.",
        icon: "minecraft:ender_pearl",
        impact: 2,
        powers: &[
            power("Teleportation", "Whenever you want, you may throw an ender pearl which deals no damage, allowing you to teleport.", GuiBadge::Active),
            power("Hydrophobia", "You receive damage over time while in contact with water.", GuiBadge::None),
            power("Scared of Gourds", "You are afraid of pumpkins. For a good reason.", GuiBadge::None),
            power("Slender Body", "You can reach blocks and entities further away.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:merling",
        name: "Merling",
        description: "These natural inhabitants of the ocean are not used to being out of the water for too long.",
        icon: "minecraft:cod",
        impact: 3,
        powers: &[
            power("Gills", "You can breathe underwater, but not on land.", GuiBadge::None),
            power("Wet Eyes", "Your vision underwater is perfect.", GuiBadge::Toggle),
            power("Aqua Affinity", "You may break blocks underwater as others do on land.", GuiBadge::None),
            power("Fins", "Your underwater speed is increased.", GuiBadge::None),
            power("Like Water", "When underwater, you do not sink to the ground unless you want to.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:blazeborn",
        name: "Blazeborn",
        description: "Late descendants of the Blaze, the Blazeborn are naturally immune to the perils of the Nether.",
        icon: "minecraft:blaze_powder",
        impact: 3,
        powers: &[
            power("Fire Immunity", "You are immune to all types of fire damage.", GuiBadge::None),
            power("Nether Inhabitant", "Your natural spawn will be in the Nether.", GuiBadge::None),
            power("Burning Wrath", "When on fire, you deal additional damage with your attacks.", GuiBadge::None),
            power("Hotblooded", "Due to your hot body, venoms burn up, making you immune to poison and hunger status effects.", GuiBadge::None),
            power("Hydrophobia", "You receive damage over time while in contact with water.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:phantom",
        name: "Phantom",
        description: "As half-human and half-phantom beings, these creatures can switch between a Phantom and a normal form.",
        icon: "minecraft:phantom_membrane",
        impact: 3,
        powers: &[
            power("Phantom Form", "You can switch between human and phantom form at will, but only while you are saturated enough to sprint.", GuiBadge::Toggle),
            power("Translucent", "Your skin is translucent.", GuiBadge::None),
            power("Phasing", "While phantomized, you can walk through solid material, except Obsidian.", GuiBadge::None),
            power("Invisibility", "While phantomized, you are invisible.", GuiBadge::None),
            power("Photoallergic", "You begin to burn in daylight if you are not invisible.", GuiBadge::None),
            power("Fast Metabolism", "Being phantomized causes you to become hungry.", GuiBadge::None),
            power("Fragile", "You have 3 less hearts of health than humans.", GuiBadge::None),
        ],
        random: false,
    },
    GuiOrigin {
        id: "origins:random",
        name: "Random",
        description: "You'll be assigned one of the following:\nAvian\nArachnid\nElytrian\nShulk\nFeline\nEnderian\nMerling\nBlazeborn\nPhantom",
        icon: "origins:orb_of_origin",
        impact: 0,
        powers: &[],
        random: true,
    },
];

/// The origins Random can pick: all ten except Human (the layer's `exclude_random`).
pub const GUI_RANDOM_IDS: &[&str] = &[
    "origins:avian", "origins:arachnid", "origins:elytrian", "origins:shulk", "origins:feline",
    "origins:enderian", "origins:merling", "origins:blazeborn", "origins:phantom",
];

/// A Random pick, spread over the nine candidates by the clock.
pub fn gui_random_origin() -> &'static str {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    GUI_RANDOM_IDS[(nanos % GUI_RANDOM_IDS.len() as u128) as usize]
}

/// The name of an impact, as the jar's `origins.gui.impact.*`.
pub fn gui_impact_name(impact: u8) -> &'static str {
    impact_name(impact)
}

/// The badge sprite key and tooltip of a badge, as the jar draws them.
pub fn gui_badge(badge: GuiBadge) -> (&'static str, &'static str) {
    match badge {
        GuiBadge::None => ("", ""),
        GuiBadge::Active => ("origins:gui/badge/active", "Active ability, use with Active Power (Primary)."),
        GuiBadge::Toggle => ("origins:gui/badge/toggle", "Toggle with Active Power (Primary)."),
        GuiBadge::Recipe => ("origins:gui/badge/recipe", "Crafting recipe (shapeless):"),
    }
}

pub mod state {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
    use std::sync::{LazyLock, Mutex};

    static CALLS: AtomicU32 = AtomicU32::new(0);

    /// `/origin inventory ...` typed by the owner of a single player world. It is typed in the window, whose game does not
    /// hold the owner's items: the server's tick does the work and answers through `OWNER_OUT`.
    static OWNER_INVENTORY: Mutex<Vec<super::Inv>> = Mutex::new(Vec::new());
    static OWNER_OUT: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Enderian pearls the window pressed but cannot put in the server's level: (start, velocity).
    static OWNER_PEARLS: Mutex<Vec<([f64; 3], [f64; 3])>> = Mutex::new(Vec::new());
    /// Damage causes the integrated server owes the window's event log: a guest's pearl hurt sends no damage
    /// packet, so the window has to name the cause itself.
    static DAMAGE_CAUSES: Mutex<Vec<String>> = Mutex::new(Vec::new());

    pub fn queue_owner_inventory(action: super::Inv) {
        if let Ok(mut queue) = OWNER_INVENTORY.lock() {
            if queue.len() < 16 {
                queue.push(action);
            }
        }
    }

    pub fn take_owner_inventory() -> Vec<super::Inv> {
        OWNER_INVENTORY.lock().map(|mut queue| std::mem::take(&mut *queue)).unwrap_or_default()
    }

    pub fn push_owner_message(line: String) {
        if let Ok(mut out) = OWNER_OUT.lock() {
            if out.len() < 64 {
                out.push(line);
            }
        }
    }

    pub fn take_owner_messages() -> Vec<String> {
        OWNER_OUT.lock().map(|mut out| std::mem::take(&mut *out)).unwrap_or_default()
    }

    /// The window's predicted pearl, for the server to spawn in its own level.
    pub fn queue_owner_pearl(start: [f64; 3], velocity: [f64; 3]) {
        if let Ok(mut queue) = OWNER_PEARLS.lock() {
            if queue.len() < 8 {
                queue.push((start, velocity));
            }
        }
    }

    pub fn take_owner_pearls() -> Vec<([f64; 3], [f64; 3])> {
        OWNER_PEARLS.lock().map(|mut queue| std::mem::take(&mut *queue)).unwrap_or_default()
    }

    /// Queues a damage cause for the window's `hurt` event.
    pub fn queue_damage_cause(cause: String) {
        if let Ok(mut queue) = DAMAGE_CAUSES.lock() {
            if queue.len() < 16 {
                queue.push(cause);
            }
        }
    }

    pub fn take_damage_causes() -> Vec<String> {
        DAMAGE_CAUSES.lock().map(|mut queue| std::mem::take(&mut *queue)).unwrap_or_default()
    }

    // The two screens are drawn by the window's screen hooks, but opened and closed from ticks and commands (those
    // are the only places with `&mut Game`). Input hooks are read-only, so clicks and the wheel only write this state:
    // the next tick applies a choice, opens a requested screen or closes one. The server has its own copy of a choice
    // so the owner's saved record on the integrated server follows what the window picked.
    #[derive(Default)]
    struct GuiState {
        screen: super::GuiScreen,
        index: usize,
        scroll: i32,
        max_scroll: i32,
        dragging: bool,
        drag_start_y: f32,
        drag_start_scroll: i32,
        open: Option<super::GuiScreen>,
        close: bool,
        choice: Option<String>,
        server_choice: Option<String>,
    }

    static GUI: LazyLock<Mutex<GuiState>> = LazyLock::new(|| Mutex::new(GuiState::default()));

    fn gui() -> std::sync::MutexGuard<'static, GuiState> {
        GUI.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn clamp_gui_scroll(state: &mut GuiState) {
        state.scroll = state.scroll.clamp(0, state.max_scroll.max(0));
    }

    /// Which screen should be drawn, if either (the game itself knows whether the mod's screen is open).
    pub fn gui_screen() -> super::GuiScreen {
        gui().screen
    }

    pub fn set_gui_screen(screen: super::GuiScreen) {
        gui().screen = screen;
    }

    /// The origin page shown in the selection screen.
    pub fn gui_index() -> usize {
        gui().index
    }

    pub fn set_gui_index(index: usize) {
        let mut state = gui();
        state.index = index.min(super::GUI_ORIGINS.len().saturating_sub(1));
        state.scroll = 0;
    }

    /// Move the selection page, wrapping at both ends.
    pub fn step_gui_index(delta: i32) {
        let mut state = gui();
        let len = super::GUI_ORIGINS.len().max(1) as i32;
        state.index = ((state.index as i32 + delta).rem_euclid(len)) as usize;
        state.scroll = 0;
    }

    pub fn gui_scroll() -> i32 {
        gui().scroll
    }

    pub fn gui_max_scroll() -> i32 {
        gui().max_scroll
    }

    /// The content's height sets the scrollbar's reach; called again each frame as text wrapping settles.
    pub fn set_gui_max_scroll(max: i32) {
        let mut state = gui();
        state.max_scroll = max.max(0);
        clamp_gui_scroll(&mut state);
    }

    pub fn scroll_gui(delta: i32) {
        let mut state = gui();
        state.scroll = state.scroll.saturating_add(delta);
        clamp_gui_scroll(&mut state);
    }

    /// A press on the scrollbar's thumb starts a drag from its current place.
    pub fn start_gui_drag(y: f32) {
        let mut state = gui();
        state.dragging = true;
        state.drag_start_y = y;
        state.drag_start_scroll = state.scroll;
    }

    pub fn gui_dragging() -> bool {
        gui().dragging
    }

    /// A held thumb moves in the 105 pixels of track between its top and bottom positions.
    pub fn drag_gui_to(y: f32) {
        let mut state = gui();
        if !state.dragging {
            return;
        }
        let moved = (y - state.drag_start_y) / 105.0;
        state.scroll = state.drag_start_scroll.saturating_add((moved * state.max_scroll.max(0) as f32) as i32);
        clamp_gui_scroll(&mut state);
    }

    pub fn end_gui_drag() {
        gui().dragging = false;
    }

    /// The window asks for a screen to be opened on its next tick (server ticks and commands do this too).
    pub fn queue_gui_open(screen: super::GuiScreen) {
        gui().open = Some(screen);
    }

    pub fn take_gui_open() -> Option<super::GuiScreen> {
        gui().open.take()
    }

    pub fn queue_gui_close() {
        gui().close = true;
    }

    pub fn take_gui_close() -> bool {
        let mut state = gui();
        let close = state.close;
        state.close = false;
        close
    }

    /// The Select button: the window applies it and the integrated server mirrors it onto the real player.
    pub fn queue_gui_choice(origin: String) {
        let mut state = gui();
        state.choice = Some(origin.clone());
        state.server_choice = Some(origin);
        state.close = true;
    }

    pub fn take_gui_choice() -> Option<String> {
        gui().choice.take()
    }

    pub fn take_gui_server_choice() -> Option<String> {
        gui().server_choice.take()
    }

    /// True on one call in every `every` (the first, then each `every`th after it): what spaces a once-a-second
    /// job out of a once-a-tick hook.
    pub fn due(every: u32) -> bool {
        CALLS.fetch_add(1, Ordering::Relaxed) % every.max(1) == 0
    }

    #[derive(Default)]
    struct Chosen {
        by_uuid: HashMap<u128, Option<String>>,
        by_entity: HashMap<i32, String>,
        applied: HashMap<u128, std::collections::BTreeSet<String>>,
        /// The dimension each player was last seen in. A change means the game moved them, and the new body
        /// starts from the base attributes: what our powers put on the old one is gone.
        dims: HashMap<u128, String>,
        /// Players who drank a potion since the server's tick last looked (the hook cannot run a command).
        potions: Vec<u128>,
        /// Players who woke up since the server's tick last looked (an Avian lays an egg).
        woke: Vec<u128>,
        /// The tenths of a food point a Shulk has not yet lost to `more_exhaustion`.
        carried: HashMap<u128, i32>,
        /// Players whose client last said it was sprinting (`player_sprint`).
        sprinting: std::collections::HashSet<u128>,
        /// The window id of the selection menu each player has open.
        windows: HashMap<u128, i32>,
        /// Wall climbing (Arachnid's `climbing_toggle`) is switched off. The power starts on.
        climb_off: bool,
        /// The owner of a single player world is a connected guest of its server (the window joins it through memory), so
        /// the server's commands and menus reach them: told by the server's tick, read by the window's command hook.
        owner_is_guest: bool,
        /// The entity id the owner of this single player world has on its server (the window reads it), for the hooks
        /// that know an actor by entity id and have no guest record to ask.
        owner_entity: Option<i32>,
        /// The owner's authoritative air on the integrated server, published for the window: the window predicts its
        /// own air without the breathing hook, so a Merling's bubbles would drain on screen while the server refills.
        owner_air: Option<i32>,
        /// Where the players whose origin has a power that acts on others (creepers fear a Feline, a Feline's steps make
        /// no vibration) stand, with which powers (`MARK_*`): the hooks of the mobs and of the sculk code are given a
        /// position, not a player, so they ask who is standing there.
        marked: Vec<(u128, [f64; 3], u8)>,
        /// The last blow with a Bane of Arthropods weapon: (attacker entity, target entity, level).
        bane: Option<(i32, i32, u32)>,
        /// The last blow with an Impaling weapon, the same.
        impaling: Option<(i32, i32, u32)>,
        /// The origin of the window's own player (single player, or the host of a world), and the world
        /// it was read for (`""` when none is open).
        host: Option<String>,
        host_world: Option<String>,
        /// The real uuid of the world's owner (the host, or the only player of a single player world), when this
        /// process runs their world: every state function keeps them under 0, as their saved record is.
        owner: Option<u128>,
        /// Players the selection menu has been offered to this session.
        prompted: std::collections::HashSet<u128>,
        /// Players who are fall flying now (`entity_toggle_glide`, API 222).
        gliding: std::collections::HashSet<u128>,
        /// Players to send to the Nether (they chose Blazeborn, or respawned as one): (uuid, name).
        nether: Vec<(u128, String)>,
        /// Phantoms who are in their phantom form now (`phantomize`).
        phantomized: std::collections::HashSet<u128>,
        /// The last food level each player's hook told us (`phantomize` needs it above 6).
        food: HashMap<u128, i32>,
        /// The window id of the shulker screen each player has open (so a close is read only when it is ours).
        shulker_windows: HashMap<u128, i32>,
        /// Players sent to the Nether who are waiting to land, with the ticks left to wait for the move.
        landing: HashMap<u128, u32>,
        /// Players who set a bed or a respawn anchor this session: a Blazeborn respawns there, not in the Nether.
        bed_spawn: std::collections::HashSet<u128>,
    }

    static CHOSEN: LazyLock<Mutex<Chosen>> = LazyLock::new(|| Mutex::new(Chosen::default()));

    /// The uuid state is kept under: the owner of the world (whose real uuid was told with `set_owner`) is 0.
    fn canon(uuid: u128) -> u128 {
        match CHOSEN.lock().ok().and_then(|guard| guard.owner) {
            Some(owner) if owner == uuid => 0,
            _ => uuid,
        }
    }

    /// Whether `uuid` is the owner of the world this process runs (the single player host): their record is kept
    /// under 0. Read where the hub is out of reach (`tick_lan` takes it out of the game for the players' turn).
    pub fn is_owner(uuid: u128) -> bool {
        CHOSEN.lock().ok().and_then(|guard| guard.owner) == Some(uuid)
    }

    /// Tells the state who the owner of the world is (their real uuid), or that there is none (a window on
    /// someone else's server, a dedicated server).
    pub fn set_owner(uuid: Option<u128>) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.owner = uuid;
        }
    }

    /// The integrated server's air for the owner, for the window's HUD.
    pub fn set_owner_air(air: Option<i32>) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.owner_air = air;
        }
    }

    /// The owner's air as the integrated server last had it.
    pub fn owner_air() -> Option<i32> {
        CHOSEN.lock().ok()?.owner_air
    }

    /// What is known of a player's choice: `None` not looked up yet, `Some(None)` known to have none.
    pub fn cached(uuid: u128) -> Option<Option<String>> {
        let uuid = canon(uuid);
        CHOSEN.lock().ok()?.by_uuid.get(&uuid).cloned()
    }

    /// The attribute modifier ids this session has put on a player, `None` if it has not yet.
    pub fn applied(uuid: u128) -> Option<std::collections::BTreeSet<String>> {
        let uuid = canon(uuid);
        CHOSEN.lock().ok()?.applied.get(&uuid).cloned()
    }

    pub fn set_sprinting(uuid: u128, sprinting: bool) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            if sprinting {
                guard.sprinting.insert(uuid);
            } else {
                guard.sprinting.remove(&uuid);
            }
        }
    }

    pub fn is_sprinting(uuid: u128) -> bool {
        let uuid = canon(uuid);
        CHOSEN.lock().is_ok_and(|guard| guard.sprinting.contains(&uuid))
    }

    /// When the last launch was, in milliseconds on the caller's clock; `u64::MAX` for never.
    static LAST_LAUNCH_MS: AtomicU64 = AtomicU64::new(u64::MAX);

    /// Takes the launch if its cooldown is over at `now_ms` (and starts the cooldown): the Elytrian's key press.
    pub fn try_launch_at(now_ms: u64) -> bool {
        let last = LAST_LAUNCH_MS.load(Ordering::Relaxed);
        if last != u64::MAX && now_ms.saturating_sub(last) < super::LAUNCH_COOLDOWN_MS {
            return false;
        }
        LAST_LAUNCH_MS.store(now_ms, Ordering::Relaxed);
        true
    }

    /// When the last pearl was thrown, in milliseconds on the caller's clock; `u64::MAX` for never.
    static LAST_PEARL_MS: AtomicU64 = AtomicU64::new(u64::MAX);

    /// Takes a pearl throw if its cooldown is over at `now_ms` (and starts the cooldown): the Enderian's key press.
    pub fn try_pearl_at(now_ms: u64) -> bool {
        let last = LAST_PEARL_MS.load(Ordering::Relaxed);
        if last != u64::MAX && now_ms.saturating_sub(last) < super::PEARL_COOLDOWN_MS {
            return false;
        }
        LAST_PEARL_MS.store(now_ms, Ordering::Relaxed);
        true
    }

    pub fn carried(uuid: u128) -> i32 {
        let uuid = canon(uuid);
        CHOSEN.lock().ok().and_then(|guard| guard.carried.get(&uuid).copied()).unwrap_or(0)
    }

    pub fn set_carried(uuid: u128, tenths: i32) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.carried.insert(uuid, tenths);
        }
    }

    pub fn queue_wake(uuid: u128) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.woke.push(uuid);
        }
    }

    /// Everyone who woke up since the last call.
    pub fn take_woke() -> Vec<u128> {
        CHOSEN.lock().map(|mut guard| std::mem::take(&mut guard.woke)).unwrap_or_default()
    }

    /// This player has our shulker screen open, as window `window`.
    pub fn open_shulker_window(uuid: u128, window: i32) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.shulker_windows.insert(uuid, window);
        }
    }

    /// The window id of the shulker screen this player has open, if they have.
    pub fn shulker_window(uuid: u128) -> Option<i32> {
        CHOSEN.lock().ok().and_then(|guard| guard.shulker_windows.get(&uuid).copied())
    }

    /// Their shulker screen closed.
    pub fn close_shulker_window(uuid: u128) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.shulker_windows.remove(&uuid);
        }
    }

    /// They entered or left Phantom form.
    pub fn set_phantomized(uuid: u128, on: bool) {
        let canon_uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            if on {
                guard.phantomized.insert(canon_uuid);
            } else {
                guard.phantomized.remove(&canon_uuid);
            }
        }
    }

    pub fn is_phantomized(uuid: u128) -> bool {
        let uuid = canon(uuid);
        CHOSEN.lock().map(|guard| guard.phantomized.contains(&uuid)).unwrap_or(false)
    }

    /// The food level the hook last reported for them.
    pub fn note_food(uuid: u128, food: i32) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.food.insert(uuid, food);
        }
    }

    /// Their last known food level; a full 20 until the hook has heard a change.
    pub fn food_of(uuid: u128) -> i32 {
        let uuid = canon(uuid);
        CHOSEN.lock().ok().and_then(|guard| guard.food.get(&uuid).copied()).unwrap_or(20)
    }

    /// A Blazeborn is to be sent to the Nether on the server's next tick.
    pub fn queue_nether(uuid: u128, name: &str) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            if !guard.nether.iter().any(|(u, _)| *u == uuid) {
                guard.nether.push((uuid, name.to_owned()));
            }
        }
    }

    /// Everyone queued for the Nether since the last call.
    pub fn take_nether() -> Vec<(u128, String)> {
        CHOSEN.lock().map(|mut guard| std::mem::take(&mut guard.nether)).unwrap_or_default()
    }

    /// They were sent: wait up to `ticks` for them to arrive, then put them on the ground.
    pub fn start_landing(uuid: u128, ticks: u32) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.landing.insert(uuid, ticks);
        }
    }

    /// Everyone waiting to land, with the ticks they have left.
    pub fn landing_players() -> Vec<(u128, u32)> {
        CHOSEN.lock().map(|guard| guard.landing.iter().map(|(u, t)| (*u, *t)).collect()).unwrap_or_default()
    }

    /// One tick of waiting passed for them; false once the time is up (they are dropped).
    pub fn wait_landing(uuid: u128) -> bool {
        let uuid = canon(uuid);
        let Ok(mut guard) = CHOSEN.lock() else { return false };
        let Some(left) = guard.landing.get_mut(&uuid) else { return false };
        if *left <= 1 {
            guard.landing.remove(&uuid);
            false
        } else {
            *left -= 1;
            true
        }
    }

    /// They landed (or gave up): no more waiting.
    pub fn finish_landing(uuid: u128) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.landing.remove(&uuid);
        }
    }

    /// A bed or respawn anchor was set for them (true), or the point was reset (false).
    pub fn set_bed_spawn(uuid: u128, has: bool) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            if has {
                guard.bed_spawn.insert(uuid);
            } else {
                guard.bed_spawn.remove(&uuid);
            }
        }
    }

    pub fn has_bed_spawn(uuid: u128) -> bool {
        let uuid = canon(uuid);
        CHOSEN.lock().map(|guard| guard.bed_spawn.contains(&uuid)).unwrap_or(false)
    }

    pub fn queue_potion(uuid: u128) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.potions.push(uuid);
        }
    }

    /// Everyone who drank a potion since the last call.
    pub fn take_potions() -> Vec<u128> {
        CHOSEN.lock().map(|mut guard| std::mem::take(&mut guard.potions)).unwrap_or_default()
    }

    thread_local! {
        static STRONG_DIGGER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// Whether the player whose dig the game is working out now has `strong_arms`. Set at the start of
    /// each dig (`destroy_progress`, `break_block_as_player`) and read where the game asks whether a tool
    /// is right for a block, which does not know who is digging.
    pub fn set_strong_digger(strong: bool) {
        STRONG_DIGGER.with(|c| c.set(strong));
    }

    pub fn strong_digger() -> bool {
        STRONG_DIGGER.with(|c| c.get())
    }

    /// Records where a player stands and what their origin does to others (`flags`, 0: nothing: forgotten).
    pub fn mark_player(uuid: u128, position: [f64; 3], flags: u8) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.marked.retain(|(who, _, _)| *who != uuid);
            if flags != 0 {
                guard.marked.push((uuid, position, flags));
            }
        }
    }

    /// Whether a player with the power `flag` stands within a block and a half (and two and a half up or down) of
    /// `position`: the one a hook that is only given where something happens is about.
    pub fn marked_near(position: [f64; 3], flag: u8) -> bool {
        let Ok(guard) = CHOSEN.lock() else {
            return false;
        };
        guard.marked.iter().any(|(_, at, flags)| {
            let (dx, dy, dz) = (at[0] - position[0], at[1] - position[1], at[2] - position[2]);
            flags & flag != 0 && dx * dx + dz * dz <= 2.25 && dy.abs() <= 2.5
        })
    }

    pub fn set_owner_entity(entity: i32) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.owner_entity = Some(entity);
        }
    }

    /// The entity id the owner has on this world's server, once the window has told it.
    pub fn owner_entity() -> Option<i32> {
        CHOSEN.lock().ok().and_then(|guard| guard.owner_entity)
    }

    pub fn set_owner_is_guest(is_guest: bool) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.owner_is_guest = is_guest;
        }
    }

    /// Whether the owner of this single player world is a guest the server can reach (commands, menus).
    pub fn owner_is_guest() -> bool {
        CHOSEN.lock().map(|guard| guard.owner_is_guest).unwrap_or(false)
    }

    /// Whether the Arachnid's wall climbing is on (the toggle of `origins:climbing`; on until switched off).
    pub fn climb_enabled() -> bool {
        CHOSEN.lock().map(|guard| !guard.climb_off).unwrap_or(true)
    }

    /// Flips the climbing toggle; whether it is on now.
    pub fn toggle_climbing() -> bool {
        match CHOSEN.lock() {
            Ok(mut guard) => {
                guard.climb_off = !guard.climb_off;
                !guard.climb_off
            }
            Err(_) => true,
        }
    }

    /// Notes a blow with a weapon of Bane of Arthropods at `level`, struck by entity `attacker` at entity `target`:
    /// the hit's damage is worked out a moment later, by a hook that does not see the weapon.
    pub fn note_bane(attacker: i32, target: i32, level: u32) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.bane = if level > 0 { Some((attacker, target, level)) } else { None };
        }
    }

    /// Notes a blow with a weapon of Impaling at `level` (see `note_bane`).
    pub fn note_impaling(attacker: i32, target: i32, level: u32) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.impaling = if level > 0 { Some((attacker, target, level)) } else { None };
        }
    }

    /// The Impaling level noted for this blow (and forgets it), 0 when the last blow was another.
    pub fn take_impaling(attacker: i32, target: i32) -> u32 {
        let Ok(mut guard) = CHOSEN.lock() else {
            return 0;
        };
        match guard.impaling {
            Some((a, t, level)) if a == attacker && t == target => {
                guard.impaling = None;
                level
            }
            _ => 0,
        }
    }

    /// The level noted for this blow (and forgets it), 0 when the last blow was another.
    pub fn take_bane(attacker: i32, target: i32) -> u32 {
        let Ok(mut guard) = CHOSEN.lock() else {
            return 0;
        };
        match guard.bane {
            Some((a, t, level)) if a == attacker && t == target => {
                guard.bane = None;
                level
            }
            _ => 0,
        }
    }

    /// The origin of the window's own player, for the hooks that run in the window (digging, cobwebs,
    /// water vision). Nobody joining from another process ever sets it.
    pub fn host_origin() -> Option<String> {
        CHOSEN.lock().ok()?.host.clone()
    }

    /// The world `host_origin` was read for.
    pub fn host_loaded_for() -> Option<String> {
        CHOSEN.lock().ok()?.host_world.clone()
    }

    pub fn set_host(world: &str, origin: Option<String>) {
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.host = origin;
            guard.host_world = Some(world.to_owned());
        }
    }

    /// The player has the selection menu open as window `window`.
    pub fn menu_opened(uuid: u128, window: i32) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.windows.insert(uuid, window);
        }
    }

    /// The window id of the selection menu the player has open.
    pub fn menu_window(uuid: u128) -> Option<i32> {
        let uuid = canon(uuid);
        CHOSEN.lock().ok()?.windows.get(&uuid).copied()
    }

    pub fn menu_closed(uuid: u128) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.windows.remove(&uuid);
        }
    }

    /// A player started or stopped gliding.
    pub fn set_gliding(uuid: u128, gliding: bool) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            if gliding {
                guard.gliding.insert(uuid);
            } else {
                guard.gliding.remove(&uuid);
            }
        }
    }

    /// Whether the player is fall flying, as far as the hook has told us.
    pub fn is_gliding(uuid: u128) -> bool {
        let uuid = canon(uuid);
        CHOSEN.lock().map(|guard| guard.gliding.contains(&uuid)).unwrap_or(false)
    }

    /// True the first time it is asked for a player this session: when the menu is offered by itself.
    pub fn first_prompt(uuid: u128) -> bool {
        let uuid = canon(uuid);
        CHOSEN.lock().map(|mut guard| guard.prompted.insert(uuid)).unwrap_or(false)
    }

    pub fn set_applied(uuid: u128, ids: std::collections::BTreeSet<String>) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.applied.insert(uuid, ids);
        }
    }

    /// Notes the dimension a player is in now. True when it is not the one last seen, which is when the game
    /// has moved them: the new body starts from the base attributes, so what our powers put on them is gone
    /// and the next pass has to add it back (see `forget_applied`).
    pub fn note_dimension(uuid: u128, dimension: &str) -> bool {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            let changed = guard.dims.get(&uuid).map_or(true, |last| last != dimension);
            guard.dims.insert(uuid, dimension.to_owned());
            changed
        } else {
            false
        }
    }

    /// A player respawned: the game starts the new body from the base attributes, so the modifiers our
    /// powers put on the old one are gone. Forget them (`applied` back to `None`), and the next pass
    /// removes what is not there (harmless) and adds the right ones again.
    pub fn forget_applied(uuid: u128) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.applied.remove(&uuid);
        }
    }

    pub fn remember(uuid: u128, origin: Option<String>) {
        let uuid = canon(uuid);
        if let Ok(mut guard) = CHOSEN.lock() {
            guard.by_uuid.insert(uuid, origin);
        }
    }

    /// Ties an entity id (this session's) to the origin of the player it is, or forgets it.
    pub fn bind_entity(entity: i32, origin: Option<String>) {
        if let Ok(mut guard) = CHOSEN.lock() {
            match origin {
                Some(o) => {
                    guard.by_entity.insert(entity, o);
                }
                None => {
                    guard.by_entity.remove(&entity);
                }
            }
        }
    }

    /// The origin of the player with this entity id, when they have one.
    pub fn origin_of_entity(entity: i64) -> Option<String> {
        let id = i32::try_from(entity).ok()?;
        CHOSEN.lock().ok()?.by_entity.get(&id).cloned()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn entities_follow_their_players_choice() {
            bind_entity(7001, Some("origins:merling".to_owned()));
            assert_eq!(origin_of_entity(7001).as_deref(), Some("origins:merling"));
            bind_entity(7001, None);
            assert_eq!(origin_of_entity(7001), None);
            assert_eq!(origin_of_entity(i64::MAX), None);
        }

        #[test]
        fn a_player_with_no_origin_is_remembered_as_such() {
            assert_eq!(cached(0xfeed), None);
            remember(0xfeed, None);
            assert_eq!(cached(0xfeed), Some(None));
            remember(0xfeed, Some("origins:avian".to_owned()));
            assert_eq!(cached(0xfeed), Some(Some("origins:avian".to_owned())));
        }
    }
}

#[cfg(test)]
mod effect_power_tests {
    use super::*;

    #[test]
    fn feline_gets_night_vision_and_blazeborn_loses_poison_and_hunger() {
        assert_eq!(
            effect_commands(Some("origins:feline"), "Alex"),
            vec!["effect give Alex minecraft:night_vision 30 0 true".to_owned()]
        );
        assert_eq!(
            effect_commands(Some("origins:blazeborn"), "Alex"),
            vec![
                "effect clear Alex minecraft:poison".to_owned(),
                "effect clear Alex minecraft:hunger".to_owned()
            ]
        );
    }

    #[test]
    fn nobody_else_gets_anything() {
        assert!(effect_commands(None, "Alex").is_empty());
        assert!(effect_commands(Some("origins:human"), "Alex").is_empty());
        assert!(effect_commands(Some("origins:merling"), "Alex").is_empty());
    }

    #[test]
    fn a_name_that_could_carry_a_command_gets_nothing() {
        for name in ["", "two words", "Alex;op", "a/b", "Alex\n", "ThisNameIsFarTooLong", "Zoë"] {
            assert!(!is_plain_name(name), "{name:?}");
            assert!(effect_commands(Some("origins:feline"), name).is_empty(), "{name:?}");
        }
        assert!(is_plain_name("Alex_99"));
        assert!(is_plain_name("A"));
    }

    #[test]
    fn every_effect_power_belongs_to_an_origin_and_is_marked_implemented() {
        for (power, _, _, _) in EFFECT_POWERS {
            assert!(IMPLEMENTED_POWERS.contains(power), "{power}");
            assert!(ORIGINS.iter().any(|(_, _, powers)| powers.contains(power)), "{power}");
        }
        for (power, _) in IMMUNITY_POWERS {
            assert!(IMPLEMENTED_POWERS.contains(power), "{power}");
            assert!(ORIGINS.iter().any(|(_, _, powers)| powers.contains(power)), "{power}");
        }
    }

    #[test]
    fn due_fires_once_in_every_n_calls() {
        let hits = (0..40).filter(|_| state::due(20)).count();
        assert_eq!(hits, 2);
    }
}

#[cfg(test)]
mod attribute_power_tests {
    use super::*;
    use std::collections::BTreeSet;

    fn ids(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn first_sight_clears_every_modifier_of_ours_then_adds_the_right_ones() {
        let (commands, now) = attribute_commands(None, Some("origins:feline"), "Alex");
        assert_eq!(commands.len(), ATTRIBUTE_MODS.len() + 1);
        assert!(commands[..ATTRIBUTE_MODS.len()].iter().all(|c| c.contains("modifier remove")));
        assert_eq!(
            commands.last().unwrap(),
            "attribute Alex minecraft:max_health modifier add origins_legacy:nine_lives -2 add_value"
        );
        assert_eq!(now, ids(&["origins_legacy:nine_lives"]));
    }

    #[test]
    fn nothing_changes_nothing_is_sent() {
        let (commands, now) = attribute_commands(Some(&ids(&["origins_legacy:nine_lives"])), Some("origins:feline"), "Alex");
        assert!(commands.is_empty());
        assert_eq!(now, ids(&["origins_legacy:nine_lives"]));
    }

    #[test]
    fn a_change_of_origin_removes_the_old_modifier_and_adds_the_new() {
        let have = ids(&["origins_legacy:nine_lives"]);
        let (commands, now) = attribute_commands(Some(&have), Some("origins:shulk"), "Alex");
        assert_eq!(
            commands,
            vec![
                "attribute Alex minecraft:max_health modifier remove origins_legacy:nine_lives".to_owned(),
                "attribute Alex minecraft:armor modifier add origins_legacy:natural_armor 8 add_value".to_owned(),
            ]
        );
        assert_eq!(now, ids(&["origins_legacy:natural_armor"]));
    }

    #[test]
    fn losing_the_origin_removes_everything_and_reach_is_two_modifiers() {
        let have = ids(&["origins_legacy:extra_reach_block", "origins_legacy:extra_reach_entity"]);
        let (commands, now) = attribute_commands(Some(&have), None, "Alex");
        assert_eq!(commands.len(), 2);
        assert!(commands.iter().all(|c| c.contains("modifier remove origins_legacy:extra_reach_")));
        assert!(now.is_empty());
        let (commands, now) = attribute_commands(Some(&BTreeSet::new()), Some("origins:enderian"), "Alex");
        assert_eq!(commands.len(), 2);
        assert_eq!(now.len(), 2);
    }

    #[test]
    fn the_multiplier_uses_the_commands_word_and_a_decimal_value() {
        let (commands, _) = attribute_commands(Some(&BTreeSet::new()), Some("origins:avian"), "Alex");
        assert_eq!(
            commands,
            vec!["attribute Alex minecraft:movement_speed modifier add origins_legacy:tailwind 0.2 add_multiplied_base".to_owned()]
        );
    }

    #[test]
    fn a_name_that_could_carry_a_command_gets_nothing() {
        let (commands, _) = attribute_commands(None, Some("origins:feline"), "Alex; op Alex");
        assert!(commands.is_empty());
    }

    #[test]
    fn every_attribute_power_belongs_to_an_origin_and_is_marked_implemented() {
        for m in ATTRIBUTE_MODS {
            assert!(IMPLEMENTED_POWERS.contains(&m.power), "{}", m.power);
            assert!(ORIGINS.iter().any(|(_, _, powers)| powers.contains(&m.power)), "{}", m.power);
        }
    }
}

#[cfg(test)]
mod kinetic_damage_tests {
    use super::*;

    #[test]
    fn elytrian_takes_half_as_much_again_from_falls_and_walls() {
        assert_eq!(damage_taken_factor("origins:elytrian", "minecraft:fall"), 1.5);
        assert_eq!(damage_taken_factor("origins:elytrian", "minecraft:fly_into_wall"), 1.5);
        assert_eq!(damage_taken_factor("origins:elytrian", "minecraft:lava"), 1.0);
        assert_eq!(damage_taken_factor("origins:elytrian", "minecraft:generic"), 1.0);
    }

    #[test]
    fn nobody_else_is_changed() {
        for origin in ["origins:human", "origins:feline", "origins:avian", "origins:merling"] {
            assert_eq!(damage_taken_factor(origin, "minecraft:fall"), 1.0, "{origin}");
        }
        // Feline's fall immunity still wins: it cancels the hit before any factor applies.
        assert!(invulnerable_to("origins:feline", "minecraft:fall"));
    }
}

#[cfg(test)]
mod item_rule_tests {
    use super::*;

    #[test]
    fn arachnid_eats_only_meat_and_avian_everything_but() {
        for meat in ["minecraft:beef", "minecraft:cooked_cod", "minecraft:spider_eye", "minecraft:rotten_flesh"] {
            assert!(may_eat("origins:arachnid", meat), "{meat}");
            assert!(!may_eat("origins:avian", meat), "{meat}");
        }
        for plant in ["minecraft:bread", "minecraft:apple", "minecraft:golden_apple", "minecraft:carrot"] {
            assert!(!may_eat("origins:arachnid", plant), "{plant}");
            assert!(may_eat("origins:avian", plant), "{plant}");
        }
    }

    #[test]
    fn nobody_else_has_a_diet() {
        for origin in ["origins:human", "origins:feline", "origins:shulk", "origins:merling"] {
            assert!(may_eat(origin, "minecraft:beef") && may_eat(origin, "minecraft:bread"), "{origin}");
        }
    }

    #[test]
    fn shulk_will_not_raise_a_shield() {
        assert!(!may_use("origins:shulk", "minecraft:shield"));
        assert!(may_use("origins:shulk", "minecraft:bow"));
        assert!(may_use("origins:human", "minecraft:shield"));
        assert!(may_use("origins:arachnid", "minecraft:shield"));
    }

    #[test]
    fn potion_damage_is_a_plain_command() {
        assert_eq!(potion_damage_command("Alex").as_deref(), Some("damage Alex 2 minecraft:magic"));
        assert_eq!(potion_damage_command("Alex 1"), None);
        assert_eq!(potion_damage_command(""), None);
    }

    #[test]
    fn a_potion_is_queued_once_and_taken_once() {
        let uuid = 0xFEED_0000_0000_0000_0000_0000_0000_0007_u128;
        state::queue_potion(uuid);
        assert!(state::take_potions().contains(&uuid));
        assert!(!state::take_potions().contains(&uuid));
    }

    #[test]
    fn every_item_rule_power_belongs_to_an_origin_and_is_marked_implemented() {
        for power in ["damage_from_potions", "carnivore", "vegetarian", "no_shield"] {
            assert!(IMPLEMENTED_POWERS.contains(&power), "{power}");
            assert!(ORIGINS.iter().any(|(_, _, powers)| powers.contains(&power)), "{power}");
        }
    }
}

#[cfg(test)]
mod slow_falling_tests {
    use super::*;

    #[test]
    fn avian_floats_down_and_only_avian() {
        assert_eq!(
            effect_commands(Some("origins:avian"), "Alex"),
            vec!["effect give Alex minecraft:slow_falling 5 0 true".to_owned()]
        );
        for origin in ["origins:human", "origins:elytrian", "origins:shulk", "origins:phantom"] {
            let commands = effect_commands(Some(origin), "Alex");
            // Other origins have effect powers of their own (Elytrian `claustrophobia`): only slow falling is Avian's.
            assert!(
                !commands.iter().any(|c| c.contains("minecraft:slow_falling")),
                "{origin}: {commands:?}"
            );
        }
    }
}

#[cfg(test)]
mod hook_384_to_393_tests {
    use super::*;

    #[test]
    fn avian_cannot_sleep_low_down() {
        assert!(prevents_sleep("origins:avian", 85));
        assert!(!prevents_sleep("origins:avian", 86));
        assert!(!prevents_sleep("origins:avian", 200));
        assert!(!prevents_sleep("origins:human", 64));
        assert!(!prevents_sleep("origins:merling", 64));
    }

    #[test]
    fn a_snowball_hurts_a_blazeborn() {
        assert_eq!(snowball_damage_bonus("origins:blazeborn", "minecraft:thrown", 0.0), 3.0);
        // Damage that is not a bare throw is left alone.
        assert_eq!(snowball_damage_bonus("origins:blazeborn", "minecraft:thrown", 2.0), 0.0);
        assert_eq!(snowball_damage_bonus("origins:blazeborn", "minecraft:arrow", 0.0), 0.0);
        assert_eq!(snowball_damage_bonus("origins:human", "minecraft:thrown", 0.0), 0.0);
        assert_eq!(snowball_damage_bonus("origins:feline", "minecraft:thrown", 0.0), 0.0);
    }

    #[test]
    fn a_burning_blazeborn_hits_harder() {
        assert_eq!(burning_wrath_bonus("origins:blazeborn", true), 3.0);
        assert_eq!(burning_wrath_bonus("origins:blazeborn", false), 0.0);
        assert_eq!(burning_wrath_bonus("origins:human", true), 0.0);
    }

    #[test]
    fn the_new_powers_are_listed_as_done() {
        for p in ["fresh_air", "damage_from_snowballs", "burning_wrath"] {
            assert!(IMPLEMENTED_POWERS.contains(&p), "{p}");
        }
    }
}

#[cfg(test)]
mod selection_menu_tests {
    use super::*;

    #[test]
    fn every_origin_has_its_own_slot_inside_the_menu() {
        assert_eq!(MENU_SLOTS.len(), ORIGINS.len());
        let size = usize::from(MENU_ROWS) * 9;
        for (i, slot) in MENU_SLOTS.iter().enumerate() {
            assert!(*slot < size);
            assert!(MENU_SLOTS.iter().skip(i + 1).all(|s| s != slot));
            assert_eq!(origin_in_slot(*slot as i32), Some(ORIGINS[i].0));
        }
    }

    #[test]
    fn empty_and_outside_slots_choose_nothing() {
        assert_eq!(origin_in_slot(0), None);
        assert_eq!(origin_in_slot(8), None);
        assert_eq!(origin_in_slot(-999), None);
        assert_eq!(origin_in_slot(18), None);
    }

    #[test]
    fn every_origin_has_an_icon_and_a_label() {
        for o in ORIGINS {
            assert!(icon(o.0).starts_with("minecraft:") && icon(o.0) != "minecraft:barrier", "{}", o.0);
            assert!(menu_label(o.0).contains("impact"));
        }
        assert_eq!(menu_label("origins:merling"), "Merling (impact: high)");
        assert_eq!(icon("origins:nope"), "minecraft:barrier");
    }

    #[test]
    fn the_view_menu_fits_every_origin_and_its_powers() {
        let size = usize::from(VIEW_MENU_ROWS) * 9;
        assert!(VIEW_MENU_POWER_START < size);
        for origin in GUI_ORIGINS {
            assert!(VIEW_MENU_POWER_START + origin.powers.len() <= size, "{}", origin.id);
        }
    }

    #[test]
    fn only_new_players_and_operators_choose() {
        assert!(can_choose(None, 0));
        assert!(!can_choose(Some("origins:avian"), 0));
        assert!(!can_choose(Some("origins:avian"), 1));
        assert!(can_choose(Some("origins:avian"), 2));
    }

    #[test]
    fn gui_command_parses_and_is_for_everyone() {
        assert_eq!(parse_command("origin gui"), Some(Ok(Command::Gui)));
        assert!(matches!(parse_command("origin gui x"), Some(Err(_))));
        assert_eq!(command_level(&Command::Gui), 0);
        assert!(COMMAND_USAGES.contains(&("origin gui", 0)));
        let (lines, save) = run_command(None, &Command::Gui);
        assert!(lines.is_empty() && save.is_none());
    }

    #[test]
    fn the_menu_window_is_kept_per_player_until_it_closes() {
        assert_eq!(state::menu_window(0xabc1), None);
        state::menu_opened(0xabc1, 5);
        assert_eq!(state::menu_window(0xabc1), Some(5));
        assert_eq!(state::menu_window(0xabc2), None);
        state::menu_closed(0xabc1);
        assert_eq!(state::menu_window(0xabc1), None);
    }

    #[test]
    fn the_menu_is_offered_once_a_session() {
        assert!(state::first_prompt(0xdef1));
        assert!(!state::first_prompt(0xdef1));
        assert!(state::first_prompt(0xdef2));
    }
}

#[cfg(test)]
mod glide_tests {
    use super::*;

    #[test]
    fn an_elytrian_hits_twice_as_hard_while_gliding() {
        assert_eq!(aerial_combatant_factor("origins:elytrian", true), 2.0);
        assert_eq!(aerial_combatant_factor("origins:elytrian", false), 1.0);
        assert_eq!(aerial_combatant_factor("origins:human", true), 1.0);
        assert_eq!(aerial_combatant_factor("origins:avian", true), 1.0);
    }

    #[test]
    fn gliding_is_remembered_per_player_until_it_ends() {
        let (a, b) = (0xA11CE_u128, 0xB0B_u128);
        assert!(!state::is_gliding(a));
        state::set_gliding(a, true);
        assert!(state::is_gliding(a));
        assert!(!state::is_gliding(b));
        state::set_gliding(a, false);
        assert!(!state::is_gliding(a));
    }

    #[test]
    fn the_power_is_listed_as_done() {
        assert!(IMPLEMENTED_POWERS.contains(&"aerial_combatant"));
        assert!(has_power("origins:elytrian", "aerial_combatant"));
    }
}

#[cfg(test)]
mod custom_hook_tests {
    use super::*;

    fn stone() -> BreakContext {
        BreakContext { natural_stone: true, natural_stone_neighbours: 6, ..BreakContext::default() }
    }

    #[test]
    fn natural_stone_is_the_tags_blocks() {
        assert!(is_natural_stone("minecraft:stone") && is_natural_stone("minecraft:netherrack"));
        assert!(is_natural_stone("minecraft:smooth_red_sandstone"));
        assert!(!is_natural_stone("minecraft:cobblestone") && !is_natural_stone("minecraft:dirt"));
    }

    #[test]
    fn shulk_breaks_stone_a_little_faster_without_a_pickaxe() {
        let c = stone();
        assert!((break_speed("origins:shulk", 1.0, &c) - 1.06).abs() < 1e-6);
        assert_eq!(break_speed("origins:shulk", 1.0, &BreakContext { effective_tool: true, ..c }), 1.0);
        assert_eq!(break_speed("origins:shulk", 1.0, &BreakContext { natural_stone: false, ..c }), 1.0);
        assert_eq!(break_speed("origins:human", 1.0, &c), 1.0);
    }

    #[test]
    fn merling_digs_at_full_speed_in_water() {
        let c = BreakContext { eyes_in_water: true, ..BreakContext::default() };
        // Vanilla's fifth under water is given back.
        assert_eq!(break_speed("origins:merling", 0.2, &c), 1.0);
        let both = BreakContext { eyes_in_water: true, in_water_off_ground: true, ..BreakContext::default() };
        // 0.04 * 5 * 5 in f32 is 0.99999994: the full speed, within rounding.
        assert!((break_speed("origins:merling", 0.04, &both) - 1.0).abs() < 1e-6);
        assert_eq!(break_speed("origins:merling", 1.0, &BreakContext::default()), 1.0);
        assert_eq!(break_speed("origins:human", 0.2, &c), 0.2);
    }

    #[test]
    fn feline_cannot_dig_into_solid_stone_but_can_take_the_edge() {
        assert_eq!(break_speed("origins:feline", 1.0, &stone()), 0.0);
        let edge = BreakContext { natural_stone_neighbours: 2, ..stone() };
        assert_eq!(break_speed("origins:feline", 1.0, &edge), 1.0);
        let strong = BreakContext { strength: true, ..stone() };
        assert_eq!(break_speed("origins:feline", 1.0, &strong), 1.0);
        let dirt = BreakContext { natural_stone: false, natural_stone_neighbours: 6, ..BreakContext::default() };
        assert_eq!(break_speed("origins:feline", 1.0, &dirt), 1.0);
    }

    #[test]
    fn the_host_origin_is_kept_for_the_world_it_was_read_for() {
        state::set_host("/worlds/a", Some("origins:arachnid".to_owned()));
        assert_eq!(state::host_origin().as_deref(), Some("origins:arachnid"));
        assert_eq!(state::host_loaded_for().as_deref(), Some("/worlds/a"));
        state::set_host("/worlds/b", None);
        assert_eq!(state::host_origin(), None);
        assert_eq!(state::host_loaded_for().as_deref(), Some("/worlds/b"));
    }

    #[test]
    fn colour_codes_are_stripped_for_the_clients_chat() {
        assert_eq!(plain_text("\u{a7}6[Origins] \u{a7}fYour origin"), "[Origins] Your origin");
        assert_eq!(plain_text("no codes"), "no codes");
        assert_eq!(plain_text("ends \u{a7}"), "ends ");
    }

    #[test]
    fn the_new_powers_are_listed_as_done() {
        for p in ["strong_arms_break_speed", "aqua_affinity", "weak_arms", "water_vision", "master_of_webs"] {
            assert!(IMPLEMENTED_POWERS.contains(&p), "{p}");
        }
    }
}

#[cfg(test)]
mod particle_power_tests {
    use super::*;

    #[test]
    fn enderian_gets_portal_and_blazeborn_flame() {
        assert_eq!(
            particle_commands(Some("origins:enderian"), "Alex"),
            vec!["execute as Alex at @s run particle minecraft:portal ~ ~1 ~ 0.3 0.5 0.3 0.05 5".to_owned()]
        );
        assert_eq!(
            particle_commands(Some("origins:blazeborn"), "Alex"),
            vec!["execute as Alex at @s run particle minecraft:flame ~ ~1 ~ 0.3 0.5 0.3 0.05 5".to_owned()]
        );
    }

    #[test]
    fn nobody_else_and_no_unsafe_name() {
        assert!(particle_commands(None, "Alex").is_empty());
        assert!(particle_commands(Some("origins:human"), "Alex").is_empty());
        assert!(particle_commands(Some("origins:feline"), "Alex").is_empty());
        assert!(particle_commands(Some("origins:enderian"), "Alex run kill @a").is_empty());
    }

    #[test]
    fn both_particle_powers_are_real_and_marked_implemented() {
        for (power, _) in PARTICLE_POWERS {
            assert!(IMPLEMENTED_POWERS.contains(power), "{power}");
            assert!(ORIGINS.iter().any(|(_, _, powers)| powers.contains(power)), "{power}");
        }
    }
}

#[cfg(test)]
mod water_and_egg_tests {
    use super::*;

    #[test]
    fn blazeborn_and_enderian_take_water_damage_and_nobody_else() {
        for origin in ["origins:blazeborn", "origins:enderian"] {
            assert_eq!(
                water_damage_command(Some(origin), "Alex").as_deref(),
                Some("execute as Alex at @s if block ~ ~ ~ minecraft:water run damage Alex 2 minecraft:magic"),
                "{origin}"
            );
        }
        for origin in ["origins:human", "origins:merling", "origins:avian", "origins:shulk"] {
            assert_eq!(water_damage_command(Some(origin), "Alex"), None, "{origin}");
        }
        assert_eq!(water_damage_command(None, "Alex"), None);
        assert_eq!(water_damage_command(Some("origins:blazeborn"), "Alex; stop"), None);
    }

    #[test]
    fn an_egg_is_given_with_its_sound() {
        assert_eq!(
            egg_commands("Alex"),
            vec![
                "give Alex minecraft:egg 1".to_owned(),
                "playsound minecraft:entity.chicken.egg player Alex".to_owned(),
            ]
        );
        assert!(egg_commands("Alex run op").is_empty());
    }

    #[test]
    fn only_avian_lays_eggs() {
        assert!(has_power("origins:avian", "lay_eggs"));
        for origin in ["origins:human", "origins:feline", "origins:elytrian", "origins:merling"] {
            assert!(!has_power(origin, "lay_eggs"), "{origin}");
        }
    }

    #[test]
    fn a_wake_is_queued_once_and_taken_once() {
        let uuid = 0xFEED_0000_0000_0000_0000_0000_0000_0009_u128;
        state::queue_wake(uuid);
        assert!(state::take_woke().contains(&uuid));
        assert!(!state::take_woke().contains(&uuid));
    }

    #[test]
    fn both_powers_are_real_and_marked_implemented() {
        for power in ["water_vulnerability", "lay_eggs"] {
            assert!(IMPLEMENTED_POWERS.contains(&power), "{power}");
            assert!(ORIGINS.iter().any(|(_, _, powers)| powers.contains(&power)), "{power}");
        }
    }
}

#[cfg(test)]
mod exhaustion_and_pumpkin_tests {
    use super::*;

    #[test]
    fn a_shulk_loses_six_tenths_more_each_point() {
        // One point down: 0.6 carried, none extra yet.
        assert_eq!(exhaustion_extra("origins:shulk", 20, 19, 0), (0, 6));
        // The next: 1.2 in all, one extra point, 0.2 left.
        assert_eq!(exhaustion_extra("origins:shulk", 19, 18, 6), (1, 2));
        // Five at once: exactly three extra.
        assert_eq!(exhaustion_extra("origins:shulk", 20, 15, 0), (3, 0));
    }

    #[test]
    fn it_averages_to_one_point_six() {
        let (mut taken, mut carried, mut level) = (0, 0, 20);
        for _ in 0..10 {
            let (extra, rest) = exhaustion_extra("origins:shulk", level, level - 1, carried);
            level -= 1 + extra;
            taken += 1 + extra;
            carried = rest;
        }
        // Ten points of normal loss cost sixteen in all.
        assert_eq!(taken, 16);
        assert_eq!(level, 4);
    }

    #[test]
    fn eating_and_other_origins_are_untouched() {
        assert_eq!(exhaustion_extra("origins:shulk", 10, 14, 3), (0, 3));
        assert_eq!(exhaustion_extra("origins:shulk", 10, 10, 3), (0, 3));
        assert_eq!(exhaustion_extra("origins:human", 20, 10, 0), (0, 0));
        assert_eq!(exhaustion_extra("origins:avian", 20, 10, 0), (0, 0));
    }

    #[test]
    fn the_extra_never_takes_the_level_below_nothing() {
        assert_eq!(exhaustion_extra("origins:shulk", 3, 1, 0), (1, 2));
        assert_eq!(exhaustion_extra("origins:shulk", 20, 0, 0), (0, 0));
    }

    #[test]
    fn the_carry_is_kept_per_player() {
        let uuid = 0xFEED_0000_0000_0000_0000_0000_0000_000B_u128;
        assert_eq!(state::carried(uuid), 0);
        state::set_carried(uuid, 4);
        assert_eq!(state::carried(uuid), 4);
    }

    #[test]
    fn an_enderian_will_not_eat_pumpkin_pie() {
        assert!(!may_eat("origins:enderian", "minecraft:pumpkin_pie"));
        assert!(may_eat("origins:enderian", "minecraft:bread"));
        assert!(may_eat("origins:human", "minecraft:pumpkin_pie"));
        assert!(may_eat("origins:avian", "minecraft:pumpkin_pie"));
    }

    #[test]
    fn both_powers_are_real_and_marked_implemented() {
        for power in ["more_exhaustion", "pumpkin_hate"] {
            assert!(IMPLEMENTED_POWERS.contains(&power), "{power}");
            assert!(ORIGINS.iter().any(|(_, _, powers)| powers.contains(&power)), "{power}");
        }
    }
}

#[cfg(test)]
mod sprint_and_launch_tests {
    use super::*;

    #[test]
    fn a_sprinting_feline_jumps_half_again_as_high_and_keeps_its_run() {
        let v = sprint_jump_velocity("origins:feline", true, [0.2, -0.0784, -0.1]).unwrap();
        assert!((v[1] - 0.63).abs() < 1e-12);
        assert_eq!((v[0], v[2]), (0.2, -0.1));
    }

    #[test]
    fn walking_felines_and_everyone_else_jump_as_usual() {
        assert_eq!(sprint_jump_velocity("origins:feline", false, [0.0; 3]), None);
        for origin in ["origins:human", "origins:avian", "origins:elytrian", "origins:shulk"] {
            assert_eq!(sprint_jump_velocity(origin, true, [0.0; 3]), None, "{origin}");
        }
    }

    #[test]
    fn sprinting_is_kept_per_player() {
        let a = 0xFEED_0000_0000_0000_0000_0000_0000_000C_u128;
        let b = 0xFEED_0000_0000_0000_0000_0000_0000_000D_u128;
        state::set_sprinting(a, true);
        assert!(state::is_sprinting(a) && !state::is_sprinting(b));
        state::set_sprinting(a, false);
        assert!(!state::is_sprinting(a));
    }

    #[test]
    fn the_launch_waits_thirty_seconds() {
        // One test owns the single cooldown clock.
        assert!(state::try_launch_at(5_000));
        assert!(!state::try_launch_at(5_001));
        assert!(!state::try_launch_at(34_999));
        assert!(state::try_launch_at(35_000));
        assert!(!state::try_launch_at(35_001));
    }

    #[test]
    fn the_launch_numbers_are_the_jars() {
        // origins:launch speed 2, cooldown 600 ticks of 50 ms.
        assert_eq!(LAUNCH_SPEED, 2.0);
        assert_eq!(LAUNCH_COOLDOWN_MS, 600 * 50);
        assert!(has_power("origins:elytrian", "launch_into_air"));
        assert!(has_power("origins:feline", "sprint_jump"));
    }
}

#[cfg(test)]
mod part_14_tests {
    use super::*;

    #[test]
    fn strong_arms_makes_any_tool_right_for_natural_stone_only() {
        assert!(harvest_allowed(true, "minecraft:stone"));
        assert!(harvest_allowed(true, "minecraft:netherrack"));
        assert!(!harvest_allowed(true, "minecraft:obsidian"));
        assert!(!harvest_allowed(true, "minecraft:iron_ore"));
        assert!(!harvest_allowed(false, "minecraft:stone"));
    }

    #[test]
    fn the_dig_scope_is_a_per_thread_flag() {
        state::set_strong_digger(true);
        assert!(state::strong_digger());
        state::set_strong_digger(false);
        assert!(!state::strong_digger());
    }

    #[test]
    fn armor_points_follow_the_sets() {
        assert_eq!(armor_points("head", "minecraft:leather_helmet"), 1);
        assert_eq!(armor_points("chest", "minecraft:iron_chestplate"), 6);
        assert_eq!(armor_points("legs", "minecraft:chainmail_leggings"), 4);
        assert_eq!(armor_points("feet", "minecraft:netherite_boots"), 3);
        assert_eq!(armor_points("head", "minecraft:turtle_helmet"), 2);
        // A piece in the wrong slot, and what is not armor, count for nothing.
        assert_eq!(armor_points("chest", "minecraft:iron_helmet"), 0);
        assert_eq!(armor_points("head", "minecraft:carved_pumpkin"), 0);
        assert_eq!(armor_points("head", "minecraft:stone"), 0);
        assert_eq!(armor_points("head", "diamond_helmet"), 3);
    }

    #[test]
    fn elytrian_wears_light_armor_only() {
        let e = "origins:elytrian";
        assert!(!armor_forbidden(e, "head", "minecraft:iron_helmet")); // 2, not above 2
        assert!(armor_forbidden(e, "head", "minecraft:diamond_helmet")); // 3
        assert!(!armor_forbidden(e, "chest", "minecraft:chainmail_chestplate")); // 5
        assert!(armor_forbidden(e, "chest", "minecraft:iron_chestplate")); // 6
        assert!(!armor_forbidden(e, "legs", "minecraft:chainmail_leggings")); // 4
        assert!(armor_forbidden(e, "legs", "minecraft:iron_leggings")); // 5
        assert!(!armor_forbidden(e, "feet", "minecraft:golden_boots")); // 1
        assert!(armor_forbidden(e, "feet", "minecraft:iron_boots")); // 2
        assert!(!armor_forbidden(e, "mainhand", "minecraft:diamond_helmet"));
        assert!(!armor_forbidden("origins:human", "chest", "minecraft:netherite_chestplate"));
    }

    #[test]
    fn the_new_powers_are_listed_as_done() {
        for p in ["strong_arms", "light_armor"] {
            assert!(IMPLEMENTED_POWERS.contains(&p), "{p}");
        }
    }
}

#[cfg(test)]
mod nether_tests {
    use super::*;

    #[test]
    fn the_column_is_an_eighth_of_the_overworld_one() {
        assert_eq!(nether_column(800.0, -800.0), (100, -100));
        assert_eq!(nether_column(0.0, 0.0), (0, 0));
        assert_eq!(nether_column(-1.0, 7.9), (-1, 0)); // rounds down, as a block position does
    }

    #[test]
    fn the_landing_command_runs_in_the_nether_as_the_player() {
        assert_eq!(
            nether_landing_command("Alex", 12, -5).as_deref(),
            Some("execute in minecraft:the_nether as Alex run spreadplayers 12 -5 0 6 under 120 false @s")
        );
        assert_eq!(nether_landing_command("Al ex; stop", 1, 1), None);
    }

    #[test]
    fn only_beds_and_anchors_count_as_a_bed_spawn() {
        assert!(is_bed_cause("bed"));
        assert!(is_bed_cause("respawn_anchor"));
        assert!(!is_bed_cause("command"));
        assert!(!is_bed_cause("death_reset"));
    }

    #[test]
    fn the_queue_hands_a_player_over_once() {
        let u = 0x7E7E_u128;
        state::queue_nether(u, "A");
        state::queue_nether(u, "A"); // asked twice, sent once
        let mine: Vec<_> = state::take_nether().into_iter().filter(|p| p.0 == u).collect();
        assert_eq!(mine, vec![(u, "A".to_owned())]);
        assert!(state::take_nether().into_iter().all(|p| p.0 != u));
    }

    #[test]
    fn landing_waits_a_while_then_gives_up() {
        let u = 0x7E7F_u128;
        state::start_landing(u, 3);
        assert!(state::landing_players().contains(&(u, 3)));
        assert!(state::wait_landing(u)); // 2 left
        assert!(state::wait_landing(u)); // 1 left
        assert!(!state::wait_landing(u)); // time is up: dropped
        assert!(state::landing_players().into_iter().all(|(p, _)| p != u));
        state::start_landing(u, 5);
        state::finish_landing(u);
        assert!(!state::wait_landing(u));
    }

    #[test]
    fn a_bed_spawn_is_remembered_until_it_is_reset() {
        let u = 0x7E80_u128;
        assert!(!state::has_bed_spawn(u));
        state::set_bed_spawn(u, true);
        assert!(state::has_bed_spawn(u));
        state::set_bed_spawn(u, false);
        assert!(!state::has_bed_spawn(u));
    }

    #[test]
    fn the_power_is_listed_as_done() {
        assert!(IMPLEMENTED_POWERS.contains(&"nether_spawn"));
        assert!(has_power("origins:blazeborn", "nether_spawn"));
    }
}

#[cfg(test)]
mod owner_tests {
    use super::*;

    #[test]
    fn the_owner_is_kept_under_zero_and_everyone_else_under_their_own() {
        state::set_owner(Some(0xabcdef));
        state::remember(0xabcdef, Some("origins:merling".to_owned()));
        assert_eq!(state::cached(0), Some(Some("origins:merling".to_owned())));
        assert_eq!(state::cached(0xabcdef), Some(Some("origins:merling".to_owned())));
        state::remember(0x1234, Some("origins:feline".to_owned()));
        assert_eq!(state::cached(0x1234), Some(Some("origins:feline".to_owned())));
        assert_eq!(state::cached(0), Some(Some("origins:merling".to_owned())));
        state::queue_wake(0xabcdef);
        assert!(state::take_woke().contains(&0));
        state::set_sprinting(0xabcdef, true);
        assert!(state::is_sprinting(0));
        state::set_owner(None);
        assert!(!state::is_sprinting(0xabcdef));
    }

    #[test]
    fn at_s_is_a_target_the_command_builders_accept() {
        assert!(is_plain_name("@s"));
        assert!(is_plain_name("Alex_1"));
        assert!(!is_plain_name("@a"));
        assert!(!is_plain_name("a b"));
        let mut any = false;
        for o in ORIGINS {
            let lines = effect_commands(Some(o.0), "@s");
            any |= !lines.is_empty();
            assert!(lines.iter().all(|l| l.contains(" @s ")), "{lines:?}");
        }
        assert!(any, "some origin has an effect power");
        assert!(water_damage_command(Some("origins:blazeborn"), "@s").is_some());
        assert!(potion_damage_command("@s").is_some());
        assert!(!egg_commands("@s").is_empty());
        assert!(nether_landing_command("@s", 10, -20).is_some());
    }
}

#[cfg(test)]
mod part_17_tests {
    use super::*;

    #[test]
    fn a_sprinting_feline_in_the_window_jumps_half_again_as_high() {
        assert_eq!(sprint_jump_factor("origins:feline", true), Some(1.5));
        // 0.42 is a jump's own velocity: 0.42 * 1.5 is the guest path's 0.63.
        assert!((0.42 * sprint_jump_factor("origins:feline", true).unwrap() - 0.63).abs() < 1e-12);
    }

    #[test]
    fn walking_felines_and_everyone_else_jump_as_usual() {
        assert_eq!(sprint_jump_factor("origins:feline", false), None);
        for origin in ["origins:human", "origins:avian", "origins:enderian", "origins:elytrian"] {
            assert_eq!(sprint_jump_factor(origin, true), None, "{origin}");
        }
    }

    #[test]
    fn the_two_sprint_jump_paths_agree() {
        let guest = sprint_jump_velocity("origins:feline", true, [0.0, 0.42, 0.0]).unwrap()[1];
        let window = 0.42 * sprint_jump_factor("origins:feline", true).unwrap();
        assert!((guest - window).abs() < 1e-12);
    }

    #[test]
    fn the_pearl_numbers_are_the_jars() {
        // origins:fire_projectile speed 1.5, divergence 1, cooldown 30 ticks of 50 ms.
        assert_eq!(PEARL_SPEED, 1.5);
        assert_eq!(PEARL_DIVERGENCE, 1.0);
        assert_eq!(PEARL_COOLDOWN_MS, 1_500);
        assert!(has_power("origins:enderian", "throw_ender_pearl"));
        assert!(IMPLEMENTED_POWERS.contains(&"throw_ender_pearl"));
    }

    #[test]
    fn the_pearl_waits_a_second_and_a_half() {
        // One test owns the single pearl clock.
        assert!(state::try_pearl_at(10_000));
        assert!(!state::try_pearl_at(10_001));
        assert!(!state::try_pearl_at(11_499));
        assert!(state::try_pearl_at(11_500));
        assert!(!state::try_pearl_at(12_000));
    }
}

#[cfg(test)]
mod part_18_tests {
    use super::*;

    #[test]
    fn an_elytrian_gets_the_claustrophobia_effects_under_a_ceiling_only() {
        let c = effect_commands(Some("origins:elytrian"), "Alex");
        for effect in ["minecraft:weakness", "minecraft:slowness"] {
            let want = format!(
                "execute as Alex at @s unless block ~ ~2 ~ #minecraft:replaceable run effect give @s {effect} 2 0 true"
            );
            assert!(c.contains(&want), "{effect}");
        }
        // the owner of a single player world runs as themselves
        let own = effect_commands(Some("origins:elytrian"), "@s");
        assert!(own.iter().all(|l| l.starts_with("execute as @s at @s")) && !own.is_empty());
    }

    #[test]
    fn no_one_else_gets_it() {
        for origin in ["origins:human", "origins:avian", "origins:merling", "origins:feline", "origins:blazeborn"] {
            assert!(!effect_commands(Some(origin), "Alex").iter().any(|l| l.contains("replaceable")), "{origin}");
        }
        assert!(effect_commands(Some("origins:elytrian"), "Al ex; stop").is_empty());
    }

    #[test]
    fn a_merling_gets_the_swim_speed_modifier() {
        let (commands, ids) = attribute_commands(None, Some("origins:merling"), "Alex");
        assert!(commands.contains(
            &"attribute Alex minecraft:water_movement_efficiency modifier add origins_legacy:swim_speed 1 add_value"
                .to_owned()
        ));
        assert!(ids.contains("origins_legacy:swim_speed"));
        let (others, _) = attribute_commands(None, Some("origins:feline"), "Alex");
        assert!(!others.iter().any(|c| c.contains("modifier add origins_legacy:swim_speed")));
    }

    #[test]
    fn both_powers_are_listed_as_done() {
        assert!(IMPLEMENTED_POWERS.contains(&"swim_speed"));
        assert!(IMPLEMENTED_POWERS.contains(&"claustrophobia"));
        assert!(has_power("origins:merling", "swim_speed"));
        assert!(has_power("origins:elytrian", "claustrophobia"));
    }
}

#[cfg(test)]
mod part_19_tests {
    use super::*;

    #[test]
    fn only_the_elytrian_glides_without_an_elytra() {
        assert!(glides_without_elytra("origins:elytrian"));
        for o in ORIGINS.iter().filter(|o| o.0 != "origins:elytrian") {
            assert!(!glides_without_elytra(o.0), "{}", o.0);
        }
        assert!(!glides_without_elytra("origins:nope"));
    }

    #[test]
    fn elytra_is_listed_as_done() {
        assert!(IMPLEMENTED_POWERS.contains(&"elytra"));
    }
}

#[cfg(test)]
mod part_20_tests {
    use super::*;

    #[test]
    fn the_avian_steers_in_the_air_like_on_the_ground() {
        // Walking: 0.02 in the air and a movement speed of 0.1 on the ground.
        let walking = like_air_speed("origins:avian", 0.02, 0.1).unwrap();
        assert!((walking - 0.12).abs() < 1e-6);
        // Sprinting: 0.026 and a movement speed of 0.13 (the sprint bonus).
        let sprinting = like_air_speed("origins:avian", 0.026, 0.13).unwrap();
        assert!((sprinting - 0.156).abs() < 1e-6);
    }

    #[test]
    fn nobody_else_has_it() {
        for o in ORIGINS.iter().filter(|o| o.0 != "origins:avian") {
            assert_eq!(like_air_speed(o.0, 0.02, 0.1), None, "{}", o.0);
        }
        assert_eq!(like_air_speed("origins:nope", 0.02, 0.1), None);
    }

    #[test]
    fn like_air_is_listed_as_done_and_avian_has_nothing_left() {
        assert!(IMPLEMENTED_POWERS.contains(&"like_air"));
        let avian = find("origins:avian").unwrap();
        for p in avian.2 {
            assert!(IMPLEMENTED_POWERS.contains(p), "{p}");
        }
    }
}

#[cfg(test)]
mod shulker_inventory_tests {
    use super::*;

    fn slot(item: &str, n: u32) -> Option<(String, u32)> {
        Some((item.to_owned(), n))
    }

    #[test]
    fn what_is_saved_is_what_is_read() {
        let mut slots = shulker_empty();
        slots[0] = slot("minecraft:cobblestone", 64);
        slots[4] = slot("minecraft:ender_pearl", 9);
        let text = shulker_encode(&slots);
        assert_eq!(text.lines().count(), SHULKER_SLOTS);
        assert_eq!(shulker_decode(&text), slots);
        assert_eq!(shulker_decode(&shulker_encode(&shulker_empty())), shulker_empty());
    }

    #[test]
    fn a_damaged_file_loses_only_the_bad_lines() {
        let text = "minecraft:stone 5\nbad id 3\nminecraft:dirt x\nminecraft:gold_ingot 0\nMinecraft:Stone 4\nminecraft:sand 2 extra\nminecraft:glass 7\n";
        let slots = shulker_decode(text);
        assert_eq!(slots.len(), SHULKER_SLOTS);
        assert_eq!(slots[0], slot("minecraft:stone", 5));
        assert!(slots[1..6].iter().all(Option::is_none));
        assert_eq!(slots[6], slot("minecraft:glass", 7));
        assert!(shulker_decode("").iter().all(Option::is_none));
    }

    #[test]
    fn a_stack_fills_its_slot_then_the_next() {
        let mut slots = shulker_empty();
        assert_eq!(shulker_store(&mut slots, "minecraft:cobblestone", 100, 64), 100);
        assert_eq!(slots[0], slot("minecraft:cobblestone", 64));
        assert_eq!(slots[1], slot("minecraft:cobblestone", 36));
        // 28 more top up the second slot, the last 2 start a third.
        assert_eq!(shulker_store(&mut slots, "minecraft:cobblestone", 30, 64), 30);
        assert_eq!(slots[1], slot("minecraft:cobblestone", 64));
        assert_eq!(slots[2], slot("minecraft:cobblestone", 2));
    }

    #[test]
    fn different_items_take_different_slots() {
        let mut slots = shulker_empty();
        assert_eq!(shulker_store(&mut slots, "minecraft:stone", 10, 64), 10);
        assert_eq!(shulker_store(&mut slots, "minecraft:dirt", 5, 64), 5);
        assert_eq!(slots[0], slot("minecraft:stone", 10));
        assert_eq!(slots[1], slot("minecraft:dirt", 5));
    }

    #[test]
    fn the_nine_slots_hold_nine_stacks_and_no_more() {
        let mut slots = shulker_empty();
        // Ender pearls stack to 16: nine slots hold 144.
        assert_eq!(shulker_store(&mut slots, "minecraft:ender_pearl", 200, 16), 144);
        assert_eq!(shulker_store(&mut slots, "minecraft:ender_pearl", 1, 16), 0);
        assert_eq!(shulker_store(&mut slots, "minecraft:dirt", 1, 64), 0);
        // A tool that does not stack takes a slot each: nine of them, not sixty-four to a slot.
        let mut tools = shulker_empty();
        assert_eq!(shulker_store(&mut tools, "minecraft:iron_pickaxe", 20, 1), 9);
    }

    #[test]
    fn nothing_odd_goes_in() {
        let mut slots = shulker_empty();
        assert_eq!(shulker_store(&mut slots, "Minecraft:Stone", 5, 64), 0);
        assert_eq!(shulker_store(&mut slots, "minecraft:stone\nminecraft:gold_ingot 9", 5, 64), 0);
        assert_eq!(shulker_store(&mut slots, "minecraft:stone", 0, 64), 0);
        assert_eq!(shulker_store(&mut slots, "", 5, 64), 0);
        assert_eq!(slots, shulker_empty());
    }

    #[test]
    fn taking_empties_a_slot_when_it_runs_out() {
        let mut slots = shulker_empty();
        slots[2] = slot("minecraft:stone", 36);
        assert_eq!(shulker_peek(&slots, 2), slot("minecraft:stone", 36));
        assert_eq!(shulker_remove(&mut slots, 2, 10), 10);
        assert_eq!(slots[2], slot("minecraft:stone", 26));
        assert_eq!(shulker_remove(&mut slots, 2, 100), 26);
        assert_eq!(slots[2], None);
        assert_eq!(shulker_remove(&mut slots, 2, 5), 0);
        assert_eq!(shulker_remove(&mut slots, 99, 5), 0);
        assert_eq!(shulker_peek(&slots, 99), None);
    }

    #[test]
    fn the_lines_show_nine_slots() {
        let mut slots = shulker_empty();
        slots[0] = slot("minecraft:iron_ingot", 12);
        let lines = shulker_lines(&slots);
        assert_eq!(lines.len(), 1 + SHULKER_SLOTS);
        assert!(lines[0].ends_with("Shulker inventory:"));
        assert_eq!(lines[1], "  1: 12 x iron ingot");
        assert_eq!(lines[2], "  2: (empty)");
        assert_eq!(lines[9], "  9: (empty)");
    }

    #[test]
    fn the_command_reads_its_arguments() {
        let ok = |line: &str| parse_command(line).unwrap().unwrap();
        assert_eq!(ok("origin inventory"), Command::Inventory(Inv::Show));
        assert_eq!(ok("origin inventory store"), Command::Inventory(Inv::Store(None)));
        assert_eq!(ok("origin inventory store 5"), Command::Inventory(Inv::Store(Some(5))));
        assert_eq!(ok("origin inventory take 3"), Command::Inventory(Inv::Take(2, None)));
        assert_eq!(ok("origin inventory take 9 12"), Command::Inventory(Inv::Take(8, Some(12))));
        for line in [
            "origin inventory take",
            "origin inventory take 0",
            "origin inventory take 10",
            "origin inventory take x",
            "origin inventory take 1 0",
            "origin inventory store 0",
            "origin inventory store -3",
            "origin inventory store 1 2",
            "origin inventory frob",
        ] {
            let parsed = parse_command(line).unwrap();
            assert!(parsed.is_err(), "{line}");
            assert!(parsed.unwrap_err().starts_with("Usage: /origin inventory"), "{line}");
        }
        // The old commands still read the same.
        assert_eq!(ok("origin get"), Command::Get);
        assert_eq!(ok("origin set merling"), Command::Set("origins:merling".to_owned()));
        assert_eq!(parse_command("tp 0 0 0"), None);
        assert_eq!(command_level(&Command::Inventory(Inv::Show)), 0);
    }

    #[test]
    fn the_owner_commands_and_answers_are_queued_once() {
        state::queue_owner_inventory(Inv::Store(Some(3)));
        state::queue_owner_inventory(Inv::Show);
        assert_eq!(state::take_owner_inventory(), vec![Inv::Store(Some(3)), Inv::Show]);
        assert!(state::take_owner_inventory().is_empty());
        state::push_owner_message("hello".to_owned());
        assert_eq!(state::take_owner_messages(), vec!["hello".to_owned()]);
        assert!(state::take_owner_messages().is_empty());
        state::queue_owner_pearl([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
        assert_eq!(state::take_owner_pearls(), vec![([1.0, 2.0, 3.0], [4.0, 5.0, 6.0])]);
        assert!(state::take_owner_pearls().is_empty());
        state::queue_damage_cause("minecraft:ender_pearl".to_owned());
        assert_eq!(state::take_damage_causes(), vec!["minecraft:ender_pearl".to_owned()]);
        assert!(state::take_damage_causes().is_empty());
    }

    #[test]
    fn it_is_shulks_and_marked_implemented() {
        assert!(IMPLEMENTED_POWERS.contains(&"shulker_inventory"));
        assert!(has_power("origins:shulk", "shulker_inventory"));
        assert!(!has_power("origins:human", "shulker_inventory"));
    }
}

#[cfg(test)]
mod light_armor_owner_tests {
    use super::*;

    #[test]
    fn the_four_armor_slots_have_their_item_slot_names() {
        assert_eq!(armor_slot_name("head"), Some("armor.head"));
        assert_eq!(armor_slot_name("chest"), Some("armor.chest"));
        assert_eq!(armor_slot_name("legs"), Some("armor.legs"));
        assert_eq!(armor_slot_name("feet"), Some("armor.feet"));
    }

    #[test]
    fn no_other_slot_is_one() {
        for slot in ["offhand", "mainhand", "body", "saddle", "", "Head", "armor.head"] {
            assert_eq!(armor_slot_name(slot), None, "{slot:?}");
        }
    }

    #[test]
    fn every_slot_that_can_be_forbidden_can_be_taken_off() {
        // The two functions must agree on which slots there are, or a forbidden piece would stay on.
        for slot in ["head", "chest", "legs", "feet"] {
            assert!(armor_slot_name(slot).is_some(), "{slot}");
        }
        assert!(armor_forbidden("origins:elytrian", "chest", "minecraft:netherite_chestplate"));
        assert!(!armor_forbidden("origins:elytrian", "chest", "minecraft:leather_chestplate"));
        assert!(!armor_forbidden("origins:human", "chest", "minecraft:netherite_chestplate"));
    }
}


#[cfg(test)]
mod shulker_screen_tests {
    use super::*;

    fn e(item: &str, n: u32, plain: bool) -> Option<(String, u32, bool)> {
        Some((item.to_owned(), n, plain))
    }

    #[test]
    fn plain_stacks_are_stored_in_the_slot_they_were_in() {
        let entries = vec![None, e("minecraft:stone", 64, true), None, e("minecraft:diamond", 3, true)];
        let (slots, refused) = shulker_after_menu(&entries);
        assert_eq!(slots.len(), SHULKER_SLOTS);
        assert_eq!(slots[1], Some(("minecraft:stone".to_owned(), 64)));
        assert_eq!(slots[3], Some(("minecraft:diamond".to_owned(), 3)));
        assert!(slots[0].is_none() && slots[2].is_none() && slots[4..].iter().all(Option::is_none));
        assert!(refused.is_empty());
    }

    #[test]
    fn a_stack_that_is_not_plain_goes_back_to_the_player() {
        let entries = vec![e("minecraft:diamond_pickaxe", 1, false), e("minecraft:stone", 5, true)];
        let (slots, refused) = shulker_after_menu(&entries);
        assert!(slots[0].is_none());
        assert_eq!(slots[1], Some(("minecraft:stone".to_owned(), 5)));
        assert_eq!(refused, vec![0]);
    }

    #[test]
    fn an_id_the_file_cannot_hold_or_a_zero_count_is_refused() {
        let entries = vec![e("minecraft:stone\n9999", 1, true), e("minecraft:stone", 0, true), e("", 1, true)];
        let (slots, refused) = shulker_after_menu(&entries);
        assert!(slots.iter().all(Option::is_none));
        assert_eq!(refused, vec![0, 1, 2]);
    }

    #[test]
    fn only_nine_slots_are_read_however_long_the_list() {
        let entries: Vec<_> = (0..20).map(|_| e("minecraft:stone", 1, true)).collect();
        let (slots, refused) = shulker_after_menu(&entries);
        assert_eq!(slots.iter().flatten().count(), SHULKER_SLOTS);
        assert!(refused.is_empty());
    }

    #[test]
    fn what_the_screen_saves_loads_back_the_same() {
        let entries = vec![e("minecraft:stone", 64, true), None, e("minecraft:oak_log", 7, true)];
        let (slots, _) = shulker_after_menu(&entries);
        assert_eq!(shulker_decode(&shulker_encode(&slots)), slots);
    }

    #[test]
    fn the_open_window_is_remembered_per_player_until_it_closes() {
        let (a, b) = (0x5C0_u128, 0x5C1_u128);
        assert_eq!(state::shulker_window(a), None);
        state::open_shulker_window(a, 7);
        assert_eq!(state::shulker_window(a), Some(7));
        assert_eq!(state::shulker_window(b), None);
        state::close_shulker_window(a);
        assert_eq!(state::shulker_window(a), None);
    }
}

#[cfg(test)]
mod part_24_tests {
    use super::*;

    #[test]
    fn the_arachnid_climbs_a_wall_it_has_run_into_while_the_toggle_is_on() {
        assert!(wall_climbing("origins:arachnid", true, true));
        assert!(!wall_climbing("origins:arachnid", false, true));
        assert!(!wall_climbing("origins:arachnid", true, false));
        assert!(!wall_climbing("origins:human", true, true));
        assert!(!wall_climbing("origins:feline", true, true));
    }

    #[test]
    fn the_climbing_toggle_starts_on_and_flips() {
        let start = state::climb_enabled();
        assert_eq!(state::toggle_climbing(), !start);
        assert_eq!(state::climb_enabled(), !start);
        assert_eq!(state::toggle_climbing(), start);
        assert_eq!(state::climb_enabled(), start);
    }

    #[test]
    fn bane_of_arthropods_is_two_and_a_half_a_level() {
        assert_eq!(bane_damage(0), 0.0);
        assert_eq!(bane_damage(1), 2.5);
        assert_eq!(bane_damage(5), 12.5);
    }

    #[test]
    fn only_an_arachnid_takes_it() {
        assert_eq!(arthropod_bonus("origins:arachnid", 3), 7.5);
        assert_eq!(arthropod_bonus("origins:arachnid", 0), 0.0);
        assert_eq!(arthropod_bonus("origins:human", 3), 0.0);
        assert_eq!(arthropod_bonus("origins:avian", 3), 0.0);
    }

    #[test]
    fn a_noted_blow_is_used_once_by_the_hit_it_belongs_to() {
        state::note_bane(11, 22, 4);
        assert_eq!(state::take_bane(11, 23), 0, "another target");
        assert_eq!(state::take_bane(12, 22), 0, "another attacker");
        assert_eq!(state::take_bane(11, 22), 4);
        assert_eq!(state::take_bane(11, 22), 0, "used up");
        state::note_bane(11, 22, 0);
        assert_eq!(state::take_bane(11, 22), 0, "a weapon without the enchantment notes nothing");
    }

    #[test]
    fn the_arachnid_is_listed_complete() {
        let arachnid = find("origins:arachnid").unwrap();
        for p in arachnid.2 {
            assert!(IMPLEMENTED_POWERS.contains(p), "{p}");
        }
    }
}

#[cfg(test)]
mod part_25_tests {
    use super::*;

    #[test]
    fn the_owner_guest_flag_is_set_and_cleared() {
        state::set_owner_is_guest(true);
        assert!(state::owner_is_guest());
        state::set_owner_is_guest(false);
        assert!(!state::owner_is_guest());
    }
}

#[cfg(test)]
mod merling_tests {
    use super::*;

    #[test]
    fn a_merling_takes_impalings_extra_damage_and_nobody_else_does() {
        assert_eq!(impaling_damage(0), 0.0);
        assert_eq!(impaling_damage(1), 2.5);
        assert_eq!(impaling_damage(5), 12.5);
        assert_eq!(aquatic_bonus("origins:merling", 3), 7.5);
        assert_eq!(aquatic_bonus("origins:merling", 0), 0.0);
        for origin in ["origins:human", "origins:arachnid", "origins:blazeborn", "origins:shulk"] {
            assert_eq!(aquatic_bonus(origin, 5), 0.0, "{origin}");
        }
    }

    #[test]
    fn a_blow_noted_for_impaling_is_taken_once_and_only_by_its_own_target() {
        state::note_impaling(41, 42, 3);
        assert_eq!(state::take_impaling(41, 99), 0, "another target");
        assert_eq!(state::take_impaling(40, 42), 0, "another attacker");
        assert_eq!(state::take_impaling(41, 42), 3);
        assert_eq!(state::take_impaling(41, 42), 0, "forgotten once taken");
        // A level of 0 notes nothing.
        state::note_impaling(41, 42, 0);
        assert_eq!(state::take_impaling(41, 42), 0);
    }

    #[test]
    fn impaling_and_bane_are_kept_apart() {
        state::note_bane(51, 52, 2);
        state::note_impaling(51, 52, 4);
        assert_eq!(state::take_impaling(51, 52), 4);
        assert_eq!(state::take_bane(51, 52), 2);
    }

    #[test]
    fn a_potion_gives_a_merling_sixty_air() {
        assert_eq!(air_after_potion("origins:merling", 0), Some(60));
        assert_eq!(air_after_potion("origins:merling", 100), Some(160));
        // Capped at the most, and never lowered.
        assert_eq!(air_after_potion("origins:merling", 280), Some(300));
        assert_eq!(air_after_potion("origins:merling", 300), Some(300));
        assert_eq!(air_after_potion("origins:merling", 305), Some(305));
        // Negative air (drowning) is lifted by 60 too.
        assert_eq!(air_after_potion("origins:merling", -20), Some(40));
        for origin in ["origins:human", "origins:enderian", "origins:avian"] {
            assert_eq!(air_after_potion(origin, 0), None, "{origin}");
        }
    }

    #[test]
    fn a_merling_floats_only_while_in_water() {
        assert!(floats_in_water("origins:merling", true));
        assert!(!floats_in_water("origins:merling", false));
        for origin in ["origins:human", "origins:avian", "origins:blazeborn"] {
            assert!(!floats_in_water(origin, true), "{origin}");
        }
    }

    #[test]
    fn a_conduit_reaches_sixteen_blocks_for_each_seven_frames() {
        // 16 frame blocks: 16 / 7 = 2, a reach of 32.
        assert!(conduit_in_range(16, [0.5, 0.0, 0.5], [0, 0, 31]));
        assert!(!conduit_in_range(16, [0.5, 0.0, 0.5], [0, 0, 32]));
        // Squared, over all three axes.
        assert!(conduit_in_range(16, [0.0, 0.0, 0.0], [18, 18, 18])); // 972 < 1024
        assert!(!conduit_in_range(16, [0.0, 0.0, 0.0], [19, 19, 19])); // 1083
        // The full 42 blocks: 6 * 16 = 96.
        assert!(conduit_in_range(42, [0.0, 0.0, 0.0], [0, 95, 0]));
        assert!(!conduit_in_range(42, [0.0, 0.0, 0.0], [0, 96, 0]));
        // Fewer than 7 frames reach nowhere (the conduit needs 16 to work at all).
        assert!(!conduit_in_range(6, [0.0, 0.0, 0.0], [0, 0, 0]));
        // A negative coordinate takes the block it is in.
        assert!(conduit_in_range(16, [-0.5, 0.0, 0.0], [-1, 0, 0]));
    }

    #[test]
    fn all_four_are_merling_powers_and_marked_implemented() {
        for power in ["like_water", "aquatic", "conduit_power_on_land", "air_from_potions"] {
            assert!(IMPLEMENTED_POWERS.contains(&power), "{power}");
            assert!(has_power("origins:merling", power), "{power}");
        }
        // And a Merling has every power of its own done.
        assert!(
            ORIGINS
                .iter()
                .find(|(id, _, _)| *id == "origins:merling")
                .is_some_and(|(_, _, powers)| powers.iter().all(|p| IMPLEMENTED_POWERS.contains(p)))
        );
    }
}


#[cfg(test)]
mod part_27_tests {
    use super::*;

    #[test]
    fn the_owners_entity_id_is_kept_once_told() {
        state::set_owner_entity(4242);
        assert_eq!(state::owner_entity(), Some(4242));
    }

    #[test]
    fn an_impaling_blow_noted_for_an_owner_entity_is_used_by_its_own_hit() {
        state::set_owner_entity(77);
        let attacker = state::owner_entity().unwrap();
        state::note_impaling(attacker, 5, 3);
        assert_eq!(state::take_impaling(attacker, 5), 3);
        assert_eq!(state::take_impaling(attacker, 5), 0);
    }
}

#[cfg(test)]
mod part_28_tests {
    use super::*;

    #[test]
    fn only_a_feline_has_the_marks() {
        assert_eq!(marks_of("origins:feline"), MARK_SCARE | MARK_VELVET);
        for o in ORIGINS.iter().filter(|o| o.0 != "origins:feline") {
            assert_eq!(marks_of(o.0), 0, "{}", o.0);
        }
    }

    #[test]
    fn a_marked_player_is_found_where_they_stand_and_forgotten_when_they_lose_it() {
        state::mark_player(0xfe11, [100.0, 64.0, 100.0], MARK_SCARE);
        assert!(state::marked_near([100.5, 64.0, 100.5], MARK_SCARE));
        assert!(!state::marked_near([100.5, 64.0, 100.5], MARK_VELVET), "only the power that was marked");
        assert!(!state::marked_near([103.0, 64.0, 100.0], MARK_SCARE), "too far");
        assert!(!state::marked_near([100.0, 70.0, 100.0], MARK_SCARE), "too far up");
        state::mark_player(0xfe11, [100.0, 64.0, 100.0], 0);
        assert!(!state::marked_near([100.0, 64.0, 100.0], MARK_SCARE));
    }

    #[test]
    fn moving_replaces_the_old_place() {
        state::mark_player(0xfe12, [10.0, 64.0, 10.0], MARK_VELVET);
        state::mark_player(0xfe12, [50.0, 64.0, 50.0], MARK_VELVET);
        assert!(!state::marked_near([10.0, 64.0, 10.0], MARK_VELVET));
        assert!(state::marked_near([50.0, 64.0, 50.0], MARK_VELVET));
        state::mark_player(0xfe12, [50.0, 64.0, 50.0], 0);
    }

    #[test]
    fn the_feline_is_listed_complete() {
        let feline = find("origins:feline").unwrap();
        for p in feline.2 {
            assert!(IMPLEMENTED_POWERS.contains(p), "{p}");
        }
    }
}

#[cfg(test)]
mod phantom_tests {
    use super::*;

    const PH: Option<&str> = Some("origins:phantom");

    #[test]
    fn only_a_phantom_can_phantomize() {
        assert_eq!(phantomize_toggle(Some("origins:human"), 20, false), Err("Only a Phantom can phantomize."));
        assert_eq!(phantomize_toggle(None, 20, false), Err("Only a Phantom can phantomize."));
    }

    #[test]
    fn the_form_needs_food_above_six_to_start_and_turning_off_always_works() {
        assert_eq!(phantomize_toggle(PH, 7, false), Ok(true));
        assert_eq!(phantomize_toggle(PH, 6, false), Err("You are too hungry to phantomize."));
        assert_eq!(phantomize_toggle(PH, 0, true), Ok(false));
        assert_eq!(phantomize_toggle(PH, 20, true), Ok(false));
        assert!(phantom_food_holds(7) && !phantom_food_holds(6));
    }

    #[test]
    fn a_phantomized_phantom_gets_invisibility_hunger_and_the_cue() {
        let c = phantom_commands(PH, "Alex", true);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0], "effect give Alex minecraft:invisibility 2 0 true");
        assert_eq!(c[1], "effect give Alex minecraft:hunger 2 7 true");
        assert_eq!(c[2], "title Alex actionbar {\"text\":\"Phantom form\",\"color\":\"green\"}");
        // the owner's own pass runs as themselves
        assert!(phantom_commands(PH, "@s", true).iter().all(|l| l.contains(" @s ")));
    }

    #[test]
    fn nothing_when_not_phantomized_not_a_phantom_or_an_odd_name() {
        assert!(phantom_commands(PH, "Alex", false).is_empty());
        assert!(phantom_commands(Some("origins:human"), "Alex", true).is_empty());
        assert!(phantom_commands(None, "Alex", true).is_empty());
        assert!(phantom_commands(PH, "Al ex; stop", true).is_empty());
    }

    #[test]
    fn the_command_parses_and_is_listed() {
        assert_eq!(parse_command("origin phantomize"), Some(Ok(Command::Phantomize)));
        assert!(matches!(parse_command("origin phantomize now"), Some(Err(_))));
        assert!(COMMAND_USAGES.contains(&("origin phantomize", 0)));
        assert_eq!(run_command(PH, &Command::Phantomize), (Vec::new(), None));
    }

    #[test]
    fn the_form_and_the_food_are_remembered_per_player() {
        let (a, b) = (0xFA17_u128, 0xFA18_u128);
        assert!(!state::is_phantomized(a));
        state::set_phantomized(a, true);
        assert!(state::is_phantomized(a) && !state::is_phantomized(b));
        state::set_phantomized(a, false);
        assert!(!state::is_phantomized(a));
        assert_eq!(state::food_of(b), 20);
        state::note_food(b, 5);
        assert_eq!(state::food_of(b), 5);
    }

    #[test]
    fn the_seven_powers_are_listed_as_done() {
        for p in [
            "phantomize", "invisibility", "hunger_over_time", "phantomize_overlay",
            "translucent", "phasing", "burn_in_daylight",
        ] {
            assert!(IMPLEMENTED_POWERS.contains(&p), "{p}");
            assert!(has_power("origins:phantom", p), "{p}");
        }
    }

    #[test]
    fn phasing_only_works_for_a_phantomized_phantom() {
        // The down condition is enforced where the vertical movement is resolved, not here.
        assert!(phasing_active(PH, true, false, false));
        assert!(phasing_active(PH, true, true, false));
        assert!(phasing_active(PH, true, true, true));
        assert!(!phasing_active(PH, false, false, false));
        assert!(!phasing_active(Some("origins:human"), true, false, false));
        assert!(!phasing_active(None, true, false, false));
    }

    #[test]
    fn translucency_dims_the_body_colour_without_hiding_it() {
        assert_eq!(translucent_color(0xFFFF_FFFF, false), 0xFFFF_FFFF);
        assert_eq!(translucent_color(0xFFFF_FFFF, true), 0x66FF_FFFF);
        // A spectator is already more transparent; do not make it more opaque.
        assert_eq!(translucent_color(0x26FF_FFFF, true), 0x26FF_FFFF);
    }

    #[test]
    fn daylight_burns_only_an_unhidden_phantom_outside_at_day() {
        let ph = Some("origins:phantom");
        assert_eq!(
            daylight_damage_command(ph, "Alex", 6_000, 15, false, "minecraft:overworld").as_deref(),
            Some("damage Alex 2 minecraft:magic")
        );
        // Night, shelter, another dimension, phantom form (invisible), and another origin are all safe.
        assert!(daylight_damage_command(ph, "Alex", 13_000, 15, false, "minecraft:overworld").is_none());
        assert!(daylight_damage_command(ph, "Alex", 6_000, 14, false, "minecraft:overworld").is_none());
        assert!(daylight_damage_command(ph, "Alex", 6_000, 15, false, "minecraft:the_nether").is_none());
        assert!(daylight_damage_command(ph, "Alex", 6_000, 15, true, "minecraft:overworld").is_none());
        assert!(daylight_damage_command(Some("origins:human"), "Alex", 6_000, 15, false, "minecraft:overworld").is_none());
        // It also wraps around the clock rather than depending on how long the world has run.
        assert!(is_daylight(30_000));
        assert!(!is_daylight(13_000));
    }
}

#[cfg(test)]
mod owner_uuid_tests {
    use super::*;

    #[test]
    fn the_owners_zero_is_their_real_uuid_when_they_are_on_the_servers_list() {
        assert_eq!(guest_uuid(0, Some(0xABC), &[0x1, 0xABC]), 0xABC);
    }

    #[test]
    fn it_stays_zero_when_they_are_not_on_the_list_or_there_is_no_owner() {
        assert_eq!(guest_uuid(0, Some(0xABC), &[0x1]), 0);
        assert_eq!(guest_uuid(0, None, &[0x1, 0xABC]), 0);
    }

    #[test]
    fn any_other_id_is_left_alone() {
        assert_eq!(guest_uuid(0x77, Some(0xABC), &[0xABC, 0x77]), 0x77);
    }
}
