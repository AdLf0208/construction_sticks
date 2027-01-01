//! Game-side glue for Construction Sticks slice 1 (the plane fill).
//!
//! [`crate::runtime`] decides which cells one use fills and every number it uses;
//! this module is the only place that reads the game and writes it back: the clicked
//! block and its state, the supply in the player's inventory, the blocks themselves,
//! and the wear of the held stick.
//!
//! The 0.1.0 bundle did the same through the retired native hooks; the mapping is in
//! `notes.md` under `## Migration to the SDK format`.

use std::sync::Mutex;

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, BlockFace, BlockKey, BlockPos,
    BlockShapeKind, BlockState, BlockUpdateFlags, Command, ComponentId, Compound, ConfigKind,
    ConfigPath, Direction, EnergyHandler, Flow, Hand, Holder, Host, HostBlockStates, HostSide,
    HostTransaction, ITEM_ENERGY, ITEM_ITEMS, Identifier, InteractionResult, ItemKey, ItemPart,
    ItemPlace, ItemResource, ItemStack, LevelRef, MenuContainer, MenuPart, MenuSlotRulesEvent,
    MobCategory, PlacementContext, PlacementSource, PlayerRef, RandomSource, Registrar,
    RunModCommandEvent, ServerHost, SoundSource, Tag, Text, Transaction, UseItemEvent, UseOnEvent,
};

use crate::runtime;

/// The five sticks the content declares, in tier order.
const STICK_IDS: [&str; 5] = runtime::STICK_IDS;

/// The main inventory's slots: the hotbar (0 to 8) and then the 27 backpack slots.
/// Equipment is not supply; the off hand ([`OFF_HAND_SLOT`]) is upstream's last
/// loose pool and pays after the main inventory.
pub const MAIN_INVENTORY_END: u32 = 36;

/// `player_set_inventory_slot`'s number for the off hand.
pub const OFF_HAND_SLOT: u32 = 40;

/// The stick's own `match` option component (`ModDataComponents.MATCH` upstream).
pub const MATCH_COMPONENT: &str = "constructionstick:match";

/// The stick's own `lock` option component (`ModDataComponents.LOCK` upstream).
pub const LOCK_COMPONENT: &str = "constructionstick:lock";

/// The stick's own `direction` option component (`ModDataComponents.DIRECTION`
/// upstream): whether a placement copies the supporting block's orientation
/// (`target`, the default) or keeps the placement's own (`player`).
pub const DIRECTION_COMPONENT: &str = "constructionstick:direction";

/// The stick's own `replace` option component (`ModDataComponents.REPLACE`
/// upstream): whether a non-air replaceable target may be filled.
pub const REPLACE_COMPONENT: &str = "constructionstick:replace";

/// The stick's own `random` option component (`ModDataComponents.RANDOM`
/// upstream): when on, the supply pool is every block item in the hotbar and
/// the off hand, drawn at random (`SupplierRandom`), instead of the clicked
/// item plus its similar set.
pub const RANDOM_COMPONENT: &str = "constructionstick:random";

/// The stick's own `upgrades` component: the installed upgrades in selection
/// order, first entry active (`StickUpgradesSelectable` upstream, which reads
/// per-template presence components plus `constructionstick:selected`). A list
/// of upgrade ids; the first entry selects the action ([`runtime::action_of`]):
/// destruction, angel, replacement, or construction for the default.
pub const UPGRADES_COMPONENT: &str = "constructionstick:upgrades";

/// The stick's own battery component (`ModDataComponents.BATTERY` upstream):
/// the stored energy, an int. It is the storage behind the item energy
/// capability ([`Battery`]), so a use drains it and a charger can fill it.
pub const BATTERY_COMPONENT: &str = "constructionstick:battery";

/// The port's payload channel for a stick option (upstream `PacketStickOption`'s
/// `constructionstick:stick_option`): the client sends the option's key, the
/// server writes it on the held stick.
pub const OPTION_PAYLOAD: &str = "constructionstick:option";

/// The key mapping that cycles the `direction` option (upstream's
/// `change_direction`, one of `KeybindHandler`'s seven).
pub const CHANGE_DIRECTION_MAPPING: &str = "change_direction";

/// The key mapping that cycles the `lock` option (upstream's
/// `change_restriction`).
pub const CHANGE_LOCK_MAPPING: &str = "change_restriction";

/// The key mapping that cycles the `match` option (the port's own name:
/// upstream edits this option on its options screen only).
pub const CHANGE_MATCH_MAPPING: &str = "change_match";

/// The key mapping that toggles the `replace` option (the port's own name:
/// upstream edits this option on its options screen only).
pub const CHANGE_REPLACE_MAPPING: &str = "change_replace";

/// The key mapping that toggles the `random` option (upstream's
/// `toggle_random`).
pub const TOGGLE_RANDOM_MAPPING: &str = "toggle_random";

/// The key mapping that cycles the stick's active upgrade (upstream's
/// `change_upgrade`: `StickUpgradesSelectable.next`).
pub const CHANGE_UPGRADE_MAPPING: &str = "change_upgrade";

/// The option key the payload carries for `direction` (upstream's
/// `StickOptions.direction` key).
pub const DIRECTION_OPTION: &str = "direction";

/// The option key the payload carries for `lock` (upstream's
/// `StickOptions.lock` key).
pub const LOCK_OPTION: &str = "lock";

/// The option key the payload carries for `match` (upstream's
/// `StickOptions.match` key).
pub const MATCH_OPTION: &str = "match";

/// The option key the payload carries for `replace` (upstream's
/// `StickOptions.replace` key).
pub const REPLACE_OPTION: &str = "replace";

/// The option key the payload carries for `random` (upstream's
/// `StickOptions.random` key).
pub const RANDOM_OPTION: &str = "random";

/// The option key the payload carries for the upgrade cycle (the port's own
/// name: upstream cycles `StickUpgradesSelectable`, not a `StickOptions` entry).
pub const UPGRADE_OPTION: &str = "upgrades";

/// The key mapping that undoes the player's last job (upstream's `undo` key,
/// unbound there by default; the port binds it because the options screen is
/// not ported).
pub const UNDO_MAPPING: &str = "undo";

/// The payload key the undo key sends. Upstream's undo is a held key plus a
/// right click near the last job, not a `StickOptions` entry; the port sends
/// the action over the same option channel.
pub const UNDO_OPTION: &str = "undo";

/// Every key the port registers on the payload channel, in registration order:
/// (mapping id, payload key, default key). Upstream leaves every key unbound
/// and edits the options on its screen; the port binds one key per action
/// because the screen is not ported, and the pin's Controls can rebind them.
const OPTION_KEYS: [(&str, &str, &str); 7] = [
    (CHANGE_DIRECTION_MAPPING, DIRECTION_OPTION, "key.keyboard.o"),
    (CHANGE_LOCK_MAPPING, LOCK_OPTION, "key.keyboard.k"),
    (CHANGE_MATCH_MAPPING, MATCH_OPTION, "key.keyboard.m"),
    (CHANGE_REPLACE_MAPPING, REPLACE_OPTION, "key.keyboard.r"),
    (TOGGLE_RANDOM_MAPPING, RANDOM_OPTION, "key.keyboard.v"),
    (CHANGE_UPGRADE_MAPPING, UPGRADE_OPTION, "key.keyboard.u"),
    (UNDO_MAPPING, UNDO_OPTION, "key.keyboard.z"),
];

/// Register the option component types before content loads
/// (`Hooks::component_types`): the item syntax and the stack codec can only
/// name a component the game knows.
pub fn declare_components(types: &mut Vec<String>) {
    types.push(MATCH_COMPONENT.to_owned());
    types.push(LOCK_COMPONENT.to_owned());
    types.push(DIRECTION_COMPONENT.to_owned());
    types.push(REPLACE_COMPONENT.to_owned());
    types.push(RANDOM_COMPONENT.to_owned());
    types.push(UPGRADES_COMPONENT.to_owned());
    types.push(BATTERY_COMPONENT.to_owned());
}

/// The port's config file, beside `options.txt` in the game's `config/`
/// folder. The name is `<mod id>-common.toml`, upstream's NeoForge shape.
pub const CONFIG_FILE: &str = "constructionstick-common.toml";

/// The default config file's text: upstream's `ConstructionConfig` defaults.
/// The game writes it where the file is missing (`Hooks::register_configs`),
/// and an absent key keeps its default when the file is read.
pub const DEFAULT_CONFIG: &str = r#"# Construction Sticks for Horizon.
# Upstream's defaults (ConstructionConfig.java): an absent key keeps its default.

[wooden_stick]
	durability = 59
	batteryStorage = 5000
	batteryUsage = 10
	limit = 3
	angel = 1
	destruction = 1
	upgradeable = true

[copper_stick]
	durability = 131
	batteryStorage = 10000
	batteryUsage = 10
	limit = 9
	angel = 2
	destruction = 3
	upgradeable = true

[iron_stick]
	durability = 250
	batteryStorage = 25000
	batteryUsage = 10
	limit = 27
	angel = 4
	destruction = 9
	upgradeable = true

[diamond_stick]
	durability = 1561
	batteryStorage = 100000
	batteryUsage = 10
	limit = 128
	angel = 8
	destruction = 25
	upgradeable = true

[netherite_stick]
	durability = 2031
	batteryStorage = 200000
	batteryUsage = 10
	limit = 1024
	angel = 16
	destruction = 81
	upgradeable = true

[misc]
	# Maximum placement range (0: unlimited).
	MaxRange = 100
	# Number of operations that can be undone.
	UndoHistory = 3
	# Place blocks below you while falling more than 10 blocks with the angel upgrade.
	AngelFalling = false
	# Blocks to treat equally when in similar mode. Enter block IDs separated by ;
	SimilarBlocks = ["minecraft:dirt;minecraft:grass_block;minecraft:coarse_dirt;minecraft:podzol;minecraft:mycelium;minecraft:farmland;minecraft:dirt_path;minecraft:rooted_dirt"]

[blockentity]
	# White/blacklist for block entities. Add block ids like minecraft:chest or mod ids like minecraft.
	BEList = ["chiselsandbits", "mekanism", "waystones"]
	# If true, BEList is a whitelist; otherwise a blacklist.
	BEWhitelist = false
"#;

/// Register the port's config file (`Hooks::register_configs`): the game
/// writes [`DEFAULT_CONFIG`] to `config/constructionstick-common.toml` when it
/// is missing and watches the file for changes.
pub fn register_configs(configs: &mut Vec<mod_api::Config>) {
    configs.push(mod_api::Config::new(
        "constructionstick",
        ConfigKind::Common,
        DEFAULT_CONFIG,
    ));
}

/// The config file's values, read through the mod's own config service on each
/// use (a change on disk is seen at once); an absent or unreadable file keeps
/// upstream's defaults.
fn load_config(host: &dyn ServerHost) -> runtime::Config {
    let Ok(path) = ConfigPath::new(CONFIG_FILE) else {
        return runtime::Config::default();
    };
    match host.config_files().read(&path) {
        Ok(bytes) => runtime::parse_config(&String::from_utf8_lossy(&bytes)),
        Err(_) => runtime::Config::default(),
    }
}

/// The string value a stack carries for component `id`, if any: a missing
/// component (the item's default applies), a non-string value or an
/// unparsable id all read as none.
fn option_text(stack: &ItemStack, id: &str) -> Option<String> {
    let id = ComponentId::new(id)?;
    match ItemResource::of(stack).component(&id)? {
        Tag::String(text) => Some(text.to_string_lossy()),
        _ => None,
    }
}

/// The stack's `match` option, or upstream's default (`similar`) when the
/// component is absent or holds a value the option does not have.
fn match_option(stack: &ItemStack) -> runtime::Match {
    option_text(stack, MATCH_COMPONENT)
        .as_deref()
        .and_then(runtime::Match::from_name)
        .unwrap_or_default()
}

/// The stack's `lock` option, or upstream's default (`nolock`).
fn lock_option(stack: &ItemStack) -> runtime::Lock {
    option_text(stack, LOCK_COMPONENT)
        .as_deref()
        .and_then(runtime::Lock::from_name)
        .unwrap_or_default()
}

/// The stack's `direction` option, or upstream's default (`target`) when the
/// component is absent or holds a value the option does not have.
fn direction_option(stack: &ItemStack) -> runtime::Direction {
    option_text(stack, DIRECTION_COMPONENT)
        .as_deref()
        .and_then(runtime::Direction::from_name)
        .unwrap_or_default()
}

/// The boolean value a stack carries for component `id`, if any: a missing
/// component, a value that is not an NBT byte, or an unparsable id all read as
/// none. The pin's `Tag` has no boolean variant: SNBT `true`/`false` parse to
/// the NBT bytes 1/0 (`nbt_snbt.rs:938-941`), and a component's value is the
/// arbitrary NBT the patch saved.
fn option_bool(stack: &ItemStack, id: &str) -> Option<bool> {
    let id = ComponentId::new(id)?;
    match ItemResource::of(stack).component(&id)? {
        Tag::Byte(value) => Some(value != 0),
        _ => None,
    }
}

/// The stack's `replace` option, or upstream's default (`true`) when the
/// component is absent or holds a value the option does not have.
fn replace_option(stack: &ItemStack) -> runtime::Replace {
    runtime::Replace::from_value(option_bool(stack, REPLACE_COMPONENT).unwrap_or(true))
}

/// The stack's `random` option, or upstream's default (`false`) when the
/// component is absent or holds a value the option does not have.
fn random_option(stack: &ItemStack) -> bool {
    option_bool(stack, RANDOM_COMPONENT).unwrap_or(false)
}

/// The upgrade ids the stack's `upgrades` component carries, in order: a
/// missing component, a non-list value or non-string entries read as none.
/// The first entry is the active upgrade ([`runtime::action_of`]).
///
/// A freshly smithed stick carries the list inside vanilla's
/// `minecraft:custom_data` instead (see [`custom_data_upgrades`]), so the
/// component is read first and the custom data is the fallback.
fn upgrades_option(stack: &ItemStack) -> Vec<String> {
    let upgrades = component_upgrades(stack);
    if upgrades.is_empty() {
        custom_data_upgrades(stack)
    } else {
        upgrades
    }
}

