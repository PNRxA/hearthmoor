//! A scenario in progress, as the client sees it.

use hm_content::*;
use serde::{Deserialize, Serialize};

/// Part of [`crate::OwnCiv`]. What the scenario is about is in [`Scenario::def`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrialView {
    pub scenario: Scenario,
    /// Ticks since it began, or how long it took once it is over.
    pub elapsed: u32,
    /// The tally so far.
    pub value: u32,
    /// Already earned, or what it would be if it ended now.
    pub medal: Option<Medal>,
    /// The world goes on, but nothing more is counted.
    pub over: bool,
    /// Attacks launched so far, and ticks until the next. 0: none is planned.
    pub waves: u32,
    pub next_wave: u32,
    /// The rival who is furthest, or the realm that counts if it is not ours, and its tally.
    pub other: Option<(String, u32)>,
    /// A rival has reached the goal of a race before us.
    pub beaten: bool,
}
