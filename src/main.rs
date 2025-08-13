use clap::{Arg, Command, ValueEnum};
use futures::stream::StreamExt;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::io;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

use for_each::{execute_tasks, format_results_csv, format_results_json, format_results_yaml, TaskResult};

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum OutputFormat {
    Human,
    Json,
    Csv,
    Yaml,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let matches = Command::new("for_each")
        .about("Run shell commands in parallel for a list of items")
        .arg(
            Arg::new("command")
                .help("The shell command to run (use {} as placeholder for each item)")
                .required(true)
                .index(1),
        )
        .arg(
            Arg::new("items")
                .help("List of items to process (or use --stdin)")
                .num_args(1..)
                .index(2),
        )
        .arg(
            Arg::new("stdin")
                .long("stdin")
                .help("Read items from stdin (one per line)")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("concurrency")
                .short('c')
                .long("concurrency")
                .help("Maximum number of concurrent tasks")
                .default_value("4")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .help("Output format")
                .value_parser(clap::value_parser!(OutputFormat))
                .default_value("human"),
        )
        .get_matches();

    let command_template = matches.get_one::<String>("command").unwrap();
    let output_format = matches.get_one::<OutputFormat>("output").unwrap();
    let use_stdin = matches.get_flag("stdin");
    let concurrency = *matches.get_one::<usize>("concurrency").unwrap();

    let items: Vec<String> = if use_stdin {
        read_items_from_stdin().await?
    } else {
        match matches.get_many::<String>("items") {
            Some(items) => items.map(|s| s.to_string()).collect(),
            None => {
                eprintln!("Error: Either provide items as arguments or use --stdin");
                std::process::exit(1);
            }
        }
    };

    let show_progress = *output_format == OutputFormat::Human;
    
    if show_progress {
        println!("🚀 Running '{}' for {} items with concurrency {}", 
                 command_template, items.len(), concurrency);
        println!();
    }

    let multi_progress = Arc::new(MultiProgress::new());

    let spinner_style = ProgressStyle::with_template("{spinner:.green} {msg}")
        .unwrap()
        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]);

    let overall_pb = if show_progress {
        Some(multi_progress.add(ProgressBar::new(items.len() as u64)))
    } else {
        None
    };
    
    if let Some(ref pb) = overall_pb {
        pb.set_style(
            ProgressStyle::with_template("[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}")
                .unwrap()
        );
        pb.set_message("Processing items...");
    }

    let results = if show_progress {
        // Execute with progress indicators
        let results = Arc::new(Mutex::new(Vec::<TaskResult>::new()));
        let tasks = items.iter().map(|item| {
            let command = command_template.replace("{}", item);
            let multi_progress = Arc::clone(&multi_progress);
            let results = Arc::clone(&results);
            let overall_pb = overall_pb.clone();
            let spinner_style = spinner_style.clone();
            let item = item.clone();
            
            async move {
                let pb = multi_progress.add(ProgressBar::new_spinner());
                pb.set_style(spinner_style);
                pb.set_message(format!("Running: {}", item));
                pb.enable_steady_tick(Duration::from_millis(100));

                let start_time = std::time::Instant::now();
                let result = for_each::execute_command(&command, &item).await;
                let duration = start_time.elapsed();

                let task_result = TaskResult {
                    item: item.clone(),
                    success: result.0,
                    output: result.1,
                    error: result.2,
                    duration,
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                };

                if task_result.success {
                    pb.finish_with_message(format!("✅ {}", item));
                } else {
                    pb.finish_with_message(format!("❌ {}", item));
                }

                results.lock().await.push(task_result);
                if let Some(ref overall) = overall_pb {
                    overall.inc(1);
                }
            }
        });

        futures::stream::iter(tasks)
            .buffer_unordered(concurrency)
            .collect::<Vec<_>>()
            .await;
        
        let results = results.lock().await.clone();
        results
    } else {
        // Execute without progress indicators for better performance
        execute_tasks(command_template, items, concurrency).await
    };

    if let Some(ref pb) = overall_pb {
        pb.finish_with_message("All tasks completed!");
        multi_progress.clear().unwrap();
    }

    output_results(&results, output_format)?;

    Ok(())
}

async fn read_items_from_stdin() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let stdin = io::stdin();
    let mut lines = Vec::new();
    let mut buffer = String::new();
    
    while stdin.read_line(&mut buffer)? > 0 {
        let line = buffer.trim().to_string();
        if !line.is_empty() {
            lines.push(line);
        }
        buffer.clear();
    }
    
    Ok(lines)
}


fn output_results(results: &[TaskResult], format: &OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
    match format {
        OutputFormat::Human => print_human_summary(results),
        OutputFormat::Json => {
            let json = format_results_json(results)?;
            println!("{}", json);
        }
        OutputFormat::Csv => {
            let csv = format_results_csv(results)?;
            print!("{}", csv);
        }
        OutputFormat::Yaml => {
            let yaml = format_results_yaml(results)?;
            println!("{}", yaml);
        }
    }
    Ok(())
}

fn print_human_summary(results: &[TaskResult]) {
    println!("\n📊 EXECUTION SUMMARY");
    println!("═══════════════════════════════════════════════════════════════");
    
    let successful = results.iter().filter(|r| r.success).count();
    let failed = results.len() - successful;
    let total_duration: Duration = results.iter().map(|r| r.duration).sum();
    let avg_duration = if !results.is_empty() {
        total_duration / results.len() as u32
    } else {
        Duration::from_secs(0)
    };

    println!("📈 Statistics:");
    println!("   Total items: {}", results.len());
    println!("   ✅ Successful: {}", successful);
    println!("   ❌ Failed: {}", failed);
    println!("   ⏱️  Total time: {:?}", total_duration);
    println!("   📊 Average time per item: {:?}", avg_duration);
    println!();

    if failed > 0 {
        println!("❌ Failed items:");
        for result in results.iter().filter(|r| !r.success) {
            println!("   • {} ({}ms)", result.item, result.duration.as_millis());
            if !result.error.is_empty() {
                let error_preview = if result.error.len() > 100 {
                    format!("{}...", &result.error[..100])
                } else {
                    result.error.clone()
                };
                println!("     Error: {}", error_preview);
            }
        }
        println!();
    }

    if successful > 0 {
        println!("✅ Successful items:");
        for result in results.iter().filter(|r| r.success) {
            println!("   • {} ({}ms)", result.item, result.duration.as_millis());
        }
    }
}
