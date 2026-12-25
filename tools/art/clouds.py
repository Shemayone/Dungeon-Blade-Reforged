"""The shadows of clouds on the open country (godot/sky.gdshader).

    ONLY=clouds python3 tools/art/build.py --extra

surface/clouds.png   256x256, grey, and it repeats: how thick the cloud is
                     over each spot.
"""

import numpy as np
from PIL import Image

SIDE = 256


def build():
    rng = np.random.default_rng(417)
    kx = np.fft.fftfreq(SIDE)[None, :] * SIDE
    ky = np.fft.fftfreq(SIDE)[:, None] * SIDE
    # A cloud is longer than it is deep. Waves that fit the sheet repeat.
    far = np.hypot(kx, ky * 0.7)
    weight = np.where(far > 0, 1 / np.maximum(far, 2.2) ** 2.1, 0)
    wave = np.fft.fft2(rng.normal(0, 1, (SIDE, SIDE))) * weight
    sky = np.real(np.fft.ifft2(wave))
    # Spread evenly, so that a share of the sky is a share of the grey.
    rank = np.argsort(np.argsort(sky, axis=None)).reshape(sky.shape)
    grey = (rank * 255 // (rank.size - 1)).astype("u1")
    return {"surface/clouds.png": Image.fromarray(grey).convert("RGB")}
