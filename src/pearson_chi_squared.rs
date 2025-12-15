use std::fmt::{Display, Formatter};
use statrs::distribution::{ChiSquared, ContinuousCDF, Normal, Uniform};

#[derive(Debug, Clone)]
pub struct ChiSquaredResult {
  pub statistic: f64,
  pub p_value: f64,
  #[allow(unused)]
  pub degrees_of_freedom: usize,
}

impl Display for ChiSquaredResult {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    write!(f, "χ²: {}, p: {}, df: {}", self.statistic, self.p_value, self.degrees_of_freedom)
  }
}

/// Perform a Pearson chi-square goodness-of-fit test for a general continuous distribution.
///
/// Given data and a theoretical distribution, test the hypothesis:
///     H0: data was drawn from the specified distribution
///
/// The test uses equal-probability bins, computed using the inverse CDF (quantile function)
/// of the distribution.
///
/// Binning is optionally automatic, defaulting to sqrt(len(data))
/// equal-probability bins if no bin count is supplied.
///
/// A p-value close to 0 (small) is strong evidence to reject the null-hypothesis,
/// that is, strong evidence that the data was not drawn from the given distribution. A
/// larger p-value is weaker evidence, with p-values close to 1 being almost no evidence.
///
/// Parameters:
/// - data: The observed sample data
/// - dist: The theoretical distribution (must implement `ContinuousCDF<f64, f64>`)
/// - bin_count: Number of bins to use (default: `sqrt(len(data))`)
/// - params_estimated: Number of parameters estimated from the data (affects degrees of freedom)
///
/// Returns:
/// - chi-square statistic
/// - p-value ( p ∈ (0,1) )
/// - degrees of freedom (#bins - 1 - params_estimated)
pub fn pearson_chi_squared<Dist: ContinuousCDF<f64, f64>>(
  data            : &[f64],
  distribution    : &Dist,
  bin_count       : Option<usize>,
  params_estimated: usize,
) -> Result<ChiSquaredResult, &'static str> {
  let n = data.len();
  if n < 5 {
    return Err("Sample size too small for chi-square test");
  }

  // ------------------------------------------------------------------
  // 1. Choose number of bins. Default = floor(sqrt(n)).
  // ------------------------------------------------------------------
  let k = bin_count.unwrap_or_else(|| (n as f64).sqrt().floor() as usize);
  if k < 3 {
    return Err("Too few bins; sample size too small");
  }

  // ------------------------------------------------------------------
  // 2. Compute equal-probability bin boundaries using inverse CDF
  // ------------------------------------------------------------------
  let mut boundaries = Vec::with_capacity(k + 1);
  for i in 0..=k {
    let p = i as f64 / k as f64;
    let q = distribution.inverse_cdf(p);
    boundaries.push(q);
  }

  // ------------------------------------------------------------------
  // 3. Count observed frequencies per bin
  // ------------------------------------------------------------------
  let mut observed = vec![0usize; k];

  'outer: for &x in data {
    for i in 0..k {
      if x >= boundaries[i] && x < boundaries[i + 1] {
        observed[i] += 1;
        continue 'outer;
      }
    }
    // Edge case: last boundary includes max value
    if boundaries[k] == x {
      observed[k - 1] += 1;
    }
  }

  // ------------------------------------------------------------------
  // 4. Compute expected frequencies. By construction, each bin has
  //    equal probability 1/k, so:
  //       expected_i = n / k
  // ------------------------------------------------------------------
  let expected_per_bin = n as f64 / k as f64;
  let mut chi_sq = 0.0;

  for &obs in &observed {
    let o = obs as f64;
    let e = expected_per_bin;

    if e < 5.0 {
      return Err("Expected frequency < 5; binning rule must be adjusted");
    }

    chi_sq += (o - e).powi(2) / e;
  }

  // ------------------------------------------------------------------
  // 5. Degrees of freedom:
  //       df = k - 1 - params_estimated
  // ------------------------------------------------------------------
  if params_estimated >= k {
    return Err("Cannot estimate more parameters than bins - 1");
  }

  let df = k - 1 - params_estimated;

  if df < 1 {
    return Err("Insufficient degrees of freedom");
  }

  // ------------------------------------------------------------------
  // 6. Compute p-value using chi-square distribution
  // ------------------------------------------------------------------
  let chi_dist = ChiSquared::new(df as f64).map_err(|_| "Invalid df")?;
  let p_val = chi_dist.sf(chi_sq);

  Ok(ChiSquaredResult {
    statistic: chi_sq,
    p_value: p_val,
    degrees_of_freedom: df,
  })
}

/// Perform a Pearson chi-square goodness-of-fit test for the hypothesis:
///     H0: data ~ Uniform(a, b)
///
/// Binning is optionally automatic, defaulting to `sqrt(len(data))`
/// equal-probability bins if no bin count is supplied.
///
/// A p-value close to 0 (small) is strong evidence to reject the null-hypothesis,
/// that is, strong evidence that the data was not drawn from the given distribution. A
/// larger p-value is weaker evidence, with p-values close to 1 being almost no evidence.
///
/// Returns:
/// - chi-square statistic
/// - p-value ( p ∈ (0,1) )
/// - degrees of freedom (#bins - 1)
pub fn pearson_chi_squared_uniformity(
  data     : &[f64],
  a        : f64,
  b        : f64,
  bin_count: Option<usize>,
) -> Result<ChiSquaredResult, &'static str> {
  if a >= b {
    return Err("Invalid uniform interval: a must be < b");
  }

  let dist = Uniform::new(a, b).map_err(|_| "Invalid uniform parameters")?;

  // No parameters estimated (uniform distribution is fixed)
  pearson_chi_squared(data, &dist, bin_count, 0)
}

/// Perform a Pearson chi-square goodness-of-fit test for the hypothesis:
///     H0: data ~ Normal(mean, variance),
/// for the true population mean and variance. (Mean and variance are not
/// estimated for this test.)
///
/// Binning is optionally automatic, defaulting to sqrt(len(data)) equal-
/// probability bins if no bin count is supplied.
///
/// A p-value close to 0 (small) is strong evidence to reject the null-hypothesis,
/// that is, strong evidence that the data was not drawn from the given distribution. A
/// larger p-value is weaker evidence, with p-values close to 1 being almost no evidence.
///
/// Returns:
/// - chi-square statistic
/// - p-value  ( p ∈ (0,1) )
/// - degrees of freedom (#bins - 1, since mean/variance are not estimated)
pub fn pearson_chi_squared_normal(
  data     : &[f64],
  mean     : f64,
  variance : f64,
  bin_count: Option<usize>,
) -> Result<ChiSquaredResult, &'static str> {
  let std_dev = variance.sqrt();
  let dist = Normal::new(mean, std_dev).map_err(|_| "Invalid normal parameters")?;

  // No parameters estimated (mean and variance are fixed)
  pearson_chi_squared(data, &dist, bin_count, 0)
}
