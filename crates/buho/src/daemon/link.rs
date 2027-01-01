//! The link to the robot: a USB serial port or the simulator. Both speak the same lines.

use std::io::{ErrorKind, Read, Write};
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};
use buho_proto::{Event, LINE_MAX, ROBOTS, VERSION, decode_event};
use serialport::{SerialPortInfo, SerialPortType};
use tokio::sync::mpsc;

use super::hub::{Hub, Line};

/// Collects bytes to lines. A line that is too long is dropped whole.
#[derive(Default)]
pub struct Lines {
    line: Vec<u8>,
    skip: bool,
}

impl Lines {
    /// Adds bytes and calls `each` for every line that is complete.
    pub fn feed(&mut self, bytes: &[u8], mut each: impl FnMut(&[u8])) {
        for &b in bytes {
            if b == b'\n' {
                if !self.skip && !self.line.is_empty() {
                    each(&self.line);
                }
                self.line.clear();
                self.skip = false;
            } else if b != b'\r' && !self.skip {
                self.skip = self.line.len() >= LINE_MAX;
                self.line.push(b);
            }
        }
    }
}

/// Looks for the robot for ever. Runs in a thread of its own.
pub fn serial(hub: &Arc<Hub>, wanted: Option<&str>) {
    let mut last = String::new();
    loop {
        let problem = match find(wanted) {
            Some(port) => {
                let end = talk(hub, &port);
                hub.disconnected();
                format!("{port}: {}", end.err().map_or_else(|| "closed".to_owned(), |e| format!("{e:#}")))
            }
            None => "no robot on USB; it connects by itself when it is plugged in".to_owned(),
        };
        if problem != last {
            eprintln!("buho: {problem}");
            last = problem;
        }
        sleep(Duration::from_secs(1));
    }
}

fn find(wanted: Option<&str>) -> Option<String> {
    if let Some(port) = wanted {
        return Some(port.to_owned());
    }
    serialport::available_ports().ok()?.into_iter().find(is_ours).map(|p| p.port_name)
}

fn is_ours(port: &SerialPortInfo) -> bool {
    // On the Mac each device is there twice. `tty` waits for a modem, `cu` does not.
    let SerialPortType::UsbPort(usb) = &port.port_type else { return false };
    !port.port_name.starts_with("/dev/tty.") && usb.serial_number.as_deref().is_some_and(is_a_desk_robot)
}

/// The USB serial number, set by the firmware, begins with the name of one of the desk robots and a dash. Other robots on this computer use
/// the same vendor and product number, so the number alone is not enough, and a port that does not carry such a name is never opened:
/// opening can restart a foreign board.
fn is_a_desk_robot(serial: &str) -> bool {
    ROBOTS.iter().any(|robot| serial.strip_prefix(robot).is_some_and(|rest| rest.starts_with('-')))
}

fn talk(hub: &Arc<Hub>, name: &str) -> Result<()> {
    let mut port = serialport::new(name, 115_200).timeout(Duration::from_millis(15)).open().context("cannot open")?;
    port.write_data_terminal_ready(true)?;
    converse(hub, &mut port)
}

