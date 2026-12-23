use crate::world_model::splitmix64;

/// Gaussian noise added to training observations. Outcomes to predict are never noised.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InputNoise {
    /// Strength of the noise.
    pub std: f32,
    /// `0`: every sample gets noise of strength `std`. Above `0`: that share of samples gets noise
    /// of a random strength up to `std`, and the rest stay clear.
    pub mix: f32,
}

fn unit(rng: &mut u64) -> f32 {
    *rng = splitmix64(*rng);
    ((*rng >> 40) as f32) / 16_777_216.0
}

fn gaussian(rng: &mut u64) -> f32 {
    *rng = splitmix64(*rng);
    let u1 = (((*rng >> 40) as f32) + 1.0) / 16_777_217.0;
    let u2 = unit(rng);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos()
}

impl InputNoise {
    pub const NONE: Self = Self { std: 0.0, mix: 0.0 };

    pub fn validate(self) -> Result<(), String> {
        if !self.std.is_finite() || self.std < 0.0 || !(0.0..=1.0).contains(&self.mix) {
            return Err(format!("invalid input noise: {self:?}"));
        }
        if self.mix > 0.0 && self.std <= 0.0 {
            return Err("an input noise mix needs a noise strength above 0".to_string());
        }
        Ok(())
    }

    /// Appends one observation, noised or not, to `out`.
    pub fn append(self, obs: &[f32], rng: &mut u64, out: &mut Vec<f32>) {
        let strength = if self.std <= 0.0 {
            0.0
        } else if self.mix <= 0.0 {
            self.std
        } else if unit(rng) < self.mix {
            self.std * unit(rng)
        } else {
            0.0
        };
        if strength <= 0.0 {
            out.extend_from_slice(obs);
        } else {
            out.extend(obs.iter().map(|&v| v + gaussian(rng) * strength));
        }
    }
}
