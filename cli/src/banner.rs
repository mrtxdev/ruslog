use std::io::{self, IsTerminal, Write};

const ART: &str = r#"
                                  *******      *******
                ****************        ****************
              *************                  *************
               **************              **************
              ******************        ******************
             *******                                *******
             *******                                *******
            *******                                  *******
            *******                                  *******
            *******          **          **          *******
             ******           *  **  **  *           ******
              ******          *          *          ******
               ********  **********************  ********
            **  ****************************************  **
          ****************************************************
       ****          ******************************          ****
      **      ********************************************      **
      **    ***       ****************************       ***    **
      *    **         ****************************         **    *
      *   **     ********   ****************   ********     **   *
          *     **       **********************       **     *
          *    **     *****    **********    *****     **    *
          *   **     ***                        ***     **   *
              **    ***                          ***    **
               *    **                            **    *
               *    **                            **    *
                    **                            **
                     *                            *
"#;

pub fn print<W: Write>(writer: &mut W, color: bool) -> io::Result<()> {
    for (index, crab) in ART.lines().filter(|line| !line.is_empty()).enumerate() {
        let text = match index {
            2 => "RUSLOG",
            6 => "ERROR  *****",
            7 => "WARN   *****",
            8 => "SUCCESS *****",
            _ => "",
        };
        if color {
            write!(writer, "\x1b[38;2;203;80;37m{crab}\x1b[0m   ")?;
        } else {
            write!(writer, "{crab}   ")?;
        }
        match (index, text, color) {
            (2, _, true) => writeln!(writer, "\x1b[38;2;203;80;37m{text}\x1b[0m")?,
            (6, _, true) => writeln!(writer, "\x1b[31m{text}\x1b[0m")?,
            (7, _, true) => writeln!(writer, "\x1b[33m{text}\x1b[0m")?,
            (8, _, true) => writeln!(writer, "\x1b[32m{text}\x1b[0m")?,
            (_, _, _) => writeln!(writer, "{text}")?,
        }
    }
    Ok(())
}

pub fn terminal() -> bool {
    io::stdout().is_terminal()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_is_ascii_art_and_fits_eighty_columns() {
        let mut output = Vec::new();
        print(&mut output, false).unwrap();
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("RUSLOG"));
        assert!(output.lines().all(|line| line.len() <= 80));
        assert!(ART.lines().filter(|line| !line.is_empty()).all(|line| {
            line.chars()
                .all(|character| character == '*' || character == ' ')
        }));
        assert!(output.contains("ERROR  *****"));
        assert!(output.contains("WARN   *****"));
        assert!(output.contains("SUCCESS *****"));

        let mut colored_output = Vec::new();
        print(&mut colored_output, true).unwrap();
        let colored_output = String::from_utf8(colored_output).unwrap();
        assert!(colored_output.contains("\x1b[38;2;203;80;37mRUSLOG\x1b[0m"));
    }
}
