use std::env;
use std::error::Error;
use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;
use xy_ai_rag::{
    DeviceClass, DeviceSelection, DeviceStats, Precision, Resident, ResidentConfig,
};
use std::time::Duration;
use std::thread;
use std::sync::mpsc;
use xy_ai_rag::OpClass;
use xy_ai_rag::IndexReport;
use xy_ai_rag::ResidentError;
use xy_ai_rag::TaskOptions;
const USAGE: &str = "Usage:\n  turn_on index <index_dir> <name> <root> [--devices cpu|gpu|dual] [--sample-seconds N] [--precision <0..255>]\n  turn_on search <index_dir> <name> <query> [--top-k N] [--devices cpu|gpu|dual] [--repeat N] [--precision <0..255>]\n\n--repeat runs the same query on one open Resident (default: 1).";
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
    let mut args = env::args().skip(1);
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
    let index_dir = required(&mut args, "index_dir")?;
    let name = required(&mut args, "name")?;
    let input = required(&mut args, if indexing { "root" } else { "query" })?;
    let mut config = ResidentConfig::new("./model/multilingual-e5-small", index_dir);
    let mut top_k = 5;
    let mut repeat = 1;
    let mut options = TaskOptions::default();
    let mut sample = None;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--devices" => {
                config.devices = match required(&mut args, "--devices value")?.as_str() {
                    "cpu" => DeviceSelection::CpuOnly,
                    "gpu" => DeviceSelection::GpuOnly,
                    "dual" => DeviceSelection::Dual,
                    other => {
                        return Err(
                            invalid(format!("unknown device mode: {other}")).into(),
                        );
                    }
                };
            }
            "--sample-seconds" if indexing => {
                sample = Some(Duration::from_secs(positive(&mut args, &flag)? as u64));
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
        let report = index_tree(&resident, &name, Path::new(&input), sample, options)?;
        let secs = report.elapsed.as_secs_f64();
        println!("IndexReport: {report:?}");
        if secs > 0.0 {
            println!("Ingest throughput: {:.2} chunks/s", report.chunks as f64 / secs);
        }
        let started = Instant::now();
        resident.save(&name)?;
        println!("Save elapsed: {:.3} ms", started.elapsed().as_secs_f64() * 1_000.0);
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
fn index_tree(
    resident: &Resident,
    name: &str,
    root: &Path,
    sample: Option<Duration>,
    options: TaskOptions,
) -> Result<IndexReport, ResidentError> {
    let Some(interval) = sample else {
        return resident.index_tree(name, root, options);
    };
    let (done, stop) = mpsc::channel::<()>();
    let start = Instant::now();
    thread::scope(|scope| {
        scope
            .spawn(move || {
                let mut last_time = 0.0;
                let mut last = [0; 3];
                loop {
                    let done = stop.recv_timeout(interval)
                        != Err(mpsc::RecvTimeoutError::Timeout);
                    let time = start.elapsed().as_secs_f64();
                    let mut totals = [0; 3];
                    for (device, op, count) in resident.stats().ops {
                        match (device, op) {
                            (DeviceClass::Cpu, OpClass::Embedding) => totals[0] += count,
                            (DeviceClass::Gpu(_), OpClass::Embedding) => {
                                totals[1] += count;
                            }
                            (_, OpClass::IndexWrite) => totals[2] += count,
                            _ => {}
                        }
                    }
                    let [cpu, gpu, writes] = std::array::from_fn(|i| {
                        totals[i] - last[i]
                    });
                    println!(
                        "Ingest {last_time:.3}..{time:.3}s: embedding CPU +{cpu}, GPU +{gpu}; writes +{writes} ({:.2} chunks/s)",
                        writes as f64 / (time - last_time)
                    );
                    if done {
                        break;
                    }
                    last_time = time;
                    last = totals;
                }
            });
        let result = resident.index_tree(name, root, options);
        drop(done);
        result
    })
}
fn print_stats(stats: DeviceStats) {
    println!("DeviceStats:");
    println!("{:<10} {:<20} {:>12}", "Device", "Operation", "Count");
    let mut ops = stats.ops;
    ops.sort_unstable();
    for (device, op, count) in ops {
        let device = match device {
            DeviceClass::Cpu => "cpu".to_owned(),
            DeviceClass::Gpu(ordinal) => format!("gpu:{ordinal}"),
        };
        println!("{device:<10} {:<20} {count:>12}", format!("{op:?}"));
    }
}
fn required(args: &mut impl Iterator<Item = String>, name: &str) -> io::Result<String> {
    args.next().ok_or_else(|| invalid(format!("missing {name}")))
}
fn positive(args: &mut impl Iterator<Item = String>, flag: &str) -> io::Result<usize> {
    required(args, flag)?
        .parse::<usize>()
        .ok()
        .filter(|&value| value > 0)
        .ok_or_else(|| invalid(format!("{flag} requires a positive integer")))
}
fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}
