use serde::{Deserialize, Serialize};
mod mutation;
pub mod orders;
pub use mutation::Case;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Restore,
    Replay,
    Publish,
    Audit,
}
impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Self::Restore => "restore",
            Self::Replay => "replay",
            Self::Publish => "publish",
            Self::Audit => "audit",
        })
    }
}
pub struct Plan(Vec<Action>);
impl Plan {
    pub fn parse(input: &str) -> Result<Self, String> {
        let steps: Vec<Action> = serde_yaml_ng::from_str(input).map_err(|e| e.to_string())?;
        if !(1..=32).contains(&steps.len()) {
            return Err("Expected 1–32 steps".into());
        }
        Ok(Self(steps))
    }
    pub fn steps(&self) -> &[Action] {
        &self.0
    }
}
#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum Status {
    Recovered,
    Offline,
    Incomplete,
}
#[derive(Serialize)]
pub struct Outcome {
    pub status: Status,
    pub orders: i32,
    pub trace: Vec<String>,
}
/// Each call must start clean. Return Err only for lab infrastructure errors.
pub trait Lab {
    type Error;
    fn execute(&self, steps: &[Action]) -> Result<Outcome, Self::Error>;
}
#[derive(Serialize)]
pub struct Trial {
    #[serde(flatten)]
    pub case: Case,
    #[serde(flatten)]
    pub outcome: Outcome,
}
pub struct Suite(Vec<Trial>);
impl Suite {
    pub fn run<L: Lab>(plan: &Plan, lab: &L) -> Result<Self, L::Error> {
        let mut rows = vec![];
        for case in plan.cases() {
            let outcome = lab.execute(&case.steps)?;
            let stop = rows.is_empty() && outcome.status != Status::Recovered;
            rows.push(Trial { case, outcome });
            if stop {
                break;
            }
        }
        Ok(Self(rows))
    }
    pub fn trials(&self) -> &[Trial] {
        &self.0
    }
    pub fn score(&self) -> (usize, usize) {
        (
            self.0[1..]
                .iter()
                .filter(|r| r.outcome.status == Status::Recovered)
                .count(),
            self.0.len() - 1,
        )
    }
    pub fn passes(&self, strict: bool) -> bool {
        let (p, n) = self.score();
        n > 0 && (!strict || p == n)
    }
}
