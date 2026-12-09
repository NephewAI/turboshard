//! The YAML reading options that match what GitHub accepts.

use serde_saphyr::{MergeKeyPolicy, Options};

/// # GitHub YAML Dialect
///
/// The way turboshard reads YAML, which is the dialect that GitHub reads in
/// workflows and `action.yml` files: the YAML 1.2 core schema, so only `true`
/// and `false` are booleans and `yes` is a string, with no merge keys, numeric
/// underscores or uppercase radix prefixes.
///
/// # Examples
///
/// ```
/// use turboshard_config::GithubYaml;
///
/// let options = GithubYaml::build_options();
/// let flag = serde_saphyr::from_str_with_options::<bool>("yes", options);
/// assert!(flag.is_err());
/// ```
#[derive(Debug, Clone, Copy)]
pub struct GithubYaml;

impl GithubYaml {
    /// # Build Reading Options
    ///
    /// Returns the serde-saphyr options for the dialect, with the error snippet
    /// off because turboshard renders its own.
    ///
    /// # Examples
    ///
    /// A merge key stays an ordinary key, as it does in GitHub's YAML.
    ///
    /// ```
    /// use turboshard_config::GithubYaml;
    ///
    /// let yaml = "base: &x { a: b }\nnext:\n  <<: *x\n";
    /// let options = GithubYaml::build_options();
    /// let read: serde_json::Value =
    ///     serde_saphyr::from_str_with_options(yaml, options).unwrap();
    /// assert_eq!(read["next"]["<<"]["a"], "b");
    /// ```
    #[must_use]
    pub fn build_options() -> Options {
        let mut options = Options::default();
        options.strict_booleans = true;
        options.merge_keys = MergeKeyPolicy::AsOrdinary;
        options.allow_numeric_underscores = false;
        options.lowercase_radix_prefixes_only = true;
        options.with_snippet = false;
        options
    }
}

#[cfg(test)]
mod github_yaml_tests;
