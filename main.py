import numpy as np
import matplotlib.pyplot as plt
import matplotlib.animation as animation
import glob

# 1. 生成されたCSVファイルのリストを取得し、順番にソート
files = sorted(glob.glob("data/output_*.csv"))

if not files:
    print("CSVファイルが見つかりません。")
    exit()

fig, ax = plt.subplots(figsize=(6, 5))

# 2. 最初のフレーム（1枚目）のデータを読み込んで描画のベースを作る
# Rust側の最後のカンマによって生じる空列を除外するため [:, :-1] としています
data0 = np.genfromtxt(files[0], delimiter=',')[:, :-1]

# キャビティ流れらしく、カラーマップは 'jet' や 'viridis' を使用
# origin='lower' で y軸の下から上に描画されるように合わせます
cax = ax.imshow(data0.T, origin='lower', cmap='jet', extent=[0, 1, 0, 1])
fig.colorbar(cax, label='Stream Function (psi)')

# 3. 各フレームを更新するための関数
def update(frame_file):
    data = np.genfromtxt(frame_file, delimiter=',')[:, :-1]
    cax.set_array(data.T)  # データを差し替え
    ax.set_title(f"Frame: {frame_file}")
    return cax,

# 4. アニメーションの作成 (全ファイルをパラパラ漫画のように繋ぐ)
ani = animation.FuncAnimation(fig, update, frames=files, interval=50, blit=False)

# 5. GIFとして保存 (※MP4にする場合は 'cavity_flow.mp4' とします)
ani.save("cavity_flow.gif", writer='pillow', fps=20)
print("アニメーションの作成が完了しました！")

# 画面で直接再生したい場合は以下をコメントアウト解除
# plt.show()