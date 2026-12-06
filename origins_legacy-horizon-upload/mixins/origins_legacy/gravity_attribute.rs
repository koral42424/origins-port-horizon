// The window's own player's gravity (MotionWorld::gravity_attribute, which the travel code reads): a Merling in water
// has none, so they do not sink (like_water). The same limit as the other window-side hooks: `host_origin` is the
// window's, so the server's replay of a guest's movement uses the host's origin while a guest is on the world.
fn origins_legacy_gravity_attribute(this: &mut MotionWorld<'_, '_, '_>) -> std::ops::ControlFlow<Result<f64>> {
    use horizon_core::noise::port_origins_legacy_core as oc;
    let Some(origin) = oc::state::host_origin() else {
        return std::ops::ControlFlow::Continue(());
    };
    if oc::floats_in_water(&origin, this.player.fluids.was_touching_water) {
        std::ops::ControlFlow::Break(Ok(0.0))
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
