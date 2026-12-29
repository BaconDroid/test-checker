use serde::{Deserialize, Serialize};

use crate::engine::null_default;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    High,
    Medium,
    Low,
}

/// How much `--strip` may remove on its own, shared with comment-checker.
///
/// The levels are ordered: `conservative` allows only the proven structural rules, `balanced`
/// adds `duplicate-test`, and `aggressive` adds the heuristics `no-assertion`,
/// `near-duplicate-test`, `source-grep-test`, `echo-test`, and `mirror-implementation-test`
/// (see [`STRIP_CANDIDATE_POLICIES`]). Non-candidate rules are never removable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StripPolicy {
    Conservative,
    Balanced,
    Aggressive,
}

/// Least permissive strip policy that may remove each cleanup-candidate rule.
///
/// Keep in sync with `CANDIDATE_RULES` in `scripts/cleanup-candidates`; the diff-based integrity
/// rules are never cleanup candidates.
const STRIP_CANDIDATE_POLICIES: &[(&str, StripPolicy)] = &[
    ("tautological-assertion", StripPolicy::Conservative),
    ("gutted-test", StripPolicy::Conservative),
    ("duplicate-test", StripPolicy::Balanced),
    ("no-assertion", StripPolicy::Aggressive),
    ("near-duplicate-test", StripPolicy::Aggressive),
    ("source-grep-test", StripPolicy::Aggressive),
    ("echo-test", StripPolicy::Aggressive),
    ("mirror-implementation-test", StripPolicy::Aggressive),
];

impl StripPolicy {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "conservative" => Some(Self::Conservative),
            "balanced" => Some(Self::Balanced),
            "aggressive" => Some(Self::Aggressive),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Conservative => "conservative",
            Self::Balanced => "balanced",
            Self::Aggressive => "aggressive",
        }
    }

    pub(crate) const fn rank(self) -> u8 {
        match self {
            Self::Conservative => 0,
            Self::Balanced => 1,
            Self::Aggressive => 2,
        }
    }

    /// Whether `rule` is one of the cleanup-candidate rules, independent of policy level.
    #[must_use]
    pub(crate) fn is_candidate_rule(rule: &str) -> bool {
        Self::minimum_for_rule(rule).is_some()
    }

    fn minimum_for_rule(rule: &str) -> Option<Self> {
        STRIP_CANDIDATE_POLICIES
            .iter()
            .find_map(|(candidate, policy)| (*candidate == rule).then_some(*policy))
    }

    const fn minimum_for_confidence(confidence: Confidence) -> Self {
        match confidence {
            Confidence::High => Self::Conservative,
            Confidence::Medium => Self::Balanced,
            Confidence::Low => Self::Aggressive,
        }
    }

    #[must_use]
    pub(crate) const fn allows(self, confidence: Confidence) -> bool {
        self.rank() >= Self::minimum_for_confidence(confidence).rank()
    }

    #[must_use]
    pub(crate) fn allows_rule(self, rule: &str) -> bool {
        Self::minimum_for_rule(rule).is_some_and(|minimum| self.rank() >= minimum.rank())
    }

    /// Whether this policy allows both the rule and the confidence tier of a candidate.
    #[must_use]
    pub(crate) fn allows_candidate(self, rule: &str, confidence: Confidence) -> bool {
        self.allows_rule(rule) && self.allows(confidence)
    }

    /// The least permissive policy that would allow removing this candidate.
    #[must_use]
    pub(crate) fn required_for(rule: &str, confidence: Confidence) -> Option<Self> {
        let rule_minimum = Self::minimum_for_rule(rule)?;
        let confidence_minimum = Self::minimum_for_confidence(confidence);
        Some(if rule_minimum.rank() >= confidence_minimum.rank() {
            rule_minimum
        } else {
            confidence_minimum
        })
    }
}

/// Environment variable that sets the minimum confidence when no valid `--min-confidence` is given.
pub(crate) const MIN_CONFIDENCE_ENV: &str = "TEST_CHECKER_MIN_CONFIDENCE";

impl Confidence {
    /// The confidence named by `value` (`low`, `medium` or `high`, case-insensitive).
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    /// The minimum confidence from [`MIN_CONFIDENCE_ENV`]; an absent, empty or unknown value is
    /// `medium`.
    pub(crate) fn min_from_env() -> Self {
        Self::min_from_env_value(std::env::var(MIN_CONFIDENCE_ENV).ok().as_deref())
    }

    fn min_from_env_value(value: Option<&str>) -> Self {
        value
            .and_then(|value| Self::parse(value.trim()))
            .unwrap_or(Self::Medium)
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub file_path: String,
    pub line_number: usize,
    pub rule: String,
    pub confidence: Confidence,
    pub message: String,
    #[serde(skip)]
    pub text: String,
}

impl Finding {
    #[must_use]
    pub fn new(
        rule: impl Into<String>,
        confidence: Confidence,
        message: impl Into<String>,
        line_number: usize,
        file_path: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            file_path: file_path.into(),
            line_number,
            rule: rule.into(),
            confidence,
            message: message.into(),
            text: text.into(),
        }
    }

