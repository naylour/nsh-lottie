# nsh-lottie-android

Android native view adapter for [`nsh-lottie`](https://crates.io/crates/nsh-lottie), backed by
Airbnb Lottie Android 6.7.1 via an R8-shrunk DEX (`android/lottie.dex`) and JNI bridge.

This crate is an internal workspace member of `nsh-lottie`. Applications should depend on
`nsh-lottie` with the `android` feature under `[target.'cfg(target_os = "android")'.dependencies]`.

## Bundled third-party software

`android/lottie.dex` packages `LottiePlayer.java` together with R8-shrunk Airbnb Lottie Android
6.7.1, Okio 1.17.6, AndroidX Collection 1.1.0, AndroidX Core 1.9.0, and AndroidX Annotation 1.3.0.
All bundled dependencies are repackaged into `com.naylour.nsh.lottie.internal` and licensed under
Apache 2.0; see `android/LICENSE-DEPENDENCIES.txt`. Use `android/rebuild.sh` to reproduce the DEX.

## License

Original adapter code is licensed under [MIT](LICENSE).
