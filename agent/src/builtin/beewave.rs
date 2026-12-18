// `beewave [device]`: read a bounded, read-only snapshot of a BeeWave board's serial **log**
// output (add-device-tools). BeeWave is a strictly receive-only ESP32 Wi-Fi/BLE sniffer. Its
// actual telemetry is binary (postcard) frames sent over Bluetooth LE to its companion PWA, NOT
// over USB serial; the USB serial port carries only the device's own debug log. So this built-in
// reads that debug log, which is useful for seeing a plugged-in board boot and run — it does not
// decode BeeWave telemetry (that would need a Bluetooth client, which Cyore is not). It opens the
// device **read-only**, captures a short snapshot, prints it, and never writes a byte back — so it
// can only ever observe, matching BeeWave's receive-only design and Cyore's "read only" rule.
//
// Standard library only. On Linux the device is opened non-blocking (`O_NONBLOCK`) so a quiet
// device never wedges the agent: reads return `WouldBlock` instead of hanging, and the capture
// ends on a short silence, a byte cap, or the deadline. Serial line settings (baud) are left as
// the device presents them; CDC-ACM ignores baud, which is the common BeeWave-over-USB case.

use std::io::{ErrorKind, Read};
use std::time::{Duration, Instant};

use super::Output;

// The capture below runs only on Linux (`read_device`) and in the tests; elsewhere `run` refuses,
// so these items are unused there, which is expected.
/// Never keep more than this from one snapshot (telemetry is a trickle of short lines).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const MAX_BYTES: usize = 64 * 1024;
/// Once some telemetry has arrived, this much silence ends the snapshot.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const IDLE_QUIET: Duration = Duration::from_millis(700);
/// Even a chatty device is snapshotted for at most this long.
const CAPTURE_CAP: Duration = Duration::from_secs(5);
/// How long to wait between reads while the device is momentarily quiet.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const POLL: Duration = Duration::from_millis(50);

/// Read a BeeWave snapshot from `path` (already safety-checked to be a serial-device path).
pub fn run(path: &str, deadline: Instant) -> Output {
    // Defensive re-check: the built-in only ever opens a USB-serial device, never any other file.
    if !crate::safety::is_serial_device(path) {
        return Output::failed(format!(
            "beewave: `{path}` is not a /dev/ttyACM* or /dev/ttyUSB* device"
        ));
    }
    // The snapshot ends at whichever comes first: the runner's deadline or the capture cap.
    let until = (Instant::now() + CAPTURE_CAP).min(deadline);

    #[cfg(target_os = "linux")]
    {
        read_device(path, until)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = until;
        Output::failed("beewave: reading a serial device is supported on Linux only".to_string())
    }
}

/// Open the device read-only and non-blocking, capture a snapshot, and format it.
#[cfg(target_os = "linux")]
fn read_device(path: &str, until: Instant) -> Output {
    use std::fs::OpenOptions;
    use std::os::unix::fs::OpenOptionsExt;
    // O_NONBLOCK on Linux: read() returns WouldBlock instead of waiting, so a silent device
    // cannot hang the agent. Read-only: no write bit is ever set on the handle.
    const O_NONBLOCK: i32 = 0o4000;
    let mut file = match OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(e) => {
            return Output::failed(format!(
                "beewave: cannot open {path}: {e}. Is BeeWave plugged in and is this the right device?"
            ));
        }
    };
    let (bytes, hit_cap) = capture(&mut file, until, IDLE_QUIET);
    format_snapshot(path, &bytes, hit_cap)
}

/// Read from `reader` until end of input, a short silence after some data (`idle`), the byte cap,
/// or `until`. Returns the bytes gathered and whether the byte cap was hit. Generic over the
/// reader so the loop can be tested without a real device. A `WouldBlock` error means "nothing
/// right now" (the non-blocking device is momentarily quiet), not a failure.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn capture<R: Read>(reader: &mut R, until: Instant, idle: Duration) -> (Vec<u8>, bool) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut last_data = Instant::now();
    let mut got_any = false;
    loop {
        if Instant::now() >= until {
            return (buf, false);
        }
        match reader.read(&mut chunk) {
            Ok(0) => return (buf, false), // device closed / end of input
            Ok(n) => {
                got_any = true;
                last_data = Instant::now();
                let room = MAX_BYTES - buf.len();
                buf.extend_from_slice(&chunk[..n.min(room)]);
                if buf.len() >= MAX_BYTES {
                    return (buf, true);
                }
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                if got_any && last_data.elapsed() >= idle {
                    return (buf, false); // a settled pause after real data: snapshot done
                }
                std::thread::sleep(POLL);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return (buf, false), // a real read error ends the snapshot with what we have
        }
    }
}

/// Present the captured bytes (lossy UTF-8) with a short header, or say the device was silent.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn format_snapshot(path: &str, bytes: &[u8], hit_cap: bool) -> Output {
    if bytes.is_empty() {
        return Output::ok(format!(
            "beewave: no serial log output from {path} in the snapshot window. Is a BeeWave board plugged in there? (Its Wi-Fi/BLE telemetry goes over Bluetooth to the PWA, not this port.)"
        ));
    }
    let text = String::from_utf8_lossy(bytes);
    let mut out = format!(
        "BeeWave serial log (read-only snapshot from {path}, {} bytes):\n{}",
        bytes.len(),
        text.trim_end()
    );
    if hit_cap {
        out.push_str("\n… (snapshot truncated at 64 KiB)");
    }
    Output::ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_capture_reads_to_end() {
        let mut src = Cursor::new(b"SSID=Loff ch=6 rssi=-42\nDEAUTH burst\n".to_vec());
        let (bytes, hit_cap) = capture(
            &mut src,
            Instant::now() + Duration::from_secs(1),
            IDLE_QUIET,
        );
        assert!(!hit_cap);
        assert_eq!(bytes, b"SSID=Loff ch=6 rssi=-42\nDEAUTH burst\n");
    }

    #[test]
    fn test_capture_honours_byte_cap() {
        let big = vec![b'x'; MAX_BYTES + 4096];
        let mut src = Cursor::new(big);
        let (bytes, hit_cap) = capture(
            &mut src,
            Instant::now() + Duration::from_secs(5),
            IDLE_QUIET,
        );
        assert!(hit_cap);
        assert_eq!(bytes.len(), MAX_BYTES);
    }

    #[test]
    fn test_capture_stops_at_deadline() {
        // A reader that is always "momentarily quiet": capture must still return by `until`.
        struct Blocking;
        impl Read for Blocking {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::from(ErrorKind::WouldBlock))
            }
        }
        let start = Instant::now();
        let (bytes, hit_cap) = capture(&mut Blocking, start, IDLE_QUIET); // already due
        assert!(bytes.is_empty());
        assert!(!hit_cap);
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn test_format_snapshot_empty_and_full() {
        let silent = format_snapshot("/dev/ttyACM0", b"", false);
        assert_eq!(silent.code, 0);
        assert!(silent.stdout.contains("no serial log output"));

        let full = format_snapshot("/dev/ttyACM0", b"line one\n", false);
        assert!(full.stdout.contains("BeeWave serial log"));
        assert!(full.stdout.contains("line one"));

        let capped = format_snapshot("/dev/ttyACM0", b"data", true);
        assert!(capped.stdout.contains("truncated"));
    }

    #[test]
    fn test_run_rejects_non_serial_path() {
        let out = run("/etc/passwd", Instant::now() + Duration::from_secs(1));
        assert_eq!(out.code, 1);
        assert!(out.stderr.contains("not a /dev/ttyACM"));
    }
}
