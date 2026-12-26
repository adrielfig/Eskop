#!/bin/sh
# package.sh <package>   builds the app for phones and for the emulator
#
# Needs a JDK, ANDROID_HOME with a platform, the build tools and the NDK, and the key that signs the app:
# KEYSTORE and KEYSTORE_PASSWORD. Android only updates an app with one signed by the same key.
set -e
here=$(cd "$(dirname "$0")" && pwd)
package=$1
last() { ls -d "$ANDROID_HOME/$1"/* | sort -V | tail -1; }
platform=$(last platforms)/android.jar
tools=$(last build-tools)
clang=$(ls -d "$(last ndk)"/toolchains/llvm/prebuilt/*/bin)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../../Cargo.toml" | head -1)
code=$(echo "$version" | awk -F. '{ print $1 * 10000 + $2 * 100 + $3 }')
least=30
work=$(mktemp -d)

# On Windows, the tools of Android are scripts with another name.
[ "$OS" = Windows_NT ] && cmd=.cmd bat=.bat
for target in ${TARGETS:-aarch64-linux-android x86_64-linux-android}; do
  name=$(echo "$target" | tr a-z- A-Z_)
  export "CARGO_TARGET_${name}_LINKER=$clang/$target$least-clang$cmd"
  export "CC_$(echo "$target" | tr - _)=$clang/$target$least-clang$cmd"
  export "AR_$(echo "$target" | tr - _)=$clang/llvm-ar"
  export "RANLIB_$(echo "$target" | tr - _)=$clang/llvm-ranlib"
  cargo rustc --locked --release --lib --crate-type cdylib --target "$target"
  case $target in aarch64*) abi=arm64-v8a ;; *) abi=x86_64 ;; esac
  mkdir -p "$work/lib/$abi"
  cp "${CARGO_TARGET_DIR:-target}/$target/release/libeskop.so" "$work/lib/$abi"
done

"$tools/aapt2" compile --dir "$here/res" -o "$work/res.zip"
"$tools/aapt2" link "$work/res.zip" -I "$platform" --manifest "$here/AndroidManifest.xml" \
  --min-sdk-version $least --target-sdk-version 36 --version-name "$version" --version-code "$code" \
  --java "$work/java" -o "$work/app.apk"
javac --release 17 -cp "$platform" -d "$work/classes" $(find "$here/java" "$work/java" -name '*.java')
"$tools/d8$bat" --release --min-api $least --lib "$platform" --output "$work" \
  $(find "$work/classes" -name '*.class')
jar -uMf "$work/app.apk" -C "$work" classes.dex -C "$work" lib
"$tools/zipalign" -f -P 16 4 "$work/app.apk" "$work/aligned.apk"
"$tools/apksigner$bat" sign --ks "$KEYSTORE" --ks-pass env:KEYSTORE_PASSWORD --out "$package" "$work/aligned.apk"
rm -r "$work"
