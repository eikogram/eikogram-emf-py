"""Type stubs for the ``eikogram_emf`` extension module.

EMF (Enhanced Metafile) record parsing and byte-faithful serialization.

Exported names are also available as attributes of ``eikogram_emf``.
"""

from typing import Any, Literal, Sequence

__version__: str
__all__: list[str]

Format = Literal["emf", "wmf_apm", "wmf_standard"]
"""A container format recognised from the leading bytes."""

DiagnosticKind = Literal[
    "invalid_record_payload",
    "truncated_record_head",
    "record_size_too_small",
    "truncated_record",
]
"""A diagnostic category reported by ``Document.diagnostics``."""

GradientMeshKind = Literal["rectangles", "triangles"]
"""The gradient mesh family."""

FontKind = Literal["log_font", "panose", "ex_dv"]
"""The EMR_CREATEFONTINDIRECTW font layout."""

BitmapBufferKind = Literal["source_info", "source_bits", "mask_info", "mask_bits"]
"""The four bitmap buffer slots."""

BitmapRecordKind = Literal[
    "bit_blt",
    "stretch_blt",
    "mask_blt",
    "plg_blt",
    "set_dibits_to_device",
    "stretch_dibits",
    "alpha_blend",
    "transparent_blt",
    "create_mono_brush",
    "create_dib_pattern_brush_pt",
]
"""The bitmap record families."""

RecordDataKind = Literal[
    "raw",
    "gradient_fill",
    "bitmap",
    "create_font_indirect_w",
    "ext_create_pen",
    "realize_palette",
    "select_palette",
    "create_palette",
    "set_palette_entries",
    "resize_palette",
    "ext_text_out_a",
    "ext_text_out_w",
    "poly_text_out_a",
    "poly_text_out_w",
    "set_color_adjustment",
    "eof",
    "scale_viewport_ext_ex",
    "scale_window_ext_ex",
    "set_world_transform",
    "modify_world_transform",
    "angle_arc",
    "set_miter_limit",
    "set_window_ext_ex",
    "set_window_org_ex",
    "set_viewport_ext_ex",
    "set_viewport_org_ex",
    "set_brush_org_ex",
    "offset_clip_rgn",
    "move_to_ex",
    "set_map_mode",
    "set_bk_mode",
    "set_poly_fill_mode",
    "set_rop2",
    "set_stretch_blt_mode",
    "set_text_color",
    "set_bk_color",
    "poly_bezier",
    "polygon",
    "poly_bezier_to",
    "polyline_to",
    "poly_bezier16",
    "polygon16",
    "polyline16",
    "poly_bezier_to16",
    "polyline_to16",
    "polyline",
    "poly_polyline",
    "poly_polygon",
    "poly_polyline16",
    "poly_polygon16",
    "poly_draw",
    "poly_draw16",
    "fill_rgn",
    "frame_rgn",
    "invert_rgn",
    "paint_rgn",
    "ext_select_clip_rgn",
    "comment",
    "ellipse",
    "rectangle",
    "round_rect",
    "set_text_align",
    "restore_dc",
    "select_object",
    "delete_object",
    "set_arc_direction",
    "select_clip_path",
    "set_mapper_flags",
    "set_layout",
    "set_icm_mode",
    "ext_flood_fill",
    "set_text_justification",
    "set_meta_rgn",
    "flatten_path",
    "widen_path",
    "save_dc",
    "begin_path",
    "end_path",
    "close_figure",
    "abort_path",
    "fill_path",
    "stroke_and_fill_path",
    "stroke_path",
    "line_to",
    "arc",
    "arc_to",
    "chord",
    "pie",
    "exclude_clip_rect",
    "intersect_clip_rect",
    "create_pen",
    "create_brush_indirect",
    "set_pixel_v",
]

class EmfError(ValueError):
    """Base class for eikogram-emf errors (subclass of ValueError)."""

class ParseError(EmfError):
    """An EMF detection or parse failure."""

class SerializeError(EmfError):
    """An EMF serialization failure."""

