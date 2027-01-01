// Construction Sticks for Horizon — the placement planner (pure).
//
// Ported from Construction Sticks 1.5.0 (Mrbysco/ConstructionSticks, MIT) for
// Minecraft 1.21.1 NeoForge. The upstream source was read for behaviour only;
// this is a clean-room Rust rewrite.
//
// Slice 1 (construction): a stick clicked on a block fills the plane of the
// clicked face with copies of the clicked block, growing outward from the
// clicked position, bounded by the tier's block limit and the player's supply.
// Each placed block consumes one item of the clicked block's kind and wears the
// stick by one. Angel/destruction/replacement modes, upgrades and the options
// screen are later slices (see notes.md).
//
// This file is pure logic so it compiles and unit-tests as the crate's
// standalone library; the game-side glue lives in the bundle's support module.

pub const WOODEN_STICK: &str = "constructionstick:wooden_stick";
pub const COPPER_STICK: &str = "constructionstick:copper_stick";
pub const IRON_STICK: &str = "constructionstick:iron_stick";
pub const DIAMOND_STICK: &str = "constructionstick:diamond_stick";
pub const NETHERITE_STICK: &str = "constructionstick:netherite_stick";

/// One stick tier: how many blocks one use may place (or remove, for the
/// destruction action), its durability, the angel action's reach and the
/// battery upgrade's energy storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stick {
    pub limit: u32,
    pub durability: u32,
    /// The most blocks one destruction use may remove
    /// (`ConstructionConfig` `destruction`: 1/3/9/25/81).
    pub destruction: u32,
    /// How many cells the angel action may step through one use
    /// (`ConstructionConfig` `angel`: 1/2/4/8/16).
    pub angel: u32,
    /// The battery upgrade's energy storage
    /// (`ConstructionConfig` `batteryStorage`: 5k/10k/25k/100k/200k).
    pub battery: u32,
    /// The energy one placed block costs with the battery upgrade
    /// (`ConstructionConfig` `batteryUsage`, 10 by default).
    pub battery_usage: u32,
}

/// The five sticks in tier order.
pub const STICK_IDS: [&str; 5] = [
    WOODEN_STICK,
    COPPER_STICK,
    IRON_STICK,
    DIAMOND_STICK,
    NETHERITE_STICK,
];

/// The five tiers' upstream defaults in [`STICK_IDS`] order:
/// (limit, durability, destruction, angel, battery storage).
const DEFAULT_TIERS: [(u32, u32, u32, u32, u32); 5] = [
    (3, 59, 1, 1, 5_000),
    (9, 131, 3, 2, 10_000),
    (27, 250, 9, 4, 25_000),
    (128, 1_561, 25, 8, 100_000),
    (1024, 2_031, 81, 16, 200_000),
];

/// The tier of a held stack by item id, at upstream's default config.
pub fn stick_for(item: &str) -> Option<Stick> {
    let index = STICK_IDS.iter().position(|id| *id == item)?;
    let (limit, durability, destruction, angel, battery) = DEFAULT_TIERS[index];
    Some(Stick {
        limit,
        durability,
        destruction,
        angel,
        battery,
        battery_usage: BATTERY_USAGE,
    })
}

/// Upstream's `ConstructionConfig` values: the tiers, the similar-block
/// groups, the range, the angel's fall guard and the block-entity list. The
/// glue reads them from the port's config file; [`Config::default`] is
/// upstream's default file, so an absent or damaged file changes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// `misc.MaxRange`: the placement distance in x/z (`0` = unlimited).
    pub max_range: u32,
    /// `misc.UndoHistory`: operations the undo keeps.
    pub undo_history: u32,
    /// `misc.AngelFalling`: the angel air path ignores the fall guard.
    pub angel_falling: bool,
    /// `blockentity.BEWhitelist`: whether [`Config::be_list`] is a whitelist.
    pub be_whitelist: bool,
    /// `blockentity.BEList`: block ids or mod id namespaces.
    pub be_list: Vec<String>,
    /// `misc.SimilarBlocks`: each entry one `;`-separated group.
    similar_groups: Vec<Vec<String>>,
    /// The five tiers in [`STICK_IDS`] order.
    tiers: [Stick; 5],
}

impl Default for Config {
    fn default() -> Self {
        let tiers = std::array::from_fn(|index| {
            let (limit, durability, destruction, angel, battery) = DEFAULT_TIERS[index];
            Stick {
                limit,
                durability,
                destruction,
                angel,
                battery,
                battery_usage: BATTERY_USAGE,
            }
        });
        Self {
            max_range: 100,
            undo_history: 3,
            angel_falling: false,
            be_whitelist: false,
            be_list: vec![
                "chiselsandbits".to_owned(),
                "mekanism".to_owned(),
                "waystones".to_owned(),
            ],
            similar_groups: default_similar_groups(),
            tiers,
        }
    }
}

impl Config {
    /// The similar-block groups: within a group the ids are interchangeable
    /// for support matching and for the supply pool.
    pub fn similar_groups(&self) -> &[Vec<String>] {
        &self.similar_groups
    }

    /// The tier of a held stack by item id, from the config.
    pub fn stick(&self, item: &str) -> Option<Stick> {
        let index = STICK_IDS.iter().position(|id| *id == item)?;
        Some(self.tiers[index])
    }

    /// Apply one `section.key = value` line; an unusable value keeps the
    /// current one.
    fn apply(&mut self, section: &str, key: &str, value: &str) {
        match (section, key) {
            ("misc", "MaxRange") => self.max_range = integer(value).unwrap_or(self.max_range),
            ("misc", "UndoHistory") => {
                self.undo_history = integer(value).unwrap_or(self.undo_history)
            }
            ("misc", "AngelFalling") => {
                self.angel_falling = boolean(value).unwrap_or(self.angel_falling);
            }
            ("misc", "SimilarBlocks") => {
                if let Some(entries) = string_list(value) {
                    self.similar_groups = entries
                        .iter()
                        .map(|entry| {
                            entry
                                .split(';')
                                .map(str::trim)
                                .filter(|id| !id.is_empty())
                                .map(str::to_owned)
                                .collect::<Vec<_>>()
                        })
                        .filter(|group| !group.is_empty())
                        .collect();
                }
            }
            ("blockentity", "BEList") => {
                if let Some(entries) = string_list(value) {
                    self.be_list = entries;
                }
            }
            ("blockentity", "BEWhitelist") => {
                self.be_whitelist = boolean(value).unwrap_or(self.be_whitelist);
            }
            (tier, key) => {
                let tier = tier.strip_prefix("constructionstick:").unwrap_or(tier);
                let Some(index) = STICK_IDS
                    .iter()
                    .position(|id| id.strip_prefix("constructionstick:") == Some(tier))
                else {
                    return;
                };
                let stick = &mut self.tiers[index];
                let (field, value) = match key {
                    "durability" => (&mut stick.durability, integer(value)),
                    "batteryStorage" => (&mut stick.battery, integer(value)),
                    "batteryUsage" => (&mut stick.battery_usage, integer(value)),
                    "limit" => (&mut stick.limit, integer(value)),
                    "angel" => (&mut stick.angel, integer(value)),
                    "destruction" => (&mut stick.destruction, integer(value)),
                    _ => return,
                };
                if let Some(value) = value {
                    *field = value;
                }
            }
        }
    }
}

/// The config file's values over upstream's defaults, parsed from its TOML
/// text: sections, `key = value`, integers, booleans and string lists (one line
/// or several). A line the parser does not understand is ignored, so a missing
/// or damaged key keeps the default.
pub fn parse_config(text: &str) -> Config {
    let mut config = Config::default();
    let mut section = String::new();
    let mut lines = text.lines();
    while let Some(raw) = lines.next() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section.clear();
            section.push_str(name.trim());
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let mut value = value.trim().to_owned();
        if value.starts_with('[') {
            while !array_closed(&value) {
                let Some(next) = lines.next() else {
                    break;
                };
                value.push(' ');
                value.push_str(strip_comment(next).trim());
            }
        }
        config.apply(&section, key.trim(), &value);
    }
    config
}

/// The line without its `#` comment; a `#` inside a quoted string stays.
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (index, ch) in line.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..index],
            _ => {}
        }
    }
    line
}

/// Whether every `[` of a value has its `]` (a multi-line list is complete).
fn array_closed(value: &str) -> bool {
    let mut depth = 0i32;
    let mut quoted = false;
    for ch in value.chars() {
        match ch {
            '"' => quoted = !quoted,
            '[' if !quoted => depth += 1,
            ']' if !quoted => depth -= 1,
            _ => {}
        }
    }
    depth <= 0
}

/// An unsigned integer value, when the text is one.
fn integer(value: &str) -> Option<u32> {
    value.trim().parse().ok()
}

/// A TOML boolean value, when the text is one.
fn boolean(value: &str) -> Option<bool> {
    match value.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// The quoted strings of a `["a", "b"]` value.
fn string_list(value: &str) -> Option<Vec<String>> {
    let inner = value.trim().strip_prefix('[')?.strip_suffix(']')?;
    let mut out = Vec::new();
    for part in inner.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        out.push(part.strip_prefix('"')?.strip_suffix('"')?.to_owned());
    }
    Some(out)
}

/// The upgrade ids a stick's `constructionstick:upgrades` component names.
/// Upstream installs one component per template (`angel`, `destruction`,
/// `replacement`, `unbreakable`, `battery_enabled`) and keeps the active one in
/// `constructionstick:selected`; the port carries one ordered list, first entry
/// selected (the write side is blocked at this pin, so the layout is internal).
pub const DEFAULT_UPGRADE: &str = "constructionstick:default";
pub const DESTRUCTION_UPGRADE: &str = "constructionstick:destruction";
/// The angel upgrade: place on the far side of the row the player looks at.
pub const ANGEL_UPGRADE: &str = "constructionstick:angel";
/// The replacement upgrade: swap the clicked plane's matching blocks for the
/// off-hand block.
pub const REPLACEMENT_UPGRADE: &str = "constructionstick:replacement";
/// The battery upgrade (`ItemBatteryTemplate`): spend energy instead of
/// durability, one block per [`BATTERY_USAGE`] energy.
pub const BATTERY_UPGRADE: &str = "constructionstick:battery";
/// The energy one placed block costs (`ConstructionConfig` `batteryUsage`, 10).
pub const BATTERY_USAGE: u32 = 10;

/// Whether an upgrade list installs the battery (`BATTERY_ENABLED` upstream).
pub fn has_battery(upgrades: &[&str]) -> bool {
    upgrades.contains(&BATTERY_UPGRADE)
}

/// The unbreakable upgrade (`ItemUnbreakableTemplate`): the stick never wears
/// and its remaining durability is unlimited (`ItemStickBasic
/// .remainingDurability` answers `Integer.MAX_VALUE` for it).
pub const UNBREAKABLE_UPGRADE: &str = "constructionstick:unbreakable";

/// Whether an upgrade list installs the unbreakable upgrade.
pub fn has_unbreakable(upgrades: &[&str]) -> bool {
    upgrades.contains(&UNBREAKABLE_UPGRADE)
}

/// Upstream's mutually incompatible special upgrades: the battery template
/// names the unbreakable one and vice versa (`ItemBatteryTemplate
/// .incompatibleWith`, `ItemUnbreakableTemplate.incompatibleWith`), so neither
/// may be installed on a stick already carrying the other.
pub fn upgrades_incompatible(installed: &[&str], incoming: &[&str]) -> bool {
    let has = |ids: &[&str], want: &str| ids.contains(&want);
    (has(incoming, UNBREAKABLE_UPGRADE) && has(installed, BATTERY_UPGRADE))
        || (has(incoming, BATTERY_UPGRADE) && has(installed, UNBREAKABLE_UPGRADE))
}

/// Which pool caps a stick's uses, in `ItemStickBasic.remainingDurability`'s
/// read order: the unbreakable upgrade answers unlimited first, then a battery
/// stick spends energy, then an ordinary stick its durability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsePool {
    /// The unbreakable upgrade: no cap (upstream `Integer.MAX_VALUE`).
    Unlimited,
    /// The battery upgrade: `energy / usage` blocks.
    Energy,
    /// The ordinary stick: its remaining durability.
    Durability,
}

/// The pool that caps a stick's uses for its upgrade list.
pub fn use_pool(upgrades: &[&str]) -> UsePool {
    if has_unbreakable(upgrades) {
        UsePool::Unlimited
    } else if has_battery(upgrades) {
        UsePool::Energy
    } else {
        UsePool::Durability
    }
}

/// How many blocks a battery holding `energy` can still place:
/// `ItemStickBasic.remainingDurability`, `energy / usage`.
pub fn battery_blocks(energy: u32, usage: u32) -> u32 {
    energy.checked_div(usage).unwrap_or(0)
}

/// The action one use runs (upstream `IStickTemplate.getStickAction`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StickAction {
    /// Place blocks (the default upgrade).
    #[default]
    Construction,
    /// Remove matching blocks on the clicked plane, voiding them.
    Destruction,
    /// Place one block on the far side of the clicked row.
    Angel,
    /// Swap matching blocks on the clicked plane for the off-hand block.
    Replacement,
}

/// The action a stick's upgrade list selects: the list holds the installed
/// upgrades in selection order and its first entry is the active one. An
/// absent, empty or unknown first entry runs construction.
pub fn action_of(upgrades: &[&str]) -> StickAction {
    match upgrades.first() {
        Some(&DESTRUCTION_UPGRADE) => StickAction::Destruction,
        Some(&ANGEL_UPGRADE) => StickAction::Angel,
        Some(&REPLACEMENT_UPGRADE) => StickAction::Replacement,
        _ => StickAction::Construction,
    }
}

/// The next active upgrade of a stick's upgrade list, as upstream's
/// `StickUpgradesSelectable.next` cycles the selected entry: the list holds
/// the installed upgrades in selection order and its first entry is active
/// ([`action_of`]), so the cycle rotates it (the first entry moves to the
/// end). A list with fewer than two entries has nothing to cycle to and is
/// returned unchanged.
pub fn next_upgrade<'a>(upgrades: &[&'a str]) -> Vec<&'a str> {
    match upgrades.split_first() {
        Some((first, rest)) if !rest.is_empty() => rest.iter().copied().chain([*first]).collect(),
        _ => upgrades.to_vec(),
    }
}

/// The block a state's text names, without its properties.
pub fn block_of(state: &str) -> &str {
    state.split_once('[').map_or(state, |(block, _)| block)
}

/// Whether a state is one half of a block that stands in two cells (doors, beds,
/// tall plants). Stairs, slabs and trapdoors say `top` and `bottom`.
pub fn is_two_part(state: &str) -> bool {
    ["half=lower", "half=upper", "part=head", "part=foot"]
        .iter()
        .any(|part| state.contains(part))
}

/// One cell a stick job changed, as the undo history keeps it: where, what
/// stood there before the job wrote, what the job wrote, and the item one copy
/// of the write cost (given back when the job is undone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndoCell {
    pub pos: [i32; 3],
    pub before: String,
    pub after: String,
    pub cost: Option<String>,
}

/// One job's journal: the dimension it ran in and the cells it changed, in
/// write order (upstream `UndoHistory.HistoryEntry`: its snapshot list and
/// level).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UndoJob {
    /// The dimension the job wrote in; an undo elsewhere is refused.
    pub dimension: String,
    /// The changed cells, in the order the job wrote them.
    pub cells: Vec<UndoCell>,
    /// Whether the restore needs the world's guard (upstream
    /// `DestroySnapshot.canRestore`); a placement job's snapshots are always
    /// restorable (`PlaceSnapshot.canRestore` is `true`).
    pub guarded: bool,
}

impl UndoJob {
    /// An empty journal for a job running in `dimension`.
    pub fn new(dimension: &str) -> Self {
        Self {
            dimension: dimension.to_owned(),
            cells: Vec::new(),
            guarded: false,
        }
    }

    /// An empty journal whose restores check the world first (a destruction
    /// job: the removed block goes back only where it still may).
    pub fn guarded(dimension: &str) -> Self {
        Self {
            guarded: true,
            ..Self::new(dimension)
        }
    }

    /// Whether the undo checks the world before each restore.
    pub fn is_guarded(&self) -> bool {
        self.guarded
    }

    /// Record one cell the job changed.
    pub fn record(&mut self, cell: UndoCell) {
        self.cells.push(cell);
    }

