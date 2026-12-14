""" plot the percolation lattice with clusters coloured """

import sys
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np


if len(sys.argv) != 2:
    sys.exit("usage: percolation.py <labels csv>")

path = Path(sys.argv[1])
labels = np.loadtxt(path, delimiter=",", dtype=int)

# one random RGB colour per cluster label, white for label 0 (empty)
rng = np.random.default_rng(0)
colors = rng.random((labels.max() + 1, 3))
colors[0] = 1.0

image = colors[labels]          # (n, n) of labels -> (n, n, 3) RGB image

plt.imshow(image, interpolation="nearest")
plt.title(path.stem)
plt.axis("off")
plt.savefig(path.with_suffix(".png"), dpi=150, bbox_inches="tight")
plt.show()