class EditError(EmfError):
    """An EMF document edit failure."""

class Rect:
    """A rectangle as stored in the header (left, top, right, bottom)."""

    left: int
    top: int
    right: int
    bottom: int
    def __init__(self, left: int = 0, top: int = 0, right: int = 0, bottom: int = 0) -> None: ...

class Size:
    """A width and height pair."""

    cx: int
    cy: int
    def __init__(self, cx: int = 0, cy: int = 0) -> None: ...

class Point:
    """A 32-bit point."""

    x: int
    y: int
    def __init__(self, x: int = 0, y: int = 0) -> None: ...

class Point16:
    """A 16-bit point."""

    x: int
    y: int
    def __init__(self, x: int = 0, y: int = 0) -> None: ...

class PixelFormatFields:
    """Fields present when the EMF header is longer than 88 bytes."""

    cb_pixel_format: int
    off_pixel_format: int
    b_open_gl: int
    def __init__(
        self, cb_pixel_format: int = 0, off_pixel_format: int = 0, b_open_gl: int = 0
    ) -> None: ...

class ScaleFactors:
    """Signed viewport or window extent scaling ratios, without normalization."""

    x_num: int
    x_denom: int
    y_num: int
    y_denom: int
    def __init__(
        self, x_num: int = 0, x_denom: int = 0, y_num: int = 0, y_denom: int = 0
    ) -> None: ...

class XForm:
    """World transform coefficients in wire order.

    The core's `Float32` wire values are exposed as Python `float`s; they are
    exact for every finite single-precision value.
    """

    m11: float
    m12: float
    m21: float
    m22: float
    dx: float
    dy: float
    def __init__(
        self,
        m11: float = 0.0,
        m12: float = 0.0,
        m21: float = 0.0,
        m22: float = 0.0,
        dx: float = 0.0,
        dy: float = 0.0,
    ) -> None: ...

class ColorRef:
    """COLORREF bytes as stored, including the unmodified reserved byte."""

    red: int
    green: int
    blue: int
    reserved: int
    def __init__(self, red: int = 0, green: int = 0, blue: int = 0, reserved: int = 0) -> None: ...

class PaletteEntry:
    """PALETTEENTRY channels and flags retained as raw wire bytes."""

    red: int
    green: int
    blue: int
    flags: int
    def __init__(self, red: int = 0, green: int = 0, blue: int = 0, flags: int = 0) -> None: ...

class EofRecord:
    """The EMR_EOF record payload."""

    n_pal_entries: int
    off_pal_entries: int
    n_size_last: int
    def __init__(
        self, n_pal_entries: int = 0, off_pal_entries: int = 0, n_size_last: int = 0
    ) -> None: ...

class ColorAdjustment:
    """All twelve COLORADJUSTMENT words, including unknown flag/illuminant values."""

    adjustment_size: int
    values: int
    illuminant_index: int
    red_gamma: int
    green_gamma: int
    blue_gamma: int
    reference_black: int
    reference_white: int
    contrast: int
    brightness: int
    colorfulness: int
    red_green_tint: int
    def __init__(
        self,
        adjustment_size: int = 0,
        values: int = 0,
        illuminant_index: int = 0,
        red_gamma: int = 0,
        green_gamma: int = 0,
        blue_gamma: int = 0,
        reference_black: int = 0,
        reference_white: int = 0,
        contrast: int = 0,
        brightness: int = 0,
        colorfulness: int = 0,
        red_green_tint: int = 0,
    ) -> None: ...

class RegionData:
    """Region rectangles and their original metadata."""

    region_type: int
    bounds: Rect
    rectangles: list[Rect]
    trailing_bytes: bytes
    def __init__(
        self,
        region_type: int = 0,
        bounds: Rect | None = None,
        rectangles: Sequence[Rect] | None = None,
        trailing_bytes: bytes | None = None,
    ) -> None: ...

