//! Endpoint access is scoped to an existing directory. Never follow a link
//! discovered in either tree. Remote paths always use POSIX separators.
use crate::{Location, Result};
use ssh2::{CheckResult, KnownHostFileKind, OpenFlags, RenameFlags, Session, Sftp};
use std::{
    fs,
    io::{self, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    path::{Path, PathBuf},
    time::Duration,
};

pub struct Endpoint {
    pub root: PathBuf,
    pub remote: Option<Sftp>,
}
#[derive(PartialEq, Debug, Clone)]
pub enum Entry {
    Folder,
    File(u64),
}

fn local_kind(metadata: fs::Metadata) -> Result<Entry> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err("LOC-04 Reparse point".into());
        }
    }
    if metadata.is_dir() {
        Ok(Entry::Folder)
    } else if metadata.is_file() {
        Ok(Entry::File(metadata.len()))
    } else {
        Err("LOC-04 Links and special files are unsupported".into())
    }
}

impl Endpoint {
    pub fn connect(location: &Location) -> Result<Self> {
        if let Some(server) = &location.server {
            let addr = (server.host.as_str(), server.port)
                .to_socket_addrs()?
                .next()
                .ok_or("NET-01 Unknown host")?;
            let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(10))?;
            let mut session = Session::new()?;
            session.set_tcp_stream(tcp);
            session.set_timeout(20000);
            session.handshake()?;
            // Trust only the identity already recorded by the operating user's SSH client.
            let mut known = session.known_hosts()?;
            let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .ok_or("AUTH-01 Missing user profile")?;
            known
                .read_file(
                    &std::env::var_os("SYNCOBA_KNOWN_HOSTS")
                        .map(PathBuf::from)
                        .unwrap_or_else(|| PathBuf::from(home).join(".ssh/known_hosts")),
                    KnownHostFileKind::OpenSSH,
                )
                .map_err(|_| "NET-02 Verify this host with OpenSSH first")?;
            let key = session.host_key().ok_or("NET-02 Missing host identity")?.0;
            if !matches!(
                known.check_port(&server.host, server.port, key),
                CheckResult::Match
            ) {
                return Err("NET-02 Untrusted host key".into());
            }
            if server.key.is_empty() {
                session
                    .userauth_agent(&server.user)
                    .map_err(|_| "AUTH-01 SSH agent authentication failed")?
            } else {
                session
                    .userauth_pubkey_file(&server.user, None, Path::new(&server.key), None)
                    .map_err(|_| "AUTH-01 Check SSH key or use the agent")?
            }
            let remote = session.sftp()?;
            if !location.path.starts_with('/') {
                return Err("LOC-01 Choose an absolute remote path".into());
            }
            let root = remote.realpath(Path::new(&location.path))?;
            if !remote.stat(&root)?.is_dir() {
                return Err("LOC-01 Remote folder unavailable".into());
            }
            Ok(Self {
                root,
                remote: Some(remote),
            })
        } else {
            let path = Path::new(&location.path);
            if !path.is_absolute() || local_kind(fs::symlink_metadata(path)?)? != Entry::Folder {
                return Err("LOC-01 Choose an existing folder".into());
            }
            Ok(Self {
                root: path.canonicalize()?,
                remote: None,
            })
        }
    }
    pub fn at(&self, relative: &str) -> PathBuf {
        if self.remote.is_some() {
            PathBuf::from(format!(
                "{}/{}",
                self.root.to_string_lossy().trim_end_matches('/'),
                relative
            ))
        } else {
            self.root.join(relative)
        }
    }
    pub fn list(&self, dir: &str) -> Result<Vec<String>> {
        let path = self.at(dir);
        let names = if let Some(remote) = &self.remote {
            remote
                .readdir(&path)?
                .into_iter()
                .map(|(p, _)| p.file_name().unwrap_or_default().to_owned())
                .collect::<Vec<_>>()
        } else {
            fs::read_dir(path)?
                .map(|item| item.map(|e| e.file_name()))
                .collect::<io::Result<Vec<_>>>()?
        };
        names
            .into_iter()
            .map(|name| {
                let text = name
                    .into_string()
                    .map_err(|_| "LOC-03 Invalid Unicode name")?;
                check_name(&text)?;
                Ok(text)
            })
            .collect()
    }
    pub fn kind(&self, relative: &str) -> Result<Option<Entry>> {
        let p = self.at(relative);
        if let Some(remote) = &self.remote {
            match remote.lstat(&p) {
                Ok(s) if s.is_dir() => Ok(Some(Entry::Folder)),
                Ok(s) if s.is_file() => {
                    Ok(Some(Entry::File(s.size.ok_or("DATA-02 Unknown size")?)))
                }
                Ok(_) => Err("LOC-04 Remote link or special file".into()),
                Err(e) if e.code() == ssh2::ErrorCode::SFTP(2) => Ok(None),
                Err(e) => Err(e.into()),
            }
        } else {
            match fs::symlink_metadata(p) {
                Ok(m) => Ok(Some(local_kind(m)?)),
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.into()),
            }
        }
    }
    pub fn mkdir(&self, dir: &str) -> Result<()> {
        let path = self.at(dir);
        if let Some(s) = &self.remote {
            s.mkdir(&path, 0o700)?
        } else {
            fs::create_dir(path)?
        }
        Ok(())
    }
    pub fn reader(&self, path: &str) -> Result<Box<dyn Read>> {
        let path = self.at(path);
        if let Some(s) = &self.remote {
            Ok(Box::new(s.open(&path)?))
        } else {
            Ok(Box::new(fs::File::open(path)?))
        }
    }
    pub fn writer(&self, path: &str) -> Result<Writer> {
        let p = self.at(path);
        if let Some(s) = &self.remote {
            Ok(Writer::Remote(s.open_mode(
                p,
                OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::EXCLUSIVE,
                0o600,
                ssh2::OpenType::File,
            )?))
        } else {
            Ok(Writer::Local(fs::File::create_new(p)?))
        }
    }
    pub fn discard(&self, path: &str) {
        let p = self.at(path);
        if let Some(s) = &self.remote {
            let _ = s.unlink(&p);
        } else {
            let _ = fs::remove_file(p);
        }
    }
    pub fn publish(&self, temp: &str, path: &str, replace: bool) -> Result<()> {
        let old = self.at(temp);
        let new = self.at(path);
        if let Some(s) = &self.remote {
            let flags = if replace {
                RenameFlags::ATOMIC | RenameFlags::OVERWRITE
            } else {
                RenameFlags::empty()
            };
            s.rename(&old, &new, Some(flags))?;
        } else if replace {
            fs::rename(old, new)?
        } else {
            // A concurrent creator wins. Never clobber a new file in Copy mode.
            fs::hard_link(old, new)?;
            fs::remove_file(self.at(temp))?;
        }
        Ok(())
    }
}
pub enum Writer {
    Local(fs::File),
    Remote(ssh2::File),
}
impl Writer {
    pub fn append(&mut self, data: &[u8]) -> Result<()> {
        match self {
            Self::Local(f) => f.write_all(data)?,
            Self::Remote(f) => f.write_all(data)?,
        }
        Ok(())
    }
    pub fn finish(self) -> Result<()> {
        match self {
            Self::Local(f) => f.sync_all()?,
            Self::Remote(mut f) => {
                f.flush()?;
                f.close()?
            }
        }
        Ok(())
    }
}
pub fn check_name(name: &str) -> Result<()> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.ends_with([' ', '.'])
        || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || name.chars().any(char::is_control)
    {
        return Err("LOC-03 Incompatible filename".into());
    }
    let stem = name.split('.').next().unwrap_or("").to_uppercase();
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.ends_with(|c: char| c.is_ascii_digit()))
    {
        return Err("LOC-03 Reserved filename".into());
    }
    Ok(())
}
