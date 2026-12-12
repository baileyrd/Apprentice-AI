//! Judging results across seeds: paired typical changes, shares and levels,
//! each with a 90% interval and a three-way verdict.
//!
//! A rule's mark is met only when the whole interval clears it, missed when
//! the whole interval falls short, and unclear otherwise. Pure; no I/O.

use std::collections::BTreeMap;
use std::fmt;

/// Standard normal quantile for a two-sided 90% interval.
const Z90: f64 = 1.645;

/// Why a set of per-seed values cannot be judged.
#[derive(Debug, Clone, PartialEq)]
pub enum JudgeError {
    /// Fewer than two seeds: no spread to judge from.
    TooFew(usize),
    /// Baseline and change cover different numbers of seeds.
    Unpaired { base: usize, test: usize },
    /// A count below zero or not a number.
    NotACount(f64),
}

impl fmt::Display for JudgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFew(n) => write!(f, "{n} seeds; need at least 2"),
            Self::Unpaired { base, test } => {
                write!(f, "{base} baseline seeds against {test} changed ones")
            }
            Self::NotACount(x) => write!(f, "{x} is not a count"),
        }
    }
}

impl std::error::Error for JudgeError {}

/// Whether a mark is met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Met,
    Missed,
    Unclear,
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Met => "met",
            Self::Missed => "missed",
            Self::Unclear => "unclear",
        })
    }
}

/// An estimate and its 90% interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub lo: f64,
    pub mid: f64,
    pub hi: f64,
}

impl Interval {
    /// Typical change from `base` to `test`, paired seed by seed: the
    /// geometric mean of `(test + 1) / (base + 1)`, minus 1.
    pub fn change(base: &[f64], test: &[f64]) -> Result<Self, JudgeError> {
        if base.len() != test.len() {
            return Err(JudgeError::Unpaired {
                base: base.len(),
                test: test.len(),
            });
        }
        let logs = base
            .iter()
            .zip(test)
            .map(|(&b, &t)| Ok(((count(t)? + 1.0) / (count(b)? + 1.0)).ln()))
            .collect::<Result<Vec<f64>, JudgeError>>()?;
        let (mean, se) = mean_and_error(&logs)?;
        let back = |x: f64| x.exp() - 1.0;
        Ok(Self {
            lo: back(mean - Z90 * se),
            mid: back(mean),
            hi: back(mean + Z90 * se),
        })
    }

    /// Share of `hits` in `n` seeds, with a Wilson interval.
    pub fn share(hits: usize, n: usize) -> Result<Self, JudgeError> {
        if n < 2 {
            return Err(JudgeError::TooFew(n));
        }
        let (n, p) = (n as f64, hits.min(n) as f64 / n as f64);
        let z2 = Z90 * Z90;
        let centre = (p + z2 / (2.0 * n)) / (1.0 + z2 / n);
        let half = Z90 / (1.0 + z2 / n) * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt();
        Ok(Self {
            lo: (centre - half).max(0.0),
            mid: p,
            hi: (centre + half).min(1.0),
        })
    }

    /// Mean of `xs`, with a 90% normal interval.
    pub fn mean(xs: &[f64]) -> Result<Self, JudgeError> {
        let (mean, se) = mean_and_error(xs)?;
        Ok(Self {
            lo: mean - Z90 * se,
            mid: mean,
            hi: mean + Z90 * se,
        })
    }

    /// Median of `xs`, with the distribution-free interval between the
    /// order statistics that cover it 90% of the time.
    pub fn median(xs: &[f64]) -> Result<Self, JudgeError> {
        let n = xs.len();
        if n < 2 {
            return Err(JudgeError::TooFew(n));
        }
        let mut xs = xs.to_vec();
        xs.sort_by(f64::total_cmp);
        let mid = if n % 2 == 1 {
            xs[n / 2]
        } else {
            (xs[n / 2 - 1] + xs[n / 2]) / 2.0
        };
        let nf = n as f64;
        let k = ((nf - Z90 * nf.sqrt()) / 2.0).floor().max(0.0) as usize;
        Ok(Self {
            lo: xs[k],
            mid,
            hi: xs[n - 1 - k],
        })
    }

    /// Whether the estimate is at most `mark`.
    pub fn at_most(&self, mark: f64) -> Verdict {
        match () {
            _ if self.hi <= mark => Verdict::Met,
            _ if self.lo > mark => Verdict::Missed,
            _ => Verdict::Unclear,
        }
    }

    /// Whether the estimate is at least `mark`.
    pub fn at_least(&self, mark: f64) -> Verdict {
        match () {
            _ if self.lo >= mark => Verdict::Met,
            _ if self.hi < mark => Verdict::Missed,
            _ => Verdict::Unclear,
        }
    }

    /// Width of the interval, high end minus low end.
    pub fn width(&self) -> f64 {
        self.hi - self.lo
    }
}

