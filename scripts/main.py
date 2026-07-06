import numpy as np
from pathlib import Path
import matplotlib.pyplot as plt
import matplotlib.animation as animation
import sys

base_dir = Path(__file__).resolve().parent.parent
data_file_path = base_dir / "data" / "output.csv"

if not data_file_path.exists():
    print(f"エラー: CSVファイルが見つかりません: {data_file_path}\nRustのシミュレーションを実行してデータを出力してください。")
    sys.exit()

print("CSVファイルを読み込んでいます...")
try:
    data = np.genfromtxt(data_file_path, delimiter=',')
except Exception as e:
    print(f"エラー: CSVファイルの読み込みに失敗しました: {e}")
    sys.exit()

if data.ndim == 1:
    data = np.atleast_2d(data)

steps = data[:, 0]
grid_data = data[:, 1:-1]

unique_steps = np.unique(steps)
if len(unique_steps) == 0:
    print("エラー: 有効なステップデータが見つかりません。")
    sys.exit()

print(f"データをフレームに分割しています（合計 {len(unique_steps)} フレーム）...")
grids = [grid_data[steps == step] for step in unique_steps]

fig, ax = plt.subplots(figsize=(6, 5))

im = ax.imshow(grids[0].T, origin='lower', cmap='jet', extent=[0, 1, 0, 1])
fig.colorbar(im, label='Stream Function')
title = ax.set_title(f"Step: {int(unique_steps[0])}")

def update(frame_idx):
    step = int(unique_steps[frame_idx])
    grid = grids[frame_idx]
    
    im.set_data(grid.T)
    
    im.set_clim(vmin=np.min(grid), vmax=np.max(grid))
    
    return im, title

ani = animation.FuncAnimation(fig, update, frames=len(unique_steps), interval=50, blit=True)

print("アニメーションを表示します...")
plt.show()