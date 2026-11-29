use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(entry) = args.next() else {
        eprintln!("RJS - Referenced JSON Script\n\nUsage: rjs <entry.rjs> [--pretty]");
        return ExitCode::from(2);
    };
    let pretty = args.any(|arg| arg.as_os_str() == std::ffi::OsStr::new("--pretty"));
    match rjs::parse_file(entry) {
        Ok(document) => {
            let output = if pretty {
                document.main_json_pretty()
            } else {
                document.main_json()
            };
            match output {
                Ok(json) => {
                    println!("{json}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
