# Notes and Example Code on Testing Statistical Software

**[Introduction](Introduction.md):** A blog-length article (~5 min.) walking through a simple example illustrating the challenge of unit testing statistical software.

**[Bibliography](Bibliography.md):** Sources that speak specifically to the issues raised in [Introduction](Introduction.md).

**[src](src/):** Rust implementation of code discussed in [Introduction](Introduction.md).
- [lib.rs](src/lib.rs): The `generate_normal_data` function and its tests.
- [pearson_chi_squared.rs](src/pearson_chi_squared.rs): A function `pearson_chi_squared` to perform a Pearson $\chi^2$ goodness-of-fit test for a generic distribution, and specialized versions `pearson_chi_squared_uniform` and `pearson_chi_squared_normal` for the uniform and normal distributions respectively.

# License and Attribution

<a href="https://example.com">Testing Statistical Software</a> by <a href="https://example.com">Robert Jacobson</a> is marked <a href="https://creativecommons.org/publicdomain/zero/1.0/">CC0 1.0 Universal</a><img src="https://mirrors.creativecommons.org/presskit/icons/cc.svg" alt="" style="max-width: 1em;max-height:1em;margin-left: .2em;"><img src="https://mirrors.creativecommons.org/presskit/icons/zero.svg" alt="" style="max-width: 1em;max-height:1em;margin-left: .2em;">
