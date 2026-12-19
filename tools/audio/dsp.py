"""Small synthesis toolkit used by build_audio.py.

Everything is plain numpy/scipy and seeded, so the same script always
produces the same files. Signals are float64 arrays at SR samples per second;
stereo signals have shape (n, 2).
"""

import numpy as np
from scipy import signal

SR = 44100


def secs(n):
    return int(round(n * SR))


def t_axis(dur):
    return np.arange(secs(dur)) / SR


# ---------------------------------------------------------------- noise


def white(n, rng):
    return rng.standard_normal(n)


def pink(n, rng):
    """1/f noise by spectral shaping."""
    spec = np.fft.rfft(rng.standard_normal(n))
    f = np.arange(len(spec), dtype=float)
    f[0] = 1.0
    spec /= np.sqrt(f)
    x = np.fft.irfft(spec, n)
    return x / (np.std(x) + 1e-12)


def brown(n, rng):
    """1/f^2 noise, leaky so it never drifts away."""
    x = signal.lfilter([1.0], [1.0, -0.997], rng.standard_normal(n))
    x -= signal.lfilter([1.0], [1.0, -0.9999], x) * (1 - 0.9999)
    return x / (np.std(x) + 1e-12)


# ---------------------------------------------------------------- filters


def _sos(kind, freq, order=2):
    nyq = SR / 2
    if kind in ("bandpass", "bandstop"):
        lo, hi = freq
        lo = max(lo, 10.0)
        hi = min(hi, nyq * 0.98)
        return signal.butter(order, [lo / nyq, hi / nyq], kind, output="sos")
    return signal.butter(order, min(freq, nyq * 0.98) / nyq, kind, output="sos")


def lowpass(x, f, order=2):
    return signal.sosfilt(_sos("lowpass", f, order), x, axis=0)


def highpass(x, f, order=2):
    return signal.sosfilt(_sos("highpass", f, order), x, axis=0)


def bandpass(x, lo, hi, order=2):
    return signal.sosfilt(_sos("bandpass", (lo, hi), order), x, axis=0)


def peak(x, f, q):
    """Resonant band (constant peak gain) around f."""
    b, a = signal.iirpeak(min(f, SR * 0.45), q, fs=SR)
    return signal.lfilter(b, a, x, axis=0)


def sweep_filter(x, freqs, kind="lowpass", q=None, block=256):
    """Time-varying filter: freqs is an array (len(x)) of cutoff/centre Hz.

    kind is lowpass, highpass or a resonant 'peak' with quality q. The filter
    state is carried across blocks, which is smooth enough for slow sweeps.
    """
    y = np.zeros_like(x)
    zi = None
    for i in range(0, len(x), block):
        f = float(np.mean(freqs[i:i + block]))
        f = min(max(f, 20.0), SR * 0.45)
        if kind == "peak":
            b, a = signal.iirpeak(f, q or 4.0, fs=SR)
        else:
            b, a = signal.butter(2, f / (SR / 2), kind)
        if zi is None:
            zi = signal.lfilter_zi(b, a) * 0.0
        y[i:i + block], zi = signal.lfilter(b, a, x[i:i + block], zi=zi)
    return y


def formant(x, formants, q=6.0):
    """Sum of resonances: formants is a list of (freq, gain)."""
    return sum(g * peak(x, f, q) for f, g in formants)


# Vowel formants (F1, F2, F3) for a dark, generic voice.
VOWELS = {
    "a": [(730, 1.0), (1090, 0.6), (2440, 0.25)],
    "o": [(570, 1.0), (840, 0.55), (2410, 0.2)],
    "u": [(300, 1.0), (870, 0.4), (2240, 0.12)],
    "e": [(530, 1.0), (1840, 0.5), (2480, 0.25)],
    "i": [(270, 0.8), (2290, 0.45), (3010, 0.3)],
}


