"""RecordData: the tagged union over the 93 record kinds, and payload types."""

from __future__ import annotations

import struct

import pytest

import eikogram_emf
from support import comment, eof, header, record, words


def test_record_data_construction_and_field_access():
    data = eikogram_emf.RecordData(
        "polyline",
        bounds=eikogram_emf.Rect(0, 0, 10, 10),
        points=[eikogram_emf.Point(9, -8), eikogram_emf.Point(7, 6)],
    )
    assert data.kind == "polyline"
    assert data.bounds == eikogram_emf.Rect(0, 0, 10, 10)
    assert data.points == [eikogram_emf.Point(9, -8), eikogram_emf.Point(7, 6)]
    assert data.map_mode is None
    assert data.region is None
    assert data.gradient_fill is None
    # Equality is by value.
    assert data == eikogram_emf.RecordData(
        "polyline",
        bounds=eikogram_emf.Rect(0, 0, 10, 10),
        points=[eikogram_emf.Point(9, -8), eikogram_emf.Point(7, 6)],
    )
    assert data != eikogram_emf.RecordData("raw")


def test_record_data_matches_parsed_records():
    data = header() + record(17, struct.pack("<I", 8)) + eof()
    doc = eikogram_emf.parse(data)
    assert doc.records[0].data == eikogram_emf.RecordData("set_map_mode", map_mode=8)
    assert doc.records[1].data == eikogram_emf.RecordData(
        "eof", eof=eikogram_emf.EofRecord(n_pal_entries=0, off_pal_entries=16, n_size_last=20)
    )


def test_record_data_comment_accepts_bytes_and_str():
    assert eikogram_emf.RecordData("comment", data=b"abc").data == b"abc"
    assert eikogram_emf.RecordData("comment", data="abc").data == b"abc"


def test_record_data_unknown_missing_and_extra_fields():
    with pytest.raises(eikogram_emf.EmfError, match="unknown record data kind"):
        eikogram_emf.RecordData("not_a_kind")
    with pytest.raises(TypeError, match="missing field"):
        eikogram_emf.RecordData("set_map_mode")
    with pytest.raises(TypeError, match="unexpected field"):
        eikogram_emf.RecordData("set_map_mode", map_mode=1, extra=2)


def test_record_data_start_field_is_int_or_point():
    palette = eikogram_emf.RecordData(
        "set_palette_entries",
        ih_pal=1,
        start=2,
        entries=[eikogram_emf.PaletteEntry(1, 2, 3, 4)],
    )
    assert palette.start == 2
    assert isinstance(palette.start, int)
    assert palette.entries[0] == eikogram_emf.PaletteEntry(1, 2, 3, 4)

    arc = eikogram_emf.RecordData(
        "arc",
        bounds=eikogram_emf.Rect(),
        start=eikogram_emf.Point(1, 2),
        end=eikogram_emf.Point(3, 4),
    )
    assert arc.start == eikogram_emf.Point(1, 2)
    assert arc.end == eikogram_emf.Point(3, 4)


def test_record_data_16bit_point_kinds_use_point16():
    data = eikogram_emf.RecordData(
        "polyline16",
        bounds=eikogram_emf.Rect(),
        points=[eikogram_emf.Point16(1, -2)],
    )
    assert data.points == [eikogram_emf.Point16(1, -2)]
    assert isinstance(data.points[0], eikogram_emf.Point16)


def test_record_data_poly_draw_and_poly_polyline():
    data = eikogram_emf.RecordData(
        "poly_polyline",
        bounds=eikogram_emf.Rect(1, 2, 3, 4),
        poly_counts=[2, 1],
        points=[eikogram_emf.Point(1, 1), eikogram_emf.Point(2, 2), eikogram_emf.Point(3, 3)],
    )
    assert data.poly_counts == [2, 1]
    assert len(data.points) == 3

    draw = eikogram_emf.RecordData(
        "poly_draw16",
        bounds=eikogram_emf.Rect(),
        points=[eikogram_emf.Point16(1, 2)],
        ab_types=b"\x01",
    )
    assert draw.ab_types == b"\x01"


def test_record_data_region_kinds():
    region = eikogram_emf.RegionData(
        region_type=0x12345678,
        bounds=eikogram_emf.Rect(-20, -2**31, 100, 2**31 - 1),
        rectangles=[eikogram_emf.Rect(0, 0, 5, 5)],
        trailing_bytes=b"inside!!",
    )
    data = eikogram_emf.RecordData(
        "fill_rgn", bounds=eikogram_emf.Rect(), ih_brush=7, region=region
    )
    assert data.region == region
    assert data.ih_brush == 7

    clip = eikogram_emf.RecordData("ext_select_clip_rgn", region_mode=5)
    assert clip.region is None
    assert clip.region_mode == 5
    clip = eikogram_emf.RecordData("ext_select_clip_rgn", region_mode=5, region=region)
    assert clip.region == region


