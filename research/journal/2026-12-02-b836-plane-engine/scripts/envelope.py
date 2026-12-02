#!/usr/bin/env python3
"""B836: loudness of a recording (16-bit stereo wav from pw-record) around a moment: RMS per step, and the share of
energy below 400 Hz (an engine's drone). Usage: envelope.py WAV WAV_START_EPOCH AT_EPOCH [FROM TO STEP]"""
import sys, wave
import numpy as np
w = wave.open(sys.argv[1])
rate = w.getframerate()
x = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2").reshape(-1, 2).astype(np.float32) / 32768
start, at = float(sys.argv[2]), float(sys.argv[3])
lo, hi, step = (float(a) for a in sys.argv[4:7]) if len(sys.argv) > 6 else (-3.0, 9.0, 0.5)
t = lo
while t < hi:
    a = int((at - start + t) * rate)
    seg = x[max(a, 0):max(a, 0) + int(step * rate)]
    if len(seg) == 0:
        break
    m = seg.mean(axis=1)
    spec = np.abs(np.fft.rfft(m)) ** 2
    f = np.fft.rfftfreq(len(m), 1 / rate)
    low = spec[f < 400].sum() / max(spec.sum(), 1e-12)
    print(f"{t:+6.2f}s rms L {np.sqrt((seg[:, 0] ** 2).mean()):.4f} R {np.sqrt((seg[:, 1] ** 2).mean()):.4f} low {low:.2f}")
    t += step
