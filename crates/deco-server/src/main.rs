use std::io::{IsTerminal, stdin};
use std::process::ExitCode;
use std::sync::Arc;

use deco_server::{Config, Times, first_line, is_healthy, serve, set_password};

const HELP: &str = "\
Deco in the browser, for the home network.

  deco-server               start the server
  deco-server set-password  set the access password that browsers ask for
  deco-server health        succeed if the server on this computer answers

The settings are environment variables. README.md lists them.";

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    let result = match arguments[..] {
        [] => run(),
        ["set-password"] => new_password(),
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

/// Docker and systemd send SIGTERM, a terminal sends SIGINT.
#[cfg(unix)]
fn stop_signal() -> Result<impl Future<Output = ()>, String> {
    use tokio::signal::unix::{SignalKind, signal};
    let on = |kind| signal(kind).map_err(|_| "the program cannot listen for signals");
    let mut terminate = on(SignalKind::terminate())?;
    let mut interrupt = on(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
    })
}

#[cfg(not(unix))]
fn stop_signal() -> Result<impl Future<Output = ()>, String> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}

/// Asks for the password without showing it, or takes one line from a program.
fn new_password() -> Result<(), String> {
    let config = config()?;
    let password = if stdin().is_terminal() {
        let ask =
            |text| rpassword::prompt_password(text).map_err(|_| "the password could not be read");
        let password = ask("New access password: ")?;
        if ask("The same again: ")? != password {
            return Err("the two are not the same. Nothing has changed".into());
        }
        password
    } else {
        let mut line = String::new();
        let read = stdin().read_line(&mut line);
        read.map_err(|_| "the password could not be read")?;
        first_line(&line).to_owned()
    };
    set_password(&config.data, &password)?;
    log("the access password is set. Restart the server if it runs: that also signs everybody out");
    Ok(())
}

fn health() -> Result<(), String> {
    let address = config()?.listen;
    if runtime()?.block_on(is_healthy(address)) {
        Ok(())
    } else {
        Err("the server does not answer".into())
    }
}
