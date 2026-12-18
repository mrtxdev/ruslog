#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LogLevel {
    Error,
    Warning,
    Success,
}

pub const FALSE_POSITIVES: &[&str] = &[
    "0 errors",
    "0 error",
    "no errors",
    "no error",
    "without error",
    "without errors",
    "0 failed",
    "0 failures",
];

pub const ERROR_TERMS: &[&str] = &[
    "ERROR",
    "ERR",
    "FATAL",
    "CRIT",
    "CRITICAL",
    "PANIC",
    "EMERG",
    "ALERT",
    "FAIL",
    "FAILED",
    "FAILURE",
    "TIMEOUT",
    "REFUSED",
    "UNREACHABLE",
    "DEADLOCK",
    "OOM",
    "SEGFAULT",
    "EXCEPTION",
];

pub const WARNING_TERMS: &[&str] = &[
    "WARN",
    "WARNING",
    "RETRY",
    "RETRYING",
    "SLOW",
    "DEGRADED",
    "DEPRECATED",
    "THROTTLED",
    "LIMIT",
];

pub const SUCCESS_TERMS: &[&str] = &[
    "SUCCESS",
    "SUCCEEDED",
    "OK",
    "STARTED",
    "CONNECTED",
    "READY",
    "HEALTHY",
    "COMPLETED",
    "DONE",
];

pub const LEVEL_RULES: &[(LogLevel, &[&str])] = &[
    (LogLevel::Error, ERROR_TERMS),
    (LogLevel::Warning, WARNING_TERMS),
    (LogLevel::Success, SUCCESS_TERMS),
];
