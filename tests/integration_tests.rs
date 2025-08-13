use assert_cmd::prelude::*;
use predicates::prelude::*;
use std::process::Command;
use tempfile::NamedTempFile;
use std::io::Write;

#[test]
fn test_basic_command_execution() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo")
    .arg("item1")
    .arg("item2")
    .arg("-o")
    .arg("json");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("item1"))
        .stdout(predicate::str::contains("item2"))
        .stdout(predicate::str::contains("\"success\": true"));
}

#[test]
fn test_template_replacement() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo 'Hello {}'")
        .arg("world")
        .arg("universe")
        .arg("-o")
        .arg("json");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Hello world"))
        .stdout(predicate::str::contains("Hello universe"));
}

#[test]
fn test_json_output_format() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo 'test'")
        .arg("item1")
        .arg("-o")
        .arg("json");

    let output = cmd.assert().success().get_output().stdout.clone();
    let output_str = String::from_utf8(output).unwrap();
    
    // Should be valid JSON
    let _parsed: serde_json::Value = serde_json::from_str(&output_str).unwrap();
    
    // Should contain expected fields
    assert!(output_str.contains("\"item\""));
    assert!(output_str.contains("\"success\""));
    assert!(output_str.contains("\"output\""));
    assert!(output_str.contains("\"error\""));
    assert!(output_str.contains("\"duration\""));
    assert!(output_str.contains("\"timestamp\""));
}

#[test]
fn test_csv_output_format() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo 'test'")
        .arg("item1")
        .arg("item2")
        .arg("-o")
        .arg("csv");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("item,success,output,error,duration_ms,timestamp"))
        .stdout(predicate::str::contains("item1,true,test"))
        .stdout(predicate::str::contains("item2,true,test"));
}

#[test]
fn test_yaml_output_format() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo 'test'")
        .arg("item1")
        .arg("-o")
        .arg("yaml");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("- item: item1"))
        .stdout(predicate::str::contains("success: true"))
        .stdout(predicate::str::contains("output: test"));
}

#[test]
fn test_human_output_format() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo 'test'")
        .arg("item1")
        .arg("-o")
        .arg("human");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("EXECUTION SUMMARY"))
        .stdout(predicate::str::contains("Total items: 1"))
        .stdout(predicate::str::contains("Successful: 1"));
}

#[test]
fn test_stdin_input() {
    use std::io::Write;
    use std::process::{Command as StdCommand, Stdio};
    
    let mut child = StdCommand::new("cargo")
        .args(&["run", "--", "echo 'Processing {}'", "--stdin", "-o", "json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    {
        let stdin = child.stdin.as_mut().unwrap();
        stdin.write_all(b"item1\nitem2\nitem3\n").unwrap();
    }
    child.stdin.take();

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Processing item1"));
    assert!(stdout.contains("Processing item2"));
    assert!(stdout.contains("Processing item3"));
}

#[test]
fn test_stdin_with_empty_lines() {
    use std::io::Write;
    use std::process::{Command as StdCommand, Stdio};
    
    let mut child = StdCommand::new("cargo")
        .args(&["run", "--", "echo '{}'", "--stdin", "-o", "json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    {
        let stdin = child.stdin.as_mut().unwrap();
        stdin.write_all(b"item1\n\nitem2\n\n\nitem3\n").unwrap();
    }
    child.stdin.take();

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    
    let stdout = String::from_utf8(output.stdout).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    
    // Should only have 3 items (empty lines filtered out)
    assert_eq!(parsed.as_array().unwrap().len(), 3);
}

#[test]
fn test_concurrency_option() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo '{}'")
        .arg("item1")
        .arg("item2")
        .arg("item3")
        .arg("-c")
        .arg("1")  // Concurrency 1
        .arg("-o")
        .arg("json");

    cmd.assert().success();
}

#[test]
fn test_failed_commands() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("exit 1")  // Command that always fails
        .arg("item1")
        .arg("item2")
        .arg("-o")
        .arg("json");

    let output = cmd.assert().success().get_output().stdout.clone();
    let output_str = String::from_utf8(output).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output_str).unwrap();
    
    // All items should have success: false
    for item in parsed.as_array().unwrap() {
        assert_eq!(item["success"], false);
    }
}

