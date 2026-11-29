use argh::FromArgs;
use std::path::PathBuf;

#[derive(Debug, FromArgs)]
#[argh(subcommand, name = "build", description = "Build a pacman repository")]
pub struct BuildArgs {
    #[argh(
        option,
        description = "reuse matching packages from this previous repository snapshot"
    )]
    pub previous: Option<PathBuf>,
    #[argh(
        option,
        description = "include this build context (such as an SDK revision) in reuse checks"
    )]
    pub build_context: Option<String>,
    #[argh(
        switch,
        description = "build archives without installing the resulting packages"
    )]
    pub build_only: bool,
}
