"""

analysis script to plot the comet trajectory and acceleration

"""


# imports
import pandas as pd
import matplotlib.pyplot as plt

plot=False

# read data from multiple trajectories for different dt values
data_01 = pd.read_csv("data/comet/comet_trajectory_0.001.csv")
data_05 = pd.read_csv("data/comet/comet_trajectory_0.002.csv")
data_1 = pd.read_csv("data/comet/comet_trajectory_0.005.csv")
data_2 = pd.read_csv("data/comet/comet_trajectory_0.01.csv")
data_5 = pd.read_csv("data/comet/comet_trajectory_0.02.csv")

if plot == True:
    # plot trajectory around the sun
    plt.figure(figsize=(8, 6))
    plt.plot(data_01["x"], data_01["y"], label="Comet trajectory dt=0.001")
    plt.plot(data_05["x"], data_05["y"], label="Comet trajectory dt=0.002")
    plt.plot(data_1["x"], data_1["y"], label="Comet trajectory dt=0.005")
    plt.plot(data_2["x"], data_2["y"], label="Comet trajectory dt=0.01")
    plt.plot(data_5["x"], data_5["y"], label="Comet trajectory dt=0.02")
    plt.scatter(0, 0, color="yellow", label="Sun")
    plt.xlabel("x (AU)")
    plt.ylabel("y (AU)")
    plt.title("Comet Trajectory Around the Sun")
    plt.legend()
    plt.grid(True)
    plt.axis("equal")
    plt.show()




# actual aphelion distance
actual_aphelion = 5.28e12 / 1.496e11  # in AU

# function to find aphelions in each trajectory
def find_aphelions(data):
    r = (data["x"]**2 + data["y"]**2).pow(0.5)
    aphelions = r[(r.shift(1) < r) & (r.shift(-1) < r)]
    return aphelions

# print aphelions for each trajectory
print("Aphelions for each trajectory:")
print(f"dt=0.001: {find_aphelions(data_01).values}")
print(f"dt=0.002: {find_aphelions(data_05).values}")
print(f"dt=0.005: {find_aphelions(data_1).values}")
print(f"dt=0.01: {find_aphelions(data_2).values}")
print(f"dt=0.02: {find_aphelions(data_5).values}")

