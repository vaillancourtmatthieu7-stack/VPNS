#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Signal {
    pub frequency_hz: f64,
    pub phase_rad: f64,
    pub amplitude: f64,
}

impl Signal {
    pub fn new(frequency_hz: f64, phase_rad: f64, amplitude: f64) -> Self {
        Self {
            frequency_hz,
            phase_rad,
            amplitude,
        }
    }

    pub fn modulate(&self, factor: f64) -> Self {
        Self {
            frequency_hz: self.frequency_hz,
            phase_rad: self.phase_rad,
            amplitude: self.amplitude * factor,
        }
    }

    pub fn filter(&self, min_frequency: f64, max_frequency: f64) -> Option<Self> {
        if self.frequency_hz >= min_frequency && self.frequency_hz <= max_frequency {
            Some(*self)
        } else {
            None
        }
    }

    pub fn validate(&self) -> bool {
        self.frequency_hz.is_finite()
            && self.frequency_hz > 0.0
            && self.phase_rad.is_finite()
            && self.amplitude.is_finite()
            && self.amplitude >= 0.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConstructorDirective {
    pub instruction: String,
    pub frequency_hz: f64,
    pub phase_rad: f64,
    pub amplitude: f64,
}

impl ConstructorDirective {
    pub fn new(instruction: impl Into<String>, frequency_hz: f64) -> Self {
        Self {
            instruction: instruction.into(),
            frequency_hz,
            phase_rad: 0.0,
            amplitude: 1.0,
        }
    }

    pub fn signal(&self) -> Signal {
        Signal::new(self.frequency_hz, self.phase_rad, self.amplitude)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConstructedState {
    pub instruction: String,
    pub signal: Signal,
    pub temporal_feature: f64,
    pub spatial_feature: f64,
    pub validated: bool,
}

pub struct AiConstructor;

impl AiConstructor {
    pub fn construct(directive: &ConstructorDirective) -> Result<ConstructedState, String> {
        if directive.instruction.trim().is_empty() {
            return Err("directive vide".into());
        }

        let signal = directive.signal();

        if !signal.validate() {
            return Err("signal invalide".into());
        }

        let modulated = signal.modulate(1.0);

        let filtered = modulated
            .filter(0.0, f64::MAX)
            .ok_or_else(|| "signal rejeté par le filtre".to_string())?;

        let temporal_feature = (filtered.frequency_hz * filtered.phase_rad.cos()).abs();

        let spatial_feature = (filtered.amplitude * filtered.phase_rad.sin()).abs();

        Ok(ConstructedState {
            instruction: directive.instruction.clone(),
            signal: filtered,
            temporal_feature,
            spatial_feature,
            validated: true,
        })
    }
}

pub struct Vortex {
    pub last_state: Option<ConstructedState>,
}

impl Vortex {
    pub fn new() -> Self {
        Self { last_state: None }
    }

    pub fn process(
        &mut self,
        directive: ConstructorDirective,
    ) -> Result<&ConstructedState, String> {
        let state = AiConstructor::construct(&directive)?;
        self.last_state = Some(state);
        Ok(self.last_state.as_ref().unwrap())
    }

    pub fn validate(&self) -> bool {
        self.last_state
            .as_ref()
            .map(|s| {
                s.validated
                    && s.signal.validate()
                    && s.temporal_feature.is_finite()
                    && s.spatial_feature.is_finite()
            })
            .unwrap_or(false)
    }
}

impl Default for Vortex {
    fn default() -> Self {
        Self::new()
    }
}
