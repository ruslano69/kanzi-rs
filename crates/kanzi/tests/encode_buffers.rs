//! Manual corpus benchmark for transform scratch-buffer reuse.
#[test]
#[ignore = "requires KANZI_CORPUS; run in release mode"]
fn silesia_level3_encode() {
    corpus_encode(3);
}

#[test]
#[ignore = "requires KANZI_CORPUS; run in release mode"]
fn silesia_level4_encode() {
    corpus_encode(4);
}

fn corpus_encode(level: u32) {
    let data = std::fs::read(std::env::var("KANZI_CORPUS").expect("set KANZI_CORPUS")).unwrap();
    let warmup = kanzi::compress(&data, level, None).unwrap();
    assert!(kanzi::decompress(&warmup).unwrap() == data);
    if let Ok(path) = std::env::var("KANZI_ENCODED_OUTPUT") {
        std::fs::write(path, &warmup).unwrap();
    }
    let mut times = Vec::new();
    for _ in 0..5 {
        let start = std::time::Instant::now();
        let encoded = kanzi::compress(&data, level, None).unwrap();
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        assert!(encoded == warmup, "non-deterministic compressed output");
        assert!(kanzi::decompress(&encoded).unwrap() == data);
    }
    times.sort_by(f64::total_cmp);
    println!(
        "level={level} jobs={} input={} encoded={} median_ms={:.3} samples_ms={times:.3?}",
        std::env::var("KANZI_JOBS").unwrap_or_default(),
        data.len(),
        warmup.len(),
        times[2]
    );
}
