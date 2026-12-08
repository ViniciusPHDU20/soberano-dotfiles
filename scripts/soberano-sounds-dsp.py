#!/usr/bin/env python3
"""Soberano Thematic Audio DSP Engine.

Synthesizes characteristic 48 kHz mono PCM waveforms for all 16 Soberano themes
and 10 UI interaction events using distinct physical/synth models per theme:
  - Karplus-Strong plucked strings (koto / kalimba / chime)
  - Modal inharmonic resonators (temple bell, quartz crystal, handpan, steel ruler)
  - Dynamic FM + stepped bitcrush (cyberpunk, retro chiptune, ROG servo)
  - Sub-bass + narrow radar sonar (crimson eclipse)
  - Warm analog Maj9 pad + soft drive (catppuccin velvet)
  - Shimmer detuned boreal chorus (aurora soundstage, nordic horn)
  - Swiss mechanical escapement impulse ticks (zero tail)
  - Wood/bamboo marimba percussion + pink-noise breath/pen transients
"""

from __future__ import annotations

import math
import os
import sys
import wave
import numpy as np

RATE = 48_000


def _env_ad(n: int, atk_s: float, dec_curve: float = 4.0) -> np.ndarray:
    a = max(16, int(atk_s * RATE))
    a = min(a, max(16, n // 3))
    env = np.empty(n, dtype=np.float64)
    env[:a] = np.sin(np.linspace(0.0, math.pi * 0.5, a))
    t_rem = np.linspace(0.0, 1.0, n - a)
    env[a:] = np.exp(-dec_curve * t_rem) * (1.0 - t_rem * 0.15)
    # Anti-click tail fade (at least 4 ms)
    tail = min(n // 4, max(64, int(0.008 * RATE)))
    env[-tail:] *= np.linspace(1.0, 0.0, tail)
    return env


def _lp1(sig: np.ndarray, cutoff_hz: float) -> np.ndarray:
    if cutoff_hz >= RATE * 0.45:
        return sig
    rc = 1.0 / (2.0 * math.pi * max(40.0, cutoff_hz))
    dt = 1.0 / RATE
    alpha = dt / (rc + dt)
    out = np.empty_like(sig)
    y = 0.0
    a = alpha
    b = 1.0 - a
    for i, x in enumerate(sig):
        y = a * x + b * y
        out[i] = y
    return out


def _hp1(sig: np.ndarray, cutoff_hz: float) -> np.ndarray:
    if cutoff_hz <= 20.0:
        return sig
    return sig - _lp1(sig, cutoff_hz)


def _reverb(sig: np.ndarray, wet: float = 0.25, room_scale: float = 1.0) -> np.ndarray:
    if wet <= 0.01:
        return sig
    pad = int(0.18 * room_scale * RATE)
    buf = np.zeros(len(sig) + pad, dtype=np.float64)
    buf[: len(sig)] = sig
    taps = [
        (int(0.019 * room_scale * RATE), 0.52),
        (int(0.031 * room_scale * RATE), 0.38),
        (int(0.053 * room_scale * RATE), 0.27),
        (int(0.089 * room_scale * RATE), 0.18),
        (int(0.137 * room_scale * RATE), 0.11),
    ]
    acc = np.zeros_like(buf)
    for d, g in taps:
        if d > 0 and d < len(buf):
            acc[d:] += buf[:-d] * g
    acc = _lp1(acc, 5500.0)
    mix = buf * (1.0 - wet * 0.4) + acc * wet
    tail = min(len(mix) // 4, int(0.025 * RATE))
    mix[-tail:] *= np.linspace(1.0, 0.0, tail)
    return mix


def _noise_burst(dur: float, lp_hz: float, hp_hz: float = 200.0, seed: int = 7) -> np.ndarray:
    n = max(64, int(dur * RATE))
    rng = np.random.default_rng(seed)
    x = rng.uniform(-1.0, 1.0, n)
    x = _lp1(x, lp_hz)
    x = _hp1(x, hp_hz)
    return x * _env_ad(n, 0.0015, 7.0)


def _karplus(freq: float, dur: float, bright: float = 0.48, damp: float = 0.996, seed: int = 11) -> np.ndarray:
    n = max(128, int(dur * RATE))
    delay = max(4, int(round(RATE / max(40.0, freq))))
    rng = np.random.default_rng(seed)
    ring = rng.uniform(-1.0, 1.0, delay)
    ring = _lp1(ring, freq * (3.0 + bright * 8.0))
    out = np.empty(n, dtype=np.float64)
    idx = 0
    prev = ring[-1]
    c = 0.5 * (0.45 + 0.5 * bright)
    for i in range(n):
        cur = ring[idx]
        out[i] = cur
        flt = damp * (c * cur + (1.0 - c) * prev)
        prev = cur
        ring[idx] = flt
        idx = (idx + 1) % delay
    tail = min(n // 4, int(0.015 * RATE))
    out[-tail:] *= np.linspace(1.0, 0.0, tail)
    return out


def _modal(freq: float, partials: list[tuple[float, float, float]], dur: float, atk: float = 0.002) -> np.ndarray:
    n = max(128, int(dur * RATE))
    t = np.arange(n, dtype=np.float64) / RATE
    out = np.zeros(n, dtype=np.float64)
    for ratio, amp, decay in partials:
        f = freq * ratio
        if f >= RATE * 0.45:
            continue
        out += amp * np.sin(2.0 * math.pi * f * t) * np.exp(-decay * t)
    out *= _env_ad(n, atk, 0.6)
    return out


def _fm_tone(
    f0: float,
    f1: float,
    mod_ratio: float,
    idx0: float,
    idx1: float,
    dur: float,
    atk: float = 0.002,
    dec: float = 4.5,
    crush_bits: int = 0,
) -> np.ndarray:
    n = max(128, int(dur * RATE))
    t = np.linspace(0.0, dur, n, endpoint=False)
    freq_env = f0 * ((f1 / max(20.0, f0)) ** (t / max(1e-6, dur)))
    idx_env = idx0 + (idx1 - idx0) * (t / max(1e-6, dur))
    c_phase = 2.0 * math.pi * np.cumsum(freq_env) / RATE
    m_phase = 2.0 * math.pi * np.cumsum(freq_env * mod_ratio) / RATE
    sig = np.sin(c_phase + idx_env * np.sin(m_phase)) * _env_ad(n, atk, dec)
    if crush_bits > 0:
        levels = float(1 << crush_bits)
        sig = np.round(sig * levels) / levels
    return sig


def _pulse_arp(freqs: list[float], step_s: float, duty: float = 0.25, glide_end: bool = False) -> np.ndarray:
    chunks = []
    for i, f in enumerate(freqs):
        n = max(64, int(step_s * RATE))
        t = np.arange(n, dtype=np.float64) / RATE
        ph = (f * t) % 1.0
        w = np.where(ph < duty, 0.85, -0.85)
        dec = 5.5 if (glide_end and i == len(freqs) - 1) else 2.2
        w *= _env_ad(n, 0.001, dec)
        chunks.append(w)
    out = np.concatenate(chunks)
    # Subtle 10 kHz DAC filter to keep pulse authentic yet easy on ears
    return _lp1(out, 9200.0)


def _shimmer_chord(root: float, ratios: list[float], dur: float, atk: float, detune_cents: float = 6.0, warm_drive: float = 0.0) -> np.ndarray:
    n = max(128, int(dur * RATE))
    t = np.arange(n, dtype=np.float64) / RATE
    out = np.zeros(n, dtype=np.float64)
    detune = 2.0 ** (detune_cents / 1200.0)
    for idx, r in enumerate(ratios):
        f = root * r
        amp = 1.0 / (1.0 + idx * 0.45)
        out += amp * np.sin(2.0 * math.pi * f * t)
        out += amp * 0.55 * np.sin(2.0 * math.pi * (f * detune) * t + 0.7)
        out += amp * 0.55 * np.sin(2.0 * math.pi * (f / detune) * t + 1.4)
    if warm_drive > 0.0:
        out = np.tanh(out * (1.0 + warm_drive))
    out *= _env_ad(n, atk, 2.8)
    return out


def _wood_hit(f_start: float, f_end: float, dur: float, pitch_tau: float = 0.012, harmonic: float = 2.98) -> np.ndarray:
    n = max(96, int(dur * RATE))
    t = np.arange(n, dtype=np.float64) / RATE
    f = f_end + (f_start - f_end) * np.exp(-t / pitch_tau)
    ph = 2.0 * math.pi * np.cumsum(f) / RATE
    sig = 0.78 * np.sin(ph) + 0.25 * np.sin(ph * harmonic) * np.exp(-t * 45.0)
    return sig * _env_ad(n, 0.0012, 8.0)


def _concat_gaps(parts: list[np.ndarray], gap_s: float) -> np.ndarray:
    gap = np.zeros(max(1, int(gap_s * RATE)), dtype=np.float64)
    out = []
    for idx, p in enumerate(parts):
        if idx > 0:
            out.append(gap)
        out.append(p)
    return np.concatenate(out)


def _mix(a: np.ndarray, b: np.ndarray, delay_s: float = 0.0, b_gain: float = 1.0) -> np.ndarray:
    d = int(delay_s * RATE)
    total = max(len(a), d + len(b))
    out = np.zeros(total, dtype=np.float64)
    out[: len(a)] += a
    out[d : d + len(b)] += b * b_gain
    return out


def synthesize(slug: str, event: str) -> np.ndarray:
    # Each slug has a completely distinct physical acoustic / synthesis model
    if slug == "nordic-slate":
        # Cold fjord quartz & pure open 5ths with alpine canyon tail
        base = 392.0
        if event == "theme":
            s = _shimmer_chord(base * 0.5, [1.0, 1.5, 2.0, 3.0], 0.72, 0.025, 3.5)
            return _reverb(_lp1(s, 9000), 0.26, 1.3)
        if event == "open":
            return _reverb(_modal(base, [(1.0, 0.8, 12.0), (2.0, 0.35, 16.0)], 0.14, 0.004), 0.16, 0.9)
        if event == "close":
            return _reverb(_modal(base * 0.75, [(1.0, 0.8, 14.0), (1.5, 0.25, 18.0)], 0.14, 0.003), 0.14, 0.8)
        if event == "workspace":
            return _reverb(_concat_gaps([_modal(base * 1.5, [(1.0, 0.8, 22.0)], 0.07), _modal(base * 2.0, [(1.0, 0.7, 18.0)], 0.09)], 0.022), 0.18, 0.9)
        if event == "notify":
            return _reverb(_modal(base * 2.0, [(1.0, 0.9, 5.0), (1.5, 0.5, 7.0), (3.0, 0.25, 10.0)], 0.52, 0.008), 0.28, 1.2)
        if event == "error":
            return _reverb(_concat_gaps([_fm_tone(220, 196, 1.0, 0.6, 0.2, 0.10), _fm_tone(196, 147, 1.0, 0.6, 0.2, 0.14)], 0.03), 0.15)
        if event == "volume":
            return _modal(base * 2.5, [(1.0, 0.9, 55.0)], 0.042, 0.001)
        if event == "mute":
            return _mix(_noise_burst(0.08, 1600, 180), _fm_tone(392, 220, 1.0, 0.2, 0.0, 0.09), 0.0, 0.4)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.015, 7000, 1200), _modal(base * 2.0, [(1.0, 0.9, 26.0)], 0.08)], 0.02), 0.16)
        return _reverb(_fm_tone(base * 1.5, base * 0.5, 1.5, 0.4, 0.0, 0.48, 0.01, 4.0), 0.26, 1.2)

    if slug == "cyberpunk-glow":
        # Night City FM acid chirp + subtle digital bitcrush transient
        if event == "theme":
            s1 = _fm_tone(110, 440, 2.0, 4.5, 0.8, 0.34, 0.002, 3.2, crush_bits=5)
            s2 = _fm_tone(330, 660, 1.5, 2.2, 0.3, 0.44, 0.003, 3.8, crush_bits=6)
            return _reverb(_mix(s1, s2, 0.11, 0.85), 0.22, 0.85)
        if event == "open":
            return _reverb(_fm_tone(260, 780, 2.0, 3.2, 0.4, 0.11, 0.001, 6.0, crush_bits=5), 0.14)
        if event == "close":
            return _reverb(_fm_tone(640, 190, 2.0, 2.8, 0.5, 0.11, 0.001, 6.5, crush_bits=5), 0.14)
        if event == "workspace":
            return _concat_gaps([_fm_tone(440, 520, 1.5, 2.5, 0.5, 0.055, crush_bits=5), _fm_tone(660, 880, 1.5, 2.0, 0.2, 0.065, crush_bits=6)], 0.016)
        if event == "notify":
            return _reverb(_concat_gaps([_fm_tone(587, 587, 2.5, 2.2, 0.1, 0.09, crush_bits=6), _fm_tone(880, 880, 2.0, 1.2, 0.1, 0.26)], 0.02), 0.20)
        if event == "error":
            return _concat_gaps([_fm_tone(180, 140, 1.41, 4.0, 1.5, 0.09, crush_bits=4), _fm_tone(140, 95, 1.41, 4.5, 2.0, 0.13, crush_bits=4)], 0.025)
        if event == "volume":
            return _fm_tone(780, 920, 2.0, 2.2, 0.2, 0.036, crush_bits=5)
        if event == "mute":
            return _mix(_noise_burst(0.06, 4800, 900), _fm_tone(420, 120, 3.0, 3.0, 0.5, 0.09, crush_bits=4), 0.0, 0.7)
        if event == "shot":
            return _concat_gaps([_noise_burst(0.014, 9500, 2000), _fm_tone(920, 1440, 2.0, 3.0, 0.3, 0.065, crush_bits=5)], 0.016)
        return _reverb(_fm_tone(520, 95, 2.0, 3.5, 0.6, 0.44, 0.002, 4.2, crush_bits=5), 0.24)

    if slug == "catppuccin-velvet":
        # Warm analog Maj9 lo-fi Rhodes chord + silky lowpass
        base = 261.63  # C4
        if event == "theme":
            s = _shimmer_chord(base, [1.0, 1.25, 1.5, 1.875, 2.25], 0.78, 0.045, 5.0, warm_drive=0.6)
            return _reverb(_lp1(s, 2600), 0.30, 1.1)
        if event == "open":
            return _reverb(_lp1(_shimmer_chord(base * 1.25, [1.0, 1.5], 0.15, 0.018, 4.0, 0.3), 2400), 0.20)
        if event == "close":
            return _reverb(_lp1(_shimmer_chord(base, [1.5, 1.0], 0.15, 0.018, 4.0, 0.3), 2100), 0.18)
        if event == "workspace":
            return _reverb(_lp1(_concat_gaps([_modal(349.2, [(1.0, 0.9, 18.0), (2.0, 0.2, 24.0)], 0.08, 0.006), _modal(440.0, [(1.0, 0.85, 16.0)], 0.09, 0.006)], 0.018), 2600), 0.20)
        if event == "notify":
            s = _mix(_modal(523.25, [(1.0, 0.8, 6.0), (2.0, 0.2, 10.0)], 0.45, 0.015), _modal(659.25, [(1.0, 0.7, 5.5)], 0.45, 0.015), 0.06, 0.85)
            return _reverb(_lp1(s, 2900), 0.28)
        if event == "error":
            return _lp1(_concat_gaps([_wood_hit(185, 150, 0.09), _wood_hit(155, 118, 0.12)], 0.03), 1800)
        if event == "volume":
            return _lp1(_wood_hit(440, 415, 0.042, 0.008, 2.0), 2500)
        if event == "mute":
            return _lp1(_noise_burst(0.09, 1400, 140), 1400)
        if event == "shot":
            return _lp1(_concat_gaps([_noise_burst(0.012, 3200, 400), _modal(587.3, [(1.0, 0.8, 20.0)], 0.08, 0.004)], 0.02), 2800)
        return _reverb(_lp1(_shimmer_chord(base * 0.75, [1.5, 1.0, 0.5], 0.52, 0.025, 4.0, 0.4), 1900), 0.30)

    if slug == "japanese-minimalist":
        # Bamboo shishi-odoshi knock + inharmonic bronze temple bell (In pentatonic: D, Eb, G, A, Bb)
        if event == "theme":
            bamboo = _wood_hit(290, 145, 0.14, 0.014, 2.76)
            bell = _modal(587.3, [(1.0, 0.9, 3.2), (2.756, 0.45, 5.0), (5.404, 0.22, 8.5)], 0.82, 0.003)
            koto = _karplus(440.0, 0.52, bright=0.45, damp=0.996)
            return _reverb(_mix(_mix(bamboo, bell, 0.10, 0.95), koto, 0.18, 0.55), 0.34, 1.25)
        if event == "open":
            return _reverb(_mix(_wood_hit(340, 210, 0.09), _karplus(587.3, 0.14, 0.5, 0.994), 0.02, 0.65), 0.24)
        if event == "close":
            return _reverb(_wood_hit(240, 125, 0.10, 0.015, 2.76), 0.26)
        if event == "workspace":
            # Koto grace interval D5 -> G5
            return _reverb(_concat_gaps([_karplus(587.3, 0.10, 0.45, 0.994, 1), _karplus(784.0, 0.13, 0.50, 0.994, 2)], 0.025), 0.26)
        if event == "notify":
            return _reverb(_modal(622.25, [(1.0, 0.9, 3.0), (2.756, 0.42, 4.8), (5.404, 0.18, 8.0)], 0.78, 0.002), 0.38, 1.3)
        if event == "error":
            return _reverb(_concat_gaps([_wood_hit(165, 110, 0.10), _wood_hit(130, 88, 0.12)], 0.045), 0.22)
        if event == "volume":
            return _wood_hit(620, 480, 0.038, 0.006, 2.76)
        if event == "mute":
            return _reverb(_mix(_noise_burst(0.08, 2200, 350), _wood_hit(190, 100, 0.08), 0.0, 0.55), 0.22)
        if event == "shot":
            return _reverb(_concat_gaps([_wood_hit(540, 320, 0.025), _modal(880.0, [(1.0, 0.8, 14.0), (2.76, 0.3, 20.0)], 0.14)], 0.018), 0.24)
        return _reverb(_mix(_karplus(587.3, 0.45, 0.4, 0.995), _modal(293.66, [(1.0, 0.9, 3.5), (2.756, 0.3, 6.0)], 0.65, 0.005), 0.08, 0.8), 0.36, 1.3)

    if slug == "everforest-mist":
        # Organic pine forest wind breath + warm wooden marimba + minor pentatonic leaf chime
        if event == "theme":
            breath = _noise_burst(0.24, 1600, 260, seed=19) * 0.32
            m1 = _wood_hit(330, 329, 0.26, 0.004, 3.98)
            m2 = _wood_hit(392, 391, 0.28, 0.004, 3.98)
            m3 = _wood_hit(493.88, 492, 0.36, 0.004, 3.98)
            mel = _mix(_mix(m1, m2, 0.09, 0.9), m3, 0.18, 0.95)
            return _reverb(_mix(breath, mel, 0.02, 1.0), 0.24, 1.1)
        if event == "open":
            return _reverb(_mix(_noise_burst(0.05, 1900, 350), _wood_hit(392, 392, 0.11, 0.004, 3.98), 0.01, 0.9), 0.18)
        if event == "close":
            return _reverb(_wood_hit(330, 294, 0.11, 0.006, 3.98), 0.16)
        if event == "workspace":
            return _reverb(_concat_gaps([_wood_hit(392, 390, 0.065, 0.004, 3.98), _wood_hit(493.88, 492, 0.08, 0.004, 3.98)], 0.018), 0.18)
        if event == "notify":
            return _reverb(_mix(_wood_hit(493.88, 492, 0.24, 0.004, 3.98), _wood_hit(659.25, 657, 0.34, 0.004, 3.98), 0.08, 0.85), 0.26)
        if event == "error":
            return _concat_gaps([_wood_hit(185, 150, 0.09), _wood_hit(146, 118, 0.12)], 0.035)
        if event == "volume":
            return _wood_hit(523.25, 520, 0.04, 0.004, 3.98)
        if event == "mute":
            return _noise_burst(0.11, 1800, 240, seed=21)
        if event == "shot":
            return _concat_gaps([_noise_burst(0.014, 2800, 450), _wood_hit(587.3, 585, 0.075, 0.004, 3.98)], 0.018)
        return _reverb(_mix(_wood_hit(392, 390, 0.25), _wood_hit(293.66, 292, 0.38), 0.10, 0.9), 0.28)

    if slug == "crimson-eclipse":
        # Tactical sub-bass impact + crisp high-precision radar sonar ping
        if event == "theme":
            sub = _fm_tone(92, 46, 1.0, 0.8, 0.0, 0.36, 0.002, 5.2)
            ping = _modal(1318.5, [(1.0, 0.85, 5.5), (2.0, 0.3, 11.0)], 0.56, 0.002)
            return _reverb(_mix(sub, ping, 0.05, 0.78), 0.28, 1.15)
        if event == "open":
            return _reverb(_mix(_fm_tone(120, 65, 1.0, 0.4, 0.0, 0.09), _modal(1174.0, [(1.0, 0.75, 18.0)], 0.11, 0.001), 0.01, 0.75), 0.18)
        if event == "close":
            return _reverb(_fm_tone(480, 62, 1.5, 0.9, 0.0, 0.13, 0.001, 6.5), 0.18)
        if event == "workspace":
            return _concat_gaps([_modal(987.8, [(1.0, 0.8, 28.0)], 0.05), _modal(1318.5, [(1.0, 0.8, 22.0)], 0.07)], 0.02)
        if event == "notify":
            p1 = _modal(1480.0, [(1.0, 0.9, 6.0)], 0.32, 0.001)
            return _reverb(_mix(p1, p1 * 0.42, 0.17, 1.0), 0.26)
        if event == "error":
            return _concat_gaps([_fm_tone(110, 72, 1.41, 2.2, 0.5, 0.11), _fm_tone(92, 55, 1.41, 2.5, 0.8, 0.14)], 0.03)
        if event == "volume":
            return _modal(1180.0, [(1.0, 0.85, 58.0)], 0.038, 0.001)
        if event == "mute":
            return _mix(_noise_burst(0.07, 1600, 120), _fm_tone(160, 48, 1.0, 0.5, 0.0, 0.11), 0.0, 0.8)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.014, 5200, 700), _modal(1568.0, [(1.0, 0.8, 24.0)], 0.09)], 0.018), 0.20)
        return _reverb(_mix(_fm_tone(140, 42, 1.0, 0.8, 0.0, 0.48), _modal(987.8, [(1.0, 0.55, 6.0)], 0.44), 0.04, 0.7), 0.30, 1.2)

    if slug == "aurora-soundstage":
        # Ethereal shimmer boreal chorus + crystal harmonic bloom
        base = 293.66  # D4
        if event == "theme":
            s = _shimmer_chord(base, [1.0, 1.5, 2.0, 2.5, 3.0], 0.85, 0.045, 7.5)
            s = _mix(s, _modal(1174.66, [(1.0, 0.45, 3.0), (1.5, 0.3, 4.0)], 0.65, 0.03), 0.12, 0.7)
            return _reverb(s, 0.40, 1.4)
        if event == "open":
            return _reverb(_shimmer_chord(base * 1.5, [1.0, 1.5, 2.0], 0.18, 0.015, 7.0), 0.28, 1.1)
        if event == "close":
            return _reverb(_shimmer_chord(base, [2.0, 1.5, 1.0], 0.18, 0.015, 6.5), 0.26, 1.1)
        if event == "workspace":
            return _reverb(_concat_gaps([_modal(587.3, [(1.0, 0.7, 14.0), (2.0, 0.3, 18.0)], 0.09, 0.008), _modal(880.0, [(1.0, 0.7, 12.0), (2.0, 0.35, 16.0)], 0.11, 0.008)], 0.02), 0.28)
        if event == "notify":
            return _reverb(_shimmer_chord(base * 2.0, [1.0, 1.25, 1.5], 0.58, 0.022, 8.0), 0.38, 1.3)
        if event == "error":
            return _reverb(_concat_gaps([_fm_tone(246.9, 220.0, 1.5, 0.6, 0.1, 0.11), _fm_tone(220.0, 164.8, 1.5, 0.6, 0.1, 0.15)], 0.025), 0.24)
        if event == "volume":
            return _reverb(_modal(880.0, [(1.0, 0.8, 45.0), (1.5, 0.35, 55.0)], 0.048, 0.002), 0.18)
        if event == "mute":
            return _reverb(_mix(_noise_burst(0.09, 3200, 450), _shimmer_chord(base, [1.0], 0.11, 0.01, 5.0), 0.0, 0.5), 0.28)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.014, 7200, 1400), _shimmer_chord(base * 2.0, [1.0, 1.5], 0.11, 0.004, 6.0)], 0.016), 0.28)
        return _reverb(_shimmer_chord(base * 0.75, [2.0, 1.5, 1.0, 0.5], 0.62, 0.03, 7.5), 0.42, 1.4)

    if slug == "tokyo-sakura":
        # Bright Hirajoshi spring koto / kalimba arpeggios (E, F#, G, B, C)
        if event == "theme":
            notes = [659.25, 739.99, 783.99, 987.77, 1046.50]
            plucks = [_karplus(f, 0.34, bright=0.68, damp=0.995, seed=30 + i) for i, f in enumerate(notes)]
            out = plucks[0]
            for idx, p in enumerate(plucks[1:], 1):
                out = _mix(out, p, idx * 0.055, 0.92)
            return _reverb(out, 0.22, 0.95)
        if event == "open":
            return _reverb(_mix(_karplus(659.25, 0.13, 0.68, 0.994, 35), _karplus(987.77, 0.15, 0.72, 0.994, 36), 0.032, 0.9), 0.18)
        if event == "close":
            return _reverb(_mix(_karplus(987.77, 0.12, 0.55, 0.993, 37), _karplus(659.25, 0.14, 0.48, 0.993, 38), 0.032, 0.9), 0.16)
        if event == "workspace":
            return _reverb(_concat_gaps([_karplus(783.99, 0.08, 0.65, 0.992, 39), _karplus(1046.5, 0.10, 0.72, 0.992, 40)], 0.016), 0.16)
        if event == "notify":
            return _reverb(_mix(_karplus(987.77, 0.35, 0.7, 0.995, 41), _karplus(1318.5, 0.42, 0.75, 0.995, 42), 0.075, 0.95), 0.24)
        if event == "error":
            return _concat_gaps([_karplus(329.6, 0.09, 0.35, 0.990, 43), _karplus(261.6, 0.12, 0.30, 0.990, 44)], 0.03)
        if event == "volume":
            return _karplus(1046.5, 0.044, 0.65, 0.988, 45)
        if event == "mute":
            return _mix(_noise_burst(0.06, 4200, 900), _karplus(523.25, 0.08, 0.35, 0.985, 46), 0.0, 0.45)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.012, 6500, 1400), _karplus(1318.5, 0.14, 0.75, 0.993, 47)], 0.015), 0.18)
        return _reverb(_mix(_mix(_karplus(1046.5, 0.32, 0.65, 0.995, 48), _karplus(783.99, 0.35, 0.55, 0.995, 49), 0.08, 0.9), _karplus(659.25, 0.44, 0.45, 0.995, 50), 0.16, 0.85), 0.24)

    if slug == "glassmorphism-frost":
        # Pure crystalline ice chimes & crisp glassy micro-clicks (high clarity)
        partials = [(1.0, 0.9, 6.5), (2.51, 0.55, 11.0), (3.87, 0.28, 16.0)]
        if event == "theme":
            c1 = _modal(987.77, partials, 0.45, 0.001)
            c2 = _modal(1480.0, partials, 0.50, 0.001)
            c3 = _modal(1975.5, partials, 0.58, 0.001)
            return _reverb(_hp1(_mix(_mix(c1, c2, 0.06, 0.85), c3, 0.13, 0.80), 420), 0.28, 1.1)
        if event == "open":
            return _reverb(_hp1(_modal(1480.0, [(1.0, 0.85, 18.0), (2.51, 0.4, 28.0)], 0.11, 0.001), 650), 0.16)
        if event == "close":
            return _reverb(_hp1(_modal(1174.7, [(1.0, 0.85, 22.0), (2.51, 0.35, 32.0)], 0.10, 0.001), 650), 0.14)
        if event == "workspace":
            return _concat_gaps([_modal(1318.5, [(1.0, 0.9, 36.0), (2.51, 0.35, 50.0)], 0.05), _modal(1760.0, [(1.0, 0.9, 32.0), (2.51, 0.35, 45.0)], 0.06)], 0.016)
        if event == "notify":
            return _reverb(_hp1(_mix(_modal(1760.0, partials, 0.42, 0.001), _modal(2349.3, partials, 0.48, 0.001), 0.055, 0.78), 550), 0.30)
        if event == "error":
            return _concat_gaps([_modal(523.25, [(1.0, 0.8, 22.0), (2.11, 0.45, 28.0)], 0.08), _modal(415.3, [(1.0, 0.8, 22.0), (2.11, 0.45, 28.0)], 0.10)], 0.025)
        if event == "volume":
            return _hp1(_modal(2093.0, [(1.0, 0.9, 68.0), (2.51, 0.3, 85.0)], 0.036, 0.001), 800)
        if event == "mute":
            return _hp1(_noise_burst(0.065, 8500, 1800, seed=55), 1400)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.010, 12000, 3200), _modal(2217.5, [(1.0, 0.9, 28.0), (2.51, 0.4, 40.0)], 0.08)], 0.015), 0.22)
        return _reverb(_hp1(_mix(_modal(1975.5, partials, 0.36, 0.001), _modal(987.77, partials, 0.50, 0.001), 0.09, 0.9), 480), 0.30)

    if slug == "rog-cyber-hud":
        # Armory mechanical hardware relays + crisp aggressive mecha servo sweeps (super dry/tight)
        if event == "theme":
            relay = _concat_gaps([_noise_burst(0.012, 6500, 1200), _noise_burst(0.012, 7200, 1500)], 0.022)
            servo = _fm_tone(160, 540, 2.0, 3.2, 0.4, 0.24, 0.001, 5.0)
            drop = _fm_tone(480, 196, 1.5, 2.4, 0.2, 0.22, 0.002, 5.5)
            return _mix(relay, _mix(servo, drop, 0.14, 0.85), 0.04, 1.0)
        if event == "open":
            return _mix(_noise_burst(0.010, 6500, 1500), _fm_tone(280, 720, 2.0, 2.4, 0.2, 0.08, 0.001, 7.0), 0.008, 0.9)
        if event == "close":
            return _mix(_noise_burst(0.010, 5200, 1000), _fm_tone(620, 220, 2.0, 2.4, 0.2, 0.08, 0.001, 7.5), 0.008, 0.9)
        if event == "workspace":
            return _concat_gaps([_noise_burst(0.010, 6800, 1400), _fm_tone(540, 620, 1.5, 1.6, 0.2, 0.042)], 0.012)
        if event == "notify":
            return _concat_gaps([_fm_tone(780, 780, 2.0, 1.8, 0.2, 0.065), _fm_tone(1046, 1046, 2.0, 1.4, 0.1, 0.11)], 0.02)
        if event == "error":
            return _concat_gaps([_fm_tone(160, 130, 1.41, 4.2, 1.5, 0.075), _fm_tone(140, 95, 1.41, 4.5, 2.0, 0.095)], 0.022)
        if event == "volume":
            return _mix(_noise_burst(0.009, 7500, 1800), _fm_tone(640, 680, 1.5, 1.2, 0.1, 0.026), 0.004, 0.7)
        if event == "mute":
            return _concat_gaps([_noise_burst(0.012, 4000, 500), _fm_tone(240, 90, 2.0, 2.5, 0.5, 0.07)], 0.012)
        if event == "shot":
            return _concat_gaps([_noise_burst(0.014, 9000, 1800), _fm_tone(1240, 1480, 1.5, 1.8, 0.2, 0.055)], 0.014)
        return _mix(_noise_burst(0.012, 6000, 1000), _fm_tone(520, 88, 2.0, 3.0, 0.4, 0.36, 0.002, 4.5), 0.02, 0.95)

    if slug == "swiss-editorial":
        # Authentic precision Swiss watch escapement / Leica shutter clicks (ZERO reverb!)
        if event == "theme":
            t1 = _modal(1200.0, [(1.0, 0.9, 65.0), (2.0, 0.45, 95.0)], 0.032, 0.001)
            t2 = _modal(1800.0, [(1.0, 0.9, 65.0), (2.0, 0.45, 95.0)], 0.032, 0.001)
            t3 = _modal(900.0, [(1.0, 0.85, 22.0), (1.5, 0.35, 32.0)], 0.14, 0.001)
            return _concat_gaps([t1, t2, t3], 0.055)
        if event == "open":
            return _concat_gaps([_noise_burst(0.008, 7000, 2200), _modal(1100.0, [(1.0, 0.9, 45.0)], 0.045, 0.001)], 0.01)
        if event == "close":
            return _concat_gaps([_noise_burst(0.008, 5200, 1500), _modal(780.0, [(1.0, 0.9, 48.0)], 0.045, 0.001)], 0.01)
        if event == "workspace":
            return _concat_gaps([_modal(1320.0, [(1.0, 0.9, 75.0)], 0.024, 0.001), _modal(1760.0, [(1.0, 0.9, 70.0)], 0.026, 0.001)], 0.022)
        if event == "notify":
            return _concat_gaps([_modal(1046.5, [(1.0, 0.9, 30.0)], 0.07), _modal(1568.0, [(1.0, 0.9, 22.0)], 0.11)], 0.035)
        if event == "error":
            return _concat_gaps([_wood_hit(240, 210, 0.05), _wood_hit(185, 155, 0.07)], 0.03)
        if event == "volume":
            return _modal(1480.0, [(1.0, 0.95, 110.0), (2.4, 0.3, 140.0)], 0.020, 0.001)
        if event == "mute":
            return _noise_burst(0.045, 3800, 900)
        if event == "shot":
            return _concat_gaps([_noise_burst(0.010, 9000, 2400), _modal(1600.0, [(1.0, 0.85, 85.0)], 0.022), _noise_burst(0.009, 6500, 1800)], 0.018)
        return _concat_gaps([_modal(1200.0, [(1.0, 0.9, 65.0)], 0.028), _modal(880.0, [(1.0, 0.9, 45.0)], 0.05), _modal(440.0, [(1.0, 0.85, 14.0)], 0.18)], 0.035)

    if slug == "retro-terminal":
        # True 8-bit chiptune / TTY stepped pulse-wave arpeggios (no smooth glide!)
        if event == "theme":
            return _pulse_arp([261.63, 329.63, 392.00, 523.25, 659.25], 0.068, duty=0.25, glide_end=True)
        if event == "open":
            return _pulse_arp([440.0, 659.25, 880.0], 0.032, duty=0.25)
        if event == "close":
            return _pulse_arp([880.0, 587.3, 392.0], 0.032, duty=0.25)
        if event == "workspace":
            return _pulse_arp([523.25, 783.99], 0.038, duty=0.18)
        if event == "notify":
            return _pulse_arp([659.25, 880.0, 1318.5, 880.0], 0.052, duty=0.25, glide_end=True)
        if event == "error":
            return _pulse_arp([220.0, 155.56, 110.0], 0.065, duty=0.50, glide_end=True)
        if event == "volume":
            return _pulse_arp([987.77], 0.032, duty=0.20)
        if event == "mute":
            return _pulse_arp([330.0, 220.0, 130.8], 0.026, duty=0.50)
        if event == "shot":
            return _concat_gaps([_noise_burst(0.015, 4800, 800), _pulse_arp([1046.5, 1568.0], 0.028, duty=0.25)], 0.01)
        return _pulse_arp([659.25, 523.25, 392.0, 261.63, 196.0], 0.065, duty=0.25, glide_end=True)

    if slug == "archipelago-float":
        # Warm tropical handpan / steel tongue drum over calm water drop resonance
        hp = [(1.0, 0.95, 3.8), (2.0, 0.55, 6.2), (3.0, 0.25, 10.5)]
        if event == "theme":
            n1 = _modal(392.0, hp, 0.52, 0.004)
            n2 = _modal(493.88, hp, 0.52, 0.004)
            n3 = _modal(587.33, hp, 0.62, 0.004)
            drop = _fm_tone(420, 960, 1.0, 0.0, 0.0, 0.045, 0.002, 5.0)
            return _reverb(_mix(_mix(_mix(n1, n2, 0.11, 0.9), n3, 0.22, 0.9), drop, 0.30, 0.55), 0.32, 1.2)
        if event == "open":
            return _reverb(_fm_tone(380, 860, 1.0, 0.0, 0.0, 0.065, 0.002, 6.0), 0.26)
        if event == "close":
            return _reverb(_fm_tone(780, 340, 1.0, 0.0, 0.0, 0.075, 0.002, 6.5), 0.24)
        if event == "workspace":
            return _reverb(_concat_gaps([_modal(493.88, hp, 0.09, 0.003), _modal(659.25, hp, 0.11, 0.003)], 0.018), 0.24)
        if event == "notify":
            return _reverb(_mix(_modal(587.33, hp, 0.45, 0.003), _modal(783.99, hp, 0.50, 0.003), 0.10, 0.85), 0.32)
        if event == "error":
            return _reverb(_concat_gaps([_modal(246.94, hp, 0.10), _modal(220.0, hp, 0.13)], 0.03), 0.20)
        if event == "volume":
            return _reverb(_fm_tone(520, 840, 1.0, 0.0, 0.0, 0.038, 0.002, 7.0), 0.18)
        if event == "mute":
            return _reverb(_mix(_noise_burst(0.08, 1800, 220), _fm_tone(420, 190, 1.0, 0.0, 0.0, 0.09), 0.0, 0.6), 0.22)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.012, 4200, 700), _modal(880.0, hp, 0.14, 0.002)], 0.018), 0.24)
        return _reverb(_mix(_modal(587.33, hp, 0.38, 0.004), _modal(392.0, hp, 0.54, 0.004), 0.12, 0.9), 0.34, 1.2)

    if slug == "macos-dock":
        # Subtle Cupertino glassy marimba & clean bubble pop
        if event == "theme":
            c1 = _modal(523.25, [(1.0, 0.9, 10.0), (2.0, 0.35, 16.0)], 0.22, 0.003)
            c2 = _modal(659.25, [(1.0, 0.9, 9.0), (2.0, 0.35, 15.0)], 0.25, 0.003)
            c3 = _modal(783.99, [(1.0, 0.95, 7.5), (2.0, 0.4, 14.0)], 0.38, 0.003)
            return _reverb(_mix(_mix(c1, c2, 0.075, 0.9), c3, 0.15, 0.95), 0.16, 0.85)
        if event == "open":
            return _reverb(_wood_hit(440, 660, 0.068, 0.010, 2.0), 0.12)
        if event == "close":
            return _reverb(_wood_hit(620, 392, 0.068, 0.010, 2.0), 0.10)
        if event == "workspace":
            return _concat_gaps([_modal(659.25, [(1.0, 0.85, 32.0)], 0.045, 0.002), _modal(880.0, [(1.0, 0.85, 28.0)], 0.055, 0.002)], 0.015)
        if event == "notify":
            return _reverb(_mix(_modal(783.99, [(1.0, 0.9, 10.0), (2.0, 0.35, 16.0)], 0.22, 0.002), _modal(1046.5, [(1.0, 0.9, 8.0), (2.0, 0.35, 14.0)], 0.28, 0.002), 0.085, 0.9), 0.18)
        if event == "error":
            return _concat_gaps([_wood_hit(240, 196, 0.07), _wood_hit(196, 155, 0.09)], 0.025)
        if event == "volume":
            return _wood_hit(580, 620, 0.034, 0.006, 2.0)
        if event == "mute":
            return _lp1(_noise_burst(0.055, 2600, 400), 2600)
        if event == "shot":
            return _concat_gaps([_noise_burst(0.012, 8500, 1800), _modal(1046.5, [(1.0, 0.8, 35.0)], 0.045)], 0.014)
        return _reverb(_mix(_modal(783.99, [(1.0, 0.85, 12.0)], 0.18), _modal(523.25, [(1.0, 0.9, 8.0)], 0.30), 0.09, 0.9), 0.16)

    if slug == "stealth-dark":
        # Silent-Black mechanical switch dampened thumps & sub-1 kHz matte pulses
        if event == "theme":
            s = _lp1(_mix(_fm_tone(110, 58, 1.0, 0.4, 0.0, 0.34, 0.004, 6.0), _fm_tone(164.8, 82.4, 1.0, 0.3, 0.0, 0.44, 0.006, 5.0), 0.09, 0.8), 950)
            return _reverb(s, 0.18, 0.9)
        if event == "open":
            return _lp1(_wood_hit(180, 115, 0.065, 0.008, 1.5), 900)
        if event == "close":
            return _lp1(_wood_hit(130, 75, 0.070, 0.009, 1.5), 800)
        if event == "workspace":
            return _lp1(_concat_gaps([_wood_hit(196, 147, 0.045), _wood_hit(246, 185, 0.055)], 0.018), 950)
        if event == "notify":
            return _reverb(_lp1(_concat_gaps([_modal(293.66, [(1.0, 0.9, 14.0)], 0.10), _modal(440.0, [(1.0, 0.75, 10.0)], 0.18)], 0.03), 1100), 0.18)
        if event == "error":
            return _lp1(_concat_gaps([_wood_hit(98, 65, 0.085), _wood_hit(82, 52, 0.11)], 0.03), 750)
        if event == "volume":
            return _lp1(_wood_hit(220, 165, 0.032, 0.005, 1.2), 850)
        if event == "mute":
            return _lp1(_noise_burst(0.06, 950, 90), 950)
        if event == "shot":
            return _lp1(_concat_gaps([_noise_burst(0.012, 1600, 220), _wood_hit(260, 140, 0.05)], 0.015), 1400)
        return _reverb(_lp1(_fm_tone(180, 55, 1.0, 0.4, 0.0, 0.40, 0.004, 5.0), 850), 0.22)

    if slug == "portal-c137":
        # Portal Gun C-137 quantum chirp + swirling interdimensional plasma shimmer
        if event == "theme":
            chirp = _fm_tone(290, 1520, 2.41, 3.2, 0.35, 0.14, 0.002, 4.2)
            vortex = _shimmer_chord(369.99, [1.0, 1.414, 1.5, 2.0], 0.44, 0.025, 11.0, 0.45)
            drop = _fm_tone(1240, 440, 1.62, 1.8, 0.2, 0.12, 0.003, 5.5)
            return _reverb(_mix(_mix(chirp, vortex, 0.05, 0.78), drop, 0.24, 0.55), 0.28, 1.15)
        if event == "open":
            return _reverb(_fm_tone(260, 1180, 2.41, 2.6, 0.25, 0.082, 0.002, 5.2), 0.20)
        if event == "close":
            return _reverb(_fm_tone(1040, 185, 2.41, 1.9, 0.15, 0.092, 0.002, 5.6), 0.18)
        if event == "workspace":
            s1 = _fm_tone(480, 920, 2.14, 1.8, 0.2, 0.044, 0.0015, 6.0)
            s2 = _fm_tone(720, 1360, 2.14, 1.6, 0.2, 0.052, 0.0015, 5.8)
            return _reverb(_concat_gaps([s1, s2], 0.014), 0.18)
        if event == "notify":
            b1 = _fm_tone(740, 1108.7, 1.62, 1.5, 0.2, 0.085, 0.002, 5.0)
            b2 = _fm_tone(1108.7, 1480.0, 1.62, 1.3, 0.15, 0.13, 0.002, 4.5)
            return _reverb(_concat_gaps([b1, b2], 0.022), 0.24)
        if event == "error":
            e1 = _fm_tone(310, 155, 2.76, 3.8, 1.2, 0.085, 0.001, 4.5)
            e2 = _fm_tone(220, 108, 2.76, 4.2, 1.4, 0.115, 0.001, 4.2)
            return _concat_gaps([e1, e2], 0.025)
        if event == "volume":
            return _fm_tone(640, 1080, 2.14, 1.4, 0.1, 0.032, 0.001, 7.5)
        if event == "mute":
            return _reverb(_mix(_noise_burst(0.06, 2800, 320, seed=137), _fm_tone(520, 160, 2.41, 2.2, 0.3, 0.075), 0.0, 0.75), 0.16)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.012, 6800, 1200, seed=137), _fm_tone(620, 1680, 2.14, 2.0, 0.2, 0.065)], 0.012), 0.20)
        return _reverb(_mix(_fm_tone(960, 240, 2.41, 2.4, 0.2, 0.22, 0.003, 4.8), _shimmer_chord(246.94, [1.0, 1.5], 0.34, 0.02, 8.0, 0.3), 0.05, 0.7), 0.26)

    if slug == "baphomet-sigil":
        # Liturgical bronze sanctum bell + Diabolus in Musica (tritone sqrt(2)) stone-crypt drone
        bell_p = [(1.0, 0.95, 2.6), (1.4142, 0.44, 3.8), (2.0, 0.60, 4.8), (2.98, 0.26, 7.5)]
        if event == "theme":
            b_low = _modal(146.83, bell_p, 0.62, 0.004)
            b_tri = _modal(207.65, bell_p, 0.56, 0.006)
            drone = _shimmer_chord(73.42, [1.0, 1.5, 2.0], 0.66, 0.05, 8.0, 0.35)
            return _reverb(_mix(_mix(drone, b_low, 0.02, 0.85), b_tri, 0.14, 0.72), 0.38, 1.45)
        if event == "open":
            return _reverb(_mix(_modal(220.0, bell_p, 0.14, 0.002), _fm_tone(110, 220, 1.414, 1.4, 0.2, 0.10), 0.0, 0.6), 0.28, 1.2)
        if event == "close":
            return _reverb(_mix(_modal(155.56, bell_p, 0.16, 0.002), _fm_tone(220, 98, 1.414, 1.5, 0.2, 0.11), 0.0, 0.65), 0.28, 1.2)
        if event == "workspace":
            return _reverb(_concat_gaps([_modal(196.0, bell_p, 0.06, 0.002), _modal(277.18, bell_p, 0.08, 0.002)], 0.016), 0.24)
        if event == "notify":
            return _reverb(_mix(_modal(293.66, bell_p, 0.28, 0.003), _modal(415.30, bell_p, 0.34, 0.003), 0.11, 0.82), 0.34, 1.3)
        if event == "error":
            return _reverb(_concat_gaps([_fm_tone(130.8, 92.5, 1.414, 2.8, 0.9, 0.10), _fm_tone(98.0, 65.4, 1.414, 3.2, 1.0, 0.14)], 0.028), 0.22)
        if event == "volume":
            return _reverb(_modal(329.63, [(1.0, 0.9, 28.0), (1.4142, 0.38, 36.0)], 0.042, 0.0015), 0.16)
        if event == "mute":
            return _reverb(_lp1(_mix(_noise_burst(0.07, 1400, 120, seed=18), _fm_tone(164.8, 73.4, 1.414, 1.6, 0.2, 0.09), 0.0, 0.75), 1400), 0.24)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.014, 3400, 420, seed=18), _modal(440.0, bell_p, 0.13, 0.002)], 0.014), 0.26)
        return _reverb(_mix(_modal(207.65, bell_p, 0.34, 0.004), _modal(146.83, bell_p, 0.52, 0.004), 0.12, 0.92), 0.36, 1.4)

    if slug == "chronos-astrolabe":
        # Mechanical horology escapement tick-tock + antique brass astronomical chime
        brass_p = [(1.0, 0.95, 5.2), (2.0, 0.55, 8.0), (2.76, 0.35, 13.0), (4.05, 0.18, 22.0)]
        if event == "theme":
            t1 = _wood_hit(2400, 1800, 0.022, 0.002, 1.8)
            t2 = _wood_hit(2900, 2100, 0.022, 0.002, 1.8)
            chime = _mix(_modal(523.25, brass_p, 0.44, 0.002), _modal(783.99, brass_p, 0.48, 0.002), 0.09, 0.85)
            return _reverb(_mix(_concat_gaps([t1, t2], 0.065), chime, 0.12, 0.92), 0.24, 1.05)
        if event == "open":
            return _reverb(_mix(_wood_hit(2600, 1900, 0.018), _modal(659.25, brass_p, 0.11, 0.001), 0.012, 0.85), 0.16)
        if event == "close":
            return _reverb(_mix(_wood_hit(1900, 1400, 0.018), _modal(493.88, brass_p, 0.11, 0.001), 0.012, 0.85), 0.15)
        if event == "workspace":
            return _concat_gaps([_wood_hit(2400, 1800, 0.016), _modal(880.0, brass_p, 0.055, 0.001)], 0.018)
        if event == "notify":
            return _reverb(_mix(_modal(783.99, brass_p, 0.22), _modal(1046.5, brass_p, 0.28), 0.085, 0.85), 0.22)
        if event == "error":
            return _concat_gaps([_modal(261.6, brass_p, 0.08), _modal(207.6, brass_p, 0.11)], 0.026)
        if event == "volume":
            return _wood_hit(3100, 2300, 0.016, 0.002, 1.5)
        if event == "mute":
            return _lp1(_mix(_noise_burst(0.04, 3400, 700, seed=19), _wood_hit(1200, 750, 0.03), 0.0, 0.7), 3200)
        if event == "shot":
            return _concat_gaps([_wood_hit(3400, 2600, 0.012), _modal(1318.5, brass_p, 0.075)], 0.014)
        return _reverb(_mix(_modal(783.99, brass_p, 0.24), _modal(523.25, brass_p, 0.38), 0.10, 0.90), 0.26)

    if slug == "radar-sonar":
        # Submarine active hydrophone sonar ping + abyssal depth-echo decay
        ping_p = [(1.0, 1.0, 3.8), (1.004, 0.42, 4.2), (2.0, 0.22, 9.5)]
        if event == "theme":
            p1 = _modal(1174.66, ping_p, 0.42, 0.003)
            p2 = _modal(1760.0, ping_p, 0.38, 0.004)
            sub = _fm_tone(180, 110, 1.0, 0.3, 0.0, 0.35, 0.01, 5.0)
            return _reverb(_mix(_mix(sub, p1, 0.03, 0.95), p2, 0.16, 0.65), 0.44, 1.45)
        if event == "open":
            return _reverb(_modal(1318.5, ping_p, 0.14, 0.002), 0.34, 1.2)
        if event == "close":
            return _reverb(_modal(880.0, ping_p, 0.14, 0.002), 0.32, 1.1)
        if event == "workspace":
            return _reverb(_concat_gaps([_modal(1046.5, ping_p, 0.055), _modal(1480.0, ping_p, 0.075)], 0.018), 0.28)
        if event == "notify":
            return _reverb(_concat_gaps([_modal(1396.9, ping_p, 0.11), _modal(1396.9, ping_p, 0.18)], 0.075), 0.40, 1.35)
        if event == "error":
            return _reverb(_concat_gaps([_fm_tone(340, 210, 1.5, 2.2, 0.4, 0.085), _fm_tone(240, 150, 1.5, 2.4, 0.5, 0.11)], 0.03), 0.24)
        if event == "volume":
            return _reverb(_modal(1568.0, [(1.0, 0.95, 24.0)], 0.038, 0.001), 0.18)
        if event == "mute":
            return _lp1(_noise_burst(0.065, 2200, 180, seed=20), 1900)
        if event == "shot":
            return _reverb(_concat_gaps([_noise_burst(0.010, 5600, 1200, seed=20), _modal(1975.5, ping_p, 0.11)], 0.014), 0.30)
        return _reverb(_mix(_modal(1174.66, ping_p, 0.26), _modal(587.33, ping_p, 0.42), 0.11, 0.85), 0.42, 1.4)

    if slug == "origami-paper":
        # Crisp tactile paper-fold crease transient + dry Bauhaus architectural woodblock clicks
        if event == "theme":
            fold = _lp1(_noise_burst(0.065, 6400, 1100, seed=21), 5800) * 0.55
            w1 = _wood_hit(660, 480, 0.055, 0.004, 1.6)
            w2 = _wood_hit(880, 620, 0.065, 0.004, 1.6)
            w3 = _wood_hit(1174, 840, 0.075, 0.004, 1.6)
            return _reverb(_mix(fold, _concat_gaps([w1, w2, w3], 0.032), 0.02, 0.95), 0.08, 0.65)
        if event == "open":
            return _mix(_noise_burst(0.028, 5200, 1400, seed=21) * 0.48, _wood_hit(880, 660, 0.045), 0.008, 0.92)
        if event == "close":
            return _mix(_noise_burst(0.026, 4200, 1000, seed=21) * 0.45, _wood_hit(587, 420, 0.048), 0.008, 0.92)
        if event == "workspace":
            return _concat_gaps([_wood_hit(740, 560, 0.032), _wood_hit(988, 740, 0.038)], 0.016)
        if event == "notify":
            return _reverb(_concat_gaps([_wood_hit(880, 660, 0.048), _wood_hit(1318, 988, 0.065)], 0.028), 0.10)
        if event == "error":
            return _concat_gaps([_wood_hit(310, 220, 0.065), _wood_hit(240, 170, 0.082)], 0.028)
        if event == "volume":
            return _wood_hit(1046, 820, 0.024, 0.003, 1.5)
        if event == "mute":
            return _lp1(_noise_burst(0.052, 4600, 900, seed=21), 4400)
        if event == "shot":
            return _concat_gaps([_noise_burst(0.015, 7200, 1800, seed=21), _wood_hit(1396, 1046, 0.042)], 0.012)
        return _reverb(_mix(_wood_hit(880, 620, 0.06), _wood_hit(523, 360, 0.09), 0.055, 0.95), 0.10)

    if slug == "synthwave-tape":
        # Analog mastering cassette click + warm detuned FM polysynth pads
        if event == "theme":
            clack = _wood_hit(980, 420, 0.034, 0.003, 2.2)
            pad = _shimmer_chord(220.0, [1.0, 1.25, 1.5, 2.005], 0.56, 0.035, 5.5, 0.42)
            return _reverb(_lp1(_mix(clack, pad, 0.035, 0.92), 4600), 0.32, 1.25)
        if event == "open":
            return _reverb(_lp1(_mix(_wood_hit(860, 440, 0.024), _fm_tone(330, 440, 2.0, 1.1, 0.1, 0.11, 0.005, 5.5), 0.012, 0.85), 4200), 0.22)
        if event == "close":
            return _reverb(_lp1(_mix(_wood_hit(640, 310, 0.026), _fm_tone(392, 261.6, 2.0, 1.0, 0.1, 0.11, 0.005, 5.5), 0.012, 0.85), 3800), 0.22)
        if event == "workspace":
            return _reverb(_lp1(_concat_gaps([_fm_tone(330, 440, 1.5, 0.9, 0.05, 0.048), _fm_tone(440, 554.4, 1.5, 0.8, 0.05, 0.058)], 0.015), 4400), 0.20)
        if event == "notify":
            return _reverb(_lp1(_shimmer_chord(440.0, [1.0, 1.25, 1.5], 0.26, 0.015, 7.0, 0.35), 4800), 0.28)
        if event == "error":
            return _lp1(_concat_gaps([_fm_tone(220, 147, 2.0, 2.4, 0.6, 0.09), _fm_tone(164.8, 110, 2.0, 2.8, 0.7, 0.12)], 0.025), 2600)
        if event == "volume":
            return _lp1(_wood_hit(920, 620, 0.022, 0.003, 1.8), 3800)
        if event == "mute":
            return _lp1(_mix(_noise_burst(0.06, 2600, 220, seed=22), _wood_hit(420, 210, 0.045), 0.0, 0.8), 2400)
        if event == "shot":
            return _reverb(_lp1(_concat_gaps([_wood_hit(1100, 520, 0.018), _shimmer_chord(659.25, [1.0, 1.5], 0.12, 0.006, 9.0, 0.3)], 0.014), 5200), 0.22)
        return _reverb(_lp1(_mix(_wood_hit(720, 320, 0.03), _shimmer_chord(196.0, [1.0, 1.5, 2.0], 0.44, 0.025, 5.5, 0.38), 0.025, 0.92), 3600), 0.32, 1.2)

    if slug == "biolum-reef":
        # Abyssal underwater glass-harp & luminous organic hydrophone swells
        bio_p = [(1.0, 0.95, 2.8), (1.5, 0.48, 3.6), (2.003, 0.40, 4.4), (3.0, 0.20, 6.2)]
        if event == "theme":
            sw = _shimmer_chord(293.66, [1.0, 1.25, 1.5, 2.25], 0.62, 0.065, 5.0, 0.55)
            drop = _modal(587.33, bio_p, 0.44, 0.018)
            return _reverb(_mix(sw, drop, 0.14, 0.72), 0.48, 1.55)
        if event == "open":
            return _reverb(_modal(523.25, bio_p, 0.18, 0.014), 0.38, 1.3)
        if event == "close":
            return _reverb(_modal(392.0, bio_p, 0.18, 0.014), 0.36, 1.25)
        if event == "workspace":
            return _reverb(_mix(_modal(440.0, bio_p, 0.09, 0.010), _modal(659.25, bio_p, 0.12, 0.010), 0.035, 0.85), 0.34)
        if event == "notify":
            return _reverb(_shimmer_chord(523.25, [1.0, 1.5, 2.0], 0.34, 0.028, 6.0, 0.48), 0.44, 1.45)
        if event == "error":
            return _reverb(_lp1(_concat_gaps([_modal(246.9, bio_p, 0.11, 0.008), _modal(196.0, bio_p, 0.15, 0.008)], 0.03), 1800), 0.32)
        if event == "volume":
            return _reverb(_modal(698.46, [(1.0, 0.9, 18.0), (2.0, 0.3, 28.0)], 0.048, 0.006), 0.24)
        if event == "mute":
            return _reverb(_lp1(_noise_burst(0.08, 1500, 140, seed=23), 1400), 0.30)
        if event == "shot":
            return _reverb(_mix(_modal(783.99, bio_p, 0.10, 0.005), _modal(1174.66, bio_p, 0.16, 0.008), 0.025, 0.8), 0.38)
        return _reverb(_mix(_modal(440.0, bio_p, 0.28, 0.018), _modal(293.66, bio_p, 0.46, 0.022), 0.12, 0.90), 0.46, 1.5)

    # Default / 16: blueprint-cyanotype — Drafting pen stroke + crisp steel scale resonance
    bp_partials = [(1.0, 0.9, 20.0), (2.76, 0.45, 28.0), (4.14, 0.22, 36.0)]
    if event == "theme":
        pen = _noise_burst(0.055, 5800, 1600, seed=71) * 0.45
        tick1 = _modal(587.33, bp_partials, 0.16, 0.001)
        tick2 = _modal(880.00, bp_partials, 0.20, 0.001)
        tick3 = _modal(1174.66, bp_partials, 0.26, 0.001)
        return _reverb(_mix(pen, _mix(_mix(tick1, tick2, 0.05, 0.9), tick3, 0.11, 0.95), 0.02, 1.0), 0.08, 0.7)
    if event == "open":
        return _mix(_noise_burst(0.022, 6200, 1800), _modal(880.0, bp_partials, 0.085, 0.001), 0.012, 0.9)
    if event == "close":
        return _mix(_noise_burst(0.020, 4800, 1200), _modal(587.33, bp_partials, 0.085, 0.001), 0.010, 0.9)
    if event == "workspace":
        return _concat_gaps([_modal(784.0, bp_partials, 0.042), _modal(1174.66, bp_partials, 0.052)], 0.015)
    if event == "notify":
        return _reverb(_concat_gaps([_modal(1174.66, bp_partials, 0.09), _modal(1760.0, bp_partials, 0.14)], 0.025), 0.10)
    if event == "error":
        return _concat_gaps([_modal(329.6, bp_partials, 0.07), _modal(246.9, bp_partials, 0.09)], 0.028)
    if event == "volume":
        return _modal(1396.9, [(1.0, 0.9, 78.0), (2.76, 0.35, 95.0)], 0.028, 0.001)
    if event == "mute":
        return _noise_burst(0.05, 4200, 1200, seed=77)
    if event == "shot":
        return _concat_gaps([_noise_burst(0.015, 7800, 2000), _modal(1480.0, bp_partials, 0.065)], 0.014)
    return _reverb(_mix(_modal(1174.66, bp_partials, 0.15), _modal(587.33, bp_partials, 0.32), 0.075, 0.95), 0.10)


def write_wav(path: str, samples: np.ndarray) -> None:
    if len(samples) < 256:
        samples = np.pad(samples, (0, 256 - len(samples)))
    peak = float(np.max(np.abs(samples)))
    if peak > 1e-6:
        samples = samples / peak * 0.84
    pcm = np.clip(samples * 32767.0, -32767.0, 32767.0).astype("<i2")
    with wave.open(path, "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(RATE)
        wf.writeframes(pcm.tobytes())


def main() -> int:
    if len(sys.argv) != 4:
        print("usage: soberano-sounds-dsp.py <slug> <event> <out.wav>", file=sys.stderr)
        return 2
    slug, event, dst = sys.argv[1], sys.argv[2], sys.argv[3]
    sig = synthesize(slug, event)
    os.makedirs(os.path.dirname(os.path.abspath(dst)), exist_ok=True)
    write_wav(dst, sig)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
