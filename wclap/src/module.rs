//! Takes the place of `editor.rs` in the plugin's own program, which has no window: the editor is in the page.

use atomic_float::AtomicF32;
use atomic_refcell::AtomicRefCell;
use nih_plug::prelude::Editor;
use nih_plug_vizia::{create_page_editor, ViziaState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use wclap_nih::module::{Page, PageExtension};

use crate::analyzer::AnalyzerData;
use crate::frozen_ir::FrozenIrData;
use crate::match_curve::MatchCurveRuntime;
use crate::match_level::MatchRuntime;
use crate::{messages, SpectralCompressorParams};

/// The same as in `editor.rs`
pub(crate) struct Data {
    pub(crate) params: Arc<SpectralCompressorParams>,
    #[allow(dead_code)]
    pub(crate) mode_options: Vec<String>,
    pub(crate) delta_active: Arc<AtomicBool>,
    pub(crate) match_runtime: Arc<MatchRuntime>,
    pub(crate) match_curve_runtime: Arc<MatchCurveRuntime>,
    pub(crate) analyzer_data: Arc<AtomicRefCell<triple_buffer::Output<AnalyzerData>>>,
    pub(crate) frozen_ir_data: Arc<AtomicRefCell<triple_buffer::Output<FrozenIrData>>>,
    pub(crate) sample_rate: Arc<AtomicF32>,
}

pub(crate) fn default_state() -> Arc<ViziaState> {
    ViziaState::new(|| (1360, 530))
}

pub(crate) fn create(editor_state: Arc<ViziaState>, data: Data) -> Option<Box<dyn Editor>> {
    let params = data.params.clone();
    let extension = Extension { data, sample_rate: 0.0, delta_active: false };
    create_page_editor(editor_state, params, Some(messages::PRESET_FOLDER.into()), extension)
}

struct Extension {
    data: Data,
    // What the page has
    sample_rate: f32,
    delta_active: bool,
}

impl PageExtension for Extension {
    fn opened(&mut self, page: &Page) {
        // The answers to an editor that is gone
        self.data.match_runtime.take_finished_result();
        self.data.match_curve_runtime.take_finished_result();

        self.sample_rate = 0.0;
        self.delta_active = false;
        page.send(messages::FROZEN_IR, &messages::write_frozen_ir(self.data.frozen_ir_data.borrow_mut().read()));
        self.update(page);
    }

    fn receive(&mut self, message_type: u8, payload: &[u8], _page: &Page) {
        match message_type {
            messages::MATCH => self.data.match_runtime.request(),
            messages::MATCH_CURVE => self.data.match_curve_runtime.request(),
            messages::DELTA => {
                self.delta_active = payload.first().is_some_and(|value| *value != 0);
                self.data.delta_active.store(self.delta_active, Ordering::Relaxed);
            }
            _ => (),
        }
    }

    fn update(&mut self, page: &Page) {
        let sample_rate = self.data.sample_rate.load(Ordering::Relaxed);
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            page.send(messages::SAMPLE_RATE, &sample_rate.to_le_bytes());
        }
        // Matching turns it off
        let delta_active = self.data.delta_active.load(Ordering::Relaxed);
        if delta_active != self.delta_active {
            self.delta_active = delta_active;
            page.send(messages::DELTA, &[delta_active as u8]);
        }
        let mut analyzer_data = self.data.analyzer_data.borrow_mut();
        if analyzer_data.update() {
            page.send(messages::ANALYZER, &messages::write_analyzer(analyzer_data.output_buffer()));
        }
        let mut frozen_ir_data = self.data.frozen_ir_data.borrow_mut();
        if frozen_ir_data.update() {
            page.send(messages::FROZEN_IR, &messages::write_frozen_ir(frozen_ir_data.output_buffer()));
        }
        if let Some(result) = self.data.match_runtime.take_finished_result() {
            page.send(messages::MATCH_RESULT, &messages::write_match(&result));
        }
        if let Some(result) = self.data.match_curve_runtime.take_finished_result() {
            page.send(messages::MATCH_CURVE_RESULT, &messages::write_match_curve(&result));
        }
    }
}
