//! Repeatable end-to-end decode benchmark; encoding is outside the timer.
#[test]
#[ignore = "requires KANZI_CORPUS pointing to silesia.tar; run in release mode"]
fn silesia_bwt_decode() {
    let path = std::env::var("KANZI_CORPUS").expect("set KANZI_CORPUS to silesia.tar");
    let data = std::fs::read(path).expect("read corpus");
    for level in 5..=7 {
        let encoded = kanzi::compress(&data, level, None).unwrap();
        assert!(kanzi::decompress(&encoded).unwrap() == data);
        let mut times = Vec::new();
        for _ in 0..5 {
            let start = std::time::Instant::now();
            let decoded = kanzi::decompress(&encoded).unwrap();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            assert!(decoded == data, "level {level}: byte mismatch");
        }
        times.sort_by(f64::total_cmp);
        println!(
            "corpus_bytes={} level={level} block={} jobs={} encoded_bytes={} median_ms={:.3} best_ms={:.3} samples_ms={times:.3?}",
            data.len(), kanzi::default_block_size(level),
            std::env::var("KANZI_JOBS").unwrap_or_default(), encoded.len(), times[2], times[0]
        );
    }
}

#[test]
#[ignore = "manual release-mode benchmark"]
fn multiblock_bwt_decode() {
    let source = include_bytes!("../src/lib.rs");
    let data: Vec<u8> = source
        .iter()
        .copied()
        .cycle()
        .take(16 * 1024 * 1024 + 137)
        .collect();
    for level in 5..=7 {
        let encoded = kanzi::compress(&data, level, Some(1024 * 1024)).unwrap();
        assert!(kanzi::decompress(&encoded).unwrap() == data);
        let mut times = Vec::new();
        for _ in 0..5 {
            let start = std::time::Instant::now();
            let decoded = kanzi::decompress(&encoded).unwrap();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            assert!(decoded == data, "level {level}: byte mismatch");
        }
        times.sort_by(f64::total_cmp);
        println!(
            "level={level} jobs={} median_ms={:.3} samples_ms={times:.3?}",
            std::env::var("KANZI_JOBS").unwrap_or_default(),
            times[2]
        );
    }
}
