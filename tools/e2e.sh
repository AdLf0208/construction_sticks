#!/usr/bin/env bash
# In-game check for Construction Sticks (plane construction + durable sticks).
#
# Twenty-one phase groups, all in survival so the supply and the durability are actually paid:
#
#   1. stone wall 5x3: a wooden stick (limit 3) right-clicked on its south face
#      must place exactly 3 stone in the face's plane (z=1) and consume
#      exactly 3 stone items.
#   2. stone-brick stairs wall: the three placed stairs must carry the clicked
#      stair's `facing=north`. The stairs' default state is `facing=east` and the
#      SDK has no `getStateForPlacement` query, so the glue copies the clicked
#      state: a default-state write would leave facing=east and fail here.
#   3. stone wall with a replaceable cell (a snow layer) in the plane: the fill
#      replaces it, as upstream's `replace` option (default on) does. A cell may
#      only be air in this port's 0.1.0, so the 0.1.0 rule would leave the snow
#      and place its three blocks elsewhere.
#   4. a world border: a fill begun on an allowed block writes no cell outside it.
#   5. every carried recipe (five sticks and five upgrade templates) crafts in a
#      real crafting table against its declared pattern, with the result id and
#      count asserted and every ingredient consumed (`tools/craft_recipes.py`).
#   6. the stick is durable (slice 2): it is one per stack; three placed blocks
#      cost three durability; and a stick at damage 58 places one block and
#      breaks (its tier's 59th use).
#   7. a living entity in a plane cell (a frozen cow at (1,101,1)): that cell
#      stays air and the fill goes around it, placing 3 elsewhere and consuming
#      3 stone. Without the obstruction check the cow's cell is filled.
#   8. the off hand is the last loose supply pool (upstream's take order): with
#      no stone in the main inventory and exactly 3 in the off hand, the fill
#      places 3 and the off hand pays all 3. Before this slice the off hand
#      was not supply at all, so nothing would place.
#   9. an off-hand block item is the only source (upstream `getSupply`): dirt
#      in the off hand places dirt on a stone wall — with the main inventory
#      empty (9a) and stocked (9b, main stone untouched); with no source
#      anywhere nothing places (9c).
#  10. similar supply (`match = similar`, the default): upstream's default
#      similar group is the dirt family, so 10a pays a dirt wall from
#      grass_block items (placing grass_block), 10b grows the plane over
#      grass_block/podzol supports, and 10c (cobblestone for stone — no such
#      group upstream) places nothing.
#  11. `#non_placable` blacklist: a world data pack adds bedrock to the tag
#      (the shipped tag is powah-only) and `/reload` rebuilds the tables, so
#      11a places nothing from bedrock on a bedrock wall, while 11b (dirt in
#      the off hand) still places — the blacklist filters sources.
#  12. per-stack option components, read side: 12a `match=exact` does not
#      extend the supply pool (the plain stick pays a dirt wall from
#      grass_block, the exact stick pays and places nothing), 12b `match=exact`
#      does not grow over a similar support (the plain stick fills the cell
#      behind grass_block), 12c `lock=vertical` grows only the vertical column
#      (the plain stick spreads sideways), 12d a lock that disallows the face
#      (`northsouth` on a south face) places nothing. One guarded screenshot
#      is taken after 12c for the read-open visual record.
#  13. the `replace` option, read side: 13a the plain stick (default on) fills
#      a non-air replaceable cell (a snow layer), 13b a `replace=false` stick on
#      the same wall leaves the snow, places nothing and pays nothing, 13c the
#      same stick still fills a plain air plane (the option refuses the cell,
#      not the job). One guarded screenshot is taken after 13c.
#  14. the `random` option, read side: 14a with only dirt held (and the stick)
#      the plain stick places nothing on a stone wall (the clicked item and
#      its similar set are not held); 14b a `random=true` stick draws its
#      supply from every block item in the hotbar + off hand, so it places the
#      held dirt and pays it. One guarded screenshot is taken after 14b.
#  15. the `upgrades` option, read side, and the destruction action: 15a a
#      copper stick with no upgrade builds (the wall stays whole); 15b the
#      same stick carrying `constructionstick:upgrades=["constructionstick:destruction"]`
#      removes 3 wall blocks (the copper tier's destruction limit) with no
#      supply at all, pays no item, drops no item entity (voided) and carries
#      damage 3. One guarded screenshot is taken after 15b.
#  16. the angel action (second mode): 16a the plain stick fills the clicked
#      south plane and leaves the cell on the wall's north side air (baseline);
#      16b a stick carrying `constructionstick:upgrades=["constructionstick:angel"]`
#      clicked on the same south face steps opposite the face and places
#      exactly one block on the north side (the far cell), pays exactly one
#      stone and wears exactly one damage, leaving the south plane empty. One
#      guarded screenshot is taken after 16b.
#  17. the replacement action (third mode): 17a the plain stick with dirt in
#      the off hand builds in FRONT of the wall (the off-hand override), leaving
#      the wall whole (baseline); 17b a stick carrying
#      `constructionstick:upgrades=["constructionstick:replacement"]` on the
#      same wall swaps the clicked cell and its plane neighbours for the
#      off-hand block (dirt), pays the off-hand dirt, wears one per block and
#      drops the replaced stone as item entities. One guarded screenshot is
#      taken after 17b.
#  18. the angel action's air path: 18a the plain stick right-clicked into the
#      air places nothing (no action but the angel has an air path); 18b a stick
#      carrying `constructionstick:upgrades=["constructionstick:angel"]`,
#      clicked into open air while standing and looking straight south, places
#      exactly one block at round(playerCentre + look*2) from the off-hand
#      stone, pays one and wears one. One guarded screenshot after 18b.
#  19. the smithing table applies an upgrade template: 19a a stick + template_angel
#      + a feather in a real smithing table yields the stick carrying
#      `constructionstick:upgrades=["constructionstick:angel"]` (read back through
#      `/data get entity @s SelectedItem`); 19b that smithed stick runs the angel
#      action on the wall (far cell placed, clicked plane untouched); 19c without
#      the template the result slot stays empty; 19d a stick that already carries
#      an upgrade is refused in the base slot (the pin's static recipe component
#      cannot merge, so a second template would lose the first); 19e every one of
#      the 25 carried smithing recipes (5 stick tiers x 5 templates, read from the
#      port's own data) is applied in the table, the result slot's id and the
#      upgrade list asserted (carried in `minecraft:custom_data`: the pin refuses
#      a native component in a recipe result at load); 19f each template's
#      smithed stick runs its action (destruction removes the wall, battery
#      places from inherited energy, replacement swaps the clicked cell,
#      unbreakable places without wear, angel places the far cell). One guarded
#      screenshot after 19a's result and one after 19f's battery.
#  20. the battery upgrade: 20a a wooden stick carrying
#      `constructionstick:upgrades=["constructionstick:battery"]` and 200 stored
#      energy fills the 3-block plane, drains exactly 30 energy (10 per block)
#      and carries no damage; 20b with only 20 energy the energy caps the job at
#      2 blocks (below the tier's 3) and the battery reaches 0. One guarded
#      screenshot is taken after 20a.
#  21. the unbreakable upgrade: 21a a stick carrying
#      `constructionstick:upgrades=["constructionstick:unbreakable"]` fills the
#      3-block plane, pays 3 stone and carries no damage component (the wear is
#      skipped); 21b the same stick at damage 58 still places 3 blocks (its
#      remaining durability is unlimited) and keeps damage 58; 21c a battery
#      stick is refused in the base slot while the unbreakable template sits in
#      the template slot (the pair is incompatible upstream). One guarded
#      screenshot is taken after 21a.
#  22. the config file (constructionstick-common.toml): 22a with the default
#      config a cobblestone-only inventory pays nothing for a stone wall (no
#      such similar group); 22b after writing a custom SimilarBlocks group
#      (`minecraft:stone;minecraft:cobblestone`) the same click places and pays
#      3 cobblestone; 22c a [wooden_stick] limit = 5 override places 5 blocks;
#      22d a [misc] MaxRange = 1 override refuses the cells two columns away
#      (a diamond stick places the 3x3 within one block, 9, not 15). One guarded
#      screenshot is taken after 22b.
#  23. the block-entity list (BEList/BEWhitelist): 23a with the default config
#      a chest (a block with a block entity) drawn by a random stick is an
#      ordinary source: 3 chests place and pay; 23b the same click with
#      BEList = ["minecraft"] places and pays 0 (the blacklist denies the
#      chest's block entity). One guarded screenshot is taken after 23a.
#  27. the option write side (upstream `KeybindHandler` + `PacketStickOption`):
#      with a stick carrying `constructionstick:direction="target"` in hand the
#      port's direction key is pressed; the client sends its own payload and the
#      server writes the held stack's component to `player`, a second press
#      cycling back to `target`. One guarded screenshot is taken after the write.
#  28. the remaining option keys (the same payload channel): 28 with a stick
#      carrying `constructionstick:lock="nolock"` the lock key is pressed; the
#      component reads `horizontal`, a second press `vertical` (LOCK's enum
#      order); 28b a `match="similar"` stick reads `any` then `exact`; 28c a
#      `replace=true` stick reads 0; 28d a `random=false` stick reads 1. One
#      guarded screenshot is taken after 28.
#  29. the upgrade-cycle key (upstream `change_upgrade`): with a stick carrying
#      `constructionstick:upgrades=["constructionstick:angel","constructionstick:destruction"]`
#      the upgrade key is pressed; the list rotates to destruction first (the
#      active action), so the same click removes the 3-block wall instead of
#      placing the angel far cell. One guarded screenshot after the click.
#  30. the undo key (upstream `UndoHistory` + `undo`): a wooden stick places a
#      3-block plane, then the undo key reverts that job: the plane reads air
#      again and the 3 stone items are back in the inventory. One guarded
#      screenshot after the undo.
#  31. the destruction job's undo: a 3-block stone wall, a copper destruction
#      stick clicked on it (wall stone 3 -> 0, no item paid) and the undo key:
#      the wall reads 3 stone again with its clicked cell stone, and the stone
#      inventory count is unchanged (the destroyed blocks were voided, not
#      paid). One guarded screenshot after the undo.
#  32. the undo's canRestore guard: the same 3-block destruction job, then the
#      player's block (dirt) in one of the destroyed cells, then the undo key:
#      only the two clear cells are restored (wall stone 2, not 3), the
#      player's block is left untouched and the history entry keeps the
#      blocked cell; clearing that cell and pressing the key again restores
#      the last block (wall stone 3). One guarded screenshot after the second
#      undo.
#  33. the undo's canRestore guard for a colliding entity: the same 3-block
#      destruction job on a horizontal wall, then a frozen cow ({NoAI:1b}) in
#      the middle cell, then the undo key: the two other cells are restored
#      (wall stone 2, not 3), the cow's cell stays air and the cow is still
#      there, and the history entry keeps that cell; moving the cow out and
#      pressing the key again restores the last block (wall stone 3). One
#      guarded screenshot after the first undo.
#  34. the undo guard's creative bypass: the same horizontal 3-block destruction
#      job, the player switched to creative (`ctl status` .creative asserted),
#      then a dirt block in one destroyed cell and a frozen cow in another,
#      then the undo key: `canRestore` short-circuits after `mayInteract` for a
#      creative player, so all three cells are restored (wall stone 3, both
#      obstructed cells read minecraft:stone) where a survival undo restores 1.
#      One guarded screenshot after the undo; the player is put back in
#      survival.
#  35. the undo's mayInteract refusal at the world border: the same horizontal
#      3-block destruction job, the player switched to creative, then the world
#      border moved so exactly one destroyed cell lies outside it, then the undo
#      key: `canRestore` tests `mayInteract` before the creative short-circuit,
#      so the outside cell is refused even for the creative player (wall stone
#      2, the outside cell reads minecraft:air) where the border-less creative
#      undo restored 3, and the history entry keeps that cell; widening the
#      border and pressing the key again restores the third block (wall stone
#      3). One guarded screenshot after the first undo; the player is put back
#      in survival.
#  36. the angel fall guard: the player is teleported above the platform and
#      the angel air click is made while falling (more than 10 blocks dropped,
#      the threshold upstream refuses past): nothing is placed in the box
#      around the click, no stone is paid and the stick wears nothing
#      (`Entity.fallDistance > 10`, the exact upstream rule). The same click
#      from the ground then places the block at round(centre + look*2), pays
#      one stone and wears one damage. Then a short fall (under ten blocks)
#      places one block, pays one stone and wears one - the differential
#      against the old on_ground approximation, which refused every airborne
#      player. One guarded screenshot after the ground placement.
#  39. the angel air path's placement state: the air click is a miss at the
#      player, and the angel builds its snapshot from it (upstream
#      ActionAngel.getSnapshotsFromAir -> getPlaceSnapshot), so vanilla's
#      getStateForPlacement runs there: an oak stair clicked into the air while
#      looking north is placed facing=north (the source's default state is
#      facing=east), with the /constructionstick last readout naming the same
#      placement state, and a second click looking south places facing=south -
#      the same stick, source and position, only the look differing. One
#      guarded screenshot after the two clicks.
#
#   GAME=<launcher-built horizon-client> tools/e2e.sh
#   GAME=… COUNTERFACTUAL=1 tools/e2e.sh    # same click, plain minecraft:stick:
#                                          # 0 blocks placed, 0 stone consumed
#   GAME=… SELFTEST=1 tools/e2e.sh          # expects four placed blocks: must FAIL
#   GAME=… SELFTEST=wear tools/e2e.sh       # expects damage 4 after three blocks: must FAIL
#   GAME=… SELFTEST=recipe tools/e2e.sh     # expects the next stick's id from the first
#                                          # pattern: must FAIL
#   GAME=… SELFTEST=obstruct tools/e2e.sh   # expects the cow's cell filled: must FAIL
#   GAME=… SELFTEST=offhand tools/e2e.sh    # expects 1 stone left in the off hand: must FAIL
#   GAME=… SELFTEST=offsource tools/e2e.sh  # expects stone placed, not dirt: must FAIL
#   GAME=… SELFTEST=similar tools/e2e.sh    # expects dirt placed by phase 10a, not grass_block: must FAIL
#   GAME=… SELFTEST=blacklist tools/e2e.sh  # expects 3 bedrock placed by phase 11a: must FAIL
#   GAME=… SELFTEST=options tools/e2e.sh    # expects the exact-match stick to place 3 similar blocks: must FAIL
#   GAME=… SELFTEST=replace tools/e2e.sh    # expects the replace=false stick to fill the snow cell: must FAIL
#   GAME=… SELFTEST=random tools/e2e.sh     # expects the random stick to place 0 dirt blocks: must FAIL
#   GAME=… SELFTEST=destruction tools/e2e.sh # expects the destruction stick to remove 0 wall blocks: must FAIL
#   GAME=… SELFTEST=angel tools/e2e.sh      # expects the angel stick to leave the far cell air: must FAIL
#   GAME=… SELFTEST=replacement tools/e2e.sh # expects the replacement stick to leave the clicked cell stone: must FAIL
#   GAME=… SELFTEST=angelair tools/e2e.sh   # expects the angel air stick to leave the cell air: must FAIL
#   GAME=… SELFTEST=smithing tools/e2e.sh   # expects the smithed stick to carry the destruction
#                                          # upgrade and no far cell: must FAIL
#   GAME=… SELFTEST=smithingtemplates tools/e2e.sh
#                                          # expects the first of the 25 smithing recipes to carry
#                                          # the wrong component: must FAIL
#   GAME=… SELFTEST=battery tools/e2e.sh    # expects the battery to still hold 200 after three blocks: must FAIL
#   GAME=… SELFTEST=unbreakable tools/e2e.sh # expects damage 3 after 3 unbreakable blocks: must FAIL
#   GAME=… SELFTEST=config tools/e2e.sh     # expects the custom-group click to place 0 blocks: must FAIL
#   GAME=… SELFTEST=befilter tools/e2e.sh   # expects the BEList click to place 3 chests: must FAIL
#   GAME=… SELFTEST=direction tools/e2e.sh  # expects the target-direction stick to place facing=north at the east support: must FAIL
#   GAME=… SELFTEST=container tools/e2e.sh  # expects a bundle source to place 0 blocks: must FAIL
#   GAME=… SELFTEST=sound tools/e2e.sh      # expects the stick click to hear 0 place sounds: must FAIL
#   GAME=… SELFTEST=option tools/e2e.sh     # expects direction to stay target after the key: must FAIL
#   GAME=… SELFTEST=optionlock tools/e2e.sh # expects lock to read vertical after one key: must FAIL
#   GAME=… SELFTEST=optionupgrade tools/e2e.sh # expects the upgrade list to still start with angel: must FAIL
#   GAME=… SELFTEST=optionundo tools/e2e.sh # expects the plane to still hold 3 blocks after the undo key: must FAIL
#   GAME=… SELFTEST=optiondestructundo tools/e2e.sh
#                                          # expects the wall to still hold 0 blocks after the undo key: must FAIL
#   GAME=… SELFTEST=optionundoguard tools/e2e.sh
#                                          # expects 3 restored wall blocks after the guarded undo, not 2: must FAIL
#   GAME=… SELFTEST=optionundoguardent tools/e2e.sh
#                                          # expects 3 restored wall blocks after the cow-guarded undo, not 2: must FAIL
#   GAME=… SELFTEST=optionundoguardcreative tools/e2e.sh
#                                          # expects 1 restored wall block after the creative undo, not 3: must FAIL
#   GAME=… SELFTEST=optionundoguardborder tools/e2e.sh
#                                          # expects 3 restored wall blocks after the border-guarded undo, not 2: must FAIL
#   GAME=… SELFTEST=angelfall tools/e2e.sh  # expects the falling angel click to place 1 block: must FAIL
#   GAME=… SELFTEST=angelfallconfig tools/e2e.sh
#                                          # expects AngelFalling=true to place 0 blocks: must FAIL
#   GAME=… SELFTEST=angelairstate tools/e2e.sh
#                                          # expects the north air-placed stair to face east (the source state): must FAIL
#   GAME=… SELFTEST=orientation tools/e2e.sh
#                                          # expects the player-direction stick to place the clicked facing=south, not north: must FAIL
#   GAME=<the same Nightly without the package> tools/e2e.sh
#                                          # the control: the stick ids are unknown
#
# The counterfactual is how the check proves it can fail: the scenario and every
# assertion are unchanged, only the port's item is withheld. A plain stick has no
# use, so it must place nothing and consume nothing. SELFTEST is the same proof on
# the default run (an assertion that must not hold).
#
# The SDK package is one flat `.hmod` that carries both halves (code in `src/`, the
# sticks' assets/data at the root), so the game must be built **by the launcher**
# with this package installed — there is no `--dev-mod` content folder and no
# embedded-content helper any more:
#
#   horizon-launcher native-build <this port> --instance <instance> --trust-native-code
#
# then point GAME at that instance's `horizon-client`. `CONTROL_GAME` is an
# optional second instance built **without** this package; when it is given, the run
# first proves the stick cannot be given there (the phases cannot pass vacuously).
#
# NOT RUN in the 0.2.0 migration: `horizon-launcher` is not installed in this
# environment (see notes.md, "Not re-run in this migration"). The 0.1.0 transcripts
# remain the behaviour's evidence; this script is what must be re-run to claim
# `ported`.
set -euo pipefail

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
# The control binary is shared at the campaign pin; the game is the launcher's build.
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-ee172b7/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-${E2E_TMP:-/tmp/opencode}/constructionstick-e2e-run.sock}
SHOT_DIR=${SHOT_DIR:-$PORT/e2e-shots}
COUNTERFACTUAL=${COUNTERFACTUAL:-0}
SELFTEST=${SELFTEST:-0}
WORLD=${WORLD:-ConstructionStickE2E}

[ -n "$GAME" ] || {
    echo "GAME must name a launcher-built horizon-client carrying constructionstick.hmod" >&2
    echo "  horizon-launcher native-build $PORT --instance <i> --trust-native-code" >&2
    exit 1
}
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
[ -f "$PORT/horizon-mod.toml" ] || { echo "missing the SDK package: $PORT" >&2; exit 1; }

if [ "$COUNTERFACTUAL" = 1 ]; then
    TOOL=minecraft:stick
    EXPECT_PLACED=0
    EXPECT_CONSUMED=0
else
    TOOL=constructionstick:wooden_stick
    EXPECT_PLACED=3
    EXPECT_CONSUMED=3
fi
EXPECT_DAMAGE=3
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest: asserting 4 blocks placed instead of $EXPECT_PLACED)"
    EXPECT_PLACED=4
fi
if [ "$SELFTEST" = wear ]; then
    echo "(selftest: asserting the stick carries damage 4 after three blocks, not $EXPECT_DAMAGE)"
    EXPECT_DAMAGE=4
fi
EXPECT_COWCELL=minecraft:air
if [ "$SELFTEST" = obstruct ]; then
    echo "(selftest: asserting the cow's cell is filled with stone, not left $EXPECT_COWCELL)"
    EXPECT_COWCELL=minecraft:stone
fi
EXPECT_OFFHAND_LEFT=0
if [ "$SELFTEST" = offhand ]; then
    echo "(selftest: asserting $EXPECT_OFFHAND_LEFT stone is left in the off hand, not 1)"
    EXPECT_OFFHAND_LEFT=1
fi
EXPECT_PLACED_ID=minecraft:dirt
if [ "$SELFTEST" = offsource ]; then
    echo "(selftest: asserting the placed block is $EXPECT_PLACED_ID, not minecraft:dirt)"
    EXPECT_PLACED_ID=minecraft:stone
fi
EXPECT_SIMILAR_ID=minecraft:grass_block
if [ "$SELFTEST" = similar ]; then
    echo "(selftest: asserting the similar-supply placed block is $EXPECT_SIMILAR_ID, not minecraft:grass_block)"
    EXPECT_SIMILAR_ID=minecraft:dirt
fi
EXPECT_BLACKLIST_PLACED=0
if [ "$SELFTEST" = blacklist ]; then
    echo "(selftest: asserting the blacklisted bedrock click places $EXPECT_BLACKLIST_PLACED blocks, not 3)"
    EXPECT_BLACKLIST_PLACED=3
fi
EXPECT_EXACT_SUPPLY=0
EXPECT_EXACT_BEHIND=minecraft:air
if [ "$SELFTEST" = options ]; then
    echo "(selftest: asserting the match=exact stick places 3 similar blocks and fills behind grass, not 0/air)"
    EXPECT_EXACT_SUPPLY=3
    EXPECT_EXACT_BEHIND=minecraft:dirt
fi
EXPECT_REPLACE_SNOW=minecraft:snow
if [ "$SELFTEST" = replace ]; then
    echo "(selftest: asserting the replace=false stick fills the snow cell, not leaves it)"
    EXPECT_REPLACE_SNOW=minecraft:stone
fi
EXPECT_RANDOM_PLACED=3
if [ "$SELFTEST" = random ]; then
    echo "(selftest: asserting the random stick places $EXPECT_RANDOM_PLACED dirt blocks, not 0)"
    EXPECT_RANDOM_PLACED=0
fi
EXPECT_DESTROYED=3
if [ "$SELFTEST" = destruction ]; then
    echo "(selftest: asserting the destruction stick removed $EXPECT_DESTROYED wall blocks, not 0)"
    EXPECT_DESTROYED=0
fi
EXPECT_ANGEL_FAR=minecraft:stone
if [ "$SELFTEST" = angel ]; then
    echo "(selftest: asserting the angel stick left the far cell $EXPECT_ANGEL_FAR, not filled it)"
    EXPECT_ANGEL_FAR=minecraft:air
