#!/bin/sh
# Install Aira mod for this user: the app in ~/.local/lib/aira-mod, a `aira-mod` command in
# ~/.local/bin, and a menu entry with its icon. Run from the extracted Aira mod package.
# Missing libraries are installed with the system package manager.
# `install.sh --uninstall` removes it again.
set -e

data=${XDG_DATA_HOME:-$HOME/.local/share}
lib=$HOME/.local/lib/aira-mod
bin=$HOME/.local/bin
desktop=$data/applications/aira-mod.desktop
icon=$data/icons/hicolor/256x256/apps/aira-mod.png

refresh() {
    update-desktop-database -q "$data/applications" 2>/dev/null || true
    gtk-update-icon-cache -q -t "$data/icons/hicolor" 2>/dev/null || true
}

if [ "$1" = "--uninstall" ]; then
    rm -rf "$lib"
    rm -f "$desktop" "$icon"
    # Settings › General › Open when you sign in.
    rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/aira-mod.desktop"
    [ -L "$bin/aira-mod" ] && rm -f "$bin/aira-mod"
    refresh
    echo "Aira mod is uninstalled. Settings are still in $data/aira-mod, and sign-ins in your keyring."
    exit 0
fi

# The app and its resources come from the same extracted package.
here=$(cd "$(dirname "$0")" && pwd)
if [ ! -f "$here/aira-mod" ]; then
    echo "Run install.sh beside the Aira mod binary in the extracted package." >&2
    exit 1
fi

mkdir -p "$lib" "$bin" "$data/applications" "$(dirname "$icon")"
# Put the new binary next to the old one and rename it over, so a copy that's
# running keeps going.
cp "$here/aira-mod" "$lib/aira-mod.new"
chmod 755 "$lib/aira-mod.new"
mv -f "$lib/aira-mod.new" "$lib/aira-mod"
cp "$here/install.sh" "$lib/install.sh"
chmod 755 "$lib/install.sh"
echo "Aira mod installed by install.sh." > "$lib/install.txt"
ln -sf "$lib/aira-mod" "$bin/aira-mod"
sed "s|^Exec=aira-mod|Exec=$lib/aira-mod|" "$here/aira-mod.desktop" > "$desktop"
cp "$here/aira-mod.png" "$icon"
refresh

# Libraries: WebKitGTK (sign-in, lyrics), GTK, ALSA and libxkbcommon-x11 (without it
# the window can't open on X11). GStreamer's good plugins:
# WebKitGTK plays sound through them, and without them sign-in freezes at Google's
# captcha (#625). And desktop-file-utils: browsers find the app for `aira-mod://` links
# in its MIME cache.
missing=$(ldd "$lib/aira-mod" 2>/dev/null | awk '/not found/ { print $1 }' | tr '\n' ' ')
command -v update-desktop-database >/dev/null || missing="${missing}desktop-file-utils "
# (Loaded at run time, so ldd doesn't list it. ldconfig is in /sbin, off a user's PATH on Debian.)
ldconfig=$(command -v ldconfig || echo /sbin/ldconfig)
if ! "$ldconfig" -p 2>/dev/null | grep -q 'libxkbcommon-x11\.so\.0'; then
    missing="${missing}libxkbcommon-x11.so.0 (the window, on X11) "
fi
# One of the good plugins, in the plugin folder beside the GStreamer that WebKitGTK
# loads, so a 32-bit copy (Steam's, Wine's) doesn't count. Without WebKitGTK there's no
# GStreamer to look beside: WebKitGTK is missing then, and installing it below brings
# the plugins too.
gst=$(ldd "$lib/aira-mod" 2>/dev/null | sed -n 's|^[[:space:]]*libgstreamer-1\.0\.so\.0 => \(/[^ ]*\).*|\1|p')
if [ -n "$gst" ] && [ ! -e "$(dirname "$gst")/gstreamer-1.0/libgstautodetect.so" ]; then
    nogst=1
    missing="${missing}GStreamer's good plugins (sign-in) "
fi
if [ -n "$missing" ]; then
    sudo=""
    [ "$(id -u)" = 0 ] || sudo=sudo
    echo "Aira mod needs these, which aren't installed: $missing"
    installed=1
    if [ -e /run/ostree-booted ] && command -v rpm-ostree >/dev/null; then
        # Fedora Atomic (Silverblue, Kinoite, Bazzite...): dnf can't change the system,
        # packages are layered on it with rpm-ostree, which takes a restart.
        if [ -n "$nogst" ]; then
            echo "On this system they're added with rpm-ostree, then a restart:"
            echo "  rpm-ostree install gstreamer1-plugins-good.$(uname -m)"
        else
            echo "On this system they're added with rpm-ostree, then a restart."
        fi
        echo "(The others come from webkit2gtk4.1, gtk3, alsa-lib and desktop-file-utils.)"
    elif command -v apt-get >/dev/null; then
        # Ubuntu 24.04 renamed some of these with a t64 suffix (64-bit time) and apt-get
        # refuses the old name, which installs none of them: the new name where apt can install it.
        t64() { for p in "$@"; do if LC_ALL=C apt-cache policy "${p}t64" 2>/dev/null | grep -q 'Candidate: [^(]'; then echo "${p}t64"; else echo "$p"; fi; done; }
        $sudo apt-get install -y $(t64 libwebkit2gtk-4.1-0 libgtk-3-0 libasound2 libxkbcommon-x11-0) gstreamer1.0-plugins-good desktop-file-utils || installed=0
    elif command -v dnf >/dev/null; then
        $sudo dnf install -y webkit2gtk4.1 gtk3 alsa-lib libxkbcommon-x11 "gstreamer1-plugins-good.$(uname -m)" desktop-file-utils || installed=0
    elif command -v pacman >/dev/null; then
        $sudo pacman -S --needed --noconfirm webkit2gtk-4.1 gtk3 alsa-lib libxkbcommon-x11 gst-plugins-good desktop-file-utils || installed=0
    elif command -v zypper >/dev/null; then
        $sudo zypper --non-interactive install libwebkit2gtk-4_1-0 libgtk-3-0 alsa libxkbcommon-x11-0 gstreamer-plugins-good desktop-file-utils || installed=0
    else
        installed=0
    fi
    if [ "$installed" = 0 ]; then
        echo "Couldn't install them: install them with your package manager, then open the app."
    fi
    # The MIME cache, now that update-desktop-database may be there.
    refresh
fi

# By the name its menu entry has: a release from before the rename has another.
echo "Aira mod is installed. Open $(sed -n 's/^Name=//p' "$desktop" | head -n 1) from your app menu, or run aira-mod."
echo "To uninstall: $lib/install.sh --uninstall"
