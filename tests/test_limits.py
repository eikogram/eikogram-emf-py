"""Resource limits: ParseLimits and SerializeLimits."""

from __future__ import annotations

import struct

import pytest

import eikogram_emf
from support import eof, header, record, sample


def test_parse_limits_defaults():
    limits = eikogram_emf.ParseLimits()
    assert limits.max_input_bytes == 200 * 1024 * 1024
    assert limits.max_record_bytes == 128 * 1024 * 1024
    assert limits.max_records == 4 * 1024 * 1024
    assert limits.max_allocated_bytes == 640 * 1024 * 1024
    assert limits.max_work_units == 64 * 1024 * 1024


def test_serialize_limits_defaults():
    limits = eikogram_emf.SerializeLimits()
    assert limits.max_output_bytes == 200 * 1024 * 1024
    assert limits.max_work_units == 64 * 1024 * 1024


def test_limits_are_mutable_and_comparable():
    limits = eikogram_emf.ParseLimits(max_input_bytes=1024, max_records=10)
    assert limits.max_input_bytes == 1024
    assert limits.max_records == 10
    limits.max_input_bytes = 2048
    assert limits.max_input_bytes == 2048
    assert eikogram_emf.ParseLimits() == eikogram_emf.ParseLimits()
    assert limits != eikogram_emf.ParseLimits()


def test_parse_input_limit_exceeded():
    data = sample()
    limits = eikogram_emf.ParseLimits(max_input_bytes=10)
    with pytest.raises(eikogram_emf.ParseError, match="InputBytes limit exceeded"):
        eikogram_emf.parse(data, limits)


def test_parse_record_count_limit_exceeded():
    data = header() + record(17, struct.pack("<I", 1)) + eof()
    limits = eikogram_emf.ParseLimits(max_records=1)
    with pytest.raises(eikogram_emf.ParseError, match="RecordCount limit exceeded"):
        eikogram_emf.parse(data, limits)


def test_serialize_output_limit_exceeded():
    doc = eikogram_emf.parse(sample())
    limits = eikogram_emf.SerializeLimits(max_output_bytes=5)
    with pytest.raises(eikogram_emf.SerializeError, match="OutputBytes limit exceeded"):
        eikogram_emf.serialize(doc, limits)


def test_limits_are_optional_and_defaulted():
    doc = eikogram_emf.parse(sample(), limits=None)
    assert eikogram_emf.serialize(doc, limits=None) == sample()
    assert eikogram_emf.parse(sample(), limits=eikogram_emf.ParseLimits()) is not None
