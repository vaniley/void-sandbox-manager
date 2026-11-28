use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        linux::net::SocketAddrExt,
        unix::{
            fs::OpenOptionsExt,
            net::{SocketAddr, UnixListener, UnixStream},
            process::CommandExt,
        },
    },
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use crate::{Error, ProfileId, Result, State};

use super::{engine, private_dir, storage::Store};

const TICK: Duration = Duration::from_millis(45);
const STOP_TIMEOUT: Duration = Duration::from_secs(5);

fn socket_name(id: &ProfileId) -> String {
    let uid = unsafe { libc::geteuid() };
    format!("org.void.sandbox.v1.{uid}.{}", id.as_str())
}

fn listener(id: &ProfileId) -> Result<UnixListener> {
    let socket = UnixListener::bind_addr(&SocketAddr::from_abstract_name(socket_name(id))?)
        .map_err(|error| {
            if error.kind() == io::ErrorKind::AddrInUse {
                Error::Busy
            } else {
                error.into()
            }
        })?;
    socket.set_nonblocking(true)?;
    Ok(socket)
}

pub fn lease(root: &Path, id: &ProfileId) -> Result<File> {
    let directory = root.join("leases");
    private_dir(&directory)?;
    let file = lease_file(&directory, id, true)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(std::fs::TryLockError::WouldBlock) => Err(Error::Busy),
        Err(std::fs::TryLockError::Error(error)) => Err(error.into()),
    }
}

fn lease_file(directory: &Path, id: &ProfileId, create: bool) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(create)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(directory.join(id.as_str()))
}

fn has_lease(root: &Path, id: &ProfileId) -> io::Result<bool> {
    let file = match lease_file(&root.join("leases"), id, false) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    match file.try_lock() {
        Ok(()) => Ok(false),
        Err(std::fs::TryLockError::WouldBlock) => Ok(true),
        Err(std::fs::TryLockError::Error(error)) => Err(error),
    }
}

fn verify_peer(stream: &UnixStream) -> Result<()> {
    let mut peer = std::mem::MaybeUninit::<libc::ucred>::uninit();
    let mut length = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SO_PEERCRED is supplied by the kernel for the connected endpoint.
    if unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            peer.as_mut_ptr().cast(),
            &mut length,
        )
    } != 0
    {
        return Err(io::Error::last_os_error().into());
    }
    if length as usize != std::mem::size_of::<libc::ucred>()
        || unsafe { peer.assume_init().uid != libc::geteuid() }
    {
        return Err(Error::Invalid("Unexpected local supervisor owner"));
    }
    Ok(())
}

pub fn state(root: &Path, id: &ProfileId) -> State {
    match has_lease(root, id) {
        Ok(false) => return State::Stopped,
        Err(_) => return State::Unknown,
        Ok(true) => {}
    }
    match exchange(id, b'?', Duration::from_millis(200)) {
        Ok(Some(b'R')) => State::Running,
        Ok(Some(b'S')) => State::Stopping,
        Ok(Some(b'I')) => State::Starting,
        _ => State::Unknown,
    }
}

pub fn stop(root: &Path, id: &ProfileId) -> Result<()> {
    if !has_lease(root, id)? {
        return Ok(());
    }
    match exchange(id, b'X', Duration::from_secs(12))? {
        Some(b'D') => Ok(()),
        None if !has_lease(root, id)? => Ok(()),
        _ => Err(Error::Launch(
            "The supervisor could not confirm shutdown".into(),
        )),
    }
}

