mod library;
mod protocol;
mod queue;
mod session;

use std::io::{self, BufReader};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;

use library::{Library, pack_for};
use protocol::{Load, Reply, Request};
use queue::{Queue, Task};

fn main() -> ExitCode {
    let Some(assets) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: yadacall-tinyasr <assets>");
        return ExitCode::from(2);
    };
    match serve(assets) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = protocol::write(
                &mut io::stdout().lock(),
                &Reply::Error {
                    session: None,
                    message,
                },
            );
            ExitCode::FAILURE
        }
    }
}

fn serve(assets: PathBuf) -> Result<(), String> {
    let mut library = Library::open(assets)?;
    let queue = requests();
    let send = |reply: Reply| {
        if protocol::write(&mut io::stdout().lock(), &reply).is_err() {
            std::process::exit(0);
        }
    };
    send(Reply::Ready {
        version: tinyasr::version(),
    });
    while let Some(task) = queue.task() {
        match task {
            Task::Load(load) => {
                if let Err(message) = prepare(&mut library, &load) {
                    eprintln!("load: {message}");
                }
            }
            Task::Open(open) => match session::run(&mut library, &open, &queue, send) {
                Ok(Some(done)) => send(done),
                Ok(None) => {}
                Err(message) => send(Reply::Error {
                    session: Some(open.session),
                    message,
                }),
            },
        }
    }
    Ok(())
}

fn prepare(library: &mut Library, load: &Load) -> Result<(), String> {
    let pack = pack_for(&load.packs, &load.language).or(load.packs.first());
    if let Some(pack) = pack {
        library.model(&pack.path, true)?;
    }
    if load.language == "auto" {
        library.detect(&[0.0; tinyasr::SAMPLE_RATE as usize], &load.packs)?;
    }
    Ok(())
}

fn requests() -> Queue {
    let (sender, receiver) = mpsc::channel();
    let cancels = Arc::new(AtomicU64::new(0));
    let counter = cancels.clone();
    thread::spawn(move || {
        let mut input = BufReader::with_capacity(1 << 16, io::stdin().lock());
        loop {
            match protocol::read(&mut input) {
                Ok(Some(request)) => {
                    if matches!(request, Request::Cancel) {
                        counter.fetch_add(1, Ordering::AcqRel);
                    }
                    if sender.send(request).is_err() {
                        return;
                    }
                }
                Ok(None) => return,
                Err(error) => {
                    eprintln!("stdin: {error}");
                    return;
                }
            }
        }
    });
    Queue::new(receiver, cancels)
}
