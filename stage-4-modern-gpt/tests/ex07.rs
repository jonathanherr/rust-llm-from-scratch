use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::thread;

use modern_gpt::ex07_data::*;
use rand::SeedableRng;
use rand::rngs::StdRng;

#[test]
fn targets_come_one_later() {
    let tokens: Vec<u32> = (0..100).collect();
    let mut rng = StdRng::seed_from_u64(0);
    let batch = random_batch(&tokens, 4, 8, &mut rng);
    assert_eq!(batch.inputs.len(), 32);
    for row in batch.inputs.chunks(8) {
        assert!(row.windows(2).all(|pair| pair[1] == pair[0] + 1));
    }
    for (input, target) in batch.inputs.iter().zip(&batch.targets) {
        assert_eq!(*target, input + 1);
    }
}

#[test]
fn every_position_can_be_picked() {
    let mut rng = StdRng::seed_from_u64(0);
    let batch = random_batch(&[0, 1, 2, 3, 4], 200, 2, &mut rng);
    let starts: HashSet<u32> = batch.inputs.chunks(2).map(|row| row[0]).collect();
    assert_eq!(starts, HashSet::from([0, 1, 2]));
}

#[test]
fn batches_arrive_from_another_thread() {
    let tokens: Arc<[u32]> = (0..100).collect();
    let (batches, handle) = spawn_batches(Arc::clone(&tokens), 2, 4, 7, 3);
    let received: Vec<Batch> = batches.iter().take(5).collect();

    // The same seed gives the same batches.
    let mut rng = StdRng::seed_from_u64(7);
    for batch in received {
        assert_eq!(batch, random_batch(&tokens, 2, 4, &mut rng));
    }

    // If this never finishes, the thread doesn't notice that we stopped.
    drop(batches);
    handle.join().unwrap();
}

fn bytes(text: &str) -> Vec<u32> {
    text.bytes().map(u32::from).collect()
}

#[test]
fn parallel_encoding_changes_nothing() {
    let text = "one\ntwo é\n\nthree 🦀🦀🦀\nfour\nno newline at the end";
    for threads in 1..20 {
        assert_eq!(
            parallel_encode(text, threads, bytes),
            bytes(text),
            "{threads} threads"
        );
    }
    assert!(parallel_encode("", 4, bytes).is_empty());
    assert_eq!(parallel_encode("no newline", 4, bytes), bytes("no newline"));
}

#[test]
fn parts_end_at_newlines_and_run_in_parallel() {
    let text = "a line of text\n".repeat(100);
    let seen = Mutex::new(Vec::new());
    parallel_encode(&text, 4, |part| {
        assert!(part.ends_with('\n'));
        seen.lock()
            .unwrap()
            .push((thread::current().id(), part.len()));
        Vec::new()
    });
    let seen = seen.into_inner().unwrap();
    assert!((2..=4).contains(&seen.len()), "{} parts", seen.len());
    let ids: HashSet<_> = seen.iter().map(|(id, _)| id).collect();
    assert_eq!(ids.len(), seen.len(), "each part needs its own thread");
    assert!(
        seen.iter().all(|&(_, length)| length < 600),
        "uneven parts: {seen:?}"
    );
}
