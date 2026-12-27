#!/bin/bash
# Fails if the extension could reach a network or start another program; if the
# part inside GNOME Shell could write a file or use the window's modules; or if
# anything but prefs-files.js could write one.
#   check-modules.sh [DIRECTORY]
set -euo pipefail
dir=${1:-$(dirname "$0")/extension}
compgen -G "$dir/*.js" >/dev/null || { echo "no extension in $dir" >&2; exit 1; }

# The window runs in a process of its own: prefs.js and prefs-*.js. Everything
# else is loaded by GNOME Shell.
shell=() window=()
for file in "$dir"/*.js; do
    case ${file##*/} in
    prefs.js | prefs-*.js) window+=("$file") ;;
    *) shell+=("$file") ;;
    esac
done

shell_modules='^(\./(core|extension|hook|icon|layouts|shortcuts)\.js|gi://(Clutter|GLib|GObject|St)|resource:///org/gnome/shell/(extensions/extension|ui/main|ui/panelMenu|ui/popupMenu|ui/status/keyboard|misc/keyboardManager)\.js)$'
window_modules='^(\./(layouts|shortcuts|prefs-[a-z]+)\.js|gi://(Adw|Gio|GLib|Gtk)|resource:///org/gnome/Shell/Extensions/js/extensions/prefs\.js)$'
bad=0

# Every module named after `from` or a bare `import`, wherever the line breaks.
modules() {
    local allowed=$1 module
    shift
    while read -r module; do
        if [[ ! $module =~ $allowed ]]; then
            echo "module not allowed: $module" >&2
            bad=1
        fi
    done < <(cat "$@" | tr '\n' ' ' | grep -oP "\b(from|import)\s*['\"]\K[^'\"]+")
}

# Lines no file of a group may have.
never() {
    local words=$1
    shift
    if grep -nE "$words" "$@"; then
        echo "the lines above use something the extension must not" >&2
        bad=1
    fi
}

anywhere='\bimports\b|\bimport *\(|[Ss]pawn|Soup|Subprocess|\beval\b|Function *\('
writes='file_set_contents|replace_contents|replace_readwrite|\.replace\(null|append_to|\.create\(|create_readwrite|make_directory|mkdir|delete_async|\.delete\(null|\.trash\(|move_async|copy_async|GLib\.(unlink|rename|rmdir|chmod|creat)|IOChannel'

modules "$shell_modules" "${shell[@]}"
never "$anywhere|$writes|[Ll]aunch|\bGio\b" "${shell[@]}"
if ((${#window[@]})); then
    modules "$window_modules" "${window[@]}"
    never "$anywhere|[Ll]aunch|Socket|NetworkMonitor|DBus|AppInfo" "${window[@]}"
    for file in "${window[@]}"; do
        [[ ${file##*/} == prefs-files.js ]] || never "$writes" "$file"
    done
fi
exit $bad
