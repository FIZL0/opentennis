#!/usr/bin/env python3
"""B836: is a sound's tonal fingerprint in a recording? Per step, the energy within ±3 Hz of each of the reference's
spectral peaks over the energy of the ±25 Hz around it (1 = flat noise there, higher = the tone is present).
Usage: tone_track.py WAV WAV_START_EPOCH AT_EPOCH FREQS(comma) [FROM TO STEP]"""
import sys, wave
import numpy as np
w = wave.open(sys.argv[1])
rate = w.getframerate()
x = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").reshape(-1, 2).astype(np.float32).mean(axis=1)
start, at = float(sys.argv[2]), float(sys.argv[3])
freqs = [float(v) for v in sys.argv[4].split(",")]
lo, hi, step = (float(a) for a in sys.argv[5:8]) if len(sys.argv) > 7 else (-3.0, 9.0, 0.5)
t = lo
while t < hi:
    a = int((at - start + t) * rate)
    seg = x[a:a + int(rate * step)]
    s = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    f = np.fft.rfftfreq(len(seg), 1 / rate)
    r = [s[abs(f - c) <= 3].mean() / s[(abs(f - c) <= 25)].mean() for c in freqs]
    print(f"{t:+6.2f}s " + " ".join(f"{v:5.2f}" for v in r))
    t += step
