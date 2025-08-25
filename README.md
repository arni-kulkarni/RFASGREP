# RFASGREP

A lightweight FASTQ/FASTA search tool written in Rust, designed for speed and simplicity. This initial version provides fast sequence searching using SIMD acceleration.

## Installation

To install rfasgrep, you'll need the Rust programming language installed on your system. Once Rust is installed, clone this repository and build the tool using Cargo, Rust's package manager. Navigate to the project directory and run `cargo build --release` to compile the tool. The resulting binary will be located in the `target/release/` directory.

## Usage

rfasgrep is used from the command line with two required arguments: the search pattern and the input file. The basic syntax is `rfasgrep <PATTERN> <INPUT>`. The tool automatically detects and handles both uncompressed and gzip-compressed FASTQ files. For example, to search for the sequence "ATG" in a file called `sequences.fastq`, you would run: `rfasgrep "ATG" sequences.fastq`. The tool will output all matching reads in standard FASTQ format, making it easy to pipe results to other bioinformatics tools or redirect to a file.

This initial version focuses on exact pattern matching within sequence data, providing a foundation for future enhancements like regular expression support, quality score filtering, and additional search options.