/// The upgrade list in the stack's own `constructionstick:upgrades`
/// component.
fn component_upgrades(stack: &ItemStack) -> Vec<String> {
    let Some(id) = ComponentId::new(UPGRADES_COMPONENT) else {
        return Vec::new();
    };
    upgrade_list(ItemResource::of(stack).component(&id).as_ref())
}

/// The key inside `minecraft:custom_data` a smithed stick's upgrade list
/// travels under.
const CUSTOM_DATA_UPGRADES: &str = "constructionstick:upgrades";

/// The upgrade list a smithed stick carries in vanilla's
/// `minecraft:custom_data` component: the pin's recipe loader resolves a
/// carried recipe's result before the mod's own component types are
/// installed, so a native component in the result patch is refused at world
/// load (a fatal recipe error at `c666da0`); the templates write the list
/// into custom_data instead, which every loader knows. Empty when the
/// component is absent or malformed.
fn custom_data_upgrades(stack: &ItemStack) -> Vec<String> {
    let Some(id) = ComponentId::new("minecraft:custom_data") else {
        return Vec::new();
    };
    let Some(Tag::Compound(data)) = ItemResource::of(stack).component(&id) else {
        return Vec::new();
    };
    upgrade_list(tag_of(&data, CUSTOM_DATA_UPGRADES))
}

/// A `Tag` holding a list of upgrade ids as strings.
fn upgrade_list(tag: Option<&Tag>) -> Vec<String> {
    match tag {
        Some(Tag::List(entries)) => entries
            .iter()
            .filter_map(|entry| match entry {
                Tag::String(text) => Some(text.to_string_lossy()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether the stack's upgrades install the battery (`BATTERY_ENABLED`
/// upstream, a presence component there; here the battery id in the list).
fn battery_option(stack: &ItemStack) -> bool {
    let upgrades = upgrades_option(stack);
    let ids: Vec<&str> = upgrades.iter().map(String::as_str).collect();
    runtime::has_battery(&ids)
}

/// The upgrade ids of a stack's list, borrowed for the runtime rules.
fn upgrade_ids(upgrades: &[String]) -> Vec<&str> {
    upgrades.iter().map(String::as_str).collect()
}

/// The energy a stack carries in its `constructionstick:battery` component:
/// an absent, non-int or negative value reads as 0 (an upgraded stick starts
/// empty, as upstream's `ComponentEnergyStorage` does).
fn stored_energy(stack: &ItemStack) -> u32 {
    let Some(id) = ComponentId::new(BATTERY_COMPONENT) else {
        return 0;
    };
    match ItemResource::of(stack).component(&id) {
        Some(Tag::Int(value)) => u32::try_from(value).unwrap_or(0),
        _ => 0,
    }
}

/// Draw one index from the random pool (`SupplierRandom` + `RandomPool.draw`)
/// using the level's own random stream, in vanilla's order: the roll is a
/// uniform draw in `0..live` and the stream is stored back so the level's
/// later draws follow it. When the level random is unavailable (a
/// non-authoritative level), the first live source is drawn instead of
/// refusing the cell.
fn random_draw(host: &mut dyn ServerHost, level: LevelRef, remaining: &[u32]) -> Option<usize> {
    let live = remaining.iter().filter(|&&left| left > 0).count();
    let bound = i32::try_from(live).ok()?;
    if bound == 0 {
        return None;
    }
    let roll = match level.random(host) {
        Some(mut random) => {
            let draw = random.next_int_bound(bound).ok();
            level.set_random(host, random);
            draw
        }
        None => Some(0),
    };
    runtime::random_pool_draw(
        remaining,
        roll.and_then(|roll| u32::try_from(roll).ok()).unwrap_or(0),
    )
}

/// The inventory slot of the hand a stick was used from: the main hand is the
/// player's selected hotbar slot, the off hand is its own.
pub fn hand_slot(hand: Hand, selected: u32) -> u32 {
    match hand {
        Hand::Main => selected,
        Hand::Off => OFF_HAND_SLOT,
    }
}

/// The off-hand stack (slot [`OFF_HAND_SLOT`]), if any.
fn off_hand_stack(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemStack> {
    player
        .inventory_slots(host)?
        .into_iter()
        .find(|(slot, _)| *slot == OFF_HAND_SLOT)
        .map(|(_, stack)| stack)
}

/// The damage a stack carries after one more placed block: `Some(next)` while it
/// lasts, `None` when this use breaks it. Vanilla breaks a stack when its damage
/// reaches the maximum, and an item with no durability (`max` of 0) never wears.
pub fn worn(damage: u32, max: u32) -> Option<u32> {
    if max == 0 {
        return Some(damage);
    }
    let next = damage.saturating_add(1);
    (next < max).then_some(next)
}

/// The item energy capability's handler for a stick: the [`BATTERY_COMPONENT`]
/// value, read and written through the place the stack lives, so a use can
/// drain it and another mod's charger can fill it (upstream's
/// `ComponentEnergyStorage` over `ModDataComponents.BATTERY`).
struct Battery {
    place: ItemPlace,
}

impl Battery {
    /// The tier's storage: the stick item at this place is one of the five.
    fn tier_capacity(&self, host: &mut dyn ServerHost) -> u32 {
        let Some(item) = self.place.stack(host).map(|stack| stack.item()) else {
            return 0;
        };
        let config = load_config(host);
        config.stick(&item.id(host)).map_or(0, |tier| tier.battery)
    }

    /// Writes `energy` into the stack's battery component, keeping its item and
    /// count: the same item exchanged for one carrying the new value.
    fn store(&self, host: &mut dyn ServerHost, tx: &Transaction, energy: u32) -> bool {
        let Some(id) = ComponentId::new(BATTERY_COMPONENT) else {
            return false;
        };
        let Ok(value) = i32::try_from(energy) else {
            return false;
        };
        let Some(stack) = self.place.stack(host) else {
            return false;
        };
        let resource = {
            let host: &dyn Host = &*host;
            ItemResource::of(&stack).with_component(host, &id, Tag::Int(value))
        };
        let Ok(resource) = resource else {
            return false;
        };
        self.place.exchange(host, tx, &resource, 1) == 1
    }
}

impl EnergyHandler for Battery {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        self.place
            .stack(host)
            .map_or(0, |stack| stored_energy(&stack))
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        self.tier_capacity(host)
    }

    fn insert(&self, host: &mut dyn ServerHost, tx: &Transaction, amount: u32) -> u32 {
        let held = self.amount(host);
        let went = amount.min(self.tier_capacity(host).saturating_sub(held));
        if went > 0 && self.store(host, tx, held + went) {
            went
        } else {
            0
        }
    }

    fn extract(&self, host: &mut dyn ServerHost, tx: &Transaction, amount: u32) -> u32 {
        let held = self.amount(host);
        let came = amount.min(held);
        if came > 0 && self.store(host, tx, held - came) {
            came
        } else {
            0
        }
    }
}

/// The world the planner reads: the block at a position by id, and whether a cell
/// may be built in.
///
/// A cell may be built in when the stack's `replace` option allows its content
/// (air always; a replaceable block only with the option on, upstream
/// `isPositionPlaceable`), it is loaded (`block_state` answers `None` outside a
/// loaded chunk or the world's height) and no living entity stands in it. The
/// living-entity check upstream does (`StickUtil`'s validation) is now
/// expressible at this pin: `entities_in` hands back the intersecting entities
/// and each one's `bounding_box`/`classification`/`kind` say whether it
/// obstructs ([`runtime::obstructing_entity`]). `canSurvive` still has no host
/// query — `can_survive` is a hook for a mod's *own* blocks only — so a state
/// that cannot stand is written and dropped by the game's shape updates; that
/// part stays a gap in `notes.md`.
struct LevelWorld<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    actor: u128,
    /// The stick's `replace` option for this use.
    replace: runtime::Replace,
    /// The config values this use reads (similar groups, `MaxRange`).
    config: &'a runtime::Config,
    /// The player's block position, for the `MaxRange` gate.
    origin: Option<[i32; 3]>,
}

impl LevelWorld<'_> {
    /// The upstream `MaxRange` gate of this use.
    fn range(&self) -> RangeLimit {
        RangeLimit {
            origin: self.origin,
            max: self.config.max_range,
        }
    }
    /// Whether a living entity other than the clicking player overlaps `cell`.
    /// A kind obstructs when its category is a mob's (anything but `Misc`) or it
    /// is a player (whose type category is `Misc`); items and the other
    /// non-living kinds never do.
    fn obstructed(&mut self, cell: [i32; 3]) -> bool {
        let min = [f64::from(cell[0]), f64::from(cell[1]), f64::from(cell[2])];
        let max = [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0];
        let Some(entities) = self.level.entities_in(self.host, min, max) else {
            return false;
        };
        let host: &dyn mod_api::Host = &*self.host;
        entities.iter().any(|entity| {
            let Some(entity_box) = entity.bounding_box(host) else {
                return false;
            };
            let living = entity
                .classification(host)
                .is_some_and(|category| category != MobCategory::Misc)
                || entity
                    .kind(host)
                    .is_some_and(|kind| kind.id(host) == "minecraft:player");
            let is_actor = entity.known_uuid(host) == Some(self.actor);
            runtime::obstructing_entity(living, is_actor, cell, entity_box)
        })
    }
}

impl runtime::World for LevelWorld<'_> {
    fn block(&mut self, pos: [i32; 3]) -> Option<String> {
        let host: &dyn mod_api::Host = &*self.host;
        self.level.block(host, pos).map(|block| block.id(host))
    }

    fn can_place(&mut self, pos: [i32; 3]) -> bool {
        let Some(existing) = self.level.block_state(self.host, pos) else {
            return false;
        };
        let host: &dyn mod_api::Host = &*self.host;
        let cell = if existing.block().id(host) == "minecraft:air" {
            runtime::Cell::Air
        } else if self.host.block_states().replaceable(existing) == Some(true) {
            runtime::Cell::Replaceable
        } else {
            runtime::Cell::Occupied
        };
        runtime::may_fill(self.replace, cell) && self.range().allows(pos) && !self.obstructed(pos)
    }

    fn similar(&mut self, a: &str, b: &str) -> bool {
        runtime::is_similar_in(self.config.similar_groups(), a, b)
    }
}

/// The angel walk's world: the planner's cell checks plus the write permission
/// the placement itself will need ([`may_write`]), so a cell the server would
/// refuse is stepped past instead of being chosen and then skipped.
struct AngelWorld<'a> {
    inner: LevelWorld<'a>,
    player: PlayerRef,
    face: BlockFace,
    stack: &'a ItemStack,
}

impl runtime::World for AngelWorld<'_> {
    fn block(&mut self, pos: [i32; 3]) -> Option<String> {
        self.inner.block(pos)
    }

    fn can_place(&mut self, pos: [i32; 3]) -> bool {
        if !self.inner.can_place(pos) {
            return false;
        }
        may_write(
            &*self.inner.host,
            self.player,
            self.inner.level,
            pos,
            self.face,
            self.stack,
            self.inner.range(),
        )
    }
}

/// The item place of one player inventory slot, for the container read: a main
/// inventory slot (the hotbar and the backpack, [`MAIN_INVENTORY_END`]) by its
/// number, the off hand ([`OFF_HAND_SLOT`]) as the off hand. Equipment slots
/// are not supply and have no place here.
fn slot_place(player: PlayerRef, slot: u32) -> Option<ItemPlace> {
    if slot < MAIN_INVENTORY_END {
        Some(ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: i32::try_from(slot).ok()?,
        })
    } else if slot == OFF_HAND_SLOT {
        Some(ItemPlace::PlayerHand {
            player: player.uuid(),
            hand: Hand::Off,
        })
    } else {
        None
    }
}

/// How many items of `item` the container at `place` holds (upstream
/// `HandlerCapability`/`HandlerShulkerbox`/`HandlerBundle.countItems`): every
/// slot of its [`ITEM_ITEMS`] handler that holds that item.
fn container_count(host: &mut dyn ServerHost, place: &ItemPlace, item: ItemKey) -> u32 {
    let Some(handler) = place.capability(&mut *host, &ITEM_ITEMS) else {
        return 0;
    };
    let size = handler.size(&mut *host);
    let mut total = 0;
    for index in 0..size {
        let Some(resource) = handler.resource(&mut *host, index) else {
            continue;
        };
        if resource.item() == item {
            total += handler.amount(&mut *host, index);
        }
    }
    total
}

/// The vanilla container component a shulker box keeps its contents in
/// (upstream `HandlerShulkerbox` reads and writes `DataComponents.CONTAINER`
/// directly: no capability handler backs a vanilla shulker).
const CONTAINER_COMPONENT: &str = "minecraft:container";

/// One entry of a `minecraft:container` component list: the item id and its
/// count (`{slot: 0b, item: {id: "minecraft:stone", count: 3}}`; a missing
/// count is one, as the item codec's default). A shape this does not match
/// reads as an empty entry that never matches an item.
fn container_entry(entry: &Tag) -> runtime::ContainerEntry {
    let parsed = entry.get("item").and_then(|item| {
        let id = match item.get("id")? {
            Tag::String(text) => text.to_string_lossy(),
            _ => return None,
        };
        let count = match item.get("count") {
            Some(Tag::Int(value)) => u32::try_from(*value).ok()?,
            None => 1,
            Some(_) => return None,
        };
        Some((id, count))
    });
    match parsed {
        Some((id, count)) => runtime::ContainerEntry { id, count },
        None => runtime::ContainerEntry {
            id: String::new(),
            count: 0,
        },
    }
}

/// The entries of a stack's `minecraft:container` component, index-aligned
/// with the raw list so a take plan maps back onto it. A stack without the
/// component holds nothing.
fn container_contents(stack: &ItemStack) -> Vec<runtime::ContainerEntry> {
    let Some(id) = ComponentId::new(CONTAINER_COMPONENT) else {
        return Vec::new();
    };
    match ItemResource::of(stack).component(&id) {
        Some(Tag::List(entries)) => entries.iter().map(container_entry).collect(),
        _ => Vec::new(),
    }
}

