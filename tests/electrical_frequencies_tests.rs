use vpns_real::{process_real_samples, VpnsConfig};

fn make_sine(freq_hz: f64, sample_rate_hz: f64, seconds: f64) -> Vec<f64> {
    let count = (sample_rate_hz * seconds) as usize;

    (0..count)
        .map(|i| {
            let t = i as f64 / sample_rate_hz;
            (2.0 * std::f64::consts::PI * freq_hz * t).sin()
        })
        .collect()
}

#[test]
fn test_frequency_333_hz() {
    let sample_rate = 3996.0;
    let frequency = 333.0;

    let samples = make_sine(frequency, sample_rate, 1.0);
    let config = VpnsConfig::default();

    let result = process_real_samples(samples, sample_rate, &config)
        .expect("échec du traitement VPNS pour 333 Hz");

    assert!(
        (result.features.measured_frequency_hz - frequency).abs() < 1.0,
        "333 Hz attendu, obtenu {} Hz",
        result.features.measured_frequency_hz
    );

    assert!(result.features.amplitude > 0.5);
    assert!(result.features.rms > 0.5);

    println!(
        "333 Hz -> mesure={} Hz amplitude={} RMS={} SNR={:?}",
        result.features.measured_frequency_hz,
        result.features.amplitude,
        result.features.rms,
        result.features.snr_db
    );
}

#[test]
fn test_frequency_400_hz() {
    let sample_rate = 3996.0;
    let frequency = 400.0;

    let samples = make_sine(frequency, sample_rate, 1.0);
    let config = VpnsConfig::default();

    let result = process_real_samples(samples, sample_rate, &config)
        .expect("échec du traitement VPNS pour 400 Hz");

    assert!(
        (result.features.measured_frequency_hz - frequency).abs() < 1.0,
        "400 Hz attendu, obtenu {} Hz",
        result.features.measured_frequency_hz
    );

    assert!(result.features.amplitude > 0.5);
    assert!(result.features.rms > 0.5);

    println!(
        "400 Hz -> mesure={} Hz amplitude={} RMS={} SNR={:?}",
        result.features.measured_frequency_hz,
        result.features.amplitude,
        result.features.rms,
        result.features.snr_db
    );
}

#[test]
fn test_reference_relationship_333_400() {
    let config = VpnsConfig::default();

    assert_eq!(config.v7_reference_hz, 333.0);
    assert_eq!(config.maximum_reference_hz, 400.0);

    let expected_ratio = 333.0 / 400.0;
    let expected_margin = 400.0 - 333.0;

    assert!((expected_ratio - 0.8325_f64).abs() < 1e-10);
    assert_eq!(expected_margin, 67.0);

    println!(
        "Références VPNS : 333 Hz / 400 Hz = {:.6}, marge = {:.1} Hz",
        expected_ratio, expected_margin
    );
}