#[test]
fn test_mixed_success_failure() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("test {} = 'success' && echo 'OK' || exit 1")
        .arg("success")
        .arg("failure")
        .arg("-o")
        .arg("json");

    let output = cmd.assert().success().get_output().stdout.clone();
    let output_str = String::from_utf8(output).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output_str).unwrap();
    
    let results = parsed.as_array().unwrap();
    assert_eq!(results.len(), 2);
    
    // One should succeed, one should fail
    let successes = results.iter().filter(|r| r["success"] == true).count();
    let failures = results.iter().filter(|r| r["success"] == false).count();
    
    assert_eq!(successes, 1);
    assert_eq!(failures, 1);
}

#[test]
fn test_command_with_output_and_error() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo 'stdout message' && echo 'stderr message' >&2")
        .arg("item1")
        .arg("-o")
        .arg("json");

    let output = cmd.assert().success().get_output().stdout.clone();
    let output_str = String::from_utf8(output).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output_str).unwrap();
    
    let result = &parsed.as_array().unwrap()[0];
    assert!(result["output"].as_str().unwrap().contains("stdout message"));
    assert!(result["error"].as_str().unwrap().contains("stderr message"));
}

#[test]
fn test_help_flag() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Run shell commands in parallel"))
        .stdout(predicate::str::contains("Usage:"))
        .stdout(predicate::str::contains("--stdin"))
        .stdout(predicate::str::contains("--output"));
}

#[test]
fn test_invalid_output_format() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo 'test'")
        .arg("item1")
        .arg("-o")
        .arg("invalid");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid value"));
}

#[test]
fn test_no_items_without_stdin() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("echo 'test'");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Either provide items as arguments or use --stdin"));
}

#[test]
fn test_large_concurrent_workload() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    let items: Vec<String> = (1..=20).map(|i| format!("item{}", i)).collect();
    
    cmd.arg("sleep 0.01 && echo 'Processed {}'")
        .args(&items)
        .arg("-c")
        .arg("8")  // High concurrency
        .arg("-o")
        .arg("json");

    let output = cmd.assert().success().get_output().stdout.clone();
    let output_str = String::from_utf8(output).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output_str).unwrap();
    
    // Should have processed all 20 items successfully
    let results = parsed.as_array().unwrap();
    assert_eq!(results.len(), 20);
    
    for result in results {
        assert_eq!(result["success"], true);
    }
}

#[test]
fn test_file_operations() {
    // Create temporary files
    let temp1 = NamedTempFile::new().unwrap();
    let temp2 = NamedTempFile::new().unwrap();
    
    writeln!(temp1.as_file(), "Content of file 1").unwrap();
    writeln!(temp2.as_file(), "Content of file 2").unwrap();
    
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("wc -l {}")
        .arg(temp1.path().to_str().unwrap())
        .arg(temp2.path().to_str().unwrap())
        .arg("-o")
        .arg("csv");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("item,success,output,error,duration_ms,timestamp"))
        .stdout(predicate::str::contains("true"));
}

#[test]
fn test_performance_timing() {
    let mut cmd = Command::cargo_bin("for_each").unwrap();
    cmd.arg("sleep 0.1")  // Sleep for 100ms
        .arg("test")
        .arg("-o")
        .arg("json");

    let start = std::time::Instant::now();
    let output = cmd.assert().success().get_output().stdout.clone();
    let total_time = start.elapsed();
    
    let output_str = String::from_utf8(output).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output_str).unwrap();
    
    let result = &parsed.as_array().unwrap()[0];
    let duration_ms = result["duration"].as_u64().unwrap();
    
    // Task duration should be around 100ms (allow wider tolerance for CI environments)
    assert!(duration_ms >= 80 && duration_ms <= 200);
    
    // Total execution should be slightly more than task duration due to overhead
    assert!(total_time >= std::time::Duration::from_millis(100));
    assert!(total_time <= std::time::Duration::from_millis(500));
}