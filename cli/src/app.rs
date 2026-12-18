use crate::args::{self, Arguments, Options};
use crate::banner;
use crate::filters::{self, Filter};
use core::classifier::classifier;
use core::rule::data::LogLevel;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

const HELP: &str = "ruslog - analisador de logs de servidor\n\
Uso: ruslog [opções] [arquivo ...]\n\
     ruslog [opções] < servidor.log\n\
Exemplos no projeto:\n\
    ./ruslog                    Analisa o log de exemplo\n\
    ./ruslog examples/server.log\n\
    ./ruslog -f error examples/server.log\n\
    ./ruslog -f warn examples/server.log\n\
    ./ruslog -f date examples/server.log\n\
    ./ruslog -                  Lê stdin (encerre com Ctrl+D)\n\
Opções:\n\
  -f, --filter VALOR   Filtra por nível ou data; pode repetir ou usar vírgulas.\n\
                       error: error/errors/err/e/fatal/crit\n\
                       warning: warning/warnings/warn/wrn/w\n\
                       success: info/inf/i/success/succ/ok/s\n\
                       info também inclui linhas neutras sem nível classificado.\n\
                       date/dates/dt/time/timestamp/ts detecta formatos comuns;\n\
                       use date:AAAA-MM-DD para restringir a uma data.\n\
  --search TEXTO       Busca na linha original (ignora maiúsculas por padrão).\n\
  --case-sensitive     Torna --search sensível a maiúsculas/minúsculas.\n\
  --only-summary       Exibe somente o resumo.\n\
  --no-color           Desativa cores (também respeita NO_COLOR).\n\
  --no-banner          Oculta o banner.\n\
  -h, --help           Exibe esta ajuda.\n";

#[derive(Default)]
struct Counts {
    error: u64,
    warning: u64,
    success: u64,
    neutral: u64,
    total: u64,
}

pub fn run() -> u8 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let no_banner = args.iter().any(|argument| argument == "--no-banner");
    let no_color_flag = args.iter().any(|argument| argument == "--no-color");
    let stdout_terminal = banner::terminal();
    let no_color = std::env::var_os("NO_COLOR").is_some();
    let stdout = io::stdout();
    let stderr = io::stderr();
    let mut out = stdout.lock();
    let mut err = stderr.lock();
    let mut stdin = io::stdin().lock();
    match args::parse(args) {
        Ok(Arguments::Help) => {
            if stdout_terminal && !no_banner {
                let _ = banner::print(&mut out, !no_color && !no_color_flag);
            }
            let _ = write!(out, "{HELP}");
            0
        }
        Ok(Arguments::Run(options)) => run_with(
            options,
            &mut stdin,
            &mut out,
            &mut err,
            stdout_terminal,
            no_color || no_color_flag,
        ),
        Err(error) => {
            let _ = writeln!(err, "Erro: {error}");
            2
        }
    }
}

fn run_with<R: BufRead, W: Write, E: Write>(
    options: Options,
    stdin: &mut R,
    stdout: &mut W,
    stderr: &mut E,
    stdout_terminal: bool,
    env_no_color: bool,
) -> u8 {
    let filters = match filters::parse_filters(&options.filters) {
        Ok(filters) => filters,
        Err(error) => {
            let _ = writeln!(stderr, "Erro: {error}");
            return 2;
        }
    };
    let use_color = stdout_terminal && !env_no_color && !options.no_color;
    if stdout_terminal && !options.no_banner {
        if let Err(error) = banner::print(stdout, use_color) {
            let _ = writeln!(stderr, "Erro ao escrever saída: {error}");
            return 1;
        }
    }

    let mut counts = Counts::default();
    let inputs = if options.files.is_empty() {
        vec!["-".to_owned()]
    } else {
        options.files.clone()
    };
    let named_prefix = inputs.len() > 1;
    let mut failed = false;

    for input in &inputs {
        let result = if input == "-" {
            process_reader(
                &mut *stdin,
                input,
                named_prefix,
                &options,
                &filters,
                &mut counts,
                stdout,
                use_color,
            )
        } else {
            match File::open(input) {
                Ok(file) => process_reader(
                    BufReader::new(file),
                    input,
                    named_prefix,
                    &options,
                    &filters,
                    &mut counts,
                    stdout,
                    use_color,
                ),
                Err(error) => {
                    let _ = writeln!(stderr, "Erro ao abrir '{input}': {error}");
                    failed = true;
                    continue;
                }
            }
        };
        if let Err(error) = result {
            let _ = writeln!(stderr, "Erro ao ler '{input}': {error}");
            failed = true;
        }
    }

    if writeln!(
        stdout,
        "Resumo: ERROR={} WARN={} OK={} INFO={} TOTAL={}",
        counts.error, counts.warning, counts.success, counts.neutral, counts.total
    )
    .is_err()
    {
        let _ = writeln!(stderr, "Erro ao escrever o resumo");
        failed = true;
    }
    u8::from(failed)
}

