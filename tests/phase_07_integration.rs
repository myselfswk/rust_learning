//! Integration tests for `rust_learning` (only public API is accessible here).

use rust_learning::phase_07_smart_pointers_testing::{
    arc_and_mutex::parallel_increment,
    box_and_recursive_types::IntList,
    rc_and_refcell::SharedLog,
    testing_and_docs::clamp_value,
};

#[test]
fn integration_test_smart_pointers_and_helpers() {
    let list = IntList::empty().prepend(5).prepend(10);
    assert_eq!(list.sum(), 15);

    let log = SharedLog::new();
    let mirror = log.clone_handle();
    log.record("init");
    mirror.record("ready");
    assert_eq!(log.snapshot(), vec!["init", "ready"]);

    assert_eq!(parallel_increment(2, 50), 100);
    assert_eq!(clamp_value(42, 0, 20), 20);
}