/// Shakes hands and passes lines on in both directions until something breaks.
fn converse(hub: &Arc<Hub>, port: &mut (impl Read + Write)) -> Result<()> {
    let (tx, mut rx) = mpsc::channel::<Line>(64);
    let mut tx = Some(tx);
    let (mut lines, mut buf) = (Lines::default(), [0u8; 512]);
    let opened = Instant::now();
    let mut asked: Option<Instant> = None;
    loop {
        if tx.is_some() {
            if opened.elapsed() > Duration::from_secs(4) {
                bail!("it does not answer like the robot");
            }
            if asked.is_none_or(|t| t.elapsed() > Duration::from_millis(700)) {
                port.write_all(b"\n{\"do\":\"hello\",\"v\":1}\n")?;
                asked = Some(Instant::now());
            }
        }
        while let Ok(line) = rx.try_recv() {
            port.write_all(line.as_bytes())?;
            port.write_all(b"\n")?;
        }
        let n = match port.read(&mut buf) {
            Ok(0) => bail!("unplugged"),
            Ok(n) => n,
            Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted) => 0,
            Err(e) => return Err(e).context("unplugged"),
        };
        let mut wrong = None;
        lines.feed(&buf[..n], |line| match decode_event(line) {
            Ok(Event::Info(info)) => {
                if !ROBOTS.contains(&info.robot.as_str()) {
                    wrong = Some(format!("this is `{}`, not our robot", info.robot));
                } else if info.v != VERSION {
                    wrong =
                        Some(format!("the robot speaks version {} of the protocol, this program {VERSION}", info.v));
                } else if let Some(tx) = tx.take() {
                    eprintln!(
                        "buho: robot {} connected, firmware {}, last start: {}",
                        info.serial, info.fw, info.reset
                    );
                    hub.connected(info, tx);
                }
            }
            Ok(event) => hub.heard(&event),
            // The log of the firmware starts with `#`. Everything else is noise.
            Err(_) if line.starts_with(b"# ") => eprintln!("robot: {}", String::from_utf8_lossy(&line[2..])),
            Err(_) => {}
        });
        if let Some(wrong) = wrong {
            bail!(wrong);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(name: &str, serial: &str) -> SerialPortInfo {
        let usb = serialport::UsbPortInfo {
            vid: 0x303a,
            pid: 0x3001,
            serial_number: Some(serial.into()),
            manufacturer: None,
            product: None,
        };
        SerialPortInfo { port_name: name.into(), port_type: SerialPortType::UsbPort(usb) }
    }

    #[test]
    fn other_robots_are_left_alone() {
        assert!(is_ours(&port("/dev/cu.usbmodem1", "buho-a1b2c3")));
        assert!(is_ours(&port("/dev/cu.usbmodem1", "vigia-a1b2c3")));
        assert!(!is_ours(&port("/dev/cu.usbmodem1", "buhonero-a1b2c3")));
        assert!(!is_ours(&port("/dev/tty.usbmodem1", "buho-a1b2c3")));
        assert!(!is_ours(&port("/dev/cu.usbmodem2", "lazaro-a1b2c3")));
        assert!(!is_ours(&SerialPortInfo { port_name: "/dev/cu.x".into(), port_type: SerialPortType::Unknown }));
    }

    #[test]
    fn a_line_that_is_too_long_is_dropped_whole() {
        let mut lines = Lines::default();
        let mut got = vec![];
        let long = [b'x'; LINE_MAX + 50];
        lines.feed(&long, |l| got.push(l.to_vec()));
        lines.feed(b"tail\n{\"a\"", |l| got.push(l.to_vec()));
        lines.feed(b":1}\r\n\n", |l| got.push(l.to_vec()));
        assert_eq!(got, [b"{\"a\":1}".to_vec()]);
    }
}

/// The real conversation with the real core at the other end of a wire that is only simulated.
#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used)]
mod wire {
    use std::os::unix::net::UnixStream;

    use buho_core::{Buho, Identity, Trims};
    use buho_proto::{Command, State, encode_event};

    use super::*;
    use crate::home::Settings;

    /// A robot that runs until its plug is pulled.
    fn robot(mut wire: UnixStream) {
        let id = Identity { fw: "test", serial: "a1b2c3".try_into().unwrap(), sim: false, reset: "power" };
        let mut buho = Buho::new(id, Trims::default(), 1);
        wire.set_read_timeout(Some(Duration::from_millis(5))).unwrap();
        let (mut lines, mut buf, start) = (Lines::default(), [0u8; 256], Instant::now());
        wire.write_all(b"# INFO something in the log\ngarbage\n").unwrap();
        loop {
            let now = start.elapsed().as_millis() as u64;
            match wire.read(&mut buf) {
                Ok(0) => return,
                Ok(n) => lines.feed(&buf[..n], |l| buho.line(now, l)),
                Err(_) => {}
            }
            buho.tick(now);
            while let Some(e) = buho.next_event() {
                if wire.write_all(&encode_event(&e)).and_then(|()| wire.write_all(b"\n")).is_err() {
                    return;
                }
            }
        }
    }

    fn plug_in(hub: &Arc<Hub>) -> (UnixStream, std::thread::JoinHandle<()>) {
        let (ours, theirs) = UnixStream::pair().unwrap();
        ours.set_read_timeout(Some(Duration::from_millis(10))).unwrap();
        let plug = theirs.try_clone().unwrap();
        std::thread::spawn(move || robot(theirs));
        let hub = hub.clone();
        let link = std::thread::spawn(move || {
            let mut ours = ours;
            assert!(converse(&hub, &mut ours).is_err());
            hub.disconnected();
        });
        (plug, link)
    }

    fn wait(hub: &Hub, what: &str, ok: impl Fn(&serde_json::Value) -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        while !ok(&hub.status()) {
            assert!(Instant::now() < end, "{what}: {:#}", hub.status());
            sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_robot_that_comes_back_is_up_to_date() {
        let hub = Arc::new(Hub::new(Settings::default()));
        let state = |s: State, source: &str| {
            let _ =
                hub.command(&Command::State(buho_proto::StateReport::new(s, buho_proto::Source::new(source).unwrap())));
        };
        state(State::NeedsYou, "deploy"); // before any robot is there
        for _ in 0..2 {
            let (plug, link) = plug_in(&hub);
            wait(&hub, "connected", |s| s["connected"] == true && s["robot"]["serial"] == "a1b2c3");
            wait(&hub, "shows the question", |s| s["report"]["state"] == "needs_you");
            plug.shutdown(std::net::Shutdown::Both).unwrap();
            link.join().unwrap();
            assert_eq!(hub.status()["connected"], false);
        }
        state(State::Idle, "deploy");
        let (plug, link) = plug_in(&hub);
        wait(&hub, "calm", |s| s["report"]["state"] == "idle" && s["report"]["waiting"] == 0);
        plug.shutdown(std::net::Shutdown::Both).unwrap();
        link.join().unwrap();
    }

    #[test]
    fn something_else_on_the_port_is_left_alone() {
        let hub = Arc::new(Hub::new(Settings::default()));
        let (mut ours, mut theirs) = UnixStream::pair().unwrap();
        ours.set_read_timeout(Some(Duration::from_millis(10))).unwrap();
        theirs.write_all(b"{\"ev\":\"info\",\"robot\":\"other\",\"v\":1,\"fw\":\"1\",\"serial\":\"x\",\"reset\":\"power\",\"yaw_min\":0,\"yaw_max\":0,\"pitch_min\":0,\"pitch_max\":0}\n").unwrap();
        let e = converse(&hub, &mut ours).unwrap_err();
        assert!(e.to_string().contains("not our robot"), "{e}");
        assert_eq!(hub.status()["connected"], false);
    }
}
