//! What the plugin and its editor in a web page tell each other, besides parameters, state and presets.

use wclap_nih::{Reader, Writer, FIRST_PLUGIN_TYPE};

use crate::analyzer::AnalyzerData;
use crate::curve::CurvePoint;
use crate::frozen_ir::FrozenIrData;
use crate::match_curve::{MatchCurveFit, MatchCurveResult};
use crate::match_level::MatchResult;
use crate::MAX_WINDOW_SIZE;

// To the page
pub(crate) const ANALYZER: u8 = FIRST_PLUGIN_TYPE;
pub(crate) const FROZEN_IR: u8 = FIRST_PLUGIN_TYPE + 1;
pub(crate) const SAMPLE_RATE: u8 = FIRST_PLUGIN_TYPE + 2;
pub(crate) const MATCH_RESULT: u8 = FIRST_PLUGIN_TYPE + 3;
pub(crate) const MATCH_CURVE_RESULT: u8 = FIRST_PLUGIN_TYPE + 4;
// To the plugin
pub(crate) const MATCH: u8 = FIRST_PLUGIN_TYPE + 5;
pub(crate) const MATCH_CURVE: u8 = FIRST_PLUGIN_TYPE + 6;
// Both ways
pub(crate) const DELTA: u8 = FIRST_PLUGIN_TYPE + 7;

pub(crate) const PRESET_FOLDER: &str = "/presets/curve-presets";

const MAX_BINS: usize = MAX_WINDOW_SIZE / 2 + 1;

fn write_point(w: &mut Writer, point: &CurvePoint) {
    w.u8(point.enabled as u8).f32(point.frequency).f32(point.offset_db);
}

fn read_point(r: &mut Reader) -> Option<CurvePoint> {
    Some(CurvePoint { enabled: r.u8()? != 0, frequency: r.f32()?, offset_db: r.f32()? })
}

pub(crate) fn write_analyzer(data: &AnalyzerData) -> Vec<u8> {
    let bins = data.num_bins.min(MAX_BINS);
    let curve = &data.curve_params;
    let mut w = Writer::default();
    w.f32s(&[curve.intercept, curve.center_frequency, curve.slope, curve.curve]);
    curve.points.iter().for_each(|point| write_point(&mut w, point));
    w.f32(data.curve_offsets_db.0).f32(data.curve_offsets_db.1).u32(bins as u32);
    w.f32s(&data.envelope_followers[..bins]).f32s(&data.gain_difference_db[..bins]);
    w.0
}

pub(crate) fn read_analyzer(payload: &[u8], data: &mut AnalyzerData) -> Option<()> {
    let mut r = Reader(payload);
    let curve = &mut data.curve_params;
    for value in [&mut curve.intercept, &mut curve.center_frequency, &mut curve.slope, &mut curve.curve] {
        *value = r.f32()?;
    }
    for point in &mut curve.points {
        *point = read_point(&mut r)?;
    }
    data.curve_offsets_db = (r.f32()?, r.f32()?);
    let bins = r.u32()? as usize;
    r.f32s(data.envelope_followers.get_mut(..bins)?)?;
    r.f32s(data.gain_difference_db.get_mut(..bins)?)?;
    data.num_bins = bins;
    Some(())
}

pub(crate) fn write_frozen_ir(data: &FrozenIrData) -> Vec<u8> {
    let mut w = Writer::default();
    w.u8(data.valid as u8);
    if data.valid {
        let bins = data.num_bins().min(MAX_BINS);
        w.f32(data.sample_rate).u32(data.window_size as u32).u32(data.overlap_times as u32).u32(data.num_channels as u32);
        for channel in &data.gain_difference_db {
            w.f32s(&channel[..bins]);
        }
    }
    w.0
}

pub(crate) fn read_frozen_ir(payload: &[u8], data: &mut FrozenIrData) -> Option<()> {
    let mut r = Reader(payload);
    data.valid = false;
    if r.u8()? == 0 {
        return Some(());
    }
    data.sample_rate = r.f32()?;
    data.window_size = r.u32()? as usize;
    data.overlap_times = r.u32()? as usize;
    data.num_channels = r.u32()? as usize;
    let bins = data.num_bins();
    for channel in &mut data.gain_difference_db {
        channel.fill(0.0);
        r.f32s(channel.get_mut(..bins)?)?;
    }
    data.valid = true;
    Some(())
}

pub(crate) fn write_match(result: &MatchResult) -> Vec<u8> {
    let mut w = Writer::default();
    match result {
        MatchResult::Matched(gain) => w.u8(1).f32(*gain),
        MatchResult::Failed => w.u8(0),
    };
    w.0
}

/// As the runtimes' `publish_result()` takes it
pub(crate) fn read_match(payload: &[u8]) -> Option<f32> {
    let mut r = Reader(payload);
    (r.u8()? != 0).then(|| r.f32()).flatten()
}

pub(crate) fn write_match_curve(result: &MatchCurveResult) -> Vec<u8> {
    let mut w = Writer::default();
    match result {
        MatchCurveResult::Matched(fit) => {
            w.u8(1).f32s(&[fit.intercept, fit.center_frequency, fit.slope, fit.curve]);
            fit.points.iter().for_each(|point| write_point(&mut w, point));
        }
        MatchCurveResult::Failed => {
            w.u8(0);
        }
    }
    w.0
}

pub(crate) fn read_match_curve(payload: &[u8]) -> Option<MatchCurveFit> {
    let mut r = Reader(payload);
    if r.u8()? == 0 {
        return None;
    }
    let mut fit = MatchCurveFit {
        intercept: r.f32()?,
        center_frequency: r.f32()?,
        slope: r.f32()?,
        curve: r.f32()?,
        ..Default::default()
    };
    for point in &mut fit.points {
        *point = read_point(&mut r)?;
    }
    Some(fit)
}
