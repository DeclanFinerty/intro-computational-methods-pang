"""
raindrop analysis scripts

plots 
"""


# imports
import pandas as pd
import matplotlib.pyplot as plt


# data read
data_dir = "data/raindrop/"
data_01 = pd.read_csv(data_dir + "raindrop_0.1.csv")
data_05 = pd.read_csv(data_dir + "raindrop_0.5.csv")
data_1 = pd.read_csv(data_dir + "raindrop_1.csv")
data_2 = pd.read_csv(data_dir + "raindrop_2.csv")
data_5 = pd.read_csv(data_dir + "raindrop_5.csv")
terminal_velocities = pd.read_csv(data_dir + "terminal_velocities.csv")


# plot height (x) versus velocity (y) for different ratios
# don't plot every value, every nth value

plt.figure()
n = 10  # plot every nth value
plt.plot(data_01["height"][::n], data_01["velocity"][::n], label="ratio 0.1")
plt.plot(data_05["height"][::n], data_05["velocity"][::n], label="ratio 0.5")
plt.plot(data_1["height"][::n], data_1["velocity"][::n], label="ratio 1")
plt.plot(data_2["height"][::n], data_2["velocity"][::n], label="ratio 2")
plt.plot(data_5["height"][::n], data_5["velocity"][::n], label="ratio 5")
plt.xlabel("Height")
plt.ylabel("Velocity")
plt.title("Height vs Velocity for Different Ratios")
plt.legend()
plt.show()


# plot ratios (x) versus terminal velocity (y) scatter
# annotate linear regression equation
import numpy as np
from scipy.stats import linregress
plt.figure()
x = terminal_velocities["ratio"]
y = terminal_velocities["terminal_velocity"]
plt.plot(x, y, marker="o", linestyle="None")

# linear regression
slope, intercept, r_value, p_value, std_err = linregress(x, y)
plt.plot(x, slope*x + intercept, color="red", label=f"y={slope:.3f}x+{intercept:.3f}")
plt.xlabel("Ratio")
plt.ylabel("Terminal Velocity")
plt.title("Terminal Velocity vs Ratio")
plt.legend()
plt.show()