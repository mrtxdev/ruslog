use core::classifier::classifier;
use core::rule::data::LogLevel;
#[test]
fn empty_or_whitespace_returns_none() {
    assert_eq!(classifier(""), None);
    assert_eq!(classifier("   \t\n  "), None);
}

#[test]
fn false_positive_returns_none() {
    assert_eq!(classifier("build finished with without error"), None);
    assert_eq!(classifier("0 error"), None);
    assert_eq!(classifier("build finished with 0 errors"), None);
}

#[test]
fn false_positive_preserves_other_signals() {
    assert_eq!(
        classifier("0 errors, WARN slow query"),
        Some(LogLevel::Warning)
    );
}

#[test]
fn ignores_short_terms_inside_other_words() {
    assert_eq!(classifier("refresh token rotated after interrupt"), None);
}

#[test]
fn error_wins_over_warning_and_success() {
    assert_eq!(
        classifier("WARN retrying request after ERROR connection refused"),
        Some(LogLevel::Error)
    );
    assert_eq!(
        classifier("service STARTED then hit OOM"),
        Some(LogLevel::Error)
    );
}

#[test]
fn warning_wins_over_success() {
    assert_eq!(
        classifier("CONNECTED but response is SLOW"),
        Some(LogLevel::Warning)
    );
}

#[test]
fn detects_success() {
    assert_eq!(
        classifier("server READY and HEALTHY"),
        Some(LogLevel::Success)
    );
}

#[test]
fn neutral_line_returns_none() {
    assert_eq!(classifier("GET /assets/logo.png 200 12ms"), None);
}
