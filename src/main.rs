mod tui;
use agan::{display, provider, stage};
use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use provider::{Client, Provider};

#[derive(Parser)]
#[command(
    version,
    about = "AGAN  /  Ask a model or review a proposed code change"
)]
struct Cli {
    #[arg(long, value_enum, env = "AGAN_PROVIDER", default_value = "local")]
    provider: Provider,
    #[arg(
        long,
        env = "AGAN_LOCAL_URL",
        default_value = "http://127.0.0.1:11434/v1"
    )]
    local_url: String,
    #[arg(long, env = "AGAN_MODEL")]
    model: Option<String>,
    /// Permit online requests for this command, including any selected source text
    #[arg(long)]
    allow_cloud: bool,
    #[command(subcommand)]
    action: Option<Action>,
}
#[derive(Subcommand)]
enum Action {
    /// Start a conversation in memory (default)
    Chat,
    /// Full-screen keyboard chat
    Tui,
    /// Run a bounded task with calculator and optional source review
    Run {
        task: String,
        #[arg(long)]
        file: Option<String>,
    },
    /// Run the offline fixture with a scripted reply
    Demo,
    /// List model IDs on the selected service
    Models,
    /// Send a question without workspace access
    Ask { question: String },
    /// Check a real model against the built-in edit fixture
    Check,
    /// Send one file for a proposed change. Print a diff without writing
    Edit {
        file: String,
        task: String,
        #[arg(long)]
        expect: Option<String>,
    },
    /// Evaluate one integer operation (+, -, *, /)
    Calc { left: i64, op: String, right: i64 },
}
fn main() -> Result<()> {
    let args = Cli::parse();
    let action = args.action.unwrap_or(Action::Chat);
    match action {
        Action::Demo => return stage::fixture(None),
        Action::Calc { left, op, right } => {
            let n = agan::agent::calculate(left, &op, right)?;
            println!("{n}");
            return Ok(());
        }
        _ => {}
    }
    let client = Client::new(args.provider, &args.local_url, args.allow_cloud)?;
    if matches!(action, Action::Models) {
        for id in client.models()? {
            println!("{}", display(&id));
        }
        return Ok(());
    }
    let model = args
        .model
        .context("select --model or set AGAN_MODEL (see agan models)")?;
    match action {
        Action::Tui => tui::run(&client, &model),
        Action::Run { task, file } => {
            let source = if let Some(path) = file {
                eprintln!(
                    "Share {path:?} with {:?} / {model:?} for up to four requests? [y/N]",
                    args.provider
                );
                let mut answer = String::new();
                std::io::stdin().read_line(&mut answer)?;
                ensure!(answer.trim().eq_ignore_ascii_case("y"), "cancelled");
                Some(stage::read_source(&path)?)
            } else {
                None
            };
            println!(
                "{}",
                display(&agan::agent::run(
                    &client,
                    &model,
                    &task,
                    source.as_deref()
                )?)
            );
            Ok(())
        }
        Action::Chat => conversation(&client, &model, args.provider),
        Action::Ask { question } => {
            ensure!(question.len() <= 8192, "question too large");
            println!(
                "{}",
                display(&client.chat(
                    &model,
                    "You are Agan, a coding assistant. You have no tools.",
                    &question
                )?)
            );
            Ok(())
        }
        Action::Check => stage::fixture(Some((&client, &model))),
        Action::Edit { file, task, expect } => {
            eprintln!(
                "Send the contents of {:?} to {:?} / {:?} for up to two proposals? [y/N]",
                file, args.provider, model
            );
            let mut answer = String::new();
            std::io::stdin().read_line(&mut answer)?;
            ensure!(
                answer.trim().eq_ignore_ascii_case("y"),
                "cancelled before file access"
            );
            stage::edit(&client, &model, &file, &task, expect.as_deref())
        }
        _ => unreachable!(),
    }
}

fn conversation(client: &Client, model: &str, provider: Provider) -> Result<()> {
    use serde_json::json;
    use std::io::{self, Write};
    let mut history = vec![
        json!({"role":"system","content":"You are Agan, a coding assistant. No tools are available. Never claim to have run commands."}),
    ];
    eprintln!(
        "AGAN   {provider:?} / {model:?}\nUp to 12 messages. Prior turns are sent again. /clear forgets them. /quit exits."
    );
    for _ in 0..12 {
        eprint!("you > ");
        io::stderr().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        match line.trim() {
            "/quit" => break,
            "/clear" => {
                history.truncate(1);
                continue;
            }
            "" => continue,
            question => history.push(json!({"role":"user","content":question})),
        }
        ensure!(
            serde_json::to_vec(&history)?.len() <= 32768,
            "conversation exceeds 32 KiB, start a new chat"
        );
        let response = client.complete(model, &history)?;
        println!("agan > {}", display(&response));
        history.push(json!({"role":"assistant","content":response}));
    }
    Ok(())
}