fn count(x: f64) -> Result<f64, JudgeError> {
    if x.is_nan() || x < 0.0 {
        return Err(JudgeError::NotACount(x));
    }
    Ok(x)
}

/// Mean and standard error of the mean.
fn mean_and_error(xs: &[f64]) -> Result<(f64, f64), JudgeError> {
    let n = xs.len();
    if n < 2 {
        return Err(JudgeError::TooFew(n));
    }
    let nf = n as f64;
    let mean = xs.iter().sum::<f64>() / nf;
    let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (nf - 1.0);
    Ok((mean, (var / nf).sqrt()))
}

/// Seeds from comma-separated inclusive ranges (`1901-2000,2201-2300`) or
/// single seeds; ranges must be non-empty and the seeds distinct. Used by
/// bins that judge on a fresh block split into ranges (D67, D71).
pub fn seed_list(text: &str) -> Result<Vec<u64>, String> {
    let mut seeds = Vec::new();
    for part in text.split(',') {
        let (lo, hi) = part.split_once('-').unwrap_or((part, part));
        let lo: u64 = lo
            .trim()
            .parse()
            .map_err(|_| format!("bad seed range: {part}"))?;
        let hi: u64 = hi
            .trim()
            .parse()
            .map_err(|_| format!("bad seed range: {part}"))?;
        if lo > hi {
            return Err(format!("empty seed range: {part}"));
        }
        seeds.extend(lo..=hi);
    }
    let mut sorted = seeds.clone();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.len() != seeds.len() {
        return Err(format!("seed ranges overlap: {text}"));
    }
    Ok(seeds)
}

/// One seed's finite metrics under each named setting.
pub type ShardRow = (u64, Vec<Vec<f64>>);

