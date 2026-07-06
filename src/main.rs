use std::fs::File;
use std::io::Write;

fn main() {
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

    let mut psi = vec![vec![0.0; P + 1]; N + 1];
    let mut omg = vec![vec![0.0; P + 1]; N + 1];
    let mut omgn = vec![vec![0.0; P + 1]; N + 1];
    let mut u = vec![vec![0.0; P + 1]; N + 1];
    let mut v = vec![vec![0.0; P + 1]; N + 1];

    for i in 0..=N {
        u[i][P] = UW;
    }

    let filename = if std::path::Path::new("../data").exists() {
        "../data/output.csv"
    } else {
        "data/output.csv"
    };
    let mut file = std::io::BufWriter::new(File::create(filename).unwrap());

    for k in 1..TOTAL {
        for _s in 1..STPNUM {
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

        for j in 0..=P {
            omg[0][j] = -2.0 * psi[1][j] / (DX * DX);
            omg[N][j] = -2.0 * psi[N - 1][j] / (DX * DX);
        }
        for i in 0..=N {
            omg[i][0] = -2.0 * psi[i][1] / (DY * DY);
            omg[i][P] = -2.0 * (psi[i][P - 1] + UW * DY) / (DY * DY);
        }

        for j in 1..P {
            for i in 1..N {
                let dis = AX * (omg[i + 1][j] + omg[i - 1][j] - 2.0 * omg[i][j])
                    + AY * (omg[i][j + 1] + omg[i][j - 1] - 2.0 * omg[i][j]);

                u[i][j] = (psi[i][j + 1] - psi[i][j - 1]) / (2.0 * DY);
                v[i][j] = -(psi[i + 1][j] - psi[i - 1][j]) / (2.0 * DX);

                let adv = -u[i][j] * (omg[i + 1][j] - omg[i - 1][j]) / (2.0 * DX)
                    - v[i][j] * (omg[i][j + 1] - omg[i][j - 1]) / (2.0 * DY);

                omgn[i][j] = omg[i][j] + DT * (adv + dis);
            }
        }

        std::mem::swap(&mut omg, &mut omgn);

        if k % 100 == 0 {
            for i in 0..=N {
                write!(file, "{},", k).unwrap();
                for j in 0..=P {
                    write!(file, "{},", psi[i][j]).unwrap();
                }
                writeln!(file).unwrap(); 
            }
        }
    }
}