/// Whether a stack carries contents or other data of its own (a filled shulker
/// box, a beehive, a mod's storage): placing it as a plain block would lose them.
fn carries_something(stack: &ItemStack) -> bool {
    [
        "minecraft:container",
        "minecraft:bundle_contents",
        "minecraft:block_entity_data",
        "minecraft:custom_data",
        "minecraft:bees",
    ]
    .into_iter()
    .filter_map(|id| ItemResource::of(stack).component(&ComponentId::new(id)?))
    .any(|value| match value {
        Tag::List(entries) => !entries.is_empty(),
        Tag::Compound(entries) => !entries.is_empty(),
        _ => true,
    })
}

/// How many of `item` a stack's container component holds.
fn component_count(host: &dyn Host, stack: &ItemStack, item: ItemKey) -> u32 {
    runtime::container_total(&container_contents(stack), &item.id(host))
}

/// Shrink one container entry's `item.count` by `take`: whether the entry still
/// holds something (false = it is dropped, as an emptied entry of vanilla's
/// `ItemContainerContents`).
fn shrink_entry(entry: &mut Tag, take: u32) -> bool {
    let Some(item) = entry.get_mut("item") else {
        return false;
    };
    let Some(Tag::Int(count)) = item.get_mut("count") else {
        return false;
    };
    *count -= i32::try_from(take).unwrap_or(i32::MAX);
    *count > 0
}

/// Take up to `want` of `item` out of the container component of the stack in
/// `slot`: [`runtime::container_take`] plans the per-entry takes, they are
/// subtracted from the entries, and the edited component is written back
/// through the slot's place in `tx` (upstream `HandlerShulkerbox.useItems`).
fn take_from_component(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    player: PlayerRef,
    slot: u32,
    item: ItemKey,
    want: u32,
) -> u32 {
    let Some(place) = slot_place(player, slot) else {
        return 0;
    };
    let Some(stack) = place.stack(host) else {
        return 0;
    };
    let Some(id) = ComponentId::new(CONTAINER_COMPONENT) else {
        return 0;
    };
    let resource = ItemResource::of(&stack);
    let Some(Tag::List(list)) = resource.component(&id) else {
        return 0;
    };
    let contents = list.iter().map(container_entry).collect::<Vec<_>>();
    let plan = runtime::container_take(want, &contents, &item.id(&*host));
    let mut taken = 0;
    let mut rebuilt = Vec::with_capacity(list.len());
    for (mut entry, take) in list.into_iter().zip(plan) {
        if take > 0 {
            taken += take;
            if !shrink_entry(&mut entry, take) {
                continue;
            }
        }
        rebuilt.push(entry);
    }
    if taken == 0 {
        return 0;
    }
    let host_ref: &dyn Host = &*host;
    let Ok(edited) = resource.with_component(host_ref, &id, Tag::List(rebuilt)) else {
        return 0;
    };
    if place.exchange(host, tx, &edited, 1) == 1 {
        taken
    } else {
        0
    }
}

/// Take up to `want` items of `item` out of the container at `place`, front
/// slot first, in `tx`: [`runtime::take_from_slots`] plans it and the
/// handler's extract does it (upstream's shulker/bundle loops).
fn take_from_container(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    place: &ItemPlace,
    item: ItemKey,
    want: u32,
) -> u32 {
    let Some(handler) = place.capability(&mut *host, &ITEM_ITEMS) else {
        return 0;
    };
    let size = handler.size(&mut *host);
    let mut resources = Vec::with_capacity(size);
    let mut counts = Vec::with_capacity(size);
    for index in 0..size {
        let resource = handler.resource(&mut *host, index);
        let amount = match &resource {
            Some(resource) if resource.item() == item => handler.amount(&mut *host, index),
            _ => 0,
        };
        resources.push(resource);
        counts.push(amount);
    }
    let plan = runtime::take_from_slots(want, &counts);
    let mut taken = 0;
    for (index, take) in plan.into_iter().enumerate() {
        if take == 0 {
            continue;
        }
        let Some(resource) = &resources[index] else {
            continue;
        };
        taken += handler.extract(&mut *host, tx, index, resource, take);
    }
    taken
}

/// How many items of `item` the player's supply holds, split by pool: the
/// main inventory (slots below [`MAIN_INVENTORY_END`]) and the off hand
/// (slot [`OFF_HAND_SLOT`]). A pool counts its loose stacks and the contents of
/// the container items it holds (upstream `StickUtil.countItem` walks every
/// held stack through the container handlers).
fn count_items_by_pool(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey) -> (u32, u32) {
    let Some(slots) = player.inventory_slots(&*host) else {
        return (0, 0);
    };
    let mut pools = (0u32, 0u32);
    for (slot, stack) in &slots {
        let in_main = *slot < MAIN_INVENTORY_END;
        let in_off_hand = *slot == OFF_HAND_SLOT;
        if !in_main && !in_off_hand {
            continue;
        }
        let count = if stack.item() == item && !carries_something(stack) {
            stack.count()
        } else if stack.count() == 1 {
            // A container item: its capability handler first (a bundle), else
            // its own `minecraft:container` component (a shulker box).
            let handled =
                slot_place(player, *slot).map_or(0, |place| container_count(host, &place, item));
            if handled > 0 {
                handled
            } else {
                component_count(&*host, stack, item)
            }
        } else {
            0
        };
        if in_main {
            pools.0 += count;
        } else {
            pools.1 += count;
        }
    }
    pools
}

/// How many items of `item` the main inventory and the off hand hold together.
fn count_items(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey) -> u32 {
    let (main, off_hand) = count_items_by_pool(host, player, item);
    main + off_hand
}

/// Take up to `count` items of `item`, returning how many left the player: the
/// main inventory pays first, then the off hand (upstream's pool split;
/// [`runtime::take_split`] decides it), loose stacks before container contents
/// within a pool. A slot the game refuses to write stops that pool's take
/// where it is. Container takes run in one transaction: an abort restores them.
fn take_items(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey, count: u32) -> u32 {
    let Some(slots) = player.inventory_slots(&*host) else {
        return 0;
    };
    let (main_total, off_total) = count_items_by_pool(host, player, item);
    let (want_main, want_off) = runtime::take_split(count, main_total, off_total);
    host.transaction(|host, tx| {
        Ok::<u32, ()>(take_planned(
            host, tx, player, item, &slots, want_main, want_off,
        ))
    })
    .unwrap_or(0)
}

/// [`take_items`]' work inside the transaction: each pool's loose stacks
/// first, then the container items it holds.
fn take_planned(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    player: PlayerRef,
    item: ItemKey,
    slots: &[(u32, ItemStack)],
    want_main: u32,
    want_off: u32,
) -> u32 {
    let mut main = want_main;
    let mut off = want_off;
    let mut containers: Vec<(ItemPlace, bool)> = Vec::new();
    let mut component_containers: Vec<(u32, bool)> = Vec::new();
    let mut taken = 0;
    for (slot, stack) in slots {
        let in_main = *slot < MAIN_INVENTORY_END;
        if !in_main && *slot != OFF_HAND_SLOT {
            continue;
        }
        let want = if in_main { &mut main } else { &mut off };
        if *want == 0 {
            continue;
        }
        if stack.item() == item && !carries_something(stack) {
            let take = stack.count().min(*want);
            let left = stack.count() - take;
            let next = if left == 0 {
                None
            } else {
                let mut next = stack.clone();
                if next.set_count(left).is_err() {
                    continue;
                }
                Some(next)
            };
            if player.set_inventory_slot(host, *slot, next).is_ok() {
                taken += take;
                *want -= take;
            }
            continue;
        }
        if stack.count() == 1
            && let Some(place) = slot_place(player, *slot)
        {
            if place.capability(&mut *host, &ITEM_ITEMS).is_some() {
                containers.push((place, in_main));
            } else if component_count(&*host, stack, item) > 0 {
                component_containers.push((*slot, in_main));
            }
        }
    }
    for (place, in_main) in containers {
        let want = if in_main { &mut main } else { &mut off };
        if *want == 0 {
            continue;
        }
        let took = take_from_container(host, tx, &place, item, *want);
        *want -= took;
        taken += took;
    }
    for (slot, in_main) in component_containers {
        let want = if in_main { &mut main } else { &mut off };
        if *want == 0 {
            continue;
        }
        let took = take_from_component(host, tx, player, slot, item, *want);
        *want -= took;
        taken += took;
    }
    taken
}

/// `SupplierRandom.getSupply`: when the `random` option is on, every block item
/// in the hotbar and the off hand is a supply source, each counted over the
/// loose pools and drawn uniformly by [`random_draw`]. A source's block is
/// placed at its default state: the pin has no `getStateForPlacement` query
/// (recorded gap in `notes.md`).
fn random_sources(host: &mut dyn ServerHost, player: PlayerRef) -> Vec<SourceItem> {
    let mut seen: Vec<ItemKey> = Vec::new();
    let mut sources = Vec::new();
    if let Some(slots) = player.inventory_slots(host) {
        for (slot, stack) in slots {
            if slot >= 9 && slot != OFF_HAND_SLOT {
                continue;
            }
            let s_item = stack.item();
            if seen.contains(&s_item) {
                continue;
            }
            let Some(s_block) = host.item_block(s_item) else {
                continue;
            };
            let Some(s_state) = host.block_state_id(&s_block.id(host)) else {
                continue;
            };
            let remaining = count_items(host, player, s_item);
            if remaining > 0 {
                seen.push(s_item);
                sources.push(SourceItem {
                    item: s_item,
                    block: s_block,
                    state: s_state,
                    remaining,
                });
            }
        }
    }
    sources
}

/// The ordered pool for a target (`SupplierInventory.getSupply` +
/// `getPlaceSnapshot`): the target item first (when the player holds it), then
/// its similar-group items in group order, each with the state placed for it.
/// `present` is every distinct item id the player's stacks and container
/// contents hold; non-similar items never enter the pool, and `match = exact`
/// keeps only the target itself.
fn ordered_sources(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    clicked_item_id: &str,
    clicked_block: BlockKey,
    clicked_state: BlockState,
    match_mode: runtime::Match,
    groups: &[Vec<String>],
) -> Vec<SourceItem> {
    let present = present_items(host, player);
    let present_ids: Vec<&str> = present.iter().map(|(_, id)| id.as_str()).collect();
    let mut sources = Vec::new();
    for sid in runtime::pool_order_in(groups, clicked_item_id, &present_ids, match_mode) {
        let Some(&(s_item, _)) = present.iter().find(|(_, id)| id == sid) else {
            continue;
        };
        let (s_block, s_state) = if sid == clicked_item_id {
            (clicked_block, clicked_state)
        } else {
            let Some(block) = host.item_block(s_item) else {
                continue;
            };
            let Some(s) = host.block_state_id(&block.id(host)) else {
                continue;
            };
            (block, s)
        };
        let remaining = count_items(host, player, s_item);
        if remaining > 0 {
            sources.push(SourceItem {
                item: s_item,
                block: s_block,
                state: s_state,
                remaining,
            });
        }
    }
    sources
}

/// Every distinct item id the player's supply can draw from: the loose stacks
/// plus what the container items hold (a similar block inside a shulker box is
/// a supply source too, upstream `countItem`).
fn present_items(host: &mut dyn ServerHost, player: PlayerRef) -> Vec<(ItemKey, String)> {
    let mut present: Vec<(ItemKey, String)> = Vec::new();
    let Some(slots) = player.inventory_slots(&*host) else {
        return present;
    };
    for (slot, stack) in &slots {
        note_present(&*host, &mut present, stack.item());
        if stack.count() != 1 {
            continue;
        }
        if let Some(place) = slot_place(player, *slot)
            && let Some(handler) = place.capability(&mut *host, &ITEM_ITEMS)
        {
            let size = handler.size(&mut *host);
            for index in 0..size {
                if let Some(resource) = handler.resource(&mut *host, index) {
                    note_present(&*host, &mut present, resource.item());
                }
            }
        }
        for entry in container_contents(stack) {
            if entry.count == 0 {
                continue;
            }
            if let Ok(id) = Identifier::parse(&entry.id)
                && let Some(key) = host.item_key(&id)
            {
                note_present(&*host, &mut present, key);
            }
        }
    }
    present
}

/// Add `key`'s id to `present` once.
fn note_present(host: &dyn Host, present: &mut Vec<(ItemKey, String)>, key: ItemKey) {
    let id = key.id(host);
    if !present.iter().any(|(_, held)| held == &id) {
        present.push((key, id));
    }
}

/// Drop the sources the placement rules deny: a block in
/// `constructionstick:non_placable` (`StickUtil.placeBlock`) and a block with
/// a block entity the config's `BEList`/`BEWhitelist` refuses
/// (`StickUtil.isTEAllowed`). A denied source places nothing, so cells draw
/// the next source, and a sole denied source places nothing at all.
fn retain_placable(host: &dyn ServerHost, config: &runtime::Config, sources: &mut Vec<SourceItem>) {
    sources.retain(|source| {
        if runtime::is_non_placable(host.block_in_tag(source.block, runtime::NON_PLACABLE_TAG)) {
            return false;
        }
        let id = source.block.id(host);
        let namespace = id.split_once(':').map_or(id.as_str(), |(ns, _)| ns);
        let has_block_entity = host.block_states().has_block_entity(source.state) == Some(true);
        runtime::is_te_allowed(
            config.be_whitelist,
            &config.be_list,
            has_block_entity,
            &id,
            namespace,
        )
    });
}

/// The energy a held stick's battery holds, read through the item energy
/// capability on the stack in the player's hand.
fn battery_energy(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) -> Option<u32> {
    let place = ItemPlace::PlayerHand {
        player: player.uuid(),
        hand,
    };
    let buffer = place.capability(host, &ITEM_ENERGY)?;
    Some(buffer.amount(host))
}

/// Spends up to `amount` energy from the held stick's battery in a
/// transaction: how much was spent.
fn drain_battery(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, amount: u32) -> u32 {
    let place = ItemPlace::PlayerHand {
        player: player.uuid(),
        hand,
    };
    let Some(buffer) = place.capability(host, &ITEM_ENERGY) else {
        return 0;
    };
    host.transaction(|host, tx| Ok::<u32, ()>(buffer.extract(host, tx, amount)))
        .unwrap_or(0)
}