def vowel_morph(x, seq, q=7.0, block=256):
    """Formant filter that glides between vowels; seq is a list of vowel names
    spread evenly over the signal."""
    n = len(x)
    pos = np.linspace(0, len(seq) - 1, n)
    out = np.zeros(n)
    for k in range(3):
        fr = np.array([VOWELS[v][k][0] for v in seq], float)
        gn = np.array([VOWELS[v][k][1] for v in seq], float)
        f = np.interp(pos, np.arange(len(seq)), fr)
        g = np.interp(pos, np.arange(len(seq)), gn)
        out += g * sweep_filter(x, f, "peak", q=q, block=block)
    return out


# ---------------------------------------------------------------- envelopes


def exp_decay(n, t60):
    return np.exp(-6.9 * np.arange(n) / (t60 * SR))


def adsr(n, a, d, s, r):
    """Attack/decay/sustain/release envelope over n samples (times in s)."""
    a, d, r = secs(a), secs(d), secs(r)
    sus = max(n - a - d - r, 0)
    env = np.concatenate([
        np.linspace(0, 1, a, endpoint=False) if a else [],
        np.linspace(1, s, d, endpoint=False) if d else [],
        np.full(sus, s),
        np.linspace(s, 0, r) if r else [],
    ])
    out = np.zeros(n)
    m = min(n, len(env))
    out[:m] = env[:m]
    return out


def fade(x, fin=0.005, fout=0.02):
    x = x.copy()
    a, b = secs(fin), secs(fout)
    if a:
        x[:a] *= np.linspace(0, 1, a)[:, None] if x.ndim == 2 else np.linspace(0, 1, a)
    if b:
        x[-b:] *= np.linspace(1, 0, b)[:, None] if x.ndim == 2 else np.linspace(1, 0, b)
    return x


def smooth_random(n, rate, rng, lo=0.0, hi=1.0):
    """Slowly wandering control signal with about `rate` changes per second."""
    pts = max(int(n / SR * rate) + 3, 3)
    v = rng.uniform(lo, hi, pts)
    xs = np.linspace(0, n, pts)
    from scipy.interpolate import CubicSpline
    return np.clip(CubicSpline(xs, v)(np.arange(n)), lo, hi)


# ---------------------------------------------------------------- oscillators


def phase(freq, n=None):
    if np.isscalar(freq):
        return 2 * np.pi * freq * np.arange(n) / SR
    return 2 * np.pi * np.cumsum(freq) / SR


def sine(freq, n=None):
    return np.sin(phase(freq, n))


def saw(freq, n=None, harmonics=40):
    """Band-limited sawtooth by additive synthesis."""
    ph = phase(freq, n)
    f0 = freq if np.isscalar(freq) else float(np.max(freq))
    top = max(1, min(harmonics, int((SR / 2) / max(f0, 1.0))))
    return sum(np.sin(k * ph) / k for k in range(1, top + 1)) * (2 / np.pi)


def modal(n, partials, rng=None, jitter=0.0):
    """Struck object: partials is a list of (freq, amp, t60)."""
    out = np.zeros(n)
    t = np.arange(n) / SR
    for f, a, t60 in partials:
        if rng is not None and jitter:
            f *= 1 + rng.uniform(-jitter, jitter)
        out += a * np.sin(2 * np.pi * f * t + (rng.uniform(0, 6.28) if rng is not None else 0)) * exp_decay(n, t60)
    return out


def pluck(freq, dur, rng, bright=0.5, decay=0.996):
    """Karplus-Strong string, used for the lute and the bowstring."""
    n = secs(dur)
    period = SR / freq
    N = int(period)
    frac = period - N
    burst = rng.uniform(-1, 1, N)
    burst = lowpass(burst, 1500 + 9000 * bright, 1)
    x = np.zeros(n)
    x[:N] = burst
    # y[n] = x[n] + decay * ((1-frac)*y[n-N] + frac*y[n-N-1]) averaged with next
    a = np.zeros(N + 3)
    a[0] = 1
    a[N] -= decay * 0.5 * (1 - frac)
    a[N + 1] -= decay * 0.5
    a[N + 2] -= decay * 0.5 * frac
    y = signal.lfilter([1.0], a, x)
    return y / (np.max(np.abs(y)) + 1e-9)


