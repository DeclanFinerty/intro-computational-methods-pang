"""Example spline plot for the periodic example"""

import numpy as np
import matplotlib.pyplot as plt
import pandas as pd
from pathlib import Path

SCRIPT_DIR = Path(__file__).parent
DATA_DIR = SCRIPT_DIR.parent / "data" / "spline"

# read data
obs = pd.read_csv(DATA_DIR / "spline_observed_periodic.csv")
interp = pd.read_csv(DATA_DIR / "spline_interp_periodic.csv")

print(interp)
# shift the interpolated data 
shift_val = abs(interp.iloc[-1, 0] - interp.iloc[0, 0])
print(shift_val)
interp["x_interp_periodic_shifted"] = (interp["x_interp_periodic"] + shift_val)



# plot observed and predicted on same plot
plt.figure(figsize=(8, 6))

plt.scatter(obs["x_observed_periodic"], obs["f_observed_periodic"],
            color="blue",
            s=30,
            label="Observed")

plt.scatter(interp["x_interp_periodic"], interp["f_interp_periodic"],
            color="red",
            s=20,  # slightly smaller
            label="Predicted")

plt.scatter(interp["x_interp_periodic_shifted"], interp["f_interp_periodic"],
            color="green",
            s=20,  # slightly smaller
            label="Predicted, shifted")


plt.xlabel("x")
plt.ylabel("y")
plt.legend()
plt.grid()
plt.show()