    /// Whether the job changed nothing (nothing to undo).
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// The number of changed cells.
    pub fn len(&self) -> usize {
        self.cells.len()
    }
}

/// One write an undo makes: put `state` back at `pos` and give `cost` back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndoStep {
    pub pos: [i32; 3],
    pub state: String,
    pub cost: Option<String>,
}

impl UndoStep {
    /// The step that reverts one changed cell.
    fn of(cell: &UndoCell) -> Self {
        Self {
            pos: cell.pos,
            state: cell.before.clone(),
            cost: cell.cost.clone(),
        }
    }
}

/// Whether a cell's write changed the state: only those have something to
/// restore (a write that left the same state is skipped).
fn reverts(cell: &UndoCell) -> bool {
    cell.before != cell.after
}

/// The steps that revert `job`: its cells in reverse write order, each putting
/// back the state before the write and returning what it cost (upstream
/// `UndoHistory.HistoryEntry.undo`). A cell whose write left the state
/// unchanged has nothing to restore and is skipped.
pub fn undo_journal(job: &UndoJob) -> Vec<UndoStep> {
    job.cells
        .iter()
        .rev()
        .filter(|cell| reverts(cell))
        .map(UndoStep::of)
        .collect()
}

/// What an undo's restore reads from the world for one cell (the world queries
/// of upstream `ISnapshot.canRestore`).
pub trait RestoreWorld {
    /// Whether the cell is inside the level and observable
    /// (`Level.isInWorldBounds` plus a loaded chunk).
    fn in_world(&mut self, pos: [i32; 3]) -> bool;
    /// Whether the player may interact at the cell (`Level.mayInteract`:
    /// spawn protection and the world border).
    fn may_interact(&mut self, pos: [i32; 3]) -> bool;
    /// Whether the cell is empty or holds a replaceable state.
    fn clear(&mut self, pos: [i32; 3]) -> bool;
    /// Whether a living entity collides with `state` put back at `pos`.
    fn obstructed(&mut self, pos: [i32; 3], state: &str) -> bool;
}

/// Whether one cell of an undo may be restored now (upstream
/// `DestroySnapshot.canRestore`): the cell is in the world and the player may
/// interact there; a creative player ignores the rest; a survival player also
/// needs the cell empty or replaceable, with no living entity colliding with
/// the block being put back.
pub fn can_restore(
    world: &mut impl RestoreWorld,
    pos: [i32; 3],
    state: &str,
    creative: bool,
) -> bool {
    if !world.in_world(pos) || !world.may_interact(pos) {
        return false;
    }
    if creative {
        return true;
    }
    world.clear(pos) && !world.obstructed(pos, state)
}

/// One job's undo after the world's guard: the steps that may run now, newest
/// first, and the refused cells kept for a later undo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UndoAttempt {
    /// The restores to run now, newest first.
    pub steps: Vec<UndoStep>,
    /// The cells the world refused, in their original order.
    pub kept: Vec<UndoCell>,
}

impl UndoAttempt {
    /// Whether every changed cell was restored (the history entry can go).
    pub fn complete(&self) -> bool {
        self.kept.is_empty()
    }
}

/// The steps of `job` the world allows to be restored now, newest first, and
/// the cells it refuses, kept for a later undo (upstream checks
/// `ISnapshot.canRestore` before restoring; the port restores the cells that
/// pass and keeps the rest, so a blocked cell never loses the history entry).
/// Only a guarded job (destruction) asks the world; a placement job's undo
/// always runs (`PlaceSnapshot.canRestore` is `true`).
pub fn undo_attempt(world: &mut impl RestoreWorld, job: &UndoJob, creative: bool) -> UndoAttempt {
    let mut attempt = UndoAttempt::default();
    for cell in job.cells.iter().rev().filter(|cell| reverts(cell)) {
        if !job.guarded || can_restore(world, cell.pos, &cell.before, creative) {
            attempt.steps.push(UndoStep::of(cell));
        } else {
            attempt.kept.push(cell.clone());
        }
    }
    attempt.kept.reverse();
    attempt
}

/// A player's undo history: the last `misc.UndoHistory` jobs, newest last
/// (upstream `UndoHistory`'s per-UUID `PlayerEntry`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UndoHistory {
    jobs: Vec<UndoJob>,
}

impl UndoHistory {
    /// The recorded jobs, oldest first.
    pub fn jobs(&self) -> &[UndoJob] {
        &self.jobs
    }

    /// Rebuild a history from saved jobs (the attachment's decode).
    pub fn from_jobs(jobs: Vec<UndoJob>) -> Self {
        Self { jobs }
    }

    /// Record one finished job, keeping the newest `cap` (upstream
    /// `UndoHistory.add`'s `while (list.size() > UNDO_HISTORY)`). An empty job,
    /// or a cap of 0, records nothing; true when the job is now in the history.
    pub fn record(&mut self, job: UndoJob, cap: u32) -> bool {
        if job.is_empty() || cap == 0 {
            return false;
        }
        self.jobs.push(job);
        let cap = usize::try_from(cap).unwrap_or(usize::MAX);
        if self.jobs.len() > cap {
            let excess = self.jobs.len() - cap;
            self.jobs.drain(..excess);
        }
        true
    }

    /// The newest job, still in the history.
    pub fn last(&self) -> Option<&UndoJob> {
        self.jobs.last()
    }

    /// Take the newest job out of the history (an undo that restored it).
    pub fn remove_last(&mut self) -> Option<UndoJob> {
        self.jobs.pop()
    }

    /// Settle the newest job after a guarded undo: the cells it refused stay
    /// recorded for a later undo, an empty list removes the entry. Returns
    /// whether the entry is still recorded.
    pub fn settle_last(&mut self, kept: Vec<UndoCell>) -> bool {
        let Some(job) = self.jobs.last_mut() else {
            return false;
        };
        job.cells = kept;
        if job.cells.is_empty() {
            self.jobs.pop();
            false
        } else {
            true
        }
    }

    /// How many jobs the history keeps.
    pub fn len(&self) -> usize {
        self.jobs.len()
    }

    /// Whether no job is recorded.
    pub fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }
}

/// The smithing menu's input slots, in menu order (`SmithingMenu`): the
/// template, the base and the addition. The result is slot 3.
pub const SMITHING_TEMPLATE_SLOT: usize = 0;
pub const SMITHING_BASE_SLOT: usize = 1;
pub const SMITHING_ADDITION_SLOT: usize = 2;
pub const SMITHING_RESULT_SLOT: usize = 3;

/// Whether the port's smithing rule refuses putting a stack carrying
/// `stack_upgrades` into smithing input `slot` while the base slot carries
/// `base_upgrades`.
///
/// Upstream's `SmithingApplyUpgradeRecipe.matches` refuses a stick that
/// already carries the template's upgrade component, an incompatible pair and
/// a stick that is not upgradeable. The port's carried recipes are vanilla
/// smithing transforms (the pin never matches a mod-owned recipe type in the
/// smithing table), and a transform's static result component replaces the
/// whole `upgrades` list, so a base carrying any upgrade is refused instead of
/// silently losing it. The result slot and the player's inventory are never
/// refused by this rule.
pub fn smithing_input_refused(
    slot: usize,
    stack_upgrades: &[&str],
    base_upgrades: &[&str],
) -> bool {
    match slot {
        SMITHING_BASE_SLOT => !stack_upgrades.is_empty(),
        SMITHING_TEMPLATE_SLOT | SMITHING_ADDITION_SLOT => !base_upgrades.is_empty(),
        _ => false,
    }
}

/// What the planner reads from the world.
pub trait World {
    /// The block at `pos`, by name; None when it is not observable (unloaded,
    /// out of bounds).
    fn block(&mut self, pos: [i32; 3]) -> Option<String>;
    /// Whether a block may be placed at `pos`: air (or a replaceable block)
    /// with no living entity in the way. The glue decides.
    fn can_place(&mut self, pos: [i32; 3]) -> bool;
    /// Whether two ids are in one similar group. Upstream's default groups
    /// here; a world backed by the config file overrides it with the read ones.
    fn similar(&mut self, a: &str, b: &str) -> bool {
        is_similar(a, b)
    }
}

/// The durability a stick has left: its `max_damage` minus the damage it carries.
/// A stack with no durability (no `max_damage`, or a max of 0) reports
/// [`u32::MAX`], so it never caps a use.
pub fn remaining_durability(max_damage: Option<u32>, damage: u32) -> u32 {
    match max_damage {
        Some(max) if max > 0 => max.saturating_sub(damage),
        _ => u32::MAX,
    }
}

/// How a use is paid for. A creative player places without items and without
/// durability, so the supply does not cap the job; the remaining durability still
/// does (upstream's `StickJob.java:71` and `StickJob.doIt`, `:88-111`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payment {
    Survival,
    Creative,
}

/// The most cells one use may place: the tier's action limit, the stick's remaining
/// durability and — in survival — the player's supply.
pub fn use_limit(action_limit: u32, payment: Payment, remaining: u32, supply: u32) -> u32 {
    let cells = action_limit.min(remaining);
    match payment {
        Payment::Survival => cells.min(supply),
        Payment::Creative => cells,
    }
}

/// The most blocks one destruction use may remove: the tier's destruction limit
/// capped by the stick's remaining durability (upstream `StickJob.getSnapshots`
/// for a destruction action; it needs no item supply, so only these two cap it).
pub fn destroy_limit(action_limit: u32, remaining: u32) -> u32 {
    action_limit.min(remaining)
}

/// How many cells one angel use may step through: the tier's angel range capped
/// by the stick's remaining durability (upstream `StickJob.getSnapshots` passes
/// `min(remaining durability, the action's limit)` and the angel action's limit
/// is its range).
pub fn angel_steps(angel_range: u32, remaining: u32) -> u32 {
    angel_range.min(remaining)
}

/// How a take of `want` items splits between the main inventory and the off
/// hand: the main inventory pays first and the off hand covers the shortfall
/// (upstream's `SupplierInventory.takeItemStack` pool order; container
/// contents count toward the pool that holds them). Returns
/// `(from_main, from_off_hand)`, each capped at what its pool holds.
pub fn take_split(want: u32, main: u32, off_hand: u32) -> (u32, u32) {
    let from_main = want.min(main);
    (from_main, (want - from_main).min(off_hand))
}

/// How many items each container slot gives when `want` items are taken
/// front-first: the per-slot plan a container take follows, mirroring the
/// shulker and bundle handlers' loops (`HandlerShulkerbox.useItems`,
/// `HandlerBundle.useItems`: walk the item list in order, shrink each
/// matching stack until the wanted count is reached).
pub fn take_from_slots(want: u32, slots: &[u32]) -> Vec<u32> {
    let mut left = want;
    slots
        .iter()
        .map(|held| {
            let take = left.min(*held);
            left -= take;
            take
        })
        .collect()
}

/// One entry of a container item's contents, as a component lists them: the
/// entry's item id and how many it holds. The entry's slot is its place in the
/// list; supply only needs the id and the count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainerEntry {
    /// The entry's item id (`minecraft:stone`).
    pub id: String,
    /// How many of that item the entry holds.
    pub count: u32,
}

/// How many of `item` a container's contents hold: every matching entry's
/// count (upstream `HandlerShulkerbox.countItems`).
pub fn container_total(contents: &[ContainerEntry], item: &str) -> u32 {
    contents
        .iter()
        .filter(|entry| entry.id == item)
        .map(|entry| entry.count)
        .sum()
}

/// The per-entry take for one payment of `want` of `item`: front entry first,
/// and never more than an entry holds (upstream `HandlerShulkerbox.useItems`
/// walks the container's stacks in order and shrinks each matching one). The
/// result is index-aligned with `contents`; a non-matching entry is always 0.
pub fn container_take(want: u32, contents: &[ContainerEntry], item: &str) -> Vec<u32> {
    let counts: Vec<u32> = contents
        .iter()
        .map(|entry| if entry.id == item { entry.count } else { 0 })
        .collect();
    take_from_slots(want, &counts)
}

/// What the off hand holds, for supply purposes: a block item (one that
/// places a block) or anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffHandKind {
    /// The off-hand item places a block (`BlockItem.getBlock` resolves).
    BlockItem,
    /// The off-hand item places nothing (or the off hand is the stick itself).
    Other,
}

/// Which item a job draws its supply — and its placed block — from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceChoice {
    /// The clicked block's item (the default).
    Clicked,
    /// The off hand's block item, overriding the clicked block's item
    /// (upstream `SupplierInventory.getSupply`).
    OffHand,
}

/// The supply source for one use: an off-hand block item is the **only**
/// source (upstream pays it even when the main inventory holds the clicked
/// item); anything else in the off hand, or an empty off hand, leaves the
/// clicked block's item as the source. `None` means the off hand is empty.
pub fn source_choice(off_hand: Option<OffHandKind>) -> SourceChoice {
    match off_hand {
        Some(OffHandKind::BlockItem) => SourceChoice::OffHand,
        _ => SourceChoice::Clicked,
    }
}

/// Upstream's default `SimilarBlocks` groups (`ConstructionConfig.java:22-24`):
/// one dirt-family group. Items are the blocks' own items (`Block.asItem`),
/// whose ids equal the block ids here. The groups are config data now
/// ([`Config::similar_groups`]); this constant is the default file's value.
pub const SIMILAR_GROUPS: &[&[&str]] = &[&[
    "minecraft:dirt",
    "minecraft:grass_block",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:mycelium",
    "minecraft:farmland",
    "minecraft:dirt_path",
    "minecraft:rooted_dirt",
]];

/// [`SIMILAR_GROUPS`] in the owned shape the config uses.
fn default_similar_groups() -> Vec<Vec<String>> {
    SIMILAR_GROUPS
        .iter()
        .map(|group| group.iter().map(|id| (*id).to_owned()).collect())
        .collect()
}

/// The default groups, built once for the config-free wrappers below.
static DEFAULT_SIMILAR_GROUPS: std::sync::LazyLock<Vec<Vec<String>>> =
    std::sync::LazyLock::new(default_similar_groups);

/// Whether two block/item ids sit in one similar group of `groups`
/// (`ReplacementRegistry.matchBlocks`'s group arm).
pub fn is_similar_in(groups: &[Vec<String>], a: &str, b: &str) -> bool {
    groups.iter().any(|group| {
        group.iter().any(|id| id.as_str() == a) && group.iter().any(|id| id.as_str() == b)
    })
}

/// Whether two block/item ids sit in one group of upstream's default set.
pub fn is_similar(a: &str, b: &str) -> bool {
    is_similar_in(DEFAULT_SIMILAR_GROUPS.as_slice(), a, b)
}

/// Upstream's `match` option (`StickOptions.MATCH`): which blocks count as the
/// same support, and whether the supply pool extends to similar items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Match {
    /// The same block only (`matchBlocks`: `b1 == b2`), no similar supply.
    Exact,
    /// The same block or one in the same similar group (upstream's default).
    #[default]
    Similar,
    /// Both non-air, whatever they are; the similar set still extends supply.
    Any,
}

impl Match {
    /// The enum name upstream serialises (`exact`, `similar`, `any`), or
    /// `None` for a value the option does not have.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "exact" => Some(Self::Exact),
            "similar" => Some(Self::Similar),
            "any" => Some(Self::Any),
            _ => None,
        }
    }
}

/// The next value of the `match` option, as upstream's `OptionEnum.next`
/// computes it (the ordinal plus one, wrapping) over MATCH's declaration order
/// (exact, similar, any): the component's text decides, and an absent or
/// unknown value reads as the default (`similar`) first.
pub fn next_match(current: &str) -> &'static str {
    match Match::from_name(current).unwrap_or_default() {
        Match::Exact => "similar",
        Match::Similar => "any",
        Match::Any => "exact",
    }
}

/// Upstream's `lock` option (`StickOptions.LOCK`): which in-plane axis the
/// plane may grow along (`testLock`, `ActionConstruction`'s neighbour pushes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lock {
    /// Only the horizontal axis of a side face's plane.
    Horizontal,
    /// Only the vertical axis of a side face's plane.
    Vertical,
    /// Only the north-south axis of a floor/ceiling plane.
    NorthSouth,
    /// Only the east-west axis of a floor/ceiling plane.
    EastWest,
    /// Every axis and the diagonals (upstream's default).
    #[default]
    NoLock,
}