fi
EXPECT_REPLACE_CELL=minecraft:dirt
if [ "$SELFTEST" = replacement ]; then
    echo "(selftest: asserting the replacement stick left the clicked cell $EXPECT_REPLACE_CELL, not swapped it)"
    EXPECT_REPLACE_CELL=minecraft:stone
fi
EXPECT_ANGEL_AIR=minecraft:stone
if [ "$SELFTEST" = angelair ]; then
    echo "(selftest: asserting the angel air stick left the cell $EXPECT_ANGEL_AIR, not filled it)"
    EXPECT_ANGEL_AIR=minecraft:air
fi
EXPECT_SMITH_UPGRADE='["constructionstick:angel"]'
EXPECT_SMITH_FAR=minecraft:stone
if [ "$SELFTEST" = smithing ]; then
    echo "(selftest: asserting the smithed stick carries the destruction upgrade and left the far cell air, not angel/filled)"
    EXPECT_SMITH_UPGRADE='["constructionstick:destruction"]'
    EXPECT_SMITH_FAR=minecraft:air
fi
# The first of the 25 smithing recipes (read from the port's data in phase 19e)
# must carry its template's upgrade; the inversion asserts a different one.
EXPECT_SMITH_TEMPLATES_INVERT=0
if [ "$SELFTEST" = smithingtemplates ]; then
    echo "(selftest: must fail) the first smithing recipe's component is asserted wrong"
    EXPECT_SMITH_TEMPLATES_INVERT=1
fi
EXPECT_BATTERY=170
if [ "$SELFTEST" = battery ]; then
    EXPECT_BATTERY=200
    echo "(selftest: asserting the battery holds $EXPECT_BATTERY after three blocks, not 170)"
fi
EXPECT_UNBREAKABLE_DAMAGE=""
if [ "$SELFTEST" = unbreakable ]; then
    EXPECT_UNBREAKABLE_DAMAGE=3
    echo "(selftest: asserting the unbreakable stick carries damage $EXPECT_UNBREAKABLE_DAMAGE after three blocks, not none)"
fi
EXPECT_CONFIG_PLACED=3
if [ "$SELFTEST" = config ]; then
    EXPECT_CONFIG_PLACED=0
    echo "(selftest: asserting the custom-group click places $EXPECT_CONFIG_PLACED blocks, not 3)"
fi
EXPECT_BE_PLACED=0
if [ "$SELFTEST" = befilter ]; then
    EXPECT_BE_PLACED=3
    echo "(selftest: asserting the BEList click places $EXPECT_BE_PLACED chests, not 0)"
fi
EXPECT_DIRECTION_EAST=facing=east
if [ "$SELFTEST" = direction ]; then
    echo "(selftest: asserting the target-direction stick placed $EXPECT_DIRECTION_EAST at the east support, not the support's own facing)"
    EXPECT_DIRECTION_EAST=facing=north
fi
EXPECT_CONTAINER_PLACED=3
if [ "$SELFTEST" = container ]; then
    echo "(selftest: asserting the bundle click places $EXPECT_CONTAINER_PLACED blocks, not 3)"
    EXPECT_CONTAINER_PLACED=0
fi
EXPECT_SOUND=1
if [ "$SELFTEST" = sound ]; then
    echo "(selftest: asserting the stick click heard $EXPECT_SOUND place sound(s), not 0)"
    EXPECT_SOUND=0
fi
EXPECT_DIRECTION_AFTER=player
if [ "$SELFTEST" = option ]; then
    echo "(selftest: asserting direction stays target after the key, not player)"
    EXPECT_DIRECTION_AFTER=target
fi
EXPECT_LOCK_AFTER=horizontal
if [ "$SELFTEST" = optionlock ]; then
    echo "(selftest: asserting lock reads vertical after one key, not horizontal)"
    EXPECT_LOCK_AFTER=vertical
fi
EXPECT_UPGRADE_FIRST=constructionstick:destruction
if [ "$SELFTEST" = optionupgrade ]; then
    echo "(selftest: asserting the upgrade list still starts with angel after the key, not destruction)"
    EXPECT_UPGRADE_FIRST=constructionstick:angel
fi
EXPECT_UNDO_PLANE=0
if [ "$SELFTEST" = optionundo ]; then
    echo "(selftest: asserting the plane still holds 3 blocks after the undo key, not 0)"
    EXPECT_UNDO_PLANE=3
fi
EXPECT_UNDO_WALL=3
if [ "$SELFTEST" = optiondestructundo ]; then
    echo "(selftest: asserting the wall still holds 0 blocks after the undo key, not 3)"
    EXPECT_UNDO_WALL=0
fi
EXPECT_UNDO_GUARD=2
if [ "$SELFTEST" = optionundoguard ]; then
    echo "(selftest: asserting the guarded undo restored 3 wall blocks, not 2)"
    EXPECT_UNDO_GUARD=3
fi
EXPECT_UNDO_GUARD_ENT=2
if [ "$SELFTEST" = optionundoguardent ]; then
    echo "(selftest: asserting the cow-guarded undo restored 3 wall blocks, not 2)"
    EXPECT_UNDO_GUARD_ENT=3
fi
EXPECT_UNDO_GUARD_CREATIVE=3
if [ "$SELFTEST" = optionundoguardcreative ]; then
    echo "(selftest: asserting the creative undo restored 1 wall block, not 3)"
    EXPECT_UNDO_GUARD_CREATIVE=1
fi
EXPECT_UNDO_GUARD_BORDER=2
if [ "$SELFTEST" = optionundoguardborder ]; then
    echo "(selftest: asserting the border-guarded undo restored 3 wall blocks, not 2)"
    EXPECT_UNDO_GUARD_BORDER=3
fi
# Phase 36: the angel fall guard. A falling player's air click places nothing
# (exact upstream rule: the host's `Entity.fallDistance` > 10 refuses).
EXPECT_FALL_PLACED=0
if [ "$SELFTEST" = angelfall ]; then
    echo "(selftest: asserting the falling angel click placed 1 block, not 0)"
    EXPECT_FALL_PLACED=1
fi
# Phase 36d: AngelFalling=true lifts the fall guard in survival; the inversion
# asserts that the config-lifted click still places 0 blocks.
EXPECT_CONFIG_FALL_PLACED=1
if [ "$SELFTEST" = angelfallconfig ]; then
    echo "(selftest: asserting the AngelFalling=true falling click placed 0 blocks, not 1)"
    EXPECT_CONFIG_FALL_PLACED=0
fi
# Phase 37: direction=player keeps vanilla's getStateForPlacement answer. The
# clicked stair faces south while the player looks north, so the clicked-state
# base (the pre-slice behaviour) and the vanilla answer differ.
EXPECT_PLAYER_FACING=north
if [ "$SELFTEST" = orientation ]; then
    echo "(selftest: asserting the player-direction stick placed the clicked facing=south, not north)"
    EXPECT_PLAYER_FACING=south
fi
# Phase 39: the angel air path builds vanilla's placement state from the air
# hit. Looking north places facing=north; the stair source's default is east.
EXPECT_AIR_FACING=north
if [ "$SELFTEST" = angelairstate ]; then
    echo "(selftest: asserting the north air-placed stair faces east (the source state), not north)"
    EXPECT_AIR_FACING=east
fi
# The hosted workflow accepts an inverted leg only when its log carries the
# inversion marker; print it honestly (the leg below IS the inverted run).
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest, must fail) the generic inversion"
elif [ "$SELFTEST" != 0 ]; then
    echo "(selftest: must fail) SELFTEST=$SELFTEST inversion"
fi

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}/constructionstick-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$SHOT_DIR"
rm -f "$SOCK"
# The game's game folder defaults to the working directory: run from scratch so
# saves/options/caches never land in the port tree.
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
count_item() { ctl inventory | jq -r --arg i "$1" '[.counts[$i] // 0] | add'; }
# The built plane, exactly: the 5x3 face at z=1 (x -3..3, y 100..102). The
# wall itself is at z=0, so every stone in this box is a placed cell.
plane_stone() { plane_count minecraft:stone; }
plane_count() { ctl blocks -3 100 1 3 102 1 | jq --arg i "$1" '[.blocks[] | select(.[3] == $i or (.[3] | startswith($i + "[")))] | length'; }
# The clicked wall itself (z=0), the destruction action's plane.
wall_count() { ctl blocks -2 100 0 2 102 0 | jq --arg i "$1" '[.blocks[] | select(.[3] == $i or (.[3] | startswith($i + "[")))] | length'; }
wall_stone() { wall_count minecraft:stone; }
plane_stairs() { ctl blocks -3 100 1 3 102 1 | jq '[.blocks[] | select(.[3] | startswith("minecraft:stone_brick_stairs"))] | length'; }
# Dropped stone items near the player (the replacement action drops the old block):
# sum the stack counts, because adjacent drops merge into one entity.
stone_items() { ctl entities 16 item | jq '[.entities // [] | .[] | select(.kind == "item" and .item.item == "minecraft:stone") | .item.count] | add // 0'; }
block_state() { ctl block "$1" "$2" "$3" | jq -r '.state // "unknown"'; }
block_id() { ctl block "$1" "$2" "$3" | jq -r '.block // "unknown"'; }
# Non-air blocks in a box (`ctl blocks` lists only non-air blocks).
box_blocks() { ctl blocks "$1" "$2" "$3" "$4" "$5" "$6" | jq '(.blocks // []) | length'; }
# How many times the client played sound $1: `ctl status` lists every played
# sound id with its count in `heard` (the brief names `ctl state`, the reply is
# `status`).
heard() { ctl status | jq -r --arg s "$1" '.heard[$s] // 0'; }
PLACE_SOUND=minecraft:block.stone.place

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" || true
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