class TriVertex:
    """One gradient vertex: position and 16-bit colour channels."""

    position: Point
    red: int
    green: int
    blue: int
    alpha: int
    def __init__(
        self,
        position: Point | None = None,
        red: int = 0,
        green: int = 0,
        blue: int = 0,
        alpha: int = 0,
    ) -> None: ...

class GradientMesh:
    """The gradient mesh: rectangle or triangle index arrays over the vertices."""

    @property
    def kind(self) -> GradientMeshKind: ...
    @property
    def vertical(self) -> bool | None: ...
    @property
    def rectangles(self) -> list[tuple[int, int]] | None: ...
    @property
    def triangles(self) -> list[tuple[int, int, int]] | None: ...
    @property
    def padding(self) -> list[int] | None: ...
    def __init__(
        self,
        kind: GradientMeshKind,
        vertical: bool | None = None,
        rectangles: Sequence[tuple[int, int]] | None = None,
        triangles: Sequence[tuple[int, int, int]] | None = None,
        padding: Sequence[int] | None = None,
    ) -> None: ...

class GradientFill:
    """EMR_GRADIENTFILL: vertices (positions and colours) and the indexing mesh."""

    bounds: Rect
    vertices: list[TriVertex]
    mesh: GradientMesh
    def __init__(
        self,
        bounds: Rect | None = None,
        vertices: Sequence[TriVertex] | None = None,
        mesh: GradientMesh | None = None,
    ) -> None: ...

class ExtCreatePen:
    """EMR_EXTCREATEPEN: an extended logical pen."""

    ih_pen: int
    pen_style: int
    width: int
    brush_style: int
    color: ColorRef
    brush_hatch: int
    style_entries: list[int]
    bitmap_info: bytes | None
    bitmap_bits: bytes | None
    info_padding: bytes
    bits_padding: bytes
    bits_first: bool
    def __init__(
        self,
        ih_pen: int = 0,
        pen_style: int = 0,
        width: int = 0,
        brush_style: int = 0,
        color: ColorRef | None = None,
        brush_hatch: int = 0,
        style_entries: Sequence[int] | None = None,
        bitmap_info: bytes | None = None,
        bitmap_bits: bytes | None = None,
        info_padding: bytes | None = None,
        bits_padding: bytes | None = None,
        bits_first: bool = False,
    ) -> None: ...

class ExtTextOut:
    """EMR_EXTTEXTOUTA / EMR_EXTTEXTOUTW: one extended text record.

    ``text`` holds the wire text units (bytes for the A record, UTF-16 code
    units for the W record). The constructor also accepts ``bytes`` or a
    ``str`` (encoded as UTF-16 code units).
    """

    bounds: Rect
    graphics_mode: int
    ex_scale: float
    ey_scale: float
    reference: Point
    options: int
    rectangle: Rect | None
    text: list[int]
    dx: list[int] | None
    string_padding: bytes
    dx_padding: bytes
    dx_first: bool
    string_present: bool
    def __init__(
        self,
        bounds: Rect | None = None,
        graphics_mode: int = 0,
        ex_scale: float = 0.0,
        ey_scale: float = 0.0,
        reference: Point | None = None,
        options: int = 0,
        rectangle: Rect | None = None,
        text: Sequence[int] | bytes | str | None = None,
        dx: Sequence[int] | None = None,
        string_padding: bytes | None = None,
        dx_padding: bytes | None = None,
        dx_first: bool = False,
        string_present: bool = False,
    ) -> None: ...

class PolyTextEntry:
    """One EMRTEXT descriptor of a PolyTextOut record."""

    reference: Point
    options: int
    rectangle: Rect | None
    text: list[int]
    dx: list[int] | None
    string_present: bool
    string_padding: bytes
    dx_padding: bytes
    dx_first: bool
    def __init__(
        self,
        reference: Point | None = None,
        options: int = 0,
        rectangle: Rect | None = None,
        text: Sequence[int] | bytes | str | None = None,
        dx: Sequence[int] | None = None,
        string_present: bool = False,
        string_padding: bytes | None = None,
        dx_padding: bytes | None = None,
        dx_first: bool = False,
    ) -> None: ...

