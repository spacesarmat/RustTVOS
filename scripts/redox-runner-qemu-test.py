#!/usr/bin/env python3
"""Redox real process-runner test (M2-01/M2-02 follow-up).

Boots the pinned Redox image in QEMU inside the build container, logs in over
the serial console as `user`, transfers a cross-compiled guest self-test binary
into the guest over the serial console (base64), then runs the guest self-test
and checks the markers printed by it:

- NORMAL_EXIT_PASS: a child process that exits with code 0 is a normal exit.
- CRASH_ISOLATION_PASS: a child process that exits with code 3 is marked Failed
  while another service process is still Running.
- RESTART_PASS: the supervisor tick starts a new process with a new pid.
- STOP_PASS: a planned stop kills a live process and marks it Stopped.
- PER_SERVICE_POLICY_PASS: a service with its own policy (limit 1, 50 ms
  delay) restarts once and then becomes Degraded.
- NO_POLICY_PASS: a service without a policy stays Failed with zero attempts
  and is never restarted.
- RUNNER_SELFTEST_PASS: all checks passed inside the Redox guest.

The guest shell command runs, in order: `base64 -d` into the guest binary,
`echo DECODE_DONE`, `chmod 755`, `wc -c` and the self-test binary. The base64
payload is typed into the running `base64 -d` process and ended with Ctrl-D,
so the rest of the command line starts only after decoding finishes. The
serial echo of the payload is discarded.

The script prints PASS or FAIL and writes a log with a header, the commands,
the cleaned raw transcript and the parsed result. Exit code 0 means PASS.

Run inside the container that holds the Redox build tree (see
docs/operations/redox-build-environment.md section 6a):

    python3 redox-runner-qemu-test.py \
        --redox-dir /work/redox-m1-clean \
        --binary /work/rusttvos/target/x86_64-unknown-redox/release/redox-runner-guest \
        --log /work/runner-qemu.log

This script uses the Python standard library only. It does not modify the
Redox source tree. QEMU writes to the disk image during boot, so the image
hash before the run is recorded in the log.
"""

import argparse
import base64
import hashlib
import os
import pty
import re
import select
import signal
import subprocess
import sys
import time

DONE_TOKEN = "DECODE_DONE"
GUEST_BINARY = "/tmp/redox-runner-guest"
QEMU_MAKE_ARGS = ["make", "qemu", "gpu=no", "kvm=no"]
EXPECTED_MARKERS = [
    "RUNNER_SELFTEST_BEGIN",
    "NORMAL_EXIT_PASS",
    "CRASH_ISOLATION_PASS",
    "RESTART_PASS",
    "STOP_PASS",
    "PER_SERVICE_POLICY_PASS",
    "NO_POLICY_PASS",
    "RUNNER_SELFTEST_PASS",
]
FAIL_MARKER = "RUNNER_SELFTEST_FAIL"
GUEST_COMMAND = (
    "base64 -d > "
    + GUEST_BINARY
    + "; echo "
    + DONE_TOKEN
    + "; chmod 755 "
    + GUEST_BINARY
    + "; wc -c "
    + GUEST_BINARY
    + "; "
    + GUEST_BINARY
)
ANSI_OSC = re.compile(r"\x1b\][^\x07]*\x07")
ANSI_CSI = re.compile(r"\x1b\[[0-9;?]*[a-zA-Z]")
ANSI_CHARSET = re.compile(r"\x1b[()][A-Z0-9]")


def clean_text(data: bytes) -> str:
    text = data.decode("utf-8", "replace")
    text = ANSI_OSC.sub("", text)
    text = ANSI_CSI.sub("", text)
    text = ANSI_CHARSET.sub("", text)
    text = text.replace("\x00", "")
    return text.replace("\r", "\n")