/// The uses a stick has left, from the pool its upgrades select
/// (`ItemStickBasic.remainingDurability`'s order): an unbreakable stick is
/// unlimited, a battery stick spends energy in blocks (`energy / usage`), and
/// any other stick is capped by its remaining durability.
fn remaining_uses(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    battery_usage: u32,
) -> u32 {
    let upgrades = upgrades_option(stack);
    let ids = upgrade_ids(&upgrades);
    match runtime::use_pool(&ids) {
        runtime::UsePool::Unlimited => u32::MAX,
        runtime::UsePool::Energy => battery_energy(host, player, hand)
            .map_or(0, |energy| runtime::battery_blocks(energy, battery_usage)),
        runtime::UsePool::Durability => {
            runtime::remaining_durability(host.max_damage(stack.item()), stack.damage())
        }
    }
}

/// Take one durability off the stick after a placed block: `Some(next)` is the damage
/// it now carries (or the unchanged `damage` for an item without durability, which is
/// what the carried content ships), `None` means it broke and the fill stops.
fn wear(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    damage: u32,
    battery_usage: u32,
) -> Option<u32> {
    let upgrades = upgrades_option(stack);
    let ids = upgrade_ids(&upgrades);
    match runtime::use_pool(&ids) {
        // Upstream `ItemStickBasic.isDamageable` is false with the unbreakable
        // upgrade, so the stack never takes damage; a forced battery pair
        // spends nothing either (the pair is incompatible upstream and the
        // unbreakable read comes first).
        runtime::UsePool::Unlimited => return Some(damage),
        runtime::UsePool::Energy => {
            // Upstream `ItemStick.hurtItem`: a battery stick spends energy, not
            // durability, so the damage never moves (a creative player never
            // reaches here: the caller skips the wear, as upstream's
            // `hasInfiniteMaterials` does).
            let _ = drain_battery(host, player, hand, battery_usage);
            return Some(damage);
        }
        runtime::UsePool::Durability => {}
    }
    let Some(max) = host.max_damage(stack.item()) else {
        return Some(damage);
    };
    if max == 0 {
        return Some(damage);
    }
    let selected = u32::try_from(player.selected_slot(host)?).ok()?;
    let slot = hand_slot(hand, selected);
    match worn(damage, max) {
        Some(next) => {
            let mut worn_stack = stack.clone();
            worn_stack.set_damage(next);
            player
                .set_inventory_slot(host, slot, Some(worn_stack))
                .ok()?;
            Some(next)
        }
        None => {
            player.set_inventory_slot(host, slot, None).ok()?;
            None
        }
    }
}

/// The stick the player holds and where: the main hand first, then the off
/// hand (upstream `StickUtil.holdingStick`). Only the five stick items answer.
fn held_stick(host: &mut dyn ServerHost, player: PlayerRef) -> Option<(ItemPlace, ItemStack)> {
    for hand in [Hand::Main, Hand::Off] {
        let place = ItemPlace::PlayerHand {
            player: player.uuid(),
            hand,
        };
        let Some(stack) = place.stack(host) else {
            continue;
        };
        let id = {
            let host_ref: &dyn Host = &*host;
            stack.item().id(host_ref)
        };
        if STICK_IDS.contains(&id.as_str()) {
            return Some((place, stack));
        }
    }
    None
}

/// Writes one option on the held stick (upstream `PacketStickOption`'s handler:
/// the server reads the stick the player holds, sets the option and marks the
/// inventory changed). The enum options cycle through their next value
/// ([`runtime::next_direction`], [`runtime::next_lock`],
/// [`runtime::next_match`]), the boolean ones toggle
/// ([`runtime::next_replace`], [`runtime::next_random`]) and the upgrade cycle
/// rotates the `upgrades` list ([`runtime::next_upgrade`]); an option the port
/// does not know is ignored.
fn apply_option(host: &mut dyn ServerHost, player: PlayerRef, option: &str) {
    let Some((place, stack)) = held_stick(host, player) else {
        return;
    };
    if option == UNDO_OPTION {
        undo_last(host, player);
        return;
    }
    let (component, value) = match option {
        DIRECTION_OPTION => {
            let current = option_text(&stack, DIRECTION_COMPONENT).unwrap_or_default();
            (
                DIRECTION_COMPONENT,
                Tag::String(runtime::next_direction(&current).into()),
            )
        }
        LOCK_OPTION => {
            let current = option_text(&stack, LOCK_COMPONENT).unwrap_or_default();
            (
                LOCK_COMPONENT,
                Tag::String(runtime::next_lock(&current).into()),
            )
        }
        MATCH_OPTION => {
            let current = option_text(&stack, MATCH_COMPONENT).unwrap_or_default();
            (
                MATCH_COMPONENT,
                Tag::String(runtime::next_match(&current).into()),
            )
        }
        REPLACE_OPTION => {
            let current = option_bool(&stack, REPLACE_COMPONENT).unwrap_or(true);
            let next = runtime::next_replace(current);
            (REPLACE_COMPONENT, Tag::Byte(if next { 1 } else { 0 }))
        }
        RANDOM_OPTION => {
            let current = option_bool(&stack, RANDOM_COMPONENT).unwrap_or(false);
            let next = runtime::next_random(current);
            (RANDOM_COMPONENT, Tag::Byte(if next { 1 } else { 0 }))
        }
        UPGRADE_OPTION => {
            let current = upgrades_option(&stack);
            let ids = upgrade_ids(&current);
            let next = runtime::next_upgrade(&ids);
            if next == ids {
                // An empty or single-entry list has nothing to cycle to: do not
                // write an empty list component where the stack carried none.
                return;
            }
            (
                UPGRADES_COMPONENT,
                Tag::List(next.into_iter().map(|id| Tag::String(id.into())).collect()),
            )
        }
        _ => return,
    };
    let Some(id) = ComponentId::new(component) else {
        return;
    };
    let resource = {
        let host_ref: &dyn Host = &*host;
        ItemResource::of(&stack).with_component(host_ref, &id, value)
    };
    let Ok(resource) = resource else {
        return;
    };
    // Edited in place: an exchange leaves a creative hand as it is and adds a second stick.
    let _ = host.transaction(|host, tx| {
        Ok::<bool, ()>(place.edit(host, tx, |held| {
            if let Some(changed) = resource.to_stack(held.count()) {
                *held = changed;
            }
        }))
    });
}

/// The server half of the option action: the client sends the option's key
/// (upstream `PacketStickOption`), and the held stick's component is written
/// here, where its stack is authoritative.
struct OptionHandler;

impl mod_api::IPayloadHandler for OptionHandler {
    fn handle(
        &self,
        payload: mod_api::PayloadBytes,
        context: &mut dyn mod_api::IPayloadContext,
    ) -> Result<(), mod_api::PayloadHandleError> {
        let Ok(player) = context.player() else {
            return Ok(());
        };
        let Ok(host) = context.server_host() else {
            return Ok(());
        };
        let Ok(option) = std::str::from_utf8(&payload.0) else {
            return Ok(());
        };
        apply_option(host, player, option);
        Ok(())
    }
}

/// The client half of the option action: when one of the port's option keys was
/// clicked, send the option it names to the server (upstream
/// `KeybindHandler.consumeClick` + `PacketStickOption`). The server holds the
/// authoritative stack, so it computes the next value; upstream computes it on
/// the client from its copy.
pub fn option_key(host: &mut dyn mod_api::ClientHost) {
    for (mapping, option, _) in OPTION_KEYS {
        if host.consume_click("constructionstick", mapping) {
            let _ = host.send_payload_to_server(
                &mod_api::PayloadId(OPTION_PAYLOAD.to_owned()),
                mod_api::PayloadBytes(option.as_bytes().to_vec()),
            );
        }
    }
}

/// The player's undo history, kept server-side: the last `misc.UndoHistory`
/// jobs (upstream `UndoHistory`'s per-UUID map). Saved on the player through
/// the attachment store; nothing on a client reads it, so it does not sync.
static UNDO_HISTORY: AttachmentType<runtime::UndoHistory> = AttachmentType {
    namespace: "constructionstick",
    name: "undo_history",
    default: runtime::UndoHistory::default,
    codec: Some(AttachmentCodec {
        encode: encode_history,
        decode: decode_history,
    }),
    copy_on_death: false,
    sync: false,
};

/// A compound field by its UTF-8 key (the map is keyed by Java's UTF-16
/// `JavaString`), the idiom the other ports use.
fn tag_of<'a>(nbt: &'a Compound, key: &str) -> Option<&'a Tag> {
    let units: Vec<u16> = key.encode_utf16().collect();
    nbt.iter()
        .find(|(name, _)| name.0 == units)
        .map(|(_, tag)| tag)
}

/// One saved string field.
fn saved_string(nbt: &Compound, key: &str) -> Result<String, AttachmentError> {
    match tag_of(nbt, key) {
        Some(Tag::String(text)) => Ok(text.to_string_lossy()),
        _ => Err(AttachmentError::Decode),
    }
}

/// The history's saved form: one entry per job with its dimension and its
/// cells (`pos` as an int array, the state texts and the optional cost).
fn encode_history(history: &runtime::UndoHistory) -> Result<Compound, AttachmentError> {
    let jobs: Vec<Tag> = history
        .jobs()
        .iter()
        .map(|job| {
            let cells: Vec<Tag> = job
                .cells
                .iter()
                .map(|cell| {
                    let mut entry = Compound::new();
                    entry.insert("pos".into(), Tag::IntArray(cell.pos.to_vec()));
                    entry.insert("before".into(), Tag::String(cell.before.as_str().into()));
                    entry.insert("after".into(), Tag::String(cell.after.as_str().into()));
                    if let Some(cost) = &cell.cost {
                        entry.insert("cost".into(), Tag::String(cost.as_str().into()));
                    }
                    Tag::Compound(entry)
                })
                .collect();
            let mut entry = Compound::new();
            entry.insert(
                "dimension".into(),
                Tag::String(job.dimension.as_str().into()),
            );
            entry.insert("cells".into(), Tag::List(cells));
            if job.is_guarded() {
                entry.insert("guarded".into(), Tag::Byte(1));
            }
            Tag::Compound(entry)
        })
        .collect();
    let mut out = Compound::new();
    out.insert("jobs".into(), Tag::List(jobs));
    Ok(out)
}

/// The history a saved compound holds; a malformed entry is a decode error
/// (the attachment keeps its saved value until it decodes).
fn decode_history(data: &Compound) -> Result<runtime::UndoHistory, AttachmentError> {
    let Some(Tag::List(jobs)) = tag_of(data, "jobs") else {
        return Err(AttachmentError::Decode);
    };
    let mut out = Vec::new();
    for job in jobs {
        let Tag::Compound(job) = job else {
            return Err(AttachmentError::Decode);
        };
        let dimension = saved_string(job, "dimension")?;
        let guarded = match tag_of(job, "guarded") {
            Some(Tag::Byte(flag)) => *flag != 0,
            // A history saved before the guard existed restores unguarded,
            // exactly as it did then.
            None => false,
            Some(_) => return Err(AttachmentError::Decode),
        };
        let Some(Tag::List(cells)) = tag_of(job, "cells") else {
            return Err(AttachmentError::Decode);
        };
        let mut record = if guarded {
            runtime::UndoJob::guarded(&dimension)
        } else {
            runtime::UndoJob::new(&dimension)
        };
        for cell in cells {
            let Tag::Compound(cell) = cell else {
                return Err(AttachmentError::Decode);
            };
            let Some(Tag::IntArray(pos)) = tag_of(cell, "pos") else {
                return Err(AttachmentError::Decode);
            };
            let [x, y, z] = pos.as_slice() else {
                return Err(AttachmentError::Decode);
            };
            let cost = match tag_of(cell, "cost") {
                Some(Tag::String(text)) => Some(text.to_string_lossy()),
                None => None,
                Some(_) => return Err(AttachmentError::Decode),
            };
            record.record(runtime::UndoCell {
                pos: [*x, *y, *z],
                before: saved_string(cell, "before")?,
                after: saved_string(cell, "after")?,
                cost,
            });
        }
        out.push(record);
    }
    Ok(runtime::UndoHistory::from_jobs(out))
}

/// The stack an undone cell's cost returns: one of the item the job paid,
/// resolved by id.
fn cost_stack(host: &mut dyn ServerHost, cost: &str) -> Option<ItemStack> {
    let id = Identifier::parse(cost).ok()?;
    let item = host.item_key(&id)?;
    ItemStack::new(item, 1)
}

/// The world an undo's restore reads before it writes: the cell's content, the
/// player's permission there and the entities colliding with the block being
/// put back (upstream `DestroySnapshot.canRestore`).
struct UndoWorld<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
}

impl runtime::RestoreWorld for UndoWorld<'_> {
    fn in_world(&mut self, pos: [i32; 3]) -> bool {
        // `Level.isInWorldBounds` and a loaded chunk: `block_state` answers
        // only for an observable position.
        self.level.block_state(self.host, pos).is_some()
    }

    fn may_interact(&mut self, pos: [i32; 3]) -> bool {
        // Spawn protection and the border; an unavailable answer never
        // refuses (the port's host-query rule).
        self.player.may_interact(self.host, pos) != Some(false)
    }

    fn clear(&mut self, pos: [i32; 3]) -> bool {
        // Upstream `level.isEmptyBlock(pos) || state.canBeReplaced(Fluids.EMPTY)`.
        let Some(state) = self.level.block_state(self.host, pos) else {
            return false;
        };
        let host: &dyn mod_api::Host = &*self.host;
        state.block().id(host) == "minecraft:air"
            || host.block_states().replaceable(state) == Some(true)
    }

    fn obstructed(&mut self, pos: [i32; 3], state: &str) -> bool {
        // Upstream `StickUtil.entitiesCollidingWithBlock`: the restored
        // block's collision shape at the cell against every living entity
        // (the player included, as there: a body inside the block would be
        // trapped by it). A state that cannot be read counts as obstructed:
        // the undo refuses rather than put back a block it cannot resolve.
        let Some(state) = self.host.block_state_id(state) else {
            return true;
        };
        let shapes = self
            .level
            .block_shape(self.host, state, pos, BlockShapeKind::Collision);
        let Some(shapes) = shapes else {
            return false;
        };
        for shape in shapes {
            let min = [
                f64::from(pos[0]) + shape[0],
                f64::from(pos[1]) + shape[1],
                f64::from(pos[2]) + shape[2],
            ];
            let max = [
                f64::from(pos[0]) + shape[3],
                f64::from(pos[1]) + shape[4],
                f64::from(pos[2]) + shape[5],
            ];
            let Some(entities) = self.level.entities_in(self.host, min, max) else {
                continue;
            };
            let host: &dyn mod_api::Host = &*self.host;
            let collides = entities.iter().any(|entity| {
                let living = entity
                    .classification(host)
                    .is_some_and(|category| category != MobCategory::Misc)
                    || entity
                        .kind(host)
                        .is_some_and(|kind| kind.id(host) == "minecraft:player");
                let body = entity.bounding_box(host);
                living && body.is_some_and(|body| overlaps(body, min, max))
            });
            if collides {
                return true;
            }
        }
        false
    }
}

