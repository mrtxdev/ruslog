use core::rule::data::LogLevel;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    Level(LogLevel),
    Info,
    Date(Option<String>),
}

pub fn parse_filters(values: &[String]) -> Result<Vec<Filter>, String> {
    values.iter().map(|value| parse_filter(value)).collect()
}

fn parse_filter(value: &str) -> Result<Filter, String> {
    let normalized = value.trim().to_ascii_lowercase();
    let (name, date_value) = normalized
        .split_once(':')
        .map_or((normalized.as_str(), None), |(name, date)| {
            (name, Some(date))
        });

    let filter = match name {
        "error" | "errors" | "err" | "e" | "fatal" | "crit" => Filter::Level(LogLevel::Error),
        "warning" | "warnings" | "warn" | "wrn" | "w" => Filter::Level(LogLevel::Warning),
        "info" => Filter::Info,
        "inf" | "i" | "success" | "succ" | "ok" | "s" => Filter::Level(LogLevel::Success),
        "date" | "dates" | "dt" | "time" | "timestamp" | "ts" => {
            let expected = date_value
                .filter(|date| !date.is_empty())
                .map(str::to_owned);
            if date_value.is_some() && expected.is_none() {
                return Err("o filtro date: exige uma data após ':'".into());
            }
            Filter::Date(expected)
        }
        _ => {
            let suggestion = closest_alias(name);
            return Err(format!(
                "filtro desconhecido '{value}'.{}",
                suggestion.map_or_else(String::new, |alias| format!(" Você quis dizer '{alias}'?"))
            ));
        }
    };

    if date_value.is_some() && !matches!(filter, Filter::Date(_)) {
        return Err(format!("o filtro '{name}' não aceita um valor após ':'"));
    }
    Ok(filter)
}

fn closest_alias(value: &str) -> Option<&'static str> {
    const ALIASES: &[&str] = &[
        "error",
        "errors",
        "err",
        "e",
        "fatal",
        "crit",
        "warning",
        "warnings",
        "warn",
        "wrn",
        "w",
        "info",
        "inf",
        "i",
        "success",
        "succ",
        "ok",
        "s",
        "date",
        "dates",
        "dt",
        "time",
        "timestamp",
        "ts",
    ];
    ALIASES
        .iter()
        .copied()
        .map(|alias| (alias, edit_distance(value, alias)))
        .min_by_key(|(_, distance)| *distance)
        .filter(|(_, distance)| *distance <= 2)
        .map(|(alias, _)| alias)
}

fn edit_distance(left: &str, right: &str) -> usize {
    let mut previous: Vec<usize> = (0..=right.chars().count()).collect();
    for (row, left_char) in left.chars().enumerate() {
        let mut current = vec![row + 1; previous.len()];
        for (column, right_char) in right.chars().enumerate() {
            current[column + 1] = (previous[column + 1] + 1)
                .min(current[column] + 1)
                .min(previous[column] + usize::from(left_char != right_char));
        }
        previous = current;
    }
    *previous.last().unwrap_or(&0)
}

pub fn matches(filters: &[Filter], line: &str, level: Option<LogLevel>) -> bool {
    let level_filters: Vec<&Filter> = filters
        .iter()
        .filter(|filter| matches!(filter, Filter::Level(_) | Filter::Info))
        .collect();
    let date_filters: Vec<&Filter> = filters
        .iter()
        .filter(|filter| matches!(filter, Filter::Date(_)))
        .collect();

    let level_matches = level_filters.is_empty()
        || level_filters.iter().any(|filter| match filter {
            Filter::Level(expected) => level == Some(*expected),
            Filter::Info => matches!(level, None | Some(LogLevel::Success)),
            Filter::Date(_) => false,
        });
    let date_matches = date_filters.is_empty()
        || date_filters.iter().any(|filter| match filter {
            Filter::Date(expected) => {
                has_timestamp(line)
                    && expected
                        .as_deref()
                        .is_none_or(|date| line.to_ascii_lowercase().contains(date))
            }
            Filter::Level(_) | Filter::Info => false,
        });

    level_matches && date_matches
}

pub fn has_timestamp(line: &str) -> bool {
    let bytes = line.as_bytes();
    for (start, _) in line.char_indices() {
        if matches!(bytes.get(start..start + 10), Some(slice) if is_iso_date(slice)) {
            return true;
        }
        if matches!(bytes.get(start..start + 10), Some(slice) if is_slash_date(slice)) {
            return true;
        }
        if is_syslog_timestamp(&line[start..]) {
            return true;
        }
    }
    false
}

fn is_iso_date(value: &[u8]) -> bool {
    value.len() == 10
        && value[4] == b'-'
        && value[7] == b'-'
        && value
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

fn is_slash_date(value: &[u8]) -> bool {
    value.len() == 10
        && ((value[2] == b'/' && value[5] == b'/') || (value[4] == b'/' && value[7] == b'/'))
        && value.iter().enumerate().all(|(index, byte)| {
            let separator = if value[2] == b'/' {
                matches!(index, 2 | 5)
            } else {
                matches!(index, 4 | 7)
            };
            if separator {
                *byte == b'/'
            } else {
                byte.is_ascii_digit()
            }
        })
}

fn is_syslog_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    const MONTHS: [&[u8; 3]; 12] = [
        b"Jan", b"Feb", b"Mar", b"Apr", b"May", b"Jun", b"Jul", b"Aug", b"Sep", b"Oct", b"Nov",
        b"Dec",
    ];
    bytes.len() >= 15
        && MONTHS.iter().any(|month| bytes.starts_with(*month))
        && bytes[3] == b' '
        && (bytes[4].is_ascii_digit() || bytes[4] == b' ')
        && bytes[5].is_ascii_digit()
        && bytes[6] == b' '
        && bytes[7..15].iter().enumerate().all(|(index, byte)| {
            if matches!(index, 2 | 5) {
                *byte == b':'
            } else {
                byte.is_ascii_digit()
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filters(values: &[&str]) -> Vec<Filter> {
        parse_filters(
            &values
                .iter()
                .map(|value| (*value).to_owned())
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }

    #[test]
    fn normalizes_case_and_aliases() {
        assert_eq!(
            filters(&["ERR", "WrN", "succ"]),
            [
                Filter::Level(LogLevel::Error),
                Filter::Level(LogLevel::Warning),
                Filter::Level(LogLevel::Success),
            ]
        );
    }

    #[test]
    fn info_matches_neutral_lines_and_unknown_filter_suggests_alias() {
        assert!(matches(&filters(&["info"]), "GET /health 200", None));
        assert!(!matches(&filters(&["success"]), "GET /health 200", None));
        assert!(
            parse_filters(&["eror".into()])
                .unwrap_err()
                .contains("error")
        );
    }

    #[test]
    fn detects_supported_server_timestamp_shapes() {
        for line in [
            "2026-12-18T10:11:12Z server ready",
            "18/12/2026 10:11:12 server ready",
            "2026/12/18 10:11:12 server ready",
            "Dec 18 10:11:12 host daemon: ready",
        ] {
            assert!(has_timestamp(line), "{line}");
        }
        assert!(!has_timestamp("server ready without a date"));
        assert!(has_timestamp("日志 2026-12-18T10:11:12Z"));
        assert!(matches(
            &filters(&["date:2026-12-18"]),
            "2026-12-18T10:11:12Z ERROR down",
            Some(LogLevel::Error)
        ));
    }
}
