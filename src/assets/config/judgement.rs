use std::borrow::Cow;

use bevy::prelude::*;
use bevy_seedling::firewheel::clock::DurationSeconds;
use enum_map::{Enum, EnumMap, enum_map};

use crate::assets::config::SectionParser;

#[derive(Debug, Enum)]
#[cfg_attr(feature = "dev", derive(Reflect))]
pub enum Judgement {
    Perfect,
    Great,
    Good,
    Poor,
}

#[derive(Debug, Deref)]
#[cfg_attr(feature = "dev", derive(Clone, Reflect), reflect(opaque))]
pub struct JudgementWindow(pub(super) EnumMap<Judgement, DurationSeconds>);

impl Default for JudgementWindow {
    fn default() -> Self {
        Self(enum_map! {
            Judgement::Perfect => DurationSeconds(0.034),
            Judgement::Great => DurationSeconds(0.067),
            Judgement::Good => DurationSeconds(0.084),
            Judgement::Poor => DurationSeconds(0.117),
        })
    }
}

impl JudgementWindow {
    const MAX_BOUND_MS_VALUE: u16 = 999;

    /// Returns [Some(judgement)] based on the judgement bounds, or [None] if outside the window.
    pub fn judge(&self, distance: DurationSeconds) -> Option<Judgement> {
        self.0
            .iter()
            .find(|&(_, &bound)| distance <= bound)
            .map(|(judgement, _)| judgement)
    }

    /// Half-width of the window, i.e., the distance from the playback head to one side of the
    /// window's boundary. Chips beyond this boundary can't be judged (and are either auto-missed if
    /// they're behind the window, or ignored if they're in front).
    ///
    /// This value is the same as the Poor judgement boundary.
    pub fn half_width(&self) -> DurationSeconds {
        self.0[Judgement::Poor]
    }
}

#[derive(Debug, Default)]
#[cfg_attr(feature = "dev", derive(Reflect))]
pub struct JudgementWindowConfig {
    pub drum: JudgementWindow,
    pub drum_pedal: JudgementWindow,
    pub guitar: JudgementWindow,
    pub bass: JudgementWindow,
}

#[derive(Default)]
pub struct JudgementWindowConfigParser(JudgementWindowConfig);

impl SectionParser for JudgementWindowConfigParser {
    fn parse_entry<'a>(&mut self, key: &'a str, value: &'a str) -> Result<(), Cow<'a, str>> {
        let JudgementWindowConfig {
            drum,
            drum_pedal,
            guitar,
            bass,
        } = &mut self.0;

        let (judge_window, judgement) = [
            ("Drum", drum),
            ("DrumPedal", drum_pedal),
            ("Guitar", guitar),
            ("Bass", bass),
        ]
        .into_iter()
        .find_map(|(kind, judge_window)| {
            key.strip_prefix(kind)
                .map(|judgement| (judge_window, judgement))
        })
        .ok_or("Unknown key")?;

        let judgement = match judgement {
            "Perfect" => Judgement::Perfect,
            "Great" => Judgement::Great,
            "Good" => Judgement::Good,
            "Poor" => Judgement::Poor,
            _ => return Err("Unknown key".into()),
        };

        let bound_ms: u16 = value
            .parse()
            .ok()
            .filter(|&bound_ms| bound_ms <= JudgementWindow::MAX_BOUND_MS_VALUE)
            .ok_or("Invalid bound value")?;

        let bound_sec = bound_ms as f64 * 0.001;

        judge_window.0[judgement] = bound_sec.into();

        Ok(())
    }
}

impl JudgementWindowConfigParser {
    pub fn finalize(self) -> JudgementWindowConfig {
        self.0
    }
}
