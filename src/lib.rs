mod pearson_chi_squared;

use rand::{distributions::Distribution, rngs::StdRng, thread_rng, SeedableRng};
use statrs::distribution::{Normal};


// pub fn generate_normal_data(mean: f64, variance: f64, sample_count: usize) -> Vec<f64> {
//     let std_dev = variance.sqrt();
//     let dist    = Normal::new(mean, std_dev).unwrap();
//     let mut rng = thread_rng();
//
//     (0..sample_count).map(|_| dist.sample(&mut rng)).collect()
// }

pub fn generate_normal_data(
    mean        : f64,
    variance    : f64,
    sample_count: usize,
    seed        : Option<u64>,
) -> Vec<f64> {
    let std_dev = variance.sqrt();
    let dist = Normal::new(mean, std_dev).unwrap();

    // Pick RNG based on optional seed
    let mut rng: Box<dyn rand::RngCore> = match seed {
        Some(s) => Box::new(StdRng::seed_from_u64(s)),
        None => Box::new(thread_rng()),
    };

    (0..sample_count).map(|_| dist.sample(&mut rng)).collect()
}



#[cfg(test)]
mod tests {
    use super::*;

    use pearson_chi_squared::*;


    // Tests the data of a single sample.
    #[test]
    fn test_pearson_chi_squared_normal() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let result = pearson_chi_squared_normal(&xs, 0.0, 1.0, None).unwrap();

        assert!(
            result.p_value > 0.05,
            "generate_normal_data produced data that fails normality test: chi_squared={}, p={}",
            result.statistic,
            result.p_value,
        );
    }

    #[test]
    fn test_generate_normal_data() {
        const NUM_TRIALS: usize = 100;
        const NUM_BINS: usize = 10;

        // Collect p-values from multiple independent trials
        let mut p_values = Vec::with_capacity(NUM_TRIALS);

        for _ in 0..NUM_TRIALS {
            let xs = generate_normal_data(0.0, 1.0, 2000, None);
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

    //--- Tests using the `normality` crate ---//

    use normality::{
        anderson_darling, anscombe_glynn, dagostino_k_squared, energy_test, jarque_bera,
        lilliefors, pearson_chi_squared, shapiro_wilk, EnergyTestMethod,
    };

    #[test]
    fn test_shapiro_wilk_detects_normality() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let sw = match shapiro_wilk(xs) {
            Ok(com) => com,
            Err(e) => panic!("{}", e),
        };
        assert!(
            sw.p_value > 0.05,
            "generate_normal_data failed Shapiro-Wilk normality test: W={}, p={}",
            sw.statistic,
            sw.p_value,
        );
    }

    #[test]
    fn test_lilliefors_detects_normality() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let lf = match lilliefors(xs) {
            Ok(com) => com,
            Err(e) => panic!("{}", e),
        };
        assert!(
            lf.p_value > 0.05,
            "generate_normal_data failed Lilliefors normality test: D={}, p={}",
            lf.statistic,
            lf.p_value,
        );
    }

    #[test]
    fn test_anderson_darling_detects_normality() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let ad = match anderson_darling(xs) {
            Ok(com) => com,
            Err(e) => panic!("{}", e),
        };
        assert!(
            ad.p_value > 0.05,
            "generate_normal_data failed Anderson-Darling normality test: A2={}, p={}",
            ad.statistic,
            ad.p_value,
        );
    }

    #[test]
    fn test_jarque_bera_detects_normality() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let jb = match jarque_bera(xs) {
            Ok(com) => com,
            Err(e) => panic!("{}", e),
        };
        assert!(
            jb.p_value > 0.05,
            "generate_normal_data failed Jarque-Bera normality test: JB={}, p={}",
            jb.statistic,
            jb.p_value,
        );
    }

    #[test]
    fn test_pearson_chi_squared_detects_normality() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let pcs = match pearson_chi_squared(xs, None, false) {
            Ok(com) => com,
            Err(e) => panic!("{}", e),
        };
        assert!(
            pcs.p_value > 0.05,
            "generate_normal_data failed Pearson chi-squared normality test: X2={}, p={}",
            pcs.statistic,
            pcs.p_value,
        );
    }

    #[test]
    fn test_dagostino_k_squared_detects_normality() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let dk = match dagostino_k_squared(xs) {
            Ok(com) => com,
            Err(e) => panic!("{}", e),
        };
        assert!(
            dk.p_value > 0.05,
            "generate_normal_data failed D'Agostino K-squared normality test: K2={}, p={}",
            dk.statistic,
            dk.p_value,
        );
    }

    #[test]
    fn test_anscombe_glynn_detects_normality() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let ag = match anscombe_glynn(xs) {
            Ok(com) => com,
            Err(e) => panic!("{}", e),
        };
        assert!(
            ag.p_value > 0.05,
            "generate_normal_data failed Anscombe-Glynn normality test: z={}, p={}",
            ag.statistic,
            ag.p_value,
        );
    }

    #[test]
    fn test_energy_test_detects_normality() {
        let xs = generate_normal_data(0.0, 1.0, 2000, Some(42));
        let et = match energy_test(xs, EnergyTestMethod::Asymptotic) {
            Ok(com) => com,
            Err(e) => panic!("{}", e),
        };
        assert!(
            et.p_value > 0.05,
            "generate_normal_data failed Energy normality test: E={}, p={}",
            et.statistic,
            et.p_value,
        );
    }

}
