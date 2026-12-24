use rust_step1::ex05_structs::*;

#[test]
fn starts_empty() {
    assert_eq!(TokenBudget::new(100).remaining(), 100);
}

#[test]
fn spends_until_full() {
    let mut budget = TokenBudget::new(100);
    assert!(budget.spend(60));
    assert_eq!(budget.remaining(), 40);
    assert!(!budget.spend(41));
    assert_eq!(budget.remaining(), 40);
    assert!(budget.spend(40));
    assert_eq!(budget.remaining(), 0);
}

#[test]
fn huge_request_does_not_overflow() {
    let mut budget = TokenBudget::new(100);
    assert!(budget.spend(1));
    assert!(!budget.spend(u32::MAX));
    assert_eq!(budget.remaining(), 99);
}