fn exchange(id: &ProfileId, message: u8, timeout: Duration) -> Result<Option<u8>> {
    let stream = match connect(id) {
        Ok(stream) => stream,
        Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    verify_peer(&stream)?;
    stream.set_write_timeout(Some(Duration::from_millis(150)))?;
    stream.set_read_timeout(Some(timeout))?;
    (&stream).write_all(&[message])?;
    let mut reply = [0];
    (&stream).read_exact(&mut reply)?;
    Ok(Some(reply[0]))
}

fn connect(id: &ProfileId) -> io::Result<UnixStream> {
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let name = socket_name(id);
    assert!(name.len() < address.sun_path.len());
    for (target, byte) in address.sun_path[1..].iter_mut().zip(name.bytes()) {
        *target = byte as libc::c_char;
    }
    let length = std::mem::offset_of!(libc::sockaddr_un, sun_path) + 1 + name.len();
    // A busy listen queue must not block the manager while it checks state.
    let raw = unsafe {
        libc::socket(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
            0,
        )
    };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    let fd = unsafe { OwnedFd::from_raw_fd(raw) };
    if unsafe {
        libc::connect(
            fd.as_raw_fd(),
            (&address as *const libc::sockaddr_un).cast(),
            length as libc::socklen_t,
        )
    } < 0
    {
        return Err(io::Error::last_os_error());
    }
    let stream = UnixStream::from(fd);
    stream.set_nonblocking(false)?;
    Ok(stream)
}

pub fn start(id: &ProfileId) -> Result<()> {
    let mut worker = Command::new(std::env::current_exe()?)
        .arg("--void-runtime-worker")
        .arg(id.as_str())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    let stdout = worker.stdout.take().expect("worker stdout is piped");
    thread::spawn(move || {
        let _ = worker.wait();
    });
    let mut poll = libc::pollfd {
        fd: stdout.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // A worker writes a single bounded line and closes its inherited pipe.
    let ready = unsafe { libc::poll(&mut poll, 1, 12_000) };
    if ready < 0 {
        return Err(io::Error::last_os_error().into());
    }
    if ready == 0 {
        return Err(Error::Launch(
            "Timed out waiting for the supervisor. Check the current profile status".into(),
        ));
    }
    let mut line = String::new();
    BufReader::new(stdout).take(2048).read_line(&mut line)?;
    match line.trim_end() {
        "OK" => Ok(()),
        "" => Err(Error::Launch("The supervisor exited during startup".into())),
        reason => Err(Error::Launch(reason.to_owned())),
    }
}

pub fn supervise(id: &ProfileId, root: &Path) -> Result<()> {
    let mut ready = false;
    let result = supervise_inner(id, root, &mut ready);
    if !ready && let Err(error) = &result {
        println!("{error}");
    }
    result
}

fn supervise_inner(id: &ProfileId, root: &Path, ready: &mut bool) -> Result<()> {
    let lock = lease(root, id)?;
    let listener = listener(id)?;
    let db = Store::open(root)?;
    let profile = db.require(id)?;
    if profile.archived {
        return Err(Error::Invalid(
            "Restore the archived profile before launching it",
        ));
    }
    let profiles = root.join("profiles");
    private_dir(&profiles)?;
    let directory = profiles.join(id.as_str());
    let launch = || {
        private_dir(&directory)?;
        let mut command = engine::command(profile.engine, &directory)?;
        let parent_pid = std::process::id() as libc::pid_t;
        // Only async-signal-safe syscalls run between fork and exec.
        unsafe {
            command.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(io::Error::last_os_error());
                }
                if libc::getppid() != parent_pid {
                    return Err(io::Error::from_raw_os_error(libc::ECHILD));
                }
                Ok(())
            });
        }
        Ok(Browser(
            command
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?,
        ))
    };
    let mut child = match launch() {
        Ok(child) => child,
        Err(error) => {
            db.mark_exit(id, Some(&format!("{error}")))?;
            return Err(error);
        }
    };
    let started = Instant::now();
    let mut requested_stop = None;
    let mut stop_clients: Vec<UnixStream> = Vec::new();

    loop {
        if child.exited()? {
            child.signal_group(libc::SIGKILL);
            let status = child.0.wait()?;
            let error = if !*ready || (requested_stop.is_none() && !status.success()) {
                Some(format!(
                    "{} exited ({status}). Check desktop display access and browser installation.",
                    profile.engine
                ))
            } else if requested_stop.is_some_and(|start: Instant| start.elapsed() >= STOP_TIMEOUT) {
                Some("Browser required a forced shutdown".to_owned())
            } else {
                None
            };

            let record = db.mark_exit(id, error.as_deref());
            drop(listener);
            drop(lock);
            for client in stop_clients {
                let _ = (&client).write_all(if record.is_ok() { b"D" } else { b"E" });
            }
            record?;
            if !*ready {
                return Err(Error::Launch(
                    error.unwrap_or_else(|| "Browser stopped during startup".into()),
                ));
            }
            return Ok(());
        }
        if let Some(requested) = requested_stop {
            if requested.elapsed() >= STOP_TIMEOUT {
                child.signal_group(libc::SIGKILL);
            }
        } else if !*ready && started.elapsed() >= Duration::from_millis(650) {
            db.mark_launch(id)?;
            // A launcher going away must not take down an already running browser.
            let _ = writeln!(io::stdout(), "OK");
            *ready = true;
        }

        // Limit work per tick so connection bursts cannot starve child reaping.
        for _ in 0..8 {
            let stream = match listener.accept() {
                Ok((stream, _)) => stream,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error.into()),
            };
            if verify_peer(&stream).is_err() {
                continue;
            }
            stream.set_read_timeout(Some(Duration::from_millis(40)))?;
            stream.set_write_timeout(Some(Duration::from_millis(40)))?;
            let mut request = [0];
            if (&stream).read_exact(&mut request).is_err() {
                continue;
            }
            match request[0] {
                b'?' => {
                    let answer = if requested_stop.is_some() {
                        b"S"
                    } else if *ready {
                        b"R"
                    } else {
                        b"I"
                    };
                    let _ = (&stream).write_all(answer);
                }
                b'X' if stop_clients.len() < 8 => {
                    if requested_stop.is_none() {
                        child.signal_leader(libc::SIGTERM);
                        requested_stop = Some(Instant::now());
                    }
                    stop_clients.push(stream);
                }
                _ => {}
            }
        }
        thread::sleep(TICK);
    }
}

