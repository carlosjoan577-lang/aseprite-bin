"""Synthesises every sound effect and ambience (original work, numpy only). Usage (from tools/): python3 gen_audio.py ..
16-bit mono 22.05 kHz WAV in assets/audio/. Loops are generated seamless (equal-power self crossfade)."""
import sys, wave
import numpy as np

root = sys.argv[1]
SR = 22050
rng = np.random.default_rng(42)


def t(d):
    return np.linspace(0, d, int(SR * d), endpoint=False)


def env(n, a=0.005, r=0.1):
    e = np.ones(n)
    na, nr = max(1, int(a * SR)), max(1, int(r * SR))
    e[:na] = np.linspace(0, 1, na)
    e[-nr:] *= np.linspace(1, 0, nr)
    return e


def lowpass(x, k):
    c = np.cumsum(np.insert(x, 0, 0))
    y = (c[k:] - c[:-k]) / k
    return np.concatenate([np.full(k - 1, y[0]), y])


def noise(d):
    return rng.standard_normal(int(SR * d))


def sine(f, d, vol=1.0):
    return vol * np.sin(2 * np.pi * np.cumsum(np.broadcast_to(f, (int(SR * d),))) / SR) if np.ndim(f) else vol * np.sin(2 * np.pi * f * t(d))


def sweep(f0, f1, d):
    f = np.linspace(f0, f1, int(SR * d))
    return np.sin(2 * np.pi * np.cumsum(f) / SR)


def loopify(x, fade=0.25):
    n = int(len(x) * fade)
    out = x[:-n].copy()
    w = np.linspace(0, 1, n)
    out[:n] = out[:n] * np.sqrt(w) + x[-n:] * np.sqrt(1 - w)
    return out


LOOPS = {"engine_loop", "amb_day", "amb_night", "amb_wind", "rain_loop", "generator_loop"}


def write_import(name):
    """Pre-seeds the import settings: uncompressed PCM (QOA would break loop points), loop flag for loops."""
    mode = 1 if name in LOOPS else 0
    open(f"{root}/assets/audio/{name}.wav.import", "w").write(
        "[remap]\n\nimporter=\"wav\"\ntype=\"AudioStreamWAV\"\n\n[params]\n\n"
        "force/8_bit=false\nforce/mono=false\nforce/max_rate=false\nforce/max_rate_hz=44100\n"
        f"edit/trim=false\nedit/normalize=false\nedit/loop_mode={mode + 1 if mode else 0}\nedit/loop_begin=0\nedit/loop_end=-1\ncompress/mode=0\n")