impl Lock {
    /// The enum name upstream serialises (`horizontal`, …, `nolock`), or
    /// `None` for a value the option does not have.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "horizontal" => Some(Self::Horizontal),
            "vertical" => Some(Self::Vertical),
            "northsouth" => Some(Self::NorthSouth),
            "eastwest" => Some(Self::EastWest),
            "nolock" => Some(Self::NoLock),
            _ => None,
        }
    }
}

/// The next value of the `lock` option, as upstream's `OptionEnum.next`
/// computes it (the ordinal plus one, wrapping) over LOCK's declaration order
/// (horizontal, vertical, northsouth, eastwest, nolock): the component's text
/// decides, and an absent or unknown value reads as the default (`nolock`)
/// first.
pub fn next_lock(current: &str) -> &'static str {
    match Lock::from_name(current).unwrap_or_default() {
        Lock::Horizontal => "vertical",
        Lock::Vertical => "northsouth",
        Lock::NorthSouth => "eastwest",
        Lock::EastWest => "nolock",
        Lock::NoLock => "horizontal",
    }
}

/// Upstream's `replace` option (`StickOptions.replace`, default on): whether a
/// non-air replaceable target may be filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Replace {
    /// A replaceable target (a snow layer, tall grass) may be filled.
    #[default]
    On,
    /// Only air may be filled.
    Off,
}

impl Replace {
    /// The option for a component's boolean value.
    pub fn from_value(value: bool) -> Self {
        if value { Self::On } else { Self::Off }
    }
}

/// The next value of the `replace` option: upstream's `OptionBoolean` key
/// handler sets the negation of the current value, and the component stores
/// the boolean itself (on by default).
pub fn next_replace(current: bool) -> bool {
    !current
}

/// The next value of the `random` option: upstream's `KeybindHandler`
/// `toggle_random` sets the negation of the current value (off by default).
pub fn next_random(current: bool) -> bool {
    !current
}

/// What a planned cell already holds, as the `replace` option sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// Air: a block may always be placed.
    Air,
    /// A non-air block the game lets a block replace (a snow layer, tall grass).
    Replaceable,
    /// A non-air block that is not replaceable.
    Occupied,
}

/// Whether the `replace` option lets a block be written into a cell (upstream
/// `StickUtil.isPositionPlaceable`): air always, a replaceable block only with
/// the option on, an occupied cell never.
pub fn may_fill(replace: Replace, cell: Cell) -> bool {
    match cell {
        Cell::Air => true,
        Cell::Replaceable => replace == Replace::On,
        Cell::Occupied => false,
    }
}

/// Upstream's `direction` option (`StickOptions.DIRECTION`, default `target`):
/// whether a placement state copies the supporting block's orientation
/// (`target`) or keeps the orientation the placement gave it (`player`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    /// Copy the supporting block's orientation properties (the default).
    #[default]
    Target,
    /// Keep the placement's own orientation: vanilla's `getStateForPlacement`
    /// answer from the placer's look (upstream keeps it untouched).
    Player,
}

impl Direction {
    /// The enum name upstream serialises (`target`, `player`), or None for a
    /// value the option does not have.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "target" => Some(Self::Target),
            "player" => Some(Self::Player),
            _ => None,
        }
    }
}

/// The next value of the `direction` option, as upstream's `OptionEnum.next`
/// computes it (the ordinal plus one, wrapping): the component's text decides,
/// and an absent or unknown value reads as the default (`target`) first.
pub fn next_direction(current: &str) -> &'static str {
    match Direction::from_name(current).unwrap_or_default() {
        Direction::Target => "player",
        Direction::Player => "target",
    }
}

/// The orientation properties upstream copies from the supporting block
/// (`PlaceSnapshot.java:107-124`), in its order: every `facing` property
/// (`HORIZONTAL_FACING`, `FACING`, `FACING_HOPPER` all serialise as `facing`),
/// then `rotation`, `axis`, `half` and the stairs `shape`. The slab `type` is
/// handled separately: a double slab is never copied.
pub const ORIENTATION_PROPERTIES: [&str; 5] = ["facing", "rotation", "axis", "half", "shape"];

/// Split a `/setblock` state string into its block id and its properties in
/// serialized order: `minecraft:oak_stairs[facing=east,half=bottom]` gives
/// `("minecraft:oak_stairs", [("facing", "east"), ("half", "bottom")])`; a
/// block without properties has an empty list. None when the brackets or a
/// `name=value` pair are malformed.
fn split_state(state: &str) -> Option<(&str, Vec<(&str, &str)>)> {
    let (id, rest) = match state.split_once('[') {
        Some((id, rest)) => (id, rest.strip_suffix(']')?),
        None => (state, ""),
    };
    if id.is_empty() {
        return None;
    }
    let mut properties = Vec::new();
    if !rest.is_empty() {
        for pair in rest.split(',') {
            let (name, value) = pair.split_once('=')?;
            if name.is_empty() || value.is_empty() {
                return None;
            }
            properties.push((name, value));
        }
    }
    Some((id, properties))
}

/// The value of property `name`, if the state carries it.
fn property_of<'a>(properties: &[(&str, &'a str)], name: &str) -> Option<&'a str> {
    properties
        .iter()
        .find(|(property, _)| *property == name)
        .map(|(_, value)| *value)
}

/// The supporting block's orientation copied onto a placement state (upstream
/// `PlaceSnapshot.getPlaceBlockstate`'s target-direction mode): each property
/// in [`ORIENTATION_PROPERTIES`] that both states carry takes the support's
/// value, then the slab `type` unless the support is a double slab.
///
/// Both arguments are `/setblock` state strings as the host serialises them
/// (`BlockStatesHost::block_state_string`), so the property names are the ones
/// the game writes. The block id is the placement's own; None when either
/// string is not a block state.
pub fn copy_orientation<'a>(placed: &'a str, support: &'a str) -> Option<String> {
    let (placed_id, mut properties) = split_state(placed)?;
    let (_, support_properties) = split_state(support)?;
    for name in ORIENTATION_PROPERTIES {
        let Some(value) = property_of(&support_properties, name) else {
            continue;
        };
        if let Some(slot) = properties
            .iter_mut()
            .find(|(property, _)| *property == name)
        {
            slot.1 = value;
        }
    }
    if let Some(value) = property_of(&support_properties, "type")
        && value != "double"
        && let Some(slot) = properties
            .iter_mut()
            .find(|(property, _)| *property == "type")
    {
        slot.1 = value;
    }
    let mut out = placed_id.to_owned();
    if !properties.is_empty() {
        out.push('[');
        for (index, (name, value)) in properties.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(name);
            out.push('=');
            out.push_str(value);
        }
        out.push(']');
    }
    Some(out)
}

/// The orientation one cell is placed with, by the stick's `direction` option
/// (upstream `PlaceSnapshot.getPlaceBlockstate`): `player` keeps the placement
/// state vanilla computed (`getStateForPlacement`) untouched, `target` copies
/// the supporting block's orientation properties over it. `placed` is the
/// placement state string, `support` the supporting block's; None when
/// `placed` is not a block state (or, in target mode, `support` is not).
pub fn orient(direction: Direction, placed: &str, support: &str) -> Option<String> {
    match direction {
        Direction::Target => copy_orientation(placed, support),
        Direction::Player => split_state(placed).map(|_| placed.to_owned()),
    }
}

/// The click point translated from the clicked block into `cell`, as
/// upstream's `StickItemUseContext.getBlockHitVec` does: the absolute hit
/// vector plus the vector from `cell` to `clicked`. Vanilla's placement reads
/// the hit's height inside the block it is placing into, so a plane cell needs
/// its own translated point.
pub fn hit_in_cell(hit: [f64; 3], clicked: [i32; 3], cell: [i32; 3]) -> [f64; 3] {
    [
        hit[0] + f64::from(clicked[0] - cell[0]),
        hit[1] + f64::from(clicked[1] - cell[1]),
        hit[2] + f64::from(clicked[2] - cell[2]),
    ]
}

/// One `/constructionstick last` line: what the last use computed for one
/// cell - the placement state vanilla would give it, the final state written
/// (after the target copy) and whether it could survive there. The command's
/// parsed readout is the in-game proof of the placement-state query.
pub fn last_line(placement: &str, placed: &str, survives: bool) -> String {
    format!("last placement={placement} placed={placed} survive={survives}")
}

/// The per-stack options one use reads, with upstream's defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanOptions {
    pub match_mode: Match,
    pub lock: Lock,
}

/// Whether a click on this face may start a plane under `lock` (upstream's
/// `testLock` gate before the starting point is queued): a horizontal lock
/// only ever starts on a side face, a floor/ceiling lock only on a floor or
/// ceiling, and `nolock` always.
pub fn face_allowed(normal: [i32; 3], lock: Lock) -> bool {
    let horizontal_face = normal[1] == 0;
    match lock {
        Lock::NoLock => true,
        Lock::Horizontal | Lock::Vertical => horizontal_face,
        Lock::NorthSouth | Lock::EastWest => !horizontal_face,
    }
}

/// Whether `behind` may support a cell of a plane clicked on `clicked` under
/// `match_mode` (upstream `StickOptions.matchBlocks`): exact is the same
/// block, similar is the same block or one in a similar group, any is both
/// non-air. `similar` is the group answer for the pair (the world's, so the
/// config's groups apply).
pub fn support_matches_with(match_mode: Match, clicked: &str, behind: &str, similar: bool) -> bool {
    match match_mode {
        Match::Exact => clicked == behind,
        Match::Similar => clicked == behind || similar,
        Match::Any => clicked != "minecraft:air" && behind != "minecraft:air",
    }
}

/// [`support_matches_with`] against upstream's default similar groups.
pub fn support_matches(match_mode: Match, clicked: &str, behind: &str) -> bool {
    support_matches_with(match_mode, clicked, behind, is_similar(clicked, behind))
}

/// The supply pool for a clicked item, in upstream draw order
/// (`SupplierInventory.getSupply` + `getPlaceSnapshot`): the clicked item
/// first (when present), then its similar-group items in group order
/// (upstream iterates a `HashSet` — unspecified order — so group order is
/// the deterministic faithful subset). `present` is every distinct item id
/// the player's loose stacks hold; non-similar items never enter the pool,
/// and `match = exact` keeps only the clicked item itself.
pub fn pool_order_in<'a>(
    groups: &[Vec<String>],
    clicked: &'a str,
    present: &[&'a str],
    match_mode: Match,
) -> Vec<&'a str> {
    let mut pool = Vec::new();
    if present.contains(&clicked) {
        pool.push(clicked);
    }
    if match_mode == Match::Exact {
        return pool;
    }
    for group in groups {
        if !group.iter().any(|id| id.as_str() == clicked) {
            continue;
        }
        for id in group {
            let id = id.as_str();
            if id == clicked {
                continue;
            }
            let Some(held) = present.iter().find(|held| **held == id) else {
                continue;
            };
            if !pool.contains(held) {
                pool.push(*held);
            }
        }
    }
    pool
}

/// [`pool_order_in`] against upstream's default similar groups.
pub fn pool_order<'a>(clicked: &'a str, present: &[&'a str], match_mode: Match) -> Vec<&'a str> {
    pool_order_in(
        DEFAULT_SIMILAR_GROUPS.as_slice(),
        clicked,
        present,
        match_mode,
    )
}

/// The block tag upstream denies placement for (`ModTags.NON_PLACABLE`,
/// `StickUtil.placeBlock`): a snapshot whose block is in this tag is
/// skipped (with a denied chat upstream; this port sends no message).
/// The port ships the tag (powah reactors, optional entries).
pub const NON_PLACABLE_TAG: &str = "constructionstick:non_placable";

/// The block tag the replacement action refuses (`ModTags.NON_REPLACEABLE`,
/// `ActionReplace.getSnapshots` on the clicked block and `StickUtil
/// .isBlockReplaceable` on each candidate): the port ships the tag file
/// (`#c:relocation_not_supported` plus `#constructionstick:non_placable`).
pub const NON_REPLACEABLE_TAG: &str = "constructionstick:non_replaceable";

/// Draw one supply source for a cell of a `random` job (`SupplierRandom` +
/// `RandomPool.draw`): every distinct source still holding items has weight 1
/// (`RandomPool.add` is `addWithWeight(element, 1)`, and the pool resets per
/// planned cell), so `roll` - a uniform draw in `0..live` from the level's
/// random - picks the n-th live source. `None` when no source is live or the
/// roll is out of range.
pub fn random_pool_draw(remaining: &[u32], roll: u32) -> Option<usize> {
    let mut seen = 0u32;
    for (index, &left) in remaining.iter().enumerate() {
        if left == 0 {
            continue;
        }
        if seen == roll {
            return Some(index);
        }
        seen += 1;
    }
    None
}

/// Whether a block is blacklisted for placement: only a definite tag
/// membership denies — an unknown tag or an unavailable query (`None`)
/// never refuses, matching this port's other host-query refusals.
pub fn is_non_placable(in_tag: Option<bool>) -> bool {
    in_tag == Some(true)
}

/// Whether a block state may be placed under the block-entity list
/// (`StickUtil.isTEAllowed`): a state without a block entity is always
/// allowed; otherwise the block's full id or its namespace decides, and the
/// list is a blacklist (the default: a listed block is denied) or a whitelist
/// (a listed block is allowed). Upstream reads the block's registry id, not
/// the block entity type's.
pub fn is_te_allowed(
    whitelist: bool,
    list: &[String],
    has_block_entity: bool,
    id: &str,
    namespace: &str,
) -> bool {
    if !has_block_entity {
        return true;
    }
    let in_list = list.iter().any(|entry| entry == id || entry == namespace);
    whitelist == in_list
}

/// How many place sounds one job plays: upstream `StickJob.doIt` plays a
/// single sound after its loop, from the first executed snapshot
/// (`StickJob.java:113-117`), however many blocks the job executed; a job
/// that executed nothing plays none.
pub fn place_sound_count(executed: u32) -> u32 {
    if executed > 0 { 1 } else { 0 }
}

/// The eight in-plane directions for a face: both ways on each of the two
/// axes, plus the four diagonals (upstream's `nolock` gate).
pub fn plane_offsets(normal: [i32; 3]) -> [[i32; 3]; 8] {
    let axis = if normal[1] != 0 {
        1
    } else if normal[0] != 0 {
        0
    } else {
        2
    };
    match axis {
        1 => [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 0, 1],
            [0, 0, -1],
            [1, 0, 1],
            [1, 0, -1],
            [-1, 0, 1],
            [-1, 0, -1],
        ],
        0 => [
            [0, 0, 1],
            [0, 0, -1],
            [0, 1, 0],
            [0, -1, 0],
            [0, 1, 1],
            [0, 1, -1],
            [0, -1, 1],
            [0, -1, -1],
        ],
        _ => [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [1, 1, 0],
            [1, -1, 0],
            [-1, 1, 0],
            [-1, -1, 0],
        ],
    }
}

/// The offsets the plane may grow along under `lock` (upstream's neighbour
/// pushes): every axis and diagonal for `nolock`, only the two ways of the
/// one locked axis otherwise, and nothing when the lock disallows the face.
pub fn plane_offsets_locked(normal: [i32; 3], lock: Lock) -> Vec<[i32; 3]> {
    if !face_allowed(normal, lock) {
        return Vec::new();
    }
    if lock == Lock::NoLock {
        return plane_offsets(normal).to_vec();
    }
    let axis = match lock {
        Lock::Vertical => 1,
        Lock::NorthSouth => 2,
        Lock::EastWest => 0,
        // A side face's horizontal axis: x for north/south, z for east/west.
        Lock::Horizontal if normal[2] != 0 => 0,
        Lock::Horizontal => 2,
        Lock::NoLock => unreachable!("handled above"),
    };
    let mut positive = [0; 3];
    positive[axis] = 1;
    let mut negative = positive;
    negative[axis] = -1;
    vec![positive, negative]
}

/// Whether an entity stops a block being placed in `cell`.
///
/// Upstream refuses a placement whose cell a living entity collides with
/// (`StickUtil`'s validation): the cow in a plane cell keeps that cell air
/// while the rest of the plane fills. `living` is the glue's verdict (a mob
/// category, or the player kind — every other kind, items included, never
/// obstructs), and `is_actor` spares the clicking player, who must never
/// block their own fill. The box test is strict overlap with the cell's unit
/// box, so face-only contact does not obstruct — the same rule the host's
/// `entities_in` walk uses.
pub fn obstructing_entity(
    living: bool,
    is_actor: bool,
    cell: [i32; 3],
    entity_box: [[f64; 3]; 2],
) -> bool {
    if !living || is_actor {
        return false;
    }
    let [min, max] = entity_box;
    (0..3).all(|axis| {
        let lo = f64::from(cell[axis]);
        min[axis] < lo + 1.0 && max[axis] > lo
    })
}

