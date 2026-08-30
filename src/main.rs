use std::env;
use std::fs;

use vpns_real::{process_real_samples, VpnsConfig};

fn fail(message: &str) -> ! {
    eprintln!("ERREUR: {message}");
    std::process::exit(1);
}

fn print_header() {
    println!();
    println!("======================================================================");
    println!("                 VPNS REAL V10 — REAL DATA ENGINE");
    println!("======================================================================");
}

fn print_architecture() {
    println!();
    println!("======================================================================");
    println!("                    VPNS V10 — PIPELINE RÉEL");
    println!("======================================================================");

    println!("KERNEL CORE");
    println!("      ↓");
    println!("KERNEL WORLD STATE");
    println!("      ↓");
    println!("MATH / PHYSICS / EVENTS / MEMORY");
    println!("      ↓");
    println!("AGENT SYSTEM");
    println!("      ↓");
    println!("AI CONSTRUCTOR");
    println!("      ↓");
    println!("VORTEX");
    println!("      ↓");
    println!("FREQUENCY");
    println!("      ↓");
    println!("REAL SIGNAL INPUT");
    println!("      ↓");
    println!("REAL SAMPLES");
    println!("      ↓");
    println!("DC REMOVAL");
    println!("      ↓");
    println!("DFT / SPECTRAL ANALYSIS");
    println!("      ↓");
    println!("MEASURED FREQUENCY");
    println!("      ↓");
    println!("PHASE");
    println!("      ↓");
    println!("AMPLITUDE");
    println!("      ↓");
    println!("SNR");
    println!("      ↓");
    println!("FEATURES");
    println!("      ↓");
    println!("VPNS V10");
    println!("      ↓");
    println!("VALIDATION");
    println!("      ↓");
    println!("SECURITY");
    println!("      ↓");
    println!("REPLAY PROTECTION");
    println!("      ↓");
    println!("ORCHESTRATOR");
    println!("      ↓");
    println!("PERCEPTION");
    println!("      ↓");
    println!("ACTION");
    println!("      ↓");
    println!("WORLD STATE UPDATE");
    println!("      ↓");
    println!("NANOAI");
    println!("      ↓");
    println!("FONGONA CITY");
    println!("      ↓");
    println!("EVOLUX");
    println!("      ↓");
    println!("CHAIN");
}

fn read_samples(path: &str) -> Vec<f64> {
    let content = fs::read_to_string(path)
        .unwrap_or_else(|e| fail(&format!("lecture impossible de {path}: {e}")));

    let mut samples = Vec::new();

    for token in content.split(|c: char| c == ',' || c == ';' || c.is_whitespace()) {
        if token.trim().is_empty() {
            continue;
        }

        let value = token
            .trim()
            .parse::<f64>()
            .unwrap_or_else(|_| fail(&format!("échantillon invalide: {}", token.trim())));

        samples.push(value);
    }

    samples
}

fn main() {
    print_header();

    let config = VpnsConfig::default();

    println!("VERSION              = {}", config.version);
    println!("MODE                 = REAL");
    println!("SIMULATION           = NON");
    println!("V7 REFERENCE         = {} Hz", config.v7_reference_hz);
    println!("MAX REFERENCE        = {} Hz", config.maximum_reference_hz);
    println!("VORTEX REFERENCE     = {} Hz", config.vortex_reference_hz);
    println!("O                    = {}", config.symbol);

    println!();
    println!("IMPORTANT:");
    println!("Les fréquences de référence ne sont PAS des mesures.");
    println!("Aucune onde synthétique n'est générée.");
    println!("Les mesures viennent exclusivement des échantillons fournis.");

    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        println!();
        println!("UTILISATION RÉELLE:");
        println!("  vpns-real <sample_rate_hz> <fichier_samples>");
        println!();
        println!("EXEMPLE:");
        println!("  vpns-real 8000 samples.txt");
        println!();
        println!("Le fichier doit contenir les échantillons réels:");
        println!("  0.0123");
        println!("  0.0151");
        println!("  0.0098");
        println!("  ...");
        println!();
        print_architecture();
        return;
    }

    let sample_rate_hz = args[1]
        .parse::<f64>()
        .unwrap_or_else(|_| fail("sample rate invalide"));

    let path = &args[2];

    let samples = read_samples(path);

    if samples.len() < 2 {
        fail("pas assez d'échantillons réels");
    }

    println!();
    println!("======================================================================");
    println!("                    ACQUISITION RÉELLE");
    println!("======================================================================");

    println!("SOURCE               = fichier réel");
    println!("FICHIER              = {}", path);
    println!("ÉCHANTILLONS         = {}", samples.len());
    println!("SAMPLE RATE          = {} Hz", sample_rate_hz);

    let result =
        process_real_samples(samples, sample_rate_hz, &config).unwrap_or_else(|e| fail(&e));

    let f = &result.features;

    println!();
    println!("======================================================================");
    println!("                    MESURE RÉELLE VPNS");
    println!("======================================================================");

    println!("FRÉQUENCE MESURÉE    = {:.9} Hz", f.measured_frequency_hz);

    println!("AMPLITUDE             = {:.12}", f.amplitude);

    println!("PHASE                 = {:.12} rad", f.phase_rad);

    println!("RMS                   = {:.12}", f.rms);

    match f.snr_db {
        Some(snr) => println!("SNR                   = {:.6} dB", snr),
        None => println!("SNR                   = NON DISPONIBLE"),
    }

    println!();
    println!("======================================================================");
    println!("                    RÉFÉRENCES DU MODÈLE");
    println!("======================================================================");

    println!("V7 REFERENCE         = {:.3} Hz", config.v7_reference_hz);

    println!(
        "MAX REFERENCE        = {:.3} Hz",
        config.maximum_reference_hz
    );

    println!(
        "VORTEX REFERENCE     = {:.3} Hz",
        config.vortex_reference_hz
    );

    println!("V7/MAX                = {:.12}", result.v7_reference_ratio);

    println!(
        "MARGE RÉFÉRENCE      = {:.3} Hz",
        result.reference_margin_hz
    );

    print_architecture();

    println!();
    println!("======================================================================");
    println!("                    VPNS REAL V10 — FIN");
    println!("======================================================================");
}
