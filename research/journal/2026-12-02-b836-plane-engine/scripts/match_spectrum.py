#!/usr/bin/env python3
"""B836: how much a recording looks like a reference sound over time: the cosine similarity of their log-magnitude
spectra (100–4000 Hz) per step. REF is raw 16-bit stereo 48 kHz (our mixer's render of the sound alone); WAV a
pw-record/parecord capture. Usage: match_spectrum.py REF WAV WAV_START_EPOCH AT_EPOCH [FROM TO STEP]"""
import sys, wave
import numpy as np


def spectrum(m, rate, n=8192):
    m = m[:n] if len(m) >= n else np.pad(m, (0, n - len(m)))
    s = np.abs(np.fft.rfft(m * np.hanning(n)))
    f = np.fft.rfftfreq(n, 1 / rate)
    # into 1/12-octave bands so both rates compare
    edges = 100 * 2 ** (np.arange(0, 12 * np.log2(4000 / 100) + 1) / 12)
    b = np.array([s[(f >= a) & (f < c)].mean() if ((f >= a) & (f < c)).any() else 0 for a, c in zip(edges[:-1], edges[1:])])
    b = np.log(b + 1e-6)
    return b - b.mean()


ref = np.frombuffer(open(sys.argv[1], "rb").read(), dtype="<i2").reshape(-1, 2).astype(np.float32).mean(axis=1) / 32768
r = spectrum(ref[48000:48000 + 8192], 48000)
w = wave.open(sys.argv[2])
rate = w.getframerate()
x = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").reshape(-1, 2).astype(np.float32).mean(axis=1) / 32768
start, at = float(sys.argv[3]), float(sys.argv[4])
lo, hi, step = (float(a) for a in sys.argv[5:8]) if len(sys.argv) > 7 else (-3.0, 9.0, 0.5)
t = lo
while t < hi:
    a = int((at - start + t) * rate)
    s = spectrum(x[a:a + int(rate * step)], rate)
    print(f"{t:+6.2f}s similarity {np.dot(r, s) / (np.linalg.norm(r) * np.linalg.norm(s) + 1e-12):+.2f}")
    t += step