/// Whether an entity box (`[[min]; 3], [[max]; 3]`) overlaps `min..max`: strict
/// overlap on every axis, so a face-only touch does not count.
fn overlaps(body: [[f64; 3]; 2], min: [f64; 3], max: [f64; 3]) -> bool {
    (0..3).all(|axis| body[0][axis] < max[axis] && body[1][axis] > min[axis])
}

/// Undo the player's newest recorded job: restore every cell the world allows
/// and return what each cost (upstream `UndoHistory.undo`). A cell the world
/// refuses (occupied, protected, colliding entity) stays in the history for a
/// later undo, so the entry is dropped only when the whole job is restored; a
/// job recorded in another dimension is refused and stays. Only a destruction
/// job is guarded: a placement's undo removes what it placed
/// (`PlaceSnapshot.canRestore` is `true` upstream).
fn undo_last(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(level) = player.level(&*host) else {
        return;
    };
    let dimension = level.dimension_id();
    let holder = Holder::Player(player.uuid());
    let Some(mut history) = UNDO_HISTORY
        .get_existing(host.attachments(), holder)
        .ok()
        .flatten()
    else {
        return;
    };
    let Some(job) = history.last() else {
        return;
    };
    if job.dimension != dimension {
        return;
    }
    let creative = player.is_creative(&*host).unwrap_or(false);
    // What a placement put down: only that is taken back and paid back, not what was mined or
    // built over since.
    let placed = if job.guarded {
        Vec::new()
    } else {
        job.cells.clone()
    };
    let runtime::UndoAttempt { steps, mut kept } = {
        let mut world = UndoWorld {
            host,
            level,
            player,
        };
        runtime::undo_attempt(&mut world, job, creative)
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    for step in &steps {
        let Some(state) = host.block_state_id(&step.state) else {
            continue;
        };
        let cell = placed.iter().find(|cell| cell.pos == step.pos);
        if let Some(cell) = cell {
            let Some(now) = level.block(&*host, step.pos) else {
                // Not loaded: a later undo may still reach it.
                kept.push(cell.clone());
                continue;
            };
            if now.id(&*host) != runtime::block_of(&cell.after) {
                continue;
            }
            if player.may_interact(&*host, step.pos) == Some(false) {
                kept.push(cell.clone());
                continue;
            }
        }
        // Upstream gives an item back only when the snapshot's restore
        // succeeded: a write the level refuses returns nothing.
        if level.set_block(host, step.pos, state, flags) != Ok(true) {
            kept.extend(cell.cloned());
            continue;
        }
        if let Some(cost) = &step.cost
            && !creative
            && let Some(stack) = cost_stack(host, cost)
        {
            let _ = player.give_stack(host, stack);
        }
    }
    history.settle_last(kept);
    let _ = UNDO_HISTORY.set(host.attachments(), holder, history);
}

/// Record one finished job in the player's undo history, capped by
/// `misc.UndoHistory`; the undo key later reads it back.
fn record_undo(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    journal: runtime::UndoJob,
    config: &runtime::Config,
) {
    if journal.is_empty() {
        return;
    }
    let holder = Holder::Player(player.uuid());
    let mut history = UNDO_HISTORY
        .get_existing(host.attachments(), holder)
        .ok()
        .flatten()
        .unwrap_or_default();
    if !history.record(journal, config.undo_history) {
        return;
    }
    let _ = UNDO_HISTORY.set(host.attachments(), holder, history);
}

/// Record one executed write in the job's journal: the cell's state before
/// and after it, and the item it cost (none in creative).
fn record_cell(
    host: &mut dyn ServerHost,
    journal: &mut runtime::UndoJob,
    cell: [i32; 3],
    before: Option<BlockState>,
    after: BlockState,
    cost: Option<ItemKey>,
) {
    let before = before.and_then(|state| host.block_state_string(state));
    let after = host.block_state_string(after);
    let (Some(before), Some(after)) = (before, after) else {
        return;
    };
    let cost = cost.map(|item| item.id(&*host));
    journal.record(runtime::UndoCell {
        pos: cell,
        before,
        after,
        cost,
    });
}

/// One supply source of a job, in draw order: the item each placed block
/// costs, the state placed for it, and how many items remain to draw.
/// The first source is the clicked (or off-hand-overridden) item; similar
/// items follow (upstream `getSupply` pool order).
struct SourceItem {
    item: ItemKey,
    block: BlockKey,
    state: BlockState,
    remaining: u32,
}

/// The supporting-block property copy of one use (upstream `PlaceSnapshot`'s
/// target-direction mode): the stick's `direction` option and the clicked
/// face's normal, so a cell's supporting block sits at `cell − normal`.
#[derive(Clone, Copy, Debug)]
struct SupportCopy {
    direction: runtime::Direction,
    normal: [i32; 3],
}

/// What one use places and pays: the ordered supply sources, the clicked
/// face, the stick that wears, whether the pool is drawn at random, the
/// range gate and the battery's per-block energy cost.
struct Placement<'a> {
    sources: Vec<SourceItem>,
    face: BlockFace,
    hand: Hand,
    stack: &'a ItemStack,
    random: bool,
    range: RangeLimit,
    battery_usage: u32,
    /// The supporting-block property copy, when this path has one: the
    /// construction plane does; the angel's support is its target cell (a
    /// different rule) and the air path has no supporting block.
    support_copy: Option<SupportCopy>,
    /// The click a placement state is built from (`state_for_placement`), when
    /// the path has one: the construction plane, the angel's block click and the
    /// angel's air click (a miss at the player) all do.
    origin: Option<PlacementOrigin>,
}

/// The click one use was made with, kept so every candidate cell can build the
/// `PlacementContext` vanilla's `getStateForPlacement` would see there (upstream
/// `StickItemUseContext`): the player's view angles and sneak state, the click
/// point and whether the ray started inside the shape.
#[derive(Clone, Copy, Debug)]
struct PlacementOrigin {
    clicked: [i32; 3],
    face: [i32; 3],
    hit: [f64; 3],
    inside: bool,
    yaw: f32,
    pitch: f32,
    sneaking: bool,
}

impl PlacementOrigin {
    /// Read the click and the placer's view from the use event and the player;
    /// None when the rotation is unreadable (the placement then keeps the
    /// source state, as before).
    fn of(host: &dyn Host, player: PlayerRef, event: &UseOnEvent<'_>) -> Option<Self> {
        let [yaw, pitch] = player.entity().rotation(host)?;
        Some(Self {
            clicked: event.pos,
            face: event.face,
            hit: event.hit.point,
            inside: event.hit.inside,
            yaw,
            pitch,
            sneaking: player.is_secondary_use_active(host).unwrap_or(false),
        })
    }

    /// The air click: upstream `ItemStick.use` builds a miss hit result at the
    /// player (`BlockHitResult.miss(look, fromVector(look), blockPosition())`)
    /// and `ActionAngel.getSnapshotsFromAir` hands it to `getPlaceSnapshot`, so
    /// vanilla's `getStateForPlacement` runs there too, with the hit translated
    /// from the player's block into the computed cell. None when the rotation
    /// is unreadable.
    fn of_air(host: &dyn Host, player: PlayerRef, look: [f64; 3], feet: [i32; 3]) -> Option<Self> {
        let [yaw, pitch] = player.entity().rotation(host)?;
        let (hit, face, clicked) = runtime::air_click(look, feet);
        Some(Self {
            clicked,
            face,
            hit,
            // BlockHitResult.miss reports the ray as not inside a shape.
            inside: false,
            yaw,
            pitch,
            sneaking: player.is_secondary_use_active(host).unwrap_or(false),
        })
    }

    /// Vanilla's `BlockPlaceContext` for `cell`, item and replacement flag, as
    /// upstream's `StickItemUseContext` builds it: the hit point is translated
    /// into the cell and the click is reported on the cell itself.
    fn context(&self, cell: [i32; 3], item: ItemKey, replace_clicked: bool) -> PlacementContext {
        let mut context = PlacementContext::new(
            BlockPos::new(cell[0], cell[1], cell[2]),
            direction_of(self.face),
            Some(item),
        );
        context.hit = runtime::hit_in_cell(self.hit, self.clicked, cell);
        context.inside = self.inside;
        context.source = PlacementSource::Player {
            yaw: self.yaw,
            pitch: self.pitch,
            sneaking: self.sneaking,
        };
        context.replace_clicked = replace_clicked;
        context
    }
}

/// The `Direction` an axis normal names (the `PlacementContext` face type).
fn direction_of(normal: [i32; 3]) -> Direction {
    match normal {
        [0, -1, 0] => Direction::Down,
        [0, 1, 0] => Direction::Up,
        [0, 0, -1] => Direction::North,
        [0, 0, 1] => Direction::South,
        [-1, 0, 0] => Direction::West,
        _ => Direction::East,
    }
}

/// The last use's per-cell readout, for `/constructionstick stick last`: the
/// placement state vanilla gave the cell, the final written state and whether
/// it could survive there. Server-side, bounded; the e2e parses it as the
/// in-game proof of the placement-state and survival queries.
static LAST_PLACEMENT: Mutex<Vec<(String, String, bool)>> = Mutex::new(Vec::new());

/// The most cells one readout keeps (a wooden stick places 3; a large plane
/// keeps its first cells, which is where the clicked face starts).
const LAST_LIMIT: usize = 8;

/// Forget the previous use's readout.
fn clear_last() {
    if let Ok(mut last) = LAST_PLACEMENT.lock() {
        last.clear();
    }
}

/// Record one attempted cell before it is written or skipped.
fn record_last(
    host: &mut dyn ServerHost,
    placement: BlockState,
    placed: BlockState,
    survives: bool,
) {
    let (Some(placement), Some(placed)) = (
        host.block_state_string(placement),
        host.block_state_string(placed),
    ) else {
        return;
    };
    if let Ok(mut last) = LAST_PLACEMENT.lock()
        && last.len() < LAST_LIMIT
    {
        last.push((placement, placed, survives));
    }
}