# The player must be where the assertions think it is: `ctl tp` sets the client
# position and the server corrects it ("moved wrongly"), so the server-side
# teleport is used and its result checked.
place_player() {
    ctl command "tp @s 0 100 2" >/dev/null
    ctl wait 2
    local pos
    pos=$(ctl state | jq -r '.player.position | @csv')
    echo "player: $pos"
    case "$pos" in
        0.5,100*,2.5* | 0,100*,2*) ;;
        *) fail "the player is at $pos, not at the wall" ;;
    esac
}
# Stand on the platform and aim up-diagonally into open air. The tp fixes the
# position; look-at sets the rotation and reports it (the state reply carries no
# yaw/pitch after a teleport: measured, run 49984797709). The aim point is
# eye + (10, 10, 10), so the look is (1,1,1)/sqrt(3): the ray leaves the world
# upward (always an air click), and the computed cell keeps a wide margin from
# every rounding boundary.
place_player_air() {
    ctl command "tp @s 0 100 3 0 0" >/dev/null
    ctl wait 3
    local pos aim reply
    pos=$(ctl state | jq -r '.player.position | join(",")')
    case "$pos" in
        0.5,100*,3.5* | 0,100*,3*) ;;
        *) fail "the player is at $pos, not at the air spot" ;;
    esac
    aim=$(python3 -c 'import sys
x, y, z = map(float, sys.argv[1].split(","))
print(x + 10, y + 1.62 + 10, z + 10)' "$pos")
    reply=$(ctl look-at $aim)
    echo "player (air): $pos; aim $aim -> $reply"
    echo "$reply" | jq -e '.ok == true and .yaw != null and .pitch != null' >/dev/null \
        || fail "look-at did not report a rotation: $reply"
    [ "$(ctl state | jq -r '.player.on_ground')" = true ] \
        || fail "the player is not on the ground, so the angel's fall guard would refuse the air use"
}
# The cell the angel's air path computes: round(centre + look*2) with
# centre = feet + half the 1.8 body height (upstream `StickUtil.entityPositionVec`
# + `posFromVec`) and look = (1,1,1)/sqrt(3) (the aim above). Read from the
# actual position, so a teleport that centres the player is accounted for.
air_cell() {
    local pos
    pos=$(ctl state | jq -r '.player.position | join(",")')
    python3 -c 'import sys, math
x, y, z = map(float, sys.argv[1].split(","))
k = 2.0 / math.sqrt(3.0)
print(math.floor(x + k + 0.5), math.floor(y + 0.9 + k + 0.5), math.floor(z + k + 0.5))' "$pos"
}
# The cell the angel's air path computes for a look: round(centre + look*2) with
# centre = feet + half the 1.8 body height (upstream `StickUtil.entityPositionVec`
# + `posFromVec`); <yaw> <pitch> are the degrees `look-at` reported.
air_cell_look() {
    local pos
    pos=$(ctl state | jq -r '.player.position | join(",")')
    python3 -c 'import sys, math
x, y, z = map(float, sys.argv[1].split(","))
yaw, pitch = math.radians(float(sys.argv[2])), math.radians(float(sys.argv[3]))
lx = -math.sin(yaw) * math.cos(pitch)
ly = -math.sin(pitch)
lz = math.cos(yaw) * math.cos(pitch)
print(math.floor(x + lx * 2 + 0.5), math.floor(y + 0.9 + ly * 2 + 0.5), math.floor(z + lz * 2 + 0.5))' "$pos" "$1" "$2"
}
# One angel air click with a horizontal look: assert the placed stair's facing,
# the one-item payment and the /constructionstick last readout (the placement
# state the air hit's getStateForPlacement gave, not the source's default).
air_state_click() { # air_state_click <name> <yaw degrees> <expected facing>
    local name=$1 yaw=$2 expected=$3 pos aim reply ryaw rpitch cell cx cy cz placed
    local readout off_before off_after
    pos=$(ctl state | jq -r '.player.position | join(",")')
    aim=$(python3 -c 'import sys, math
x, y, z = map(float, sys.argv[1].split(","))
yaw = math.radians(float(sys.argv[2]))
print(x - math.sin(yaw) * 10, y + 1.62, z + math.cos(yaw) * 10)' "$pos" "$yaw")
    reply=$(ctl look-at $aim)
    echo "  look $name: $reply"
    ryaw=$(printf '%s' "$reply" | jq -r '.yaw // empty')
    rpitch=$(printf '%s' "$reply" | jq -r '.pitch // empty')
    [ -n "$ryaw" ] && [ -n "$rpitch" ] || fail "look-at did not report a rotation: $reply"
    cell=$(air_cell_look "$ryaw" "$rpitch")
    read -r cx cy cz <<<"$cell"
    [ "$(block_id "$cx" "$cy" "$cz")" = "minecraft:air" ] \
        || fail "the $name air cell ($cell) is not air before the click"
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    ctl use-item
    ctl wait 10
    placed=$(block_state "$cx" "$cy" "$cz")
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    echo "  angel stick into $name air: cell $cell -> $placed; off hand stairs $off_before -> $off_after"
    case "$placed" in
        *"facing=$expected"*) ;;
        *) fail "the angel air stick placed '$placed' at $cell looking $name, expected facing=$expected (the air hit's getStateForPlacement, not the source state)" ;;
    esac
    [ $((off_before - off_after)) -eq 1 ] \
        || fail "the $name air click paid $((off_before - off_after)) off-hand stairs, expected 1"
    readout=$(last_lines | head -1)
    echo "  last readout: $readout"
    printf '%s\n' "$readout" | grep -q "placement=minecraft:oak_stairs\[facing=$expected" \
        || fail "the $name readout does not report the placement state facing=$expected: $readout"
}
# Clear the plane, rebuild the wall of $1 at z=0, and stock the player's supply.
rebuild_wall() {
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill -6 100 -6 6 104 6 minecraft:air >/dev/null
    ctl fill -2 100 0 2 102 0 "$1" >/dev/null
    ctl command "clear @s" >/dev/null
    # The stick pays with the clicked block's own item.
    ctl give "$1" 64 >/dev/null || fail "cannot give $1"
    ctl wait 2
}
# A stair wall at z=0 whose columns carry different facings: the clicked centre
# support faces north, the x=+1 one east and the x=-1 one west. The direction
# option's proof needs supports that differ from the clicked state (a uniform
# wall cannot tell the copy from the clicked-state fallback).
rebuild_stair_wall() {
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill -6 100 -6 6 104 6 minecraft:air >/dev/null
    ctl fill -2 100 0 2 102 0 minecraft:oak_stairs >/dev/null
    ctl setblock 0 101 0 "minecraft:oak_stairs[facing=north]" >/dev/null
    ctl setblock 1 101 0 "minecraft:oak_stairs[facing=east]" >/dev/null
    ctl setblock -1 101 0 "minecraft:oak_stairs[facing=west]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl wait 2
}
# Rebuild the wall and arm the player with the tool.
rebuild() {
    rebuild_wall "$1"
    ctl give "$TOOL" 1 >/dev/null || fail "the content mod did not provide $TOOL"
    ctl wait 2
    ctl select "$TOOL" >/dev/null || fail "cannot select $TOOL"
    ctl wait 2
    local held
    held=$(ctl inventory | jq -r '.held.item // "none"')
    echo "held: $held"
    [ "$held" = "$TOOL" ] || fail "the held item is $held, expected $TOOL"
}
# Write the port's config file (the game's config folder) and let the game's
# reload poll notice it; the stick reads the file on every use, so the next
# click sees it.
write_config() { # write_config <text>
    mkdir -p "$SCRATCH/game/config"
    printf '%s\n' "$1" > "$SCRATCH/game/config/constructionstick-common.toml"
    echo "  config: $(tr '\n' ' ' < "$SCRATCH/game/config/constructionstick-common.toml")"
    ctl wait 3
}
# Arm the player with a stick carrying option components (the item-syntax
# component patch) and prove the stack shows the component: it parses only
# because the package registered the component type in component_types.
option_stick() { # option_stick <component key> <SNBT value> [stick id]
    local stick=${3:-constructionstick:wooden_stick}
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with $stick[$1=$2]" >/dev/null
    ctl wait 2
    ctl select "$stick" >/dev/null || fail "cannot select the option stick ($1=$2)"
    ctl wait 2
    local held shown
    held=$(ctl inventory | jq -r '.held.item // "none"')
    [ "$held" = "$stick" ] || fail "the option stick ($1=$2) is not held ($held)"
    shown=$(held_stack)
    echo "  held stack: $shown"
    case "$shown" in
        *"$1"*) ;;
        *) fail "the held stack does not carry $1: $shown" ;;
    esac
}
# The held stack's SNBT through `/data get entity @s SelectedItem`: the reply is
# the item's own tag, components included (a selector over dropped items would
# also catch the arena's ambient items).
held_stack() {
    ctl command "data get entity @s SelectedItem" >/dev/null
    ctl wait 4
    ctl messages 8 | jq -r '.chat[]' | grep -m1 'has the following entity data' || true
}
# The port's last-use readout: `/constructionstick last` answers one line per
# attempted cell with the placement state, the final state and survival.
last_lines() {
    ctl chat "/constructionstick last" >/dev/null
    ctl wait 4 >/dev/null
    # The newest readout's lines: chat lists newest first and the window still
    # holds older replies; one wooden-stick use records three attempted cells.
    ctl messages 12 | jq -r '.chat[]' | grep -E '^last' | head -n 3 || true
}
# The damage component the held stack carries; blank when it carries none.
held_damage() {
    held_stack | sed -n 's/.*minecraft:damage[^0-9]*\([0-9][0-9]*\).*/\1/p'
}
# The battery energy the held stack carries; blank when it carries none. The
# quoted key with its colon is the component, not the `constructionstick:battery`
# string inside the upgrades list.
held_battery() {
    held_stack | sed -n 's/.*"constructionstick:battery": \([0-9][0-9]*\).*/\1/p'
}
# The direction option the held stack carries; blank when it carries none.
held_direction() {
    held_stack | sed -n 's/.*"constructionstick:direction": "\([a-z]*\)".*/\1/p'
}
# The lock option the held stack carries; blank when it carries none.
held_lock() {
    held_stack | sed -n 's/.*"constructionstick:lock": "\([a-z]*\)".*/\1/p'
}
# The match option the held stack carries; blank when it carries none.
held_match() {
    held_stack | sed -n 's/.*"constructionstick:match": "\([a-z]*\)".*/\1/p'
}
# The upgrades list the held stack carries, as comma-separated ids in order
# (the first entry is the active upgrade); blank when it carries none.
held_upgrades() {
    held_stack | sed -n 's/.*constructionstick:upgrades["]*: *\[\([^]]*\)\].*/\1/p' | tr -d '" '
}
# The boolean component <id> the held stack carries as 1/0; blank when it
# carries none. A component byte renders as SNBT `1b`/`0b` (or `true`/`false`),
# so both spellings are read.
held_flag() { # held_flag <component id>
    local value
    value=$(held_stack | sed -n "s/.*\"$1\": \([a-zA-Z0-9][a-zA-Z0-9]*\).*/\1/p")
    case "$value" in
        1b | 1 | true) echo 1 ;;
        0b | 0 | false) echo 0 ;;
        *) echo "" ;;
    esac
}
# Arm the player with a battery stick holding <energy> energy and a stone supply.
battery_stick() { # battery_stick <energy>
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with constructionstick:wooden_stick[constructionstick:upgrades=[\"constructionstick:battery\"],constructionstick:battery=$1]" >/dev/null
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    ctl select constructionstick:wooden_stick >/dev/null || fail "cannot select the battery stick"
    ctl wait 2
    local held
    held=$(ctl inventory | jq -r '.held.item // "none"')
    [ "$held" = "constructionstick:wooden_stick" ] || fail "the battery stick is not held ($held)"
    echo "  held stack: $(held_stack)"
}
# Arm the player with an unbreakable stick (optionally carrying damage) and a
# stone supply.
unbreakable_stick() { # unbreakable_stick [damage]
    ctl command "clear @s" >/dev/null
    if [ -n "${1:-}" ]; then
        ctl command "item replace entity @s hotbar.0 with constructionstick:wooden_stick[constructionstick:upgrades=[\"constructionstick:unbreakable\"],minecraft:damage=$1]" >/dev/null
    else
        ctl command "item replace entity @s hotbar.0 with constructionstick:wooden_stick[constructionstick:upgrades=[\"constructionstick:unbreakable\"]]" >/dev/null
    fi
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    ctl select constructionstick:wooden_stick >/dev/null || fail "cannot select the unbreakable stick"
    ctl wait 2
    local held
    held=$(ctl inventory | jq -r '.held.item // "none"')
    [ "$held" = "constructionstick:wooden_stick" ] || fail "the unbreakable stick is not held ($held)"
    echo "  held stack: $(held_stack)"
}
# Aim at the wall's south face and right-click it.
click_wall() {
    click_at 0
}
# Aim at the wall's south face at column X and right-click it.
click_at() {
    ctl look-at-block "$1" 101 0 south || fail "cannot aim at the wall's south face at x=$1"
    ctl wait 2
    ctl use-item
    ctl wait 10
}

# Open the block workstation at X Y Z (a smithing table), retrying the click.
# A station screen is labelled `station` (`ctl state .screen`), not `container`.
open_smithing() { # x y z
    local attempt=1
    while [ "$attempt" -le 3 ]; do
        ctl look-at "$1.5" "$2.5" "$3.5" >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        if ctl wait-for screen station --timeout 8 >/dev/null 2>&1; then
            return 0
        fi
        echo "  attempt $attempt: the smithing table did not open a menu (screen=$(ctl state | jq -r '.screen // ""'))" >&2
        ctl close >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        attempt=$((attempt + 1))
    done
    fail "the smithing table did not open a menu (screen=$(ctl state | jq -r '.screen // ""'))"
}

# Move one item from the inventory into an open station slot through real clicks.
# Station slots are 600+ (600 template, 601 base, 602 addition, 650 result).
smith_put() { # item target-slot
    local src after
    src=$(ctl screen | jq -r --arg i "$1" \
        '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""' 2>/dev/null || true)
    [ -n "$src" ] || { ctl screen >&2; fail "$1 is not in the inventory"; }
    ctl click-slot "$src" >/dev/null || fail "cannot pick up $1 from slot $src"
    ctl wait 6
    ctl click-slot "$2" >/dev/null || fail "cannot place $1 into smithing slot $2"
    ctl wait 6
    after=$(ctl menu | jq -r --argjson s "$2" '.slots[] | select(.slot == $s) | .stack.item // ""')
    [ "$after" = "$1" ] || {
        ctl menu >&2 || true
        ctl screen >&2 || true
        fail "$1 did not land in smithing slot $2 (it holds '${after:-empty}')"
    }
}

# The station result slot's stack (650), by item id; empty when it holds none.
smith_result() {
    ctl menu | jq -r '.slots[] | select(.slot == 650) | .stack.item // ""'
}

# The held stack's upgrades list through `/data get entity @s SelectedItem`
# (the menu reply carries no components), e.g. ["constructionstick:angel"];
# blank when it carries none.
selected_upgrades() {
    local reply shown
    reply=$(ctl command "data get entity @s SelectedItem" 2>&1)
    shown=$(printf '%s' "$reply" | jq -r '.chat[]?' 2>/dev/null | tail -1 | tr -d ' ')
    printf '%s' "$shown" | sed -n 's/.*constructionstick:upgrades["]*:\(\[[^]]*\]\).*/\1/p'
}

# Smith one carried upgrade recipe and take the result into hotbar 1, selected.
# <template> <base item id> <addition item> [component patch for the base]
# The patch is how a base carries what its action needs (energy, damage): the
# pin's smithing transform inherits the base's components and patches the
# result template over them (RecipeRule::SmithingTransform).
smith_action_prepare() {
    local template=$1 base=$2 addition=$3 patch=${4:-} result
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill 2 100 2 4 102 4 minecraft:air >/dev/null
    ctl setblock 3 100 3 minecraft:smithing_table >/dev/null
    ctl command "tp @s 3 100 5 0 20" >/dev/null
    ctl wait 3
    ctl command "clear @s" >/dev/null
    ctl give "$template" 1 >/dev/null || fail "cannot give $template"
    ctl give "$addition" 1 >/dev/null || fail "cannot give $addition"
    if [ -n "$patch" ]; then
        ctl command "item replace entity @s hotbar.8 with $base[$patch]" >/dev/null
    else
        ctl give "$base" 1 >/dev/null || fail "cannot give $base"
    fi
    ctl wait 3
    open_smithing 3 100 3
    ctl wait 10
    smith_put "$template" 600
    smith_put "$base" 601
    smith_put "$addition" 602
    result=$(smith_result)
    [ "$result" = "$base" ] || fail "the $template result slot holds '$result', expected $base"
    ctl click-slot 650 >/dev/null || fail "cannot take the $template result"
    ctl wait 6
    ctl click-slot 0 >/dev/null || fail "cannot put the $template result into the hotbar"
    ctl wait 6
    ctl close >/dev/null 2>&1 || true
    ctl wait 4
    ctl select 1 >/dev/null || fail "cannot select the $template result"
    ctl wait 2
}

# The wall arena an action runs against: 5x3 stone at z=0, player at 0 100 2,
# empty off hand (so an action cannot borrow the previous one's supply).
action_wall() {
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill -6 100 -6 6 104 6 minecraft:air >/dev/null
    ctl fill -2 100 0 2 102 0 minecraft:stone >/dev/null
    ctl command "clear @s minecraft:dirt" >/dev/null
    ctl command "tp @s 0 100 2 0 0" >/dev/null
    ctl wait 3
}

launch() { # launch <game binary> <world>
    # The game's log sits beside the socket, its .sock extension replaced by .log.
    local game_log="${SOCK%.sock}.log"
    rm -f "$SOCK" "$game_log"
    sleep 1
    # `--offscreen`, not `--headless`: phase 5 opens a crafting-table menu and
    # clicks its slots, and a headless client never opens a screen.
    # The launch output and the game log beside the socket are kept on failure:
    # an unreachable control socket is otherwise silent (the game may have
    # exited before it opened).
    local out
    if ! out=$("$CTL" --socket "$SOCK" launch \
        --game "$1" --world "$2" --seed 20261102 --offscreen --wait \
        --game-dir "$SCRATCH/game" --resources "$RES" 2>&1); then
        echo "launch failed: $out"
        if [ -f "$game_log" ]; then
            echo "== game log ($game_log), tail"
            tail -200 "$game_log"
        fi
        # Keep the game log and crash report with the uploaded text evidence:
        # the runner's scratch world is deleted when this script exits.
        if [ -n "${RUNNER_TEMP:-}" ]; then
            [ -f "$game_log" ] && cp "$game_log" "$RUNNER_TEMP/e2e-game.log" 2>/dev/null
        fi
        # The crash report carries the panic itself; print it into the uploaded
        # transcript (the game log may hold only stdout).
        for crash in "$SCRATCH"/game/crash-reports/*.txt; do
            if [ -f "$crash" ]; then
                echo "== crash report ($crash), head"
                head -100 "$crash"
                break
            fi
        done
        return 1
    fi
    ctl wait-ready 120
}

# CONTROL_GAME: a build without this package. The stick ids must be unknown there,
# so the phases above cannot pass on a game that lacks the mod.
control_leg() {
    echo "== control: a game built without this package =="
    launch "$CONTROL_GAME" ConstructionStickControl
    ctl command "clear @s" >/dev/null
    ctl give constructionstick:wooden_stick 1 >/dev/null 2>&1 || true
    ctl wait 3
    ctl inventory | jq -e '[.hotbar[], .main[] | select(.item == "constructionstick:wooden_stick")] | length == 0' >/dev/null \
        || fail "the control game has the construction stick, so it is not a build without this package"
    echo "  without the package: no construction stick could be given"
    ctl quit >/dev/null 2>&1 || true
    # Let the control game leave the socket before the modded leg launches.
    sleep 4
}

# The control is opt-in (CONTROL=1, with CONTROL_GAME): the launcher's own control run is the
# `GAME=$CONTROL_GAME` leg the campaign requires, and starting both here left the first game's
# socket to the second launch.
if [ "${CONTROL:-0}" = 1 ]; then
    [ -n "${CONTROL_GAME:-}" ] || { echo "CONTROL=1 needs CONTROL_GAME (hosted workflow env (gh-slice.sh) <mod>)" >&2; exit 1; }
    [ -x "$CONTROL_GAME" ] || { echo "missing CONTROL_GAME: $CONTROL_GAME" >&2; exit 1; }
    control_leg
fi

echo "== launch (survival world $WORLD, one .hmod carrying content and code) =="
launch "$GAME" "$WORLD"

echo "== a stone platform in open air (y=99), wall 5x3 at z=0 and y=100..102 =="
ctl command "time set noon"
ctl command "difficulty peaceful"
ctl fill -6 99 -6 6 99 6 minecraft:stone
ctl wait 2
place_player

echo "== phase 1: stone wall, wooden stick (limit 3) =="
rebuild minecraft:stone
before=$(count_item minecraft:stone)
plane_before=$(plane_stone)
echo "stone before: $before"
echo "plane stone before: $plane_before"
click_wall
after=$(count_item minecraft:stone)
plane_after=$(plane_stone)
echo "stone after: $after"
echo "plane stone after: $plane_after"
ctl blocks -3 100 1 3 102 1 | jq -c '{counts, blocks}'

[ "$before" -ge "$EXPECT_CONSUMED" ] || fail "not enough stone to consume"
[ $((plane_after - plane_before)) -eq "$EXPECT_PLACED" ] \
    || fail "the click placed $((plane_after - plane_before)) blocks, expected $EXPECT_PLACED"
[ $((before - after)) -eq "$EXPECT_CONSUMED" ] \
    || fail "the click consumed $((before - after)) stone, expected $EXPECT_CONSUMED"

if [ "$COUNTERFACTUAL" = 0 ]; then
    echo "== phase 2: the placed stairs carry the clicked facing (default is facing=east) =="
    rebuild minecraft:stone_brick_stairs
    click_wall
    stairs=$(plane_stairs)
    echo "plane stairs after: $stairs"
    [ "$stairs" -eq 3 ] || fail "the click placed $stairs stairs, expected 3"
    for cell in "0 101 1" "1 101 1" "-1 101 1"; do
        # shellcheck disable=SC2086
        state=$(block_state $cell)
        echo "stairs at $cell: $state"
        case "$state" in
            *"facing=north"*) ;;
            *) fail "the stair at $cell is $state, not facing=north (a default-state write leaves facing=east)" ;;
        esac
    done

    echo "== phase 3: a replaceable cell (snow layer) is filled instead of skipped =="
    rebuild minecraft:stone
    ctl setblock 0 101 1 minecraft:snow >/dev/null
    ctl wait 2
    [ "$(block_id 0 101 1)" = "minecraft:snow" ] || fail "the replaceable cell is not snow before the click"
    before=$(count_item minecraft:stone)
    click_wall
    after=$(count_item minecraft:stone)
    replaced=$(block_id 0 101 1)
    placed=$(plane_stone)
    echo "replaceable cell after: $replaced"
    echo "plane stone after: $placed"
    echo "stone after: $after"
    [ "$replaced" = "minecraft:stone" ] \
        || fail "the click left $replaced in the replaceable cell: replaceable cells were skipped"
    [ "$placed" -eq 3 ] || fail "the click placed $placed blocks, expected 3"
    [ $((before - after)) -eq "$placed" ] \
        || fail "the click consumed $((before - after)) stone for $placed placed blocks"
fi

echo "== phase 4: a fill stops at the world border =="
# The reviewer's finding: a plane fill begun on an allowed block could write across
# a protected boundary. A border of size 4 is [-2, 2] on x, so the wall's east
# column (centre 2.5) is outside; clicking that column must skip it and fill only
# cells inside the border.
ctl command "worldborder center 0 0" >/dev/null
ctl command "worldborder set 4" >/dev/null
ctl wait 4
rebuild minecraft:stone
plane_before=$(plane_stone)
click_at 2
plane_after=$(plane_stone)
placed=$((plane_after - plane_before))
outside=$(ctl blocks -3 100 1 3 102 1 \
    | jq '[.blocks[] | select(.[3] == "minecraft:stone") | select((.[0] < -2) or (.[0] > 2))] | length')
echo "  border size 4: placed $placed, outside the border: $outside"
[ "$outside" -eq 0 ] || fail "$outside block(s) were placed outside the world border"
[ "$placed" -eq "$EXPECT_PLACED" ] \
    || fail "the fill placed $placed cells inside the border, expected $EXPECT_PLACED"
# Vanilla caps the border at 59,999,968; `set 60000000` is refused and silently
# leaves the 4-wide border in place, which then refuses phase 5's interaction
# with the table at x=2.5. Assert the restore so the leg cannot run half-set.
ctl command "worldborder set 59999968" >/dev/null
ctl wait 4
border=$(ctl command "worldborder get" | jq -r '.chat[0] // ""')
echo "  border restored: $border"
case "$border" in
    *59999968*) ;;
    *) fail "the world border was not restored: $border" ;;
esac

if [ "$COUNTERFACTUAL" = 0 ]; then
    echo "== phase 5: the ten carried recipes craft in a real crafting table =="
    # The stick recipes are "  X" / " # " / "#  " with `#` and `X` both
    # `#c:rods/wooden`; the five template recipes are " #X" / "#O#" / "X# ".
    # `tools/craft_recipes.py` lays each pattern out slot by slot and asserts the
    # result id and count, that every ingredient is consumed and the grid is
    # empty; `SELFTEST=recipe` flips the first expectation.
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl setblock 2 100 3 minecraft:crafting_table >/dev/null
    ctl wait 2
    [ "$(block_id 2 100 3)" = "minecraft:crafting_table" ] || fail "the crafting table did not appear"
    python3 "$PORT/tools/craft_recipes.py" "$SOCK" "$CTL" 2 100 3 || fail "the recipe check failed"
    echo "  all ten carried recipes crafted, each with its ingredients consumed"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3

    echo "== phase 6: durable sticks: one per stack, one damage per block, breaks at 59 =="
    echo "== phase 6a: two given sticks are two stacks of one =="
    ctl command "clear @s" >/dev/null
    ctl give constructionstick:wooden_stick 2 >/dev/null
    ctl wait 3
    stacks=$(ctl inventory | jq '[.hotbar[], .main[] | select(.item == "constructionstick:wooden_stick")]')
    echo "  two given sticks: $(echo "$stacks" | jq -c .)"
    echo "$stacks" | jq -e 'length == 2 and all(.count == 1)' >/dev/null \
        || fail "two sticks were not two single stacks: $(echo "$stacks" | jq -c .)"
    ctl command "clear @s" >/dev/null

    echo "== phase 6b: three placed blocks cost three durability =="
    rebuild minecraft:stone
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    damage=$(held_damage)
    echo "  held stack after three blocks: $(held_stack)"
    echo "  damage after three blocks: ${damage:-none}"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the click placed $((plane_after - plane_before)) blocks with a nearly full stick, expected 3"
    [ "${damage:-}" = "$EXPECT_DAMAGE" ] \
        || fail "the stick carries damage ${damage:-none} after three placed blocks, expected $EXPECT_DAMAGE"

    echo "== phase 6c: a stick at damage 58 places one block and breaks =="
    # The tier's durability is 59, so one use is left: the block is placed, the
    # stick is spent, and nothing more of the plane is filled.
    rebuild_wall minecraft:stone
    # The stick goes into hotbar slot 1 *before* the supply: `item replace` would
    # overwrite the stone stack `rebuild_wall` gives if it came after (and then the
    # fill would refuse for want of supply, not durability).
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with constructionstick:wooden_stick[minecraft:damage=58]" >/dev/null
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    ctl select 1 >/dev/null
    ctl wait 2
    held=$(ctl inventory | jq -r '.held.item // "none"')
    [ "$held" = "constructionstick:wooden_stick" ] || fail "the nearly spent stick is not held ($held)"
    damage=$(held_damage)
    echo "  held stack: $(held_stack)"
    [ "$damage" = 58 ] || fail "the nearly spent stick carries damage ${damage:-none}, expected 58"
    supply=$(ctl inventory | jq -r '.counts["minecraft:stone"] // 0')
    [ "$supply" -eq 64 ] || fail "the supply is $supply stone, expected 64"
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    sticks_left=$(ctl inventory \
        | jq '[.hotbar[], .main[] | select(.item == "constructionstick:wooden_stick")] | length')
    echo "  nearly spent stick: placed $((plane_after - plane_before)), sticks left $sticks_left"
    [ $((plane_after - plane_before)) -eq 1 ] \
        || fail "a stick with one use left placed $((plane_after - plane_before)) blocks, expected 1"
    [ "$sticks_left" -eq 0 ] || fail "the spent stick is still in the inventory ($sticks_left)"

    echo "== phase 7: a living entity in a plane cell blocks only that cell =="
    # A NoAI cow is frozen in place at this pin (no gravity), so it stands in
    # cell (1,101,1) for the whole click. The BFS reaches it first from the
    # clicked cell and must skip it, filling around it instead.
    rebuild minecraft:stone
    ctl command "summon minecraft:cow 1.5 101 1.5 {NoAI:1b}" >/dev/null
    ctl wait 4
    cows=$(ctl entities 12 cow | jq '[.entities[]? | select(.type == "minecraft:cow")] | length')
    echo "  cows before the click: $cows"
    [ "$cows" -ge 1 ] || fail "the obstructing cow is not there ($cows cows)"
    [ "$(block_id 1 101 1)" = "minecraft:air" ] || fail "the cow's cell is not air before the click"
    before=$(count_item minecraft:stone)
    plane_before=$(plane_stone)
    click_wall
    after=$(count_item minecraft:stone)
    plane_after=$(plane_stone)
    cowcell=$(block_id 1 101 1)
    cows=$(ctl entities 12 cow | jq '[.entities[]? | select(.type == "minecraft:cow")] | length')
    echo "  cow cell after: $cowcell; plane stone after: $plane_after; cows after: $cows"
    echo "  stone after: $after"
    [ "$cowcell" = "$EXPECT_COWCELL" ] \
        || fail "the cell occupied by the cow is $cowcell, expected $EXPECT_COWCELL (the obstruction check)"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the click placed $((plane_after - plane_before)) blocks around the cow, expected 3"
    [ $((before - after)) -eq 3 ] \
        || fail "the click consumed $((before - after)) stone for 3 blocks placed around the cow"
    [ "$cows" -ge 1 ] || fail "the cow vanished during the fill ($cows cows)"

    echo "== phase 8: with no stone in the main inventory, the off hand pays =="
    # Upstream's loose pools pay main inventory first and hotbar+offhand loose
    # last (`SupplierInventory.takeItemStack`). The stick is in the main hand;
    # the only stone is 3 in the off hand, so the fill places only if the off
    # hand counts (and pays) as supply.
    rebuild minecraft:stone
    ctl command "clear @s minecraft:stone" >/dev/null
    ctl command "item replace entity @s weapon.offhand with minecraft:stone 3" >/dev/null
    ctl wait 3
    main_stone=$(ctl inventory | jq '[.hotbar[], .main[] | select(.item == "minecraft:stone")] | map(.count) | add // 0')
    offhand_before=$(ctl inventory | jq -r '.offhand.count // 0')
    echo "  stone in main inventory: $main_stone; stone in off hand: $offhand_before"
    [ "$main_stone" -eq 0 ] || fail "the main inventory still holds $main_stone stone before the click"
    [ "$offhand_before" -eq 3 ] || fail "the off hand holds $offhand_before stone before the click, expected 3"
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    offhand_after=$(ctl inventory | jq -r '.offhand.count // 0')
    echo "  plane stone after: $plane_after; off hand stone after: $offhand_after"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the click placed $((plane_after - plane_before)) blocks paid from the off hand, expected 3"
    [ "$offhand_after" -eq "$EXPECT_OFFHAND_LEFT" ] \
        || fail "the off hand holds $offhand_after stone after the click, expected $EXPECT_OFFHAND_LEFT"

    echo "== phase 9: an off-hand block item overrides the clicked block as the source =="
    # Upstream `getSupply`: an off-hand BlockItem is the ONLY source. 9a: main
    # inventory empty, off hand holds 3 dirt, wall is stone -> 3 dirt placed.
    # 9b: main inventory stocked with 64 stone -> still dirt placed and paid,
    # stone untouched (the override wins over the main inventory).
    # 9c: no source anywhere -> nothing placed.
    rebuild minecraft:stone
    ctl command "clear @s minecraft:stone" >/dev/null
    ctl command "item replace entity @s weapon.offhand with minecraft:dirt 3" >/dev/null
    ctl wait 3
    dirt_before=$(ctl inventory | jq -r '.offhand.count // 0')
    [ "$dirt_before" -eq 3 ] || fail "the off hand holds $dirt_before dirt before the click, expected 3"
    click_wall
    placed_id=$(block_id 0 101 1)
    dirt_count=$(plane_count minecraft:dirt)
    stone_count=$(plane_stone)
    dirt_after=$(ctl inventory | jq -r '.offhand.count // 0')
    echo "  placed block at (0,101,1): $placed_id; plane dirt: $dirt_count; plane stone: $stone_count; off hand dirt after: $dirt_after"
    [ "$placed_id" = "$EXPECT_PLACED_ID" ] \
        || fail "the click placed $placed_id at (0,101,1), expected $EXPECT_PLACED_ID (the off-hand source override)"
    [ "$dirt_count" -eq 3 ] || fail "the click placed $dirt_count dirt blocks, expected 3"
    [ "$stone_count" -eq 0 ] || fail "the click placed $stone_count stone blocks from an empty main inventory"
    [ "$dirt_after" -eq 0 ] || fail "the off hand holds $dirt_after dirt after the click, expected 0"

    echo "== phase 9b: the override wins over a stocked main inventory =="
    rebuild minecraft:stone
    ctl command "item replace entity @s weapon.offhand with minecraft:dirt 3" >/dev/null
    ctl wait 3
    main_before=$(count_item minecraft:stone)
    [ "$main_before" -ge 64 ] || fail "the main inventory holds $main_before stone before the click, expected 64"
    click_wall
    dirt_count=$(plane_count minecraft:dirt)
    main_after=$(count_item minecraft:stone)
    dirt_after=$(ctl inventory | jq -r '.offhand.count // 0')
    echo "  plane dirt: $dirt_count; main stone after: $main_after; off hand dirt after: $dirt_after"
    [ "$dirt_count" -eq 3 ] || fail "the click placed $dirt_count dirt blocks over a stocked main inventory, expected 3"
    [ "$main_after" -eq "$main_before" ] \
        || fail "main stone went $main_before -> $main_after: the main inventory paid despite the off-hand override"
    [ "$dirt_after" -eq 0 ] || fail "the off hand holds $dirt_after dirt after the click, expected 0"

    echo "== phase 9c: no source anywhere places nothing =="
    rebuild minecraft:stone
    ctl command "clear @s" >/dev/null
    ctl give constructionstick:wooden_stick 1 >/dev/null || fail "cannot re-give the stick for phase 9c"
    ctl wait 2
    ctl select constructionstick:wooden_stick >/dev/null || fail "cannot select the stick for phase 9c"
    ctl wait 2
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    echo "  plane stone before: $plane_before; after: $plane_after"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "the click placed $((plane_after - plane_before)) blocks with no supply anywhere, expected 0"

    echo "== phase 10a: a similar item pays for a dirt wall (grass_block for dirt) =="
    # Upstream default `match = similar`: the supply pool extends the clicked
    # item by its similar group (the dirt family by default). No dirt in the
    # inventory at all — only 3 grass_block — so the job places grass_block.
    rebuild minecraft:dirt
    ctl command "clear @s minecraft:dirt" >/dev/null
    ctl give minecraft:grass_block 3 >/dev/null || fail "cannot give grass_block for phase 10a"
    ctl wait 3
    main_before=$(count_item minecraft:grass_block)
    [ "$main_before" -eq 3 ] || fail "the main inventory holds $main_before grass_block before the click, expected 3"
    click_wall
    placed_id=$(block_id 0 101 1)
    grass_count=$(plane_count minecraft:grass_block)
    dirt_plane=$(plane_count minecraft:dirt)
    main_after=$(count_item minecraft:grass_block)
    echo "  placed block at (0,101,1): $placed_id; plane grass_block: $grass_count; plane dirt: $dirt_plane; grass_block after: $main_after"
    [ "$placed_id" = "$EXPECT_SIMILAR_ID" ] \
        || fail "the click placed $placed_id at (0,101,1), expected $EXPECT_SIMILAR_ID (the similar supply pool)"
    [ "$grass_count" -eq 3 ] || fail "the click placed $grass_count grass_block blocks, expected 3"
    [ "$dirt_plane" -eq 0 ] || fail "the click placed $dirt_plane dirt blocks with no dirt in the inventory"
    [ "$main_after" -eq 0 ] || fail "grass_block left: $main_after, expected 0 (3 placed, 3 paid)"

    echo "== phase 10b: the plane grows over similar supports =="
    # Wall row at y=101 is dirt, grass_block, podzol…; clicking the dirt cell
    # must accept the cell behind grass_block (similar), where exact matching
    # would skip it.
    rebuild minecraft:dirt
    ctl setblock 1 101 0 minecraft:grass_block >/dev/null
    ctl setblock 2 101 0 minecraft:podzol >/dev/null
    ctl wait 2
    click_wall
    behind_grass=$(block_id 1 101 1)
    dirt_count=$(plane_count minecraft:dirt)
    echo "  cell behind grass_block support: $behind_grass; plane dirt: $dirt_count"
    [ "$behind_grass" = "minecraft:dirt" ] \
        || fail "the cell behind the grass_block support is $behind_grass, expected minecraft:dirt (similar support matching)"
    [ "$dirt_count" -eq 3 ] || fail "the click placed $dirt_count dirt blocks, expected 3"

    echo "== phase 10c: a dissimilar item pays nothing (cobblestone for stone) =="
    rebuild minecraft:stone
    ctl command "clear @s minecraft:stone" >/dev/null
    ctl give minecraft:cobblestone 64 >/dev/null || fail "cannot give cobblestone for phase 10c"
    ctl wait 3
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    cobble_after=$(count_item minecraft:cobblestone)
    echo "  plane stone before: $plane_before; after: $plane_after; cobblestone after: $cobble_after"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "the click placed $((plane_after - plane_before)) stone blocks paid from cobblestone (no such similar group upstream)"
    [ "$cobble_after" -eq 64 ] \
        || fail "cobblestone went to $cobble_after, expected 64 untouched"

    echo "== phase 11a: a non_placable block places nothing (bedrock, tagged by a world data pack) =="
    # Upstream `StickUtil.placeBlock` denies any block in
    # `constructionstick:non_placable`. The shipped tag holds only optional
    # powah reactors, so a scratch world data pack adds bedrock to the tag
    # and `/reload` rebuilds the world's tables (the buildinggadgets2
    # pattern) — test-only content, never shipped. The blacklisted source
    # is filtered, so a bedrock wall with 64 bedrock in hand places 0 and
    # pays 0; 11b proves the click itself is not refused.
    pack="$SCRATCH/game/saves/$WORLD/datapacks/nonplacabletest"
    mkdir -p "$pack/data/constructionstick/tags/block"
    printf '%s' '{"pack":{"pack_format":121,"description":"constructionstick e2e: bedrock in non_placable"}}' > "$pack/pack.mcmeta"
    printf '%s' '{"values":["minecraft:bedrock"]}' > "$pack/data/constructionstick/tags/block/non_placable.json"
    echo "  data pack: $pack"
    ctl command "reload" >/dev/null
    ctl wait 6
    rebuild minecraft:bedrock
    plane_before=$(plane_count minecraft:bedrock)
    click_wall
    plane_after=$(plane_count minecraft:bedrock)
    bedrock_after=$(count_item minecraft:bedrock)
    echo "  plane bedrock before: $plane_before; after: $plane_after; bedrock held after: $bedrock_after"
    [ $((plane_after - plane_before)) -eq "$EXPECT_BLACKLIST_PLACED" ] \
        || fail "the blacklisted click placed $((plane_after - plane_before)) bedrock blocks, expected $EXPECT_BLACKLIST_PLACED (the non_placable blacklist)"
    [ "$bedrock_after" -eq 64 ] \
        || fail "bedrock held went to $bedrock_after, expected 64 untouched (nothing paid)"

    echo "== phase 11b: an unblocked off-hand source still places on the blacklisted wall =="
    rebuild minecraft:bedrock
    ctl command "item replace entity @s weapon.offhand with minecraft:dirt 3" >/dev/null
    ctl wait 3
    click_wall
    dirt_count=$(plane_count minecraft:dirt)
    bedrock_after=$(count_item minecraft:bedrock)
    echo "  plane dirt: $dirt_count; bedrock held after: $bedrock_after; off hand dirt after: $(ctl inventory | jq -r '.offhand.count // 0')"
    [ "$dirt_count" -eq 3 ] \
        || fail "the click placed $dirt_count dirt blocks on the bedrock wall, expected 3 (source filter, not click refusal)"
    [ "$bedrock_after" -eq 64 ] \
        || fail "bedrock held went to $bedrock_after, expected 64 untouched (the off-hand override paid)"

    echo "== phase 12a: match=exact does not extend the supply pool =="
    # The supply is only grass_block for a dirt wall. Under the default
    # match=similar the pool extends dirt by the dirt family and places
    # grass_block; under match=exact the pool is the clicked item only, which
    # the player does not hold, so nothing places and nothing is paid.
    rebuild minecraft:dirt
    ctl command "clear @s minecraft:dirt" >/dev/null
    ctl give minecraft:grass_block 3 >/dev/null
    ctl wait 3
    click_wall
    plain_grass=$(plane_count minecraft:grass_block)
    echo "  plain stick (similar): plane grass_block: $plain_grass"
    [ "$plain_grass" -eq 3 ] \
        || fail "the plain stick placed $plain_grass grass_block, expected 3 (the similar pool baseline)"
    rebuild_wall minecraft:dirt
    ctl command "clear @s minecraft:dirt" >/dev/null
    option_stick constructionstick:match '"exact"'
    ctl give minecraft:grass_block 3 >/dev/null
    ctl wait 3
    click_wall
    exact_grass=$(plane_count minecraft:grass_block)
    grass_after=$(count_item minecraft:grass_block)
    echo "  exact stick: plane grass_block: $exact_grass; grass_block after: $grass_after"
    [ "$exact_grass" -eq "$EXPECT_EXACT_SUPPLY" ] \
        || fail "the exact-match stick placed $exact_grass grass_block, expected $EXPECT_EXACT_SUPPLY (no similar supply)"
    [ "$grass_after" -eq 3 ] \
        || fail "grass_block went to $grass_after, expected 3 untouched (nothing paid)"

    echo "== phase 12b: match=exact does not grow over a similar support =="
    rebuild minecraft:dirt
    ctl setblock 1 101 0 minecraft:grass_block >/dev/null
    ctl wait 2
    click_wall
    plain_behind=$(block_id 1 101 1)
    echo "  plain stick: cell behind grass_block support: $plain_behind"
    [ "$plain_behind" = "minecraft:dirt" ] \
        || fail "the plain stick left $plain_behind behind the grass support, expected minecraft:dirt (the similar-support baseline)"
    rebuild_wall minecraft:dirt
    ctl setblock 1 101 0 minecraft:grass_block >/dev/null
    option_stick constructionstick:match '"exact"'
    # option_stick clears the inventory, so re-supply the clicked block: the
    # exact pool is the clicked item only, and it must be present to place.
    ctl give minecraft:dirt 64 >/dev/null
    ctl wait 2
    click_wall
    exact_behind=$(block_id 1 101 1)
    exact_centre=$(block_id 0 101 1)
    echo "  exact stick: cell behind grass_block support: $exact_behind; clicked column: $exact_centre"
    [ "$exact_behind" = "$EXPECT_EXACT_BEHIND" ] \
        || fail "the exact-match stick left $exact_behind behind the grass support, expected $EXPECT_EXACT_BEHIND"
    [ "$exact_centre" = "minecraft:dirt" ] \
        || fail "the exact stick placed nothing at the clicked column ($exact_centre)"

    echo "== phase 12c: lock=vertical grows only the vertical column =="
    rebuild minecraft:stone
    click_wall
    spread=$(ctl blocks -3 100 1 3 102 1 \
        | jq '[.blocks[] | select(.[3] == "minecraft:stone") | select(.[0] != 0)] | length')
    echo "  plain stick: off-column placed: $spread"
    [ "$spread" -gt 0 ] \
        || fail "the plain stick placed nothing off the vertical column, so the lock cannot be told apart"
    rebuild_wall minecraft:stone
    option_stick constructionstick:lock '"vertical"'
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    off=$(ctl blocks -3 100 1 3 102 1 \
        | jq '[.blocks[] | select(.[3] == "minecraft:stone") | select(.[0] != 0)] | length')
    above=$(block_id 0 102 1)
    below=$(block_id 0 100 1)
    echo "  lock=vertical: placed $((plane_after - plane_before)), off-column: $off, above: $above, below: $below"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the lock=vertical stick placed $((plane_after - plane_before)) blocks, expected 3"
    [ "$off" -eq 0 ] \
        || fail "the lock=vertical stick placed $off block(s) off the vertical column"
    { [ "$above" = "minecraft:stone" ] && [ "$below" = "minecraft:stone" ]; } \
        || fail "the vertical lock did not fill above and below (above $above, below $below)"
    ctl screenshot "$SHOT_DIR/options-vertical-column.png" \
        && echo "  screenshot: $SHOT_DIR/options-vertical-column.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 12d: a lock that disallows the face places nothing =="
    rebuild_wall minecraft:stone
    option_stick constructionstick:lock '"northsouth"'
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    plane_before=$(plane_stone)
    stone_before=$(count_item minecraft:stone)
    click_wall
    plane_after=$(plane_stone)
    stone_after=$(count_item minecraft:stone)
    echo "  lock=northsouth on a south face: plane before $plane_before, after $plane_after; stone after: $stone_after"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "a northsouth lock on a south face placed $((plane_after - plane_before)) block(s), expected 0"
    [ "$stone_after" -eq "$stone_before" ] \
        || fail "stone went $stone_before -> $stone_after, expected no payment"

    echo "== phase 13a: replace=on (the default) fills a non-air replaceable cell =="
    # Upstream `isPositionPlaceable`: a target may be air, or replaceable when
    # the `replace` option is on. A snow layer is the pin's proven replaceable
    # non-air block (phase 3); this is the baseline for 13b's differential.
    rebuild minecraft:stone
    ctl setblock 0 101 1 minecraft:snow >/dev/null
    ctl wait 2
    [ "$(block_id 0 101 1)" = "minecraft:snow" ] || fail "the replaceable cell is not snow before the click"
    click_wall
    plain_cell=$(block_id 0 101 1)
    plain_plane=$(plane_stone)
    echo "  plain stick: snow cell after: $plain_cell; plane stone: $plain_plane"
    [ "$plain_cell" = "minecraft:stone" ] \
        || fail "the plain stick left $plain_cell in the replaceable cell, expected minecraft:stone (replace defaults on)"
    [ "$plain_plane" -eq 3 ] || fail "the plain stick placed $plain_plane blocks, expected 3"

    echo "== phase 13b: replace=false leaves the non-air replaceable cell alone =="
    # The same wall, the same click, the same supply: only the component
    # differs. The start cell is refused, so nothing is planned, placed or paid.
    rebuild_wall minecraft:stone
    ctl setblock 0 101 1 minecraft:snow >/dev/null
    option_stick constructionstick:replace false
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    stone_before=$(count_item minecraft:stone)
    plane_before=$(plane_stone)
    click_wall
    replace_cell=$(block_id 0 101 1)
    plane_after=$(plane_stone)
    stone_after=$(count_item minecraft:stone)
    echo "  replace=false stick: snow cell after: $replace_cell; plane stone: $plane_after; stone after: $stone_after"
    [ "$replace_cell" = "$EXPECT_REPLACE_SNOW" ] \
        || fail "the replace=false stick left $replace_cell in the snow cell, expected $EXPECT_REPLACE_SNOW (the replace option)"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "the replace=false stick placed $((plane_after - plane_before)) block(s) into the refused plane, expected 0"
    [ "$stone_after" -eq "$stone_before" ] \
        || fail "stone went $stone_before -> $stone_after, expected no payment"

    echo "== phase 13c: replace=false still fills an air plane (it refuses the cell, not the job) =="
    rebuild_wall minecraft:stone
    option_stick constructionstick:replace false
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    echo "  replace=false stick on air: placed $((plane_after - plane_before)), expected 3"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the replace=false stick placed $((plane_after - plane_before)) blocks on an air plane, expected 3"
    ctl screenshot "$SHOT_DIR/options-replace-off.png" \
        && echo "  screenshot: $SHOT_DIR/options-replace-off.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 14a: with only dirt held, the plain stick places nothing on a stone wall =="
    # The differential baseline: the clicked item is stone and its similar set
    # holds no dirt, so the pool is empty and the click places and pays nothing.
    rebuild minecraft:stone
    ctl command "clear @s minecraft:stone" >/dev/null
    ctl give minecraft:dirt 3 >/dev/null
    ctl wait 3
    plane_before=$(plane_stone)
    dirt_before=$(count_item minecraft:dirt)
    [ "$dirt_before" -eq 3 ] || fail "the inventory holds $dirt_before dirt before the plain click, expected 3"
    click_wall
    plane_after=$(plane_stone)
    dirt_after=$(count_item minecraft:dirt)
    echo "  plain stick: plane stone $plane_before -> $plane_after; dirt $dirt_before -> $dirt_after"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "the plain stick placed $((plane_after - plane_before)) stone blocks with no stone held"
    [ "$dirt_after" -eq "$dirt_before" ] \
        || fail "the plain stick paid dirt: $dirt_before -> $dirt_after"

    echo "== phase 14b: random=true draws its supply from the hotbar's block items =="
    # Upstream `SupplierRandom.getSupply`: the pool is every BlockItem in the
    # hotbar + off hand, drawn at random, instead of the clicked item + similars.
    rebuild_wall minecraft:stone
    option_stick constructionstick:random true
    ctl give minecraft:dirt 3 >/dev/null
    ctl wait 3
    plane_dirt_before=$(plane_count minecraft:dirt)
    dirt_before=$(count_item minecraft:dirt)
    click_wall
    plane_dirt_after=$(plane_count minecraft:dirt)
    dirt_after=$(count_item minecraft:dirt)
    placed=$((plane_dirt_after - plane_dirt_before))
    echo "  random stick: plane dirt placed: $placed; dirt $dirt_before -> $dirt_after"
    [ "$placed" -eq "$EXPECT_RANDOM_PLACED" ] \
        || fail "the random stick placed $placed dirt blocks, expected $EXPECT_RANDOM_PLACED (the random supply pool)"
    [ "$dirt_after" -eq $((dirt_before - EXPECT_RANDOM_PLACED)) ] \
        || fail "dirt went to $dirt_after, expected $((dirt_before - EXPECT_RANDOM_PLACED)) paid"
    ctl screenshot "$SHOT_DIR/options-random.png" \
        && echo "  screenshot: $SHOT_DIR/options-random.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 15a: without the destruction upgrade the stick destroys nothing (it builds) =="
    # The differential: the same copper stick, the same wall, the same click,
    # only the upgrade component differs. Without it the construction action
    # runs (and fills the plane in front); the wall itself must stay whole.
    rebuild_wall minecraft:stone
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with constructionstick:copper_stick" >/dev/null
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    ctl select constructionstick:copper_stick >/dev/null || fail "cannot select the copper stick"
    ctl wait 2
    wall_before=$(wall_stone)
    click_wall
    wall_after=$(wall_stone)
    echo "  no-upgrade stick: wall stone $wall_before -> $wall_after"
    [ "$wall_after" -eq "$wall_before" ] \
        || fail "the stick without the destruction upgrade removed $((wall_before - wall_after)) wall block(s)"

    echo "== phase 15b: the destruction upgrade removes the clicked plane and voids it =="
    # Upstream `ActionDestruction`: the clicked block is the anchor, the plane
    # grows over matching blocks with a sight line, and the removal is a plain
    # air write (no loot). The copper tier's destruction limit is 3; no supply
    # is given, because destruction needs none.
    rebuild_wall minecraft:stone
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with constructionstick:copper_stick[constructionstick:upgrades=[\"constructionstick:destruction\"]]" >/dev/null
    ctl wait 2
    ctl select constructionstick:copper_stick >/dev/null || fail "cannot select the destruction stick"
    ctl wait 2
    echo "  held stack: $(held_stack)"
    items_before=$(ctl entities 16 item | jq '(.entities // []) | length')
    stone_before=$(count_item minecraft:stone)
    wall_before=$(wall_stone)
    click_wall
    wall_after=$(wall_stone)
    items_after=$(ctl entities 16 item | jq '(.entities // []) | length')
    stone_after=$(count_item minecraft:stone)
    damage=$(held_damage)
    echo "  destruction stick: wall stone $wall_before -> $wall_after; item entities $items_before -> $items_after; stone held $stone_before -> $stone_after; damage ${damage:-none}"
    [ $((wall_before - wall_after)) -eq "$EXPECT_DESTROYED" ] \
        || fail "the destruction stick removed $((wall_before - wall_after)) wall block(s), expected $EXPECT_DESTROYED"
    [ "$stone_after" -eq "$stone_before" ] \
        || fail "the destruction stick paid items: stone $stone_before -> $stone_after"
    [ "$items_after" -eq "$items_before" ] \
        || fail "the destroyed blocks dropped items: $items_before -> $items_after item entities"
    [ "$(block_id 0 101 0)" = "minecraft:air" ] || fail "the clicked wall block was not removed"
    [ "${damage:-}" = 3 ] \
        || fail "the stick carries damage ${damage:-none} after three removals, expected 3"
    ctl screenshot "$SHOT_DIR/upgrades-destruction.png" \
        && echo "  screenshot: $SHOT_DIR/upgrades-destruction.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 16a: the plain stick fills the south plane (angel baseline) =="
    # Same wall, same click, same supply: only the upgrade will differ in 16b.
    rebuild minecraft:stone
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    far_cell=$(block_id 0 101 -1)
    echo "  plain stick: plane stone $plane_before -> $plane_after; far cell (north): $far_cell"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the plain stick placed $((plane_after - plane_before)) blocks, expected 3"
    [ "$far_cell" = "minecraft:air" ] \
        || fail "the plain stick placed $far_cell in the far cell (north), expected air"

    echo "== phase 16b: the angel stick places one block on the far side of the wall =="
    # Upstream `ActionAngel.getSnapshots`: step opposite the clicked face from
    # the clicked block, take the first cell a placement can be built for, one
    # block per use. Clicked on the south face of a 1-thick wall, the first step
    # is the wall's north side.
    rebuild_wall minecraft:stone
    option_stick constructionstick:upgrades '["constructionstick:angel"]'
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    plane_before=$(plane_stone)
    far_before=$(block_id 0 101 -1)
    stone_before=$(count_item minecraft:stone)
    click_wall
    plane_after=$(plane_stone)
    far_after=$(block_id 0 101 -1)
    stone_after=$(count_item minecraft:stone)
    damage=$(held_damage)
    echo "  angel stick: far cell (north) $far_before -> $far_after; plane stone $plane_before -> $plane_after; stone $stone_before -> $stone_after; damage ${damage:-none}"
    [ "$far_before" = "minecraft:air" ] || fail "the far cell is $far_before before the click, expected air"
    [ "$far_after" = "$EXPECT_ANGEL_FAR" ] \
        || fail "the angel stick left $far_after in the far cell (north), expected $EXPECT_ANGEL_FAR"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "the angel stick filled the clicked plane ($plane_before -> $plane_after), expected 0"
    [ $((stone_before - stone_after)) -eq 1 ] \
        || fail "the angel stick paid $((stone_before - stone_after)) stone, expected 1"
    [ "${damage:-}" = 1 ] \
        || fail "the angel stick carries damage ${damage:-none} after one block, expected 1"
    ctl screenshot "$SHOT_DIR/angel-far-cell.png" \
        && echo "  screenshot: $SHOT_DIR/angel-far-cell.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 17a: with dirt in the off hand, the plain stick builds in front of the wall =="
    # The 0.2.8 off-hand override makes the off-hand block the plain stick's
    # only source: the differential baseline is that it fills the plane in
    # FRONT of the wall (z=1) and never touches the wall itself.
    rebuild minecraft:stone
    ctl command "item replace entity @s weapon.offhand with minecraft:dirt 3" >/dev/null
    ctl wait 2
    wall_before=$(wall_stone)
    front_dirt_before=$(plane_count minecraft:dirt)
    click_wall
    wall_after=$(wall_stone)
    front_dirt_after=$(plane_count minecraft:dirt)
    echo "  plain stick (dirt off hand): wall stone $wall_before -> $wall_after; front dirt $front_dirt_before -> $front_dirt_after"
    [ "$wall_after" -eq "$wall_before" ] \
        || fail "the plain stick changed the wall: $wall_before -> $wall_after stone (it builds in front)"
    [ $((front_dirt_after - front_dirt_before)) -eq 3 ] \
        || fail "the plain stick placed $((front_dirt_after - front_dirt_before)) dirt in front, expected 3 (the off-hand source baseline)"

    echo "== phase 17b: the replacement stick swaps the clicked plane for the off-hand block =="
    # Upstream `ActionReplace`: the clicked block anchors the plane, cells
    # already holding the new block or air are skipped, each candidate must
    # match the clicked block and be replaceable, and each swap pays the
    # off-hand block, drops the old block and wears one.
    rebuild_wall minecraft:stone
    option_stick constructionstick:upgrades '["constructionstick:replacement"]'
    ctl command "item replace entity @s weapon.offhand with minecraft:dirt 3" >/dev/null
    ctl wait 2
    wall_stone_before=$(wall_stone)
    wall_dirt_before=$(wall_count minecraft:dirt)
    front_dirt_before=$(plane_count minecraft:dirt)
    drops_before=$(stone_items)
    offhand_before=$(ctl inventory | jq -r '.offhand.count // 0')
    click_wall
    wall_stone_after=$(wall_stone)
    wall_dirt_after=$(wall_count minecraft:dirt)
    front_dirt_after=$(plane_count minecraft:dirt)
    drops_after=$(stone_items)
    offhand_after=$(ctl inventory | jq -r '.offhand.count // 0')
    damage=$(held_damage)
    clicked_cell=$(block_id 0 101 0)
    echo "  replacement stick: wall stone $wall_stone_before -> $wall_stone_after; wall dirt $wall_dirt_before -> $wall_dirt_after; front dirt $front_dirt_after; off hand dirt $offhand_before -> $offhand_after; stone drops $drops_before -> $drops_after; damage ${damage:-none}"
    [ "$clicked_cell" = "$EXPECT_REPLACE_CELL" ] \
        || fail "the replacement stick left $clicked_cell in the clicked cell, expected $EXPECT_REPLACE_CELL (the replacement action)"
    [ $((wall_stone_before - wall_stone_after)) -eq 3 ] \
        || fail "the replacement stick swapped $((wall_stone_before - wall_stone_after)) wall stone block(s), expected 3"
    [ $((wall_dirt_after - wall_dirt_before)) -eq 3 ] \
        || fail "the replacement stick placed $((wall_dirt_after - wall_dirt_before)) dirt in the wall, expected 3"
    [ "$front_dirt_after" -eq "$front_dirt_before" ] \
        || fail "the replacement stick built in front of the wall ($front_dirt_before -> $front_dirt_after), expected no front plane"
    [ "$offhand_after" -eq $((offhand_before - 3)) ] \
        || fail "the off hand dirt went $offhand_before -> $offhand_after, expected 3 paid"
    [ $((drops_after - drops_before)) -eq 3 ] \
        || fail "the replaced stone dropped $((drops_after - drops_before)) item(s), expected 3"
    [ "${damage:-}" = 3 ] \
        || fail "the stick carries damage ${damage:-none} after three swaps, expected 3"
    ctl screenshot "$SHOT_DIR/replacement-plane.png" \
        && echo "  screenshot: $SHOT_DIR/replacement-plane.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 18a: in the air, the plain stick places nothing (angel air baseline) =="
    # The angel is the only action with an air path (ActionConstruction's is
    # empty): the same air click with the plain stick must leave the cell air.
    # `rebuild` gives and selects the plain stick (a bare rebuild_wall would
    # leave the stone stack in hand, which proves nothing about the stick).
    rebuild minecraft:stone
    place_player_air
    ctl command "item replace entity @s weapon.offhand with minecraft:stone 3" >/dev/null
    ctl wait 3
    cell=$(air_cell)
    read -r cx cy cz <<<"$cell"
    echo "  air cell: $cell"
    [ "$(block_id "$cx" "$cy" "$cz")" = "minecraft:air" ] \
        || fail "the air cell ($cell) is not air before the click"
    stone_before=$(count_item minecraft:stone)
    ctl use-item
    ctl wait 10
    cell_after=$(block_id "$cx" "$cy" "$cz")
    stone_after=$(count_item minecraft:stone)
    echo "  plain stick in air: cell air -> $cell_after; stone $stone_before -> $stone_after"
    [ "$cell_after" = "minecraft:air" ] \
        || fail "the plain stick placed $cell_after in the air cell"
    [ "$stone_after" -eq "$stone_before" ] \
        || fail "the plain stick paid $((stone_before - stone_after)) stone for an air click"

    echo "== phase 18b: the angel stick places one block at round(centre + look*2) =="
    # Upstream `ActionAngel.getSnapshotsFromAir`: one placement at
    # round(playerCentre + look*2), from the ordinary supply pool (here the
    # off-hand stone), wearing one. The cell is computed from the read-back
    # position and the asserted yaw/pitch 0.
    rebuild_wall minecraft:stone
    place_player_air
    option_stick constructionstick:upgrades '["constructionstick:angel"]'
    ctl command "item replace entity @s weapon.offhand with minecraft:stone 3" >/dev/null
    ctl wait 3
    cell=$(air_cell)
    read -r cx cy cz <<<"$cell"
    echo "  air cell: $cell"
    cell_before=$(block_id "$cx" "$cy" "$cz")
    [ "$cell_before" = "minecraft:air" ] \
        || fail "the air cell ($cell) is $cell_before before the click, expected air"
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    [ "$off_before" -eq 3 ] || fail "the off hand holds $off_before stone before the click, expected 3"
    ctl use-item
    ctl wait 10
    cell_after=$(block_id "$cx" "$cy" "$cz")
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    damage=$(held_damage)
    echo "  angel stick in air: cell $cell_before -> $cell_after; off hand stone $off_before -> $off_after; damage ${damage:-none}"
    [ "$cell_after" = "$EXPECT_ANGEL_AIR" ] \
        || fail "the angel air stick left $cell_after in the air cell ($cell), expected $EXPECT_ANGEL_AIR (the angel air path)"
    [ $((off_before - off_after)) -eq 1 ] \
        || fail "the angel air stick paid $((off_before - off_after)) off-hand stone, expected 1"
    [ "${damage:-}" = 1 ] \
        || fail "the angel air stick carries damage ${damage:-none} after one block, expected 1"
    ctl screenshot "$SHOT_DIR/angel-air.png" \
        && echo "  screenshot: $SHOT_DIR/angel-air.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 19a: the smithing table applies template_angel to a stick =="
    # Upstream `SmithingApplyUpgradeRecipe`: template + stick + addition in a
    # smithing table installs the template's upgrade on the stick (refusing a
    # duplicate and an incompatible pair). The pin never matches a mod-owned
    # recipe type in a built-in station, so the 25 carried recipes are vanilla
    # `minecraft:smithing_transform` recipes whose result carries the port's
    # `constructionstick:upgrades` list. The component is read back through
    # `/data get entity @s SelectedItem`, then proved again by the angel action.
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill 2 100 2 4 102 4 minecraft:air >/dev/null
    ctl setblock 3 100 3 minecraft:smithing_table >/dev/null
    ctl command "tp @s 3 100 5 0 20" >/dev/null
    ctl wait 3
    # Open the table with an empty hand: a held construction stick would run its
    # own use-on first. The ingredients are given once the menu is open.
    ctl command "clear @s" >/dev/null
    open_smithing 3 100 3
    ctl wait 10
    # Mechanism control first: a vanilla netherite upgrade in the same table
    # must produce its result, so a later empty result is our recipe's doing,
    # not the click path's.
    ctl give minecraft:netherite_upgrade_smithing_template 1 >/dev/null
    ctl give minecraft:diamond_sword 1 >/dev/null
    ctl give minecraft:netherite_ingot 1 >/dev/null
    ctl wait 3
    smith_put minecraft:netherite_upgrade_smithing_template 600
    smith_put minecraft:diamond_sword 601
    smith_put minecraft:netherite_ingot 602
    vanilla=$(smith_result)
    echo "  vanilla netherite result slot: $vanilla"
    [ "$vanilla" = "minecraft:netherite_sword" ] \
        || fail "the vanilla netherite upgrade gave '$vanilla', expected minecraft:netherite_sword (the click path)"
    ctl close >/dev/null 2>&1 || true
    ctl wait 4
    ctl command "clear @s" >/dev/null
    open_smithing 3 100 3
    ctl wait 10
    ctl give constructionstick:template_angel 1 >/dev/null || fail "cannot give template_angel"
    ctl give constructionstick:wooden_stick 1 >/dev/null || fail "cannot give the stick"
    ctl give minecraft:feather 1 >/dev/null || fail "cannot give a feather"
    ctl wait 3
    smith_put constructionstick:template_angel 600
    smith_put constructionstick:wooden_stick 601
    smith_put minecraft:feather 602
    ctl menu | jq -c '{station, slots: [.slots[] | select(.slot >= 600) | {slot, item: .stack.item}]}' || true
    result=$(smith_result)
    echo "  smithing result slot: $result"
    [ "$result" = "constructionstick:wooden_stick" ] \
        || fail "the smithing result slot holds '$result', expected the upgraded stick"
    ctl screenshot "$SHOT_DIR/smithing-result.png" \
        && echo "  screenshot: $SHOT_DIR/smithing-result.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"
    ctl click-slot 650 >/dev/null || fail "cannot take the smithing result"
    ctl wait 6
    left=$(smith_result)
    [ -z "$left" ] || fail "the result slot still holds '$left' after the take"
    ctl click-slot 0 >/dev/null || fail "cannot put the smithed stick into the hotbar"
    ctl wait 6
    ctl close >/dev/null 2>&1 || true
    ctl wait 4
    ctl select 1 >/dev/null || fail "cannot select hotbar 1"
    ctl wait 2
    # The command's own reply carries the feedback; the chat list does not (measured).
    reply=$(ctl command "data get entity @s SelectedItem" 2>&1)
    shown=$(printf '%s' "$reply" | jq -r '.chat[]?' 2>/dev/null | tail -1 | tr -d ' ')
    got=$(printf '%s' "$shown" | sed -n 's/.*constructionstick:upgrades["]*:\(\[[^]]*\]\).*/\1/p')
    echo "  smithed stack: ${shown:-no reply}"
    echo "  smithing upgrades: ${got:-none}"
    if [ "$got" != "$EXPECT_SMITH_UPGRADE" ]; then
        ctl inventory >&2 || true
        ctl command "data get entity @s Inventory" >&2 || true
        echo "$reply" >&2
        fail "the smithed stick carries upgrades '${got:-none}', expected $EXPECT_SMITH_UPGRADE"
    fi

    echo "== phase 19b: the smithed stick runs the angel action (far cell) =="
    # The same wall geometry as phase 16: the angel action places one block on
    # the far (north) side of the clicked row. This proves the smithing result
    # is not just a component string: the stick behaves as the angel stick.
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill -6 100 -6 6 104 6 minecraft:air >/dev/null
    ctl fill -2 100 0 2 102 0 minecraft:stone >/dev/null
    ctl command "tp @s 0 100 2 0 0" >/dev/null
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 3
    ctl select constructionstick:wooden_stick >/dev/null || fail "cannot select the smithed stick"
    ctl wait 2
    far_before=$(block_id 0 101 -1)
    plane_before=$(plane_stone)
    click_wall
    far_after=$(block_id 0 101 -1)
    plane_after=$(plane_stone)
    echo "  smithed angel stick: far cell (north) $far_before -> $far_after; plane stone $plane_before -> $plane_after"
    [ "$far_before" = "minecraft:air" ] || fail "the far cell is $far_before before the click, expected air"
    [ "$far_after" = "$EXPECT_SMITH_FAR" ] \
        || fail "the smithed stick left $far_after in the far cell (north), expected $EXPECT_SMITH_FAR"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "the smithed angel stick filled the clicked plane ($plane_before -> $plane_after), expected 0"

    echo "== phase 19c: without the template the smithing result stays empty =="
    ctl command "clear @s" >/dev/null
    ctl command "tp @s 3 100 5 0 20" >/dev/null
    ctl wait 3
    # 19b's wall rebuild cleared this area: put the table back.
    ctl setblock 3 100 3 minecraft:smithing_table >/dev/null
    open_smithing 3 100 3
    ctl wait 10
    ctl give constructionstick:wooden_stick 1 >/dev/null
    ctl give minecraft:feather 1 >/dev/null
    ctl wait 3
    smith_put constructionstick:wooden_stick 601
    smith_put minecraft:feather 602
    result=$(smith_result)
    echo "  smithing result slot (no template): '${result:-empty}'"
    [ -z "$result" ] || fail "the table produced '$result' without a template"
    ctl close >/dev/null 2>&1 || true
    ctl wait 4

    echo "== phase 19d: a stick that already carries an upgrade is refused in the base slot =="
    # The carried recipes' static result component replaces the whole upgrades
    # list, so a second template would silently lose the first: the port's menu
    # rule refuses the base slot (and the template/addition slots while an
    # upgraded stick is in it).
    ctl command "clear @s" >/dev/null
    ctl setblock 3 100 3 minecraft:smithing_table >/dev/null
    open_smithing 3 100 3
    ctl wait 10
    ctl command "item replace entity @s hotbar.0 with constructionstick:wooden_stick[constructionstick:upgrades=[\"constructionstick:angel\"]]" >/dev/null
    ctl wait 3
    ctl click-slot 0 >/dev/null || fail "cannot pick up the upgraded stick"
    ctl wait 6
    ctl click-slot 601 >/dev/null 2>&1 || true
    ctl wait 6
    carried=$(ctl menu | jq -r '.carried.item // ""')
    base=$(ctl menu | jq -r '.slots[] | select(.slot == 601) | .stack.item // ""')
    echo "  upgraded stick into the base slot: base='${base:-empty}' carried='${carried:-empty}'"
    [ -z "$base" ] || fail "the upgraded stick landed in the base slot (the refusal did not hold)"
    [ "$carried" = "constructionstick:wooden_stick" ] \
        || fail "the upgraded stick left the cursor (carried='${carried:-empty}'), expected it refused in hand"
    ctl close >/dev/null 2>&1 || true
    ctl wait 4

    echo "== phase 19e: every one of the 25 smithing upgrade recipes applies its template =="
    # data/constructionstick/recipe/smithing_upgrade/ carries 5 stick tiers x 5
    # templates and 19a proved one of them. The list is read from the port's own
    # carried recipes and each addition tag from the port's shipped c: tag file,
    # so a dropped recipe or a tag missing its item fails here instead of
    # silently shrinking the family. The result slot's id must be the base stick
    # and the held result must carry exactly the template's upgrade.
    tested=0
    first=1
    for recipe_file in "$PORT"/data/constructionstick/recipe/smithing_upgrade/*.json; do
        recipe_name=$(basename "$recipe_file" .json)
        stick=$(jq -r '.base' "$recipe_file")
        template=$(jq -r '.template' "$recipe_file")
        addition_tag=$(jq -r '.addition' "$recipe_file")
        upgrade=$(jq -r '.result.components["minecraft:custom_data"]["constructionstick:upgrades"][0]' "$recipe_file")
        addition=$(jq -r '.values[0]' "$PORT/data/c/tags/item/${addition_tag#\#c:}.json" 2>/dev/null || true)
        [ -n "$stick" ] && [ -n "$template" ] && [ -n "$addition" ] && [ -n "$upgrade" ] \
            || fail "$recipe_name: incomplete recipe or tag ($stick/$template/$addition_tag/$upgrade)"
        echo "-- $recipe_name: $stick + $template + $addition -> $upgrade"
        ctl command "clear @s" >/dev/null
        ctl give "$template" 1 >/dev/null || fail "cannot give $template"
        ctl give "$stick" 1 >/dev/null || fail "cannot give $stick"
        ctl give "$addition" 1 >/dev/null || fail "cannot give $addition"
        ctl wait 3
        open_smithing 3 100 3
        ctl wait 10
        smith_put "$template" 600
        smith_put "$stick" 601
        smith_put "$addition" 602
        result=$(smith_result)
        [ "$result" = "$stick" ] \
            || fail "$recipe_name: the result slot holds '$result', expected $stick"
        ctl click-slot 650 >/dev/null || fail "$recipe_name: cannot take the result"
        ctl wait 6
        ctl click-slot 0 >/dev/null || fail "$recipe_name: cannot put the result into the hotbar"
        ctl wait 6
        ctl close >/dev/null 2>&1 || true
        ctl wait 4
        ctl select 1 >/dev/null || fail "$recipe_name: cannot select the smithed stick"
        ctl wait 2
        got=$(selected_upgrades)
        want="[\"$upgrade\"]"
        if [ "$first" -eq 1 ] && [ "$EXPECT_SMITH_TEMPLATES_INVERT" = 1 ]; then
            want='["constructionstick:destruction"]'
        fi
        echo "   upgrades: ${got:-none} (expected $want)"
        [ "$got" = "$want" ] \
            || fail "$recipe_name: the smithed stick carries upgrades '${got:-none}', expected $want"
        ctl command "clear @s" >/dev/null
        first=0
        tested=$((tested + 1))
    done
    [ "$tested" -eq 25 ] \
        || fail "only $tested smithing upgrade recipes were exercised, expected 25"

    echo "== phase 19f: one action per smithing template, run on the smithed result =="
    # Each template's smithed stick runs its own action. The base stack carries
    # what the action needs (200 energy, damage 58) and the smithing result
    # inherits it, so the action is proved on the smithed stack, not on a
    # command-made copy.
    echo "-- 19f destruction: the smithed destruction stick removes the wall"
    smith_action_prepare constructionstick:template_destruction constructionstick:copper_stick minecraft:redstone_block
    action_wall
    wall_before=$(wall_stone)
    click_wall
    wall_after=$(wall_stone)
    echo "   destruction: wall stone $wall_before -> $wall_after"
    [ "$wall_before" -eq 15 ] || fail "the wall is $wall_before blocks before the smithed destruction click, expected 15 (5x3)"
    [ $((wall_before - wall_after)) -eq 3 ] \
        || fail "the smithed destruction stick removed $((wall_before - wall_after)) wall block(s), expected 3"

    echo "-- 19f battery: the smithed battery stick places from its inherited energy"
    smith_action_prepare constructionstick:template_battery constructionstick:wooden_stick minecraft:copper_block 'constructionstick:battery=200'
    action_wall
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    energy_before=$(held_battery)
    [ "$energy_before" = 200 ] \
        || fail "the smithed battery stick holds '${energy_before:-none}' before the click, expected the base's 200"
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    energy_after=$(held_battery)
    damage_after=$(held_damage)
    echo "   battery: plane $plane_before -> $plane_after; energy $energy_before -> ${energy_after:-none}; damage ${damage_after:-none}"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the smithed battery stick placed $((plane_after - plane_before)) blocks, expected 3"
    [ "${energy_after:-}" = 170 ] \
        || fail "the smithed battery stick holds '${energy_after:-none}' after 3 blocks, expected 170 (10 per block)"
    [ -z "${damage_after:-}" ] \
        || fail "the smithed battery stick wore damage $damage_after, expected none"
    ctl screenshot "$SHOT_DIR/smithing-templates.png" \
        && echo "  screenshot: $SHOT_DIR/smithing-templates.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "-- 19f replacement: the smithed replacement stick swaps the clicked cell"
    smith_action_prepare constructionstick:template_replacement constructionstick:wooden_stick minecraft:ender_pearl
    action_wall
    ctl command "item replace entity @s weapon.offhand with minecraft:dirt 3" >/dev/null
    ctl wait 3
    wall_before=$(wall_stone)
    clicked_before=$(block_id 0 101 0)
    click_wall
    clicked_after=$(block_id 0 101 0)
    wall_after=$(wall_stone)
    echo "   replacement: clicked $clicked_before -> $clicked_after; wall stone $wall_before -> $wall_after"
    [ "$clicked_before" = "minecraft:stone" ] \
        || fail "the clicked cell is $clicked_before before the replacement click, expected stone"
    [ "$clicked_after" = "minecraft:dirt" ] \
        || fail "the smithed replacement stick left $clicked_after in the clicked cell, expected the off-hand dirt"
    [ "$wall_after" -lt "$wall_before" ] \
        || fail "the smithed replacement stick swapped no wall block ($wall_after of $wall_before)"

    echo "-- 19f unbreakable: the smithed unbreakable stick places without wear at damage 58"
    smith_action_prepare constructionstick:template_unbreakable constructionstick:wooden_stick minecraft:crying_obsidian 'minecraft:damage=58'
    action_wall
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    damage_before=$(held_damage)
    [ "$damage_before" = 58 ] \
        || fail "the smithed unbreakable stick carries ${damage_before:-none} before the click, expected the base's 58"
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    damage_after=$(held_damage)
    echo "   unbreakable: plane $plane_before -> $plane_after; damage $damage_before -> ${damage_after:-none}"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the smithed unbreakable stick placed $((plane_after - plane_before)) blocks, expected 3"
    [ "${damage_after:-}" = 58 ] \
        || fail "the smithed unbreakable stick's damage moved 58 -> ${damage_after:-none}, expected 58 (no wear)"

    echo "-- 19f angel: the smithed angel stick places the far cell"
    smith_action_prepare constructionstick:template_angel constructionstick:wooden_stick minecraft:feather
    action_wall
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    far_before=$(block_id 0 101 -1)
    plane_before=$(plane_stone)
    click_wall
    far_after=$(block_id 0 101 -1)
    plane_after=$(plane_stone)
    echo "   angel: far cell $far_before -> $far_after; plane stone $plane_before -> $plane_after"
    [ "$far_before" = "minecraft:air" ] || fail "the far cell is $far_before before the click, expected air"
    [ "$far_after" = "$EXPECT_SMITH_FAR" ] \
        || fail "the smithed angel stick left $far_after in the far cell (north), expected $EXPECT_SMITH_FAR"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "the smithed angel stick filled the clicked plane ($plane_before -> $plane_after), expected 0"

    echo "== phase 20a: a battery stick spends 10 energy per block, not durability =="
    # Upstream `ItemStick.hurtItem` + `ItemStickBasic.remainingDurability`: a
    # stick carrying the battery upgrade draws from its energy buffer instead
    # of wearing, and its uses are energy / batteryUsage. The energy lives in
    # the port's `constructionstick:battery` component behind the item energy
    # capability; 200 energy is 20 blocks, so the tier's 3 is the limit here.
    rebuild_wall minecraft:stone
    place_player
    battery_stick 200
    energy_before=$(held_battery)
    echo "  battery before: ${energy_before:-none}"
    [ "$energy_before" = 200 ] || fail "the battery holds '${energy_before:-none}' before the click, expected 200"
    plane_before=$(plane_stone)
    stone_before=$(count_item minecraft:stone)
    damage_before=$(held_damage)
    click_wall
    plane_after=$(plane_stone)
    energy_after=$(held_battery)
    stone_after=$(count_item minecraft:stone)
    damage_after=$(held_damage)
    echo "  battery stick: plane stone $plane_before -> $plane_after; energy $energy_before -> ${energy_after:-none}; damage ${damage_before:-none} -> ${damage_after:-none}; stone $stone_before -> $stone_after"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the battery stick placed $((plane_after - plane_before)) blocks, expected 3"
    [ "${energy_after:-}" = "$EXPECT_BATTERY" ] \
        || fail "the battery holds '${energy_after:-none}' after 3 blocks, expected $EXPECT_BATTERY (10 per block)"
    [ "${damage_after:-none}" = "${damage_before:-none}" ] \
        || fail "the battery stick wore durability: ${damage_before:-none} -> ${damage_after:-none}"
    [ $((stone_before - stone_after)) -eq 3 ] \
        || fail "the battery stick paid $((stone_before - stone_after)) stone, expected 3"
    ctl screenshot "$SHOT_DIR/battery-stick.png" \
        && echo "  screenshot: $SHOT_DIR/battery-stick.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 20b: the stored energy caps the job below the tier limit =="
    # 20 energy is two blocks: fewer than the wooden tier's 3, so the energy
    # (upstream remainingDurability) is what caps the fill, and it reaches 0.
    rebuild_wall minecraft:stone
    battery_stick 20
    energy_before=$(held_battery)
    [ "$energy_before" = 20 ] || fail "the battery holds '${energy_before:-none}' before the click, expected 20"
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    energy_after=$(held_battery)
    echo "  battery stick (20 energy): plane stone $plane_before -> $plane_after; energy $energy_before -> ${energy_after:-none}"
    [ $((plane_after - plane_before)) -eq 2 ] \
        || fail "the battery stick with 20 energy placed $((plane_after - plane_before)) blocks, expected 2 (energy / 10)"
    [ "${energy_after:-}" = 0 ] || fail "the battery holds '${energy_after:-none}' after spending it all, expected 0"

    echo "== phase 21a: an unbreakable stick places 3 blocks and carries no damage =="
    # Upstream `ItemStickBasic.isDamageable` is false while the unbreakable
    # upgrade is installed, so `hurtAndBreak` never runs; `remainingDurability`
    # answers Integer.MAX_VALUE, so the tier limit is the only cap.
    rebuild_wall minecraft:stone
    place_player
    unbreakable_stick
    plane_before=$(plane_stone)
    stone_before=$(count_item minecraft:stone)
    click_wall
    plane_after=$(plane_stone)
    stone_after=$(count_item minecraft:stone)
    damage=$(held_damage)
    echo "  unbreakable stick: plane stone $plane_before -> $plane_after; stone $stone_before -> $stone_after; damage ${damage:-none}"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the unbreakable stick placed $((plane_after - plane_before)) blocks, expected 3"
    [ $((stone_before - stone_after)) -eq 3 ] \
        || fail "the unbreakable stick paid $((stone_before - stone_after)) stone, expected 3"
    [ "${damage:-}" = "$EXPECT_UNBREAKABLE_DAMAGE" ] \
        || fail "the unbreakable stick carries damage ${damage:-none} after 3 blocks, expected ${EXPECT_UNBREAKABLE_DAMAGE:-none} (the unbreakable upgrade skips the wear)"
    ctl screenshot "$SHOT_DIR/unbreakable-stick.png" \
        && echo "  screenshot: $SHOT_DIR/unbreakable-stick.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 21b: a nearly spent unbreakable stick still places the tier limit =="
    # Phase 6c's stick at damage 58 breaks on its next use; with the unbreakable
    # upgrade remainingDurability is unlimited, so it places all 3 and keeps 58.
    rebuild_wall minecraft:stone
    unbreakable_stick 58
    damage_before=$(held_damage)
    [ "$damage_before" = 58 ] || fail "the unbreakable stick carries ${damage_before:-none} before the click, expected 58"
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    damage_after=$(held_damage)
    echo "  nearly spent unbreakable stick: placed $((plane_after - plane_before)); damage $damage_before -> ${damage_after:-none}"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "a nearly spent unbreakable stick placed $((plane_after - plane_before)) blocks, expected 3 (unlimited remaining durability)"
    [ "${damage_after:-}" = 58 ] \
        || fail "the unbreakable stick's damage moved 58 -> ${damage_after:-none}, expected 58 (no wear)"

    echo "== phase 21c: a battery stick is refused beside the unbreakable template =="
    # Upstream's templates are mutually incompatible (`incompatibleWith`): the
    # smithing rule refuses the pair, like it refuses a second template.
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill 2 100 2 4 102 4 minecraft:air >/dev/null
    ctl setblock 3 100 3 minecraft:smithing_table >/dev/null
    ctl command "tp @s 3 100 5 0 20" >/dev/null
    ctl wait 3
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.1 with constructionstick:wooden_stick[constructionstick:upgrades=[\"constructionstick:battery\"]]" >/dev/null
    ctl give constructionstick:template_unbreakable 1 >/dev/null || fail "cannot give the unbreakable template"
    ctl wait 3
    open_smithing 3 100 3
    ctl wait 10
    src=$(ctl screen | jq -r '[.slots[] | select(.slot < 36 and .item == "constructionstick:template_unbreakable") | .slot] | .[0] // ""' 2>/dev/null || true)
    [ -n "$src" ] || { ctl screen >&2 || true; fail "the unbreakable template is not in the inventory"; }
    ctl click-slot "$src" >/dev/null || fail "cannot pick up the unbreakable template"
    ctl wait 6
    ctl click-slot 600 >/dev/null || fail "cannot place the unbreakable template into the template slot"
    ctl wait 6
    template=$(ctl menu | jq -r '.slots[] | select(.slot == 600) | .stack.item // ""')
    [ "$template" = "constructionstick:template_unbreakable" ] \
        || fail "the template slot holds '${template:-empty}', expected the unbreakable template"
    ctl click-slot 1 >/dev/null || fail "cannot pick up the battery stick"
    ctl wait 6
    ctl click-slot 601 >/dev/null 2>&1 || true
    ctl wait 6
    carried=$(ctl menu | jq -r '.carried.item // ""')
    base=$(ctl menu | jq -r '.slots[] | select(.slot == 601) | .stack.item // ""')
    echo "  battery stick beside the unbreakable template: base='${base:-empty}' carried='${carried:-empty}'"
    [ -z "$base" ] || fail "the battery stick landed in the base slot (the pair refusal did not hold)"
    [ "$carried" = "constructionstick:wooden_stick" ] \
        || fail "the battery stick left the cursor (carried='${carried:-empty}'), expected it refused in hand"
    ctl close >/dev/null 2>&1 || true
    ctl wait 4

    echo "== phase 22a: the default config keeps the baked similar groups (cobblestone pays nothing for stone) =="
    # ConstructionConfig.SimilarBlocks defaults to the dirt family: there is no
    # stone~cobblestone group, so a stone wall's supply pool is empty when only
    # cobblestone is held.
    place_player
    rebuild minecraft:stone
    ctl command "clear @s minecraft:stone" >/dev/null
    ctl give minecraft:cobblestone 64 >/dev/null || fail "cannot give cobblestone for phase 22a"
    ctl wait 3
    plane_before=$(plane_count minecraft:cobblestone)
    click_wall
    plane_after=$(plane_count minecraft:cobblestone)
    cobble_after=$(count_item minecraft:cobblestone)
    echo "  plane cobblestone before: $plane_before; after: $plane_after; cobblestone after: $cobble_after"
    [ "$plane_after" -eq "$plane_before" ] \
        || fail "the default config placed $((plane_after - plane_before)) cobblestone blocks for a stone wall (no such group upstream)"
    [ "$cobble_after" -eq 64 ] || fail "cobblestone went to $cobble_after, expected 64 untouched"

    echo "== phase 22b: a custom SimilarBlocks group makes cobblestone pay for stone =="
    # The same click and the same inventory as 22a, only the config file
    # differs: constructionstick-common.toml declares the stone~cobblestone
    # group, so the pool extends to the held cobblestone.
    write_config '[misc]
SimilarBlocks = ["minecraft:stone;minecraft:cobblestone"]'
    rebuild minecraft:stone
    ctl command "clear @s minecraft:stone" >/dev/null
    ctl give minecraft:cobblestone 64 >/dev/null || fail "cannot give cobblestone for phase 22b"
    ctl wait 3
    cobble_before=$(count_item minecraft:cobblestone)
    click_wall
    placed=$(plane_count minecraft:cobblestone)
    cobble_after=$(count_item minecraft:cobblestone)
    echo "  plane cobblestone: $placed; cobblestone $cobble_before -> $cobble_after"
    [ "$placed" -eq "$EXPECT_CONFIG_PLACED" ] \
        || fail "the custom-group click placed $placed cobblestone blocks, expected $EXPECT_CONFIG_PLACED (the config's similar group)"
    [ $((cobble_before - cobble_after)) -eq "$EXPECT_CONFIG_PLACED" ] \
        || fail "the custom-group click paid $((cobble_before - cobble_after)) cobblestone, expected $EXPECT_CONFIG_PLACED"
    ctl screenshot "$SHOT_DIR/config-similar.png" \
        && echo "  screenshot: $SHOT_DIR/config-similar.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 22c: the tier limit comes from the config file =="
    # [wooden_stick] limit = 5: the same stick places 5 blocks instead of its
    # default 3.
    write_config '[wooden_stick]
limit = 5'
    rebuild minecraft:stone
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    echo "  wooden stick with limit=5: plane stone before: $plane_before; after: $plane_after"
    [ $((plane_after - plane_before)) -eq 5 ] \
        || fail "the limit=5 stick placed $((plane_after - plane_before)) blocks, expected 5"

    echo "== phase 22d: MaxRange from the config refuses far cells =="
    # MaxRange = 1: cells two columns away are refused (Chebyshev x/z from the
    # player), so a diamond stick fills the 3x3 within one block, not the 5x3
    # plane.
    write_config '[misc]
MaxRange = 1'
    rebuild minecraft:stone
    ctl command "item replace entity @s hotbar.1 with constructionstick:diamond_stick" >/dev/null
    ctl select 2 >/dev/null || fail "cannot select hotbar slot 2 for phase 22d"
    ctl wait 3
    held=$(ctl inventory | jq -r '.held.item // "none"')
    echo "  held: $held"
    [ "$held" = "constructionstick:diamond_stick" ] \
        || fail "the held item is $held, expected the diamond stick"
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    echo "  diamond stick with MaxRange=1: plane stone before: $plane_before; after: $plane_after"
    [ $((plane_after - plane_before)) -eq 9 ] \
        || fail "MaxRange=1 placed $((plane_after - plane_before)) blocks, expected 9 (the 3x3 within one block)"

    echo "== phase 23a: the default BEList allows a chest source =="
    # ConstructionConfig's default BEList names other mods' namespaces, so a
    # chest (a block with a block entity) is an ordinary source: a random
    # stick draws the hotbar chest and places and pays 3.
    write_config '[misc]
MaxRange = 100'
    place_player
    rebuild_wall minecraft:stone
    option_stick constructionstick:random true
    ctl give minecraft:chest 64 >/dev/null || fail "cannot give chests for phase 23a"
    ctl wait 3
    chest_before=$(count_item minecraft:chest)
    plane_before=$(plane_count minecraft:chest)
    click_wall
    plane_after=$(plane_count minecraft:chest)
    chest_after=$(count_item minecraft:chest)
    echo "  plane chest before: $plane_before; after: $plane_after; chest $chest_before -> $chest_after"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the default BEList placed $((plane_after - plane_before)) chests, expected 3"
    [ $((chest_before - chest_after)) -eq 3 ] \
        || fail "the default BEList paid $((chest_before - chest_after)) chests, expected 3"
    ctl screenshot "$SHOT_DIR/befilter-default.png" \
        && echo "  screenshot: $SHOT_DIR/befilter-default.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 23b: a BEList entry blocks the chest source =="
    # The same wall, stick and click, only the config differs: BEList names
    # minecraft (upstream accepts a mod id as well as a block id), so the
    # chest's block entity is denied and the pool is empty: 0 placed, 0 paid.
    write_config '[blockentity]
BEList = ["minecraft"]
BEWhitelist = false'
    place_player
    rebuild_wall minecraft:stone
    option_stick constructionstick:random true
    ctl give minecraft:chest 64 >/dev/null || fail "cannot give chests for phase 23b"
    ctl wait 3
    chest_before=$(count_item minecraft:chest)
    plane_before=$(plane_count minecraft:chest)
    click_wall
    placed=$(( $(plane_count minecraft:chest) - plane_before ))
    chest_after=$(count_item minecraft:chest)
    echo "  plane chest placed: $placed; chest $chest_before -> $chest_after"
    [ "$placed" -eq "$EXPECT_BE_PLACED" ] \
        || fail "the BEList click placed $placed chests, expected $EXPECT_BE_PLACED (the block-entity list)"
    [ $((chest_before - chest_after)) -eq "$EXPECT_BE_PLACED" ] \
        || fail "the BEList click paid $((chest_before - chest_after)) chests, expected $EXPECT_BE_PLACED"

    echo "== phase 24a: direction=target (the default) copies the supporting block's orientation =="
    # PlaceSnapshot.java:107-124: in the default target mode each cell's
    # orientation properties are copied from the block behind it. The wall's
    # columns face differently, so the copied states differ per cell; a
    # clicked-state copy (the pre-slice fallback) gives facing=north everywhere.
    place_player
    rebuild_stair_wall
    option_stick constructionstick:direction '"target"'
    ctl give minecraft:oak_stairs 64 >/dev/null || fail "cannot give the stair supply for phase 24a"
    ctl wait 3
    click_wall
    centre=$(block_state 0 101 1)
    east=$(block_state 1 101 1)
    west=$(block_state -1 101 1)
    echo "  target stick: centre $centre"
    echo "  target stick: east $east"
    echo "  target stick: west $west"
    case "$east" in
        *"$EXPECT_DIRECTION_EAST"*) ;;
        *) fail "the target-direction stick placed $east at the east support, expected $EXPECT_DIRECTION_EAST (the direction option)" ;;
    esac
    case "$west" in
        *facing=west*) ;;
        *) fail "the target-direction stick placed $west at the west support, expected facing=west" ;;
    esac
    case "$centre" in
        *facing=north*) ;;
        *) fail "the target-direction stick placed $centre at the clicked cell, expected facing=north" ;;
    esac
    ctl screenshot "$SHOT_DIR/direction-target.png" \
        && echo "  screenshot: $SHOT_DIR/direction-target.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 24b: direction=player keeps the placement's own orientation =="
    # The same wall and click with the option off: no property is copied, so the
    # clicked state's facing=north stays at every cell (this pin has no
    # vanilla placement-state query, so player mode keeps the base state).
    place_player
    rebuild_stair_wall
    option_stick constructionstick:direction '"player"'
    ctl give minecraft:oak_stairs 64 >/dev/null || fail "cannot give the stair supply for phase 24b"
    ctl wait 3
    click_wall
    east=$(block_state 1 101 1)
    echo "  player stick: east $east"
    case "$east" in
        *facing=north*) ;;
        *) fail "the player-direction stick placed $east at the east support, expected facing=north (the clicked state at this pin)" ;;
    esac

    echo "== phase 25a: a shulker box's contents supply the stick =="
    # Upstream `HandlerShulkerbox` reads and writes a shulker box's
    # `minecraft:container` component directly. No ITEM_ITEMS handler backs a
    # vanilla shulker at this pin (the host sizes an item container only from a
    # mod-declared `item_container` hook), so this is the component route. No
    # loose stone: the only stone is 3 inside the shulker, so the 3-block plane
    # proves the component paid, and a second click on a fresh plane proves it
    # was drained.
    place_player
    rebuild_wall minecraft:stone
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with constructionstick:wooden_stick" >/dev/null
    reply=$(ctl command "item replace entity @s hotbar.1 with minecraft:shulker_box[minecraft:container=[{slot:0b,item:{id:\"minecraft:stone\",count:3}}]] 1")
    echo "  shulker give: $reply"
    ctl wait 2
    ctl select constructionstick:wooden_stick >/dev/null || fail "cannot select the container stick"
    ctl wait 2
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    echo "  shulker stick: plane stone before: $plane_before; after: $plane_after"
    [ $((plane_after - plane_before)) -eq "$EXPECT_CONTAINER_PLACED" ] \
        || fail "the shulker click placed $((plane_after - plane_before)) blocks, expected $EXPECT_CONTAINER_PLACED (the container's supply)"
    # A fresh plane, no loose supply given: the shulker held exactly 3, so it
    # is empty now and the same click places nothing.
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill -6 100 -6 6 104 6 minecraft:air >/dev/null
    ctl fill -2 100 0 2 102 0 minecraft:stone >/dev/null
    plane_clean=$(plane_stone)
    click_wall
    plane_again=$(plane_stone)
    echo "  shulker stick second click: plane stone $plane_clean -> $plane_again"
    [ $((plane_again - plane_clean)) -eq 0 ] \
        || fail "the drained shulker still supplied $((plane_again - plane_clean)) blocks"
    ctl screenshot "$SHOT_DIR/container-shulker.png" \
        && echo "  screenshot: $SHOT_DIR/container-shulker.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 25b: a bundle in the inventory supplies the stick =="
    # Upstream `StickUtil.countItem` counts the contents of container items
    # (HandlerShulkerbox, HandlerBundle, HandlerCapability) as supply; the pin
    # reaches a bundle through ITEM_ITEMS at an ItemPlace (item_bundle_slots).
    # No loose stone: the only stone is 3 inside the bundle, so the 3-block
    # plane proves the container paid, and a second click on a fresh plane
    # proves the container was drained.
    place_player
    rebuild_wall minecraft:stone
    ctl command "clear @s" >/dev/null
    ctl command "item replace entity @s hotbar.0 with constructionstick:wooden_stick" >/dev/null
    reply=$(ctl command "item replace entity @s hotbar.1 with minecraft:bundle[bundle_contents=[{id:\"minecraft:stone\",count:3}]] 1")
    echo "  bundle give: $reply"
    ctl wait 2
    ctl select constructionstick:wooden_stick >/dev/null || fail "cannot select the container stick"
    ctl wait 2
    plane_before=$(plane_stone)
    click_wall
    plane_after=$(plane_stone)
    echo "  bundle stick: plane stone before: $plane_before; after: $plane_after"
    [ $((plane_after - plane_before)) -eq "$EXPECT_CONTAINER_PLACED" ] \
        || fail "the bundle click placed $((plane_after - plane_before)) blocks, expected $EXPECT_CONTAINER_PLACED (the container's supply)"
    # A fresh plane, no loose supply given: the bundle held exactly 3, so it
    # is empty now and the same click places nothing.
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill -6 100 -6 6 104 6 minecraft:air >/dev/null
    ctl fill -2 100 0 2 102 0 minecraft:stone >/dev/null
    plane_clean=$(plane_stone)
    click_wall
    plane_again=$(plane_stone)
    echo "  bundle stick second click: plane stone $plane_clean -> $plane_again"
    [ $((plane_again - plane_clean)) -eq 0 ] \
        || fail "the drained bundle still supplied $((plane_again - plane_clean)) blocks"
    ctl screenshot "$SHOT_DIR/container-supply.png" \
        && echo "  screenshot: $SHOT_DIR/container-supply.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 26a: a stick job plays the placed block's place sound once =="
    # Upstream StickJob.doIt: after the loop, one SoundType.getPlaceSound() of
    # the first executed snapshot, at the player's block position on the blocks
    # channel. `ctl status`'s heard map counts the sounds the client played; the
    # delta over the click isolates this job's sound from every earlier phase.
    place_player
    rebuild minecraft:stone
    sound_before=$(heard "$PLACE_SOUND")
    plane_before=$(plane_stone)
    click_wall
    sound_after=$(heard "$PLACE_SOUND")
    plane_after=$(plane_stone)
    echo "  heard $PLACE_SOUND: $sound_before -> $sound_after (placed $((plane_after - plane_before)))"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the click placed $((plane_after - plane_before)) blocks, expected 3"
    [ $((sound_after - sound_before)) -eq "$EXPECT_SOUND" ] \
        || fail "the stick click heard $((sound_after - sound_before)) place sound(s), expected $EXPECT_SOUND (the place sound)"
    ctl screenshot "$SHOT_DIR/place-sound.png" \
        && echo "  screenshot: $SHOT_DIR/place-sound.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 26b: a plain stick click plays no place sound =="
    # The same wall and click with minecraft:stick: no construction job runs, so
    # the port plays nothing (the differential that makes 26a's count the port's).
    place_player
    rebuild_wall minecraft:stone
    ctl give minecraft:stick 1 >/dev/null || fail "cannot give the plain stick"
    ctl wait 2
    ctl select minecraft:stick >/dev/null || fail "cannot select the plain stick"
    ctl wait 2
    sound_before=$(heard "$PLACE_SOUND")
    click_wall
    sound_after=$(heard "$PLACE_SOUND")
    echo "  plain stick heard $PLACE_SOUND: $sound_before -> $sound_after"
    [ $((sound_after - sound_before)) -eq 0 ] \
        || fail "the plain stick heard $((sound_after - sound_before)) place sound(s), expected none"

    echo "== phase 27: a key action writes the stick's direction option through a payload =="
    # Upstream KeybindHandler.consumeClick -> PacketStickOption -> the server sets
    # the option on the held stick. Upstream binds no key by default and edits the
    # option on its screen; this port registers the direction cycle on O and sends
    # the option over its own payload channel, the write side the pin stamps.
    place_player
    rebuild_wall minecraft:stone
    option_stick constructionstick:direction '"target"'
    direction_before=$(held_direction)
    echo "  direction before the key: '${direction_before:-none}'"
    [ "$direction_before" = target ] \
        || fail "the held stick carries direction '${direction_before:-none}', expected target"
    ctl key o tap
    ctl wait 6
    direction_after=$(held_direction)
    echo "  direction after the key: '${direction_after:-none}'"
    [ "$direction_after" = "$EXPECT_DIRECTION_AFTER" ] \
        || fail "the key left direction '${direction_after:-none}', expected $EXPECT_DIRECTION_AFTER (the option write)"
    ctl key o tap
    ctl wait 6
    direction_back=$(held_direction)
    echo "  direction after a second key: '${direction_back:-none}'"
    [ "$direction_back" = target ] \
        || fail "the second key left direction '${direction_back:-none}', expected target (the cycle)"
    ctl screenshot "$SHOT_DIR/option-write.png" \
        && echo "  screenshot: $SHOT_DIR/option-write.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 28: the lock key cycles the stick's lock option through a payload =="
    # Upstream KeybindHandler: KEY_CHANGE_RESTRICTION -> StickOptions.lock.next()
    # -> PacketStickOption. LOCK's declaration order is HORIZONTAL, VERTICAL,
    # NORTHSOUTH, EASTWEST, NOLOCK (the default), so one press from the default
    # reads horizontal and a second vertical. The port binds the lock key on K
    # and the server computes the next value from the authoritative stack.
    place_player
    rebuild_wall minecraft:stone
    option_stick constructionstick:lock '"nolock"'
    lock_before=$(held_lock)
    echo "  lock before the key: '${lock_before:-none}'"
    [ "$lock_before" = nolock ] \
        || fail "the held stick carries lock '${lock_before:-none}', expected nolock"
    ctl key k tap
    ctl wait 6
    lock_after=$(held_lock)
    echo "  lock after the key: '${lock_after:-none}'"
    [ "$lock_after" = "$EXPECT_LOCK_AFTER" ] \
        || fail "the key left lock '${lock_after:-none}', expected $EXPECT_LOCK_AFTER (the option write)"
    ctl key k tap
    ctl wait 6
    lock_back=$(held_lock)
    echo "  lock after a second key: '${lock_back:-none}'"
    [ "$lock_back" = vertical ] \
        || fail "the second key left lock '${lock_back:-none}', expected vertical (the cycle)"
    ctl screenshot "$SHOT_DIR/option-lock-write.png" \
        && echo "  screenshot: $SHOT_DIR/option-lock-write.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 28b: the match key cycles the stick's match option =="
    # MATCH's declaration order is EXACT, SIMILAR (the default), ANY: from
    # similar one press reads any, a second exact.
    option_stick constructionstick:match '"similar"'
    match_before=$(held_match)
    echo "  match before the key: '${match_before:-none}'"
    [ "$match_before" = similar ] \
        || fail "the held stick carries match '${match_before:-none}', expected similar"
    ctl key m tap
    ctl wait 6
    match_after=$(held_match)
    echo "  match after the key: '${match_after:-none}'"
    [ "$match_after" = any ] \
        || fail "the match key left '${match_after:-none}', expected any (the option write)"
    ctl key m tap
    ctl wait 6
    match_back=$(held_match)
    echo "  match after a second key: '${match_back:-none}'"
    [ "$match_back" = exact ] \
        || fail "the second match key left '${match_back:-none}', expected exact (the cycle)"

    echo "== phase 28c: the replace key toggles the stick's replace option =="
    # OptionBoolean: the key sets the negation (replace defaults on).
    option_stick constructionstick:replace true
    replace_before=$(held_flag constructionstick:replace)
    echo "  replace before the key: '${replace_before:-none}'"
    [ "$replace_before" = 1 ] \
        || fail "the held stick carries replace '${replace_before:-none}', expected 1"
    ctl key r tap
    ctl wait 6
    replace_after=$(held_flag constructionstick:replace)
    echo "  replace after the key: '${replace_after:-none}'"
    [ "$replace_after" = 0 ] \
        || fail "the replace key left '${replace_after:-none}', expected 0 (the option write)"

    echo "== phase 28d: the random key toggles the stick's random option =="
    # OptionBoolean: random defaults off.
    option_stick constructionstick:random false
    random_before=$(held_flag constructionstick:random)
    echo "  random before the key: '${random_before:-none}'"
    [ "$random_before" = 0 ] \
        || fail "the held stick carries random '${random_before:-none}', expected 0"
    ctl key v tap
    ctl wait 6
    random_after=$(held_flag constructionstick:random)
    echo "  random after the key: '${random_after:-none}'"
    [ "$random_after" = 1 ] \
        || fail "the random key left '${random_after:-none}', expected 1 (the option write)"

    echo "== phase 29: the upgrade key rotates the stick's active upgrade =="
    # Upstream KeybindHandler's change_upgrade: StickUpgradesSelectable.next()
    # moves the selection on, which changes the action the next click runs. The
    # port's upgrades component is an ordered list whose first entry is active
    # (action_of), so the key rotates it; the server writes the list from the
    # authoritative stack, as the other option keys do.
    place_player
    rebuild_wall minecraft:stone
    # A three-block wall: the copper stick's destruction limit removes exactly
    # these three, so the wall count proves which action ran.
    ctl fill -2 100 0 2 102 0 minecraft:air >/dev/null
    ctl setblock 0 100 0 minecraft:stone >/dev/null
    ctl setblock 0 101 0 minecraft:stone >/dev/null
    ctl setblock 0 102 0 minecraft:stone >/dev/null
    ctl wait 2
    option_stick constructionstick:upgrades '["constructionstick:angel","constructionstick:destruction"]' constructionstick:copper_stick
    # The supply lets the angel action place if the rotation did not happen:
    # the far-cell assertion below is then a real differential, not an empty one.
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    upgrades_before=$(held_upgrades)
    echo "  upgrades before the key: '${upgrades_before:-none}'"
    [ "$upgrades_before" = "constructionstick:angel,constructionstick:destruction" ] \
        || fail "the held stick carries upgrades '${upgrades_before:-none}', expected angel,destruction"
    ctl key u tap
    ctl wait 6
    upgrades_after=$(held_upgrades)
    echo "  upgrades after the key: '${upgrades_after:-none}'"
    [ "${upgrades_after%%,*}" = "$EXPECT_UPGRADE_FIRST" ] \
        || fail "the key left upgrades '${upgrades_after:-none}' first, expected $EXPECT_UPGRADE_FIRST (the option write)"
    wall_before=$(wall_stone)
    far_before=$(block_id 0 101 -1)
    echo "  rotated stick: wall stone $wall_before; far cell before the click: $far_before"
    click_wall
    wall_after=$(wall_stone)
    far_after=$(block_id 0 101 -1)
    echo "  rotated stick: wall stone $wall_before -> $wall_after; far cell $far_before -> $far_after"
    [ $((wall_before - wall_after)) -eq 3 ] \
        || fail "the rotated click removed $((wall_before - wall_after)) wall block(s), expected 3 (the destruction action)"
    [ "$far_after" = "minecraft:air" ] \
        || fail "the rotated click left $far_after in the far cell, expected air (not the angel action)"
    ctl screenshot "$SHOT_DIR/option-upgrade-write.png" \
        && echo "  screenshot: $SHOT_DIR/option-upgrade-write.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 30: the undo key reverts the last job =="
    # Upstream UndoHistory keeps the last operations per player and the undo
    # restores the previous job; the port records each job's cells in a saved
    # player attachment, and the undo key sends the action over the option
    # payload channel. The click places a 3-block plane; the undo must take it
    # back and return the 3 stone items.
    place_player
    rebuild minecraft:stone
    plane_before=$(plane_stone)
    stone_before=$(count_item minecraft:stone)
    click_wall
    plane_after=$(plane_stone)
    stone_after=$(count_item minecraft:stone)
    echo "  undo phase: plane stone $plane_before -> $plane_after; stone $stone_before -> $stone_after"
    [ $((plane_after - plane_before)) -eq 3 ] \
        || fail "the undo phase placed $((plane_after - plane_before)) blocks, expected 3"
    [ $((stone_before - stone_after)) -eq 3 ] \
        || fail "the undo phase paid $((stone_before - stone_after)) stone, expected 3"
    ctl key z tap
    ctl wait 6
    plane_undone=$(plane_stone)
    stone_undone=$(count_item minecraft:stone)
    echo "  after the undo key: plane stone $plane_undone; stone $stone_undone"
    [ $((plane_undone - plane_before)) -eq "$EXPECT_UNDO_PLANE" ] \
        || fail "the undo key left $((plane_undone - plane_before)) plane block(s), expected $EXPECT_UNDO_PLANE (the undo)"
    [ "$stone_undone" -eq "$stone_before" ] \
        || fail "the undo key left $stone_undone stone, expected $stone_before (3 returned)"
    ctl screenshot "$SHOT_DIR/undo-key.png" \
        && echo "  screenshot: $SHOT_DIR/undo-key.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 31: the undo key restores a destruction job and returns no item =="
    # Upstream DestroySnapshot.canRestore/restore puts the destroyed block back
    # and its getRequiredItems is empty, so the undo restores the wall and pays
    # nothing. The copper tier's destruction limit removes exactly the 3-block
    # wall; the undo must put it back and leave the stone inventory unchanged.
    place_player
    rebuild_wall minecraft:stone
    ctl fill -2 100 0 2 102 0 minecraft:air >/dev/null
    ctl setblock 0 100 0 minecraft:stone >/dev/null
    ctl setblock 0 101 0 minecraft:stone >/dev/null
    ctl setblock 0 102 0 minecraft:stone >/dev/null
    ctl wait 2
    option_stick constructionstick:upgrades '["constructionstick:destruction"]' constructionstick:copper_stick
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    wall_before=$(wall_stone)
    stone_before=$(count_item minecraft:stone)
    click_wall
    wall_destroyed=$(wall_stone)
    stone_destroyed=$(count_item minecraft:stone)
    echo "  destruction phase: wall stone $wall_before -> $wall_destroyed; stone $stone_before -> $stone_destroyed"
    [ "$wall_before" -eq 3 ] \
        || fail "the destruction phase starts with $wall_before wall block(s), expected 3"
    [ "$wall_destroyed" -eq 0 ] \
        || fail "the destruction click left $wall_destroyed wall block(s), expected 0"
    [ "$stone_destroyed" -eq "$stone_before" ] \
        || fail "the destruction click paid stone: $stone_before -> $stone_destroyed"
    ctl key z tap
    ctl wait 6
    wall_undone=$(wall_stone)
    stone_undone=$(count_item minecraft:stone)
    clicked_undone=$(block_id 0 101 0)
    echo "  after the undo key: wall stone $wall_undone; clicked cell: $clicked_undone; stone $stone_undone"
    [ "$wall_undone" -eq "$EXPECT_UNDO_WALL" ] \
        || fail "the undo key left $wall_undone wall block(s), expected $EXPECT_UNDO_WALL (the destruction undo)"
    [ "$clicked_undone" = "minecraft:stone" ] \
        || fail "the undo key left $clicked_undone in the clicked cell, expected minecraft:stone"
    [ "$stone_undone" -eq "$stone_before" ] \
        || fail "the undo key returned stone: $stone_before -> $stone_undone (destroyed blocks are voided, not paid)"
    ctl screenshot "$SHOT_DIR/undo-destruction.png" \
        && echo "  screenshot: $SHOT_DIR/undo-destruction.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 32: the undo guard keeps a cell it cannot restore =="
    # DestroySnapshot.canRestore refuses a cell that is no longer empty or
    # replaceable (and one with a colliding entity): the other cells of the job
    # still restore, the blocked one stays in the history for a later undo.
    place_player
    rebuild_wall minecraft:stone
    ctl fill -2 100 0 2 102 0 minecraft:air >/dev/null
    ctl setblock 0 100 0 minecraft:stone >/dev/null
    ctl setblock 0 101 0 minecraft:stone >/dev/null
    ctl setblock 0 102 0 minecraft:stone >/dev/null
    ctl wait 2
    option_stick constructionstick:upgrades '["constructionstick:destruction"]' constructionstick:copper_stick
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    wall_before=$(wall_stone)
    click_wall
    wall_destroyed=$(wall_stone)
    echo "  guard phase: wall stone $wall_before -> $wall_destroyed"
    [ "$wall_before" -eq 3 ] \
        || fail "the guard phase starts with $wall_before wall block(s), expected 3"
    [ "$wall_destroyed" -eq 0 ] \
        || fail "the destruction click left $wall_destroyed wall block(s), expected 0"
    # The player's block in the middle cell: the undo must not overwrite it.
    ctl setblock 0 101 0 minecraft:dirt >/dev/null
    ctl wait 2
    ctl key z tap
    ctl wait 6
    wall_guarded=$(wall_stone)
    cell_guarded=$(block_id 0 101 0)
    echo "  after the guarded undo: wall stone $wall_guarded; blocked cell: $cell_guarded"
    [ "$wall_guarded" -eq "$EXPECT_UNDO_GUARD" ] \
        || fail "the guarded undo restored $wall_guarded wall block(s), expected $EXPECT_UNDO_GUARD"
    [ "$cell_guarded" = "minecraft:dirt" ] \
        || fail "the guarded undo overwrote the player's block: $cell_guarded, expected minecraft:dirt"
    # The entry still holds the blocked cell: clear it and undo again.
    ctl setblock 0 101 0 minecraft:air >/dev/null
    ctl wait 2
    ctl key z tap
    ctl wait 6
    wall_finished=$(wall_stone)
    echo "  after clearing the cell and a second undo: wall stone $wall_finished"
    [ "$wall_finished" -eq 3 ] \
        || fail "the second undo left $wall_finished wall block(s), expected 3 (the entry kept the blocked cell)"
    ctl screenshot "$SHOT_DIR/undo-guard.png" \
        && echo "  screenshot: $SHOT_DIR/undo-guard.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 33: the undo guard keeps a cell holding a colliding entity =="
    # DestroySnapshot.canRestore also refuses a cell whose block would collide
    # with a living entity (StickUtil.entitiesCollidingWithBlock). The wall is a
    # horizontal row so the cow's 1.4-high body overlaps exactly the middle
    # cell; the other two restore, the cow's cell stays air, and the entry
    # keeps that cell for a later undo.
    place_player
    rebuild_wall minecraft:stone
    ctl fill -2 100 0 2 102 0 minecraft:air >/dev/null
    ctl setblock -1 101 0 minecraft:stone >/dev/null
    ctl setblock 0 101 0 minecraft:stone >/dev/null
    ctl setblock 1 101 0 minecraft:stone >/dev/null
    ctl wait 2
    option_stick constructionstick:upgrades '["constructionstick:destruction"]' constructionstick:copper_stick
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    wall_before=$(wall_stone)
    click_wall
    wall_destroyed=$(wall_stone)
    echo "  entity guard phase: wall stone $wall_before -> $wall_destroyed"
    [ "$wall_before" -eq 3 ] \
        || fail "the entity guard phase starts with $wall_before wall block(s), expected 3"
    [ "$wall_destroyed" -eq 0 ] \
        || fail "the destruction click left $wall_destroyed wall block(s), expected 0"
    # A frozen cow in the middle cell: NoAI keeps it in place and its body
    # overlaps the block the undo would put back there.
    ctl command "summon minecraft:cow 0.5 101 0.5 {NoAI:1b}" >/dev/null
    ctl wait 4
    cows_before=$(ctl entities 12 cow | jq '[.entities[]? | select(.type == "minecraft:cow")] | length')
    echo "  cows in the blocked cell: $cows_before"
    [ "$cows_before" -ge 1 ] || fail "the obstructing cow is not there ($cows_before cows)"
    [ "$(block_id 0 101 0)" = "minecraft:air" ] || fail "the cow's cell is not air before the undo"
    ctl key z tap
    ctl wait 6
    wall_guarded=$(wall_stone)
    cell_guarded=$(block_id 0 101 0)
    cows_after=$(ctl entities 12 cow | jq '[.entities[]? | select(.type == "minecraft:cow")] | length')
    echo "  after the entity-guarded undo: wall stone $wall_guarded; blocked cell: $cell_guarded; cows: $cows_after"
    [ "$wall_guarded" -eq "$EXPECT_UNDO_GUARD_ENT" ] \
        || fail "the entity-guarded undo restored $wall_guarded wall block(s), expected $EXPECT_UNDO_GUARD_ENT"
    [ "$cell_guarded" = "minecraft:air" ] \
        || fail "the entity-guarded undo filled the cow's cell: $cell_guarded, expected minecraft:air"
    [ "$cows_after" -ge 1 ] || fail "the cow vanished during the undo ($cows_after cows)"
    ctl screenshot "$SHOT_DIR/undo-guard-entity.png" \
        && echo "  screenshot: $SHOT_DIR/undo-guard-entity.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"
    # The entry still holds the cow's cell: move the cow out and undo again.
    # (`kill` is not enough: a dying cow's body stays in the cell for its death
    # animation and would still obstruct the restore.)
    ctl command "tp @e[type=minecraft:cow] 0 150 20" >/dev/null
    ctl wait 2
    ctl key z tap
    ctl wait 6
    wall_finished=$(wall_stone)
    echo "  after moving the cow out and a second undo: wall stone $wall_finished"
    [ "$wall_finished" -eq 3 ] \
        || fail "the second undo left $wall_finished wall block(s), expected 3 (the entry kept the cow's cell)"

    echo "== phase 34: a creative player's undo bypasses the guard =="
    # DestroySnapshot.canRestore short-circuits for a creative player after
    # `mayInteract`: the cell's content and the entities colliding with the
    # restored block are ignored (upstream `if (player.isCreative()) return
    # true;`). Both obstructed cells must come back as stone, so the wall
    # reads 3 again where a survival undo restores only the clear cell (1).
    place_player
    rebuild_wall minecraft:stone
    ctl fill -2 100 0 2 102 0 minecraft:air >/dev/null
    ctl setblock -1 101 0 minecraft:stone >/dev/null
    ctl setblock 0 101 0 minecraft:stone >/dev/null
    ctl setblock 1 101 0 minecraft:stone >/dev/null
    ctl wait 2
    option_stick constructionstick:upgrades '["constructionstick:destruction"]' constructionstick:copper_stick
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 3
    creative_mode=$(ctl status | jq -r '.creative')
    echo "  creative: $creative_mode"
    [ "$creative_mode" = true ] || fail "the player is not in creative ($creative_mode)"
    wall_before=$(wall_stone)
    click_wall
    wall_destroyed=$(wall_stone)
    echo "  creative guard phase: wall stone $wall_before -> $wall_destroyed"
    [ "$wall_before" -eq 3 ] \
        || fail "the creative guard phase starts with $wall_before wall block(s), expected 3"
    [ "$wall_destroyed" -eq 0 ] \
        || fail "the destruction click left $wall_destroyed wall block(s), expected 0"
    # One destroyed cell gets the player's block, another a frozen cow: a
    # survival undo refuses both, a creative one ignores them.
    ctl setblock -1 101 0 minecraft:dirt >/dev/null
    ctl command "summon minecraft:cow 1.5 101 0.5 {NoAI:1b}" >/dev/null
    ctl wait 4
    cows_before=$(ctl entities 12 cow | jq '[.entities[]? | select(.type == "minecraft:cow")] | length')
    echo "  cows in the blocked cell: $cows_before; dirt cell: $(block_id -1 101 0)"
    [ "$cows_before" -ge 1 ] || fail "the obstructing cow is not there ($cows_before cows)"
    [ "$(block_id -1 101 0)" = "minecraft:dirt" ] || fail "the dirt cell is not dirt before the undo"
    [ "$(block_id 1 101 0)" = "minecraft:air" ] || fail "the cow's cell is not air before the undo"
    ctl key z tap
    ctl wait 6
    wall_guarded=$(wall_stone)
    dirt_cell=$(block_id -1 101 0)
    cow_cell=$(block_id 1 101 0)
    cows_after=$(ctl entities 12 cow | jq '[.entities[]? | select(.type == "minecraft:cow")] | length')
    echo "  after the creative undo: wall stone $wall_guarded; dirt cell: $dirt_cell; cow cell: $cow_cell; cows: $cows_after"
    [ "$wall_guarded" -eq "$EXPECT_UNDO_GUARD_CREATIVE" ] \
        || fail "the creative undo restored $wall_guarded wall block(s), expected $EXPECT_UNDO_GUARD_CREATIVE (a creative player bypasses the guard)"
    [ "$dirt_cell" = "minecraft:stone" ] \
        || fail "the creative undo left $dirt_cell in the player's cell, expected minecraft:stone"
    [ "$cow_cell" = "minecraft:stone" ] \
        || fail "the creative undo left $cow_cell in the cow's cell, expected minecraft:stone"
    [ "$cows_after" -ge 1 ] || fail "the cow vanished during the creative undo ($cows_after cows)"
    ctl screenshot "$SHOT_DIR/undo-guard-creative.png" \
        && echo "  screenshot: $SHOT_DIR/undo-guard-creative.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 3

    echo "== phase 35: the undo's mayInteract refusal at the world border =="
    # DestroySnapshot.canRestore asks `mayInteract` before the creative
    # short-circuit, so a cell outside the world border is refused even for a
    # creative player: the other cells restore, the outside cell stays air and
    # the history entry keeps it for a later undo.
    place_player
    rebuild_wall minecraft:stone
    ctl fill -2 100 0 2 102 0 minecraft:air >/dev/null
    ctl setblock -1 101 0 minecraft:stone >/dev/null
    ctl setblock 0 101 0 minecraft:stone >/dev/null
    ctl setblock 1 101 0 minecraft:stone >/dev/null
    ctl wait 2
    option_stick constructionstick:upgrades '["constructionstick:destruction"]' constructionstick:copper_stick
    ctl give minecraft:stone 64 >/dev/null
    ctl wait 2
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 3
    creative_mode=$(ctl status | jq -r '.creative')
    echo "  creative: $creative_mode"
    [ "$creative_mode" = true ] || fail "the player is not in creative ($creative_mode)"
    wall_before=$(wall_stone)
    click_wall
    wall_destroyed=$(wall_stone)
    echo "  border guard phase: wall stone $wall_before -> $wall_destroyed"
    [ "$wall_before" -eq 3 ] \
        || fail "the border guard phase starts with $wall_before wall block(s), expected 3"
    [ "$wall_destroyed" -eq 0 ] \
        || fail "the destruction click left $wall_destroyed wall block(s), expected 0"
    # The border x [-0.5, 2.5]: the x=-1 cell's corner is outside, x=0 and x=1
    # are inside; z [-0.4, 2.6] keeps the wall (z=0) and the player (z=2.5)
    # inside. Without the border the creative undo restores all three.
    ctl command "worldborder center 1 1.1" >/dev/null
    ctl command "worldborder set 3" >/dev/null
    ctl wait 4
    border=$(ctl command "worldborder get" | jq -r '.chat[0] // ""')
    echo "  border: $border"
    case "$border" in
        *3*) ;;
        *) fail "the world border was not narrowed: $border" ;;
    esac
    ctl key z tap
    ctl wait 6
    wall_guarded=$(wall_stone)
    cell_outside=$(block_id -1 101 0)
    echo "  after the border-guarded undo: wall stone $wall_guarded; outside cell: $cell_outside"
    [ "$wall_guarded" -eq "$EXPECT_UNDO_GUARD_BORDER" ] \
        || fail "the border-guarded undo restored $wall_guarded wall block(s), expected $EXPECT_UNDO_GUARD_BORDER (mayInteract refuses before the creative bypass)"
    [ "$cell_outside" = "minecraft:air" ] \
        || fail "the border-guarded undo filled the outside cell: $cell_outside, expected minecraft:air"
    ctl screenshot "$SHOT_DIR/undo-guard-border.png" \
        && echo "  screenshot: $SHOT_DIR/undo-guard-border.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"
    # The entry still holds the refused cell: widen the border and undo again.
    ctl command "worldborder set 59999968" >/dev/null
    ctl command "worldborder center 0 0" >/dev/null
    ctl wait 4
    ctl key z tap
    ctl wait 6
    wall_finished=$(wall_stone)
    echo "  after widening the border and a second undo: wall stone $wall_finished"
    [ "$wall_finished" -eq 3 ] \
        || fail "the second undo left $wall_finished wall block(s), expected 3 (the entry kept the outside cell)"
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 3

    echo "== phase 36: the angel air path refuses a player falling past ten blocks (the fall guard) =="
    # Upstream ActionAngel.getSnapshotsFromAir refuses the air path while a
    # survival player has fallen more than 10 blocks (unless AngelFalling):
    # the port reads `Entity.fallDistance` at this pin. The box
    # around the click is fixed and asserted empty instead of one cell: the
    # exact cell is recomputed from a position that keeps moving, so a
    # single-cell check could miss a placement made a few ticks later.
    write_config '[misc]
AngelFalling = false'
    rebuild_wall minecraft:stone
    place_player_air
    creative=$(ctl status | jq -r '.creative')
    echo "  creative: $creative"
    [ "$creative" = false ] \
        || fail "the player is creative ($creative): the fall guard never refuses a creative player"
    option_stick constructionstick:upgrades '["constructionstick:angel"]'
    ctl command "item replace entity @s weapon.offhand with minecraft:stone 3" >/dev/null
    ctl wait 3
    box_before=$(box_blocks -4 101 1 5 170 8)
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    damage_before=$(held_damage)
    health_before=$(ctl state | jq -r '.player.health')
    echo "  health before the fall: $health_before"
    [ "$box_before" -eq 0 ] || fail "the fall box already holds $box_before block(s) before the click"
    [ "$off_before" -eq 3 ] || fail "the off hand holds $off_before stone before the falling click, expected 3"
    # Start high enough that the click is processed while the player is still
    # far above the platform: the previous 115 start broke the poll at a drop
    # of 12 with less than 2 blocks left, so the player landed (fallDistance
    # reset to 0) before the server handled the use (run 51450673328). The
    # landing damage stays survivable: a sixty-block fall killed the player
    # before the next phase (run 50775855425).
    ctl command "tp @s 0 130 3" >/dev/null
    ctl wait 2
    fall_from=$(ctl state | jq -r '.player.position[1]')
    dropped=$(python3 -c 'import sys; print(int(float(sys.argv[1]) - float(sys.argv[2])))' 130 "$fall_from")
    [ "$dropped" -le 1 ] || fail "the teleport did not take: the player reads y=$fall_from, expected 130"
    fall_y=$fall_from
    fall_ground=true
    for _ in $(seq 1 120); do
        state=$(ctl state)
        fall_y=$(printf '%s' "$state" | jq -r '.player.position[1]')
        fall_ground=$(printf '%s' "$state" | jq -r '.player.on_ground')
        dropped=$(python3 -c 'import sys; print(int(float(sys.argv[1]) - float(sys.argv[2])))' "$fall_from" "$fall_y")
        # A block past ten for margin: fallDistance and the position drop can
        # differ by a fraction, and the guard refuses strictly more than ten.
        if [ "$dropped" -ge 12 ]; then break; fi
    done
    echo "  falling: y $fall_from -> $fall_y (dropped $dropped blocks); on_ground=$fall_ground"
    [ "$fall_ground" = false ] \
        || fail "the player is on the ground, so the fall guard cannot be exercised"
    [ "$dropped" -ge 12 ] \
        || fail "the player dropped only $dropped blocks; the scenario must pass upstream's ten-block refusal threshold"
    [ "$dropped" -le 20 ] \
        || fail "the player dropped $dropped blocks; the click must happen while the fall is survivable after the teleport"
    remaining=$(python3 -c 'import sys; print(int(float(sys.argv[1])) - 100)' "$fall_y")
    echo "  fall height left above the platform at the click: $remaining block(s); fallDistance is past 10"
    [ "$remaining" -ge 8 ] \
        || fail "only $remaining blocks above the platform at the click; the fall guard cannot be exercised before landing"
    ctl use-item
    # Cut the fall short the moment the click is away; the landing damage is
    # then at most the few blocks left, and the health check proves survival.
    ctl command "tp @s 0 100 3" >/dev/null
    ctl wait 10
    box_after=$(box_blocks -4 101 1 5 170 8)
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    damage_after=$(held_damage)
    health_after=$(ctl state | jq -r '.player.health // 0')
    echo "  falling angel click: placed $((box_after - box_before)) block(s); off hand stone $off_before -> $off_after; damage ${damage_before:-none} -> ${damage_after:-none}; health $health_before -> $health_after"
    python3 -c 'import sys; sys.exit(0 if float(sys.argv[1]) > 0 else 1)' "$health_after" \
        || fail "the fall killed the player (health $health_after)"
    [ $((box_after - box_before)) -eq "$EXPECT_FALL_PLACED" ] \
        || fail "the falling angel click placed $((box_after - box_before)) block(s), expected $EXPECT_FALL_PLACED (the fall guard)"
    [ "$off_after" -eq "$off_before" ] \
        || fail "the falling angel click paid stone: $off_before -> $off_after"
    [ "${damage_after:-none}" = "${damage_before:-none}" ] \
        || fail "the falling angel click wore the stick: ${damage_before:-none} -> ${damage_after:-none}"

    echo "== phase 36b: the same click from the ground places at round(centre + look*2) =="
    place_player_air
    ctl command "item replace entity @s weapon.offhand with minecraft:stone 3" >/dev/null
    ctl wait 3
    cell=$(air_cell)
    read -r cx cy cz <<<"$cell"
    cell_before=$(block_id "$cx" "$cy" "$cz")
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    [ "$cell_before" = minecraft:air ] || fail "the air cell ($cell) is $cell_before before the click, expected air"
    [ "$off_before" -eq 3 ] || fail "the off hand holds $off_before stone before the ground click, expected 3"
    ctl use-item
    ctl wait 10
    cell_after=$(block_id "$cx" "$cy" "$cz")
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    damage=$(held_damage)
    echo "  ground angel click: cell $cell_before -> $cell_after; off hand stone $off_before -> $off_after; damage ${damage:-none}"
    [ "$cell_after" = minecraft:stone ] \
        || fail "the ground angel click left $cell_after in the air cell ($cell), expected minecraft:stone"
    [ $((off_before - off_after)) -eq 1 ] \
        || fail "the ground angel click paid $((off_before - off_after)) off-hand stone, expected 1"
    [ "${damage:-}" = 1 ] \
        || fail "the ground angel click carries damage ${damage:-none}, expected 1"
    ctl screenshot "$SHOT_DIR/angel-fall-guard.png" \
        && echo "  screenshot: $SHOT_DIR/angel-fall-guard.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 36c: a short fall (under ten blocks) still places =="
    # The exact rule: `fallDistance > 10` refuses, so a player who has dropped
    # only a few blocks places normally - the old on_ground approximation
    # refused every airborne player. Start 15 blocks up (platform top at 100),
    # so the click at a drop of 1-4 stays airborne well above the platform.
    option_stick constructionstick:upgrades '["constructionstick:angel"]'
    ctl command "item replace entity @s weapon.offhand with minecraft:stone 3" >/dev/null
    ctl wait 3
    # Phase 36b placed its ground-click block inside this same box; clear it so
    # the short-fall assertion starts from an empty arena (run 51472643762
    # counted that stone as a pre-existing block and failed before the click).
    ctl fill -4 101 1 5 170 8 minecraft:air >/dev/null
    ctl wait 2
    box_before=$(box_blocks -4 101 1 5 170 8)
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    damage_before=$(held_damage)
    [ "$box_before" -eq 0 ] || fail "the short-fall box already holds $box_before block(s) before the click"
    [ "$off_before" -eq 3 ] || fail "the off hand holds $off_before stone before the short-fall click, expected 3"
    ctl command "tp @s 0 115 3" >/dev/null
    ctl wait 2
    short_from=$(ctl state | jq -r '.player.position[1]')
    short_y=$short_from
    short_ground=true
    dropped=0
    for _ in $(seq 1 60); do
        state=$(ctl state)
        short_y=$(printf '%s' "$state" | jq -r '.player.position[1]')
        short_ground=$(printf '%s' "$state" | jq -r '.player.on_ground')
        dropped=$(python3 -c 'import sys; print(int(float(sys.argv[1]) - float(sys.argv[2])))' "$short_from" "$short_y")
        if [ "$dropped" -ge 1 ]; then break; fi
    done
    echo "  short fall: y $short_from -> $short_y (dropped $dropped blocks); on_ground=$short_ground"
    [ "$short_ground" = false ] || fail "the player landed before the short-fall click, so the guard was not exercised"
    [ "$dropped" -ge 1 ] || fail "the teleport did not take: the player reads y=$short_y, expected below $short_from"
    [ "$dropped" -le 4 ] || fail "the short fall already dropped $dropped blocks; the click must stay well under ten"
    ctl use-item
    ctl command "tp @s 0 100 3" >/dev/null
    ctl wait 10
    box_after=$(box_blocks -4 101 1 5 170 8)
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    damage_after=$(held_damage)
    echo "  short-fall angel click: placed $((box_after - box_before)) block(s); off hand stone $off_before -> $off_after; damage ${damage_before:-none} -> ${damage_after:-none}"
    [ $((box_after - box_before)) -eq 1 ] \
        || fail "the short-fall angel click placed $((box_after - box_before)) block(s), expected 1 (a fall of at most ten blocks is allowed)"
    [ $((off_before - off_after)) -eq 1 ] \
        || fail "the short-fall angel click paid $((off_before - off_after)) off-hand stone, expected 1"
    [ "${damage_after:-none}" = 1 ] \
        || fail "the short-fall angel click carries damage ${damage_after:-none}, expected 1"

    echo "== phase 36d: AngelFalling = true lifts the fall guard in survival =="
    # Upstream ActionAngel.java:57: the guard is
    # `!player.isCreative() && !ConstructionConfig.ANGEL_FALLING.get() &&
    # player.fallDistance > 10`. Phase 36 proved the default (false) refusal in
    # survival; here the same survival falling click with the config lifted
    # must place one block, pay one off-hand stone and wear one damage.
    write_config '[misc]
AngelFalling = true'
    rebuild_wall minecraft:stone
    place_player_air
    creative=$(ctl status | jq -r '.creative')
    echo "  creative: $creative"
    [ "$creative" = false ] \
        || fail "the player is creative ($creative): the AngelFalling config bypass cannot be isolated"
    option_stick constructionstick:upgrades '["constructionstick:angel"]'
    ctl command "item replace entity @s weapon.offhand with minecraft:stone 3" >/dev/null
    ctl wait 3
    ctl fill -4 101 1 5 170 8 minecraft:air >/dev/null
    ctl wait 2
    box_before=$(box_blocks -4 101 1 5 170 8)
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    damage_before=$(held_damage)
    echo "  config file: $(tr '\n' ' ' < "$SCRATCH/game/config/constructionstick-common.toml")"
    [ "$box_before" -eq 0 ] || fail "the config-lift box already holds $box_before block(s) before the click"
    [ "$off_before" -eq 3 ] || fail "the off hand holds $off_before stone before the config-lift click, expected 3"
    ctl command "tp @s 0 130 3" >/dev/null
    ctl wait 2
    fall_from=$(ctl state | jq -r '.player.position[1]')
    dropped=$(python3 -c 'import sys; print(int(float(sys.argv[1]) - float(sys.argv[2])))' 130 "$fall_from")
    [ "$dropped" -le 1 ] || fail "the teleport did not take: the player reads y=$fall_from, expected 130"
    fall_y=$fall_from
    fall_ground=true
    for _ in $(seq 1 120); do
        state=$(ctl state)
        fall_y=$(printf '%s' "$state" | jq -r '.player.position[1]')
        fall_ground=$(printf '%s' "$state" | jq -r '.player.on_ground')
        dropped=$(python3 -c 'import sys; print(int(float(sys.argv[1]) - float(sys.argv[2])))' "$fall_from" "$fall_y")
        if [ "$dropped" -ge 12 ]; then break; fi
    done
    echo "  config-lift fall: y $fall_from -> $fall_y (dropped $dropped blocks); on_ground=$fall_ground"
    [ "$fall_ground" = false ] \
        || fail "the player is on the ground, so the AngelFalling config bypass was not exercised"
    [ "$dropped" -ge 12 ] \
        || fail "the player dropped only $dropped blocks; the config bypass must be tested past the ten-block threshold"
    [ "$dropped" -le 20 ] \
        || fail "the player dropped $dropped blocks; the click must happen while the fall is survivable"
    remaining=$(python3 -c 'import sys; print(int(float(sys.argv[1])) - 100)' "$fall_y")
    [ "$remaining" -ge 8 ] \
        || fail "only $remaining blocks above the platform at the config-lift click"
    ctl use-item
    ctl command "tp @s 0 100 3" >/dev/null
    ctl wait 10
    box_after=$(box_blocks -4 101 1 5 170 8)
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    damage_after=$(held_damage)
    health_after=$(ctl state | jq -r '.player.health // 0')
    echo "  config-lift falling angel click: placed $((box_after - box_before)) block(s); off hand stone $off_before -> $off_after; damage ${damage_before:-none} -> ${damage_after:-none}; health $health_after"
    python3 -c 'import sys; sys.exit(0 if float(sys.argv[1]) > 0 else 1)' "$health_after" \
        || fail "the fall killed the player (health $health_after)"
    [ $((box_after - box_before)) -eq "$EXPECT_CONFIG_FALL_PLACED" ] \
        || fail "the AngelFalling=true falling click placed $((box_after - box_before)) block(s), expected $EXPECT_CONFIG_FALL_PLACED (config lift)"
    [ $((off_before - off_after)) -eq "$EXPECT_CONFIG_FALL_PLACED" ] \
        || fail "the AngelFalling=true falling click paid $((off_before - off_after)) off-hand stone, expected $EXPECT_CONFIG_FALL_PLACED"
    if [ "$EXPECT_CONFIG_FALL_PLACED" -eq 1 ]; then
        [ "${damage_after:-none}" = 1 ] \
            || fail "the AngelFalling=true falling click carries damage ${damage_after:-none}, expected 1"
    else
        [ "${damage_after:-none}" = "${damage_before:-none}" ] \
            || fail "the AngelFalling=true falling click wore the stick: ${damage_before:-none} -> ${damage_after:-none}"
    fi
    ctl screenshot "$SHOT_DIR/angel-fall-config.png" \
        && echo "  screenshot: $SHOT_DIR/angel-fall-config.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 36e: creative bypasses the fall guard with AngelFalling = false =="
    # The other bypass branch: even with the config off, a creative player is
    # never refused by the fall guard. Upstream's creative path pays no item and
    # no durability (StickJob.doIt), so the off-hand stone and stick damage stay
    # unchanged while one block is placed.
    write_config '[misc]
AngelFalling = false'
    rebuild_wall minecraft:stone
    place_player_air
    option_stick constructionstick:upgrades '["constructionstick:angel"]'
    ctl command "item replace entity @s weapon.offhand with minecraft:stone 3" >/dev/null
    ctl wait 3
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 3
    creative=$(ctl status | jq -r '.creative')
    echo "  creative: $creative"
    [ "$creative" = true ] || fail "the player is not in creative ($creative)"
    ctl fill -4 101 1 5 170 8 minecraft:air >/dev/null
    ctl wait 2
    box_before=$(box_blocks -4 101 1 5 170 8)
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    damage_before=$(held_damage)
    echo "  config file: $(tr '\n' ' ' < "$SCRATCH/game/config/constructionstick-common.toml")"
    [ "$box_before" -eq 0 ] || fail "the creative-fall box already holds $box_before block(s) before the click"
    [ "$off_before" -eq 3 ] || fail "the off hand holds $off_before stone before the creative falling click, expected 3"
    ctl command "tp @s 0 130 3" >/dev/null
    ctl wait 2
    fall_from=$(ctl state | jq -r '.player.position[1]')
    dropped=$(python3 -c 'import sys; print(int(float(sys.argv[1]) - float(sys.argv[2])))' 130 "$fall_from")
    [ "$dropped" -le 1 ] || fail "the teleport did not take: the player reads y=$fall_from, expected 130"
    fall_y=$fall_from
    fall_ground=true
    for _ in $(seq 1 120); do
        state=$(ctl state)
        fall_y=$(printf '%s' "$state" | jq -r '.player.position[1]')
        fall_ground=$(printf '%s' "$state" | jq -r '.player.on_ground')
        dropped=$(python3 -c 'import sys; print(int(float(sys.argv[1]) - float(sys.argv[2])))' "$fall_from" "$fall_y")
        if [ "$dropped" -ge 12 ]; then break; fi
    done
    echo "  creative fall: y $fall_from -> $fall_y (dropped $dropped blocks); on_ground=$fall_ground"
    [ "$fall_ground" = false ] \
        || fail "the player is on the ground, so the creative fall bypass was not exercised"
    [ "$dropped" -ge 12 ] \
        || fail "the player dropped only $dropped blocks; the creative bypass must be tested past the ten-block threshold"
    [ "$dropped" -le 20 ] \
        || fail "the player dropped $dropped blocks; the click must happen while still high above the platform"
    remaining=$(python3 -c 'import sys; print(int(float(sys.argv[1])) - 100)' "$fall_y")
    [ "$remaining" -ge 8 ] \
        || fail "only $remaining blocks above the platform at the creative-fall click"
    ctl use-item
    ctl command "tp @s 0 100 3" >/dev/null
    ctl wait 10
    box_after=$(box_blocks -4 101 1 5 170 8)
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    damage_after=$(held_damage)
    health_after=$(ctl state | jq -r '.player.health // 0')
    echo "  creative falling angel click: placed $((box_after - box_before)) block(s); off hand stone $off_before -> $off_after; damage ${damage_before:-none} -> ${damage_after:-none}; health $health_after"
    [ $((box_after - box_before)) -eq 1 ] \
        || fail "the creative falling angel click placed $((box_after - box_before)) block(s), expected 1 (creative bypass)"
    [ "$off_after" -eq "$off_before" ] \
        || fail "the creative falling angel click paid $((off_before - off_after)) off-hand stone, expected 0 (creative pays nothing)"
    [ "${damage_after:-none}" = "${damage_before:-none}" ] \
        || fail "the creative falling angel click wore the stick: ${damage_before:-none} -> ${damage_after:-none}"
    ctl screenshot "$SHOT_DIR/angel-fall-creative.png" \
        && echo "  screenshot: $SHOT_DIR/angel-fall-creative.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 3

    echo "== phase 37: direction=player keeps vanilla's getStateForPlacement orientation =="
    # PlaceSnapshot: player mode keeps the state vanilla's BlockPlaceContext
    # gives each cell (item.getBlock().getStateForPlacement(ctx)) instead of the
    # clicked state. The centre clicked stair faces south while the player looks
    # north at it, so the clicked-state base (the pre-slice behaviour) and the
    # vanilla answer differ at every cell.
    place_player
    rebuild_stair_wall
    ctl setblock 0 101 0 "minecraft:oak_stairs[facing=south]" >/dev/null
    ctl wait 2
    option_stick constructionstick:direction '"player"'
    ctl give minecraft:oak_stairs 64 >/dev/null || fail "cannot give the stair supply for phase 37"
    ctl wait 3
    click_wall
    for cell in "0 101 1" "1 101 1" "-1 101 1"; do
        # shellcheck disable=SC2086
        state=$(block_state $cell)
        echo "  player stick: $cell $state"
        case "$state" in
            *"facing=$EXPECT_PLAYER_FACING"*) ;;
            *) fail "the player-direction stick placed $state at $cell, expected facing=$EXPECT_PLAYER_FACING (vanilla getStateForPlacement)" ;;
        esac
    done
    readout=$(last_lines)
    echo "  last readout: $(printf '%s' "$readout" | tr '\n' '|')"
    printf '%s\n' "$readout" | grep -q 'placement=minecraft:oak_stairs\[facing=north' \
        || fail "the last readout does not report the placement state facing=north: $readout"

    echo "== phase 38: a cell that cannot survive is refused (can_survive) =="
    # PlaceSnapshot: !blockState.canSurvive(level, pos) -> null. The off hand
    # holds the torch source; under a ceiling the plane cells have air below
    # them, so a standing torch cannot survive there and nothing is placed. The
    # floor differential below is the same click with a support: 3 torches.
    place_player
    rebuild_wall minecraft:stone
    ctl give constructionstick:wooden_stick 1 >/dev/null || fail "cannot give the stick for phase 38"
    ctl wait 2
    ctl select constructionstick:wooden_stick >/dev/null || fail "cannot select the stick for phase 38"
    ctl wait 2
    ctl fill -2 103 -2 2 103 2 minecraft:stone >/dev/null
    ctl command "item replace entity @s weapon.offhand with minecraft:torch 64" >/dev/null
    ctl wait 3
    ctl look-at-block 0 103 2 down || fail "cannot aim at the ceiling's bottom face"
    ctl wait 2
    ceiling_before=$(box_blocks -2 102 1 2 102 3)
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    [ "$off_before" -eq 64 ] || fail "the off hand holds $off_before torches before the click, expected 64"
    ctl use-item
    ctl wait 10
    ceiling_after=$(box_blocks -2 102 1 2 102 3)
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    readout=$(last_lines)
    echo "  ceiling click: placed $((ceiling_after - ceiling_before)) torch block(s); off hand torch $off_before -> $off_after"
    echo "  last readout: $(printf '%s' "$readout" | tr '\n' '|')"
    [ $((ceiling_after - ceiling_before)) -eq 0 ] \
        || fail "the unsupported click placed $((ceiling_after - ceiling_before)) torch block(s), expected 0 (canSurvive)"
    [ "$off_after" -eq "$off_before" ] \
        || fail "the unsupported click paid torches: $off_before -> $off_after"
    printf '%s\n' "$readout" | grep -q 'survive=false' \
        || fail "the last readout does not report survive=false: $readout"
    if printf '%s\n' "$readout" | grep -q 'survive=true'; then
        fail "a ceiling cell reported survive=true: $readout"
    fi
    # The differential: the same click on the floor's top face has a support
    # under every cell, so the torches survive and are placed.
    ctl command "tp @s 0 100 5" >/dev/null
    ctl wait 2
    ctl look-at-block 0 99 2 up || fail "cannot aim at the floor's top face"
    ctl wait 2
    floor_before=$(box_blocks -2 100 1 2 100 3)
    off_before=$(ctl inventory | jq -r '.offhand.count // 0')
    ctl use-item
    ctl wait 10
    floor_after=$(box_blocks -2 100 1 2 100 3)
    off_after=$(ctl inventory | jq -r '.offhand.count // 0')
    echo "  floor click: placed $((floor_after - floor_before)) torch block(s); off hand torch $off_before -> $off_after"
    [ $((floor_after - floor_before)) -eq 3 ] \
        || fail "the supported click placed $((floor_after - floor_before)) torch block(s), expected 3 (the canSurvive differential)"
    [ $((off_before - off_after)) -eq 3 ] \
        || fail "the supported click paid $((off_before - off_after)) torches, expected 3"
    readout=$(last_lines)
    printf '%s\n' "$readout" | grep -q 'survive=true' \
        || fail "the floor readout does not report survive=true: $readout"
    ctl screenshot "$SHOT_DIR/orientation-survival.png" \
        && echo "  screenshot: $SHOT_DIR/orientation-survival.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"

    echo "== phase 39: the angel air path builds vanilla's placement state =="
    # ActionAngel.getSnapshotsFromAir builds its snapshot from the air click's
    # BlockHitResult (ItemStick.use's miss at the player), so getStateForPlacement
    # runs there too: a stair's facing is the player's horizontal direction, not
    # the source's default state (oak_stairs ships facing=east). Two looks with
    # the same stick, source and position prove the facing follows the look.
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill -6 100 -6 6 104 6 minecraft:air >/dev/null
    # A clear ray corridor at eye height both ways, so a horizontal look misses.
    ctl fill -2 101 -24 2 102 24 minecraft:air >/dev/null
    ctl command "tp @s 0.25 100 3.25" >/dev/null
    ctl wait 3
    [ "$(ctl state | jq -r '.player.on_ground')" = true ] \
        || fail "the player is not on the ground, so the angel's fall guard would refuse the air use"
    option_stick constructionstick:upgrades '["constructionstick:angel"]'
    ctl command "item replace entity @s weapon.offhand with minecraft:oak_stairs 3" >/dev/null
    ctl wait 3
    air_state_click north 180 "$EXPECT_AIR_FACING"
    air_state_click south 0 south
    ctl screenshot "$SHOT_DIR/angel-air-state.png" \
        && echo "  screenshot: $SHOT_DIR/angel-air-state.png" \
        || echo "  screenshot unavailable (ctl screenshot failed; no visual claim)"
fi

ctl quit >/dev/null 2>&1 || true
trap - EXIT
sleep 1
rm -rf "$SCRATCH" || true
if [ "$COUNTERFACTUAL" = 1 ]; then
    echo "PASS (counterfactual, plain minecraft:stick): 0 blocks placed, 0 stone consumed"
else
    echo "PASS: the wooden stick filled 3 blocks in the clicked face's plane and consumed 3 stone; the stairs carried the clicked facing=north; a replaceable snow cell was filled; a world border at x=-2..2 refused every cell outside it; all ten carried recipes crafted with their ingredients consumed; the stick is one per stack, carried damage 3 after three blocks and broke on its 59th use after one more; a cow standing in a plane cell kept that cell air while the fill went around it; with no stone in the main inventory the off hand paid for all 3 blocks; dirt in the off hand overrode the stone wall as the source (placed 3 dirt with the main inventory empty and with 64 stone stocked, main stone untouched), and with no source anywhere nothing placed; a dirt wall was paid from grass_block items placing grass_block (similar supply), the plane grew over grass_block support, and cobblestone paid nothing for stone; a non_placable-tagged block (bedrock via a world data pack) placed and paid nothing while an unblocked off-hand source still placed on its wall; a match=exact stick drew no similar supply and grew over no similar support where the plain stick did both, a lock=vertical stick filled only the vertical column, and a lock that disallows the face placed nothing; the default stick filled a snow layer while a replace=false stick left it, placed nothing and paid nothing, yet still filled an air plane; a random stick drew its supply from the hotbar's block items, placing the held dirt on a stone wall where the plain stick placed nothing; a stick carrying the destruction upgrade removed 3 wall blocks with no supply, paying no item, dropping no item entity and wearing 3 damage while the same stick without the upgrade left the wall whole; and an angel stick clicked on the wall's south face placed one block on the far (north) side, paying one stone and wearing one damage, while the plain stick filled the south plane and left the far cell air; and a replacement stick swapped 3 wall blocks for the off-hand dirt (clicked cell dirt, no front plane, 3 dirt paid, 3 stone dropped, damage 3) while the plain stick with the same off hand built in front and left the wall whole; and an angel stick right-clicked into the air placed one block at round(playerCentre + look*2), paid one off-hand stone and wore one damage, while the plain stick placed nothing in the air; and a stick put through a real smithing table with template_angel and a feather came out carrying constructionstick:upgrades=[\"constructionstick:angel\"] (read back from the stack) and then placed the angel action's far cell, while the same table without the template produced no result and an already-upgraded stick was refused in the base slot; and a battery stick with 200 energy filled 3 blocks, drained 30 energy and kept its damage while a 20-energy stick placed only 2; and an unbreakable stick filled 3 blocks, paid 3 stone and carried no damage while a nearly spent one (damage 58) still placed 3 and kept its damage; and a config file was read: with the default config a cobblestone-only inventory paid nothing for a stone wall, a custom SimilarBlocks group made the same click place and pay 3 cobblestone, a limit = 5 tier override placed 5 blocks and a MaxRange = 1 override placed only the 3x3 within one block (9, not 15); and the block-entity list filtered sources: a random stick drew a chest source, placing and paying 3 chests under the default config, while BEList = [\"minecraft\"] blocked the same source (0 placed, 0 paid); and the direction option chose the placed orientation per cell: the target stick copied each supporting stair's facing (east at the east support, west at the west) while the player stick kept the clicked facing=north; and a bundle in the inventory supplied the stick: the click placed 3 blocks from its contents and a second click on a fresh plane placed nothing once it was drained; and a shulker box's container component supplied the stick the same way: 3 blocks placed from its 3 stone and a second click on a fresh plane added nothing once it was drained; and a stick job played the first placed block's place sound once (the ctl status heard map counted it) while a plain stick click played none; and the option keys cycled the held stick's components: lock nolock -> horizontal -> vertical, match similar -> any -> exact, replace 1 -> 0 and random 0 -> 1; and the upgrade key rotated the stick's upgrade list from angel,destruction to destruction,angel, after which one click removed the whole three-block wall and left the angel far cell air; and the undo key reverted a 3-block placement to air and returned its 3 stone items; and the undo key restored a 3-block destruction (wall stone 3 -> 0 -> 3, the clicked cell stone again) without returning an item; and the undo's guard left a cell the player had occupied unrestored (2 of the wall's 3 blocks restored, the player's block kept) while the history entry held the blocked cell for a second undo that restored it; and the undo's guard left the cell of a colliding cow air (2 of the wall's 3 blocks restored, the cow still there) while the entry kept it for a second undo that restored the third after the cow was gone; and a creative player's undo bypassed the guard, restoring all 3 wall blocks over the player's dirt block and a colliding cow; and an undo at the world border refused exactly the cell outside it even for a creative player (2 of the wall's 3 blocks restored, the outside cell air) while the entry kept it for a second undo after the border widened that restored the third; and every one of the 25 smithing upgrade recipes (5 stick tiers x 5 templates) applied in a real smithing table with the result slot's id and the constructionstick:upgrades component asserted, after which each template's smithed stick ran its action: destruction removed the 3-block wall, battery placed 3 blocks from the base's inherited 200 energy (drained to 170, no damage), replacement swapped the clicked cell for the off-hand dirt, unbreakable placed 3 blocks at damage 58 without wearing, and angel placed the far cell without filling the clicked plane; and a falling player's angel air click placed nothing, paid nothing and wore nothing (the fall guard, the exact host fallDistance > 10 rule) while the same click from the ground placed one block at round(centre + look*2), paid one stone and wore one damage, and a short fall (under ten blocks) clicked while airborne still placed one block, paid one stone and wore one damage (the old on_ground approximation refused every airborne player); and the angel air path built vanilla's placement state from the air click: a stair clicked into the air looking north was placed facing=north and one looking south facing=south (the stair source's default state is facing=east), with the readout naming the same placement state; and both bypass branches of the exact fall guard were proven in game: with [misc] AngelFalling = true a survival player falling past ten blocks placed one block, paid one off-hand stone and wore one damage, while with AngelFalling = false a creative player falling past ten blocks placed one block and paid no item and no damage"
fi
echo "EXIT:0"
