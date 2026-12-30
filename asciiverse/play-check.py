"""Plays Fishtanks on any system, for the smoke workflow: a new game, the
help, feeding, the shop, a cast, the dungeon's door, leaving, and the same
game again in a small window. Fails when something is not what it should be.

    python play-check.py PATH/TO/fishtanks
    (pip install pyte ptyprocess; on Windows pyte pywinpty)
"""
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import threading
import time

import pyte

WINDOWS = sys.platform == "win32"
sys.stdout.reconfigure(line_buffering=True)
program = os.path.abspath(sys.argv[1])
home = tempfile.mkdtemp()
state = pathlib.Path(home, "local" if WINDOWS else "state", "fishtanks")
env = {k: v for k, v in os.environ.items()
       if not k.startswith(("VTE_", "TERM_PROGRAM", "KITTY_", "WT_", "TMUX", "NO_COLOR"))}
env.update(HOME=home, USERPROFILE=home, LOCALAPPDATA=os.path.join(home, "local"),
           APPDATA=os.path.join(home, "roaming"),
           XDG_DATA_HOME=os.path.join(home, "data"), TERM="xterm-256color",
           COLORTERM="truecolor", LANG="C.UTF-8")
env.pop("XDG_STATE_HOME", None)
if not WINDOWS:  # there the default place is checked
    env["XDG_STATE_HOME"] = os.path.join(home, "state")


class Game:
    def __init__(self, *args, cols=100, rows=30):
        self.log = os.path.join(home, "fishtanks.log")
        self.screen = pyte.Screen(cols, rows)
        self.stream = pyte.Stream(self.screen)
        self.rest = ""
        self.lock = threading.Lock()
        command = [program, *args]
        run = dict(env, LOG_LEVEL="debug")
        if WINDOWS:
            from winpty import PtyProcess
            script = os.path.join(home, "play.cmd")
            with open(script, "w") as file:
                file.write(f"@{subprocess.list2cmdline(command)} 2>\"{self.log}\"\n@exit %errorlevel%\n")
            self.pty = PtyProcess.spawn(["cmd.exe", "/c", script], dimensions=(rows, cols), env=run)
        else:
            from ptyprocess import PtyProcessUnicode
            self.pty = PtyProcessUnicode.spawn(
                ["/bin/sh", "-c", 'log=$1; shift; exec "$@" 2>"$log"', "sh", self.log, *command],
                dimensions=(rows, cols), env=run)
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        while True:
            try:
                text = self.pty.read(65536)
            except Exception:
                return
            for query, answer in (("\x1b[6n", "\x1b[1;1R"), ("\x1b[c", "\x1b[?62;22c")):
                if query in text:
                    self.pty.write(answer)
            text = self.rest + text
            cut = text.rfind("\x1b")
            self.rest = ""
            if cut >= 0 and not re.match(r"\x1b\[[0-9;<>?]*[a-zA-Z]", text[cut:]):
                text, self.rest = text[:cut], text[cut:]
            with self.lock:
                self.stream.feed(re.sub(r"\x1b\[[<>?][0-9;]*u", "", text))

    def text(self):
        with self.lock:
            return "\n".join(self.screen.display)

    def wait(self, what, seen, seconds=40):
        end = time.time() + seconds
        while time.time() < end:
            if seen(self.text()):
                print(f"ok       {what}")
                return
            time.sleep(0.1)
        print(self.text())
        print("".join(open(self.log, encoding="utf-8", errors="replace").readlines()[-20:]))
        sys.exit(f"FAILED   {what}")

    def key(self, text):
        self.pty.write(text)

    def leaves(self):
        end = time.time() + 30
        while self.pty.isalive():
            if time.time() > end:
                sys.exit("FAILED   it does not leave")
            time.sleep(0.1)
        assert not self.pty.exitstatus, self.pty.exitstatus
        print("ok       it leaves")


def command(game, line):
    game.key(line)
    time.sleep(0.5)
    game.key("\r")


print("--- a new game at 100x30")
game = Game()
game.wait("the tank and its bar", lambda t: "cash: 50" in t and "food: 60" in t and "fishes: 3/50" in t)
game.wait("a word for newcomers", lambda t: "/help lists the commands" in t)
command(game, "/help")
game.wait("the help", lambda t: "Help#show" in t and "go fishing" in t)
game.key("\x1b")
game.wait("the tank again", lambda t: "Help#show" not in t)
command(game, "/feed")
game.wait("food in the water", lambda t: "food: 30" in t)
command(game, "/shop")
game.wait("the shop", lambda t: "Shop" in t and "Buy" in t and "Sell" in t)
game.key("\x1b")
game.wait("the shop closed", lambda t: "Shop" not in t)
command(game, "/fish")
game.wait("a line in the water", lambda t: "Fishing" in t)
game.key("\x1b")
game.wait("the line back in", lambda t: "Fishing" not in t)
command(game, "/dungeon")
game.wait("the dungeon's door", lambda t: "The Deep" in t and "Party" in t and "Vigor" in t)
game.key("\x1b")
game.wait("the tank after it", lambda t: "The Deep" not in t and "cash: 50" in t)
command(game, "/exit")
game.leaves()
assert (state / "fishtank.ron").is_file(), list(pathlib.Path(home).rglob("*.ron"))
log = open(game.log, encoding="utf-8", errors="replace").read()
assert log.strip(), "nothing in the session log"
print("ok       a save and a session log")

print("--- the same game at 60x18")
game = Game(cols=60, rows=18)
game.wait("the same game", lambda t: "food: " in t and "food: 60" not in t and "/help" not in t)
game.key("\x03")
game.leaves()
print("all right")
