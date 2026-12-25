//! Statistics tools (C116 part 0, Duet D-57): confidence intervals for a
//! success rate, sample quantiles and distribution-free quantile intervals.
//! Monte Carlo success rates are reported with these, never used as a gate
//! (Nicholas's rule, C116).

pub mod intervals;

pub use intervals::{
    try_binomial_cdf, try_clopper_pearson, try_normal_cdf, try_normal_quantile, try_quantile, try_quantile_interval, try_wilson, try_wilson_z,
    QuantileInterval, QuantileMethod,
};
