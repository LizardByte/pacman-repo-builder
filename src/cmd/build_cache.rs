use hex_fmt::HexFmt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, BufRead, BufReader},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

const STATE_FILE: &str = "build-state.yaml";

#[derive(Debug, Serialize, Deserialize)]
struct Recipe {
    inputs: String,
    archives: BTreeMap<String, String>,
}

pub(super) struct BuildCache {
    previous: PathBuf,
    old: BTreeMap<String, Recipe>,
    new: BTreeMap<String, Recipe>,
}

impl BuildCache {
    pub(super) fn load(previous: PathBuf, output: &Path) -> io::Result<Self> {
        if fs::read_dir(output)?.next().transpose()?.is_some() {
            return Err(io::Error::other(
                "incremental builds require an empty repository output directory",
            ));
        }
        let old = match File::open(previous.join(STATE_FILE)) {
            Ok(state) => crate::yaml::from_reader(state).map_err(io::Error::other)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(error),
        };
        Ok(Self {
            previous,
            old,
            new: BTreeMap::new(),
        })
    }

    pub(super) fn reusable(
        &self,
        recipe: &str,
        inputs: &str,
        archives: &[String],
    ) -> io::Result<Option<&Path>> {
        let Some(cached) = self.old.get(recipe) else {
            return Ok(None);
        };
        if cached.inputs != inputs || cached.archives.len() != archives.len() {
            return Ok(None);
        }
        for name in archives {
            let archive = self.previous.join(name);
            let Some(expected) = cached.archives.get(name) else {
                return Ok(None);
            };
            if !archive.is_file() || &file_digest(&archive)? != expected {
                return Ok(None);
            }
        }
        Ok(Some(&self.previous))
    }

    pub(super) fn record(
        &mut self,
        recipe: &str,
        inputs: String,
        archives: &[String],
        output: &Path,
    ) -> io::Result<()> {
        let archives = archives
            .iter()
            .map(|name| {
                let path = output.join(name);
                let hash = file_digest(&path)
                    .map_err(|error| io::Error::other(format!("{}: {error}", path.display())))?;
                Ok((name.clone(), hash))
            })
            .collect::<io::Result<_>>()?;
        self.new
            .insert(recipe.to_owned(), Recipe { inputs, archives });
        Ok(())
    }

    pub(super) fn write(&self, output: &Path, context: Option<&str>) -> io::Result<()> {
        let temporary = output.join(".build-state.tmp");
        crate::yaml::to_writer(File::create(&temporary)?, &self.new).map_err(io::Error::other)?;
        if let Some(context) = context {
            fs::write(output.join("build-context"), format!("{context}\n"))?;
        }
        fs::rename(temporary, output.join(STATE_FILE))
    }
}

pub(super) fn fingerprint(directory: &Path, context: &str) -> io::Result<String> {
    fn add_files(root: &Path, directory: &Path, digest: &mut Sha256) -> io::Result<()> {
        let mut entries = fs::read_dir(directory)?.collect::<io::Result<Vec<_>>>()?;
        entries.sort_by_key(fs::DirEntry::file_name);
        for entry in entries {
            let name = entry.file_name();
            if name == ".git" || (directory == root && (name == "pkg" || name == "src")) {
                continue;
            }
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                add_files(root, &path, digest)?;
            } else if kind.is_file() || kind.is_symlink() {
                let name = path
                    .strip_prefix(root)
                    .expect("relative recipe path")
                    .as_os_str()
                    .as_bytes();
                digest.update((name.len() as u64).to_le_bytes());
                digest.update(name);
                digest.update([u8::from(kind.is_symlink())]);
                if kind.is_symlink() {
                    let target = fs::read_link(&path)?;
                    let target = target.as_os_str().as_bytes();
                    digest.update((target.len() as u64).to_le_bytes());
                    digest.update(target);
                    if path.is_file() {
                        digest.update(file_digest(&path)?);
                    }
                } else {
                    digest.update(file_digest(&path)?);
                }
            }
        }
        Ok(())
    }

    let mut digest = Sha256::new();
    digest.update((context.len() as u64).to_le_bytes());
    digest.update(context.as_bytes());
    add_files(directory, directory, &mut digest)?;
    Ok(HexFmt(digest.finalize()).to_string())
}

fn file_digest(path: &Path) -> io::Result<String> {
    let mut file = BufReader::new(File::open(path)?);
    let mut digest = Sha256::new();
    loop {
        let block = file.fill_buf()?;
        if block.is_empty() {
            return Ok(HexFmt(digest.finalize()).to_string());
        }
        digest.update(block);
        let size = block.len();
        file.consume(size);
    }
}
