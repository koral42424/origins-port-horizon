// HEAD on `horizon_client_render::fog::FogState::water_vision` (a custom hook: a raw target).
// Stands in for the Java @Inject(HEAD) on LocalPlayer.getWaterVision (WaterVisibilityMixin):
//
// | if (OriginsPowerTypes.WATER_VISION.isActive(this)) {
// |    info.setReturnValue(1.0F);
// | }
//
// Merling's `water_vision` (night vision strength 1 while submerged). The fog is the window's own, so the origin
// asked is the window's player's (`host_origin`).
fn origins_legacy_get_underwater_visibility(this: &FogState, eye_in_water: bool) -> std::ops::ControlFlow<f32> {
    use horizon_core::noise::port_origins_legacy_core as oc;
    let _ = &this;
    if eye_in_water {
        if let Some(origin) = oc::state::host_origin() {
            if oc::has_power(&origin, "water_vision") {
                return std::ops::ControlFlow::Break(1.0);
            }
        }
    }
    std::ops::ControlFlow::Continue(())
}
