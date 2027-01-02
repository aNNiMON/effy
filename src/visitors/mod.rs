use crate::params::ParameterData;

pub(crate) trait ParameterVisitor {
    fn visit_trim(&mut self, data: &mut ParameterData);
    fn visit_disable_audio(&mut self, data: &mut ParameterData);
    fn visit_audio_bitrate(&mut self, data: &mut ParameterData);
    fn visit_audio_crystalizer(&mut self, data: &mut ParameterData);
    fn visit_audio_denoise(&mut self, data: &mut ParameterData);
    fn visit_audio_volume(&mut self, data: &mut ParameterData);
    fn visit_audio_pitch(&mut self, data: &mut ParameterData);
    fn visit_speed_factor(&mut self, data: &mut ParameterData);
    fn visit_crop(&mut self, data: &mut ParameterData);
    fn visit_video_bitrate(&mut self, data: &mut ParameterData);
    fn visit_video_frame_rate(&mut self, data: &mut ParameterData);
    fn visit_video_scale(&mut self, data: &mut ParameterData);
    fn visit_lut(&mut self, data: &mut ParameterData);
    fn visit_hardware_acceleration(&mut self, data: &mut ParameterData);
    fn visit_output_format(&mut self, data: &mut ParameterData);
    fn visit_last(&mut self);
}

mod command_builder;
mod preset_applier;
mod preset_saver;
mod visitor_context;

pub const PRESET_SEPARATOR: char = ';';
pub const PRESET_VALUE_SEPARATOR: &str = "=";

pub(crate) use command_builder::*;
pub(crate) use preset_applier::*;
pub(crate) use preset_saver::*;
pub(crate) use visitor_context::*;
