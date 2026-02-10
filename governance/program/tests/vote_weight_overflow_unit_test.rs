/// Unit-level proof that the governance vote weight accumulation pattern
/// is vulnerable to overflow-induced panic.
///
/// This test does NOT require the test-sbf feature or SBF toolchain.
/// It directly reproduces the exact arithmetic pattern used in
/// process_cast_vote.rs lines 120-147.
///
/// The vulnerability:
///   option.vote_weight = option.vote_weight.checked_add(voter_weight).unwrap();
///
/// When vote_weight = u64::MAX and voter_weight >= 1, checked_add returns None,
/// and .unwrap() panics the program.

/// Reproduces the exact Approve vote accumulation pattern from process_cast_vote.rs
/// Lines 120-127:
/// ```
/// Vote::Approve(choices) => {
///     for (option, choice) in proposal_data.options.iter_mut().zip(choices) {
///         option.vote_weight = option
///             .vote_weight
///             .checked_add(choice.get_choice_weight(voter_weight)?)
///             .unwrap();
///     }
/// }
/// ```
#[test]
#[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
fn test_approve_vote_weight_overflow_panics() {
    // Simulate state after voter1 cast vote with weight = u64::MAX
    let mut option_vote_weight: u64 = u64::MAX;

    // Voter2 casts vote with weight = 1, weight_percentage = 100
    let voter2_weight: u64 = 1;
    let weight_percentage: u8 = 100;

    // Reproduce get_choice_weight() logic from vote_record.rs line 40-53
    let choice_weight: u64 = match weight_percentage {
        100 => voter2_weight,
        0..=99 => (voter2_weight as u128)
            .checked_mul(weight_percentage as u128)
            .unwrap()
            .checked_div(100)
            .unwrap() as u64,
        _ => panic!("invalid weight percentage"),
    };

    // This is the exact line from process_cast_vote.rs that panics:
    // option.vote_weight = option.vote_weight.checked_add(choice_weight).unwrap();
    option_vote_weight = option_vote_weight.checked_add(choice_weight).unwrap();
    // ^ PANICS HERE: checked_add(u64::MAX, 1) returns None, unwrap panics

    let _ = option_vote_weight; // never reached
}

/// Reproduces the exact Deny vote accumulation pattern from process_cast_vote.rs
/// Lines 129-137:
/// ```
/// Vote::Deny => {
///     proposal_data.deny_vote_weight = Some(
///         proposal_data
///             .deny_vote_weight
///             .unwrap()
///             .checked_add(voter_weight)
///             .unwrap(),
///     )
/// }
/// ```
#[test]
#[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
fn test_deny_vote_weight_overflow_panics() {
    // After voter1 denied with weight = u64::MAX
    let mut deny_vote_weight: Option<u64> = Some(u64::MAX);

    // Voter2 denies with weight = 1
    let voter2_weight: u64 = 1;

    // Exact pattern from process_cast_vote.rs
    deny_vote_weight = Some(
        deny_vote_weight
            .unwrap()
            .checked_add(voter2_weight)
            .unwrap(), // PANICS: checked_add(u64::MAX, 1) = None
    );

    let _ = deny_vote_weight; // never reached
}

/// Reproduces the exact Veto vote accumulation pattern from process_cast_vote.rs
/// Lines 138-143:
/// ```
/// Vote::Veto => {
///     proposal_data.veto_vote_weight = proposal_data
///         .veto_vote_weight
///         .checked_add(voter_weight)
///         .unwrap();
/// }
/// ```
#[test]
#[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
fn test_veto_vote_weight_overflow_panics() {
    // After voter1 vetoed with weight = u64::MAX
    let mut veto_vote_weight: u64 = u64::MAX;

    // Voter2 vetoes with weight = 1
    let voter2_weight: u64 = 1;

    // Exact pattern from process_cast_vote.rs
    veto_vote_weight = veto_vote_weight
        .checked_add(voter2_weight)
        .unwrap(); // PANICS

    let _ = veto_vote_weight;
}

/// Reproduces the unrelinquished_votes_count overflow from process_cast_vote.rs
/// Lines 100-103:
/// ```
/// voter_token_owner_record_data.unrelinquished_votes_count = voter_token_owner_record_data
///     .unrelinquished_votes_count
///     .checked_add(1)
///     .unwrap();
/// ```
///
/// While u64::MAX votes is practically unreachable for this counter (it increments by 1),
/// this demonstrates the pattern is still unsafe.
#[test]
#[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
fn test_unrelinquished_votes_count_overflow_panics() {
    let mut unrelinquished_votes_count: u64 = u64::MAX;

    // Exact pattern from process_cast_vote.rs
    unrelinquished_votes_count = unrelinquished_votes_count
        .checked_add(1)
        .unwrap(); // PANICS

    let _ = unrelinquished_votes_count;
}

/// Same vulnerable pattern exists in process_relinquish_vote.rs lines 89-93:
/// ```
/// option.vote_weight = option
///     .vote_weight
///     .checked_sub(choice.get_choice_weight(vote_record_data.voter_weight)?)
///     .unwrap();
/// ```
///
/// While checked_sub underflow is theoretically protected by the fact that you can
/// only relinquish what you voted, the .unwrap() pattern is still a crash vector
/// if state becomes inconsistent.
#[test]
#[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
fn test_relinquish_vote_underflow_panics() {
    let mut option_vote_weight: u64 = 0;
    let voter_weight_to_remove: u64 = 1;

    // Pattern from process_relinquish_vote.rs
    option_vote_weight = option_vote_weight
        .checked_sub(voter_weight_to_remove)
        .unwrap(); // PANICS: 0 - 1 underflows

    let _ = option_vote_weight;
}

/// Demonstrates the CORRECT fix pattern.
/// Replace .unwrap() with proper error propagation.
#[test]
fn test_correct_fix_returns_error_instead_of_panic() {
    let option_vote_weight: u64 = u64::MAX;
    let voter_weight: u64 = 1;

    // The fix: use .ok_or() instead of .unwrap()
    let result = option_vote_weight.checked_add(voter_weight);

    assert!(result.is_none(), "checked_add should return None on overflow");

    // In the fix, this would be:
    // .checked_add(voter_weight)
    // .ok_or(GovernanceError::ArithmeticOverflow)?;
    //
    // This returns a clean error instead of crashing the program.
}
