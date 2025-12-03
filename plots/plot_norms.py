import re
import sys
from pathlib import Path

import matplotlib.pyplot as plt

DATA_FILE = Path(__file__).parent / "data.txt"

def parse_experiments(text: str):
    """
    Parse blocks like:

    # Folding experiment: n = 64, bound = 1, alpha = 2, beta = 3, folds = 10, trials = 200, bases = [4,8,16]
    # step, avg_l2, avg_linf, avg_exceeding_coeffs, avg_decomp_linf_b4, ...
    0, ...
    """

    experiments = []
    current = None

    header_re = re.compile(
        r"# Folding experiment: n = (?P<n>\d+), bound = (?P<bound>-?\d+), "
        r"alpha = (?P<alpha>-?\d+), beta = (?P<beta>-?\d+), folds = (?P<folds>\d+), "
        r"trials = (?P<trials>\d+), bases = \[(?P<bases>[0-9,\s]+)\]"
    )

    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue

        if line.startswith("# Folding experiment"):
            m = header_re.match(line)
            if not m:
                continue
            if current is not None:
                experiments.append(current)

            bases_raw = m.group("bases")
            bases = [int(b.strip()) for b in bases_raw.split(",") if b.strip()]

            current = {
                "meta": {
                    "n": int(m.group("n")),
                    "bound": int(m.group("bound")),
                    "alpha": int(m.group("alpha")),
                    "beta": int(m.group("beta")),
                    "folds": int(m.group("folds")),
                    "trials": int(m.group("trials")),
                    "bases": bases,
                },
                "rows": [],
            }

        elif line.startswith("#"):
            continue
        else:
            parts = [p.strip() for p in line.split(",")]
            if len(parts) < 5:
                continue

            step = int(parts[0])
            avg_l2 = float(parts[1])
            avg_linf = float(parts[2])
            avg_exceed = float(parts[3])
            decomp_vals = [float(p) for p in parts[4:]]

            current["rows"].append(
                {
                    "step": step,
                    "avg_l2": avg_l2,
                    "avg_linf": avg_linf,
                    "avg_exceed": avg_exceed,
                    "avg_decomp_linf": decomp_vals,
                }
            )

    if current is not None:
        experiments.append(current)

    return experiments


def main():
    if not DATA_FILE.exists():
        print(f"Data file {DATA_FILE} not found. Run `cargo run > plots/data.txt` first.")
        sys.exit(1)

    text = DATA_FILE.read_text()
    experiments = parse_experiments(text)

    # 1) Coefficient L∞ blowup
    plt.figure()
    for exp in experiments:
        meta = exp["meta"]
        steps = [r["step"] for r in exp["rows"]]
        linf = [r["avg_linf"] for r in exp["rows"]]
        plt.plot(
            steps,
            linf,
            marker="o",
            label=f"α={meta['alpha']}, β={meta['beta']}",
        )

    plt.xlabel("folding step")
    plt.ylabel("L∞(coefficients)")
    plt.title("Naive folding: coefficient L∞ blowup")
    plt.legend()
    plt.grid(True)
    plt.tight_layout()
    plt.savefig("linf_blowup.png")

    # 2) Digit L∞ per base (use the aggressive config for clarity)
    if experiments:
        exp = experiments[-1]  # last one, e.g. alpha=2,beta=3
        meta = exp["meta"]
        bases = meta["bases"]
        steps = [r["step"] for r in exp["rows"]]

        plt.figure()
        for bi, base in enumerate(bases):
            decomp_linf = [r["avg_decomp_linf"][bi] for r in exp["rows"]]
            plt.plot(
                steps,
                decomp_linf,
                marker="o",
                label=f"base={base}",
            )

        plt.xlabel("folding step")
        plt.ylabel("L∞(digits after decomposition)")
        plt.title(f"Toy decomposition: digit L∞ stays small (α={meta['alpha']}, β={meta['beta']})")
        plt.legend()
        plt.grid(True)
        plt.tight_layout()
        plt.savefig("decomp_linf_multibase.png")


if __name__ == "__main__":
    main()