/// The `/constructionstick last` readout lines (empty when no use ran yet).
fn last_lines() -> Vec<String> {
    LAST_PLACEMENT
        .lock()
        .map(|last| {
            last.iter()
                .map(|(placement, placed, survives)| {
                    runtime::last_line(placement, placed, *survives)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The `BlockFace` a click normal names.
fn block_face(normal: [i32; 3]) -> Option<BlockFace> {
    Some(match normal {
        [0, -1, 0] => BlockFace::Down,
        [0, 1, 0] => BlockFace::Up,
        [0, 0, -1] => BlockFace::North,
        [0, 0, 1] => BlockFace::South,
        [-1, 0, 0] => BlockFace::West,
        [1, 0, 0] => BlockFace::East,
        _ => return None,
    })
}

/// Whether `cell` lies inside the level's world border (the `[min_x, min_z, max_x,
/// max_z]` the host reports; no border means everything is inside). The direct
/// placement path checks loaded and absolute world bounds, not the border this
/// server configures.
fn in_border(border: Option<[f64; 4]>, cell: [i32; 3]) -> bool {
    border.is_none_or(|[min_x, min_z, max_x, max_z]| {
        let x = f64::from(cell[0]) + 0.5;
        let z = f64::from(cell[2]) + 0.5;
        x >= min_x && x <= max_x && z >= min_z && z <= max_z
    })
}

/// The upstream `MaxRange` gate (`StickUtil.isPositionModifiable`): the
/// Chebyshev distance in x/z from the player's block position to the cell,
/// with 0 meaning unlimited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RangeLimit {
    origin: Option<[i32; 3]>,
    max: u32,
}

impl RangeLimit {
    /// The gate for a player under `config`. An unreadable position never
    /// refuses (this port's host-query rule).
    fn of(host: &dyn ServerHost, player: PlayerRef, config: &runtime::Config) -> Self {
        let host: &dyn Host = host;
        Self {
            origin: player.entity().block_position(host),
            max: config.max_range,
        }
    }

    /// Whether `cell` is within range.
    fn allows(&self, cell: [i32; 3]) -> bool {
        self.origin
            .is_none_or(|origin| runtime::within_range(origin, cell, self.max))
    }
}

/// Whether the player may write at `cell`: the upstream `MaxRange` gate, the
/// level's world border, the game's own `mayUseItemAt` for the held stick
/// (build permission, and adventure's `can_place_on`), and `mayInteract` —
/// spawn protection plus the border, the check the server itself makes before
/// a player-directed write. All of them are "not `Some(false)`": an
/// unavailable answer never refuses a cell.
fn may_write(
    host: &dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    cell: [i32; 3],
    face: BlockFace,
    stack: &ItemStack,
    range: RangeLimit,
) -> bool {
    range.allows(cell)
        && in_border(level.world_border(host), cell)
        && player.may_use_item_at(host, cell, face, stack) != Some(false)
        && player.may_interact(host, cell) != Some(false)
}

/// The states a cell is placed with: vanilla's placement state for the cell
/// (`Block.getStateForPlacement` through [`LevelRef::state_for_placement`],
/// with the click translated into the cell as upstream `StickItemUseContext`
/// does) and the final state - that placement state, or in `direction =
/// target` (the default) it with the supporting block's orientation properties
/// copied over (upstream `PlaceSnapshot`). Without an origin (an unreadable
/// rotation) the source state is the base. The support copy reads the block
/// behind the cell at `cell − normal`. None when the game's own placement says
/// the block can't go there, as a door with no room for its upper half.
fn cell_state(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cell: [i32; 3],
    support_copy: Option<SupportCopy>,
    base: BlockState,
    origin: Option<&PlacementOrigin>,
    item: ItemKey,
) -> Option<(BlockState, BlockState)> {
    let placement = match origin {
        Some(origin) => {
            let replace_clicked = level
                .block_state(&*host, cell)
                .is_some_and(|state| host.block_states().replaceable(state) == Some(true));
            let context = origin.context(cell, item, replace_clicked);
            match level.state_for_placement(&mut *host, base.block(), &context) {
                Ok(Some(state)) => state,
                // None is vanilla's null: nothing goes there.
                Ok(None) => return None,
                // An unavailable answer: this port's rule keeps the base then.
                Err(_) => base,
            }
        }
        None => base,
    };
    let Some(SupportCopy { direction, normal }) = support_copy else {
        return Some((placement, placement));
    };
    if direction != runtime::Direction::Target {
        return Some((placement, placement));
    }
    let support_pos = [
        cell[0] - normal[0],
        cell[1] - normal[1],
        cell[2] - normal[2],
    ];
    let Some(support) = level.block_state(host, support_pos) else {
        return Some((placement, placement));
    };
    let Some(placement_text) = host.block_state_string(placement) else {
        return Some((placement, placement));
    };
    let Some(support_text) = host.block_state_string(support) else {
        return Some((placement, placement));
    };
    let Some(oriented) = runtime::orient(direction, &placement_text, &support_text) else {
        return Some((placement, placement));
    };
    Some((
        placement,
        host.block_state_id(&oriented).unwrap_or(placement),
    ))
}

/// Play the place sound of the first block a job executed, once: upstream
/// `StickJob.doIt` reads the first executed snapshot's state
/// (`placeSnapshots.getFirst().getBlockState()`) and plays its
/// `SoundType.getPlaceSound()` at the player's block position on the blocks
/// channel with the sound type's own volume and pitch (`StickJob.java:113-117`).
/// The same line covers every action: a placed block, a destroyed one or a
/// replacement's new state. Nothing is played when the host cannot read the
/// state's sounds or the player's position.
fn play_place_sound(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    state: BlockState,
) {
    let position = {
        let host: &dyn Host = &*host;
        player.entity().block_position(host)
    };
    let Some(position) = position else {
        return;
    };
    let Some(sound) = host.block_states().sound(state) else {
        return;
    };
    // A block position is played from its centre (vanilla `Level.playSound`
    // takes the BlockPos and adds 0.5 to each coordinate).
    let at = [
        f64::from(position[0]) + 0.5,
        f64::from(position[1]) + 0.5,
        f64::from(position[2]) + 0.5,
    ];
    let _ = level.play_sound(
        host,
        &sound.place,
        at,
        SoundSource::Blocks,
        sound.volume,
        sound.pitch,
    );
}

/// Place the planned cells, paying one item per placed block from the first
/// supply source with stock left (target first, then similars) and one
/// durability per placed block: creative places for free, a cell the game
/// refuses is skipped and the fill continues, and a block whose payment
/// fails is put back while the next source is tried. Every executed write is
/// recorded in `journal` for the undo history. Returns how many blocks were
/// actually placed.
fn place(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    cells: &[[i32; 3]],
    placement: &mut Placement<'_>,
    journal: &mut runtime::UndoJob,
) -> u32 {
    let Placement {
        sources,
        face,
        hand,
        stack,
        random,
        range,
        battery_usage,
        support_copy,
        origin,
    } = placement;
    let random = *random;
    let range = *range;
    let battery_usage = *battery_usage;
    let support_copy = *support_copy;
    let origin = *origin;
    clear_last();
    let creative = player.is_creative(host).unwrap_or(false);
    let mut damage = stack.damage();
    let mut placed = 0u32;
    // The first block actually placed: upstream plays its sound after the loop.
    let mut first_placed: Option<BlockState> = None;
    'cells: for cell in cells {
        // The direct placement path tests loaded chunks and the absolute world
        // bounds; it does not test the configured border or the game's own use
        // permission, so the fill checks both before writing a cell. A refused cell
        // is skipped, as a refusal from the old placement call was.
        if !may_write(&*host, player, level, *cell, *face, stack, range) {
            continue;
        }
        // A random job retries the cell with the next drawn source when the game
        // refuses the placement (upstream draws again from its pool); every other
        // job moves on to the next cell as before.
        let mut tried: Vec<usize> = Vec::new();
        loop {
            let index = if random {
                let weights: Vec<u32> = sources
                    .iter()
                    .enumerate()
                    .map(|(index, source)| {
                        if tried.contains(&index) {
                            0
                        } else {
                            source.remaining
                        }
                    })
                    .collect();
                random_draw(&mut *host, level, &weights)
            } else {
                sources.iter().position(|source| source.remaining > 0)
            };
            let Some(index) = index else {
                break;
            };
            let source = &mut sources[index];
            let (state, item) = (source.state, source.item);
            let Some((placement_state, state)) = cell_state(
                &mut *host,
                level,
                *cell,
                support_copy,
                state,
                origin.as_ref(),
                item,
            ) else {
                continue 'cells;
            };
            // Vanilla's own two checks before a placement (upstream PlaceSnapshot
            // runs them too): the state must survive at the cell and no building
            // entity may overlap it. An unavailable answer never refuses a cell
            // (this port's host-query rule); a refusal is skipped like a border
            // refusal, and the fill moves on.
            let (survives, unobstructed) = {
                let read: &dyn Host = &*host;
                (
                    level.can_survive(read, *cell, state) != Ok(false),
                    level.is_unobstructed(read, *cell, state) != Ok(false),
                )
            };
            record_last(host, placement_state, state, survives);
            if !survives || !unobstructed {
                continue 'cells;
            }
            let before = level.block_state(host, *cell);
            // The closest supported shape of vanilla's placement path: the state is
            // written in the planned cell and `setPlacedBy` runs in the player's turn.
            if player.place_block(host, level, *cell, state, true).is_err() {
                if random {
                    tried.push(index);
                    continue;
                }
                continue 'cells;
            }
            if !creative {
                if take_items(host, player, item, 1) == 0 {
                    if let Some(before) = before {
                        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                        let _ = level.set_block(host, *cell, before, flags);
                    }
                    source.remaining = 0;
                    continue 'cells;
                }
                source.remaining -= 1;
                placed += 1;
                // Only an executed (paid) block is in upstream's executed list,
                // and its sound is the job's.
                first_placed.get_or_insert(state);
                record_cell(host, journal, *cell, before, state, Some(item));
                // Creative pays no durability (upstream skips the wear entirely), so a
                // creative stick never wears out however many blocks it places.
                match wear(host, player, *hand, stack, damage, battery_usage) {
                    Some(next) => damage = next,
                    // The stick broke on the block just placed: no more cells, but
                    // the job's sound still plays (upstream plays after the loop).
                    None => break 'cells,
                }
            } else {
                if random {
                    // Upstream decrements its supply counts in creative too (the
                    // payment is a separate step); the non-random creative path
                    // keeps its unbounded source.
                    source.remaining -= 1;
                }
                placed += 1;
                first_placed.get_or_insert(state);
                record_cell(host, journal, *cell, before, state, None);
            }
            break;
        }
    }
    if runtime::place_sound_count(placed) > 0
        && let Some(state) = first_placed
    {
        play_place_sound(host, player, level, state);
    }
    placed
}

/// The world a destruction use reads: the clicked wall, the sight line through
/// the clicked face, and the blocks that may actually be removed.
struct DestructionWorld<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    creative: bool,
    config: &'a runtime::Config,
    range: RangeLimit,
}

impl runtime::DestroyWorld for DestructionWorld<'_> {
    fn block(&mut self, pos: [i32; 3]) -> Option<String> {
        let host: &dyn mod_api::Host = &*self.host;
        self.level.block(host, pos).map(|block| block.id(host))
    }

    fn permeable(&mut self, pos: [i32; 3]) -> bool {
        // Upstream `StickUtil.isBlockPermeable`: air, or an empty collision shape.
        let Some(state) = self.level.block_state(self.host, pos) else {
            return false;
        };
        let host: &dyn mod_api::Host = &*self.host;
        if state.block().id(host) == "minecraft:air" {
            return true;
        }
        matches!(
            self.level
                .block_shape(self.host, state, pos, BlockShapeKind::Collision),
            Some(shapes) if shapes.is_empty()
        )
    }

    fn removable(&mut self, pos: [i32; 3]) -> bool {
        // Upstream `StickUtil.isBlockRemovable`: inside the world, `mayInteract`,
        // then (for a survival player) a destroyable block with no block entity.
        if !self.range.allows(pos) {
            return false;
        }
        let Some(state) = self.level.block_state(self.host, pos) else {
            return false;
        };
        if self.player.may_interact(self.host, pos) == Some(false) {
            return false;
        }
        if self.creative {
            return true;
        }
        let destroyable = self
            .host
            .block_states()
            .destroy_speed(state)
            .is_none_or(|speed| speed > -1.0);
        let no_block_entity = self.host.block_entity(self.level, pos).is_none();
        destroyable && no_block_entity
    }

    fn similar(&mut self, a: &str, b: &str) -> bool {
        runtime::is_similar_in(self.config.similar_groups(), a, b)
    }
}

/// A right click with a stick whose active upgrade is destruction: remove the
/// matching blocks of the clicked plane (upstream `ActionDestruction`), void
/// them (a plain air write, never the loot path) and wear the stick one per
/// removed block. Answering consumes the click only when a block was removed
/// (upstream `StickJob.doIt` returns whether anything executed).
fn destroy_on_block(
    host: &mut dyn ServerHost,
    event: &mut UseOnEvent<'_>,
    tier: runtime::Stick,
    player: PlayerRef,
    level: LevelRef,
    target: &str,
    config: &runtime::Config,
) -> Option<InteractionResult> {
    let creative = player.is_creative(host).unwrap_or(false);
    let options = runtime::PlanOptions {
        match_mode: match_option(event.stack),
        lock: lock_option(event.stack),
    };
    let remaining = remaining_uses(host, player, event.hand, event.stack, tier.battery_usage);
    let limit = runtime::destroy_limit(tier.destruction, remaining);
    if limit == 0 {
        return None;
    }
    let range = RangeLimit::of(host, player, config);
    let cells = {
        let mut world = DestructionWorld {
            host,
            level,
            player,
            creative,
            config,
            range,
        };
        runtime::destroy_plan(&mut world, event.pos, event.face, target, limit, options)
    };
    if cells.is_empty() {
        return None;
    }
    let face = block_face(event.face)?;
    let air = host.block_state_id("minecraft:air")?;
    let mut damage = event.stack.damage();
    let mut removed = 0u32;
    let mut journal = runtime::UndoJob::guarded(level.dimension_id());
    // The first block actually removed: upstream plays its sound after the loop
    // (`DestroySnapshot.getBlockState` is the destroyed state).
    let mut first_removed: Option<BlockState> = None;
    for cell in &cells {
        if !may_write(host, player, level, *cell, face, event.stack, range) {
            continue;
        }
        let state = level.block_state(host, *cell);
        // A plain air write: the block is voided, no loot runs (upstream
        // `removeBlock`, `level.removeBlock(pos, false)`).
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if level.set_block(host, *cell, air, flags).is_err() {
            continue;
        }
        removed += 1;
        if let Some(state) = state {
            first_removed.get_or_insert(state);
            record_cell(host, &mut journal, *cell, Some(state), air, None);
        }
        if !creative {
            match wear(
                host,
                player,
                event.hand,
                event.stack,
                damage,
                tier.battery_usage,
            ) {
                Some(next) => damage = next,
                // The stick broke on the block just removed: the use is over.
                None => break,
            }
        }
    }
    if runtime::place_sound_count(removed) > 0
        && let Some(state) = first_removed
    {
        play_place_sound(host, player, level, state);
    }
    if removed > 0 {
        record_undo(host, player, journal, config);
    }
    (removed > 0).then_some(InteractionResult::SuccessServer)
}

/// The world a replacement use reads: the clicked wall and the cells that may
/// actually be swapped (upstream `StickUtil.isBlockReplaceable`).
struct ReplacementWorld<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    creative: bool,
    config: &'a runtime::Config,
    range: RangeLimit,
}

impl runtime::ReplaceWorld for ReplacementWorld<'_> {
    fn block(&mut self, pos: [i32; 3]) -> Option<String> {
        let host: &dyn mod_api::Host = &*self.host;
        self.level.block(host, pos).map(|block| block.id(host))
    }

    fn replaceable(&mut self, pos: [i32; 3]) -> bool {
        // Upstream `StickUtil.isBlockReplaceable`: inside the world,
        // `mayInteract`, not in `#non_replaceable`, no fluid, and for a
        // survival player a destroyable block with no block entity.
        if !self.range.allows(pos) {
            return false;
        }
        let Some(state) = self.level.block_state(self.host, pos) else {
            return false;
        };
        if self.player.may_interact(self.host, pos) == Some(false) {
            return false;
        }
        if self
            .host
            .block_in_tag(state.block(), runtime::NON_REPLACEABLE_TAG)
            == Some(true)
        {
            return false;
        }
        if self
            .host
            .block_state_string(state)
            .is_some_and(|state| runtime::is_two_part(&state))
        {
            return false;
        }
        if let Some(fluid) = self.host.state_fluid_state(state)
            && !fluid.is_empty()
        {
            return false;
        }
        if self.creative {
            return true;
        }
        let destroyable = self
            .host
            .block_states()
            .destroy_speed(state)
            .is_none_or(|speed| speed > -1.0);
        let no_block_entity = self.host.block_entity(self.level, pos).is_none();
        destroyable && no_block_entity
    }

    fn similar(&mut self, a: &str, b: &str) -> bool {
        runtime::is_similar_in(self.config.similar_groups(), a, b)
    }
}

