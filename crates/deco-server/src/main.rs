use std::process::ExitCode;
use std::sync::Arc;

use deco_server::{Config, Times, is_healthy, serve, stop_signal};

const HELP: &str = "\
Deco in the browser, for the home network.

  deco-server         start the server
  deco-server health  succeed if the server on this computer answers

The settings are environment variables. README.md lists them.";

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    let result = match arguments[..] {
        [] => run(),
        ["health"] => health(),
        ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            Ok(())
        }
        // Not repeated: it could be a password.
        _ => Err("this argument is not known. Try `deco-server help`".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(text) => {
            log(&text);
            ExitCode::FAILURE
        }
    }
}

fn log(text: &str) {
    eprintln!("deco-server: {text}");
}

fn config() -> Result<Config, String> {
    Config::read(std::env::vars_os())
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build();
    runtime.map_err(|_| "the program could not start its threads".into())
}

fn run() -> Result<(), String> {
    let config = config()?;
    let router = Arc::new(pydeco::Router::default());
    runtime()?.block_on(async {
        let stop = stop_signal()?;
        serve(config, Times::default(), log, router, stop, |_| {}).await
    })
}

fn health() -> Result<(), String> {
    let address = config()?.listen;
    if runtime()?.block_on(is_healthy(address)) {
        Ok(())
    } else {
        Err("the server does not answer".into())
    }
}
