// HEAD (cancellable) on `MotionWorld::climbable` (a custom hook: a raw target; `Player.onClimbable`). Arachnid's
// `climbing` (`origins:climbing`): with the toggle on and a wall run into, the player is on a ladder: it climbs by
// pressing into the wall, holds by sneaking, and falls no damage. The window's own player: `host_origin`.
fn origins_legacy_climbable(this: &mut MotionWorld<'_, '_, '_>) -> std::ops::ControlFlow<Result<bool>> {
    use horizon_core::noise::port_origins_legacy_core as oc;
    if this.player.flying {
        return std::ops::ControlFlow::Continue(());
    }
    let Some(origin) = oc::state::host_origin() else {
        return std::ops::ControlFlow::Continue(());
    };
    if oc::wall_climbing(
        &origin,
        oc::state::climb_enabled(),
        this.player.collision.horizontal,
    ) {
        this.player.on_climbable = true;
        std::ops::ControlFlow::Break(Ok(true))
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
