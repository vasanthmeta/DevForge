# Architecture

DevForge is a Rust workspace. Applications live in `apps/`; reusable libraries live in `crates/`.

## LogForge components

- **logforge-cli** — command-line interface and orchestration.
- **logforge-core** — shared log-level types and classification.
- **logforge-parser** — future structured and format-aware parsing.
- **logforge-search** — future text and regular-expression matching.
- **logforge-export** — future CSV, JSON, and HTML output.

## Data flow

The CLI opens a file and reads it incrementally through buffered I/O. Each line is classified and filtered before it is printed. The design avoids loading the entire source file into memory.

Future parsers and search strategies should preserve this streaming model.
