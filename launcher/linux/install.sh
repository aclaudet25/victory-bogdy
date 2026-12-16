#!/usr/bin/env bash
# Installs the launcher for this user (no administrator rights): the program and icon under
# ~/.local/share/victory-bogdy/launcher and an entry in the applications menu.
# `bash install.sh --remove` takes them away again (the game's files and caches are kept).
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
[[ $data == /* ]] || { echo 'XDG_DATA_HOME must be an absolute path.' >&2; exit 1; }
dest=$data/victory-bogdy/launcher
entry=$data/applications/victory-bogdy-launcher.desktop
if [[ ${1:-} == --remove ]]; then
    rm -rf -- "$dest" "$entry"
    echo 'Removed the launcher (versions, saves and caches under ~/.local/share/VIctoryBogdy are kept).'
    exit 0
fi
mkdir -p -- "$dest" "$data/applications"
install -m 0755 -- "$here/victory-bogdy-launcher" "$dest/victory-bogdy-launcher"
install -m 0644 -- "$here/victory-bogdy-launcher.png" "$dest/victory-bogdy-launcher.png"
sed -e "s|@PROGRAM@|$dest/victory-bogdy-launcher|g" -e "s|@ICON@|$dest/victory-bogdy-launcher.png|g" "$here/victory-bogdy-launcher.desktop" > "$entry"
echo "Installed: $dest"
echo 'The game starts through bash, umu-run (umu-launcher) and Proton: see README.md.'
