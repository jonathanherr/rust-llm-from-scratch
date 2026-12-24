use rust_step1::ex04_slices::*;

#[test]
fn dot_products() {
    assert_eq!(dot(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]), 32.0);
    assert_eq!(dot(&[], &[]), 0.0);
}

#[test]
fn normalised_scores() {
    let scores = vec![1.0, 1.0, 2.0];
    assert_eq!(normalise(&scores), vec![0.25, 0.25, 0.5]);
    // Still usable, because normalise only borrowed it.
    assert_eq!(scores.len(), 3);
}

#[test]
fn largest() {
    assert_eq!(index_of_max(&[0.1, 0.7, 0.2]), Some(1));
    assert_eq!(index_of_max(&[-5.0, -2.0]), Some(1));
    assert_eq!(index_of_max(&[3.0, 3.0]), Some(0));
    assert_eq!(index_of_max(&[]), None);
}