def sha256_file(path: str) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def run_test(redox_dir: str, binary: str, login_timeout: float, test_timeout: float):
    image = os.path.join(redox_dir, "build", "x86_64", "desktop", "harddrive.img")
    if not os.path.isfile(image):
        return False, [], "image not found: " + image, b"", {}
    if not os.path.isfile(binary):
        return False, [], "binary not found: " + binary, b"", {}
    with open(binary, "rb") as handle:
        payload = handle.read()
    encoded = base64.b64encode(payload).decode("ascii")
    encoded_lines = "".join(
        encoded[i : i + 64] + "\n" for i in range(0, len(encoded), 64)
    ).encode("ascii")

    env = dict(os.environ)
    env.update(
        {
            "PODMAN_BUILD": "0",
            "SKIP_CHECK_TOOLS": "1",
            "FSTOOLS_NO_MOUNT": "1",
        }
    )
    meta = {
        "image": image,
        "image_sha256_before": sha256_file(image),
        "binary": binary,
        "binary_sha256": sha256_file(binary),
        "binary_size": len(payload),
        "uname": " ".join(os.uname()),
    }
    master, slave = pty.openpty()
    proc = subprocess.Popen(
        QEMU_MAKE_ARGS,
        cwd=redox_dir,
        env=env,
        stdin=slave,
        stdout=slave,
        stderr=slave,
        preexec_fn=os.setsid,
    )
    os.close(slave)
    buf = bytearray()
    capture = True

    def pump(seconds: float) -> None:
        end = time.time() + seconds
        while time.time() < end:
            ready, _, _ = select.select([master], [], [], 0.1)
            if not ready:
                continue
            try:
                data = os.read(master, 65536)
            except OSError:
                return
            if not data:
                return
            if capture:
                buf.extend(data)

    def wait_for_bytes(needle: bytes, timeout: float) -> bool:
        end = time.time() + timeout
        while time.time() < end:
            if needle in buf:
                return True
            pump(0.2)
        return needle in buf

    def send_and_drain(data: bytes) -> None:
        view = memoryview(data)
        while view:
            readable, writable, _ = select.select([master], [master], [], 0.5)
            if readable:
                try:
                    os.read(master, 65536)
                except OSError:
                    return
            if writable:
                try:
                    written = os.write(master, view[:4096])
                except OSError:
                    return
                view = view[written:]

    def wait_and_capture_after_line(token: str, timeout: float):
        """Wait for an output line, then capture everything after it.

        Returns the bytes seen after the token, or None on timeout.
        """
        tail = bytearray()
        needle = token.encode()
        end = time.time() + timeout
        while time.time() < end:
            ready, _, _ = select.select([master], [], [], 0.2)
            if not ready:
                continue
            try:
                data = os.read(master, 65536)
            except OSError:
                return None
            if not data:
                return None
            tail.extend(data)
            if len(tail) > 16384:
                del tail[:-16384]
            if needle in tail:
                lines = {line.strip() for line in clean_text(bytes(tail)).splitlines()}
                if token in lines:
                    index = tail.rfind(needle)
                    return bytes(tail[index + len(needle) :])
        return None

    steps = []
    try:
        if not wait_for_bytes(b"redox login:", login_timeout):
            steps.append("FAIL: login prompt not seen")
            return False, steps, "login prompt not seen", bytes(buf), meta
        steps.append("login prompt seen")
        time.sleep(0.3)
        os.write(master, b"user\n")
        if not wait_for_bytes(b"Welcome to Redox OS!", 30.0):
            steps.append("FAIL: login banner not seen after user name")
            return False, steps, "login banner not seen", bytes(buf), meta
        pump(4.0)
        steps.append("logged in as user (welcome banner and shell prompt seen)")

        # Start the single guest command line. base64 reads the payload from
        # the serial console until Ctrl-D; the rest runs after it returns.
        buf.clear()
        os.write(master, (GUEST_COMMAND + "\n").encode())
        pump(1.5)
        buf.clear()
        capture = False
        started = time.time()
        send_and_drain(encoded_lines)
        os.write(master, b"\x04")
        trailing = wait_and_capture_after_line(DONE_TOKEN, 240.0)
        if trailing is None:
            capture = True
            steps.append("FAIL: base64 decode did not finish")
            return False, steps, "base64 decode did not finish", bytes(buf), meta
        transfer_seconds = time.time() - started
        capture = True
        buf.extend(trailing)
        steps.append(
            "binary transferred over serial ("
            + str(len(payload))
            + " bytes, base64, "
            + format(transfer_seconds, ".1f")
            + " s)"
        )

        # Wait for the guest self-test to finish. Child processes print
        # markers to the same serial console.
        end = time.time() + test_timeout
        finished = False
        while time.time() < end:
            pump(0.2)
            lines = {line.strip() for line in clean_text(bytes(buf)).splitlines()}
            if any(
                line == marker or line.startswith(marker + " ")
                for line in lines
                for marker in ("RUNNER_SELFTEST_PASS", FAIL_MARKER)
            ):
                finished = True
                break
        if not finished:
            steps.append("FAIL: guest self-test did not finish")
            return False, steps, "guest self-test did not finish", bytes(buf), meta
        pump(1.0)
        text = clean_text(bytes(buf))
        lines = {line.strip() for line in text.splitlines()}
        size_text = str(len(payload))
        if not any(
            line == size_text or line.startswith(size_text + " ") for line in lines
        ):
            steps.append("FAIL: guest file size differs from host size " + size_text)
            return False, steps, "guest file size mismatch", bytes(buf), meta
        steps.append("guest file size matches host: " + size_text + " bytes")
        for marker in EXPECTED_MARKERS:
            if not any(line == marker or line.startswith(marker + " ") for line in lines):
                steps.append("FAIL: missing marker " + marker)
                return False, steps, "missing marker " + marker, bytes(buf), meta
            steps.append("marker seen: " + marker)
        if any(FAIL_MARKER in line for line in lines):
            steps.append("FAIL: guest reported " + FAIL_MARKER)
            return False, steps, FAIL_MARKER, bytes(buf), meta
        steps.append("all guest self-test markers seen")
        return True, steps, "", bytes(buf), meta
    finally:
        try:
            os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
        except OSError:
            pass
        time.sleep(0.5)
        try:
            os.close(master)
        except OSError:
            pass


