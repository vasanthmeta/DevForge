use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use logforge_core::{detect_level, LogLevel};

#[derive(Debug, Parser)]
#[command(name = "logforge", version, about = "Fast, streaming log analysis")]
struct Args {
    /// Log file to inspect
    file: PathBuf,

    /// Keep only entries at this level
    #[arg(long, value_enum)]
    level: Option<LevelArg>,

    /// Keep only lines containing this text (case-insensitive)
    #[arg(long)]
    contains: Option<String>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum LevelArg {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl From<LevelArg> for LogLevel {
    fn from(value: LevelArg) -> Self {
        match value {
            LevelArg::Error => Self::Error,
            LevelArg::Warn => Self::Warn,
            LevelArg::Info => Self::Info,
            LevelArg::Debug => Self::Debug,
            LevelArg::Trace => Self::Trace,
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let file = File::open(&args.file)
        .with_context(|| format!("cannot open {}", args.file.display()))?;
    let reader = BufReader::new(file);
    let needle = args.contains.as_deref().map(str::to_lowercase);

    let mut scanned = 0_u64;
    let mut matched = 0_u64;

    for (index, line) in reader.lines().enumerate() {
        let line = line.with_context(|| format!("failed reading line {}", index + 1))?;
        scanned += 1;

        if let Some(required) = args.level {
            if detect_level(&line) != Some(required.into()) {
                continue;
            }
        }

        if let Some(ref required) = needle {
            if !line.to_lowercase().contains(required) {
                continue;
            }
        }

        matched += 1;
        println!("{:>8} | {}", index + 1, line);
    }

    eprintln!(
        "\nScanned {} lines; displayed {} matching lines.",
        scanned, matched
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_argument_maps_to_core_level() {
        assert_eq!(LogLevel::from(LevelArg::Error), LogLevel::Error);
    }
}
