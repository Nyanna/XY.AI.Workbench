use std::env;
use std::error::Error;
use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use xy_ai_rag::{DeviceClass, DeviceSelection, DeviceStats, Precision, Resident, ResidentConfig};

const USAGE: &str = "Usage:\n  turn_on index <index_dir> <name> <root> [--devices cpu|gpu|dual]\n  turn_on search <index_dir> <name> <query> [--top-k N] [--devices cpu|gpu|dual] [--repeat N]\n\n--repeat runs the same query on one open Resident (default: 1).";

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
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--devices" => {
                config.devices = match required(&mut args, "--devices value")?.as_str() {
                    "cpu" => DeviceSelection::CpuOnly,
                    "gpu" => DeviceSelection::GpuOnly,
                    "dual" => DeviceSelection::Dual,
                    other => return Err(invalid(format!("unknown device mode: {other}")).into()),
                };
            }
            "--top-k" if !indexing => top_k = positive(&mut args, &flag)?,
            "--repeat" if !indexing => repeat = positive(&mut args, &flag)?,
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
        let report = resident.index_tree(&name, Path::new(&input))?;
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
            let hits = resident.search(&name, &input, top_k, Precision::MOST_PRECISE)?;
            println!(
                "Search {attempt} elapsed: {:.3} ms",
                started.elapsed().as_secs_f64() * 1_000.0
            );
            println!("Rank\tScore\tPath:Lines [end exclusive]\tSnippet");
            for (position, hit) in hits.iter().enumerate() {
                println!(
                    "{}\t{:.6}\t{}:{}-{}\t{}{:?}",
                    position + 1,
                    hit.score,
                    hit.path.display(),
                    hit.line_range.start,
                    hit.line_range.end,
                    if hit.stale { "[stale] " } else { "" },
                    hit.snippet,
                );
            }
        }
    }
    print_stats(resident.stats());
    resident.shutdown()?;
    Ok(())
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
