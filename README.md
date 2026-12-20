# DevForge

**Small tools. Big productivity.**

DevForge is an open-source collection of lightweight developer productivity tools built with Rust.

## Projects

| Project | Description | Status |
|---|---|---|
| [LogForge](./apps/logforge-cli) | Fast, memory-efficient log analysis for developers and QA engineers | 🚧 MVP |

## LogForge

LogForge is a streaming log analyzer designed to inspect large application log files without loading the entire file into memory.

### Planned capabilities

- Stream large files using buffered I/O
- Filter by `ERROR`, `WARN`, `INFO`, `DEBUG`, and `TRACE`
- Search with plain text and regular expressions
- Display matching line numbers
- Export filtered results
- Follow a growing log file (`--follow`)
- Summarize log-level counts

### Quick start

Prerequisites: [Rust](https://www.rust-lang.org/tools/install) (stable).

```bash
git clone https://github.com/vasanthmeta/DevForge.git
cd DevForge
cargo build --workspace
cargo test --workspace
```

Run LogForge:

```bash
cargo run -p logforge-cli -- --help
cargo run -p logforge-cli -- examples/sample.log
cargo run -p logforge-cli -- examples/sample.log --level error
cargo run -p logforge-cli -- examples/sample.log --contains "connection refused"
```

### Design principles

1. **Streaming first:** memory use should not scale with total file size.
2. **Safe by default:** read-only analysis; never modify source logs.
3. **Useful output:** clear terminal results and exportable reports.
4. **Portable:** cross-platform Rust core, Windows-first user experience.
5. **Privacy-friendly:** local processing; no telemetry or account required.

## Workspace layout

```text
DevForge/
├── apps/
│   └── logforge-cli/
├── crates/
│   ├── logforge-core/
│   ├── logforge-parser/
│   ├── logforge-search/
│   └── logforge-export/
├── docs/
├── examples/
├── .github/
│   ├── ISSUE_TEMPLATE/
│   └── workflows/
├── Cargo.toml
├── rust-toolchain.toml
├── LICENSE
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
└── SECURITY.md
```

## Roadmap

### v0.1.0 — CLI foundation
- [x] Workspace and crate boundaries
- [x] Stream a file line by line
- [x] Filter by log level
- [x] Plain-text search
- [ ] Regex search
- [ ] Summary counts
- [ ] CSV export
- [ ] Benchmarks and large-file tests

### v0.2.0 — Investigation features
- [ ] Timestamp range filtering
- [ ] Context lines before/after matches
- [ ] Follow/tail mode
- [ ] JSON Lines parser
- [ ] Configurable output formats

### v0.3.0 — Desktop preview
- [ ] Tauri desktop shell
- [ ] Virtualized log viewer
- [ ] Saved filters
- [ ] Exportable HTML report

## Contributing

Contributions are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md), check open issues, and submit a focused pull request.

## License

Licensed under the MIT License. See [LICENSE](LICENSE).
