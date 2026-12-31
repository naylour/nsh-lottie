# Android demo

A standalone NSH Rust app with an original, self-contained Lottie animation:
a red circle grows and shrinks every two seconds. It depends only on the
library in this repository and NSH 0.12, not on Enso.

From this directory, with NSH 0.12, the Android SDK and an NDK configured:

```sh
nsh package --target android --abi arm64-v8a
```

This builds the APK without installing it. For a manual playback check on a
connected Android device, use `nsh run --target android`. The app explicitly
registers the Android component; its `nsh.json` does not list a DEX. NSH picks
that up from the library's Cargo metadata.

See [Android build and verification](../../docs/ANDROID-VALIDATION.md).
