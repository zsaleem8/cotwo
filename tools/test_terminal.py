"""Exercise the release binary in a private POSIX pseudo-terminal."""

import argparse
import os
import pty
import re
import select
import signal
import subprocess
import termios
import time
from contextlib import contextmanager

HOME = b"\x1b[1;1H"
COLOR = b"\x1b[38;2;"
CLOCK = re.compile(rb"\d\d:\d\d:\d\d")


def read_for(master, seconds):
    end = time.monotonic() + seconds
    data = bytearray()
    while (remaining := end - time.monotonic()) > 0:
        if select.select([master], [], [], remaining)[0]:
            data.extend(os.read(master, 65536))
    return bytes(data)


def settings(slave):
    flags = termios.tcgetattr(slave)
    # PENDIN is kernel-managed on macOS.
    flags[3] &= ~getattr(termios, "PENDIN", 0)
    return flags


@contextmanager
def terminal(flags):
    master, slave = pty.openpty()
    termios.tcsetwinsize(slave, (24, 80))
    before = settings(slave)
    process = subprocess.Popen(
        ["target/release/cotwo", *flags], stdin=slave, stdout=slave,
        stderr=slave, start_new_session=True
    )
    try:
        yield process, master, slave
        cleanup = read_for(master, 0.2)
        assert process.wait(timeout=2) == 0
        assert b"\x1b[?1049l" in cleanup and b"\x1b[?25h" in cleanup
        assert b"\x1b[?7h" in cleanup
        assert settings(slave) == before
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)


def check_frame(data, height, width, flags, paused=False):
    # An idle scene may produce just one complete frame per key press.
    assert data.count(HOME) >= (1 if paused else 2)
    frame = data.split(HOME)[-1 if paused else -2]
    assert (COLOR in frame) == ("c" in flags)
    assert frame.isascii() == ("u" not in flags)
    plain = re.sub(rb"\x1b\[[0-9;]+m", b"", frame)
    rows = re.split(rb"\x1b\[\d+;1H", plain)
    assert len(rows) == height and all(len(row.decode()) == width for row in rows)
    return plain


def smoke(flags, exit_key):
    with terminal([flags] if flags else []) as (process, master, slave):
        first = read_for(master, 0.4)
        assert first.count(b"\x1b[?1049h") == 1 and b"\x1b[?25l" in first
        frame = check_frame(first, 24, 80, flags)
        assert CLOCK.search(frame) and b"1.00x" in frame

        def press(key, paused=False):
            os.write(master, key)
            return check_frame(read_for(master, 0.25), 24, 80, flags, paused)

        left, right = b"\x1b[D", b"\x1b[C"
        assert b"1.25x" in press(right)
        assert b"Paused 1.25x" in press(b" ", paused=True)
        assert b"Paused 1.00x" in press(left, paused=True)
        hidden = press(b"i", paused=True)
        assert not CLOCK.search(hidden) and b"1.00x" not in hidden and b"Paused" not in hidden
        assert read_for(master, 0.2) == b""
        # A resize must still wake a paused scene with its clock hidden.
        for height, width in [(40, 120), (24, 80)]:
            termios.tcsetwinsize(slave, (height, width))
            os.kill(process.pid, signal.SIGWINCH)
            resized = check_frame(read_for(master, 0.25), height, width, flags, paused=True)
            assert not CLOCK.search(resized)
        visible = press(b"i", paused=True)
        assert b"Paused 1.00x" in visible
        ticks = read_for(master, 1.2)
        assert 1 <= ticks.count(HOME) <= 2
        assert set(CLOCK.findall(ticks)) - set(CLOCK.findall(visible))
        resumed = press(b" ")
        assert b"Paused" not in resumed and b"1.00x" in resumed
        assert b"0.75x" in press(left)
        for height, width in [(40, 120), (4, 8), (1, 1), (24, 80)]:
            termios.tcsetwinsize(slave, (height, width))
            os.kill(process.pid, signal.SIGWINCH)
            frame = check_frame(read_for(master, 0.25), height, width, flags)
            assert bool(CLOCK.search(frame)) == (width >= 80)
            assert (b"0.75x" in frame) == (width >= 80)
        os.write(master, exit_key)
    print(flags or "default", "passed")


def measure(seconds):
    with terminal(["-cu"]) as (_, master, _):
        read_for(master, 0.4)
        start = time.monotonic()
        count = 0
        tail = b""
        while (remaining := seconds - (time.monotonic() - start)) > 0:
            data = tail + read_for(master, min(1, remaining))
            count += data.count(HOME)
            tail = data[-(len(HOME) - 1):]
        elapsed = time.monotonic() - start
        os.write(master, b"q")
    print(f"{count} frames in {elapsed:.2f} seconds, {count/elapsed:.2f} fps")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--seconds", type=int, default=0, help="also measure frame rate")
    args = parser.parse_args()
    for mode in ["", "-c", "-u", "-cu"]:
        smoke(mode, b"q" if "u" in mode else b"\x03")
    if args.seconds > 0:
        measure(args.seconds)
