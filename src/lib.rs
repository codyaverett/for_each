use futures::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use std::process::Stdio;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command as TokioCommand;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskResult {
    pub item: String,
    pub success: bool,
    pub output: String,
    pub error: String,
    #[serde(with = "duration_serde")]
    pub duration: Duration,
    pub timestamp: u64,
}

mod duration_serde {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        duration.as_millis().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where
        D: Deserializer<'de>,
    {
        let millis = u64::deserialize(deserializer)?;
        Ok(Duration::from_millis(millis))
    }
}

pub async fn execute_command(command: &str, _item: &str) -> (bool, String, String) {
    let mut cmd = TokioCommand::new("sh");
    cmd.arg("-c")
        .arg(command)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    match cmd.spawn() {
        Ok(mut child) => {
            let stdout = child.stdout.take().unwrap();
            let stderr = child.stderr.take().unwrap();

            let mut stdout_reader = BufReader::new(stdout);
            let mut stderr_reader = BufReader::new(stderr);

            let mut stdout_lines = Vec::new();
            let mut stderr_lines = Vec::new();

            let mut stdout_buf = String::new();
            while stdout_reader.read_line(&mut stdout_buf).await.unwrap_or(0) > 0 {
                stdout_lines.push(stdout_buf.trim_end().to_string());
                stdout_buf.clear();
            }

            let mut stderr_buf = String::new();
            while stderr_reader.read_line(&mut stderr_buf).await.unwrap_or(0) > 0 {
                stderr_lines.push(stderr_buf.trim_end().to_string());
                stderr_buf.clear();
            }

            let output = stdout_lines.join("\n");
            let error = stderr_lines.join("\n");

            match child.wait().await {
                Ok(status) => (status.success(), output, error),
                Err(_) => (false, output, error),
            }
        }
        Err(e) => (false, String::new(), format!("Failed to execute command: {}", e)),
    }
}

pub async fn execute_tasks(
    command_template: &str,
    items: Vec<String>,
    concurrency: usize,
) -> Vec<TaskResult> {
    let tasks = items.into_iter().map(|item| {
        let command = command_template.replace("{}", &item);
        
        async move {
            let start_time = std::time::Instant::now();
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let result = execute_command(&command, &item).await;
            let duration = start_time.elapsed();

            TaskResult {
                item: item.clone(),
                success: result.0,
                output: result.1,
                error: result.2,
                duration,
                timestamp,
            }
        }
    });

    stream::iter(tasks)
        .buffer_unordered(concurrency)
        .collect::<Vec<_>>()
        .await
}

pub fn format_results_json(results: &[TaskResult]) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(results)
}

pub fn format_results_csv(results: &[TaskResult]) -> Result<String, Box<dyn std::error::Error>> {
    let mut wtr = csv::Writer::from_writer(Vec::new());
    wtr.write_record(&["item", "success", "output", "error", "duration_ms", "timestamp"])?;
    
    for result in results {
        wtr.write_record(&[
            &result.item,
            &result.success.to_string(),
            &result.output,
            &result.error,
            &result.duration.as_millis().to_string(),
            &result.timestamp.to_string(),
        ])?;
    }
    
    let data = wtr.into_inner()?;
    Ok(String::from_utf8(data)?)
}

