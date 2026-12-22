//! A case collects once. The unmodified observation and each independent
//! mutation go through the very same comparison function.

mod coverage;
mod evidence;
mod fixtures;
pub mod live;
pub mod observe;
mod packet;
mod runner;

pub use evidence::{Checks, Observation};
pub use fixtures::{Context, Fixtures, sha256};
pub use runner::run;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Fail(&'static str),
    Blocked(&'static str),
}

pub type Result<T> = std::result::Result<T, Fault>;

type Compare = fn(&serde_json::Value, &mut Checks) -> Result<()>;
type Mutate = fn(&mut serde_json::Value, &str) -> Result<()>;

struct Case {
    id: &'static str,
    compare: Compare,
    mutate: Mutate,
}

impl Case {
    fn monitored(&self) -> bool {
        matches!(self.id, "SCHEMA-1" | "MEDIA-1" | "HOST-1" | "WIRE-1")
    }
}

// Keep live dispatch and comparison registration together. In particular
// the mutation receives neither the Context nor an assertion report.
macro_rules! journeys {
    ($($module:ident => $id:literal),+ $(,)?) => {
        $(mod $module;)+

        const CASES: &[Case] = &[$(Case {
            id: $id,
            compare: $module::compare,
            mutate: $module::mutate,
        }),+];

        async fn collect(id: &str, ctx: &Context) -> Result<Observation> {
            match id {
                $($id => $module::collect(ctx).await,)+
                _ => Err(Fault::Blocked("unknown case")),
            }
        }
    };
}

journeys! {
    agent => "AGENT-1",
    tool => "TOOL-1",
    schema => "SCHEMA-1",
    think => "THINK-1",
    wire => "WIRE-1",
    media => "MEDIA-1",
    limit => "LIMIT-1",
    host => "HOST-1",
}
