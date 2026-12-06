// HEAD (cancellable) on `game::closest_space_nudge`, the `LocalPlayer.aiStep` "move towards closest space" nudge.
// A phantomized Phantom standing inside a wall would otherwise be pushed back to the free side by 0.1 every tick,
// which cancels the passage the collide hooks allow. Suppressing only that nudge leaves the player inside the wall;
// the explicit sneaking condition still governs falling through floors.
fn origins_legacy_phasing_nudge() -> std::ops::ControlFlow<[Option<f64>; 2]> {
    use horizon_core::noise::port_origins_legacy_core as oc;

    let Some(origin) = oc::state::host_origin() else {
        return std::ops::ControlFlow::Continue(());
    };
    if oc::phasing_active(Some(&origin), oc::host_is_phantomized(), false, false) {
        std::ops::ControlFlow::Break([None, None])
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
