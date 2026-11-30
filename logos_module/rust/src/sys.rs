//! Isolated POSIX file & durability helpers (exempt from `logos-rust-lint` via `--allow-file sys.rs`).
//!
//! Covers:
//! - `flush_fd`: `F_FULLFSYNC` on macOS (falling back to `fsync`), `fsync` elsewhere;
//! - `read_bounded_regular`: single-fd `O_NONBLOCK` + `fstat` regular check + bounded read;
//! - `read_whole_nofollow`: `O_NOFOLLOW` + `O_NONBLOCK` + zeroizable buffer;
//! - `write_private` / `write_durable`: atomic `0600` temp file + flush + rename (+ dir sync);
//! - `bound_log`: `O_NOFOLLOW` + `ftruncate(fd, 0)` in place when past bound;
//! - `read_placed_key` / `remove_placed_key`: strict mode/link/uid/size checks + zeroize/pwrite/unlink.

#![allow(unsafe_code)]

use std::ffi::CString;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

pub const KEY_FILE_MAX: usize = 256;
pub const KEY_HEX_LEN: usize = 64;

fn path_cstring(path: &Path) -> Result<CString, String> {
    CString::new(path.as_os_str().as_bytes())
        .map_err(|_| format!("path contains NUL: {}", path.display()))
}

fn last_os_error() -> io::Error {
    io::Error::last_os_error()
}

fn os_err(what: &str, path: &Path, e: &io::Error) -> String {
    format!("{what} {}: {e}", path.display())
}

pub const CODE_KEY_FILE_UNSAFE: &str = "key-file-unsafe";

pub fn flush_fd(fd: libc::c_int) -> Result<(), io::Error> {
    #[cfg(target_os = "macos")]
    {
        let rc = unsafe { libc::fcntl(fd, libc::F_FULLFSYNC) };
        if rc == 0 {
            return Ok(());
        }
    }
    let rc = unsafe { libc::fsync(fd) };
    if rc == 0 {
        Ok(())
    } else {
        Err(last_os_error())
    }
}

pub fn private_dir(path: &Path) -> Result<(), String> {
    let c = path_cstring(path)?;
    let rc = unsafe { libc::mkdir(c.as_ptr(), 0o700) };
    if rc != 0 {
        let e = last_os_error();
        if e.raw_os_error() != Some(libc::EEXIST) {
            return Err(os_err("cannot make", path, &e));
        }
    }
    let rc = unsafe { libc::chmod(c.as_ptr(), 0o700) };
    if rc != 0 {
        return Err(os_err("cannot set the mode of", path, &last_os_error()));
    }
    Ok(())
}

pub fn make_keygen_dir(state_dir: &Path) -> Result<PathBuf, String> {
    let tmpl = state_dir.join(format!("{}XXXXXX", crate::keystore::KEYGEN_PREFIX));
    let mut bytes = tmpl.as_os_str().as_bytes().to_vec();
    bytes.push(0);
    let ptr = unsafe { libc::mkdtemp(bytes.as_mut_ptr().cast::<libc::c_char>()) };
    if ptr.is_null() {
        return Err(format!(
            "cannot make a key generation directory: {}",
            last_os_error()
        ));
    }
    bytes.pop(); // strip NUL
    Ok(PathBuf::from(std::ffi::OsStr::from_bytes(&bytes)))
}

pub fn chmod_0600(path: &Path) -> Result<(), io::Error> {
    let c = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
    if unsafe { libc::chmod(c.as_ptr(), 0o600) } != 0 {
        Err(last_os_error())
    } else {
        Ok(())
    }
}

