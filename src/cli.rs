use std::ffi::OsStr;

pub const HELP: &str = concat!(
    env!("CARGO_PKG_DESCRIPTION"),
    "

Usage: cotwo [OPTIONS]

Options:
  -c, --color    Use ANSI terrain colors instead of monochrome
  -u, --utf8     Use UTF-8 shading characters instead of ASCII
  -h, --help     Print help
  -V, --version  Print version

Controls:
  i              Toggle time and rotation speed
  Left / Right   Slow down / speed up (0.25x to 4.00x, 90 seconds per turn at 1.00x)
  Space          Pause or resume Earth while the sky keeps moving
  q or Ctrl+C    Exit"
);

#[derive(Debug, PartialEq)]
pub enum Command {
    Run { color: bool, utf8: bool },
    Help,
    Version,
}

pub fn parse(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<Command, String> {
    let (mut color, mut utf8) = (false, false);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let arg = arg.as_ref().to_string_lossy();
        let flags = match arg.as_ref() {
            "--help" => return Ok(Command::Help),
            "--version" => return Ok(Command::Version),
            "--color" => "c",
            "--utf8" => "u",
            "--" if args.next().is_none() => break,
            short if short.starts_with('-') && short.len() > 1 => &short[1..],
            _ => return Err(format!("unexpected argument {arg:?}")),
        };
        for flag in flags.chars() {
            match flag {
                'c' if !color => color = true,
                'u' if !utf8 => utf8 = true,
                'c' | 'u' => return Err(format!("option '-{flag}' cannot be repeated")),
                'h' => return Ok(Command::Help),
                'V' => return Ok(Command::Version),
                _ => return Err(format!("unexpected argument {arg:?}")),
            }
        }
    }
    Ok(Command::Run { color, utf8 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_flags_are_independent() {
        for (args, color, utf8) in [
            ("", false, false),
            ("-c", true, false),
            ("-u", false, true),
            ("-c -u", true, true),
            ("-cu", true, true),
            ("-uc", true, true),
            ("--utf8 --color", true, true),
            ("-u --color --", true, true),
        ] {
            assert_eq!(
                parse(args.split_whitespace()),
                Ok(Command::Run { color, utf8 }),
                "{args}"
            );
        }
    }

    #[test]
    fn help_and_version_short_circuit_rendering() {
        assert_eq!(parse(["--help"]), Ok(Command::Help));
        assert_eq!(parse(["-ch"]), Ok(Command::Help));
        assert!(HELP.contains("-c, --color") && HELP.contains("-u, --utf8"));
        assert_eq!(parse(["--version"]), Ok(Command::Version));
        assert_eq!(parse(["-V"]), Ok(Command::Version));
    }

    #[test]
    fn rejects_unknown_or_repeated_arguments() {
        for args in ["--unknown", "-x", "-", "-cc", "--utf8 -u", "-- -c", "file"] {
            assert!(parse(args.split_whitespace()).is_err());
        }
    }
}
