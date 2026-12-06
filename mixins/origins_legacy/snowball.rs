// HEAD on `Game::projectile_hit`: Blazeborn's `damage_from_snowballs` (a snowball does 3 more).
// A snowball on a mob has its own branch (a blaze takes 3 there); a snowball on a player does no damage,
// so it never reaches the damage hooks (`incoming_damage` sees nothing), and the hit itself has to add the
// 3. Both a host victim and a guest victim run through here: the guest hit path calls this as the guest,
// so `game.player` is the victim. A mob's snowball names the shooter as the cause; a player's is named by
// the guest hit path's `projectile_attacker`.
fn origins_legacy_snowball(
    game: &mut crate::game::Game<'_>,
    p: &horizon_client::projectiles::Projectile,
    hit: horizon_client::projectiles::Hit,
) {
    use horizon_client::{
        mobs::Who,
        projectiles::{Hit, ProjectileKind},
    };
    use horizon_core::noise::port_origins_legacy_core as oc;
    if game.native_window() || p.kind != ProjectileKind::Snowball {
        return;
    }
    let Hit::Entity {
        who: Who::Player,
        at,
    } = hit
    else {
        return;
    };
    // The victim's origin: by their entity id when it is bound, else the acting guest's uuid, else the
    // owner's record (a single player world with no LAN player in the hub).
    let origin = game
        .player
        .as_ref()
        .map(|player| i64::from(player.entity_id))
        .and_then(oc::state::origin_of_entity)
        .or_else(|| match game.lan_acting_uuid {
            Some(uuid) => oc::state::cached(uuid).flatten(),
            None => oc::state::host_origin(),
        });
    let Some(origin) = origin else {
        return;
    };
    let bonus = oc::snowball_damage_bonus(&origin, "minecraft:thrown", 0.0);
    if bonus > 0.0 {
        let cause = match p.owner {
            Some(Who::Mob(id)) => Some(id),
            _ => None,
        };
        game.mob_hits_player_caused(bonus, [at.x, at.y, at.z], "minecraft:thrown", cause);
    }
}
