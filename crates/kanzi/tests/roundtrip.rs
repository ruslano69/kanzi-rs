//! Byte-for-byte checks through the public API, including block boundaries.
use std::io::{self, Read};

fn random_bytes(len: usize) -> Vec<u8> {
    let mut state = 0x853c_49e6_748f_ea9bu64;
    (0..len)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        })
        .collect()
}

struct ShortReads<'a>(&'a [u8]);

impl Read for ShortReads<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let n = out.len().min(7).min(self.0.len());
        out[..n].copy_from_slice(&self.0[..n]);
        self.0 = &self.0[n..];
        Ok(n)
    }
}

fn check(name: &str, data: &[u8], block_size: u32) {
    for level in 0..=9 {
        let context = format!(
            "{name}, len={}, block={block_size}, level={level}",
            data.len()
        );
        let encoded = kanzi::compress(data, level, Some(block_size))
            .unwrap_or_else(|e| panic!("{context}: compress: {e}"));
        let restored =
            kanzi::decompress(&encoded).unwrap_or_else(|e| panic!("{context}: decompress: {e}"));
        assert!(restored == data, "{context}: memory round trip differs");

        let mut streamed = Vec::new();
        let written = kanzi::compress_to(ShortReads(data), &mut streamed, level, Some(block_size))
            .unwrap_or_else(|e| panic!("{context}: compress_to: {e}"));
        assert_eq!(written, streamed.len() as u64, "{context}");
        let mut restored = Vec::new();
        let written = kanzi::decompress_to(ShortReads(&streamed), &mut restored)
            .unwrap_or_else(|e| panic!("{context}: decompress_to: {e}"));
        assert_eq!(written, data.len() as u64, "{context}");
        assert!(restored == data, "{context}: streaming round trip differs");
    }
}

#[test]
fn all_levels_at_size_and_block_boundaries() {
    for len in [
        0, 1, 2, 15, 16, 17, 255, 256, 257, 1023, 1024, 1025, 4095, 4096, 4097,
    ] {
        check("random", &random_bytes(len), 1024);
    }
}

#[test]
fn all_levels_multiblock_content() {
    let samples = [
        ("zeros", vec![0; 16_385]),
        ("all-byte-values", (0..16_385).map(|i| i as u8).collect()),
        (
            "utf8-crlf",
            "Стиснення та розпакування: Привіт! 日本語 🦀\r\n"
                .repeat(300)
                .into_bytes(),
        ),
        (
            "real-source",
            include_bytes!("../src/container.rs").to_vec(),
        ),
    ];
    for (name, data) in samples {
        for block_size in [1024, 4096, 65_536] {
            check(name, &data, block_size);
        }
    }
}
