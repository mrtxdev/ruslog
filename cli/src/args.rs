use std::fmt;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub filters: Vec<String>,
    pub search: Option<String>,
    pub case_sensitive: bool,
    pub only_summary: bool,
    pub no_color: bool,
    pub no_banner: bool,
    pub files: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Arguments {
    Help,
    Run(Options),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ArgumentError(pub String);

impl fmt::Display for ArgumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

pub fn parse<I, S>(args: I) -> Result<Arguments, ArgumentError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let args: Vec<String> = args.into_iter().map(Into::into).collect();
    let mut options = Options::default();
    let mut index = 0;
    let mut positional_only = false;

    while index < args.len() {
        let argument = &args[index];
        if positional_only || argument == "-" || !argument.starts_with('-') {
            options.files.push(argument.clone());
        } else if argument == "--" {
            positional_only = true;
        } else if argument == "--help" || argument == "-h" {
            return Ok(Arguments::Help);
        } else if argument == "--no-banner" {
            options.no_banner = true;
        } else if argument == "--no-color" {
            options.no_color = true;
        } else if argument == "--case-sensitive" {
            options.case_sensitive = true;
        } else if argument == "--only-summary" {
            options.only_summary = true;
        } else if argument == "-f" || argument == "--filter" {
            index += 1;
            let value = args.get(index).ok_or_else(|| {
                ArgumentError(format!("{argument} exige um valor; consulte --help"))
            })?;
            options.filters.extend(value.split(',').map(str::to_owned));
        } else if let Some(value) = argument.strip_prefix("--filter=") {
            options.filters.extend(value.split(',').map(str::to_owned));
        } else if argument == "--search" {
            index += 1;
            options.search = Some(
                args.get(index)
                    .ok_or_else(|| ArgumentError("--search exige um texto".into()))?
                    .clone(),
            );
        } else if let Some(value) = argument.strip_prefix("--search=") {
            options.search = Some(value.to_owned());
        } else {
            return Err(ArgumentError(format!(
                "opção desconhecida: {argument}; consulte --help"
            )));
        }
        index += 1;
    }

    if options
        .filters
        .iter()
        .any(|filter| filter.trim().is_empty())
    {
        return Err(ArgumentError("filtro vazio em --filter".into()));
    }
    Ok(Arguments::Run(options))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_options_before_and_after_files_and_multiple_filters() {
        let parsed = parse(["-f", "error,warn", "first.log", "second.log", "-f", "date"]).unwrap();
        let Arguments::Run(options) = parsed else {
            panic!("expected run options");
        };
        assert_eq!(options.filters, ["error", "warn", "date"]);
        assert_eq!(options.files, ["first.log", "second.log"]);
    }

    #[test]
    fn recognizes_stdin_and_end_of_options() {
        let parsed = parse(["--", "-f", "-"]).unwrap();
        let Arguments::Run(options) = parsed else {
            panic!("expected run options");
        };
        assert_eq!(options.files, ["-f", "-"]);
    }

    #[test]
    fn both_help_flags_show_help() {
        assert_eq!(parse(["--help"]).unwrap(), Arguments::Help);
        assert_eq!(parse(["-h"]).unwrap(), Arguments::Help);
    }
}
