use crate::{Action, Plan};
use serde::Serialize;
#[derive(Serialize)]
pub struct Case {
    pub name: String,
    pub steps: Vec<Action>,
}
impl Plan {
    /// Preserve position-specific mistakes, even when resulting sequences coincide.
    pub fn cases(&self) -> Vec<Case> {
        let p = self.steps();
        let mut cases = vec![Case {
            name: "Baseline".into(),
            steps: p.to_vec(),
        }];
        for (i, s) in p.iter().enumerate() {
            let mut steps = p.to_vec();
            steps.remove(i);
            cases.push(Case {
                name: format!("Skip {} / {s}", i + 1),
                steps,
            });
            let mut steps = p.to_vec();
            steps.insert(i, *s);
            cases.push(Case {
                name: format!("Repeat {} / {s}", i + 1),
                steps,
            });
            if i > 0 && p[i - 1] != *s {
                let mut steps = p.to_vec();
                steps.swap(i - 1, i);
                cases.push(Case {
                    name: format!("Swap {i} and {}", i + 1),
                    steps,
                });
            }
        }
        cases
    }
}
