# Construction Sticks — port notes (P3 logic tier, fifth port)

Ported from **Construction Sticks 1.5.0** (`Mrbysco/ConstructionSticks`, MIT) for
Minecraft Java 1.21.1 NeoForge. Local-only port.

Status: `ported-partial` — **slices 1–2** implemented: five sticks, plane fill of
the clicked face, support matching, tier limit and item consumption; and the
sticks' tier durability and stack size (the wear trips, breaks on the last use,
creative pays nothing), with all ten carried recipes proven in a crafting table.
Angel/destruction/replacement modes, upgrades, the options screen/undo and the
battery are later slices.

> **0.2.5 (2026-11-21): slice 2 — durable sticks.** The latest section,
> [`## Slice 2`](#slice-2--durable-sticks-and-the-ten-carried-recipes-proven-025-2026-11-21),
> is the current record; everything below it is history.

> **0.2.0 (2026-11-18):** the package moved from the retired `.hnmod` container to
> the flat SDK `.hmod` (`api = "0.2"`, one `impl mod_api::Hooks`, content at the
> root). Everything below the migration section is the 0.1.0 record; the file map,
> the helper-to-hook table, the current gaps and the verification are under
> [`## Migration to the SDK format`](#migration-to-the-sdk-format-020-2026-11-18).


## Behaviour implemented (slice 1)

- A right click with a stick on a block claims the click and fills the **plane
  of the clicked face** with copies of the clicked block: start at
  `clicked + face.normal`, breadth-first over both in-plane axes and their
  diagonals, accepting a cell only when the block behind it (`cell - normal`)
  is still the clicked block.
- Bounded by the tier limit (`3/9/27/128/1024`) and the player's supply; each
  placed cell consumes one item of the clicked block's kind and wears the held
  stick by one; if the supply runs out mid-run the last block is rolled back.
- Creative places without consuming (as upstream).

## Hooks

*(The 0.1.0 hooks, for the record. The current SDK method and the host calls that
replaced each old `Game::` helper are in
[`## Migration to the SDK format`](#migration-to-the-sdk-format-020-2026-11-18).)*

| Hook | Helper | What it does |
|---|---|---|
| `use_item_on` (v1, HEAD) | `use_on.rs` | On a stick: read the clicked block and the plane, claim the use, place and consume. |

## Gaps (slice 1)

*(Historical: rows 1–2 were closed by the `83ad384f` re-pin below, then re-opened in
part by the SDK migration — see the 0.2.0 gap list.)*

- Placement uses `default_state` of the clicked block (item id = block id); a
  directional block loses its facing, and blocks whose item id differs from the
  block id are not supported. Upstream computes `getStateForPlacement` with a
  fake hit context.
- Only `minecraft:air` counts as placeable (upstream also replaces replaceable
  blocks when the `replace` option is on); no living-entity or block-entity
  blacklist check yet.
- No options screen/undo/keys, no angel/destruction/replacement modes, no
  upgrade components or battery (pin gaps: no energy hook, no component write
  during use; `smithing_upgrade` recipes are inert until native code reads them).
- No `native_play_sound` call yet (one place sound per job upstream), no place
  event, and the stick's durability is not carried by the content items (they
  are plain sticks until `max_damage`/stack-size data is added).

## In-game check

`tools/e2e.sh`: builds a 5×3 stone wall, right-clicks its south face with a
wooden stick (limit 3), and asserts exactly 3 stone appear in the plane and
exactly 3 stone items are consumed. Without the port a stick has no use, so the
check cannot pass vacuously.

**Rewritten for the SDK package (0.2.0):** it now takes `GAME=<launcher-built
horizon-client>` (no `--dev-mod`, no embedded-content leg), an optional
`CONTROL_GAME=` for the vacuity control, and keeps the fail-capable `SELFTEST=1`
and `COUNTERFACTUAL=1` legs. Phase 2 asserts the placed stairs carry the clicked
`facing=north`, and phase 3 asserts a **replaceable** cell (a snow layer) is
filled. Phase 3 of 0.1.0 (a cow blocking a cell) is gone: the SDK exposes no
living-entity query, so the port cannot check obstruction — recorded as a gap.
**Not run in this migration:** `horizon-launcher` is not installed here, so no
launcher-built game exists; the two 0.1.0 transcripts in
`ports/_shared/evidence/constructionstick/` are historical evidence of the same
planner, not of the 0.2.0 package.

## Re-pin `83ad384f` (2026-11-06): the vanilla placement path

**Class + tier** (from `ports/ledger.csv`, per `horizon/docs/modpacks.md`):
class **content** (the five sticks and their models/lang are carried), tier
**logic** (the mod's behaviour is the right-click plane fill). Approach: **agent
port** of the behaviour in Rust + **carry-over** content; no machines/deep
features on this slice.

The slice-1 gaps "placement uses `default_state`" and "only `minecraft:air` is
placeable" are closed. `mixins/constructionstick/support.rs` no longer writes
`registry.default_state` with `native_set_block`; every planned cell is placed
through `Game::with_level` + `Behaviours::placement_state` (dry run, used by
`can_place`) and `Behaviours::place_block` with a real `PlaceContext`
(`clicked_pos` = the planned cell, the clicked face, its centre as the hit, the
player's yaw/pitch/sneak, the clicked block's own item). That gives the block's
vanilla `getStateForPlacement` (a stair keeps a facing), survival and
living-entity obstruction, `setPlacedBy` and the place sound. `runtime.rs` gained
`accepts(cell, resolved)`: a placement that vanilla resolves beside the cell
(an occupied cell) is refused instead of placed out of the plane, and a
`Some(None)` refusal is refused too (`a_placement_must_land_in_the_planned_cell`).

Still a gap (unchanged): the mod's own option set (`replace`, `match`, `lock`,
`direction`), `mayInteract`/spawn protection, the upgrade components/battery,
the options screen/undo, container-sourced supply and the vanilla
`placed_block` trigger. Row 1 of `REPIN-AUDIT.md` is done; rows 3-11 and 13-14
remain later slices.

### Review fixes (2026-11-18) — registry review #1217

| Finding | Fix | Test / proof |
|---|---|---|
| `src/support.rs:207` — `player_place_block` checks loaded and absolute world bounds but not the configured border or the game's use permission, so a fill begun on an allowed block could write across a protected boundary | every planned cell now passes `may_write`: the level's `world_border` and the game's own `mayUseItemAt` for the held stick (build permission, adventure's `can_place_on`), and a refused cell is skipped exactly as a refused placement was | `support::tests::a_cell_outside_the_world_border_is_not_written` and `a_click_normal_names_the_face_the_game_checks`; the e2e runs a fill across a set border |

**API gap (recorded, not faked):** spawn protection is not exposed to mods at this pin —
`surface.json` has no `spawn_protection` symbol and the engine's check lives only in its own
break/placement paths (`horizon-client/src/game/modding/native_player_break.rs`), so the port
cannot ask it. The closest supported API (`mayUseItemAt`) and the border are enforced;
spawn protection remains an upstream gap for the whole direct-placement surface.

**Found while proving the leg:** the package carried 24 `constructionstick:smithing_upgrade`
recipes whose custom serializer 26.3 does not register — the game **crashed** at load. The
upgrade modes are not ported, so the family was removed (a port defect, recorded here, not a
balance change). The e2e's border phase sits before its quit/cleanup and uses a 5-wide wall so
the border cuts the plane; the control leg is opt-in (`CONTROL=1`). **Ladder:** 15 tests, clippy
`-D warnings` 0, `fmt --check` clean, two builds byte-identical, `check` and `fits` exit 0;
`launcher-game.sh run constructionstick` → `PASS` + `EXIT:0` (border: 3 placed, 0 outside),
`GAME=$CONTROL_GAME` → `EXIT:1` (`../_shared/evidence/constructionstick-e2e/`).

Package 0.2.1: **92,424 B**, SHA-256 `c26a23f8d2883533e7e7ad17cf115df05960d484b91a8ee1d209997bd593e175`;
a second build is byte-identical (`cmp`), `check` and `fits` exit 0.

## Verification (pin `83ad384f48d0742746d518737511882680aab5b7`, mixins `e8cd0aa`)

| Check | Evidence | Result |
|---|---|---|
| embedded test | `target/horizon-test.log` (23:54), `cargo_exit: 0` | `test result: ok. 8 passed; 0 failed` (incl. `a_placement_must_land_in_the_planned_cell`), 0 warnings |
| check | `target/horizon-check.log` (23:48), `cargo_exit: 0` | `Finished dev profile`, 0 warnings |
| fast build | `target/horizon-build.log` (00:15), `cargo_exit: 0` + `ctl_exit: 0` | `Finished fast profile` (24m35s + 16.6s ctl), 0 warnings |

`tools/e2e.sh` now has three phases (survival throughout). Re-run through the
shared build-slot lease at 00:16, `/home/adlf/.cache/opencode/g3/queue.log`:

```text
plane stone after: 3            # phase 1: 3 stone placed, 3 consumed
plane stairs after: 3           # phase 2: stairs at 0/1/-1 101 1 carry
minecraft:stone_brick_stairs[facing=north,half=bottom,shape=straight,waterlogged=false]
cow cell after: minecraft:air   # phase 3: the cow's cell is refused
plane stone after: 3            # the rest of the plane still fills
PASS: the wooden stick filled 3 blocks in the clicked face's plane and consumed 3 stone; stairs kept vanilla facing=north; a cow in a plane cell blocked only that cell
```

exit **0**. The stairs' default state is `facing=east`, so `facing=north` can
only come from the placement path, not from a default-state write.

Counterfactual (the port's item withheld, every step and assertion unchanged,
same log): `stone after: 64`, `plane stone after: 0`,
`PASS (counterfactual, plain minecraft:stick): 0 blocks placed, 0 stone consumed`,
exit **0**.

Delivered bundle: `target/constructionstick-0.1.0.hnmod`, **7,044 bytes**,
SHA-256 `aee0b5843fe9e45688304d2e6a835278afce7ba8ee811af5adacb84f6c030183`.

Harness note: `ctl tp` moved the client only and the server corrected the
player ("moved wrongly") before the click, so the e2e now uses the server-side
`tp @s` command and asserts the resulting position.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Upstream source

Analysed 2026-11-02. Repository `https://github.com/Mrbysco/ConstructionSticks`
(MIT), version **1.5.0**, Minecraft 1.21.1 NeoForge 21.1.233, commit
**`a31daed568a41c1e18943697a8a90f005fecf202`** (`main`, the 1.21.1 line; the
repo has no release tags). Areas read: `registry/ModItems.java`,
`items/stick/*`, `items/template/*`, `stick/StickJob.java`,
`stick/StickItemUseContext.java`, `stick/action/*`, `stick/supplier/*`,
`basics/pool/*`, `basics/StickUtil.java`, `basics/ReplacementRegistry.java`,
`basics/option/*`, `stick/undo/*`, `config/ConstructionConfig.java`,
`recipe/SmithingApplyUpgradeRecipe.java`, `data/server/RecipeGenerator.java`,
the generated recipes/tags/lang, and the client keybind/preview code.

The source fixes these facts for the rewrite (site citations in the findings):

- **Items and limits.** Five sticks, `max_stack_size` 1, durability = the
  vanilla tier's uses (59/131/250/1561/2031) and placement limits
  **3/9/27/128/1024**; angel range 1/2/4/8/16; destruction limit 1/3/9/25/81;
  battery 5k/10k/25k/100k/200k with 10 per block. The limit is
  `min(remaining durability, action limit)`; one durability per block; no
  cooldown (`ConstructionConfig.java:119-123`, `StickJob.java:70-77,88-111`).
- **Placement is a plane, not a line.** The default action anchors at
  `clicked + clickedFace`, then breadth-first fills the plane of the clicked
  face across the two unlocked axes (both directions plus diagonals) until the
  tier limit, accepting a cell only when the block behind it matches the clicked
  block under the `match` option (`ActionConstruction.java:40-121`). The `lock`
  option (`nolock` default) restricts which axes are grown
  (`StickOptions.java:118,135-138`).
- **Validation** (`PlaceSnapshot.java:34-126`, `StickUtil.java:221-287`): target
  must be air or replaceable (option `replace`, default on), within `MaxRange`
  100 measured in x/z only, `mayInteract`; placement state must survive, be
  allowed by the block-entity blacklist (`chiselsandbits`, `mekanism`,
  `waystones` by default), and not collide with a living entity. In the default
  `direction = target` mode, orientation properties (`facing`, `axis`, `half`,
  `rotation_16`, `stairs_shape`, non-double `slab_type`) are copied from the
  supporting block; `direction = player` keeps vanilla's orientation.
- **Supply and payment** (`SupplierInventory.java:45-149`): offhand `BlockItem`
  overrides the clicked block; otherwise the clicked block's item plus the
  similar-block set (default `match = similar`; dirt-family group from config).
  Counts are reserved while snapshots are built, then one item is taken per
  placed block from main inventory first (containers supported) and the offhand
  last; if the take fails the block is removed again. Creative pays nothing.
- **Other actions:** Angel places on the far side of the clicked row (stepping
  opposite the face up to its range) and, from air, at
  `round(playerCentre + look*2)` (blocked while falling > 10 unless
  `AngelFalling`); Destruction removes matching blocks on the clicked plane with
  a permeability line-of-sight check and voids them; Replacement swaps matching
  blocks for the offhand block's default state and drops the old block.
- **Undo** keeps the last 3 operations per player; holding the (default-unbound)
  undo key and right-clicking within 3 blocks of the last operation restores it
  and returns the items.
- **Upgrades** are applied in a smithing table by a custom recipe type that
  refuses a duplicate component, an incompatible pair (battery ↔ unbreakable)
  or a stick with `upgradeable = false`.

How the rewrite differs (details and the full pin mapping in
[`../_shared/upstream/constructionstick/FINDINGS.md`](../_shared/upstream/constructionstick/FINDINGS.md)):

- **Plane fill is kept**, but the first slice ships `match = exact`,
  `direction = player`, `lock = nolock`, `replace = on` and no upgrades; the
  option components, `direction = target` property copying and the undo history
  are later slices.
- **Block placement** uses the in-crate path `Game::with_level` +
  `Behaviours::place_block` at the pin (`game.rs:3888`,
  `horizon-world/src/level/place.rs:1746`), so vanilla state selection,
  survival, `setPlacedBy` and the place sound are preserved; durability uses
  `Game::damage_held` (`game.rs:12477`), which already applies Unbreaking.
- **API gaps recorded**: no energy (battery upgrade can't interoperate), no
  component write during use hooks (options need a one-tick write-back or a
  command), no user-bindable keys/options screen, **smithing recipes ignore
  result components at the pin** (upgrades must move to crafting-table recipes
  or wait), no container-sourced items, no item-entity drop for the replacement
  action, and no `mayInteract`/spawn-protection query. All listed in the
  findings' gap table.

## Verification results (in-game)

Proof of slice 1 at the pin `c9d474dd9116e84c243f8992d75c11314df56f06`
(2026-11-02).

### Build

```
$ HORIZON_MIXINS=<campaign>/horizon-mixins \
    python3 tools/horizon.py build --horizon <campaign>/horizon
{ "cargo_exit": 0, "stage_changed": false,
  "binary": ".../target/horizon-cargo/fast/horizon-client" }        exit 0

$ cd target/mixins/modded
$ cargo build --profile fast --locked --offline -p horizon-client \
    --bin horizon-ctl --no-default-features --target-dir .../target/horizon-cargo
    Finished `fast` profile in 2.29s                              exit 0
```

- `horizon-ctl`: `target/horizon-cargo/fast/horizon-ctl`
- `horizon-client`: `target/horizon-cargo/fast/horizon-client`

### Content loading

The native bundle contains only the hooks; the stick items come from the port's
`content/` mod, loaded the same way as simplemagnets:

```
horizon-ctl launch --game .../horizon-client --world ConstructionStickE2E \
  --seed 20261102 --headless --wait --game-dir $SCRATCH/game \
  --resources /home/adlf/Desktop/horizon/.local/horizon-client/26.3 \
  --dev-mod <campaign>/ports/constructionstick/content
```

Without `--dev-mod` the `give constructionstick:wooden_stick` fails. The run is
**survival**, not `--creative`: the port's `support.rs` deliberately places
without payment in creative, so the 3-stone consumption assertion needs
`game.creative == false`.

### Real run — exit 0

`timeout 500 tools/e2e.sh` → exit 0. The rig is a 13×13 stone platform at
`y=99` in open air (the earlier ground-level rig sat in badlands terrain and
falling red sand entered the cleared box), a 5×3 stone wall at `z=0`,
`y=100..102`; the player stands at `(0,100,2)` and aims at the wall's south
face.

```
held: constructionstick:wooden_stick
stone before: 64
plane stone before: 0
== right click the wall with constructionstick:wooden_stick (limit 3) ==
stone after: 61
plane stone after: 3
{"counts":{"minecraft:stone":3},"blocks":[
  [-1,101,1,"minecraft:stone"],[0,101,1,"minecraft:stone"],[1,101,1,"minecraft:stone"]]}
PASS: the wooden stick filled exactly 3 blocks in the clicked face's plane and consumed 3 stone
```

Exactly 3 blocks in the clicked plane (`z=1`, `y=101`) and exactly 3 stone
consumed, as asserted (the script fails on any other delta).

### Counterfactual — exit 0, and it proves the check can fail

`COUNTERFACTUAL=1 tools/e2e.sh` runs the identical scenario with a plain
`minecraft:stick` (the port's item withheld, every other step and assertion
unchanged):

```
held: minecraft:stick
stone before: 64
plane stone before: 0
== right click the wall with minecraft:stick (limit 3) ==
stone after: 64
plane stone after: 0
PASS (counterfactual, plain minecraft:stick): 0 blocks placed, 0 stone consumed
```

Same click, same wall, zero blocks and zero items: the placement and the payment
both come from this hook.

### Script fixes made while verifying

- `look-at-block` was sent through `ctl command` (a chat command) instead of
  being called as a `horizon-ctl` subcommand, so the click was never aimed;
- `plane_stone` filtered `.[2]` (z) where it meant y, and counted the whole
  box, so it could never see the plane;
- `--creative` made `support.rs` place for free, contradicting the 3-stone
  assertion;
- `ctl give ... || fail=1` was never checked; content/item/held-item are now
  hard assertions.

## Re-pin `1d63e0a5` and the one-file bundle (2026-11-10)

**Class + tier** unchanged (class **content**, tier **logic**). The port stays an
agent port of the behaviour plus carried content, and it is now a **single
`.hnmod` deliverable**: the built content mod travels inside the bundle at
`mixins/constructionstick/data/constructionstick-content.hmod` and one
`embedded-content` injection at `horizon_client::game::mods::content_root` writes
it to `.horizon-cache/` and appends it to the dev list (the AE2 pattern,
`docs/native-mods.md` "Data files"; proved on `charginggadgets`, PR #526). The
registry keeps one file per project, so a split port could not be listed.

- Pin: Horizon `1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9` (`game.rs` SHA-256
  `64813cf4db0b9c3983d42908609bb633b9fbbc705f0c890396f940a6c7cef80f`), mixins
  `5a64af938ec86b00d53d16a408aabc0038fb3e57`. `compatibility.json` and
  `horizon-mixin.toml` agree; `tools/horizon.py` defaults to the pin checkouts
  and runs the embedded tests with `--lib game::constructionstick::tests`.
- Artifacts: `content/constructionstick.hmod` **86,208 B**, SHA-256
  `3f1cd6f34fceed3a7370358f4d68d405dadda861547af2fd013605e495596d3f`, 157
  entries, `no code: content only`; `constructionstick.hnmod` **62,907 B**,
  SHA-256 `a9dd66b2381cadb2219232aff98c8407c7fbe6ac85c2cb5c542b9dd0efd69f94`,
  7 entries (manifest + 5 sources + the embedded content mod);
  `cargo horizon-mod check … --kind native-mod` exits 0.
- Ladder: `cargo fmt -- --check` clean, `cargo clippy --all-targets -- -D
  warnings` clean, `cargo test --locked --offline` 8 passed, `horizon.py
  stage/check/test/build` `cargo_exit: 0` with **0 warnings**, 8 embedded tests
  under `game::constructionstick::tests`, fast build.
- In-game, `EMBEDDED=1` (the default) launches **with no `--dev-mod`**:
  control leg first, with `.horizon-cache` made unusable — no construction stick
  can be given — then the three phases (3 blocks/3 stone, stairs keep
  `facing=north`, a cow blocks only its cell). `PASS` + `EXIT:0`
  (`ports/_shared/evidence/constructionstick/e2e-embedded.log`).
  `SELFTEST=1` asserts 4 blocks and fails: `FAIL: the click placed 3 blocks,
  expected 4`, `EXIT:1` (`e2e-selftest.log`).
- Harness note: the game's working directory is the `--game-dir` game folder, so
  the embedded content lands in `<game>/.horizon-cache/`; the control makes
  **that** path unusable, not the shell's cwd.

## Review repairs (PR #626)

1. Staging is the orchestrator's (horizon-mods#686).
2. *"Fix the original-project credit link … use
   `https://github.com/Mrbysco/ConstructionSticks`"* — done, with Mrbysco
   credited.
3. *"The glue now calls the vanilla placement path, so the registry description
   saying it uses only `default_state` and lacks entity-obstruction checks is
   stale and should be updated"* — the description now says placement goes
   through the game's vanilla path (a directional block keeps its facing) and
   lists entity-obstruction/replaceable-block handling as the actual gap.
4. The notices travel inside the artifact (`mixins/constructionstick/LICENSE`
   and `NOTICE.md`, and at the embedded content root).

### Verification after the repairs

- Artifact: `constructionstick.hnmod`, 65,668 B, SHA-256 `979a113d17626f726018442fbac68e28e6db38362e7169483fee34c91dc03a94` (rebuilt twice, identical bytes; `tools/package.py`; the embedded content equals `content/constructionstick.hmod`).
- `python3 ports/tools/upstream_ready.py constructionstick` and `check-skills.py --notes ports/constructionstick`: exit 0.

## Migration to the SDK format (0.2.0, 2026-11-18)

*Migrated from the retired `.hnmod` container to the flat SDK package, following
`ports/imfast/notes.md` → `## Migration to the SDK format` (the verified 12-step recipe
and 15 traps), with `ports/buildinggadgets2/notes.md` as the closest shape (an item Part
that places blocks and pays for them) and `ports/naturesaura/notes.md` for the Parts and
manifest traps. Only the **glue, the manifest and the packaging** were rewritten:
`src/runtime.rs` and its 8 tests carried over byte-for-byte, and every carried content
file is unchanged.*

**Why.** Horizon's mod-API merge (#16941, launcher ≥ 0.2.70, PR #17992) retired `.hnmod`
on 2026-11-18: the registry closed every `.hnmod` submission with one reason ("republish
this as a native `.hmod` with the SDK from the next Nightly"), and an `.hnmod` no longer
loads. The new unit is **one flat `.hmod`** carrying content and code together — which is
what this port already faked with the AE2 embedded-content pattern
(`mixins/constructionstick/data/constructionstick-content.hmod` + a `content_root`
injection). That embedding is gone: `assets/` and `data/` sit at the package root and the
launcher loads both halves from the one file.

**Pins.** SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (2026-11-18),
mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (moved from `5a64af93…`),
`package_format` 6, `content_api` "0.2", declared toolchain rust 1.99.1. The SDK was
copied in from `ports/framedblocks/.horizon/sdk` (same pin, 21 MB) so every build here ran
offline; `.horizon/` is git-ignored and never packed.

**Tool.** `cargo horizon-mod` runs **directly in the port** with `CARGO_INCREMENTAL=0`
and no `--target-dir`. `ports/tools/build-slot.sh run --job constructionstick-sdk --port
ports/constructionstick --step <test|lint|fmt|build|check>` is still used as the **slot
guard** (with `BUILD_LOCAL=1`, since there is no staging left to forward), but the ladder
inside it is the SDK one; the old `tools/horizon.py stage|check|test|build` is retired with
the format.

### Done in this order

1. The retired layout was **moved** to
   `ports/_shared/evidence/constructionstick/retired-hnmod-0.1.0/` **before the first
   build** (the tool refuses a root holding retired package paths). Moved: `mixins/`
   (`horizon-mixin.toml`, `runtime.rs`, `support.rs`, `use_on.rs`, `embedded_content.rs`,
   `data/`), `constructionstick.hnmod` (65,668 B, `979a113d…`), `compatibility.json`,
   `rust-toolchain.toml`, `content/` (its `assets/`, `data/`, `patches/`, `README.md`,
   `horizon-mod.toml` and the built `constructionstick.hmod` 87,549 B `1df75d26…`),
   `tools/{horizon,package,test_stage,test_template,add-notices}.py`, `tools/package.sh`,
   `tools/audit/`, `.github/`, `Cargo.lock` (deleted — never packed), and the port's
   `AGENTS.md` (it described the retired `.hnmod` workflow, which this layout
   contradicts; the campaign root's `AGENTS.md` governs, as in `buildinggadgets2`).
2. `mixins/constructionstick/runtime.rs` → `src/runtime.rs` with `cp`, proved with `cmp`
   and `sha256sum`: **`3acc74b1…e5230`**, byte-identical, also inside the package
   (`unzip -p constructionstick.hmod src/runtime.rs | sha256sum` → the same).
3. `cargo test --offline` on the new crate **before any glue existed**: **8 passed, 0
   failed** (`evidence/constructionstick/sdk-test-runtime-first.log`).
4. The glue's two pure helpers were written **test-first** and watched fail
   (`error[E0425]: cannot find function 'worn' in this scope`, recorded as an excerpt in
   `evidence/constructionstick/sdk-test-red-excerpt.log`), then implemented:
   **13 passed, 0 failed**.
5. Manifest, README and licence notice written, then packaged, checked, fitted, and built
   twice (the second from a deleted `target/`): identical bytes.

### File map (0.1.0 `.hnmod` → 0.2.0 SDK package)

| Old | New |
|---|---|
| `horizon-mixin.toml` (`[mod]`, `[compatibility]`, 2 `[[module]]`, 2 `[[injection]]`) | `horizon-mod.toml` only: `id`, `name`, `version = "0.2.0"`, `description`, `authors`, `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`, `[native]` `game`/`horizon`/`mixins` |
| `Cargo.toml` (`[lib] path = "mixins/constructionstick/runtime.rs"`, `[workspace] members = ["tools/audit"]`) | `Cargo.toml` (`[lib] path = "src/lib.rs"`, one dependency: `horizon-mod-api` from `.horizon/sdk/`) |
| `mixins/constructionstick/runtime.rs` (module *and* crate lib) | `src/runtime.rs` — **byte-identical**, declared `pub mod runtime;` at the crate root |
| `mixins/constructionstick/support.rs` (`--module constructionstick_state`) | `src/support.rs` — the glue: the `LevelWorld`, the supply count/take, the placement loop, the wear, the Part and the registration |
| `mixins/constructionstick/use_on.rs` (one helper) | `impl ItemPart for Stick` → `fn use_on` in `src/support.rs` |
| `mixins/constructionstick/embedded_content.rs` + `data/constructionstick-content.hmod` (the AE2 write-out) | **gone**: code and content are one package |
| `content/assets/` (51 files), `content/data/` (105 files) | `assets/`, `data/` at the package root — every file unchanged (size + `sha256sum` diffed against the retired copy, `diff -r` empty) |
| `content/patches/extra/**` (the carry overlay) | **not copied**: every overlay file is already byte-identical in `content/data/` (verified with `diff -r`), so it is carry tooling, not package content |
| `compatibility.json`, `rust-toolchain.toml` | **gone**: `[native]` is the pin, and the launcher + pinned SDK decide the toolchain |
| `tools/horizon.py`, `tools/package.py`, `tools/package.sh`, `tools/test_stage.py`, `tools/test_template.py`, `tools/add-notices.py`, `tools/audit/`, `.github/` | **gone** (in evidence); `cargo horizon-mod build` packs, `cargo test`/`clippy` compile |
| `constructionstick.hnmod` (65,668 B) | `constructionstick.hmod` (**102,127 B**, 165 entries) |
| `README.md` (the template's own README) | rewritten for this port (it travels **inside** the artifact) |
| `LICENSE-NOTICE.md` (described the `.hnmod` packaging) | rewritten: the notices ride at the package root |

**Kept:** `tools/e2e.sh` (rewritten for a launcher-built game), `notes.md`,
`REPIN-AUDIT.md`, `VALIDATION.md`, `LICENSE`, `LICENSE-NOTICE.md`.

### Helper → hook table

| 0.1.0 (`[[injection]]` / helper) | 0.2.0 SDK | Mapping notes |
|---|---|---|
| `[[module]] runtime` → `crate::game::constructionstick` | `pub mod runtime;` in `src/lib.rs` | an ordinary module now; the file is untouched |
| `[[module]] state` → `crate::game::constructionstick_state` | `src/support.rs` (`pub mod support;`) | the planner's `World` impl, the payment and the wear |
| `[[injection]] use-on` (`use_item_on` v1, HEAD, `use_on.rs`; `claimed = true`) | `#[mod_api::horizon_part] impl ItemPart for Stick { fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> }`, attached in `Hooks::register` with `registrar.item_part(key, Stick)` for the five ids | **the item-scoped `ItemPart::use_on`, not the block-scoped `Hooks::use_item_on`** (buildinggadgets2 trap 23): the game asks it only for those items, so the "is the stack a stick" check is only the tier lookup; `claimed = true` becomes `Some(InteractionResult::SuccessServer)`; the client half answers `None`, so a client prediction never writes the world |
| `[[injection]] embedded-content` (`content_root` HEAD) | **none** | one package, nothing to write out |
| `game.native_acting_player()` | `host.player(event.player)` | `UseOnEvent.player` is the clicking player's UUID on each side |
| `game.creative` | `PlayerRef::is_creative(host)` | creative places for free, as before |
| `game.pack.assets.registry.default_state(name)` / `.state(id)` | `LevelRef::block_state(host, pos)` (the **clicked state**) and `LevelRef::block(host, pos)` → `BlockKey::id(host)` | the state to copy is now read from the world, not from a name |
| `game.pack.assets…registry.state(...).item` (block → item) | `host.block_item(block_key)` | the item the player pays with; `minecraft:air` (no item) refuses the click |
| `game.native_count_items` / `native_take_items` | `PlayerRef::inventory_slots(host)` filtered to `slot < 36`, and `PlayerRef::set_inventory_slot` to take | explicit; also sees component-bearing stacks |
| `game.with_level(behaviours.placement_state)` + `Behaviours::place_block` (the vanilla placement path) | **`PlayerRef::place_block(host, level, cell, state, false)`** | the closest supported shape: `setBlock` with a placement's flags plus `Block.setPlacedBy` in the player's turn. Not `BlockItem.place` — see the gaps |
| `game.native_set_block(&dimension, cell, air, UPDATE_ALL)` (the rollback) | `LevelRef::set_block(host, cell, air, BlockUpdateFlags::NEIGHBORS \| CLIENTS)` | `UPDATE_ALL` is those two bits |
| `game.damage_held(1)` | `host.max_damage(item)` + `ItemStack::damage`/`set_damage` + `PlayerRef::set_inventory_slot` | there is no damage helper; the loop carries the damage forward (`stack.damage()` never changes) |
| `game.native_feedback` / nothing (the slice had no command) | nothing | the port declares no command; `perform_command`'s local `run_mod_command` rule does not apply here |
| `game.player.dimension` | `PlayerRef::level(host)` | a `LevelRef` handle, and `place_block`/`set_block` go through it |

**Hooks mapped, gaps recorded:** one behavioural hook (`use_on`), one declaration
(`Registrar::item_part` ×5), and **no hook without a home** — the embedded-content
injection's job is done by the format itself. `uses.json` (126 entries) confirms it:
`hook:use_on` (+ its five fields), `method:ItemPart::use_on`,
`method:Hooks::register`, `method:ItemsRegistrar::item_key`,
`method:HostBlockStates::block_states`, the `BlockStatesHost`/`ItemsHost`/`PlayersHost`/
`EntitiesHost` calls (`block_item`, `block_state_id`, `max_damage`, `level`, `player`),
the handles (`BlockKey::id`, `BlockState::block`, `BlockStates::replaceable`,
`LevelRef::{block, block_state, set_block}`, `PlayerRef::{level, inventory_slots,
selected_slot, set_inventory_slot, place_block, is_creative, is_spectator}`,
`ItemKey::id`, `ItemStack::{item, count, damage, set_damage, set_count}`,
`BlockUpdateFlags::{NEIGHBORS, CLIENTS}`), both macros and the `registries` capability.
The report also lists the declaration hook `blocks` with its default no-op body — nothing
is declared in code (the blocks/items are data files), and `naturesaura`'s package is the
same.

### Placement: what replaced the vanilla path

The 0.1.0 port placed every cell through `Behaviours::place_block` with a real
`PlaceContext`, which gave it `getStateForPlacement` (a stair kept a facing), survival and
entity obstruction, `setPlacedBy` and the place sound. **There is no host call for that at
this pin.** The nearest are:

- `PlayerRef::place_block(player, level, pos, state, update_neighbour_shapes)` — what the
  port uses: `Level.setBlock` with a placement's flags, then `Block.setPlacedBy` run in
  the player's turn (a bed places its head, a door its upper half). The docs are explicit
  that nothing else of `BlockItem.place` runs.
- `LevelRef::set_block(host, pos, state, flags)` — what the rollback (and
  `buildinggadgets2`) uses.
- `host.edit_blocks(dimension, &BlockEdit)` — a bulk `fill … strict`, the wrong shape
  here: the fill must stop when the supply runs out, and it notifies no neighbour.

The **state** copied into each cell is therefore the **clicked state**
(`level.block_state`), not the mod's own `getStateForPlacement`: a stair keeps its facing
(phase 2 of the e2e), a slab its half, and the copied block is exactly the one clicked.
Upstream's `direction = target` property copy and `direction = player` remapping stay
later slices, as they were in 0.1.0.

`runtime::accepts` is kept and now structurally satisfied: the SDK writes the given state
in the planned cell, so a placement can no longer resolve beside it. It stays a `pub fn`
in the `pub mod runtime` (no dead-code warning), and the runtime file stays byte-identical.

### Gaps (0.2.0)

- **No entity obstruction.** `level.entities_in(level, min, max)` returns `EntityRef`s and
  nothing turns one into a `LivingRef` (`EntityRef` has no `living()`), so
  `runtime::World::can_place` is "loaded and replaceable" only: a cow standing in a plane
  cell no longer blocks that cell (0.1.0 got this from vanilla's placement path, and its
  e2e phase 3 proved it). **Issue shape:** *"A query for the living entities overlapping a
  box (`EntityRef::as_living()` or `level_living_entities_in`), so a builder can skip an
  obstructed cell."*
- **No `canSurvive` query** (the same gap `buildinggadgets2` recorded): a state that cannot
  stand where it is written is written and then dropped by the game's shape updates, where
  0.1.0 skipped the cell. **Issue shape:** *"A host query for `BlockState.canSurvive(state,
  pos)`."*
- **No `getStateForPlacement`**: the clicked state is copied instead (above).
- **No place sound, game event, statistic or `placed_block` advancement trigger**, and
  `setPlacedBy` receives no placer — `player_place_block`'s documented limits.
- **No `mayInteract`/spawn-protection check** (`player_may_use_item_at` exists at this pin;
  it was a 0.1.0 gap too and stays a later slice).
- **Durability is written but never trips**: the content's items are
  `{"template": "minecraft:stick"}`, so `max_damage` is 0 and nothing wears (`worn` is
  unit-tested for the day the data declares a durability). No Unbreaking either — a damage
  write is not `damage_held`.
- **The mod's option set** (`match`, `lock`, `replace`, `direction`), the options
  screen/undo, the angel/destruction/replacement modes, the upgrades/battery and
  container-sourced supply remain later slices (unchanged from 0.1.0).

Closed by this migration: **replaceable cells are filled** (`BlockStates::replaceable`, so
upstream's `replace = on` default holds), where 0.1.0 accepted `minecraft:air` only.

### Deviations from 0.1.0 (deliberate)

1. **The plane's state is the clicked state**, not vanilla's `getStateForPlacement`
   result (see above). For the e2e's north-facing stair wall both give `facing=north`;
   for a stair clicked on its own south face, 0.1.0 gave the player's facing and this
   gives the clicked stair's.
2. **The supply is counted and taken from the main inventory only** (`slot < 36`), as
   upstream pays from the main inventory first; the off hand is not payment.
3. **The off hand is handled too**: a stick used from the off hand wears slot 40
   (`hand_slot`); 0.1.0's `damage_held` was the main hand.

### Traps this migration hit (in addition to the reference's 22)

1. **`content/` was not only `assets/` + `data/`.** It also held the *built*
   `constructionstick.hmod` (87,549 B) and a `patches/extra/` overlay. Moving `content/`
   wholesale into the root would have shipped a stray binary and duplicated ids; the
   overlay is already applied (every patch file is byte-identical in `data/`, `diff -r`
   empty), so only `assets/` and `data/` were copied.
2. **`support.rs` needed no rewrite of its header**, contrary to the old mixin rule: the
   "no `//!` in support" rule came from the mixin planner (`E_MODULE`). In the SDK the
   file is an ordinary module, so it now *should* carry a `//!` header like the rest of the
   crate.
3. **A hook that hands `&ItemStack` cannot mutate it.** The stick's wear is a
   read-modify-write through `player_set_inventory_slot`, and because `stack.damage()`
   never changes, the placement loop must **carry the damage forward itself** — otherwise
   every placed block writes damage 1.
4. **`max_damage` of a template item is 0.** `{"template": "minecraft:stick"}` has no
   durability, so the wear path is inert in game; it is unit-tested rather than dropped,
   and the gap says why.
5. **There is no `damage_held`, no `ItemStack::hurt`, and no placer-aware place.** The
   three host calls that exist (`place_block`, `set_block`, `edit_blocks`) each give up a
   different part of `BlockItem.place`; the notes must state which parts, not just "uses
   the vanilla path".
6. **`player.place_block` refuses `Unchanged`.** A cell the game considers unchanged comes
   back as an `Err`, so "skip and keep filling" (0.1.0's answer to a vanilla refusal) must
   treat *every* `Err` as a skip — `break` would have stopped the plane at the first
   occupied cell.
7. **Clippy's `too_many_arguments` (8/7) fires on the placement function** and `-D
   warnings` makes it fatal: group the per-use data (`Placement { state, item, hand,
   stack }`) rather than allow the lint.
8. **`cargo horizon-mod check` prints a *caveat*, not an error**: "native source:
   unsandboxed; not executed by the registry check". The compile gate is `cargo test` +
   `clippy -D warnings`; `check` only validates the manifest and the archive.
9. **The `check --json` form reports what the checker resolved, not the manifest** (the
   reference's buildinggadgets2 trap 26): do not "fix" the manifest for it.
10. **The e2e lost a phase with the format.** Its old phase 3 proved entity obstruction,
    which is now impossible; leaving the assertion would have produced a script that can
    only fail. It is replaced by the replaceable-cell phase (a behaviour this migration
    *adds*), with the obstruction gap stated in the header — a rewrite of the check to
    match the port, not a weakened assertion.

### Verification (this migration)

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

| Check | Command | Result |
|---|---|---|
| `runtime.rs` carried | `cp` + `cmp` + `sha256sum` | byte-identical, **`3acc74b137ddd8294fb922af73574813a64a85e38ccb7e66b3efd596644e5230`**, also inside the package (`unzip -p … src/runtime.rs \| sha256sum`, same) |
| Runtime tests before any glue | `CARGO_INCREMENTAL=0 cargo test --offline` | **8 passed**, 0 failed (`evidence/…/sdk-test-runtime-first.log`) |
| Glue red first | same command, glue declared nothing | `error[E0425]: cannot find function 'worn' in this scope` (excerpt: `sdk-test-red-excerpt.log`) |
| Tests | `cargo test --offline` | **13 passed**, 0 failed (`sdk-test.log`) |
| Lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| Formatting | `cargo fmt --check` | clean, `fmt_exit:0` (`sdk-fmt.log`) |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` | `target/horizon-mod/constructionstick.hmod`, exit 0 (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check constructionstick.hmod` | exit **0** (`sdk-check.log`, quoted below) |
| Fits the build | `cargo horizon-mod fits constructionstick.hmod --build nightly` | `0b14f8a  made for`, exit 0 (`sdk-fits.log`) |
| Determinism | `rm -rf target && rm -f Cargo.lock && cargo horizon-mod build` again | same **102,127 B**, same sha256 both times (`sdk-build-second.log`, `sdk-sha256.log`) |
| What it uses | `unzip -p constructionstick.hmod uses.json` | 126 entries (`sdk-uses-summary.log`) |
| Package contents | `unzip -Z1` | **165 entries**: `horizon-mod.toml`, `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`, `src/{lib,runtime,support}.rs`, `uses.json`, 51 `assets/…`, 105 `data/…`; **no `Cargo.lock`**, no `notes.md` |
| Symbol line | `python3 ports/tools/check-skills.py --notes ports/constructionstick --strict` | exit 0 |

`check` output, verbatim:

```text
constructionstick 0.2.0 (native-mod, format native-1/0b14f8acfd97fa2c750e42795249dcc981178ca4/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  102127 bytes, SHA-256 0660f04c2ed5b36966646845e7d81211218a102ada9cebd7b24f58de083f5136, unsigned
  native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
```

`fits` output, verbatim:

```text
Construction Sticks:
0b14f8a  made for
```

### Not re-run in this migration

- **The in-game e2e.** A native mod is compiled into `horizon-client` by the launcher, and
  `horizon-launcher` is not installed in this environment (the reference's trap 15, hit
  again). `tools/e2e.sh` is rewritten for a launcher-built game (`GAME=`, optional
  `CONTROL_GAME=`, `SELFTEST=1`, `COUNTERFACTUAL=1`) and must be run — default,
  counterfactual and selftest — before this port claims `ported`. The 0.1.0 transcripts
  (`evidence/constructionstick/e2e-embedded.log`, `e2e-selftest.log`; both still pass
  `check-e2e-logs.py`) are **historical**: they prove the same `runtime.rs` fills the plane,
  pays 3 stone and refuses an obstructed cell, on the retired format. They are not evidence
  for the 0.2.0 package, whose placement path changed (`player.place_block`, copied clicked
  state, no obstruction check).
- **The staged ladder** (`tools/horizon.py stage|check|test|build`) — those tools are
  retired with the format.

## Changelog (0.2.0) — supersedes #868

> **Construction Sticks 0.2.0** — republished as a native `.hmod` with the SDK (mod API
> 0.2). This supersedes the 0.1.0 `.hnmod` submission (**PR #868**), which the registry
> closed on 2026-11-18 because the `.hnmod` container was retired and no longer loads.
>
> **What changed for `api = "0.2"`:** one flat package — the manifest is
> `horizon-mod.toml` (`api = "0.2"`, `capabilities = ["registries"]`, `[native]` with the
> exact `game`/`horizon`/`mixins` commits) instead of `horizon-mixin.toml` +
> `horizon-native.json` + per-hook helper files; the single behaviour is one
> `#[mod_api::horizon_part] impl ItemPart` `use_on` attached to the five sticks instead of
> a `use_item_on` HEAD injection; the `content_root` embedded-content injection is gone
> because the sticks' `assets/` and `data/` now travel in the same file as the code; and
> the pure planner (`src/runtime.rs`, its 8 tests) is byte-identical. Behaviour is
> unchanged: a right click with a stick fills the clicked face's plane with copies of the
> clicked block, bounded by 3/9/27/128/1024 blocks and by the supply, paying one item and
> one durability per block, and setting the block with a placement's flags plus
> `setPlacedBy`. Two measured differences from 0.1.0: a **replaceable** cell is now filled
> (upstream's `replace = on`), and the SDK has no living-entity query, so a cow no longer
> blocks a cell (recorded as a gap with an issue shape). Known gaps: entity obstruction,
> `canSurvive`, `getStateForPlacement`, place sound, `mayInteract`, the option set, the
> angel/destruction/replacement modes, the upgrades/battery and the options screen/undo.
> The in-game check has **not** been re-run (no `horizon-launcher` here); see
> "Not re-run in this migration". Licence: MIT, with the original notice inside the
> package.

## Slice 2 — durable sticks, and the ten carried recipes proven (0.2.5, 2026-11-21)

**Class + tier** (ledger): class **content**, tier **logic** — carried item data plus the
existing `use_on` behaviour, no new mechanic. Licence **MIT** (rank 0, from the jar's
`neoforge.mods.toml`). Pin **Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** +
mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (the package was still on `0b14f8a`;
this slice repins it). The brief's "fits its tier (deep)" contradicts its own Context line
and `AGENTS.md`/the ledger, which say **logic**; the ledger governed and the slice fits
inside it.

### The gap it closes (from `### Gaps (0.2.0)`)

> **Durability is written but never trips**: the content's items are
> `{"template": "minecraft:stick"}`, so `max_damage` is 0 and nothing wears (`worn` is
> unit-tested for the day the data declares a durability).

and from `## Upstream source`:

> Five sticks, `max_stack_size` 1, durability = the vanilla tier's uses
> (59/131/250/1561/2031) and placement limits **3/9/27/128/1024**

So the mod's whole cost system was inert: every stick stacked to 64 and placed forever.
This is also the only remaining gap that is *not* blocked by a missing pin API (entity
obstruction, `canSurvive`, `getStateForPlacement`, spawn protection, battery/energy and the
key/menu APIs are recorded elsewhere); the option set, the modes and the upgrades need the
options screen and the upgrade components, a separate slice.

### What changed

| File | Change |
|---|---|
| `data/constructionstick/horizon/item/<stick>.json` (×5) | `max_stack_size: 1` and `components: {"minecraft:max_damage": 59/131/250/1561/2031}` |
| `src/runtime.rs` | `remaining_durability(max_damage, damage)` and `use_limit(action_limit, creative, remaining, supply)` — pure, 2 new tests |
| `src/support.rs` | the use reads its budget from both; creative pays no durability (`StickJob.doIt`, `:88-111`) while it is still capped by the remaining durability (`StickJob.java:71`); 1 new test reads the five packaged declarations |
| `tools/craft_recipes.py` (new) | crafts all ten carried recipes in a real table and asserts result id + count, ingredient consumption and an empty grid |
| `tools/e2e.sh` | `--offscreen`, six phases, `SELFTEST=wear` and `SELFTEST=recipe`; the world-border restore is now asserted |

### Red proof (before the fix)

Unit, the carried data (`sdk-test-red-data.log`):

```text
thread 'support::tests::every_stick_declares_its_tier_durability_and_does_not_stack' panicked at src/support.rs:457:13:
assertion `left == right` failed: constructionstick:wooden_stick: upstream's sticks are one per stack
  left: None
 right: Some(1)
```

Unit, the budget helpers (`sdk-test-red-limit.log`):

```text
error[E0425]: cannot find function `remaining_durability` in this scope
   --> src/runtime.rs:349:20
```

In game, the recipes (`../_shared/evidence/constructionstick-e2e/e2e-launcher-red-recipe-collision.log`):

```text
  copper_stick: {"count": 1, "durability_left": 190, "item": "minecraft:copper_spear", "max_damage": 190, "slot": 200}
FAIL: copper_stick: expected 1 constructionstick:copper_stick, got {'count': 1, 'durability_left': 190, 'item': 'minecraft:copper_spear', 'max_damage': 190, 'slot': 200}
```

That third line is the 26.3 collision below; the parity rule is what surfaced it.

### Upstream defects fixed (target-version collision)

**The jar's four metal-stick recipes are 26.3's spear recipes.** The jar's pattern is
`"  X"` / `" # "` / `"#  "` with `#` = `#c:rods/wooden` (a stick) and `X` the metal tag;
26.3 ships `data/minecraft/recipe/copper_spear.json` (and iron/diamond/netherite/gold/
wooden) with **the same three occupied cells and `#` = `minecraft:stick`**. The game chose
vanilla's recipe for the identical grid, so the port's copper/iron/diamond/netherite
sticks were uncraftable — and, because the winner is recipe-order dependent, ambiguous.

- **Fix, minimal:** the four metal patterns move the tip to the centre and the two sticks
  to the corners — `"  #"` / `" X "` / `"#  "`. Same ingredients (2 sticks + 1 ingot), same
  result, no vanilla recipe matches any cell. The wooden stick (3 sticks) never collided
  and is unchanged.
- **A user notices:** the recipe book shows the tip in the centre instead of the corner;
  the cost is unchanged.
- **Proof:** phase 5 crafts all ten recipes and asserts the result id and that the
  ingredients are consumed; `SELFTEST=recipe` flips the first expectation and fails.

This is a *target-version* defect (the jar is correct for 1.21.1), recorded under the
defect rule because the port must not ship a recipe that cannot make its own item.

### Ladder (pin `0a875da`, every compile in a `build-slot.sh` lease, `CARGO_INCREMENTAL=0`)

| Step | Command | Result | Log |
|---|---|---|---|
| tests | `cargo test --offline` | **18 passed**, 0 failed (10 `runtime::`, 8 `support::`) | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| format | `cargo fmt --check` | `FMT-OK` | `sdk-clippy.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `SDK 0a875da … in ./.horizon/sdk` / `Built ./target/horizon-mod/constructionstick.hmod` | `sdk-build.log` |
| second build | the same, from a deleted `target/horizon-mod` | `cmp: identical` | `sdk-build-second.log` |
| registry check | `cargo horizon-mod check constructionstick.hmod` | exit **0** | `sdk-check.log` |
| fits, own pin | `… fits constructionstick.hmod --build 0a875da` | `0a875da  made for` | `sdk-fits.log` |
| fits, **different build** | `… fits constructionstick.hmod --build 0b14f8a` | `0b14f8a  fits` | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py constructionstick` | **1/1** | `sdk-package-gate.log` |

Artifact: `constructionstick.hmod`, **94,435 B**, SHA-256
`73c1fd3e91f0bb0b2ecaa9c34650480dfda8c3cbb71d6bd4ccd54294076e4938`, **140 entries**
(51 `assets/`, 80 `data/`, manifest, Cargo.toml, 3 `src/`, `uses.json`, 3 notices/readme),
**no `Cargo.lock`**; `uses.json` 136 entries, `made_for = 0a875da…`.

### In game (2026-11-21, pin `0a875da`)

Launcher-built game (`HORIZON_E2E_INSTANCE=constructionstick-e2e`):
`native-0a875da-0e022bce4150`, with `Compiling constructionstick (1 of 1)` in the build log
(the manifest version was bumped so the launcher could not reuse the previous build). The
control is the same Nightly unmodified. Seven `e2e*.log` legs, all green under
`check-e2e-logs.py constructionstick-e2e --strict` (7/7):

| Leg | Log | Result |
|---|---|---|
| default (six phases) | `e2e-launcher.log` | `PASS:` + `EXIT:0` |
| counterfactual (plain `minecraft:stick`) | `e2e-launcher-counterfactual.log` | `PASS` + `EXIT:0`, 0 placed |
| selftest, phase 1 flipped | `e2e-launcher-selftest.log` | `FAIL` + `EXIT:1` |
| selftest, durability flipped | `e2e-launcher-selftest-wear.log` | `FAIL` + `EXIT:1` |
| selftest, recipe flipped | `e2e-launcher-selftest-recipe.log` | `FAIL` + `EXIT:1` |
| control (same Nightly, no package) | `e2e-launcher-control.log` | `FAIL` + `EXIT:1` |
| red: the 26.3 spear collision (0.2.3) | `e2e-launcher-red-recipe-collision.log` | `FAIL` + `EXIT:1` |

The slice's own `ctl` lines, verbatim from `e2e-launcher.log` (the tick replies elided):

```text
  border restored: The world border is currently 59999968 block(s) wide
== phase 5: the ten carried recipes craft in a real crafting table ==
  wooden_stick: {"count": 1, "item": "constructionstick:wooden_stick", "slot": 200}
    crafted 1 constructionstick:wooden_stick, ingredients left {'minecraft:stick': 0}, grid []
  copper_stick: {"count": 1, "item": "constructionstick:copper_stick", "slot": 200}
    crafted 1 constructionstick:copper_stick, ingredients left {'minecraft:stick': 0, 'minecraft:copper_ingot': 0}, grid []
  iron_stick: {"count": 1, "item": "constructionstick:iron_stick", "slot": 200}
  diamond_stick: {"count": 1, "item": "constructionstick:diamond_stick", "slot": 200}
  netherite_stick: {"count": 1, "item": "constructionstick:netherite_stick", "slot": 200}
  template_angel: {"count": 1, "item": "constructionstick:template_angel", "slot": 200}
  template_battery: {"count": 1, "item": "constructionstick:template_battery", "slot": 200}
  template_destruction: {"count": 1, "item": "constructionstick:template_destruction", "slot": 200}
  template_replacement: {"count": 1, "item": "constructionstick:template_replacement", "slot": 200}
  template_unbreakable: {"count": 1, "item": "constructionstick:template_unbreakable", "slot": 200}
  all ten carried recipes crafted, each with its ingredients consumed
== phase 6: durable sticks: one per stack, one damage per block, breaks at 59 ==
== phase 6a: two given sticks are two stacks of one ==
  two given sticks: [{"count":1,"item":"constructionstick:wooden_stick","slot":0},{"count":1,"item":"constructionstick:wooden_stick","slot":1}]
== phase 6b: three placed blocks cost three durability ==
Player has the following entity data: {components: {"minecraft:damage": 3}, count: 1, id: "constructionstick:wooden_stick"}
  damage after three blocks: 3
== phase 6c: a stick at damage 58 places one block and breaks ==
Player has the following entity data: {components: {"minecraft:damage": 58}, count: 1, id: "constructionstick:wooden_stick"}
  nearly spent stick: placed 1, sticks left 0
PASS: … all ten carried recipes crafted with their ingredients consumed; the stick is one per stack, carried damage 3 after three blocks and broke on its 59th use after one more
EXIT:0
```

The selftest legs, verbatim (the proof each assertion can fail):

```text
FAIL: the stick carries damage 3 after three placed blocks, expected 4
EXIT:1
```

```text
FAIL: wooden_stick: expected 1 constructionstick:copper_stick, got {'count': 1, 'item': 'constructionstick:wooden_stick', 'slot': 200}
```

### Deviations (deliberate)

1. **Creative wears nothing** (upstream: place → creative done), and a creative use is
   still capped by the remaining durability (upstream's quirk, `StickJob.java:71`). Slice 1
   wrote damage in creative too, which would have broken sticks once `max_damage` was real.
2. **The four metal-stick recipes moved the tip to the centre** (the 26.3 collision above).
3. **No Unbreaking**: the carried items declare no `enchantable` component, so an Unbreaking
   level is unreachable; the wear is a damage write, not `damage_held`.

### Harness facts this slice measured

1. **`worldborder set 60000000` is refused and leaves the old border in place**; the leg's
   restore was a no-op and the 4-wide border then refused the phase-5 table at x=2.5
   ("the table never opened"). `59999968` is accepted; the leg now asserts `worldborder get`.
2. **A crafting-table screen is `screen: "inventory"`** with `craft_size: 3` and slots
   100..108 + result 200; it needs `--offscreen` (a headless client never opens it).
3. **`item replace entity @s hotbar.0 …` overwrites the stack in that slot** — after
   `rebuild_wall` gave 64 stone there, it erased the supply and the fill refused for want
   of supply, not durability. The stick is placed before the supply now.
4. **An unstackable ingredient arrives as several stacks of one**, so a single pick-up
   cannot fill two cells (the destruction template's two diamond pickaxes); the crafting
   helper fills one target per pick-up.
5. **`data get entity @s SelectedItem`** is the readable damage path: the chat line is
   `… {components: {"minecraft:damage": 3}, count: 1, id: "constructionstick:wooden_stick"}`.

### Coverage (slice 2, against the jar)

| family (in the jar) | status |
|---|---|
| plane fill of the clicked face, five tiers, limit + consumption | **tested** — phases 1, 4, counterfactual (unchanged) |
| clicked state copied (a stair keeps `facing=north`) | **tested** — phase 2 (unchanged) |
| replaceable cells filled (`replace` default on) | **tested** — phase 3 (unchanged) |
| world border / `mayUseItemAt` on every planned cell | **tested** — phase 4 (unchanged) |
| **the five base stick recipes** | **tested** — phase 5 crafts each, asserts the id and that the ingredients are consumed |
| **the five upgrade-template recipes** | **tested** — phase 5 crafts each and asserts the result id (the templates' behaviour is not ported) |
| **tier durability, one per stack, wear and break** | **tested** — phase 6a/6b/6c; `SELFTEST=wear` flips 6b |
| creative pays no item and no durability | **unit-tested** (`use_limit`) + the creative path is unchanged; no e2e leg (the leg is survival) |
| angel / destruction / replacement modes | `not ported` — needs the option components and their actions (later slice) |
| battery upgrade | `blocked(no-energy-on-item-use)` — no item energy buffer write during `use_on` at this pin |
| options screen, keybinds, undo | `not ported` — client UI (tier `client`), and the pin has no server-side key action |
| container-sourced supply | **partially tested** (0.2.7): the off-hand loose pool pays last — phase 8 (main stone 0, off hand 3 → 3 placed, off hand 0), `SELFTEST=offhand`; container *items* (shulker/bundle contents) `blocked(no-item-container-surface)` — `item_container_slots/extract` + `item_bundle_slots/extract` have 0 hits in `surface.json` at `7ec3f5b` (internal trait only, host/items.rs:288-367) |
| off-hand block-item source override | **tested** (0.2.8) — phase 9/9b/9c: off-hand dirt places dirt on a stone wall with main empty and with 64 stone stocked (main untouched), no source anywhere places nothing; `SELFTEST=offsource` expects stone and fails naming the placed dirt |
| similar supply + support (`match = similar` default) | **tested** (0.2.9) — phase 10: grass_block pays/places for a dirt wall, plane grows over grass_block support, cobblestone pays nothing for stone (no such upstream group); baked upstream default dirt-family group, custom config groups `not ported` (no config read at the pin) |
| entity obstruction | **tested** — phase 7 (0.2.6): a frozen cow keeps its cell air while the fill goes around it |
| spawn protection | **tested (wired)** — `mayInteract` in `may_write` (0.2.6); the ctl player is entitled, so no in-game refusal leg (see 0.2.6) |
| `canSurvive` (query) | `blocked(no-can-survive-query)` — `can_survive` is an own-blocks hook, not a query (0.2.6 re-gate) |
| `getStateForPlacement` | `blocked(no-placement-state-query)` — no query at the pin; `block_transform` is tool-only (0.2.6 re-gate) |
| place sound, `placed_block` trigger, statistic | `blocked(no-place-event)` — `player_place_block`'s documented limits |
| `#non_placable` blacklist | **tested** (0.2.10) — phase 11: bedrock tagged via world data pack places/pays nothing, unblocked off-hand source still places on its wall; BE-list arm `blocked(no-has-block-entity-query)` (no stamped has-block-entity query for a block type) |
| per-stack option components (`match`, `lock`, `replace`, `random`), read side | **tested** (0.2.11, 0.2.12, 0.2.13) — phases 12a-12d: exact drew no similar supply (plain 3 vs exact 0), exact grew over no similar support (plain dirt vs exact air behind grass; centre placed), vertical lock filled only the column (plain off-column 2 vs 0), northsouth lock on a south face placed and paid 0; `SELFTEST=options` inverts 12a/12b. Phases 13a-13c (0.2.12): the default stick filled a snow layer, a `replace=false` stick left the snow, placed 0 and paid 0, yet still filled an air plane; `SELFTEST=replace` inverts 13b. Phase 14a/14b (0.2.13): with only dirt held the plain stick places nothing, while a `random=true` stick draws the hotbar's block items, places 3 dirt and pays them; `SELFTEST=random` inverts 14b |
| `direction` option | `blocked(no-placement-state-query)` (0.2.11 re-gate — the clicked state is copied; no `getStateForPlacement` query) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (0.2.11 re-gate) |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.5)

> **Construction Sticks 0.2.5 — durable sticks.** Slice 2 carries the jar's tier
> durability (59/131/250/1561/2031) and `max_stack_size: 1` on the five sticks, so a placed
> block now costs one item **and** one durability, a stick breaks on its last use, and
> creative places for free without wearing (it is still capped by the remaining durability,
> as upstream). The four metal-stick recipes move their tip to the centre: the jar's
> diagonal is 26.3's spear pattern and vanilla's recipe won the identical grid. All ten
> carried recipes are now proven in a real crafting table (result id + count, ingredients
> consumed). Repinned to Horizon `0a875da` / mixins `e59da90`; `fits` prints `made for` at
> the pin and `fits` at `0b14f8a`. In game: default `PASS` + `EXIT:0`, counterfactual
> `EXIT:0`, three selftest legs and the control `EXIT:1`, `check-e2e-logs --strict` 7/7.

## Slice 3 — re-cut to `7ec3f5b`, entity obstruction and spawn protection (0.2.6, 2026-12-16)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py` exit 0 (dispatchable), `dispatch-gate.py` exit 0 (OURS on main —
publish an **Update**, never an Add; next patch 0.2.6 verified unused against the main
entry, whose head is 0.2.5 `73c1fd3e…`). The notes tail carried no `## Next slice`, so the
scoped goal was taken from the coverage row quoted in the slice report
(`var/migration/slice-constructionstick-topup.md`): the `canSurvive` / entity obstruction /
`getStateForPlacement` / spawn-protection row, re-gated per part at the new pin.

### Re-cut

The manifest named retired pin `0a875da`, so Task 2 applied:
`repin-port.sh constructionstick --bump patch --apply` (0.2.5 → **0.2.6**,
`7ec3f5b46c…`, mixins `e59da909…` unchanged, SDK restaged). Baseline at the new pin before
any code change: **18 passed** (the slice-2 count, intact).

### Per-part re-gate at `7ec3f5b` (surface.json cites)

| part | verdict | cite |
|---|---|---|
| entity obstruction | **landed** | `LevelRef::entities_in`, `EntityRef::bounding_box`, `EntityRef::classification` (`MobCategory` ≠ `Misc`), `EntityTypeKey::id` (`minecraft:player`), `EntityRef::known_uuid` |
| spawn protection | **landed (wired)** | `PlayerRef::may_interact` — "spawn protection and the world border permit interaction at this block" |
| `getStateForPlacement` | `blocked(no-placement-state-query)` | no placement-state query in `surface.json`; `LevelRef::block_transform` previews *tool* transformations only |
| `canSurvive` query | `blocked(no-can-survive-query)` | `hook:can_survive` exists but answers "only for your own blocks" — a hook, not a query |

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | pure `obstructing_entity(living, is_actor, cell, entity_box)` — strict unit-box overlap (face-only contact does not obstruct), 2 new tests (TDD red first: `E0425 cannot find function 'obstructing_entity'`) |
| `src/support.rs` | `LevelWorld::obstructed`: `entities_in` the cell, lively = mob category or player kind, the clicking player excluded by UUID; `can_place` now requires an unobstructed cell. `may_write` gains `may_interact != Some(false)` |
| `tools/e2e.sh` | phase 7: a frozen (`{NoAI:1b}`) cow at (1,101,1) keeps its cell `minecraft:air` while 3 blocks fill around it and 3 stone are consumed; `SELFTEST=obstruct` inverts the cow-cell expectation. CTL default pin path `horizon-11cd443` → `horizon-7ec3f5b` |
| `horizon-mod.toml`, `Cargo.toml` | version 0.2.6 (repin bump) |

Deviation recorded: "living" is approximated as *mob category or player kind* — an armor
stand (category `Misc`, but a `LivingEntity` upstream) does not obstruct; items never do.
Spawn protection is wired but has no in-game refusal leg: the `horizon-ctl` player is
entitled at spawn, so what the rig proves is that `mayInteract` does not false-refuse an
entitled player inside the spawn-protection radius (every phase runs at x/z ≈ 0).

### Ladder + package

Local iteration: `cargo test --offline` **20 passed** (18 baseline + 2 new), clippy
`-D warnings` 0, `fmt --check` clean. Package: `cargo horizon-mod build` twice,
byte-identical — `constructionstick.hmod` **96,455 B**, SHA-256
`a0c8d8bf6abdaad8d3364c7d3ba50f5154afa7944a7eaa2ac2893aa5427142bc`, version-inside 0.2.6;
`check` exit 0, `fits --build 7ec3f5b` → `7ec3f5b  made for`. Hosted evidence (run id,
ladder lines, `PASS`/`EXIT:` and the `SELFTEST` inversion) is in
`var/migration/slice-constructionstick-topup.md` and
`ports/_shared/evidence/constructionstick-topup/`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.6)

> **Construction Sticks 0.2.6 — re-cut to Horizon `7ec3f5b`, and a cow in the plane now blocks its cell.** The package is rebuilt at the current pin (manifest `[native]` and SDK restaged; the 0.2.5 bytes named retired pin `0a875da`). With the new pin's entity surface the plane fill gains upstream's living-entity validation: a cell a mob (or another player) stands in is skipped and the fill grows around it, while the clicking player never blocks their own fill — proven in game with a frozen cow holding cell (1,101,1) air as 3 blocks place elsewhere and 3 stone are consumed (`SELFTEST=obstruct` inverts it). The fill also checks `mayInteract` (spawn protection + border) per cell alongside the existing border and `mayUseItemAt` checks. Still blocked at this pin, re-gated with cites: a `canSurvive` *query* (`can_survive` is an own-blocks hook) and a `getStateForPlacement` query (`block_transform` is tool-only) — the clicked state is still copied, which is what phase 2's `facing=north` assertion pins.

## Slice 4 — the off hand pays last; container items re-gated blocked (0.2.7, 2026-12-16)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py` exit 0, `dispatch-gate.py` exit 0 (OURS on main — publish an
**Update**; next patch 0.2.7 verified unused against the main entry, whose head is
0.2.6 `a0c8d8bf…`, PR #2416 closed). Manifest already named `7ec3f5b` at 0.2.6, so
**no recut**; delivered package re-measured 96,455 B `a0c8d8bf…` = registry main.

Scoped goal (the previous `## Next slice`, quoted from the slice-3 report):
"**Container-sourced supply** — from the coverage row: 'container-sourced supply |
`not ported` — the supply is the main inventory (upstream's first pool)'."

### Per-part re-gate at `7ec3f5b`

Upstream's containers are **shulker boxes and bundles inside inventory stacks**,
not an open chest (`SupplierInventory.java:311-315`, FINDINGS §6) — the previous
proposal's open-chest proof was therefore not upstream semantics (and a stick
cannot be used while a chest menu is open).

| part | verdict | cite |
|---|---|---|
| container items (shulker `minecraft:container`, bundle `minecraft:bundle_contents`) | `blocked(no-item-container-surface)` | `item_container_slots/extract`, `item_bundle_slots/extract` declare on the internal vocab trait (`host/items.rs:288,311,339,362`) but have **0 hits in `surface.json`** — not stamped for mods |
| open-chest menu supply (`PlayerRef::container_menu`, `MenuRef::slot`, `ServerHost::menu_set_items`) | stamped, **not landed** | upstream never reads an open menu; use_on is unreachable with a menu open — landing it would invent mechanics |
| off-hand loose pool (upstream's last loose pool) | **landed** | existing stamped surface: `inventory_slots` slot 40 + `set_inventory_slot` |

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | pure `take_split(want, main, off_hand)` — main pays first, off hand covers the shortfall; 1 new test (TDD red first: `E0425 cannot find function 'take_split'` ×5) |
| `src/support.rs` | `count_items_by_pool` (main <36, off hand slot 40); `count_items` counts both pools; `take_items` pays main slots first, then the off-hand stack |
| `tools/e2e.sh` | phase 8: main stone 0, off hand exactly 3 stone → 3 placed, off hand 0 after; `SELFTEST=offhand` expects 1 left. (Run 1 failed on a harness jq null bug — `.offhand.count // 0` fix; port behaviour was already correct: plane 3, off hand paid) |
| `horizon-mod.toml`, `Cargo.toml` | version 0.2.7 |

### Ladder + package

Unit: **21 passed** (20 baseline + 1 new), clippy `-D warnings` 0, `fmt --check`
clean. Package: `cargo horizon-mod build` twice, byte-identical —
`constructionstick.hmod` **97,275 B**, SHA-256
`01ab73cccc44f008a5c53493ed92f331a26c739c3056addb422f7f0fea4a9fa1`, version-inside
0.2.7; `check` exit 0, `fits --build 7ec3f5b` → `7ec3f5b  made for`. Hosted: Circle
route dispatched first (pipeline #3) but the CircleCI account answers
"Your account has been suspended" on every API call and the watch timed out
client-side after 3630 s — recorded, not a run failure of the slice bytes; GH
backend override on the same prepared branch: run 49688978671 failure (the harness
jq bug above), run **49698646318 success** — ladder `21 passed` + EXIT:0 ×4,
phase 8 `stone in main inventory: 0; stone in off hand: 3` →
`plane stone after: 3; off hand stone after: 0`, `PASS` + `EXIT:0`, inverted
SELFTEST `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`. No
`e2e-shots` artifact (harness captured no frames) — text/ctl assertions only, no
visual claim. Logs in `ports/_shared/evidence/constructionstick-e2e/`
(`e2e-hosted-49698646318*.log`), mirror in
`ports/_shared/evidence/github-actions-probes/constructionstick/run-49698646318/`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.7)

> **Construction Sticks 0.2.7 — the off hand pays last.** Supply now follows upstream's
> loose-pool tail order: the main inventory pays first and the off hand (slot 40) covers
> the shortfall, so a fill works with an empty main inventory when the off hand holds the
> clicked block's item — proven in game (3 off-hand stone placed 3 blocks and were
> consumed, main inventory untouched). Container *items* (shulker boxes, bundles) stay
> blocked at this pin: their host queries (`item_container_slots/extract`,
> `item_bundle_slots/extract`) are internal-only with zero entries in the stamped
> surface, recorded as `blocked(no-item-container-surface)`.

## Slice 5 — the off hand's block item is the only source (0.2.8, 2026-12-16)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py` exit 0, `dispatch-gate.py` exit 0 (OURS on main — publish an
**Update**; registry main head is still 0.2.6 `a0c8d8bf…` with 0.2.7 in open PR
#2465, so next patch **0.2.8** verified unused). Manifest already at `7ec3f5b`;
delivered package re-measured 97,275 B `01ab73cc…` (0.2.7). Baseline **21 passed**.

Scoped goal (the previous `## Next slice`, verbatim): "**Off-hand source override**
— from FINDINGS §6 (`SupplierInventory.getSupply`, `:45-66`): if the off hand
holds a `BlockItem`, that item is the only source (upstream places the off-hand
item's block, not the clicked block's)."

### Per-part re-gate at `7ec3f5b`

| part | verdict | cite |
|---|---|---|
| is the off-hand item a block item? | **expressible** | `method:prelude::BlockStatesHost::item_block` — "`BlockItem.getBlock`: `minecraft:wheat_seeds` places `minecraft:wheat`… None for an item that places no block" (sdk `host/block_states.rs:50-56`) |
| placed state for that block | **expressible (default state)** | `method:prelude::BlockStatesHost::block_state_id` — "`BlockStateParser.parseForBlock`: properties left out at their default" (`block_states.rs:16-25`); `getStateForPlacement` itself stays `blocked(no-placement-state-query)` (slice 3) |
| container items | unchanged `blocked(no-item-container-surface)` | short re-quote of slice 4: internal trait only, 0 surface hits |

Deviation recorded: the override places the off-hand block's **default** state
(no placement-state query at this pin), where upstream's
`getStateForPlacement` would orient by player/target. For propertyless blocks
(dirt in the proof) the states coincide.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | pure `OffHandKind`/`SourceChoice`/`source_choice` — off-hand BlockItem is the only source, anything else (or empty) keeps the clicked item; 1 new test (TDD red first: `E0433/E0425` on `OffHandKind`/`source_choice`) |
| `src/support.rs` | `use_on_block` reads the off-hand stack (slot 40), classifies via `host.item_block`, and on `SourceChoice::OffHand` resolves the placed state via `host.block_state_id(block.id)` and pays from the off-hand item; unresolved state falls back to the clicked source. A stick used from the off hand classifies `Other`, so the override never fires on itself |
| `tools/e2e.sh` | phase 9 (main empty → 3 dirt), 9b (main stocked 64 stone → dirt placed, stone untouched), 9c (no source → 0 placed); `SELFTEST=offsource` expects stone, fails naming the placed `minecraft:dirt` |
| `horizon-mod.toml`, `Cargo.toml` | version 0.2.8 |

### Ladder + package

Unit: **22 passed** (21 baseline + 1 new), clippy `-D warnings` 0, `fmt --check`
clean. Package: `cargo horizon-mod build` twice, byte-identical —
`constructionstick.hmod` **98,298 B**, SHA-256
`a28585fb383b29875a8f4e7fa0d03d1ace422563c70524d86ff44c09f7968b86`, version-inside
0.2.8; `check` exit 0, `fits --build 7ec3f5b` → `7ec3f5b  made for`. Hosted: route
auto-probed `backend=github` ("circle token invalid/suspended -> GH probe /me
failed"); run **49701326494 success** — ladder 22 passed + EXIT:0 ×4, phase 9
`placed block at (0,101,1): minecraft:dirt; plane dirt: 3; plane stone: 0`,
9b `plane dirt: 3; main stone after: 64`, 9c `plane stone before: 0; after: 0`,
`PASS` + `EXIT:0`, inverted SELFTEST `EXIT:1`. No `e2e-shots` artifact (text
assertions only, no visual claim). Logs in
`ports/_shared/evidence/constructionstick-e2e/e2e-hosted-49701326494*.log`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.8)

> **Construction Sticks 0.2.8 — the off hand's block item is the only source.** When
> the off hand holds a block item, a stick job now draws (and places) that item's
> block at its default state instead of the clicked block's — upstream's
> `SupplierInventory.getSupply` rule — even when the main inventory is stocked with
> the clicked block's item. Proven in game: dirt in the off hand placed 3 dirt
> blocks on a stone wall and paid only dirt, with the main inventory empty and
> again with 64 stone in it (stone untouched); with no source anywhere nothing
> placed. Container items (shulker/bundle contents) stay
> `blocked(no-item-container-surface)`.

## Slice 6 — similar supply and support, the upstream dirt-family default (0.2.9, 2026-12-16)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py` exit 0, `dispatch-gate.py` exit 0 (OURS on main — **Update**;
registry main head is 0.2.7 `01ab73cc…` with 0.2.8 in open PR #2471, so next patch
**0.2.9** verified unused). Manifest at `7ec3f5b`; delivered 98,298 B `a28585fb…`
(0.2.8). Baseline **22 passed**.

Scoped goal (previous `## Next slice`, verbatim): "**Similar-block supply set
(`match = similar`, the default)** — from FINDINGS §6 (`getSupply:59-64`): unless
`match` is `exact`, the clicked block's item is extended by its similar set
(upstream's dirt-family group from config)… Proof would be: … main inventory
holding only cobblestone (no stone), right-click a stone wall and assert exactly
3 **cobblestone** blocks placed…"

**Brief-vs-jar discrepancy (jar wins):** that proof example is not upstream.
The default `SimilarBlocks` config is one group of dirt-like blocks
(`ConstructionConfig.java:22-24`: dirt, grass_block, coarse_dirt, podzol,
mycelium, farmland, dirt_path, rooted_dirt); cobblestone∼stone is in no group.
So the faithful legs are: grass_block pays/places for a **dirt** wall (10a),
plane grows over **grass_block** support (10b), and cobblestone pays **nothing**
for stone (10c dissimilar control). Tag membership was re-gated
(`LevelHost::block_in_tag` is stamped) but upstream's similar set is config
groups, not tags — the port bakes the upstream **default** group as data
(custom config groups stay a gap: no config read at this pin).

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `SIMILAR_GROUPS` (upstream default dirt family), `is_similar`, `support_matches`, `pool_order` (target first, similars in group order); `plan` accepts similar supports; 4 new tests (TDD red first: `E0425 is_similar/support_matches/pool_order`) |
| `src/support.rs` | supply pool of ordered `SourceItem`s (clicked item + similars actually held, each with its resolved state; off-hand override stays the only source); `place` draws per cell from the first source with stock, rolls back on payment failure and tries the next source |
| `tools/e2e.sh` | phase 10a/10b/10c above; `SELFTEST=similar` expects dirt, fails naming placed grass_block. (Run 1 failed on a harness count bug — `ctl blocks` serializes grass_block with `[snowy=false]`, so exact-match missed it; behaviour was correct, fixed to `id` or `id[` matching) |
| `horizon-mod.toml`, `Cargo.toml` | version 0.2.9 |

### Ladder + package

Unit: **26 passed** (22 baseline + 4 new), clippy `-D warnings` 0, `fmt` clean.
Package ×2 byte-identical: **100,479 B**, SHA-256
`59b7bd56390c5587f6e38cacc32453cefad329a3946351214dc6d51d69e6c8e6`, version-inside
0.2.9; `check`/`fits` exit 0. Hosted GH (route auto-probe: Circle suspended):
run 49706515930 failure (harness count bug above), run **49707641121 success** —
26 passed + EXIT:0 ×4; 10a `placed block at (0,101,1): minecraft:grass_block;
plane grass_block: 3; plane dirt: 0; grass_block after: 0`; 10b `cell behind
grass_block support: minecraft:dirt`; 10c `plane stone before: 0; after: 0;
cobblestone after: 64`; `PASS` + `EXIT:0`; inverted SELFTEST `EXIT:1`. No
e2e-shots artifact (text assertions only).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.9)

> **Construction Sticks 0.2.9 — similar supply and support.** With upstream's default
> `match = similar`, a job's supply pool now extends the clicked item by its similar
> group (the baked upstream default dirt family: dirt, grass_block, coarse_dirt,
> podzol, mycelium, farmland, dirt_path, rooted_dirt) in target-first order, and the
> plane grows over similar supports. Proven in game: a dirt wall paid from three
> grass_block items placing grass_block, a dirt plane growing over a grass_block
> support, and cobblestone — in no similar group — paying nothing for stone. The
> off-hand override (0.2.8) still wins over the whole pool. Custom `SimilarBlocks`
> config groups are not read at this pin (default group baked, recorded as a gap).

## Slice 7 — the `#non_placable` blacklist filters sources (0.2.10, 2026-12-16)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py` exit 0, `dispatch-gate.py` exit 0 (OURS on main — **Update**;
registry main head 0.2.7 `01ab73cc…`, PR #2471 open titled "Update constructionstick
0.2.9" so **0.2.10** is the next free patch — a direct re-read of the PR entry was
GitHub-secondary-rate-limited at gate time and is cited by title rule). Manifest at
`7ec3f5b`; delivered 100,479 B `59b7bd56…` (0.2.9). Baseline **26 passed**.

Scoped goal (previous `## Next slice`, verbatim): "**Block-entity blacklist /
`#non_placable`** — coverage row: '`#non_placable` / block-entity blacklist |
`not ported` — needs a block-entity query the port does not use yet'."

### Upstream rule re-derived + per-part re-gate

- `StickUtil.placeBlock:125-128`: block in `constructionstick:non_placable` →
  denied chat + `false` (snapshot skipped per cell). Shipped tag content is
  powah reactors only, optional entries (`BlockTagsGenerator.java:24-34`) — the
  port already carries that tag file.
- `StickUtil.isTEAllowed:108-121` + `PlaceSnapshot.java:101`: snapshot state
  with a block entity is refused when its id/namespace is in `BEList`
  (default namespaces chiselsandbits/mekanism/waystones, `BEWhitelist=false`).

| part | verdict | cite |
|---|---|---|
| `#non_placable` tag | **landed** | `method:prelude::TagsHost::block_in_tag` — "whether the resolved block is in the world's merged block tag… Unknown tags return false; unavailable… None" (sdk `host/tags.rs:16-21`); reachable on `ServerHost` (compiles in glue) |
| BE-list arm | `blocked(no-has-block-entity-query)` | no `hasBlockEntity` query in `surface.json` (0 hits); `BlockEntitiesHost::block_entity(level,pos)` answers a *placed* BE at a pos, not whether a source block type has one |

Behaviour: blacklisted sources are filtered from the supply pool at build time
(upstream's per-snapshot skip: cells then draw the next source; a sole
blacklisted source places/pays nothing). No denied-chat message (recorded
deviation; the port sends no feedback anywhere). Creative is filtered too,
as upstream's check is unconditional.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `NON_PLACABLE_TAG` + `is_non_placable(Option<bool>)` (only `Some(true)` denies) — 1 new test (TDD red first: `E0425`) |
| `src/support.rs` | each `SourceItem` now carries its `BlockKey`; pool filtered by `host.block_in_tag(block, NON_PLACABLE_TAG)` before supply/limit |
| `tools/e2e.sh` | phase 11: world data pack adds bedrock to the tag + `/reload` (buildinggadgets2 pattern; test-only, shipped tag unchanged) → bedrock wall places/pays 0; off-hand dirt still places 3 on it. `SELFTEST=blacklist` expects 3 placed. (Run 1 failed on a scratch `--dev-mod` tag merge that did not take — replaced by the world-data-pack route; behaviour then correct) |
| `horizon-mod.toml`, `Cargo.toml` | version 0.2.10 |

### Ladder + package

Unit: **27 passed** (26 baseline + 1 new), clippy `-D warnings` 0, `fmt` clean.
Package ×2 byte-identical: **101,206 B**, SHA-256
`3d5eb1da659bd0cb82f3618147c39c074069f035545399377d31cbe044c00ac1`, version-inside
0.2.10; `check`/`fits` exit 0. Hosted GH (route probe: Circle suspended; dispatch
first 403'd on GitHub secondary rate limits, sparse manual `gh workflow run`
fallback): runs 49712300932 failure (dev-mod proof route above), **49713380522
success** — 27 passed + EXIT:0 ×4; 11a `plane bedrock before: 0; after: 0;
bedrock held after: 64`; 11b `plane dirt: 3; bedrock held after: 64`; phases 1-10
green same run; `PASS` + `EXIT:0`; inverted SELFTEST `EXIT:1`. No e2e-shots
artifact (text assertions only).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.10)

> **Construction Sticks 0.2.10 — the `#non_placable` blacklist filters sources.** A
> supply source whose block is in `constructionstick:non_placable` is now denied
> (upstream `StickUtil.placeBlock`): cells skip it and draw the next source, and a
> sole blacklisted source places and pays nothing. Proven in game with bedrock
> added to the tag by a world data pack: a bedrock wall with 64 bedrock held
> placed 0 and paid 0, while dirt in the off hand still placed 3 on the same wall.
> The block-entity blacklist arm stays blocked (`no-has-block-entity-query` — the
> pin cannot ask whether a block type has a block entity).

## Slice 8 — per-stack option components, read side (0.2.11, 2026-12-16)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `MIT status=ported -> dispatchable` exit 0;
`dispatch-gate.py` → `registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head read raw (`mods/constructionstick.toml`): `kind = "native-mod"`,
`name = "Construction Sticks"`, `owners = ["AdLf0208"]`, newest `version = "0.2.10"` (PR #2490
merged 2026-12-16T04:31:35Z; no open constructionstick PR, no `submit/constructionstick-0.2.11`
branch) → **0.2.11 unused**. Manifest already at `7ec3f5b`; delivered package re-measured
0.2.11. Gate log: `../_shared/evidence/constructionstick-topup/gate-slice8.log`.

Scoped goal (previous `## Next slice`, verbatim): "**Per-stack option components (read side):
`match`/`lock`/`direction`** — from FINDINGS §2 (`StickOptions.java:113-150`, defaults
`nolock`/`target`/`true`/`similar`): the stick stack's `constructionstick:match` etc.
components select behaviour per stack. … Proof would be: a stick carrying `match=exact` … on a
dirt wall backed by grass_block support places **only** over exact dirt support (cell behind
grass stays air), while the plain stick (slice 6, `similar`) fills it … Re-gate first:
component-type registration + component read on the held stack from a `use_on` part … and the
component *write* side …; record `blocked(<symbol>)` per part."

### Per-part re-gate at `7ec3f5b`

| part | verdict | cite |
|---|---|---|
| component-type registration | **landed** | `hook:component_types`; `ComponentTypesEvent<'a> { pub types: &'a mut Vec<String> }` (sdk `generated/mod_api_generated.rs:12370-12372`), declared in `Hooks::component_types` and filled by `support::declare_components` |
| component read from `ItemPart::use_on` | **landed** | `ItemResource::of(stack)` (`content/resource.rs:148`) + `ItemResource::component(&ComponentId)` (`:173`) on `event.stack`; proven in game by the component-bearing item syntax (the command only parses because the type is registered) |
| `direction` option | `blocked(no-placement-state-query)` | the clicked state is copied; no `getStateForPlacement` query at the pin (`block_transform` is tool-only, slice 3) |
| component **write** side (options screen/keybinds) | `blocked(no-client-to-server-action)` | no keybind→server action path at the pin (ARCHITECTURE §3 gap row) |

Upstream semantics re-derived (`StickOptions.java:113-150`, `ActionConstruction.java:40-121`,
`SupplierInventory.java:45-66`): `matchBlocks` exact = same block, similar = similar group, any =
both non-air; `testLock` gates the starting face (side faces need horizontal/vertical, floor and
ceiling need northsouth/eastwest) and the neighbour pushes (locked axis only; nolock pushes every
axis plus diagonals); `getSupply` extends the clicked item by its similar set for every mode but
exact. The port's `face_allowed`/`plane_offsets_locked`/`support_matches`/`pool_order` mirror each
rule.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `Match`/`Lock` enums (`from_name`, upstream defaults similar/nolock), `PlanOptions`, `face_allowed`, `support_matches(match_mode, …)`, match-aware `pool_order`, `plane_offsets_locked`; `plan` takes `PlanOptions`; 6 new tests (TDD red first: `E0422/E0433` undeclared `Lock`, `E0061 plan` arity — `sdk-test-red-options.log`) |
| `src/support.rs` | `MATCH_COMPONENT`/`LOCK_COMPONENT`, `declare_components`, `option_text`/`match_option`/`lock_option` (absent or unparsable value → upstream default), options threaded into the supply pool and `plan` |
| `src/lib.rs` | `Hooks::component_types` → `support::declare_components` |
| `tools/e2e.sh` | phase 12a (exact draws no similar supply: plain 3 grass vs exact 0, grass untouched), 12b (exact grows over no similar support: plain dirt vs exact air behind grass; centre placed), 12c (vertical lock fills only the column: plain off-column 2 vs 0, above/below placed) + one guarded `ctl screenshot`, 12d (northsouth lock on a south face places 0, pays 0); `SELFTEST=options`; header + PASS line |
| `horizon-mod.toml`, `Cargo.toml` | version 0.2.11 |

### Ladder + package

Local crate: **33 passed** (27 baseline + 6 new), clippy `-D warnings` 0, `fmt --check`
clean (`sdk-test-slice8.log`, `sdk-clippy-slice8.log`, `sdk-fmt-slice8.log`). Package:
`rm -f Cargo.lock`, `cargo horizon-mod build` twice (second from a deleted `target/horizon-mod`),
`cmp` byte-identical — `constructionstick.hmod` **104,638 B**, SHA-256
`e93cc3c3a2311b9be7c7849a56bf9f388659b8bb1b4f88d185e402744d6e4b52`, version inside 0.2.11,
`[native] horizon = 7ec3f5b…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`;
`verify-sdk-package.py` **1/1** (`sdk-check-slice8.log`, `sdk-fits-slice8.log`,
`sdk-package-gate-slice8.log`).

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full` (GH primary, core 94% → 92%; no override).

- **Red (hosted): run 49889142688 failure** on `2482153` (branch head before the fix). Ladder
  green (`33 passed`), e2e failed phase 12b: `exact stick: cell behind grass_block support:
  minecraft:air; clicked column: minecraft:air` → `FAIL: the exact stick placed nothing at the
  clicked column`. Cause was the harness, not the port: `option_stick` clears the inventory, so
  the exact stick had no dirt to place. Fixed by re-supplying the clicked item after
  `option_stick` (branch diff `2482153..839aa86`).
- **Green: run 49902304643 success** on `839aa86` (19m50s; ladder 2m12s, e2e 5m34s). Ladder
  `test result: ok. 33 passed; 0 failed` + `EXIT:0`. In-game phase 12, verbatim: 12a
  `plain stick (similar): plane grass_block: 3` → `exact stick: plane grass_block: 0;
  grass_block after: 3`; 12b `plain stick: cell behind grass_block support: minecraft:dirt` →
  `exact stick: cell behind grass_block support: minecraft:air; clicked column:
  minecraft:dirt`; 12c `plain stick: off-column placed: 2` → `lock=vertical: placed 3,
  off-column: 0, above: minecraft:stone, below: minecraft:stone`; 12d `lock=northsouth on a
  south face: plane before 0, after 0; stone after: 64`; `PASS` + `EXIT:0`. All phases 1-11
  green in the same run.
- **Inverted SELFTEST=1: `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`** in the
  same run (`e2e-selftest.log`).
- **Inverted `SELFTEST=options` leg: `FAIL: the exact-match stick placed 0 grass_block, expected 3 (no similar supply)` + `EXIT:1`** (run 49907865461 on `dcf7fa8` = `839aa86` + a branch-only workflow edit pointing the selftest step at `options`; that run's default leg was `PASS` + `EXIT:0` again, ladder `33 passed`).

Visual: screenshots read-open 1 frame(s), sha256 069bc4b8f5853cb10b2b42af7701820795257b00aee9f2b58dca52b00f2b54ea, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Mirrors: `../_shared/evidence/github-actions-probes/constructionstick/run-49902304643/`;
hosted logs also copied to `../_shared/evidence/constructionstick-e2e/e2e-hosted-49902304643*.log`.
The screenshot verdict text is `../_shared/evidence/constructionstick-topup/visual-49902304643.txt`
(the PNG itself was read-open and deleted; never committed upstream).

### Coverage

| family (in the jar) | status |
|---|---|
| per-stack option components, read side (`match`, `lock`) | **tested** (0.2.11) — phases 12a-12d; `SELFTEST=options` inverts 12a/12b |
| `direction` option | `blocked(no-placement-state-query)` (0.2.11 re-gate) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (0.2.11 re-gate) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.11)

> **Construction Sticks 0.2.11 — the stick's own option components are read.** A stick stack
> carrying `constructionstick:match` (`exact`/`similar`/`any`) now selects which supports count
> and whether the supply pool extends to similar items, and `constructionstick:lock`
> (`nolock`/`horizontal`/`vertical`/`northsouth`/`eastwest`) restricts which in-plane axis the
> fill grows along and can refuse the clicked face outright. Both component types are declared
> before content loads, and a value the option does not have falls back to upstream's default.
> Proven in game on the same wall with the same click, only the component differing: the exact
> stick drew no similar supply where the plain stick placed 3, grew over no similar support
> (cell behind grass stays air) while still filling the clicked column, the vertical lock
> filled only the vertical column (0 off-column vs the plain stick's 2), and a northsouth lock
> on a south face placed and paid nothing. `direction` and the component write side stay
> blocked at this pin (no placement-state query, no client→server action).


## Slice 9 — the `replace` option, read side (0.2.12, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py` → `registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is 0.2.10; **PR #2683 "Update constructionstick 0.2.11" is OPEN**
(not merged, `mergedAt: null`), no other constructionstick PR → next patch **0.2.12** is unused.
Manifest already at `7ec3f5b`; delivered package re-measured 104,638 B `e93cc3c3…` (0.2.11).
Gate log: `../_shared/evidence/constructionstick-topup/gate-slice9.log`.

Scoped goal (previous `## Next slice`, verbatim): "**`replace` option (read side)** … Add
`constructionstick:replace` to `declare_components`, read it per use … and thread it into
`LevelWorld::can_place`, so a `replace=false` stick refuses a non-air replaceable cell while
the plain stick fills it. … Proof: on a wall with a snow-layer cell, the plain stick fills it
and a `replace="false"` stick leaves `minecraft:snow` there (placing nothing there, paying
nothing for it), with `SELFTEST=replace` inverting the snow-cell expectation."

### Per-part re-gate at `7ec3f5b` (`regate-slice9.log`)

Jar inventory re-derived from `ConstructionSticks-1.21.1-1.5.0.jar` (278 entries, 92 data,
13 png): `basics/option/StickOptions.class` (with the `LOCK`/`DIRECTION`/`MATCH` inner enums),
`OptionBoolean.class` and `registry/ModDataComponents.class` carry the `replace`/`REPLACE`
strings; the analysis clone at `a31daed…` has
`replace = new OptionBoolean(stickStack, ModDataComponents.REPLACE.get(), "replace", true)`
(`StickOptions.java:118`) and `isPositionPlaceable` refusing a non-air target unless
`replace && state.canBeReplaced(...)` (`StickUtil.java:242-253`).

| part | verdict | cite |
|---|---|---|
| component-type registration | **landed** | `hook:component_types`, `ComponentTypesEvent.types` (sdk `generated/mod_api_generated.rs:12370`), already used by `match`/`lock` |
| boolean component read | **landed, as `Tag::Byte`** | the pin's `Tag` is plain NBT and has **no `Bool`** (`horizon-core/src/nbt.rs:68-82`); SNBT `true`/`false` parse to `Tag::Byte(1)`/`Tag::Byte(0)` (`nbt_snbt.rs:938-941`); component values are "persistent, arbitrary NBT" (`horizon-client/src/crafting/ingredient/components.rs:68`) and `ItemResource::component` returns the patch's NBT (`content/resource.rs:173`) |
| the replaceable query | **landed (already in use)** | `BlockStates::replaceable` (`block/block_states.rs:119`) |
| `direction` option | `blocked(no-placement-state-query)` | the clicked state is copied; no `getStateForPlacement` query (`block_transform` is tool-only) |
| component **write** side (options screen/keybinds) | `blocked(no-client-to-server-action)` | no keybind→server action path at the pin (ARCHITECTURE §3 gap row) |

Behaviour: a stack's `constructionstick:replace` (NBT byte; absent or unparsable → upstream's
default `true`) decides whether a planned cell that is not air but is replaceable may be
filled. Air is always allowed; an occupied cell never. The rule lives in
`runtime::may_fill(Replace, Cell)`; the glue classifies the cell from the existing state.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `Replace` (`On` default / `Off`, `from_value`), `Cell` (`Air`/`Replaceable`/`Occupied`) and `may_fill`; 2 new tests (TDD red first: `E0433 cannot find type Cell` — `sdk-test-red-replace.log`) |
| `src/support.rs` | `REPLACE_COMPONENT`, declared in `declare_components`; `option_bool` matches `Tag::Byte`; `replace_option`; `LevelWorld::replace` and `can_place` = `may_fill(...) && !obstructed` |
| `tools/e2e.sh` | phase 13a (default stick fills a snow layer), 13b (`replace=false` leaves the snow, places 0, pays 0), 13c (the same stick still fills an air plane), one guarded `ctl screenshot`, `SELFTEST=replace`; header + PASS line |
| `horizon-mod.toml`, `Cargo.toml` | version 0.2.12 |

### Ladder + package

Local crate: **35 passed** (33 baseline + 2 new), clippy `-D warnings` 0, `fmt --check`
clean (`sdk-test-slice9.log`, `sdk-clippy-slice9.log`). Package: `rm -f Cargo.lock`,
`cargo horizon-mod build` twice (second from a deleted `target/horizon-mod`), `cmp`
byte-identical — `constructionstick.hmod` **105,704 B**, SHA-256
`59b6507645b2887242228785b54e930ad2457a350ea0120347dd6442ddacce95`, version inside
0.2.12, `[native] horizon = 7ec3f5b…`; `check` exit 0; `fits --build 7ec3f5b` →
`7ec3f5b  made for`; `verify-sdk-package.py` **1/1**.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full run=49922801313` (GH primary; no override).

- **Default run 49922801313 success**: ladder `test result: ok. 35 passed; 0 failed` +
  `EXIT:0`; e2e phase 13a `plain stick: snow cell after: minecraft:stone; plane stone: 3`,
  13b `replace=false stick: snow cell after: minecraft:snow; plane stone: 0; stone after: 64`,
  13c `replace=false stick on air: placed 3, expected 3`; `PASS` + `EXIT:0`; inverted
  `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=replace` run 49924270230 success** (branch-only workflow edit selecting the
  replace inversion, exact slice bytes unchanged): the held stack reads
  `{components: {"constructionstick:replace": 0b}, count: 1, id: "constructionstick:wooden_stick"}`
  (the boolean component round-trips), and the inverted leg fails exactly as required:
  `FAIL: the replace=false stick left minecraft:snow in the snow cell, expected minecraft:stone (the replace option)`
  + `EXIT:1`; that run's default leg is `PASS` + `EXIT:0` again, ladder 35 passed.

Visual: screenshots read-open 4 frame(s), sha256 49c5c48d37b17bda193141c8a02dc49d2337c382772f59356481b4b23f9b75aa, 2515b838e243f174d8ea84d51b337dbd73838e6e7ed8c945234a754d9fca1f2e, 939bcc6542f1a0430e05395e1f63bab7290d6bbee87ea7d9a6e62c6e7d0464d7, a61a6895d047a22a0fda055f1a3119e4299a487e82ade0b83c8d20ce573703a2, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

The frame verdicts are text in `../_shared/evidence/constructionstick-topup/visual-49922801313.txt`
and `visual-49924270230.txt` (each PNG was read-open, then deleted; never committed).
Mirrors: `../_shared/evidence/github-actions-probes/constructionstick/run-49922801313/` and
`run-49924270230/`; the e2e logs copied to
`../_shared/evidence/constructionstick-e2e/e2e-hosted-49922801313*.log` and
`e2e-hosted-49924270230*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| `replace` option, read side | **tested** (0.2.12) — phases 13a-13c; `SELFTEST=replace` inverts 13b |
| `direction` option | `blocked(no-placement-state-query)` (re-gated) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (re-gated) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.12)

> **Construction Sticks 0.2.12 — the `replace` option is read.** A stick stack carrying
> `constructionstick:replace` (boolean, default `true`) now decides whether a planned cell
> that is not air but replaceable may be filled: with the option off only air is filled
> (upstream `StickUtil.isPositionPlaceable`). The component is declared before content loads
> and read per use; SNBT booleans are NBT bytes on this pin (`Tag` has no bool), and an
> absent or unparsable value falls back to upstream's default. Proven in game: the default
> stick filled a snow layer, while a `replace=false` stick left the snow, placed nothing and
> paid nothing, yet still filled an air plane. `direction` and the component write side stay
> blocked at this pin (no placement-state query, no client→server action).

## Slice 10 — the `random` option, read side (0.2.13, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py` → `registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.10**; **PR #2683 "Update constructionstick 0.2.12" is OPEN**
(`mergedAt: null`; it carries 0.2.11 and 0.2.12), no other constructionstick PR, and the author
repo has no 0.2.13 release → **0.2.13 unused**. Manifest already at `7ec3f5b`; delivered package
re-measured 105,704 B `59b65076…` (0.2.12). Gate log: `../_shared/evidence/constructionstick-topup/gate-slice10.log`.

Scoped goal (previous `## Next slice`, verbatim): "**`random` option (read side)** … when on,
the supply sources are every `BlockItem` in the hotbar + off hand (weighted random draw), not
the clicked item plus its similar set. … Proof: a stone wall with only dirt held (and the stick)
in the hotbar places dirt with `random=true` while the plain stick places nothing;
`SELFTEST=random` inverts it. Re-gate first what the pin exposes for a weighted random draw
(a roll source) and record the deviation if the port can only take a deterministic source."

### Per-part re-gate at `7ec3f5b` (`regate-slice10.log`)

| part | verdict | cite |
|---|---|---|
| component-type registration | **landed (in use)** | `hook:component_types`; `ComponentTypesEvent.types`; `Hooks::component_types` → `support::declare_components` |
| boolean component read | **landed (slice 9 helper)** | `ItemResource::of(stack)` + `ItemResource::component(&ComponentId)`; SNBT booleans are `Tag::Byte` |
| **roll source** | **LANDED** — not a deterministic-only port | `LevelRef::random(host) -> Option<LegacyRandom>` ("the random of the server level … draw with `LevelRef::with_random`, which stores the stream back") and `LevelRef::set_random(host, random) -> bool` (sdk `generated/mod_api_generated_host.rs:2223-2228`, `:2988-2990`); `LegacyRandom: RandomSource::next_int_bound` (`horizon-core/src/random.rs:112,216`). `ServerHost` is not itself a `LevelRandomHost`, so the glue reads/draws/stores through the `LevelRef` |
| hotbar + off-hand block items | **landed (in use)** | `PlayerRef::inventory_slots` (slots 0..8 hotbar, 40 off hand); `HostItems::item_block` |
| `direction` option | `blocked(no-placement-state-query)` | clicked state copied; no `getStateForPlacement` query |
| component **write** side | `blocked(no-client-to-server-action)` | no keybind→server action at the pin |

Upstream semantics re-derived: `StickOptions.java:122` (`random` default `false`),
`SupplierRandom.java:18-28` (pool = every `BlockItem` in `getHotbarWithOffhand`, ignoring the
clicked item and the off-hand override), `RandomPool.java:33-50` (`addWithWeight(element, 1)`;
the pool resets per `getPlaceSnapshot` cell), `SupplierInventory.java:67-73` (a source needs
count > 0; counts cover the whole inventory). So one cell draws **uniformly among distinct
live sources**, not by stack count.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `random_pool_draw(remaining, roll)` — uniform over distinct live sources (upstream `RandomPool` weight 1); 1 new test (TDD red first: `E0425 cannot find function 'random_pool_draw'` ×4) |
| `src/support.rs` | `RANDOM_COMPONENT` declared in `declare_components`; `random_option` (`option_bool`, default `false`); `random_draw` (level random through `LevelRef::random`/`set_random`, first live source when the level random is unavailable); the random pool built from hotbar+off-hand `BlockItem`s at their default state; per-cell draw with retry on a refused placement; the creative path still decrements the drawn source (upstream decrements its counts independently of payment) |
| `src/lib.rs` | component doc line includes `replace`/`random` |
| `tools/e2e.sh` | phase 14a (plain stick, only dirt held on a stone wall: 0 placed, dirt untouched), 14b (`random=true` places 3 dirt and pays them), one guarded `ctl screenshot`, `SELFTEST=random`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README option list; version 0.2.13 |

### Ladder + package

Local crate: **36 passed** (35 baseline + 1 new), clippy `-D warnings` 0, `fmt --check` clean
(`sdk-test-slice10.log`, `sdk-clippy-slice10.log`, `sdk-fmt-slice10.log`). Package:
`rm -f Cargo.lock`, `cargo horizon-mod build` twice (the second from a deleted
`target/horizon-mod`), `cmp` byte-identical — `constructionstick.hmod` **107,654 B**, SHA-256
`8c389cfd4349a09bcd7152740c0edd186cd05437adc5ab5eb72d9b7295577d0d`, version inside 0.2.13,
`[native] horizon = 7ec3f5b…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`;
`verify-sdk-package.py` **1/1**. (The first package, 107,559 B `ee62e7ae…`, was built before the
README's option list was extended; the final rebuild from the finished tree is the delivered one,
and its code bytes are unchanged - `runtime.rs` `b8cfd3ee…` packed and in the tree.)

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full` (GH primary, core 85%; no override).

- **Default run 49938245088 success** (push-triggered at prepare's head `7f7627c`; dispatch
  reused it): ladder `test result: ok. 36 passed; 0 failed` + `EXIT:0` (unit/clippy/fmt);
  14a `plain stick: plane stone 0 -> 0; dirt 3 -> 3`; 14b held stack
  `{components: {"constructionstick:random": 1b}, count: 1, id: "constructionstick:wooden_stick"}`,
  `random stick: plane dirt placed: 3; dirt 3 -> 0`; `PASS` + `EXIT:0`; inverted `SELFTEST=1`
  → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=random` run 49943502956 success** (branch-only workflow edit selecting the
  inversion at head `80a49d2`; source bytes unchanged, `git show` touches only
  `.github/workflows/test-pipeline.yml`): default leg `PASS` + `EXIT:0` again, ladder 36, and
  the inverted leg fails exactly as required:
  `FAIL: the random stick placed 3 dirt blocks, expected 0 (the random supply pool)` + `EXIT:1`.

Visual: headless (this session cannot render image content), no frames read, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

The three frames of each run were mirrored (`options-random.png`, `options-replace-off.png`,
`options-vertical-column.png`), their sha256 recorded as text in
`../_shared/evidence/constructionstick-topup/visual-49938245088.txt` and
`visual-49943502956.txt`, and the PNGs deleted locally; the session cannot view image content,
so no verdict is claimed and a vision-capable re-check from the run artifacts is the honest
follow-up. Mirrors: `../_shared/evidence/github-actions-probes/constructionstick/run-49938245088/`
and `run-49943502956/`; hosted logs copied to
`../_shared/evidence/constructionstick-e2e/e2e-hosted-49938245088*.log` and
`e2e-hosted-49943502956*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| `random` option, read side | **tested** (0.2.13) — phase 14a/14b; `SELFTEST=random` inverts 14b |
| `direction` option | `blocked(no-placement-state-query)` (re-gated) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (re-gated) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.13)

> **Construction Sticks 0.2.13 — the `random` option is read.** A stick stack carrying
> `constructionstick:random` (boolean, default `false`) now draws its supply from every block
> item in the hotbar and off hand instead of the clicked item plus its similar set (upstream
> `SupplierRandom` + `RandomPool`): one cell picks uniformly among the distinct sources that
> still hold items, from the level's own random stream, and pays the picked item. Proven in
> game: with only dirt held on a stone wall the plain stick places nothing, while a
> `random=true` stick places 3 dirt and pays 3 (`SELFTEST=random` inverts the assertion).
> `direction` and the component write side stay blocked at this pin.

## Slice 11 — the `upgrades` option read side and the destruction action (0.2.14, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py` → `registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.10** (`3d5eb1da…`); **PR #2683 "Update constructionstick 0.2.13"
is OPEN** (`mergedAt: null`, head `submit/constructionstick-0.2.11` @ `f112cc21…`, carrying 0.2.11 +
0.2.12 + 0.2.13), no other constructionstick PR, and the author repo's newest release is
`constructionstick-0.2.13` → **0.2.14 unused**. Manifest already at `7ec3f5b`; delivered package
re-measured 107,654 B `8c389cfd…` (0.2.13). Gate log:
`../_shared/evidence/constructionstick-topup/gate-slice11.log`.

Scoped goal (previous `## Next slice`, verbatim): "**`upgrades` option read side + the destruction
action (first mode)** … read the stick's `constructionstick:upgrades` component … and implement
upstream's destruction action (`ActionDestruction`: remove matching blocks on the clicked plane,
void them). Re-gate first: the `upgrades` component read (list NBT through
`ItemResource::component`), the block-removal path (`LevelRef::set_block` to air, already in use),
and the line-of-sight/permeability check (record `blocked(<symbol>)` if the pin has no raycast
query). …"

### Per-part re-gate at `7ec3f5b` (`regate-slice11.log`)

| part | verdict | cite |
|---|---|---|
| `upgrades` component read | **landed** | `ItemResource::of(stack)` + `ItemResource::component(&ComponentId)` return arbitrary NBT (`content/resource.rs:148,173`); `Tag::List`/`Tag::String` exist (`horizon-core/src/nbt.rs:68-82`); the same read backs `match`/`lock`/`replace`/`random` |
| block-removal path | **landed (in use)** | `LevelRef::set_block(host, pos, state, flags)` (the rollback already uses it); `NEIGHBORS \| CLIENTS` = upstream `removeBlock(pos, false)` flags 3 |
| line-of-sight / permeability | **LANDED — no `blocked(<symbol>)`** | `LevelRef::line_of_sight(host, from, to)` exists (`host/levels.rs:791`) **and** upstream's exact check: `LevelRef::block_shape(host, state, pos, BlockShapeKind::Collision)` (`levels.rs:560`; `BlockShapeKind::Collision` = `BlockState.getCollisionShape`, `block/types.rs:234-238`). The port uses the exact rule (air or empty collision shape), as `StickUtil.isBlockPermeable` does |
| removable checks | **landed** | `BlockStates::destroy_speed(state)` (`block_states.rs:125`, "-1 for a block that can't be broken"), `BlockEntitiesHost::block_entity(level, pos)` (`host/block_entities.rs:11`), `PlayerRef::may_interact` (already in `may_write`) |
| smithing application (write side) | **not this slice; old block text stale** | `hook:prepare_smithing` IS stamped at this pin (`hooks/prepare_smithing.rs`; `generated/mod_api_generated.rs:1191`), so the older `blocked(no-smithing-result-components)` no longer holds. The custom `constructionstick:smithing_upgrade` recipe type has no serializer at 26.3 (its family was removed in slice 2 after the load crash), and this slice is read-side only: the component is set by command like the other options |
| `direction` / component write side | unchanged | `blocked(no-placement-state-query)` / `blocked(no-client-to-server-action)` |

Upstream semantics re-derived (`ActionDestruction.java:24-133`, `StickUtil.java:255-278`,
`DestroySnapshot.java`, `StickUpgradesSelectable.java`): the anchor is the **clicked block**
itself; the plane grows with the same lock gate and offsets as construction; a candidate is
skipped unless the block on the player's side (`pos + face.normal`) is permeable (`isEmptyBlock ||
collisionShape.isEmpty()`); it must match the clicked block under the `match` option, be
unvisited, and be removable (in world, `mayInteract`, and for survival destroy speed > -1 with
no block entity); a skipped cell never forwards the flood fill; the limit is
`min(remaining durability, the tier's destruction limit)` and removal is `level.removeBlock(pos,
false)` (void, no loot), one durability per removed block in survival.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `Stick.destruction` (1/3/9/25/81), `DEFAULT_UPGRADE`/`DESTRUCTION_UPGRADE`, `StickAction` + `action_of` (first list entry is the selected upgrade), `destroy_limit`, `DestroyWorld` + `destroy_plan` (upstream's BFS, sight line, match, removable); 6 new tests (TDD red first: `E0425 action_of/destroy_limit/destroy_plan/DEFAULT_UPGRADE/DESTRUCTION_UPGRADE`, `E0433 StickAction`, `E0405 DestroyWorld` — `sdk-test-red-destruction.log`) |
| `src/support.rs` | `UPGRADES_COMPONENT` declared in `declare_components`; `upgrades_option` reads the id list; `DestructionWorld` (`permeable` = air or empty `BlockShapeKind::Collision` shape; `removable` = `may_interact` + destroy speed > -1 + no block entity, creative skips the last two); `destroy_on_block` (air write, no loot, wear per removed block, consumes the click only if something was removed); `use_on_block` branches on the action before any supply work |
| `src/lib.rs` | the `component_types` doc line includes `upgrades` |
| `tools/e2e.sh` | phase 15a (no-upgrade copper stick: wall 15 -> 15) and 15b (destruction upgrade: wall 15 -> 12, no supply, no payment, no item entity, damage 3), `wall_stone`, one guarded `ctl screenshot`, `SELFTEST=destruction`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README option list + "not ported" list; manifest description; version 0.2.14 |

Deviation recorded: upstream models upgrades as one presence component per template plus
`constructionstick:selected`; the port carries one ordered `constructionstick:upgrades` list whose
first entry is selected (the write side is blocked at this pin, so the layout is internal). The
`match` option applies to destruction as upstream. No BreakEvent is posted (the pin exposes no
cancelable break event for mods) and no range limit (100, x/z) is applied, as in the placement path.

### Ladder + package

Local crate: **42 passed** (36 baseline + 6 new), clippy `-D warnings` 0, `fmt --check` clean
(`sdk-test-slice11.log`, `sdk-clippy-slice11.log`, `sdk-fmt-slice11.log`). Package:
`rm -f Cargo.lock`, `cargo horizon-mod build` twice (the second from a deleted
`target/horizon-mod`), `cmp` byte-identical — `constructionstick.hmod` **111,732 B**, SHA-256
`7772c7956061654f53fe9ee05f807a862cb5b44e684ad225240e52fefa215178`, version inside 0.2.14,
`[native] horizon = 7ec3f5b…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`;
`verify-sdk-package.py` **1/1**.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full` (GH primary, core 83%; no override). The
GitHub REST read was secondary-rate-limited at first (a documented observation delay, not a run
failure); the run id was read through GraphQL while it ran.

- **Default run 49949507002 success** (push-triggered at prepare's head `7a91a35`; no dispatch
  needed): ladder `test result: ok. 42 passed; 0 failed` + `EXIT:0`; phase 15a
  `no-upgrade stick: wall stone 15 -> 15`; 15b `destruction stick: wall stone 15 -> 12; item
  entities 0 -> 0; stone held 0 -> 0; damage 3`; `PASS` + `EXIT:0`; inverted `SELFTEST=1` →
  `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=destruction` run 49952653459 success** (branch-only workflow edit at `474ff7b`
  selecting the inversion; `git show` touches only `.github/workflows/test-pipeline.yml`): the
  default leg is `PASS` + `EXIT:0` again with ladder 42, and the inverted leg fails exactly as
  required: `FAIL: the destruction stick removed 3 wall block(s), expected 0` + `EXIT:1`.

Visual: headless (this session cannot render image content), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

The four frames of each run were mirrored with sha256 hashes recorded as text in
`../_shared/evidence/constructionstick-topup/visual-49949507002.txt` and
`visual-49952653459.txt`, then the PNGs were deleted locally (never committed). This session
cannot render image content, so no verdict is claimed and a vision-capable re-check from the run
artifacts is the honest follow-up. Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-49949507002/` and
`run-49952653459/`; the e2e logs are copied to
`../_shared/evidence/constructionstick-e2e/e2e-hosted-49949507002-*.log` and
`e2e-hosted-49952653459-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| `upgrades` option, read side | **tested** (0.2.14) — phase 15a/15b: the same copper stick with and without `constructionstick:upgrades` |
| destruction mode (first action) | **tested** (0.2.14) — 15b removes 3 plane blocks (the copper limit), voids them, pays no item, wears 3; `SELFTEST=destruction` inverts 15b |
| angel / replacement modes | `not ported` — the next actions (angel needs the far-side step, replacement the off-hand block + an item drop) |
| upgrade templates' application (smithing) | `not ported` this slice — `prepare_smithing` is stamped at the pin, but the custom `smithing_upgrade` recipe serializer is not registered at 26.3 (slice 2) |
| `direction` option | `blocked(no-placement-state-query)` (re-gated) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (re-gated) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.14)

> **Construction Sticks 0.2.14 — the upgrades list is read and the destruction action runs.** A
> stick carrying `constructionstick:upgrades` with `constructionstick:destruction` first removes
> matching blocks of the clicked plane instead of placing into it (upstream
> `ActionDestruction`): the clicked block anchors the plane, each cell needs a clear sight line
> through the clicked face, a matching support and a removable block (destroy speed > -1, no
> block entity, `mayInteract`), the tier's destruction limit (1/3/9/25/81) and the remaining
> durability cap it, and the blocks are voided (no drops) with one durability per block. Proven in
> game: a copper destruction stick removed 3 wall blocks with no supply, paid no item, dropped no
> item entity and carried damage 3, while the same stick without the upgrade left the wall whole
> (`SELFTEST=destruction` inverts the assertion).

## Slice 12 — the angel action (second mode) (0.2.15, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py` → `registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.10** (last verified read; this session's REST read of
`mods/constructionstick.toml` hit a secondary rate limit, 403 — an observation delay, not a
failure); **PR #2683 "Update constructionstick 0.2.14" is OPEN** (`mergedAt: null`, head
`submit/constructionstick-0.2.11`, carrying 0.2.11–0.2.14), no other constructionstick PR,
and the author repo's newest release is `constructionstick-0.2.14` → **0.2.15 unused**.
Manifest already at `7ec3f5b`; delivered package re-measured 111,732 B `7772c795…` (0.2.14).
Gate log: `../_shared/evidence/constructionstick-topup/gate-slice12.log`.

Scoped goal (previous `## Next slice`, verbatim): "**The angel action (second mode)** — from
the coverage row "angel / replacement modes | `not ported`". The `upgrades` read side now
exists, so: read `constructionstick:angel` first in the list and implement upstream's
`ActionAngel` block path (`ActionAngel.java:31-49`): step **opposite** the clicked face from
the clicked block up to the tier's angel range (1/2/4/8/16), taking the first position a
placement can be built for (the far side of the wall the player is looking at), one block per
use, with the existing supply/limit/wear path."

### Per-part re-gate at `7ec3f5b` (`regate-slice12.log`)

| part | verdict | cite |
|---|---|---|
| far-cell placement | **landed (in use)** | `PlayerRef::place_block` (`generated/mod_api_generated_host.rs:5535`, `Result<(), PlayerWorldRefusal>`) — the same call `place()` already uses for every construction cell |
| supply pool for the clicked item | **landed (in use)** | the existing `pool_order`/`count_items`/`take_items` path; the angel reuses it unchanged |
| `permeable` | **landed, deliberately not reused** | `LevelRef::block_shape` + `BlockShapeKind::Collision` (the destruction path's sight line) exists, but upstream's angel applies **no** sight line: it steps *through* the wall, which is the point of the action |
| angel range | **a tier constant** | 1/2/4/8/16 (`ConstructionConfig`), carried in `Stick.angel`; no host call |
| step cap | **pure** | `min(remaining durability, angel range)` (upstream `StickJob.getSnapshots`: `Math.min(stickItem.remainingDurability(stick), stickAction.getLimit(stick))`) → `runtime::angel_steps` |
| write permission of a step | **landed (in use)** | `may_write` (`may_use_item_at` `:4705`, `may_interact` `:4712`, world border) is applied inside the walk, as upstream's `isPositionPlaceable` → `isPositionModifiable` does |

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `Stick.angel` (1/2/4/8/16), `ANGEL_UPGRADE`, `StickAction::Angel` + its `action_of` arm, `angel_steps`, `angel_target` (the opposite-face walk taking the first placeable cell); 3 new tests (TDD red first: `E0425 ANGEL_UPGRADE/angel_steps/angel_target`, `E0560 Stick.angel`, `E0599 StickAction::Angel` — `sdk-test-red-angel.log`) |
| `src/support.rs` | `AngelWorld` (the walk's world: `can_place` plus the placement's `may_write`); the angel branch in `use_on_block` after the supply pool is built (one cell, one payment, one wear); `place` now returns how many blocks it placed so the angel consumes the click only when the snapshot executed (upstream `doIt`) |
| `tools/e2e.sh` | phase 16a (plain baseline: south plane 3, far cell air) / 16b (angel stick: far cell stone, plane 0, one stone paid, damage 1), one guarded `ctl screenshot`, `SELFTEST=angel`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README "not ported" list; manifest description; version 0.2.15 |

### Ladder + package

Local crate: **45 passed** (42 baseline + 3 new), clippy `-D warnings` 0, `fmt --check`
clean (`sdk-test-angel.log`, `sdk-clippy-angel.log`, `sdk-fmt-angel.log`). Package:
`rm -f Cargo.lock`, `cargo horizon-mod build` twice (the second from a deleted
`target/horizon-mod`), `cmp` byte-identical — `constructionstick.hmod` **113,223 B**,
SHA-256 `9a285a2c0b08375f1b0d3e2328d030d9467ec95b7d469de8f9ca4606c152b05b`, version inside
0.2.15, `[native] horizon = 7ec3f5b…`; `check` exit 0; `fits --build 7ec3f5b` →
`7ec3f5b  made for`; `verify-sdk-package.py` **1/1**.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full` (GH primary, core 90%; no override).

- **Default run 49958139377 success** (push-triggered at prepare's head `aa271ca`): ladder
  `test result: ok. 45 passed; 0 failed` + `EXIT:0`; phase 16a
  `plain stick: plane stone 0 -> 3; far cell (north): minecraft:air`; 16b
  `angel stick: far cell (north) minecraft:air -> minecraft:stone; plane stone 0 -> 0; stone 64 -> 63; damage 1`;
  `PASS` + `EXIT:0`; inverted `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=angel` run 49961187758 success** (branch-only workflow edit at `2f15763`
  selecting the inversion; `git show` touches only `.github/workflows/test-pipeline.yml`):
  the default leg is `PASS` + `EXIT:0` again with ladder 45, and the inverted leg fails
  exactly as required:
  `FAIL: the angel stick left minecraft:stone in the far cell (north), expected minecraft:air`
  + `EXIT:1`.

Visual: screenshots read-open 10 frame(s), sha256 ea20718ee93baacef5d9c4fb996b7c97476e80a43cfa2e61225ea25d69b257e6, 905d43e4336ed66076122105dd19ca0b9e076ce3a646012e2c5c016c331609ee, 1604208ebf2f3b3314a009c7faaa661bd2d11c8226f08ab5d97afd191cb43be8, c189d087002e92d6956063d95775975e9bd6d0c643258723fb37c7e43fea4c2a, 28ddc9a3083e30b08d449146fca372d148c04ae142527b698cf5c3fe428df23d, 3239ad475b767703dcdb8673415ba99f58485da01370805deeb7b8af5a044805, 29c66ae2f970f4fbdbcc03d66449971c6e22134fa969974040c4e1d70000953f, fc2cc187807c13495099bfcce3642223b3e3b5cccedb6cf82f16c476e5762730, 0498382b0fc6ae86fa27e393640154511782528b1f0c770abbc676214e3975b4, bcfeae3842eb77a38ad49d6f36604ba33d9b5430e48386815c19960c686af725, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

The verdicts are text in `../_shared/evidence/constructionstick-topup/visual-49958139377.txt`
and `visual-49961187758.txt` (each PNG was read-open, then deleted; never committed). The
angel frame shows the wall from the south with the HUD: the far cell is behind the wall and
not visible from that vantage, so the far-cell verdict rests on the ctl assertion. Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-49958139377/` and
`run-49961187758/`; hosted logs copied to `../_shared/evidence/constructionstick/` (the
`check-e2e-logs.py` scan path).

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| angel action, block path (far-side placement) | **tested** (0.2.15) — phase 16a/16b; `SELFTEST=angel` inverts 16b |
| angel action, air path (`getSnapshotsFromAir`) | `not ported` — the port attaches only `use_on` (a block click); the air click is `use_item` and needs the player's look vector and a fall-distance read (re-gate before deciding) |
| replacement mode | `not ported` (unchanged) |
| upgrade templates' application (smithing) | `not ported` (unchanged; the custom serializer is not registered at 26.3) |
| `direction` option | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.15)

> **Construction Sticks 0.2.15 — the angel action runs.** A stick carrying
> `constructionstick:upgrades` with `constructionstick:angel` first now places one block on
> the far side of the row the player looks at (upstream `ActionAngel`): from the clicked
> block it steps opposite the clicked face up to the tier's angel range (1/2/4/8/16, capped
> by the remaining durability) and takes the first cell a placement can be built for, then
> pays one item from the ordinary supply pool and wears one durability. Proven in game on a
> 1-thick stone wall: the plain stick filled the clicked south plane and left the north cell
> air, while the angel stick placed exactly one stone on the north side, paid one stone and
> carried damage 1 (`SELFTEST=angel` inverts the far-cell assertion). The angel's air path,
> the replacement mode, the upgrade templates' application, the battery and the options
> screen/undo remain not ported.

## Next slice

**The replacement action (third mode)** — from the coverage row "replacement mode |
`not ported`". The `upgrades` read side and the plane walk now exist, so: read
`constructionstick:replacement` first in the list and implement upstream's `ActionReplace`
(`ActionReplace.java:24-126`): it requires a `BlockItem` in the off hand (the 0.2.8 read
side already classifies it), anchors on the clicked block, grows the same locked plane,
skips air and cells already holding the new block, requires each candidate to match the
clicked block under the `match` option and the clicked block not to be in
`#non_replaceable`, then swaps each matching block for the off-hand block's default state
and drops the old block. Re-gate first: the off-hand block state (landed, slice 5), the air
write + re-write path (`LevelRef::set_block`, in use), and the **item drop** for the
replaced block (record `blocked(<symbol>)` if the pin has no item-entity spawn; the 0.1.0
notes already list it as a gap). Proof in game: on a stone wall with dirt in the off hand,
a stick carrying `constructionstick:upgrades=["constructionstick:replacement"]` clicked on
the wall's south face turns the clicked cell and its plane neighbours into dirt (assert the
block id and that the stone was removed), while the plain stick places stone in front;
`SELFTEST=replacement` inverts the cell-id assertion. Tier fit: **logic** (the same
`use_on` path, no machines/deep surface). The angel's air path stays `not ported` (it needs
`use_item`, the look vector and a fall-distance read) and the smithing application stays
out of scope (the custom recipe serializer is not registered at 26.3).

## Slice 13 — the replacement action (third mode) (0.2.16, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py` → `registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.10**; **PR #2683 "Update constructionstick 0.2.15" is OPEN**
(`mergedAt: null`, head `submit/constructionstick-0.2.11` @ `e5b2cdf9…`), no other constructionstick
PR, and the author repo's newest release is `constructionstick-0.2.15` → **0.2.16 unused**.
Manifest already at `7ec3f5b`; delivered package re-measured 113,223 B `9a285a2c…` (0.2.15).
Gate log: `../_shared/evidence/constructionstick-topup/gate-slice13.log`.

**Brief discrepancy (recorded):** `var/migration/brief-slice-constructionstick-topup.md` still
describes the angel slice (0.2.15, already delivered). The dispatch message and this notes
tail's previous `## Next slice` both scope this slice to the replacement action; the artefact
(manifest + notes) wins.

Scoped goal (previous `## Next slice`, verbatim): "**The replacement action (third mode)** —
from the coverage row 'replacement mode | `not ported`'. … read
`constructionstick:replacement` first in the list and implement upstream's `ActionReplace`
(`ActionReplace.java:24-126`): it requires a `BlockItem` in the off hand …, anchors on the
clicked block, grows the same locked plane, skips air and cells already holding the new block,
requires each candidate to match the clicked block under the `match` option and the clicked
block not to be in `#non_replaceable`, then swaps each matching block for the off-hand block's
default state and drops the old block."

### Per-part re-gate at `7ec3f5b` (`regate-slice13.log`)

| part | verdict | cite |
|---|---|---|
| off-hand block state | **landed (in use)** | `host.item_block(off_item)` + `host.block_state_id(&block.id(host))` (the 0.2.8 classification) |
| air write + re-write path | **landed (in use)** | `LevelRef::set_block` (the destruction path and the rollback) |
| **item drop** for the replaced block | **LANDED** | `handle:LevelRef::spawn_item` in `surface.json` (`fn spawn_item(self, _: &mut dyn ServerHost, _: f64, _: f64, _: f64, _: ItemStack, _: u32) -> Result<Option<EntityRef>, StackWriteError>`; `spawn_item` is `new ItemEntity(level, x, y, z, stack)` with `ItemEntity.setPickupDelay`) |
| `#non_replaceable` tag | **landed** | `TagsHost::block_in_tag` (already used for `#non_placable`); the tag file is carried (`data/constructionstick/tags/block/non_replaceable.json`: `#c:relocation_not_supported` + `#constructionstick:non_placable`) |
| fluid check (`!state.getFluidState().isEmpty()`) | **landed** | `TagsHost::state_fluid_state(BlockState) -> Option<FluidState>` + `FluidState::is_empty` |
| `mayInteract` / destroy speed / block entity | **landed (in use)** | `PlayerRef::may_interact`, `BlockStates::destroy_speed`, `BlockEntitiesHost::block_entity` (the destruction path) |
| `match` option | **landed (0.2.11)** | `match_option` → `runtime::Match` |
| `direction` / component write side | unchanged `blocked` | `blocked(no-placement-state-query)` / `blocked(no-client-to-server-action)` |

Upstream semantics re-derived (`ActionReplace.java`, `ReplaceSnapshot.java`,
`StickUtil.replaceBlock`/`isBlockReplaceable`/`removeBlock`): the off hand must hold a
`BlockItem` (it is the new block **and** the payment; no off-hand block item → no snapshots);
the anchor is the clicked block itself; the lock gates the starting face and the growth axes
exactly like construction; a candidate is skipped when it is air or already the new block,
when it does not match the clicked block under `match`, when it was visited, or when it is not
replaceable (`isPositionModifiable` + not in `#non_replaceable` + no fluid + survival: destroy
speed > -1 and no block entity); the clicked block itself must not be in `#non_replaceable`;
a skipped cell never forwards. Each swap writes the new default state, pays one off-hand item
(a failed take restores the old block), drops the old block's item in survival, and wears one.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `REPLACEMENT_UPGRADE`, `StickAction::Replacement` + its `action_of` arm, `NON_REPLACEABLE_TAG`, `ReplaceWorld` + `replace_plan` (upstream's BFS over the clicked plane); 4 new tests (TDD red first: `E0425 REPLACEMENT_UPGRADE/replace_plan`, `E0405 ReplaceWorld` — `sdk-test-red-replacement.log`) |
| `src/support.rs` | `ReplacementWorld` (`replaceable` = mayInteract + tag + fluid + survival destroy speed/no BE); `replace_on_block` (off-hand BlockItem required, plan, per-cell `may_write`, place, pay, drop via `LevelRef::spawn_item` with pickup delay 10, wear, restore on payment failure); the branch in `use_on_block` with the clicked-block tag precheck |
| `src/lib.rs` | the `upgrades` component doc line covers the replacement action |
| `tools/e2e.sh` | phase 17a (plain stick + off-hand dirt builds in FRONT, wall whole) / 17b (replacement stick swaps 3 wall blocks for dirt, no front plane, off-hand paid, 3 stone dropped, damage 3), one guarded `ctl screenshot`, `SELFTEST=replacement`; `stone_items` helper sums stack counts (merged drops); the selftest marker line the hosted workflow greps for; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README action list + "not ported" list; manifest description; version 0.2.16 |

Deviation recorded: upstream's `getLimit` is the tier limit alone and the payment is checked
per snapshot; this port caps the plan by `use_limit` (tier, remaining durability, off-hand
supply), which executes the same number of swaps and keeps the existing limit rule. The
clicked-block `#non_replaceable` precheck lives in the glue (it is fixed for the whole use).

### Ladder + package

Local crate: **49 passed** (45 baseline + 4 new), clippy `-D warnings` 0, `fmt --check` clean
(`sdk-test-slice13.log`, `sdk-clippy-slice13.log`, `sdk-fmt-slice13.log`). Package:
`rm -f Cargo.lock`, `cargo horizon-mod build` twice (the second from a deleted
`target/horizon-mod`), `cmp` byte-identical — `constructionstick.hmod` **115,396 B**,
SHA-256 `5de0fc4b5c195247ccaa009174fb0c4802f7d33fc119ae288abe5c1194b8a91f`, version inside
0.2.16, `[native] horizon = 7ec3f5b…`; `check` exit 0; `fits --build 7ec3f5b` →
`7ec3f5b  made for`; `verify-sdk-package.py` **1/1** (`sdk-check-slice13.log`,
`sdk-fits-slice13.log`, `sdk-package-gate-slice13.log`).

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full` (GH primary, core 85%; no override).

- **Red (hosted): run 49966822289 failure** at the first preparation head. Ladder green;
  e2e phase 17b failed on the drop count:
  `FAIL: the replaced stone dropped 2 item(s), expected 3` + `EXIT:1`. Cause was the
  harness, not the port: adjacent stone drops merged into one stack and `stone_items`
  counted entities. Fixed by summing `.item.count` (branch diff at `fa5eff8`).
- **Default run 49977355007 success** (push-triggered): ladder
  `test result: ok. 49 passed; 0 failed` + `EXIT:0`; phase 17a
  `plain stick (dirt off hand): wall stone 15 -> 15; front dirt 0 -> 3`; 17b
  `replacement stick: wall stone 15 -> 12; wall dirt 0 -> 3; front dirt 0; off hand dirt 3 -> 0; stone drops 0 -> 3; damage 3`;
  `PASS` + `EXIT:0`; inverted `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=replacement` run 49978499410 success** (dispatched with
  `-f selftest_name=replacement`; source bytes unchanged): the default leg is `PASS` +
  `EXIT:0` again with ladder 49, and the inverted leg fails exactly as required:
  `FAIL: the replacement stick left minecraft:dirt in the clicked cell, expected minecraft:stone (the replacement action)`
  + `EXIT:1`.

Visual: screenshots read-open 4 frame(s), sha256 5135fd14848208c8b26452964590c631cf60e0fa8b7567419d5524991c58657c, ffa28cb339ec9a033d269e755eb4541479382138da5dd99e54b0701823348ce4, 212ad094af1773a71e1db4acca545b7a21771d5343ecfa8fa9fb1e55c4a24ffd, cc402381dade228d31e5a0cd19805d14a3a62e24471b13cb75135d509a9edb4f, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

The verdicts are text in `../_shared/evidence/constructionstick-topup/visual-49977355007.txt`
and `visual-49978499410.txt` (the PNGs were read-open where claimed, then deleted; never
committed). The replacement frame shows the wall from the south with the HUD and the dirt patch
in the wall face; the far-cell frame cannot show the cell behind the wall, so that verdict rests
on the ctl assertion. Mirrors: `../_shared/evidence/github-actions-probes/constructionstick/run-49977355007/`
and `run-49978499410/`; hosted logs copied to `../_shared/evidence/constructionstick/` (the
`check-e2e-logs.py` scan path) and `../_shared/evidence/constructionstick-e2e/`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| replacement mode (third action) | **tested** (0.2.16) — phase 17a/17b; `SELFTEST=replacement` inverts 17b |
| angel action, air path (`getSnapshotsFromAir`) | `not ported` (unchanged) — the port attaches only `use_on` |
| upgrade templates' application (smithing) | `not ported` (unchanged; the custom serializer is not registered at 26.3) |
| battery upgrade | `blocked(no-energy-on-item-use)` (unchanged) |
| `direction` option | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.16)

> **Construction Sticks 0.2.16 — the replacement action runs.** A stick carrying
> `constructionstick:upgrades` with `constructionstick:replacement` first now swaps the clicked
> plane's matching blocks for the off-hand block (upstream `ActionReplace`): with a block item
> in the off hand, the clicked block anchors the plane, cells already holding the new block or
> air are skipped, each candidate must match the clicked block and be replaceable (not in
> `#non_replaceable`, no fluid, destroyable, no block entity), and each swap writes the
> off-hand block's default state, pays one off-hand item, drops the old block as an item and
> wears one durability. Proven in game: on a stone wall with dirt in the off hand, the plain
> stick built dirt in FRONT of the wall and left it whole, while the replacement stick turned 3
> wall blocks (the clicked cell first) into dirt, paid 3 dirt, dropped 3 stone and carried damage
> 3 (`SELFTEST=replacement` inverts the clicked-cell assertion). The angel's air path, the
> upgrade templates' application, the battery and the options screen/undo remain not ported.

## Next slice

**The angel action's air path (`getSnapshotsFromAir`)** — from the coverage row "angel action,
air path | `not ported`". The angel block path exists (0.2.15), so the remaining half is the
right click into air: upstream places at `round(playerCentre + look*2)` and is blocked while
falling more than 10 blocks unless the `AngelFalling` config is on. Re-gate first: a
`use_item` part method (`ItemPart::use_item`), the player's look vector and a fall-distance /
on-ground read; record `blocked(<symbol>)` per part if any is missing. Proof in game would be:
stand at the edge of the platform, aim into the air, right-click with the angel stick and
assert via `ctl block` that the computed cell holds the placed block while the plain stick
places nothing in air; `SELFTEST=angelair` would invert that cell id. Tier fit: **logic**
(the same item Part, no machines/deep surface). The upgrade templates' application stays out
of scope (the custom recipe serializer is not registered at 26.3), and the `direction` option
and the component write side stay blocked at this pin.

## Slice 14 — the angel action's air path (0.2.17, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py` → `registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.10** (`3d5eb1da…`; read through GraphQL because REST was
secondary-rate-limited); **PR #2683 "Update constructionstick 0.2.16" is OPEN** (`mergedAt: null`,
head `submit/constructionstick-0.2.11`), no other constructionstick PR → next patch **0.2.17
unused**. Manifest already at `7ec3f5b`; delivered package re-measured 115,396 B `5de0fc4b…`
(0.2.16). Gate log: `../_shared/evidence/constructionstick-topup/gate-slice14.log`.

**Brief discrepancy (recorded):** `var/migration/brief-slice-constructionstick-topup.md` still
describes the angel block path (delivered as 0.2.15). The dispatch message and this notes tail's
previous `## Next slice` scope this slice to the air path; the artefact wins.

Scoped goal (previous `## Next slice`, verbatim): "**The angel action's air path
(`getSnapshotsFromAir`)** — from the coverage row "angel action, air path | `not ported`". The
angel block path exists (0.2.15), so the remaining half is the right click into air: upstream
places at `round(playerCentre + look*2)` and is blocked while falling more than 10 blocks unless
the `AngelFalling` config is on."

### Per-part re-gate at `7ec3f5b` (`regate-slice14.log`)

| part | verdict | cite |
|---|---|---|
| `ItemPart::use_item` | **landed** | `method:ItemPart::use_item` (`fn use_item(&self, _: HostSide, _: &mut UseItemEvent<'_>) -> Option<InteractionResult>`, default body `mod_api_generated.rs:10832`); `UseItemEvent` carries `stack`, `hand`, `player`, `player_entity_id` |
| look vector | **landed** | `EntityRef::view_vector` (`Entity.getViewVector`, f32 pitch/yaw; `mod_api_generated_host.rs:743`); `EntityRef::rotation` also stamped |
| player centre | **landed** | `EntityRef::position` (feet, `:580`) + `EntityRef::dimensions` (`getBbWidth/getBbHeight` → `[width, height]`, `:839`) |
| fall-distance read | `blocked(no-fall-distance-read)` | the handles list only `EntityRef::set_fall_distance` / `reset_fall_distance` (no getter); the closest readable state is `EntityRef::on_ground` (`:707`). The `AngelFalling` config is unreadable too (no config read at the pin), so its default (off) applies |
| sneaking gate (`ItemStick.use`) | **landed** | `EntityRef::is_crouching` |
| far-cell placement / write permission | **landed (in use)** | `PlayerRef::place_block` (`:5535`); `may_write` (`may_use_item_at`, `may_interact`, border) already gates every cell |
| supply pool | **landed (in use)** | the existing `pool_order`/`count_items`/`take_items` path; upstream anchors the air path on `BlockHitResult.miss(..., player.blockPosition())`, so `getTargetItem` is the block at the player's feet, and the off-hand override / random pool apply unchanged |

### Upstream semantics re-derived

`ActionAngel.getSnapshotsFromAir` (`:51-67`): refuses unless creative, `ANGEL_FALLING` or
`fallDistance <= 10`; `playerVec = (x, y + bbHeight/2, z)`; `lookVec = look * 2`;
`currentPos = posFromVec(playerVec + lookVec)` where `posFromVec` is `Math.round` per
coordinate; then one `getPlaceSnapshot` at that cell. `ItemStick.use` refuses while
crouching and runs only on the server. `PlaceSnapshot` validates replaceable target,
`getStateForPlacement`, `canSurvive`, the TE blacklist and entity collision. `StickJob`
caps the action by `min(remaining durability, angel range)`.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `player_centre`, `block_coord` (vanilla `Math.round` = `floor(v+0.5)`), `look_normal` (`Direction.getNearest`), `angel_air_allowed` (creative or not definitely airborne), `angel_air_target` (`round(centre + look*2)` when placeable); 5 new tests (TDD red first: `E0425` for each missing function) |
| `src/support.rs` | extracted `off_hand_stack`, `random_sources`, `ordered_sources`, `retain_placable` (behaviour unchanged; the block path now calls them); new `use_in_air` behind `ItemPart::use_item` (crouch gate, action gate, on-ground guard, cell from the read-back position/look, the same supply pool and one payment/one wear); the angel block branch answers `Fail` when nothing placed so `Item.use` (the air path) cannot run after it, as upstream's `useOn` FAIL |
| `tools/e2e.sh` | phase 18a (plain stick into air places nothing, pays nothing) / 18b (angel stick into air places one block at the computed cell, pays one off-hand stone, wears 1), `SELFTEST=angelair`, one guarded `ctl screenshot`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README action list; manifest description; version 0.2.17 |

Deviation recorded: the fall guard uses `on_ground` (fall distance is unreadable at the pin), so
a definitely airborne survival player is refused where upstream allows falls up to 10 blocks;
`AngelFalling` stays unreadable. The placed state is the source's clicked/default state (no
`getStateForPlacement` query), as in the block path.

### Ladder + package

Local crate: **54 passed** (49 baseline + 5 new), clippy `-D warnings` 0, `fmt --check` clean
(`sdk-test-angelair.log`, `sdk-clippy-angelair.log`, `sdk-fmt-angelair.log`). Package:
`rm -f Cargo.lock`, `cargo horizon-mod build` twice (the second from a deleted
`target/horizon-mod`), `cmp` byte-identical — `constructionstick.hmod` **118,917 B**, SHA-256
`9dc0b5a8b81ede885668cb9c99f0ed0945d887cb753b982f2b514b72579b5901`, version inside 0.2.17,
`[native] horizon = 7ec3f5b…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`;
`verify-sdk-package.py` **1/1** (`sdk-check-angelair.log`, `sdk-fits-angelair.log`,
`sdk-package-gate-angelair.log`).

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full` (GH primary, core 83%; no override).

- **Red (hosted): run 49984797709 failure** at the first preparation head `904f6da`. Ladder
  green; e2e phase 18a failed on the harness:
  `FAIL: the player looks yaw=null pitch=null, expected 0/0 (straight south)` + `EXIT:1` — the
  `state` reply carries no yaw/pitch after a teleport. Fixed by aiming up-diagonally with
  `look-at` (whose reply reports the rotation) and computing the cell from the read-back
  position with a rounding-safe margin (branch diff `904f6da..32779e9`).
- **Intermediate run 49994251721 success** (push-triggered at `32779e9`): ladder
  `test result: ok. 54 passed; 0 failed` + `EXIT:0`; 18a
  `air cell: 2 102 5` → `plain stick in air: cell air -> minecraft:air; stone 67 -> 67`; 18b
  `angel stick in air: cell minecraft:air -> minecraft:stone; off hand stone 3 -> 2; damage 1`;
  `PASS` + `EXIT:0`; inverted `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
  **Superseded:** its 18a leg did not hold the plain stick (a bare `rebuild_wall` leaves the
  stone stack in hand), so phase 18a now uses `rebuild`, which gives and selects the stick.
- **Final run 50004724022 success** (head `4343538` = the fixed e2e bytes + a branch-only
  workflow default selecting the family inversion; `git show` touches only
  `.github/workflows/test-pipeline.yml`): ladder `test result: ok. 54 passed; 0 failed` +
  `EXIT:0`; 18a `held: constructionstick:wooden_stick` → `air cell: 2 102 5; plain stick in
  air: cell air -> minecraft:air; stone 67 -> 67`; 18b `angel stick in air: cell minecraft:air
  -> minecraft:stone; off hand stone 3 -> 2; damage 1`; `PASS` + `EXIT:0`; and the inverted
  `SELFTEST=angelair` leg fails exactly as required:
  `FAIL: the angel air stick left minecraft:stone in the air cell (2 102 5), expected
  minecraft:air (the angel air path)` + `EXIT:1`. The prepare push's own run was superseded by
  the concurrency group when the inversion commit followed.

Visual: headless (this session cannot render image content), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

The seven frames of each run were mirrored, their sha256 hashes recorded as text in
`../_shared/evidence/constructionstick-topup/visual-49984797709.txt`, `visual-49994251721.txt`
and `visual-50004724022.txt`, and the PNGs deleted locally (never committed upstream). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-49984797709/`, `run-49994251721/`
and `run-50004724022/`; the e2e logs copied to
`../_shared/evidence/constructionstick/e2e-hosted-<run>-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| angel action, air path (`getSnapshotsFromAir`) | **tested** (0.2.17) — phase 18a/18b; `SELFTEST=angelair` inverts 18b |
| angel action, block path | **tested** (0.2.15) — phase 16a/16b |
| replacement mode | **tested** (0.2.16) — phase 17a/17b |
| the fall > 10 guard | `blocked(no-fall-distance-read)` — `on_ground` approximation (stricter), `AngelFalling` unreadable |
| upgrade templates' application (smithing) | `not ported` (unchanged; the custom serializer is not registered at 26.3) |
| `direction` option | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.17)

> **Construction Sticks 0.2.17 — the angel action works in the air.** A stick carrying
> `constructionstick:upgrades` with `constructionstick:angel` first now also builds on a
> right-click into open air (upstream `ActionAngel.getSnapshotsFromAir`): one block at
> `round(playerCentre + look*2)` (centre = feet + half the body height, vanilla rounding), paid
> from the ordinary supply pool and wearing one durability. A sneaking player gets nothing, and
> so does a survival player who is airborne: the pin cannot read fall distance, so the ten-block
> fall guard is approximated by the on-ground state (stricter than upstream) and the
> `AngelFalling` config keeps its default. The block path now answers FAIL when it places
> nothing, as upstream does, so the air path never runs after a failed block click. Proven in
> game: standing on the platform and aiming into the sky, the plain stick placed nothing and
> paid nothing, while the angel stick placed one stone at the computed cell (2 102 5), paid one
> off-hand stone and carried damage 1 (`SELFTEST=angelair` inverts the cell assertion).

## Next slice

**The smithing application of the upgrade templates** — from the coverage row "upgrade
templates' application (smithing) | `not ported` (the custom recipe serializer is not registered
at 26.3)". `prepare_smithing` is stamped at this pin (0.2.14 re-gate), so the next slice
re-gates first whether a mod may register its own recipe serializer/type at `7ec3f5b`
(`Registrar` recipe surface; record `blocked(<symbol>)` if absent) and, if it may, re-carries the
24 `constructionstick:smithing_upgrade` recipes removed in slice 2 (they crashed the game at
load without a serializer) with the component write they produce. Proof in game: a smithing
table with a stick + `constructionstick:template_angel` + the material yields a stick carrying
`constructionstick:upgrades=["constructionstick:angel"]` that then runs the angel action on the
wall (assert the placed far cell), while a stick without the template stays plain;
`SELFTEST=smithing` inverts the component assertion. Tier fit: **logic** (no new machine; one
recipe type plus the existing component read). If the serializer gate is closed, the slice
records it and re-gates the remaining blocked rows (`direction`, the write side, the battery)
at the next pin instead.

## Slice 15 — the smithing application of the upgrade templates (0.2.18, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).

**Brief discrepancy (recorded):** `var/migration/brief-slice-constructionstick-topup.md` still
describes the angel action (delivered as 0.2.15). The dispatch message and the slice-14 notes tail's
`## Next slice` both scope this slice to the smithing application; the artefact wins.

Gate (2026-12-17T08:48Z, `../_shared/evidence/constructionstick-topup/gate-slice15.log`):
`licence-gate.py constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: registry -> OURS on main (status=ported):
publish an Update, never an Add` exit 0. Registry `main` head is **0.2.10**; **PR #2683 "Update
constructionstick 0.2.17" is OPEN** (`mergedAt: null`, head `submit/constructionstick-0.2.11`), no
other constructionstick PR; the author repo's newest release is `constructionstick-0.2.17` → next
patch **0.2.18** unused. Delivered package before this slice: 0.2.17, 118,917 B `9dc0b5a8…`.

### Per-part re-gate at `7ec3f5b` (`regate-slice15.log`)

| part | verdict | cite |
|---|---|---|
| mod registers its own recipe serializer/type | **landed** | `RecipeSerializersRegistrar::register_recipe_type` + `add_recipe_serializer` (`horizon-mod-api/src/parts/crafting_recipes.rs:3-50`); `Registrar::register_raw_recipe_serializer` / `register_read_only_recipe_serializer` (`parts/recipe_serializers.rs:53-69`); `validate_recipe_types` (`crafting_recipes.rs:192-204`) |
| the smithing table matches a mod-owned recipe type | **blocked(no-mod-recipe-match-in-station)** | the modding book states it: a mod recipe type "never joins the crafting grid or a built-in station. The machine owns its matching and menu" (`docs/modding/src/crafting-recipe-kinds.md`); only `minecraft:smithing_transform`/`smithing_trim` are parsed into the station table (`ParsedStationRecipe::parse`, `stations.rs:689-731`), and a serializer cannot be registered under `minecraft:smithing` (owned namespace; `validate_recipe_types` admits only `minecraft:crafting` or a registered own type) |
| `prepare_smithing` | **stamped, but the inputs are unreadable** | `hooks/prepare_smithing.rs`; event carries `player`/`name`/`pos` only (`mod_api_generated.rs:15320-15329`); `player_container_menu` refuses workstations (`host/players.rs:495`); a station's MenuRef backs its slots as the player inventory (`native_menu_refs.rs:310-358`); `container_click` excludes stations (`hooks/container_click.rs:13-17`) → `blocked(no-smithing-input-read)` |
| vanilla data-pack smithing recipes matched by the table | **landed** | `StationRecipes::smithing_recipe` (`stations.rs:932-1010`) matches `minecraft:smithing_transform` from any data pack; slot acceptance uses every smithing recipe's ingredients (`slot_ok`, `:876-915`); the take consumes one of each input (`menu/crafting_take.rs:108-135`) |
| `menu_slot_rules` on a vanilla menu | **landed** | `MenuPart::menu_slot_rules` (query, `may_place` writable); `apply_menu_slot_rules` passes vanilla's answer in and takes the part's back (`menu/slot_context.rs:103-117`) |

**Ruling taken from the re-gate:** the pin lets a mod register its own recipe type and a read-only
serializer, but a mod-owned type can never drive the smithing table, and `prepare_smithing` cannot
read the table's inputs. The supported route is the engine's own smithing matcher over
**data-pack recipes of the vanilla type**, so the 25 carried `constructionstick:smithing_upgrade`
recipes are re-expressed as `minecraft:smithing_transform` (ingredients unchanged; the result's
component projected onto the port's `constructionstick:upgrades` list; the `upgrade` field dropped).
The count is **25**, not the 24 recorded in slice 2: the upstream generated resources and the jar
both carry 25 recipe files (5 sticks × 5 templates) with their 25 advancements.

### What changed

| File | Change |
|---|---|
| `data/constructionstick/recipe/smithing_upgrade/*.json` (25) | re-carried as vanilla `smithing_transform`; same ids (the 25 carried advancements still name them), same template/base/addition; result component `constructionstick:upgrades: [<template's upgrade>]`. The ingredients are written in 26.3's string form (`minecraft:diamond_sword`, `#c:feathers`): the 1.21.1 object form `{"item"…}`/`{"tag"…}` made the game drop the recipe as a malformed ingredient (first hosted run: the slots refused every ingredient). The 25 advancements' `recipe_unlocked` condition moved from `recipe` to 26.3's `recipes` key |
| `src/runtime.rs` | `SMITHING_{TEMPLATE,BASE,ADDITION,RESULT}_SLOT`, `smithing_input_refused`; one new test (TDD red first: `E0425`) |
| `src/support.rs` | `SmithingRules` (`MenuPart` on `minecraft:smithing`, `menu_slot_rules`): refuses an already-upgraded stick in the base slot, and the template/addition while the base carries upgrades; registered in `register_sticks` |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | the smithing row moves out of "not ported"; version 0.2.18 |

**Deviation recorded:** upstream stacks different upgrade components on one stick; the port refuses
any second template because a transform's static result component replaces the whole `upgrades`
list (the pin has no append). The battery and unbreakable upgrades install but have no behaviour yet
(unchanged gaps).

### Ladder + package

Local crate: **55 passed** (54 baseline + 1 new), clippy `-D warnings` 0, `fmt --check` clean.
Package: `rm -f Cargo.lock`, `cargo horizon-mod build` twice (the second from a deleted
`target/horizon-mod`), `cmp` byte-identical — `constructionstick.hmod` **131,973 B**, SHA-256
`296bb6309c2b2bccd500e0eeb18a36a0eaa2b367eb3b041ffb680e8eea8f95df`, version inside 0.2.18,
`[native] horizon = 7ec3f5b…`; `check` exit 0; `fits --build 7ec3f5b` → `7ec3f5b  made for`;
`verify-sdk-package.py constructionstick` **1/1**.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full` (GH primary, core 86 %; no override). Final run head
`6c07aedf7e2bec2733e28a7f68ff183f624adf20`.

- **Red (hosted) run 50019725943 failure:** all 18 earlier phases passed and the 25 new recipes loaded
  without a crash; 19a failed `FAIL: the smithing table did not open a menu (screen=playing)` because
  `open_smithing` waited for `screen container` while a block-opened smithing table is a **station**
  screen.
- **Red (hosted) run 50023354038 failure:** the table opened, but the component was read through the
  chat list (`held_stack`) which carried nothing.
- **Red (hosted) run 50039666241 failure:** 19a/19b passed (the smithed stick carried
  `["constructionstick:angel"]` and placed the far cell); 19c could not open the table because 19b's
  wall rebuild had cleared its block.
- **Final run 50044529656 success:** ladder `test result: ok. 55 passed; 0 failed` + `EXIT:0`;
  default e2e `PASS` + `EXIT:0` with `vanilla netherite result slot: minecraft:netherite_sword`,
  `smithing result slot: constructionstick:wooden_stick`,
  `smithing upgrades: ["constructionstick:angel"]`,
  `smithed angel stick: far cell (north) minecraft:air -> minecraft:stone; plane stone 0 -> 0`,
  `smithing result slot (no template): 'empty'`; the inverted `SELFTEST=smithing` leg:
  `FAIL: the smithed stick carries upgrades '["constructionstick:angel"]', expected ["constructionstick:destruction"]`
  + `EXIT:1`, then `SELFTEST=smithing inverted leg failed as required (EXIT:1)`.

Visual: headless (this session cannot render image content), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Eight frames were mirrored; read-open was attempted on `smithing-result.png` and the read tool
returned an image payload this session cannot render, so no visual claim is made. The sha256 hashes
are recorded in `../_shared/evidence/constructionstick-topup/visual-50044529656.txt` and the PNGs
were deleted locally (never committed upstream). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50019725943/`,
`run-50023354038/`, `run-50039666241/` and `run-50044529656/`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| upgrade templates' application (smithing) | **tested** (0.2.18) — phase 19a/19b; `SELFTEST=smithing` inverts the component and far-cell assertions |
| the no-template control | **tested** (0.2.18) — phase 19c (no result without the template) |
| a second template on an upgraded stick | **refused by design** (0.2.18) — phase 19d; upstream stacks them, the pin's static component cannot merge |
| battery / unbreakable upgrade effects | `not ported` (unchanged; the templates install but have no behaviour) |
| `direction` option | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.18)

> **Construction Sticks 0.2.18 — the upgrade templates apply in a smithing table.** The 25
> smithing recipes now produce a stick carrying the template's upgrade in its
> `constructionstick:upgrades` list, which the angel, destruction and replacement actions
> already read; a stick that already carries an upgrade is refused in the table because a
> static recipe component cannot merge with the installed list.

## Slice 16 — the battery upgrade (0.2.19, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice16.log`):
`licence-gate.py constructionstick` → `constructionstick: MIT  status=ported -> dispatchable`
exit 0; `dispatch-gate.py constructionstick` → `constructionstick: registry -> OURS on main
(status=ported): publish an Update, never an Add` exit 0. Registry `main` head **0.2.10**
`3d5eb1da…` (GraphQL read; REST was secondary-rate-limited, an observation delay);
**PR #2683 "Update constructionstick 0.2.18" is OPEN** (`mergedAt: null`, head
`submit/constructionstick-0.2.11`, carrying 0.2.18+0.2.17+0.2.16+0.2.15+0.2.14+0.2.13), no
other constructionstick PR; the author repo's newest release is `constructionstick-0.2.18`
→ next patch **0.2.19 unused**. Manifest already at `7ec3f5b`; delivered package before the
slice 131,973 B `296bb630…` (0.2.18).

**Brief discrepancy (recorded):** the brief still described the angel block path (delivered
0.2.15), and slice 15 had consumed the previous `## Next slice`; the dispatch scoped this
slice to the **battery** (coverage row "battery / unbreakable upgrade effects | `not ported`").
The brief was also reworded to hosted-only wording so `check-skills.py --brief` passes.

### Per-part re-gate at `7ec3f5b` (`regate-slice16.log`)

| part | verdict | cite |
|---|---|---|
| item energy capability key | **LANDED** | `capability:horizon:item_energy`; `ITEM_ENERGY: ItemCapabilityKey<dyn EnergyHandler>` (`item/energy_capability.rs:41-43`) |
| energy handler contract | **LANDED** | `EnergyHandler { amount, capacity, insert, extract }` (`:11-22`), writes in a `&Transaction` |
| a mod provides it for its own item | **LANDED** | `Registrar::item_capability` → `ItemsRegistrar::provide_item_capability` (`parts/items.rs:108-124`: `r.item_capability(&ITEM_ITEMS, "mymod:backpack", provider)`) |
| lookup from `use_on` | **LANDED** | `ItemPlace::capability(host, &ITEM_ENERGY)`; `ItemPlace::PlayerHand { player: u128, hand: Hand }` (`block/item_place.rs:33-39`), `impl Clone for ItemPlace` (`:154`), `PlayerRef::uuid()` (`entity/types.rs:1092-1099`) |
| transaction inside `use_on` | **LANDED** | `HostTransaction::transaction` blanket-implemented for every `ServerHost` (`item/transaction.rs:130-175`) |
| battery component read/write | **LANDED** | `ItemResource::component`, `ItemResource::with_component`, `ItemPlace::{stack, exchange}` |
| tier battery numbers | **a tier constant** | `ConstructionConfig.java:119-123`: storage 5000/10000/25000/100000/200000, usage 10 per block |
| `direction` option | `blocked(no-placement-state-query)` | unchanged (clicked state copied; no `getStateForPlacement` query) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` | unchanged (`key`/`input_key` are client-side listen notifications) |

Upstream semantics re-derived (`ItemStick.java:101-108`, `ItemStickBasic.java:20-63`,
`ModDataComponents.java:66-77`, `ModItems.java:88-108`, `ItemBatteryTemplate.java`): a stick
carrying the battery upgrade keeps its energy in the `constructionstick:battery` int
component, exposed as `Capabilities.EnergyStorage.ITEM` (capacity = the tier's storage, max
IO 200, usage per block); a placed block extracts **10 energy instead of writing damage**,
and the remaining uses are `energy / 10`. The battery and unbreakable upgrades are
incompatible upstream.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `Stick.battery` (5 000/10 000/25 000/100 000/200 000), `BATTERY_UPGRADE`, `BATTERY_USAGE` (10), `has_battery`, `battery_blocks`; 3 new tests (TDD red first: `E0425`/`E0609` — `sdk-test-red-battery.log`) |
| `src/support.rs` | `BATTERY_COMPONENT` declared in `declare_components`; `Battery` (`EnergyHandler` over the stack's battery component at an `ItemPlace`); `register_battery` (`Registrar::item_capability(&ITEM_ENERGY, …)` for the five sticks); `remaining_uses` (`energy / 10` when the battery is installed, else the remaining durability); `wear` drains 10 energy in a transaction instead of writing damage; 1 new test (TDD red first: `E0425 BATTERY_COMPONENT` — `sdk-test-red-battery-glue.log`) |
| `tools/e2e.sh` | phase 20a/20b, `battery_stick`/`held_battery` helpers, `SELFTEST=battery`, one guarded `ctl screenshot`, header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | the battery documented as implemented; version 0.2.19 |

Deviation recorded: the port's upgrades list is the one ordered component (0.2.14), so
`battery_enabled` is presence of `constructionstick:battery` in it (upstream keeps a
separate presence component), and the capacity is not clamped on read (a `/give` can write
more than the tier's storage; insert clamps).

### Ladder + package

Hosted (owner ruling 2026-12-17: the ladder is hosted-only). Runs **50057500681** and
**50071421051**: `test result: ok. 59 passed; 0 failed` + `EXIT:0` (unit/clippy/fmt),
package built and checked in-workflow (`check`/`fits` exit 0), e2e `PASS` + `EXIT:0`,
inverted `SELFTEST=1` `EXIT:1`. The first build (134,637 B `3f3b2f4b…`, also produced by
the inversion run 50067076813) packed the author repo's stale README: `gh-slice.sh prepare`
copies only `Cargo.toml horizon-mod.toml src assets data tools .cargo`, so the branch kept
the repo's old README and `verify-sdk-package.py` refused it (`differs: README.md`). The
port's README + notes were committed to the branch (`0a86027`) and run **50071421051**
rebuilt the package: `constructionstick.hmod` **135,888 B**, SHA-256
`6eeba7511ad6c0cb4e827126d5c9b432eedae6233308dff26f8791bbc53bec3f`, version inside
0.2.19, `[native] horizon = 7ec3f5b…`; `verify-sdk-package.py` **1/1**. A second build of the
same packed tree (run 50073673951, the RECEIPT docs commit) produced byte-identical bytes
(`6eeba751…`, 135,888 B).

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404`
(queue order GitHub → Cloudflare → Sengi → Groundbox → BuildPulse → CircleCI; 49
GitHub-hosted jobs active ≥ 20, Cloudflare ineligible for slice kinds). The family
inversion was dispatched with `gh workflow run … -f selftest_name=battery -f
runner_label=sengi-basic-4-ubuntu-2404` because `gh-slice.sh dispatch` has no
`selftest_name` parameter.

- **Red (hosted) run 50055097415 failure:** phase 20a `FAIL: cannot aim at the wall's south
  face at x=0` — the player was still at the smithing table from phase 19d (5.8 blocks
  away). Fixed by `place_player` before the battery phase (branch diff `1686c5c..08779d6`).
- **Default run 50057500681 success:** ladder `test result: ok. 59 passed; 0 failed` +
  `EXIT:0`; 20a `battery stick: plane stone 0 -> 3; energy 200 -> 170; damage none -> none;
  stone 64 -> 61`; 20b `battery stick (20 energy): plane stone 0 -> 2; energy 20 -> 0`;
  `PASS` + `EXIT:0`; inverted `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` +
  `EXIT:1`.
- **`SELFTEST=battery` run 50067076813 success:** the default leg is `PASS` + `EXIT:0`
  again and the inverted leg fails exactly as required:
  `FAIL: the battery holds '170' after 3 blocks, expected 200 (10 per block)` + `EXIT:1`
  under the `(selftest: must fail) SELFTEST=battery inversion` marker.
- **Docs rebuild run 50071421051 success** (head `0a86027`, the port README + notes on the
  branch): the default leg is `PASS` + `EXIT:0` again with ladder 59, and it produced the
  delivered package above.

Visual: headless (this session cannot render image content), no frames, no visual claim
CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404); single backend: no other backend tried

The frames of both runs were mirrored, hashed and deleted locally (this session cannot
interpret image content; no verdict is claimed): sha256 text in
`../_shared/evidence/constructionstick-topup/visual-50057500681.txt` and
`visual-50067076813.txt` (and `visual-50071421051.txt` for the docs rebuild). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50055097415/`,
`run-50057500681/` and `run-50067076813/`; the e2e logs copied to
`../_shared/evidence/constructionstick/e2e-hosted-<run>-*.log` for `check-e2e-logs.py`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| battery upgrade (energy instead of durability, 10 per block, energy caps the job) | **tested** (0.2.19) — phase 20a/20b; `SELFTEST=battery` inverts 20a |
| battery energy capability (`horizon:item_energy`) | **provided** (0.2.19) — `Registrar::item_capability` for the five sticks; the drain in 20a goes through it |
| unbreakable upgrade | `not ported` — its wear-skip needs no pin API (the upgrade id is already read); the next slice |
| `direction` option | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.19)

> **Construction Sticks 0.2.19 — the battery upgrade works.** A stick carrying
> `constructionstick:battery` in its upgrades list stores energy in its
> `constructionstick:battery` component (5 000/10 000/25 000/100 000/200 000 by tier, exposed
> as the `horizon:item_energy` item capability so another mod's charger can fill it), spends
> **10 energy per placed block instead of durability**, and its remaining uses are
> `energy / 10`. Proven in game: a battery stick with 200 energy filled 3 blocks, drained to
> 170 and kept its damage, while a stick with 20 energy placed only 2 blocks and reached 0
> (`SELFTEST=battery` inverts the energy assertion). The unbreakable upgrade, `direction` and
> the component write side remain not ported/blocked at this pin.

## Next slice

**The unbreakable upgrade** — from the coverage row "battery / unbreakable upgrade
effects". The upgrades list read side already exists (0.2.14) and the wear path now
branches on upgrades (0.2.19), so: read `constructionstick:unbreakable` in the list and
skip the wear entirely (upstream sets vanilla `DataComponents.UNBREAKABLE` from
`inventoryTick` and treats `remainingDurability` as `Integer.MAX_VALUE`,
`ItemStick.java:120-124`, `ItemStickBasic.java:57-59`), also refusing the battery+unbreakable
pair the way the smithing rule refuses a second template. Proof in game: a stick carrying
the unbreakable upgrade places its 3 blocks and still carries no damage component (and a
battery+unbreakable stick is refused in the smithing table), `SELFTEST=unbreakable`
inverting the damage assertion. Tier fit: **logic** (no new host surface). The `direction`
option and the component write side stay blocked at this pin.

## Slice 17 — the unbreakable upgrade (0.2.20, 2026-12-17)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice17.log`, 2026-12-17T15:13Z):
`licence-gate.py constructionstick` → `constructionstick: MIT  status=ported -> dispatchable`
exit 0; `dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.10** (`3d5eb1da…`, read raw through the API);
**PR #2683 "Update constructionstick 0.2.19" is OPEN** (`mergedAt: null`, head
`submit/constructionstick-0.2.11`, updated 2026-12-17T14:41Z; it carries 0.2.19 + 0.2.18 +
0.2.17 + 0.2.16 + 0.2.15 + 0.2.14 + 0.2.13), no other constructionstick PR; the author repo's
newest release is `constructionstick-0.2.19` → next patch **0.2.20 unused**. Manifest already
at `7ec3f5b`; delivered package before the slice 135,888 B `6eeba751…` (0.2.19).

Scoped goal (previous `## Next slice`, verbatim): "**The unbreakable upgrade** … read
`constructionstick:unbreakable` in the list and skip the wear entirely (upstream sets vanilla
`DataComponents.UNBREAKABLE` from `inventoryTick` and treats `remainingDurability` as
`Integer.MAX_VALUE`, `ItemStick.java:120-124`, `ItemStickBasic.java:57-59`), also refusing the
battery+unbreakable pair the way the smithing rule refuses a second template."

### Per-part re-gate at `7ec3f5b` (`regate-slice17.log`)

| part | verdict | cite |
|---|---|---|
| `upgrades` component read | **landed (in use since 0.2.14)** | `ItemResource::component` (`horizon-mod-vocab/src/content/resource.rs:173`); `Tag::List`/`Tag::String` |
| wear path and `max_damage` read | **landed (in use)** | `host.max_damage(item) -> Option<u32>` (`horizon-mod-vocab/src/host/items.rs:17`); `wear()` in `src/support.rs` |
| use-cap precedence | **pure** | `runtime::use_pool` mirrors `ItemStickBasic.remainingDurability`'s order (unbreakable → battery → durability); no host call |
| vanilla `minecraft:unbreakable` component write | **available, deliberately not done** | `ItemPart::inventory_tick` IS a method at this pin (`horizon-mod-vocab/generated/mod_api_generated.rs:10851`); upstream `ItemStick.inventoryTick` sets `DataComponents.UNBREAKABLE` there. This slice implements the wear skip (`isDamageable` false + `remainingDurability` MAX) instead; recorded as a deviation |
| smithing pair refusal | **landed (in use)** | `MenuPart::menu_slot_rules` (`horizon-mod-vocab/src/hooks/menu_slot_rules.rs:34`); the base-upgrades rule already refuses the pair and `runtime::upgrades_incompatible` names it explicitly |
| `direction` option | `blocked(no-placement-state-query)` | unchanged (clicked state copied; no `getStateForPlacement` query) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` | unchanged at this pin |

Upstream semantics re-derived (`ItemStick.java:120-124`, `ItemStickBasic.java:20-63`,
`ItemBatteryTemplate.incompatibleWith`, `ItemUnbreakableTemplate.incompatibleWith`,
`SmithingApplyUpgradeRecipe.matches`): the unbreakable template installs a presence component;
`inventoryTick` mirrors it into vanilla `DataComponents.UNBREAKABLE`; `isDamageable` answers
false and `remainingDurability` answers `Integer.MAX_VALUE` (checked **before** the battery);
the battery and unbreakable templates refuse each other.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `UNBREAKABLE_UPGRADE`, `has_unbreakable`, `upgrades_incompatible`, `UsePool` + `use_pool`; 3 new tests (TDD red first, hosted: `E0425`/`E0433` — `run-50090281412/unit.log`) |
| `src/support.rs` | `upgrade_ids`; `remaining_uses` and `wear` branch on `runtime::use_pool` (unbreakable → unlimited uses and no wear, including no battery drain); `SmithingRules` also refuses the battery+unbreakable pair explicitly |
| `tools/e2e.sh` | phase 21a (unbreakable stick: 3 placed, 3 stone paid, no damage component), 21b (damage-58 unbreakable stick still places 3 and keeps 58), 21c (battery stick refused beside the unbreakable template), `SELFTEST=unbreakable`, one guarded `ctl screenshot`, header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README unbreakable bullet + "not ported" list; manifest description; version 0.2.20 |

Deviation recorded: the port does not write vanilla `minecraft:unbreakable` (upstream's
`inventoryTick` does; `ItemPart::inventory_tick` exists at this pin but the slice's scope is the
wear skip, as the dispatch ruled). User-visible difference: the durability bar stays visible and
non-stick damage sources still apply. A forced battery+unbreakable pair (command) behaves as
unbreakable and spends no energy — the pair is refused upstream and by the smithing rule.

### TDD red → green (hosted)

- Red run **50090281412 failure** (`ROUTE_DECISION backend=groundbox`): the ladder's
  `cargo test` fails on the new tests, `error: could not compile constructionstick (lib test)
  due to 27 previous errors` — `E0425 cannot find value UNBREAKABLE_UPGRADE` ×8,
  `E0433 cannot find type UsePool` ×5, `E0425 cannot find function use_pool` ×5,
  `E0425 cannot find function upgrades_incompatible` ×5, `E0425 cannot find function
  has_unbreakable` ×4. The tests are `#[cfg(test)]`, so the e2e job still ran the 0.2.19
  behaviour and passed; the unit ladder is the red.
- An earlier red run **50088866860 failure** was fmt-only (`Diff in src/runtime.rs:2105`), fixed
  before the semantic red.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (queue: 29 active
GitHub-hosted jobs ≥ 20; Sengi and Groundbox at capacity, BuildPulse probe 401, Circle token
invalid → GitHub queued fallback). The two red runs were routed to groundbox
(`ROUTE_DECISION backend=groundbox`).

- **Green run 50096010136 success** (GitHub-hosted, branch head `04e6eef`): ladder
  `test result: ok. 62 passed; 0 failed` + `EXIT:0` (unit/clippy/fmt, clippy `EXIT:0`); package
  built twice byte-identical (`BUILD1_SHA256=BUILD2_SHA256=5cd78121…`,
  `BUILD_CMP=identical`), `check` exit 0 (`137328 bytes, SHA-256 5cd78121…`), `fits` →
  `7ec3f5b  made for`; e2e 21a `unbreakable stick: plane stone 0 -> 3; stone 64 -> 61;
  damage none`, 21b `nearly spent unbreakable stick: placed 3; damage 58 -> 58`, 21c
  `battery stick beside the unbreakable template: base='empty'
  carried='constructionstick:wooden_stick'`; `PASS` + `EXIT:0`; inverted `SELFTEST=1` →
  `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=unbreakable` run 50100014202**: **success** (GitHub-hosted, run 50115313427): the default leg is `PASS` + `EXIT:0` again (ladder `62 passed`) and the inverted leg runs under `(selftest: must fail) SELFTEST=unbreakable inversion`: `FAIL: the unbreakable stick carries damage none after 3 blocks, expected 3 (the unbreakable upgrade skips the wear)` + `EXIT:1`. The same run rebuilt the package byte-identically (137,328 B `5cd78121…`). A first inversion dispatch queued on sengi for 1h11m was cancelled without starting (run 50100014202) and re-dispatched on GitHub.

Visual: headless (this session cannot render image content), no frames, no visual claim

CI: CI: backend=github (ROUTE_DECISION backend=github kind=full run=50096010136); the red TDD runs ran on groundbox (runs 50088866860, 50090281412); a first inversion dispatch was queued on sengi for 1h11m and cancelled (run 50100014202), then the inversion ran on github (run 50115313427); no backend failed for infrastructure

The nine frames of the green run were mirrored, hashed as text in
`../_shared/evidence/constructionstick-topup/visual-50096010136.txt` and deleted locally (the
session cannot render image content; no verdict is claimed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50096010136/`; the e2e logs are
copied to `../_shared/evidence/constructionstick-e2e/` and
`../_shared/evidence/constructionstick/` (the `check-e2e-logs.py` scan path).

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| unbreakable upgrade (wear skip, unlimited uses) | **tested** (0.2.20) — phases 21a/21b; `SELFTEST=unbreakable` inverts 21a |
| battery ↔ unbreakable pair | **refused** (0.2.20) — phase 21c + `runtime::upgrades_incompatible` |
| vanilla `minecraft:unbreakable` component write (upstream `inventoryTick`) | **not done** — deviation (the wear skip is implemented in the port's own path; `ItemPart::inventory_tick` exists) |
| battery upgrade | **tested** (0.2.19) — unchanged, not redone |
| `direction` option | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.20)

> **Construction Sticks 0.2.20 — the unbreakable upgrade works.** A stick carrying
> `constructionstick:unbreakable` in its upgrades list never wears and its uses are not capped
> by durability (upstream `ItemStickBasic.isDamageable` false + `remainingDurability` =
> `Integer.MAX_VALUE`), so the tier limit is the only cap. The battery and unbreakable upgrades
> are mutually incompatible (upstream `incompatibleWith`) and the smithing table refuses the
> pair. Proven in game: an unbreakable stick filled 3 blocks, paid 3 stone and carried no damage
> component, a nearly spent one (damage 58) still placed 3 and kept 58, and a battery stick was
> refused beside the unbreakable template (`SELFTEST=unbreakable` inverts the damage
> assertion). The vanilla `minecraft:unbreakable` component write (upstream's `inventoryTick`)
> is not done; `direction` and the option write side stay blocked at this pin.

## Next slice

**The config file: read `ConstructionConfig`'s values instead of baking them** — from the
coverage rows "similar supply + support … custom config groups `not ported` (no config read at
the pin)" and the baked tier/angel/battery constants. Re-gate first the config surface at the
pin (`ConfigFiles`/`ConfigPath` are stamped per the keybindspurger finding; record
`blocked(<symbol>)` if a read path is absent). If it lands: read the similar-block groups
(upstream default: the dirt family), `maxRange`, `AngelFalling`, `batteryUsage`, the tier
durability/limits and the `BEList` namespaces from the config directory, with the upstream
defaults when the file is absent. Proof in game: a config with a custom similar group (e.g.
cobblestone for stone) makes a cobblestone-only inventory pay a stone wall, while the default
config places nothing; a `BEList` entry blocks a source. `SELFTEST=config` would invert the
custom-group assertion. Tier fit: **logic** (a config read plus the existing supply match; no
machines/deep surface). The `direction` option and the option write side stay blocked, and the
angel's fall guard stays an `on_ground` approximation until a fall-distance read exists.

## Slice 18 — the config file is read (0.2.21, 2026-12-18)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice18.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.20**; no open constructionstick PR
(`gh pr list --search constructionstick --state open` → `[]`); the author repo's newest
release is `constructionstick-0.2.20` → next patch **0.2.21 unused**. Manifest already at
`7ec3f5b`; the delivered package before the slice was 0.2.20 (`137,328 B` `5cd78121…`).

Scoped goal (previous `## Next slice`, verbatim): "**The config file: read
`ConstructionConfig`'s values instead of baking them** … Re-gate the config surface at the
pin (`ConfigFiles`/`ConfigPath` are stamped …; record `blocked(<symbol>)` if a read path is
absent). If it lands: read the similar-block groups (upstream default: the dirt family),
`maxRange`, `AngelFalling`, `batteryUsage`, the tier durability/limits and the `BEList`
namespaces from the config directory, with the upstream defaults when the file is absent.
Proof in game: a config with a custom similar group (e.g. cobblestone for stone) makes a
cobblestone-only inventory pay a stone wall, while the default config places nothing; a
`BEList` entry blocks a source. `SELFTEST=config` would invert the custom-group
assertion."

### Per-part re-gate at `7ec3f5b` (`regate-slice18.log`)

| part | verdict | cite |
|---|---|---|
| config file read | **landed** | `Host::config_files() -> &'static dyn ConfigFiles` (`host/config.rs:65`); `ConfigFiles::{read,…}` (`content/config_files.rs:18-42`); the host reads the file from disk per call (`native_config_files.rs`, `GameConfigFiles`) |
| config path | **landed** | `ConfigPath::new(&str)` (`content/config_files.rs:88-96`); `owned_by` accepts `<mod_id>-<rest>.toml` (`:112-124`) |
| config registration | **landed** | `Hooks::register_configs` (`generated/mod_api_generated.rs:7519`); `RegisterConfigsEvent { configs: &mut Vec<Config> }` (`:18946`); `Config::new(mod_id, kind, default)` → `config/<mod_id>-<kind>.toml` (`game.rs:254-272`) |
| load/reload notifications | **landed, not used** | `config_loading`/`config_reloading` (`:7528`, `:7535`) carry `ConfigFile.text`; the port reads the bytes per use instead (a stateless `Mod` has nowhere to keep hook state) |
| `BEList` placement arm | `blocked(no-has-block-entity-query)` | surface.json stamps only `block_entity`/`old_block_entity`; `BlockEntitiesHost::block_entity(level,pos)` answers a placed BE at a position, not whether a block type has one (slice 7 ruling stands) |
| angel fall guard | **approximate, stays** | `EntityRef::on_ground` (`mod_api_generated_host.rs:707`); no fall-distance getter (slice 14). `AngelFalling` is now readable and lifts the guard |
| `direction` option | `blocked(no-placement-state-query)` | unchanged |
| option write side | `blocked(no-client-to-server-action)` | unchanged |

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `Config` (upstream `ConstructionConfig`: `max_range`, `undo_history`, `angel_falling`, `be_whitelist`, `be_list`, similar groups, five tiers) with `Default` = upstream's defaults and `parse_config` (sections, ints, booleans, one- or multi-line string lists; an unusable value keeps the default); `Stick.battery_usage`; `Config::stick`; `is_similar_in`, `pool_order_in`, `support_matches_with`; `World`/`DestroyWorld`/`ReplaceWorld` gained a `similar` method (default = baked groups, config-backed in game); `within_range` (Chebyshev x/z, 0 = unlimited); `angel_air_allowed` takes `angel_falling`; 5 new tests + 1 support test (TDD red first, hosted) |
| `src/support.rs` | `CONFIG_FILE`, `DEFAULT_CONFIG` (upstream's default file), `register_configs`, `load_config` (per-use `config_files().read`); `RangeLimit` gate in `may_write` and the plan worlds; `ordered_sources` takes the config groups; `remaining_uses`/`wear` take the tier's `battery_usage`; `Battery::tier_capacity` reads the config; the use paths load the config once and draw the tier, groups, range and angel guard from it |
| `src/lib.rs` | `Hooks::register_configs` → `support::register_configs` |
| `tools/e2e.sh` | phase 22a (default config: cobblestone pays nothing for stone), 22b (custom `SimilarBlocks` group: the same click places and pays 3 cobblestone), 22c (`[wooden_stick] limit = 5` places 5), 22d (`[misc] MaxRange = 1`: a diamond stick places the 3x3, 9, not 15); `write_config` helper; `SELFTEST=config`; one guarded `ctl screenshot`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README config bullet + hosted build section; manifest description; version 0.2.21 |

Deviation recorded: the `BEList`/`BEWhitelist` values are read into `Config` but their
placement arm stays blocked (`no-has-block-entity-query`), and the angel's fall guard
stays the `on_ground` approximation (no fall-distance read) with `AngelFalling` now
honoured.

### TDD red → green (hosted)

- First hosted red **50141792673** was fmt-only (`Diff in src/runtime.rs:2197`), fixed by
  hand from rustfmt's own diff.
- Semantic red **50144008875** (`ROUTE_DECISION backend=github kind=full
  runner_label=ubuntu-24.04`): the ladder's `cargo test` failed to compile the new tests,
  `E0425 cannot find function parse_config` ×4, `within_range` ×4, `is_similar_in` ×1,
  `pool_order_in` ×1, `E0433 cannot find type Config`, `E0061 angel_air_allowed` takes 2
  arguments but 3 were supplied ×3 (17 errors; `run-50144008875/unit.log`).
- Green run **50155507292** (same code, 68 passed, e2e PASS, SELFTEST=config EXIT:1) was
  superseded: the delivered package packs the branch's README, so the port README was
  committed to the test branch (docs commit `1c7a01c`, `[skip ci]`) and the run repeated.
- Delivered run **50162207171** (head `1c7a01c`): ladder `test result: ok. 68 passed; 0
  failed` + `EXIT:0`; package built twice, `BUILD_CMP=identical`; `check` exit 0; `fits` →
  `7ec3f5b  made for`; e2e default leg 22a `plane cobblestone before: 0; after: 0;
  cobblestone after: 64`, 22b `plane cobblestone: 3; cobblestone 64 -> 61`, 22c `wooden
  stick with limit=5: plane stone before: 0; after: 5`, 22d `diamond stick with
  MaxRange=1: plane stone before: 0; after: 9`; `PASS` + `EXIT:0`; inverted
  `SELFTEST=config` leg: `FAIL: the custom-group click placed 3 cobblestone blocks,
  expected 0 (the config's similar group)` + `EXIT:1`.

### Ladder + package (hosted)

`constructionstick.hmod` **144,627 B**, SHA-256
`cf77aa07aa0f5ffc83b0905fa8f10a02c18b63fede71f4a0de48e121da9ac07d`, version inside
0.2.21, `[native] horizon = 7ec3f5b…`; two hosted builds byte-identical; `check` exit 0;
`fits --build 7ec3f5b` → `7ec3f5b  made for`; `verify-sdk-package.py constructionstick`
**1/1** (package matches the tree, tests 68 passed, clippy 0 warnings).

Visual: screenshots read-open 1 frame(s), sha256 8daef0c10cb365439adea95566a9c0cfc8579fa3d404cdba1c4458d725d8961e, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 at the slice's routed dispatch; the delivered run 50162207171 was a manual gh workflow run on the same branch); single backend: no other backend tried

The frame `config-similar.png` (run 50162207171) shows the stone wall in view, the stick
selected with its durability bar and 61 cobblestone in the hotbar (64 − 3 paid), the chat
showing `Gave 64 [Cobblestone]` — consistent with the parsed 22b assertion. The other ten
frames of the run belong to unchanged phases; every hash is text in
`../_shared/evidence/constructionstick-topup/visual-50162207171.txt` and the PNGs were
deleted locally. Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50162207171/`; the e2e
logs are copied to `../_shared/evidence/constructionstick/e2e-hosted-50162207171-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| `SimilarBlocks` groups from the config | **tested** (0.2.21) — phase 22a (default: no group → nothing) vs 22b (custom stone~cobblestone group → 3 placed and paid); `SELFTEST=config` inverts 22b |
| tier numbers from the config | **tested** (0.2.21) — phase 22c (`limit = 5` → 5 placed) |
| `MaxRange` from the config | **tested** (0.2.21) — phase 22d (`MaxRange = 1` → 9 placed, not 15) |
| `AngelFalling` | **unit-tested** (`angel_air_allowed`) — the in-game guard stays `on_ground` (approximate, no fall-distance read) |
| `batteryUsage` | **unit/parse-tested** + the default 10 stays the e2e's battery count (phase 20) |
| `BEList`/`BEWhitelist` | **read** into `Config`; placement arm `blocked(no-has-block-entity-query)` |
| `direction` option | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.21)

> **Construction Sticks 0.2.21 — the config file is read.** `constructionstick-common.toml`
> (registered with the game, written with upstream's defaults when missing) now supplies
> the five tiers (limit, durability, destruction, angel, battery storage and usage), the
> `SimilarBlocks` groups for support matching and the supply pool, `MaxRange`, the angel's
> `AngelFalling` guard and the `BEList`/`BEWhitelist`, read on every use so an edit takes
> effect at once; an absent key keeps its default. Proven in game: with the default config
> a cobblestone-only inventory paid nothing for a stone wall, a custom
> `SimilarBlocks = ["minecraft:stone;minecraft:cobblestone"]` group made the same click
> place and pay 3 cobblestone, a `limit = 5` tier override placed 5 blocks and a
> `MaxRange = 1` override placed only the 3x3 within one block (9, not 15)
> (`SELFTEST=config` inverts the custom-group assertion). The `BEList` placement arm stays
> blocked at this pin (no has-block-entity query); `direction` and the option write side
> stay blocked.

## Next slice

**The `blockentity` list's placement arm, if a query appears** — the config reads
`BEList`/`BEWhitelist` but cannot apply them: there is no query for "does this block type
have a block entity" (`block_entity(level, pos)` is a placed-BE read, not a type query).
Re-gate at the next pin; if a `has_block_entity(BlockKey)` or block-entity-type registry
appears, filter the supply sources with `runtime::is_te_allowed(whitelist, list, id,
namespace)` and prove it in game (a chest source blocked by the default list). Otherwise
the next unported family is the options screen/undo (`blocked(no-client-to-server-action)`
on the write side) and the remaining `direction = target/player` property copy
(`blocked(no-placement-state-query)`); both stay blocked until the pin grows the surface.

## Slice 19 — the block-entity list filters sources (0.2.22, 2026-12-18)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice19.log`): `licence-gate.py constructionstick`
→ `constructionstick: MIT  status=ported -> dispatchable` exit 0; `dispatch-gate.py constructionstick` →
`constructionstick: licence -> MIT: ok` + `constructionstick: registry -> OURS on main (status=ported):
publish an Update, never an Add` exit 0. Registry `main` head is **0.2.21** (`cf77aa07…`), no open
constructionstick PR, and the author repo's newest release is `constructionstick-0.2.21` → next patch
**0.2.22 unused**. Manifest already at `7ec3f5b`; the delivered package before the slice was 0.2.21
(`144,627 B` `cf77aa07…`).

**Brief discrepancy (recorded):** `var/migration/brief-slice-constructionstick-topup.md` still describes
the config-file read (delivered as 0.2.21). The dispatch and the previous `## Next slice` scope this
slice to the `BEList`/`BEWhitelist` placement arm; the artefact wins.

Scoped goal (previous `## Next slice`, verbatim): "**The `blockentity` list's placement arm, if a query
appears** — the config reads `BEList`/`BEWhitelist` but cannot apply them: there is no query for 'does
this block type have a block entity' (`block_entity(level, pos)` is a placed-BE read, not a type query)."

### Per-part re-gate at `7ec3f5b` (`regate-slice19.log`)

| part | verdict | cite |
|---|---|---|
| has-block-entity query | **LANDED** (the earlier block no longer holds) | `handle:BlockStates::has_block_entity` — `fn has_block_entity(&self, _: BlockState) -> Option<bool>`, "`BlockState.hasBlockEntity()`. None as for `replaceable`." (`surface.json`; sdk `block/block_states.rs:139-141`) |
| block-entity type query | **LANDED** | `handle:BlockStates::block_entity_type` — `fn block_entity_type(&self, _: BlockState) -> Option<String>`, "The block entity type id a block of this state carries (`minecraft:chest`)…" (`block_states.rs:143-146`) |
| reachability from the glue | **landed (in use)** | `HostBlockStates::block_states` is already used by the port (`support.rs:468`) |
| the block id the list keys on | **landed (in use)** | `BlockState::block()` + `BlockKey::id(host)` |
| `BEList`/`BEWhitelist` values | **landed (0.2.21, read)** | `runtime::Config::{be_list,be_whitelist}`, `parse_config` |
| angel fall guard | unchanged approximation | `EntityRef::on_ground` (no fall-distance getter) |
| `direction` option | `blocked(no-placement-state-query)` | unchanged |
| option write side | `blocked(no-client-to-server-action)` | unchanged |

Upstream semantics re-derived (`StickUtil.isTEAllowed`, `:108-121`; `PlaceSnapshot.java:101`): a state
without a block entity is allowed; otherwise the **block's** registry id and namespace are matched
against `BEList`, and `BEWhitelist` inverts: `return isWhitelist == inList`. The port mirrors it in
`runtime::is_te_allowed(whitelist, list, has_block_entity, id, namespace)`, with the glue asking
`block_states().has_block_entity(state)` and deriving id/namespace from the source block.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `is_te_allowed` (upstream `isTEAllowed`); 1 new test (TDD red first, hosted: `E0425 cannot find function 'is_te_allowed'` ×6) |
| `src/support.rs` | `retain_placable` takes the config and drops a source whose state has a block entity the list refuses (the same pool skip as `#non_placable`); both use paths pass the loaded config |
| `tools/e2e.sh` | phase 23a (default config: a random stick draws the hotbar chest, places and pays 3), 23b (same click, `BEList=["minecraft"]`: 0 placed, 0 paid), one guarded `ctl screenshot`, `SELFTEST=befilter`; header + PASS line |
| `README.md` | the config bullet says the BE list filters supply sources |
| `horizon-mod.toml`, `Cargo.toml` | version 0.2.22 |

### TDD red → green (hosted)

Route: `ROUTE_DECISION backend=github kind=full override=--backend` (queue full: 73 GitHub-hosted jobs
≥ 20; the auto route first chose `backend=sengi`, but the dispatched run **50172271349 queued on sengi
for 4 h+ with no runner pickup and was cancelled**; a fresh `workflow_dispatch` on `ubuntu-24.04`
followed, the slice-17 precedent).

- **Red run 50224735425 failure** (head `eae1394`): ladder `cargo test` failed to compile the new test,
  `E0425 cannot find function 'is_te_allowed' in this scope` ×6, `EXIT:101`; e2e skipped by the ladder
  gate.
- **fmt-only red run 50225694825 failure**: `Diff in src/support.rs` (the `retain_placable` signature
  fits one line); fixed by hand from rustfmt's own diff.
- **Green run 50228732103 success** (head `0aac85d`): ladder `test result: ok. 69 passed; 0 failed` +
  `EXIT:0`, fmt/clippy `EXIT:0`; package built twice `EXIT:0`, `check` exit 0, `fits` →
  `7ec3f5b  made for`; e2e 23a `plane chest before: 0; after: 3; chest 64 -> 61`, 23b `plane chest
  placed: 0; chest 64 -> 64`; `PASS` + `EXIT:0`; inverted `SELFTEST=1` → `FAIL: the click placed 3
  blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=befilter` run 50230059199 success** (`-f selftest_name=befilter`, head `0aac85d`): the
  default leg is `PASS` + `EXIT:0` again (ladder 69), and the inverted leg runs under `(selftest: must
  fail) SELFTEST=befilter inversion`: `FAIL: the BEList click placed 0 chests, expected 3 (the
  block-entity list)` + `EXIT:1`.

Visual: screenshots read-open 1 frame(s), sha256 a6c4265cb050bf7c31a3389490c015b4d7f4c3abd202b9ec2d0ad67341042d43, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried

The frame `befilter-default.png` (run 50228732103) shows the stick selected with its durability bar, 61
chests in the hotbar (64 − 3 paid) and the chat `Gave 64 [Chest]` plus the held stack's
`constructionstick:random: 1b`; consistent with the parsed 23a assertion. The other 12 frames of each
run belong to unchanged phases; every hash is text in
`../_shared/evidence/constructionstick-topup/visual-50228732103.txt` and `visual-50230059199.txt`, and
the PNGs were deleted locally. Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50228732103/` and
`run-50230059199/`.

### Ladder + package (hosted)

`constructionstick.hmod` **145,469 B**, SHA-256
`a656403bb2cd47a522d0512698a0e5aa1bc03ddd9d6d04caa91f84ec9af22492`, version inside 0.2.22,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical; `check` exit 0; `fits --build 7ec3f5b`
→ `7ec3f5b  made for`; deployed to the port root from run 50228732103 (`package-deployed.txt`);
`verify-sdk-package.py constructionstick` **1/1**.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| `BEList`/`BEWhitelist` placement arm | **tested** (0.2.22) — phase 23a (default allows a chest source) vs 23b (a listed namespace blocks it); `SELFTEST=befilter` inverts 23b |
| `direction` option | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.22)

> **Construction Sticks 0.2.22 — the block-entity list filters sources.** A supply source whose
> block carries a block entity is now allowed or denied by `BEList`/`BEWhitelist` (upstream
> `StickUtil.isTEAllowed`): the block's id or namespace is matched, a blacklist (the default) denies a
> listed block, and a whitelist allows only a listed one. The pin now stamps
> `BlockStates::has_block_entity`/`block_entity_type`, which is what closes the earlier
> `blocked(no-has-block-entity-query)`. Proven in game: with the default config a random stick drew a
> chest source and placed and paid 3 chests, while `BEList = ["minecraft"]` blocked the same source
> (0 placed, 0 paid) (`SELFTEST=befilter` inverts the assertion). `direction` and the option write side
> stay blocked at this pin.

## Next slice

**The `direction` option's property copy, re-gated at the next pin** — from the coverage row
"`direction` option | `blocked(no-placement-state-query)`". Upstream's
`PlaceSnapshot.java:107-124` copies the supporting block's orientation properties (`facing`, `axis`,
`half`, `rotation_16`, stairs shape, non-double slab type) in the default `direction = target` mode and
keeps vanilla's orientation in `direction = player`; the port copies the clicked state instead. Re-gate
at the next pin whether a placement-state query (or a property-copy/`getStateForPlacement` surface)
appears; the port already reads block states and their properties, so the slice would be one runtime
rule plus the glue. Proof in game: a stair clicked on its own south face places with the supporting
block's facing under `direction=target` and with the player's facing under `direction=player`
(assert the placed state id with `ctl block`), while the same click today copies the clicked stair's
facing; `SELFTEST=direction` inverts one of the two ids. Tier fit: **logic** (no new machine). The
option write side stays `blocked(no-client-to-server-action)`, and the angel fall guard stays the
`on_ground` approximation until a fall-distance read exists.

## Slice 20 — the `direction` option's property copy (0.2.23, 2026-12-18)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice20.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py` → `constructionstick: registry -> OURS on main (status=ported): publish an
Update, never an Add` exit 0. Registry `main` head is **0.2.21** (`cf77aa07…`), **no open
constructionstick PR** (`gh pr list --search constructionstick --state open` → `[]`), and the
author repo's newest release is `constructionstick-0.2.21` → next patch **0.2.23 unused**
(0.2.22 was delivered locally by slice 19 and is on no branch or PR). Manifest at the gate
0.2.22; delivered package re-measured 145,469 B `a656403b…` (0.2.22). Jar census re-derived
from `ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…`): 278 entries, 94 classes,
13 png, both `PlaceSnapshot.class` and `StickOptions$DIRECTION.class` present.

Scoped goal (the brief's Task, quoted): "The `direction` option's property copy, re-gated at
the next pin … Upstream's `PlaceSnapshot.java:107-124` copies the supporting block's
orientation properties (`facing`, `axis`, `half`, `rotation_16`, stairs shape, non-double slab
type) in the default `direction = target` mode and keeps vanilla's orientation in
`direction = player`; the port copies the clicked state instead."

### Per-part re-gate at `7ec3f5b` (`regate-slice20.log`)

| part | verdict | cite |
|---|---|---|
| `getStateForPlacement` query | `blocked(no-placement-state-query)` (unchanged) | `hook:state_for_placement` / `BlockPart::state_for_placement` answer only for the mod's **own** blocks (`surface.json`); no host query |
| property read/write via `BlockMetadata` | stamped but **not reachable** from `use_on` | `BlockMetadata::{property,with}` and `BlockState::{property,with}` exist, but no use-hook context lends `&dyn BlockMetadata`: `BlockStatesHost` has no `metadata()`; only chunk/feature/structure/POI/tint contexts do |
| property copy through state strings | **LANDED** | `BlockStatesHost::block_state_string` (`BlockStateParser.serialize`, properties in name order) + `block_state_id` (`parseForBlock`, full `id[prop=value]` syntax) + `BlockStates::definition` (`StateProperty` names and values) |
| the supporting block state | **landed (in use)** | `LevelRef::block_state` at `cell − normal`, exactly `ActionConstruction`'s `currentCandidate.offset(placeDirection.getOpposite())` |
| the `direction` component | **landed (read)** | `ItemResource::component` + `Tag::String` (the same read as `match`/`lock`) |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` | the base state is the source's state, not vanilla's `getStateForPlacement` answer |
| option write side | `blocked(no-client-to-server-action)` | unchanged |

Upstream semantics re-derived (`PlaceSnapshot.java:37,90-126`, `ActionConstruction.java:40-121`,
`StickOptions.java:51-66,119`): each candidate's supporting block is the block behind it
(`currentCandidate.offset(placeDirection.getOpposite())`); in `direction = target` (the
default) the properties `HORIZONTAL_FACING`/`FACING`/`FACING_HOPPER` (all serialised
`facing`), `ROTATION_16` (`rotation`), `AXIS`, `HALF` and `STAIRS_SHAPE` are copied from it
when both states have the property, then `SLAB_TYPE` (`type`) unless the support's is
`double`. `direction = player` keeps vanilla's orientation from the placer's look.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `Direction` (`target` default / `player`), `ORIENTATION_PROPERTIES`, `split_state`, `property_of`, `copy_orientation`; 5 new tests (TDD red first, hosted: `E0425 copy_orientation`, `E0433 Direction`) |
| `src/support.rs` | `DIRECTION_COMPONENT` declared, `direction_option`; `SupportCopy`; `cell_state` (support string → `copy_orientation` → `block_state_id`, the base state on any refusal); `place` resolves each cell's state; the construction path passes the copy, the angel and air paths none (their support rule differs) |
| `src/lib.rs` | component doc line includes `direction` |
| `tools/e2e.sh` | `rebuild_stair_wall` (mixed facings), phase 24a (target copies east/west per support), 24b (player keeps the clicked north), one guarded `ctl screenshot`, `SELFTEST=direction`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README option list and "not ported" list; manifest description; version 0.2.23 |

Deviation recorded: `direction = player` keeps the source's state because vanilla's
`getStateForPlacement` orientation cannot be recomputed at this pin; the target mode's base
state is also the source's, so properties outside the copy list (`waterlogged`, `enabled`, …)
come from the clicked state where upstream takes vanilla's placement.

### TDD red → green (hosted)

- **Red run 50265513880 failure** (push-triggered, `ubuntu-24.04`): ladder `cargo test` fails
  to compile the new tests, **17 errors** (`E0425 DIRECTION_COMPONENT`, `E0433 Direction`,
  `E0425 copy_orientation`), `EXIT:101`; e2e skipped by the ladder gate.
- Fmt-only red **50264756243 failure**: one `assert_eq!` line over rustfmt's macro width (`fmt.log`).
- Fmt-only red **50267178931 failure** (`ROUTE_DECISION backend=groundbox`): three hunks (two chains
  in `runtime.rs`, one array in `support.rs`).
- **Green run 50272593649 success**: ladder `test result: ok. 74 passed; 0 failed` + `EXIT:0`
  (fmt and clippy `EXIT:0`); package built twice `BUILD_CMP=identical`, `check` exit 0, `fits` →
  `7ec3f5b  made for`; e2e 24a `target stick: centre minecraft:oak_stairs[facing=north,…]`, `east
  minecraft:oak_stairs[facing=east,…]`, `west minecraft:oak_stairs[facing=west,…]`; 24b `player
  stick: east minecraft:oak_stairs[facing=north,…]`; `PASS` + `EXIT:0`; inverted `SELFTEST=1` →
  `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=direction` run 50274293845 success** (`-f selftest_name=direction -f
  runner_label=groundbox-2vcpu-ubuntu-2404`): the default leg is `PASS` + `EXIT:0` again (ladder
  74), and the inverted leg runs under `(selftest: must fail) SELFTEST=direction inversion`:
  `FAIL: the target-direction stick placed minecraft:oak_stairs[facing=east,half=bottom,shape=straight,waterlogged=false] at the east support, expected facing=north (the direction option)`
  + `EXIT:1`.

### Ladder + package (hosted)

`constructionstick.hmod` **148,596 B**, SHA-256
`5dbcd212e2d3de0fd520de5e145721e30755fee8bd0b5bb8a9dc6624238d3ba2`, version inside 0.2.23,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical
(`BUILD1_SHA256=BUILD2_SHA256=5dbcd212…`); `check` exit 0; `fits --build 7ec3f5b` →
`7ec3f5b  made for`; deployed to the port root from run 50272593649 (`package-deployed.txt`);
`verify-sdk-package.py constructionstick` **1/1**.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=groundbox kind=full override=--backend (route said groundbox)`.
The first dispatch routed to Sengi (`backend=sengi`, run 50267605899) and sat **queued for 30
minutes with no runner pickup**; it was cancelled and re-dispatched on Groundbox (the
slice-17/19 precedent), which picked the run up at once.

Visual: screenshots read-open 1 frame(s), sha256 464c960ba5f0678325fca446c7c0e429de3c0fcbc10bbc0add92aae8f0f5c982, verdict recorded, PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full override=--backend (route said groundbox)); github primary was at 20/20 hosted jobs; first tried sengi -> failed: queued 30 min with no runner pickup, cancelled (run 50267605899); fallback groundbox (run 50272593649)

The frame `direction-target.png` (run 50272593649) shows the stair wall from the south with
the HUD, the held stick selected with its durability bar, the chat line
`… {components: {"constructionstick:direction": "target"}, count: 1,
id: "constructionstick:wooden_stick"}`, and 61 oak stairs in the hotbar (64 − 3 paid) —
consistent with phase 24a's parsed assertions (the placed state ids themselves rest on the
`ctl block` reads). The other ten frames of each run belong to unchanged phases; every hash
is text in `../_shared/evidence/constructionstick-topup/visual-50272593649.txt` and
`visual-50274293845.txt`, and the PNGs were deleted locally. Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50272593649/` and
`run-50274293845/`; the e2e logs are copied to `../_shared/evidence/constructionstick/`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| `direction` option, target mode (supporting block's property copy) | **tested** (0.2.23) — phase 24a; `SELFTEST=direction` inverts it |
| `direction` option, player mode (vanilla orientation) | `blocked(no-placement-state-query)` — 24b proves the option is read (no copy), not vanilla's orientation |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.23)

> **Construction Sticks 0.2.23 — the `direction` option copies the supporting block's
> orientation.** In the default `direction = target` mode every placed cell now takes the
> orientation properties (`facing`, `rotation`, `axis`, `half`, `shape`, and a non-double slab
> `type`) of the block behind it (upstream `PlaceSnapshot`), so a mixed stair wall fills with
> stairs that follow each support's facing instead of repeating the clicked state; a
> `direction = player` stick keeps the placement's base state. The property copy goes through
> the pin's `/setblock` state strings because no `getStateForPlacement` query exists (the
> `BlockMetadata` property surface is not lent in a use hook); vanilla's player-mode
> orientation stays blocked. Proven in game: a target stick placed `facing=east` at an
> east-facing support and `facing=west` at a west-facing one while the centre stayed north,
> and the player stick kept `facing=north` in the east cell (`SELFTEST=direction` inverts the
> east-cell assertion).

## Next slice

**The remaining blocked option rows, re-gated at the next pin** — the coverage rows
"`direction` option, player mode | `blocked(no-placement-state-query)`" and "option write
side | `blocked(no-client-to-server-action)`" (plus container-sourced supply). Re-gate first
whether a placement-state query (or a `BlockMetadata` provider in a use hook) appears at the
next pin; if it does, the base state of every placement becomes vanilla's
`getStateForPlacement` answer and `direction = player` keeps it. Proof in game: a player
looking north clicks a stair's south face and the `direction = player` stick places
`facing=south` (vanilla orientation) while the target stick copies the support's `facing`,
`SELFTEST=directionplayer` inverting one id. If the surface is still absent, re-gate the
`canSurvive`, `placed_block` and container rows and record each `blocked(<symbol>)` with its
exact grep. Tier fit: **logic** (no new machine). The angel fall guard stays the `on_ground`
approximation until a fall-distance read exists.

## Slice 21 — container items supply the stick; the remaining blocked rows re-gated (0.2.24, 2026-12-18)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `constructionstick: MIT  status=ported ->
dispatchable`, exit 0; `dispatch-gate.py constructionstick` → `constructionstick: licence ->
MIT: ok` + `constructionstick: registry -> OURS on main (status=ported): publish an Update,
never an Add`, exit 0. Registry `main` head is **0.2.23** (`5dbcd212…`, the entry read through
the API) and there is **no open constructionstick PR** (`gh pr list --search constructionstick
--state open` → empty) → next patch **0.2.24 unused**. Manifest at the gate 0.2.23; delivered
package 148,596 B `5dbcd212…` (0.2.23). Jar census re-derived from
`ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…`, 278 entries): the `containers/`
handlers are present (`ContainerManager`, `ContainerRegistrar`, `ContainerTrace`,
`HandlerShulkerbox`, `HandlerBundle`, `HandlerCapability`).

Scoped goal (the brief's Task, quoted): "The remaining blocked option rows, re-gated at the
next pin … Re-gate first whether a placement-state query (or a `BlockMetadata` provider in a
use hook) appears at the next pin … If the surface is still absent, re-gate the `canSurvive`,
`placed_block` and container rows and record each `blocked(<symbol>)` with its exact grep."

### Per-part re-gate at `7ec3f5b` (`regate-slice21.log`)

| part | verdict | cite |
|---|---|---|
| `getStateForPlacement` host query | `blocked(no-placement-state-query)` (unchanged) | `hook:state_for_placement` (`surface.json:54537`) answers only for the mod's **own** blocks: "Answer only for your blocks … another block's is ignored" (`hooks/state_for_placement.rs:7-10`); `grep -rn 'fn state_for_placement' api-source/crates/horizon-mod-vocab/src/host/` → **0** hits; `getStateForPlacement` in the API source is only that hook's doc |
| `BlockMetadata` lent in a use hook | **absent** | `BlockMetadata` appears in `hooks/*.rs` only in `register_block_tint_sources`, `register_color_resolvers` and `extend_poi_types`; `UseOnEvent` is `stack, pos, face, hand, hit, player, player_entity_id` (`mod_api_generated.rs:11915-11923`) |
| `direction = player` (vanilla orientation) | `blocked(no-placement-state-query)` | the base state is the source's state; no host query computes vanilla's `getStateForPlacement` answer |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) | `hook:can_survive` (`surface.json:7792`) / `hook:can_survive_v2` (`:7861`): "Answer only for your own blocks" (`hooks/can_survive.rs:7`); `grep -rn 'fn can_survive' …/host/` → **0** |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) | `player_place_block` doc (`host/players.rs:1743-1750`): "no `placed_block` advancement trigger or statistic, no place sound, no game event"; `player_set_advancements`/`player_set_statistics` are whole-data writes, not the trigger |
| place sound | **landed** (`handle:LevelRef::play_sound`, `host/levels.rs:1571`) — **not ported** this slice | the row's named gap is the trigger; the sound is a next-slice candidate |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) | `hook:input_key` (`surface.json:22667`) is "A key event after handling" (`hooks/input_key.rs:5`), a client-side notice; ARCHITECTURE §3 gap row |
| container-sourced supply | **LANDED** (the earlier block no longer holds) | `type:ItemPlace.Nested` (`surface.json:153476`), `capability:horizon:item_items` (`:210368`), `ITEM_ITEMS` (`block/item_place.rs:348`), `BundleItems` (`block/bundle_items.rs`) |
| shulker-box contents | `blocked(no-vanilla-item-container-size)` | the host sizes an item container only from the mod-declared `item_container` hook and "vanilla's items have none" (`game/native_hooks/item_container.rs:5-13`: `item_container_size` → `native_item_container` → `parts_installation::item_container_slots`), while `contents()` reads `minecraft:container` only once a size was given |

The container route measured in game (run 50301517236): a shulker box given with
`minecraft:container=[…]` was accepted by the command but supplied nothing, exactly as the
`item_container_size` gate says; a bundle's `bundle_contents` is answered by the game
(`game/modding/native_item_bundle.rs:8`) and does supply.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `take_from_slots` (the per-slot container take plan); 1 new test (TDD red first, hosted: `E0425 cannot find function take_from_slots` ×5) |
| `src/support.rs` | `slot_place` (inventory slot → `ItemPlace`), `container_count` (the `ITEM_ITEMS` handler's matching slots), `take_from_container` (the handler's extract in a transaction), `count_items_by_pool` counts container contents, `count_items` takes `&mut ServerHost`, `take_items` runs in one transaction via `take_planned`, `present_items`/`note_present` (a similar item inside a container enters the pool) |
| `tools/e2e.sh` | phase 25a (no loose stone: a bundle holding 3 stone pays for a 3-block fill; a second click on a fresh plane places nothing once drained), `SELFTEST=container`, one guarded `ctl screenshot`, header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README container bullet and "not ported" list; manifest description; version 0.2.24 |

Deviations recorded: only single containers (`count == 1`) are read; loose stacks are taken
before container contents and the main/off-hand pool order is the port's existing
approximation (upstream `takeItemStack`: main loose → main containers → hotbar containers →
hotbar loose); a shulker box's contents stay unreadable (the host gap above).

### TDD red → green (hosted)

- **Red run 50298696655 failure** (`ROUTE_DECISION backend=groundbox`): ladder `cargo test`
  failed to compile the new test, `E0425 cannot find function take_from_slots` ×5,
  `error: could not compile constructionstick (lib test) due to 5 previous errors`, `EXIT:101`;
  the e2e job was skipped by the `needs: ladder` gate.
- fmt-only red **50300324129 failure**: `Diff in …/src/support.rs:653` and `:700`.
- clippy-only red **50300782312 failure**: `error: unused import: ResourceHandler` (the trait
  need not be imported for a `dyn` handler's methods).
- e2e red **50301517236** (ladder success, e2e failure): the shulker-box source placed 0
  (`FAIL: the shulker-box click placed 0 blocks, expected 3`), which is the measured host gap
  above; the phase moved to a bundle.
- e2e red **50303126984** (ladder success, e2e failure): the bundle supplied 3, but the
  second-click baseline was read after the plane was cleared (`FAIL: the drained bundle still
  supplied -3 blocks`); the baseline is now taken after the rebuild.
- **Green run 50375365274 success** (head `3b1ee77`, `ubuntu-24.04`): ladder `test result:
  ok. 75 passed; 0 failed` + `EXIT:0` (fmt and clippy `EXIT:0`); package built twice
  `BUILD_CMP=identical`; `check` exit 0; `fits` → `7ec3f5b  made for`; e2e 25a `bundle give:
  … [Bundle]`, `bundle stick: plane stone before: 0; after: 3`, `bundle stick second click:
  plane stone 0 -> 0`; `PASS` + `EXIT:0`; inverted `SELFTEST=container` leg under
  `(selftest: must fail) SELFTEST=container inversion`: `FAIL: the bundle click placed 3
  blocks, expected 0 (the container's supply)` + `EXIT:1`.

### Ladder + package (hosted)

`constructionstick.hmod` **150,528 B**, SHA-256
`5576f9c35101ba9a99ae53eba145853cae78cadd615dd7d8dd0d5add09683398`, version inside 0.2.24,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical
(`BUILD1_SHA256=BUILD2_SHA256=5576f9c3…`); `CHECK_EXIT=0`; `FITS_EXIT=0`; deployed to the port
root from run 50375365274 (`package-deployed.txt`); `verify-sdk-package.py constructionstick`
**1/1**.

Visual: headless (this session cannot render image content), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404, a managed GitHub Actions runner; run 50304341382 sat queued with no runner pickup and was cancelled, re-dispatched on ubuntu-24.04 as run 50375365274); single backend: no other backend tried

The 14 frames of run 50375365274 were mirrored, hashed as text in
`../_shared/evidence/constructionstick-topup/visual-50375365274.txt` and deleted locally (the
session cannot interpret image content; no verdict is claimed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50375365274/`; the e2e logs
are copied to `../_shared/evidence/constructionstick/e2e-hosted-50375365274-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| container-sourced supply (bundle contents; a mod item's declared container slots) | **tested** (0.2.24) — phase 25a (3 placed from the bundle, drained to 0); `SELFTEST=container` inverts it |
| container-sourced supply (shulker box `minecraft:container`) | `blocked(no-vanilla-item-container-size)` |
| `direction` option, player mode (vanilla orientation) | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| place sound | **landed**, not ported (`LevelRef::play_sound`) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.24)

> **Construction Sticks 0.2.24 — container items supply the stick.** The contents of a
> container item in the inventory (a bundle's contents, a mod item's declared container
> slots) count as supply and are spent from the container itself through the item's own
> `horizon:item_items` capability at its `ItemPlace` (upstream `ContainerManager`'s
> bundle/capability handlers), and a similar block hidden in one enters the supply pool.
> Proven in game: with no loose stone, a bundle holding 3 stone paid for a 3-block fill and a
> second click on a fresh plane placed nothing once it was drained (`SELFTEST=container`
> inverts the assertion). A shulker box's contents stay unreadable at this pin (the host
> sizes an item container only by the mod-declared `item_container` hook and vanilla's items
> have none); `direction = player`'s vanilla orientation, the component write side, the
> `canSurvive` query and the `placed_block` trigger stay blocked.

## Next slice

**The shulker box's contents through its `minecraft:container` component** — from the
coverage row "container-sourced supply (shulker box `minecraft:container`) |
`blocked(no-vanilla-item-container-size)`". `ITEM_ITEMS` sizes an item container only from
the mod-declared `item_container` hook, but the component is the same `minecraft:container`
the host's `contents()` reads, and the port already reads and writes item components
(`ItemResource::component`/`with_component`, `ItemPlace::edit`): read the shulker's
`minecraft:container` NBT as the supply, and on payment edit the component with the slot
counts decremented (upstream `HandlerShulkerbox` reads and writes `DataComponents.CONTAINER`
directly). Proof in game: the phase-25a click with a shulker box holding 3 stone places 3
and a second click on a fresh plane places nothing, `SELFTEST=container` inverting the
assertion. Tier fit: **logic** (a component read/write on the existing supply path). The
`direction = player` orientation and the option write side stay blocked at this pin, and the
angel fall guard stays the `on_ground` approximation until a fall-distance read exists.

## Slice 22 — the shulker box's container component supplies the stick (0.2.25, 2026-12-18)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice22.log`):
`licence-gate.py constructionstick` → `constructionstick: MIT  status=ported -> dispatchable`
exit 0; `dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.23** (`5dbcd212…`); **PR #2941 "Update constructionstick
0.2.24" is OPEN** (`mergedAt: null`, head `submit/constructionstick-0.2.24`), no other
constructionstick PR, and the author repo's newest release is `constructionstick-0.2.24` →
next patch **0.2.25 unused**. Manifest at the gate 0.2.24; delivered package at the gate
150,528 B `5576f9c3…` (0.2.24). Jar census re-derived from
`ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…`, 278 entries):
`containers/handlers/HandlerShulkerbox.class` present.

Scoped goal (the brief's Task, quoted): "**Family:** the shulker box's contents through its
`minecraft:container` component (upstream `HandlerShulkerbox` route): prove with a shulker
holding 3 stone that `ctl blocks -3 100 1 3 102 1` counts 3 placed and a second click adds 0,
`SELFTEST=container` inverting the first count."

### Per-part re-gate at `7ec3f5b`

| part | verdict | cite |
|---|---|---|
| `minecraft:container` component read | **landed (in use)** | `ItemResource::of(stack)` + `ItemResource::component(&ComponentId)` (`content/resource.rs:148,173`); `Tag::List`/`Tag::Compound` (`horizon-core/src/nbt.rs:68-82`) |
| component write through a slot | **landed (in use)** | `ItemResource::with_component` (`resource.rs:352`) + `ItemPlace::exchange` (the battery's store, 0.2.19) |
| the shulker's ITEM_ITEMS handler | **absent, as slice 21 measured** | the host sizes an item container only from the mod-declared `item_container` hook and vanilla's items have none (`game/native_hooks/item_container.rs:5-13`) — the component is the route upstream itself uses |
| `ctl blocks` box count | **landed (in use)** | phase 1's `plane_count` (`ctl blocks -3 100 1 3 102 1`) |

Upstream semantics re-derived (`HandlerShulkerbox.java:18-73`, `StickUtil.stackEquals`,
`SupplierInventory.takeItemStack`): the handler matches a stack of exactly one shulker box,
counts the entries of `DataComponents.CONTAINER` whose stack equals the wanted item, and on
payment shrinks those entries in list order, writes the list back with
`ItemContainerContents.fromItems` and marks the inventory changed. The port reads the raw
`minecraft:container` NBT (a list of `{slot, item: {id, count, components?}}`), counts and
takes through `runtime::container_total`/`container_take` (front entry first, never more than
an entry holds), drops emptied entries and writes the component back with `with_component` +
`exchange` in the take transaction.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `ContainerEntry`, `container_total`, `container_take`; 1 new test (TDD red first, hosted: `E0422 ContainerEntry` ×3, `E0425 container_total` ×3, `E0425 container_take` ×6) |
| `src/support.rs` | `CONTAINER_COMPONENT`, `container_entry`, `container_contents`, `component_count`, `shrink_entry`, `take_from_component`; the counts, the present-item set and the take plan include a stack's container component when no ITEM_ITEMS handler backs it |
| `tools/e2e.sh` | phase 25a (shulker box holding 3 stone: plane 0 → 3, second click 0 → 0), the bundle phase renumbered 25b, one guarded `ctl screenshot`, `SELFTEST=container` inverts 25a's first count; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README container bullet; manifest description; version 0.2.25 |

Deviations recorded: entries are matched by item id (upstream `StickUtil.stackEquals`
compares the whole stack, components included); a container stack of more than one is not
read (upstream's handler requires count 1 too).

### TDD red → green (hosted)

- Fmt-only red **50388760510 failure**: the new test's `assert_eq!` lines over rustfmt's macro
  width, fixed by hand from rustfmt's own diff.
- **Semantic red 50389549369 failure** (head `e30f08f`): the ladder's `cargo test` failed to
  compile the new test, `error[E0422]: cannot find struct, variant or union type ContainerEntry`
  ×3, `E0425: cannot find function container_total` ×3, `container_take` ×6 (12 errors),
  `EXIT:101`; the e2e job skipped by the `needs: ladder` gate.
- Fmt-only red **50391608878 failure**: the `mod_api` import order (`Identifier` sorted after
  the `ITEM_*` constants), fixed by hand from rustfmt's own diff.
- **Green run 50392335271 success** (`ROUTE_DECISION backend=groundbox kind=full
  runner_label=groundbox-2vcpu-ubuntu-2404`): ladder `test result: ok. 76 passed; 0 failed` +
  `EXIT:0` (fmt and clippy `EXIT:0`, 0 warnings); package built twice
  `BUILD1_SHA256=BUILD2_SHA256=9e2e0625…`; `check` exit 0; `fits` → `7ec3f5b  made for`;
  e2e 25a `shulker give: … [Shulker Box]`, `shulker stick: plane stone before: 0; after: 3`,
  `shulker stick second click: plane stone 0 -> 0`, 25b `bundle stick: plane stone before: 0;
  after: 3`, `bundle stick second click: plane stone 0 -> 0`; `PASS` + `EXIT:0`; inverted
  `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **`SELFTEST=container` run 50394158139 success** (`gh workflow run … -f selftest_name=container
  -f runner_label=groundbox-2vcpu-ubuntu-2404`; source bytes unchanged): the default leg is
  `PASS` + `EXIT:0` again (ladder 76), and the inverted leg runs under
  `(selftest: must fail) SELFTEST=container inversion`:
  `FAIL: the shulker click placed 3 blocks, expected 0 (the container's supply)` + `EXIT:1`.

### Ladder + package (hosted)

`constructionstick.hmod` **152,561 B**, SHA-256
`9e2e062528ff124d8b1cf4587df64a07e1ca9c2a02a860f370ee4b19c8cc8c3a`, version inside 0.2.25,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical; `check` exit 0 (`152561 bytes,
SHA-256 9e2e0625…, unsigned`); `fits --build 7ec3f5b` → `7ec3f5b  made for`; deployed to the port
root from run 50392335271 (`package-deployed.txt`); `verify-sdk-package.py constructionstick`
**1/1**.

Visual: screenshots read-open 2 frame(s), sha256 5f20957da78daacf9a14ae5f93a705d8d7ea8bb8dae9529e95b734ceeb93dc73, 1fe9ccff5f021df309d13bdd4001195d784846a93db3c97ad1915505ea63e78a, verdict recorded, PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend for the delivered runs: no other backend tried (the earlier TDD-red run 50391608878 ran on the GitHub-hosted default before the route overflowed)

The frame verdicts are text in `../_shared/evidence/constructionstick-topup/visual-50392335271.txt`
and `visual-50394158139.txt` (each read-open PNG was deleted locally; never committed).
Mirrors: `../_shared/evidence/github-actions-probes/constructionstick/run-50392335271/` and
`run-50394158139/`; the e2e logs are copied to `../_shared/evidence/constructionstick/`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| shulker-box contents (`minecraft:container`) as supply | **tested** (0.2.25) — phase 25a: 3 placed from the component and 0 on the second click once drained; `SELFTEST=container` inverts the first count |
| bundle contents (`bundle_contents`) | **tested** (0.2.24) — phase 25b, unchanged |
| `direction` option, player mode | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |
| place sound | **landed**, not ported (`LevelRef::play_sound`) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.25)

> **Construction Sticks 0.2.25 — a shulker box's contents supply the stick.** A shulker box
> in the inventory now counts and pays through its `minecraft:container` component (upstream
> `HandlerShulkerbox` reads and writes `DataComponents.CONTAINER` directly), the route the
> host leaves open because a vanilla item has no declared container capability. Each payment
> shrinks the matching entries front first, drops emptied ones and writes the component back
> in the same transaction. Proven in game: a shulker holding 3 stone paid for a 3-block fill
> and a second click on a fresh plane added nothing once it was drained
> (`SELFTEST=container` inverts the first count). `direction = player`, the component write
> side, the `placed_block` trigger and a fall-distance read stay blocked at this pin.

## Next slice

**The place sound** — from the coverage row "place sound | **landed**, not ported
(`LevelRef::play_sound`)". Upstream plays one `SoundType.getPlaceSound()` per executed job at the
player's block position (`StickJob.java:113-117`, `SoundSource.BLOCKS`, the placed block's
volume/pitch). The pin stamps `handle:LevelRef::play_sound`, so: after a fill that placed at
least one block, play the placed source block's place sound once; assert it in game through
`ctl state`'s `heard` map (the state reply lists heard sound ids with counts) with a
differential: the stick click hears `minecraft:block.stone.place` (or the shulker's/stone's own
place sound) while a plain-stick click hears none, and `SELFTEST=sound` inverts the expected
count. Tier fit: **logic** (one host call in the existing use path). The `direction = player`
orientation and the component write side stay blocked at this pin, and the angel fall guard
stays the `on_ground` approximation until a fall-distance read exists.

## Slice 23 — the place sound (0.2.26, 2026-12-18)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate: `licence-gate.py constructionstick` → `constructionstick: MIT  status=ported -> dispatchable`
exit 0; `dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.23** (`5dbcd212…`); **PR #2941 "Update constructionstick
0.2.25" is OPEN** (`mergedAt: null`, head `submit/constructionstick-0.2.24`, carrying
0.2.24 + 0.2.25), no other constructionstick PR → next patch **0.2.26 unused**. Manifest at the
gate 0.2.25; delivered package at the gate 152,561 B `9e2e0625…` (0.2.25). Jar census re-derived
from `ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…ee19`, 278 entries):
`stick/StickJob.class` present.

**Brief-vs-artefact note (recorded):** the brief says the heard map is in `ctl state`; the reply
that carries it is `ctl status` (`crates/horizon-client/src/game/runtime/control.rs:1958`,
`status["heard"] = json!(self.audio.heard)`), so the e2e reads `ctl status`.

Scoped goal (previous `## Next slice`, verbatim): "**The place sound** … after a fill that placed
at least one block, play the placed source block's place sound once (upstream
`StickJob.java:113-117`), asserted in game through `ctl state`'s `heard` map … with
`SELFTEST=sound` inverting the expected count."

### Per-part re-gate at `7ec3f5b` (`regate-slice23.log`)

| part | verdict | cite |
|---|---|---|
| `LevelRef::play_sound` | **landed** | `handle:LevelRef::play_sound`; `fn play_sound(self, &mut dyn ServerHost, sound: &str, at: [f64; 3], source: SoundSource, volume: f32, pitch: f32) -> bool` (sdk `host/levels.rs:1571-1583`, generated `mod_api_generated_host.rs:2785`) |
| the placed block's sound type | **landed** | `handle:BlockStates::sound`; `fn sound(&self, BlockState) -> Option<BlockSoundType>` (`block/block_states.rs:135-137`); `BlockSoundType { volume, pitch, break_sound, step, place, hit, fall }` (`world/types.rs:1446-1468`) |
| `SoundSource::Blocks` | **landed** | `SoundSource` enum, vanilla order (`client/types.rs:556-580`) |
| the brief's `ctl state` heard map | **landed, in `ctl status`** | `status["heard"]` (`control.rs:1958`); `audio.heard` counts every played sound with or without an audio device (`horizon-client-render/src/audio.rs:657`) |
| the first executed snapshot's state | **pure** | `runtime::place_sound_count`; each action loop tracks its first executed state (upstream `placeSnapshots.getFirst().getBlockState()`) |
| `direction` option | `blocked(no-placement-state-query)` | unchanged |
| option write side | `blocked(no-client-to-server-action)` | unchanged |

Upstream semantics re-derived (`StickJob.java:88-123`, `PlaceSnapshot/DestroySnapshot/ReplaceSnapshot.getBlockState`):
after the execution loop, if anything executed, ONE sound plays at the player's block position
(centred, as `Level.playSound` does), `SoundSource.BLOCKS`, with the sound type's own volume and
pitch; the state is the first executed snapshot's — the placed state for construction, the
destroyed state for destruction, the new state for replacement. The job's sound plays even when
the stick broke on its last executed block.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `place_sound_count(executed)` (one sound per non-empty job); 1 new test (TDD red first, hosted: `E0425 cannot find function place_sound_count` ×4) |
| `src/support.rs` | `play_place_sound` (sound type of the state → `LevelRef::play_sound` at the player's block centre, `SoundSource::Blocks`, the type's volume/pitch); `place` tracks the first PAID block and plays once after the loop (also on a mid-job break); the destruction loop tracks the first removed state; the replacement plays its new state once per executed job |
| `tools/e2e.sh` | `heard` helper (`ctl status` `.heard`), `PLACE_SOUND`; phase 26a (3 placed, heard delta 1) / 26b (plain stick, delta 0); `SELFTEST=sound` inverts 26a; one guarded `ctl screenshot`; PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README place-sound bullet; manifest description; version 0.2.26 |

### TDD red → green (hosted)

- **Red 50403716926 failure** (head `e25adcf`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`):
  ladder `cargo test` cannot compile the new test, `error[E0425]: cannot find function
  place_sound_count` ×4, `EXIT:101`; the e2e job skipped by the `needs: ladder` gate.
- **First green 50404927016 success**: ladder `test result: ok. 77 passed; 0 failed` + `EXIT:0`
  (fmt/clippy `EXIT:0`); package `EXIT:0` ×2, `BUILD1_SHA256=BUILD2_SHA256=33ddcd16…`; `check`
  `EXIT:0`; `fits` `EXIT:0` (`7ec3f5b  made for`); e2e 26a `heard minecraft:block.stone.place:
  28 -> 29 (placed 3)`, 26b `plain stick heard minecraft:block.stone.place: 29 -> 29`;
  `PASS` + `EXIT:0`; inverted `SELFTEST=1` `EXIT:1` (`FAIL: the click placed 3 blocks,
  expected 4`). Its PASS line did not yet name phase 26, so the line was extended and the run
  repeated.
- **Final green 50406569176 success** (head `8a1bdbe`, dispatched with `-f selftest_name=sound`):
  ladder 77 passed `EXIT:0`; 26a/26b the same deltas; `PASS` + `EXIT:0` with the place-sound
  clause; inverted `SELFTEST=sound` leg under `(selftest: must fail) SELFTEST=sound inversion`:
  `FAIL: the stick click heard 1 place sound(s), expected 0 (the place sound)` + `EXIT:1`;
  package rebuilt byte-identically (154,289 B `33ddcd16…`; `tools/e2e.sh` is not packed).

**Package:** `constructionstick.hmod` **154,289 B**, SHA-256
`33ddcd16e3bdfb2d36fcc7d22f6c13c1f2770f65a8528d3728faf809dedfc8ed`, version inside 0.2.26,
two hosted builds byte-identical, deployed to the port root from run 50406569176
(`package-deployed.txt`); `verify-sdk-package.py constructionstick` **1/1**.

Visual: screenshots read-open 1 frame(s), sha256 4815f629e74fed8b7123ac265f1e09bba8fa57c819021551601ff165876958f5, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

The frame `place-sound.png` (run 50406569176) shows the stone wall in view, the Stickiest
Stick selected with its durability bar and 61 stone in the hotbar (64 − 3 paid) beside the
chat give/teleport lines — consistent with 26a's parsed assertions. The sound itself is not
visible; it rests on the `heard` delta and the inverted leg. The verdict and every frame hash
are text in `../_shared/evidence/constructionstick-topup/visual-50406569176.txt`; the PNGs were
deleted locally.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| place sound (one per executed job, first executed state, player position, BLOCKS) | **tested** (0.2.26) — phase 26a/26b; `SELFTEST=sound` inverts 26a |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| `direction` option, player mode | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.26)

> **Construction Sticks 0.2.26 — the place sound plays.** A stick job that executed at least one
> block now plays one sound, as upstream `StickJob` does: the first executed block's sound-type
> place sound, at the player's block position on the blocks channel, with the sound type's own
> volume and pitch. The same rule covers the construction fill, the angel's block and air paths,
> destruction and replacement (upstream's shared line reads the first executed snapshot). Proven
> in game through `ctl status`'s heard map: a 3-block fill of a stone wall moved
> `minecraft:block.stone.place` from 28 to 29, while the same click with a plain stick left it at
> 29 (`SELFTEST=sound` inverts the assertion and the leg fails with `expected 0`). The
> `placed_block` trigger, the `direction` option's player mode, the option write side and the
> angel's fall guard remain blocked/approximate at this pin.

## Next slice

**The `canSurvive` query, re-gated at the next pin** — from the coverage row "`canSurvive`
(query) | `blocked(no-can-survive-query)`". `hook:can_survive` answers only for the mod's own
blocks, so a placement that cannot stand where it is written is written and then dropped by the
game's shape updates. Re-gate whether a `canSurvive` host query (or a `BlockMetadata` provider in
a use hook) appears; if it does, skip those cells before writing them and prove it in game with a
block that cannot survive on its support (a floor torch on a wall cell: the plane places around it
and the torch cell stays air), `SELFTEST=cansurvive` inverting the cell. Tier fit: **logic** (a
host query in the existing plan). The `placed_block` trigger, `direction = player`, the option
write side and the angel fall guard stay blocked at this pin.

## Slice 24 — the `canSurvive` query re-gated: no host query at `7ec3f5b` (evidence-only, 0.2.26 kept, 2026-12-19)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice24.log`):
`licence-gate.py constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an Add` exit 0.
Registry `main` head is **0.2.23** (entry blob `71db7f3f…`, 10 `[[versions]]` records); **PR #2941
"Update constructionstick 0.2.26" is OPEN** (`mergedAt: null`, head `submit/constructionstick-0.2.24`,
carrying 0.2.24–0.2.26), no other constructionstick PR. Manifest 0.2.26; delivered package 154,289 B
`33ddcd16…` (0.2.26). Jar census re-derived from `ConstructionSticks-1.21.1-1.5.0.jar` (sha256
`b226f8b4…ee19`, 278 entries): `basics/StickUtil.class`, `stick/StickJob.class` and
`stick/action/ActionConstruction.class` present.

Scoped goal (the brief's Task, quoted): "**The `canSurvive` query, re-gated at the next pin** …
Re-gate whether a `canSurvive` host query (or a `BlockMetadata` provider in a use hook) appears; if
it does, skip those cells before writing them and prove it in game with a block that cannot survive
on its support … `SELFTEST=cansurvive` inverting the cell."

### Per-part re-gate at `7ec3f5b` (`regate-slice24.log`)

| part | verdict | cite |
|---|---|---|
| `can_survive` hook (live game) | **present; own-blocks replace only** | `hooks/can_survive.rs:41-46`: `contract = "replace"`, `out = "survives"`, `scope = "block"`, target `GameLevel<'_>::native_can_survive`; "Answer only for your own blocks" (`:7`) |
| `can_survive_v2` (worldgen) | **present; own-blocks replace only** | `hooks/can_survive.rs:21-27`, target `mod_api::world::survival::native_can_survive_v2` |
| a host query `can_survive`/`can_place`/`is_valid_position`/`may_place` | **absent** | `grep -rn 'can_survive' mod_api_generated_host.rs` → 0; `grep -rn 'survive' host/levels.rs` → 0; `grep -rn 'fn can_place\|fn is_valid_position\|fn may_place' host/ block/` → 0 |
| `BlockMetadata` provider in a use hook | **reachable, but it cannot answer survival** | `UseOnEvent { stack, pos, face, hand, hit, player, player_entity_id }` (`mod_api_generated.rs:11915`); `host.block_states()` (`block_states.rs:69,73`) → `BlockStates`, `impl BlockMetadata` (`:80`) with exactly `name`/`property`/`with`/`of` (`block_metadata.rs:67-89`) |
| `BlockStates` query set | **19 methods, none survival-related** | `new, replaceable, destroy_speed, explosion_resistance, sound, has_block_entity, block_entity_type, map_color, definition, matches, states_of, light_emission, friction, is_solid_render, is_fire, is_redstone_conductor, requires_correct_tool, is_correct_tool_for_drops` (`block_states.rs`) |
| `update_shape` / `update_from_neighbour_shapes` | **not a canSurvive query** | both read the state already at `pos` (`let state = self.world.block(pos)`) and write nothing (`host/levels.rs:1336-1359`; pin `game/modding/native_entity_refs.rs:618-660`) |

**Verdict: `blocked(no-can-survive-query)` unchanged at `7ec3f5b`.**

Why the hook cannot stand in for the query: `dispatch_can_survive` selects parts by the state's own
block (`part_table.block_value(state)`, `mod_api_generated.rs:12426`), and this port registers no
blocks of its own (its content is the five stick items and their templates;
`grep -rn 'register_block\|block_key' src/` → 0). The placed cells are copies of arbitrary vanilla
blocks, so this mod's answer would never be consulted.

No version was made: the re-gate changed no product byte, so **0.2.26 stays delivered** (an
evidence-only slice is not a version). No in-game leg ran and no workaround was invented.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| `canSurvive` query | `blocked(no-can-survive-query)` (re-gated at `7ec3f5b`) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| `direction` option, player mode | `blocked(no-placement-state-query)` (unchanged) |
| option write side (options screen, keybinds, undo) | `blocked(no-client-to-server-action)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked re-gate: no canSurvive host query at pin 7ec3f5b, no product change and no in-game leg dispatched), no frames, no visual claim

CI: backend=none (no CI dispatch: blocked-symbol re-verification, no product change and no in-game assertion to run); no other backend tried

## Next slice

**The option write side, re-gated: a client action → payload → server component write** — from the
coverage row "option write side (options screen, keybinds, undo) |
`blocked(no-client-to-server-action)`". The pin has a payload surface the older verdict predates:
`PayloadsClientHost::send_payload_to_server` / `queue_payload_to_server` (`host/payloads.rs:48-75`,
the latter explicitly for screen hooks), the `serverbound_packet_body` receive hook, typed
protocols in `parts/payloads.rs` and `PayloadToken` checks. Re-gate first whether a mod may
register its own channel and whether a keybind/screen can reach it (`input_key` is a client
notice; the options screen would need `ScreenClick`). If the route lands, the in-game assertion:
with the Stickiest Stick in hand, trigger the option action, then read the held stack with
`ctl inventory` before (`constructionstick:direction = "target"`) and after (`"player"`) and
assert the component changed, `SELFTEST=option` inverting the expected value. Tier fit: **logic**
(the existing component read/write pair plus one payload round-trip). The `canSurvive` query stays
`blocked(no-can-survive-query)`, `direction = player`'s orientation
`blocked(no-placement-state-query)`, `placed_block` `blocked(no-place-event)` and the angel fall
guard the `on_ground` approximation until a fall-distance read exists.

## Slice 25 — the option write side: a key → payload → server component write (0.2.27, 2026-12-19)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice25.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.23** (`5dbcd212…`); **PR #2941 "Update
constructionstick 0.2.26" is OPEN** (head `submit/constructionstick-0.2.24`); the author
repo's newest release is `constructionstick-0.2.26` → next patch **0.2.27 unused**.
Manifest at the gate 0.2.26; delivered package at the gate 154,289 B `33ddcd16…` (0.2.26).
Jar census re-derived from `ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…ee19`,
278 entries): `basics/option/*`, `client/{KeybindHandler,StickScreen}.class` and
`network/{ModMessages,PacketStickOption,PacketStickOption$Handler}.class` are present.

Scoped goal (previous `## Next slice`, verbatim): "**The option write side, re-gated: a
client action → payload → server component write** …".

### Per-part re-gate at `7ec3f5b` (`regate-slice25.log`)

| part | verdict | cite |
|---|---|---|
| the mod registers its own channel | **LANDED** | `Registrar` includes `PayloadsRegistrar` (`generated/parts_modules.rs:85`); `impl dyn Registrar { fn payload_handlers() }` (`payload/registrar.rs:196-200`); `PayloadRegistrar::play_to_server(id, handler)` (`:114-126`, `methods!` call `:146`) → `add_payload` |
| the client sends | **LANDED** | `PayloadsClientHost::send_payload_to_server` (`host/payloads.rs:41-52`); `ClientHost` includes `PayloadsClientHost` (`generated/mod_api_generated_host.rs:17`); `queue_payload_to_server` for shared hosts (`:53-66`) |
| a key reaches it | **LANDED** | `KeyMappingsRegistrar::register_key_mapping` (`parts/key_mappings.rs:8-12`, `Registrar` supertrait); `KeyRegistration` (`client/key_mapping.rs:40-53`); `ClientInputClientHost::consume_click` (`host/client_input.rs:24-36`); `client_tick_pre` hands `&mut dyn ClientHost` (`generated/mod_api_generated.rs:5962`); the pin's own test `a_control_socket_key_counts_as_a_window_key` proves a ctl key counts as a window key |
| the server receives it | **LANDED** | `IPayloadContext` gives `player()` and `server_host() -> &mut dyn ServerHost` on the main thread (`payload.rs:284-312`); the raw `serverbound_packet_body` hook also exists (`hooks/serverbound_packet_body.rs`) |
| the held stack's component is written | **LANDED** | `ItemPlace::PlayerHand { player, hand }` (`block/item_place.rs:33-39`); `ItemPlace::exchange` (surface `handle:ItemPlace::exchange`, the battery's route); `ItemResource::with_component` |
| the options **screen** | **not this slice (client UI)** | `screen_click` is scoped `block_entity` keyed `block` (`hooks/screen_click.rs:6-19`) and this port registers no block or screen; `ScreensClientHost::mod_screen_open` exists, so a screen is expressible but is client-UI work above the logic tier |
| the `direction` value cycle | **pure** | `OptionEnum.next` ordinal arithmetic → `runtime::next_direction` |
| undo | **not ported** | upstream keeps the last operations per player; the port keeps no history |

All seven `surface.json` ids this route needs are stamped: `method:PayloadsRegistrar::add_payload`,
`method:prelude::PayloadsClientHost::{send,queue}_payload_to_server`,
`method:KeyMappingsRegistrar::register_key_mapping`,
`method:prelude::ClientInputClientHost::consume_click`, `method:IPayloadContext::server_host`,
`handle:ItemPlace::exchange`.

Upstream semantics re-derived (`KeybindHandler.java:19-25,61-80`,
`PacketStickOption.java:16-63`, `OptionEnum.java:60-74`, `StickOptions.java`): seven
keybinds, all unbound by default, `consumeClick` → `option.next()` →
`PacketStickOption(key, value, notify)`; the server handler reads the held stick, sets the
option and marks the inventory changed; `DIRECTION` is `TARGET(0), PLAYER(1)`, default
`TARGET`.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `next_direction(current)` (the `OptionEnum.next` cycle, the default read first); 1 new test (TDD red first, hosted: `E0425 cannot find function next_direction` ×4) |
| `src/support.rs` | `OPTION_PAYLOAD`, `CHANGE_DIRECTION_MAPPING`, `DIRECTION_OPTION`; `register_option_action` (the O key mapping + the serverbound payload), `option_key` (client tick: `consume_click` → `send_payload_to_server`), `OptionHandler` (`IPayloadHandler`), `apply_option` (held stick main hand then off hand, the component cycled through `ItemResource::with_component` + `ItemPlace::exchange` in a transaction), `held_stick` |
| `src/lib.rs` | `Hooks::client_tick_pre` → `support::option_key` |
| `tools/e2e.sh` | phase 27 (a `direction="target"` stick: press O → the stack reads `player`, press again → `target`), `held_direction`, `SELFTEST=option`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README option-write bullet + "not ported" list; manifest description; version 0.2.27 |

Deviations recorded: upstream binds no key by default (the port binds O because the
options screen is not ported; the pin's Controls can rebind it), the server computes the
next value from its authoritative stack (upstream computes it on the client from its copy),
there is no option chat message, and only the `direction` option is wired (the other six
keybinds stay unported).

### TDD red → green (hosted)

- **Red run 50443261683 failure** (groundbox, `ROUTE_DECISION backend=groundbox kind=full
  override=--backend (route said groundbox)`): the ladder's `cargo test` cannot compile the
  new test, `error[E0425]: cannot find function next_direction in this scope` ×4,
  `error: could not compile constructionstick (lib test) due to 4 previous errors`,
  `EXIT:101`; fmt `EXIT:0`; the e2e job skipped by the `needs: ladder` gate.
- Fmt-only red **50444855384 failure**: rustfmt's own diff on `src/support.rs` (the
  `host.transaction` line and the `handler` binding), fixed by hand from that diff.
- **Green run 50447429998 success** (groundbox): ladder `test result: ok. 78 passed; 0
  failed` + `EXIT:0` (fmt `EXIT:0`, clippy `EXIT:0`, 0 warnings); phase 27 `direction before
  the key: 'target'` → `direction after the key: 'player'` → `direction after a second key:
  'target'`; `PASS` + `EXIT:0`; inverted `SELFTEST=1` → `FAIL: the click placed 3 blocks,
  expected 4` + `EXIT:1`.
- **`SELFTEST=option` run 50449169468 success** (manual `gh workflow run … -f
  selftest_name=option -f runner_label=groundbox-2vcpu-ubuntu-2404`; `gh-slice.sh dispatch`
  has no `selftest_name` parameter): the default leg is `PASS` + `EXIT:0` again (ladder 78),
  and the inverted leg runs under `(selftest: must fail) SELFTEST=option inversion`:
  `FAIL: the key left direction 'player', expected target (the option write)` + `EXIT:1`.
  A first attempt **50448123277** is superseded: its inverted leg failed early in phase
  25b on a pre-existing harness aim race (`FAIL: cannot aim at the wall's south face at
  x=0`), not at phase 27, so it proves nothing for this assertion and is not counted.

### Ladder + package (hosted)

`constructionstick.hmod` **157,875 B**, SHA-256
`6816d32a7bfa385730e10fb99dabd092a9a8d5356c5c18e34db05604f40a2066`, version inside 0.2.27,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical (`BUILD_CMP=identical`);
`CHECK_EXIT=0`; `FITS_EXIT=0` (`7ec3f5b  made for`); deployed to the port root from run
50447429998 (`package-deployed.txt`); `verify-sdk-package.py constructionstick` **1/1**.

Visual: screenshots read-open 1 frame(s), sha256 8c4e96c713a448579b7c8c061075e2fb7befa2d3703956e8ff8ae8ed6cf38b6b, verdict recorded, PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full override=--backend (route said groundbox)); single backend: no other backend tried

The frame `option-write.png` (run 50447429998) shows the wall, the HUD, the selected stick
with its durability bar and the three chat lines reading the held stack
`constructionstick:direction` target → player → target, consistent with phase 27's parsed
assertions; the other frames belong to unchanged phases. Verdict text:
`../_shared/evidence/constructionstick-topup/visual-50447429998.txt`; every hash is in the
run's `shots-manifest.txt`; the PNGs were deleted locally (never committed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50447429998/` (and the
red runs 50443261683, 50444855384 and the inversion runs 50449169468 / superseded
50448123277); the e2e logs are copied to `../_shared/evidence/constructionstick/`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| option write side: key → payload → server component write (`direction`) | **tested** (0.2.27) — phase 27 (target → player → target); `SELFTEST=option` inverts it |
| the other six keybinds (lock, upgrades, random, open GUI, undo, show previous) | `not ported` — only `direction` is wired |
| options screen (`StickScreen`) | `not ported` — client UI; `mod_screen_open` + screen hooks exist, above the logic tier |
| undo | `not ported` — no operation history in the port |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.27)

> **Construction Sticks 0.2.27 — the option write side works from a key.** Pressing the port's
> direction key (O by default, rebindable in Controls) cycles the held stick's
> `constructionstick:direction` between `target` and `player`: the client consumes the key
> mapping's click, sends the option key over the port's own serverbound payload channel, and
> the server writes the component on the held stack in a transaction (upstream
> `KeybindHandler` + `PacketStickOption`). Proven in game: a stick carrying
> `direction="target"` read back `player` after one press and `target` after a second
> (`SELFTEST=option` inverts the assertion and the leg fails with `expected target`). The
> options screen, undo and the other six keybinds remain not ported; `direction = player`'s
> vanilla orientation, `canSurvive`, the `placed_block` trigger and the angel fall guard stay
> blocked/approximate at this pin.

## Next slice

**The remaining option keybinds on the write path (`lock`, `match`, `replace`, `random`)** —
from the coverage row "the other six keybinds | `not ported`". The payload round-trip now
exists (0.2.27), so the next slice registers one key per option (upstream
`KeybindHandler`'s `change_restriction`/`change_upgrade`/`toggle_random`, all unbound
there; the port needs a default key each, documented as the `direction` one is), and the
server's `apply_option` cycles the matching component value
(`runtime::next_lock`/`next_match`/`next_replace`/`next_random`, each a pure cycle over its
enum, TDD unit-tested first). In-game proof: with a stick carrying `lock="nolock"`, press
the lock key and read the held stack back as `horizontal`, then `vertical` on a second
press; `SELFTEST=optionlock` inverts the expected value, exactly as `SELFTEST=option`
does for direction. Re-gate first: the component writes are the same `ItemPlace::exchange`
path (landed), and `match`/`lock` read side already exists (0.2.11), so no new host
surface is expected. Tier fit: **logic** (the same key → payload → component write, more
options). The options screen and undo stay `not ported`, and `direction = player`'s
vanilla orientation, `canSurvive`, the `placed_block` trigger and the angel fall guard
stay blocked/approximate at this pin.

## Slice 26 — the remaining option keys: lock, match, replace, random (0.2.28, 2026-12-19)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice26.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.23**; **PR #2941 "Update constructionstick
0.2.27" is OPEN** (head `submit/constructionstick-0.2.24`), so the next patch **0.2.28**
was unused. Manifest at the gate 0.2.27; delivered package at the gate 157,875 B
`6816d32a…` (0.2.27). Jar census re-derived from `ConstructionSticks-1.21.1-1.5.0.jar`
(sha256 `b226f8b4…ee19`, 278 entries): `basics/option/*` (the LOCK/MATCH enums),
`client/KeybindHandler.class` and `network/PacketStickOption*.class` are present.

Scoped goal (previous `## Next slice`, verbatim): "**The remaining option keybinds on
the write path (`lock`, `match`, `replace`, `random`)** …".

### Re-gate of the path parts at `7ec3f5b`

No new host surface is needed: this slice reuses exactly the seven `surface.json` ids
slice 25 re-gated and found stamped (`method:PayloadsRegistrar::add_payload`,
`method:prelude::PayloadsClientHost::{send,queue}_payload_to_server`,
`method:KeyMappingsRegistrar::register_key_mapping`,
`method:prelude::ClientInputClientHost::consume_click`,
`method:IPayloadContext::server_host`, `handle:ItemPlace::exchange`). The option read
side already existed (`option_text`/`option_bool`), so one key per option only adds
registrations and one more server-side component branch.

Upstream semantics re-derived (`KeybindHandler.java:61-80`, `OptionEnum.java:69-75`,
`StickOptions.java:23-100,118-122`): `LOCK` is declared HORIZONTAL, VERTICAL,
NORTHSOUTH, EASTWEST, NOLOCK (default NOLOCK); `MATCH` is EXACT, SIMILAR, ANY (default
SIMILAR); `DIRECTION` is TARGET, PLAYER (default TARGET); `next()` is
`ordinal + 1 mod values()`; `replace`/`random` are `OptionBoolean`s the key handler
sets to `!get()` (`random` has upstream's `toggle_random`; `replace`, like `match`,
is screen-only upstream, so the port names its own key).

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `next_lock` and `next_match` (the `OptionEnum.next` cycle in the enum declaration order, default read first), `next_replace`/`next_random` (the `OptionBoolean` negation); 3 new tests (TDD red first) |
| `src/support.rs` | `LOCK/MATCH/REPLACE/RANDOM_OPTION`, `CHANGE_LOCK/CHANGE_MATCH/CHANGE_REPLACE/TOGGLE_RANDOM_MAPPING`, the `OPTION_KEYS` table (mapping, option, default key); `register_option_action` registers all five mappings, `option_key` sends each clicked one, `apply_option` writes the matching component (string for the enums, byte for the booleans) |
| `src/lib.rs` | `client_tick_pre` doc comment |
| `tools/e2e.sh` | `held_lock`, `held_match`, `held_flag`; phases 28 (lock nolock → horizontal → vertical), 28b (match similar → any → exact), 28c (replace 1 → 0), 28d (random 0 → 1); `SELFTEST=optionlock`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README option-key bullet; manifest description; version 0.2.28 |

Deviations recorded: upstream binds no key by default (the port binds O/K/M/R/V
because the options screen is not ported; the pin's Controls can rebind them), the
server computes the next value from its authoritative stack (upstream computes it on
the client from its copy), and there is no option chat message.

### TDD red → green (hosted)

- **Red run 50451620834 failure** (groundbox, `ROUTE_DECISION backend=groundbox kind=full`):
  the ladder's `cargo test` cannot compile the new tests, `error[E0425]: cannot find
  function next_lock/next_match/next_replace/next_random in this scope` ×16 (7 lock,
  5 match, 2 replace, 2 random), `error: could not compile constructionstick (lib test)
  due to 16 previous errors`, `EXIT:101`; fmt `EXIT:0`; the e2e job skipped by the
  `needs: ladder` gate.
- Fmt-only red **50452619241 failure** (github): rustfmt's own diff on `src/support.rs`
  (the three option tuples), fixed by hand from that diff.
- **Green run 50452993674 success** (github, `ubuntu-24.04`): ladder `test result: ok.
  81 passed; 0 failed` + `EXIT:0` (fmt `EXIT:0`, clippy `EXIT:0`, 0 warnings); default
  e2e `PASS` + `EXIT:0` with `lock nolock -> horizontal -> vertical`, `match similar ->
  any -> exact`, `replace 1 -> 0`, `random 0 -> 1`; generic inverted `SELFTEST=1` →
  `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`.
- **Delivered run 50457663794 success** (github, branch head `e76fe9a` with the port
  README committed on top of the prepared branch, because the package embeds it):
  ladder 81 tests `EXIT:0`; default e2e `PASS` + `EXIT:0`; **`SELFTEST=optionlock`
  inversion** under `(selftest: must fail) SELFTEST=optionlock inversion`:
  `lock before the key: 'nolock'` → `lock after the key: 'horizontal'` →
  `FAIL: the key left lock 'horizontal', expected vertical (the option write)` +
  `EXIT:1`. The earlier optionlock dispatch 50456042933 was cancelled while queued
  and superseded by this consolidated run.

### Ladder + package (hosted)

`constructionstick.hmod` **159,194 B**, SHA-256
`7a972d2f353139f633c5c24fd786fd42f8b803fec75ff4d6796880bbffcba63a`, version inside
0.2.28, `[native] horizon = 7ec3f5b…`; two hosted builds byte-identical
(`BUILD_CMP=identical`); `CHECK_EXIT=0`; `FITS_EXIT=0`; deployed to the port root from
run 50457663794 (`package-deployed.txt`); `verify-sdk-package.py constructionstick`
**1/1** (every packed file matches the tree, README included).

Visual: screenshots read-open 2 frame(s), sha256 9eb1b15a19b59c687f1ce55ffddc6cf9729f66707195ae3a49f1f6ca6877f9da (50452993674), 3458371fb3f5ad0250852d819d0187b4e4144d69f16b4a8075b7f624eecfa6b4 (50457663794, delivered), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Both `option-lock-write.png` frames show the wall, the HUD, the held stick and three
chat lines reading `constructionstick:lock` `nolock` → `horizontal` → `vertical`,
consistent with phase 28's parsed assertions (the delivered frame differs only by the
player name). Contradiction: none. The other frames belong to unchanged phases;
verdict texts: `../_shared/evidence/constructionstick-topup/visual-50452993674.txt`
and `visual-50457663794.txt`; every hash is in the run's `shots-manifest.txt`; the
PNGs were deleted locally (never committed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50452993674/` and
`run-50457663794/` (plus the red runs 50451620834, 50452619241); the e2e logs are
copied to `../_shared/evidence/constructionstick/`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| option write side: lock key → payload → server component write | **tested** (0.2.28) — phase 28 (nolock → horizontal → vertical); `SELFTEST=optionlock` inverts it |
| option write side: match key | **tested** (0.2.28) — phase 28b (similar → any → exact) |
| option write side: replace key | **tested** (0.2.28) — phase 28c (1 → 0) |
| option write side: random key | **tested** (0.2.28) — phase 28d (0 → 1) |
| option write side: direction key | **tested** (0.2.27) — phase 27, unchanged |
| upgrade-cycle key (`change_upgrade`) | `not ported` — the upgrades list is read-only through keys |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| undo | `not ported` — no operation history in the port |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.28)

> **Construction Sticks 0.2.28 — every remaining option has a key.** The port's option
> keys (O direction, K lock, M match, R replace, V random; rebindable in Controls)
> cycle the held stick's matching component through the port's payload channel: the
> lock through horizontal/vertical/northsouth/eastwest/nolock, the match through
> exact/similar/any, and the replace/random booleans toggled, each written by the
> server on the authoritative stack in a transaction (upstream `KeybindHandler` +
> `PacketStickOption`). Proven in game: a `lock="nolock"` stick read back
> `horizontal` after one press and `vertical` after a second, a `match="similar"`
> stick `any` then `exact`, `replace=true` read 0 and `random=false` read 1
> (`SELFTEST=optionlock` inverts the lock assertion and the leg fails with
> `expected vertical`). The options screen, undo and the upgrade-cycle key remain not
> ported; `direction = player`'s vanilla orientation, `canSurvive`, the
> `placed_block` trigger and the angel fall guard stay blocked/approximate at this
> pin.

## Next slice

**The upgrade-cycle key (`change_upgrade`)** — from the coverage row "upgrade-cycle
key | `not ported`". Upstream `KeybindHandler` cycles the selected upgrade
(`StickUpgradesSelectable.next()`), which changes the action the next click runs. The
write side is the same payload → component route; the port's `upgrades` component is an
ordered list whose first entry is the active action (`runtime::action_of`), so the slice
rotates that list (`runtime::next_upgrade`, a pure rotation, TDD unit-tested first) and
registers one more key (U). In-game proof: `option_stick constructionstick:upgrades
'["constructionstick:angel","constructionstick:destruction"]'`, `ctl key u tap`, then
`ctl command "data get entity @s SelectedItem"` reads the held stack back as
`constructionstick:upgrades: ["constructionstick:destruction","constructionstick:angel"]`,
and `click_wall` drops `wall_count minecraft:stone` from 3 to 0 (the destruction action)
instead of placing the angel far cell; `SELFTEST=optionupgrade` inverts the expected
first entry. Re-gate first: the component write is the same `ItemPlace::exchange` path
(landed), and no new host surface is expected. Tier fit: **logic**. The options screen
and undo stay `not ported`, and `direction = player`'s vanilla orientation,
`canSurvive`, the `placed_block` trigger and the angel fall guard stay
blocked/approximate at this pin.

## Slice 27 — the upgrade-cycle key: rotate the active upgrade (0.2.29, 2026-12-19)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice27.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.23**; **PR #2941 "Update constructionstick
0.2.28" is OPEN** (head `submit/constructionstick-0.2.24`), so the next patch **0.2.29**
was unused. Manifest at the gate 0.2.28; delivered package at the gate 159,194 B
`7a972d2f…` (0.2.28). Jar census re-derived from `ConstructionSticks-1.21.1-1.5.0.jar`
(sha256 `b226f8b4…ee19`, 278 entries): `basics/option/StickUpgradesSelectable.class`,
`client/KeybindHandler.class` and `network/PacketStickOption*.class` are present.

Scoped goal (previous `## Next slice`, verbatim): "**The upgrade-cycle key
(`change_upgrade`)** …".

### Re-gate of the path parts at `7ec3f5b`

No new host surface: this slice reuses exactly the seven `surface.json` ids slice 25
re-gated and found stamped (`method:PayloadsRegistrar::add_payload`,
`method:prelude::PayloadsClientHost::{send,queue}_payload_to_server`,
`method:KeyMappingsRegistrar::register_key_mapping`,
`method:prelude::ClientInputClientHost::consume_click`, `method:IPayloadContext::server_host`,
`handle:ItemPlace::exchange`). The component read side already existed (`upgrades_option`),
so the key only adds one registration and one server-side branch that rotates the list.

Upstream semantics re-derived (`KeybindHandler.java`, `StickUpgradesSelectable`): the
`change_upgrade` key calls `next()` on the selected upgrade, which changes the action the
next click runs. The port's `constructionstick:upgrades` component is an ordered list whose
first entry is the active action (`runtime::action_of`), so the cycle is a rotation of that
list (first entry to the end); a list with fewer than two entries has nothing to cycle to.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `next_upgrade(upgrades)` (the rotation, pure); 1 new test (TDD red first, hosted: `E0425 cannot find function next_upgrade` ×4) |
| `src/support.rs` | `CHANGE_UPGRADE_MAPPING` (`change_upgrade`), `UPGRADE_OPTION` (`upgrades`), the sixth `OPTION_KEYS` row (U), the `apply_option` branch that rotates the held stick's list through `ItemResource::with_component` + `ItemPlace::exchange` (skipping an empty/single list so no empty component is written) |
| `tools/e2e.sh` | `held_upgrades()`; `option_stick` takes an optional stick id; phase 29 (a copper stick carrying `[angel, destruction]`: the U key rotates it to `[destruction, angel]`, then one click empties the 3-block wall and leaves the angel far cell air); `SELFTEST=optionupgrade`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README option-key bullet; manifest description; version 0.2.29 |

Deviations recorded: upstream binds no key by default (the port binds U because the
options screen is not ported; the pin's Controls can rebind it), the server computes the
next list from its authoritative stack (upstream computes it on the client from its copy),
and there is no option chat message.

### TDD red → green (hosted)

- **Red run 50462127601 failure** (groundbox): the ladder's `cargo test` cannot compile the
  new test, `error[E0425]: cannot find function next_upgrade in this scope` ×4,
  `error: could not compile constructionstick (lib test) due to 4 previous errors`,
  `EXIT:101`; fmt `EXIT:0`; the e2e job skipped by the `needs: ladder` gate.
- **First green attempt 50464135599 failure** (groundbox): ladder green (82 tests,
  `EXIT:0`), e2e `FAIL: the rotated click removed 1 wall block(s), expected 3 (the
  destruction action)` + `EXIT:1` after `upgrades after the key: 'constructionstick:destruction,constructionstick:angel'`
  (the rotation itself worked). Root cause, from the config defaults: the wooden tier's
  destruction limit is **1**, copper's **3** (`destruction = 1` / `3`), so a wooden stick
  cannot empty the 3-block wall. Fix: `option_stick` gained an optional stick id and phase
  29 arms a **copper** stick, whose destruction limit matches the brief's 3-block wall.
- **Green run 50464921886 success** (groundbox, `ROUTE_DECISION backend=groundbox kind=full`):
  ladder `test result: ok. 82 passed; 0 failed` + `EXIT:0` (fmt `EXIT:0`, clippy `EXIT:0`,
  0 warnings); default e2e `PASS` + `EXIT:0` (phase 29: `upgrades before the key:
  'constructionstick:angel,constructionstick:destruction'` → after `'constructionstick:destruction,constructionstick:angel'`,
  `wall stone 3 -> 0`, `far cell minecraft:air -> minecraft:air`); generic inverted
  `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1`. Its package
  (157,397 B) embedded an older README, so it was superseded.
- **Delivered run 50468093937 success** (groundbox, manual `gh workflow run … -f
  selftest_name=optionupgrade` because `gh-slice.sh dispatch` has no `selftest_name`
  parameter, after committing README.md to the test branch: `prepare` does not carry it and
  the package embeds it): ladder 82 tests `EXIT:0`; default e2e `PASS` + `EXIT:0`;
  **`SELFTEST=optionupgrade` inversion** under `(selftest: must fail) SELFTEST=optionupgrade
  inversion`: `FAIL: the key left upgrades 'constructionstick:destruction,constructionstick:angel'
  first, expected constructionstick:angel (the option write)` + `EXIT:1`.

### Ladder + package (hosted)

`constructionstick.hmod` **159,864 B**, SHA-256
`0e2f275aa4b9820a50afb59cbeb06c915a33a6edbdcc689f57e74fefc82bd0c3`, version inside
0.2.29, `[native] horizon = 7ec3f5b…`; two hosted builds byte-identical
(`BUILD_CMP=identical`); `CHECK_EXIT=0`; `FITS_EXIT=0`; deployed to the port root from
run 50468093937 (`package-deployed.txt`); `verify-sdk-package.py constructionstick`
**1/1** (every packed file matches the tree, README included).

Visual: screenshots read-open 1 frame(s), sha256 8e990b02f6b723b2321d2501e593a513a198f773fbb5005a4df3de5418eb9cac, verdict recorded, PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full); single backend: no other backend tried

The frame `option-upgrade-write.png` (delivered run 50468093937) shows the arena after the
rotated click (the wall column gone, the far side empty), the HUD and the chat lines
reading the held copper stick's `constructionstick:upgrades` `[angel, destruction]` →
`[destruction, angel]`, consistent with phase 29's parsed assertions. Verdict text:
`../_shared/evidence/constructionstick-topup/visual-50468093937.txt`; the hash is in the
run's `shots-manifest.txt`; the PNGs were deleted locally (never committed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50468093937/` (and the
red run 50462127601, the first failed green attempt 50464135599 and the superseded green
50464921886); the delivered e2e logs are copied to
`../_shared/evidence/constructionstick/e2e-hosted-50468093937-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| upgrade-cycle key (`change_upgrade`): key → payload → rotated `upgrades` list, changing the next click's action | **tested** (0.2.29) — phase 29 (angel,destruction → destruction,angel; the click empties the 3-block wall and places no far cell); `SELFTEST=optionupgrade` inverts it |
| option write side: direction/lock/match/replace/random keys | **tested** (0.2.27/28) — phases 27–28d, unchanged |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| undo | `not ported` — no operation history in the port |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.29)

> **Construction Sticks 0.2.29 — the upgrade key changes the active action.** The port's
> upgrade key (U by default, rebindable in Controls) rotates the held stick's
> `constructionstick:upgrades` list: the next installed upgrade becomes the first entry,
> which is the active action (`action_of`), so the next click runs it. The client sends
> the option over the port's payload channel and the server rotates the authoritative
> stack in a transaction (upstream `KeybindHandler` + `StickUpgradesSelectable.next`).
> Proven in game: a copper stick carrying `[angel, destruction]` read back
> `[destruction, angel]` after one press, and the same click then removed the whole
> three-block wall while placing nothing in the angel far cell
> (`SELFTEST=optionupgrade` inverts the expected first entry and the leg fails with
> `expected constructionstick:angel`). The options screen, undo, the open-GUI and
> show-previous keys remain not ported; `direction = player`'s vanilla orientation,
> `canSurvive`, the `placed_block` trigger and the angel fall guard stay
> blocked/approximate at this pin.

## Next slice

**The undo key and one-operation history** — from the coverage row "undo | `not ported` —
no operation history in the port". Upstream keeps the last operations per player and the
undo key reverts the previous job; the payload route is the same `constructionstick:option`
channel this slice already extends, and the pin's `AttachmentStore` can keep the history
server-side. The slice records the cells one job wrote (block id + previous state + item
cost) per player, registers the undo key, and on press reverts the last job (restoring the
removed blocks or taking back the placed ones and returning the supply), TDD unit-tested
first for the history record/revert of a pure job (`runtime::undo_journal`). In-game proof:
place a 3-block plane with a wooden stick, press the undo key, and read the plane back as
air with the 3 stone items returned to the inventory; `SELFTEST=optionundo` inverts the
expected plane count. Re-gate first: `AttachmentStore` (`store`/`saved`/`decoded`) is a
stamped surface, and no new host surface is expected beyond it. Tier fit: **logic** (the
same key → payload → server write, plus a saved attachment). The options screen, open-GUI
and show-previous keys stay `not ported`, and `direction = player`'s vanilla orientation,
`canSurvive`, the `placed_block` trigger and the angel fall guard stay
blocked/approximate at this pin.

## Slice 28 — the undo key and one-operation history (0.2.30, 2026-12-19)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice28.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.23**; **PR #2941 "Update constructionstick
0.2.29" is OPEN** (head `submit/constructionstick-0.2.24`), so the next patch **0.2.30**
was unused. Manifest at the gate 0.2.29; delivered package at the gate 159,864 B
`0e2f275a…` (0.2.29). Jar census re-derived from `ConstructionSticks-1.21.1-1.5.0.jar`
(sha256 `b226f8b4…ee19`, 278 entries): `stick/undo/{ISnapshot,PlaceSnapshot,
DestroySnapshot,ReplaceSnapshot,UndoHistory,UndoHistory$HistoryEntry,
UndoHistory$PlayerEntry}.class` and `network/{PacketQueryUndo,PacketUndoBlocks}.class`
are present.

Scoped goal (previous `## Next slice`, verbatim): "**The undo key and one-operation
history** …".

### Re-gate of the path parts at `7ec3f5b`

`AttachmentStore` is a stamped surface: `trait:AttachmentStore` with
`method:AttachmentStore::{store,saved,decoded,discard,queue_sync,holds}`, and the typed
`handle:AttachmentType::{get,get_existing,has,set,remove,sync_data,with_decoded}`
(`surface.json`). No new host surface was needed beyond it: the saved history rides the
player attachment, and the undo key reuses the option payload route slice 25 registered
(`method:PayloadsRegistrar::add_payload`,
`method:prelude::PayloadsClientHost::send_payload_to_server`,
`method:KeyMappingsRegistrar::register_key_mapping`,
`method:prelude::ClientInputClientHost::consume_click`, `method:IPayloadContext::server_host`).

Upstream semantics re-derived (`UndoHistory.java`, `ISnapshot`, `PlaceSnapshot.java`,
`DestroySnapshot.java`, `ReplaceSnapshot.java`, `KeybindHandler.java`, `ItemStick.java:55`):
the history keeps the last `ConstructionConfig.UNDO_HISTORY` (default 3) jobs **per
player UUID**; holding the undo key (or show-previous) and right-clicking a position
within 3 blocks of the last job restores it. `PlaceSnapshot.restore` removes the placed
block and returns its item; `DestroySnapshot.restore` places the destroyed block back;
`ReplaceSnapshot.canRestore` is `false`, so a replacement job cannot be undone. A
`HistoryEntry` carries its level (an undo in another dimension is refused), and a
successful undo removes the entry and adds the items to the inventory (or drops them).

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `UndoCell` (pos, before, after, cost), `UndoJob` (dimension + cells, `new`/`record`/`is_empty`/`len`), `UndoStep`, `undo_journal` (reverse write order, skipping unchanged cells), `UndoHistory` (`jobs`/`from_jobs`/`record(job, cap)`/`last`/`remove_last`/`len`/`is_empty`); 5 new tests + 1 support codec test (TDD red first, hosted: 17 errors, all the missing undo symbols) |
| `src/support.rs` | `UNDO_MAPPING`/`UNDO_OPTION`, the seventh `OPTION_KEYS` row (Z), the `apply_option` undo branch, the `constructionstick:undo_history` player `AttachmentType` with its NBT codec (`encode_history`/`decode_history`/`saved_string`/`tag_of`), `undo_last` (pre-resolve every state, pop the job, restore in reverse, return each cost), `record_undo` (capped by `misc.UndoHistory`), `record_cell`; the construction/angel/air placement and the destruction action record their executed writes |
| `tools/e2e.sh` | phase 30 (a 3-block plane from a wooden stick: plane 0 → 3 and stone 64 → 61, then the undo key: plane 0 and stone 64), `EXPECT_UNDO_PLANE`, `SELFTEST=optionundo`; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README undo bullet + "not ported" list; manifest description; version 0.2.30 |

Deviations recorded: upstream binds no key by default and the undo is a held key plus a
right click near the last job; the port binds the undo to a Z key press over the option
payload channel (the options screen and the key-state query are not ported), so it does
not check the 3-block proximity. The port restores the cell's previous state (upstream
`PlaceSnapshot.restore` removes the placed block and leaves air where a replaceable cell
stood). The history is a saved player attachment (upstream keeps it in memory and drops
it on logout). Replacement jobs are not recorded (upstream's `ReplaceSnapshot.canRestore`
is false, and the dropped old block would make a restored one a duplicate). The stick's
wear is not repaired by an undo (upstream's restore does not repair it either).

### TDD red → green (hosted)

- **Red run 50470963186 failure** (github, ubuntu-24.04): the ladder's `cargo test` cannot
  compile the new tests, `error[E0422]`/`E0425`/`E0433` on every new undo symbol,
  `error: could not compile constructionstick (lib test) due to 17 previous errors`,
  `EXIT:101`; fmt `EXIT:0`; the e2e job skipped by the `needs: ladder` gate.
- Fmt-only red **50474403880 failure**: rustfmt's own diff on `src/support.rs` (the
  `dimension` insert), fixed by hand from that diff.
- **Green run 50475443102 success** (github, `ROUTE_DECISION backend=github kind=full
  runner_label=ubuntu-24.04`): ladder `test result: ok. 88 passed; 0 failed` + `EXIT:0`
  (fmt `EXIT:0`, clippy `EXIT:0`), default e2e `PASS` + `EXIT:0` (phase 30:
  `undo phase: plane stone 0 -> 3; stone 64 -> 61` → `after the undo key: plane stone 0;
  stone 64`), inverted `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` +
  `EXIT:1`.
- **Delivered run 50477785738 success** (manual `gh workflow run … -f
  selftest_name=optionundo` because `gh-slice.sh dispatch` has no `selftest_name`
  parameter): ladder 88 tests `EXIT:0`; default e2e `PASS` + `EXIT:0`;
  **`SELFTEST=optionundo` inversion** under `(selftest: must fail) SELFTEST=optionundo
  inversion`: `FAIL: the undo key left 0 plane block(s), expected 3 (the undo)` +
  `EXIT:1`.

### Ladder + package (hosted)

`constructionstick.hmod` **165,807 B**, SHA-256
`4a76da61e90e3d77abe56896f276579b6a03795b5f3cae12759ed44ea0671853`, version inside
0.2.30, `[native] horizon = 7ec3f5b…`; two hosted builds byte-identical
(`BUILD_CMP=identical`, and both runs produced the same sha); `CHECK_EXIT=0`;
`FITS_EXIT=0` (`7ec3f5b  made for`); deployed to the port root from run 50477785738
(`package-deployed.txt`); `verify-sdk-package.py constructionstick` passes.

Visual: screenshots read-open 1 frame(s), sha256 1b12d5d62a1d91b3241e62110ad347457eba0f7df5ac0f54b138831324fad32e, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

The frame `undo-key.png` (delivered run 50477785738) shows the arena after the undo key:
no plane blocks stand between the player and the wall, and the hotbar's stone stack reads
64 (the three items the click paid are back); the chat pane carries only the phase's
setup lines (the undo key prints nothing). The frame corroborates the item return and
the cleared plane view; the exact plane count is the parsed assertion the
`SELFTEST=optionundo` leg inverts. Verdict text:
`../_shared/evidence/constructionstick-topup/visual-50477785738.txt`; the hashes are in
the runs' `shots-manifest.txt`; the PNGs were deleted locally (never committed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-50477785738/` (and the
red runs 50470963186, 50474403880 and the green 50475443102); the e2e logs are copied to
`../_shared/evidence/constructionstick/`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| undo key + one-operation history: key → payload → saved player history → restore + item return | **tested** (0.2.30) — phase 30 (plane 0 → 3, stone 64 → 61; after the undo plane 0, stone 64); `SELFTEST=optionundo` inverts it |
| destruction job's undo (restore the removed blocks) | recorded by the port (`DestroySnapshot` restorable upstream) but not asserted in game yet |
| replacement job's undo | `not ported` — upstream `ReplaceSnapshot.canRestore` is false |
| option write side: direction/lock/match/replace/random/upgrade keys | **tested** (0.2.27–0.2.29) — phases 27–29, unchanged |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Changelog (0.2.30)

> **Construction Sticks 0.2.30 — the undo key reverts the last job.** The port's undo key
> (Z by default, rebindable in Controls) restores the player's newest stick job: each job
> records the cells it changed (the state before, the state written and the item it cost)
> in a saved per-player history capped by `misc.UndoHistory` (default 3), and the undo
> restores them in reverse order, returning the items (upstream `UndoHistory` +
> its snapshots). Proven in game: a wooden stick placed a 3-block plane (plane 0 → 3,
> stone 64 → 61) and one press of the undo key took it back to air and returned the 3
> stone (`SELFTEST=optionundo` inverts the plane count and the leg fails with
> `expected 3 (the undo)`). The options screen, the open-GUI and show-previous keys remain
> not ported; `direction = player`'s vanilla orientation, `canSurvive`, the `placed_block`
> trigger and the angel fall guard stay blocked/approximate at this pin.

## Next slice

**The destruction job's undo, asserted in game** — the coverage row "destruction job's
undo | recorded by the port … but not asserted in game yet". The journal and the restore
path already exist (a destruction job records each removed cell with its destroyed state
and no item cost), so the slice extends the harness with a destruction phase: place a
3-block wall, arm the copper destruction stick, click the wall (wall stone 3 → 0), press
the undo key, and read the wall back as 3 stone with no item returned (the blocks were
voided, not paid). `SELFTEST=optiondestructundo` inverts the expected wall count. The
concrete `ctl` assertion: `wall_stone` (the `ctl blocks -2 100 0 2 102 0` count) is 3
after the undo, and `ctl block 0 101 0` reads `minecraft:stone`; the stone inventory
count is unchanged by the undo. Tier fit: **logic** (the same journal and attachment,
one more action's writes). The options screen, open-GUI and show-previous keys stay
`not ported`; the other gaps are unchanged.

## Slice 29 — the destruction job's undo, asserted in game (0.2.30 kept, evidence-only, 2026-12-19)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice29.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.23**; **PR #2941 "Update constructionstick 0.2.30"
is OPEN** (head `submit/constructionstick-0.2.24`), and the author repo's newest release is
`constructionstick-0.2.30`, so no version was free without inventing one. Manifest at the
gate 0.2.30; delivered package at the gate 165,807 B `4a76da61…` (0.2.30). Jar census
re-derived from `ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…ee19`, 278 entries):
`stick/action/ActionDestruction.class`, `stick/undo/{ISnapshot,PlaceSnapshot,DestroySnapshot,
ReplaceSnapshot,UndoHistory,UndoHistory$HistoryEntry,UndoHistory$PlayerEntry}.class` and
`network/{PacketQueryUndo,PacketUndoBlocks}.class` are present.

Scoped goal (previous `## Next slice`, verbatim): "**The destruction job's undo, asserted in
game** … Build a 3-block wall, arm the copper destruction stick, click it (wall stone 3 → 0),
press the undo key, then assert with `ctl` that `wall_stone` (`ctl blocks -2 100 0 2 102 0`) is
**3** again and `ctl block 0 101 0` reads `minecraft:stone`, with the stone inventory count
unchanged by the undo … `SELFTEST=optiondestructundo` inverts the expected wall count."

### Re-gate at `7ec3f5b`

No new host surface: the slice reuses exactly what slice 28 re-gated and used
(`trait:AttachmentStore` with `store/saved/decoded`, `handle:AttachmentType::{get,get_existing,set}`,
`method:PayloadsRegistrar::add_payload`,
`method:prelude::PayloadsClientHost::send_payload_to_server`,
`method:KeyMappingsRegistrar::register_key_mapping`,
`method:prelude::ClientInputClientHost::consume_click`, `method:IPayloadContext::server_host`,
`LevelRef::set_block`). Upstream semantics re-derived (`DestroySnapshot.getRequiredItems` is
`ItemStack.EMPTY`, `restore` puts the destroyed state back; `UndoHistory.HistoryEntry.undo`
gives back `getRequiredItems` per restored snapshot): a destroyed cell is journalled with its
destroyed state as `before`, air as `after` and **no cost**, so the undo restores it and
returns no item. The port already records exactly that in `destroy_on_block`
(`record_cell(…, Some(state), air, None)`), which slice 28 saved in the player attachment.

### What changed

| File | Change |
|---|---|
| `tools/e2e.sh` | phase 31: a 3-block stone column, a copper stick carrying `constructionstick:upgrades=["constructionstick:destruction"]`, one click (wall stone 3 → 0, stone 64 → 64), then the undo key (Z): wall stone back to 3, `ctl block 0 101 0` = `minecraft:stone`, stone still 64; `EXPECT_UNDO_WALL` (3; `SELFTEST=optiondestructundo` inverts it to 0); one guarded `ctl screenshot` after the undo; header + PASS line |

No packed file changed: `src/`, `assets/`, `data/`, `Cargo.toml`, `horizon-mod.toml` and
`README.md` are untouched, so the delivered package stays 0.2.30 (`4a76da61…`, rebuilt twice
byte-identical by the hosted ladder). No runtime unit test was added: the destruction journal
is the same `undo_journal` already pinned by `an_undo_journal_reverts_a_job_newest_first`
(and a test-only edit to a packed source file would change the package bytes and force a
0.2.31 for zero behaviour, which the evidence-only ruling forbids). The new assertion is the
in-game phase.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

- **Run 50484049695 success** (`workflow_dispatch`, `selftest_name=optiondestructundo`,
  ubuntu-24.04): the first observation of phase 31. Default e2e `PASS` + `EXIT:0` with
  `destruction phase: wall stone 3 -> 0; stone 64 -> 64` → `after the undo key: wall stone 3;
  clicked cell: minecraft:stone; stone 64`; inverted `SELFTEST=optiondestructundo`:
  `FAIL: the undo key left 3 wall block(s), expected 0 (the destruction undo)` + `EXIT:1`;
  ladder 88 passed. Its package (163,206 B `8c2b6ea3…`) embedded the author repo's `main`
  README, not the port's, so `verify-sdk-package.py` refused it (README.md differs) and it is
  **superseded**: the port README was committed to the test branch (`f4a19cf`) and the
  pipeline re-dispatched.
- **Run 50488336034 success** (the delivered run, branch head `f4a19cf`, same
  `selftest_name=optiondestructundo`): ladder `test result: ok. 88 passed; 0 failed` +
  `EXIT:0` (fmt `EXIT:0`, clippy `EXIT:0`, 0 warnings); default e2e `PASS` + `EXIT:0`
  (phase 31 lines above, verbatim in `../_shared/evidence/constructionstick/
  e2e-hosted-50488336034-default.log`); inverted leg `FAIL: the undo key left 3 wall block(s),
  expected 0 (the destruction undo)` + `EXIT:1`
  (`e2e-hosted-50488336034-selftest-optiondestructundo.log`).
- Queue note: run 50484049695 sat queued ~30 min and the queue watchdog recorded
  `queue-stalled … age=1818s` (an observation signal, not a run failure); Sengi credits,
  Groundbox free minutes and the CircleCI token were all unavailable, so the GitHub queue was
  the only route. Both runs then completed.

Visual: screenshots read-open 1 frame(s), sha256 9de36f44ce938912d2b871f3586061a66e0a83d6c305a61dc7e53fe3ac74f355, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

The frame `undo-destruction.png` shows the arena after the undo key: the 3-block stone
column stands in front of the player again, the hotbar holds the copper stick and a stone
stack reading 64, and the chat carries only the phase's setup lines (the undo key prints
nothing) — consistent with phase 31's parsed assertions, no contradiction. Verdict text:
`../_shared/evidence/constructionstick-topup/visual-50488336034.txt`; the PNGs of both runs
were deleted locally after the hash record (never committed).

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| destruction job's undo (restore the removed blocks, return no item) | **tested** (0.2.30 package) — phase 31: wall stone 3 → 0 → 3, clicked cell stone, stone 64 unchanged; `SELFTEST=optiondestructundo` inverts the wall count |
| undo key + one-operation history (placement) | **tested** (0.2.30) — phase 30, unchanged |
| replacement job's undo | `not ported` — upstream `ReplaceSnapshot.canRestore` is false |
| the undo's `canRestore` guard (occupied target, colliding entity) | `not ported` — the port restores unconditionally; upstream `DestroySnapshot.canRestore` checks emptiness and entities |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

No changelog: no version was made (an evidence-only slice is not a version; the delivered package is byte-identical).

## Next slice

**The undo's `canRestore` guard, asserted in game** — from the coverage row "the undo's
`canRestore` guard | `not ported`". Upstream refuses the whole undo when any snapshot cannot
be restored: `DestroySnapshot.canRestore` requires the cell to be in world bounds,
`mayInteract`, and (survival) empty or replaceable with no colliding entity; the port
currently overwrites whatever stands there. In-game proof: destroy the 3-block wall, place a
stone block in one of its cells, press the undo key, and assert with `ctl` that the wall
reads 2 restored stone + the player's block (not 3) and the history entry still holds (a
second undo after clearing the cell restores the rest); `SELFTEST=optionundoguard` inverts
the expected wall count. Re-gate first: `may_interact`, `block_states.replaceable` and
`entities_in` are all stamped (slices 3/9), so no new host surface is expected. Tier fit:
**logic** (one pure rule over the journal plus the existing attachment). The options screen,
open-GUI and show-previous keys stay `not ported`, and `direction = player`'s orientation,
`canSurvive`, the `placed_block` trigger and the angel fall guard stay blocked/approximate.

## Slice 30 — the undo's `canRestore` guard, asserted in game (0.2.31, 2026-12-21)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice30.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.30**; **no open constructionstick PR** (checked
2026-12-21) and the author repo's newest release is `constructionstick-0.2.30`, so **0.2.31**
is the next unused version. Manifest at the gate 0.2.31 (the stopped in-flight session had
bumped it); delivered package at the gate was still 0.2.30's 165,807 B `4a76da61…`. Jar
census re-derived from `ConstructionSticks-1.21.1-1.5.0.jar` (sha256
`b226f8b4c31d65f1aba7af22a6f840abda7ef1d3ba38706fb793606c6d00ee19`, 278 entries):
`stick/undo/{ISnapshot,PlaceSnapshot,DestroySnapshot,ReplaceSnapshot,UndoHistory,
UndoHistory$HistoryEntry,UndoHistory$PlayerEntry}.class` and
`network/{PacketQueryUndo,PacketUndoBlocks}.class` are present.

Scoped goal (previous `## Next slice`, verbatim): "**The undo's `canRestore` guard, asserted
in game** … Destroy the 3-block wall, place a stone block in one of its cells, press the undo
key, and assert with `ctl` that the wall reads 2 restored stone + the player's block (not 3)
and the history entry still holds (a second undo after clearing the cell restores the rest);
`SELFTEST=optionundoguard` inverts the expected wall count."

### Re-gate at `7ec3f5b`

No new host surface: the guard reads `trait:AttachmentStore` (`get_existing`/`set`, the saved
history), `method:LevelRef::block_state`, `method:PlayerRef::may_interact`,
`method:HostBlockStates::replaceable`, `method:LevelRef::{block_shape,entities_in}`,
`method:Host::block_state_id`, `method:LevelRef::set_block`, and
`method:EntityRef::{classification,kind,bounding_box}`. All are stamped and already used by
this port (slices 3/9/28). Upstream semantics re-derived (`ISnapshot.java`,
`DestroySnapshot.canRestore`): the position is in world bounds and `mayInteract`; creative
ignores the rest; survival also needs the cell empty or replaceable and no living entity
colliding with the restored block (`StickUtil.entitiesCollidingWithBlock`). `PlaceSnapshot`
answers `true` always.

### What changed

The `can_restore` rule, the `UndoWorld` queries and `undo_attempt`/`settle_last` were written
by the stopped in-flight session and are part of this slice; the top-up finished them:

| File | Change |
|---|---|
| `src/runtime.rs` | `RestoreWorld` (the four world queries), `can_restore` (`DestroySnapshot.canRestore`: bounds + `mayInteract`, creative short-circuit, survival emptiness + entity collision), `UndoAttempt` (restorable steps newest first + refused cells kept), `undo_attempt`, `UndoHistory::settle_last`; `UndoJob` gained a `guarded` flag with `guarded()`/`is_guarded()`, so a **placement** job's undo is never refused (`PlaceSnapshot.canRestore` is true). New tests: `a_restore_needs_a_clear_cell_and_a_permitted_player`, `an_undo_attempt_keeps_the_cells_it_cannot_restore` (guarded), `a_placement_undo_ignores_the_world_guard`, `a_guarded_undo_settles_the_history_entry` |
| `src/support.rs` | `UndoWorld` implements the queries (`block_state` for in-world, `may_interact`, air/replaceable for clear, the restored block's collision shape against living entities for obstruction), `undo_last` restores the allowed steps and settles the entry with the refused cells, `UndoWorld` + `settle_last`; the history codec carries the job's `guarded` byte (a 0.2.30 save has none and decodes unguarded); the destruction journal is created guarded; the codec test round-trips an unguarded placement job and a guarded destruction job |
| `tools/e2e.sh` | phase 32: a 3-block stone wall, the copper destruction stick clicked (wall stone 3 → 0), a dirt block in the middle cell, the undo key: wall stone 2 and the cell still dirt, then the cell cleared and a second undo: wall stone 3; `EXPECT_UNDO_GUARD` (2; `SELFTEST=optionundoguard` inverts it to 3), one guarded screenshot; header + PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README undo text; manifest description; version 0.2.31 |

Deviations recorded: upstream refuses the **whole** undo when any snapshot cannot restore and
keeps the entry; the port restores the cells that pass, keeps the refused cells in the entry
(the brief's required shape), so a blocked cell never loses the rest of the job. The
harness's player block is **dirt**, not stone: a stone block in the wall would be
indistinguishable from a restored one in the wall count (3 either way), while dirt makes both
assertions exact (`wall stone 2` excludes it, `blocked cell: minecraft:dirt` proves it was not
overwritten). The living-entity test is approximated: a mob category other than MISC, plus
player (`LivingEntity` minus spectators upstream; an armor stand is a LivingEntity in MISC and
would not count here, and a spectator player would). A saved 0.2.30 history has no guard byte
and restores unguarded, exactly as it did then.

### TDD red → green (hosted)

| run | backend | result |
|---|---|---|
| **50495168450** fmt red | github ubuntu-24.04 | rustfmt diff on the new runtime tests (`can_restore` calls) |
| **50500010802** semantic red | github ubuntu-24.04 | ladder `EXIT:101`: `error[E0405]: cannot find trait RestoreWorld`, `error[E0425]: cannot find function can_restore` — exactly the new tests; e2e skipped by `needs: ladder` |
| **50503741429** fmt red | github ubuntu-24.04 | two rustfmt hunks in `src/support.rs` (the long `block_shape` call, the `UndoWorld` literal) after the implementation was pushed |
| **50713725460** green | github ubuntu-24.04 (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`) | fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), `test result: ok. 92 passed; 0 failed` `EXIT:0`; default e2e `PASS` + `EXIT:0` (phase 32: `guard phase: wall stone 3 -> 0` → `after the guarded undo: wall stone 2; blocked cell: minecraft:dirt` → `after clearing the cell and a second undo: wall stone 3`); inverted `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1` |
| **50715978153** delivered | github ubuntu-24.04 (`workflow_dispatch -f selftest_name=optionundoguard`) | ladder 92 passed `EXIT:0` (fmt/clippy `EXIT:0`); default e2e `PASS` + `EXIT:0`; inverted `SELFTEST=optionundoguard` → `FAIL: the guarded undo restored 2 wall block(s), expected 3` + `EXIT:1` |

Queue note: the named run sat queued 30+ min (`queue-stalled … age=1812s`, an observation
signal, not a run failure) with the GH backlog, Sengi credits exhausted, Groundbox minutes
used and the CircleCI token unavailable; it then completed successfully.

### Package (hosted)

`constructionstick.hmod` **169,216 B**, SHA-256
`c3ae914b511fdef1dac12ac38c4bf95a24aa36f86b84dc76c3bfb5c116d2d968`, version 0.2.31,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical (`BUILD_CMP=identical`),
`CHECK_EXIT=0`, `FITS_EXIT=0`; deployed to the port root from run 50713725460 (the same
bytes in 50715978153); `verify-sdk-package.py constructionstick` passes (1/1).

Visual: screenshots read-open 2 frame(s), sha256 7f9a48a364921bd7a9791fc31d14a62f53a64a175331a58a544f299147d24b2e,48eea8301f59a1d70bc2800a06a02173968d2dda2756145436a158468e8ce159, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

The frames `undo-guard.png` of runs 50713725460 and 50715978153 show the arena after
phase 32's second undo: the 3-block stone wall stands in front of the player again, the
hotbar holds the copper construction stick and a stone stack reading 64, and the chat
carries only the phase's setup lines (the undo key prints nothing) — consistent with the
parsed counts. Verdict texts:
`../_shared/evidence/constructionstick-topup/visual-50713725460.txt` and
`visual-50715978153.txt`; the PNGs were deleted locally after the hash record (never
committed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-{50713725460,50715978153}/`;
the e2e logs are copied to `../_shared/evidence/constructionstick/`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| the undo's `canRestore` guard, occupied target: restore the rest, keep the cell + entry, finish it on a second undo | **tested** (0.2.31) — phase 32: wall 3 → 0, guarded undo leaves 2 and the dirt, second undo restores 3; `SELFTEST=optionundoguard` inverts it |
| the undo's `canRestore` guard, colliding entity / spawn protection / creative bypass | **unit-tested only** (`a_restore_needs_a_clear_cell_and_a_permitted_player`); no in-game phase |
| the undo key + one-operation history (placement, unguarded) | **tested** (0.2.30/0.2.31) — phase 30 unchanged; `SELFTEST=optionundo` inverts it |
| destruction job's undo | **tested** (0.2.30) — phase 31 unchanged |
| replacement job's undo | `not ported` — upstream `ReplaceSnapshot.canRestore` is false |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.31)

> **Construction Sticks 0.2.31 — the undo respects the world.** The undo key now checks each
> destroyed cell before restoring it, as upstream `DestroySnapshot.canRestore` does: the
> position must be in the world, the player must be allowed to interact there, and in
> survival the cell must be empty or replaceable with no living entity colliding with the
> block being put back. A refused cell is skipped, the rest of the job is restored, and the
> entry keeps the refused cell so a later undo finishes it; a placement's undo is unguarded,
> because upstream's `PlaceSnapshot.canRestore` is always true. Proven in game: a 3-block
> wall was destroyed, a dirt block placed in the middle cell, and the undo restored the
> other two, kept the dirt and the history entry; after clearing the cell a second undo
> restored the third block (`SELFTEST=optionundoguard` inverts the wall count and the leg
> fails with `expected 3`).

## Next slice

**The undo's `canRestore` guard for a colliding entity, asserted in game** — the coverage row
"colliding entity / spawn protection / creative bypass | unit-tested only". Place a frozen
cow (`{NoAI:1b}`) in one destroyed cell, press the undo key, and assert with `ctl` that the
cow's cell stays air while the other two wall blocks return and the entry keeps the cow's
cell; `SELFTEST:optionundoguardent` would invert the wall count. Concrete `ctl` assertion:
`wall_stone` is 2 after the undo and `ctl block 0 101 0` reads `minecraft:air`, while
`ctl entities` still lists the cow. Tier fit: **logic** (the same `UndoWorld::obstructed`
query, one more in-game phase). The options screen, open-GUI and show-previous keys stay
`not ported`, and `direction = player`'s orientation, `canSurvive`, the `placed_block`
trigger and the angel fall guard stay blocked/approximate.

## Slice 31 — the undo's `canRestore` guard for a colliding entity, asserted in game (0.2.31 kept, evidence-only, 2026-12-21)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice31.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.30**; **no open constructionstick PR** (checked
2026-12-21) and the author repo's newest release is `constructionstick-0.2.30`, so 0.2.31
stays the next unused version (already delivered by slice 30). Manifest at the gate
0.2.31; delivered package at the gate 169,216 B `c3ae914b…`. Jar census re-derived from
`ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…ee19`, 278 entries): the
`stick/undo/*` snapshots and `network/{PacketQueryUndo,PacketUndoBlocks}.class` are
present.

Scoped goal (previous `## Next slice`, verbatim): "**The undo's `canRestore` guard for a
colliding entity, asserted in game** … Place a frozen cow (`{NoAI:1b}`) in one destroyed
cell, press the undo key, and assert with `ctl` that the cow's cell stays air while the
other two wall blocks return and the entry keeps the cow's cell; `SELFTEST:optionundoguardent`
would invert the wall count."

### Re-gate at `7ec3f5b`

No new host surface: the slice reuses exactly what slice 30 re-gated and used
(`trait:AttachmentStore` with `get_existing`/`set`,
`method:LevelRef::{block_state,block_shape,entities_in,set_block}`,
`method:PlayerRef::may_interact`, `method:HostBlockStates::replaceable`,
`method:Host::block_state_id`, `method:EntityRef::{classification,kind,bounding_box}`,
`method:EntityHandle::known_uuid`). Upstream semantics re-derived (`ISnapshot.java`,
`DestroySnapshot.canRestore`, `StickUtil.entitiesCollidingWithBlock`): in survival the
cell must be empty or replaceable and no living entity may collide with the restored
block; the port's `UndoWorld::obstructed` implements that against the block's own
collision shape.

### Geometry note (why a horizontal wall)

An adult cow is 0.9 × 1.4. In the vertical 3-block wall phases 31/32 use, a cow at y=101
would overlap **two** restored cells (y=101 and y=102), so the guarded undo would leave 1
block, not 2. Phase 33 therefore builds a **horizontal** 3-block row at y=101: the cow's
0.9-wide body stays inside x=0..1, so it overlaps exactly the middle cell and
`wall_stone = 2` is the exact expected value.

### What changed

| File | Change |
|---|---|
| `tools/e2e.sh` | phase 33: a horizontal 3-block stone row, the copper destruction stick clicked (wall stone 3 → 0), a frozen cow (`{NoAI:1b}`) summoned in the middle cell, the undo key: wall stone 2, the cow's cell reads `minecraft:air`, the cow is still listed; the cow is then moved out and a second undo restores the third block (wall stone 3); `EXPECT_UNDO_GUARD_ENT` (2; `SELFTEST=optionundoguardent` inverts it to 3); one guarded screenshot after the first undo; header + PASS line |

No packed file changed: `src/`, `assets/`, `data/`, `Cargo.toml`, `horizon-mod.toml` and
`README.md` are untouched, so the delivered package stays 0.2.31 (`c3ae914b…`, rebuilt
twice byte-identical by the hosted ladder). No runtime unit test was added: the rule is
already pinned by `a_restore_needs_a_clear_cell_and_a_permitted_player` (the `obstructed`
case), and a test-only edit to a packed source file would change the package bytes and
force a version for zero behaviour (the evidence-only ruling, as in slice 29). The new
assertion is the in-game phase.

### TDD / hosted evidence (Tier G, `test/github-actions-constructionstick`)

- **Discovery run 50723509858 failed** (ladder success; default e2e `EXIT:1`): the first
  half was green (`entity guard phase: wall stone 3 -> 0`; `cows in the blocked cell: 1`;
  `after the entity-guarded undo: wall stone 2; blocked cell: minecraft:air; cows: 1`),
  but the second undo left 2: `/kill` leaves the cow's dying body in the cell for its
  death animation, so the cell was still obstructed. Harness fix: move the cow out with
  `tp`. Not a product failure; nothing in `src/` changed.
- **Delivered run 50737239006 success** (`workflow_dispatch -f
  selftest_name=optionundoguardent`, branch `82de4f9`, ubuntu-24.04; `ROUTE_BACKEND=github
  kind=full runner_label=ubuntu-24.04` from `gh-slice route`, the dispatch itself was the
  manual `gh workflow run` fallback): ladder `test result: ok. 92 passed; 0 failed` +
  `EXIT:0` (fmt `EXIT:0`, clippy `EXIT:0`, 0 warnings); default e2e `PASS` + `EXIT:0` with
  phase 33 `wall stone 3 -> 0` → `after the entity-guarded undo: wall stone 2; blocked
  cell: minecraft:air; cows: 1` → `after moving the cow out and a second undo: wall stone
  3`; inverted `SELFTEST=optionundoguardent` → `FAIL: the entity-guarded undo restored 2
  wall block(s), expected 3` + `EXIT:1`.
- Queue note: run 50723509858 sat queued ~90 min; the queue-age watchdog recorded
  `queue-stalled … age=1814s` twice (an observation signal, not a run failure). Sengi
  credits, Groundbox quota and the CircleCI token were all unavailable at the route
  probe, so the GitHub queue was the only route. Both runs then completed.

### Package (hosted)

Unchanged: `constructionstick.hmod` **169,216 B**, SHA-256
`c3ae914b511fdef1dac12ac38c4bf95a24aa36f86b84dc76c3bfb5c116d2d968`, version 0.2.31,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical (`BUILD_CMP=identical`),
`CHECK_EXIT=0`, `FITS_EXIT=0`; deployed to the port root from run 50737239006;
`verify-sdk-package.py constructionstick` passes.

Visual: screenshots read-open 1 frame(s), sha256 283e08d718cb1fa7c8c756db3cdaa26ee1b8b820ca6a5e7bdeb4261d2efed5e5, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04; manual gh workflow run 50737239006 on the prepared branch); single backend: no other backend tried

The frame `undo-guard-entity.png` of run 50737239006 shows the arena after phase 33's
first undo: the horizontal stone wall has its left and right blocks back, the frozen cow
stands in the middle cell (air, no stone), the cow is alive, and the hotbar holds the
copper stick and a stone stack reading 64 - consistent with the parsed assertions.
Verdict text: `../_shared/evidence/constructionstick-topup/visual-50737239006.txt`; the
PNG was deleted locally after the hash record (never committed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-{50723509858,50737239006}/`;
the e2e logs are copied to `../_shared/evidence/constructionstick/e2e-hosted-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| the undo's `canRestore` guard, colliding entity | **tested** (0.2.31 kept) — phase 33: wall 3 → 0, cow-guarded undo leaves 2 with the cow's cell air and the cow alive, a second undo after the cow moves restores 3; `SELFTEST=optionundoguardent` inverts it |
| the undo's `canRestore` guard, occupied target | **tested** (0.2.31) — phase 32, unchanged |
| the undo's `canRestore` guard, spawn protection / creative bypass | **unit-tested only** (`a_restore_needs_a_clear_cell_and_a_permitted_player`); the creative bypass is provable in game next, spawn protection has no separate harness lever |
| undo key + one-operation history (placement, unguarded) | **tested** (0.2.30/0.2.31) — phase 30, unchanged |
| destruction job's undo | **tested** (0.2.30) — phase 31, unchanged |
| replacement job's undo | `not ported` — upstream `ReplaceSnapshot.canRestore` is false |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

No changelog: no version was made (an evidence-only slice is not a version; the delivered package is byte-identical).

## Next slice

**The undo guard's creative bypass, asserted in game** — from the coverage row "spawn
protection / creative bypass | unit-tested only". `can_restore` returns true after
`mayInteract` for a creative player: the cell's content and colliding entities are
ignored. In-game proof: switch the player to creative, destroy the 3-block wall, put a
dirt block in one destroyed cell and a frozen cow in another, press the undo key, and
assert with `ctl` that `wall_stone` is **3** and `ctl block` reads `minecraft:stone` in
both cells; `SELFTEST=optionundoguardcreative` inverts the expected wall count. Re-gate
first: the creative read is `player.is_creative` (already used by phases 15/17), no new
host surface. Tier fit: **logic** (the same `UndoWorld`, one more in-game phase). The
mayInteract world-border leg is a follow-up; spawn protection's refusal path stays
unit-tested only because the harness has no lever for it.

## Slice 32 — the undo guard's creative bypass, asserted in game (0.2.31 kept, evidence-only, 2026-12-21)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice32.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry state observed: GitHub `horizon-rust/horizon-mods` main head is
**0.2.30** (`gh api` on `mods/constructionstick.toml`, 11 records); the GitLab mirror
(project 89912220) still lists **0.2.5** (stale); an open PR **#3468**
`Update constructionstick 0.2.31` exists and is **not touched** by this slice. Delivered
package at the gate 169,216 B `c3ae914b…`, manifest 0.2.31. Jar census re-derived from
`ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…ee19`, 278 entries): the
`stick/undo/*` snapshots and `network/{PacketQueryUndo,PacketUndoBlocks}.class` are present.

Scoped goal (previous `## Next slice`, verbatim): "**The undo guard's creative bypass,
asserted in game** … switch the player to creative, destroy the 3-block wall, put a dirt
block in one destroyed cell and a frozen cow in another, press the undo key, and assert
with `ctl` that `wall_stone` is **3** and `ctl block` reads `minecraft:stone` in both
cells; `SELFTEST=optionundoguardcreative` inverts the expected wall count."

### Re-gate at `7ec3f5b`

No new host surface: the phase reuses exactly what slices 30/31 used and what
`can_restore` already reads (`runtime.rs`): the creative short-circuit is
`if creative { return true; }` after `in_world`/`may_interact`, fed by
`player.is_creative` (`support.rs:1576`, already used by phases 15/17). The unit test
`a_restore_needs_a_clear_cell_and_a_permitted_player` already pins the creative case (an
occupied, obstructed cell restores for a creative player; `may_interact = false` still
refuses). Upstream `DestroySnapshot.canRestore` re-derived: same short-circuit.

### What changed

| File | Change |
|---|---|
| `tools/e2e.sh` | phase 34: the horizontal 3-block destruction job, the player switched to creative (`ctl status` `.creative` asserted true), the copper destruction stick clicked (wall stone 3 → 0), a dirt block set in one destroyed cell and a frozen cow (`{NoAI:1b}`) summoned in another, the undo key: wall stone 3, both cells read `minecraft:stone`, the cow still there; `EXPECT_UNDO_GUARD_CREATIVE` (3; `SELFTEST=optionundoguardcreative` inverts it to 1, the survival outcome), one guarded screenshot, then `gamemode survival`; header comment, selftest usage line and the PASS line |

No packed file changed: `src/`, `assets/`, `data/`, `Cargo.toml`, `horizon-mod.toml` and
`README.md` are untouched, so the delivered package stays 0.2.31 (`c3ae914b…`, rebuilt
twice byte-identical by the hosted ladder). No runtime unit test was added: the creative
rule is already pinned by `a_restore_needs_a_clear_cell_and_a_permitted_player`, and a
test-only edit to a packed source file would change the package bytes for zero
behaviour (the evidence-only ruling, as in slices 29 and 31).

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

- **Run 50744588646 success** (branch `960e44c`, ubuntu-24.04). The dispatch was the
  manual `gh workflow run` fallback with `-f selftest_name=optionundoguardcreative`
  (`gh-slice.sh dispatch` only passes `runner_label`); routing from
  `gh-slice.sh route constructionstick --kind full`:
  `ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04`, rationale "GH queued:
  GH unavailable: circuit-open: queue-stalled …; GH queued backlog 49 >= 20; Cloudflare
  ineligible (platform boundary: cannot run cargo ladder/Minecraft e2e); Sengi
  unavailable (credits-exhausted); Groundbox unavailable (quota-exhausted); CircleCI
  token invalid/suspended".
- Ladder: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), `test result: ok. 92 passed;
  0 failed` `EXIT:0`.
- Default e2e `PASS` + `EXIT:0`, phase 34: `creative: true` → `creative guard phase:
  wall stone 3 -> 0` → `after the creative undo: wall stone 3; dirt cell:
  minecraft:stone; cow cell: minecraft:stone; cows: 1`.
- Inverted `SELFTEST=optionundoguardcreative` → `FAIL: the creative undo restored 3
  wall block(s), expected 1 (a creative player bypasses the guard)` + `EXIT:1`.
- Queue note: the watcher recorded `queue-stalled … age=1816s` at 07:12 (an observation
  signal, not a run failure); the run then started and finished success at 07:31.

### Package (hosted)

Unchanged: `constructionstick.hmod` **169,216 B**, SHA-256
`c3ae914b511fdef1dac12ac38c4bf95a24aa36f86b84dc76c3bfb5c116d2d968`, version 0.2.31,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical (`BUILD_CMP=identical`),
`CHECK_EXIT=0`, `FITS_EXIT=0`; deployed to the port root from run 50744588646;
`verify-sdk-package.py constructionstick` passes.

Visual: screenshots read-open 1 frame(s), sha256 f38d771016e8e892d26881165670671c8ab5da10df68e9c599d4636944da8d7c, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04; manual gh workflow run 50744588646 on the prepared branch); single backend: no other backend tried

The frame `undo-guard-creative.png` of run 50744588646 shows the arena after phase 34's
creative undo: the 3-block stone wall stands whole again, the cow is visible above the
wall (pushed out of the restored block) and alive, the hotbar holds the copper stick and
a stone stack reading 64, and the chat carries "Set own game mode to Creative Mode" and
"Summoned new Cow" (the undo key prints nothing) - consistent with the parsed
assertions. Verdict text:
`../_shared/evidence/constructionstick-topup/visual-50744588646.txt`; the PNG was
deleted locally after the hash record (never committed). Mirror:
`../_shared/evidence/github-actions-probes/constructionstick/run-50744588646/`; the
e2e logs are copied to
`../_shared/evidence/constructionstick/e2e-hosted-50744588646-{default,selftest-optionundoguardcreative}.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| the undo's `canRestore` guard, creative bypass | **tested** (0.2.31 kept) — phase 34: the creative player's undo restores all 3 wall blocks over the player's dirt block and a colliding cow; `SELFTEST=optionundoguardcreative` inverts it (expects the survival 1) |
| the undo's `canRestore` guard, colliding entity | **tested** (0.2.31) — phase 33, unchanged |
| the undo's `canRestore` guard, occupied target | **tested** (0.2.31) — phase 32, unchanged |
| the undo's `canRestore` guard, spawn protection / mayInteract refusal | **unit-tested only** (`a_restore_needs_a_clear_cell_and_a_permitted_player`); the world-border leg of `mayInteract` is the next slice, spawn protection has no separate harness lever |
| undo key + one-operation history (placement, unguarded) | **tested** (0.2.30/0.2.31) — phase 30, unchanged |
| destruction job's undo | **tested** (0.2.30) — phase 31, unchanged |
| replacement job's undo | `not ported` — upstream `ReplaceSnapshot.canRestore` is false |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

No changelog: no version was made (an evidence-only slice is not a version; the delivered package is byte-identical).

## Next slice

**The undo's `mayInteract` refusal at the world border, asserted in game** — from the
coverage row "spawn protection / mayInteract refusal | unit-tested only". `can_restore`
refuses a cell outside the world border even for a creative player (the `mayInteract`
check runs before the creative short-circuit). In-game proof: destroy the horizontal
3-block wall, move the world border so exactly one destroyed cell lies outside it,
press the undo key, and assert with `ctl` that `wall_stone` is **2** and `ctl block` at
the outside cell reads `minecraft:air`; then widen the border and undo again to assert
the third block returns (`wall_stone` 3). `SELFTEST=optionundoguardborder` inverts the
expected wall count. Re-gate first: `player.may_interact` is already used by phases
31/32/33, and phase 4 already drives a world border (`worldborder` commands). Tier fit:
**logic** (the same `UndoWorld`, one more in-game phase). Spawn protection's refusal
path stays unit-tested only because the harness has no lever for it; the options
screen, `direction = player`, `canSurvive`, the `placed_block` trigger and the angel
fall guard stay not-ported/blocked/approximate.

## Slice 33 — the undo's `mayInteract` refusal at the world border, asserted in game (0.2.31 kept, evidence-only, 2026-12-21)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice33.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry state observed: GitHub `horizon-rust/horizon-mods` main head is
**0.2.30** (`gh api` on `mods/constructionstick.toml`, 11 records); open PR **#3468
"Update constructionstick 0.2.31"** (head `submit/constructionstick-0.2.31`, opened
2026-12-21T04:46:01Z) is not touched by this slice. Delivered package at the gate
169,216 B `c3ae914b…`, manifest 0.2.31. Jar census re-derived from
`ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…ee19`, 278 entries): the
`stick/undo/*` snapshots and `network/{PacketQueryUndo,PacketUndoBlocks}.class` are present.

Scoped goal (previous `## Next slice`, verbatim): "**The undo's `mayInteract` refusal at the
world border, asserted in game** … destroy the horizontal 3-block wall, move the world border
so exactly one destroyed cell lies outside it, press the undo key, and assert with `ctl` that
`wall_stone` is **2** and `ctl block` at the outside cell reads `minecraft:air`; then widen
the border and undo again: `wall_stone` is 3. `SELFTEST=optionundoguardborder` inverts the
expected wall count."

### Re-gate at `7ec3f5b`

No new host surface: `can_restore` reads `method:PlayerRef::may_interact`, whose game
implementation is `ServerLevel.mayInteract` (`crates/horizon-client/src/game/entities/extinguish.rs`
`may_interact_at`: the world border via `BorderGeometry::is_within_bounds(x, z, margin)` =
`x >= min_x && x < max_x && …`, plus spawn protection). The rest of the undo's queries were
re-gated by slice 30 (`LevelRef::{block_state,block_shape,entities_in,set_block}`,
`HostBlockStates::replaceable`, `Host::block_state_id`,
`EntityRef::{classification,kind,bounding_box}`). Upstream `DestroySnapshot.canRestore` checks
`mayInteract` before `if (player.isCreative()) return true`, which the port's `can_restore`
mirrors (the `in_world`/`may_interact` refusal first, then the creative short-circuit).

### What changed

| File | Change |
|---|---|
| `tools/e2e.sh` | phase 35: the horizontal 3-block stone row, the copper destruction stick clicked (wall stone 3 → 0), the player switched to creative (`ctl status` `.creative` asserted), the world border centred (1, 1.1) and set to 3 so exactly the x=-1 destroyed cell lies outside it (x [-0.5, 2.5]; z [-0.4, 2.6] keeps the wall and the player inside), the undo key: wall stone 2 and the outside cell `minecraft:air`; then the border widened (59999968, centre 0 0) and a second undo: wall stone 3; `EXPECT_UNDO_GUARD_BORDER` (2; `SELFTEST=optionundoguardborder` inverts it to 3), one guarded screenshot; header, selftest usage line and PASS line |

No packed file changed: `src/`, `assets/`, `data/`, `Cargo.toml`, `horizon-mod.toml` and
`README.md` are untouched, so the delivered package stays 0.2.31 (`c3ae914b…`, rebuilt twice
byte-identical by the hosted ladder). No runtime unit test was added: the `may_interact`
refusal (including its ordering before the creative bypass) is already pinned by
`a_restore_needs_a_clear_cell_and_a_permitted_player`, and a test-only edit to a packed source
file would change the package bytes for zero behaviour (the evidence-only ruling, as in
slices 29, 31 and 32). The new assertion is the in-game phase.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

- **Run 50753775839 success** (branch `64a424c`, ubuntu-24.04). Prepared with
  `GHSLICE_PREPARE_SKIP_CI=1` (no push-triggered twin), dispatched with the manual
  `gh workflow run` fallback `-f selftest_name=optionundoguardborder` (`gh-slice.sh dispatch`
  passes only `runner_label`). Routing from `gh-slice.sh route constructionstick --kind full`:
  `ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04` with the queued-fallback
  rationale (circuit-open queue-stalled, GH backlog 54 ≥ 20, Cloudflare ineligible for
  cargo/Minecraft e2e, Sengi credits-exhausted, Groundbox quota-exhausted, CircleCI token
  invalid).
- Ladder: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), `test result: ok. 92 passed; 0 failed`
  `EXIT:0`.
- Default e2e `PASS` + `EXIT:0`, phase 35: `creative: true` → `border guard phase: wall stone
  3 -> 0` → `border: The world border is currently 3 block(s) wide` → `after the
  border-guarded undo: wall stone 2; outside cell: minecraft:air` → `after widening the
  border and a second undo: wall stone 3`.
- Inverted `SELFTEST=optionundoguardborder` → `FAIL: the border-guarded undo restored 2 wall
  block(s), expected 3 (mayInteract refuses before the creative bypass)` + `EXIT:1`.
- Queue note: dispatched 07:44Z into a GH backlog of 54 queued runs and finished 08:21Z
  (about 37 minutes); the queued state is an observation, not a run failure.

### Package (hosted)

Unchanged: `constructionstick.hmod` **169,216 B**, SHA-256
`c3ae914b511fdef1dac12ac38c4bf95a24aa36f86b84dc76c3bfb5c116d2d968`, version 0.2.31,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical (`BUILD_CMP=identical`,
`BUILD1_SHA256` = `BUILD2_SHA256` = the delivered sha), `CHECK_EXIT=0`, `FITS_EXIT=0`;
deployed to the port root from run 50753775839;
`verify-sdk-package.py constructionstick` passes.

Visual: screenshots read-open 1 frame(s), sha256 04e6e6d7ef5b6d9e5aed6b4b467b7b3c497b0deeae45c2c4a5306e16aca629b7, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04; manual gh workflow run 50753775839 on the prepared branch); single backend: no other backend tried

The frame `undo-guard-border.png` of run 50753775839 shows the arena after phase 35's
first undo: two stone blocks stand in the wall row and the third (the cell outside the
border) is missing, the world border itself shows as the red wall on the right, the hotbar
holds the copper stick and a stone stack reading 64, and the chat carries the phase's setup
lines (creative mode, the border centre 1.50 1.10, the border 3 blocks wide) with no undo
message - consistent with the parsed assertions. Verdict text:
`../_shared/evidence/constructionstick-topup/visual-50753775839.txt`; the PNG was deleted
locally after the hash record (never committed). Mirror:
`../_shared/evidence/github-actions-probes/constructionstick/run-50753775839/`; the e2e logs
are copied to `../_shared/evidence/constructionstick/e2e-hosted-50753775839-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| the undo's `canRestore` guard, `mayInteract` refusal at the world border | **tested** (0.2.31 kept) — phase 35: a creative player's undo refused exactly the outside cell (wall 2, outside cell air), the entry kept it, a second undo after the border widened restored 3; `SELFTEST=optionundoguardborder` inverts it |
| the undo's `canRestore` guard, spawn protection | **unit-tested only** (`a_restore_needs_a_clear_cell_and_a_permitted_player`; the integrated harness has no spawn-protection lever — the game applies it only to a LAN acting guest) |
| the undo's `canRestore` guard, creative bypass / colliding entity / occupied target | **tested** (0.2.31) — phases 32–34, unchanged |
| undo key + one-operation history (placement, unguarded) | **tested** (0.2.30/0.2.31) — phase 30, unchanged |
| destruction job's undo | **tested** (0.2.30) — phase 31, unchanged |
| replacement job's undo | `not ported` — upstream `ReplaceSnapshot.canRestore` is false |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

No changelog: no version was made (an evidence-only slice is not a version; the delivered package is byte-identical).

## Next slice

**The remaining smithing applications, asserted in game** — from the covered-recipe gap:
`data/constructionstick/recipe/smithing_upgrade/` carries 25 files (5 stick tiers × 5
templates) and only the angel template on one stick is exercised in game (phase 19).
For each of the 25 recipes put its base stick, its template and one item of its `addition`
tag into a real smithing table, assert the result slot's id and the
`constructionstick:upgrades` component, and run one action per template on the result
(destruction removes a wall block, battery places from stored energy, replacement swaps the
clicked cell, unbreakable places without wear, angel places the far cell).
`SELFTEST=smithingtemplates` inverts one expected component. Tier fit: **logic** (the same
smithing and action glue, a carried-recipe family). Spawn protection's refusal path stays
unit-tested only (no harness lever); the options screen, `direction = player`, `canSurvive`,
the `placed_block` trigger and the angel fall guard stay not-ported/blocked/approximate.

## Slice 34 — every smithing upgrade recipe applied in game (0.2.31 kept, evidence-only, 2026-12-21)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice34.log`): `licence-gate.py
constructionstick` → `constructionstick: MIT  status=ported -> dispatchable` exit 0;
`dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry state observed: GitHub `horizon-rust/horizon-mods` main head is
**0.2.30** (11 records); open PR **#3468 "Update constructionstick 0.2.31"** is not touched
by this slice. Delivered package at the gate 169,216 B `c3ae914b…`, manifest 0.2.31.

Scoped goal (previous `## Next slice`, verbatim): "**The remaining smithing applications,
asserted in game** … For each of the 25 recipes put its base stick, its template and one
item of its `addition` tag into a real smithing table, assert the result slot's id and the
`constructionstick:upgrades` component, and run one action per template on the result
(destruction removes a wall block, battery places from stored energy, replacement swaps the
clicked cell, unbreakable places without wear, angel places the far cell).
`SELFTEST=smithingtemplates` inverts one expected component."

### Re-gate at `7ec3f5b`

No new host surface: the phase reuses the smithing station matcher
(`StationRecipes::smithing_recipe`), the menu slot rules (`SmithingRules`) and the
component read (`/data get entity @s SelectedItem`) already re-gated by slices 15–17. The
pin's `RecipeRule::SmithingTransform` doc states the base "supplies the output
components" and the result template is "applied to inherited components"
(`crafting/snapshots.rs:82-92`; `result.over(base, 0)`, `stations.rs:964`), which is what
lets a base stack carry the energy/damage its action needs.

### What changed

| File | Change |
|---|---|
| `tools/e2e.sh` | phase 19e: loops over the port's own 25 `smithing_upgrade` recipes (base/template/addition tag/upgrade from each JSON, the addition item from the shipped `c:` tag file), applies each in the real table, asserts the result slot's id and the held result's `constructionstick:upgrades` component; a count gate requires 25. Phase 19f: one action per template on the smithed result (destruction removes 3 wall blocks; battery places 3 from the base's inherited 200 energy, 170 left, no damage; replacement swaps the clicked cell for the off-hand dirt; unbreakable places 3 at damage 58 and keeps 58; angel places the far cell). `SELFTEST=smithingtemplates` inverts the first recipe's expected component; one guarded screenshot after the battery action; header, selftest usage and PASS line updated |

No packed file changed: `src/`, `assets/`, `data/`, `Cargo.toml`, `horizon-mod.toml` and
`README.md` are untouched, so the delivered package stays 0.2.31 (`c3ae914b…`, rebuilt twice
byte-identical by the hosted ladder). No runtime unit test was added: the smithing slot
rules are already pinned by `smithing_input_refused`'s tests, and a test-only edit to a
packed source file would change the package bytes for zero behaviour (the evidence-only
ruling, as in slices 29, 31–33). The new assertion is the in-game phase.

### Hosted evidence (Tier G, `test/github-actions-constructionstick`)

- **Discovery run 50762381182 failure** (branch `44a65bf`, ladder success): phase 19e had
  already applied all 25 recipes with the correct upgrades, and 19f destruction removed
  exactly 3 wall blocks (15 -> 12), but the harness asserted a 3-block wall. Harness bug,
  not a product failure; fixed to assert wall 15 and the 3-block difference.
- **Run 50766610038 success** (branch `8551af5`, ubuntu-24.04). Prepared with
  `GHSLICE_PREPARE_SKIP_CI=1` (no push-triggered twin), dispatched with the manual
  `gh workflow run` fallback `-f selftest_name=smithingtemplates` (`gh-slice.sh dispatch`
  passes only `runner_label`). Routing from `gh-slice.sh route constructionstick --kind full`:
  `ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04` with the queued-fallback
  rationale (circuit-open queue-stalled, GH backlog >= 20, Cloudflare ineligible for
  cargo/Minecraft e2e, Sengi credits-exhausted, Groundbox quota-exhausted, CircleCI token
  invalid).
- Ladder: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), `test result: ok. 92 passed; 0 failed`
  `EXIT:0`.
- Default e2e `PASS` + `EXIT:0`; the PASS line's new clause: "every one of the 25 smithing
  upgrade recipes (5 stick tiers x 5 templates) applied in a real smithing table with the
  result slot's id and the constructionstick:upgrades component asserted, after which each
  template's smithed stick ran its action: destruction removed the 3-block wall, battery
  placed 3 blocks from the base's inherited 200 energy (drained to 170, no damage),
  replacement swapped the clicked cell for the off-hand dirt, unbreakable placed 3 blocks
  at damage 58 without wearing, and angel placed the far cell without filling the clicked
  plane".
- Inverted `SELFTEST=smithingtemplates` → `FAIL: copper_stick_with_template_angel: the
  smithed stick carries upgrades '["constructionstick:angel"]', expected
  ["constructionstick:destruction"]` + `EXIT:1` (the marker line
  `(selftest: must fail) SELFTEST=smithingtemplates inversion` is in the log).
- Queue note: the run sat queued ~27 minutes in a GH backlog; the queued state is an
  observation, not a run failure.

### Package (hosted)

Unchanged: `constructionstick.hmod` **169,216 B**, SHA-256
`c3ae914b511fdef1dac12ac38c4bf95a24aa36f86b84dc76c3bfb5c116d2d968`, version 0.2.31,
`[native] horizon = 7ec3f5b…`; two hosted builds byte-identical (`BUILD_CMP=identical`,
`BUILD1_SHA256` = `BUILD2_SHA256` = the delivered sha), `CHECK_EXIT=0`, `FITS_EXIT=0`;
deployed to the port root from run 50766610038;
`verify-sdk-package.py constructionstick` passes.

Visual: screenshots read-open 1 frame(s), sha256 3027d3acaad17402fbe2417331035a95a2cbee0ca4ed4d3407570fceb7bc3979, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04; manual gh workflow run 50766610038 on the prepared branch); single backend: no other backend tried

The frame `smithing-templates.png` of run 50766610038 shows the arena after phase 19f's
battery action: the chat carries two `/data get entity @s SelectedItem` replies reading
`{components: {"constructionstick:battery": 170, "constructionstick:upgrades":
["constructionstick:battery"]}, count: 1, id: "constructionstick:wooden_stick"}` with no
damage component, and the hotbar holds the wooden stick plus a stone stack reading 61
(64 - 3 placed) - consistent with the parsed assertions (energy 200 -> 170, no wear, 3
stone paid). Verdict text: `../_shared/evidence/constructionstick-topup/visual-50766610038.txt`;
the PNG was deleted locally after the hash record (never committed). Mirror:
`../_shared/evidence/github-actions-probes/constructionstick/run-50766610038/`; the e2e
logs are copied to
`../_shared/evidence/constructionstick/e2e-hosted-50766610038-{default,selftest-smithingtemplates}.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| the 25 smithing upgrade recipes (5 stick tiers x 5 templates), result id + `constructionstick:upgrades` | **tested** (0.2.31 kept) — phase 19e: each recipe read from the port's data, applied in the real table, the component read back from the held result; `SELFTEST=smithingtemplates` inverts the first |
| each template's action on its smithed result | **tested** (0.2.31 kept) — phase 19f: destruction removed 3 wall blocks, battery placed 3 from the inherited 200 energy (170 left, no damage), replacement swapped the clicked cell, unbreakable placed 3 at damage 58 keeping 58, angel placed the far cell |
| the no-template control, a second template refused | **tested** (0.2.18) — phases 19c/19d, unchanged |
| spawn protection refusal | **unit-tested only** (`a_restore_needs_a_clear_cell_and_a_permitted_player`; no harness lever) |
| replacement job's undo | `not ported` — upstream `ReplaceSnapshot.canRestore` is false |
| options screen (`StickScreen`), open-GUI key, show-previous key | `not ported` — client UI above the logic tier |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard | `on_ground` approximation (unchanged; no fall-distance read at the pin) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

No changelog: no version was made (an evidence-only slice is not a version; the delivered package is byte-identical).

## Slice 35 — the angel fall guard, asserted in game (0.2.31 kept, evidence-only, 2026-12-21)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Gate (`../_shared/evidence/constructionstick-topup/gate-slice35.log`, 2026-12-21T15:14Z):
`licence-gate.py constructionstick` → `constructionstick: MIT  status=ported -> dispatchable`
exit 0; `dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an
Add` exit 0. Registry `main` head is **0.2.30**; open PR **#3468 "Update constructionstick
0.2.31"** (head `submit/constructionstick-0.2.31`) is not touched by this slice. Manifest
0.2.31; delivered package 169,216 B `c3ae914b…` (0.2.31, unchanged). Jar census re-derived
from `ConstructionSticks-1.21.1-1.5.0.jar` (sha256 `b226f8b4…ee19`, 278 entries):
`stick/action/ActionAngel.class` and `stick/StickJob.class` are present.

Scoped goal (the brief's Task, quoted): "**The angel action's fall guard, asserted in
game** … In-game assertion: stand on a ledge, walk off it, and while falling right-click
into the air with an angel stick: the port's `on_ground` guard refuses it exactly like
upstream's >10 rule; then the same click from the ground places the block at
`round(centre + look*2)`. A `SELFTEST=angelfall` leg would invert the expected refusal."

### Re-gate at `7ec3f5b` (`gate-slice35.log`)

| part | verdict | cite |
|---|---|---|
| fall-distance read | `blocked(no-fall-distance-read)` (unchanged) | `host/entities.rs:831,844` stamps only `entity_reset_fall_distance` / `entity_set_fall_distance`; there is no getter |
| `on_ground` read | **landed (in use since phase 18b)** | `EntityRef::on_ground` (`mod_api_generated_host.rs:707`); `angel_air_allowed(creative, on_ground, angel_falling)` |
| `AngelFalling` config | **landed (0.2.21)** | `misc.AngelFalling` parsed into `Config::angel_falling`; the phase writes `[misc] AngelFalling = false` |
| the guard rule itself | **unit-tested** | `the_angel_air_guard_refuses_a_falling_player_only`, `the_angel_falling_config_lifts_the_fall_guard` |
| `direction` / option write side | unchanged `blocked` | `blocked(no-placement-state-query)` / `blocked(no-client-to-server-action)` |

### What changed

| File | Change |
|---|---|
| `tools/e2e.sh` | phase 36: the player is teleported to y=115 and the angel air click is made while falling (dropped 11 blocks asserted, `on_ground=false` asserted, the fixed box x -4..5 / y 101..170 / z 1..8 asserted empty around the click, `AngelFalling = false` written, `creative: false` asserted) with off-hand stone: 0 placed, 0 paid, no wear; then the cut-back teleport and the health check (`20.0 -> 12.0`, alive). Phase 36b: the same click from the ground places at `round(centre + look*2)`, pays one stone and wears one. `SELFTEST=angelfall` inverts 36's expected placed count. One guarded screenshot after 36b; header, selftest usage and PASS line updated. |

No packed file changed (`src/`, `assets/`, `data/`, `Cargo.toml`, `horizon-mod.toml` and
`README.md` are untouched), so the delivered package stays 0.2.31 (`c3ae914b…`, rebuilt twice
byte-identical by the hosted ladder: `BUILD1_SHA256=BUILD2_SHA256=c3ae914b…`,
`BUILD_CMP=identical`). No runtime unit test was added: the guard is already pinned by the
two tests above, and a test-only edit to a packed source file would change the package bytes
for zero behaviour (the evidence-only ruling, as in slices 29 and 31–34).

### TDD / hosted evidence (Tier G, `test/github-actions-constructionstick`)

Route: `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (`gh-slice.sh
dispatch`); the dispatch admission refused with `circuit-open: queue-stalled` (the GH
circuit from a stale queued run), so the runs were dispatched with the manual `gh workflow
run` fallback on the prepared branch (as in slices 30–34; the queued state is an
observation, not a run failure).

| run | backend | result |
|---|---|---|
| **50775855425** first observation | github ubuntu-24.04 | ladder success; e2e failure: the falling refusal lines were already correct (`falling: y 159.54 -> 148.00 (dropped 11 blocks); on_ground=false`, `falling angel click: placed 0 block(s); off hand stone 3 -> 3; damage none -> none`), but the 60-block fall killed the player before 36b (`the player is dead; use: respawn`). Harness bug, not a product failure: the drop height was shortened to 115 with a cut-back teleport and a health check. |
| **50798983233** green | github ubuntu-24.04 | ladder `test result: ok. 92 passed; 0 failed` + `EXIT:0` (fmt/clippy `EXIT:0`); package `BUILD_CMP=identical` (`c3ae914b…`), `CHECK_EXIT=0`, `FITS_EXIT=0`; default e2e `PASS` + `EXIT:0` with `health before the fall: 20.0`, `falling: y 114.77 -> 103.00 (dropped 11 blocks); on_ground=false`, `falling angel click: placed 0 block(s); off hand stone 3 -> 3; damage none -> none; health 20.0 -> 12.0`, then 36b `ground angel click: cell minecraft:air -> minecraft:stone; off hand stone 3 -> 2; damage 1`; generic inverted `SELFTEST=1` → `FAIL: the click placed 3 blocks, expected 4` + `EXIT:1` |
| **50823419785** `SELFTEST=angelfall` | github ubuntu-24.04 | default leg `PASS` + `EXIT:0` again (ladder 92); the inverted leg under `(selftest: must fail) SELFTEST=angelfall inversion`: `FAIL: the falling angel click placed 0 block(s), expected 1 (the fall guard)` + `EXIT:1` |

Visual: screenshots read-open 1 frame(s), sha256 455e2cab6c7bea24501c73aecf32a27297ed3a67f64ed167bf2cff039ec6c670, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; dispatch admission refused circuit-open, manual gh workflow run on the prepared branch); single backend: no other backend tried

The frame `angel-fall-guard.png` (run 50798983233) was read-open: the placed stone block in
view along the up-diagonal look, the stick selected with its durability bar, off-hand stone
2, 9.5 hearts (the log's post-landing read was 12.0; peaceful regenerates it), and the chat
lines (the cut-back teleport, the held stack's angel upgrade before the click and damage 1
after, the off-hand stone give) — consistent with 36b's parsed assertions, no
contradiction. The verdict text is
`../_shared/evidence/constructionstick-topup/visual-50798983233.txt`; every hash is in
`../_shared/evidence/constructionstick/shots-50798983233/shots-manifest.txt`; the PNGs were
deleted locally (never committed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-{50775855425,50798983233,50823419785}/`;
the e2e logs are copied to `../_shared/evidence/constructionstick/e2e-hosted-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| angel fall guard (refusal while falling, then the ground differential) | **tested** (0.2.31 kept) — phase 36/36b: 0 placed/paid/worn while falling past 10 blocks, then 1 placed, 1 paid, 1 worn on the ground; `SELFTEST=angelfall` inverts it |
| the exact >10 fall distance (upstream) | `blocked(no-fall-distance-read)` (unchanged) — the port refuses any definitely airborne player (`on_ground`), stricter than upstream's > 10 |
| `AngelFalling` | unit-tested (`angel_air_allowed`); the phase writes `AngelFalling = false` |
| `direction = player`'s vanilla orientation | `blocked(no-placement-state-query)` (unchanged) |
| `canSurvive` query | `blocked(no-can-survive-query)` (unchanged) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| options screen, open-GUI and show-previous keys | `not ported` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

No changelog: no version was made (an evidence-only slice is not a version; the delivered package is byte-identical).

## Next slice

**The angel's tier range, asserted in game** — from the jar fact "angel range 1/2/4/8/16"
(only the wooden tier's range 1 is asserted: phase 16b). Build a 3-block-thick wall and click
its south face with an iron stick (range 4): the walk steps opposite the face, refuses the
two wall layers and places on the far side at z=-3, paying one item and wearing one;
`ctl block 0 101 -3` reads `minecraft:stone` while the wooden stick (range 1) on the same
wall places nothing (`ctl block 0 101 -1` stays the wall). `SELFTEST=angelrange` inverts the
far-cell assertion. Re-gate first: no new host surface is expected (the walk uses
`can_place` + `may_write`, both in use); tier fit **logic**. The fall guard's exact
fall-distance read stays `blocked(no-fall-distance-read)`, and `direction = player`,
`canSurvive`, the `placed_block` trigger and the options screen stay
blocked/not-ported as recorded.

## Slice 36 — `direction = player`'s vanilla orientation and the `canSurvive` query (0.2.32, 2026-12-23)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Campaign pin **Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + mixins
`4b21053b491513f3991272cca1898e39889de06c`**, launcher 0.2.114, game 26.3: the port was
re-cut with `ports/tools/repin-port.sh constructionstick --apply` (manifest `[native]` and
`.horizon/sdk/` staged from `ports/_shared/sdk/c666da0/`; the e2e's shared `CTL` path
re-pointed at `ports/_shared/bin/horizon-c666da0/`). Version 0.2.31 -> **0.2.32** on the
product change.
Gate: `licence-gate.py constructionstick` -> `constructionstick: MIT  status=ported ->
dispatchable` exit 0; `dispatch-gate.py constructionstick` -> `constructionstick: licence ->
MIT: ok` + `constructionstick: registry -> OURS on main (status=ported): publish an Update,
never an Add` exit 0. Registry `main` head is **0.2.31** (`c3ae914b…`); **no open
constructionstick PR** (`gh pr list --repo horizon-rust/horizon-mods --state open --search
constructionstick` -> empty) -> next patch **0.2.32 unused**. Manifest at the gate 0.2.31;
delivered package at the gate 169,216 B `c3ae914b…` (0.2.31).

Scoped goal (the dispatch, quoted): "constructionstick 0.2.32 — `direction = player`
orientation + `canSurvive` query via new `LevelRef::state_for_placement` +
`LevelRef::can_survive` (+ `is_unobstructed`) … Implement the blocked rows
`no-placement-state-query` (`direction = player`'s vanilla orientation) and
`no-can-survive-query`."

### Re-gate at `c666da0` (the new surface)

| part | verdict | cite |
|---|---|---|
| `LevelRef::state_for_placement` | **present** | `host/levels.rs:1319-1332`; `generated/mod_api_generated_host.rs:3103` `state_for_placement(self, host: &mut dyn ServerHost, block: BlockKey, context: &PlacementContext) -> Result<Option<BlockState>, LevelReadError>` |
| `LevelRef::can_survive` | **present** | `host/block_states.rs:431` `level_can_survive`; generated `:2170` `can_survive(self, host: &dyn Host, pos, state) -> Result<bool, LevelReadError>` |
| `LevelRef::is_unobstructed` | **present** | `host/levels.rs:1078`; generated `:2960` |
| `hook:state_for_placement` v2 | **changed** (`PlacementSource`) | `hooks/state_for_placement.rs`: `context` is vanilla's `BlockPlaceContext`, version 2; the host query runs the Parts with the queried block's default state |
| `getStateForPlacement` host query | `blocked(no-placement-state-query)` **LIFTED** | the row's grep (no host query) is now false |
| `canSurvive` host query | `blocked(no-can-survive-query)` **LIFTED** | the row's grep (no host query) is now false |

Upstream semantics re-derived (`PlaceSnapshot.getPlaceBlockstate`, `StickItemUseContext`):
a cell's context is `pos = cell`, `hit` = the click translated by `clicked - cell`,
`face` = the clicked face, `inside` = the click's inside flag, the player's yaw/pitch/sneak,
`item` = the block item being placed and `replace_clicked` = whether the cell is
replaceable; the state is `block.getStateForPlacement(ctx)`, refused when
`!state.canSurvive(level, pos)` or an entity collides, and only then is the supporting
block's orientation copied in `direction = target`.

### The pin regression this slice hit, and the workaround

The first hosted e2e at `c666da0` died at launch with a fatal recipe error (the crash
report's `Description: Fatal error` is the joined recipe errors): each of the 25 carried
smithing recipes' result patches named `constructionstick:upgrades`, and the world-load
recipe resolver answered `No component with type: 'constructionstick:upgrades'` although
`component_types` declares it (the SDK documents that hook as running "once before content
loads"). The protocol's custom-component registry is installed at startup, but the
resolver's registered check at this pin does not consult it
(`horizon-items/src/item_data/component_values.rs` `decode_patch`: the static table, the
exported registry ids, `persistent_components` and the native table; the prepared
`command-registries.json` carries only vanilla ids and the native table is filled at the
command UI's init). The 25 recipe results now carry the upgrade list in vanilla's
`minecraft:custom_data` instead, and `support::upgrades_option` reads the
`constructionstick:upgrades` component first and the custom data as its fallback. No other
carried data names a native component. This is a pin-level ordering gap worth an upstream
report; the port's observable behaviour (a template applies its upgrade) is unchanged and
re-proved by phases 19e/19f in the green run.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `orient` (`player` keeps the placement state, `target` copies the support), `hit_in_cell` (the click translated into each cell), `last_line` (the readout); 3 new tests |
| `src/support.rs` | `PlacementOrigin` (click, face, hit, inside, yaw/pitch, sneak) and `direction_of`; `cell_state` asks `state_for_placement` for each cell's base state then applies `orient`; `place` checks `can_survive` and `is_unobstructed` before writing; `/constructionstick last` (`register_commands` + `run_mod_command`); the `custom_data_upgrades` fallback |
| `src/lib.rs` | the two command hooks |
| `data/constructionstick/recipe/smithing_upgrade/*.json` (25) | the result patch carries the upgrade list in `minecraft:custom_data` (the pin regression above) |
| `tools/e2e.sh` | CTL at `horizon-c666da0`; phase 37 (player-mode orientation), phase 38 (canSurvive refusal + floor differential), `SELFTEST=orientation`; launch-failure diagnostics |
| `horizon-mod.toml`, `Cargo.toml`, `README.md` | pin re-cut, version 0.2.32, direction/canSurvive text |

Deviations recorded: the air path (a right click into the air) passes no `PlacementOrigin`
because there is no clicked block to derive vanilla's context from, so it keeps the source
state (upstream builds a context from the air hit result; the next slice can do that). The
angel's block click passes one.

### TDD red -> green (hosted, `test/github-actions-constructionstick`)

- **Red run 51346358998**: fmt `EXIT:0`; unit `EXIT:101`, exactly the new tests
  (`E0425 cannot find function orient` x5, `hit_in_cell` x2, `last_line` x2); e2e skipped
  by the `needs: ladder` gate.
- Harness-only reds before green: 51350544563 (ladder green; the launch crash above),
  51372819281 (phase 38 had no stick in hand: vanilla placed one stone), 51379773118
  (`ctl select` before the given item landed), 51383795817 (the readout took the oldest
  chat lines: `messages` is newest-first). Each was a harness bug or the pin regression,
  not a product failure; the product phases before them passed.
- **Green run 51391603680** (generic `SELFTEST=1` leg) and **primary run 51395203926**
  (`-f selftest_name=orientation`): ladder `test result: ok. 95 passed; 0 failed` +
  `EXIT:0` (fmt and clippy `EXIT:0`); package built twice `BUILD_CMP=identical`;
  `CHECK_EXIT=0`; `FITS_EXIT=0`; default e2e `PASS` + `EXIT:0`.

Phase 37 (default leg): `player stick: 0 101 1 minecraft:oak_stairs[facing=north,half=top,
shape=straight,waterlogged=false]` (x3; the clicked centre stair faced south) and
`last placement=minecraft:oak_stairs[facing=north,…] placed=…facing=north… survive=true`
(x3). The inverted leg under `(selftest: must fail) SELFTEST=orientation inversion`:
`FAIL: the player-direction stick placed minecraft:oak_stairs[facing=north,half=top,
shape=straight,waterlogged=false] at 0 101 1, expected facing=south (vanilla
getStateForPlacement)` + `EXIT:1`.
Phase 38 (default leg): `ceiling click: placed 0 torch block(s); off hand torch 64 -> 64`
with the readout `last placement=minecraft:torch placed=minecraft:torch survive=false`
(x3), then the differential `floor click: placed 3 torch block(s); off hand torch 64 -> 61`
with `survive=true` lines.

### Package (hosted)

`constructionstick.hmod` **176,216 B**, SHA-256
`bff2170aba3e9874c87eee81f5ddbee25982210c3cfc20e5357c550de8246dc1`, version inside
0.2.32, `[native] horizon = c666da0…`, mixins `4b21053b…`; two hosted builds byte-identical
(`BUILD1_SHA256=BUILD2_SHA256=bff2170a…`, `BUILD_CMP=identical`), `CHECK_EXIT=0`,
`FITS_EXIT=0`; deployed to the port root from run 51395203926 (`package-deployed.txt`);
`verify-sdk-package.py constructionstick` passes.

Visual: screenshots read-open 31 frame(s) (28 of run 51391603680, 3 of run 51395203926), sha256 456862dfa9fca6af12c02d5f43783082016b0b07bd0045dda0ef989d9c2dce94 (every hash per frame in ../_shared/evidence/constructionstick/shots-verdicts-51391603680.txt and ../_shared/evidence/constructionstick-topup/visual-51395203926.txt; manifests in shots-51391603680/ and shots-51395203926/), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; the orientation leg dispatched manually with `gh workflow run 51395203926 -f selftest_name=orientation` after a push-triggered run ignored the input); single backend: no other backend tried

The three read-open frames of run 51395203926 (`orientation-survival.png`,
`direction-target.png`, `smithing-result.png`) are described in
`../_shared/evidence/constructionstick-topup/visual-51395203926.txt`; every hash is in
`../_shared/evidence/constructionstick/shots-51395203926/shots-manifest.txt`; the PNGs
were deleted locally (never committed). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-51395203926/`; the e2e
logs are copied to `../_shared/evidence/constructionstick/e2e-hosted-51395203926-*.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| `direction = player` (vanilla `getStateForPlacement` orientation) | **tested** (0.2.32) — phase 37: clicked facing=south, placed facing=north at all 3 cells, readout placement=facing=north; `SELFTEST=orientation` inverts it |
| `canSurvive` query | **tested** (0.2.32) — phase 38: an unsupported ceiling plane placed 0 and paid 0 with survive=false, the floor differential placed 3 and paid 3 with survive=true |
| `is_unobstructed` | used in the same guard; the cow-in-a-cell phase is its differential (a cow's cell stays air) |
| `direction = target` (support copy) | **tested** (0.2.23) — phase 24a, re-run green with the placement base |
| `/constructionstick last` readout | **tested** — phases 37/38 parse its lines |
| smithing result upgrade component | **tested** through `minecraft:custom_data` (the pin regression workaround) — phases 19a/19e/19f |
| angel/air path placement state | the air path keeps the source state (no clicked block; upstream builds a context from the air hit) |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| angel fall guard, exact >10 distance | `blocked(no-fall-distance-read)` (unchanged; `on_ground` approximation) |
| options screen, open-GUI/show-previous keys | `not ported` (unchanged) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.32)

> **Construction Sticks 0.2.32 — vanilla's placement state and survival, queried.**
> Every placed cell is now the state vanilla's `getStateForPlacement` would give it at
> that cell (the click translated per cell, the placer's view, the item and the
> replacement flag), so `direction = player` keeps vanilla's orientation instead of the
> clicked state, and `direction = target` copies the supporting block's orientation over
> that same state. A cell whose state cannot survive there (`canSurvive`) or that a
> building entity overlaps (`isUnobstructed`) is skipped before it is written.
> `/constructionstick last` prints the last use's per-cell placement state, final state
> and survival for evidence. At this pin a carried recipe result cannot name a native
> component (the loader resolves the pack before the component types are installed and
> refuses it fatally), so the smithing templates carry their upgrade in
> `minecraft:custom_data`, which the stick reads as its upgrade list.

## Next slice

**The angel's air path placement state** — from the coverage row "angel/air path
placement state | the air path keeps the source state". Upstream's
`ActionAngel.getSnapshotsFromAir` builds the snapshot from the air click's
`BlockHitResult` (`supplier.getPlaceSnapshot(level, currentPos, blockHitResult, null)`), so
`getStateForPlacement` runs there too; the port now has the query but passes no origin on
that path. Build a `PlacementOrigin` from the air hit (pos = the computed cell, face = the
hit's direction, hit translated, source player, item, replace_clicked) and drop the
source-state base. In-game assertion: right-click into the air with an angel stick carrying
oak stairs while looking north; the placed stair reads `facing=north` from the readout and
`ctl block` (and not the source state's facing); `SELFTEST=angelair` inverts the expected
facing. Tier fit: **logic** (one context built on the existing path). The `placed_block`
trigger and the exact angel fall distance stay blocked as recorded.

## Slice 37 — the angel's air path placement state (0.2.33, 2026-12-23)

**Class + tier** unchanged: class **content**, tier **logic**. Licence **MIT** (rank 0).
Campaign pin **Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + mixins
`4b21053b491513f3991272cca1898e39889de06c`**, launcher 0.2.114, game 26.3: the port was
re-cut at this pin by slice 36, so no re-cut was needed (the manifest `[native]` was verified
at the gate). Gate (`../_shared/evidence/constructionstick-topup/gate-slice37.log`):
`licence-gate.py constructionstick` → `constructionstick: MIT  status=ported -> dispatchable`
exit 0; `dispatch-gate.py constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an Add`
exit 0. Registry `main` head is **0.2.32** (the slice-36 delivery, 176,216 B `bff2170a…`), **no
open constructionstick PR** → next patch **0.2.33 unused**. Delivered package at the gate
176,216 B `bff2170a…` (0.2.32).

Scoped goal (previous `## Next slice`, verbatim): "**The angel's air path placement state** …
Upstream's `ActionAngel.getSnapshotsFromAir` builds the snapshot from the air click's
`BlockHitResult` (`supplier.getPlaceSnapshot(level, currentPos, blockHitResult, null)`), so
`getStateForPlacement` runs there too; the port now has the query but passes no origin on that
path. Build a `PlacementOrigin` from the air hit (pos = the computed cell, face = the hit's
direction, hit translated, source player, item, replace_clicked) and drop the source-state base."

### Upstream semantics re-derived (`ItemStick.java:65-77`, `ActionAngel.java:51-69`, `StickItemUseContext.java`, `PlaceSnapshot.java:34-42,90-126`)

The air click is `BlockHitResult.miss(player.getLookAngle(), StickUtil.fromVector(look),
player.blockPosition())`: the location is the **look vector itself** (not the eye position), the
direction is the look's nearest axis and the clicked block is the player's block position.
`getSnapshotsFromAir` hands that hit to `getPlaceSnapshot(level, currentPos, blockHitResult,
null)`, and `StickItemUseContext` rebuilds it for the computed cell as
`new BlockHitResult(hit + (missBlockPos - cell), hit.getDirection(), cell, false)` with the
player's view; `PlaceSnapshot` then runs `item.getBlock().getStateForPlacement(ctx)` - the
source-state base is not used on that path.

### Per-part re-gate at `c666da0`

| part | verdict | cite |
|---|---|---|
| `LevelRef::state_for_placement` | **present (in use since 0.2.32)** | `host/levels.rs:1319-1332`; `generated/mod_api_generated_host.rs:3103` |
| `PlacementContext` fields used by the air origin | **present** | `world/snapshots.rs:31-77`: `pos`, `hit_pos`, `face`, `hit`, `inside`, `source`, `item`, `replace_clicked`; `PlacementSource::Player { yaw, pitch, sneaking }` |
| the air hit's fields | **expressible** | `air_click` (this slice) from the miss above; `inside = false` (`BlockHitResult.miss` reports not-inside) |
| fall-distance read (next slice's row) | **LANDED at `c666da0`** (was `blocked(no-fall-distance-read)`) | `host/entities.rs:372-378` `entity_fall_distance`; `generated/mod_api_generated_host.rs:861-868` `fall_distance(self, host) -> Option<f64>` |

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `air_click(look, feet)` (the miss's hit, face and clicked block); 1 new test (TDD red first, hosted: `E0425 cannot find function air_click`) |
| `src/support.rs` | `PlacementOrigin::of_air` (rotation yaw/pitch, the miss's hit/face/clicked, `inside = false`, the sneaking read); `use_in_air` passes it, so the air path's placement state is vanilla's `getStateForPlacement` answer from the air hit, not the source state |
| `tools/e2e.sh` | `air_cell_look` (the cell for a reported look), `air_state_click` (one horizontal-look air click: the placed stair's facing, the one-item payment and the readout); phase 39a north (facing=north), 39b south (facing=south); `SELFTEST=angelairstate` inverts 39a; header, usage and PASS line |
| `README.md`, `horizon-mod.toml`, `Cargo.toml` | README angel bullet; manifest description; version 0.2.33 |

Deviation recorded: the hit location is the look unit vector as upstream passes it (a quirk of
the Java code, not corrected); `hit_pos` stays the cell, as upstream's rebuilt hit result sets
its block position to the cell.

### TDD red → green (hosted, `test/github-actions-constructionstick`)

- **Red run 51434913963 failure** (push-triggered at `6862f5f`): fmt `EXIT:0`; unit
  `EXIT:101`, `error[E0425]: cannot find function air_click in this scope` (the exact new
  test); e2e skipped by the `needs: ladder` gate.
- **Green run 51436789424 success** (head `6336952`, dispatched manually
  `gh workflow run … -f selftest_name=angelairstate` after `gh-slice.sh dispatch` admission
  refused on the GitHub queue backlog; `GHSLICE_PREPARE_SKIP_CI=1` prepare so no push twin):
  ladder `test result: ok. 96 passed; 0 failed` + `EXIT:0` (fmt `EXIT:0`, clippy `EXIT:0`,
  0 warnings); package built twice byte-identical (`BUILD1_SHA256=BUILD2_SHA256=88c63c58…`,
  `BUILD_CMP=identical`), `CHECK_EXIT=0`, `FITS_EXIT=0` (`c666da0  made for`); default e2e
  `PASS` + `EXIT:0` with 29 captured frames (`SHOT_GATE=PASS … frames=29`). Phase 39,
  verbatim: `look north: {"ok":true,"pitch":2.7320730566771093e-8,"yaw":180.0}`;
  `angel stick into north air: cell 0 101 1 -> minecraft:oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=false]; off hand stairs 3 -> 2`;
  `last readout: last placement=minecraft:oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=false] placed=minecraft:oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=false] survive=true`;
  `look south: {"ok":true,"pitch":2.7320730566771093e-8,"yaw":-0.0}`;
  `angel stick into south air: cell 0 101 5 -> minecraft:oak_stairs[facing=south,half=bottom,shape=straight,waterlogged=false]; off hand stairs 2 -> 1`.
  The inverted leg under `(selftest: must fail) SELFTEST=angelairstate inversion`:
  `FAIL: the angel air stick placed 'minecraft:oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=false]' at 0 101 1 looking north, expected facing=east (the air hit's getStateForPlacement, not the source state)`
  + `EXIT:1`.

### Package (hosted)

`constructionstick.hmod` **177,064 B**, SHA-256
`88c63c5858e34ce95a1f6f5f50d1813cb6322ca7788ad69385c5f9c00e156f74`, version inside 0.2.33,
`[native] horizon = c666da0…`, mixins `4b21053b…`; two hosted builds byte-identical;
`CHECK_EXIT=0`; `FITS_EXIT=0`; deployed to the port root from run 51436789424
(`package-deployed.txt`); `verify-sdk-package.py constructionstick` **1/1**.

Visual: screenshots read-open 1 frame(s), sha256 3518413afce1ae847bca1174668daacdfa487fa4ec6e1b7822f6a9e03de8a4c5, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; dispatch admission refused queue-backlog, manual gh workflow run 51436789424 on the prepared branch); single backend: no other backend tried

The frame `angel-air-state.png` (run 51436789424) shows both `/constructionstick last`
readouts in the chat - `placement=minecraft:oak_stairs[facing=north,…] placed=… survive=true`
then `placement=…[facing=south,…] placed=… survive=true` - the worn stick selected and the
stairs stack at 1 (3 − 2 paid), consistent with the parsed 39a/39b assertions, no
contradiction. Every frame hash is text in
`../_shared/evidence/constructionstick/shots-51436789424/shots-manifest.txt`; the PNGs were
deleted locally after the verdict (never committed upstream). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-{51434913963,51436789424}/`;
the e2e logs are copied to
`../_shared/evidence/constructionstick/e2e-hosted-51436789424-{default,selftest-angelairstate}.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| angel/air path placement state (the source-state base dropped) | **tested** (0.2.33) — phase 39a north (facing=north, readout + `ctl block`) and 39b south (facing=south); `SELFTEST=angelairstate` inverts 39a |
| angel action, air path (target cell, payment, wear) | **tested** (0.2.17) — phase 18a/18b, unchanged |
| angel action, block path | **tested** (0.2.15) — phase 16a/16b, unchanged |
| angel fall guard, exact >10 distance | **landable at `c666da0`** (`EntityRef::fall_distance` now stamped) — still the `on_ground` approximation in this slice; the next slice |
| `direction = player`'s vanilla orientation | **tested** (0.2.32) — phase 37, unchanged |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| options screen, open-GUI/show-previous keys | `not ported` (unchanged; client UI) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.33)

> **Construction Sticks 0.2.33 — the angel's air click builds vanilla's placement state.** A
> right click into the air is a miss hit result anchored at the player (the look vector as its
> location, the look's axis as its face, the player's block as the clicked one), and the angel's
> air path now builds the same placement context from it that a block click does: an oak stair
> right-clicked into the air while looking north places `facing=north` (the stair source's
> default state is `facing=east`), the `/constructionstick last` readout naming the same
> placement state. Proven in game with two looks on the same stick, source and position: north
> placed `facing=north` and south `facing=south`, each paying one off-hand stair
> (`SELFTEST=angelairstate` inverts the north assertion). The exact angel fall distance is now
> landable at this pin (`EntityRef::fall_distance` is stamped) and is the next slice; the
> `placed_block` trigger stays blocked.

## Next slice

**The angel fall guard's exact fall distance** — from the coverage row "angel fall guard,
exact >10 distance | `blocked(no-fall-distance-read)`", whose block no longer holds at
`c666da0`: `EntityRef::fall_distance(host) -> Option<f64>` is stamped (`host/entities.rs:372-378`,
generated `:861-868`). Replace the `on_ground` approximation in `runtime::angel_air_allowed`
with upstream's exact rule (`!creative && !AngelFalling && fallDistance > 10` refuses), keeping
the unavailable-answer rule (None refuses nothing). In-game proof with the phase-36 box
assertion: teleport the player to y=107 and click while falling after a few blocks (dropped
< 10): one block is placed (the current approximation refuses every airborne player, so this
is the red→green differential), then teleport to y=115, let the fall pass 10 blocks and click:
0 placed, 0 paid, 0 worn; `SELFTEST=angelfall` already inverts the falling refusal and stays
the inversion, or a new `SELFTEST=angelfallrange` inverts the short-fall placement. Tier fit:
**logic** (one host read in the existing guard). The `placed_block` trigger stays
`blocked(no-place-event)`, and the options screen/show-previous keys stay `not ported`.

## Slice 38 — the angel fall guard's exact fall distance (0.2.34, 2026-12-24)

**Pin:** Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84` + horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.123, game 26.4.1.
Re-cut with `ports/tools/repin-port.sh constructionstick --bump none --apply` (the manifest
already carried this slice's product change at 0.2.34; no double-bump).

### Gate (before the edit and re-gate at the new pin)

`gate-slice38.log` (c666da0, 00:24Z) and `gate-slice38-ee172b7.log` (ee172b7, 17:01Z) in
`ports/_shared/evidence/constructionstick-topup/`: `licence-gate.py constructionstick` →
`constructionstick: MIT  status=ported -> dispatchable`, exit 0; `dispatch-gate.py
constructionstick` → `constructionstick: licence -> MIT: ok` +
`constructionstick: registry -> OURS on main (status=ported): publish an Update, never an Add`,
exit 0. Registry `main` newest **0.2.33** (`88c63c58…`), open constructionstick PRs `[]`;
port manifest version 0.2.34 unused. Upstream re-derived from the analysis clone:
`ActionAngel.java:57` refuses when `!player.isCreative() && !ConstructionConfig.ANGEL_FALLING.get()
&& player.fallDistance > 10`; `ConstructionConfig.java:131` defines `AngelFalling` false.
SDK at `ee172b7`: `entity_fall_distance` is in
`crates/horizon-mod-vocab/src/host/entities.rs:378`, generated wire at
`api-source/crates/horizon-mod-api/generated/wire_guest_generated.rs:1413`, host impl at
`crates/horizon-client/src/game/modding/native_entity_motion.rs:410`; `EntityRef::fall_distance`
returns `Option<f64>`.

### What changed

| File | Change |
|---|---|
| `src/runtime.rs` | `angel_air_allowed(creative, fall_distance: Option<f64>, angel_falling)` now implements upstream's exact rule `creative || angel_falling || !matches!(fall_distance, Some(fallen) if fallen > 10.0)` (strict `> 10`; an unavailable `None` read refuses nothing); the fall-guard unit test is now `the_angel_air_guard_refuses_only_past_ten_blocks_of_fall` (0/5.5/10 allow, 10.5/11 refuse, None allows, creative and `AngelFalling` bypass) |
| `src/support.rs` | `use_in_air` passes `entity.fall_distance(host)` and `config.angel_falling` to the guard (line 2568); the old `on_ground` approximation is gone |
| `tools/e2e.sh` | phase 36 (falling past ten blocks: 0 placed, 0 paid, 0 worn), 36b (ground differential: 1 placed, 1 paid, 1 worn), 36c (short airborne fall under ten: 1 placed, 1 paid, 1 worn; clears phase 36b's block from the shared box before asserting an empty arena); `SELFTEST=angelfall` inverts phase 36; CTL points at `ports/_shared/bin/horizon-ee172b7/horizon-ctl`, RES default 26.4.1 |
| `horizon-mod.toml`, `Cargo.toml`, `README.md` | version 0.2.34, game 26.4.1, horizon `ee172b7…`, mixins `4b21053b…`; README's angel bullet names the exact `fallDistance > 10` rule |

### TDD red → green (hosted, `test/github-actions-constructionstick`)

- **Red run 51447017156 failure**: fmt `EXIT:0`; unit `EXIT:101` with `E0308 mismatched types`
  on the new exact-distance test (`angel_air_allowed(false, Some(0.0), false)` passing a float
  to the old bool signature); e2e skipped by `needs: ladder`.
- **Earlier c666da0 landing attempts** (before the ee172b7 re-cut): run **51450673328**
  ladder green (`96 passed; 0 failed`), e2e failed phase 36 with
  `FAIL: the falling angel click placed 1 block(s), expected 0 (the fall guard)` + `EXIT:1`
  (package 177,106 B `22c60f64…`); run **51472643762** ladder green, e2e failed phase 36c with
  `FAIL: the short-fall box already holds 1 block(s) before the click` + `EXIT:1` (phase 36b's
  ground block sat in the shared box). The shared-box cleanup and the re-cut at `ee172b7`
  produced the final run.
- **Green run 51608198320 success** (ROUTE_DECISION backend=github kind=full
  runner_label=ubuntu-24.04): fmt `EXIT:0`; clippy `EXIT:0`, 0 warnings; unit
  `test result: ok. 96 passed; 0 failed` + `EXIT:0` (the fall-guard test replaced the old
  on_ground test, total unchanged); package built twice byte-identical
  (`BUILD_CMP=identical`, `BUILD1_SHA256=BUILD2_SHA256=0644364d…`), `CHECK_EXIT=0`,
  `FITS_EXIT=0` (`ee172b7  made for`); default e2e `PASS` + `EXIT:0` with 29 captured frames
  (`SHOT_GATE=PASS run=51608198320 mod=constructionstick frames=29`); inverted
  `SELFTEST=angelfall` →
  `(selftest: asserting the falling angel click placed 1 block, not 0)` /
  `FAIL: the falling angel click placed 0 block(s), expected 1 (the fall guard)` + `EXIT:1`.

Phase 36/36b/36c verbatim from the default leg:
`falling: y 129.76636799395752 -> 116.74883583713114 (dropped 13 blocks); on_ground=false`;
`fall height left above the platform at the click: 16 block(s); fallDistance is past 10`;
`falling angel click: placed 0 block(s); off hand stone 3 -> 3; damage none -> none; health 20.0 -> 11.0`;
`ground angel click: cell minecraft:air -> minecraft:stone; off hand stone 3 -> 2; damage 1`;
`short fall: y 114.92159999847412 -> 113.85489329934836 (dropped 1 blocks); on_ground=false`;
`short-fall angel click: placed 1 block(s); off hand stone 3 -> 2; damage none -> 1`.

### Package (hosted)

`constructionstick.hmod` **177,165 B**, SHA-256
`0644364dccfadd716a912e8e81927d1da7611ad1b3bf595a9973738a5af738d0`, version inside 0.2.34,
game 26.4.1, `[native] horizon = ee172b7…`, mixins `4b21053b…`; two hosted builds
byte-identical; `CHECK_EXIT=0`; `FITS_EXIT=0`; deployed to the port root from run 51608198320
(`package-deployed.txt`); `verify-sdk-package.py constructionstick` **1/1**.

Visual: screenshots read-open 29 frame(s), sha256 a5b9fed9adad7ac29e583ca727e90a5c637950015887824e069b5ed2e37a1de5, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

The 29 read-open frames of run 51608198320 were checked against the parsed assertions; the key
slice frame `angel-fall-guard.png` shows the worn angel stick, 2 off-hand stone and the reduced
health after the fall, consistent with phase 36's 0-placed refusal and 36b's 1-placed ground
click. Every per-frame sha256 and verdict is text in
`../_shared/evidence/constructionstick/shots-verdicts-51608198320.txt` (manifest in
`../_shared/evidence/constructionstick/shots-51608198320/shots-manifest.txt`); the PNGs were
deleted locally after the verdict (never committed upstream). Mirrors:
`../_shared/evidence/github-actions-probes/constructionstick/run-{51447017156,51450673328,51472643762,51608198320}/`;
the e2e logs are copied to
`../_shared/evidence/constructionstick/e2e-hosted-51608198320-{default,selftest-angelfall}.log`.

### Coverage (this slice)

| family (in the jar) | status |
|---|---|
| angel fall guard, exact >10 distance | **tested** (0.2.34) — phase 36 (falling past ten: 0 placed/paid/worn), 36b (ground: 1 placed/1 paid/1 worn), 36c (short airborne fall under ten: 1 placed/1 paid/1 worn); `SELFTEST=angelfall` inverts 36; unit test covers 10.0 allow, >10 refuse, None allow, creative/AngelFalling bypass |
| `AngelFalling` config | **unit-tested** (`angel_air_allowed`); phase 36 writes `AngelFalling = false`; config-lift in game is the next slice |
| angel/air path placement state (the source-state base dropped) | **tested** (0.2.33) — phase 39a north (facing=north) and 39b south (facing=south); `SELFTEST=angelairstate` inverts 39a |
| angel action, air path (target cell, payment, wear) | **tested** (0.2.17) — phase 18a/18b, unchanged |
| angel action, block path | **tested** (0.2.15) — phase 16a/16b, unchanged |
| `direction = player`'s vanilla orientation | **tested** (0.2.32) — phase 37, unchanged |
| `placed_block` trigger / statistic | `blocked(no-place-event)` (unchanged) |
| options screen, open-GUI/show-previous keys | `not ported` (unchanged; client UI) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.34)

> **Construction Sticks 0.2.34 — the angel's fall guard reads the exact fall distance.**
> The angel air click now reads the host's `Entity.fallDistance` and refuses only a survival
> player past ten blocks (upstream's `!creative && !AngelFalling && fallDistance > 10`), with
> an unavailable read refusing nothing. Proven in game at Horizon `ee172b7` / Minecraft
> 26.4.1: a player falling 13 blocks clicked the angel stick and placed 0 blocks, paid 0 stone
> and wore 0 damage; the same click from the ground placed 1 block, paid 1 stone and wore 1
> damage; a short airborne fall (1 block, under ten) still placed 1 block, paid 1 stone and
> wore 1 damage (the old `on_ground` approximation refused every airborne player).
> `SELFTEST=angelfall` inverts the falling refusal (`EXIT:1`).

## Next slice

**The `AngelFalling` config lift and the creative bypass, proven in game** — from the coverage
row "`AngelFalling` config | unit-tested (`angel_air_allowed`); phase 36 writes
`AngelFalling = false`". Phase 36 currently exercises only the default survival refusal, while
the guard has two bypass branches (the config and creative mode) that are unit-tested but not
yet in-game asserted. Tier fit: **logic** (no new API; two branches of the existing guard).
In-game assertion: write config `[misc] AngelFalling = true`, rebuild the stone wall, keep the
player survival at `y=100`, `ctl command "tp @s 0 130 3"`, poll `ctl state` until the drop is
at least 12 blocks and `on_ground=false`, `ctl use-item`, then assert `box_blocks -4 101 1 5
170 8` rises by **1**, the off-hand stone goes **3 -> 2**, and the held stick's damage goes
**none -> 1**; then restore `AngelFalling = false`, switch to creative (`gamemode creative @s`),
repeat the fall click and assert the same **+1 block / -1 stone / no damage**; add
`SELFTEST=angelfallconfig` inverting the config-lift assertion to expect **0 placed**. The
`placed_block` trigger stays `blocked(no-place-event)`, and the options screen/show-previous
keys stay `not ported`.