pub fn rename_file(src: &Path, dst: &Path) -> Result<(), io::Error> {
    let cs = CString::new(src.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
    let cd = CString::new(dst.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
    if unsafe { libc::rename(cs.as_ptr(), cd.as_ptr()) } != 0 {
        Err(last_os_error())
    } else {
        Ok(())
    }
}

pub fn sync_dir_of(path: &Path) -> Result<(), io::Error> {
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let c = CString::new(dir.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(last_os_error());
    }
    let res = flush_fd(fd);
    unsafe { libc::close(fd) };
    res
}

/// Directory sync for key methods: open is tried twice (nothing asked of the medium yet),
/// flush is tried once. Returns `Ok(first_open_err)` on success, or `Err(io::Error)`.
pub fn sync_dir_key_retry(path: &Path, dir_fail_mode: i32) -> Result<Option<io::Error>, io::Error> {
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let c = CString::new(dir.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;

    let mut dfd: libc::c_int = -1;
    let mut first_err: Option<io::Error> = None;
    let mut last_err: Option<io::Error> = None;

    for attempt in 0..2 {
        if dfd >= 0 {
            break;
        }
        let opened = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC) };
        let mut e = if opened < 0 {
            Some(last_os_error())
        } else {
            None
        };
        dfd = opened;
        if attempt == 0 && dir_fail_mode == 2 {
            if dfd >= 0 {
                unsafe { libc::close(dfd) };
            }
            dfd = -1;
            e = Some(io::Error::from_raw_os_error(libc::EMFILE));
        }
        if attempt == 0 {
            first_err = e.as_ref().and_then(|err| err.raw_os_error().map(io::Error::from_raw_os_error));
        }
        last_err = e;
    }

    if dfd < 0 {
        return Err(last_err.unwrap_or_else(|| io::Error::from_raw_os_error(libc::EIO)));
    }

    let mut flush_res = flush_fd(dfd);
    if dir_fail_mode == 1 {
        flush_res = Err(io::Error::from_raw_os_error(libc::EIO));
    }
    unsafe { libc::close(dfd) };
    flush_res?;
    Ok(first_err)
}

/// Reads the regular file at `path` (bounded by `limit`), all from one `O_NONBLOCK` descriptor.
pub fn read_bounded_regular(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let c = path_cstring(path)?;
    let fd = unsafe {
        libc::open(
            c.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_NONBLOCK,
        )
    };
    if fd < 0 {
        return Err(os_err("cannot open", path, &last_os_error()));
    }
    let res = read_bounded_fd(fd, path, limit);
    unsafe { libc::close(fd) };
    res
}

fn read_bounded_fd(fd: libc::c_int, path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        return Err(os_err("cannot stat", path, &last_os_error()));
    }
    if (st.st_mode & libc::S_IFMT) != libc::S_IFREG {
        return Err(format!("{} is not a regular file", path.display()));
    }
    if st.st_size < 0 || (st.st_size as u64) > (limit as u64) {
        return Err(format!(
            "{} is larger than {limit} bytes",
            path.display()
        ));
    }
    let init_cap = (st.st_size as usize).saturating_add(1).min(limit + 1);
    let mut bytes = vec![0u8; init_cap.max(1)];
    let mut got = 0usize;
    loop {
        if got == bytes.len() {
            if bytes.len() > limit {
                return Err(format!(
                    "{} is larger than {limit} bytes",
                    path.display()
                ));
            }
            let new_len = (bytes.len() * 2).min(limit + 1);
            bytes.resize(new_len, 0);
        }
        let n = unsafe {
            libc::read(
                fd,
                bytes.as_mut_ptr().add(got).cast::<libc::c_void>(),
                bytes.len() - got,
            )
        };
        if n < 0 {
            let e = last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(os_err("cannot read", path, &e));
        }
        if n == 0 {
            break;
        }
        got += n as usize;
    }
    bytes.truncate(got);
    Ok(bytes)
}

/// Reads the whole regular file at `path` without following symlinks, into a zeroizing buffer.
pub fn read_whole_nofollow(path: &Path, max: usize) -> Result<Zeroizing<Vec<u8>>, io::Error> {
    let c = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
    let fd = unsafe {
        libc::open(
            c.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return Err(last_os_error());
    }
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        let e = last_os_error();
        unsafe { libc::close(fd) };
        return Err(e);
    }
    if (st.st_mode & libc::S_IFMT) != libc::S_IFREG {
        unsafe { libc::close(fd) };
        return Err(io::Error::from_raw_os_error(libc::EINVAL));
    }
    if st.st_size < 0 || (st.st_size as u64) > (max as u64) {
        unsafe { libc::close(fd) };
        return Err(io::Error::from_raw_os_error(libc::EFBIG));
    }
    let cap = (st.st_size as usize) + 1;
    let mut buf = Zeroizing::new(vec![0u8; cap]);
    let mut off = 0usize;
    loop {
        let k = unsafe {
            libc::read(
                fd,
                buf.as_mut_ptr().add(off).cast::<libc::c_void>(),
                cap - off,
            )
        };
        if k < 0 {
            let e = last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            unsafe { libc::close(fd) };
            return Err(e);
        }
        if k == 0 {
            break;
        }
        off += k as usize;
        if off == cap {
            // File grew since fstat.
            unsafe { libc::close(fd) };
            return Err(io::Error::from_raw_os_error(libc::EFBIG));
        }
    }
    unsafe { libc::close(fd) };
    buf.truncate(off);
    Ok(buf)
}

