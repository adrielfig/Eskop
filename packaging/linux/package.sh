#!/bin/sh
# package.sh <deb|rpm|arch> <program> <package>   makes the package with the tools of that system
set -e
here=$(cd "$(dirname "$0")" && pwd)
kind=$1 program=$2 package=$3
id=io.github.adrielfig.Eskop
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../../Cargo.toml" | head -1)
work=$(mktemp -d)
files=$work/files

install -Dm755 "$program" "$files/usr/bin/eskop"
install -Dm644 "$here/$id.desktop" "$files/usr/share/applications/$id.desktop"
install -Dm644 "$here/../../assets/eskop.png" "$files/usr/share/icons/hicolor/256x256/apps/$id.png"
install -Dm644 "$here/../../LICENSE" "$files/usr/share/licenses/eskop/LICENSE"

case $kind in
  deb)
    mkdir "$files/DEBIAN"
    sed "s/VERSION/$version/" "$here/control" > "$files/DEBIAN/control"
    dpkg-deb --root-owner-group --build "$files" "$package"
    ;;
  rpm)
    rpmbuild -bb "$here/eskop.spec" --define "_topdir $work/rpm" \
      --define "version $version" --define "tree $files"
    cp "$work"/rpm/RPMS/*/*.rpm "$package"
    ;;
  arch)
    cp "$here/PKGBUILD" "$work"
    (cd "$work" && VERSION=$version FILES=$files makepkg --nodeps)
    cp "$work"/*.pkg.tar.zst "$package"
    ;;
esac
rm -r "$work"
