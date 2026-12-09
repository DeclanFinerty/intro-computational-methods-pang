"""Example spline plot"""

import numpy as np
import matplotlib.pyplot as plt
import pandas as pd
from pathlib import Path

SCRIPT_DIR = Path(__file__).parent
DATA_DIR = SCRIPT_DIR.parent / "data" / "spline"

# read data
obs = pd.read_csv(DATA_DIR / "spline_observed.csv")
interp = pd.read_csv(DATA_DIR / "spline_interp.csv")


def sin_func(x):
    return np.sin(2 * x) + 0.5 * np.sin(0.5 * x)

x_real = np.linspace(-2.5, 3, 1000)
y_real = [sin_func(xi) for xi in x_real]

# plot observed and predicted on same plot
plt.figure(figsize=(8, 6))

plt.scatter(obs["x_observed"], obs["f_observed"],
            color="blue",
            s=30,
            label="Observed")

plt.scatter(interp["x_interp"], interp["f_interp"],
            color="red",
            s=20,  # slightly smaller
            label="Predicted")
plt.plot(x_real, y_real,
         color="black",
         linewidth=1,
         label="Function")

plt.xlabel("x")
plt.ylabel("y")
plt.legend()
plt.grid()
plt.show()