//! One private request per process. Exit status never carries content.

fn main() -> std::process::ExitCode {
    splash_chat::validation::run()
}
