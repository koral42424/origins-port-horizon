// HEAD (cancellable) on `Hub::collide`, the integrated server's check of a move reported by a player.
// The client's `EntityMoveWorld::collide` hook lets a phantomized Phantom walk through a wall, but without this
// the server calls the move "moved wrongly" and teleports them back. The same gate is used: the form must be on,
// the origin must have `phasing`, and a downward move needs sneaking. Obsidian and bedrock are kept solid by the
// client hook, which does not cancel a move whose swept box touches them.
fn origins_legacy_phasing_server(
    this: &Hub,
    i: usize,
    to: [f64; 3],
    ctx: &TickCtx,
) -> std::ops::ControlFlow<(bool, bool, bool)> {
    use horizon_core::noise::port_origins_legacy_core as oc;

    let Some(guest) = this.guests.get(i) else {
        return std::ops::ControlFlow::Continue(());
    };
    let uuid = guest.uuid;
    let origin = oc::state::cached(uuid).flatten();
    let form = oc::state::is_phantomized(uuid);
    let Some(origin) = origin else {
        return std::ops::ControlFlow::Continue(());
    };
    if !oc::has_power(&origin, "phasing") || !form {
        return std::ops::ControlFlow::Continue(());
    }
    let falling = to[1] < guest.position[1];
    let sneaking = guest.sneaking;
    if !oc::phasing_active(Some(&origin), form, falling, sneaking) {
        return std::ops::ControlFlow::Continue(());
    }
    let _ = ctx;
    // (moved wrongly, refused, stands on something): all false makes the move accepted as ordinary walking.
    std::ops::ControlFlow::Break((false, false, false))
}
