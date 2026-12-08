"""Crops each reference screenshot around its asteroid for the slides.

python3 slides/crop_refs.py

The asteroid is found as the pixels that differ most from the dark
background, which is the median color of the image border.
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
# Fraction of the width on the left that holds game UI. Asteroid 10 has a
# popup on the left
LEFT_UI = {10: 0.42}
# Screenshots that show a whole asteroid and no game controls
IDS = [3, 8, 9, 13, 16, 17, 18, 21, 25, 32, 40, 42]
# Width over height of one grid cell on the slide. The 28 by 15.75 cm page
# has a 1 cm margin and 0.4 cm gaps between 4 columns and 3 rows
ASPECT = ((26 - 3 * 0.4) / 4) / ((13.75 - 2 * 0.4) / 3)
OUT_W = 560


class Cropper:
    def __init__(self, path: Path, left_ui: float):
        self.image = Image.open(path).convert("RGB")
        self.left_ui = left_ui

    def asteroid_box(self):
        """Bounding box of the asteroid in full size pixels"""
        small = self.image.resize((200, round(200 * self.image.height / self.image.width)))
        small = small.filter(ImageFilter.GaussianBlur(2))
        a = np.asarray(small, dtype=float)
        border = np.concatenate([a[0], a[-1], a[:, 0], a[:, -1]])
        diff = np.linalg.norm(a - np.median(border, axis=0), axis=2)
        # Ignore the UI bars along the left, top and bottom edges
        h, w = diff.shape
        diff[:, : round(w * self.left_ui)] = 0
        diff[: round(h * 0.08)] = 0
        diff[round(h * 0.86) :] = 0
        ys, xs = np.nonzero(diff > 80)
        if len(xs) == 0:
            return 0, 0, self.image.width, self.image.height
        scale = self.image.width / 200
        x0, x1 = np.percentile(xs, [3, 97]) * scale
        y0, y1 = np.percentile(ys, [3, 97]) * scale
        return x0, y0, x1, y1

    def crop(self):
        """Smallest cell shaped crop that holds the asteroid, inside the image"""
        x0, y0, x1, y1 = self.asteroid_box()
        w = max(x1 - x0, (y1 - y0) * ASPECT) * 1.08
        w = min(w, self.image.width, self.image.height * ASPECT)
        h = w / ASPECT
        cx = min(max((x0 + x1) / 2, w / 2), self.image.width - w / 2)
        cy = min(max((y0 + y1) / 2, h / 2), self.image.height - h / 2)
        box = (cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2)
        return self.image.crop(tuple(round(v) for v in box)).resize((OUT_W, round(OUT_W / ASPECT)))


if __name__ == "__main__":
    out = ROOT / "slides" / "img"
    out.mkdir(parents=True, exist_ok=True)
    for i, n in enumerate(IDS):
        cropper = Cropper(ROOT / "reference" / f"asteroid-{n}.jpg", LEFT_UI.get(n, 0.08))
        cropper.crop().save(out / f"ref-{i}.jpg", quality=92)
