//! Backend selection and compile-time capability queries.

/// Renderer selection for Lottie playback views.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Backend {
    /// Select the best available renderer compiled for the current target.
    #[default]
    Auto,
    /// Use the bundled Airbnb Lottie Android native renderer.
    AndroidNative,
    /// Reserved for the future Airbnb Lottie iOS/macOS Swift renderer.
    AppleNative,
    /// Reserved for a future cross-platform Rust/portable renderer.
    Portable,
    /// Reserved for a future browser/Web renderer.
    Web,
}

/// Capabilities exposed by a renderer backend on the current target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackendCapabilities {
    /// Whether this backend is compiled and selectable on the current target.
    pub available: bool,
    /// Whether parsed compositions can be cached by deterministic key.
    pub composition_cache: bool,
    /// Whether asynchronous background rendering updates are supported.
    pub async_updates: bool,
    /// Whether hardware-accelerated rendering mode can be selected.
    pub hardware_rendering: bool,
    /// Whether dynamic KeyPath overrides (color/opacity/stroke) are supported.
    pub keypath_overrides: bool,
    /// Whether composition markers can be inspected and played.
    pub markers: bool,
    /// Whether bounded frame/progress/marker segment playback is supported.
    pub segments: bool,
    /// Whether bundled platform asset loading is supported.
    pub assets: bool,
    /// Whether system reduced-motion policy is supported.
    pub reduced_motion: bool,
    /// Whether intrinsic composition size is reported back to NSH layout.
    pub intrinsic_size: bool,
    /// Short identifier of the renderer implementation.
    pub renderer_name: &'static str,
    /// Pinned upstream renderer version, if available.
    pub renderer_version: &'static str,
}

impl BackendCapabilities {
    const fn unavailable(renderer_name: &'static str) -> Self {
        Self {
            available: false,
            composition_cache: false,
            async_updates: false,
            hardware_rendering: false,
            keypath_overrides: false,
            markers: false,
            segments: false,
            assets: false,
            reduced_motion: false,
            intrinsic_size: false,
            renderer_name,
            renderer_version: "",
        }
    }

    #[cfg(all(feature = "android", target_os = "android"))]
    const fn android_native() -> Self {
        Self {
            available: true,
            composition_cache: true,
            async_updates: true,
            hardware_rendering: true,
            keypath_overrides: true,
            markers: true,
            segments: true,
            assets: true,
            reduced_motion: true,
            intrinsic_size: true,
            renderer_name: "airbnb-lottie-android",
            renderer_version: "6.7.1",
        }
    }
}

impl Backend {
    /// Reports compile-time availability, not whether the app registered the component.
    pub const fn is_available(self) -> bool {
        self.resolve().is_some()
    }

    /// Resolves `self` (including [`Backend::Auto`]) to a concrete available backend.
    pub const fn resolve(self) -> Option<Self> {
        match self {
            Self::Auto => {
                #[cfg(all(feature = "android", target_os = "android"))]
                {
                    Some(Self::AndroidNative)
                }
                #[cfg(not(all(feature = "android", target_os = "android")))]
                {
                    None
                }
            }
            Self::AndroidNative => {
                #[cfg(all(feature = "android", target_os = "android"))]
                {
                    Some(Self::AndroidNative)
                }
                #[cfg(not(all(feature = "android", target_os = "android")))]
                {
                    None
                }
            }
            Self::AppleNative | Self::Portable | Self::Web => None,
        }
    }

    /// Returns static capability metadata for this backend on the current target.
    pub const fn capabilities(self) -> BackendCapabilities {
        match self.resolve() {
            Some(Self::AndroidNative) => {
                #[cfg(all(feature = "android", target_os = "android"))]
                {
                    BackendCapabilities::android_native()
                }
                #[cfg(not(all(feature = "android", target_os = "android")))]
                {
                    BackendCapabilities::unavailable("airbnb-lottie-android")
                }
            }
            _ => match self {
                Self::Auto => BackendCapabilities::unavailable("none"),
                Self::AndroidNative => BackendCapabilities::unavailable("airbnb-lottie-android"),
                Self::AppleNative => BackendCapabilities::unavailable(apple_backend_name()),
                Self::Portable => BackendCapabilities::unavailable(portable_backend_name()),
                Self::Web => BackendCapabilities::unavailable("web"),
            },
        }
    }

    pub(crate) const fn component(self) -> Option<&'static str> {
        match self.resolve() {
            Some(Self::AndroidNative) => {
                #[cfg(all(feature = "android", target_os = "android"))]
                {
                    Some(nsh_lottie_android::COMPONENT)
                }
                #[cfg(not(all(feature = "android", target_os = "android")))]
                {
                    None
                }
            }
            _ => None,
        }
    }
}

const fn apple_backend_name() -> &'static str {
    #[cfg(all(feature = "apple", any(target_os = "ios", target_os = "macos")))]
    {
        nsh_lottie_apple::BACKEND_NAME
    }
    #[cfg(not(all(feature = "apple", any(target_os = "ios", target_os = "macos"))))]
    {
        "apple-native"
    }
}

const fn portable_backend_name() -> &'static str {
    #[cfg(feature = "portable")]
    {
        nsh_lottie_portable::BACKEND_NAME
    }
    #[cfg(not(feature = "portable"))]
    {
        "portable"
    }
}
