//! Single-command Phase 2a integration target. The host independently checks
//! command order, authority, receipts and actual child and Cargo exits.
#[path = "p2a/mod.rs"]
pub mod p2a;

fn main() -> std::process::ExitCode {
    // No payload-bearing panic messages from third-party code on this path.
    std::panic::set_hook(Box::new(|_| {}));
    match std::panic::catch_unwind(p2a::run) {
        Ok(Ok(exit)) => std::process::ExitCode::from(exit),
        Ok(Err(fault)) => {
            eprintln!("p2a {fault:?}");
            std::process::ExitCode::from(2)
        }
        Err(_) => {
            eprintln!("p2a BLOCKED unexpected termination, reconcile owned effects");
            std::process::ExitCode::from(2)
        }
    }
}
