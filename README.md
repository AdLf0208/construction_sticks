# Construction Sticks for Horizon

A port of **Construction Sticks 1.5.0** ([Mrbysco/ConstructionSticks](https://github.com/Mrbysco/ConstructionSticks),
MIT) for **Minecraft Java 26.3 on Horizon**, built against the Horizon mod SDK
(`api = "0.2"`, nightly `7ec3f5b`).

One flat `.hmod` carries both halves: the five construction sticks as carried content
(`assets/`, `data/`) and the behaviour as native code (`src/`).

## What this slice implements

- Five sticks — wooden, copper, iron, diamond, netherite — with the tier limits
  **3 / 9 / 27 / 128 / 1024** blocks per use and the tier durabilities **59 / 131 / 250
  / 1561 / 2031** (one per stack, as upstream).
- A right click with a stick on a block fills the **plane of the clicked face** with
  copies of the clicked block: the fill starts at `clicked + face` and grows over both
  in-plane axes and their diagonals, accepting a cell only when the block behind it is
  still the clicked block.
- The fill is capped by the tier limit, the stick's **remaining durability** and, outside
  creative, the supply. Each placed block consumes one item of the clicked block's kind
  and one durability; a creative player places for free and never wears the stick. If the
  supply runs out mid-run, the last block is rolled back; a stick that reaches its
  maximum damage breaks on that use.
- The stick stack's own option components are read per use: `constructionstick:match`
  (`exact` / `similar` / `any`, default `similar`) chooses which supports count and whether
  the supply pool extends to similar items, `constructionstick:lock` (`nolock` /
  `horizontal` / `vertical` / `northsouth` / `eastwest`, default `nolock`) restricts which
  in-plane axis the fill grows along (a lock that disallows the clicked face places
  nothing), and `constructionstick:replace` (boolean, default `true`) decides whether a
  non-air replaceable cell may be filled (off: only air). `constructionstick:random`
  (boolean, default `false`) replaces the clicked item plus its similar set with **every
  block item in the hotbar and off hand**, drawn at random per cell from the level's own
  random stream (upstream `SupplierRandom`). `constructionstick:upgrades` (a list of upgrade
  ids, first entry selected) chooses the action: with `constructionstick:destruction` first
  the stick **removes** matching blocks of the clicked plane instead of placing into it
  (upstream `ActionDestruction`) — capped by the tier's destruction limit 1 / 3 / 9 / 25 / 81
  and the remaining durability, needing no supply, voiding the blocks (no drops) and wearing
  one durability per removed block, behind the same sight-line and lock rules;
  `constructionstick:angel` first places one block on the **far side** of the row the player
  looks at (upstream `ActionAngel`), stepping opposite the clicked face up to the tier's
  range 1 / 2 / 4 / 8 / 16, and right-clicked **into the air** it places one block at
  `round(playerCentre + look*2)` (upstream `getSnapshotsFromAir`), with the same
  vanilla placement state built from the air hit (a stair faces where the player
  looks, not the source's default), blocked once a survival player has fallen
  more than ten blocks (upstream's `fallDistance > 10`) unless the
  `AngelFalling` config is on or the player is creative; `constructionstick:replacement` first **swaps** matching blocks
  of the clicked plane for the off-hand block (upstream `ActionReplace`), paying the
  off-hand item, dropping the old block and wearing one per swap.
  `constructionstick:direction` (`target` / `player`, default `target`) decides whether
  each placed cell copies the supporting block's orientation properties (`facing`,
  `rotation`, `axis`, `half`, `shape`, and a non-double slab `type`; upstream
  `PlaceSnapshot`) or keeps vanilla's `getStateForPlacement` answer for that cell
  (`player` mode). The base state of every placement is that vanilla answer, computed
  through the pin's `state_for_placement` query with the click translated into each
  cell (upstream `StickItemUseContext`), and a cell whose state cannot survive there
  (`canSurvive`) or is obstructed is skipped.
- The upgrade templates **apply in a smithing table**: the 25 carried
  `constructionstick:smithing_upgrade` recipes are re-expressed as vanilla
  `minecraft:smithing_transform` recipes (the pin never matches a mod-owned recipe type
  in a built-in station) whose result carries the port's
  `constructionstick:upgrades` list. A stick that already carries an upgrade is refused
  in the smithing inputs by a menu rule, because a transform's static result component
  replaces the whole list (upstream stacks upgrades; the pin cannot merge).
- The **battery upgrade** works through the item energy capability: a stick carrying
  `constructionstick:battery` in its upgrades list stores energy in its
  `constructionstick:battery` component (5,000 / 10,000 / 25,000 / 100,000 / 200,000 by
  tier, exposed as `horizon:item_energy` so another mod's charger can fill it), spends
  **10 energy per placed block instead of durability**, and its uses are capped by
  `energy / 10` (upstream `ItemStick.hurtItem` + `ItemStickBasic.remainingDurability`).
- The **unbreakable upgrade** never wears: a stick carrying
  `constructionstick:unbreakable` skips the damage write entirely and its uses are not
  capped by durability (upstream `ItemStickBasic.isDamageable` false +
  `remainingDurability` = `Integer.MAX_VALUE`), so the tier limit is the only cap. The
  battery and unbreakable upgrades are **mutually incompatible** (upstream
  `incompatibleWith`), and the smithing table refuses the pair.
- The **config file** (`constructionstick-common.toml`, registered with the game and
  written with upstream's defaults when missing) is read on every use: the five tiers'
  limit/durability/destruction/angel/battery storage and `batteryUsage`, the
  `SimilarBlocks` groups (support matching and the supply pool), `MaxRange` (the x/z
  placement distance, 0 = unlimited), `AngelFalling`, and the `BEList`/`BEWhitelist`.
  An absent key keeps its default, so a partial file is valid. A supply source whose
  block has a block entity is filtered by the `BEList` (a blacklist by default: the
  listed block id or namespace is denied, `isTEAllowed`).
- **Container-sourced supply**: the contents of a container item in the inventory
  (a bundle's contents, a mod item's declared container slots, a shulker box's
  `minecraft:container` contents) count as supply and are spent from the container
  itself, through the item's own `horizon:item_items` capability at its `ItemPlace`
  or, for a vanilla shulker box, by editing its container component in place
  (upstream `ContainerManager`'s bundle/capability handlers and `HandlerShulkerbox`).
  A stack of more than one container is not read.
- One **place sound per job** that executed at least one block (upstream
  `StickJob`): the first executed block's sound-type place sound, played once at
  the player's block position on the blocks channel with the sound type's own
  volume and pitch.
- The option **write side** through keys: one key per option (`change_direction`
  O, `change_restriction` K, `change_match` M, `change_replace` R,
  `toggle_random` V, `change_upgrade` U; upstream leaves its keybinds unbound and
  edits the options on a screen) cycles the held stick's matching component —
  `direction` `target`/`player`, `lock` through its five values, `match` through
  its three, the `replace`/`random` booleans toggled, and the `upgrades` list
  rotated so the next installed upgrade becomes the active action. The client
  sends the option key over the port's own payload channel and the server
  writes the component on the held stack in a transaction (upstream
  `KeybindHandler` + `PacketStickOption`). The `undo` key (Z) reverts the
  player's newest job instead: every job records the cells it changed (state
  before, state written, item cost) in a saved player attachment, and the
  undo restores them in reverse order and returns the items (upstream
  `UndoHistory` + its snapshots, capped by `misc.UndoHistory`). A destroyed
  cell the world no longer allows to be restored (occupied by another block,
  protected, or with a living entity colliding with the block) is skipped
  and stays in the history for a later undo (`DestroySnapshot.canRestore`).

## Not ported yet

The options screen and the client preview. The `placed_block` trigger stays
blocked at this pin (no place event). The gaps are listed in
[`notes.md`](notes.md#next-slice).

## Layout

```
horizon-mod.toml   the manifest: identity, api 0.2, side, capabilities, [native] pins
Cargo.toml         one crate; the only dependency is horizon-mod-api from .horizon/sdk/
src/lib.rs         the one impl mod_api::Hooks (attaches the stick Part)
src/support.rs     the glue: the clicked state, the supply, the placement, the wear
src/runtime.rs     the pure planner, its limits and their tests
assets/, data/     the carried content: models, textures, lang, recipes, tags
```

## Build

The slice pipeline is hosted (Tier G primary) on the author repo's
`test/github-actions-constructionstick` branch through
`ports/tools/gh-slice.sh` (`prepare` → `dispatch` → `watch-bg`/`await` → `mirror`):
the workflow runs `cargo fmt --check`, clippy, the tests, the package build
(twice, byte-identical), `cargo horizon-mod check`/`fits` and the full in-game
`tools/e2e.sh` with an inverted SELFTEST leg. `gh-slice.sh mirror` deploys the
built `.hmod` back to this folder. Local cargo/build/test/e2e runs are not part of
the pipeline (owner ruling 2026-12-17).

The in-game check is `tools/e2e.sh`, which needs a **launcher-built** game
(`GAME=<horizon-client> horizon-launcher native-build`).

## Licence

MIT. The original copyright notice travels in `LICENSE` and `LICENSE-NOTICE.md`, both
inside the package. Local-only until the maintainer approves publishing.
