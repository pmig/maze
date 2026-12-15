#!/usr/bin/env bash
# Install Maze for the current user from this unpacked bundle. No root needed.
#
#   ~/.local/mazemail.app/     this bundle, replaced as a whole; Maze updates itself here
#   ~/.local/bin/mazemail      a link to the binary (the app and the `mazemail` CLI)
#   ~/.local/share/applications/dev.mazemail.maze.desktop
#                              the launcher entry, which also offers Maze for mailto: links
#   ~/.local/share/icons/hicolor/…/dev.mazemail.maze.{png,svg}
#
# Usage: unpack mazemail-<version>-linux-<arch>.tar.zst anywhere, then run
#   mazemail.app/install.sh
#
# Running it again reinstalls (or refreshes the launcher entry and the link when run
# from ~/.local/mazemail.app itself). Your mail, settings and storage key live
# elsewhere ($XDG_DATA_HOME/mazemail, ~/.config/mazemail, the Secret Service) and are
# never touched.
#
# script/bundle-linux copies this file to mazemail.app/install.sh.
set -euo pipefail

app_dir_name=mazemail.app
app_id=dev.mazemail.maze
cli_name=mazemail

if [ "$(id -u)" -eq 0 ]; then
  echo "error: run install.sh as the user who uses Maze, not as root: it installs into ~/.local" >&2
  exit 1
fi
: "${HOME:?HOME is not set}"

bundle_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
if [ ! -x "$bundle_dir/bin/$cli_name" ]; then
  echo "error: $bundle_dir/bin/$cli_name not found; run install.sh from the unpacked $app_dir_name" >&2
  exit 1
fi

prefix=$HOME/.local
# The XDG base directory spec ignores relative paths.
case ${XDG_DATA_HOME:-} in
  /*) data_home=$XDG_DATA_HOME ;;
  *) data_home=$HOME/.local/share ;;
esac
destination=$prefix/$app_dir_name
cli_link=$prefix/bin/$cli_name

mkdir -p "$prefix/bin" "$data_home/applications" "$data_home/icons"

# Copy the bundle unless this already is the installed one, then swap it in with two
# renames, so an interrupted install never leaves half a bundle at the destination.
installed_dir=$( (cd "$destination" 2>/dev/null && pwd -P) || true)
if [ "$bundle_dir" != "$installed_dir" ]; then
  staged=$prefix/.$app_dir_name.installing
  previous=$prefix/.$app_dir_name.previous
  rm -rf "$staged" "$previous"
  cp -a "$bundle_dir" "$staged"
  if [ -e "$destination" ] || [ -L "$destination" ]; then
    mv "$destination" "$previous"
  fi
  mv "$staged" "$destination"
  rm -rf "$previous"
fi

# The CLI link: only created or replaced when it is missing or already points into a
# Maze bundle, never over a file or link of something else.
link_cli=true
if [ -e "$cli_link" ] || [ -L "$cli_link" ]; then
  case $(readlink "$cli_link" 2>/dev/null || true) in
    */"$app_dir_name/bin/$cli_name") ;;
    *)
      echo "warning: leaving $cli_link alone, it isn't a link to Maze. Remove or rename it and run install.sh again to link the CLI." >&2
      link_cli=false
      ;;
  esac
fi
if [ "$link_cli" = true ]; then
  ln -sfn "$destination/bin/$cli_name" "$cli_link"
fi

# The launcher entry, with Exec pointing at the installed binary. The bundle's entry
# says `Exec=mazemail %u`; after an update the updater has made that an absolute path
# (crates/auto_update), so the program is replaced whatever it is. Quoting follows the
# Desktop Entry spec, like the updater's.
binary=$destination/bin/$cli_name
escaped=${binary//\\/\\\\}
escaped=${escaped//\"/\\\"}
escaped=${escaped//\`/\\\`}
escaped=${escaped//\$/\\\$}
exec_re='^Exec=("([^"\\]|\\.)*"|[^ ]+)(.*)$'
entry=$data_home/applications/$app_id.desktop
while IFS= read -r line || [ -n "$line" ]; do
  if [[ $line =~ $exec_re ]]; then
    printf 'Exec="%s"%s\n' "$escaped" "${BASH_REMATCH[3]}"
  else
    printf '%s\n' "$line"
  fi
done < "$destination/share/applications/$app_id.desktop" > "$entry.tmp"
mv "$entry.tmp" "$entry"

cp -R "$destination/share/icons/." "$data_home/icons/"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$data_home/applications" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$data_home/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "Installed Maze to $destination."
if [ "$link_cli" = true ]; then
  echo "Linked the CLI at $cli_link."
  case ":${PATH:-}:" in
    *":$prefix/bin:"* | *":$prefix/bin/:"*) ;;
    *)
      # shellcheck disable=SC2016 # printed for the user to run, unexpanded
      printf '\nTo use mazemail in this shell, run:\n  export PATH="$HOME/.local/bin:$PATH"\n'
      echo "Add the same line to your shell configuration to keep it for new shells."
      ;;
  esac
fi
if command -v xdg-mime >/dev/null 2>&1 &&
  [ "$(xdg-mime query default x-scheme-handler/mailto 2>/dev/null || true)" != "$app_id.desktop" ]; then
  printf '\nTo open mailto: links with Maze, run:\n  xdg-mime default %s.desktop x-scheme-handler/mailto\n' "$app_id"
fi
if command -v pgrep >/dev/null 2>&1 && pgrep -x "$cli_name" >/dev/null 2>&1; then
  printf '\nMaze is running: quit it and start it again to use the installed version.\n'
fi
echo "Start Maze from your app launcher or with: $cli_name"
