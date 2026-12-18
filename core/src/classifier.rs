use crate::normalizer::normalize;
use crate::rule::data::*;

pub fn classifier(log: &str) -> Option<LogLevel> {
    let result = normalize(log);
    if result.is_empty() {
        return None;
    }

    let mut upper = result.to_uppercase();

    for fp in FALSE_POSITIVES {
        upper = upper.replace(&fp.to_uppercase(), " ");
    }

    let words: Vec<&str> = upper
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();

    LEVEL_RULES
        .iter()
        .find(|(_, terms)| {
            terms
                .iter()
                .any(|term| words.iter().any(|w| w.eq_ignore_ascii_case(term)))
        })
        .map(|(level, _)| *level)
}