/// Writes `contents` at `path`, mode `0600` from creation, through `<path>.tmp`,
/// flushed and atomically renamed into place.
pub fn write_private(path: &Path, contents: &[u8]) -> Result<(), String> {
    let tmp = crate::keystore::tmp_of(path);
    let ctmp = path_cstring(&tmp)?;
    let cpath = path_cstring(path)?;
    unsafe { libc::unlink(ctmp.as_ptr()) };
    let fd = unsafe {
        libc::open(
            ctmp.as_ptr(),
            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_CLOEXEC,
            0o600 as libc::c_uint,
        )
    };
    if fd < 0 {
        return Err(os_err("cannot create", &tmp, &last_os_error()));
    }
    let mut off = 0usize;
    while off < contents.len() {
        let n = unsafe {
            libc::write(
                fd,
                contents.as_ptr().add(off).cast::<libc::c_void>(),
                contents.len() - off,
            )
        };
        if n < 0 {
            let e = last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            unsafe {
                libc::close(fd);
                libc::unlink(ctmp.as_ptr());
            }
            return Err(os_err("cannot write", &tmp, &e));
        }
        if n == 0 {
            let e = io::Error::from_raw_os_error(libc::EIO);
            unsafe {
                libc::close(fd);
                libc::unlink(ctmp.as_ptr());
            }
            return Err(os_err("cannot write", &tmp, &e));
        }
        off += n as usize;
    }
    let flush_res = flush_fd(fd);
    let close_rc = unsafe { libc::close(fd) };
    if let Err(e) = flush_res {
        unsafe { libc::unlink(ctmp.as_ptr()) };
        return Err(os_err("cannot finish", &tmp, &e));
    }
    if close_rc != 0 {
        let e = last_os_error();
        unsafe { libc::unlink(ctmp.as_ptr()) };
        return Err(os_err("cannot finish", &tmp, &e));
    }
    if unsafe { libc::rename(ctmp.as_ptr(), cpath.as_ptr()) } != 0 {
        let e = last_os_error();
        unsafe { libc::unlink(ctmp.as_ptr()) };
        return Err(os_err("cannot move into place", &tmp, &e));
    }
    Ok(())
}

/// `write_private`, then syncs the parent directory so the rename is durable.
pub fn write_durable(path: &Path, contents: &[u8]) -> Result<(), String> {
    write_private(path, contents)?;
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    sync_dir_of(path).map_err(|e| os_err("cannot sync", dir, &e))
}

/// Writes `bytes` to a brand-new `0600` file `tmp` (unlinking any stale `tmp` first),
/// without flushing or renaming (used for the keystore copy before the library edits it).
pub fn write_new_0600(tmp: &Path, bytes: &[u8]) -> Result<(), io::Error> {
    let ctmp = CString::new(tmp.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
    unsafe { libc::unlink(ctmp.as_ptr()) };
    let fd = unsafe {
        libc::open(
            ctmp.as_ptr(),
            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_CLOEXEC,
            0o600 as libc::c_uint,
        )
    };
    if fd < 0 {
        return Err(last_os_error());
    }
    let mut off = 0usize;
    let mut err: Option<io::Error> = None;
    while off < bytes.len() {
        let k = unsafe {
            libc::write(
                fd,
                bytes.as_ptr().add(off).cast::<libc::c_void>(),
                bytes.len() - off,
            )
        };
        if k < 0 {
            let e = last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            err = Some(e);
            break;
        }
        if k == 0 {
            err = Some(io::Error::from_raw_os_error(libc::EIO));
            break;
        }
        off += k as usize;
    }
    let close_rc = unsafe { libc::close(fd) };
    if err.is_none() && close_rc != 0 {
        err = Some(last_os_error());
    }
    if let Some(e) = err {
        unsafe { libc::unlink(ctmp.as_ptr()) };
        return Err(e);
    }
    Ok(())
}

/// Opens `path` with `O_RDONLY | O_NOFOLLOW | O_CLOEXEC` and flushes it to the medium.
pub fn flush_file_nofollow(path: &Path) -> Result<(), io::Error> {
    let c = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(last_os_error());
    }
    let res = flush_fd(fd);
    unsafe { libc::close(fd) };
    res
}

