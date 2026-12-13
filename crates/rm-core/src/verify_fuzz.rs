//! Deterministic fuzz corpus generation, mutation and
//! property-test helpers (Phase A write-all).
//!
//! Roadmap: RM-1855 (parser/compiler/VM/script-runtime
//! fuzzing), RM-1856 (asset parser fuzzing: glTF, images,
//! audio, fonts, archives, scene files), RM-1883 (parser
//! bounds/integrity), RM-1889 (security regression cases),
//! RM-1890 (fuzz + security checks in the release pipeline).
//! Plan 3: H01 x D24, H02 x D24.
//!
//! No new dependencies: a seeded xorshift PRNG makes every
//! corpus reproducible from its seed alone, so a CI failure
//! replays byte-for-byte locally. Actual fuzz *runs* against
//! the parsers are CI/fix-phase work; this module is the
//! generator + invariant harness they plug into.

/// xorshift64* — tiny, deterministic, adequate for corpus
/// generation (not cryptography).
#[derive(Debug, Clone)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    pub fn new(seed: u64) -> SeededRng {
        // Zero is a fixed point for xorshift; remap it.
        SeededRng {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, bound: usize) -> usize {
        if bound == 0 {
            0
        } else {
            (self.next_u64() % bound as u64) as usize
        }
    }

    pub fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| (self.next_u64() & 0xff) as u8).collect()
    }
}

/// Input families the fuzzers cover (RM-1855/1856).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FuzzTarget {
    ScriptSource,
    SceneRon,
    GltfJson,
    ArchiveManifest,
    SubtitleText,
    GenericBytes,
}

/// Seed corpus: minimal valid-ish and known-hostile inputs per
/// target. Hostile seeds encode the RM-1889 regression classes
/// (traversal, overflow counts, nesting bombs, NULs) so they
/// run even before mutation finds them.
pub fn seed_corpus(target: FuzzTarget) -> Vec<Vec<u8>> {
    let seeds: &[&[u8]] = match target {
        FuzzTarget::ScriptSource => &[
            b"scene(\"main\")",
            b"let x = 1 + 2",
            b"while true { }",
            b"fn f() { f() } f()",
            b"\"unterminated",
            b"\xff\xfe invalid utf8",
            b"",
        ],
        FuzzTarget::SceneRon => &[
            b"(version: 4, scenes: [])",
            b"((((((((((((((",
            b"(version: 99999999999999999999)",
            b"(nodes: [Node(id: \"../escape\")])",
        ],
        FuzzTarget::GltfJson => &[
            br#"{"asset":{"version":"2.0"}}"#,
            br#"{"nodes":[{"children":[0]}]}"#,
            br#"{"accessors":[{"count":4294967295}]}"#,
            br#"{"buffers":[{"byteLength":18446744073709551615}]}"#,
        ],
        FuzzTarget::ArchiveManifest => &[
            b"scene/project.ron",
            b"../escape",
            b"/absolute/path",
            b"a/../../b",
            b"assets/CON.png",
        ],
        FuzzTarget::SubtitleText => &[
            "আমি স্কুলে যাচ্ছি".as_bytes(),
            b"00:00:01,000 --> 00:00:02,000\nhello",
            b"\xef\xbb\xbfBOM text",
            b"line\x00with\x00nul",
        ],
        FuzzTarget::GenericBytes => &[b"", b"\x00", b"\xff\xff\xff\xff"],
    };
    seeds.iter().map(|seed| seed.to_vec()).collect()
}

/// One mutation step: byte flip, truncation, extension,
/// splice of two seeds, or repetition (nesting/count bombs).
pub fn mutate(rng: &mut SeededRng, input: &[u8], other: &[u8]) -> Vec<u8> {
    let mut out = input.to_vec();
    match rng.below(5) {
        0 if !out.is_empty() => {
            let index = rng.below(out.len());
            out[index] ^= 1 << rng.below(8);
        }
        1 if !out.is_empty() => {
            let keep = rng.below(out.len());
            out.truncate(keep);
        }
        2 => {
            let n = 1 + rng.below(32);
            let extra = rng.bytes(n);
            out.extend_from_slice(&extra);
        }
        3 => {
            let cut = if out.is_empty() {
                0
            } else {
                rng.below(out.len())
            };
            let tail_from = if other.is_empty() {
                0
            } else {
                rng.below(other.len())
            };
            out.truncate(cut);
            out.extend_from_slice(&other[tail_from..]);
        }
        _ => {
            // Repetition: `((((...` / huge counts / deep nesting.
            if !out.is_empty() {
                let repeats = 2 + rng.below(64);
                let unit = out.clone();
                for _ in 1..repeats {
                    out.extend_from_slice(&unit);
                }
            }
        }
    }
    // Corpus inputs stay bounded: a fuzzer input is not itself
    // a decompression bomb.
    out.truncate(64 * 1024);
    out
}

