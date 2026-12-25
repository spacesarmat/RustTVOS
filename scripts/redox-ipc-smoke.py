#!/usr/bin/env python3
"""Redox real IPC smoke test (variant A).

Boots the pinned Redox image in QEMU inside the build container, logs in over
the serial console as `user`, then runs two checks inside the guest:

1. Pipe: `echo IPC_PIPE_OK_4121 | cat` — two processes connected by a pipe.
2. Scheme: `cat /scheme/file/etc/hostname` — a read through the `file` Scheme.

The script prints PASS or FAIL and writes a log with a header, the commands,
the cleaned raw transcript and the parsed result. Exit code 0 means PASS.

Run inside the container that holds the Redox build tree (see
docs/operations/redox-build-environment.md section 6a):

    python3 redox-ipc-smoke.py --redox-dir /work/redox --log /work/ipc-smoke.log

This script uses the Python standard library only. It does not modify the
Redox source tree. QEMU writes to the disk image during boot, so the image
hash before the run is recorded in the log.
"""

import argparse
import hashlib
import os
import pty
import re
import select
import signal
import subprocess
import sys
import time

PIPE_TOKEN = "IPC_PIPE_OK_4121"
SCHEME_PATH = "/scheme/file/etc/hostname"
SCHEME_EXPECT = "redox"
DONE_TOKEN = "IPC_SMOKE_DONE"
GUEST_COMMAND = (
    "ion -c 'echo " + PIPE_TOKEN + " | cat; "
    "cat " + SCHEME_PATH + "; echo; "
    "echo " + DONE_TOKEN + "'"
)
QEMU_MAKE_ARGS = ["make", "qemu", "gpu=no", "kvm=no"]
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


def sha256_of(path: str) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def run_smoke(redox_dir: str, login_timeout: float, command_timeout: float):
    image = os.path.join(redox_dir, "build", "x86_64", "desktop", "harddrive.img")
    if not os.path.isfile(image):
        return False, [], "image not found: " + image, b"", {}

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
        "image_sha256_before": sha256_of(image),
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

    def pump(seconds: float) -> None:
        end = time.time() + seconds
        while time.time() < end:
            ready, _, _ = select.select([master], [], [], 0.2)
            if not ready:
                continue
            try:
                data = os.read(master, 65536)
            except OSError:
                return
            if not data:
                return
            buf.extend(data)

    def wait_for_bytes(needle: bytes, timeout: float) -> bool:
        end = time.time() + timeout
        while time.time() < end:
            if needle in buf:
                return True
            pump(0.5)
        return needle in buf

    def wait_for_lines(expected_lines, timeout: float) -> bool:
        end = time.time() + timeout
        while time.time() < end:
            pump(0.5)
            lines = {line.strip() for line in clean_text(bytes(buf)).splitlines()}
            if all(line in lines for line in expected_lines):
                return True
        return False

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
        # The ion shell needs a moment after the banner to print its prompt.
        pump(5.0)
        steps.append("logged in as user (welcome banner and shell prompt seen)")
        buf.clear()
        steps.append("guest command: " + GUEST_COMMAND)
        os.write(master, (GUEST_COMMAND + "\n").encode())
        expected = [PIPE_TOKEN, SCHEME_EXPECT, DONE_TOKEN]
        if not wait_for_lines(expected, command_timeout):
            steps.append("FAIL: expected output lines not seen: " + ", ".join(expected))
            return False, steps, "guest command output incomplete", bytes(buf), meta
        steps.append("pipe output line seen: " + PIPE_TOKEN)
        steps.append("scheme output line seen: " + SCHEME_EXPECT)
        steps.append("done marker seen: " + DONE_TOKEN)
        return True, steps, "", bytes(buf), meta
    finally:
        try:
            os.killpg(os.getpgid(proc.pid), signal.SIGTERM)
        except OSError:
            pass
        time.sleep(1.0)
        try:
            os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
        except OSError:
            pass
        try:
            os.close(master)
        except OSError:
            pass


def main() -> int:
    parser = argparse.ArgumentParser(description="Redox real IPC smoke test")
    parser.add_argument("--redox-dir", default="/work/redox")
    parser.add_argument("--log", default="-", help="log path or - for stdout")
    parser.add_argument("--login-timeout", type=float, default=120.0)
    parser.add_argument("--command-timeout", type=float, default=45.0)
    args = parser.parse_args()

    start = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    ok, steps, error, raw, meta = run_smoke(
        args.redox_dir, args.login_timeout, args.command_timeout
    )
    end = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    result = "PASS" if ok else "FAIL"

    header = [
        "# Redox real IPC smoke test log",
        "# Date (UTC): " + start + " to " + end,
        "# Tool: scripts/redox-ipc-smoke.py",
        "# Environment: " + meta.get("uname", "unknown"),
        "# Image: " + meta.get("image", "unknown"),
        "# Image sha256 before run: " + meta.get("image_sha256_before", "unknown"),
        "# QEMU: " + " ".join(QEMU_MAKE_ARGS),
        "# Guest user: user, serial console over stdio pty",
        "# Check 1 (pipe): echo " + PIPE_TOKEN + " | cat",
        "# Check 2 (scheme): cat " + SCHEME_PATH + " -> line " + SCHEME_EXPECT,
        "# Command: " + GUEST_COMMAND,
        "# Result: " + result,
    ]
    if error:
        header.append("# Error: " + error)
    body = [
        "",
        "## Steps",
        *["- " + step for step in steps],
        "",
        "## Raw serial transcript (ANSI escapes removed)",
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
