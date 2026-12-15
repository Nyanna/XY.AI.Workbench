use std::path::PathBuf;
use crate::emit::FOLD_BELOW_LINES;
use crate::error::{RustirError, RustirResult};
use crate::error::RustirError::Usage;
use self::Command::{Help, Parse, Render};
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Parse { path: PathBuf, edges: Option<PathBuf> },
    Render {
        path: PathBuf,
        output: PathBuf,
        edges: Option<PathBuf>,
        sources_only: bool,
        fold_below: usize,
    },
}
pub fn parse_args<I>(args: I) -> RustirResult<Command>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    let command = match args.next() {
        None => return Ok(Help),
        Some(command) => command,
    };
    match command.as_str() {
        "help" | "--help" | "-h" => Ok(Help),
        "parse" => {
            let path = project_path(&mut args, "parse")?;
            let mut edges = None;
            while let Some(argument) = args.next() {
                match argument.as_str() {
                    "--edges" => take_option(&mut args, &mut edges, "--edges", "a file")?,
                    _ => return Err(unexpected(&argument)),
                }
            }
            Ok(Parse { path, edges })
        }
        "render" => {
            let path = project_path(&mut args, "render")?;
            let mut edges = None;
            let mut output = None;
            let mut sources_only = false;
            let mut fold_below = FOLD_BELOW_LINES;
            while let Some(argument) = args.next() {
                match argument.as_str() {
                    "--sources-only" => sources_only = true,
                    "--fold-below" => {
                        fold_below = take_number(&mut args, "--fold-below")?;
                    }
                    "--edges" => take_option(&mut args, &mut edges, "--edges", "a file")?,
                    "--out" => {
                        take_option(&mut args, &mut output, "--out", "a directory")?
                    }
                    _ => return Err(unexpected(&argument)),
                }
            }
            let output = output
                .ok_or_else(|| Usage("render requires --out <dir>".into()))?;
            Ok(Render {
                path,
                output,
                edges,
                sources_only,
                fold_below,
            })
        }
        other => Err(Usage(format!("unknown command: {other}"))),
    }
}
fn project_path<I>(args: &mut I, command: &str) -> RustirResult<PathBuf>
where
    I: Iterator<Item = String>,
{
    args.next()
        .map(PathBuf::from)
        .ok_or_else(|| Usage(format!("{command} requires a project directory")))
}
fn take_option<I>(
    args: &mut I,
    slot: &mut Option<PathBuf>,
    flag: &str,
    what: &str,
) -> RustirResult<()>
where
    I: Iterator<Item = String>,
{
    let value = args
        .next()
        .ok_or_else(|| Usage(format!("{flag} requires {what}")))?;
    if slot.replace(PathBuf::from(value)).is_some() {
        return Err(Usage(format!("{flag} given more than once")));
    }
    Ok(())
}
fn take_number<I>(args: &mut I, flag: &str) -> RustirResult<usize>
where
    I: Iterator<Item = String>,
{
    let value = args
        .next()
        .ok_or_else(|| Usage(format!("{flag} requires a number")))?;
    value
        .parse()
        .map_err(|_| Usage(format!("{flag} requires a number, got {value}")))
}
fn unexpected(argument: &str) -> RustirError {
    Usage(format!("unexpected argument: {argument}"))
}
#[cfg(test)]
#[path = "test/args.rs"]
mod tests;