/// Whether a resolved vanilla placement (`Option<[i32; 3]>` from
/// `BlockItem.getStateForPlacement` onward) lands in the planned `cell`.
///
/// Vanilla puts the block where it resolved: the cell itself when the cell is
/// air or replaceable, else beside it. Only the first is a plane cell, so a
/// placement that resolves elsewhere is refused rather than placed out of the
/// plane.
pub fn accepts(cell: [i32; 3], resolved: Option<[i32; 3]>) -> bool {
    resolved == Some(cell)
}

/// Whether `to` is within `max_range` of `from` in x/z (`StickUtil
/// .blockDistance`: the Chebyshev distance of the block positions, y ignored;
/// a `max_range` of 0 is unlimited, upstream's `MaxRange`).
pub fn within_range(from: [i32; 3], to: [i32; 3], max_range: u32) -> bool {
    if max_range == 0 {
        return true;
    }
    let dx = to[0].abs_diff(from[0]);
    let dz = to[2].abs_diff(from[2]);
    dx.max(dz) <= max_range
}

/// The cells one use of a stick places, in placement order.
///
/// `clicked` is the block that was right-clicked; the plane starts one step
/// along `normal` (the clicked face) and only grows where the block behind a
/// cell (cell − normal) matches `support` under `options.match_mode`, as
/// upstream does. `options.lock` restricts which axes grow, and can refuse the
/// face outright. At most `limit` cells are returned.
pub fn plan(
    world: &mut impl World,
    clicked: [i32; 3],
    normal: [i32; 3],
    support: &str,
    limit: u32,
    options: PlanOptions,
) -> Vec<[i32; 3]> {
    if normal == [0, 0, 0] || limit == 0 || !face_allowed(normal, options.lock) {
        return Vec::new();
    }
    let start = [
        clicked[0] + normal[0],
        clicked[1] + normal[1],
        clicked[2] + normal[2],
    ];
    let offsets = plane_offsets_locked(normal, options.lock);
    let mut queue = std::collections::VecDeque::from([start]);
    let mut visited = std::collections::HashSet::new();
    let mut out = Vec::new();
    while let Some(pos) = queue.pop_front() {
        if out.len() >= limit as usize {
            break;
        }
        if !visited.insert(pos) {
            continue;
        }
        let behind = [pos[0] - normal[0], pos[1] - normal[1], pos[2] - normal[2]];
        let Some(behind_block) = world.block(behind) else {
            continue;
        };
        let similar = world.similar(support, &behind_block);
        if !support_matches_with(options.match_mode, support, &behind_block, similar) {
            continue;
        }
        if !world.can_place(pos) {
            continue;
        }
        out.push(pos);
        for offset in &offsets {
            queue.push_back([pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]]);
        }
    }
    out
}

/// What the destruction planner reads from the world.
pub trait DestroyWorld {
    /// The block at `pos`, by name; None when it is not observable (unloaded,
    /// out of bounds).
    fn block(&mut self, pos: [i32; 3]) -> Option<String>;
    /// Whether the block at `pos` lets a sight line through (upstream
    /// `StickUtil.isBlockPermeable`: air, or an empty collision shape).
    fn permeable(&mut self, pos: [i32; 3]) -> bool;
    /// Whether the block at `pos` may be removed (upstream
    /// `StickUtil.isBlockRemovable`: inside the world, `mayInteract`, and for a
    /// survival player a destroyable block with no block entity).
    fn removable(&mut self, pos: [i32; 3]) -> bool;
    /// Whether two ids are in one similar group (the config's groups in game).
    fn similar(&mut self, a: &str, b: &str) -> bool {
        is_similar(a, b)
    }
}

/// The blocks one destruction use removes, in removal order.
///
/// The anchor is the clicked block itself (upstream `ActionDestruction:43`),
/// and the plane grows exactly like a construction plane: only where the block
/// behind a cell (cell − normal) matches `target` under `options.match_mode`,
/// along the axes `options.lock` allows (which can refuse the face outright).
/// A cell is only taken when the block on the player's side of it
/// (`cell + normal`) is permeable (the sight line), it is removable, and it was
/// not processed before; a skipped cell never forwards the flood fill. At most
/// `limit` cells are returned.
pub fn destroy_plan(
    world: &mut impl DestroyWorld,
    clicked: [i32; 3],
    normal: [i32; 3],
    target: &str,
    limit: u32,
    options: PlanOptions,
) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    if normal == [0, 0, 0] || limit == 0 || !face_allowed(normal, options.lock) {
        return out;
    }
    let offsets = plane_offsets_locked(normal, options.lock);
    let mut queue = std::collections::VecDeque::from([clicked]);
    let mut visited = std::collections::HashSet::new();
    while let Some(pos) = queue.pop_front() {
        if out.len() >= limit as usize {
            break;
        }
        // Only blocks facing the player, with nothing collidable in between.
        let in_front = [pos[0] + normal[0], pos[1] + normal[1], pos[2] + normal[2]];
        if !world.permeable(in_front) {
            continue;
        }
        let Some(block) = world.block(pos) else {
            continue;
        };
        let similar = world.similar(target, &block);
        if !support_matches_with(options.match_mode, target, &block, similar)
            || !visited.insert(pos)
        {
            continue;
        }
        if !world.removable(pos) {
            continue;
        }
        out.push(pos);
        for offset in &offsets {
            queue.push_back([pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]]);
        }
    }
    out
}

/// What the replacement planner reads from the world.
pub trait ReplaceWorld {
    /// The block at `pos`, by name; None when it is not observable (unloaded,
    /// out of bounds).
    fn block(&mut self, pos: [i32; 3]) -> Option<String>;
    /// Whether the block at `pos` may be replaced: inside the world,
    /// `mayInteract`, not in `#non_replaceable`, no fluid, and for a survival
    /// player a destroyable block with no block entity (upstream
    /// `StickUtil.isBlockReplaceable`).
    fn replaceable(&mut self, pos: [i32; 3]) -> bool;
    /// Whether two ids are in one similar group (the config's groups in game).
    fn similar(&mut self, a: &str, b: &str) -> bool {
        is_similar(a, b)
    }
}

/// The blocks one replacement use swaps for the off-hand block, in swap order.
///
/// The anchor is the clicked block itself (upstream `ActionReplace`), and the
/// plane grows exactly like a construction plane: along the axes
/// `options.lock` allows (which can refuse the face outright), from an accepted
/// cell only. A candidate is skipped when it is air or already the new block,
/// when it does not match `target` under `options.match_mode`, when it was
/// processed before, or when the world says it may not be replaced; a skipped
/// cell never forwards the flood fill. At most `limit` cells are returned.
pub fn replace_plan(
    world: &mut impl ReplaceWorld,
    clicked: [i32; 3],
    normal: [i32; 3],
    target: &str,
    new_block: &str,
    limit: u32,
    options: PlanOptions,
) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    if normal == [0, 0, 0] || limit == 0 || !face_allowed(normal, options.lock) {
        return out;
    }
    let offsets = plane_offsets_locked(normal, options.lock);
    let mut queue = std::collections::VecDeque::from([clicked]);
    let mut visited = std::collections::HashSet::new();
    while let Some(pos) = queue.pop_front() {
        if out.len() >= limit as usize {
            break;
        }
        let Some(block) = world.block(pos) else {
            continue;
        };
        // Nothing to do where the block is already the new one (or air).
        if block == new_block || block == "minecraft:air" {
            continue;
        }
        let similar = world.similar(target, &block);
        if !support_matches_with(options.match_mode, target, &block, similar)
            || !visited.insert(pos)
        {
            continue;
        }
        if !world.replaceable(pos) {
            continue;
        }
        out.push(pos);
        for offset in &offsets {
            queue.push_back([pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]]);
        }
    }
    out
}

/// The one cell an angel use places in: step **opposite** the clicked face from
/// the clicked block, up to `steps` times, and take the first cell a placement
/// can be built for (upstream `ActionAngel.getSnapshots`: `currentPos =
/// currentPos.offset(placeDirection.getOpposite())` until `getPlaceSnapshot`
/// answers non-null). The net effect is a block on the far side of the wall or
/// row the player is looking at. `None` when no cell in reach is placeable.
pub fn angel_target(
    world: &mut impl World,
    clicked: [i32; 3],
    normal: [i32; 3],
    steps: u32,
) -> Option<[i32; 3]> {
    if normal == [0, 0, 0] || steps == 0 {
        return None;
    }
    let mut pos = clicked;
    for _ in 0..steps {
        pos = [pos[0] - normal[0], pos[1] - normal[1], pos[2] - normal[2]];
        if world.can_place(pos) {
            return Some(pos);
        }
    }
    None
}

/// The player's centre: the feet position raised by half the body height
/// (upstream `StickUtil.entityPositionVec`: `(x, y + bbHeight / 2, z)`).
pub fn player_centre(feet: [f64; 3], dimensions: [f64; 2]) -> [f64; 3] {
    [feet[0], feet[1] + dimensions[1] / 2.0, feet[2]]
}

/// Vanilla's block coordinate for a world position (`Math.round`): the nearest
/// integer with halves rounded up (`floor(v + 0.5)`), unlike Rust's
/// round-half-away-from-zero.
pub fn block_coord(value: f64) -> i32 {
    (value + 0.5).floor() as i32
}

/// The direction a look vector points, as a step vector (vanilla
/// `Direction.getNearest`): the axis of the largest component. A tie keeps the
/// earlier direction in vanilla's order down, up, north, south, west, east.
pub fn look_normal(look: [f64; 3]) -> [i32; 3] {
    let directions = [
        ([0, -1, 0], -look[1]),
        ([0, 1, 0], look[1]),
        ([0, 0, -1], -look[2]),
        ([0, 0, 1], look[2]),
        ([-1, 0, 0], -look[0]),
        ([1, 0, 0], look[0]),
    ];
    // Vanilla starts on NORTH and at the smallest positive double, so a zero
    // component never wins and a positive one always does.
    let mut best = [0, 0, -1];
    let mut dot = f64::MIN_POSITIVE;
    for (step, along) in directions {
        if along > dot {
            dot = along;
            best = step;
        }
    }
    best
}

/// The hit a right click into the air reports, as upstream `ItemStick.use`
/// builds it: `BlockHitResult.miss(look, Direction.getNearest(look),
/// player.blockPosition())` - the location is the look vector itself (not the
/// eye position), the face is the look's dominant axis and the "clicked" block
/// is the one the player stands in. `ActionAngel.getSnapshotsFromAir` hands
/// this hit to the placement, so vanilla's `getStateForPlacement` runs for the
/// air path with the same translated click as a block click. Returns
/// `(hit point, face normal, clicked block)`.
pub fn air_click(look: [f64; 3], feet: [i32; 3]) -> ([f64; 3], [i32; 3], [i32; 3]) {
    (look, look_normal(look), feet)
}

/// Whether the angel's air path may run: upstream refuses it while a survival
/// player has fallen more than ten blocks (`ActionAngel.getSnapshotsFromAir`,
/// `fallDistance > 10`), unless the `AngelFalling` config is on.
/// `fall_distance` is `Entity.fallDistance` (`EntityRef::fall_distance`); an
/// unavailable read refuses nothing (this port's host-query rule), and
/// `angel_falling` is the config's value (off by default).
pub fn angel_air_allowed(creative: bool, fall_distance: Option<f64>, angel_falling: bool) -> bool {
    creative || angel_falling || !matches!(fall_distance, Some(fallen) if fallen > 10.0)
}