class PolyTextOut:
    """EMR_POLYTEXTOUTA / EMR_POLYTEXTOUTW: several text runs in one record."""

    bounds: Rect
    graphics_mode: int
    ex_scale: float
    ey_scale: float
    entries: list[PolyTextEntry]
    def __init__(
        self,
        bounds: Rect | None = None,
        graphics_mode: int = 0,
        ex_scale: float = 0.0,
        ey_scale: float = 0.0,
        entries: Sequence[PolyTextEntry] | None = None,
    ) -> None: ...

class LogFont:
    """The 92-byte LOGFONTW payload. ``face_name`` holds 32 UTF-16 code units."""

    height: int
    width: int
    escapement: int
    orientation: int
    weight: int
    italic: int
    underline: int
    strike_out: int
    char_set: int
    out_precision: int
    clip_precision: int
    quality: int
    pitch_and_family: int
    face_name: list[int]
    def __init__(
        self,
        height: int = 0,
        width: int = 0,
        escapement: int = 0,
        orientation: int = 0,
        weight: int = 0,
        italic: int = 0,
        underline: int = 0,
        strike_out: int = 0,
        char_set: int = 0,
        out_precision: int = 0,
        clip_precision: int = 0,
        quality: int = 0,
        pitch_and_family: int = 0,
        face_name: Sequence[int] | str | None = None,
    ) -> None: ...

class LogFontEx:
    """The extended LOGFONTW layout with full name, style and script names."""

    log_font: LogFont
    full_name: list[int]
    style: list[int]
    script: list[int]
    def __init__(
        self,
        log_font: LogFont | None = None,
        full_name: Sequence[int] | str | None = None,
        style: Sequence[int] | str | None = None,
        script: Sequence[int] | str | None = None,
    ) -> None: ...

class LogFontPanose:
    """The PANOSE font descriptor layout."""

    encoded_size: int
    log_font: LogFont
    full_name: list[int]
    style: list[int]
    version: int
    style_size: int
    match_value: int
    reserved: int
    vendor_id: list[int]
    culture: int
    panose: list[int]
    padding: list[int]
    def __init__(
        self,
        encoded_size: int = 0,
        log_font: LogFont | None = None,
        full_name: Sequence[int] | str | None = None,
        style: Sequence[int] | str | None = None,
        version: int = 0,
        style_size: int = 0,
        match_value: int = 0,
        reserved: int = 0,
        vendor_id: Sequence[int] | bytes | str | None = None,
        culture: int = 0,
        panose: Sequence[int] | bytes | str | None = None,
        padding: Sequence[int] | bytes | str | None = None,
    ) -> None: ...

class DesignVector:
    """The DESIGNVECTOR of an EMR_CREATEFONTINDIRECTW extended font."""

    signature: int
    values: list[int]
    def __init__(self, signature: int = 0, values: Sequence[int] | None = None) -> None: ...

class LogFontExDv:
    """An extended LOGFONTW plus its design vector."""

    log_font_ex: LogFontEx
    design_vector: DesignVector
    def __init__(
        self,
        log_font_ex: LogFontEx | None = None,
        design_vector: DesignVector | None = None,
    ) -> None: ...

class Font:
    """One of the three font layouts carried by EMR_CREATEFONTINDIRECTW."""

    @property
    def kind(self) -> FontKind: ...
    @property
    def log_font(self) -> LogFont | None: ...
    @property
    def panose(self) -> LogFontPanose | None: ...
    @property
    def ex_dv(self) -> LogFontExDv | None: ...
    def __init__(
        self,
        kind: FontKind,
        log_font: LogFont | None = None,
        panose: LogFontPanose | None = None,
        ex_dv: LogFontExDv | None = None,
    ) -> None: ...

class FontRecord:
    """EMR_CREATEFONTINDIRECTW: the object handle and the font layout."""

    ih_object: int
    font: Font
    def __init__(self, ih_object: int = 0, font: Font | None = None) -> None: ...

