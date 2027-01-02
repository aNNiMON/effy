use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Margin, Position, Rect},
    style::Stylize as _,
    symbols,
    text::{Line, Span},
    widgets::{Block, Paragraph, Widget as _},
};
use tui_input::{Input, backend::crossterm::EventHandler as _};

use crate::{
    model::audio_denoise_model::AudioDenoiseData,
    ui::{
        Theme, input_value_and_pos, is_portrait,
        modal::{KeyboardHandler, ModalResult, UiModal},
        widget::BgClear,
    },
};

#[derive(Debug)]
pub(crate) struct AudioDenoiseModal {
    active_input: usize,
    noise_reduction: Input,
    noise_floor: Input,
    error: Option<String>,
}

impl UiModal for AudioDenoiseModal {
    fn render(&mut self, frame: &mut Frame, theme: &Theme) {
        let area = frame.area();
        let portrait = is_portrait(area);
        let [modal_area] = Layout::vertical([Constraint::Length(9)])
            .horizontal_margin(if portrait { 1 } else { area.width / 3 })
            .flex(Flex::Center)
            .areas(area);
        let [inputs_area, hints_area] =
            Layout::vertical([Constraint::Length(6), Constraint::Length(1)])
                .areas(modal_area.inner(Margin::new(2, 1)));
        let [noise_reduction_area, noise_floor_area] =
            Layout::vertical([Constraint::Length(3), Constraint::Length(3)]).areas(inputs_area);

        frame.render_widget(BgClear::new(theme.background_color()), modal_area);
        Block::bordered()
            .title("Audio Denoise".fg(theme.modal_title_color()))
            .border_set(symbols::border::THICK)
            .border_style(theme.border_modal_style())
            .render(modal_area, frame.buffer_mut());

        let active_border_style = theme.border_input_color();
        let inactive_border_style = theme.border_input_inactive_color();
        for (index, (input, input_area, label)) in [
            (
                &self.noise_reduction,
                noise_reduction_area,
                "Noise reduction",
            ),
            (&self.noise_floor, noise_floor_area, "Noise floor"),
        ]
        .into_iter()
        .enumerate()
        {
            let border_style = if self.active_input == index {
                active_border_style
            } else {
                inactive_border_style
            };
            let (value, position) = input_value_and_pos(input, input_area.width);
            Paragraph::new(value)
                .block(
                    Block::bordered()
                        .border_style(border_style)
                        .style(if self.active_input == index {
                            theme.text_input_color()
                        } else {
                            theme.text_muted_color()
                        })
                        .title(Span::styled(label, border_style)),
                )
                .render(input_area, frame.buffer_mut());
            if self.active_input == index {
                frame.set_cursor_position(Position {
                    x: input_area.x + position,
                    y: input_area.y + 1,
                });
            }
        }
        self.render_status(
            hints_area.offset(ratatui::layout::Offset::new(0, 0)),
            frame,
            theme,
        );
    }
}

impl KeyboardHandler for AudioDenoiseModal {
    fn handle_key(&mut self, key: KeyEvent) -> ModalResult {
        self.error.take();
        match key.code {
            KeyCode::Esc => return ModalResult::Close,
            KeyCode::BackTab => self.active_input = (self.active_input + 1) % 2,
            KeyCode::Tab => self.active_input = (self.active_input + 1) % 2,
            KeyCode::Char(value) if Self::accept_char(self.active_input, value, self.value()) => {
                self.input_mut().handle_event(&Event::Key(key));
            }
            KeyCode::Backspace | KeyCode::Delete => {
                self.input_mut().handle_event(&Event::Key(key));
            }
            KeyCode::Enter => {
                if let Err(error) = AudioDenoiseData::validate(
                    self.noise_reduction.value(),
                    self.noise_floor.value(),
                ) {
                    self.error = Some(error);
                } else {
                    return ModalResult::AudioDenoise;
                }
            }
            _ => {}
        }
        ModalResult::None
    }
}

impl From<&AudioDenoiseModal> for AudioDenoiseData {
    fn from(modal: &AudioDenoiseModal) -> Self {
        Self::validate(modal.noise_reduction.value(), modal.noise_floor.value())
            .expect("Audio denoise values must be validated before conversion")
    }
}

impl AudioDenoiseModal {
    pub(crate) fn new(data: AudioDenoiseData) -> Self {
        Self {
            active_input: 0,
            noise_reduction: Input::new(data.noise_reduction.to_string()),
            noise_floor: Input::new(data.noise_floor.to_string()),
            error: None,
        }
    }

    fn input_mut(&mut self) -> &mut Input {
        match self.active_input {
            0 => &mut self.noise_reduction,
            1 => &mut self.noise_floor,
            _ => unreachable!("active audio denoise input is invalid"),
        }
    }

    fn value(&self) -> &str {
        match self.active_input {
            0 => self.noise_reduction.value(),
            1 => self.noise_floor.value(),
            _ => unreachable!("active audio denoise input is invalid"),
        }
    }

    fn accept_char(active_input: usize, value: char, current: &str) -> bool {
        match (active_input, value) {
            (0, '0'..='9') => current.len() < 2,
            (1, '-') => current.is_empty(),
            (1, '0'..='9') => current.len() < 3,
            _ => false,
        }
    }

    fn render_status(&self, area: Rect, frame: &mut Frame, theme: &Theme) {
        let line = if let Some(error) = &self.error {
            Line::from(Span::styled(error, theme.error_style().bold())).centered()
        } else {
            let key_style = theme.key_style();
            let text_style = theme.text_color();
            Line::from(vec![
                Span::styled("Enter", key_style),
                Span::styled(": confirm  ", text_style),
                Span::styled("Esc", key_style),
                Span::styled(": close  ", text_style),
                Span::styled("Tab", key_style),
                Span::styled(": switch focus", text_style),
            ])
        };
        frame.render_widget(Paragraph::new(line), area);
    }
}
