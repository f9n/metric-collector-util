# Metric Collector Util

A command-line diagnostic tool for monitoring and troubleshooting metric collection systems. Performs cluster-wide health checks, identifies failing targets, and aggregates errors for quick root cause analysis.

## Supported Systems

Currently supported:
- ✅ **Grafana Alloy** - Full cluster diagnostics with automatic peer discovery

Planned support:
- ⏳ Prometheus
- ⏳ OpenTelemetry Collector
- ⏳ Fluent-bit
- ⏳ Vector

## Installation & Usage

### Option 1: Docker (Recommended)

```bash
docker run --rm ghcr.io/f9n/metric-collector-util:latest \
  alloy diagnose --url http://your-alloy:12345
```

Use a specific version:
```bash
docker run --rm ghcr.io/f9n/metric-collector-util:1.0.0 \
  alloy diagnose --url http://your-alloy:12345 --errors-only
```

### Option 2: Pre-built Binary

Download the latest release:

```bash
# Linux AMD64
wget https://github.com/f9n/metric-collector-util/releases/latest/download/metric-collector-util-linux-amd64.tar.gz
tar xzf metric-collector-util-linux-amd64.tar.gz

# macOS ARM64 (Apple Silicon)
wget https://github.com/f9n/metric-collector-util/releases/latest/download/metric-collector-util-darwin-arm64.tar.gz
tar xzf metric-collector-util-darwin-arm64.tar.gz

# Run diagnostics
./metric-collector-util alloy diagnose --url http://your-alloy:12345
```

### Option 3: Build from Source

```bash
git clone https://github.com/f9n/metric-collector-util.git
cd metric-collector-util
cargo build --release
./target/release/metric-collector-util --help
```

## Usage Examples

### List Cluster Peers

```bash
metric-collector-util alloy peers list --url http://localhost:12345
```

### Diagnose Entire Cluster

Automatically discovers all peers and scans their targets:

```bash
metric-collector-util alloy diagnose --url http://localhost:12345
```

### Show Only Errors

Filter output to display only unhealthy targets:

```bash
metric-collector-util alloy diagnose --url http://localhost:12345 --errors-only
```

### JSON Output

Perfect for integration with monitoring systems:

```bash
metric-collector-util alloy diagnose \
  --url http://localhost:12345 \
  --output-format json > report.json
```

### Filter by Component

Diagnose specific components only:

```bash
metric-collector-util alloy diagnose \
  --url http://localhost:12345 \
  --component node_exporter
```

### Verbose Debug Mode

See detailed information about the scanning process:

```bash
metric-collector-util alloy diagnose \
  --url http://localhost:12345 \
  --verbose
```

## Example Output

```
🔍 Discovering Alloy cluster peers...
✓ Found 6 peers in the cluster

📊 Scanning peer 1/6: alloy-node-1 (http://192.168.1.10:12345)
  → Found 428 target(s) in module: consul_service_collect_v1.process_exporter
  ✓ Found 428 targets (423↑ 5↓)

Summary
─────────────────────────────────
Total Targets:     2624
Healthy Targets:   2590
Unhealthy Targets: 34

Error Summary
─────────────────────────────────

Error: dial tcp 10.85.216.124:9256: connect: connection refused
Affected targets (5):
  • process-exporter/svc1
  • process-exporter/svc2
  ...

Target Details
─────────────────────────────────
╭─────────────────┬──────────────────┬──────────────────┬────────┬────────┬─────────────╮
│ Alloy Instance  │ Alloy Component  │ Target URL       │ Job    │ Health │ Last Error  │
├─────────────────┼──────────────────┼──────────────────┼────────┼────────┼─────────────┤
│ 192.168.1.10    │ prometheus.scrape│ 10.85.216.124:.. │ node   │ down   │ connection..│
╰─────────────────┴──────────────────┴──────────────────┴────────┴────────┴─────────────╯
```

## Command Reference

### Global Options

- `--help` - Display help information
- `--version` - Display version information

### Alloy Commands

#### `alloy peers list`

Lists all peers in an Alloy cluster.

**Options:**
- `--url <URL>` - Alloy instance URL (default: http://localhost:12345)

#### `alloy diagnose`

Scans all targets across the entire Alloy cluster.

**Options:**
- `--url <URL>` - Alloy instance URL (default: http://localhost:12345)
- `--component <NAME>` - Filter by component name
- `--errors-only` - Show only unhealthy targets
- `--output-format <FORMAT>` - Output format: table or json (default: table)
- `-v, --verbose` - Enable verbose debug logging

## Development

### Running Tests

```bash
cargo test
```

### Running in Development Mode

```bash
cargo run -- alloy diagnose --url http://localhost:12345 --verbose
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

### Development Guidelines

1. Follow Rust best practices and idiomatic code style
2. Add tests for new features
3. Update documentation for API changes
4. Ensure `cargo clippy` passes without warnings
5. Format code with `cargo fmt`
