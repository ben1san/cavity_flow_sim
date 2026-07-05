use std::fs::File;
use std::io::Write;

fn main() {
    // Rustの定数命名規則に合わせて大文字にしています
    const N: usize = 50;
    const P: usize = 50;
    const STPNUM: usize = 1000;
    const TOTAL: usize = 20000;
    const ERR: f64 = 1e-5;
    const DX: f64 = 1.0 / N as f64;
    const DY: f64 = 1.0 / P as f64;
    const DT: f64 = 5e-4;
    const CF: f64 = 1.0 / (2.0 / (DX * DX) + 2.0 / (DY * DY));
    const RE: f64 = 500.0;
    const UW: f64 = 1.0;
    const AX: f64 = 1.0 / RE / DX / DX;
    const AY: f64 = 1.0 / RE / DY / DY;

    // サイズを N+1, P+1 で確保する
    let mut psi = vec![vec![0.0; P + 1]; N + 1];
    let mut omg = vec![vec![0.0; P + 1]; N + 1];
    let mut omgn = vec![vec![0.0; P + 1]; N + 1];
    let mut u = vec![vec![0.0; P + 1]; N + 1];
    let mut v = vec![vec![0.0; P + 1]; N + 1];

    // 上壁の速度初期化（インデックスは 0..=N）
    for i in 0..=N {
        u[i][P] = UW;
    }

    for k in 1..TOTAL {
        // 1. ポアソン方程式の反復解法
        for _s in 1..STPNUM {
            // 境界条件の固定 (0..=P, 0..=N)
            for j in 0..=P {
                psi[0][j] = 0.0;
                psi[N][j] = 0.0;
            }
            for i in 0..=N {
                psi[i][0] = 0.0;
                psi[i][P] = 0.0;
            }

            let mut emax: f64 = 0.0;

            for j in 1..P {
                for i in 1..N {
                    let utmp = CF
                        * ((psi[i - 1][j] + psi[i + 1][j]) / (DX * DX)
                            + (psi[i][j - 1] + psi[i][j + 1]) / (DY * DY)
                            + omg[i][j]);
                    let diff = (utmp - psi[i][j]).abs();
                    if diff > emax {
                        emax = diff;
                    }
                    psi[i][j] = utmp;
                }
            }

            if emax < ERR {
                break;
            }
        }

        // 2. 渦度の境界条件
        for j in 0..=P {
            omg[0][j] = -2.0 * psi[1][j] / (DX * DX);
            omg[N][j] = -2.0 * psi[N - 1][j] / (DX * DX);
        }
        for i in 0..=N {
            omg[i][0] = -2.0 * psi[i][1] / (DY * DY);
            // 【修正】上壁の速度UWを考慮
            omg[i][P] = -2.0 * (psi[i][P - 1] + UW * DY) / (DY * DY);
        }

        // 3. 移流拡散方程式の時間積分
        for j in 1..P {
            for i in 1..N {
                let dis = AX * (omg[i + 1][j] + omg[i - 1][j] - 2.0 * omg[i][j])
                    + AY * (omg[i][j + 1] + omg[i][j - 1] - 2.0 * omg[i][j]);

                // 【修正】dxとdyを正しい方向に修正
                u[i][j] = (psi[i][j + 1] - psi[i][j - 1]) / (2.0 * DY);
                v[i][j] = -(psi[i + 1][j] - psi[i - 1][j]) / (2.0 * DX);

                // 【修正】移流項の計算もdxとdyを修正
                let adv = -u[i][j] * (omg[i + 1][j] - omg[i - 1][j]) / (2.0 * DX)
                    - v[i][j] * (omg[i][j + 1] - omg[i][j - 1]) / (2.0 * DY);

                omgn[i][j] = omg[i][j] + DT * (adv + dis);
            }
        }

        // 【追加】古いomgを新しいomgnで更新する
        // clone()を使うか、以下のようにメモリごと入れ替える方がRustでは高速です
        std::mem::swap(&mut omg, &mut omgn);

        // 【追加】100ステップごとにCSVとして出力
        if k % 100 == 0 {
            // 例: output_0100.csv, output_0200.csv ... と連番で保存
            let filename = format!("../data/output_{:04}.csv", k);
            let mut file = File::create(&filename).unwrap();

            for i in 0..=N {
                for j in 0..=P {
                    // カンマ区切りでpsiを出力
                    write!(file, "{},", psi[i][j]).unwrap();
                }
                writeln!(file).unwrap(); // 改行
            }
            println!("Saved: {}", filename);
        }
    }
}
