use runbookdna::{Plan, Suite, orders::Orders};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::io::Read;
use tiny_http::{Header, Request, Response, Server};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ADDRESS: &str = "127.0.0.1:7878";
fn api(req: &mut Request, db: &Connection) -> Result<(u16, Value)> {
    match (req.method().as_str(), req.url()) {
        ("GET", "/api/runs") => {
            let mut q =
                db.prepare("SELECT id,created,passed,total FROM runs ORDER BY id DESC LIMIT 50")?;
            let list=q.query_map([],|r| Ok(json!({"id":r.get::<_,i64>(0)?,"date":r.get::<_,String>(1)?,"passed":r.get::<_,usize>(2)?,"total":r.get::<_,usize>(3)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
            Ok((200, json!(list)))
        }
        ("GET", path) if path.starts_with("/api/runs/") => {
            if let Ok(id) = path[10..].parse::<i64>()
                && let Some(data) = db
                    .query_row("SELECT data FROM runs WHERE id=?", [id], |r| {
                        r.get::<_, String>(0)
                    })
                    .optional()?
            {
                return Ok((
                    200,
                    json!({"id":id,"trials":serde_json::from_str::<Value>(&data)?}),
                ));
            }
            Ok((404, json!({"error":"Unknown run"})))
        }
        ("POST", "/api/runs") => {
            if !req
                .headers()
                .iter()
                .any(|h| h.field.equiv("X-Runbook") && h.value.as_str() == "1")
            {
                return Ok((403, json!({"error":"Missing X-Runbook header"})));
            }
            let mut body = String::new();
            req.as_reader().take(4097).read_to_string(&mut body)?;
            if body.len() > 4096 {
                return Ok((413, json!({"error":"Maximum 4096 bytes"})));
            }
            let plan = match Plan::parse(&body) {
                Ok(p) => p,
                Err(e) => return Ok((422, json!({"error":e}))),
            };
            let suite = Suite::run(&plan, &Orders)?;
            let (p, n) = suite.score();
            db.execute(
                "INSERT INTO runs(passed,total,data) VALUES(?,?,?)",
                params![p, n, serde_json::to_string(suite.trials())?],
            )?;
            Ok((
                201,
                json!({"id":db.last_insert_rowid(),"trials":suite.trials()}),
            ))
        }
        _ => Ok((404, json!({"error":"Unknown endpoint"}))),
    }
}
pub fn serve() -> Result<()> {
    let db = Connection::open("runbookdna.db")?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS runs(id INTEGER PRIMARY KEY,created TEXT DEFAULT CURRENT_TIMESTAMP,passed INTEGER,total INTEGER,data TEXT)")?;
    let server = Server::http(ADDRESS).map_err(|e| e.to_string())?;
    println!("RunbookDNA http://{ADDRESS}  |  Ctrl+C to stop");
    for mut req in server.incoming_requests() {
        if !req
            .headers()
            .iter()
            .any(|h| h.field.equiv("Host") && h.value.as_str() == ADDRESS)
        {
            let _ = req.respond(Response::empty(403));
            continue;
        }
        let (code, mime, body) = if req.url() == "/" && req.method().as_str() == "GET" {
            (
                200,
                "text/html; charset=utf-8",
                include_str!("../ui/index.html").to_owned(),
            )
        } else {
            let (c, v) = api(&mut req, &db).unwrap_or_else(|e| {
                eprintln!("{e}");
                (500, json!({"error":"Lab error. Check server log."}))
            });
            (c, "application/json", v.to_string())
        };
        let _ = req.respond(
            Response::from_string(body)
                .with_status_code(code)
                .with_header(Header::from_bytes("Content-Type", mime).unwrap())
                .with_header(Header::from_bytes("X-Frame-Options", "DENY").unwrap()),
        );
    }
    Ok(())
}
