mod command;
mod demo;
mod lab;
mod routing;
mod terminal;
mod topology;

#[cfg(test)]
mod tests;

use std::{
    env,
    io::{self, BufRead, IsTerminal, Write},
    process::ExitCode,
    time::Duration,
};

use command::{COMMAND_HELP, Command, parse_command};
use demo::play_demo;
use lab::RoutingLab;
use terminal::{Terminal, inspect_path};

const USAGE: &str = "\
Usage: router-failover-lab [--demo] [--delay-ms N] [--plain]
  --demo        Play the default failover scenario and exit.
  --delay-ms N  Pause N milliseconds per demo frame (default: 1200).
  --plain       Keep all frames in scrollback and omit screen clearing.
  --help        Show command-line options and lab commands.\n";

struct RunOptions {
    demo: bool,
    demo_delay: Duration,
    plain: bool,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            demo: false,
            demo_delay: Duration::from_millis(1200),
            plain: false,
        }
    }
}

enum Launch {
    Help,
    Run(RunOptions),
}

fn parse_arguments(mut args: impl Iterator<Item = String>) -> Result<Launch, String> {
    let mut options = RunOptions::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(Launch::Help),
            "--demo" => options.demo = true,
            "--plain" => options.plain = true,
            "--delay-ms" => {
                let value = args.next().and_then(|value| value.parse::<u64>().ok());
                options.demo_delay = Duration::from_millis(
                    value.ok_or_else(|| "--delay-ms needs a nonnegative integer.".to_string())?,
                );
            }
            _ => return Err(format!("Unknown option {arg:?}. Try --help.")),
        }
    }

    Ok(Launch::Run(options))
}

fn run_interactive(
    mut input: impl BufRead,
    out: &mut impl Write,
    terminal: &Terminal,
    demo_delay: Duration,
) -> io::Result<()> {
    let mut lab = RoutingLab::default();
    let mut line = String::new();
    terminal.draw(out, &lab, None)?;

    loop {
        terminal.write_prompt(out)?;
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }

        match parse_command(&line) {
            Ok(Command::Apply(event)) => match lab.apply(event) {
                Ok(()) => terminal.draw(out, &lab, None)?,
                Err(error) => writeln!(out, "! {error}")?,
            },
            Ok(Command::Path(destination)) => inspect_path(out, &lab, destination)?,
            Ok(Command::Show) => terminal.draw(out, &lab, None)?,
            Ok(Command::Help) => write!(out, "{COMMAND_HELP}")?,
            Ok(Command::Demo) => {
                play_demo(out, terminal, demo_delay)?;
                terminal.draw(out, &lab, None)?;
                writeln!(out, "Demo complete. Interactive session resumed.")?;
            }
            Ok(Command::Quit) => break,
            Err(error) => writeln!(out, "! {error}")?,
        }
        out.flush()?;
    }

    Ok(())
}

fn run() -> io::Result<ExitCode> {
    let options = match parse_arguments(env::args().skip(1)) {
        Ok(Launch::Run(options)) => options,
        Ok(Launch::Help) => {
            print!("{USAGE}\n{COMMAND_HELP}");
            return Ok(ExitCode::SUCCESS);
        }
        Err(error) => {
            eprintln!("{error}");
            return Ok(ExitCode::from(2));
        }
    };

    let stdin = io::stdin();
    let stdout = io::stdout();
    let output_is_terminal = stdout.is_terminal();
    let terminal = Terminal {
        clear_screen: output_is_terminal
            && !options.plain
            && env::var_os("TERM").is_some_and(|term| term != "dumb"),
        prompt: output_is_terminal && stdin.is_terminal(),
    };
    let mut out = stdout.lock();
    if options.demo {
        play_demo(&mut out, &terminal, options.demo_delay)?;
    } else {
        run_interactive(stdin.lock(), &mut out, &terminal, options.demo_delay)?;
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Terminal I/O error: {error}");
            ExitCode::FAILURE
        }
    }
}
