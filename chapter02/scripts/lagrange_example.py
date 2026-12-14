"""Example lagrange interpolation for two points"""

import numpy as np
import matplotlib.pyplot as plt
import pandas as pd
from pathlib import Path

SCRIPT_DIR = Path(__file__).parent
DATA_DIR = SCRIPT_DIR.parent / "data" / "lagrange_example"


# read data
obs = pd.read_csv(DATA_DIR / "observed_xy.csv")
interp = pd.read_csv(DATA_DIR / "interp_xy.csv")


# plot observed and predicted on same plot
plt.figure(figsize=(8, 6))

plt.scatter(obs["x"], obs["y"],
            color="blue",
            s=10,
            label="Observed")

plt.scatter(interp["x"], interp["y_interp"],
            color="red",
            s=10,
            label="Predicted")
plt.scatter(interp["x"], interp["y_exact"],
         color="black",
         s=10,
         label="Actual",
         marker="o",
         linewidth=1,
         alpha=0.3)

plt.xlabel("x")
plt.ylabel("y")
plt.legend()
plt.grid()
plt.show()