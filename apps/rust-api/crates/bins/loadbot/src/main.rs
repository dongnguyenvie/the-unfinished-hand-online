//! `rb_bin_loadbot`: headless zone bots over real WebSockets that load a game node and report
//! HdrHistogram latencies (mmo.md T2, `docs/specs/server.md` §5.11).

mod args;
mod zone;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args = match args::parse() {
        Ok(Some(a)) => a,
        Ok(None) => {
            print!("{}", args::HELP);
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("loadbot: {e}\n\n{}", args::HELP);
            return ExitCode::from(2);
        }
    };
    let mut builder = tokio::runtime::Builder::new_multi_thread();
    builder.enable_all();
    if let Some(n) = args.threads {
        builder.worker_threads(n.max(1));
    }
    let runtime = match builder.build() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("loadbot: runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    let z = args.zone;
    match runtime.block_on(zone::run(z.clone())) {
        Ok(r) => {
            let json = zone::report(&z, &r);
            let written = match &args.report {
                Some(path) => std::fs::write(path, &json),
                None => {
                    print!("{json}");
                    Ok(())
                }
            };
            if let Err(e) = written {
                eprintln!("loadbot: writing the report: {e}");
                return ExitCode::FAILURE;
            }
            // A run in which no bot got ready, or no delta came, measured nothing.
            if r.ready == 0 || r.totals.deltas == 0 {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("loadbot zone: {e}");
            ExitCode::FAILURE
        }
    }
}
