"""Format detection: detect_format() and its Format strings."""

from __future__ import annotations

import struct

import pytest

import eikogram_emf
from support import header


def test_detects_emf():
    assert eikogram_emf.detect_format(header()) == "emf"
    assert eikogram_emf.detect_format(bytearray(header())) == "emf"


def test_detects_aldus_placeable_wmf():
    data = struct.pack("<I", 0x9AC6CDD7) + b"\x00" * 16
    assert eikogram_emf.detect_format(data) == "wmf_apm"


def test_detects_standard_wmf():
    data = struct.pack("<HH", 1, 9) + b"\x00" * 14
    assert eikogram_emf.detect_format(data) == "wmf_standard"


def test_too_short_raises_parse_error():
    with pytest.raises(eikogram_emf.ParseError, match="too short"):
        eikogram_emf.detect_format(b"\x00\x01\x02")


def test_unrecognised_raises_parse_error():
    with pytest.raises(eikogram_emf.ParseError, match="unrecognised format"):
        eikogram_emf.detect_format(b"\x00\x00\x00\x00")


def test_parse_error_is_an_emf_error_and_value_error():
    with pytest.raises(eikogram_emf.EmfError):
        eikogram_emf.detect_format(b"\x00")
    with pytest.raises(ValueError):
        eikogram_emf.detect_format(b"\x00")
