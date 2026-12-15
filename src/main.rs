mod bodies;
mod frame;
mod globe;
mod scene;
mod sky;
mod terminal;
mod terrain;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    version,
    about,
    after_help = "Space toggles the clock. Press q or Ctrl+C to exit."
)]
struct Cli {
    /// Use ANSI terrain colors instead of monochrome.
    #[arg(short, long)]
    color: bool,

    /// Use UTF-8 shading characters instead of ASCII.
    #[arg(short, long)]
    utf8: bool,
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();
    let mut scene = scene::Scene::default();
    terminal::run(|width, height, elapsed, clock, output| {
        let cells = scene.render(
            (width, height),
            elapsed,
            clock,
            cli.utf8,
            time::OffsetDateTime::now_utc(),
        );
        frame::encode(cells, width, cli.color, output);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    #[test]
    fn display_flags_are_independent() {
        for (args, color, utf8) in [
            ("cotwo", false, false),
            ("cotwo -c", true, false),
            ("cotwo -u", false, true),
            ("cotwo -c -u", true, true),
            ("cotwo -cu", true, true),
        ] {
            let cli = Cli::try_parse_from(args.split_whitespace()).unwrap();
            assert_eq!((cli.color, cli.utf8), (color, utf8), "{args}");
        }
    }

    #[test]
    fn help_describes_both_display_flags() {
        let help = Cli::try_parse_from(["cotwo", "--help"]).unwrap_err();
        assert_eq!(help.kind(), ErrorKind::DisplayHelp);
        assert!(help.to_string().contains("-c, --color"));
        assert!(help.to_string().contains("-u, --utf8"));
    }

    #[test]
    fn rejects_unknown_options() {
        let error = Cli::try_parse_from(["cotwo", "--unknown"]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::UnknownArgument);
    }
}
