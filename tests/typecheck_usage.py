"""Typed usage sample for the eikogram_emf stubs; checked with mypy --strict in CI.

Not collected by pytest (the file name does not match the test pattern).
"""

from __future__ import annotations

import eikogram_emf

data: bytes = b""
fmt: str = eikogram_emf.detect_format(data)
format_name: eikogram_emf.Format = eikogram_emf.detect_format(data)

doc: eikogram_emf.Document = eikogram_emf.parse(data)
limited_doc: eikogram_emf.Document = eikogram_emf.parse(
    data, limits=eikogram_emf.ParseLimits(max_input_bytes=1 << 20)
)

header: eikogram_emf.EmfHeader = doc.header
n_bytes: int = header.n_bytes
bounds: eikogram_emf.Rect = header.bounds
left: int = bounds.left
bounds.left = -123
header.pixel_format = eikogram_emf.PixelFormatFields(1, 2, 0)
doc.edit_header(header)

records: list[eikogram_emf.RecordSpan] = doc.records
for record in records:
    record_type: int = record.record_type
    is_eof: bool = record.is_eof
    payload: eikogram_emf.RecordData = record.data
    kind: eikogram_emf.RecordDataKind = payload.kind
    map_mode: int | None = payload.map_mode
    points: list[eikogram_emf.Point] | list[eikogram_emf.Point16] | None = payload.points
    comment: bytes | None = payload.data
    start_value: int | eikogram_emf.Point | None = payload.start
    eof_record: eikogram_emf.EofRecord | None = payload.eof

    raw_bytes: bytes | None = doc.record_bytes(record)

diagnostics: list[eikogram_emf.Diagnostic] = doc.diagnostics
for diagnostic in diagnostics:
    offset: int = diagnostic.offset
    diagnostic_kind: eikogram_emf.DiagnosticKind = diagnostic.kind

chunks: list[bytes] = doc.emf_plus_chunks()

out: bytes = eikogram_emf.serialize(doc, limits=eikogram_emf.SerializeLimits(max_output_bytes=1 << 20))
prefix: int | None = eikogram_emf.opaque_prefix_len(118)

edited: eikogram_emf.RecordData = eikogram_emf.RecordData(
    "polyline",
    bounds=eikogram_emf.Rect(0, 0, 10, 10),
    points=[eikogram_emf.Point(1, 2)],
)
doc.edit_record(0, edited)

region = eikogram_emf.RegionData(region_type=1, bounds=eikogram_emf.Rect())
fill = eikogram_emf.RecordData(
    "fill_rgn", bounds=eikogram_emf.Rect(), ih_brush=7, region=region
)
brush: eikogram_emf.RegionData | None = fill.region

mesh: eikogram_emf.GradientMesh = eikogram_emf.GradientMesh(
    "rectangles", vertical=True, rectangles=[(0, 1)], padding=[0]
)
mesh_kind: eikogram_emf.GradientMeshKind = mesh.kind
vertex = eikogram_emf.TriVertex(position=eikogram_emf.Point(1, 2), red=0xFFFF)
gradient = eikogram_emf.GradientFill(vertices=[vertex], mesh=mesh)
gradient_record = eikogram_emf.RecordData("gradient_fill", gradient_fill=gradient)

text_record = eikogram_emf.ExtTextOut(bounds=eikogram_emf.Rect(), text="Hi")
units: list[int] = text_record.text
text_data = eikogram_emf.RecordData("ext_text_out_w", ext_text_out=text_record)

pen_record = eikogram_emf.RecordData(
    "ext_create_pen",
    ext_create_pen=eikogram_emf.ExtCreatePen(ih_pen=1, width=3, color=eikogram_emf.ColorRef(1, 2, 3, 0)),
)

log_font = eikogram_emf.LogFont(height=12, face_name="Arial")
face: list[int] = log_font.face_name
font: eikogram_emf.Font = eikogram_emf.Font("log_font", log_font=log_font)
font_kind: eikogram_emf.FontKind = font.kind
font_record = eikogram_emf.FontRecord(ih_object=3, font=font)
font_data = eikogram_emf.RecordData("create_font_indirect_w", font_record=font_record)

buffers = eikogram_emf.BitmapBuffers(source_bits=eikogram_emf.BitmapBuffer(data=b"\x01"))
order: list[eikogram_emf.BitmapBufferKind] = buffers.order
transfer = eikogram_emf.BitmapTransfer(buffers=buffers)
bitmap = eikogram_emf.BitmapRecord("bit_blt", transfer=transfer, raster_operation=0x00CC0020)
bitmap_kind: eikogram_emf.BitmapRecordKind = bitmap.kind
bitmap_data = eikogram_emf.RecordData("bitmap", bitmap=bitmap)

adjustment = eikogram_emf.ColorAdjustment(contrast=5)
adjustment_data = eikogram_emf.RecordData("set_color_adjustment", color_adjustment=adjustment)

xform = eikogram_emf.XForm(m11=1.0, m22=1.0)
scale = eikogram_emf.ScaleFactors(x_num=1, x_denom=1, y_num=1, y_denom=1)
size = eikogram_emf.Size(cx=10, cy=20)
entry = eikogram_emf.PaletteEntry(red=1, green=2, blue=3, flags=4)

try:
    eikogram_emf.parse(b"x")
except eikogram_emf.ParseError as exc:
    message: str = str(exc)
except eikogram_emf.EmfError as exc:
    message = str(exc)
