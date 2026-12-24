"""Parsing surface: Document, EmfHeader, RecordSpan, diagnostics and round-trip."""

from __future__ import annotations

import struct

import pytest

import eikogram_emf
from support import EMF_MAGIC, eof, header, record, sample, words


def test_module_surface():
    assert eikogram_emf.__version__ == "0.1.0"
    for name in [
        "Document",
        "EmfHeader",
        "RecordSpan",
        "RecordData",
        "Diagnostic",
        "ParseLimits",
        "SerializeLimits",
        "parse",
        "serialize",
        "detect_format",
        "opaque_prefix_len",
        "EmfError",
        "ParseError",
        "SerializeError",
        "EditError",
        "__version__",
    ]:
        assert name in eikogram_emf.__all__
        assert hasattr(eikogram_emf, name)

    assert issubclass(eikogram_emf.EmfError, ValueError)
    assert issubclass(eikogram_emf.ParseError, eikogram_emf.EmfError)
    assert issubclass(eikogram_emf.SerializeError, eikogram_emf.EmfError)
    assert issubclass(eikogram_emf.EditError, eikogram_emf.EmfError)


def test_parse_returns_a_document():
    doc = eikogram_emf.parse(sample())
    assert isinstance(doc, eikogram_emf.Document)
    assert doc.has_eof is True
    assert doc.is_edited is False
    assert doc.diagnostics == []
    assert doc.trailing_bytes == b"tail"
    assert doc.unframed_bytes == b""
    assert repr(doc) == "Document(records=5, diagnostics=0, has_eof=True, edited=False)"


def test_document_and_record_span_are_not_constructed_directly():
    with pytest.raises(TypeError):
        eikogram_emf.Document()
    with pytest.raises(TypeError):
        eikogram_emf.RecordSpan()


def test_header_fields_are_as_stored():
    doc = eikogram_emf.parse(sample())
    h = doc.header
    assert isinstance(h, eikogram_emf.EmfHeader)
    assert h.n_size == 112
    assert h.signature == EMF_MAGIC
    assert h.bounds == eikogram_emf.Rect(0, 0, 0, 0)
    assert h.frame == eikogram_emf.Rect(0, 0, 0, 0)
    assert h.version == 0
    assert h.n_bytes == 0
    assert h.n_records == 0
    # 112 bytes > 88 and > 100: the optional trailer fields are present.
    assert h.pixel_format == eikogram_emf.PixelFormatFields(0, 0, 0)
    assert h.micrometers == eikogram_emf.Size(0, 0)
    assert h.device == eikogram_emf.Size(0, 0)
    assert doc.header_bytes == header()
    # Access returns snapshots; equality is by value.
    assert doc.header == doc.header
    assert doc.header is not doc.header


def test_records_carry_their_spans_and_decoded_payloads():
    doc = eikogram_emf.parse(sample())
    records = doc.records
    assert [r.record_type for r in records] == [17, 4, 70, 999, 14]
    assert [r.offset for r in records] == [112, 124, 164, 184, 200]
    assert [r.size for r in records] == [12, 40, 20, 16, 20]
    assert [r.is_eof for r in records] == [False, False, False, False, True]
    assert [r.is_edited for r in records] == [False, False, False, False, False]
    assert [r.data.kind for r in records] == [
        "set_map_mode",
        "polyline",
        "comment",
        "raw",
        "eof",
    ]

    set_map_mode = records[0].data
    assert set_map_mode.map_mode == 1
    assert set_map_mode.points is None

    polyline = records[1].data
    assert polyline.bounds == eikogram_emf.Rect(0, 0, 10, 10)
    assert polyline.points == [eikogram_emf.Point(-2, 3)]

    comment = records[2].data
    assert comment.data == b"EMF+\x01\x02\x03"
    assert comment.bounds is None

    assert records[4].data.eof == eikogram_emf.EofRecord(0, 16, 20)


def test_record_bytes_returns_the_original_record_bytes():
    data = sample()
    doc = eikogram_emf.parse(data)
    records = doc.records
    assert doc.record_bytes(records[0]) == data[112:124]
    assert doc.record_bytes(records[1]) == data[124:164]
    assert doc.record_bytes(records[4]) == data[200:220]


def test_emf_plus_chunks_expose_comment_streams():
    data = header()
    for text in [b"ordinary", b"EMF+first", b"EMF", b"EMF+second"]:
        data += record(70, struct.pack("<I", len(text)) + text)
    data += eof()
    doc = eikogram_emf.parse(data)
    assert doc.emf_plus_chunks() == [b"first", b"second"]


def test_round_trip_is_byte_exact():
    data = sample()
    doc = eikogram_emf.parse(data)
    assert eikogram_emf.serialize(doc) == data


def test_parse_reports_recoverable_diagnostics():
    data = header()
    data += record(17, b"")  # SETMAPMODE without its 4-byte payload
    data += record(999, b"unknown!")
    data += record(17, struct.pack("<I", 1))
    data += eof()
    data += b"tail"
    doc = eikogram_emf.parse(data)
    assert [r.data.kind for r in doc.records] == [
        "raw",
        "raw",
        "set_map_mode",
        "eof",
    ]
    assert len(doc.diagnostics) == 1
    diagnostic = doc.diagnostics[0]
    assert diagnostic.offset == 112
    assert diagnostic.record_type == 17
    assert diagnostic.kind == "invalid_record_payload"
    assert diagnostic.available is None
    assert diagnostic.claimed is None
    assert diagnostic.size is None
    assert doc.has_eof is True
    assert eikogram_emf.serialize(doc) == data


def test_parse_reports_truncated_records_and_keeps_the_unframed_tail():
    data = header()
    data += record(17, struct.pack("<I", 1))
    data += struct.pack("<II", 17, 100) + b"\x00" * 4
    doc = eikogram_emf.parse(data)
    assert doc.has_eof is False
    assert len(doc.records) == 1
    assert doc.trailing_bytes == b""
    assert doc.unframed_bytes == data[124:]
    assert len(doc.diagnostics) == 1
    diagnostic = doc.diagnostics[0]
    assert diagnostic.offset == 124
    assert diagnostic.record_type == 17
    assert diagnostic.kind == "truncated_record"
    assert diagnostic.claimed == 100
    assert diagnostic.available == 12


def test_missing_eof_is_accepted():
    doc = eikogram_emf.parse(header() + record(17, struct.pack("<I", 1)))
    assert doc.has_eof is False
    assert doc.trailing_bytes == b""
    assert doc.unframed_bytes == b""


def test_parse_errors():
    with pytest.raises(eikogram_emf.ParseError, match="too short"):
        eikogram_emf.parse(b"\x00\x01")
    with pytest.raises(eikogram_emf.ParseError, match="unrecognised format"):
        eikogram_emf.parse(b"\x00\x00\x00\x00")
    # Detection recognises WMF signatures, but only EMF input is parsed.
    with pytest.raises(eikogram_emf.ParseError, match="not parsed"):
        eikogram_emf.parse(struct.pack("<I", 0x9AC6CDD7) + b"\x00" * 16)
    # A header record whose declared size cannot hold the fixed header.
    bad = bytearray(header())
    struct.pack_into("<I", bad, 4, 40)
    with pytest.raises(eikogram_emf.ParseError, match="nSize too small"):
        eikogram_emf.parse(bytes(bad))


def test_opaque_prefix_len():
    assert eikogram_emf.opaque_prefix_len(118) == 28
    assert eikogram_emf.opaque_prefix_len(4) is None
    assert eikogram_emf.opaque_prefix_len(0) is None
