# for_each

[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://rustup.rs)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A powerful Rust CLI tool for running shell commands in parallel across multiple items with real-time progress visualization and flexible output formats.

## ✨ Features

- 🚀 **Parallel Execution**: Run commands concurrently with configurable concurrency limits
- 📊 **Real-time Progress**: Beautiful progress bars and spinners for each task
- 🔄 **Flexible Input**: Accept items via command line arguments or stdin
- 📋 **Multiple Output Formats**: Human-readable, JSON, CSV, and YAML outputs
- ⏱️ **Performance Tracking**: Detailed timing and execution statistics
- 🎯 **Template-based Commands**: Use `{}` placeholders for dynamic command generation
- 🛡️ **Error Handling**: Comprehensive error reporting with full output capture

## 🚀 Quick Start

### Installation

```bash
# Clone the repository
git clone <repository-url>
cd for_each

# Build the project
cargo build --release

# Optional: Install globally
cargo install --path .
```

### Basic Usage

```bash
# Run a command for multiple items
for_each "echo 'Processing {}'" item1 item2 item3

# Use stdin input
echo -e "file1.txt\nfile2.txt\nfile3.txt" | for_each "wc -l {}" --stdin

# Get results in JSON format
for_each "ls -la {}" dir1 dir2 dir3 -o json

# Limit concurrency
for_each "sleep 1 && echo 'Done: {}'" task1 task2 task3 -c 2
```

## 📖 Command Line Interface

```
Run shell commands in parallel for a list of items

Usage: for_each [OPTIONS] <command> [items]...

Arguments:
  <command>   The shell command to run (use {} as placeholder for each item)
  [items]...  List of items to process (or use --stdin)

Options:
      --stdin                      Read items from stdin (one per line)
  -c, --concurrency <concurrency>  Maximum number of concurrent tasks [default: 4]
  -o, --output <output>            Output format [default: human] [possible values: human, json, csv, yaml]
  -h, --help                       Print help
```

## 📝 Examples

### File Operations

```bash
# Check file sizes for multiple files
for_each "du -h {}" *.txt

# Create backup copies
for_each "cp {} {}.backup" file1.txt file2.txt file3.txt

# Check if files exist
echo -e "config.json\npackage.json\nREADME.md" | for_each "test -f {} && echo 'EXISTS: {}' || echo 'MISSING: {}'" --stdin
```

### Network Operations

```bash
# Ping multiple hosts
for_each "ping -c 3 {}" google.com github.com stackoverflow.com

# Check HTTP status codes
for_each "curl -s -o /dev/null -w '%{http_code}' https://{}" example.com google.com github.com

# Download files concurrently
echo -e "file1.zip\nfile2.zip\nfile3.zip" | for_each "wget https://example.com/files/{}" --stdin -c 3
```

### Development Tasks

```bash
# Run tests for multiple packages
for_each "cd {} && npm test" package1 package2 package3

# Build Docker images
for_each "docker build -t myapp:{} -f {}/Dockerfile {}" v1.0 v1.1 v1.2

# Deploy to multiple environments
for_each "kubectl apply -f deployment-{}.yaml" staging production
```

### Data Processing

```bash
# Process CSV files
for_each "python process_data.py --input {} --output processed_{}" data1.csv data2.csv data3.csv

# Convert image formats
for_each "convert {} {}.png" *.jpg

# Compress files
for_each "gzip -c {} > {}.gz" *.log
```

### System Administration

```bash
# Check disk usage on multiple directories
for_each "du -sh {}" /var/log /tmp /home /opt

# Restart services
for_each "sudo systemctl restart {}" nginx mysql redis

# Check service status with JSON output
echo -e "nginx\nmysql\nredis" | for_each "systemctl is-active {}" --stdin -o json
```

## 📊 Output Formats

### Human Format (Default)

Perfect for interactive use with progress indicators and formatted summaries.

```bash
for_each "echo 'Hello {}'" world universe
```

```
🚀 Running 'echo 'Hello {}'' for 2 items with concurrency 4

📊 EXECUTION SUMMARY
═══════════════════════════════════════════════════════════════
📈 Statistics:
   Total items: 2
   ✅ Successful: 2
   ❌ Failed: 0
   ⏱️  Total time: 15ms
   📊 Average time per item: 7ms

✅ Successful items:
   • world (8ms)
   • universe (7ms)
```

### JSON Format

Structured data perfect for automation and further processing.

```bash
for_each "echo 'Hello {}'" world universe -o json
```

```json
[
  {
    "item": "world",
    "success": true,
    "output": "Hello world",
    "error": "",
    "duration": 8,
    "timestamp": 1755067400
  },
  {
    "item": "universe",
    "success": true,
    "output": "Hello universe",
    "error": "",
    "duration": 7,
    "timestamp": 1755067400
  }
]
```

### CSV Format

Ideal for spreadsheet analysis and data import.

```bash
for_each "wc -l {}" file1.txt file2.txt -o csv
```

```csv
item,success,output,error,duration_ms,timestamp
file1.txt,true,42 file1.txt,,12,1755067400
file2.txt,true,38 file2.txt,,10,1755067400
```

### YAML Format

Human-readable structured format great for configuration and documentation.

```bash
for_each "echo 'Status: {}'" online offline -o yaml
```

```yaml
- item: online
  success: true
  output: 'Status: online'
  error: ''
  duration: 8
  timestamp: 1755067400
- item: offline
  success: true
  output: 'Status: offline'
  error: ''
  duration: 7
  timestamp: 1755067400
```

## 🎯 Use Cases

### DevOps and CI/CD

- **Multi-environment deployments**: Deploy to staging, production, and test environments simultaneously
- **Service health checks**: Monitor multiple services across different hosts
- **Configuration validation**: Validate config files across multiple environments
- **Log analysis**: Process log files from different servers in parallel

### Development Workflows

- **Multi-package testing**: Run tests across multiple packages in a monorepo
- **Code quality checks**: Run linting, formatting, and security scans in parallel
- **Database migrations**: Apply migrations to multiple database instances
- **API testing**: Test multiple endpoints simultaneously

### Data Processing

- **Batch file processing**: Transform, validate, or analyze multiple data files
- **Image/video processing**: Apply filters or conversions to media files
- **Data migration**: Move data between systems in parallel
- **Report generation**: Generate reports for different time periods or regions

### System Administration

- **Server maintenance**: Update packages, restart services, or clean logs across multiple servers
- **Backup operations**: Create backups of multiple databases or filesystems
- **Security audits**: Run security scans across multiple systems
- **Performance monitoring**: Collect metrics from multiple sources

### Quality Assurance

- **Cross-browser testing**: Run tests across different browser configurations
- **Load testing**: Simulate load on multiple endpoints
- **Data validation**: Verify data consistency across multiple sources
- **Regression testing**: Run test suites across different environments

## ⚡ Advanced Usage

### Pipeline Integration

Combine with other Unix tools for powerful data processing pipelines:

```bash
# Process all JSON files in a directory
find . -name "*.json" | for_each "jq '.name' {}" --stdin -o csv > names.csv

# Check git repositories status
find ~/projects -name ".git" -type d | sed 's/\\.git$//' | for_each "cd {} && git status --porcelain" --stdin

# Analyze log files from multiple servers
cat server_list.txt | for_each "ssh {} 'tail -n 1000 /var/log/app.log | grep ERROR | wc -l'" --stdin -o json
```

### Error Handling and Monitoring

```bash
# Process files with detailed error reporting
for_each "python process.py {}" data/*.csv -o json | jq '.[] | select(.success == false)'

# Monitor command success rates
for_each "curl -f https://api.example.com/{}/health" service1 service2 service3 -o csv | awk -F, 'NR>1 {if($2=="true") success++; total++} END {print "Success rate: " (success/total)*100 "%"}'
```

### Performance Optimization

```bash
# Adjust concurrency based on system resources
for_each "intensive_task {}" $(seq 1 100) -c $(nproc)

# Monitor resource usage during execution
(for_each "cpu_intensive_task {}" task1 task2 task3 -c 1 &)
watch -n 1 'ps aux | grep cpu_intensive_task'
```

## 🔧 Configuration

### Environment Variables

While `for_each` doesn't use environment variables directly, you can leverage them in your commands:

```bash
# Use environment variables in commands
export API_KEY="your-api-key"
for_each "curl -H 'Authorization: Bearer $API_KEY' https://api.example.com/{}" endpoint1 endpoint2 endpoint3
```

### Concurrency Guidelines

- **CPU-bound tasks**: Use `$(nproc)` or `$(sysctl -n hw.ncpu)` for optimal CPU utilization
- **I/O-bound tasks**: Can often handle higher concurrency (8-16 or more)
- **Network requests**: Consider rate limits and server capacity (4-8 recommended)
- **Memory-intensive tasks**: Monitor system memory and adjust accordingly

## 📈 Performance Tips

1. **Right-size concurrency**: Too high can overwhelm the system; too low wastes resources
2. **Use appropriate output formats**: JSON/CSV are faster for large datasets than human format
3. **Batch operations**: Group related commands to reduce overhead
4. **Monitor resource usage**: Watch CPU, memory, and network utilization during execution
5. **Handle large inputs**: For thousands of items, consider chunking or streaming approaches

## 🤝 Contributing

Contributions are welcome! Please feel free to submit issues, feature requests, or pull requests.

### Development Setup

```bash
# Clone and build
git clone <repository-url>
cd for_each
cargo build

# Run tests
cargo test

# Check formatting
cargo fmt --check

# Run clippy
cargo clippy
```

## 🧪 Testing

The project includes comprehensive test coverage with 31 tests covering all major functionality:

- **13 Unit Tests**: Core functionality, command execution, output formatting
- **18 Integration Tests**: CLI interface, output formats, stdin input, error handling

### Running Tests

```bash
# Run all tests
cargo test

# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --test integration_tests

# Run with output
cargo test -- --nocapture
```

### Test Coverage

- ✅ All output formats (Human, JSON, CSV, YAML)
- ✅ Stdin and command-line input methods
- ✅ Error handling and edge cases
- ✅ Concurrent execution scenarios
- ✅ Performance and timing validation
- ✅ Real-world use case scenarios

See [`tests/README.md`](tests/README.md) for detailed test documentation.

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🙏 Acknowledgments

- Built with [Rust](https://rust-lang.org) for performance and safety
- Uses [Tokio](https://tokio.rs) for async/parallel execution
- Progress indicators powered by [indicatif](https://github.com/console-rs/indicatif)
- CLI parsing with [clap](https://github.com/clap-rs/clap)

---

**Happy parallel processing! 🚀**