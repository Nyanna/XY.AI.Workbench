use std::env::{args as env_args, current_exe};
use std::error::Error;
use std::io::{Error as IoError, Result as IoResult};
use std::io::ErrorKind::InvalidInput;
use std::path::Path;
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::sync::mpsc::RecvTimeoutError::Timeout;
use std::thread::scope;
use std::time::{Duration, Instant};
use xy_ai_rag::DeviceClass::{Cpu, Gpu};
use xy_ai_rag::DeviceSelection::{CpuOnly, Dual, GpuOnly};
use std::ffi::OsStr;
use std::path::{absolute, PathBuf};
#[path = "resident/index_status.rs"]
mod index_status;
use index_status::estimate_seconds;
use std::sync::Mutex;
use xy_ai_rag::IndexProgress;
use xy_ai_rag::OpClass::Embedding;
use xy_ai_rag::{
    DeviceStats, Precision, Resident, ResidentConfig, ResidentError, TaskOptions,
};
const USAGE: &str = "Usage:\n  resident index <index_path> <root> [--devices cpu|gpu|dual] [--sample-seconds N] [--precision <0..255>]\n  resident search <index_path> <query> [--top-k N] [--devices cpu|gpu|dual] [--repeat N] [--precision <0..255>]\n\n<index_path> can be relative or absolute; .parquet is optional.\n--sample-seconds sets the index status interval (default: 5).\n--repeat runs the same query on one open Resident (default: 1).";
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}
fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env_args().skip(1);
    let command = required(&mut args, "command")?;
    if matches!(command.as_str(), "-h" | "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let indexing = match command.as_str() {
        "index" => true,
        "search" => false,
        _ => return Err(invalid(format!("unknown command: {command}")).into()),
    };
    let (index_dir, name) = index_location(&required(&mut args, "index_path")?)?;
    let input = required(&mut args, if indexing { "root" } else { "query" })?;
    let executable = current_exe()?;
    let profile_dir = executable
        .parent()
        .ok_or_else(|| IoError::other("executable has no parent directory"))?;
    let model_dir = profile_dir.join("../../model/multilingual-e5-small");
    let mut config = ResidentConfig::new(model_dir, index_dir);
    let mut top_k = 5;
    let mut repeat = 1;
    let mut options = TaskOptions::default();
    let mut sample = Duration::from_secs(5);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--devices" => {
                config.devices = match required(&mut args, "--devices value")?.as_str() {
                    "cpu" => CpuOnly,
                    "gpu" => GpuOnly,
                    "dual" => Dual,
                    other => {
                        return Err(
                            invalid(format!("unknown device mode: {other}")).into(),
                        );
                    }
                };
            }
            "--sample-seconds" if indexing => {
                sample = Duration::from_secs(positive(&mut args, &flag)? as u64);
            }
            "--top-k" if !indexing => top_k = positive(&mut args, &flag)?,
            "--repeat" if !indexing => {
                repeat = positive(&mut args, &flag)?;
            }
            "--precision" => {
                let value = required(&mut args, "--precision value")?;
                let level = value
                    .parse::<u8>()
                    .map_err(|_| {
                        invalid(
                            format!(
                                "--precision expects a level in 0..255, got {value:?}"
                            ),
                        )
                    })?;
                options.precision = Precision::new(level);
            }
            _ => return Err(invalid(format!("unexpected argument: {flag}")).into()),
        }
    }
    if indexing {
        config.indexes.push(name.clone());
    }
    println!("Devices: {:?}", config.devices);
    let started = Instant::now();
    let resident = Resident::open(config)?;
    println!("Open elapsed: {:.3} ms", started.elapsed().as_secs_f64() * 1_000.0);
    if indexing {
        index_and_save(&resident, &name, Path::new(&input), sample, options)?;
    } else {
        println!("Query: {input:?}");
        for attempt in 1..=repeat {
            let started = Instant::now();
            let hits = resident.search(&name, &input, top_k, options)?;
            println!(
                "Search {attempt} elapsed: {:.3} ms", started.elapsed().as_secs_f64() *
                1_000.0
            );
            println!("Rank\tScore\tPath:Lines [end exclusive]\tSnippet");
            for (position, hit) in hits.iter().enumerate() {
                println!(
                    "{}\t{:.6}\t{}:{}-{}\t{}{:?}", position + 1, hit.score, hit.path
                    .display(), hit.line_range.start, hit.line_range.end, if hit.stale {
                    "[stale] " } else { "" }, hit.snippet,
                );
            }
        }
    }
    print_stats(resident.stats());
    resident.shutdown()?;
    Ok(())
}
fn index_location(input: &str) -> IoResult<(PathBuf, String)> {
    let invalid_path = || invalid(format!("invalid index path: {input:?}"));
    let path = Path::new(input);
    let name = path.file_name().and_then(OsStr::to_str).ok_or_else(&invalid_path)?;
    let name = name.strip_suffix(".parquet").unwrap_or(name);
    if matches!(name, "" | "." | "..") || name.contains('\\') {
        return Err(invalid_path());
    }
    let absolute_path = absolute(path)?;
    let dir = absolute_path.parent().ok_or_else(invalid_path)?;
    Ok((dir.to_path_buf(), name.to_owned()))
}
fn index_and_save(
    resident: &Resident,
    name: &str,
    root: &Path,
    interval: Duration,
    options: TaskOptions,
) -> Result<(), ResidentError> {
    let state = Mutex::new(Some(IndexProgress::default()));
    let start = Instant::now();
    scope(|scope| {
        let (done, stop) = channel::<()>();
        let state = &state;
        scope
            .spawn(move || {
                let mut last_time = 0.0;
                let mut last_writes = 0;
                let mut last_embeddings = [0_u64; 2];
                while let Err(Timeout) = stop.recv_timeout(interval) {
                    let time = start.elapsed().as_secs_f64();
                    let progress = *state.lock().unwrap();
                    let Some(progress) = progress else {
                        println!("Index status {time:.1}s: saving index; ETA unknown");
                        continue;
                    };
                    let mut embeddings = [0_u64; 2];
                    for (device, op, count) in resident.stats().ops {
                        match (device, op) {
                            (Cpu, Embedding) => embeddings[0] += count,
                            (Gpu(_), Embedding) => embeddings[1] += count,
                            _ => {}
                        }
                    }
                    let cpu = embeddings[0].saturating_sub(last_embeddings[0]);
                    let gpu = embeddings[1].saturating_sub(last_embeddings[1]);
                    let writes = progress.chunks_written.saturating_sub(last_writes);
                    let rate = writes as f64 / (time - last_time);
                    let average = progress.chunks_written as f64 / time;
                    let eta = estimate_seconds(progress, average)
                        .map_or_else(
                            || "unknown".to_owned(),
                            |secs| format!("~{:.0}s", secs.ceil()),
                        );
                    let files = progress
                        .files_total
                        .map_or_else(
                            || "discovering file candidates".to_owned(),
                            |total| {
                                format!(
                                    "files prepared {}/{total}", progress.files_prepared
                                )
                            },
                        );
                    println!(
                        "Index status {time:.1}s: {files}; {} chunks written; {rate:.2} chunks/s (avg {average:.2}); ETA {eta}; embedding CPU +{cpu}, GPU +{gpu}",
                        progress.chunks_written,
                    );
                    last_time = time;
                    last_writes = progress.chunks_written;
                    last_embeddings = embeddings;
                }
            });
        let report = resident
            .index_tree_with_progress(
                name,
                root,
                options,
                |progress| {
                    *state.lock().unwrap() = Some(progress);
                },
            )?;
        *state.lock().unwrap() = None;
        let secs = report.elapsed.as_secs_f64();
        println!("IndexReport: {report:?}");
        if secs > 0.0 {
            println!("Ingest throughput: {:.2} chunks/s", report.chunks as f64 / secs);
        }
        let started = Instant::now();
        resident.save(name)?;
        drop(done);
        println!("Save elapsed: {:.3} ms", started.elapsed().as_secs_f64() * 1_000.0);
        Ok(())
    })
}
fn print_stats(stats: DeviceStats) {
    println!("DeviceStats:");
    println!("{:<10} {:<20} {:>12}", "Device", "Operation", "Count");
    let mut ops = stats.ops;
    ops.sort_unstable();
    for (device, op, count) in ops {
        let device = match device {
            Cpu => "cpu".to_owned(),
            Gpu(ordinal) => format!("gpu:{ordinal}"),
        };
        println!("{device:<10} {:<20} {count:>12}", format!("{op:?}"));
    }
}
fn required(args: &mut impl Iterator<Item = String>, name: &str) -> IoResult<String> {
    args.next().ok_or_else(|| invalid(format!("missing {name}")))
}
fn positive(args: &mut impl Iterator<Item = String>, flag: &str) -> IoResult<usize> {
    required(args, flag)?
        .parse::<usize>()
        .ok()
        .filter(|&value| value > 0)
        .ok_or_else(|| invalid(format!("{flag} requires a positive integer")))
}
fn invalid(message: impl Into<String>) -> IoError {
    IoError::new(InvalidInput, message.into())
}