# ---------------------------------------------------------------- space


def reverb_ir(dur, rng, damp=4000, stereo=True, predelay=0.01, early=8):
    """Synthetic room impulse: a few early reflections and a decaying tail."""
    n = secs(dur)
    chans = 2 if stereo else 1
    out = np.zeros((n, chans))
    env = exp_decay(n, dur)
    for c in range(chans):
        tail = rng.standard_normal(n) * env
        tail = lowpass(tail, damp, 1)
        pd = secs(predelay)
        tail[:pd] = 0
        for _ in range(early):
            k = secs(rng.uniform(0.004, 0.06))
            if k < n:
                tail[k] += rng.uniform(0.3, 0.8) * (1 if rng.random() > 0.5 else -1)
        out[:, c] = tail
    out /= np.sqrt(np.sum(out ** 2, axis=0, keepdims=True)) + 1e-9
    return out if stereo else out[:, 0]


def convolve(x, ir):
    """Mono or stereo x with mono or stereo ir; returns stereo if either is."""
    if x.ndim == 1 and ir.ndim == 1:
        return signal.fftconvolve(x, ir)
    if x.ndim == 1:
        x = np.stack([x, x], 1)
    if ir.ndim == 1:
        ir = np.stack([ir, ir], 1)
    return np.stack([signal.fftconvolve(x[:, c], ir[:, c]) for c in range(2)], 1)


def wet(x, ir, mix):
    """Dry/wet reverb, output padded to include the tail."""
    w = convolve(x, ir)
    if x.ndim == 1 and w.ndim == 2:
        d = np.stack([x, x], 1)
    else:
        d = x
    out = w * mix
    out[:len(d)] += d * (1 - mix)
    return out


def pan(x, p):
    """Equal-power pan of mono x; p from -1 (left) to 1 (right)."""
    a = (p + 1) * np.pi / 4
    return np.stack([x * np.cos(a), x * np.sin(a)], 1)


def place(buf, x, at):
    """Add x into buf starting at sample `at`, clipped to buf."""
    if at >= len(buf):
        return
    m = min(len(x), len(buf) - at)
    buf[at:at + m] += x[:m]


# ---------------------------------------------------------------- finishing


def normalize(x, peak_db=-1.0):
    p = np.max(np.abs(x)) + 1e-12
    return x * (10 ** (peak_db / 20) / p)


def soft_clip(x, drive=1.0):
    return np.tanh(x * drive) / np.tanh(drive)


def trim_silence(x, thresh_db=-60.0, pad=0.02):
    """Drop trailing near-silence (keeps the start so attacks stay sharp)."""
    mono = np.abs(x) if x.ndim == 1 else np.max(np.abs(x), 1)
    th = np.max(mono) * 10 ** (thresh_db / 20)
    idx = np.nonzero(mono > th)[0]
    if len(idx) == 0:
        return x
    end = min(len(x), idx[-1] + secs(pad))
    return fade(x[:end], 0.0, min(0.02, end / SR / 4))


def fold_loop(y, n, xfade):
    """Make a seamless loop of n samples from a render of n + tail samples.

    The material after n is crossfaded into the start, so continuous beds and
    event tails that run past the loop point both continue across the seam.
    """
    out = y[:n].copy()
    tail = y[n:n + xfade]
    k = len(tail)
    if k:
        ramp = np.linspace(0, 1, k)
        if y.ndim == 2:
            ramp = ramp[:, None]
        fin = np.sqrt(ramp)
        fout = np.sqrt(1 - ramp)
        out[:k] = out[:k] * fin + tail * fout
    return out


def add(*xs):
    """Sum signals of different lengths, padding the shorter ones."""
    n = max(len(x) for x in xs)
    shape = (n, 2) if any(np.ndim(x) == 2 for x in xs) else (n,)
    out = np.zeros(shape)
    for x in xs:
        if out.ndim == 2 and np.ndim(x) == 1:
            x = np.stack([x, x], 1)
        out[:len(x)] += x
    return out