class BitmapBuffer:
    """One bitmap buffer: its bytes and the ignored padding before them."""

    data: bytes
    padding: bytes
    def __init__(self, data: bytes | None = None, padding: bytes | None = None) -> None: ...

class BitmapBuffers:
    """The four optional bitmap buffers and their wire order."""

    source_info: BitmapBuffer | None
    source_bits: BitmapBuffer | None
    mask_info: BitmapBuffer | None
    mask_bits: BitmapBuffer | None
    order: list[BitmapBufferKind]
    def __init__(
        self,
        source_info: BitmapBuffer | None = None,
        source_bits: BitmapBuffer | None = None,
        mask_info: BitmapBuffer | None = None,
        mask_bits: BitmapBuffer | None = None,
        order: Sequence[BitmapBufferKind] | None = None,
    ) -> None: ...

class BitmapSource:
    """Source placement and colour mapping of a bitmap transfer."""

    position: Point
    transform: XForm
    background_color: ColorRef
    usage: int
    def __init__(
        self,
        position: Point | None = None,
        transform: XForm | None = None,
        background_color: ColorRef | None = None,
        usage: int = 0,
    ) -> None: ...

class BitmapMask:
    """The mask position of a mask-based bitmap transfer."""

    position: Point
    usage: int
    def __init__(self, position: Point | None = None, usage: int = 0) -> None: ...

class BitmapTransfer:
    """The common transfer header of the bitmap blit records."""

    bounds: Rect
    destination: Point
    destination_extent: Point
    source: BitmapSource
    buffers: BitmapBuffers
    def __init__(
        self,
        bounds: Rect | None = None,
        destination: Point | None = None,
        destination_extent: Point | None = None,
        source: BitmapSource | None = None,
        buffers: BitmapBuffers | None = None,
    ) -> None: ...

class DibTransfer:
    """The transfer header of the DIB blit records."""

    bounds: Rect
    destination: Point
    source: Point
    source_extent: Point
    usage: int
    buffers: BitmapBuffers
    def __init__(
        self,
        bounds: Rect | None = None,
        destination: Point | None = None,
        source: Point | None = None,
        source_extent: Point | None = None,
        usage: int = 0,
        buffers: BitmapBuffers | None = None,
    ) -> None: ...

class BlendFunction:
    """The BLENDFUNCTION of an AlphaBlend record."""

    operation: int
    flags: int
    source_constant_alpha: int
    alpha_format: int
    def __init__(
        self,
        operation: int = 0,
        flags: int = 0,
        source_constant_alpha: int = 0,
        alpha_format: int = 0,
    ) -> None: ...

class BitmapRecord:
    """One of the ten bitmap blit records, keyed by ``kind``.

    Built with ``BitmapRecord(kind, **fields)``; every field the kind carries
    must be supplied by keyword.
    """

    def __init__(self, kind: BitmapRecordKind, **fields: Any) -> None: ...
    @property
    def kind(self) -> BitmapRecordKind: ...
    @property
    def transfer(self) -> BitmapTransfer | DibTransfer | None: ...
    @property
    def raster_operation(self) -> int | None: ...
    @property
    def source_extent(self) -> Point | None: ...
    @property
    def mask(self) -> BitmapMask | None: ...
    @property
    def bounds(self) -> Rect | None: ...
    @property
    def destination(self) -> list[Point] | None: ...
    @property
    def source(self) -> BitmapSource | None: ...
    @property
    def buffers(self) -> BitmapBuffers | None: ...
    @property
    def start_scan(self) -> int | None: ...
    @property
    def scan_count(self) -> int | None: ...
    @property
    def destination_extent(self) -> Point | None: ...
    @property
    def blend(self) -> BlendFunction | None: ...
    @property
    def transparent_color(self) -> ColorRef | None: ...
    @property
    def ih_brush(self) -> int | None: ...
    @property
    def usage(self) -> int | None: ...

