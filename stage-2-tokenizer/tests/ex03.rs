use tokenizer::ex03_merge::*;

const CASES: [(&[u32], &[u32]); 6] = [
    (&[1, 2, 3, 1, 2], &[9, 3, 9]),
    (&[3, 1, 2], &[3, 9]),
    (&[1, 1, 2], &[1, 9]),
    (&[2, 1], &[2, 1]),
    (&[1], &[1]),
    (&[], &[]),
];

#[test]
fn makes_a_new_list() {
    for (before, after) in CASES {
        assert_eq!(merge(before, (1, 2), 9), after);
    }
    assert_eq!(merge(&[1, 1, 1], (1, 1), 9), [9, 1]);
}

#[test]
fn works_in_place() {
    for (before, after) in CASES {
        let mut tokens = before.to_vec();
        let address = tokens.as_ptr();
        merge_in_place(&mut tokens, (1, 2), 9);
        assert_eq!(tokens, after);
        assert_eq!(tokens.as_ptr(), address, "should not allocate a new Vec");
    }
    let mut tokens = vec![1, 1, 1, 1, 1];
    merge_in_place(&mut tokens, (1, 1), 9);
    assert_eq!(tokens, [9, 9, 1]);
}
