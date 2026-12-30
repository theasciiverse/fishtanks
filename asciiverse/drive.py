#!/usr/bin/env python3
"""Plays Fishtanks in a tmux pane, for the catalog preview.

  python3 -I asciiverse/drive.py SOCKET SESSION prepare|play
"""
import re
import subprocess
import sys
import time

SOCKET, SESSION, PART = sys.argv[1:4]


def tmux(*args):
    return subprocess.run(["tmux", "-L", SOCKET, *args], capture_output=True, text=True).stdout


def screen():
    return tmux("capture-pane", "-p", "-t", SESSION)


def key(name, wait=0.0):
    tmux("send-keys", "-t", SESSION, name)
    time.sleep(wait)


def say(text, wait=0.5, pace=0.0):
    for piece in text if pace else [text]:
        tmux("send-keys", "-t", SESSION, "-l", piece)
        time.sleep(pace)
    time.sleep(0.1)
    key("Enter", wait)


def wait_for(seen, seconds):
    end = time.time() + seconds
    while time.time() < end:
        if seen(screen()):
            return True
        time.sleep(0.05)
    return False


def fish():
    """Waits for the bite, then steers to the middle and reels in the green."""
    say("/fish", 0.3, 0.07)
    if not wait_for(lambda t: "⊂ l ⊃" in t, 25):
        return
    key("Down")
    end = time.time() + 30
    while time.time() < end:
        bar = re.search(r"\[(─*)(█+)(─*)\]", screen())
        if not bar:
            if "captured" in screen() or "Fishing" not in screen():
                return
            continue
        left, right = len(bar[1]), len(bar[3])
        where = left / max(1, left + right)
        key("Left" if where > 0.6 else "Right" if where < 0.4 else "Down")
        time.sleep(0.03)


def prepare():
    say("!debugmode")
    say("/add cash 48000")
    for tank, name in (("coralreeftank", "Coral"), ("desertank", "Dunes"),
                       ("hauntedtank", "Old Well"), ("candytank", "Sweetwater")):
        say(f"/buy {tank}")
        say(name)
        for _ in range(3):
            key("Escape", 0.2)
    for tank, fishes in (("Coral", ("koi Miso", "salmon Bruno", "aka Ruby", "kuro Ink", "gramma Dot")),
                         ("Dunes", ("koi Sandy", "merluza Pilar", "salmon Otto", "goldfish Fig")),
                         ("Old Well", ("kuro Agnes", "corvina Mort", "goldfish Wisp")),
                         ("Sweetwater", ("aka Toffee", "goldfish Plum", "nishiki Fudge", "gramma Mint")),
                         ("Fishtank", ("nishiki Hana", "koi Bubbles", "aka Pepper", "gramma Bean",
                                      "salmon Otis", "merluza Gil", "kuro Smudge", "corvina Fern"))):
        say(f'/switch "{tank}"')
        for one in fishes:
            say(f"/spawn {one}", 0.2)
    say("!debugmode")
    say("/dungeon", 1)
    for name in ("Enter", "Down", "Enter", "Down", "Enter", "Down", "Enter", "Tab", "Enter", "Enter"):
        key(name, 0.4)
    wait_for(lambda t: "El Caleuche" in t, 5)
    key("Escape", 1)
    say("/exit", 1)


def play():
    time.sleep(3)
    say("/feed", 4, 0.08)
    fish()
    if wait_for(lambda t: "Name it" in t, 2):
        time.sleep(1)
        say("Captain", 1.5, 0.1)
    else:
        key("Escape", 0.5)
    for tank in ("Sweetwater", "Old Well", "Dunes"):
        say(f'/switch "{tank}"', 3, 0.03)
    say("/dungeon", 2, 0.06)
    key("Enter", 2)
    end = time.time() + 11
    while time.time() < end:
        key("Enter", 0.7)
    key("Escape", 0.4)
    key("Escape", 0.4)
    say("/zen", 3.5, 0.08)


{"prepare": prepare, "play": play}[PART]()
