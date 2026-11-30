//! `guardrail-test-suite`
//!
//! This crate contains no production code. It exists solely to host
//! end-to-end integration tests under `tests/`, which exercise the full
//! stack: `guardrail_config` → `guardrail_proxy` → a mocked upstream LLM
//! API (via `wiremock`). (Plain code text, not links: both are
//! dev-dependencies only, so they aren't available to rustdoc when it
//! builds this crate's own lib docs — only when compiling the tests
//! themselves.)
//!
//! Run with:
//!
//! ```text
//! cargo test -p guardrail-test-suite
//! ```

/// Helpers shared by the detection evaluations in `tests/`.
pub mod eval {
    /// 95% Wilson score interval for `k` successes in `n` trials, as
    /// fractions in `[0, 1]`.
    pub fn wilson(k: usize, n: usize) -> (f64, f64) {
        let (k, n, z) = (k as f64, n as f64, 1.959_964);
        let p = k / n;
        let denom = 1.0 + z * z / n;
        let centre = (p + z * z / (2.0 * n)) / denom;
        let half = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / denom;
        ((centre - half).max(0.0), (centre + half).min(1.0))
    }

    /// `"4 of 263: 1.5% (0.6–3.8%)"`, the bracket being the 95% Wilson
    /// interval; `"no cases"` when `n` is 0.
    pub fn rate(k: usize, n: usize) -> String {
        if n == 0 {
            return "no cases".into();
        }
        let (lo, hi) = wilson(k, n);
        format!(
            "{k} of {n}: {:.1}% ({:.1}–{:.1}%)",
            100.0 * k as f64 / n as f64,
            100.0 * lo,
            100.0 * hi
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn wilson_matches_known_values() {
            let pct = |(lo, hi): (f64, f64)| ((lo * 1000.0).round(), (hi * 1000.0).round());
            assert_eq!(pct(wilson(106, 263)), (346.0, 463.0));
            assert_eq!(pct(wilson(3, 399)), (3.0, 22.0));
            assert_eq!(pct(wilson(0, 399)), (0.0, 10.0));
        }

        #[test]
        fn rate_formats_counts_and_interval() {
            assert_eq!(rate(4, 263), "4 of 263: 1.5% (0.6–3.8%)");
            assert_eq!(rate(0, 0), "no cases");
        }
    }
}
