"""Checked edits: edit_header() and edit_record() preserve the untouched bytes."""

from __future__ import annotations

import struct

import pytest

import eikogram_emf
from support import eof, header, record, sample, words


def test_edit_header_applies_and_preserves_other_bytes():
    data = sample()
    doc = eikogram_emf.parse(data)
    h = doc.header
    h.bounds.left = -123
    assert not doc.is_edited
    doc.edit_header(h)
    assert doc.is_edited is True
    assert doc.header.bounds.left == -123

    out = eikogram_emf.serialize(doc)
    assert out != data
    reparsed = eikogram_emf.parse(out)
    assert reparsed.header.bounds.left == -123
    assert reparsed.header.n_bytes == len(out)
    assert reparsed.header.n_records == 6
    assert reparsed.trailing_bytes == b"tail"


def test_header_snapshot_is_not_the_document():
    doc = eikogram_emf.parse(sample())
    h = doc.header
    h.bounds.left = 999
    assert doc.header.bounds.left == 0


def test_invalid_header_edit_raises_edit_error_and_leaves_the_document_unchanged():
    data = sample()
    doc = eikogram_emf.parse(data)
    h = doc.header
    h.n_size += 4
    with pytest.raises(eikogram_emf.EditError):
        doc.edit_header(h)
    assert doc.is_edited is False
    assert eikogram_emf.serialize(doc) == data


def test_edit_record_replaces_supported_payloads():
    data = sample()
    doc = eikogram_emf.parse(data)
    doc.edit_record(0, eikogram_emf.RecordData("set_map_mode", map_mode=8))
    doc.edit_record(
        1,
        eikogram_emf.RecordData(
            "polyline",
            bounds=eikogram_emf.Rect(0, 0, 10, 10),
            points=[eikogram_emf.Point(9, -8), eikogram_emf.Point(7, 6)],
        ),
    )
    doc.edit_record(2, eikogram_emf.RecordData("comment", data=b"EMF+changed"))
    assert doc.records[0].is_edited is True
    assert doc.records[1].is_edited is True
    assert doc.records[0].data.map_mode == 8

    out = eikogram_emf.serialize(doc)
    reparsed = eikogram_emf.parse(out)
    assert reparsed.records[0].data.map_mode == 8
    assert reparsed.records[1].data.points == [
        eikogram_emf.Point(9, -8),
        eikogram_emf.Point(7, 6),
    ]
    assert reparsed.records[2].data.data == b"EMF+changed"
    assert reparsed.emf_plus_chunks() == [b"changed"]
    assert reparsed.trailing_bytes == b"tail"
    assert reparsed.header.n_bytes == len(out)
    assert reparsed.header.n_records == 6
    # Unknown records and their bytes are untouched.
    assert reparsed.record_bytes(reparsed.records[3]) == doc.record_bytes(doc.records[3])


def test_edit_record_wrong_family_raises_edit_error():
    doc = eikogram_emf.parse(sample())
    original = eikogram_emf.serialize(doc)
    with pytest.raises(eikogram_emf.EditError):
        doc.edit_record(3, eikogram_emf.RecordData("set_map_mode", map_mode=2))
    assert doc.is_edited is False
    assert eikogram_emf.serialize(doc) == original


def test_edit_record_out_of_range_raises_edit_error():
    doc = eikogram_emf.parse(sample())
    with pytest.raises(eikogram_emf.EditError):
        doc.edit_record(99, eikogram_emf.RecordData("raw"))
    with pytest.raises(eikogram_emf.EditError):
        doc.edit_record(-1, eikogram_emf.RecordData("raw"))


def test_eof_edit_validates_the_final_size():
    data = header() + record(14, struct.pack("<III", 1, 16, 20))
    doc = eikogram_emf.parse(data)
    assert doc.records[0].data.eof == eikogram_emf.EofRecord(1, 16, 20)
    with pytest.raises(eikogram_emf.EditError):
        doc.edit_record(0, eikogram_emf.RecordData("eof", eof=eikogram_emf.EofRecord(0, 0, 99)))
    doc.edit_record(0, eikogram_emf.RecordData("eof", eof=eikogram_emf.EofRecord(0, 16, 20)))
    assert doc.records[0].data.eof == eikogram_emf.EofRecord(0, 16, 20)


def test_comment_edit_resizes_alignment_padding():
    data = header() + record(70, words(3) + b"abc\xcc") + eof()
    doc = eikogram_emf.parse(data)
    doc.edit_record(0, eikogram_emf.RecordData("comment", data=b"xy"))
    out = eikogram_emf.serialize(doc)
    reparsed = eikogram_emf.parse(out)
    assert reparsed.records[0].data.data == b"xy"
    # Comment record size is a multiple of four: 8 + 4 + 2 + 2 padding.
    assert reparsed.records[0].size == 16
    assert reparsed.header.n_bytes == len(out)


def test_edit_record_does_not_mutate_snapshots_taken_before():
    doc = eikogram_emf.parse(sample())
    before = doc.records[1].data
    doc.edit_record(
        1,
        eikogram_emf.RecordData(
            "polyline",
            bounds=eikogram_emf.Rect(0, 0, 10, 10),
            points=[eikogram_emf.Point(1, 1)],
        ),
    )
    assert before.points == [eikogram_emf.Point(-2, 3)]
    assert doc.records[1].data.points == [eikogram_emf.Point(1, 1)]
