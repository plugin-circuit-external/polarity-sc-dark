//! The editor's side in the web page. The plugin runs here, too, but without audio: what its audio thread tells the editor
//! comes from the module, and what the editor asks of it goes there.

use atomic_refcell::AtomicRefCell;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use triple_buffer::TripleBuffer;
use wclap_nih::page;

use crate::editor::Data;
use crate::frozen_ir::{write_frozen_ir_wav, FrozenIrData};
use crate::messages;

type Listener = Box<dyn FnMut()>;

thread_local! {
    static ON_FROZEN_IR: RefCell<Option<Listener>> = const { RefCell::new(None) };
}

/// Without this the editor would look at the IR only when a parameter changes. That is too early here, the messages
/// from the module take longer.
pub(crate) fn on_frozen_ir(listener: impl FnMut() + 'static) {
    ON_FROZEN_IR.with(|current| *current.borrow_mut() = Some(Box::new(listener)));
}

pub(crate) fn connect(mut data: Data) -> Data {
    let (mut analyzer_input, analyzer_output) = TripleBuffer::default().split();
    let (mut frozen_ir_input, frozen_ir_output) = TripleBuffer::default().split();
    data.analyzer_data = Arc::new(AtomicRefCell::new(analyzer_output));
    data.frozen_ir_data = Arc::new(AtomicRefCell::new(frozen_ir_output));
    page::sync_folder(messages::PRESET_FOLDER);

    let plugin = data.clone();
    let known_delta = std::rc::Rc::new(std::cell::Cell::new(false)); // what the module has
    let received_delta = known_delta.clone();
    page::on_receive(move |message_type, payload| match message_type {
        messages::ANALYZER => {
            if messages::read_analyzer(payload, analyzer_input.input_buffer()).is_some() {
                analyzer_input.publish();
            }
        }
        messages::FROZEN_IR => {
            if messages::read_frozen_ir(payload, frozen_ir_input.input_buffer()).is_some() {
                frozen_ir_input.publish();
                ON_FROZEN_IR.with(|listener| {
                    if let Some(listener) = listener.borrow_mut().as_mut() {
                        listener();
                    }
                });
            }
        }
        messages::SAMPLE_RATE => {
            if let Some(rate) = wclap_nih::Reader(payload).f32() {
                plugin.sample_rate.store(rate, Ordering::Relaxed);
            }
        }
        messages::DELTA => {
            let is_active = payload.first().is_some_and(|value| *value != 0);
            received_delta.set(is_active);
            plugin.delta_active.store(is_active, Ordering::Relaxed);
        }
        messages::MATCH_RESULT => plugin.match_runtime.publish_result(messages::read_match(payload)),
        messages::MATCH_CURVE_RESULT => plugin.match_curve_runtime.publish_result(messages::read_match_curve(payload)),
        _ => (),
    });

    // The part of the audio thread
    let editor = data.clone();
    page::every_frame(move || {
        let delta_active = editor.delta_active.load(Ordering::Relaxed);
        if delta_active != known_delta.replace(delta_active) {
            page::send(messages::DELTA, &[delta_active as u8]);
        }
        if editor.match_runtime.begin_running_if_requested() {
            page::send(messages::MATCH, &[]);
        }
        if editor.match_curve_runtime.begin_running_if_requested() {
            page::send(messages::MATCH_CURVE, &[]);
        }
        true
    });
    data
}

pub(crate) fn ask_preset_path(folder: &Path, done: impl FnOnce(Option<PathBuf>) + 'static) {
    page::ask_file_name("Preset name", folder, "curve-preset", "json", done);
}

pub(crate) fn download_ir(snapshot: &FrozenIrData) {
    let path = std::env::temp_dir().join("freeze-ir.wav");
    match write_frozen_ir_wav(snapshot, &path).and_then(|_| std::fs::read(&path).map_err(|err| err.to_string())) {
        Ok(contents) => page::save_file("polarity-sc-dark-freeze-ir.wav", &contents),
        Err(err) => nih_plug::nih_log!("Could not export the IR: {err}"),
    }
    let _ = std::fs::remove_file(path);
}
