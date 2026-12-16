use std::{env, path::PathBuf, process::ExitCode};

use tijdje::{
    app::{App, AppEvent, Outcome},
    cli::{self, Invocation},
    clipboard::SystemClipboard,
    clock::SystemClock,
    config,
    events::{self, EventQueue, Received},
    moco::http::{HttpMoco, MocoClient},
    store::RealFileSystem,
    terminal, wide_symbols,
};

fn default_timesheet_path() -> PathBuf {
    let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    cli::default_timesheet_path(&home)
}

fn config_path() -> PathBuf {
    let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    config::path(env::var_os("XDG_CONFIG_HOME").as_deref(), &home)
}

fn main() -> ExitCode {
    let path = match cli::parse(env::args_os().skip(1)) {
        Ok(Invocation::Run(path)) => path.unwrap_or_else(default_timesheet_path),
        Ok(Invocation::Help) => {
            print!("{}", cli::usage());
            return ExitCode::SUCCESS;
        }
        Ok(Invocation::Version) => {
            print!("{}", cli::version());
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("tijdje: {e}\nTry 'tijdje --help' for more information.");
            return ExitCode::from(2);
        }
    };
    let config_path = config_path();
    let moco_credentials = match config::load_moco_credentials(&config_path) {
        Ok(credentials) => credentials,
        Err(e) => {
            eprintln!("tijdje: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = terminal::check_keyboard_protocol() {
        eprintln!("tijdje: {e}");
        return ExitCode::FAILURE;
    }
    let mut app = match App::open(
        Box::new(RealFileSystem),
        path.clone(),
        Box::new(SystemClock),
    ) {
        Ok(app) => app,
        Err(e) => {
            eprintln!("tijdje: {}: {e}", path.display());
            return ExitCode::FAILURE;
        }
    };
    let mut queue = EventQueue::new();
    app.set_clipboard(Box::new(SystemClipboard::new()));
    app.set_moco_config_path(&config_path);
    if let Some(credentials) = moco_credentials {
        app.set_moco(Box::new(HttpMoco::new(
            MocoClient::new(&credentials),
            queue.sender(),
        )));
    }
    let mut terminal = match terminal::init() {
        Ok(terminal) => terminal,
        Err(e) => {
            eprintln!("tijdje: {e}");
            return ExitCode::FAILURE;
        }
    };
    events::spawn_terminal_reader(queue.sender(), AppEvent::from_terminal);
    let result = (|| -> std::io::Result<()> {
        loop {
            wide_symbols::draw(&mut terminal, &mut std::io::stdout(), |frame| {
                app.render(frame);
            })?;
            let event = match queue.next(app.tick_rate().interval())? {
                Received::Event(event) => event,
                Received::Tick => AppEvent::Tick,
            };
            if app.handle_event(event) == Outcome::Quit {
                return Ok(());
            }
        }
    })();
    terminal::restore();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tijdje: {e}");
            ExitCode::FAILURE
        }
    }
}
