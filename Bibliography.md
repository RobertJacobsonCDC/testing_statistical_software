# Bibliography

These sources focus specifically on testing statistical, probabilistic, stochastic, or distribution-producing code.

BibTeX entries for each of these are in [`bibliography.bib`](bibliography/bibliography.bib).

## Informal Articles

- **Unit-Testing Statistical Software (2011)**: Maciej Pacula — Blog post describing practical pitfalls when testing statistical code and recommending strategies such as testing derived quantities (moments), using distribution-level properties, and avoiding brittle equality assertions. ([link](https://blog.mpacula.com/2011/02/17/unit-testing-statistical-software/))

## Books

- **The Art of Computer Programming, Vol. 2 — Seminumerical Algorithms (1997)**: Donald E. Knuth — Classic reference on random number generation and numerical algorithms; useful background when reasoning about statistical and seminumerical aspects of tests.

- **Python Testing With pytest**: Mark Lutz — Book with chapters on testing numerical and nondeterministic behavior; useful patterns include approximate equality, tolerance bands, reproducible seeds, and parametrized tests.

## Research Papers

- **A Practical Guide for Using Statistical Tests to Assess Randomized Algorithms in Software Engineering (2011)**: Andrea Arcuri & Lionel Briand — Systematic review and practical guidelines covering how many runs are needed, appropriate statistical tests (parametric vs nonparametric), effect sizes, and corrections for multiple comparisons. Highly recommended when designing experiments or tests for randomized algorithms. ([PDF link](https://web-backend.simula.no/sites/default/files/publications/Simula.approve.64.pdf))

- **ProbTest: Unit Testing for Probabilistic Programs (Pre-print / SEFM)**: Katrine Christensen, Mahsa Varshosaz & Raúl Pardo — Proposes ProbTest, a black-box unit-testing method for probabilistic programs based on coupon-collector theory; implemented as a PyTest plugin and evaluated on Gymnasium RL case studies and a randomized data structure. Pre-print available on arXiv (arXiv:2509.02012) and noted as appearing in the SEFM proceedings (Springer). ([arXiv](https://arxiv.org/abs/2509.02012))