def main() -> int:
    parser = argparse.ArgumentParser(description="Redox real process-runner test")
    parser.add_argument("--redox-dir", default="/work/redox")
    parser.add_argument("--binary", required=True, help="guest self-test binary")
    parser.add_argument("--log", default="-", help="log path or - for stdout")
    parser.add_argument("--login-timeout", type=float, default=120.0)
    parser.add_argument("--test-timeout", type=float, default=120.0)
    args = parser.parse_args()

    start = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    ok, steps, error, raw, meta = run_test(
        args.redox_dir, args.binary, args.login_timeout, args.test_timeout
    )
    end = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    result = "PASS" if ok else "FAIL"

    header = [
        "# Redox process-runner QEMU test log",
        "# Date (UTC): " + start + " to " + end,
        "# Tool: scripts/redox-runner-qemu-test.py",
        "# Environment: " + meta.get("uname", "unknown"),
        "# Image: " + meta.get("image", "unknown"),
        "# Image sha256 before run: " + meta.get("image_sha256_before", "unknown"),
        "# Guest binary: " + meta.get("binary", "unknown"),
        "# Guest binary sha256: " + meta.get("binary_sha256", "unknown"),
        "# Guest binary size: " + str(meta.get("binary_size", "unknown")),
        "# QEMU: " + " ".join(QEMU_MAKE_ARGS),
        "# Guest user: user, serial console over stdio pty",
        "# Guest command: " + GUEST_COMMAND,
        "# Transfer: base64 payload typed to base64 -d over serial, ended with Ctrl-D",
        "# Expected markers: " + ", ".join(EXPECTED_MARKERS),
        "# Result: " + result,
    ]
    if error:
        header.append("# Error: " + error)
    body = [
        "",
        "## Steps",
        *["- " + step for step in steps],
        "",
        "## Raw serial transcript after decode (ANSI escapes removed)",
        clean_text(raw),
        "",
    ]
    report = "\n".join(header + body)

    if args.log == "-":
        sys.stdout.write(report)
    else:
        with open(args.log, "w", encoding="utf-8", newline="\n") as handle:
            handle.write(report)
        print(result + ": " + ("ok" if ok else error))

    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