def test_record_data_payload_classes():
    text_out = eikogram_emf.ExtTextOut(bounds=eikogram_emf.Rect(), text="Hi")
    assert text_out.text == [72, 105]
    data = eikogram_emf.RecordData("ext_text_out_w", ext_text_out=text_out)
    assert data.kind == "ext_text_out_w"
    assert data.ext_text_out == text_out

    pen = eikogram_emf.ExtCreatePen(
        ih_pen=1, pen_style=0, width=3, color=eikogram_emf.ColorRef(1, 2, 3, 0), style_entries=[5, 5]
    )
    data = eikogram_emf.RecordData("ext_create_pen", ext_create_pen=pen)
    assert data.ext_create_pen.width == 3
    assert data.ext_create_pen.color == eikogram_emf.ColorRef(1, 2, 3, 0)

    vertex = eikogram_emf.TriVertex(position=eikogram_emf.Point(1, 2), red=0xFFFF, alpha=0xFFFF)
    mesh = eikogram_emf.GradientMesh(
        "rectangles", vertical=True, rectangles=[(0, 1)], padding=[7]
    )
    fill = eikogram_emf.GradientFill(
        bounds=eikogram_emf.Rect(0, 0, 10, 10), vertices=[vertex], mesh=mesh
    )
    data = eikogram_emf.RecordData("gradient_fill", gradient_fill=fill)
    assert data.gradient_fill.mesh.kind == "rectangles"
    assert data.gradient_fill.vertices[0].red == 0xFFFF

    adjustment = eikogram_emf.ColorAdjustment(contrast=5, red_gamma=100)
    data = eikogram_emf.RecordData("set_color_adjustment", color_adjustment=adjustment)
    assert data.color_adjustment.contrast == 5
    assert data.color_adjustment.red_gamma == 100

    poly_text = eikogram_emf.PolyTextOut(
        bounds=eikogram_emf.Rect(), entries=[eikogram_emf.PolyTextEntry(text=b"ab")]
    )
    data = eikogram_emf.RecordData("poly_text_out_a", poly_text_out=poly_text)
    assert data.poly_text_out.entries[0].text == [97, 98]


def test_record_data_font_and_bitmap_payloads():
    font = eikogram_emf.Font(
        "log_font", log_font=eikogram_emf.LogFont(height=12, face_name="Arial")
    )
    assert font.kind == "log_font"
    assert font.log_font.height == 12
    assert font.log_font.face_name[:5] == [65, 114, 105, 97, 108]
    assert all(unit == 0 for unit in font.log_font.face_name[5:])
    record_value = eikogram_emf.FontRecord(ih_object=3, font=font)
    data = eikogram_emf.RecordData("create_font_indirect_w", font_record=record_value)
    assert data.font_record.ih_object == 3
    assert data.font_record.font.kind == "log_font"
    assert data.font_record.font.log_font.height == 12

    panose = eikogram_emf.Font(
        "panose", panose=eikogram_emf.LogFontPanose(encoded_size=320, panose=b"\x01" * 10)
    )
    assert panose.panose.encoded_size == 320
    assert list(panose.panose.panose) == [1] * 10
    ex_dv = eikogram_emf.Font(
        "ex_dv",
        ex_dv=eikogram_emf.LogFontExDv(
            log_font_ex=eikogram_emf.LogFontEx(full_name="Full Name"),
            design_vector=eikogram_emf.DesignVector(signature=0x08007664, values=[1, 2]),
        ),
    )
    assert ex_dv.kind == "ex_dv"
    assert ex_dv.ex_dv.design_vector.values == [1, 2]

    buffers = eikogram_emf.BitmapBuffers(source_bits=eikogram_emf.BitmapBuffer(data=b"\x01\x02"))
    assert buffers.order == ["source_info", "source_bits", "mask_info", "mask_bits"]
    assert buffers.source_bits.data == b"\x01\x02"
    transfer = eikogram_emf.BitmapTransfer(buffers=buffers)
    bitmap = eikogram_emf.BitmapRecord(
        "bit_blt", transfer=transfer, raster_operation=0x00CC0020
    )
    assert bitmap.kind == "bit_blt"
    assert bitmap.raster_operation == 0x00CC0020
    assert bitmap.mask is None
    data = eikogram_emf.RecordData("bitmap", bitmap=bitmap)
    assert data.bitmap.kind == "bit_blt"
    assert data.bitmap.transfer is not None
    assert data.bitmap.transfer.buffers.source_bits.data == b"\x01\x02"


def test_record_data_parsed_palette_and_region_round_trip():
    # EMR_CREATEPALETTE: ih_pal, version/count word, two entries, suffix word.
    payload = words(0x87654321, 0x0002FEDC, 0x80FF0201, 0xFF0003FE, 0xABABABAB)
    data = header(88, head=None) + record(49, payload) + eof()
    doc = eikogram_emf.parse(data)
    parsed = doc.records[0].data
    assert parsed.kind == "create_palette"
    assert parsed.ih_pal == 0x87654321
    assert parsed.version == 0xFEDC
    assert parsed.entries == [
        eikogram_emf.PaletteEntry(red=1, green=2, blue=0xFF, flags=0x80),
        eikogram_emf.PaletteEntry(red=0xFE, green=3, blue=0, flags=0xFF),
    ]
    assert eikogram_emf.serialize(doc) == data
