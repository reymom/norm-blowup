mod element;
mod folding;

use element::ElementLength;
use folding::{FoldingConfig, run_experiment};

fn main() {
    let bases: &[i32] = &[4, 8, 16];

    let configs = vec![
        // Mild growth: s' = s + t
        FoldingConfig {
            length: ElementLength::N64,
            bound: 1,
            alpha: 1,
            beta: 1,
            num_folds: 10,
            num_trials: 200,
            decomp_bases: bases,
        },
        // Aggressive growth: s' = 2*s + 3*t
        FoldingConfig {
            length: ElementLength::N64,
            bound: 1,
            alpha: 2,
            beta: 3,
            num_folds: 10,
            num_trials: 200,
            decomp_bases: bases,
        },
    ];

    for cfg in configs {
        let stats = run_experiment(cfg).expect("experiment failed");

        let bases_str = cfg
            .decomp_bases
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(",");

        let decomp_cols_header = cfg
            .decomp_bases
            .iter()
            .map(|b| format!("avg_decomp_linf_b{}", b))
            .collect::<Vec<_>>()
            .join(", ");

        println!(
            "# Folding experiment: n = {}, bound = {}, alpha = {}, beta = {}, folds = {}, trials = {}, bases = [{}]",
            cfg.length.length(),
            cfg.bound,
            cfg.alpha,
            cfg.beta,
            cfg.num_folds,
            cfg.num_trials,
            bases_str,
        );
        println!(
            "# step, avg_l2, avg_linf, avg_exceeding_coeffs, {}",
            decomp_cols_header
        );

        for s in stats {
            // s.avg_decomp_linf has same order as cfg.decomp_bases
            let decomp_values = s
                .avg_decomp_linf
                .iter()
                .map(|v| format!("{:>8.2}", v))
                .collect::<Vec<_>>()
                .join(", ");

            println!(
                "{:>2}, {:>12.4}, {:>8.2}, {:>8.2}, {}",
                s.step, s.avg_l2, s.avg_linf, s.avg_exceeding, decomp_values
            );
        }

        println!();
    }
}
