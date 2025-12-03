use crate::element::{
    Element, ElementLength, ElementParams, count_exceeding, decompose_element,
    generate_small_element, l2_norm, linf_norm,
};
use anyhow::Result;

/// Configuration for a folding experiment.
#[derive(Clone, Copy)]
pub struct FoldingConfig {
    pub length: ElementLength,
    pub bound: i32,
    pub alpha: i32,
    pub beta: i32,
    pub num_folds: usize,
    pub num_trials: usize,
    pub decomp_bases: &'static [i32],
}

/// Aggregated stats per folding step (averaged over trials).
pub struct FoldStats {
    pub step: usize,
    pub avg_l2: f64,
    pub avg_linf: f64,
    pub avg_exceeding: f64,
    /// One digit-L∞ per base, same order as `decomp_bases`.
    pub avg_decomp_linf: Vec<f64>,
}

/// Run a chained-folding experiment:
///
/// For each trial:
///   - Sample s0, t from small distribution.
///   - For step k = 0..num_folds:
///       - record norms & digit norms for s_k.
///       - if k < num_folds, set s_{k+1} = alpha*s_k + beta*t.
pub fn run_experiment(cfg: FoldingConfig) -> Result<Vec<FoldStats>> {
    let n_steps = cfg.num_folds + 1; // include step 0
    let nbases = cfg.decomp_bases.len();

    let mut sum_l2 = vec![0.0f64; n_steps];
    let mut sum_linf = vec![0.0f64; n_steps];
    let mut sum_exceed = vec![0.0f64; n_steps];
    let mut sum_decomp_linf = vec![vec![0.0f64; n_steps]; nbases];

    for _trial in 0..cfg.num_trials {
        let params = ElementParams {
            n: cfg.length,
            bound: cfg.bound,
        };

        let mut s: Element = generate_small_element(params)?;
        let t: Element = generate_small_element(params)?;

        for step in 0..n_steps {
            accumulate_step_stats(
                step,
                &s,
                cfg.bound,
                cfg.decomp_bases,
                &mut sum_l2,
                &mut sum_linf,
                &mut sum_exceed,
                &mut sum_decomp_linf,
            );

            if step < cfg.num_folds {
                s = crate::element::linear_combination(&s, &t, cfg.alpha, cfg.beta)?;
            }
        }
    }

    let trials = cfg.num_trials as f64;
    let mut stats = Vec::with_capacity(n_steps);

    for step in 0..n_steps {
        let mut avg_decomp = Vec::with_capacity(nbases);
        for bi in 0..nbases {
            avg_decomp.push(sum_decomp_linf[bi][step] / trials);
        }

        stats.push(FoldStats {
            step,
            avg_l2: sum_l2[step] / trials,
            avg_linf: sum_linf[step] / trials,
            avg_exceeding: sum_exceed[step] / trials,
            avg_decomp_linf: avg_decomp,
        });
    }

    Ok(stats)
}

fn accumulate_step_stats(
    step_idx: usize,
    v: &Element,
    bound: i32,
    decomp_bases: &[i32],
    sum_l2: &mut [f64],
    sum_linf: &mut [f64],
    sum_exceed: &mut [f64],
    sum_decomp_linf: &mut [Vec<f64>],
) {
    let l2 = l2_norm(v);
    let linf = linf_norm(v);
    let exceeding = count_exceeding(v, bound) as f64;

    sum_l2[step_idx] += l2;
    sum_linf[step_idx] += linf as f64;
    sum_exceed[step_idx] += exceeding;

    for (bi, &base) in decomp_bases.iter().enumerate() {
        let digits = decompose_element(v, base);
        let d_linf = linf_norm(&digits);
        sum_decomp_linf[bi][step_idx] += d_linf as f64;
    }
}
