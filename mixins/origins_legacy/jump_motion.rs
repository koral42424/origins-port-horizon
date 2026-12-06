// The window's own player's jump strength (MotionWorld's LivingMotionWorld::jump_strength, which a ground jump turns
// into its vertical velocity): a sprinting Feline's jump is half again as high (sprint_jump). Hooked here rather than
// at `jump_from_ground`, whose body uses `?` and so cannot be rewritten by horizon-mixins. This is the owner of a
// single player world and the host of a hosted one: a guest's jump is the server's `player_jump` hook.
fn origins_legacy_jump_motion(this: &mut MotionWorld<'_, '_, '_>) -> std::ops::ControlFlow<Result<f64>> {
    use horizon_core::noise::port_origins_legacy_core as oc;
    let Some(origin) = oc::state::host_origin() else {
        return std::ops::ControlFlow::Continue(());
    };
    let Some(factor) = oc::sprint_jump_factor(&origin, this.player.sprinting) else {
        return std::ops::ControlFlow::Continue(());
    };
    // The strength the original body would read; if it is unavailable, let the original report the error.
    match this.player.attribute("minecraft:jump_strength") {
        Ok(strength) => std::ops::ControlFlow::Break(Ok(strength * factor)),
        Err(_) => std::ops::ControlFlow::Continue(()),
    }
}
