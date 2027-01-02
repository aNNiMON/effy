use tracing::{debug, warn};

use crate::{
    model::audio_denoise_model::AudioDenoiseData,
    params::{Parameter, ParameterData, PresetParameter},
    visitors::{CommandBuilder, VisitorContext},
};

pub(crate) struct AudioDenoise;

impl AudioDenoise {
    pub(crate) const ID: &'static str = "adenoise";
    pub(crate) const NAME: &'static str = "Audio Denoise";

    pub fn new_parameter() -> Parameter {
        Parameter::new(
            Self::ID,
            Self::NAME,
            ParameterData::AudioDenoise(AudioDenoiseData::default()),
        )
    }

    pub fn build_command(cb: &mut CommandBuilder, data: &ParameterData) {
        if !cb.discard_audio
            && let ParameterData::AudioDenoise(data) = data
            && !data.is_disabled()
        {
            debug!(?data, "build_command");
            cb.audio_filters.push(format!(
                "afftdn=nr={}:nf={}",
                data.noise_reduction, data.noise_floor
            ));
        }
    }

    pub(crate) fn parse_preset(preset_value: &str) -> Option<AudioDenoiseData> {
        let (noise_reduction, noise_floor) = if let Some(values) = preset_value.strip_prefix("nr=")
        {
            values.split_once(":nf=")?
        } else {
            preset_value.split_once(':')?
        };
        AudioDenoiseData::validate(noise_reduction, noise_floor).ok()
    }
}

impl<'a> PresetParameter<'a> for AudioDenoise {
    fn apply_preset(_ctx: &VisitorContext, data: &mut ParameterData, preset_value: &str) {
        if let ParameterData::AudioDenoise(denoise_data) = data {
            if let Some(parsed) = Self::parse_preset(preset_value) {
                *denoise_data = parsed;
            } else {
                warn!("Audio denoise preset is not valid and will be skipped: {preset_value}");
            }
        }
    }

    fn save_preset(_ctx: &VisitorContext, data: &'a ParameterData) -> Option<String> {
        if let ParameterData::AudioDenoise(data) = data
            && !data.is_disabled()
        {
            Some(format!(
                "nr={}:nf={}",
                data.noise_reduction, data.noise_floor
            ))
        } else {
            None
        }
    }
}
