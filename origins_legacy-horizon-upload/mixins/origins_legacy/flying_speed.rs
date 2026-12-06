// HEAD (cancellable) on `MotionWorld::flying_speed` (a custom hook: a raw target; `Player.getFlyingSpeed`). Avian's
// `like_air` (`origins:attribute_modify_transfer`, `modify_air_speed`): the movement speed attribute is added to the speed
// the body can add in the air, so the Avian steers in the air as on the ground. Creative flight keeps its own speed.
// The window's own player (single player's owner, or the host): `host_origin`.
fn origins_legacy_flying_speed(this: &mut MotionWorld<'_, '_, '_>) -> std::ops::ControlFlow<Result<f32>> {
    use horizon_core::noise::port_origins_legacy_core as oc;
    if this.player.flying {
        return std::ops::ControlFlow::Continue(());
    }
    let Some(origin) = oc::state::host_origin() else {
        return std::ops::ControlFlow::Continue(());
    };
    let air_speed = if this.player.sprinting { 0.025999999 } else { 0.02 };
    let Ok(movement_speed) = this.player.attribute("minecraft:movement_speed") else {
        return std::ops::ControlFlow::Continue(());
    };
    match oc::like_air_speed(&origin, air_speed, movement_speed as f32) {
        Some(speed) => std::ops::ControlFlow::Break(Ok(speed)),
        None => std::ops::ControlFlow::Continue(()),
    }
}