/// Empties `path` in place (`ftruncate(fd, 0)`) once it exceeds `bound` bytes.
/// A missing file returns `Ok(false)`. A symlink or non-regular file is refused.
pub fn bound_log(path: &Path, bound: usize) -> Result<bool, String> {
    let c = path_cstring(path)?;
    let fd = unsafe {
        libc::open(
            c.as_ptr(),
            libc::O_WRONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        let e = last_os_error();
        if e.raw_os_error() == Some(libc::ENOENT) {
            return Ok(false);
        }
        return Err(os_err("cannot open", path, &e));
    }
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        let e = last_os_error();
        unsafe { libc::close(fd) };
        return Err(os_err("cannot read the size of", path, &e));
    }
    if (st.st_mode & libc::S_IFMT) != libc::S_IFREG {
        unsafe { libc::close(fd) };
        return Err(format!("{} is not a regular file", path.display()));
    }
    let mut emptied = false;
    if st.st_size > bound as libc::off_t {
        if unsafe { libc::ftruncate(fd, 0) } != 0 {
            let e = last_os_error();
            unsafe { libc::close(fd) };
            return Err(os_err("cannot empty", path, &e));
        }
        emptied = true;
    }
    unsafe { libc::close(fd) };
    Ok(emptied)
}

#[derive(Clone, Copy, Debug)]
pub struct FileIdentity {
    pub dev: u64,
    pub ino: u64,
}

#[derive(Debug)]
pub enum PlacedKeyError {
    Missing(String),
    Unsafe { message: String, was_read: bool },
    Malformed { message: String, was_read: bool },
    Io { message: String, was_read: bool },
}

pub struct PlacedKey {
    pub hex: Zeroizing<String>,
    pub identity: FileIdentity,
}