/// Rows from shard CSV texts, strictly (the rule `bin prior --merge` and any
/// later shard report share): the exact `header`, one line per seed and
/// setting in `names`, `width` finite metrics per line, and, with `expect`,
/// exactly the seeds FROM..=TO. A short, duplicated or garbled shard set is
/// an error, never a quiet report.
pub fn parse_shards(
    texts: &[String],
    header: &str,
    names: &[&str],
    width: usize,
    expect: Option<(u64, u64)>,
) -> Result<Vec<ShardRow>, String> {
    let mut rows: BTreeMap<u64, Vec<Option<Vec<f64>>>> = BTreeMap::new();
    for text in texts {
        let mut lines = text.lines();
        if lines.next() != Some(header) {
            return Err("shard header is not the expected header".into());
        }
        for line in lines {
            let mut f = line.split(',');
            let mut next = || f.next().ok_or_else(|| format!("short row: {line}"));
            let seed: u64 = next()?.parse().map_err(|_| format!("bad seed: {line}"))?;
            let name = next()?;
            let arm = names
                .iter()
                .position(|n| *n == name)
                .ok_or_else(|| format!("unknown setting: {line}"))?;
            let mut vals = Vec::with_capacity(width);
            for _ in 0..width {
                let v: f64 = next()?.parse().map_err(|_| format!("bad number: {line}"))?;
                if !v.is_finite() {
                    return Err(format!("not finite: {line}"));
                }
                vals.push(v);
            }
            if f.next().is_some() {
                return Err(format!("extra columns: {line}"));
            }
            let slot = &mut rows.entry(seed).or_insert_with(|| vec![None; names.len()])[arm];
            if slot.replace(vals).is_some() {
                return Err(format!("seed {seed} setting {name} appears twice"));
            }
        }
    }
    if let Some((lo, hi)) = expect {
        let seeds: Vec<u64> = rows.keys().copied().collect();
        if seeds != (lo..=hi).collect::<Vec<_>>() {
            return Err(format!(
                "seeds are not exactly {lo}-{hi} ({} found)",
                seeds.len()
            ));
        }
    }
    rows.into_iter()
        .map(|(seed, arms)| {
            let arms: Option<Vec<Vec<f64>>> = arms.into_iter().collect();
            arms.map(|a| (seed, a))
                .ok_or(format!("seed {seed} lacks a setting"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mean_carries_a_normal_interval() {
        let i = Interval::mean(&[1.0, 2.0, 3.0]).expect("judged");
        assert_eq!(i.mid, 2.0);
        let half = Z90 * (1.0_f64 / 3.0).sqrt();
        assert!((i.hi - 2.0 - half).abs() < 1e-12 && (2.0 - i.lo - half).abs() < 1e-12);
        assert_eq!(Interval::mean(&[1.0]), Err(JudgeError::TooFew(1)));
    }

    #[test]
    fn halving_every_seed_is_a_sure_half() {
        let base = [9.0, 19.0, 39.0];
        let test = [4.0, 9.0, 19.0];
        let i = Interval::change(&base, &test).unwrap();
        assert!((i.mid + 0.5).abs() < 1e-12);
        assert!(i.width() < 1e-12);
        assert_eq!(i.at_most(-0.25), Verdict::Met);
        assert_eq!(i.at_most(-0.6), Verdict::Missed);
    }

    #[test]
    fn disagreeing_seeds_are_unclear() {
        let base = [10.0, 10.0, 10.0, 10.0];
        let test = [2.0, 40.0, 3.0, 30.0];
        let i = Interval::change(&base, &test).unwrap();
        assert!(i.lo < -0.15 && i.hi > 0.0);
        assert_eq!(i.at_most(-0.15), Verdict::Unclear);
    }

    #[test]
    fn zeros_compare_through_the_plus_one() {
        let i = Interval::change(&[0.0, 0.0], &[1.0, 1.0]).unwrap();
        assert!((i.mid - 1.0).abs() < 1e-12);
    }

    #[test]
    fn change_rejects_bad_input() {
        assert_eq!(Interval::change(&[1.0], &[1.0]), Err(JudgeError::TooFew(1)));
        assert_eq!(
            Interval::change(&[1.0, 2.0], &[1.0]),
            Err(JudgeError::Unpaired { base: 2, test: 1 })
        );
        assert_eq!(
            Interval::change(&[1.0, -1.0], &[1.0, 1.0]),
            Err(JudgeError::NotACount(-1.0))
        );
    }

    #[test]
    fn share_interval_holds_the_share_and_stays_in_bounds() {
        let all = Interval::share(10, 10).unwrap();
        assert_eq!(all.mid, 1.0);
        assert_eq!(all.hi, 1.0);
        assert!(all.lo > 0.7 && all.lo < 0.9);
        let some = Interval::share(70, 100).unwrap();
        assert!(some.lo < 0.7 && some.hi > 0.7);
        assert_eq!(some.at_least(0.9), Verdict::Missed);
        assert_eq!(some.at_least(0.5), Verdict::Met);
    }

    #[test]
    fn median_interval_brackets_the_median() {
        let xs: Vec<f64> = (0..100).map(f64::from).collect();
        let m = Interval::median(&xs).unwrap();
        assert_eq!(m.mid, 49.5);
        assert!(m.lo < 49.5 && m.hi > 49.5);
        assert!(m.lo >= 39.0 && m.hi <= 60.0);
        assert_eq!(m.at_most(70.0), Verdict::Met);
        assert_eq!(m.at_most(30.0), Verdict::Missed);
        assert_eq!(Interval::median(&[1.0]), Err(JudgeError::TooFew(1)));
    }

    #[test]
    fn seed_list_joins_ranges_and_singles() {
        assert_eq!(seed_list("3-5,9").unwrap(), vec![3, 4, 5, 9]);
        assert_eq!(seed_list("1901-2000,2201-2300").unwrap().len(), 200);
    }

    #[test]
    fn seed_list_rejects_bad_empty_and_overlapping_ranges() {
        assert!(seed_list("x-3").is_err());
        assert!(seed_list("5-3").is_err());
        assert!(seed_list("1-5,4-8").is_err());
        assert!(seed_list("").is_err());
    }

    fn shard(seeds: std::ops::RangeInclusive<u64>) -> String {
        let mut t = String::from("seed,setting,x,y\n");
        for s in seeds {
            for n in ["N", "P"] {
                t.push_str(&format!("{s},{n},1.5,2\n"));
            }
        }
        t
    }

    fn parse(texts: &[String], expect: Option<(u64, u64)>) -> Result<Vec<ShardRow>, String> {
        parse_shards(texts, "seed,setting,x,y", &["N", "P"], 2, expect)
    }

    #[test]
    fn shards_merge_when_exactly_the_planned_seeds() {
        let rows = parse(&[shard(1..=2), shard(3..=4)], Some((1, 4))).expect("valid");
        assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert_eq!(rows[0].1, vec![vec![1.5, 2.0], vec![1.5, 2.0]]);
    }

    #[test]
    fn a_missing_shard_or_unexpected_seed_is_refused() {
        assert!(parse(&[shard(1..=2)], Some((1, 4))).is_err());
        assert!(parse(&[shard(1..=2), shard(3..=5)], Some((1, 4))).is_err());
        assert!(parse(&[shard(1..=2), shard(2..=3)], None).is_err());
    }

    #[test]
    fn bad_headers_rows_and_numbers_are_refused() {
        let ok = shard(1..=1);
        assert!(parse(&[ok.replacen("x", "z", 1)], None).is_err());
        assert!(parse(&[ok.replace("1.5", "NaN")], None).is_err());
        assert!(parse(&[ok.replace("1.5,2", "inf,2")], None).is_err());
        assert!(parse(&[ok.replace("1.5,2\n", "1.5\n")], None).is_err());
        assert!(parse(&[ok.replace("1.5,2\n", "1.5,2,3\n")], None).is_err());
        assert!(parse(&[ok.replacen("N", "Q", 1)], None).is_err());
        // One arm only for a seed.
        let half: String = ok.lines().take(2).map(|l| format!("{l}\n")).collect();
        assert!(parse(&[half], None).is_err());
    }
}
