# Testing Statistical Software

## The impossible unit test: The Big Problem

Suppose we have a function `generate_normal_data(mean, variance, sample_count)` that is supposed to generate `sample_count` number of samples from a [normal (Gaussian) distribution](https://en.wikipedia.org/wiki/Normal_distribution) with the given `mean` and `variance`. How do we write unit tests for this function?

Let's adopt the point of view of a senior software engineer. She might think,

> "Ahah, this is exactly what Statistics 101 in college was about! We've known the answer to this question for well over a century. Just apply one (or maybe several) of the classic tests of normality from our favorite Stats 101 textbook."

To start she whips up an implementation of, say, the classic [Pearson Chi-square test](https://en.wikipedia.org/wiki/Pearson%27s_chi-squared_test) as a helper function:

```rust
// The function we are testing
pub fn generate_normal_data(
	mean        : f64,  
	variance    : f64,  
	sample_count: usize
) -> Vec<f64> {
	// ...
}

// A convenience struct to hold the result of the Pearson Chi-squared test
pub struct ChiSquaredResult {
    pub statistic         : f64,
    pub p_value           : f64,
    pub degrees_of_freedom: usize,
}

/// Perform a Pearson chi-square goodness-of-fit test for the hypothesis:  
///     H0: data ~ Normal(mean, variance),
/// for the true population mean and variance. (Mean and variance are not
/// estimated for this test.)
///  
/// Binning is optionally automatic, defaulting to sqrt(len(data)) equal-
/// probability bins if no bin count is supplied.
///
/// Recall that the p-value is the likelihood we would see this data if the null-hypothesis
/// is true. A p-value close to 0 (small) is strong evidence to reject the null-hypothesis,
/// that is, strong evidence that the data was not drawn from the given distribution.
///
/// Returns:  
/// - chi-square statistic  
/// - p-value  (p∈(0,1))
/// - degrees of freedom (#bins - 1, since mean/variance are NOT estimated)  
pub fn pearson_chi_squared_normal(
	data     : &[f64],
	mean     : f64,
	variance : f64,
	bin_count: Option<usize>,
) -> Result<ChiSquaredResult, &'static str> {...}
```

Then she starts writing a simple unit test:

```rust
#[test]  
fn test_pearson_chi_squared_normal() {  
    let xs = generate_normal_data(0.0, 1.0, 2000);  
    let result = pearson_chi_squared_normal(&xs, 0.0, 1.0, None).unwrap();  
	// Wait... what should we test the p-value against?  
    assert!(result.p_value > 0.05);  
}
```

But immediately she has a problem—actually, several problems:

- What is an appropriate value to test the p-value against, the *significance level*, often represented by $\alpha$?
- Should we repeat this same test multiple times, and if so, how many times?

And then it occurs to her: The biggest problem with this unit test is that if the algorithms are implemented perfectly—if there are zero bugs—we should expect this test to fail 5% of the time! Or more precisely, if the $\text{significance} = \alpha$, we expect the test to fail at a rate of $\alpha$.

This is not what we want for a unit test.

## Two Solutions to the Big Problem

### Solution 1: Statistical Sophistication
Our first solution is to observe that she is testing the wrong thing. What she wants to test is:

- `generate_normal_data(mean, variance, sample_count)` generates data sampled from a normal distribution with the given `mean` and `variance`,

but what her unit test actually tests is,

- a single result of a call to `generate_normal_data(mean, variance, sample_count)` passes a statistical goodness-of-fit test.

These are two very different things. The first is a statement about the *distribution* of all results from `generate_normal_data`; the second inspects only a single result. In fact, we know from freshman Stats 101 that a correctly implemented `generate_normal_data` *must* fail the goodness-of-fit test at a rate of $\alpha$ (the significance).

She recalls from Stats 101 that if `generate_normal_data` is implemented correctly then the p-values should be distributed uniformly on the interval (0, 1). So a reasonable test is to collect a sampling of p-values and apply a goodness-of-fit test to them. She refactors her helper to take a generic distribution and uses it to implement Pearson's $\chi^2$ goodness-of-fit tests for both normal and uniform distributions.

```rust
/// Perform a Pearson chi-square goodness-of-fit test for a general 
/// continuous distribution.  
///  
/// Given data and a theoretical distribution, test the hypothesis:  
///     H0: data was drawn from the specified distribution
pub fn pearson_chi_squared<Dist: ContinuousCDF<f64, f64>>(  
    data            : &[f64],  
    distribution    : &Dist,  
    bin_count       : Option<usize>,  
    params_estimated: usize,  
) -> Result<ChiSquaredResult, &'static str>{
	/// Generic implementation ...
}

/// Perform a Pearson chi-square goodness-of-fit test for the hypothesis:  
///     H0: data ~ Uniform(a, b)
pub fn pearson_chi_squared_uniformity(  
    data     : &[f64],  
    a        : f64,  
    b        : f64,  
    bin_count: Option<usize>,  
) -> Result<ChiSquaredResult, &'static str> { ... }

/// Perform a Pearson chi-square goodness-of-fit test for the hypothesis:  
///     H0: data ~ Normal(mean, variance),  
/// for the true population mean and variance. (Mean and variance are not  
/// estimated for this test.)
pub fn pearson_chi_squared_normal(  
    data     : &[f64],  
    mean     : f64,  
    variance : f64,  
    bin_count: Option<usize>,  
) -> Result<ChiSquaredResult, &'static str> { ... }
```

Then she rewrites her unit test:

```rust
#[test]  
fn test_generate_normal_data() {  
    const NUM_TRIALS: usize = 100;  
    const NUM_BINS: usize = 10;  
  
    // Collect p-values from multiple independent trials  
    let mut p_values = Vec::with_capacity(NUM_TRIALS);  
  
    for _ in 0..NUM_TRIALS {  
        let xs = generate_normal_data(0.0, 1.0, 2000);  
        let result = pearson_chi_squared_normal(&xs, 0.0, 1.0, Some(NUM_BINS)).unwrap();  
        p_values.push(result.p_value);  
    }  
  
    // Test if p-values are uniformly distributed using chi-squared test  
    let chi_sq_result = pearson_chi_squared_uniformity(&p_values, 0.0, 1.0, Some(NUM_BINS)).unwrap();  
  
    // At alpha=0.05, we reject if p-value is too small  
    assert!(
        chi_sq_result.p_value > 0.05,  
        "P-values are not uniformly distributed by a Pearson Chi-squared test: {}",  
        chi_sq_result  
    );  
}
```

Now the test actually *relies* on the fact that `generate_normal_data` will occasionally produce data that fails a goodness-of-fit test by pure chance. 

### The Unsolved Problem

But... won't this new test _also_ fail at a rate of $\alpha = 0.05$? Yep. We are at least testing the correct thing in this test, but we've traded one probabilistically failing test for another. In fact, we expect to run this test loads of times, repeatedly during development, and in CI, say, for every PR. The chances we see a *spurious* failure is $1 - (1 - \alpha)^k$ where $k$ is the number of times we run this test. 

Actually, it's far worse than that! This is just one unit test. We should test `generate_normal_data(mean, variance, sample_count)` over a reasonably wide range of input parameters. And if we rely on the mathematical integrity of this function, we should probably implement several other statistical tests checking the distribution of the function's output beyond Pearson $\chi^2$. If we use the same $\alpha$ for all of these unit tests, we should count all of them in our $k$, and the formula  $1 - (1 - \alpha)^k$  converges to 1 *very quickly*. Even if we try to be very conservative with the value of $\alpha$, it doesn't take long before test failures are all but guaranteed every time we run our test suite. 

### Solution 2: Deterministic Randomness

The unsolved problem of the previous section is this: The outcome of our unit test is still *probabilistic*, and repeating the test *compounds our chances of getting a spurious failure.*

The solution is to make the tests deterministic by using a pseudorandom number generator with a hard coded random seed. Using a constant random seed in our unit tests makes them completely deterministic. Every time we run the test, whether locally during development or in our CI pipelines, the random number generator will generate the *same* sequence of random numbers, and the outcome of our statistical tests will be identical every single time.

## The Possible Unit Test

The strategies of the previous section do not eliminate the mathematical fact that these statistical tests result in a "failure" an $\alpha$ proportion of the time, but it does give you control of what is meant by "$\alpha$ proportion of the time." 

Only commit unit tests that pass deterministically. 

If you write a unit test that fails, run the test again with several different random seeds until you are confidence that the failure really was a statistical fluke—or better, expand the test itself to be more statistically thorough.

But isn't it true that a test might _pass_ by pure chance even though it "should" fail? Yes. You manage this possibility in two ways:
1. choosing a stringent value of $\alpha$, and
2. having more than a single test.