/// Reads and checks the operator's placed key file in the plan's exact order:
/// `O_NOFOLLOW | O_NONBLOCK`, regular file, 1 link, mode `0600`, `geteuid()`, `<= 256` bytes,
/// then clears `O_NONBLOCK`, reads, validates 64 hex digits + at most one `\n`, wipes buffer.
pub fn read_placed_key(path: &Path) -> Result<PlacedKey, PlacedKeyError> {
    let c = path_cstring(path).map_err(|m| PlacedKeyError::Io {
        message: m,
        was_read: false,
    })?;
    let fd = unsafe {
        libc::open(
            c.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        let e = last_os_error();
        let msg = format!("the placed key cannot be opened: {e}");
        return if e.raw_os_error() == Some(libc::ENOENT) {
            Err(PlacedKeyError::Missing(msg))
        } else {
            Err(PlacedKeyError::Unsafe {
                message: msg,
                was_read: false,
            })
        };
    }
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        let e = last_os_error();
        unsafe { libc::close(fd) };
        return Err(PlacedKeyError::Io {
            message: os_err("cannot read the status of", path, &e),
            was_read: false,
        });
    }
    let euid = unsafe { libc::geteuid() };
    let unsafe_reason: Option<&str> = if (st.st_mode & libc::S_IFMT) != libc::S_IFREG {
        Some("not a regular file")
    } else if st.st_nlink != 1 {
        Some("more than one link")
    } else if (st.st_mode & 0o7777) != 0o600 {
        Some("a mode other than 0600")
    } else if st.st_uid != euid {
        Some("another user's")
    } else if st.st_size > KEY_FILE_MAX as libc::off_t {
        Some("over 256 bytes")
    } else {
        None
    };
    if let Some(why) = unsafe_reason {
        unsafe { libc::close(fd) };
        return Err(PlacedKeyError::Unsafe {
            message: format!("the placed key's file is {why}"),
            was_read: false,
        });
    }
    let fl = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if fl < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, fl & !libc::O_NONBLOCK) } != 0 {
        let e = last_os_error();
        unsafe { libc::close(fd) };
        return Err(PlacedKeyError::Io {
            message: os_err("cannot read", path, &e),
            was_read: false,
        });
    }
    let mut buf = Zeroizing::new([0u8; KEY_FILE_MAX + 2]);
    let mut off = 0usize;
    let mut read_err: Option<io::Error> = None;
    loop {
        let k = unsafe {
            libc::read(
                fd,
                buf.as_mut_ptr().add(off).cast::<libc::c_void>(),
                buf.len() - off,
            )
        };
        if k < 0 {
            let e = last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            read_err = Some(e);
            break;
        }
        if k == 0 {
            break;
        }
        off += k as usize;
        if off == buf.len() {
            break;
        }
    }
    unsafe { libc::close(fd) };
    if let Some(e) = read_err {
        return Err(PlacedKeyError::Io {
            message: os_err("cannot read", path, &e),
            was_read: true,
        });
    }
    if off > KEY_FILE_MAX {
        return Err(PlacedKeyError::Unsafe {
            message: "the placed key's file grew past 256 bytes".into(),
            was_read: true,
        });
    }
    let ok = (off == KEY_HEX_LEN || (off == KEY_HEX_LEN + 1 && buf[KEY_HEX_LEN] == b'\n'))
        && buf[..KEY_HEX_LEN].iter().all(|b| b.is_ascii_hexdigit());
    if !ok {
        return Err(PlacedKeyError::Malformed {
            message: "the placed key is not 64 hex digits and at most one newline".into(),
            was_read: true,
        });
    }
    let hex_str = String::from_utf8(buf[..KEY_HEX_LEN].to_vec()).unwrap_or_default();
    Ok(PlacedKey {
        hex: Zeroizing::new(hex_str),
        identity: FileIdentity {
            dev: st.st_dev as u64,
            ino: st.st_ino as u64,
        },
    })
}

/// Overwrites the placed key file (verified by `dev`/`ino`) with zeros, flushes,
/// unlinks it, and syncs its parent directory.
pub fn remove_placed_key(path: &Path, was: FileIdentity) -> Result<(), String> {
    let c = path_cstring(path)?;
    let fd = unsafe {
        libc::open(
            c.as_ptr(),
            libc::O_WRONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return Err(format!(
            "the placed key's file is left: {}",
            last_os_error()
        ));
    }
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0
        || (st.st_mode & libc::S_IFMT) != libc::S_IFREG
        || (st.st_dev as u64) != was.dev
        || (st.st_ino as u64) != was.ino
    {
        unsafe { libc::close(fd) };
        return Err("the placed key's file is left: it changed after it was read".into());
    }
    let zeros = [0u8; KEY_FILE_MAX];
    let n = if st.st_size > 0 {
        st.st_size as usize
    } else {
        0
    };
    let mut off = 0usize;
    let mut err: Option<io::Error> = None;
    while off < n {
        let chunk = (n - off).min(zeros.len());
        let k = unsafe {
            libc::pwrite(
                fd,
                zeros.as_ptr().cast::<libc::c_void>(),
                chunk,
                off as libc::off_t,
            )
        };
        if k < 0 {
            let e = last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            err = Some(e);
            break;
        }
        if k == 0 {
            err = Some(io::Error::from_raw_os_error(libc::EIO));
            break;
        }
        off += k as usize;
    }
    if err.is_none() {
        if let Err(e) = flush_fd(fd) {
            err = Some(e);
        }
    }
    unsafe { libc::close(fd) };
    if let Some(e) = err {
        return Err(format!("the placed key's file is left: {e}"));
    }
    if unsafe { libc::unlink(c.as_ptr()) } != 0 {
        return Err(format!(
            "the placed key's file is left, zeroed: {}",
            last_os_error()
        ));
    }
    if let Err(e) = sync_dir_of(path) {
        return Err(format!(
            "the placed key's file is removed, its directory not synced: {e}"
        ));
    }
    Ok(())
}
