// HEAD on `Items::correct_for_drops` (a custom hook: a raw target; `Tool.isCorrectForDrops`). Shulk's
// `strong_arms` (`origins:modify_harvest`, allow, on natural stone): any hand is right for natural stone, so it
// drops and breaks at the right-tool rate. Who digs was noted by the two `digger_scope` hooks.
fn origins_legacy_correct_for_drops(held: Option<&ItemStack>, block: &str) -> std::ops::ControlFlow<bool> {
    use horizon_core::noise::port_origins_legacy_core as oc;
    let _ = held;
    if oc::harvest_allowed(oc::state::strong_digger(), block) {
        std::ops::ControlFlow::Break(true)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
