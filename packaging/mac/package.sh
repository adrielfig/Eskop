#!/bin/sh
# package.sh <program> <package>   makes a .dmg with the app, in a Mac
#
# There is no account of Apple behind it, so the app is signed without a name, and the Mac asks
# the person to confirm the first time.
set -e
here=$(cd "$(dirname "$0")" && pwd)
program=$1 package=$2
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../../Cargo.toml" | head -1)
work=$(mktemp -d)
app=$work/dmg/Eskop.app/Contents

mkdir -p "$app/MacOS" "$app/Resources" "$work/eskop.iconset"
cp "$program" "$app/MacOS/eskop"
chmod 755 "$app/MacOS/eskop"
sed "s/VERSION/$version/" "$here/Info.plist" > "$app/Info.plist"
for size in 16 32 128 256; do
  sips -z $size $size "$here/../../assets/eskop.png" --out "$work/eskop.iconset/icon_${size}x$size.png"
  double=$((size * 2))
  sips -z $double $double "$here/../../assets/eskop.png" --out "$work/eskop.iconset/icon_${size}x$size@2x.png"
done > /dev/null
iconutil -c icns "$work/eskop.iconset" -o "$app/Resources/eskop.icns"
codesign --force --sign - "$work/dmg/Eskop.app"
ln -s /Applications "$work/dmg/Applications"
hdiutil create -quiet -ov -volname Eskop -srcfolder "$work/dmg" -format UDZO "$package"
rm -r "$work"
