#!/bin/sh
# Records the 100x30 catalog preview, asciiverse/fishtanks.cast
# (hub/RECORDING.md): supper time, a catch, four tanks and a fight in the
# dungeon. drive.py first sets up a game some hours in, unrecorded, then plays
# it in a tmux pane (own socket, no status line, no user config) that asciinema
# records. The sea is random: look at the result, and record again if the fish
# got away. Needs asciinema 3 and tmux.
#   asciiverse/record-preview.sh target/release/fishtanks [out.cast]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=${2:-$here/fishtanks.cast}
case $out in /*) ;; *) out=$PWD/$out ;; esac
home=$(mktemp -d)
sock=avrec$$
trap 'tmux -L $sock kill-server 2>/dev/null; rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/fishtanks"
cd "$home"  # nothing in the recording names a local path
export HOME="$home" XDG_STATE_HOME="$home/state" XDG_DATA_HOME="$home/data" \
  PATH="$home/bin:$PATH" USER=player LOGNAME=player TERM=xterm-256color \
  COLORTERM=truecolor LANG=C.UTF-8
unset TMUX
pane() {
  tmux -L "$sock" -f /dev/null new-session -d -s rec -x 100 -y 30 "fishtanks" \
    \; set -g status off \; set -g escape-time 0 \; set -ga terminal-overrides ",*:Tc"
  sleep 1
}
pane
python3 -I "$here/drive.py" "$sock" rec prepare
while tmux -L "$sock" has-session 2>/dev/null; do sleep 0.2; done
pane
(sleep 1
 python3 -I "$here/drive.py" "$sock" rec play
 tmux -L "$sock" kill-server) &
drive=$!
asciinema rec --headless --overwrite -q --window-size 100x30 --idle-time-limit 2 \
  --capture-env "TERM,COLORTERM,LANG" --title "Fishtanks" \
  --command "tmux -L $sock attach -t rec" "$home/raw.cast" || true
wait "$drive" || true
python3 -I "$here/castthin.py" "$home/raw.cast" "$out"
