#!/usr/bin/env python3
"""Synthesize original short WAV sound effects into assets/audio/.

All sounds are generated from scratch (sine/square/noise + envelopes);
nothing is sampled from any existing game. 22050 Hz, 16-bit mono.
"""
import math
import os
import random
import struct
import wave

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "audio")
os.makedirs(OUT, exist_ok=True)
SR = 22050
random.seed(20261222)


def write(name, samples):
    peak = max(1e-6, max(abs(s) for s in samples))
    norm = min(1.0, 0.85 / peak)
    with wave.open(os.path.join(OUT, name + ".wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(b"".join(struct.pack("<h", int(max(-1, min(1, s * norm)) * 32767)) for s in samples))
    print(name, f"{len(samples)/SR:.2f}s")


def env(i, n, a=0.005, r=0.5):
    t = i / SR
    dur = n / SR
    at = min(1.0, t / a) if a > 0 else 1.0
    rel = max(0.0, 1.0 - max(0.0, (t - dur * (1 - r)) / (dur * r)))
    return at * rel


def tone(freq, dur, kind="sine", slide=0.0, vol=1.0, r=0.6):
    n = int(dur * SR)
    out = []
    ph = 0.0
    for i in range(n):
        f = freq * (1.0 + slide * i / n)
        ph += 2 * math.pi * f / SR
        if kind == "sine":
            s = math.sin(ph)
        elif kind == "square":
            s = 1.0 if math.sin(ph) > 0 else -1.0
        elif kind == "saw":
            s = 2.0 * ((ph / (2 * math.pi)) % 1.0) - 1.0
        else:
            s = random.uniform(-1, 1)
        out.append(s * env(i, n, r=r) * vol)
    return out


def noise(dur, vol=1.0, r=0.8, lp=0.0):
    n = int(dur * SR)
    out = []
    last = 0.0
    for i in range(n):
        s = random.uniform(-1, 1)
        last = last + lp * (s - last) if lp > 0 else s
        out.append(last * env(i, n, a=0.002, r=r) * vol)
    return out


def mix(*layers):
    n = max(len(x) for x in layers)
    return [sum(x[i] if i < len(x) else 0.0 for x in layers) for i in range(n)]


def seq(*parts):
    out = []
    for p in parts:
        out.extend(p)
    return out


# --- weapons ---
write("shoot_pistol", mix(tone(880, 0.09, "square", slide=-0.6, vol=0.5), noise(0.07, 0.5, lp=0.4)))
write("shoot_smg", mix(tone(660, 0.06, "square", slide=-0.5, vol=0.4), noise(0.05, 0.45, lp=0.5)))
write("shoot_shotgun", mix(noise(0.22, 0.9, lp=0.25), tone(180, 0.18, "saw", slide=-0.5, vol=0.5)))
write("shoot_rifle", mix(tone(1200, 0.12, "saw", slide=-0.8, vol=0.5), noise(0.1, 0.6, lp=0.3)))
write("shoot_launcher", mix(tone(140, 0.25, "sine", slide=-0.4, vol=0.8), noise(0.2, 0.5, lp=0.15)))
write("shoot_magic", mix(tone(520, 0.18, "sine", slide=0.9, vol=0.5), tone(780, 0.18, "sine", slide=0.9, vol=0.3)))
write("enemy_shoot", mix(tone(440, 0.08, "square", slide=-0.4, vol=0.3), noise(0.05, 0.25, lp=0.5)))
# --- impacts ---
write("hit", mix(noise(0.06, 0.6, lp=0.5), tone(300, 0.05, "square", slide=-0.5, vol=0.3)))
write("explosion", mix(noise(0.5, 1.0, lp=0.12), tone(90, 0.4, "sine", slide=-0.5, vol=0.8)))
write("hurt", mix(tone(220, 0.2, "saw", slide=-0.5, vol=0.6), noise(0.12, 0.4, lp=0.3)))
write("enemy_die", mix(noise(0.25, 0.6, lp=0.2), tone(500, 0.22, "square", slide=-0.8, vol=0.35)))
# --- movement / world ---
write("dash", noise(0.16, 0.5, lp=0.6, r=0.9))
write("door_close", mix(tone(120, 0.18, "square", slide=-0.3, vol=0.6), noise(0.12, 0.5, lp=0.2)))
write("door_open", mix(tone(240, 0.15, "square", slide=0.4, vol=0.4), noise(0.1, 0.3, lp=0.4)))
write("chest_open", seq(tone(330, 0.07, "square", vol=0.4), tone(495, 0.07, "square", vol=0.4), tone(660, 0.12, "square", vol=0.4)))
write("stairs", seq(tone(200, 0.1, "sine", vol=0.5), tone(150, 0.1, "sine", vol=0.5), tone(100, 0.16, "sine", vol=0.5)))
# --- pickups / ui ---
write("coin", seq(tone(1100, 0.05, "square", vol=0.35), tone(1650, 0.09, "square", vol=0.35)))
write("heal", seq(tone(520, 0.08, "sine", vol=0.5), tone(780, 0.12, "sine", vol=0.5)))
write("upgrade", seq(tone(440, 0.08, "square", vol=0.4), tone(660, 0.08, "square", vol=0.4), tone(880, 0.16, "square", vol=0.4)))
write("click", tone(900, 0.04, "square", vol=0.3, r=0.8))
write("boss_roar", mix(tone(80, 0.6, "saw", slide=0.3, vol=0.8), noise(0.5, 0.5, lp=0.1)))
write("victory", seq(tone(523, 0.12, "square", vol=0.4), tone(659, 0.12, "square", vol=0.4), tone(784, 0.12, "square", vol=0.4), tone(1047, 0.3, "square", vol=0.4)))
write("defeat", seq(tone(392, 0.18, "saw", vol=0.4), tone(311, 0.18, "saw", vol=0.4), tone(233, 0.35, "saw", vol=0.4)))
print("audio done")