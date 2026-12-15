mod bodies;
mod cli;
mod frame;
mod globe;
mod scene;
mod sky;
mod terminal;
mod terrain;

use cli::Command;
use std::process::ExitCode;

fn main() -> std::io::Result<ExitCode> {
    let (color, utf8) = match cli::parse(std::env::args_os().skip(1)) {
        Ok(Command::Run { color, utf8 }) => (color, utf8),
        Ok(Command::Help) => {
            println!("{}", cli::HELP);
            return Ok(ExitCode::SUCCESS);
        }
        Ok(Command::Version) => {
            println!("cotwo {}", env!("CARGO_PKG_VERSION"));
            return Ok(ExitCode::SUCCESS);
        }
        Err(error) => {
            eprintln!(
                "error: {error}\n\nUsage: cotwo [OPTIONS]\n\nFor more information, try '--help'."
            );
            return Ok(ExitCode::from(2));
        }
    };
    let mut scene = scene::Scene::default();
    terminal::run(|width, height, elapsed, clock, output| {
        let cells = scene.render(
            (width, height),
            elapsed,
            clock,
            utf8,
            time::OffsetDateTime::now_utc(),
        );
        frame::encode(cells, width, color, output)
    })?;
    Ok(ExitCode::SUCCESS)
}