pub fn format_results_yaml(results: &[TaskResult]) -> Result<String, serde_yaml::Error> {
    serde_yaml::to_string(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_execute_command_success() {
        let (success, output, error) = execute_command("echo 'Hello World'", "test").await;
        
        assert!(success);
        assert_eq!(output, "Hello World");
        assert!(error.is_empty());
    }

    #[tokio::test]
    async fn test_execute_command_failure() {
        let (success, _output, error) = execute_command("exit 1", "test").await;
        
        assert!(!success);
        assert!(error.is_empty()); // exit 1 doesn't produce stderr
    }

    #[tokio::test]
    async fn test_execute_command_with_error() {
        let (success, _output, error) = execute_command("ls /nonexistent", "test").await;
        
        assert!(!success);
        assert!(error.contains("No such file or directory") || error.contains("cannot access"));
    }

    #[tokio::test]
    async fn test_execute_tasks_single_item() {
        let results = execute_tasks("echo 'Hello {}'", vec!["World".to_string()], 1).await;
        
        assert_eq!(results.len(), 1);
        assert!(results[0].success);
        assert_eq!(results[0].item, "World");
        assert_eq!(results[0].output, "Hello World");
    }

    #[tokio::test]
    async fn test_execute_tasks_multiple_items() {
        let items = vec!["item1".to_string(), "item2".to_string(), "item3".to_string()];
        let results = execute_tasks("echo '{}'", items, 2).await;
        
        assert_eq!(results.len(), 3);
        
        // Results may be in any order due to concurrency, so we need to check differently
        let mut found_items = Vec::new();
        for result in &results {
            assert!(result.success);
            found_items.push(result.item.clone());
        }
        
        found_items.sort();
        assert_eq!(found_items, vec!["item1", "item2", "item3"]);
    }

    #[tokio::test]
    async fn test_execute_tasks_mixed_results() {
        let items = vec!["0".to_string(), "1".to_string()];
        let results = execute_tasks("exit {}", items, 2).await;
        
        assert_eq!(results.len(), 2);
        
        // One should succeed (exit 0) and one should fail (exit 1)
        let successes = results.iter().filter(|r| r.success).count();
        let failures = results.iter().filter(|r| !r.success).count();
        
        assert_eq!(successes, 1);
        assert_eq!(failures, 1);
    }

    #[test]
    fn test_format_results_json() {
        let result = TaskResult {
            item: "test".to_string(),
            success: true,
            output: "output".to_string(),
            error: "".to_string(),
            duration: Duration::from_millis(100),
            timestamp: 1234567890,
        };
        
        let json = format_results_json(&[result]).unwrap();
        assert!(json.contains("\"item\": \"test\""));
        assert!(json.contains("\"success\": true"));
        assert!(json.contains("\"duration\": 100"));
    }

    #[test]
    fn test_format_results_csv() {
        let result = TaskResult {
            item: "test".to_string(),
            success: true,
            output: "output".to_string(),
            error: "".to_string(),
            duration: Duration::from_millis(100),
            timestamp: 1234567890,
        };
        
        let csv = format_results_csv(&[result]).unwrap();
        let lines: Vec<&str> = csv.trim().split('\n').collect();
        
        assert_eq!(lines.len(), 2); // Header + 1 data row
        assert_eq!(lines[0], "item,success,output,error,duration_ms,timestamp");
        assert_eq!(lines[1], "test,true,output,,100,1234567890");
    }

    #[test]
    fn test_format_results_yaml() {
        let result = TaskResult {
            item: "test".to_string(),
            success: true,
            output: "output".to_string(),
            error: "".to_string(),
            duration: Duration::from_millis(100),
            timestamp: 1234567890,
        };
        
        let yaml = format_results_yaml(&[result]).unwrap();
        assert!(yaml.contains("item: test"));
        assert!(yaml.contains("success: true"));
        assert!(yaml.contains("duration: 100"));
    }

    #[tokio::test]
    async fn test_template_replacement() {
        let results = execute_tasks("echo 'Processing: {}'", vec!["file.txt".to_string()], 1).await;
        
        assert_eq!(results.len(), 1);
        assert!(results[0].success);
        assert_eq!(results[0].output, "Processing: file.txt");
    }

    #[tokio::test]
    async fn test_concurrency_limit() {
        let items: Vec<String> = (1..=4).map(|i| i.to_string()).collect();
        
        // Test that concurrency limits work - just verify all tasks complete successfully
        let results = execute_tasks("echo '{}'", items, 2).await;
        
        assert_eq!(results.len(), 4);
        assert!(results.iter().all(|r| r.success));
        
        // Verify all items are processed
        let mut items_processed: Vec<String> = results.iter().map(|r| r.item.clone()).collect();
        items_processed.sort();
        assert_eq!(items_processed, vec!["1", "2", "3", "4"]);
    }

    #[tokio::test]
    async fn test_timing_basic() {
        let results = execute_tasks("echo 'test'", vec!["test".to_string()], 1).await;
        
        assert_eq!(results.len(), 1);
        assert!(results[0].success);
        
        // Just verify timing is recorded (any positive duration)
        assert!(results[0].duration.as_millis() > 0);
        assert!(results[0].duration.as_millis() < 1000); // Less than 1 second is reasonable
    }

    #[tokio::test]
    async fn test_timestamp_generation() {
        let before = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let results = execute_tasks("echo 'test'", vec!["item".to_string()], 1).await;
        
        let after = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        assert_eq!(results.len(), 1);
        assert!(results[0].timestamp >= before);
        assert!(results[0].timestamp <= after);
    }
}