/// Generate `count` deterministic inputs for a target from a
/// seed. Same (target, seed, count) => same corpus, always.
pub fn generate_corpus(target: FuzzTarget, seed: u64, count: usize) -> Vec<Vec<u8>> {
    let seeds = seed_corpus(target);
    let mut rng = SeededRng::new(seed);
    (0..count)
        .map(|index| {
            let base = &seeds[index % seeds.len()];
            let other = &seeds[rng.below(seeds.len())];
            let rounds = 1 + rng.below(4);
            let mut input = base.clone();
            for _ in 0..rounds {
                input = mutate(&mut rng, &input, other);
            }
            input
        })
        .collect()
}

/// Property-test harness: run an invariant over generated
/// inputs, return the first counterexample (input + index) so
/// the failure is replayable from the seed.
pub fn check_property<F>(
    target: FuzzTarget,
    seed: u64,
    count: usize,
    mut invariant: F,
) -> Result<usize, (usize, Vec<u8>)>
where
    F: FnMut(&[u8]) -> bool,
{
    for (index, input) in generate_corpus(target, seed, count).into_iter().enumerate() {
        if !invariant(&input) {
            return Err((index, input));
        }
    }
    Ok(count)
}

/// Greedy shrinker: minimize a failing byte input while the
/// failure predicate still holds. Bounded work, deterministic.
pub fn shrink_bytes<F>(input: &[u8], mut still_fails: F) -> Vec<u8>
where
    F: FnMut(&[u8]) -> bool,
{
    let mut current = input.to_vec();
    // Try removing halves, then quarters, ... then single bytes.
    let mut chunk = (current.len() / 2).max(1);
    while chunk >= 1 {
        let mut index = 0;
        let mut progressed = false;
        while index + chunk <= current.len() {
            let mut candidate = current.clone();
            candidate.drain(index..index + chunk);
            if still_fails(&candidate) {
                current = candidate;
                progressed = true;
            } else {
                index += chunk;
            }
        }
        if chunk == 1 {
            break;
        }
        chunk = if progressed {
            chunk
        } else {
            (chunk / 2).max(1)
        };
        if current.is_empty() {
            break;
        }
    }
    current
}

/// Parser-hardening invariant helper (RM-1883): a declared
/// count/length from untrusted input must be checked against
/// the bytes actually present before allocating.
pub fn declared_fits(declared_count: u64, item_bytes: u64, available: u64) -> bool {
    declared_count
        .checked_mul(item_bytes)
        .is_some_and(|needed| needed <= available)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpus_is_deterministic_per_seed() {
        let a = generate_corpus(FuzzTarget::GltfJson, 42, 50);
        let b = generate_corpus(FuzzTarget::GltfJson, 42, 50);
        assert_eq!(a, b);
        let c = generate_corpus(FuzzTarget::GltfJson, 43, 50);
        assert_ne!(a, c);
        assert!(a.iter().all(|input| input.len() <= 64 * 1024));
    }

    #[test]
    fn seed_corpus_covers_hostile_classes() {
        let archive = seed_corpus(FuzzTarget::ArchiveManifest);
        assert!(archive.iter().any(|seed| seed == b"../escape"));
        let gltf = seed_corpus(FuzzTarget::GltfJson);
        assert!(gltf
            .iter()
            .any(|seed| String::from_utf8_lossy(seed).contains("4294967295")));
    }

    #[test]
    fn property_harness_reports_replayable_counterexample() {
        // Invariant "input never contains 0xff" must fail on the
        // generic corpus; the counterexample replays by index.
        let result = check_property(FuzzTarget::GenericBytes, 7, 200, |input| {
            !input.contains(&0xff)
        });
        let (index, input) = result.unwrap_err();
        assert!(input.contains(&0xff));
        let replay = generate_corpus(FuzzTarget::GenericBytes, 7, 200);
        assert_eq!(replay[index], input);
    }

    #[test]
    fn shrinker_minimizes_failure() {
        let input = b"prefix--BOOM--suffix".to_vec();
        let shrunk = shrink_bytes(&input, |candidate| {
            candidate.windows(4).any(|window| window == b"BOOM")
        });
        assert_eq!(shrunk, b"BOOM");
    }

    #[test]
    fn declared_counts_cannot_overflow_into_allocation() {
        assert!(declared_fits(10, 4, 40));
        assert!(!declared_fits(u64::MAX, 4, 40));
        assert!(!declared_fits(11, 4, 40));
    }
}
