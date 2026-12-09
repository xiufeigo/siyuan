#!/usr/bin/env bash
# 为 siyuan-rune-android 打 APK。不使用 Gradle。
# 用法: scripts/android-apk.sh [--release] [--abi arm64-v8a|x86_64]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ABI="x86_64"
PROFILE="debug"

while [ "$#" -gt 0 ]; do
	case "$1" in
		--abi)
			shift
			ABI="$1"
			;;
		--release)
			PROFILE="release"
			;;
		--help|-h)
			sed -n '2,3p' "$0"
			exit 0
			;;
		*)
			echo "unknown argument: $1" >&2
			exit 2
			;;
	esac
	shift
done

case "$ABI" in
	arm64-v8a) TARGET="aarch64-linux-android" ;;
	x86_64) TARGET="x86_64-linux-android" ;;
	*)
		echo "unsupported ABI: $ABI" >&2
		exit 2
		;;
esac

REV="$(python3 "$ROOT/scripts/check_pins.py" --print-rev)"
SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [ -z "$SDK" ] || [ ! -d "$SDK" ]; then
	echo "ANDROID_HOME is not set" >&2
	exit 1
fi

NDK="${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_HOME:-}}"
if [ -z "$NDK" ] && [ -d "$SDK/ndk" ]; then
	NDK="$(ls -1d "$SDK"/ndk/* 2>/dev/null | sort -V | tail -n 1)"
fi
if [ -z "$NDK" ] || [ ! -d "$NDK" ]; then
	echo "Android NDK not found" >&2
	exit 1
fi

PLATFORM_DIR="$(ls -1d "$SDK"/platforms/android-* 2>/dev/null | sort -V | tail -n 1)"
BUILD_TOOLS="$(ls -1d "$SDK"/build-tools/* 2>/dev/null | sort -V | tail -n 1)"
ANDROID_JAR="$PLATFORM_DIR/android.jar"
tool_path() {
	local candidate
	for candidate in "$1" "$1.exe" "$1.bat"; do
		if [ -f "$candidate" ]; then
			printf '%s\n' "$candidate"
			return
		fi
	done
	return 1
}
AAPT2="$(tool_path "$BUILD_TOOLS/aapt2")" || AAPT2=""
D8="$(tool_path "$BUILD_TOOLS/d8")" || D8=""
ZIPALIGN="$(tool_path "$BUILD_TOOLS/zipalign")" || ZIPALIGN=""
APKSIGNER="$(tool_path "$BUILD_TOOLS/apksigner")" || APKSIGNER=""
if [ ! -f "$ANDROID_JAR" ] || [ -z "$AAPT2" ] || [ -z "$D8" ] || [ -z "$ZIPALIGN" ] || [ -z "$APKSIGNER" ]; then
	echo "Android SDK platform or build-tools missing under $SDK" >&2
	exit 1
fi

case "$(uname -s)" in
	Linux) PREBUILT="linux-x86_64"; CC_EXT="" ;;
	Darwin) PREBUILT="darwin-x86_64"; CC_EXT="" ;;
	MINGW*|MSYS*|CYGWIN*) PREBUILT="windows-x86_64"; CC_EXT=".cmd" ;;
	*)
		echo "unsupported host: $(uname -s)" >&2
		exit 1
		;;
esac

NDK_BIN="$NDK/toolchains/llvm/prebuilt/$PREBUILT/bin"
# 与清单 minSdkVersion 26 对齐。选最高的 clang 会把 ELF 的 API 记成 35。
CC_PATH="$NDK_BIN/${TARGET}26-clang$CC_EXT"
AR_PATH="$NDK_BIN/llvm-ar"
CC_PATH="$(tool_path "$CC_PATH")" || CC_PATH=""
AR_PATH="$(tool_path "$AR_PATH")" || AR_PATH=""
if [ -z "$CC_PATH" ] || [ -z "$AR_PATH" ]; then
	echo "NDK clang not found for $TARGET" >&2
	exit 1
fi

TARGET_ENV="${TARGET//-/_}"
TARGET_UPPER="$(printf '%s' "$TARGET_ENV" | tr '[:lower:]' '[:upper:]')"
export "CC_${TARGET_ENV}=$CC_PATH"
export "AR_${TARGET_ENV}=$AR_PATH"
export "CARGO_TARGET_${TARGET_UPPER}_LINKER=$CC_PATH"

PKG="siyuan-rune-android"
LIB_STEM="${PKG//-/_}"
echo "Building $PKG ($TARGET, $PROFILE, rev $REV)..."
if [ "$PROFILE" = "release" ]; then
	cargo build --manifest-path "$ROOT/Cargo.toml" --target "$TARGET" -p "$PKG" --release