struct Browser(Child);

impl Browser {
    fn exited(&self) -> Result<bool> {
        let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::zeroed();
        // A waitable child retains its PID until reaped, including after it exits.
        let result = unsafe {
            libc::waitid(
                libc::P_PID,
                self.0.id(),
                info.as_mut_ptr(),
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        if result < 0 {
            return Err(io::Error::last_os_error().into());
        }
        Ok(unsafe { info.assume_init().si_pid() } != 0)
    }

    fn signal_leader(&self, signal: i32) {
        unsafe { libc::kill(self.0.id() as libc::pid_t, signal) };
    }

    fn signal_group(&self, signal: i32) {
        unsafe { libc::kill(-(self.0.id() as libc::pid_t), signal) };
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        // ECHILD means the supervisor already reaped the leader.
        if self.exited().is_ok() {
            self.signal_group(libc::SIGKILL);
            let _ = self.0.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires local Unix socket and SO_PEERCRED permissions"]
    fn exchanges_status_with_verified_local_peer() {
        let id = super::super::new_id().unwrap();
        let listener = listener(&id).unwrap();
        listener.set_nonblocking(false).unwrap();
        let client = thread::spawn(move || {
            assert_eq!(
                exchange(&id, b'?', Duration::from_secs(2)).unwrap(),
                Some(b'R')
            );
        });
        let (stream, _) = listener.accept().unwrap();
        verify_peer(&stream).unwrap();
        let mut request = [0];
        (&stream).read_exact(&mut request).unwrap();
        assert_eq!(request, [b'?']);
        (&stream).write_all(b"R").unwrap();
        client.join().unwrap();
    }

    #[test]
    fn signals_owned_process_group_before_reaping_leader() {
        let mut browser = Browser(
            Command::new("/usr/bin/sleep")
                .arg("60")
                .process_group(0)
                .spawn()
                .unwrap(),
        );
        assert!(!browser.exited().unwrap());
        browser.signal_leader(libc::SIGTERM);
        let deadline = Instant::now() + Duration::from_secs(2);
        while !browser.exited().unwrap() {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(10));
        }
        browser.signal_group(libc::SIGKILL);
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(browser.0.wait().unwrap().signal(), Some(libc::SIGTERM));
    }
}
