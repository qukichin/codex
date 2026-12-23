use super::*;
use pretty_assertions::assert_eq;

#[test]
fn activation_hint_is_a_single_line_bounded_in_unicode_characters() {
    let hint = "文".repeat(MAX_ACTIVATION_HINT_LEN);
    for (yaml, expected) in [
        (
            "|\n    Check   links.\n    Skip spelling.",
            "Check links. Skip spelling.",
        ),
        (hint.as_str(), hint.as_str()),
    ] {
        let metadata =
            parse_skill_metadata(&format!("policy:\n  activation_hint: {yaml}")).unwrap();
        assert_eq!(
            metadata.policy.unwrap().activation_hint.as_deref(),
            Some(expected)
        );
    }
}

#[test]
fn invalid_hints_do_not_weaken_invocation_or_product_restrictions() {
    let too_long = "文".repeat(MAX_ACTIVATION_HINT_LEN + 1);
    for value in ["null", "'  '", "false", "[bad]", "{bad: value}", &too_long] {
        let metadata = parse_skill_metadata(&format!(
            "policy:\n  allow_implicit_invocation: false\n  products: [codex]\n  activation_hint: {value}"
        )).unwrap();
        assert_eq!(
            metadata.policy,
            Some(SkillPolicy {
                allow_implicit_invocation: Some(false),
                activation_hint: None,
                products: vec![Product::Codex],
            })
        );
    }
}
