use domain::require_discard_confirm;
use domain::require_force_push_confirm;

#[test]
fn discard_and_force_push_need_confirm() {
    assert!(require_discard_confirm(false).is_err());
    assert!(require_discard_confirm(true).is_ok());
    assert!(require_force_push_confirm(true, false).is_err());
    assert!(require_force_push_confirm(false, false).is_ok());
}
