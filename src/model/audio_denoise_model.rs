use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AudioDenoiseData {
    pub(crate) noise_reduction: i32,
    pub(crate) noise_floor: i32,
}

impl AudioDenoiseData {
    pub(crate) fn validate(noise_reduction: &str, noise_floor: &str) -> Result<Self, String> {
        let noise_reduction = noise_reduction
            .parse::<i32>()
            .map_err(|_| "Noise reduction must be a number from 0 to 97 dB".to_owned())?;
        if !(0..=97).contains(&noise_reduction) {
            return Err("Noise reduction must be in range 0..97 dB".to_owned());
        }

        let noise_floor = noise_floor
            .parse::<i32>()
            .map_err(|_| "Noise floor must be a number from -80 to -20 dB".to_owned())?;
        if !(-80..=-20).contains(&noise_floor) {
            return Err("Noise floor must be in range -80..-20 dB".to_owned());
        }

        Ok(Self {
            noise_reduction,
            noise_floor,
        })
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.noise_reduction == 0
    }
}

impl Default for AudioDenoiseData {
    fn default() -> Self {
        Self {
            noise_reduction: 0,
            noise_floor: -50,
        }
    }
}

impl Display for AudioDenoiseData {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}dB, {}dB", self.noise_reduction, self.noise_floor)
    }
}
