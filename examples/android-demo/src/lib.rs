use nsh_core::prelude::*;

#[native_components(android)]
fn android_components(components: &nsh::Components) {
    nsh_lottie::register(components);
}

#[native_module("lottie-demo/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    view()
        .size_full()
        .items_center()
        .justify_center()
        .child(player())
}

#[cfg(target_os = "android")]
fn player() -> impl IntoElement {
    let controller = nsh_lottie::LottieController::new();
    nsh_lottie::lottie(include_str!("../assets/pulse.json"))
        .controller(controller)
        .looping(true)
        .repeat_mode(nsh_lottie::RepeatMode::Reverse)
        .scale_mode(nsh_lottie::ScaleMode::Contain)
        .render_mode(nsh_lottie::RenderMode::Automatic)
        .reduced_motion(nsh_lottie::ReducedMotionPolicy::RespectSystem)
        .accessibility_label("Pulsing red circle animation")
        .on_ready(|info| {
            eprintln!(
                "Lottie ready: {}ms @ {}fps ({}x{} dp)",
                info.duration_ms, info.frame_rate, info.width, info.height
            );
        })
        .on_typed_error(|err| eprintln!("Lottie demo error: {err}"))
        .view()
        .size(px(176.))
}

#[cfg(not(target_os = "android"))]
fn player() -> impl IntoElement {
    text("Run this example on Android.")
}