/// The one cell an angel air use places in: `round(centre + look * 2)`
/// (upstream `ActionAngel.getSnapshotsFromAir`), when a placement can be built
/// there. `None` when the cell is not placeable.
pub fn angel_air_target(
    world: &mut impl World,
    centre: [f64; 3],
    look: [f64; 3],
) -> Option<[i32; 3]> {
    let cell = [
        block_coord(centre[0] + look[0] * 2.0),
        block_coord(centre[1] + look[1] * 2.0),
        block_coord(centre[2] + look[2] * 2.0),
    ];
    world.can_place(cell).then_some(cell)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    struct TestWorld {
        blocks: HashMap<[i32; 3], String>,
        blocked: HashSet<[i32; 3]>,
    }

    impl TestWorld {
        fn new() -> Self {
            TestWorld {
                blocks: HashMap::new(),
                blocked: HashSet::new(),
            }
        }
        fn stone(&mut self, pos: [i32; 3]) {
            self.blocks.insert(pos, "minecraft:stone".into());
        }
        fn occupied(&mut self, pos: [i32; 3]) {
            self.blocked.insert(pos);
        }
    }

    impl World for TestWorld {
        fn block(&mut self, pos: [i32; 3]) -> Option<String> {
            self.blocks.get(&pos).cloned()
        }
        fn can_place(&mut self, pos: [i32; 3]) -> bool {
            !self.blocked.contains(&pos) && !self.blocks.contains_key(&pos)
        }
    }

    #[test]
    fn tiers_match_the_five_sticks() {
        assert_eq!(
            stick_for(WOODEN_STICK),
            Some(Stick {
                limit: 3,
                durability: 59,
                destruction: 1,
                angel: 1,
                battery: 5_000,
                battery_usage: BATTERY_USAGE
            })
        );
        assert_eq!(
            stick_for(COPPER_STICK),
            Some(Stick {
                limit: 9,
                durability: 131,
                destruction: 3,
                angel: 2,
                battery: 10_000,
                battery_usage: BATTERY_USAGE
            })
        );
        assert_eq!(
            stick_for(IRON_STICK),
            Some(Stick {
                limit: 27,
                durability: 250,
                destruction: 9,
                angel: 4,
                battery: 25_000,
                battery_usage: BATTERY_USAGE
            })
        );
        assert_eq!(
            stick_for(DIAMOND_STICK),
            Some(Stick {
                limit: 128,
                durability: 1561,
                destruction: 25,
                angel: 8,
                battery: 100_000,
                battery_usage: BATTERY_USAGE
            })
        );
        assert_eq!(
            stick_for(NETHERITE_STICK),
            Some(Stick {
                limit: 1024,
                durability: 2031,
                destruction: 81,
                angel: 16,
                battery: 200_000,
                battery_usage: BATTERY_USAGE
            })
        );
        assert_eq!(stick_for("minecraft:stick"), None);
        assert_eq!(stick_for("constructionstick:template_angel"), None);
    }

    #[test]
    fn the_upgrade_list_selects_the_action() {
        // Upstream `StickUpgradesSelectable.get()`: the selected upgrade's
        // template names the action. The port's one component is the installed
        // list in selection order, so the first entry is the active upgrade.
        assert_eq!(action_of(&[]), StickAction::Construction, "no upgrade");
        assert_eq!(action_of(&[DEFAULT_UPGRADE]), StickAction::Construction);
        assert_eq!(action_of(&[DESTRUCTION_UPGRADE]), StickAction::Destruction);
        assert_eq!(
            action_of(&[DESTRUCTION_UPGRADE, DEFAULT_UPGRADE]),
            StickAction::Destruction,
            "first entry is selected"
        );
        assert_eq!(
            action_of(&[DEFAULT_UPGRADE, DESTRUCTION_UPGRADE]),
            StickAction::Construction,
            "the default first keeps construction"
        );
        assert_eq!(
            action_of(&["constructionstick:unknown"]),
            StickAction::Construction,
            "an unknown upgrade falls back to construction"
        );
    }

    #[test]
    fn a_destruction_use_is_capped_by_the_tier_and_the_durability() {
        // Upstream `StickJob.getSnapshots`: limit = min(remaining durability,
        // the action's own limit); destruction pays no item supply.
        assert_eq!(destroy_limit(3, 59), 3);
        assert_eq!(destroy_limit(3, 2), 2);
        assert_eq!(destroy_limit(81, 0), 0);
    }

    struct DestroyTestWorld {
        blocks: HashMap<[i32; 3], String>,
        impermeable: HashSet<[i32; 3]>,
        unremovable: HashSet<[i32; 3]>,
    }

    impl DestroyTestWorld {
        fn new() -> Self {
            DestroyTestWorld {
                blocks: HashMap::new(),
                impermeable: HashSet::new(),
                unremovable: HashSet::new(),
            }
        }
        fn stone(&mut self, pos: [i32; 3]) {
            self.blocks.insert(pos, "minecraft:stone".into());
        }
        fn wall(&mut self) {
            for x in -2..=2 {
                for y in 63..=65 {
                    self.stone([x, y, 0]);
                }
            }
        }
    }

    impl DestroyWorld for DestroyTestWorld {
        fn block(&mut self, pos: [i32; 3]) -> Option<String> {
            self.blocks.get(&pos).cloned()
        }
        fn permeable(&mut self, pos: [i32; 3]) -> bool {
            !self.impermeable.contains(&pos)
        }
        fn removable(&mut self, pos: [i32; 3]) -> bool {
            !self.unremovable.contains(&pos)
        }
    }

    #[test]
    fn destruction_removes_the_clicked_wall_plane() {
        let mut world = DestroyTestWorld::new();
        world.wall();
        let cells = destroy_plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            27,
            PlanOptions::default(),
        );
        assert_eq!(cells.len(), 15, "the whole 5x3 wall");
        assert!(
            cells.contains(&[0, 64, 0]),
            "the clicked block itself is the anchor"
        );
        assert!(cells.iter().all(|p| p[2] == 0), "the wall's own plane");
        // The tier's destruction limit caps it like any action.
        let capped = destroy_plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            1,
            PlanOptions::default(),
        );
        assert_eq!(capped, vec![[0, 64, 0]]);
    }

    #[test]
    fn a_cell_with_no_sight_line_is_not_destroyed() {
        let mut world = DestroyTestWorld::new();
        world.wall();
        // A solid block on the player's side of (1,64,0): no sight line.
        world.impermeable.insert([1, 64, 1]);
        let cells = destroy_plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            27,
            PlanOptions::default(),
        );
        assert!(!cells.contains(&[1, 64, 0]), "hidden behind a solid block");
        assert!(cells.contains(&[0, 64, 0]));
    }

    #[test]
    fn a_nonmatching_or_unremovable_block_is_skipped_and_does_not_forward() {
        let mut world = DestroyTestWorld::new();
        for y in 63..=66 {
            world.stone([0, y, 0]);
        }
        // A vertical lock makes the column the only reachable set, so a
        // skipped cell cuts the growth above it.
        let options = PlanOptions {
            match_mode: Match::Similar,
            lock: Lock::Vertical,
        };
        world.unremovable.insert([0, 64, 0]);
        let cells = destroy_plan(
            &mut world,
            [0, 63, 0],
            [0, 0, 1],
            "minecraft:stone",
            9,
            options,
        );
        assert_eq!(cells, vec![[0, 63, 0]], "the unremovable cell stops it");
        // A different block (no similar group) is skipped too.
        world.unremovable.clear();
        world.blocks.insert([0, 64, 0], "minecraft:dirt".into());
        let cells = destroy_plan(
            &mut world,
            [0, 63, 0],
            [0, 0, 1],
            "minecraft:stone",
            9,
            options,
        );
        assert_eq!(cells, vec![[0, 63, 0]], "the dirt cell stops it");
    }

    #[test]
    fn a_destruction_lock_restricts_the_plane_axes_and_the_face() {
        let mut world = DestroyTestWorld::new();
        world.wall();
        let vertical = destroy_plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            9,
            PlanOptions {
                match_mode: Match::Similar,
                lock: Lock::Vertical,
            },
        );
        assert!(!vertical.is_empty());
        assert!(
            vertical.iter().all(|p| p[0] == 0),
            "a vertical lock never grows along x: {vertical:?}"
        );
        assert!(vertical.iter().any(|p| p[1] != 64), "it grows along y");
        // A northsouth lock never starts on a south face (upstream's seed gate).
        let refused = destroy_plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            9,
            PlanOptions {
                match_mode: Match::Similar,
                lock: Lock::NorthSouth,
            },
        );
        assert!(refused.is_empty());
    }

    #[test]
    fn a_wall_face_fills_its_plane_outward() {
        let mut world = TestWorld::new();
        for x in -2..=2 {
            for y in 63..=65 {
                world.stone([x, y, 0]);
            }
        }
        let placed = plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            27,
            PlanOptions::default(),
        );
        assert_eq!(placed.len(), 15, "5 wide x 3 high stone wall");
        assert!(placed.contains(&[0, 64, 1]));
        assert!(placed.contains(&[-2, 63, 1]));
        assert!(placed.contains(&[2, 65, 1]));
        assert!(placed.iter().all(|p| p[2] == 1), "one plane only");
    }

    #[test]
    fn the_tier_limit_caps_the_fill() {
        let mut world = TestWorld::new();
        for x in -5..=5 {
            for y in 60..=70 {
                world.stone([x, y, 0]);
            }
        }
        assert_eq!(
            plan(
                &mut world,
                [0, 64, 0],
                [0, 0, 1],
                "minecraft:stone",
                3,
                PlanOptions::default()
            )
            .len(),
            3
        );
        assert_eq!(
            plan(
                &mut world,
                [0, 64, 0],
                [0, 0, 1],
                "minecraft:stone",
                9,
                PlanOptions::default()
            )
            .len(),
            9
        );
    }

    #[test]
    fn a_gap_in_the_support_stops_the_growth() {
        let mut world = TestWorld::new();
        for x in -2..=2 {
            world.stone([x, 64, 0]);
        }
        // A hole behind (2,64,1) means that cell and everything past it fail.
        world.blocks.remove(&[2, 64, 0]);
        let placed = plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            27,
            PlanOptions::default(),
        );
        assert!(!placed.contains(&[2, 64, 1]), "no support behind the cell");
        assert!(!placed.contains(&[3, 64, 1]), "growth cannot pass the gap");
        assert!(placed.contains(&[-2, 64, 1]));
    }

    #[test]
    fn an_occupied_cell_is_skipped_and_does_not_forward() {
        let mut world = TestWorld::new();
        for x in -2..=2 {
            world.stone([x, 64, 0]);
        }
        world.occupied([1, 64, 1]);
        let placed = plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            27,
            PlanOptions::default(),
        );
        assert!(!placed.contains(&[1, 64, 1]));
        assert!(placed.contains(&[0, 64, 1]));
        assert!(placed.contains(&[-1, 64, 1]));
    }

    #[test]
    fn a_ceiling_fills_the_horizontal_plane_below() {
        let mut world = TestWorld::new();
        for x in -1..=1 {
            for z in -1..=1 {
                world.stone([x, 65, z]);
            }
        }
        let placed = plan(
            &mut world,
            [0, 65, 0],
            [0, -1, 0],
            "minecraft:stone",
            9,
            PlanOptions::default(),
        );
        assert_eq!(placed.len(), 9);
        assert!(placed.iter().all(|p| p[1] == 64));
    }

    #[test]
    fn a_placement_must_land_in_the_planned_cell() {
        // Air (or a replaceable block): vanilla resolves the placement in the
        // cell, so the plane may take it.
        assert!(accepts([0, 64, 1], Some([0, 64, 1])));
        // An occupied cell resolves beside it: placing there would leave the
        // clicked face's plane, so it is refused.
        assert!(!accepts([0, 64, 1], Some([0, 64, 2])));
        // Vanilla refused the placement outright.
        assert!(!accepts([0, 64, 1], None));
    }

    #[test]
    fn a_use_is_capped_by_remaining_durability_and_supply() {
        // Survival, a full wooden stick and plenty of blocks: the tier's limit.
        assert_eq!(use_limit(3, Payment::Survival, 59, 64), 3);
        // A stick with two uses left caps the job at two, even with 64 blocks.
        assert_eq!(use_limit(3, Payment::Survival, 2, 64), 2);
        // The supply caps it as well.
        assert_eq!(use_limit(3, Payment::Survival, 59, 1), 1);
        // No supply, no job.
        assert_eq!(use_limit(3, Payment::Survival, 59, 0), 0);
        // Creative pays nothing, so the supply does not cap it...
        assert_eq!(use_limit(3, Payment::Creative, 59, 0), 3);
        // ...but creative still caps every job by the remaining durability
        // (StickJob.java:71, even though creative never damages the stick).
        assert_eq!(use_limit(3, Payment::Creative, 1, 0), 1);
        // An item with no durability reports u32::MAX and is not capped by it.
        assert_eq!(use_limit(1024, Payment::Survival, u32::MAX, 2000), 1024);
    }

    #[test]
    fn a_tier_stick_reports_its_remaining_durability() {
        assert_eq!(
            remaining_durability(None, 0),
            u32::MAX,
            "no max_damage: unlimited"
        );
        assert_eq!(
            remaining_durability(Some(0), 10),
            u32::MAX,
            "a max of 0 is no durability"
        );
        assert_eq!(remaining_durability(Some(59), 0), 59);
        assert_eq!(remaining_durability(Some(59), 3), 56);
        assert_eq!(remaining_durability(Some(59), 58), 1);
        assert_eq!(
            remaining_durability(Some(59), 59),
            0,
            "a spent stick has no use left"
        );
        assert_eq!(
            remaining_durability(Some(59), 99),
            0,
            "damage past the maximum saturates at none"
        );
    }

    #[test]
    fn a_living_entity_overlapping_a_cell_obstructs_it() {
        // A cow standing with its feet at y=101 in cell (1, 101, 1): its box
        // spans roughly x 1.2..1.8, y 101..102.4, z 1.2..1.8.
        let cow = [[1.2, 101.0, 1.2], [1.8, 102.4, 1.8]];
        assert!(obstructing_entity(true, false, [1, 101, 1], cow));
        assert!(
            !obstructing_entity(true, false, [2, 101, 1], cow),
            "the neighbouring cell is clear"
        );
        assert!(
            obstructing_entity(true, false, [1, 102, 1], cow),
            "a 1.4-tall cow also overlaps the cell its head is in"
        );
        assert!(
            !obstructing_entity(true, false, [1, 103, 1], cow),
            "the cell above the cow's box is clear"
        );
        // Face-only contact is not an intersection (the host's own rule for
        // `entities_in`): a box ending exactly at the cell's min face is clear.
        let touching = [[0.4, 101.0, 1.2], [1.0, 102.0, 1.8]];
        assert!(!obstructing_entity(true, false, [1, 101, 1], touching));
    }

    #[test]
    fn the_actor_and_a_non_living_entity_do_not_obstruct() {
        let cow = [[1.2, 101.0, 1.2], [1.8, 102.4, 1.8]];
        assert!(
            !obstructing_entity(false, false, [1, 101, 1], cow),
            "an item entity in the cell does not stop a placement"
        );
        assert!(
            !obstructing_entity(true, true, [1, 101, 1], cow),
            "the clicking player never blocks their own fill"
        );
    }

    #[test]
    fn a_take_spends_the_main_inventory_before_the_off_hand() {
        // One item wanted, plenty in main: the main inventory pays (upstream's
        // first pool), the off hand is untouched.
        assert_eq!(take_split(1, 5, 3), (1, 0));
        // Nothing in main: the off hand pays (upstream's last loose pool).
        assert_eq!(take_split(1, 0, 3), (0, 1));
        // A short main inventory pays what it has, the off hand the rest.
        assert_eq!(take_split(3, 2, 3), (2, 1));
        // Never more than either pool holds.
        assert_eq!(take_split(9, 2, 3), (2, 3));
        assert_eq!(take_split(1, 0, 0), (0, 0));
    }

    #[test]
    fn a_container_take_drains_its_slots_front_first() {
        // Upstream's shulker and bundle handlers walk the item list in order and
        // shrink each matching stack until the wanted count is reached.
        assert_eq!(take_from_slots(3, &[1, 2, 5]), vec![1, 2, 0]);
        // A short container gives what it has, never more than wanted.
        assert_eq!(take_from_slots(9, &[1, 2]), vec![1, 2]);
        assert_eq!(take_from_slots(2, &[4, 4]), vec![2, 0]);
        // Nothing wanted takes nothing, and no slots is no plan.
        assert_eq!(take_from_slots(0, &[4, 4]), vec![0, 0]);
        assert_eq!(take_from_slots(3, &[]), Vec::<u32>::new());
    }

    #[test]
    fn a_container_component_pays_its_matching_entries_front_first() {
        // Upstream `HandlerShulkerbox` reads a shulker box's `minecraft:container`
        // list: countItems sums every matching stack, useItems walks the list in
        // order and shrinks each matching stack until the wanted count is reached.
        let contents = [
            ContainerEntry {
                id: "minecraft:stone".to_owned(),
                count: 2,
            },
            ContainerEntry {
                id: "minecraft:dirt".to_owned(),
                count: 5,
            },
            ContainerEntry {
                id: "minecraft:stone".to_owned(),
                count: 3,
            },
        ];
        // Counting: every matching entry, and nothing for an item it does not hold.
        assert_eq!(container_total(&contents, "minecraft:stone"), 5);
        assert_eq!(container_total(&contents, "minecraft:dirt"), 5);
        assert_eq!(container_total(&contents, "minecraft:gold_ingot"), 0);
        // Taking: front entry first, and never more than an entry holds.
        assert_eq!(
            container_take(4, &contents, "minecraft:stone"),
            vec![2, 0, 2]
        );
        assert_eq!(
            container_take(1, &contents, "minecraft:stone"),
            vec![1, 0, 0]
        );
        assert_eq!(
            container_take(9, &contents, "minecraft:stone"),
            vec![2, 0, 3]
        );
        assert_eq!(
            container_take(2, &contents, "minecraft:dirt"),
            vec![0, 2, 0]
        );
        // Nothing wanted takes nothing; no entries is no plan.
        assert_eq!(
            container_take(0, &contents, "minecraft:stone"),
            vec![0, 0, 0]
        );
        assert_eq!(container_take(3, &[], "minecraft:stone"), Vec::<u32>::new());
    }

    #[test]
    fn similar_blocks_are_the_upstream_default_dirt_family() {
        // Upstream default `SimilarBlocks` config group (one group).
        for other in [
            "minecraft:grass_block",
            "minecraft:coarse_dirt",
            "minecraft:podzol",
            "minecraft:mycelium",
            "minecraft:farmland",
            "minecraft:dirt_path",
            "minecraft:rooted_dirt",
        ] {
            assert!(is_similar("minecraft:dirt", other), "dirt ~ {other}");
            assert!(
                is_similar(other, "minecraft:grass_block"),
                "{other} ~ grass"
            );
        }
        // Cobblestone is NOT similar to stone upstream (no such group), and
        // unrelated families never match.
        assert!(!is_similar("minecraft:stone", "minecraft:cobblestone"));
        assert!(!is_similar("minecraft:dirt", "minecraft:stone"));
        assert!(!is_similar("minecraft:dirt", "minecraft:sand"));
    }

    #[test]
    fn a_similar_block_supports_the_plane() {
        assert!(support_matches(
            Match::Similar,
            "minecraft:dirt",
            "minecraft:dirt"
        ));
        assert!(support_matches(
            Match::Similar,
            "minecraft:dirt",
            "minecraft:grass_block"
        ));
        assert!(!support_matches(
            Match::Similar,
            "minecraft:stone",
            "minecraft:cobblestone"
        ));
        assert!(!support_matches(
            Match::Similar,
            "minecraft:dirt",
            "minecraft:stone"
        ));
    }

    #[test]
    fn the_supply_pool_is_the_target_first_then_similars_in_group_order() {
        // Present in inventory: podzol, dirt, grass_block, cobblestone.
        let present = [
            "minecraft:podzol",
            "minecraft:dirt",
            "minecraft:grass_block",
            "minecraft:cobblestone",
        ];
        assert_eq!(
            pool_order("minecraft:dirt", &present, Match::Similar),
            vec![
                "minecraft:dirt",
                "minecraft:grass_block",
                "minecraft:podzol"
            ],
            "target first, similars in group order, non-similars excluded"
        );
        // Target absent: similars still pool, in group order.
        assert_eq!(
            pool_order(
                "minecraft:dirt",
                &["minecraft:podzol", "minecraft:cobblestone"],
                Match::Similar
            ),
            vec!["minecraft:podzol"]
        );
        // Nothing similar present: empty pool.
        assert!(
            pool_order(
                "minecraft:stone",
                &["minecraft:cobblestone"],
                Match::Similar
            )
            .is_empty()
        );
    }

    #[test]
    fn a_similar_support_block_lets_the_plane_grow_over_it() {
        let mut world = TestWorld::new();
        world.blocks.insert([0, 64, 0], "minecraft:dirt".into());
        world
            .blocks
            .insert([1, 64, 0], "minecraft:grass_block".into());
        world.blocks.insert([2, 64, 0], "minecraft:podzol".into());
        // Clicked support is dirt; grass_block support is similar, stone is not.
        let placed = plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:dirt",
            27,
            PlanOptions::default(),
        );
        assert!(
            placed.contains(&[1, 64, 1]),
            "grass support is similar to dirt"
        );
        assert!(
            placed.contains(&[2, 64, 1]),
            "growth continues over similars"
        );
    }

    #[test]
    fn a_block_in_the_non_placable_tag_is_blacklisted() {
        // Upstream `StickUtil.placeBlock`: a block in `constructionstick:non_placable`
        // is denied (the snapshot is skipped). Unknown/unavailable (None) is
        // not a denial — the tag query failing open matches upstream's
        // other host-query refusals in this port.
        assert!(is_non_placable(Some(true)));
        assert!(!is_non_placable(Some(false)));
        assert!(!is_non_placable(None));
        assert_eq!(NON_PLACABLE_TAG, "constructionstick:non_placable");
    }

    #[test]
    fn an_off_hand_block_item_is_the_only_source() {
        // Upstream `SupplierInventory.getSupply`: an off-hand BlockItem
        // overrides the clicked block's item outright — even when the main
        // inventory holds the clicked item, the job draws (and places) the
        // off-hand block.
        assert_eq!(
            source_choice(Some(OffHandKind::BlockItem)),
            SourceChoice::OffHand
        );
        // A non-block item in the off hand (a plain stick, the stick itself)
        // supplies nothing: the clicked block's item stays the source.
        assert_eq!(
            source_choice(Some(OffHandKind::Other)),
            SourceChoice::Clicked
        );
        assert_eq!(source_choice(None), SourceChoice::Clicked);
    }

    #[test]
    fn a_different_support_block_is_not_copied() {
        let mut world = TestWorld::new();
        world.stone([0, 64, 0]);
        world.blocks.insert([1, 64, 0], "minecraft:dirt".into());
        let placed = plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            27,
            PlanOptions::default(),
        );
        assert_eq!(placed, vec![[0, 64, 1]]);
    }

    #[test]
    fn the_option_names_parse_to_their_enums() {
        assert_eq!(Match::from_name("exact"), Some(Match::Exact));
        assert_eq!(Match::from_name("SIMILAR"), Some(Match::Similar));
        assert_eq!(Match::from_name("any"), Some(Match::Any));
        assert_eq!(Match::from_name("nonsense"), None);
        assert_eq!(Match::default(), Match::Similar, "upstream's default");
        assert_eq!(Lock::from_name("horizontal"), Some(Lock::Horizontal));
        assert_eq!(Lock::from_name("Vertical"), Some(Lock::Vertical));
        assert_eq!(Lock::from_name("northsouth"), Some(Lock::NorthSouth));
        assert_eq!(Lock::from_name("eastwest"), Some(Lock::EastWest));
        assert_eq!(Lock::from_name("nolock"), Some(Lock::NoLock));
        assert_eq!(Lock::from_name("diagonal"), None);
        assert_eq!(Lock::default(), Lock::NoLock, "upstream's default");
    }

    #[test]
    fn exact_match_accepts_only_the_same_block() {
        // Upstream `StickOptions.matchBlocks`: exact is block identity,
        // similar adds the configured group, any accepts every non-air pair.
        assert!(support_matches(
            Match::Exact,
            "minecraft:dirt",
            "minecraft:dirt"
        ));
        assert!(!support_matches(
            Match::Exact,
            "minecraft:dirt",
            "minecraft:grass_block"
        ));
        assert!(support_matches(
            Match::Similar,
            "minecraft:dirt",
            "minecraft:grass_block"
        ));
        assert!(support_matches(
            Match::Any,
            "minecraft:dirt",
            "minecraft:stone"
        ));
        assert!(!support_matches(
            Match::Any,
            "minecraft:dirt",
            "minecraft:air"
        ));
    }

    #[test]
    fn exact_match_does_not_extend_the_supply_pool() {
        // Upstream `SupplierInventory.getSupply`: the similar set joins the pool
        // for every match mode but exact (any included).
        let present = ["minecraft:dirt", "minecraft:grass_block"];
        assert_eq!(
            pool_order("minecraft:dirt", &present, Match::Exact),
            vec!["minecraft:dirt"]
        );
        assert_eq!(
            pool_order("minecraft:dirt", &present, Match::Similar),
            vec!["minecraft:dirt", "minecraft:grass_block"]
        );
        assert_eq!(
            pool_order("minecraft:dirt", &present, Match::Any),
            vec!["minecraft:dirt", "minecraft:grass_block"]
        );
    }

    #[test]
    fn a_vertical_lock_grows_only_the_vertical_column() {
        let mut world = TestWorld::new();
        for x in -2..=2 {
            for y in 63..=65 {
                world.stone([x, y, 0]);
            }
        }
        let options = PlanOptions {
            match_mode: Match::Similar,
            lock: Lock::Vertical,
        };
        let placed = plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            9,
            options,
        );
        assert!(!placed.is_empty());
        assert!(
            placed.iter().all(|p| p[0] == 0),
            "a vertical lock never grows along x: {placed:?}"
        );
        assert!(placed.iter().any(|p| p[1] != 64), "it grows along y");
    }

    #[test]
    fn a_horizontal_lock_grows_only_the_horizontal_row() {
        let mut world = TestWorld::new();
        for x in -2..=2 {
            for y in 63..=65 {
                world.stone([x, y, 0]);
            }
        }
        let options = PlanOptions {
            match_mode: Match::Similar,
            lock: Lock::Horizontal,
        };
        let placed = plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            9,
            options,
        );
        assert!(!placed.is_empty());
        assert!(
            placed.iter().all(|p| p[1] == 64),
            "a horizontal lock never grows along y: {placed:?}"
        );
        assert!(placed.iter().any(|p| p[0] != 0), "it grows along x");
    }

    #[test]
    fn a_lock_that_disallows_the_face_places_nothing() {
        let mut world = TestWorld::new();
        for x in -2..=2 {
            for y in 63..=65 {
                world.stone([x, y, 0]);
            }
        }
        // Upstream only seeds the starting point when the face's plane is
        // allowed: a north-south lock never starts on a north/south face.
        let options = PlanOptions {
            match_mode: Match::Similar,
            lock: Lock::NorthSouth,
        };
        assert!(
            plan(
                &mut world,
                [0, 64, 0],
                [0, 0, 1],
                "minecraft:stone",
                9,
                options
            )
            .is_empty()
        );
        // ... and a horizontal lock never starts on a ceiling.
        let options = PlanOptions {
            match_mode: Match::Similar,
            lock: Lock::Horizontal,
        };
        assert!(
            plan(
                &mut world,
                [0, 65, 0],
                [0, -1, 0],
                "minecraft:stone",
                9,
                options
            )
            .is_empty()
        );
    }

    #[test]
    fn replace_off_refuses_a_non_air_replaceable_cell() {
        // Upstream `StickUtil.isPositionPlaceable`: a target must be air, or
        // replaceable with the `replace` option on. The snow layer is the
        // in-game case: the default stick fills it, a replace=off stick skips it.
        assert!(may_fill(Replace::On, Cell::Air));
        assert!(
            may_fill(Replace::Off, Cell::Air),
            "air is placeable either way"
        );
        assert!(may_fill(Replace::On, Cell::Replaceable));
        assert!(
            !may_fill(Replace::Off, Cell::Replaceable),
            "replace off: a non-air replaceable target is refused"
        );
        assert!(!may_fill(Replace::On, Cell::Occupied));
        assert!(!may_fill(Replace::Off, Cell::Occupied));
    }

    #[test]
    fn the_replace_option_defaults_on() {
        assert_eq!(Replace::default(), Replace::On, "upstream's default");
        assert_eq!(Replace::from_value(true), Replace::On);
        assert_eq!(Replace::from_value(false), Replace::Off);
    }

    #[test]
    fn the_angel_upgrade_selects_the_angel_action() {
        // Upstream `StickUpgradesSelectable.get()`: the selected upgrade's
        // template names the action. The port's list is in selection order.
        assert_eq!(action_of(&[ANGEL_UPGRADE]), StickAction::Angel);
        assert_eq!(
            action_of(&[ANGEL_UPGRADE, DESTRUCTION_UPGRADE]),
            StickAction::Angel,
            "first entry is selected"
        );
        assert_eq!(
            action_of(&[DESTRUCTION_UPGRADE, ANGEL_UPGRADE]),
            StickAction::Destruction
        );
        assert_eq!(
            action_of(&[DEFAULT_UPGRADE, ANGEL_UPGRADE]),
            StickAction::Construction,
            "the default first keeps construction"
        );
    }

    #[test]
    fn the_angel_range_is_its_step_cap() {
        // `StickJob.getSnapshots`: limit = min(remaining durability, the
        // action's own limit), and the angel action's limit is its range.
        assert_eq!(angel_steps(1, 59), 1, "the wooden tier reaches one cell");
        assert_eq!(angel_steps(16, 59), 16, "the netherite tier sixteen");
        assert_eq!(angel_steps(16, 2), 2, "a nearly spent stick steps twice");
        assert_eq!(angel_steps(8, 0), 0, "a spent stick steps nowhere");
    }

    #[test]
    fn the_angel_steps_through_the_wall_to_the_first_placeable_cell() {
        let mut world = TestWorld::new();
        for x in -1..=1 {
            for y in 63..=65 {
                world.stone([x, y, 0]);
            }
        }
        // Clicked on the wall's south face: the first cell opposite the face
        // is the wall's north side, which is air, so the angel places there.
        assert_eq!(
            angel_target(&mut world, [0, 64, 0], [0, 0, 1], 4),
            Some([0, 64, -1])
        );
        // A cell a placement cannot be built for is stepped past...
        world.stone([0, 64, -1]);
        assert_eq!(
            angel_target(&mut world, [0, 64, 0], [0, 0, 1], 4),
            Some([0, 64, -2])
        );
        // ...and the range bounds the walk.
        assert_eq!(angel_target(&mut world, [0, 64, 0], [0, 0, 1], 1), None);
        assert_eq!(
            angel_target(&mut world, [0, 64, 0], [0, 0, 1], 2),
            Some([0, 64, -2])
        );
        // No steps, no target; a zero normal is not a face.
        assert_eq!(angel_target(&mut world, [0, 64, 0], [0, 0, 1], 0), None);
        assert_eq!(angel_target(&mut world, [0, 64, 0], [0, 0, 0], 4), None);
    }

    #[test]
    fn the_replacement_upgrade_selects_the_replacement_action() {
        // Upstream `StickUpgradesSelectable.get()`: the selected upgrade's
        // template names the action. The port's list is in selection order.
        assert_eq!(action_of(&[REPLACEMENT_UPGRADE]), StickAction::Replacement);
        assert_eq!(
            action_of(&[REPLACEMENT_UPGRADE, ANGEL_UPGRADE]),
            StickAction::Replacement,
            "first entry is selected"
        );
        assert_eq!(
            action_of(&[ANGEL_UPGRADE, REPLACEMENT_UPGRADE]),
            StickAction::Angel
        );
    }

    struct ReplaceTestWorld {
        blocks: HashMap<[i32; 3], String>,
        unremovable: HashSet<[i32; 3]>,
    }

    impl ReplaceTestWorld {
        fn new() -> Self {
            ReplaceTestWorld {
                blocks: HashMap::new(),
                unremovable: HashSet::new(),
            }
        }
        fn wall(&mut self) {
            for x in -2..=2 {
                for y in 63..=65 {
                    self.blocks.insert([x, y, 0], "minecraft:stone".into());
                }
            }
        }
    }

    impl ReplaceWorld for ReplaceTestWorld {
        fn block(&mut self, pos: [i32; 3]) -> Option<String> {
            self.blocks.get(&pos).cloned()
        }
        fn replaceable(&mut self, pos: [i32; 3]) -> bool {
            !self.unremovable.contains(&pos)
        }
    }

    #[test]
    fn replacement_swaps_the_clicked_plane_for_the_new_block() {
        let mut world = ReplaceTestWorld::new();
        world.wall();
        let cells = replace_plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            "minecraft:dirt",
            27,
            PlanOptions::default(),
        );
        assert_eq!(cells.len(), 15, "the whole 5x3 wall");
        assert!(
            cells.contains(&[0, 64, 0]),
            "the clicked block itself is the anchor"
        );
        assert!(cells.iter().all(|p| p[2] == 0), "the wall's own plane");
        // The tier limit caps it, clicked cell first.
        let capped = replace_plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            "minecraft:dirt",
            1,
            PlanOptions::default(),
        );
        assert_eq!(capped, vec![[0, 64, 0]]);
    }

    #[test]
    fn a_cell_already_holding_the_new_block_is_skipped_without_forwarding() {
        let mut world = ReplaceTestWorld::new();
        world.blocks.insert([0, 64, 0], "minecraft:stone".into());
        world.blocks.insert([1, 64, 0], "minecraft:dirt".into());
        world.blocks.insert([2, 64, 0], "minecraft:stone".into());
        world.blocks.insert([-1, 64, 0], "minecraft:stone".into());
        // A horizontal lock keeps the row the only reachable set.
        let options = PlanOptions {
            match_mode: Match::Similar,
            lock: Lock::Horizontal,
        };
        let cells = replace_plan(
            &mut world,
            [0, 64, 0],
            [0, 0, 1],
            "minecraft:stone",
            "minecraft:dirt",
            9,
            options,
        );
        assert!(cells.contains(&[0, 64, 0]));
        assert!(!cells.contains(&[1, 64, 0]), "already dirt");
        assert!(
            !cells.contains(&[2, 64, 0]),
            "growth cannot pass the already-new cell"
        );
        assert!(cells.contains(&[-1, 64, 0]));
    }

    #[test]
    fn a_non_replaceable_cell_is_skipped_and_does_not_forward() {
        let mut world = ReplaceTestWorld::new();
        for y in 63..=66 {
            world.blocks.insert([0, y, 0], "minecraft:stone".into());
        }
        // A vertical lock makes the column the only reachable set, so a
        // skipped cell cuts the growth above it.
        let options = PlanOptions {
            match_mode: Match::Similar,
            lock: Lock::Vertical,
        };
        world.unremovable.insert([0, 64, 0]);
        let cells = replace_plan(
            &mut world,
            [0, 63, 0],
            [0, 0, 1],
            "minecraft:stone",
            "minecraft:dirt",
            9,
            options,
        );
        assert_eq!(cells, vec![[0, 63, 0]], "the unremovable cell stops it");
    }

    #[test]
    fn the_player_centre_is_halfway_up_the_body() {
        // Upstream `StickUtil.entityPositionVec`: (x, y + bbHeight / 2, z).
        let centre = player_centre([0.0, 100.0, 3.0], [0.6, 1.8]);
        assert_eq!(centre[0], 0.0);
        assert!(
            (centre[1] - 100.9).abs() < 1e-9,
            "feet + half the height: {}",
            centre[1]
        );
        assert_eq!(centre[2], 3.0);
    }

    #[test]
    fn block_coordinates_round_like_vanilla() {
        // `Math.round` is `floor(v + 0.5)`: halves round up, also for negatives
        // (Rust's `round` sends -0.5 to -1; vanilla sends it to 0).
        assert_eq!(block_coord(0.49), 0);
        assert_eq!(block_coord(0.5), 1);
        assert_eq!(block_coord(100.9), 101);
        assert_eq!(block_coord(5.0), 5);
        assert_eq!(block_coord(-0.5), 0);
        assert_eq!(block_coord(-0.6), -1);
        assert_eq!(block_coord(-1.5), -1);
    }

    #[test]
    fn a_look_vector_names_its_dominant_direction() {
        // Vanilla `Direction.getNearest`: the largest component wins; a tie keeps
        // the earlier direction in the order down, up, north, south, west, east.
        assert_eq!(look_normal([0.0, 0.0, 1.0]), [0, 0, 1]);
        assert_eq!(look_normal([0.0, 0.0, -1.0]), [0, 0, -1]);
        assert_eq!(look_normal([0.0, -1.0, 0.0]), [0, -1, 0]);
        assert_eq!(look_normal([1.0, 0.0, 0.0]), [1, 0, 0]);
        let tie = std::f64::consts::FRAC_1_SQRT_2;
        assert_eq!(look_normal([tie, 0.0, tie]), [0, 0, 1], "south before east");
        assert_eq!(
            look_normal([-tie, 0.0, -tie]),
            [0, 0, -1],
            "north before west"
        );
    }

    #[test]
    fn the_angel_air_guard_refuses_only_past_ten_blocks_of_fall() {
        // Upstream `ActionAngel.getSnapshotsFromAir` refuses the air path while
        // a survival player has fallen more than ten blocks (`fallDistance >
        // 10`): a fall of at most ten still runs, and an unavailable read never
        // refuses (this port's host-query rule).
        assert!(angel_air_allowed(false, Some(0.0), false));
        assert!(
            angel_air_allowed(false, Some(5.5), false),
            "a short fall still places"
        );
        assert!(
            angel_air_allowed(false, Some(10.0), false),
            "exactly ten blocks is not more than ten"
        );
        assert!(
            !angel_air_allowed(false, Some(10.5), false),
            "past ten blocks refuses"
        );
        assert!(!angel_air_allowed(false, Some(11.0), false));
        assert!(
            angel_air_allowed(false, None, false),
            "an unknown read never refuses"
        );
        assert!(
            angel_air_allowed(true, Some(11.0), false),
            "creative skips the guard"
        );
        assert!(
            angel_air_allowed(false, Some(11.0), true),
            "the AngelFalling config lifts the guard"
        );
    }

    #[test]
    fn the_angel_air_target_is_two_blocks_along_the_look() {
        let mut world = TestWorld::new();
        let centre = player_centre([0.0, 100.0, 3.0], [0.6, 1.8]);
        // round((0, 100.9, 3) + 2 * south) = (0, 101, 5).
        assert_eq!(
            angel_air_target(&mut world, centre, [0.0, 0.0, 1.0]),
            Some([0, 101, 5])
        );
        // Looking down moves the cell down as well.
        assert_eq!(
            angel_air_target(&mut world, centre, [0.0, -1.0, 0.0]),
            Some([0, 99, 3])
        );
        // A cell a placement cannot be built for refuses the use.
        world.occupied([0, 101, 5]);
        assert_eq!(angel_air_target(&mut world, centre, [0.0, 0.0, 1.0]), None);
    }

    #[test]
    fn a_smithing_input_refuses_a_base_that_already_carries_upgrades() {
        // Upstream `SmithingApplyUpgradeRecipe.matches` refuses a stick that
        // already carries the template's upgrade component (and one that is
        // not upgradeable). The port's carried smithing recipes are vanilla
        // transforms whose static result component replaces the whole
        // `upgrades` list, so a base carrying ANY upgrade is refused: applying
        // another template would silently lose the installed one.
        assert!(!smithing_input_refused(SMITHING_BASE_SLOT, &[], &[]));
        assert!(smithing_input_refused(
            SMITHING_BASE_SLOT,
            &[ANGEL_UPGRADE],
            &[]
        ));
        // The template and the addition are refused while the base slot holds
        // an upgraded stick; otherwise the placement order would bypass the
        // rule (base first, then the template).
        assert!(!smithing_input_refused(SMITHING_TEMPLATE_SLOT, &[], &[]));
        assert!(smithing_input_refused(
            SMITHING_TEMPLATE_SLOT,
            &[],
            &[ANGEL_UPGRADE]
        ));
        assert!(smithing_input_refused(
            SMITHING_ADDITION_SLOT,
            &[],
            &[ANGEL_UPGRADE]
        ));
        // The result slot and the player's inventory are never refused by it.
        assert!(!smithing_input_refused(
            SMITHING_RESULT_SLOT,
            &[],
            &[ANGEL_UPGRADE]
        ));
        assert!(!smithing_input_refused(
            40,
            &[ANGEL_UPGRADE],
            &[ANGEL_UPGRADE]
        ));
    }

    #[test]
    fn a_random_pool_draws_uniformly_among_distinct_sources() {
        // SupplierRandom's RandomPool: every distinct block item is added with
        // weight 1 (`RandomPool.add` -> `addWithWeight(element, 1)`), and the
        // pool resets for each planned cell, so a cell draws uniformly among
        // the sources that still hold something - not by stack count.
        let remaining = [3, 0, 1];
        assert_eq!(random_pool_draw(&remaining, 0), Some(0));
        assert_eq!(
            random_pool_draw(&remaining, 1),
            Some(2),
            "the second live source, though the first holds 3"
        );
        assert_eq!(random_pool_draw(&remaining, 2), None, "past the pool");
        assert_eq!(random_pool_draw(&[0, 0], 0), None, "an empty pool");
    }

    #[test]
    fn the_battery_tiers_match_upstreams_storage() {
        // ConstructionConfig.java:119-123: the five tiers' battery storage.
        let storage = |item| stick_for(item).expect("a stick").battery;
        assert_eq!(storage(WOODEN_STICK), 5_000);
        assert_eq!(storage(COPPER_STICK), 10_000);
        assert_eq!(storage(IRON_STICK), 25_000);
        assert_eq!(storage(DIAMOND_STICK), 100_000);
        assert_eq!(storage(NETHERITE_STICK), 200_000);
    }

    #[test]
    fn a_battery_holds_one_block_per_ten_energy() {
        // batteryUsage is 10 per block (ConstructionConfig) and ItemStickBasic's
        // remainingDurability is energy / usage.
        assert_eq!(battery_blocks(200, BATTERY_USAGE), 20);
        assert_eq!(battery_blocks(10, BATTERY_USAGE), 1);
        assert_eq!(battery_blocks(9, BATTERY_USAGE), 0, "less than one block");
        assert_eq!(battery_blocks(25, 10), 2);
        assert_eq!(
            battery_blocks(100, 0),
            0,
            "a zero usage must not divide by zero"
        );
    }

    #[test]
    fn the_battery_upgrade_is_read_from_the_upgrade_list() {
        assert!(has_battery(&[BATTERY_UPGRADE]));
        assert!(has_battery(&["constructionstick:angel", BATTERY_UPGRADE]));
        assert!(!has_battery(&["constructionstick:angel"]));
        assert!(!has_battery(&[]));
    }

    #[test]
    fn the_unbreakable_upgrade_is_read_from_the_upgrade_list() {
        // Upstream `ItemStickBasic.remainingDurability` checks the unbreakable
        // presence component first and answers `Integer.MAX_VALUE`; the port's
        // one list carries it as an id.
        assert!(has_unbreakable(&[UNBREAKABLE_UPGRADE]));
        assert!(has_unbreakable(&[ANGEL_UPGRADE, UNBREAKABLE_UPGRADE]));
        assert!(!has_unbreakable(&[BATTERY_UPGRADE]));
        assert!(!has_unbreakable(&[]));
    }

    #[test]
    fn the_use_pool_is_unbreakable_then_battery_then_durability() {
        // The precedence of `ItemStickBasic.remainingDurability`: unbreakable
        // first (unlimited), then the battery's energy, then the durability.
        assert_eq!(use_pool(&[]), UsePool::Durability);
        assert_eq!(use_pool(&[ANGEL_UPGRADE]), UsePool::Durability);
        assert_eq!(use_pool(&[BATTERY_UPGRADE]), UsePool::Energy);
        assert_eq!(use_pool(&[UNBREAKABLE_UPGRADE]), UsePool::Unlimited);
        // A forced pair (the smithing table refuses it): unbreakable wins, as
        // upstream's read order does.
        assert_eq!(
            use_pool(&[BATTERY_UPGRADE, UNBREAKABLE_UPGRADE]),
            UsePool::Unlimited
        );
    }

    #[test]
    fn the_battery_and_unbreakable_upgrades_are_incompatible() {
        // Upstream `ItemBatteryTemplate.incompatibleWith` and
        // `ItemUnbreakableTemplate.incompatibleWith` name each other.
        assert!(upgrades_incompatible(
            &[BATTERY_UPGRADE],
            &[UNBREAKABLE_UPGRADE]
        ));
        assert!(upgrades_incompatible(
            &[UNBREAKABLE_UPGRADE],
            &[BATTERY_UPGRADE]
        ));
        assert!(!upgrades_incompatible(
            &[ANGEL_UPGRADE],
            &[UNBREAKABLE_UPGRADE]
        ));
        assert!(!upgrades_incompatible(&[], &[UNBREAKABLE_UPGRADE]));
        assert!(!upgrades_incompatible(&[BATTERY_UPGRADE], &[ANGEL_UPGRADE]));
    }

    /// A config text shaped like the NeoForge file upstream writes: sections,
    /// comments, ints, booleans and a multi-line string list.
    const SAMPLE_CONFIG: &str = "\
# Construction Sticks config
[wooden_stick]
\tdurability = 59
\tbatteryStorage = 5000
\tbatteryUsage = 4
\tlimit = 7
\tangel = 1
\tdestruction = 1
\tupgradeable = true
[misc]
\tMaxRange = 12
\tUndoHistory = 3
\tAngelFalling = true
\tSimilarBlocks = [
\t\t\"minecraft:stone;minecraft:cobblestone\",
\t\t\"minecraft:dirt;minecraft:grass_block\"
\t]
[blockentity]
\tBEList = [\"chiselsandbits\", \"mekanism\"]
\tBEWhitelist = true
";

    #[test]
    fn a_config_file_overrides_the_baked_defaults() {
        // The config file is the mod's ConstructionConfig: every value read
        // replaces the baked upstream default.
        let config = parse_config(SAMPLE_CONFIG);
        assert_eq!(config.max_range, 12);
        assert_eq!(config.undo_history, 3);
        assert!(config.angel_falling);
        assert!(config.be_whitelist);
        assert_eq!(config.be_list, ["chiselsandbits", "mekanism"]);
        assert_eq!(
            config.similar_groups().len(),
            2,
            "one group per ;-separated entry"
        );
        let wooden = config.stick(WOODEN_STICK).expect("the wooden tier");
        assert_eq!(wooden.limit, 7, "the tier limit is configurable");
        assert_eq!(wooden.battery_usage, 4, "batteryUsage is per tier");
        assert_eq!(wooden.durability, 59);
        // A tier the file does not name keeps its default.
        assert_eq!(
            config
                .stick(NETHERITE_STICK)
                .expect("the netherite tier")
                .limit,
            1024
        );
    }

    #[test]
    fn an_absent_or_unreadable_config_keeps_the_upstream_defaults() {
        // Whatever the file says that the parser cannot use leaves the
        // upstream default in place: a missing file, a broken section line,
        // a wrong type.
        assert_eq!(parse_config(""), Config::default());
        let broken = parse_config("[broken\nMaxRange = not-a-number\n");
        assert_eq!(broken, Config::default());
        let default = Config::default();
        assert_eq!(default.max_range, 100);
        assert!(!default.angel_falling);
        assert_eq!(default.stick(WOODEN_STICK).expect("a tier").limit, 3);
        assert_eq!(
            default.stick(WOODEN_STICK).expect("a tier").battery_usage,
            10
        );
    }

    #[test]
    fn the_max_range_is_chebyshev_in_x_and_z() {
        // StickUtil.blockDistance: max(|dx|, |dz|), y ignored; MaxRange 0 is
        // unlimited.
        assert!(within_range([0, 100, 2], [2, 0, 0], 2));
        assert!(!within_range([0, 100, 2], [3, 0, 0], 2));
        assert!(within_range([0, 100, 2], [0, 64, 0], 2));
        assert!(within_range([5, 0, 5], [-1000, 300, -1000], 0));
    }

    #[test]
    fn the_similar_groups_come_from_the_config() {
        // The custom group makes cobblestone similar to stone; the baked
        // upstream default (the dirt family) does not.
        let config = parse_config(SAMPLE_CONFIG);
        assert!(is_similar_in(
            config.similar_groups(),
            "minecraft:stone",
            "minecraft:cobblestone"
        ));
        assert!(!is_similar("minecraft:stone", "minecraft:cobblestone"));
        // The supply pool follows the same groups.
        let present = ["minecraft:cobblestone"];
        assert_eq!(
            pool_order_in(
                config.similar_groups(),
                "minecraft:stone",
                &present,
                Match::Similar
            ),
            vec!["minecraft:cobblestone"]
        );
        assert!(pool_order("minecraft:stone", &present, Match::Similar).is_empty());
    }

    #[test]
    fn the_blockentity_list_decides_by_block_id_namespace_and_whitelist() {
        // StickUtil.isTEAllowed reads the block's registry id (not the block
        // entity type's): a state without a block entity is always allowed,
        // and otherwise a listed id or namespace is denied by a blacklist (the
        // default) and allowed only by a whitelist.
        let default = Config::default();
        let chest = "minecraft:chest";
        let mc = "minecraft";
        let listed_ns = ["minecraft".to_owned()];
        let listed_id = [chest.to_owned()];
        // No block entity: always allowed, whatever the list says.
        assert!(is_te_allowed(false, &listed_ns, false, chest, mc));
        // The default blacklist names other mods' namespaces: a chest passes.
        assert!(is_te_allowed(false, &default.be_list, true, chest, mc));
        // A blacklist denies a namespace or a full id it names.
        assert!(!is_te_allowed(false, &listed_ns, true, chest, mc));
        assert!(!is_te_allowed(false, &listed_id, true, chest, mc));
        // A whitelist inverts: only a listed id/namespace is allowed.
        assert!(is_te_allowed(true, &listed_ns, true, chest, mc));
        assert!(!is_te_allowed(true, &default.be_list, true, chest, mc));
    }

    #[test]
    fn the_angel_falling_config_lifts_the_fall_guard() {
        // ActionAngel.getSnapshotsFromAir: creative, or AngelFalling, or a
        // fall of at most ten blocks, from `Entity.fallDistance`.
        assert!(!angel_air_allowed(false, Some(11.0), false));
        assert!(angel_air_allowed(false, Some(11.0), true));
        assert!(angel_air_allowed(false, Some(3.0), false));
        assert!(angel_air_allowed(true, Some(11.0), false));
    }

    #[test]
    fn the_direction_option_names_its_values() {
        // StickOptions.DIRECTION serialises target/player; target is the default.
        assert_eq!(Direction::default(), Direction::Target);
        assert_eq!(Direction::from_name("target"), Some(Direction::Target));
        assert_eq!(Direction::from_name("player"), Some(Direction::Player));
        assert_eq!(Direction::from_name("sideways"), None);
    }

    #[test]
    fn the_supporting_blocks_orientation_is_copied_onto_the_placement() {
        // PlaceSnapshot.java:107-124: facing/rotation/axis/half/shape are copied
        // from the supporting block when both states have them.
        let placed = "minecraft:oak_stairs[facing=north,half=bottom]";
        let support = "minecraft:oak_stairs[facing=east,half=top]";
        assert_eq!(
            copy_orientation(placed, support).as_deref(),
            Some("minecraft:oak_stairs[facing=east,half=top]")
        );
        // waterlogged is not in the list: the placement keeps its own value.
        let wet = "minecraft:oak_stairs[facing=north,waterlogged=true]";
        let dry_support = "minecraft:oak_stairs[facing=east,waterlogged=false]";
        assert_eq!(
            copy_orientation(wet, dry_support).as_deref(),
            Some("minecraft:oak_stairs[facing=east,waterlogged=true]")
        );
    }

    #[test]
    fn only_properties_both_states_carry_are_copied() {
        // The support's axis has no counterpart on the hopper, so it is left
        // out; the shared facing is copied.
        let hopper = "minecraft:hopper[facing=down,enabled=true]";
        let stair = "minecraft:oak_stairs[facing=east,axis=y]";
        assert_eq!(
            copy_orientation(hopper, stair).as_deref(),
            Some("minecraft:hopper[facing=east,enabled=true]")
        );
        // A placement without properties stays itself.
        let dirt = "minecraft:dirt";
        assert_eq!(copy_orientation(dirt, stair).as_deref(), Some(dirt));
    }

    #[test]
    fn a_double_slabs_type_is_not_copied() {
        // PlaceSnapshot refuses only SlabType.DOUBLE; bottom/top are copied.
        let placed = "minecraft:smooth_stone_slab[type=bottom]";
        let double = "minecraft:oak_slab[type=double]";
        let top = "minecraft:oak_slab[type=top]";
        assert_eq!(copy_orientation(placed, double).as_deref(), Some(placed));
        assert_eq!(
            copy_orientation(placed, top).as_deref(),
            Some("minecraft:smooth_stone_slab[type=top]")
        );
    }

    #[test]
    fn a_malformed_state_is_refused() {
        assert_eq!(
            copy_orientation("minecraft:oak_stairs[facing=east", "minecraft:stone"),
            None
        );
        assert_eq!(
            copy_orientation("minecraft:oak_stairs", "minecraft:stone[x]"),
            None
        );
        assert_eq!(
            copy_orientation("minecraft:oak_stairs[facing=east]extra", "minecraft:stone"),
            None
        );
    }

    #[test]
    fn the_player_direction_keeps_the_placement_orientation() {
        // PlaceSnapshot: target mode copies; player mode keeps vanilla's
        // getStateForPlacement answer, even when the support disagrees.
        let placed = "minecraft:oak_stairs[facing=north,half=bottom]";
        let support = "minecraft:oak_stairs[facing=east,half=top]";
        assert_eq!(
            orient(Direction::Player, placed, support).as_deref(),
            Some(placed)
        );
        assert_eq!(
            orient(Direction::Target, placed, support).as_deref(),
            Some("minecraft:oak_stairs[facing=east,half=top]")
        );
        // Player mode never reads the support, so a malformed one is harmless;
        // a malformed placement state is refused in both modes.
        assert_eq!(
            orient(Direction::Player, "minecraft:dirt", "bad[x]").as_deref(),
            Some("minecraft:dirt")
        );
        assert_eq!(
            orient(
                Direction::Player,
                "minecraft:oak_stairs[facing",
                "minecraft:dirt"
            ),
            None
        );
        assert_eq!(
            orient(
                Direction::Target,
                "minecraft:oak_stairs",
                "minecraft:dirt[x]"
            ),
            None
        );
    }

    #[test]
    fn the_click_point_moves_with_the_cell() {
        // StickItemUseContext.getBlockHitVec: hit + (clicked - cell).
        let hit = [0.5, 101.25, 0.75];
        assert_eq!(hit_in_cell(hit, [0, 101, 0], [0, 101, 0]), hit);
        assert_eq!(
            hit_in_cell(hit, [0, 101, 0], [1, 100, -1]),
            [-0.5, 102.25, 1.75]
        );
    }

    #[test]
    fn the_air_click_is_a_miss_anchored_at_the_player() {
        // ItemStick.use: BlockHitResult.miss(look, fromVector(look), blockPosition()).
        // The hit location is the look vector itself (not the eye position), the
        // face is the look's dominant axis and the clicked block is the one the
        // player stands in. ActionAngel.getSnapshotsFromAir hands this hit to
        // getPlaceSnapshot, so the stair's getStateForPlacement reads it too.
        let (hit, face, clicked) = air_click([0.0, 0.0, -1.0], [4, 100, -3]);
        assert_eq!(hit, [0.0, 0.0, -1.0]);
        assert_eq!(face, [0, 0, -1]);
        assert_eq!(clicked, [4, 100, -3]);
        // StickItemUseContext translates it into the computed cell:
        // hit + (clicked - cell), exactly as for a block click.
        assert_eq!(hit_in_cell(hit, clicked, [4, 101, -5]), [0.0, -1.0, 1.0]);
    }

    #[test]
    fn the_last_readout_reports_both_states_and_survival() {
        assert_eq!(
            last_line(
                "minecraft:oak_stairs[facing=north]",
                "minecraft:oak_stairs[facing=east]",
                true
            ),
            "last placement=minecraft:oak_stairs[facing=north] placed=minecraft:oak_stairs[facing=east] survive=true"
        );
        assert_eq!(
            last_line("minecraft:torch", "minecraft:torch", false),
            "last placement=minecraft:torch placed=minecraft:torch survive=false"
        );
    }

    #[test]
    fn one_place_sound_per_job() {
        // StickJob.doIt plays one sound after its loop, from the first executed
        // snapshot, however many blocks the job executed; an empty job plays none.
        assert_eq!(place_sound_count(0), 0);
        assert_eq!(place_sound_count(1), 1);
        assert_eq!(place_sound_count(3), 1);
        assert_eq!(place_sound_count(1024), 1);
    }

    #[test]
    fn the_direction_option_cycles_between_its_two_values() {
        // OptionEnum.next: the ordinal plus one modulo the enum's values, read
        // from the component's text. An absent or unknown value reads as the
        // default (target) before it cycles, as OptionEnum's constructor does.
        assert_eq!(next_direction("target"), "player");
        assert_eq!(next_direction("player"), "target");
        assert_eq!(next_direction(""), "player");
        assert_eq!(next_direction("garbage"), "player");
    }

    #[test]
    fn the_lock_option_cycles_through_its_five_values() {
        // OptionEnum.next over StickOptions.LOCK's declaration order
        // (HORIZONTAL, VERTICAL, NORTHSOUTH, EASTWEST, NOLOCK). An absent or
        // unknown value reads as the default (nolock) before it cycles.
        assert_eq!(next_lock("nolock"), "horizontal");
        assert_eq!(next_lock("horizontal"), "vertical");
        assert_eq!(next_lock("vertical"), "northsouth");
        assert_eq!(next_lock("northsouth"), "eastwest");
        assert_eq!(next_lock("eastwest"), "nolock");
        assert_eq!(next_lock(""), "horizontal");
        assert_eq!(next_lock("garbage"), "horizontal");
    }

    #[test]
    fn the_match_option_cycles_through_its_three_values() {
        // OptionEnum.next over StickOptions.MATCH's declaration order
        // (EXACT, SIMILAR, ANY); the default is SIMILAR.
        assert_eq!(next_match("similar"), "any");
        assert_eq!(next_match("any"), "exact");
        assert_eq!(next_match("exact"), "similar");
        assert_eq!(next_match(""), "any");
        assert_eq!(next_match("garbage"), "any");
    }

    #[test]
    fn the_boolean_options_toggle() {
        // OptionBoolean: the keybind sets the negation of the current value
        // (KeybindHandler's toggle_random); replace defaults on, random off.
        assert!(!next_replace(true));
        assert!(next_replace(false));
        assert!(next_random(false));
        assert!(!next_random(true));
    }

    #[test]
    fn the_upgrade_list_rotates_its_first_entry_to_the_end() {
        // StickUpgradesSelectable.next: the selected upgrade moves to the next
        // installed one, wrapping around. The port's list keeps the first entry
        // active (action_of), so the cycle is a rotation; a list with fewer than
        // two entries has nothing to cycle to and stays as it is.
        assert_eq!(next_upgrade(&["a", "b"]), ["b", "a"]);
        assert_eq!(next_upgrade(&["a", "b", "c"]), ["b", "c", "a"]);
        assert_eq!(next_upgrade(&["a"]), ["a"]);
        assert_eq!(next_upgrade(&[]), Vec::<&str>::new());
    }

    #[test]
    fn an_undo_journal_reverts_a_job_newest_first() {
        // UndoHistory.HistoryEntry.undo restores each snapshot; a job's cells
        // are restored in reverse write order, each putting back the state
        // before the write and returning the item it cost.
        let mut job = UndoJob::new("minecraft:overworld");
        job.record(UndoCell {
            pos: [0, 100, 1],
            before: "minecraft:air".into(),
            after: "minecraft:stone".into(),
            cost: Some("minecraft:stone".into()),
        });
        job.record(UndoCell {
            pos: [1, 100, 1],
            before: "minecraft:snow[layers=1]".into(),
            after: "minecraft:stone".into(),
            cost: Some("minecraft:stone".into()),
        });
        assert_eq!(
            undo_journal(&job),
            vec![
                UndoStep {
                    pos: [1, 100, 1],
                    state: "minecraft:snow[layers=1]".into(),
                    cost: Some("minecraft:stone".into()),
                },
                UndoStep {
                    pos: [0, 100, 1],
                    state: "minecraft:air".into(),
                    cost: Some("minecraft:stone".into()),
                },
            ]
        );
    }

    #[test]
    fn an_undo_journal_skips_a_cell_the_job_left_unchanged() {
        // A write that changed nothing has nothing to restore: reverting it
        // would only put the same state back.
        let mut job = UndoJob::new("minecraft:overworld");
        job.record(UndoCell {
            pos: [0, 0, 0],
            before: "minecraft:stone".into(),
            after: "minecraft:stone".into(),
            cost: None,
        });
        assert!(undo_journal(&job).is_empty());
    }

    /// The world queries of an undo, all permissive by default.
    struct FakeRestore {
        in_world: bool,
        may_interact: bool,
        clear: bool,
        obstructed: bool,
        blocked: Vec<[i32; 3]>,
    }

    impl Default for FakeRestore {
        fn default() -> Self {
            FakeRestore {
                in_world: true,
                may_interact: true,
                clear: true,
                obstructed: false,
                blocked: Vec::new(),
            }
        }
    }

    impl RestoreWorld for FakeRestore {
        fn in_world(&mut self, _pos: [i32; 3]) -> bool {
            self.in_world
        }
        fn may_interact(&mut self, _pos: [i32; 3]) -> bool {
            self.may_interact
        }
        fn clear(&mut self, pos: [i32; 3]) -> bool {
            self.clear && !self.blocked.contains(&pos)
        }
        fn obstructed(&mut self, _pos: [i32; 3], _state: &str) -> bool {
            self.obstructed
        }
    }

    #[test]
    fn a_restore_needs_a_clear_cell_and_a_permitted_player() {
        // DestroySnapshot.canRestore: the position is in the world and
        // modifiable; creative ignores the rest; survival needs the cell empty
        // or replaceable and no entity colliding with the restored block.
        let mut world = FakeRestore::default();
        assert!(can_restore(&mut world, [0, 0, 0], "minecraft:stone", false));
        world.in_world = false;
        assert!(!can_restore(
            &mut world,
            [0, 0, 0],
            "minecraft:stone",
            false
        ));
        world.in_world = true;
        world.may_interact = false;
        assert!(!can_restore(
            &mut world,
            [0, 0, 0],
            "minecraft:stone",
            false
        ));
        world.may_interact = true;
        world.clear = false;
        assert!(!can_restore(
            &mut world,
            [0, 0, 0],
            "minecraft:stone",
            false
        ));
        world.clear = true;
        world.obstructed = true;
        assert!(!can_restore(
            &mut world,
            [0, 0, 0],
            "minecraft:stone",
            false
        ));
        // Creative ignores the cell's content and the entities, never the
        // player's permission.
        assert!(can_restore(&mut world, [0, 0, 0], "minecraft:stone", true));
        world.may_interact = false;
        assert!(!can_restore(&mut world, [0, 0, 0], "minecraft:stone", true));
    }

    #[test]
    fn an_undo_attempt_keeps_the_cells_it_cannot_restore() {
        // The guard is per cell: the restorable cells run newest first, the
        // refused one stays in the job for a later undo.
        let mut job = UndoJob::guarded("minecraft:overworld");
        for (x, before) in [
            (0, "minecraft:air"),
            (1, "minecraft:snow[layers=1]"),
            (2, "minecraft:air"),
        ] {
            job.record(UndoCell {
                pos: [x, 0, 0],
                before: before.into(),
                after: "minecraft:stone".into(),
                cost: Some("minecraft:stone".into()),
            });
        }
        let mut world = FakeRestore {
            blocked: vec![[1, 0, 0]],
            ..FakeRestore::default()
        };
        let attempt = undo_attempt(&mut world, &job, false);
        assert_eq!(
            attempt
                .steps
                .iter()
                .map(|step| step.pos)
                .collect::<Vec<_>>(),
            vec![[2, 0, 0], [0, 0, 0]],
            "newest first, the blocked cell skipped"
        );
        assert_eq!(attempt.kept, vec![job.cells[1].clone()]);
        assert!(!attempt.complete());
        // Nothing blocked: the whole journal runs and the entry can go.
        world.blocked.clear();
        let attempt = undo_attempt(&mut world, &job, false);
        assert_eq!(attempt.steps.len(), 3);
        assert!(attempt.complete());
    }

    #[test]
    fn a_placement_undo_ignores_the_world_guard() {
        // PlaceSnapshot.canRestore is true: the undo removes the placed block
        // even though the cell still holds it (the guard would call that
        // occupied and refuse), and returns its cost.
        let mut job = UndoJob::new("minecraft:overworld");
        job.record(UndoCell {
            pos: [0, 0, 0],
            before: "minecraft:air".into(),
            after: "minecraft:stone".into(),
            cost: Some("minecraft:stone".into()),
        });
        let mut world = FakeRestore {
            clear: false,
            ..FakeRestore::default()
        };
        assert!(!can_restore(&mut world, [0, 0, 0], "minecraft:air", false));
        let attempt = undo_attempt(&mut world, &job, false);
        assert_eq!(
            attempt.steps,
            vec![UndoStep {
                pos: [0, 0, 0],
                state: "minecraft:air".into(),
                cost: Some("minecraft:stone".into()),
            }]
        );
        assert!(attempt.complete());
    }

    #[test]
    fn a_guarded_undo_settles_the_history_entry() {
        // A partial undo keeps the refused cells as the newest entry, so a
        // later undo finishes them; a complete one drops the entry.
        let mut history = UndoHistory::default();
        let mut job = UndoJob::new("minecraft:overworld");
        for x in 0..2 {
            job.record(UndoCell {
                pos: [x, 0, 0],
                before: "minecraft:air".into(),
                after: "minecraft:stone".into(),
                cost: None,
            });
        }
        assert!(history.record(job, 3));
        let kept = vec![history.last().expect("recorded").cells[1].clone()];
        assert!(history.settle_last(kept));
        assert_eq!(history.len(), 1, "the entry stays recorded");
        assert_eq!(history.last().expect("still there").len(), 1);
        assert!(!history.settle_last(Vec::new()));
        assert!(history.is_empty(), "a complete undo drops the entry");
    }

    #[test]
    fn the_history_keeps_the_newest_jobs_up_to_the_cap() {
        // UndoHistory.add drops the oldest entry while the list is longer than
        // ConstructionConfig.UNDO_HISTORY (default 3): newest last.
        let mut history = UndoHistory::default();
        for x in 0..4 {
            let mut job = UndoJob::new("minecraft:overworld");
            job.record(UndoCell {
                pos: [x, 0, 0],
                before: "minecraft:air".into(),
                after: "minecraft:stone".into(),
                cost: None,
            });
            assert!(history.record(job, 3));
        }
        assert_eq!(history.len(), 3);
        assert_eq!(
            history.last().expect("the history is not empty").cells[0].pos,
            [3, 0, 0],
            "the newest job is last"
        );
        assert_eq!(
            history
                .remove_last()
                .expect("the history is not empty")
                .cells[0]
                .pos,
            [3, 0, 0]
        );
        assert_eq!(
            history.last().expect("the history is not empty").cells[0].pos,
            [2, 0, 0],
            "the second-newest job follows"
        );
    }

    #[test]
    fn an_empty_job_is_not_recorded() {
        // A click that changed nothing leaves no history entry, so the undo key
        // cannot "undo" a job that never ran.
        let mut history = UndoHistory::default();
        assert!(!history.record(UndoJob::new("minecraft:overworld"), 3));
        assert!(history.is_empty());
        assert!(history.last().is_none());
    }

    #[test]
    fn a_zero_cap_keeps_no_history() {
        // UNDO_HISTORY = 0 disables the undo entirely.
        let mut history = UndoHistory::default();
        let mut job = UndoJob::new("minecraft:overworld");
        job.record(UndoCell {
            pos: [0, 0, 0],
            before: "minecraft:air".into(),
            after: "minecraft:stone".into(),
            cost: None,
        });
        assert!(!history.record(job, 0));
        assert!(history.is_empty());
    }

    #[test]
    fn two_part_blocks_are_told_from_stairs() {
        assert!(is_two_part("minecraft:oak_door[facing=north,half=upper]"));
        assert!(is_two_part("minecraft:red_bed[facing=north,part=foot]"));
        assert!(!is_two_part(
            "minecraft:oak_stairs[half=top,shape=straight]"
        ));
        assert!(!is_two_part("minecraft:stone"));
        assert_eq!(
            block_of("minecraft:oak_door[half=upper]"),
            "minecraft:oak_door"
        );
        assert_eq!(block_of("minecraft:stone"), "minecraft:stone");
    }
}