/// A right click with a stick whose active upgrade is replacement: swap the
/// matching blocks of the clicked plane for the off-hand block (upstream
/// `ActionReplace` + `ReplaceSnapshot`), dropping the old block in survival and
/// wearing the stick one per swapped block. Answering consumes the click only
/// when a block was swapped.
fn replace_on_block(
    host: &mut dyn ServerHost,
    event: &mut UseOnEvent<'_>,
    tier: runtime::Stick,
    player: PlayerRef,
    level: LevelRef,
    target: &str,
    config: &runtime::Config,
) -> Option<InteractionResult> {
    // Upstream requires a BlockItem in the off hand: it is both the new block
    // and the payment. The off-hand read is the 0.2.8 classification.
    let off_stack = off_hand_stack(host, player)?;
    let off_item = off_stack.item();
    let off_count = off_stack.count();
    let off_block = host.item_block(off_item)?;
    let new_id = off_block.id(host);
    let new_state = host.block_state_id(&new_id)?;
    if runtime::is_two_part(&host.block_state_string(new_state)?) {
        return None;
    }
    let creative = player.is_creative(host).unwrap_or(false);
    let options = runtime::PlanOptions {
        match_mode: match_option(event.stack),
        lock: lock_option(event.stack),
    };
    let remaining = remaining_uses(host, player, event.hand, event.stack, tier.battery_usage);
    let payment = if creative {
        runtime::Payment::Creative
    } else {
        runtime::Payment::Survival
    };
    // The tier's construction limit caps the plane; a survival use is also
    // capped by the off-hand supply it pays with.
    let limit = runtime::use_limit(tier.limit, payment, remaining, off_count);
    if limit == 0 {
        return None;
    }
    let range = RangeLimit::of(host, player, config);
    let cells = {
        let mut world = ReplacementWorld {
            host,
            level,
            player,
            creative,
            config,
            range,
        };
        runtime::replace_plan(
            &mut world, event.pos, event.face, target, &new_id, limit, options,
        )
    };
    if cells.is_empty() {
        return None;
    }
    let face = block_face(event.face)?;
    let mut damage = event.stack.damage();
    let mut replaced = 0u32;
    // No undo journal here: upstream's `ReplaceSnapshot.canRestore` is false,
    // so a replacement job is not undoable, and the old block dropped as an
    // item would make a restored one a duplicate.
    for cell in &cells {
        if !may_write(host, player, level, *cell, face, event.stack, range) {
            continue;
        }
        let Some(old_state) = level.block_state(host, *cell) else {
            continue;
        };
        let old_item = host.block_item(old_state.block());
        // The closest supported placement: the state is written in the cell
        // and `setPlacedBy` runs in the player's turn.
        if player
            .place_block(host, level, *cell, new_state, true)
            .is_err()
        {
            continue;
        }
        if creative {
            replaced += 1;
            continue;
        }
        if take_items(host, player, off_item, 1) == 0 {
            // The payment failed: put the old block back (upstream
            // `forceRestore`).
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            let _ = level.set_block(host, *cell, old_state, flags);
            continue;
        }
        // Upstream `ReplaceSnapshot.onSuccess`: the old block drops as its
        // item (survival only). 10 is an item entity's default pickup delay.
        if let Some(old_item) = old_item
            && old_item.id(host) != "minecraft:air"
            && let Some(stack) = ItemStack::new(old_item, 1)
        {
            let x = f64::from(cell[0]) + 0.5;
            let y = f64::from(cell[1]) + 0.5;
            let z = f64::from(cell[2]) + 0.5;
            let _ = level.spawn_item(host, x, y, z, stack, 10);
        }
        replaced += 1;
        match wear(
            host,
            player,
            event.hand,
            event.stack,
            damage,
            tier.battery_usage,
        ) {
            Some(next) => damage = next,
            // The stick broke on the block just swapped: the use is over.
            None => break,
        }
    }
    if runtime::place_sound_count(replaced) > 0 {
        // Upstream's sound comes from the first executed snapshot, and
        // `ReplaceSnapshot.getBlockState()` is the new block.
        play_place_sound(host, player, level, new_state);
    }
    (replaced > 0).then_some(InteractionResult::SuccessServer)
}

/// A right click with a construction stick into the air: upstream's
/// `ItemStick.use` (server side, not crouching) builds a job from a miss hit
/// result, and only the angel action has an air path there
/// (`ActionAngel.getSnapshotsFromAir`): one block at
/// `round(playerCentre + look * 2)`, paid from the ordinary supply pool and
/// wearing one durability. Every other action's air path returns no snapshots.
fn use_in_air(
    host: &mut dyn ServerHost,
    event: &mut UseItemEvent<'_>,
) -> Option<InteractionResult> {
    let config = load_config(host);
    let tier = config.stick(&event.stack.item().id(host))?;
    let player = host.player(event.player)?;
    if player.is_spectator(host) == Some(true) {
        return None;
    }
    let entity = player.entity();
    // Upstream `ItemStick.use`: a sneaking player does not run the air path.
    if entity.is_crouching(host) == Some(true) {
        return None;
    }
    let upgrades = upgrades_option(event.stack);
    let upgrade_ids: Vec<&str> = upgrades.iter().map(String::as_str).collect();
    if runtime::action_of(&upgrade_ids) != runtime::StickAction::Angel {
        // Only the angel action builds in the air; the others return no snapshots.
        return None;
    }
    let level = player.level(host)?;
    let creative = player.is_creative(host).unwrap_or(false);
    // `ActionAngel.getSnapshotsFromAir`: no placement once a survival player
    // has fallen more than ten blocks (`Entity.fallDistance`), unless the
    // AngelFalling config lifts the guard.
    if !runtime::angel_air_allowed(creative, entity.fall_distance(host), config.angel_falling) {
        return None;
    }
    let centre = runtime::player_centre(entity.position(host)?, entity.dimensions(host)?);
    let look = entity.view_vector(host)?;
    let face = block_face(runtime::look_normal(look))?;
    // Upstream `getTargetItem` on the miss hit result: the block at the
    // player's own block position anchors the ordinary pool (often air: then
    // only the off-hand override or the random pool supplies anything).
    let target = entity.block_position(host).and_then(|feet| {
        let block = level.block(host, feet)?;
        let item = host.block_item(block)?;
        let id = item.id(host);
        if id == "minecraft:air" {
            return None;
        }
        let state = level.block_state(host, feet)?;
        Some((block, state, id))
    });
    let random = random_option(event.stack);
    let mut sources = if let Some(off_stack) = off_hand_stack(host, player) {
        let off_item = off_stack.item();
        match host.item_block(off_item).and_then(|block| {
            host.block_state_id(&block.id(host))
                .map(|state| (block, state))
        }) {
            Some((block, state)) => vec![SourceItem {
                item: off_item,
                block,
                state,
                remaining: count_items(host, player, off_item),
            }],
            None => Vec::new(),
        }
    } else if random {
        random_sources(host, player)
    } else if let Some((block, state, id)) = target {
        ordered_sources(
            host,
            player,
            &id,
            block,
            state,
            match_option(event.stack),
            config.similar_groups(),
        )
    } else {
        Vec::new()
    };
    retain_placable(host, &config, &mut sources);
    let remaining = remaining_uses(host, player, event.hand, event.stack, tier.battery_usage);
    let supply: u32 = sources.iter().map(|source| source.remaining).sum();
    let payment = if creative {
        runtime::Payment::Creative
    } else {
        runtime::Payment::Survival
    };
    // The angel action's own limit is its tier range (`StickJob.getSnapshots`).
    let limit = runtime::use_limit(tier.angel, payment, remaining, supply);
    if limit == 0 {
        return None;
    }
    let origin = entity.block_position(host);
    let cell = {
        let mut world = AngelWorld {
            inner: LevelWorld {
                host,
                level,
                actor: event.player,
                replace: replace_option(event.stack),
                config: &config,
                origin,
            },
            player,
            face,
            stack: event.stack,
        };
        runtime::angel_air_target(&mut world, centre, look)
    }?;
    let mut placement = Placement {
        sources,
        face,
        hand: event.hand,
        stack: event.stack,
        random,
        range: RangeLimit::of(host, player, &config),
        battery_usage: tier.battery_usage,
        support_copy: None,
        // The air click is a miss anchored at the player (upstream
        // `ItemStick.use`), and the angel's air path builds its snapshot from
        // it: vanilla's placement state comes from that hit, not the source.
        origin: origin.and_then(|feet| PlacementOrigin::of_air(&*host, player, look, feet)),
    };
    let mut journal = runtime::UndoJob::new(level.dimension_id());
    let placed = place(host, player, level, &[cell], &mut placement, &mut journal);
    record_undo(host, player, journal, &config);
    (placed > 0).then_some(InteractionResult::SuccessServer)
}

/// A right click with a construction stick on a block: fill the clicked face's plane
/// with copies of the clicked block. Answering consumes the click.
fn use_on_block(
    host: &mut dyn ServerHost,
    event: &mut UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let config = load_config(host);
    let tier = config.stick(&event.stack.item().id(host))?;
    let player = host.player(event.player)?;
    if player.is_spectator(host) == Some(true) {
        return None;
    }
    let level = player.level(host)?;
    let clicked = level.block(host, event.pos)?;
    let clicked_id = clicked.id(host);
    // The stick's upgrade list selects the action (upstream
    // `StickUpgradesSelectable.get().getStickAction()`): destruction removes
    // the clicked plane instead of placing into it, so it needs no supply.
    let upgrades = upgrades_option(event.stack);
    let upgrade_ids: Vec<&str> = upgrades.iter().map(String::as_str).collect();
    let action = runtime::action_of(&upgrade_ids);
    if action == runtime::StickAction::Destruction {
        return destroy_on_block(host, event, tier, player, level, &clicked_id, &config);
    }
    if action == runtime::StickAction::Replacement {
        // Upstream refuses the whole job when the clicked block is in
        // `#non_replaceable` (`ActionReplace.getSnapshots`).
        if host.block_in_tag(clicked, runtime::NON_REPLACEABLE_TAG) == Some(true) {
            return None;
        }
        return replace_on_block(host, event, tier, player, level, &clicked_id, &config);
    }
    let state = level.block_state(host, event.pos)?;
    let item = host.block_item(clicked)?;
    if item.id(host) == "minecraft:air" {
        return None;
    }
    let clicked_item_id = item.id(host);
    // Upstream's off-hand source override (`SupplierInventory.getSupply`): if
    // the off hand holds a block item, it is the only source — the job places
    // that item's block (at its default state; the pin has no
    // `getStateForPlacement` query, recorded in notes) and pays from it,
    // even when the main inventory holds the clicked block's item. A stick
    // used from the off hand resolves to `Other` (sticks place no block), so
    // the override never fires on the stick itself.
    let offhand_item = off_hand_stack(host, player).map(|stack| stack.item());
    let offhand_block = offhand_item.and_then(|off_item| host.item_block(off_item));
    let offhand_kind = offhand_item.map(|_| {
        if offhand_block.is_some() {
            runtime::OffHandKind::BlockItem
        } else {
            runtime::OffHandKind::Other
        }
    });
    let choice = runtime::source_choice(offhand_kind);
    let (state, item, source_block) = match choice {
        runtime::SourceChoice::OffHand => {
            let off_item = offhand_item?;
            match offhand_block
                .and_then(|block| host.block_state_id(&block.id(host)).map(|s| (s, block)))
            {
                Some((off_state, off_block)) => (off_state, off_item, off_block),
                // The off-hand block's state does not resolve: keep the
                // clicked block as the source rather than place nothing.
                None => (state, item, clicked),
            }
        }
        runtime::SourceChoice::Clicked => (state, item, clicked),
    };
    let creative = player.is_creative(host).unwrap_or(false);
    let random = random_option(event.stack);
    // The per-stack options: the stick's own components, each absent one at
    // upstream's default (`StickOptions`). `direction` and the write side are
    // re-gated blocked in notes (no placement-state query, no client→server
    // action), so only `match`, `lock` and `replace` are read.
    let options = runtime::PlanOptions {
        match_mode: match_option(event.stack),
        lock: lock_option(event.stack),
    };
    // The ordered supply pool (upstream `getSupply`): the off-hand override
    // is the only source; otherwise the clicked item first, then its
    // similar-group items the player actually holds (`match = exact` keeps
    // only the clicked item; the groups are the config file's). A similar
    // source whose block/state does not resolve is skipped, as upstream's
    // snapshot draw skips a source with no valid state.
    let mut sources: Vec<SourceItem> = Vec::new();
    if random {
        sources = random_sources(host, player);
    } else if creative {
        sources.push(SourceItem {
            item,
            block: source_block,
            state,
            remaining: u32::MAX,
        });
    } else if matches!(choice, runtime::SourceChoice::OffHand) {
        sources.push(SourceItem {
            item,
            block: source_block,
            state,
            remaining: count_items(host, player, item),
        });
    } else {
        sources = ordered_sources(
            host,
            player,
            &clicked_item_id,
            clicked,
            state,
            options.match_mode,
            config.similar_groups(),
        );
    }
    // The `#non_placable` blacklist (`StickUtil.placeBlock`) and the block-entity
    // list (`StickUtil.isTEAllowed`, `BEList`/`BEWhitelist`): a denied source is
    // dropped from the pool here, which is the snapshot-skip upstream does per
    // cell (cells then draw the next source; a sole denied source places
    // nothing).
    retain_placable(host, &config, &mut sources);
    // The stick's own remaining durability caps every job, and in survival the supply
    // caps it too (creative pays nothing). Both are upstream's `StickJob` rules.
    let remaining = remaining_uses(host, player, event.hand, event.stack, tier.battery_usage);
    let supply = sources.iter().map(|s| s.remaining).sum::<u32>();
    let payment = if creative {
        runtime::Payment::Creative
    } else {
        runtime::Payment::Survival
    };
    let limit = runtime::use_limit(tier.limit, payment, remaining, supply);
    if limit == 0 {
        return None;
    }
    // The angel action (upstream `ActionAngel`): one block on the far side of
    // the row the player looks at. Step opposite the clicked face up to the
    // tier's range (capped by the remaining durability) and take the first
    // cell a placement can be built for; the regular supply pool pays it and
    // the stick wears one.
    if action == runtime::StickAction::Angel {
        let face = block_face(event.face)?;
        let steps = runtime::angel_steps(tier.angel, remaining);
        let origin = player.entity().block_position(host);
        let target = {
            let mut world = AngelWorld {
                inner: LevelWorld {
                    host,
                    level,
                    actor: event.player,
                    replace: replace_option(event.stack),
                    config: &config,
                    origin,
                },
                player,
                face,
                stack: event.stack,
            };
            runtime::angel_target(&mut world, event.pos, event.face, steps)
        };
        let Some(cell) = target else {
            // Upstream `ItemStick.useOn` answers FAIL when the job placed
            // nothing, so `Item.use` (the air path) never runs after it.
            return Some(InteractionResult::Fail);
        };
        let mut placement = Placement {
            sources,
            face,
            hand: event.hand,
            stack: event.stack,
            random,
            range: RangeLimit::of(host, player, &config),
            battery_usage: tier.battery_usage,
            support_copy: None,
            origin: PlacementOrigin::of(&*host, player, event),
        };
        let mut journal = runtime::UndoJob::new(level.dimension_id());
        let placed = place(host, player, level, &[cell], &mut placement, &mut journal);
        record_undo(host, player, journal, &config);
        // Upstream consumes the click only when the snapshot executed, and
        // answers FAIL otherwise (no fall-through to the air path).
        return if placed > 0 {
            Some(InteractionResult::SuccessServer)
        } else {
            Some(InteractionResult::Fail)
        };
    }
    let origin = player.entity().block_position(host);
    let cells = {
        let mut world = LevelWorld {
            host,
            level,
            actor: event.player,
            replace: replace_option(event.stack),
            config: &config,
            origin,
        };
        runtime::plan(
            &mut world,
            event.pos,
            event.face,
            &clicked_id,
            limit,
            options,
        )
    };
    if cells.is_empty() {
        return None;
    }
    let face = block_face(event.face)?;
    let mut placement = Placement {
        sources,
        face,
        hand: event.hand,
        stack: event.stack,
        random,
        range: RangeLimit::of(host, player, &config),
        battery_usage: tier.battery_usage,
        // The construction plane is the path whose support is the block
        // behind each cell, so it is the one that copies the support's
        // orientation (upstream `ActionConstruction`).
        support_copy: Some(SupportCopy {
            direction: direction_option(event.stack),
            normal: event.face,
        }),
        origin: PlacementOrigin::of(&*host, player, event),
    };
    let mut journal = runtime::UndoJob::new(level.dimension_id());
    place(host, player, level, &cells, &mut placement, &mut journal);
    record_undo(host, player, journal, &config);
    Some(InteractionResult::SuccessServer)
}

