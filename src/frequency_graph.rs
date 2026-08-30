use std::f64::consts::PI;

pub const V7_HZ: f64 = 333.0;
pub const MAX_HZ: f64 = 400.0;

fn signal(hz: f64, t: f64) -> f64 {
    (2.0 * PI * hz * t).sin()
}

fn graph(hz: f64, width: usize, height: usize) {
    println!();
    println!("============================================================");
    println!(" FREQUENCE = {:.0} Hz", hz);
    println!("============================================================");

    let center = height / 2;

    for row in 0..height {
        let level = 1.0 - (row as f64 / center as f64);

        print!("| ");

        for x in 0..width {
            let t = x as f64 / width as f64 / hz;
            let v = signal(hz, t);

            let pos = ((1.0 - v) * center as f64).round() as usize;

            if pos == row {
                print!("●");
            } else if row == center {
                print!("─");
            } else {
                print!(" ");
            }

            let _ = level;
        }

        println!();
    }

    println!("  0s                                                1 cycle");
}

pub fn run() {
    println!();
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║        VPNS REAL — ANALYSE FREQUENTIELLE REELLE          ║");
    println!("╚════════════════════════════════════════════════════════════╝");
    println!();

    println!("V7_FREQUENCY_HZ  = {:.0}", V7_HZ);
    println!("MAX_FREQUENCY_HZ = {:.0}", MAX_HZ);
    println!();

    println!("=== CALCULS ===");

    let ratio = V7_HZ / MAX_HZ;
    let period_v7 = 1.0 / V7_HZ;
    let period_max = 1.0 / MAX_HZ;

    println!("V7 / MAX          = {:.9}", ratio);
    println!("Periode V7        = {:.12} s", period_v7);
    println!("Periode MAX       = {:.12} s", period_max);
    println!("Amplitude         = 1.000000");
    println!("Phase initiale    = 0.000000 rad");

    if V7_HZ <= MAX_HZ {
        println!("STATUS             = VALIDATION OK");
    } else {
        println!("STATUS             = ERREUR");
        return;
    }

    graph(V7_HZ, 70, 17);
    graph(MAX_HZ, 70, 17);

    println!();
    println!("============================================================");
    println!(" COMPARAISON V7 / LIMITE");
    println!("============================================================");

    let samples = 40usize;

    print!("333 Hz : ");
    for i in 0..samples {
        let t = i as f64 / samples as f64 / V7_HZ;
        let v = signal(V7_HZ, t);
        if v >= 0.0 {
            print!("▲");
        } else {
            print!("▼");
        }
    }
    println!();

    print!("400 Hz : ");
    for i in 0..samples {
        let t = i as f64 / samples as f64 / MAX_HZ;
        let v = signal(MAX_HZ, t);
        if v >= 0.0 {
            print!("▲");
        } else {
            print!("▼");
        }
    }
    println!();

    println!();
    println!("🟢 V7 = 333 Hz");
    println!("🟢 LIMITE = 400 Hz");
    println!("🟢 333 Hz <= 400 Hz");
    println!("🟢 CALCULS + GRAPHIQUES TERMINÉS");
}
