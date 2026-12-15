#!/usr/bin/env python3
"""B1171 check: a vpad (tools/vpad.py or another copy given as argv[1]) must have no Guide button (BTN_MODE) and
must refuse 'press guide'. Starts the pad's server under HST_PCSX2 (default 2), grabs the device at once so nothing
else (desktop Steam) reads it, sends 'press guide 50' and reports what came out. Exit 0 = pass."""
import os, subprocess, sys, time
from evdev import InputDevice, list_devices, ecodes as e

vpad = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "..", "tools", "vpad.py")
inst = os.environ.setdefault("HST_PCSX2", "2")
name = f"HST vpad {inst}"
srv = subprocess.Popen([sys.executable, vpad, "serve"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
try:
    dev = None
    for _ in range(50):
        dev = next((d for d in map(InputDevice, list_devices()) if d.name == name), None)
        if dev: break
        time.sleep(0.05)
    if not dev: sys.exit(f"no device {name!r} (server: {srv.poll()})")
    dev.grab()
    has_mode = e.BTN_MODE in dict(dev.capabilities()).get(e.EV_KEY, [])
    print(f"{name}: BTN_MODE in caps: {has_mode}")
    time.sleep(0.3)
    subprocess.run([sys.executable, vpad, "send", "press guide 50"], check=True)
    time.sleep(0.4)
    got = []
    try:
        for ev in dev.read():
            if ev.type == e.EV_KEY: got.append((e.BTN.get(ev.code, ev.code), ev.value))
    except BlockingIOError: pass
    print(f"key events after 'press guide 50': {got or 'none'}")
    dev.ungrab()
finally:
    srv.terminate(); out = srv.communicate(timeout=5)[0]
print("server said:", " | ".join(l for l in out.splitlines() if "guide" in l.lower()) or "nothing about guide")
ok = not has_mode and not got
print("PASS" if ok else "FAIL: the pad has a Guide button a bot can hold")
sys.exit(0 if ok else 1)
