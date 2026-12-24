"""Synthetic EMF byte builders shared by the test modules."""

from __future__ import annotations

import struct

EMF_MAGIC = 0x464D4520


def record(kind: int, payload: bytes = b"") -> bytes:
    """An EMF record: 4-byte type, 4-byte size (including the head) and payload."""
    return struct.pack("<II", kind, 8 + len(payload)) + payload


def words(*values: int) -> bytes:
    """Pack unsigned 32-bit words little-endian."""
    return b"".join(struct.pack("<I", value) for value in values)


def header(size: int = 112, *, head: bytes = b"head") -> bytes:
    """A minimal EMR_HEADER record of ``size`` bytes."""
    out = bytearray(size)
    struct.pack_into("<II", out, 0, 1, size)
    struct.pack_into("<I", out, 40, EMF_MAGIC)
    if head:
        out[size - 4 :] = head
    return bytes(out)


def eof() -> bytes:
    """An EMR_EOF record (type 14) with n_size_last 20."""
    return record(14, struct.pack("<III", 0, 16, 20))


def comment(data: bytes) -> bytes:
    """An EMR_COMMENT record carrying ``data`` with alignment padding."""
    payload = struct.pack("<I", len(data)) + data
    payload += b"\x00" * ((4 - len(payload) % 4) % 4)
    return record(70, payload)


def sample() -> bytes:
    """A small valid document: header, four records (one unknown), EOF and tail."""
    bounds = struct.pack("<iiii", 0, 0, 10, 10)
    polyline = bounds + struct.pack("<I", 1) + struct.pack("<ii", -2, 3) + b"poly"
    out = header()
    out += record(17, struct.pack("<I", 1))  # EMR_SETMAPMODE 1
    out += record(4, polyline)  # EMR_POLYLINE, one point (-2, 3)
    out += comment(b"EMF+" + bytes([1, 2, 3]))  # EMR_COMMENT, EMF+ stream
    out += record(999, b"unknown!")  # unknown record type
    out += eof()
    out += b"tail"
    return out
