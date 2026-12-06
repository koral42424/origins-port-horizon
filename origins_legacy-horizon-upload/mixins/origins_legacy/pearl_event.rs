// HEAD on `Game::guest_projectile_hit`: the integrated server's host is a guest, so a pearl that lands as their
// hit goes through the guest path. That path sends the health change but no damage-event packet, which leaves the
// control tool's `hurt` event without a cause. Queue the cause for the window to name in its own event log.
fn origins_legacy_pearl_event(
    game: &mut crate::game::Game<'_>,
    conn: u32,
    p: &horizon_client::projectiles::Projectile,
    hit: horizon_client::projectiles::Hit,
) {
    use horizon_client::{mobs::Who, projectiles::{Hit, ProjectileKind}};
    use horizon_core::noise::port_origins_legacy_core as oc;
    if game.player.is_none()
        && p.kind == ProjectileKind::EnderPearl
        && p.owner == Some(Who::Player)
        && p.guest == Some(conn)
        && !matches!(hit, Hit::None)
    {
        oc::state::queue_damage_cause("minecraft:ender_pearl".to_owned());
    }
}
