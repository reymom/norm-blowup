use anyhow::{Result, anyhow};
use rand::Rng;

/// Lattice-style integer vector.
pub type Element = Vec<i32>;

#[derive(Clone, Copy)]
pub enum ElementLength {
    N64,
    N128,
}

impl ElementLength {
    pub fn length(&self) -> usize {
        match self {
            ElementLength::N64 => 64,
            ElementLength::N128 => 128,
        }
    }
}

/// Parameters for generating a "small" integer element.
///
/// - `bound` is the max allowed absolute value |coord| in the initial distribution.
#[derive(Clone, Copy)]
pub struct ElementParams {
    pub n: ElementLength,
    pub bound: i32,
}

/// Generate a "small" integer element with coefficients in [-bound, bound].
pub fn generate_small_element(p: ElementParams) -> Result<Element> {
    if p.bound <= 0 {
        return Err(anyhow!("bound must be positive"));
    }

    let mut rng = rand::rng();
    let len = p.n.length();
    let mut v = Vec::with_capacity(len);

    for _ in 0..len {
        v.push(rng.random_range(-p.bound..=p.bound));
    }

    Ok(v)
}

/// Integer linear combination: s' = alpha * s1 + beta * s2.
pub fn linear_combination(s1: &Element, s2: &Element, alpha: i32, beta: i32) -> Result<Element> {
    if s1.len() != s2.len() {
        return Err(anyhow!("elements have different size"));
    }

    Ok(s1
        .iter()
        .zip(s2)
        .map(|(&a, &b)| alpha * a + beta * b)
        .collect())
}

/// L2 norm as f64, for measuring growth.
pub fn l2_norm(vector: &[i32]) -> f64 {
    let sum_sq: f64 = vector.iter().map(|&x| (x as f64).powi(2)).sum();
    sum_sq.sqrt()
}

/// L∞ norm: max |coord|.
pub fn linf_norm(vector: &[i32]) -> i32 {
    vector.iter().map(|x| x.abs()).max().unwrap_or(0)
}

/// Count how many coordinates exceed the bound B.
pub fn count_exceeding(vector: &[i32], bound: i32) -> usize {
    vector.iter().filter(|&&x| x.abs() > bound).count()
}

// Decompose a single coefficient into signed base-B digits with |digit| <= base/2.
pub fn decompose_coeff(mut c: i32, base: i32) -> Vec<i32> {
    assert!(base >= 2);
    let mut digits = Vec::new();

    while c != 0 {
        let mut rem = c.rem_euclid(base);
        if rem > base / 2 {
            rem -= base;
        }
        digits.push(rem);
        c = (c - rem) / base;
    }

    if digits.is_empty() {
        digits.push(0);
    }

    digits
}

/// Decompose an Element coefficient-wise and collect all digits in a flat Vec<i32>.
pub fn decompose_element(e: &Element, base: i32) -> Vec<i32> {
    let mut all_digits = Vec::new();
    for &c in e {
        let digits = decompose_coeff(c, base);
        all_digits.extend(digits);
    }
    all_digits
}
