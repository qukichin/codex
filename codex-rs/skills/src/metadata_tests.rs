use super::*;
use pretty_assertions::assert_eq;

#[test]
fn activation_hint_is_bounded_in_utf8_bytes_after_collapsing_whitespace() {
    let below_limit = "文".repeat(133);
    let at_limit = format!("{below_limit}.");
    let ascii = "x".repeat(400);
    let padded = format!("'   {at_limit}   '");
    for (yaml, expected) in [
        (
            "|\n    Check   links.\n    Skip spelling.",
            "Check links. Skip spelling.",
        ),
        (below_limit.as_str(), below_limit.as_str()),
        (at_limit.as_str(), at_limit.as_str()),
        (ascii.as_str(), ascii.as_str()),
        (padded.as_str(), at_limit.as_str()),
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
    let too_long = format!("{}..", "文".repeat(133));
    let ascii = "x".repeat(401);
    for value in [
        "null",
        "'  '",
        "false",
        "[bad]",
        "{bad: value}",
        &too_long,
        &ascii,
    ] {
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
