use super::super::{
    args::{Args, Command},
    cmd::{
        build, copyright, deref_db, init_aur_builder, outdated, patch_makepkg, print_config, sort,
        sync_srcinfo,
    },
    status::Status,
};
use super::App;

impl App {
    pub fn run(self) -> Status {
        let Args { command } = self.args;
        match command {
            Command::PrintConfig(args) => print_config(args),
            Command::InitAurBuilder(args) => init_aur_builder(args),
            Command::Sort(args) => sort(args),
            Command::Outdated(args) => outdated(args),
            Command::SyncSrcInfo(args) => sync_srcinfo(args),
            Command::PatchMakepkg(args) => patch_makepkg(args),
            Command::DerefDb(args) => deref_db(args),
            Command::Build(args) => build(args),
            Command::Sign(args) => {
                let status = std::process::Command::new("bash")
                    .args([
                        "-c",
                        include_str!("../cmd/sign-repo.sh"),
                        "build-pacman-repo sign",
                    ])
                    .arg(args.repository)
                    .arg(args.source)
                    .arg(args.destination)
                    .status()?;
                crate::status::status_of_code(status.code().unwrap_or(1))
            }
            Command::Copyright(args) => copyright(args),
        }
    }
}
