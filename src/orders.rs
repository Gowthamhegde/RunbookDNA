use crate::{Action, Lab, Outcome, Status};
use rusqlite::Connection;
pub struct Orders;
impl Lab for Orders {
    type Error = rusqlite::Error;
    fn execute(&self, plan: &[Action]) -> rusqlite::Result<Outcome> {
        let db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE live(id INTEGER PRIMARY KEY, amount INTEGER)")?;
        let mut trace = vec![];
        let valid = || {
            db.query_row(
                "SELECT count(*)=3 AND sum((id,amount) IN ((1,120),(2,80),(3,45)))=3 FROM live",
                [],
                |r| r.get::<_, bool>(0),
            )
        };
        let mut stopped = false;
        for step in plan {
            let sql = match step {
                Action::Restore => {
                    "DROP TABLE IF EXISTS stage; CREATE TABLE stage(id INTEGER PRIMARY KEY, amount INTEGER); INSERT INTO stage VALUES(1,120),(2,80)"
                }
                Action::Replay => "INSERT OR IGNORE INTO stage VALUES(3,45)",
                Action::Publish => "DELETE FROM live; INSERT INTO live SELECT * FROM stage",
                Action::Audit if valid()? => "",
                Action::Audit => {
                    trace.push("audit failed / missing or incorrect orders".into());
                    stopped = true;
                    break;
                }
            };
            if matches!(step, Action::Publish | Action::Replay)
                && db.query_row(
                    "SELECT count(*) FROM sqlite_master WHERE name='stage'",
                    [],
                    |r| r.get::<_, i32>(0),
                )? == 0
            {
                trace.push(format!("{step} stopped / restore required"));
                stopped = true;
                break;
            }
            db.execute_batch(sql)?;
            trace.push(format!("{step} OK"));
        }
        let count: i32 = db.query_row("SELECT count(*) FROM live", [], |r| r.get(0))?;
        let status = if !stopped && valid()? {
            Status::Recovered
        } else if count == 0 {
            Status::Offline
        } else {
            Status::Incomplete
        };

        Ok(Outcome {
            status,
            orders: count,
            trace,
        })
    }
}
