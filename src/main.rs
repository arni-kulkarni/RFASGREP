use anyhow::{Context, Result};
use clap::Parser;
use memchr::memmem::Finder;
use needletail::parse_fastx_file;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "rfasgrep", about = "A blindingly fast FASTQ grepper in Rust.", version)]
struct Opt {
    pattern: String,

    /// gzip files allowed
    input: PathBuf,
}

fn main() -> Result<()> {
    let opt = Opt::parse();

    let finder = Finder::new(&opt.pattern);

    // needletail 
    let mut reader = parse_fastx_file(&opt.input)
        .with_context(|| format!("Failed to read file: {:?}", &opt.input))?;

    while let Some(record) = reader.next() {
        let record = record?; 

        let seq = record.seq();
        let seq_slice: &[u8] = &seq; 

        if finder.find(seq_slice).is_some() {
            // back to a string to print
            println!(
                "@{}\n{}\n+\n{}",
                String::from_utf8_lossy(record.id()),
                String::from_utf8_lossy(seq_slice), 
                String::from_utf8_lossy(record.qual().unwrap_or(b"")),
            );
        }
    }

    Ok(())
}