    #[must_use]
    pub fn normalized_text(&self) -> String {
        self.text.trim().to_lowercase()
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct Edit {
    #[serde(default, alias = "oldString", deserialize_with = "null_default")]
    pub old_string: String,
    #[serde(default, alias = "newString", deserialize_with = "null_default")]
    pub new_string: String,
}

#[cfg(test)]
mod tests {
    use super::{Confidence, Finding, STRIP_CANDIDATE_POLICIES, StripPolicy};
    use std::collections::BTreeSet;

    #[test]
    fn min_from_env_value_maps_each_input_to_a_confidence() {
        // given: absent, empty, blank, unknown and the three named values
        let cases = [
            (None, Confidence::Medium),
            (Some(""), Confidence::Medium),
            (Some("  "), Confidence::Medium),
            (Some("critical"), Confidence::Medium),
            (Some("low"), Confidence::Low),
            (Some("medium"), Confidence::Medium),
            (Some("high"), Confidence::High),
            (Some(" HIGH "), Confidence::High),
        ];

        for (value, expected) in cases {
            // when / then
            assert_eq!(Confidence::min_from_env_value(value), expected, "{value:?}");
        }
    }

    #[test]
    fn parse_given_unknown_or_empty_value_returns_none() {
        // given / when / then: the CLI gate relies on `None` to defer to the environment
        assert_eq!(Confidence::parse(""), None);
        assert_eq!(Confidence::parse("bogus"), None);
        assert_eq!(Confidence::parse("LOW"), Some(Confidence::Low));
    }

    #[test]
    fn strip_policy_table_covers_every_level_and_rejects_unknown_rules() {
        // given: each candidate's least permissive level, plus non-candidates and an unknown id
        let cases = [
            ("tautological-assertion", Some(StripPolicy::Conservative)),
            ("gutted-test", Some(StripPolicy::Conservative)),
            ("duplicate-test", Some(StripPolicy::Balanced)),
            ("no-assertion", Some(StripPolicy::Aggressive)),
            ("near-duplicate-test", Some(StripPolicy::Aggressive)),
            ("source-grep-test", Some(StripPolicy::Aggressive)),
            ("echo-test", Some(StripPolicy::Aggressive)),
            ("mirror-implementation-test", Some(StripPolicy::Aggressive)),
            ("skip-added", None),
            ("not-a-rule", None),
        ];

        // when / then: membership is independent of level, and allows_rule is monotonic by level
        for (rule, minimum) in cases {
            assert_eq!(
                StripPolicy::is_candidate_rule(rule),
                minimum.is_some(),
                "{rule}"
            );
            for policy in [
                StripPolicy::Conservative,
                StripPolicy::Balanced,
                StripPolicy::Aggressive,
            ] {
                let expected = minimum.is_some_and(|minimum| policy.rank() >= minimum.rank());
                assert_eq!(policy.allows_rule(rule), expected, "{policy:?} {rule}");
            }
        }
        assert_eq!(
            StripPolicy::parse("conservative"),
            Some(StripPolicy::Conservative)
        );
        assert_eq!(StripPolicy::parse("balanced"), Some(StripPolicy::Balanced));
        assert_eq!(
            StripPolicy::parse("aggressive"),
            Some(StripPolicy::Aggressive)
        );
        assert_eq!(StripPolicy::parse("unknown"), None);
    }

    #[test]
    fn strip_candidate_table_matches_cleanup_candidates_script() {
        // given: the script's CANDIDATE_RULES set and the policy table's rule names
        let script = include_str!("../scripts/cleanup-candidates");
        let block = script
            .split_once("CANDIDATE_RULES = {")
            .and_then(|(_, rest)| rest.split_once('}'))
            .map(|(block, _)| block)
            .expect("CANDIDATE_RULES block");
        let script_rules: BTreeSet<&str> = block
            .lines()
            .filter_map(|line| line.trim().strip_prefix('"'))
            .filter_map(|rest| rest.split_once('"').map(|(rule, _)| rule))
            .collect();
        let table_rules: BTreeSet<&str> = STRIP_CANDIDATE_POLICIES
            .iter()
            .map(|(rule, _)| *rule)
            .collect();

        // then: both lists name the same eight cleanup candidates
        assert_eq!(table_rules, script_rules);
    }

    #[test]
    fn finding_round_trips_through_json() -> serde_json::Result<()> {
        // given
        let finding = Finding::new(
            "skip-added",
            Confidence::High,
            "A test skip marker was added.",
            7,
            "tests/test_app.py",
            "",
        );

        // when
        let encoded = serde_json::to_string(&finding)?;
        let decoded: Finding = serde_json::from_str(&encoded)?;

        // then
        assert_eq!(decoded, finding);
        assert!(encoded.contains("\"lineNumber\":7"));
        assert!(encoded.contains("\"confidence\":\"high\""));
        assert!(!encoded.contains("\"text\""), "empty text is omitted");
        Ok(())
    }
}