class EmfHeader:
    """Decoded EMF header. Values are as stored; none are normalized."""

    n_size: int
    bounds: Rect
    frame: Rect
    signature: int
    version: int
    n_bytes: int
    n_records: int
    n_handles: int
    reserved: int
    n_description: int
    off_description: int
    n_pal_entries: int
    device: Size
    millimeters: Size
    pixel_format: PixelFormatFields | None
    micrometers: Size | None
    def __init__(
        self,
        n_size: int = 0,
        bounds: Rect | None = None,
        frame: Rect | None = None,
        signature: int = 0,
        version: int = 0,
        n_bytes: int = 0,
        n_records: int = 0,
        n_handles: int = 0,
        reserved: int = 0,
        n_description: int = 0,
        off_description: int = 0,
        n_pal_entries: int = 0,
        device: Size | None = None,
        millimeters: Size | None = None,
        pixel_format: PixelFormatFields | None = None,
        micrometers: Size | None = None,
    ) -> None: ...

class Diagnostic:
    """A framing failure or a malformed supported payload."""

    @property
    def offset(self) -> int: ...
    @property
    def record_type(self) -> int | None: ...
    @property
    def kind(self) -> DiagnosticKind: ...
    @property
    def available(self) -> int | None: ...
    @property
    def claimed(self) -> int | None: ...
    @property
    def size(self) -> int | None: ...

class RecordSpan:
    """One framed record: its type and where its bytes live in the source copy."""

    @property
    def offset(self) -> int: ...
    @property
    def size(self) -> int: ...
    @property
    def record_type(self) -> int: ...
    @property
    def is_eof(self) -> bool: ...
    @property
    def is_edited(self) -> bool: ...
    @property
    def data(self) -> RecordData: ...

class Document:
    """A parsed EMF document: header, ordered framed records, diagnostics and
    the leftover bytes."""

    @property
    def header(self) -> EmfHeader: ...
    @property
    def header_bytes(self) -> bytes: ...
    @property
    def records(self) -> list[RecordSpan]: ...
    @property
    def diagnostics(self) -> list[Diagnostic]: ...
    @property
    def has_eof(self) -> bool: ...
    @property
    def is_edited(self) -> bool: ...
    @property
    def trailing_bytes(self) -> bytes: ...
    @property
    def unframed_bytes(self) -> bytes: ...
    def record_bytes(self, record: RecordSpan) -> bytes | None: ...
    def edit_header(self, header: EmfHeader) -> None: ...
    def edit_record(self, index: int, data: RecordData) -> None: ...
    def emf_plus_chunks(self) -> list[bytes]: ...

class ParseLimits:
    """Resource ceilings checked while parsing (defaults match the engine)."""

    max_input_bytes: int
    max_record_bytes: int
    max_records: int
    max_allocated_bytes: int
    max_work_units: int
    def __init__(
        self,
        max_input_bytes: int = 209715200,
        max_record_bytes: int = 134217728,
        max_records: int = 4194304,
        max_allocated_bytes: int = 671088640,
        max_work_units: int = 67108864,
    ) -> None: ...

class SerializeLimits:
    """Resource ceilings checked before serialization allocates or copies output."""

    max_output_bytes: int
    max_work_units: int
    def __init__(
        self,
        max_output_bytes: int = 209715200,
        max_work_units: int = 67108864,
    ) -> None: ...

