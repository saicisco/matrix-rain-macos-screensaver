#!/bin/bash

# Build script for Matrix Rain macOS Screensaver
# This script compiles the screensaver bundle using swiftc

set -e

echo "Building Matrix Rain Screensaver..."

# Get the directory of this script
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

# Directories
MACOS_DIR="$SCRIPT_DIR"
SAVER_DIR="$MACOS_DIR/MatrixRainSaver"
FRAMEWORKS_DIR="$MACOS_DIR/Frameworks"
BUILD_DIR="$MACOS_DIR/build"
BUNDLE_DIR="$BUILD_DIR/MatrixRainSaver.saver"
CONTENTS_DIR="$BUNDLE_DIR/Contents"
MACOS_OUT_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"
FRAMEWORKS_OUT_DIR="$CONTENTS_DIR/Frameworks"

# Clean previous build
echo "Cleaning previous build..."
rm -rf "$BUILD_DIR"

# Create bundle structure
echo "Creating bundle structure..."
mkdir -p "$MACOS_OUT_DIR"
mkdir -p "$RESOURCES_DIR"
mkdir -p "$FRAMEWORKS_OUT_DIR"

# Copy Info.plist, filling in the Xcode build variables
echo "Copying Info.plist..."
sed -e 's/$(EXECUTABLE_NAME)/MatrixRainSaver/' \
    -e 's/$(PRODUCT_BUNDLE_IDENTIFIER)/com.matrixrain.MatrixRainSaver/' \
    -e 's/$(PRODUCT_NAME)/MatrixRainSaver/' \
    "$SAVER_DIR/Info.plist" > "$CONTENTS_DIR/Info.plist"

# Build the Rust library for this Mac unless a prebuilt one is provided
if [ ! -f "$FRAMEWORKS_DIR/libmatrix_rain_core.dylib" ]; then
    echo "Building Rust library..."
    (cd "$PROJECT_ROOT" && cargo build --release --features ffi --lib)
    RUST_DYLIB="$PROJECT_ROOT/target/release/libmatrix_rain_core.dylib"
else
    RUST_DYLIB="$FRAMEWORKS_DIR/libmatrix_rain_core.dylib"
fi

# Copy Rust library
echo "Copying Rust library..."
cp "$RUST_DYLIB" "$FRAMEWORKS_OUT_DIR/"

# Update library install name
echo "Updating library install name..."
install_name_tool -id "@rpath/libmatrix_rain_core.dylib" "$FRAMEWORKS_OUT_DIR/libmatrix_rain_core.dylib"

# Compile Swift files
echo "Compiling Swift files..."
swiftc \
    -target "${TARGET_ARCH:-$(uname -m)}-apple-macos11.0" \
    -emit-library \
    -o "$MACOS_OUT_DIR/MatrixRainSaver" \
    -module-name MatrixRainSaver \
    -import-objc-header "$SAVER_DIR/BridgingHeader.h" \
    -L "$FRAMEWORKS_OUT_DIR" \
    -l matrix_rain_core \
    -Xlinker -rpath -Xlinker @loader_path/../Frameworks \
    -framework ScreenSaver \
    -framework AppKit \
    -framework SwiftUI \
    "$SAVER_DIR/Preferences.swift" \
    "$SAVER_DIR/ConfigurationView.swift" \
    "$SAVER_DIR/MatrixRainView.swift"

# Re-sign after install_name_tool invalidated the library signature
echo "Signing bundle..."
codesign --force --sign - "$FRAMEWORKS_OUT_DIR/libmatrix_rain_core.dylib"
codesign --force --sign - "$BUNDLE_DIR"

echo "Build complete! Screensaver bundle created at:"
echo "$BUNDLE_DIR"
echo ""
echo "To install, copy to:"
echo "  ~/Library/Screen Savers/"
echo ""
echo "Or run:"
echo "  cp -r '$BUNDLE_DIR' ~/Library/Screen\\ Savers/"
