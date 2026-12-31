#!/usr/bin/env bash
# Build the bundled player once. NSH uses the resulting dex directly.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
api="$sdk/platforms/android-36/android.jar"
r8="$sdk/build-tools/36.0.0/lib/d8.jar"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
get() {
    local file=${1##*/}
    if [[ -n ${LOTTIE_CACHE:-} && -f $LOTTIE_CACHE/$file ]]; then
        cp "$LOTTIE_CACHE/$file" .
    else
        curl -fsSLo "$file" "$1"
    fi
    echo "$2  $file" | sha256sum --check
}
central=https://repo.maven.apache.org/maven2
androidx=https://dl.google.com/dl/android/maven2/androidx
get "$central/com/airbnb/android/lottie/6.7.1/lottie-6.7.1.aar" 4423cb34732018f0ef7262fdf6c4ae0b5aaea0ec05f55c3eef7e90cb100f1da9
get "$central/com/squareup/okio/okio/1.17.6/okio-1.17.6.jar" 8e88b055523cc80613dfb844d598740e10ada62f4bd98304cdd140c5854cc3b6
get "$androidx/collection/collection/1.1.0/collection-1.1.0.jar" 632a0e5407461de774409352940e292a291037724207a787820c77daf7d33b72
get "$androidx/core/core/1.9.0/core-1.9.0.aar" 8bda3ee3a88887d54f6679fb6b6cd788629f73234ac91c8bbed924e721ec85b8
get "$androidx/annotation/annotation/1.3.0/annotation-1.3.0.jar" 97dc45afefe3a1e421da42b8b6e9f90491477c45fc6178203e3a5e8a05ee8553
unzip -p lottie-6.7.1.aar classes.jar > lottie.jar
unzip -p core-1.9.0.aar classes.jar > core.jar
mkdir classes dex
javac --release 11 -classpath "$api:lottie.jar:annotation-1.3.0.jar" -d classes "$here/LottiePlayer.java"
jar cf player.jar -C classes .
java -cp "$r8" com.android.tools.r8.R8 --release --min-api 26 --lib "$api" \
    --pg-conf "$here/rules.pro" --output dex player.jar lottie.jar core.jar \
    annotation-1.3.0.jar collection-1.1.0.jar okio-1.17.6.jar
install -m 644 dex/classes.dex "$here/lottie.dex"