class RecordData:
    """The decoded payload of one record (a tagged union).

    ``kind`` is the variant tag; every field property returns the variant's
    value or ``None`` when the record kind does not carry it. Values are
    snapshots: build a new ``RecordData(kind, **fields)`` for edits.
    """

    def __init__(self, kind: RecordDataKind, **fields: Any) -> None: ...
    @property
    def kind(self) -> RecordDataKind: ...
    @property
    def ab_types(self) -> bytes | None: ...
    @property
    def arc_direction(self) -> int | None: ...
    @property
    def bk_mode(self) -> int | None: ...
    @property
    def bounds(self) -> Rect | None: ...
    @property
    def break_count(self) -> int | None: ...
    @property
    def break_extra(self) -> int | None: ...
    @property
    def brush_hatch(self) -> int | None: ...
    @property
    def brush_style(self) -> int | None: ...
    @property
    def center(self) -> Point | None: ...
    @property
    def clip(self) -> Rect | None: ...
    @property
    def color(self) -> ColorRef | None: ...
    @property
    def corner(self) -> Size | None: ...
    @property
    def data(self) -> bytes | None: ...
    @property
    def end(self) -> Point | None: ...
    @property
    def entries(self) -> list[PaletteEntry] | None: ...
    @property
    def entry_count(self) -> int | None: ...
    @property
    def extent(self) -> Size | None: ...
    @property
    def flags(self) -> int | None: ...
    @property
    def flood_fill_mode(self) -> int | None: ...
    @property
    def ih_brush(self) -> int | None: ...
    @property
    def ih_object(self) -> int | None: ...
    @property
    def ih_pal(self) -> int | None: ...
    @property
    def ih_pen(self) -> int | None: ...
    @property
    def map_mode(self) -> int | None: ...
    @property
    def miter_limit(self) -> float | None: ...
    @property
    def mode(self) -> int | None: ...
    @property
    def modify_mode(self) -> int | None: ...
    @property
    def offset(self) -> Point | None: ...
    @property
    def origin(self) -> Point | None: ...
    @property
    def pen_style(self) -> int | None: ...
    @property
    def pixel(self) -> Point | None: ...
    @property
    def points(self) -> list[Point] | list[Point16] | None: ...
    @property
    def poly_counts(self) -> list[int] | None: ...
    @property
    def poly_fill_mode(self) -> int | None: ...
    @property
    def radius(self) -> int | None: ...
    @property
    def region(self) -> RegionData | None: ...
    @property
    def region_mode(self) -> int | None: ...
    @property
    def rop2(self) -> int | None: ...
    @property
    def saved_dc(self) -> int | None: ...
    @property
    def scale(self) -> ScaleFactors | None: ...
    @property
    def start(self) -> int | Point | None: ...
    @property
    def start_angle(self) -> float | None: ...
    @property
    def stretch_mode(self) -> int | None: ...
    @property
    def stroke(self) -> Size | None: ...
    @property
    def sweep_angle(self) -> float | None: ...
    @property
    def text_align_mode(self) -> int | None: ...
    @property
    def version(self) -> int | None: ...
    @property
    def width(self) -> Point | None: ...
    @property
    def xform(self) -> XForm | None: ...
    @property
    def gradient_fill(self) -> GradientFill | None: ...
    @property
    def bitmap(self) -> BitmapRecord | None: ...
    @property
    def font_record(self) -> FontRecord | None: ...
    @property
    def ext_create_pen(self) -> ExtCreatePen | None: ...
    @property
    def ext_text_out(self) -> ExtTextOut | None: ...
    @property
    def poly_text_out(self) -> PolyTextOut | None: ...
    @property
    def color_adjustment(self) -> ColorAdjustment | None: ...
    @property
    def eof(self) -> EofRecord | None: ...

def detect_format(data: bytes | bytearray | Sequence[int]) -> Format:
    """Detect the container format from the leading bytes.

    Returns ``"emf"``, ``"wmf_apm"`` or ``"wmf_standard"``; raises
    ``ParseError`` when no known signature is present.
    """

def parse(
    data: bytes | bytearray | Sequence[int],
    limits: ParseLimits | None = None,
) -> Document:
    """Parse an EMF document. Raises ``ParseError`` for unrecoverable failures."""

def serialize(document: Document, limits: SerializeLimits | None = None) -> bytes:
    """Serialize a document back to EMF bytes (unchanged bytes round-trip).

    Raises ``SerializeError`` on failure.
    """

def opaque_prefix_len(record_type: int) -> int | None:
    """Bytes after the 8-byte record head that form the fixed prefix of
    ``record_type``; ``None`` when the record type has no opaque prefix.
    """
