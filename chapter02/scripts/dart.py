""" plot the random darts on a graph"""

import pandas as pd
import matplotlib.pyplot as plt
import numpy as np
from pathlib import Path


# read data 
SCRIPT_DIR = Path(__file__).parent
DATA_DIR = SCRIPT_DIR.parent / "data" / "dart"

# read data
data = pd.read_csv(DATA_DIR / "dart.csv")
inside = data.loc[data["inside"] == 1]
outside = data.loc[data["inside"] == 0]



# plot observed and predicted on same plot
plt.figure(figsize=(6, 6))

plt.scatter(outside["x"], outside["y"],
            color="blue",
            s=2,
            alpha=0.6)
plt.scatter(inside["x"], inside["y"],
            color="red",
            s=2,
            alpha=0.6)


plt.xlabel("x")
plt.ylabel("y")

plt.grid(linestyle="--")
plt.show()