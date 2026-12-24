use std::collections::HashMap;

use tokenizer::ex02_pairs::*;

#[test]
fn counts() {
    let counts = count_pairs(&[1, 2, 1, 2]);
    assert_eq!(counts, HashMap::from([((1, 2), 2), ((2, 1), 1)]));
    assert!(count_pairs(&[1]).is_empty());
    assert!(count_pairs(&[]).is_empty());
}

#[test]
fn adds_with_weights() {
    let mut counts = HashMap::from([((1, 2), 1)]);
    add_pairs(&mut counts, &[1, 2, 3], 10);
    assert_eq!(counts, HashMap::from([((1, 2), 11), ((2, 3), 10)]));
}

#[test]
fn most_common() {
    let counts = HashMap::from([((1, 2), 3), ((5, 6), 7), ((0, 0), 1)]);
    assert_eq!(most_common_pair(&counts), Some((5, 6)));
    assert_eq!(most_common_pair(&HashMap::new()), None);
}

#[test]
fn ties_go_to_the_smallest_pair() {
    // Repeated because a wrong answer can be right by luck.
    for _ in 0..50 {
        let counts = HashMap::from([((9, 1), 4), ((2, 0), 4), ((1, 9), 4), ((0, 0), 1)]);
        assert_eq!(most_common_pair(&counts), Some((1, 9)));
    }
}
