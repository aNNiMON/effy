use std::any::Any;

use crate::ui::Theme;

#[derive(Debug, Clone)]
pub(crate) enum ModalResult {
    None,
    /// Close modal
    Close,
    /// Filename from Render as modal
    Filename(String),
    /// Trim modal
    Trim,
    /// Crop modal
    Crop,
    /// Audio denoise modal
    AudioDenoise,
    /// LUT modal
    Lut(usize),
    /// Modal for custom parameter values
    CustomSelect(String),
    /// Copy command (y y)
    CopyCommand,
    /// Copy preset (y p)
    CopyPreset,
    /// Copy info (y i)
    CopyInfo,
    /// Copy output (y o)
    CopyOutput,
}

pub(crate) trait UiModal: Any + KeyboardHandler {
    fn render(&mut self, frame: &mut ratatui::prelude::Frame, theme: &Theme);
}

pub(crate) trait KeyboardHandler {
    fn handle_key(&mut self, key: crossterm::event::KeyEvent) -> ModalResult;
}

impl dyn UiModal {
    pub fn downcast_ref<T: Any>(&self) -> Option<&T> {
        (self as &dyn Any).downcast_ref()
    }
}

mod alert;
mod audio_denoise;
mod copy;
mod crop;
mod custom_select;
mod help;
mod lut;
mod save_as_file;
mod trim;

pub(crate) use alert::{AlertKind, AlertModal};
pub(crate) use audio_denoise::AudioDenoiseModal;
pub(crate) use copy::CopyModal;
pub(crate) use crop::CropModal;
pub(crate) use custom_select::CustomSelectModal;
pub(crate) use help::HelpModal;
pub(crate) use lut::LutModal;
pub(crate) use save_as_file::SaveAsFileModal;
pub(crate) use trim::TrimModal;
