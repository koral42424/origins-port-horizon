# Horizon patches for Origins: Legacy

Changes to Horizon itself that the mod needs. Apply to a Horizon checkout with `git apply`, or skip them if your
Horizon already has the same fix.

## 0001-attribute-command-reaches-guests.patch

`/attribute` handled the host's own player and mobs, and answered `commands.attribute.failed.entity` for every
other player, so the attribute powers (fragile, nine_lives, natural_armor, tailwind, extra_reach) did nothing for
the guests of a hosted world or a dedicated server. The patch runs the player's own branch under `for_player`
(the guest's state swapped in), the way `/effect` does. 12 lines added to
`crates/horizon-client/src/game/commands/world_cmds.rs`, none removed.

Upstream has a pull request that does the same through `for_player`: horizon-rust/horizon #11709 ("Route attribute
commands through the selected guest body"). If it is merged in your checkout, `cmd_attribute` already routes
`Target::Guest` and you do not need this patch.

Not compiled or tested. Whether a guest's client takes the synced modifiers (speed, reach) has not been checked in a
real two-player session.

## 0003-throw-ender-pearl-helper.patch

A new helper, `native_throw_ender_pearl(speed, divergence)` (API 360 in the API-359 snapshot it was written against): it throws an
ender pearl as the player in place, with the pearl item's own code (eyes, view direction, the thrower's movement, sound, arm
swing) but **no item used and no cooldown**. `throw_item` could not be used for that: it takes the held item away. For
Enderian `throw_ender_pearl`; the mod keeps its own 1.5 second cooldown.

Files touched (41 lines added, 1 changed): `creatures.rs` (the method, beside `throw_item`), `native_hooks.rs` (`NATIVE_HOOKS_API`
359 to 360), `native-hooks.json` (the helper's entry), `docs/native-mods.md` (the "API 360 adds ..." paragraph and a bullet).

Checked: it applies with `patch -p1` **on its own** to the pristine files of the API-359 snapshot and gives a valid catalog.
**Not compiled and not run.** On a newer Horizon (this bundle pins API 415) take the next free API number and expect the
line numbers to move; `creatures.rs` must still have `throw_item` with the same helpers (`eye_position`, `known_player_movement`,
`add_projectile`, `swing_arm`).

The only caller is `pearl.rs` (module `port_origins_legacy_pearl`). **No longer needed:** `pearl.rs` now throws the pearl
itself, with the same code, so the bundle builds on stock Horizon. The patch is kept as a reference for a mod that would
rather have the helper in Horizon's source.