else
	cargo build --manifest-path "$ROOT/Cargo.toml" --target "$TARGET" -p "$PKG"
fi

SO_PATH="$ROOT/target/$TARGET/$PROFILE/lib${LIB_STEM}.so"
if [ ! -f "$SO_PATH" ]; then
	echo "missing $SO_PATH" >&2
	exit 1
fi
LLVM_NM="$(tool_path "$NDK_BIN/llvm-nm")" || LLVM_NM=""
if [ -z "$LLVM_NM" ]; then
	echo "NDK llvm-nm not found" >&2
	exit 1
fi
"$LLVM_NM" -D --defined-only "$SO_PATH" | grep -q 'JNI_OnLoad'

HOST="$ROOT/target/rune-android-host/$REV"
mkdir -p "$HOST"
BASE="https://raw.githubusercontent.com/xiufeigo/rune/$REV/crates/rune/android/src/main/java/dev/rune"
for file in RuneActivity.kt RuneClipboard.kt RuneClipboardProvider.kt RuneInputConnection.kt RuneSelectionOverlay.kt RuneView.kt; do
	if [ ! -s "$HOST/$file" ]; then
		curl -fsSL "$BASE/$file" -o "$HOST/$file"
	fi
done

OUT="$ROOT/target/android/$PKG/$ABI"
rm -rf "$OUT"
mkdir -p "$OUT/dex" "$OUT/apk/lib/$ABI"

echo "Compiling Kotlin host..."
kotlinc -cp "$ANDROID_JAR" -jvm-target 11 -d "$OUT/classes.jar" "$HOST"/*.kt

KOTLINC_BIN="$(command -v kotlinc)"
KOTLIN_HOME="$(cd "$(dirname "$KOTLINC_BIN")/.." && pwd)"
KOTLIN_STDLIB=""
if [ -f "$KOTLIN_HOME/lib/kotlin-stdlib.jar" ]; then
	KOTLIN_STDLIB="$KOTLIN_HOME/lib/kotlin-stdlib.jar"
elif [ -f "$KOTLIN_HOME/libexec/lib/kotlin-stdlib.jar" ]; then
	KOTLIN_STDLIB="$KOTLIN_HOME/libexec/lib/kotlin-stdlib.jar"
fi

D8_INPUTS=("$OUT/classes.jar")
if [ -n "$KOTLIN_STDLIB" ]; then
	D8_INPUTS+=("$KOTLIN_STDLIB")
fi
"$D8" --lib "$ANDROID_JAR" --min-api 26 --output "$OUT/dex" "${D8_INPUTS[@]}"
if [ -e "$OUT/dex/classes2.dex" ]; then
	echo "d8 emitted classes2.dex and this script only packages classes.dex" >&2
	exit 1
fi

echo "Packaging APK..."
"$AAPT2" link -I "$ANDROID_JAR" --manifest "$ROOT/android/AndroidManifest.xml" -o "$OUT/unaligned.apk"
cp "$OUT/dex/classes.dex" "$OUT/apk/classes.dex"
cp "$SO_PATH" "$OUT/apk/lib/$ABI/lib${LIB_STEM}.so"
if command -v zip >/dev/null 2>&1; then
	(cd "$OUT/apk" && zip -q -r "$OUT/unaligned.apk" classes.dex "lib/$ABI/lib${LIB_STEM}.so")
else
	python3 -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1], "a").write(sys.argv[2], sys.argv[3])' \
		"$OUT/unaligned.apk" "$OUT/apk/classes.dex" classes.dex
	python3 -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1], "a").write(sys.argv[2], sys.argv[3])' \
		"$OUT/unaligned.apk" "$OUT/apk/lib/$ABI/lib${LIB_STEM}.so" "lib/$ABI/lib${LIB_STEM}.so"
fi
"$ZIPALIGN" -f -p 4 "$OUT/unaligned.apk" "$OUT/aligned.apk"

KEYSTORE="$ROOT/target/android/debug.keystore"
if [ ! -f "$KEYSTORE" ]; then
	keytool -genkeypair -noprompt -keystore "$KEYSTORE" -storepass android -keypass android \
		-alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
		-dname "CN=SiYuan Rune Debug,O=SiYuan,C=CN" >/dev/null 2>&1
fi
VERSION="$(tr -d '[:space:]' < "$ROOT/VERSION")"
if [ "$PROFILE" = "release" ]; then
	APK="$OUT/siyuan-rune-${VERSION}-${ABI}.apk"
else
	APK="$OUT/${PKG}-${ABI}.apk"
fi
"$APKSIGNER" sign --ks "$KEYSTORE" --ks-pass pass:android --key-pass pass:android \
	--out "$APK" "$OUT/aligned.apk"
echo "Built APK: $APK"
