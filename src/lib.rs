pub mod transport;
pub mod vortex;
use std::collections::HashSet;
use std::f64::consts::PI;

#[derive(Debug, Clone)]
pub struct Signal {
    pub samples: Vec<f64>,
    pub sample_rate_hz: f64,
}

impl Signal {
    pub fn new(samples: Vec<f64>, sample_rate_hz: f64) -> Result<Self, String> {
        if samples.len() < 2 {
            return Err("au moins 2 échantillons sont nécessaires".into());
        }

        if !sample_rate_hz.is_finite() || sample_rate_hz <= 0.0 {
            return Err("sample_rate_hz invalide".into());
        }

        if samples.iter().any(|v| !v.is_finite()) {
            return Err("échantillon non fini détecté".into());
        }

        Ok(Self {
            samples,
            sample_rate_hz,
        })
    }

    pub fn mean(&self) -> f64 {
        self.samples.iter().sum::<f64>() / self.samples.len() as f64
    }

    pub fn amplitude_peak(&self) -> f64 {
        self.samples.iter().map(|v| v.abs()).fold(0.0_f64, f64::max)
    }

    pub fn rms(&self) -> f64 {
        let sum = self.samples.iter().map(|v| v * v).sum::<f64>();
        (sum / self.samples.len() as f64).sqrt()
    }

    pub fn remove_dc(&self) -> Self {
        let mean = self.mean();

        Self {
            samples: self.samples.iter().map(|v| v - mean).collect(),
            sample_rate_hz: self.sample_rate_hz,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SpectrumBin {
    pub frequency_hz: f64,
    pub magnitude: f64,
    pub phase_rad: f64,
}

#[derive(Debug, Clone)]
pub struct Spectrum {
    pub bins: Vec<SpectrumBin>,
}

impl Spectrum {
    pub fn dominant(&self) -> Option<&SpectrumBin> {
        self.bins
            .iter()
            .max_by(|a, b| a.magnitude.total_cmp(&b.magnitude))
    }
}

pub fn dft(signal: &Signal) -> Spectrum {
    let n = signal.samples.len();

    let mut bins = Vec::with_capacity(n / 2 + 1);

    for k in 0..=n / 2 {
        let mut real = 0.0;
        let mut imag = 0.0;

        for (index, sample) in signal.samples.iter().enumerate() {
            let angle = 2.0 * PI * k as f64 * index as f64 / n as f64;

            real += sample * angle.cos();
            imag -= sample * angle.sin();
        }

        let magnitude = (real * real + imag * imag).sqrt() / n as f64;
        let phase_rad = imag.atan2(real);

        let frequency_hz = k as f64 * signal.sample_rate_hz / n as f64;

        bins.push(SpectrumBin {
            frequency_hz,
            magnitude,
            phase_rad,
        });
    }

    Spectrum { bins }
}

#[derive(Debug, Clone)]
pub struct Features {
    pub measured_frequency_hz: f64,
    pub amplitude: f64,
    pub phase_rad: f64,
    pub rms: f64,
    pub snr_db: Option<f64>,
}

pub fn extract_features(signal: &Signal, spectrum: &Spectrum) -> Result<Features, String> {
    let dominant = spectrum
        .dominant()
        .ok_or_else(|| "spectre vide".to_string())?;

    if dominant.frequency_hz <= 0.0 {
        return Err("aucune fréquence non nulle détectée".into());
    }

    let amplitude = dominant.magnitude * 2.0;

    let noise_sum = spectrum
        .bins
        .iter()
        .filter(|b| {
            (b.frequency_hz - dominant.frequency_hz).abs()
                > signal.sample_rate_hz / signal.samples.len() as f64
        })
        .map(|b| b.magnitude * b.magnitude)
        .sum::<f64>();

    let noise_count = spectrum
        .bins
        .iter()
        .filter(|b| {
            (b.frequency_hz - dominant.frequency_hz).abs()
                > signal.sample_rate_hz / signal.samples.len() as f64
        })
        .count();

    let snr_db = if noise_count > 0 && noise_sum > 0.0 {
        let noise_rms = (noise_sum / noise_count as f64).sqrt();

        if noise_rms > 0.0 {
            Some(20.0 * (amplitude / noise_rms).log10())
        } else {
            None
        }
    } else {
        None
    };

    Ok(Features {
        measured_frequency_hz: dominant.frequency_hz,
        amplitude,
        phase_rad: dominant.phase_rad,
        rms: signal.rms(),
        snr_db,
    })
}

#[derive(Debug, Clone)]
pub struct ReplayGuard {
    seen: HashSet<u64>,
}

impl ReplayGuard {
    pub fn new() -> Self {
        Self {
            seen: HashSet::new(),
        }
    }

    pub fn accept(&mut self, id: u64) -> bool {
        self.seen.insert(id)
    }
}

impl Default for ReplayGuard {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct Frame {
    pub sequence: u64,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(16 + self.payload.len());

        out.extend_from_slice(b"VPNS10");
        out.extend_from_slice(&self.sequence.to_be_bytes());

        let len = self.payload.len() as u32;
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(&self.payload);

        out
    }

    pub fn decode(data: &[u8]) -> Result<Self, String> {
        if data.len() < 18 {
            return Err("trame trop courte".into());
        }

        if &data[0..6] != b"VPNS10" {
            return Err("signature VPNS10 invalide".into());
        }

        let mut seq_bytes = [0u8; 8];
        seq_bytes.copy_from_slice(&data[6..14]);

        let sequence = u64::from_be_bytes(seq_bytes);

        let mut len_bytes = [0u8; 4];
        len_bytes.copy_from_slice(&data[14..18]);

        let len = u32::from_be_bytes(len_bytes) as usize;

        if data.len() != 18 + len {
            return Err("taille de trame invalide".into());
        }

        Ok(Self {
            sequence,
            payload: data[18..].to_vec(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct VpnsConfig {
    pub v7_reference_hz: f64,
    pub maximum_reference_hz: f64,
    pub vortex_reference_hz: f64,
    pub symbol: &'static str,
    pub version: &'static str,
}

impl Default for VpnsConfig {
    fn default() -> Self {
        Self {
            v7_reference_hz: 333.0,
            maximum_reference_hz: 400.0,
            vortex_reference_hz: 7000.0,
            symbol: "O",
            version: "V10",
        }
    }
}

#[derive(Debug, Clone)]
pub struct VpnsResult {
    pub features: Features,
    pub v7_reference_ratio: f64,
    pub reference_margin_hz: f64,
}

pub fn process_real_samples(
    samples: Vec<f64>,
    sample_rate_hz: f64,
    config: &VpnsConfig,
) -> Result<VpnsResult, String> {
    let signal = Signal::new(samples, sample_rate_hz)?.remove_dc();

    let spectrum = dft(&signal);

    let features = extract_features(&signal, &spectrum)?;

    Ok(VpnsResult {
        v7_reference_ratio: config.v7_reference_hz / config.maximum_reference_hz,

        reference_margin_hz: config.maximum_reference_hz - config.v7_reference_hz,

        features,
    })
}
