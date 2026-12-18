use runbookdna::{Plan, Status, Suite, orders::Orders};
fn run(text: &str) -> Suite {
    Suite::run(&Plan::parse(text).unwrap(), &Orders).unwrap()
}
#[test]
fn baseline_gate() {
    let s = run("[publish]");
    assert_eq!(s.trials().len(), 1);
    assert!(!s.passes(false))
}
#[test]
fn rejects_unknown_and_empty() {
    for text in ["[]", "[shell]", "wrong"] {
        assert!(Plan::parse(text).is_err())
    }
}
#[test]
fn demo() {
    let s = run(include_str!("../recovery.yaml"));
    assert_eq!(s.score(), (5, 11));
    assert!(s.passes(false));
    assert!(!s.passes(true));
    assert_eq!(s.trials()[3].outcome.status, Status::Incomplete)
}
#[test]
fn repeat() {
    assert_eq!(run(include_str!("../resilient.json")).score(), (9, 13))
}
#[test]
fn independent_check() {
    assert!(!run("[restore,publish]").passes(false))
}
