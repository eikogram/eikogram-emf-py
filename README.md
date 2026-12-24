# eikogram-emf (Python)

Python bindings for the Eikogram EMF model — lossless
[EMF (Enhanced Metafile)](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-emf/)
record parsing and a byte-faithful serializer, built with
[PyO3](https://github.com/PyO3/pyo3) + [maturin](https://github.com/PyO3/maturin).

The engine lives in [`eikogram/eikogram-emf-ruby`](https://github.com/eikogram/eikogram-emf-ruby)
(crate `eikogram-emf`, published on crates.io) and lands here as a Cargo
dependency; this repository owns only the Python surface and the packaging. The
same engine backs the `eikogram-emf` Ruby gem.

## Install

```sh
pip install eikogram-emf
```

## Usage

```python
import eikogram_emf

data = open("image.emf", "rb").read()

eikogram_emf.detect_format(data)   # "emf" (or "wmf_apm" / "wmf_standard")
doc = eikogram_emf.parse(data)

doc.header.n_bytes                 # declared file size
doc.header.bounds                  # Rect(left=..., top=..., right=..., bottom=...)
doc.header.version                 # 0x10000
doc.has_eof                        # True when an EMR_EOF record was framed
doc.records[0].record_type         # 17 (EMR_SETMAPMODE, the record after the header)
doc.records[-1].is_eof             # True

eikogram_emf.serialize(doc) == data   # unchanged bytes round-trip exactly
```

`parse` owns a copy of the input. Every framed record keeps its original bytes
(including padding, unknown payloads and trailing data), so serializing an
unchanged document reproduces the input byte for byte.

### Records

`Document.records` lists the records after the header, in file order, including
`EMR_EOF`. Each `RecordSpan` carries its offset, declared size and record type
number, whether it decoded as EOF, whether an edit was applied to it, and its
decoded payload:

```python
for record in doc.records:
    data = record.data
    print(record.offset, record.record_type, record.size, data.kind)

    if data.kind == "set_map_mode":
        print("map mode:", data.map_mode)
    if data.kind == "comment":
        print("comment bytes:", data.data)          # bytes
    if data.kind == "polyline":
        print(data.bounds, data.points)              # Rect, [Point(x=..., y=...), ...]
    if data.kind == "eof":
        print("EOF payload:", data.eof.n_pal_entries)
```

`RecordData` is a tagged union over all 93 record kinds. `data.kind` is the
variant tag in snake_case (`"set_map_mode"`, `"polyline"`, `"polyline16"`,
`"poly_bezier"`, `"ext_text_out_w"`, `"create_font_indirect_w"`, ...). Every
other attribute is a field of the current variant, or `None` when the record
kind does not carry it:

| Attribute | Value for the kinds that carry it |
|---|---|
| `bounds` | `Rect` |
| `points` | `list[Point]` or `list[Point16]` (by kind) |
| `poly_counts` | `list[int]` |
| `ab_types` | `bytes` |
| `region` | `RegionData` |
| `color` | `ColorRef` |
| `data` | `bytes` (COMMENT payload) |
| `entries` | `list[PaletteEntry]` |
| `start`, `end`, `origin`, `offset`, `center`, `corner`, `stroke`, `extent`, `width`, `pixel`, `clip`, `scale`, `xform`, ... | the record's fields, in their core types |
| `eof` | `EofRecord` |
| `gradient_fill` | `GradientFill` |
| `bitmap` | `BitmapRecord` |
| `font_record` | `FontRecord` |
| `ext_create_pen` | `ExtCreatePen` |
| `ext_text_out` | `ExtTextOut` |
| `poly_text_out` | `PolyTextOut` |
| `color_adjustment` | `ColorAdjustment` |

Records the core decoder cannot place stay `"raw"` and keep their bytes
verbatim. `Document.record_bytes(record)` returns the original bytes of any
record.

### Diagnostics

Recoverable framing and payload problems are reported on the document:

```python
for diagnostic in doc.diagnostics:
    diagnostic.offset       # byte offset in the input
    diagnostic.record_type  # record type number, or None
    diagnostic.kind         # "invalid_record_payload", "truncated_record_head",
                            # "record_size_too_small" or "truncated_record"
    diagnostic.available    # detail for the truncated kinds
    diagnostic.claimed      # detail for "truncated_record"
    diagnostic.size         # detail for "record_size_too_small"

doc.unframed_bytes         # bytes left unframed after a stop
doc.trailing_bytes         # bytes after EMR_EOF, if any
```

Unrecoverable failures (too short, unrecognised signature, a bad header,
exceeded limits, ...) raise `eikogram_emf.ParseError`.

### Editing

`Document.edit_header()` replaces the decoded header fields while preserving the
original layout and opaque bytes:

```python
header = doc.header            # a snapshot; editing it does not touch the document
header.bounds.left = -123      # nested value objects are live
doc.edit_header(header)        # validates and applies; raises EditError on failure
```

`Document.edit_record()` replaces a supported record payload. Build the new
payload with `RecordData(kind, **fields)` — every field the kind carries is
required:

```python
doc.edit_record(0, eikogram_emf.RecordData("set_map_mode", map_mode=8))
doc.edit_record(1, eikogram_emf.RecordData(
    "polyline",
    bounds=eikogram_emf.Rect(left=0, top=0, right=10, bottom=10),
    points=[eikogram_emf.Point(x=9, y=-8), eikogram_emf.Point(x=7, y=6)],
))
doc.edit_record(2, eikogram_emf.RecordData("comment", data=b"EMF+changed"))

out = eikogram_emf.serialize(doc)   # edited records re-encode; the rest is byte-exact
```

Invalid edits (unknown index, wrong record family, invalid payload layout)
raise `eikogram_emf.EditError` and leave the document unchanged. Header byte
and record counts are refreshed automatically.

`doc.emf_plus_chunks()` returns the EMF+ streams carried in comments, without
their four-byte identifier.

### Limits

`parse` and `serialize` enforce the core's resource ceilings; pass a
`ParseLimits` / `SerializeLimits` to tighten them:

```python
limits = eikogram_emf.ParseLimits(max_input_bytes=1024 * 1024)
try:
    eikogram_emf.parse(data, limits=limits)
except eikogram_emf.ParseError as exc:
    print(exc)

serial = eikogram_emf.serialize(doc, limits=eikogram_emf.SerializeLimits(max_output_bytes=1 << 20))
```

The defaults are the engine defaults: 200 MiB input (and output), 128 MiB per
record, 4,194,304 records, 640 MiB cumulative allocated bytes and 64 Mi work
units.

### Errors

Every failure raises a subclass of `eikogram_emf.EmfError` (itself a
`ValueError`):

```python
import eikogram_emf

try:
    eikogram_emf.parse(b"\x00\x01")
except eikogram_emf.ParseError as exc:      # also an EmfError / ValueError
    print(exc)                              # input too short (2 bytes)
```

## Python API

| Member | Description |
|---|---|
| `detect_format(data)` | Recognise `"emf"`, `"wmf_apm"` or `"wmf_standard"` from the leading bytes |
| `parse(data, limits=None)` | Parse an EMF document; returns a `Document` |
| `serialize(document, limits=None)` | Serialize a document back to EMF bytes |
| `opaque_prefix_len(record_type)` | Fixed opaque prefix length after the record head, or `None` |
| `Document.header` | `EmfHeader` snapshot (fields, `pixel_format`, `micrometers`) |
| `Document.header_bytes` | Original raw bytes of the header record |
| `Document.records` | `list[RecordSpan]` after the header, including `EMR_EOF` |
| `Document.diagnostics` | `list[Diagnostic]` for recoverable problems |
| `Document.has_eof`, `.is_edited` | Flags |
| `Document.trailing_bytes`, `.unframed_bytes` | Post-EOF data / unframed tail |
| `Document.record_bytes(record)` | Original bytes of a record from `records` |
| `Document.edit_header(header)` | Apply a header edit; raises `EditError` |
| `Document.edit_record(index, data)` | Apply a record payload edit; raises `EditError` |
| `Document.emf_plus_chunks()` | EMF+ comment streams without their `EMF+` tag |
| `RecordSpan.offset`, `.size`, `.record_type`, `.is_eof`, `.is_edited`, `.data` | Record span and payload |
| `RecordData(kind, **fields)`, `.kind` + field attributes | Tagged record payload (93 kinds) |
| `ParseLimits(...)`, `SerializeLimits(...)` | Resource ceilings (engine defaults) |
| `Rect`, `Size`, `Point`, `Point16`, `PixelFormatFields`, `ScaleFactors`, `XForm`, `ColorRef`, `PaletteEntry`, `EofRecord`, `ColorAdjustment`, `RegionData` | Value types |
| `EmfHeader`, `Diagnostic` | Document model types |
| `GradientFill`, `GradientMesh`, `TriVertex`, `ExtCreatePen`, `ExtTextOut`, `PolyTextEntry`, `PolyTextOut` | Record payload types |
| `LogFont`, `LogFontEx`, `LogFontPanose`, `DesignVector`, `LogFontExDv`, `Font`, `FontRecord` | EMR_CREATEFONTINDIRECTW payload types |
| `BitmapBuffer`, `BitmapBuffers`, `BitmapSource`, `BitmapMask`, `BitmapTransfer`, `DibTransfer`, `BlendFunction`, `BitmapRecord` | Bitmap record payload types |
| `EmfError`, `ParseError`, `SerializeError`, `EditError` | Exception hierarchy (`ValueError` subclasses) |

Value classes are mutable snapshots: attribute assignment and nested object
mutation behave like plain Python data classes. The core's `Float32` wire
values are exposed as Python `float`s (exact for every finite single-precision
value). Fixed-size UTF-16 name arrays (`LogFont.face_name`, ...) are exposed as
lists of code units; the constructor and setter also accept a `str` (encoded as
UTF-16 code units and zero-padded). `ExtTextOut.text` and `PolyTextEntry.text`
hold wire code units; the constructor also accepts `bytes` or a `str`.

Not yet exposed: the crate's `wmf` (Window Metafile framing), `emf_plus`
(structured EMF+ streams) and `eikogram` (Drawing-model projection) modules.

## Typing

The package ships PEP 561 type information (`python/eikogram_emf/py.typed` and
`__init__.pyi`), so mypy and pyright see the full API, including `Literal`
types for the format, diagnostic, gradient mesh, font and bitmap record kinds
and the 93 record-data kinds.

```sh
mypy --strict your_script.py
```

## Development

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install maturin pytest mypy
maturin develop --release    # builds the extension into the venv
python -m pytest -q
mypy --strict tests/typecheck_usage.py   # checks the shipped stub

cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Layout: the Rust extension crate is `src/lib.rs` (with `values.rs`,
`document.rs`, `payload.rs`, `record.rs`, `fonts.rs`, `bitmap.rs`,
`fields.rs`); `python/eikogram_emf/` holds the package `__init__.py`, the type
stub `__init__.pyi` and the `py.typed` marker (maturin's mixed source layout,
`python-source = "python"`), and the compiled extension is placed inside the
package at build time.

`eikogram-emf` is a crates.io dependency in `Cargo.toml`. To pick up a newer
engine release, bump the version there (and refresh `Cargo.lock`).

## License

BSD-2-Clause. Same as the engine.
