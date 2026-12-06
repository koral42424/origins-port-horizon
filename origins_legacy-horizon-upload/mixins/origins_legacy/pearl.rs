// Throws the Enderian's ender pearl (throw_ender_pearl). The throw is made here, in the mod, not through a
// helper added to Horizon's source, so the bundle builds on stock Horizon: `throw_item`'s throw of a pearl —
// from the eyes along the view, with the thrower's own movement added, the throw sound and the arm swing — but
// with no item used and no cooldown (the mod keeps its own 1.5 second one). The pearl is the ordinary one: it
// teleports the thrower where it lands and hurts them for it.
//
// A window cannot put an entity into the integrated server's level: a pearl added only there is gone at the
// next snapshot, before it can land. The window computes the shot for the sound, arm swing and queued server
// shot, but does not add a local projectile: only `throw_at`'s server pearl is visible, so no ghost sprite is
// left on the ground after it lands.

use horizon_core::noise::port_origins_legacy_core as oc;

/// Throws an ender pearl as the player in place, with no item used. False with no player.
pub fn throw(game: &mut crate::game::Game<'_>, speed: f32, divergence: f32) -> bool {
    use horizon_core::random::RandomSource as _;

    let Some(eye) = game.eye_position() else {
        return false;
    };
    let Some(p) = game.player.as_ref() else {
        return false;
    };
    let on_ground = p.ground.on_ground;
    let velocity = game.known_player_movement();
    let start = horizon_core::geometry::Vec3::new(eye[0], eye[1] - 0.1, eye[2]);
    let mut pearl = horizon_client::projectiles::Projectile::new(
        horizon_client::projectiles::ProjectileKind::EnderPearl,
        start,
        Some(horizon_client::mobs::Who::Player),
    );
    pearl.shoot_from_rotation(
        game.pitch,
        game.yaw,
        0.0,
        speed,
        divergence,
        velocity,
        on_ground,
    );
    if game.native_window() {
        oc::state::queue_owner_pearl(
            [start.x, start.y, start.z],
            [pearl.velocity.x, pearl.velocity.y, pearl.velocity.z],
        );
    }
    let pitch = 0.4 / (game.world.random.next_float() * 0.4 + 0.8);
    game.audio.play(
        "minecraft:entity.ender_pearl.throw",
        Some(eye),
        0.5,
        pitch,
    );
    game.swing_arm();
    true
}

/// The server's half: spawn the pearl the window queued, with the same start and velocity. Its owner is the
/// player, so landing teleports them and costs five points of magic damage as vanilla's pearl does.
///
/// On the integrated server the owner is a guest of the hub, not `Game.player` (which is `None` there). The guest
/// connection is put on the pearl as its shooter: Horizon runs guest-owned hits with that player's state swapped
/// in, which is what teleports and hurts them. Pearls are not player-vs-player projectiles, so the connection does
/// not make the tick treat the owner as an enemy; it only names whose hit this is when the pearl lands.
pub fn throw_at(game: &mut crate::game::Game<'_>, start: [f64; 3], velocity: [f64; 3]) -> bool {
    let owner = crate::game::port_origins_legacy_game::hub_owner(game);
    let guest = owner.and_then(|uuid| {
        game.lan.as_ref().and_then(|host| {
            host.hub
                .guests
                .iter()
                .find(|g| g.uuid == uuid && host.hub.here(g))
                .map(|g| g.conn)
        })
    });
    let mut pearl = horizon_client::projectiles::Projectile::new(
        horizon_client::projectiles::ProjectileKind::EnderPearl,
        horizon_core::geometry::Vec3::new(start[0], start[1], start[2]),
        Some(horizon_client::mobs::Who::Player),
    );
    pearl.guest = guest;
    if let Some(uuid) = owner {
        pearl.owner_uuid = Some(horizon_client::lan::playerdata::uuid_ints(uuid));
    }
    pearl.velocity = horizon_core::geometry::Vec3::new(velocity[0], velocity[1], velocity[2]);
    pearl.previous = pearl.position;
    pearl.has_been_shot = true;
    game.add_projectile(pearl);
    true
}
