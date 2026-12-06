// HEAD on `horizon_client::motion::MotionWorld<'_, '_, '_>::make_stuck_in_block` (a custom hook: a raw target).
// Stands in for the Java @Inject(HEAD) on Player.makeStuckInBlock (NoCobwebSlowdownMixin.slowMovement):
//
// | if (OriginsPowerTypes.NO_COBWEB_SLOWDOWN.isActive(this) || OriginsPowerTypes.MASTER_OF_WEBS_NO_SLOWDOWN.isActive(this)) {
// |    info.cancel();
// | }
//
// Arachnid's `master_of_webs` has the `no_slowdown` part. The motion world is the window's own player's, so the
// origin asked is the window's player's (`host_origin`). Like the original, it cancels every kind of stuck
// (cobwebs, berry bushes, powder snow).
fn origins_legacy_slow_movement(this: &mut MotionWorld<'_, '_, '_>, multiplier: &Vec3) -> std::ops::ControlFlow<()> {
    use horizon_core::noise::port_origins_legacy_core as oc;
    let _ = (&this, &multiplier);
    match oc::state::host_origin() {
        Some(origin) if oc::has_power(&origin, "master_of_webs") => std::ops::ControlFlow::Break(()),
        _ => std::ops::ControlFlow::Continue(()),
    }
}