#[allow(clippy::too_many_arguments)]
fn process_reader<R: BufRead, W: Write>(
    mut reader: R,
    source: &str,
    named_prefix: bool,
    options: &Options,
    filters: &[Filter],
    counts: &mut Counts,
    stdout: &mut W,
    color: bool,
) -> io::Result<()> {
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        counts.total = counts.total.saturating_add(1);
        let level = classifier(&line);
        match level {
            Some(LogLevel::Error) => counts.error = counts.error.saturating_add(1),
            Some(LogLevel::Warning) => counts.warning = counts.warning.saturating_add(1),
            Some(LogLevel::Success) => counts.success = counts.success.saturating_add(1),
            None => counts.neutral = counts.neutral.saturating_add(1),
        }

        if !filters::matches(filters, &line, level) || !search_matches(options, &line) {
            continue;
        }
        if options.only_summary {
            continue;
        }

        if named_prefix {
            write!(stdout, "{source}: ")?;
        }
        let (label, ansi) = match level {
            Some(LogLevel::Error) => ("[ERROR]", "\x1b[31m"),
            Some(LogLevel::Warning) => ("[WARN ]", "\x1b[33m"),
            Some(LogLevel::Success) => ("[OK   ]", "\x1b[32m"),
            None => ("[INFO ]", "\x1b[36m"),
        };
        if color {
            write!(stdout, "{ansi}{label}\x1b[0m ")?;
        } else {
            write!(stdout, "{label} ")?;
        }
        stdout.write_all(line.as_bytes())?;
        if !line.ends_with('\n') {
            writeln!(stdout)?;
        }
    }
    Ok(())
}

fn search_matches(options: &Options, line: &str) -> bool {
    let Some(search) = options.search.as_deref() else {
        return true;
    };
    if options.case_sensitive {
        line.contains(search)
    } else {
        line.to_lowercase().contains(&search.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn streams_stdin_filters_searches_and_counts_all_lines() {
        let options = Options {
            filters: vec!["error".into()],
            search: Some("disk".into()),
            no_banner: true,
            ..Options::default()
        };
        let mut input = Cursor::new("GET /disk 200\nERROR disk full\nWARN network slow\n");
        let mut output = Vec::new();
        let mut errors = Vec::new();
        let status = run_with(options, &mut input, &mut output, &mut errors, false, false);
        let output = String::from_utf8(output).unwrap();
        assert_eq!(status, 0);
        assert!(output.contains("[ERROR] ERROR disk full"));
        assert!(!output.contains("[INFO ]"));
        assert!(output.contains("ERROR=1 WARN=1 OK=0 INFO=1 TOTAL=3"));
        assert!(errors.is_empty());
    }

    #[test]
    fn only_summary_suppresses_matching_lines() {
        let options = Options {
            only_summary: true,
            no_banner: true,
            ..Options::default()
        };
        let mut input = Cursor::new("server ready\n");
        let mut output = Vec::new();
        let mut errors = Vec::new();
        assert_eq!(
            run_with(options, &mut input, &mut output, &mut errors, false, false),
            0
        );
        let output = String::from_utf8(output).unwrap();
        assert!(!output.contains("[OK   ]"));
        assert!(output.contains("TOTAL=1"));
    }
}