def save(name, x, vol=0.8):
    write_import(name)
    x = x / (np.max(np.abs(x)) + 1e-9) * vol
    with wave.open(f"{root}/assets/audio/{name}.wav", "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
        w.writeframes((x * 32767).astype(np.int16).tobytes())


def mix(*parts):
    """Sums (offset_seconds, signal) pairs into one signal."""
    n = max(int(o * SR) + len(x) for o, x in parts)
    out = np.zeros(n)
    for o, x in parts:
        out[int(o * SR):int(o * SR) + len(x)] += x
    return out


def blip(f, d):
    return sine(f, d) * env(int(SR * d), 0.003, d * 0.8)


def step(k, d, vol):
    n = noise(d)
    return lowpass(n, k) * env(len(n), 0.003, d * 0.8) * vol


import os
os.makedirs(f"{root}/assets/audio", exist_ok=True)
# footsteps (three surfaces, 3 variants each)
for surf, k, d in (("grass", 6, 0.16), ("dirt", 4, 0.13), ("wood", 3, 0.12)):
    for i in range(3):
        s = step(k + i, d, 1.0)
        if surf == "wood":
            s += 0.5 * sine(110 + 25 * i, d) * env(len(s), 0.002, d * 0.9)
        save(f"step_{surf}_{i}", s, 0.5)
save("jump", step(5, 0.14, 1) + 0.3 * sweep(150, 260, 0.14) * env(int(SR * 0.14)), 0.5)
save("land", step(12, 0.2, 1) + 0.6 * sine(70, 0.2) * env(int(SR * 0.2), 0.002, 0.18), 0.7)
save("pickup", mix((0, blip(660, 0.09)), (0.05, blip(990, 0.1))), 0.6)
save("interact", sine(420, 0.06) * env(int(SR * 0.06), 0.002, 0.05) + 0.4 * step(3, 0.06, 1), 0.5)
save("deny", sine(150, 0.18) * env(int(SR * 0.18), 0.003, 0.15) * (1 + 0.5 * np.sign(sine(30, 0.18))), 0.5)
save("ui_click", sine(520, 0.05) * env(int(SR * 0.05), 0.002, 0.04), 0.5)
save("ui_hover", sine(780, 0.03) * env(int(SR * 0.03), 0.002, 0.02), 0.3)
save("ui_save", mix((0, blip(523, 0.1)), (0.09, blip(784, 0.16))), 0.5)
save("build_place", step(8, 0.22, 1) + 0.7 * sine(95, 0.22) * env(int(SR * 0.22), 0.002, 0.2), 0.8)
save("build_remove", step(5, 0.25, 1) * np.linspace(1, 0.2, int(SR * 0.25)), 0.6)
save("cable", (noise(0.18) * np.sign(sine(180, 0.18))) * env(int(SR * 0.18), 0.002, 0.15) * 0.6, 0.5)
save("swing", lowpass(noise(0.22), 3) * np.sin(np.linspace(0, np.pi, int(SR * 0.22))), 0.5)
save("hit", step(9, 0.2, 1) + 0.8 * sine(60, 0.2) * env(int(SR * 0.2), 0.001, 0.18), 0.9)
save("hurt", sweep(300, 120, 0.3) * env(int(SR * 0.3), 0.003, 0.25) + 0.3 * step(4, 0.3, 1), 0.7)
save("eat", (lowpass(noise(0.35), 5) * (0.5 + 0.5 * np.sign(sine(9, 0.35)))) * env(int(SR * 0.35), 0.01, 0.2), 0.5)
save("water", lowpass(noise(0.4), 3) * env(int(SR * 0.4), 0.05, 0.3) * (1 + 0.3 * sine(14, 0.4)), 0.5)
save("harvest", step(3, 0.18, 1) + 0.5 * sine(300, 0.18) * env(int(SR * 0.18), 0.002, 0.15), 0.6)
save("lamp_on", mix((0, blip(1200, 0.03)), (0, 0.3 * sine(120, 0.3) * env(int(SR * 0.3), 0.01, 0.25))), 0.4)
save("generator_start", sweep(40, 110, 1.2) * np.linspace(0.3, 1, int(SR * 1.2)) + 0.4 * noise(1.2) * np.linspace(0.2, 1, int(SR * 1.2)), 0.7)
save("creature_growl", lowpass(noise(1.2), 8) * (0.6 + 0.4 * sine(18, 1.2)) * env(int(SR * 1.2), 0.2, 0.5) + 0.7 * sweep(70, 45, 1.2) * env(int(SR * 1.2), 0.2, 0.5), 0.9)
save("creature_windup", sweep(200, 900, 0.7) * np.linspace(0.2, 1, int(SR * 0.7)) * (0.7 + 0.3 * sine(30, 0.7)), 0.7)
save("creature_hit", step(7, 0.25, 1) + sweep(400, 90, 0.25) * env(int(SR * 0.25), 0.001, 0.2), 0.9)
save("death", sweep(500, 40, 1.0) * env(int(SR * 1.0), 0.01, 0.9) + 0.4 * noise(1.0) * np.linspace(1, 0, int(SR)), 0.8)
save("heartbeat", np.concatenate([sine(55, 0.12) * env(int(SR * 0.12), 0.005, 0.1), np.zeros(int(SR * 0.08)), 0.7 * sine(50, 0.1) * env(int(SR * 0.1), 0.005, 0.08), np.zeros(int(SR * 0.5))]), 0.9)
save("thunder", lowpass(noise(2.5), 40) * env(int(SR * 2.5), 0.05, 2.2) * (1 + 0.5 * sine(5, 2.5)), 0.9)
save("whisper", lowpass(noise(2.0), 2) * (0.5 + 0.5 * sine(3, 2.0)) * np.sin(np.linspace(0, np.pi, int(SR * 2.0))), 0.4)
save("engine_loop", loopify(0.6 * sine(55, 2.0) + 0.4 * lowpass(noise(2.0), 6) + 0.3 * sine(110, 2.0) * (1 + 0.3 * sine(7, 2.0))), 0.6)
# ambience loops (6 s)
wind_raw = lowpass(noise(7.0), 12) * (0.6 + 0.4 * sine(0.4, 7.0))
w = loopify(wind_raw)
save("amb_wind", w, 0.5)
birds = np.zeros(int(SR * 7.0))
for i in range(9):
    s0 = int(rng.random() * (len(birds) - SR))
    c = sweep(2400 + 400 * rng.random(), 3400, 0.09) * env(int(SR * 0.09), 0.01, 0.07)
    birds[s0:s0 + len(c)] += c * (0.3 + 0.4 * rng.random())
save("amb_day", loopify(wind_raw * 0.6 + birds), 0.5)
night = lowpass(noise(7.0), 40) * 0.5 + 0.35 * sine(48, 7.0) * (1 + 0.3 * sine(0.3, 7.0))
crick = np.zeros(int(SR * 7.0))
for i in range(40):
    s0 = int(rng.random() * (len(crick) - 2000))
    crick[s0:s0 + 800] += 0.12 * np.sin(2 * np.pi * 4200 * t(800 / SR)) * env(800, 0.004, 0.02)
save("amb_night", loopify(night + crick), 0.5)
save("rain_loop", loopify(lowpass(noise(5.0), 2) * 0.8 + 0.2 * noise(5.0)), 0.5)
save("generator_loop", loopify(0.5 * sine(48, 3.0) + 0.3 * sine(96, 3.0) * (1 + 0.4 * sine(11, 3.0)) + 0.2 * lowpass(noise(3.0), 5)), 0.5)
print("audio written")
