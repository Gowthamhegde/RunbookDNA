use runbookdna::Suite;
pub fn summary(s: &Suite) -> String {
    let (p, n) = s.score();
    if n == 0 {
        "Baseline failed. Mutations paused.".into()
    } else {
        format!("{p}/{n} mutations recovered all orders. Baseline excluded.")
    }
}
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
pub fn html(s: &Suite) -> String {
    let mut page = format!(
        "{}<p>{}</p><p>Expand a trial for its plan and execution log.</p>",
        include_str!("header.html"),
        summary(s)
    );
    for row in s.trials() {
        let status = &row.outcome.status;
        let steps = row
            .case
            .steps
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" → ");
        let log = row
            .outcome
            .trace
            .iter()
            .map(|t| escape(t))
            .collect::<Vec<_>>()
            .join("<br>");
        page += &format!(
            "<details><summary>{}<i>{}/3 orders</i><strong class='{status:?}'>{status:?}</strong> +</summary><code>{steps}</code><p>{log}</p></details>",
            escape(&row.case.name),
            row.outcome.orders
        );
    }
    page
}