/// The stick behaviour, attached to the five stick items in `Hooks::register`. Being a
/// Part, the game asks it only for those ids, so the hook never checks the item.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stick;

#[mod_api::horizon_part]
impl ItemPart for Stick {
    /// `ItemStack.useOn`: the stick's right click on a block, which runs once the
    /// block itself let the click through. Answering consumes it. The client half
    /// writes nothing but consumes the click too: otherwise it goes on to use the
    /// stick in the air and to place the off-hand block, which act once more.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        use_on_block(host, event)
    }

    /// `ItemStack.use`: the stick's right click in the air (or on a block the
    /// block path let through to the item's own use). Only the angel action
    /// has an air path; the others answer nothing.
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        use_in_air(host, event)
    }
}

/// The `/constructionstick` command tree: the last use's per-cell readout.
pub fn declare_commands(commands: &mut Vec<Command>) {
    commands.push(Command::new("constructionstick last"));
}

/// Run `/constructionstick last`, or leave another command alone. The readout
/// is the parsed in-game proof of the placement-state and survival queries:
/// one line per attempted cell with vanilla's placement state, the final state
/// and whether it survived.
pub fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    if event.command.literals.first().map(String::as_str) != Some("constructionstick") {
        return Flow::Continue;
    }
    if event.command.literals.get(1).map(String::as_str) != Some("last") {
        return Flow::Continue;
    }
    let lines = last_lines();
    if lines.is_empty() {
        let _ = host.commands().feedback(Text::literal("last: none"));
    } else {
        for line in lines {
            let _ = host.commands().feedback(Text::literal(line));
        }
    }
    Flow::Cancel
}

/// Attach the stick behaviour to the five stick items the content declares.
pub fn register_sticks(registrar: &mut dyn Registrar) {
    for id in STICK_IDS {
        // `item_part(registrar.item_key(..), ..)` would be two `&mut` borrows of the
        // registrar at once (imfast migration trap 15): bind the key first.
        let key = registrar.item_key(id);
        registrar.item_part(key, Stick);
    }
    // The smithing table's input slots take the carried upgrade recipes'
    // ingredients from the vanilla smithing recipe table, so the port only adds
    // its refusal rule there (the pin never matches a mod-owned recipe type in a
    // built-in station).
    registrar.menu_part("minecraft:smithing", SmithingRules);
    // The option write side: the direction-cycle key and its payload channel
    // (upstream `KeybindHandler` + `PacketStickOption`).
    register_option_action(registrar);
    // The item energy capability for the five sticks: the battery component as
    // the storage, so a use drains it and another mod can charge it.
    register_battery(registrar);
}

/// Register the option write side: the key mappings the client polls and the
/// payload the client sends to the server (upstream `KeybindHandler` +
/// `PacketStickOption`). The server handler is the same declaration's
/// serverbound half, so one registration covers both sides.
fn register_option_action(registrar: &mut dyn Registrar) {
    for (mapping, _, key) in OPTION_KEYS {
        let mut registration = mod_api::KeyRegistration::new(mapping, key);
        registration.label = format!("key.constructionstick.{mapping}");
        registrar.register_key_mapping(registration);
    }
    let handler: std::sync::Arc<dyn mod_api::IPayloadHandler> = std::sync::Arc::new(OptionHandler);
    registrar
        .payload_handlers()
        .registrar("1")
        .play_to_server(mod_api::PayloadId(OPTION_PAYLOAD.to_owned()), handler);
}

/// Answer the item energy capability for the five sticks: the battery component
/// as a real [`EnergyHandler`] at whatever place the stack lives, so a charger
/// from another mod can fill it and the port's own use can drain it. Only a
/// stick carrying the battery upgrade answers (upstream gates
/// `canExtract`/`canReceive` on `BATTERY_ENABLED`).
fn register_battery(registrar: &mut dyn Registrar) {
    for id in STICK_IDS {
        registrar.item_capability(&ITEM_ENERGY, id, |host, place| {
            let stack = place.stack(host)?;
            battery_option(&stack).then(|| {
                Box::new(Battery {
                    place: place.clone(),
                }) as Box<dyn EnergyHandler>
            })
        });
    }
}

/// The port's rule on the smithing table's input slots: a stick that already
/// carries upgrades is refused, whichever slot the next ingredient would go
/// into ([`runtime::smithing_input_refused`]), and the battery+unbreakable pair
/// is refused even if a later rule allows stacking
/// ([`runtime::upgrades_incompatible`]). The carried recipes are vanilla
/// smithing transforms whose static result component replaces the whole
/// `upgrades` list, so letting a second template apply would silently lose the
/// installed upgrade; upstream stacks them, which the pin cannot express.
#[derive(Default)]
struct SmithingRules;

#[mod_api::horizon_part]
impl MenuPart for SmithingRules {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != "minecraft:smithing"
            || event.container != MenuContainer::Main
            || event.slot > runtime::SMITHING_ADDITION_SLOT
        {
            return;
        }
        let stack_upgrades = upgrades_option(event.stack);
        let stack_ids: Vec<&str> = stack_upgrades.iter().map(String::as_str).collect();
        let base_owned = if event.slot == runtime::SMITHING_BASE_SLOT {
            // The stack being placed IS the base slot's future content.
            stack_upgrades.clone()
        } else {
            event
                .context
                .slot(MenuContainer::Main, runtime::SMITHING_BASE_SLOT)
                .map(upgrades_option)
                .unwrap_or_default()
        };
        let base_ids: Vec<&str> = base_owned.iter().map(String::as_str).collect();
        // Upstream's special upgrades are mutually incompatible (the battery
        // and unbreakable templates name each other in `incompatibleWith`), so
        // the pair is refused explicitly even though the base-upgrades rule
        // below already refuses every second template.
        let pair_refused = event.slot != runtime::SMITHING_BASE_SLOT
            && runtime::upgrades_incompatible(&base_ids, &stack_ids);
        if pair_refused || runtime::smithing_input_refused(event.slot, &stack_ids, &base_ids) {
            event.may_place = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_config_file_text_is_upstreams_defaults() {
        // The text the game writes when the file is missing must parse back to
        // the same values the baked defaults give: otherwise a user's
        // behaviour would change the moment the file exists.
        assert_eq!(
            runtime::parse_config(DEFAULT_CONFIG),
            runtime::Config::default()
        );
    }

    #[test]
    fn the_hand_slot_follows_the_hand() {
        assert_eq!(hand_slot(Hand::Main, 4), 4);
        assert_eq!(hand_slot(Hand::Off, 4), OFF_HAND_SLOT);
    }

    #[test]
    fn a_durable_stack_wears_one_per_placed_block() {
        assert_eq!(worn(0, 59), Some(1));
        assert_eq!(worn(57, 59), Some(58));
    }

    #[test]
    fn the_last_use_breaks_a_durable_stack() {
        // Vanilla breaks an item when its damage reaches the maximum, so the use
        // that would make damage == max takes the stack with it.
        assert_eq!(worn(58, 59), None);
    }

    #[test]
    fn an_item_without_durability_never_wears() {
        assert_eq!(worn(0, 0), Some(0));
    }

    #[test]
    fn a_click_normal_names_the_face_the_game_checks() {
        assert_eq!(block_face([0, 1, 0]), Some(BlockFace::Up));
        assert_eq!(block_face([0, 0, 1]), Some(BlockFace::South));
        assert_eq!(block_face([3, 0, 0]), None);
    }

    #[test]
    fn a_cell_outside_the_world_border_is_not_written() {
        // [min_x, min_z, max_x, max_z] as level_world_border reports it.
        let border = Some([-8.0, -8.0, 8.0, 8.0]);
        assert!(in_border(border, [0, 64, 0]));
        assert!(in_border(border, [7, 64, -7]));
        assert!(!in_border(border, [9, 64, 0]), "east of the border");
        assert!(!in_border(border, [0, 64, -9]), "north of the border");
        assert!(
            in_border(None, [1_000_000, 64, 1_000_000]),
            "no border, no refusal"
        );
    }

    #[test]
    fn every_stick_the_content_declares_is_registered() {
        // The five ids the content ships are the five the Part answers for: a stick
        // left out here is an item the player can craft and that does nothing.
        for id in STICK_IDS {
            assert!(runtime::stick_for(id).is_some(), "{id} has no tier");
        }
        assert_eq!(STICK_IDS.len(), 5);
    }

    /// The five item declarations as packaged. The file the game loads is the file
    /// read here, so the tier table in [`runtime`] and the carried durability cannot
    /// drift apart.
    const ITEM_FILES: [(&str, &str); 5] = [
        (
            runtime::WOODEN_STICK,
            include_str!("../data/constructionstick/horizon/item/wooden_stick.json"),
        ),
        (
            runtime::COPPER_STICK,
            include_str!("../data/constructionstick/horizon/item/copper_stick.json"),
        ),
        (
            runtime::IRON_STICK,
            include_str!("../data/constructionstick/horizon/item/iron_stick.json"),
        ),
        (
            runtime::DIAMOND_STICK,
            include_str!("../data/constructionstick/horizon/item/diamond_stick.json"),
        ),
        (
            runtime::NETHERITE_STICK,
            include_str!("../data/constructionstick/horizon/item/netherite_stick.json"),
        ),
    ];

    /// The number a `"field": <n>` pair holds in one declaration. The declarations
    /// have the fixed shape `content_declarations::Item` reads, and the crate has no
    /// JSON dependency, so this scans for the field and the integer after it.
    fn number_field(json: &str, field: &str) -> Option<u32> {
        let after = &json[json.find(field)? + field.len()..];
        let start = after.find(|c: char| c.is_ascii_digit())?;
        let digits: String = after[start..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        digits.parse().ok()
    }

    #[test]
    fn every_option_component_is_declared() {
        // A component the game does not know cannot be written on a stack or
        // read from one: each option this port reads must be in the declaration.
        let mut types = Vec::new();
        declare_components(&mut types);
        for id in [
            MATCH_COMPONENT,
            LOCK_COMPONENT,
            DIRECTION_COMPONENT,
            REPLACE_COMPONENT,
            RANDOM_COMPONENT,
            UPGRADES_COMPONENT,
            BATTERY_COMPONENT,
        ] {
            assert!(
                types.iter().any(|declared| declared == id),
                "{id} is not declared"
            );
        }
    }

    #[test]
    fn every_stick_declares_its_tier_durability_and_does_not_stack() {
        for (id, json) in ITEM_FILES {
            let tier = runtime::stick_for(id).expect("every packaged stick has a tier");
            assert_eq!(
                number_field(json, "max_stack_size"),
                Some(1),
                "{id}: upstream's sticks are one per stack"
            );
            assert_eq!(
                number_field(json, "max_damage"),
                Some(tier.durability),
                "{id}: the carried durability is its tier's"
            );
        }
    }

    #[test]
    fn the_undo_history_saves_and_loads_through_its_codec() {
        // The attachment's saved form carries every job, its dimension, its
        // guard and its cells: a history that does not round-trip would undo
        // the wrong job (or none) after a restart.
        let mut history = runtime::UndoHistory::default();
        let mut job = runtime::UndoJob::new("minecraft:overworld");
        job.record(runtime::UndoCell {
            pos: [1, 64, -2],
            before: "minecraft:air".into(),
            after: "minecraft:stone".into(),
            cost: Some("minecraft:stone".into()),
        });
        job.record(runtime::UndoCell {
            pos: [1, 65, -2],
            before: "minecraft:snow[layers=1]".into(),
            after: "minecraft:stone".into(),
            cost: None,
        });
        assert!(history.record(job, 3));
        let mut destroyed = runtime::UndoJob::guarded("minecraft:the_nether");
        destroyed.record(runtime::UndoCell {
            pos: [0, 100, 0],
            before: "minecraft:stone".into(),
            after: "minecraft:air".into(),
            cost: None,
        });
        assert!(history.record(destroyed, 3));
        let saved = encode_history(&history).expect("the history encodes");
        assert_eq!(decode_history(&saved), Ok(history));
        assert_eq!(
            decode_history(&Compound::new()),
            Err(AttachmentError::Decode),
            "an empty compound is not a history"
        );
    }
}
