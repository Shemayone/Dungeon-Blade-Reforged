#!/usr/bin/env python3
"""Rebuild synthesized effects and ambience for Dungeon Blade.

    pip install numpy scipy soundfile
    python3 tools/audio/build_audio.py            # writes godot/audio
    python3 tools/audio/build_audio.py --only door_open,whisper

The game plays MIDI separately. Each synthesized sound is
built from noise, oscillators, plucked-string and struck-object models in
dsp.py. Every sound has its own random stream seeded from its name, so a
rebuild produces identical files and adding a sound never changes another.

Short positional effects are written as mono 16-bit WAV (cheap to decode,
played through AudioStreamPlayer2D). Loops, ambience and music are stereo Ogg
Vorbis. godot/audio/sounds.json lists every sound with its bus, loop flag,
variants and the game event it is meant for.
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile
import zlib

import numpy as np
import soundfile as sf

sys.path.insert(0, os.path.dirname(__file__))
from dsp import *  # noqa: E402,F401,F403

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT = os.path.join(ROOT, "godot", "audio")

REGISTRY = []


def sound(id, kind, bus, use, variants=1, loop=False, positional=True, volume_db=0.0, folder=None):
    """Register a generator. The function takes (rng, variant) and returns a
    float array (mono or stereo)."""
    def deco(fn):
        REGISTRY.append(dict(id=id, kind=kind, bus=bus, use=use, variants=variants, loop=loop,
                             positional=positional, volume_db=volume_db, folder=folder or kind, fn=fn))
        return fn
    return deco


def rng_for(name):
    return np.random.default_rng(zlib.crc32(name.encode()))


def midi(m):
    return 440.0 * 2 ** ((m - 69) / 12)


# ======================================================================
# Building blocks shared by several sounds
# ======================================================================


def thump(rng, f=90, dur=0.25, drop=0.5, noise=0.3):
    """Low body impact: a sine that falls in pitch plus a dull noise burst."""
    n = secs(dur)
    fr = f * (1 + drop * exp_decay(n, 0.04))
    x = sine(fr) * exp_decay(n, dur * 0.6)
    nb = lowpass(white(n, rng), 600) * exp_decay(n, 0.05) * noise
    return x + nb


def click(rng, f=3000, dur=0.02, q=3):
    n = secs(dur)
    return peak(white(n, rng) * exp_decay(n, dur * 0.5), f, q)


def stick_slip(rng, dur, rate_curve, body, jitter=0.15, grain=1.0):
    """Creak: a train of tiny slips at a varying rate through body resonances.
    rate_curve(t) gives slips per second at time t (0..1)."""
    n = secs(dur)
    x = np.zeros(n)
    t = 0.0
    while True:
        r = rate_curve(t / dur)
        t += (1.0 / max(r, 1.0)) * (1 + rng.uniform(-jitter, jitter))
        if t >= dur:
            break
        i = int(t * SR)
        x[i] += rng.uniform(0.5, 1.0) * grain
    x = signal_smear(x, rng)
    y = sum(g * peak(x, f, q) for f, g, q in body)
    return y


def signal_smear(x, rng):
    k = np.exp(-np.arange(40) / 6.0) * np.sign(rng.standard_normal(40))
    return np.convolve(x, k)[:len(x)]


WOOD = [(180, 1.0, 6), (420, 0.8, 8), (950, 0.6, 9), (1900, 0.35, 10), (3100, 0.15, 10)]
HEAVY_WOOD = [(110, 1.0, 5), (260, 0.9, 7), (610, 0.6, 8), (1300, 0.3, 9)]


def metal_partials(f0, rng, n=7, t60=0.6, spread=(1.0, 2.76, 5.40, 8.93, 13.3, 2.0, 3.9)):
    return [(f0 * r * (1 + rng.uniform(-0.02, 0.02)), 1.0 / (1 + i * 0.6), t60 / (1 + i * 0.35))
            for i, r in enumerate(spread[:n])]


def clang(rng, f0=520, dur=1.0, t60=0.7, bright=1.0):
    n = secs(dur)
    x = modal(n, metal_partials(f0, rng, t60=t60), rng)
    tr = highpass(white(secs(0.01), rng), 2000) * exp_decay(secs(0.01), 0.004)
    x[:len(tr)] += tr * 0.8
    return x


def stone_knock(rng, f=300, dur=0.15):
    n = secs(dur)
    parts = [(f * r, a, dur * d) for r, a, d in [(1, 1, 0.25), (2.3, 0.6, 0.15), (3.9, 0.4, 0.1), (5.6, 0.2, 0.06)]]
    x = modal(n, parts, rng, 0.05)
    x += bandpass(white(n, rng), f, f * 8) * exp_decay(n, 0.02) * 0.6
    return x


def whoosh(rng, dur=0.3, f_lo=400, f_hi=2500, q=2.5, shape=0.5):
    n = secs(dur)
    t = np.linspace(0, 1, n)
    env = np.exp(-((t - shape) ** 2) / 0.03)
    fr = f_lo + (f_hi - f_lo) * np.sin(np.pi * np.clip(t, 0, 1)) ** 2
    x = sweep_filter(pink(n, rng), fr, "peak", q=q, block=128)
    return x * env


def bell(rng, f0=110, dur=6.0, t60=4.0):
    """Minor-third bell: hum, prime, tierce, quint, nominal and upper partials."""
    ratios = [(0.5, 0.6, 1.4), (1.0, 1.0, 1.0), (1.19, 0.55, 0.8), (1.5, 0.45, 0.7),
              (2.0, 0.6, 0.6), (2.52, 0.3, 0.4), (2.67, 0.25, 0.35), (3.01, 0.2, 0.3),
              (4.16, 0.12, 0.2), (5.43, 0.08, 0.15)]
    n = secs(dur)
    x = modal(n, [(f0 * r, a, t60 * d) for r, a, d in ratios], rng, 0.003)
    tr = bandpass(white(secs(0.03), rng), 800, 6000) * exp_decay(secs(0.03), 0.01)
    x[:len(tr)] += tr * 0.5
    return x


def frame_drum(rng, f=85, dur=0.6, slap=0.4):
    n = secs(dur)
    fr = f * (1 + 0.25 * exp_decay(n, 0.05))
    x = sine(fr) * exp_decay(n, dur * 0.6)
    for r, a in [(1.59, 0.35), (2.14, 0.2), (2.30, 0.15), (2.65, 0.1)]:
        x += a * sine(fr * r) * exp_decay(n, dur * 0.25)
    x += lowpass(white(n, rng), 2500) * exp_decay(n, 0.02) * slap
    return x


def breath(rng, dur, vowel="a", lo=300, hi=4000):
    n = secs(dur)
    x = bandpass(white(n, rng), lo, hi)
    return formant(x, VOWELS[vowel], 4) * 0.6 + x * 0.2


def rough_voice(rng, dur, f0, vowels, rough=25.0, noise=0.4, glide=0.0):
    """Throaty non-human voice: buzzy source, amplitude roughness, formants."""
    n = secs(dur)
    jit = smooth_random(n, 12, rng, -0.04, 0.04)
    fr = f0 * (1 + jit) * (1 + glide * np.linspace(0, 1, n))
    src = saw(fr, harmonics=60)
    am = 0.6 + 0.4 * np.abs(np.sin(phase(rough + 6 * jit * 25)))
    src = src * am + noise * white(n, rng)
    return vowel_morph(src, vowels, q=5)


def syllables(rng, dur, rate=5.0, gap=0.35):
    """Envelope made of short syllable humps."""
    n = secs(dur)
    env = np.zeros(n)
    t = rng.uniform(0, 0.05)
    while t < dur:
        L = rng.uniform(0.6, 1.4) / rate
        a = int(t * SR)
        b = min(n, int((t + L) * SR))
        if b > a:
            env[a:b] += np.sin(np.linspace(0, np.pi, b - a)) ** 1.5 * rng.uniform(0.5, 1.0)
        t += L + (rng.uniform(0.05, gap) if rng.random() < 0.6 else 0.02)
    return env


# ======================================================================
# Movement
# ======================================================================


@sound("step_stone", "sfx", "SFX", "Looter step on flagstones and crypt floors", variants=4, volume_db=-8)
def step_stone(rng, v):
    n = secs(0.18)
    x = np.zeros(n)
    heel = bandpass(white(secs(0.03), rng), 300, 4000) * exp_decay(secs(0.03), 0.01)
    toe = bandpass(white(secs(0.04), rng), 500, 6000) * exp_decay(secs(0.04), 0.012)
    place(x, heel, 0)
    place(x, toe * rng.uniform(0.4, 0.7), secs(rng.uniform(0.04, 0.07)))
    x += thump(rng, rng.uniform(70, 95), 0.18, 0.3, 0.2)[:n] * 0.5
    grit = highpass(white(n, rng), 3000) * (rng.random(n) < 0.004) * 3
    return x + grit * exp_decay(n, 0.06)


@sound("step_earth", "sfx", "SFX", "Looter step on turf, soil and the trail", variants=4, volume_db=-10)
def step_earth(rng, v):
    n = secs(0.25)
    x = lowpass(white(n, rng), 1200) * adsr(n, 0.005, 0.06, 0.3, 0.12)
    crunch = bandpass(white(n, rng) * (rng.random(n) < 0.02), 1500, 7000) * adsr(n, 0.01, 0.1, 0.2, 0.1)
    return x + crunch * 1.5 + thump(rng, 60, 0.25, 0.2, 0.1)[:n] * 0.6


@sound("step_water", "sfx", "SFX", "Step through a flooded stretch", variants=3, volume_db=-8)
def step_water(rng, v):
    n = secs(0.45)
    x = bandpass(white(n, rng), 300, 3000) * adsr(n, 0.01, 0.12, 0.2, 0.25)
    for _ in range(rng.integers(3, 7)):
        f = rng.uniform(400, 1400)
        m = secs(0.05)
        bub = sine(f * (1 + 2 * np.linspace(0, 1, m) ** 2)) * exp_decay(m, 0.03)
        place(x, bub * rng.uniform(0.2, 0.5), secs(rng.uniform(0.02, 0.3)))
    return x


@sound("step_logs", "sfx", "SFX", "Step on the split logs over the marsh", variants=4, volume_db=-9)
def step_logs(rng, v):
    n = secs(0.3)
    x = np.zeros(n)
    m = secs(0.12)
    for at, loud in ((0, 1.0), (rng.uniform(0.05, 0.09), rng.uniform(0.3, 0.6))):
        f = rng.uniform(150, 230)
        knock = sine(np.full(m, f)) * exp_decay(m, 0.022) + sine(np.full(m, f * 2.7)) * exp_decay(m, 0.01) * 0.4
        place(x, knock * loud, secs(at))
    # The log gives, and the mire gives with it.
    x += lowpass(white(n, rng), 700) * adsr(n, 0.05, 0.08, 0.25, 0.14) * 0.35
    return x


def hoof(rng, heavy):
    """One shod foot set down on turf: the weight, and a dull knock."""
    n = secs(0.16)
    x = thump(rng, rng.uniform(58, 72), 0.16, 0.3, 0.12)[:n] * 0.9 * heavy
    f = rng.uniform(210, 290)
    m = secs(0.05)
    place(x, sine(np.full(m, f)) * exp_decay(m, 0.012) * 0.45, 0)
    return x + lowpass(white(n, rng), 1500) * adsr(n, 0.003, 0.03, 0.25, 0.09) * 0.6


@sound("hooves_walk", "sfx", "SFX", "A step of a horse or a mule with the looter up", variants=4, volume_db=-9)
def hooves_walk(rng, v):
    x = np.zeros(secs(0.4))
    place(x, hoof(rng, 1.0), 0)
    place(x, hoof(rng, 0.8) * rng.uniform(0.6, 0.8), secs(rng.uniform(0.14, 0.18)))
    return x


@sound("hooves_run", "sfx", "SFX", "A stride of a horse at the gallop", variants=4, volume_db=-7)
def hooves_run(rng, v):
    x = np.zeros(secs(0.42))
    for at, loud in ((0, 0.7), (0.075, 0.8), (0.15, 1.0)):
        place(x, hoof(rng, 1.2) * loud, secs(max(0.0, at + rng.uniform(-0.008, 0.008))))
    return x


@sound("mail_jingle", "sfx", "SFX", "Layered on each step while wearing chainmail", variants=3, volume_db=-14)
def mail_jingle(rng, v):
    n = secs(0.3)
    x = np.zeros(n)
    for _ in range(40):
        m = secs(0.03)
        f = rng.uniform(3500, 9000)
        p = sine(f, m) * exp_decay(m, 0.015)
        place(x, p * rng.uniform(0.1, 0.4), secs(abs(rng.normal(0.07, 0.05))))
    return x


@sound("stairs", "sfx", "SFX", "Taking a stair or shaft between levels", positional=False, volume_db=-6)
def stairs(rng, v):
    ir = reverb_ir(1.6, rng, 3000, stereo=False)
    x = np.zeros(secs(1.6))
    for i in range(5):
        s = step_stone(rng, 0) * (1 - i * 0.12)
        place(x, s, secs(0.28 * i))
    x = lowpass(x, 5000)
    return wet(x, ir, 0.35)


# ======================================================================
# Doors, containers, structures
# ======================================================================


@sound("door_open", "sfx", "SFX", "Wooden door swings open", variants=2, volume_db=-4)
def door_open(rng, v):
    d = rng.uniform(0.8, 1.2)
    a, b = rng.uniform(60, 120), rng.uniform(150, 320)
    creak = stick_slip(rng, d, lambda t: a + (b - a) * np.sin(np.pi * t), WOOD)
    creak *= adsr(len(creak), 0.08, 0.2, 0.8, 0.3) * smooth_random(len(creak), 6, rng, 0.35, 1.0)
    latch = click(rng, 2500, 0.03, 2) * 0.5
    x = np.zeros(len(creak) + secs(0.1))
    place(x, latch, 0)
    place(x, creak * 1.0, secs(0.05))
    return x


@sound("door_close", "sfx", "SFX", "Wooden door shut", variants=2, volume_db=-4)
def door_close(rng, v):
    creak = stick_slip(rng, 0.35, lambda t: 200 - 120 * t, WOOD) * adsr(secs(0.35), 0.05, 0.1, 0.7, 0.1) * 0.4
    hit = sum(g * peak(thump(rng, 70, 0.5, 0.4, 0.8), f, q) for f, g, q in HEAVY_WOOD) * 0.6
    hit += thump(rng, 65, 0.5, 0.4, 0.5)
    x = np.zeros(secs(0.95))
    place(x, creak, 0)
    place(x, hit, secs(0.33))
    place(x, click(rng, 2200, 0.03, 2), secs(0.36))
    return x


@sound("door_stuck", "sfx", "SFX", "Failed attempt to force a stuck door: it judders and holds", volume_db=-4)
def door_stuck(rng, v):
    x = np.zeros(secs(0.8))
    for i in range(3):
        h = sum(g * peak(thump(rng, 80, 0.25, 0.3, 1.0), f, q) for f, g, q in HEAVY_WOOD) * 0.5
        place(x, h * (1 - i * 0.25), secs(0.12 * i + rng.uniform(0, 0.03)))
        place(x, click(rng, rng.uniform(1800, 3500), 0.02, 3) * 0.8, secs(0.12 * i + 0.02))
    return x


@sound("door_burst", "sfx", "SFX", "A stuck door forced open with Might", volume_db=-2)
def door_burst(rng, v):
    x = np.zeros(secs(1.4))
    bang = thump(rng, 75, 0.6, 0.6, 1.2) + sum(g * peak(white(secs(0.6), rng) * exp_decay(secs(0.6), 0.08), f, q) for f, g, q in HEAVY_WOOD) * 0.5
    place(x, bang, 0)
    splinter = stick_slip(rng, 0.25, lambda t: 900 - 600 * t, WOOD, 0.4) * exp_decay(secs(0.25), 0.15)
    place(x, splinter * 0.5, secs(0.01))
    place(x, door_open(rng, 0) * 0.6, secs(0.25))
    return x


@sound("chest_open", "sfx", "SFX", "Chest lid lifted", variants=2, volume_db=-5)
def chest_open(rng, v):
    x = np.zeros(secs(0.9))
    place(x, click(rng, 3000, 0.03, 2) * 1.2, 0)
    place(x, click(rng, 1800, 0.03, 2) * 0.8, secs(0.05))
    cr = stick_slip(rng, 0.5, lambda t: 140 + 140 * t, WOOD) * adsr(secs(0.5), 0.05, 0.1, 0.8, 0.15)
    place(x, cr * 0.45, secs(0.12))
    place(x, thump(rng, 120, 0.2, 0.2, 0.6) * 0.4, secs(0.65))
    return x


@sound("chest_close", "sfx", "SFX", "Chest lid dropped shut", volume_db=-5)
def chest_close(rng, v):
    x = np.zeros(secs(0.5))
    h = sum(g * peak(thump(rng, 100, 0.4, 0.4, 1.0), f, q) for f, g, q in WOOD) * 0.5
    place(x, h + thump(rng, 95, 0.4, 0.3, 0.4) * 0.6, 0)
    place(x, click(rng, 2600, 0.02, 3) * 0.6, secs(0.02))
    return x


@sound("stone_lid", "sfx", "SFX", "Sarcophagus lid pried and slid aside: long stone grind and a heavy settle", volume_db=-2)
def stone_lid(rng, v):
    d = 2.2
    n = secs(d)
    grains = (rng.random(n) < 0.03) * rng.uniform(0.3, 1, n)
    grind = bandpass(brown(n, rng) * 0.6 + signal_smear(grains, rng) * 2, 120, 1800)
    grind = peak(grind, 340, 2) + peak(grind, 900, 3) * 0.5 + grind * 0.3
    speed = smooth_random(n, 5, rng, 0.4, 1.0)
    grind *= speed * adsr(n, 0.3, 0.2, 0.85, 0.4)
    x = np.zeros(secs(3.2))
    place(x, grind, 0)
    settle = add(thump(rng, 52, 1.0, 0.5, 1.2), stone_knock(rng, 180, 0.5) * 0.6)
    place(x, settle, secs(d - 0.05))
    dust = highpass(white(secs(0.8), rng), 2500) * exp_decay(secs(0.8), 0.4) * 0.08
    place(x, dust, secs(d))
    return x


@sound("urn_break", "sfx", "SFX", "Clay urn or jar smashed open", variants=2, volume_db=-3)
def urn_break(rng, v):
    x = np.zeros(secs(1.2))
    crack = modal(secs(0.15), [(rng.uniform(900, 1300) * r, a, 0.06) for r, a in [(1, 1), (2.2, 0.7), (3.7, 0.5), (5.1, 0.3)]], rng)
    place(x, crack + thump(rng, 140, 0.15, 0.4, 0.8)[:len(crack)] * 0.7, 0)
    for _ in range(30):
        t = abs(rng.normal(0.05, 0.25))
        f = rng.uniform(1800, 7000)
        shard = modal(secs(0.08), [(f, 1, 0.04), (f * 2.3, 0.5, 0.02)], rng)
        place(x, shard * rng.uniform(0.05, 0.35) * np.exp(-t * 2), secs(t))
    return x


@sound("coins", "sfx", "SFX", "Coins or small metal goods gathered from a container", variants=3, volume_db=-6)
def coins(rng, v):
    x = np.zeros(secs(0.9))
    k = rng.integers(8, 18)
    for _ in range(k):
        f = rng.uniform(2500, 5500)
        c = modal(secs(0.25), [(f, 1, 0.18), (f * 2.42, 0.5, 0.12), (f * 3.89, 0.3, 0.08)], rng)
        place(x, c * rng.uniform(0.1, 0.4), secs(abs(rng.normal(0.12, 0.12))))
    return x


@sound("item_take", "sfx", "SFX", "Item lifted into the pack: cloth and leather rustle", variants=3, volume_db=-10)
def item_take(rng, v):
    n = secs(0.28)
    t = np.linspace(0, 1, n)
    fr = 1200 + 2500 * t
    x = sweep_filter(white(n, rng), fr, "peak", q=1.2) * np.sin(np.pi * t) ** 2
    return add(x, thump(rng, 160, 0.1, 0.2, 0.3) * 0.2)


@sound("item_drop", "sfx", "SFX", "Item set down on the floor", variants=2, volume_db=-8)
def item_drop(rng, v):
    x = thump(rng, rng.uniform(110, 160), 0.25, 0.4, 0.8) * 0.8
    x[:secs(0.15)] += bandpass(white(secs(0.15), rng), 400, 3000) * exp_decay(secs(0.15), 0.04) * 0.4
    return x


@sound("item_drop_metal", "sfx", "SFX", "Weapon, armour or tool dropped on stone", variants=2, volume_db=-8)
def item_drop_metal(rng, v):
    x = clang(rng, rng.uniform(700, 1100), 0.9, 0.35) * 0.5
    place(x, clang(rng, rng.uniform(900, 1400), 0.5, 0.2) * 0.25, secs(rng.uniform(0.08, 0.14)))
    x[:secs(0.25)] += thump(rng, 130, 0.25, 0.3, 0.6) * 0.5
    return x


@sound("item_equip", "sfx", "SFX", "Gear strapped on or taken in hand", volume_db=-10)
def item_equip(rng, v):
    x = item_take(rng, 0) * 0.6
    place(x, click(rng, 1800, 0.04, 2) * 0.7, secs(0.18))
    return x


# ======================================================================
# Tools and obstacles
# ======================================================================


@sound("pick_strike", "sfx", "SFX", "Pickaxe on stone: capstone, bricked wall, lid", variants=3, volume_db=-2)
def pick_strike(rng, v):
    x = np.zeros(secs(0.9))
    place(x, clang(rng, rng.uniform(1100, 1500), 0.6, 0.25) * 0.5, 0)
    place(x, stone_knock(rng, rng.uniform(250, 380), 0.3), 0)
    place(x, thump(rng, 80, 0.3, 0.4, 0.8) * 0.7, 0)
    for _ in range(rng.integers(4, 9)):
        place(x, stone_knock(rng, rng.uniform(900, 2500), 0.05) * rng.uniform(0.05, 0.2), secs(rng.uniform(0.05, 0.45)))
    return x


@sound("shovel_dig", "sfx", "SFX", "Shovel bites into soil: digging out a buried entrance", variants=3, volume_db=-5)
def shovel_dig(rng, v):
    n = secs(0.55)
    x = np.zeros(secs(0.9))
    grains = (rng.random(n) < 0.05) * rng.uniform(0.2, 1.0, n)
    scrape = bandpass(signal_smear(grains, rng) + white(n, rng) * 0.4, 300, 2500) * adsr(n, 0.02, 0.15, 0.6, 0.25)
    place(x, click(rng, 2400, 0.03, 4) * 0.8, 0)
    place(x, scrape * 0.6, secs(0.01))
    throw = lowpass(white(secs(0.3), rng), 900) * adsr(secs(0.3), 0.02, 0.1, 0.4, 0.15) * 0.5
    place(x, throw, secs(0.55))
    return x


@sound("rubble_fall", "sfx", "SFX", "Rubble cleared or a ceiling stretch coming down", volume_db=-2)
def rubble_fall(rng, v):
    d = 1.8
    x = np.zeros(secs(d + 0.4))
    rumble = lowpass(brown(secs(d), rng), 250) * adsr(secs(d), 0.05, 0.5, 0.5, 1.0)
    place(x, rumble * 0.8, 0)
    for _ in range(70):
        t = rng.uniform(0, 1) ** 1.6 * d
        place(x, stone_knock(rng, rng.uniform(180, 1400), rng.uniform(0.06, 0.2)) * rng.uniform(0.1, 0.5) * (1 - t / d * 0.6), secs(t))
    return x


@sound("wall_break", "sfx", "SFX", "A bricked wall or capstone gives way", volume_db=0)
def wall_break(rng, v):
    x = np.zeros(secs(2.6))
    place(x, thump(rng, 50, 1.0, 0.8, 1.5) * 1.2, 0)
    place(x, highpass(white(secs(0.05), rng), 800) * exp_decay(secs(0.05), 0.02) * 1.2, 0)
    place(x, rubble_fall(rng, 0) * 0.9, secs(0.05))
    return x


@sound("capstone_crack", "sfx", "SFX", "A sealing stone cracks under the pick but holds", volume_db=-2)
def capstone_crack(rng, v):
    x = np.zeros(secs(1.2))
    place(x, highpass(white(secs(0.03), rng), 1000) * exp_decay(secs(0.03), 0.01) * 1.5, 0)
    place(x, thump(rng, 45, 1.0, 0.3, 0.6), 0)
    for i in range(6):
        place(x, stone_knock(rng, rng.uniform(600, 1800), 0.04) * 0.3, secs(0.01 + i * rng.uniform(0.008, 0.02)))
    return x


@sound("rope_climb", "sfx", "SFX", "Climbing a rope up or down a shaft", variants=2, volume_db=-8)
def rope_climb(rng, v):
    x = np.zeros(secs(1.2))
    for i in range(3):
        cr = stick_slip(rng, 0.25, lambda t: 60 + 40 * t, [(250, 1, 4), (600, 0.6, 5), (1200, 0.3, 6)]) * adsr(secs(0.25), 0.02, 0.08, 0.6, 0.1)
        place(x, cr * 0.5, secs(i * 0.38 + rng.uniform(0, 0.04)))
        place(x, item_take(rng, 0) * 0.4, secs(i * 0.38 + 0.12))
    return x


@sound("rope_drop", "sfx", "SFX", "Rope tied off and thrown down a shaft", volume_db=-6)
def rope_drop(rng, v):
    x = np.zeros(secs(1.3))
    place(x, whoosh(rng, 0.6, 200, 900, 1.5, 0.4) * 0.7, 0)
    place(x, lowpass(thump(rng, 90, 0.3, 0.2, 1.2), 1500) * 0.5, secs(0.75))
    return x


@sound("crowbar_pry", "sfx", "SFX", "Crowbar forcing a lid, door or portcullis", volume_db=-4)
def crowbar_pry(rng, v):
    d = 1.3
    n = secs(d)
    strain = stick_slip(rng, d, lambda t: 90 + 380 * t ** 2, [(320, 1, 5), (760, 0.7, 6), (1650, 0.4, 7), (2900, 0.3, 8)], 0.3)
    strain *= adsr(n, 0.1, 0.3, 0.8, 0.05)
    x = np.zeros(secs(1.9))
    place(x, clang(rng, 1300, 0.3, 0.15) * 0.4, 0)
    place(x, strain * 1.2, secs(0.05))
    place(x, thump(rng, 90, 0.5, 0.6, 1.0) + clang(rng, 900, 0.5, 0.3) * 0.3, secs(d))
    return x


@sound("chalk_mark", "sfx", "SFX", "Chalk scratched on a wall", volume_db=-12)
def chalk_mark(rng, v):
    n = secs(0.6)
    x = np.zeros(n)
    for i in range(3):
        m = secs(rng.uniform(0.1, 0.16))
        s = bandpass(white(m, rng), 2000, 9000) * np.sin(np.linspace(0, np.pi, m)) * (0.6 + 0.4 * sine(rng.uniform(30, 60), m))
        place(x, s, secs(i * 0.18))
    return x


# ======================================================================
# Light
# ======================================================================


def crackle(rng, n, density=12.0, lo=1500, hi=8000):
    x = np.zeros(n)
    k = rng.poisson(density * n / SR)
    for _ in range(k):
        m = secs(rng.uniform(0.002, 0.012))
        p = bandpass(white(m, rng), lo, hi) * exp_decay(m, m / SR * 0.5)
        place(x, p * rng.uniform(0.1, 1.0) ** 2, rng.integers(0, n))
    return x


@sound("torch_light", "sfx", "SFX", "Torch or lamp lit", volume_db=-4)
def torch_light(rng, v):
    x = np.zeros(secs(1.3))
    place(x, click(rng, 4500, 0.02, 2) * 0.6, 0)
    place(x, click(rng, 3800, 0.02, 2) * 0.5, secs(0.07))
    w = whoosh(rng, 0.7, 250, 1500, 1.2, 0.3) * 1.2
    place(x, w, secs(0.12))
    n = secs(1.0)
    place(x, crackle(rng, n, 25) * adsr(n, 0.2, 0.3, 0.5, 0.4) * 0.5 + lowpass(pink(n, rng), 400) * adsr(n, 0.15, 0.3, 0.3, 0.5) * 0.2, secs(0.3))
    return x


@sound("torch_out", "sfx", "SFX", "Torch burns out or is snuffed", volume_db=-6)
def torch_out(rng, v):
    n = secs(1.1)
    hiss = highpass(white(n, rng), 2500) * exp_decay(n, 0.6) * 0.3
    x = hiss + crackle(rng, n, 10) * exp_decay(n, 0.3) * 0.4
    x[:secs(0.15)] += whoosh(rng, 0.15, 300, 800, 1.2, 0.3) * 0.6
    return x


@sound("lamp_fill", "sfx", "SFX", "Oil poured into a lamp", volume_db=-8)
def lamp_fill(rng, v):
    x = np.zeros(secs(1.4))
    for i in range(7):
        f = 260 + i * 35 + rng.uniform(-20, 20)
        m = secs(0.12)
        g = sine(f * (1 + 0.8 * np.linspace(0, 1, m))) * np.sin(np.linspace(0, np.pi, m))
        place(x, g * 0.4, secs(0.15 * i + rng.uniform(0, 0.03)))
    x[:secs(1.2)] += lowpass(white(secs(1.2), rng), 1800) * 0.04
    return x


@sound("loop_torch", "loop", "SFX", "Held torch burning: loop under the player while lit", loop=True, volume_db=-16)
def loop_torch(rng, v):
    L = secs(6.0)
    n = L + secs(1.0)
    roar = lowpass(pink(n, rng), 500) * smooth_random(n, 3, rng, 0.5, 1.0) * 0.4
    x = roar + crackle(rng, n, 18) * 0.6
    return fold_loop(x, L, secs(1.0))


# ======================================================================
# Combat
# ======================================================================


@sound("swing", "sfx", "SFX", "Weapon swung: strike, aimed blow", variants=3, volume_db=-6)
def swing(rng, v):
    return whoosh(rng, rng.uniform(0.22, 0.3), 300, rng.uniform(1800, 3200), 2.5, 0.55)


@sound("swing_heavy", "sfx", "SFX", "Heavy blow or two-handed weapon swung", variants=2, volume_db=-4)
def swing_heavy(rng, v):
    return whoosh(rng, 0.45, 150, 1300, 2.0, 0.6) * 1.2


@sound("hit_flesh", "sfx", "SFX", "A blow lands on a living or fleshy body", variants=3, volume_db=-3)
def hit_flesh(rng, v):
    n = secs(0.3)
    x = thump(rng, rng.uniform(85, 120), 0.3, 0.8, 0.5)
    x += lowpass(white(n, rng), 1500) * exp_decay(n, 0.05) * 0.6
    sl = bandpass(white(secs(0.08), rng), 600, 2500) * exp_decay(secs(0.08), 0.03)
    place(x, sl * 0.4, secs(0.005))
    return x


@sound("hit_bone", "sfx", "SFX", "A blow lands on bone: skeletons and the risen dead", variants=3, volume_db=-3)
def hit_bone(rng, v):
    x = np.zeros(secs(0.6))
    knock = modal(secs(0.2), [(rng.uniform(550, 750) * r, a, d) for r, a, d in [(1, 1, 0.07), (2.4, 0.7, 0.05), (4.1, 0.4, 0.03)]], rng)
    place(x, knock, 0)
    place(x, highpass(white(secs(0.01), rng), 2000) * 1.2, 0)
    for _ in range(rng.integers(5, 10)):
        place(x, click(rng, rng.uniform(1200, 3500), 0.03, 5) * rng.uniform(0.1, 0.4), secs(rng.uniform(0.03, 0.35)))
    return x


@sound("hit_metal", "sfx", "SFX", "A blow on armour, or blade on blade in a parry", variants=3, volume_db=-5)
def hit_metal(rng, v):
    x = clang(rng, rng.uniform(450, 800), 1.0, 0.6)
    x[:secs(0.15)] += thump(rng, 120, 0.15, 0.4, 0.6) * 0.5
    return x


@sound("block_shield", "sfx", "SFX", "A blow caught on a shield", variants=2, volume_db=-4)
def block_shield(rng, v):
    hit = thump(rng, 110, 0.4, 0.5, 1.0)
    x = sum(g * peak(hit, f, q) for f, g, q in WOOD) * 0.5 + hit * 0.5
    rim = clang(rng, 1000, 0.4, 0.2) * 0.15
    place(x, rim, 0)
    return x


@sound("miss", "sfx", "SFX", "An attack misses", variants=2, volume_db=-8)
def miss(rng, v):
    return whoosh(rng, 0.18, 800, 4000, 3, 0.5)


@sound("bow_shot", "sfx", "SFX", "Bow loosed", variants=2, volume_db=-4)
def bow_shot(rng, v):
    x = np.zeros(secs(0.7))
    s = pluck(rng.uniform(95, 115), 0.4, rng, 0.2, 0.98) * exp_decay(secs(0.4), 0.15)
    place(x, s * 0.6 + thump(rng, 140, 0.4, 0.3, 0.4) * 0.3, 0)
    place(x, whoosh(rng, 0.3, 1200, 5000, 3, 0.3) * 0.5, secs(0.02))
    return x


@sound("crossbow_shot", "sfx", "SFX", "Crossbow let off", variants=2, volume_db=-3)
def crossbow_shot(rng, v):
    x = np.zeros(secs(0.6))
    # The nut lets go, the steel slaps home and the stock takes the knock.
    place(x, click(rng, rng.uniform(1500, 2100), 0.03, 5) * 0.5, 0)
    s = pluck(rng.uniform(150, 180), 0.25, rng, 0.35, 0.97) * exp_decay(secs(0.25), 0.05)
    place(x, s * 0.7 + thump(rng, 170, 0.25, 0.25, 0.7) * 0.8, secs(0.012))
    place(x, whoosh(rng, 0.2, 1800, 6000, 3, 0.25) * 0.4, secs(0.03))
    return x


@sound("crossbow_wind", "sfx", "SFX", "Crossbow drawn: creak, ratchet and the catch", variants=2, volume_db=-8)
def crossbow_wind(rng, v):
    x = np.zeros(secs(1.1))
    creak = bandpass(white(secs(0.8), rng), 250, 900) * smooth_random(secs(0.8), 14, rng, 0.0, 1.0)
    place(x, creak * 0.25, secs(0.05))
    at = 0.05
    for k in range(7):
        place(x, click(rng, rng.uniform(1300, 1700) + 40 * k, 0.03, 5) * rng.uniform(0.35, 0.5), secs(at))
        at += rng.uniform(0.09, 0.12)
    place(x, thump(rng, 260, 0.12, 0.3, 0.7) * 0.5 + click(rng, 2200, 0.12, 5) * 0.6, secs(at + 0.04))
    return x


@sound("sling_shot", "sfx", "SFX", "Sling whirled and a stone let go", variants=2, volume_db=-5)
def sling_shot(rng, v):
    x = np.zeros(secs(0.9))
    at = 0.0
    for k in range(3):
        place(x, whoosh(rng, 0.2, 250, 1100 + 400 * k, 2.5, 0.5) * (0.35 + 0.15 * k), secs(at))
        at += 0.17 - 0.03 * k
    place(x, pluck(rng.uniform(210, 250), 0.1, rng, 0.4, 0.95) * exp_decay(secs(0.1), 0.02) * 0.6, secs(at))
    place(x, whoosh(rng, 0.25, 1200, 4500, 3, 0.25) * 0.5, secs(at))
    return x


@sound("arrow_hit", "sfx", "SFX", "Arrow or dart strikes wood, earth or bone", variants=2, volume_db=-5)
def arrow_hit(rng, v):
    x = thump(rng, 200, 0.3, 0.3, 0.6) * 0.8
    vib = sine(rng.uniform(55, 75), secs(0.3)) * exp_decay(secs(0.3), 0.2)
    buzz = sum(g * peak(white(secs(0.3), rng) * (1 + vib), f, q) for f, g, q in WOOD) * exp_decay(secs(0.3), 0.15) * 0.4
    return x + buzz


@sound("hurt", "sfx", "SFX", "The looter takes a wound: impact and a sharp breath", variants=3, volume_db=-3, positional=False)
def hurt(rng, v):
    x = np.zeros(secs(0.7))
    place(x, thump(rng, 90, 0.3, 0.6, 0.6) * 0.6, 0)
    g = rough_voice(rng, 0.35, rng.uniform(105, 135), ["a", "o"], rough=30, noise=0.8, glide=-0.15)
    g *= adsr(len(g), 0.01, 0.1, 0.5, 0.2)
    place(x, lowpass(g, 3000) * 0.5, secs(0.03))
    br = breath(rng, 0.25, "o") * adsr(secs(0.25), 0.01, 0.05, 0.4, 0.15) * 0.35
    place(x, br, secs(0.33))
    return x


@sound("fall_body", "sfx", "SFX", "A body or heavy sack hits the floor", variants=2, volume_db=-3)
def fall_body(rng, v):
    x = np.zeros(secs(0.9))
    place(x, thump(rng, 70, 0.6, 0.4, 1.2), 0)
    place(x, thump(rng, 90, 0.3, 0.3, 0.8) * 0.5, secs(0.09))
    place(x, item_take(rng, 0) * 0.3, secs(0.05))
    return x


@sound("death", "sfx", "SFX", "The looter dies: last breath and a falling body", positional=False, volume_db=-2)
def death(rng, v):
    x = np.zeros(secs(2.4))
    br = breath(rng, 1.3, "a", 200, 3000) * adsr(secs(1.3), 0.05, 0.4, 0.5, 0.8)
    br *= np.linspace(1.0, 0.6, len(br))
    place(x, br * 0.5, 0)
    place(x, fall_body(rng, 0), secs(0.9))
    return x


# ======================================================================
# Creatures
# ======================================================================


@sound("rat_squeak", "sfx", "SFX", "Rat pack: squeaks", variants=3, volume_db=-8)
def rat_squeak(rng, v):
    x = np.zeros(secs(0.6))
    t = 0.0
    for _ in range(rng.integers(2, 5)):
        m = secs(rng.uniform(0.04, 0.1))
        f0 = rng.uniform(3200, 5200)
        fr = f0 * (1 + 0.25 * np.sin(np.linspace(0, np.pi, m))) * (1 + 0.04 * sine(70, m))
        s = (sine(fr) + 0.3 * sine(fr * 2)) * np.sin(np.linspace(0, np.pi, m)) ** 2
        place(x, s * rng.uniform(0.4, 1), secs(t))
        t += m / SR + rng.uniform(0.02, 0.1)
    return x


@sound("rat_scurry", "sfx", "SFX", "Rat pack: claws skittering over stone", variants=2, volume_db=-12)
def rat_scurry(rng, v):
    n = secs(0.7)
    x = np.zeros(n)
    t = 0.0
    while t < 0.65:
        place(x, click(rng, rng.uniform(3000, 7000), 0.006, 4) * rng.uniform(0.3, 1), secs(t))
        t += rng.uniform(0.012, 0.035)
    return x * adsr(n, 0.08, 0.1, 0.9, 0.2)


@sound("bone_rattle", "sfx", "SFX", "Bone-walker moving: dry rattle of loose bones", variants=3, volume_db=-6)
def bone_rattle(rng, v):
    x = np.zeros(secs(0.6))
    t = 0.0
    for _ in range(rng.integers(10, 20)):
        f = rng.uniform(700, 2600)
        k = modal(secs(0.05), [(f, 1, 0.025), (f * 2.3, 0.5, 0.015)], rng)
        place(x, k * rng.uniform(0.2, 1), secs(t))
        t += abs(rng.normal(0.03, 0.02))
    x += thump(rng, 120, 0.6, 0.3, 0.3)[:len(x)] * 0.2
    return x


@sound("bone_collapse", "sfx", "SFX", "Bone-walker destroyed: the skeleton falls apart", volume_db=-3)
def bone_collapse(rng, v):
    x = np.zeros(secs(1.6))
    for i in range(4):
        place(x, bone_rattle(rng, 0) * (1 - i * 0.15), secs(i * 0.18 + rng.uniform(0, 0.05)))
    place(x, hit_bone(rng, 0) * 0.6, 0)
    place(x, thump(rng, 100, 0.4, 0.3, 0.6) * 0.4, secs(0.6))
    return x


@sound("ghoul_growl", "sfx", "SFX", "Ghoul or barrow lord senses the looter: wet, rasping growl", variants=2, volume_db=-4)
def ghoul_growl(rng, v):
    d = rng.uniform(1.1, 1.5)
    g = rough_voice(rng, d, rng.uniform(62, 78), ["o", "a", "o", "u"], rough=rng.uniform(18, 30), noise=0.9)
    g *= adsr(len(g), 0.15, 0.3, 0.8, 0.4)
    g = soft_clip(normalize(g, 0) * 1.5, 2)
    return lowpass(g, 2600) + highpass(white(len(g), rng), 3000) * 0.03 * adsr(len(g), 0.1, 0.2, 0.7, 0.3)


@sound("ghoul_attack", "sfx", "SFX", "Ghoul lunges: short snarl", variants=2, volume_db=-4)
def ghoul_attack(rng, v):
    g = rough_voice(rng, 0.45, rng.uniform(85, 100), ["a", "e"], rough=35, noise=1.0, glide=0.3)
    g *= adsr(len(g), 0.02, 0.1, 0.7, 0.2)
    return soft_clip(normalize(g, 0) * 1.8, 2.5)


@sound("shambler_drag", "sfx", "SFX", "Shambler step: a foot dragged across stone", variants=3, volume_db=-6)
def shambler_drag(rng, v):
    d = rng.uniform(0.7, 1.0)
    n = secs(d)
    grains = (rng.random(n) < 0.02) * rng.uniform(0.2, 1, n)
    drag = bandpass(signal_smear(grains, rng) + white(n, rng) * 0.3, 200, 1800) * adsr(n, 0.2, 0.2, 0.7, 0.25)
    x = np.zeros(secs(d + 0.3))
    place(x, thump(rng, 65, 0.3, 0.3, 0.5) * 0.5, 0)
    place(x, drag * 1.0, secs(0.08))
    return x


@sound("whisper", "sfx", "Voices", "Whisperer: unintelligible whisper, played at the ghost's position", variants=6, volume_db=-4)
def whisper(rng, v):
    d = rng.uniform(1.4, 2.6)
    n = secs(d)
    src = bandpass(white(n, rng), 250, 7000)
    seq = [rng.choice(list("aeiou")) for _ in range(int(d * 5) + 2)]
    voiced = vowel_morph(src, seq, q=9, block=256)
    env = syllables(rng, d, rate=rng.uniform(4, 6.5))
    hiss = highpass(white(n, rng), 4500)
    sib = np.zeros(n)
    for _ in range(rng.integers(2, 6)):
        m = secs(rng.uniform(0.06, 0.16))
        place(sib, hiss[:m] * np.sin(np.linspace(0, np.pi, m)), secs(rng.uniform(0, d - 0.2)))
    x = voiced * env * 1.6 + sib * 0.12
    ir = reverb_ir(1.8, rng, 3500, stereo=False, predelay=0.02)
    return wet(x, ir, 0.3)


@sound("shade_moan", "sfx", "Voices", "Mourning shade: a long, falling moan", variants=2, volume_db=-6)
def shade_moan(rng, v):
    d = rng.uniform(3.0, 4.0)
    n = secs(d)
    t = np.linspace(0, 1, n)
    f0 = rng.uniform(210, 260)
    fr = f0 * (1 + 0.12 * np.sin(np.pi * t) - 0.3 * t ** 2) * (1 + 0.012 * sine(5.2, n))
    src = sine(fr) * 0.7 + saw(fr, harmonics=12) * 0.3 + white(n, rng) * 0.15
    x = vowel_morph(src, ["u", "o", "u", "o", "u"], q=8)
    x *= adsr(n, 0.6, 0.5, 0.8, 1.2)
    ir = reverb_ir(3.0, rng, 2500, stereo=False, predelay=0.03)
    return wet(x, ir, 0.45)


@sound("wraith_shriek", "sfx", "Voices", "Wraith: piercing shriek that strikes at Nerve", volume_db=-6)
def wraith_shriek(rng, v):
    d = 1.6
    n = secs(d)
    t = np.linspace(0, 1, n)
    fr = 900 * (1 + 0.5 * np.sin(np.pi * t * 0.6)) * (1 - 0.45 * t) * (1 + 0.03 * sine(9, n))
    src = saw(fr, harmonics=20) + white(n, rng) * 0.7
    x = vowel_morph(src, ["i", "e", "a"], q=4)
    x = soft_clip(normalize(x, 0) * 2, 2) * adsr(n, 0.05, 0.3, 0.7, 0.6)
    ir = reverb_ir(2.5, rng, 5000, stereo=False)
    return wet(x, ir, 0.4)


@sound("hound_howl", "sfx", "Voices", "Barrow hound: a howl through a throat that is not there", variants=2, volume_db=-6)
def hound_howl(rng, v):
    n = secs(rng.uniform(2.3, 2.8))
    t = np.linspace(0, 1, n)
    f = rng.uniform(300, 350) * np.interp(t, [0, 0.12, 0.3, 0.7, 1], [0.62, 0.98, 1.22, 1.16, 0.7])
    f = f * (1 + 0.014 * sine(5.5, n) * t)
    dry = np.maximum(sine(rng.uniform(24, 30), n), 0) ** 2     # the rattle of the jaw
    y = saw(f, harmonics=14) * 0.6 + sine(f) * 0.5 + bandpass(white(n, rng), 600, 3200) * (0.22 + 0.3 * dry)
    y = formant(y, [(480, 1.0), (980, 0.7), (2600, 0.2)], q=4.0)
    x = soft_clip(normalize(y, 0), 1.5) * adsr(n, 0.12, 0.3, 0.8, 0.8)
    return wet(x, reverb_ir(2.2, rng, 3200, stereo=False, predelay=0.03), 0.35)


@sound("keening", "sfx", "Voices", "Keener: the cry for the dead, that everything lying near hears", variants=2, volume_db=-5)
def keening(rng, v):
    n = secs(2.6)
    t = np.linspace(0, 1, n)
    x = np.zeros(n)
    for k, part in enumerate((1.0, 1.06, 1.49)):               # three voices out of one mouth
        f = rng.uniform(430, 460) * part * np.interp(t, [0, 0.18, 0.32, 0.5, 0.62, 1], [0.8, 1.25, 1.12, 1.5, 1.33, 0.72])
        f = f * (1 + (0.02 + 0.03 * t) * sine(6.2 + 0.7 * k, n))
        x += (sine(f) * 0.6 + saw(f, harmonics=10) * 0.4) * (0.7 if k else 1.0)
    x = vowel_morph(x + bandpass(white(n, rng), 900, 5000) * 0.25, ["u", "a", "i", "a", "o"], q=6)
    x = soft_clip(normalize(x, 0) * 1.4, 1.6) * adsr(n, 0.15, 0.3, 0.85, 0.9)
    return wet(x, reverb_ir(2.8, rng, 4200, stereo=False, predelay=0.02), 0.4)


@sound("ember_hiss", "sfx", "SFX", "Pyre-dead: embers drawn in, or put out by water", variants=2, volume_db=-8)
def ember_hiss(rng, v):
    n = secs(1.3)
    t = np.linspace(0, 1, n)
    y = bandpass(white(n, rng), 2200, 9000) * np.interp(t, [0, 0.05, 0.3, 1], [0, 1, 0.45, 0]) * (0.75 + 0.25 * smooth_random(n, 24, rng, -1, 1))
    y += bandpass(brown(n, rng), 90, 420) * np.interp(t, [0, 0.1, 1], [0, 0.6, 0])
    for _ in range(14):                                        # coals that crack as they cool
        m = secs(0.012)
        place(y, white(m, rng) * np.linspace(1, 0, m) ** 2 * rng.uniform(0.3, 0.9), secs(rng.uniform(0.05, 1.1)))
    return y


@sound("beetle_click", "sfx", "SFX", "Grave beetles: chitin clicks", variants=2, volume_db=-10)
def beetle_click(rng, v):
    x = np.zeros(secs(0.8))
    t = 0.0
    while t < 0.7:
        for k in range(2):
            place(x, click(rng, rng.uniform(1800, 3200), 0.012, 8) * rng.uniform(0.4, 1), secs(t + k * 0.018))
        t += rng.uniform(0.06, 0.2)
    return x


@sound("spider_skitter", "sfx", "SFX", "Crypt spider: many legs, very quick", variants=2, volume_db=-12)
def spider_skitter(rng, v):
    n = secs(0.6)
    x = np.zeros(n)
    t = 0.0
    while t < 0.55:
        place(x, click(rng, rng.uniform(4000, 9000), 0.004, 3) * rng.uniform(0.2, 1), secs(t))
        t += rng.uniform(0.004, 0.015)
    return x * adsr(n, 0.05, 0.1, 0.8, 0.2)


@sound("warden_step", "sfx", "SFX", "Stone warden: heavy stone footfall", variants=2, volume_db=-2)
def warden_step(rng, v):
    x = np.zeros(secs(1.0))
    place(x, thump(rng, 42, 0.9, 0.4, 1.0) * 1.2, 0)
    place(x, stone_knock(rng, 160, 0.4) * 0.6, 0)
    n = secs(0.4)
    g = bandpass(brown(n, rng), 150, 900) * adsr(n, 0.02, 0.1, 0.5, 0.25) * 0.3
    place(x, g, secs(0.05))
    return x


@sound("warden_wake", "sfx", "SFX", "Stone warden wakes as a threshold is crossed", volume_db=-2)
def warden_wake(rng, v):
    x = np.zeros(secs(3.0))
    place(x, stone_lid(rng, 0)[:secs(2.0)] * adsr(secs(2.0), 0.1, 0.2, 0.9, 0.6), 0)
    n = secs(2.6)
    hum = (sine(55, n) + 0.5 * sine(82.4, n) + 0.3 * sine(110.3, n)) * adsr(n, 0.8, 0.4, 0.7, 1.0) * 0.3
    place(x, hum, secs(0.3))
    return x


@sound("hooves", "sfx", "SFX", "Deer and boar: hooves drumming on turf at a run", variants=3, volume_db=-9)
def hooves(rng, v):
    x = np.zeros(secs(0.55))
    t = 0.0
    # The four beats of a gallop, uneven, on soft ground.
    for gap in (0.055, 0.09, 0.06, 0.12):
        hit = thump(rng, rng.uniform(70, 100), 0.16, 0.45, 0.5)
        place(x, hit * rng.uniform(0.6, 1.0), secs(t))
        n = secs(0.07)
        place(x, bandpass(white(n, rng), 400, 2200) * exp_decay(n, 0.06) * 0.12, secs(t))
        t += gap * rng.uniform(0.9, 1.15)
    return x


@sound("deer_bark", "sfx", "SFX", "Deer: the short hoarse bark that sends the herd off", variants=2, volume_db=-7)
def deer_bark(rng, v):
    x = np.zeros(secs(0.7))
    n = secs(0.3)
    bend = np.interp(np.linspace(0, 1, n), [0, 0.15, 1], [0.8, 1.0, 0.55])
    f = rng.uniform(300, 360) * bend * (1 + 0.05 * smooth_random(n, 60, rng, -1, 1))
    rough = saw(f) * (0.7 + 0.3 * sine(rng.uniform(55, 75), n))
    breath = bandpass(white(n, rng), 500, 3500) * 0.5
    y = formant(rough + breath, [(700, 1.0), (1500, 0.6), (2700, 0.25)], q=4.0)
    place(x, soft_clip(y, 1.6) * adsr(n, 0.008, 0.06, 0.5, 0.17), 0)
    return x


@sound("rabbit_thump", "sfx", "SFX", "Rabbit: a hind foot drummed on the ground, then off", variants=2, volume_db=-10)
def rabbit_thump(rng, v):
    x = np.zeros(secs(0.6))
    place(x, thump(rng, 120, 0.14, 0.5, 0.35), 0)
    t = 0.16
    for k in range(5):                           # through the grass
        n = secs(0.05)
        rustle = bandpass(white(n, rng), 700, 4200) * np.sin(np.linspace(0, np.pi, n)) ** 2
        place(x, rustle * 0.22 * (1 - k * 0.16), secs(t))
        t += rng.uniform(0.055, 0.075)
    return x


@sound("fox_yelp", "sfx", "SFX", "Fox: two sharp yelps", variants=2, volume_db=-9)
def fox_yelp(rng, v):
    x = np.zeros(secs(0.7))
    t = 0.0
    for k in range(2):
        n = secs(rng.uniform(0.11, 0.15))
        bend = np.interp(np.linspace(0, 1, n), [0, 0.3, 1], [0.7, 1.25, 0.75])
        f = rng.uniform(620, 740) * bend
        y = saw(f) + 0.25 * white(n, rng)
        y = formant(y, [(1100, 1.0), (2300, 0.7), (3600, 0.3)], q=5.0)
        place(x, y * np.sin(np.linspace(0, np.pi, n)) ** 1.3 * (1 - 0.25 * k), secs(t))
        t += rng.uniform(0.2, 0.26)
    return x


def boar_voice(rng, dur, low, high):
    """Breath torn into grains by a slack throat."""
    n = secs(dur)
    f = np.interp(np.linspace(0, 1, n), [0, 0.4, 1], [low, high, low * 0.85])
    grain = np.maximum(sine(f * (1 + 0.12 * smooth_random(n, 40, rng, -1, 1))), 0) ** 3
    y = grain * (brown(n, rng) * 0.8 + pink(n, rng) * 0.6) + 0.35 * saw(f)
    return formant(y, [(380, 1.0), (900, 0.7), (1900, 0.3)], q=3.5)


@sound("boar_grunt", "sfx", "SFX", "Boar: the low grunt that says no nearer", variants=2, volume_db=-5)
def boar_grunt(rng, v):
    x = np.zeros(secs(0.9))
    t = 0.0
    for k in range(2 + v % 2):
        d = rng.uniform(0.16, 0.24)
        y = boar_voice(rng, d, 52, 84)
        place(x, y * adsr(len(y), 0.02, 0.05, 0.7, 0.08), secs(t))
        t += d + rng.uniform(0.04, 0.09)
    return x


@sound("boar_squeal", "sfx", "SFX", "Boar: a squeal of rage as it comes, or runs", variants=2, volume_db=-6)
def boar_squeal(rng, v):
    x = np.zeros(secs(1.0))
    n = secs(0.6)
    bend = np.interp(np.linspace(0, 1, n), [0, 0.2, 0.6, 1], [0.55, 1.0, 1.15, 0.6])
    f = rng.uniform(760, 900) * bend * (1 + 0.06 * smooth_random(n, 45, rng, -1, 1))
    y = saw(f) * (0.75 + 0.25 * sine(38, n)) + 0.3 * white(n, rng)
    y = formant(y, [(1000, 1.0), (1800, 0.8), (3100, 0.45)], q=4.0)
    place(x, soft_clip(y, 1.8) * adsr(n, 0.03, 0.1, 0.8, 0.2), 0)
    low = boar_voice(rng, 0.25, 60, 95)
    place(x, low * adsr(len(low), 0.01, 0.05, 0.7, 0.1) * 0.7, secs(0.58))
    return x


@sound("wolf_howl", "sfx", "SFX", "Wolves: one lifts its head and howls, and another takes it up", variants=2, volume_db=-9)
def wolf_howl(rng, v):
    x = np.zeros(secs(3.6))
    for start, top, loud in ((0.0, rng.uniform(400, 440), 1.0), (0.9, rng.uniform(470, 520), 0.45)):
        n = secs(rng.uniform(2.0, 2.4))
        bend = np.interp(np.linspace(0, 1, n), [0, 0.14, 0.3, 0.75, 1], [0.6, 0.98, 1.03, 1.0, 0.7])
        f = top * bend * (1 + 0.012 * sine(5.2, n) + 0.01 * smooth_random(n, 6, rng, -1, 1))
        y = sine(f) + 0.32 * sine(2 * f) + 0.12 * sine(3 * f) + 0.03 * bandpass(white(n, rng), 500, 2500)
        place(x, y * adsr(n, 0.25, 0.2, 0.85, 0.7) * 0.4 * loud, secs(start))
    return x


@sound("wolf_snarl", "sfx", "SFX", "Wolf: a snarl through the teeth as it comes in", variants=2, volume_db=-7)
def wolf_snarl(rng, v):
    n = secs(0.75)
    f = rng.uniform(95, 115) * np.interp(np.linspace(0, 1, n), [0, 0.5, 1], [0.9, 1.15, 0.95])
    rough = saw(f) * (0.6 + 0.4 * np.maximum(sine(27, n), 0)) + 0.45 * pink(n, rng)
    y = formant(rough, [(520, 1.0), (1250, 0.8), (2600, 0.45)], q=3.5)
    return soft_clip(y, 1.7) * adsr(n, 0.05, 0.1, 0.8, 0.25)


def _dog(rng, n, low, high, rough):
    f = np.interp(np.linspace(0, 1, n), [0, 0.25, 1], [low, high, low * 0.8])
    x = saw(f * (1 + 0.03 * smooth_random(n, 40, rng, -1, 1))) + rough * pink(n, rng)
    return formant(x, [(620, 1.0), (1350, 0.9), (2700, 0.4)], q=3.0)


@sound("dog_bark", "sfx", "SFX", "The looter's dog: three barks at the dark", variants=2, volume_db=-7)
def dog_bark(rng, v):
    x = np.zeros(secs(1.3))
    for n, at in enumerate((0.0, 0.3, 0.72)):
        m = secs(rng.uniform(0.15, 0.19))
        y = _dog(rng, m, rng.uniform(230, 260), rng.uniform(420, 470), 0.8)
        place(x, soft_clip(y, 1.8) * adsr(m, 0.008, 0.04, 0.6, 0.07) * (1 - 0.1 * n), secs(at))
    return x


@sound("dog_growl", "sfx", "SFX", "The looter's dog growls at what it smells", variants=2, volume_db=-9)
def dog_growl(rng, v):
    n = secs(1.2)
    f = rng.uniform(84, 98) * np.interp(np.linspace(0, 1, n), [0, 0.6, 1], [0.9, 1.12, 0.95])
    rough = saw(f) * (0.55 + 0.45 * np.maximum(sine(31, n), 0)) + 0.5 * brown(n, rng)
    return soft_clip(formant(rough, [(430, 1.0), (980, 0.7), (2100, 0.25)], q=3.0), 1.4) * adsr(n, 0.25, 0.1, 0.8, 0.4)


@sound("dog_whine", "sfx", "SFX", "The looter's dog whines through its nose: something there", variants=2, volume_db=-13)
def dog_whine(rng, v):
    n = secs(0.6)
    f = rng.uniform(760, 860) * np.interp(np.linspace(0, 1, n), [0, 0.4, 1], [0.85, 1.12, 0.9])
    y = sine(f * (1 + 0.02 * sine(9, n))) + 0.25 * sine(2 * f) + 0.05 * bandpass(white(n, rng), 1500, 4000)
    return y * adsr(n, 0.08, 0.1, 0.6, 0.25) * 0.5


@sound("whinny", "sfx", "SFX", "The looter's horse: a high neigh that shakes itself down", variants=2, volume_db=-8)
def whinny(rng, v):
    n = secs(rng.uniform(1.25, 1.5))
    t = np.linspace(0, 1, n)
    f = rng.uniform(560, 640) * np.interp(t, [0, 0.12, 0.3, 1], [0.75, 1.45, 1.25, 0.5])
    # It starts as one cry and falls apart into beats.
    beat = sine(np.interp(t, [0, 0.3, 1], [15, 13, 9]))
    depth = np.interp(t, [0, 0.2, 0.45, 1], [0.05, 0.2, 0.55, 0.7])
    voice = saw(f * (1 + 0.05 * beat)) + 0.35 * sine(2 * f) + 0.3 * bandpass(white(n, rng), 900, 4200)
    y = formant(voice, [(900, 1.0), (1900, 0.7), (3100, 0.35)], q=3.5) * (1 - depth * (0.5 + 0.5 * beat))
    return soft_clip(y, 1.4) * adsr(n, 0.05, 0.1, 0.8, 0.45) * 0.7


@sound("bray", "sfx", "SFX", "The looter's mule: in through a rusty hinge and out through a horn", variants=2, volume_db=-8)
def bray(rng, v):
    x = np.zeros(secs(2.2))
    at = 0.0
    for k in range(3):
        n = secs(0.2 + 0.03 * k)
        f = rng.uniform(640, 720) * np.linspace(0.85, 1.1, n)
        y = formant(saw(f) + 0.8 * white(n, rng), [(1100, 1.0), (2400, 0.6)], q=4.0)
        place(x, soft_clip(y, 1.3) * adsr(n, 0.04, 0.04, 0.6, 0.08) * 0.32, secs(at))
        at += 0.21 + 0.03 * k
        n = secs(0.36 - 0.05 * k)
        f = rng.uniform(205, 235) * np.interp(np.linspace(0, 1, n), [0, 0.3, 1], [0.9, 1.1, 0.8])
        rough = saw(f * (1 + 0.05 * sine(34, n))) * (0.65 + 0.35 * sine(34, n)) + 0.2 * brown(n, rng)
        y = formant(rough, [(560, 1.0), (1150, 0.8), (2300, 0.35)], q=3.0)
        place(x, soft_clip(y, 1.9) * adsr(n, 0.03, 0.06, 0.8, 0.12) * (1 - 0.18 * k), secs(at))
        at += 0.33 - 0.04 * k
    return x


@sound("bear_roar", "sfx", "SFX", "Bear: up on its hind legs, and the roar that goes with it", variants=2, volume_db=-4)
def bear_roar(rng, v):
    n = secs(1.5)
    f = rng.uniform(62, 74) * np.interp(np.linspace(0, 1, n), [0, 0.25, 0.7, 1], [0.7, 1.3, 1.15, 0.65])
    rough = saw(f * (1 + 0.05 * smooth_random(n, 30, rng, -1, 1))) + 0.7 * brown(n, rng) + 0.35 * pink(n, rng)
    y = formant(rough, [(300, 1.0), (680, 0.9), (1500, 0.4)], q=3.0)
    return soft_clip(y, 2.0) * adsr(n, 0.09, 0.2, 0.8, 0.5)


@sound("bleat", "sfx", "SFX", "Sheep: one of them says something, and it is always the same", variants=3, volume_db=-9)
def bleat(rng, v):
    n = secs(rng.uniform(0.55, 0.85))
    t = np.linspace(0, 1, n)
    f = (rng.uniform(300, 350) if v < 2 else rng.uniform(430, 480)) * np.interp(t, [0, 0.15, 0.8, 1], [0.9, 1.05, 1.0, 0.86])
    # The shake in it is what makes it a sheep.
    shake = sine(np.full(n, rng.uniform(7.5, 9.5)))
    voice = saw(f * (1 + 0.03 * shake)) + 0.15 * pink(n, rng)
    y = formant(voice, [(620, 1.0), (1350, 0.8), (2500, 0.35)], q=4.0) * (0.72 + 0.28 * shake)
    return soft_clip(y, 1.3) * adsr(n, 0.05, 0.1, 0.8, 0.2) * 0.7


@sound("wing_beat", "sfx", "SFX", "Grouse and duck: wings clapping up out of the heather", variants=3, volume_db=-8)
def wing_beat(rng, v):
    x = np.zeros(secs(0.95))
    t, gap = 0.0, 0.055
    for k in range(12):
        n = secs(0.045)
        flap = bandpass(white(n, rng), 250, 2600) * np.sin(np.linspace(0, np.pi, n)) ** 1.4
        place(x, flap * 0.8 * (1 - k * 0.07), secs(t))
        t += gap * rng.uniform(0.9, 1.1)
        gap *= 1.03
    return x


@sound("hand_bell", "sfx", "SFX", "A small bell out of a grave, rung once", volume_db=-5)
def hand_bell(rng, v):
    x = bell(rng, 1046.5, 2.6, 1.6)
    x = add(x, click(rng, 3200, 0.02, 3) * 0.25)
    ir = reverb_ir(1.8, rng, 4200, stereo=False, predelay=0.02)
    return wet(x, ir, 0.3)


@sound("mold_puff", "sfx", "SFX", "Grave mold bursts a cloud of spores", volume_db=-8)
def mold_puff(rng, v):
    n = secs(0.9)
    x = lowpass(white(n, rng), 1400) * adsr(n, 0.01, 0.15, 0.4, 0.6)
    x += bandpass(white(n, rng), 3000, 8000) * adsr(n, 0.01, 0.05, 0.1, 0.4) * 0.15
    return x


@sound("cultist_chant", "loop", "Voices", "Tomb cultists at a rite: low chanting, loop at their position", loop=True, volume_db=-10)
def cultist_chant(rng, v):
    bar = 4.0
    L = secs(bar * 4)
    n = L + secs(3)
    x = np.zeros(n)
    phrase = [(0, 50, "o", 1.4), (1.5, 50, "u", 0.9), (2.5, 53, "a", 1.3), (4, 50, "o", 1.4), (5.5, 48, "u", 0.9),
              (6.5, 50, "o", 1.4), (8, 51, "a", 1.4), (9.5, 50, "o", 0.9), (10.5, 48, "u", 1.3), (12, 50, "o", 3.5)]
    for start, m, vw, dur in phrase:
        for voice in range(4):
            det = rng.uniform(-0.12, 0.12)
            f = midi(m + det) * (0.5 if voice == 3 else 1)
            k = secs(dur)
            fr = f * (1 + 0.004 * sine(rng.uniform(4, 6), k))
            src = saw(fr, harmonics=40) + white(k, rng) * 0.05
            s = formant(src, VOWELS[vw], 8) * adsr(k, 0.15, 0.2, 0.8, 0.4)
            place(x, s * 0.25, secs(start + rng.uniform(0, 0.06)))
    for b in range(4):
        place(x, frame_drum(rng, 70, 0.9, 0.2) * 0.6, secs(b * bar))
    st = np.stack([x, x], 1)
    ir = reverb_ir(2.5, rng, 2500)
    st = wet(st[:, 0], ir, 0.35)
    return fold_loop(st[:n], L, secs(3))


# ======================================================================
# Sorcery and dread
# ======================================================================


def shimmer(rng, n, base, count=8, spread=2.0):
    x = np.zeros(n)
    for _ in range(count):
        f = base * 2 ** rng.uniform(0, spread)
        x += sine(f * (1 + 0.003 * smooth_random(n, 2, rng, -1, 1)), n) * smooth_random(n, 3, rng, 0, 1)
    return x / count


@sound("rite_cast", "sfx", "Magic", "A rite performed: drone swells and something answers", volume_db=-4)
def rite_cast(rng, v):
    d = 2.8
    n = secs(d)
    t = np.linspace(0, 1, n)
    drone = (saw(55 * (1 + 0.02 * t), harmonics=30) * 0.5 + sine(82.5, n) * 0.5)
    drone = sweep_filter(drone, 200 + 1800 * t ** 2, "lowpass")
    sh = shimmer(rng, n, 880, 10, 2.0) * t ** 2
    x = (drone * 0.6 + sh * 0.6) * adsr(n, 1.6, 0.4, 0.9, 0.6)
    x[secs(2.0):] += bell(rng, 220, d - 2.0, 1.0)[:n - secs(2.0)] * 0.3
    ir = reverb_ir(2.8, rng, 4000, stereo=False)
    return wet(x, ir, 0.4)


@sound("rite_fail", "sfx", "Magic", "A rite fails, yet its price is taken", volume_db=-4)
def rite_fail(rng, v):
    d = 1.8
    n = secs(d)
    t = np.linspace(0, 1, n)
    x = sum(sine(f * (1 - 0.3 * t), n) for f in [233, 247, 262, 277]) / 4
    x += saw(55 * (1 - 0.4 * t), harmonics=20) * 0.4
    x *= adsr(n, 0.05, 0.4, 0.5, 1.0)
    x[:secs(0.6)] += thump(rng, 50, 0.6, 0.5, 0.8) * 0.8
    ir = reverb_ir(2.0, rng, 3000, stereo=False)
    return wet(lowpass(x, 3000), ir, 0.35)


@sound("blood_price", "sfx", "Magic", "Blood paid for a rite: a wound opens", volume_db=-4)
def blood_price(rng, v):
    x = np.zeros(secs(1.6))
    for i, a in enumerate([1.0, 0.7]):
        place(x, thump(rng, 50, 0.35, 0.3, 0.2) * a, secs(i * 0.28))
    sl = bandpass(white(secs(0.3), rng), 1500, 6000) * exp_decay(secs(0.3), 0.08)
    place(x, sl * 0.4, secs(0.6))
    place(x, lowpass(white(secs(0.6), rng), 800) * adsr(secs(0.6), 0.02, 0.2, 0.3, 0.3) * 0.3, secs(0.62))
    return x


@sound("black_fire", "sfx", "Magic", "Black fire: a dull roar that burns bone and spirit", volume_db=-3)
def black_fire(rng, v):
    d = 2.2
    n = secs(d)
    roar = lowpass(brown(n, rng), 700) * smooth_random(n, 8, rng, 0.6, 1.0)
    x = (roar + crackle(rng, n, 40, 800, 4000) * 0.5 + sine(41, n) * 0.4) * adsr(n, 0.08, 0.3, 0.8, 0.9)
    x[:secs(0.5)] += whoosh(rng, 0.5, 100, 700, 1.5, 0.2) * 1.0
    return x


@sound("ward", "sfx", "Magic", "Ward the threshold: a doorway is sealed against the dead", volume_db=-5)
def ward(rng, v):
    x = bell(rng, 330, 4.0, 2.5) * 0.6
    x += shimmer(rng, len(x), 1320, 6, 1.0) * exp_decay(len(x), 2.5) * 0.3
    ir = reverb_ir(2.5, rng, 5000, stereo=False)
    return wet(x, ir, 0.35)


@sound("corpse_light", "sfx", "Magic", "Corpse-light kindled: cold, glassy and fuel-less", volume_db=-6)
def corpse_light(rng, v):
    n = secs(2.4)
    x = np.zeros(n)
    for i, f in enumerate([1568, 1865, 2349, 2794, 3136]):
        k = n - secs(i * 0.09)
        place(x, modal(k, [(f, 1, 1.4), (f * 2.01, 0.3, 0.7)], rng) * 0.25, secs(i * 0.09))
    x += shimmer(rng, n, 2000, 6, 1.0) * adsr(n, 0.4, 0.4, 0.5, 1.2) * 0.2
    return x


@sound("unseal", "sfx", "Magic", "Unseal: a seal or brick wall opens without a sound of tools", volume_db=-4)
def unseal(rng, v):
    g = stone_lid(rng, 0)[::-1][:secs(2.4)] * 0.6
    n = len(g)
    t = np.linspace(0, 1, n)
    hum = (sine(110 * (1 + 0.5 * t), n) + sine(165 * (1 + 0.5 * t), n) * 0.5) * adsr(n, 0.5, 0.3, 0.7, 0.6) * 0.25
    return g + hum


@sound("dread_sting", "sfx", "Magic", "Dread rises past a threshold, or a horror attack lands", positional=False, volume_db=-4)
def dread_sting(rng, v):
    d = 3.0
    n = secs(d)
    t = np.linspace(0, 1, n)
    cl = sum(sine(f * (1 + 0.004 * k), n) for k, f in enumerate([1174, 1244, 1318, 1397, 1480])) / 5
    cl *= t ** 2 * (t < 0.7) + (t >= 0.7) * np.exp(-(t - 0.7) * 12)
    boom = np.zeros(n)
    place(boom, thump(rng, 38, 2.0, 0.3, 0.6), secs(d * 0.7))
    x = cl * 0.5 + boom * 1.2
    ir = reverb_ir(3.0, rng, 3000, stereo=False)
    return wet(x, ir, 0.4)


@sound("loop_heartbeat", "loop", "Magic", "Heartbeat under high dread; raise its volume with dread", loop=True, positional=False, volume_db=-8)
def loop_heartbeat(rng, v):
    bpm = 72
    beat = 60 / bpm
    L = secs(beat * 8)
    x = np.zeros(L + secs(1))
    for i in range(9):
        place(x, lowpass(thump(rng, 48, 0.25, 0.4, 0.15), 400), secs(i * beat))
        place(x, lowpass(thump(rng, 52, 0.2, 0.4, 0.1), 400) * 0.6, secs(i * beat + 0.28))
    return fold_loop(x, L, secs(0.2))


# ======================================================================
# Traps
# ======================================================================


@sound("trap_click", "sfx", "SFX", "Pressure plate or tripwire springs", volume_db=-4)
def trap_click(rng, v):
    x = np.zeros(secs(0.4))
    place(x, stone_knock(rng, 700, 0.1) * 0.6, 0)
    place(x, clang(rng, 2200, 0.3, 0.12) * 0.3, secs(0.04))
    place(x, click(rng, 1500, 0.04, 2) * 0.8, secs(0.06))
    return x


@sound("pit_open", "sfx", "SFX", "The floor gives way into a pit", volume_db=-2)
def pit_open(rng, v):
    x = np.zeros(secs(2.2))
    place(x, trap_click(rng, 0) * 0.6, 0)
    place(x, rubble_fall(rng, 0)[:secs(1.4)] * 0.7, secs(0.1))
    place(x, fall_body(rng, 0) * 0.9, secs(1.2))
    return x


@sound("blade_trap", "sfx", "SFX", "Blade trap swings out of the wall", volume_db=-3)
def blade_trap(rng, v):
    x = np.zeros(secs(1.0))
    place(x, trap_click(rng, 0) * 0.5, 0)
    place(x, whoosh(rng, 0.3, 500, 3500, 3, 0.6) * 1.2, secs(0.1))
    place(x, clang(rng, 600, 0.6, 0.4) * 0.4, secs(0.38))
    return x


@sound("dart_trap", "sfx", "SFX", "Missile trap: darts spat from the wall", volume_db=-4)
def dart_trap(rng, v):
    x = np.zeros(secs(0.8))
    place(x, trap_click(rng, 0) * 0.5, 0)
    for i in range(3):
        p = bandpass(white(secs(0.05), rng), 800, 4000) * exp_decay(secs(0.05), 0.02)
        place(x, p * 0.6, secs(0.08 + i * 0.05))
        place(x, arrow_hit(rng, 0) * 0.4, secs(0.25 + i * 0.06))
    return x


@sound("gas_hiss", "sfx", "SFX", "Gas trap vents into the room", volume_db=-6)
def gas_hiss(rng, v):
    d = 2.6
    n = secs(d)
    x = bandpass(white(n, rng), 2500, 9000) * adsr(n, 0.05, 0.3, 0.6, 1.4)
    x *= smooth_random(n, 6, rng, 0.7, 1.0)
    x[:secs(0.4)] += trap_click(rng, 0)[:secs(0.4)] * 0.5
    return x


@sound("curse_toll", "sfx", "Magic", "Curse trap: a toll that seems to come from under the floor", volume_db=-4)
def curse_toll(rng, v):
    x = bell(rng, 73.4, 6.0, 4.0)
    x = lowpass(x, 1800)
    ir = reverb_ir(4.0, rng, 1800, stereo=False, predelay=0.04)
    return wet(x, ir, 0.5)


# ======================================================================
# Interface
# ======================================================================


@sound("ui_click", "ui", "UI", "Button, menu entry or slot clicked", positional=False, volume_db=-12)
def ui_click(rng, v):
    return add(click(rng, 1600, 0.03, 3) * 0.8, thump(rng, 220, 0.04, 0.2, 0.0) * 0.3)


@sound("ui_open", "ui", "UI", "Inventory, character sheet or journal opened: leather flap", positional=False, volume_db=-12)
def ui_open(rng, v):
    n = secs(0.3)
    t = np.linspace(0, 1, n)
    x = sweep_filter(white(n, rng), 600 + 2400 * t, "peak", q=1.5) * np.sin(np.pi * t) ** 3
    x[:secs(0.1)] += thump(rng, 140, 0.1, 0.2, 0.2) * 0.3
    return x


@sound("ui_close", "ui", "UI", "Window closed", positional=False, volume_db=-12)
def ui_close(rng, v):
    n = secs(0.25)
    t = np.linspace(0, 1, n)
    x = sweep_filter(white(n, rng), 2600 - 2000 * t, "peak", q=1.5) * np.sin(np.pi * t) ** 3
    x += thump(rng, 120, 0.25, 0.2, 0.3) * 0.4 * (t > 0.5)
    return x


@sound("page_turn", "ui", "UI", "Journal page, scroll or testament read", positional=False, volume_db=-12)
def page_turn(rng, v):
    n = secs(0.45)
    t = np.linspace(0, 1, n)
    x = bandpass(white(n, rng), 1500, 8000) * (np.sin(np.pi * t) ** 2) * (0.5 + 0.5 * (rng.random(n) < 0.3))
    return lowpass(x, 7000)


@sound("dice_roll", "ui", "UI", "Dice for a check: two bone dice tumble on a board", variants=3, positional=False, volume_db=-8)
def dice_roll(rng, v):
    x = np.zeros(secs(0.9))
    for die in range(2):
        t = rng.uniform(0, 0.03)
        gap = rng.uniform(0.09, 0.13)
        a = 1.0
        while gap > 0.012 and t < 0.8:
            f = rng.uniform(1100, 1800) * (1 + die * 0.15)
            k = modal(secs(0.04), [(f, 1, 0.02), (f * 2.7, 0.4, 0.012), (f * 0.5, 0.3, 0.03)], rng)
            place(x, k * a, secs(t))
            t += gap
            gap *= rng.uniform(0.6, 0.8)
            a *= 0.8
    return x + thump(rng, 160, 0.9, 0.1, 0.0)[:len(x)] * 0.05


def chord_pluck(rng, notes, dur=1.4, bright=0.5, gap=0.035):
    x = np.zeros(secs(dur + gap * len(notes)))
    for i, m in enumerate(notes):
        place(x, pluck(midi(m), dur, rng, bright, 0.997) * 0.4, secs(i * gap))
    return x


@sound("check_success", "ui", "UI", "A check succeeds", positional=False, volume_db=-12)
def check_success(rng, v):
    return chord_pluck(rng, [62, 69, 74], 1.2, 0.55)


@sound("check_fail", "ui", "UI", "A check fails", positional=False, volume_db=-12)
def check_fail(rng, v):
    return chord_pluck(rng, [50, 51], 1.0, 0.25, 0.06)


@sound("check_critical", "ui", "UI", "Double sixes: critical success", positional=False, volume_db=-10)
def check_critical(rng, v):
    x = chord_pluck(rng, [62, 66, 69, 74, 78], 1.6, 0.7, 0.05)
    x[:secs(1.6)] += shimmer(rng, secs(1.6), 1760, 5, 1.0) * exp_decay(secs(1.6), 1.0) * 0.15
    return x


@sound("check_fumble", "ui", "UI", "Double ones: fumble", positional=False, volume_db=-10)
def check_fumble(rng, v):
    x = chord_pluck(rng, [45, 46, 51], 1.3, 0.2, 0.08)
    x[:secs(0.5)] += thump(rng, 55, 0.5, 0.4, 0.3) * 0.5
    return x


@sound("trade_coins", "ui", "UI", "Silver changes hands at camp", positional=False, volume_db=-8)
def trade_coins(rng, v):
    x = np.zeros(secs(1.2))
    for _ in range(3):
        place(x, coins(rng, 0), secs(rng.uniform(0, 0.3)))
    return x


@sound("notable_find", "ui", "UI", "A notable piece of loot is found", positional=False, volume_db=-8)
def notable_find(rng, v):
    n = secs(2.2)
    x = np.zeros(n)
    for i, m in enumerate([69, 74, 76, 81]):
        place(x, pluck(midi(m), 1.6, rng, 0.6, 0.998) * 0.35, secs(i * 0.12))
    x += shimmer(rng, n, 1760, 6, 1.0) * adsr(n, 0.3, 0.4, 0.4, 1.2) * 0.12
    return x


# ======================================================================
# Ambience (stereo loops)
# ======================================================================


AMB_LEN = 64.0
AMB_TAIL = 4.0


def amb_buffer():
    return np.zeros((secs(AMB_LEN + AMB_TAIL), 2))


def wind(rng, n, lo=150, hi=900, gust_rate=0.15, q=1.2, level=1.0):
    out = np.zeros((n, 2))
    gust = smooth_random(n, gust_rate, rng, 0.25, 1.0)
    for c in range(2):
        src = pink(n, rng)
        centre = lo + (hi - lo) * smooth_random(n, gust_rate * 2, rng, 0, 1) * gust
        y = sweep_filter(src, centre, "peak", q=q, block=512)
        y += lowpass(brown(n, rng), lo) * 0.3
        out[:, c] = y * gust
    return out * level


def scatter(buf, rng, count, make, pan_range=0.9, gain=(0.3, 1.0), start=0.0, end=AMB_LEN):
    """Place one-shots at random times and pans across the loop."""
    for _ in range(count):
        s = make()
        p = rng.uniform(-pan_range, pan_range)
        t = rng.uniform(start, end)
        place(buf, pan(s, p) * rng.uniform(*gain), secs(t))


def finish_loop(buf):
    out = fold_loop(buf, secs(AMB_LEN), secs(AMB_TAIL))
    return out


def crow(rng):
    x = np.zeros(secs(1.6))
    t = 0.0
    for _ in range(rng.integers(1, 4)):
        d = rng.uniform(0.25, 0.4)
        f0 = rng.uniform(480, 620)
        n = secs(d)
        fr = f0 * (1 + 0.15 * np.sin(np.linspace(0, np.pi, n))) * (1 - 0.15 * np.linspace(0, 1, n))
        src = saw(fr, harmonics=25) + white(n, rng) * 0.6
        s = formant(src, [(1100, 1), (1900, 0.7), (3000, 0.4)], 3) * adsr(n, 0.02, 0.05, 0.8, 0.12)
        place(x, soft_clip(s * 0.5, 2), secs(t))
        t += d + rng.uniform(0.08, 0.2)
    return lowpass(x, 5000)


def owl(rng):
    x = np.zeros(secs(2.0))
    f = rng.uniform(340, 400)
    for i, (L, g) in enumerate([(0.35, 1.0), (0.15, 0.6), (0.5, 0.9)]):
        n = secs(L)
        fr = f * (1 + 0.04 * np.sin(np.linspace(0, np.pi, n)))
        place(x, sine(fr) * adsr(n, 0.04, 0.05, 0.8, 0.12) * g, secs([0, 0.55, 0.85][i]))
    return lowpass(x + 0.02 * white(len(x), rng), 1500)


def far_howl(rng):
    d = rng.uniform(2.5, 3.5)
    n = secs(d)
    t = np.linspace(0, 1, n)
    f0 = rng.uniform(380, 460)
    fr = f0 * (1 + 0.35 * np.sin(np.pi * t * 0.8)) * (1 + 0.01 * sine(5, n))
    x = vowel_morph(saw(fr, harmonics=15), ["u", "o", "u"], q=6) * adsr(n, 0.4, 0.3, 0.8, 1.0)
    return lowpass(x, 1200)


def cricket(rng, dur):
    n = secs(dur)
    f = rng.uniform(4200, 4800)
    car = sine(f, n)
    pulses = (np.sin(2 * np.pi * rng.uniform(28, 34) * np.arange(n) / SR) > 0.3).astype(float)
    gate = (np.sin(2 * np.pi * rng.uniform(1.5, 2.5) * np.arange(n) / SR) > 0.2).astype(float)
    return lowpass(car * pulses * gate, 6000) * adsr(n, 0.3, 0.1, 1.0, 0.5)


def drip(rng):
    n = secs(0.12)
    f = rng.uniform(900, 2200)
    fr = f * (1 + 1.2 * np.linspace(0, 1, n) ** 2)
    x = sine(fr) * exp_decay(n, 0.05)
    return x


def settle(rng):
    x = np.zeros(secs(0.8))
    for _ in range(rng.integers(1, 5)):
        place(x, stone_knock(rng, rng.uniform(200, 700), 0.15) * rng.uniform(0.2, 0.6), secs(rng.uniform(0, 0.5)))
    return lowpass(x, 2500)


def far_rumble(rng):
    d = rng.uniform(2.0, 4.0)
    n = secs(d)
    return lowpass(brown(n, rng), 120) * adsr(n, 0.6, 0.6, 0.6, 1.0)


def far_scrape(rng):
    return lowpass(shambler_drag(rng, 0), 900) * 0.8


def room_tone(rng, n, f_lo=60, f_hi=300, level=0.12):
    out = np.zeros((n, 2))
    for c in range(2):
        out[:, c] = bandpass(brown(n, rng), f_lo, f_hi) * smooth_random(n, 0.1, rng, 0.7, 1.0)
    return out * level


@sound("amb_surface_day", "ambient", "Ambience", "Barrow field by day: heath wind, distant crows", loop=True, positional=False, volume_db=-6)
def amb_surface_day(rng, v):
    buf = amb_buffer()
    n = len(buf)
    buf += wind(rng, n, 180, 1100, 0.12, 1.0, 0.35)
    grass = np.stack([highpass(pink(n, rng), 3000) * smooth_random(n, 0.3, rng, 0.0, 1.0) ** 2 for _ in range(2)], 1)
    buf += grass * 0.05
    scatter(buf, rng, 7, lambda: crow(rng), 0.9, (0.2, 0.45), 2, AMB_LEN - 4)
    return finish_loop(normalize(buf, -6))


@sound("amb_surface_night", "ambient", "Ambience", "Barrow field after dark: colder wind, crickets, an owl, something howling far off", loop=True, positional=False, volume_db=-6)
def amb_surface_night(rng, v):
    buf = amb_buffer()
    n = len(buf)
    buf += wind(rng, n, 120, 600, 0.08, 1.5, 0.35)
    for _ in range(5):
        c = cricket(rng, rng.uniform(4, 10))
        place(buf, pan(c, rng.uniform(-0.9, 0.9)) * 0.012, secs(rng.uniform(0, AMB_LEN - 10)))
    scatter(buf, rng, 3, lambda: owl(rng), 0.8, (0.06, 0.12), 4, AMB_LEN - 4)
    ir = reverb_ir(3.0, rng, 1500)
    howls = np.zeros(n)
    for t in [14.0, 43.0]:
        place(howls, far_howl(rng) * 0.05, secs(t + rng.uniform(-3, 3)))
    hw = convolve(howls, ir)[:n]
    buf += hw
    return finish_loop(normalize(buf, -6))


# ---- the open country, a bed for each kind of ground -----------------------
#
# Birds are whistles: a sine that slides from one pitch to the next, with a
# breath of its octave, each kind by its own habits.

def whistle(rng, notes, breath=0.01):
    """notes: (seconds, from Hz, to Hz, loudness, gap after)."""
    x = np.zeros(secs(sum(d + gap for d, _, _, _, gap in notes) + 0.1))
    at = 0.0
    for d, lo, hi, loud, gap in notes:
        n = max(secs(d), 32)
        fr = lo + (hi - lo) * np.linspace(0, 1, n) ** 0.8
        tone = sine(fr) + 0.08 * sine(fr * 2) + breath * white(n, rng)
        place(x, tone * np.sin(np.linspace(0, np.pi, n)) ** 0.6 * loud, secs(at))
        at += d + gap
    return x


def finch(rng):
    """A run of falling notes with a flourish on the end."""
    f, notes = rng.uniform(4200, 5000), []
    for k in range(rng.integers(8, 14)):
        g = f * (1 - 0.045 * k)
        notes.append((0.07, g * 1.12, g * 0.88, 0.5 + 0.04 * k, 0.035))
    notes += [(0.06, 2600, 4200, 0.9, 0.02), (0.16, 4300, 2500, 1.0, 0.0)]
    return whistle(rng, notes)


def tit(rng):
    """Two notes, over and over, like a dry pump."""
    f = rng.uniform(3300, 4300)
    return whistle(rng, [(0.1, f * 1.3, f * 1.28, 0.9, 0.03), (0.12, f, f * 0.98, 0.8, 0.08)] * int(rng.integers(3, 6)))


def thrush(rng):
    """Phrases of a few clear notes, each said twice, with time between."""
    notes = []
    for _ in range(rng.integers(2, 4)):
        phrase = [(rng.uniform(0.08, 0.22), rng.uniform(1900, 3300), rng.uniform(1900, 3300), rng.uniform(0.6, 1), 0.03)
                  for _ in range(rng.integers(2, 5))]
        again = [(*n[:4], n[4]) for n in phrase]
        again[-1] = (*again[-1][:4], rng.uniform(0.35, 0.7))
        notes += phrase + again
    return whistle(rng, notes)


def cuckoo(rng):
    f = rng.uniform(640, 700)
    one = [(0.16, f * 1.01, f, 1.0, 0.09), (0.28, f * 0.8, f * 0.79, 0.9, 0.85)]
    return lowpass(whistle(rng, one * int(rng.integers(3, 7)), 0.02), 2200)


def woodpecker(rng):
    x = np.zeros(secs(1.0))
    f, t = rng.uniform(700, 1100), 0.0
    beats = int(rng.integers(11, 17))
    for k in range(beats):
        n = secs(0.07)
        tap = (sine(f, n) + 0.6 * sine(f * 2.3, n) + 0.5 * white(n, rng)) * exp_decay(n, 0.02)
        place(x, tap * (0.6 + 0.4 * np.sin(np.pi * k / beats)), secs(t))
        t += 0.055 - 0.0012 * k
    return lowpass(x, 3500)


def lark(rng):
    """It goes on and on, high up, and never says the same thing."""
    notes = []
    for _ in range(int(rng.integers(50, 90))):
        f = rng.uniform(2800, 5600)
        notes.append((rng.uniform(0.025, 0.08), f, f * rng.uniform(0.75, 1.3), rng.uniform(0.3, 1), rng.uniform(0.008, 0.03)))
    x = whistle(rng, notes)
    return x * smooth_random(len(x), 1.5, rng, 0.4, 1.0)


def curlew(rng):
    """Slow rising calls that run together into a bubble."""
    notes = [(0.42, 950, 1500, 0.7, 0.3), (0.42, 980, 1650, 0.8, 0.2)]
    notes += [(0.085, 1500 + 18 * k, 1950 + 18 * k, 0.9 - 0.03 * k, 0.03) for k in range(int(rng.integers(8, 16)))]
    return whistle(rng, notes)


def warbler(rng):
    """In the reeds: scratch, scratch, squeak, all day."""
    x = np.zeros(secs(4.5))
    t = 0.0
    while t < 4.0:
        f = rng.uniform(2200, 4600)
        for _ in range(int(rng.integers(2, 4))):
            n = secs(rng.uniform(0.04, 0.09))
            src = sine(f * (1 + 0.12 * sine(rng.uniform(80, 140), n)))
            place(x, src * np.hanning(n) * rng.uniform(0.5, 1), secs(t))
            t += rng.uniform(0.08, 0.13)
    return x * adsr(len(x), 0.3, 0.1, 1, 0.8)


def frog(rng):
    x = np.zeros(secs(2.6))
    f, t = rng.uniform(420, 620), 0.0
    for _ in range(int(rng.integers(2, 6))):
        n = secs(rng.uniform(0.18, 0.3))
        rasp = (np.sin(2 * np.pi * rng.uniform(38, 52) * np.arange(n) / SR) > -0.2).astype(float)
        place(x, formant(saw(f * (1 + 0.1 * np.linspace(0, 1, n)), harmonics=14), [(900, 1), (1700, .6)], 4)
              * lowpass(rasp, 900) * adsr(n, .02, .04, .8, .08), secs(t))
        t += rng.uniform(0.3, 0.5)
    return lowpass(x, 3000)


def bittern(rng):
    """Somebody blowing over the neck of a very big jar."""
    x = np.zeros(secs(6.0))
    for k in range(int(rng.integers(3, 5))):
        n = secs(0.55)
        fr = 150 + 14 * np.sin(np.linspace(0, np.pi, n))
        place(x, (sine(fr) + 0.25 * lowpass(white(n, rng), 300)) * adsr(n, .08, .1, .8, .25), secs(k * 1.4))
    return lowpass(x, 500)


def raven(rng):
    x = np.zeros(secs(1.4))
    for k in range(int(rng.integers(2, 4))):
        n = secs(0.2)
        fr = rng.uniform(260, 320) * (1 - 0.12 * np.linspace(0, 1, n))
        src = saw(fr, harmonics=25) + white(n, rng) * 0.3
        place(x, formant(src, [(800, 1), (1400, .8), (2500, .3)], 4) * adsr(n, .015, .04, .7, .08), secs(k * 0.36))
    return lowpass(x, 3500)


def fly_past(rng):
    d = rng.uniform(1.6, 3.2)
    n = secs(d)
    t = np.linspace(-1, 1, n)
    fr = rng.uniform(150, 230) * (1 - 0.06 * np.tanh(t * 4)) * (1 + 0.01 * smooth_random(n, 12, rng, -1, 1))
    return lowpass(saw(fr, harmonics=12), 2200) * np.exp(-6 * t ** 2)


def sheep(rng):
    n = secs(rng.uniform(0.6, 0.9))
    fr = rng.uniform(300, 420) * (1 + 0.05 * sine(rng.uniform(8, 11), n)) * (1 - 0.1 * np.linspace(0, 1, n))
    return lowpass(formant(saw(fr, harmonics=20), [(700, 1), (1200, .7), (2600, .3)], 4) * adsr(n, .05, .05, .8, .2), 2600)


def bell_wether(rng):
    x = np.zeros(secs(2.2))
    f = rng.uniform(900, 1300)
    for _ in range(int(rng.integers(3, 7))):
        n = secs(0.5)
        place(x, modal(n, [(f, 1, .3), (f * 1.51, .5, .2), (f * 2.33, .3, .12)], rng, .004) * rng.uniform(.4, 1),
              secs(rng.uniform(0, 1.5)))
    return x


def leaves(rng, n, level):
    """Wind in the crowns: it comes over from one side."""
    gust = smooth_random(n, 0.12, rng, 0.1, 1.0)
    out = np.stack([bandpass(pink(n, rng), 700, 5200) * np.roll(gust, secs(0.5 * c)) ** 1.6 for c in range(2)], 1)
    return out * level


def running_water(rng, n, level):
    out = np.zeros((n, 2))
    for c in range(2):
        out[:, c] = bandpass(pink(n, rng), 350, 2200) * smooth_random(n, 0.8, rng, 0.6, 1.0)
        out[:, c] += 0.35 * bandpass(white(n, rng), 1800, 5200) * smooth_random(n, 3, rng, 0.1, 1.0) ** 2 * 0.2
    # The bubbles are what makes it a brook and not a tap.
    for _ in range(int(n / SR * 9)):
        d = secs(rng.uniform(0.02, 0.06))
        f = rng.uniform(420, 1300)
        blip = sine(f * (1 + 0.5 * np.linspace(0, 1, d))) * np.hanning(d) * rng.uniform(0.1, 0.6)
        place(out, pan(blip, rng.uniform(-0.8, 0.8)), int(rng.integers(0, n)))
    return out * level


def out_there(rng, songs, wind_level=0.12, before=None, room=1.2):
    """A bed of open country. songs: (how many, maker, loudest)."""
    buf = amb_buffer()
    n = len(buf)
    if before:
        buf += before(n)
    buf += wind(rng, n, 160, 800, 0.1, 1.0, wind_level)
    far = np.zeros((n, 2))
    for count, make, loud in songs:
        scatter(far, rng, count, lambda: make(rng), 0.9, (loud * 0.35, loud), 1, AMB_LEN - 7)
    # Whatever sings is some way off, between trunks or under a slope.
    ir = reverb_ir(room, rng, 3500)
    wet = convolve(far.mean(1), ir)[:n]
    wet *= np.max(np.abs(far)) / (np.max(np.abs(wet)) + 1e-9)
    buf += far * 0.7 + wet * 0.4
    return finish_loop(normalize(buf, -6))


@sound("amb_wood_day", "ambient", "Ambience", "Among trees by day: wind in the crowns, finches, a thrush, a woodpecker, a cuckoo once in a while", loop=True, positional=False, volume_db=-8)
def amb_wood_day(rng, v):
    return out_there(rng, [(7, finch, .10), (6, tit, .08), (5, thrush, .16), (3, woodpecker, .18), (2, cuckoo, .07), (2, fly_past, .04)],
                     0.08, lambda n: leaves(rng, n, 0.20), 1.6)


@sound("amb_wood_night", "ambient", "Ambience", "Among trees after dark: leaves, two owls, wood that settles", loop=True, positional=False, volume_db=-8)
def amb_wood_night(rng, v):
    return out_there(rng, [(6, owl, .24), (5, lambda r: lowpass(stone_knock(r, r.uniform(300, 600), .1), 1500), .06), (1, far_howl, .05)],
                     0.12, lambda n: leaves(rng, n, 0.16), 2.4)


@sound("amb_marsh_day", "ambient", "Ambience", "On the marsh by day: reeds, a warbler that never stops, frogs, flies, a bittern", loop=True, positional=False, volume_db=-8)
def amb_marsh_day(rng, v):
    return out_there(rng, [(7, warbler, .07), (8, frog, .16), (3, bittern, .22), (5, fly_past, .05), (2, curlew, .08)],
                     0.12, lambda n: leaves(rng, n, 0.08))


@sound("amb_marsh_night", "ambient", "Ambience", "On the marsh after dark: frogs by the hundred, a bittern, something in the water", loop=True, positional=False, volume_db=-8)
def amb_marsh_night(rng, v):
    return out_there(rng, [(60, frog, .13), (4, bittern, .22), (5, lambda r: lowpass(step_water(r, 0), 1400), .06), (6, lambda r: cricket(r, r.uniform(4, 9)), .012)],
                     0.12, None, 2.0)


@sound("amb_water", "ambient", "Ambience", "Beside a brook or a river: water over stones", loop=True, positional=False, volume_db=-9)
def amb_water(rng, v):
    return out_there(rng, [(3, tit, .03), (2, curlew, .03)], 0.05, lambda n: running_water(rng, n, 0.3), 0.8)


@sound("amb_heights", "ambient", "Ambience", "Among hills and rock: a wind with nothing in its way, ravens", loop=True, positional=False, volume_db=-7)
def amb_heights(rng, v):
    return out_there(rng, [(6, raven, .34), (2, settle, .06)], 0.34, None, 3.2)


@sound("amb_farm", "ambient", "Ambience", "Farmland by day: larks, sheep and their bells, flies over the furrows", loop=True, positional=False, volume_db=-8)
def amb_farm(rng, v):
    return out_there(rng, [(9, lark, .06), (5, sheep, .05), (6, bell_wether, .035), (4, fly_past, .04), (2, crow, .10)], 0.12)


def underground(rng, rt, damp, tone, drips, settles, rumbles, scrapes, extra=None):
    buf = amb_buffer()
    n = len(buf)
    buf += room_tone(rng, n, *tone)
    events = np.zeros((n, 2))
    scatter(events, rng, drips, lambda: drip(rng), 0.9, (0.02, 0.08), 0, AMB_LEN)
    scatter(events, rng, settles, lambda: settle(rng), 0.9, (0.05, 0.15), 0, AMB_LEN)
    scatter(events, rng, rumbles, lambda: far_rumble(rng), 0.6, (0.15, 0.3), 0, AMB_LEN - 4)
    scatter(events, rng, scrapes, lambda: far_scrape(rng), 0.9, (0.03, 0.07), 4, AMB_LEN - 6)
    if extra:
        extra(events, n)
    ir = reverb_ir(rt, rng, damp)
    wetted = np.stack([convolve(events[:, c], ir[:, c]) for c in range(2)], 1)[:n]
    buf += wetted * 0.8 + events * 0.3
    return finish_loop(normalize(buf, -6))


@sound("amb_crypt", "ambient", "Ambience", "Crypts under a mound: still air, water drips, settling stone", loop=True, positional=False, volume_db=-6)
def amb_crypt(rng, v):
    return underground(rng, 1.8, 3500, (60, 260, 0.10), 26, 5, 1, 0)


@sound("amb_maze", "ambient", "Ambience", "The maze: larger halls, far rumbles and something dragging in the distance", loop=True, positional=False, volume_db=-6)
def amb_maze(rng, v):
    def drone(events, n):
        events[:, 0] += sine(41.2, n) * smooth_random(n, 0.08, rng, 0.0, 1.0) * 0.03
        events[:, 1] += sine(41.6, n) * smooth_random(n, 0.08, rng, 0.0, 1.0) * 0.03
    return underground(rng, 3.2, 2500, (40, 200, 0.12), 14, 8, 3, 3, drone)


# Each maze district has a bed of its own over the maze's room tone.
def district_bed(rng, rt, damp, tone, drips, settles, rumbles, scrapes, shots, count, gain):
    def extra(events, n):
        events[:, 0] += sine(41.2, n) * smooth_random(n, 0.08, rng, 0.0, 1.0) * 0.02
        events[:, 1] += sine(41.6, n) * smooth_random(n, 0.08, rng, 0.0, 1.0) * 0.02
        scatter(events, rng, count, shots, 0.9, gain, 2, AMB_LEN - 6)
    return underground(rng, rt, damp, tone, drips, settles, rumbles, scrapes, extra)


@sound("amb_maze_ossuary_galleries", "ambient", "Ambience", "Ossuary galleries: dry air, bones shifting in the niches", loop=True, positional=False, volume_db=-6)
def amb_maze_ossuary_galleries(rng, v):
    return district_bed(rng, 2.6, 3000, (50, 220, 0.10), 4, 6, 2, 1,
                        lambda: lowpass(bone_rattle(rng, int(rng.integers(0, 3))), 2500), 9, (0.04, 0.09))


@sound("amb_maze_drowned_halls", "ambient", "Ambience", "Drowned halls: running water, drips everywhere, a slow slosh", loop=True, positional=False, volume_db=-6)
def amb_maze_drowned_halls(rng, v):
    def water(events, n):
        stream = np.stack([bandpass(pink(n, rng), 400, 2600) * smooth_random(n, 0.4, rng, 0.5, 1.0) for _ in range(2)], 1)
        events += stream * 0.05
    def extra(events, n):
        water(events, n)
        scatter(events, rng, 8, lambda: lowpass(step_water(rng, int(rng.integers(0, 3))), 1800), 0.9, (0.03, 0.06), 2, AMB_LEN - 6)
    return underground(rng, 3.0, 2200, (40, 200, 0.10), 40, 3, 2, 0, extra)


@sound("amb_maze_kings_row", "ambient", "Ambience", "Kings' row: tall halls, long echoes, a far bronze note", loop=True, positional=False, volume_db=-6)
def amb_maze_kings_row(rng, v):
    return district_bed(rng, 4.2, 2000, (35, 160, 0.11), 8, 4, 3, 1,
                        lambda: bell(rng, rng.uniform(98, 131), 6.0, 4.0) * 0.4, 3, (0.02, 0.05))


@sound("amb_maze_old_diggings", "ambient", "Ambience", "Old diggings: earth trickling, props creaking, a pick far off", loop=True, positional=False, volume_db=-6)
def amb_maze_old_diggings(rng, v):
    def extra(events, n):
        scatter(events, rng, 6, lambda: lowpass(pick_strike(rng, int(rng.integers(0, 3))), 1200), 0.9, (0.02, 0.05), 2, AMB_LEN - 6)
        scatter(events, rng, 5, lambda: lowpass(rubble_fall(rng, 0), 1500) * 0.5, 0.9, (0.02, 0.05), 2, AMB_LEN - 6)
    return underground(rng, 1.6, 2800, (60, 260, 0.11), 10, 10, 2, 1, extra)


@sound("amb_maze_warriors_rest", "ambient", "Ambience", "Warriors' rest: iron settling on stone, a far drumbeat", loop=True, positional=False, volume_db=-6)
def amb_maze_warriors_rest(rng, v):
    def extra(events, n):
        scatter(events, rng, 7, lambda: lowpass(clang(rng, rng.uniform(380, 700), 0.8, 0.5), 3000) * 0.5, 0.9, (0.02, 0.05), 2, AMB_LEN - 6)
        t = 8.0
        while t < AMB_LEN - 8:
            for k in range(3):
                place(events, pan(lowpass(frame_drum(rng, 70, 0.6, 0.2), 400) * 0.06, rng.uniform(-0.5, 0.5)), secs(t + k * 1.1))
            t += rng.uniform(16, 24)
    return underground(rng, 2.8, 2600, (45, 210, 0.11), 8, 6, 2, 1, extra)


@sound("amb_maze_keepers_quarters", "ambient", "Ambience", "Keepers' quarters: draughts under doors, a latch, keys far off", loop=True, positional=False, volume_db=-6)
def amb_maze_keepers_quarters(rng, v):
    def extra(events, n):
        draught = wind(rng, n, 300, 1200, 0.2, 2.0, 0.08)
        events += draught
        scatter(events, rng, 6, lambda: lowpass(clang(rng, rng.uniform(1800, 2600), 0.3, 0.15), 6000) * 0.3, 0.9, (0.02, 0.04), 2, AMB_LEN - 6)
    return underground(rng, 2.0, 3200, (55, 240, 0.10), 10, 6, 1, 1, extra)


@sound("amb_maze_kin_vaults", "ambient", "Ambience", "Kin vaults: a low hum in the stone, slow breathing of sealed air", loop=True, positional=False, volume_db=-6)
def amb_maze_kin_vaults(rng, v):
    def extra(events, n):
        t = np.arange(n) / SR
        swell = 0.5 + 0.5 * np.sin(2 * np.pi * t / 16.0)
        hum = lowpass(brown(n, rng), 140) * swell * 0.12
        events[:, 0] += hum + sine(55.0, n) * 0.02 * swell
        events[:, 1] += hum + sine(55.4, n) * 0.02 * swell
    return underground(rng, 3.6, 1900, (30, 150, 0.12), 6, 4, 3, 1, extra)


@sound("amb_maze_shrine", "ambient", "Ambience", "Shrine district: a far chant on the edge of hearing, a bell once", loop=True, positional=False, volume_db=-6)
def amb_maze_shrine(rng, v):
    def extra(events, n):
        for i in range(4):
            w = whisper(rng_for(f"shrine_w{i}"), 0) * 0.08
            place(events, pan(lowpass(w, 2500), rng.uniform(-1, 1)), secs(rng.uniform(2, AMB_LEN - 6)))
        for c, f in enumerate([midi(45), midi(45.1)]):
            src = saw(f * np.ones(n), harmonics=20)
            events[:, c] += vowel_morph(src, ["o", "u", "o", "a"], q=6, block=1024) * smooth_random(n, 0.06, rng, 0.0, 1.0) * 0.015
        place(events, pan(bell(rng, 147, 6.0, 4.0) * 0.05, 0.3), secs(rng.uniform(20, 40)))
    return underground(rng, 3.4, 2100, (40, 180, 0.10), 6, 4, 1, 0, extra)


@sound("amb_deep", "ambient", "Ambience", "The deep: a slow pulse, a low choir of nothing, the breath of something enormous", loop=True, positional=False, volume_db=-6)
def amb_deep(rng, v):
    def deep(events, n):
        t = np.arange(n) / SR
        breath_env = 0.5 + 0.5 * np.sin(2 * np.pi * t / 8.0)  # 8 s breath, 8 per loop
        br = lowpass(brown(n, rng), 180) * breath_env ** 2 * 0.25
        events[:, 0] += br
        events[:, 1] += br
        for c, det in enumerate([0.0, 0.15]):
            src = saw(midi(38 + det) * np.ones(n), harmonics=30) * 0.5 + saw(midi(45 - det) * np.ones(n), harmonics=20) * 0.3
            ch = vowel_morph(src, ["u", "o", "u", "a", "o", "u", "o", "u"], q=6, block=1024)
            events[:, c] += ch * smooth_random(n, 0.05, rng, 0.2, 1.0) * 0.03
    return underground(rng, 4.5, 1800, (30, 140, 0.14), 6, 4, 5, 2, deep)


@sound("amb_camp", "ambient", "Ambience", "Looters' camp: campfire, canvas in the wind, a smith somewhere", loop=True, positional=False, volume_db=-6)
def amb_camp(rng, v):
    buf = amb_buffer()
    n = len(buf)
    buf += wind(rng, n, 200, 700, 0.1, 1.0, 0.15)
    fire = lowpass(pink(n, rng), 350) * smooth_random(n, 1.0, rng, 0.6, 1.0) * 0.25
    cr = crackle(rng, n, 14)
    buf += pan(fire, -0.3) + pan(cr * 0.5, -0.3)
    flap = np.zeros(n)
    for _ in range(10):
        t = rng.uniform(0, AMB_LEN)
        place(flap, ui_open(rng, 0) * 0.08, secs(t))
    buf += pan(lowpass(flap, 3000), 0.5)
    anvil = np.zeros(n)
    t = 6.0
    while t < AMB_LEN - 6:
        for k in range(rng.integers(3, 7)):
            place(anvil, clang(rng, 1250, 0.8, 0.5) * 0.06, secs(t + k * 0.55))
        t += rng.uniform(12, 20)
    ir = reverb_ir(1.2, rng, 3000)
    buf += convolve(lowpass(anvil, 4000), ir)[:n] * pan(np.ones(1), 0.7)[0]
    return finish_loop(normalize(buf, -6))


@sound("amb_dread", "ambient", "Ambience", "Dread layer: fade in over the level ambience as dread rises", loop=True, positional=False, volume_db=-10)
def amb_dread(rng, v):
    buf = amb_buffer()
    n = len(buf)
    for c in range(2):
        tones = sum(sine(f * (1 + 0.002 * c) * (1 + 0.003 * smooth_random(n, 0.3, rng, -1, 1)), n) * smooth_random(n, 0.15, rng, 0, 1) ** 2
                    for f in [1661, 1760, 1864, 2489])
        buf[:, c] += tones * 0.03
        buf[:, c] += bandpass(pink(n, rng), 3000, 9000) * smooth_random(n, 0.2, rng, 0, 1) ** 3 * 0.15
    whispers = np.zeros((n, 2))
    for i in range(6):
        w = whisper(rng_for(f"dread_w{i}"), 0) * 0.25
        place(whispers, pan(w, rng.uniform(-1, 1)), secs(rng.uniform(2, AMB_LEN - 4)))
    buf += whispers
    buf[:, 0] += sine(36.7, n) * 0.08
    buf[:, 1] += sine(36.9, n) * 0.08
    return finish_loop(normalize(buf, -8))


# ======================================================================
# Music
# ======================================================================


def lute_line(rng, notes, bpm, total_beats, bright=0.45, gain=0.35):
    beat = 60 / bpm
    x = np.zeros(secs(total_beats * beat + 6))
    for b, m, d in notes:
        s = pluck(midi(m), max(d * beat + 1.5, 1.5), rng, bright, 0.9975) * gain
        s *= np.concatenate([np.ones(secs(d * beat)), np.linspace(1, 0, len(s) - secs(d * beat))]) if len(s) > secs(d * beat) else 1
        place(x, s, secs(b * beat + rng.uniform(0, 0.012)))
    return x


def pad(rng, chords, bpm, beats_per_chord, vowel="o", gain=0.12):
    beat = 60 / bpm
    x = np.zeros(secs(len(chords) * beats_per_chord * beat + 6))
    for i, ch in enumerate(chords):
        if ch is None:
            continue
        d = beats_per_chord * beat
        k = secs(d + 1.5)
        acc = np.zeros(k)
        for m in ch:
            for det in (-0.08, 0.08):
                fr = midi(m + det) * (1 + 0.003 * sine(rng.uniform(4.5, 5.5), k))
                acc += saw(fr, harmonics=30)
        acc = formant(acc, VOWELS[vowel], 5) * adsr(k, 0.8, 0.5, 0.8, 1.4)
        place(x, acc * gain / len(ch), secs(i * d))
    return lowpass(x, 2500)


@sound("mus_title", "music", "Music", "Title and character creation theme", loop=True, positional=False, volume_db=-4)
def mus_title(rng, v):
    bpm = 56
    beat = 60 / bpm
    bars = 16
    total = bars * 4
    L = secs(total * beat)
    n = L + secs(6)
    # D Phrygian-Dorian colour: D Eb F G A Bb C, original melody.
    mel = [
        (0, 62, 2), (2, 65, 1), (3, 67, 1), (4, 69, 3), (7, 67, 1),
        (8, 65, 2), (10, 63, 2), (12, 62, 4),
        (16, 69, 2), (18, 70, 1), (19, 69, 1), (20, 67, 2), (22, 65, 2),
        (24, 67, 1), (25, 65, 1), (26, 63, 2), (28, 62, 4),
        (32, 74, 2), (34, 72, 1), (35, 70, 1), (36, 69, 3), (39, 70, 1),
        (40, 72, 2), (42, 70, 1), (43, 69, 1), (44, 67, 4),
        (48, 65, 2), (50, 67, 1), (51, 69, 1), (52, 70, 2), (54, 69, 2),
        (56, 67, 1), (57, 65, 1), (58, 63, 2), (60, 62, 4),
    ]
    lute = lute_line(rng, mel, bpm, total, 0.4, 0.32)
    # low arpeggio: D A D F per bar
    arp = []
    roots = [50, 50, 51, 50, 50, 48, 51, 50, 46, 48, 50, 50, 46, 43, 45, 50]
    for b, r in enumerate(roots):
        for k, iv in enumerate([0, 7, 12, 7]):
            arp.append((b * 4 + k, r - 12 + iv, 1))
    bass = lute_line(rng, arp, bpm, total, 0.2, 0.18)
    chords = [[50, 57, 62], [50, 57, 62], [51, 58, 63], [50, 57, 62], [50, 57, 65], [48, 55, 64], [51, 58, 63], [50, 57, 62],
              [46, 53, 62], [48, 55, 63], [50, 57, 65], [50, 57, 62], [46, 53, 62], [43, 50, 58], [45, 52, 61], [50, 57, 62]]
    choir = pad(rng, chords, bpm, 4, "o", 0.10)
    drone = np.zeros(n)
    drone += (saw(midi(38) * np.ones(n), harmonics=20) * 0.5 + sine(midi(26), n)) * 0.06
    drone = lowpass(drone, 400) * (0.7 + 0.3 * sine(0.05, n))
    drums = np.zeros(n)
    for b in range(4, bars):
        place(drums, frame_drum(rng, 75, 1.2, 0.25) * 0.35, secs(b * 4 * beat))
        if b % 2:
            place(drums, frame_drum(rng, 90, 0.6, 0.3) * 0.15, secs((b * 4 + 2.5) * beat))
    mix = np.zeros(n)
    for part in (lute, bass * 0.9, choir * 1.0, drone, drums):
        mix[:min(n, len(part))] += part[:n]
    ir = reverb_ir(3.2, rng, 3000)
    st = wet(mix, ir, 0.3)[:n]
    st[:, 0] += pan(lute[:n], -0.25)[:, 0] * 0.15
    st[:, 1] += pan(choir[:n], 0.3)[:, 1] * 0.1
    return fold_loop(normalize(st, -3), L, secs(6))


@sound("mus_camp", "music", "Music", "Camp tune: a looters' lute by the fire", loop=True, positional=False, volume_db=-8)
def mus_camp(rng, v):
    bpm = 132  # in eighth notes, 6/8 feel: 2 groups of 3 per bar
    e = 60 / bpm
    bars = 16
    total = bars * 6
    L = secs(total * e)
    n = L + secs(5)
    # D Dorian, original tune in 6/8.
    phrase_a = [(0, 62, 2), (2, 64, 1), (3, 65, 2), (5, 67, 1), (6, 69, 3), (9, 67, 2), (11, 65, 1),
                (12, 64, 2), (14, 62, 1), (15, 60, 2), (17, 62, 1), (18, 64, 3), (21, 57, 3),
                (24, 62, 2), (26, 64, 1), (27, 65, 2), (29, 67, 1), (30, 69, 2), (32, 71, 1), (33, 72, 3),
                (36, 71, 2), (38, 69, 1), (39, 67, 2), (41, 64, 1), (42, 62, 6)]
    phrase_b = [(0, 69, 2), (2, 72, 1), (3, 74, 3), (6, 72, 2), (8, 71, 1), (9, 69, 3),
                (12, 67, 2), (14, 69, 1), (15, 71, 2), (17, 67, 1), (18, 64, 3), (21, 65, 3),
                (24, 67, 2), (26, 65, 1), (27, 64, 2), (29, 62, 1), (30, 60, 3), (33, 64, 3),
                (36, 65, 2), (38, 64, 1), (39, 60, 2), (41, 57, 1), (42, 62, 6)]
    mel = [(b, m, d) for b, m, d in phrase_a] + [(b + 48, m, d) for b, m, d in phrase_b]
    lute = lute_line(rng, mel, bpm, total, 0.55, 0.3)
    roots = [50, 50, 48, 45, 50, 50, 55, 50, 57, 57, 55, 52, 55, 48, 45, 50]
    acc = []
    for b, r in enumerate(roots):
        acc += [(b * 6, r - 12, 2), (b * 6 + 2, r - 5, 1), (b * 6 + 3, r, 2), (b * 6 + 5, r - 5, 1)]
    strum = lute_line(rng, acc, bpm, total, 0.3, 0.16)
    drums = np.zeros(n)
    for b in range(bars):
        place(drums, frame_drum(rng, 95, 0.5, 0.35) * 0.3, secs(b * 6 * e))
        place(drums, frame_drum(rng, 140, 0.25, 0.6) * 0.12, secs((b * 6 + 3) * e))
        place(drums, frame_drum(rng, 160, 0.2, 0.7) * 0.07, secs((b * 6 + 5) * e))
    mix = np.zeros(n)
    for part in (lute, strum, drums):
        mix[:min(n, len(part))] += part[:n]
    ir = reverb_ir(1.0, rng, 4000)
    st = wet(mix, ir, 0.18)[:n]
    return fold_loop(normalize(st, -3), L, secs(5))


@sound("sting_death", "music", "Music", "Death screen sting", positional=False, volume_db=-4)
def sting_death(rng, v):
    n = secs(7.0)
    x = np.zeros(n)
    place(x, bell(rng, 73.4, 7.0, 4.5) * 0.5, 0)
    for i, m in enumerate([62, 61, 58, 57, 50]):
        place(x, pluck(midi(m), 2.0, rng, 0.3, 0.997) * 0.3, secs(0.6 + i * 0.55))
    x += pad(rng, [[38, 45, 50]], 60, 6, "u", 0.08)[:n]
    ir = reverb_ir(3.5, rng, 2500)
    return wet(x, ir, 0.35)[:n]


@sound("sting_home", "music", "Music", "Back at camp with the haul: arrival sting", positional=False, volume_db=-6)
def sting_home(rng, v):
    n = secs(5.0)
    x = np.zeros(n)
    for i, m in enumerate([62, 66, 69, 74]):
        place(x, pluck(midi(m), 2.6, rng, 0.55, 0.998) * 0.3, secs(i * 0.22))
    x += pad(rng, [[50, 57, 62, 66]], 60, 3, "a", 0.08)[:n]
    place(x, frame_drum(rng, 85, 1.0, 0.3) * 0.35, 0)
    ir = reverb_ir(2.0, rng, 3500)
    return wet(x, ir, 0.3)[:n]


# ======================================================================
# Output
# ======================================================================


def level(x, peak_db, target_db=-16.0):
    """Bring the loud part of a sound (90th percentile of 50 ms frames) to
    target_db, without letting the peak exceed peak_db. Keeps effects at a
    similar perceived level so volume_db in the manifest does the mixing."""
    mono = x if x.ndim == 1 else x.mean(1)
    f = secs(0.05)
    frames = [np.sqrt(np.mean(mono[i:i + f] ** 2)) for i in range(0, max(len(mono) - f, 1), f)]
    loud = np.percentile(frames, 90) + 1e-9
    g = min(10 ** (target_db / 20) / loud, 10 ** (peak_db / 20) / (np.max(np.abs(x)) + 1e-12))
    return x * g


def write_file(path, x, ogg):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if not ogg:
        sf.write(path, x, SR, subtype="PCM_16")
        return
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
        sf.write(tmp.name, x, SR, subtype="FLOAT")
    try:
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", tmp.name, "-c:a", "libvorbis", "-q:a", "4",
                        "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", path], check=True)
    finally:
        os.unlink(tmp.name)


def render(entry):
    files = []
    for v in range(entry["variants"]):
        name = entry["id"] if entry["variants"] == 1 else f"{entry['id']}_{v + 1}"
        rng = rng_for(name)
        x = np.asarray(entry["fn"](rng, v), dtype=float)
        ogg = entry["loop"] or entry["kind"] in ("ambient", "music")
        if not entry["loop"]:
            x = trim_silence(x)
            x = fade(x, 0.0, 0.01)
        if entry["kind"] in ("ambient", "music"):
            x = x if x.ndim == 2 else np.stack([x, x], 1)
        elif x.ndim == 2:
            x = x.mean(1)
        if entry["loop"]:  # filter around the loop so the seam stays clean
            n = len(x)
            x = highpass(np.concatenate([x, x, x]), 25, 2)[n:2 * n]
        else:
            x = highpass(x, 25, 2)  # no DC or sub-audio rumble
        x = level(x, -1.0 if not entry["loop"] else -3.0)
        ext = "ogg" if ogg else "wav"
        rel = f"{entry['folder']}/{name}.{ext}"
        write_file(os.path.join(OUT, rel), x, ogg)
        files.append(rel)
    return files


def fix_imports(sounds):
    """Turn looping on in the .import files Godot wrote for looped Oggs.

    Godot creates the .import files with loop=false on first import; run
    `godot --headless --path godot --import` once, then this (--imports), then
    import again so the cache picks up the change."""
    changed = 0
    for s in sounds:
        for f in s["files"]:
            path = os.path.join(ROOT, "godot", f[len("res://"):]) + ".import"
            if not os.path.exists(path) or not f.endswith(".ogg"):
                continue
            text = open(path).read()
            want = "loop=true" if s["loop"] else "loop=false"
            new = text.replace("loop=false", want).replace("loop=true", want)
            if new != text:
                open(path, "w").write(new)
                changed += 1
    return changed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", help="comma-separated sound ids to rebuild")
    ap.add_argument("--imports", action="store_true", help="only set loop flags in existing .import files")
    args = ap.parse_args()
    if args.imports:
        sounds = json.load(open(os.path.join(OUT, "sounds.json")))["sounds"]
        print(f"{fix_imports(sounds)} .import file(s) updated")
        return
    only = set(args.only.split(",")) if args.only else None
    manifest_path = os.path.join(OUT, "sounds.json")
    manifest = {}
    if only and os.path.exists(manifest_path):
        manifest = {s["id"]: s for s in json.load(open(manifest_path))["sounds"]}
    for e in REGISTRY:
        # Legacy music is available for explicit offline rebuilds only.
        if e["kind"] == "music" and not only:
            continue
        if only and e["id"] not in only:
            continue
        files = render(e)
        manifest[e["id"]] = dict(id=e["id"], kind=e["kind"], bus=e["bus"], loop=e["loop"], positional=e["positional"],
                                 volume_db=e["volume_db"], files=[f"res://audio/{f}" for f in files], use=e["use"])
        print(f"{e['id']:22s} {len(files)} file(s)")
    order = [e["id"] for e in REGISTRY if e["kind"] != "music"]
    data = {
        "about": "Dungeon Blade sound effects and ambience. Pick one of `files` at random "
                 "for each play. Positional sounds are mono for AudioStreamPlayer2D; others play unpositioned.",
        "buses": ["Music", "Ambience", "SFX", "Voices", "Magic", "UI"],
        "sounds": [manifest[i] for i in order if i in manifest],
    }
    with open(manifest_path, "w") as f:
        json.dump(data, f, indent=1)
        f.write("\n")
    fix_imports(data["sounds"])


if __name__ == "__main__":
    main()
