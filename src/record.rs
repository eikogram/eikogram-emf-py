//! `RecordData`: the decoded payload of a framed record.
//!
//! One Python class carries all 93 record kinds. `kind` is the variant tag;
//! every other attribute is the field of that variant, or `None` when the
//! record kind does not carry it. Build a value with `RecordData(kind,
//! **fields)` for `Document.edit_record()`.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

use ::eikogram_emf as emf;
use ::eikogram_emf::RecordData as CoreRecordData;

use crate::bitmap::PyBitmapRecord;
use crate::fields::{
    bytes_value, color_value, palette_entries_value, point_value, points16_value, points_value,
    rect_value, region_value, scale_value, size_value, xform_value, Fields,
};
use crate::fonts::PyFontRecord;
use crate::payload::{
    py_value_error, PyExtCreatePen, PyExtTextOut, PyGradientFill, PyPolyTextOut, PyRegionData,
};
use crate::values::{
    PyColorAdjustment, PyColorRef, PyEofRecord, PyPaletteEntry, PyPoint, PyPoint16, PyRect,
    PyScaleFactors, PySize, PyXForm,
};

/// The decoded payload of one record (a tagged union).
///
/// `data.kind` is the variant tag; each field attribute returns the variant's
/// value or `None` when the record kind does not carry that field. Values are
/// snapshots: to edit, build a new `RecordData(kind, **fields)`.
#[pyclass(name = "RecordData", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRecordData {
    pub data: CoreRecordData,
}

#[pymethods]
impl PyRecordData {
    /// Build a record payload from its kind tag and fields.
    ///
    /// For example `RecordData("set_map_mode", map_mode=8)` or
    /// `RecordData("polyline", bounds=Rect(...), points=[Point(1, 2)])`.
    /// Every field the kind carries must be supplied by keyword.
    #[new]
    #[pyo3(signature = (kind, **fields))]
    fn new(py: Python<'_>, kind: &str, fields: Option<Bound<'_, PyDict>>) -> PyResult<Self> {
        let fields = Fields::new(py, fields, "record data", kind);
        let data = match kind {
            "raw" => CoreRecordData::Raw,
            "gradient_fill" => CoreRecordData::GradientFill(
                fields
                    .required("gradient_fill")?
                    .extract::<PyRef<'_, PyGradientFill>>()?
                    .to_core(py),
            ),
            "bitmap" => CoreRecordData::Bitmap(
                fields
                    .required("bitmap")?
                    .extract::<PyRef<'_, PyBitmapRecord>>()?
                    .to_core(py)?,
            ),
            "create_font_indirect_w" => CoreRecordData::CreateFontIndirectW(Box::new(
                fields
                    .required("font_record")?
                    .extract::<PyRef<'_, PyFontRecord>>()?
                    .to_core(py)?,
            )),
            "ext_create_pen" => CoreRecordData::ExtCreatePen(
                fields
                    .required("ext_create_pen")?
                    .extract::<PyRef<'_, PyExtCreatePen>>()?
                    .to_core(py),
            ),
            "realize_palette" => CoreRecordData::RealizePalette,
            "select_palette" => CoreRecordData::SelectPalette {
                ih_pal: fields.required("ih_pal")?.extract::<u32>()?,
            },
            "create_palette" => CoreRecordData::CreatePalette {
                ih_pal: fields.required("ih_pal")?.extract::<u32>()?,
                version: fields.required("version")?.extract::<u16>()?,
                entries: palette_entries_value(&fields.required("entries")?)?,
            },
            "set_palette_entries" => CoreRecordData::SetPaletteEntries {
                ih_pal: fields.required("ih_pal")?.extract::<u32>()?,
                start: fields.required("start")?.extract::<u32>()?,
                entries: palette_entries_value(&fields.required("entries")?)?,
            },
            "resize_palette" => CoreRecordData::ResizePalette {
                ih_pal: fields.required("ih_pal")?.extract::<u32>()?,
                entry_count: fields.required("entry_count")?.extract::<u32>()?,
            },
            "ext_text_out_a" => CoreRecordData::ExtTextOutA(
                fields
                    .required("ext_text_out")?
                    .extract::<PyRef<'_, PyExtTextOut>>()?
                    .to_core::<u8>(py)?,
            ),
            "ext_text_out_w" => CoreRecordData::ExtTextOutW(
                fields
                    .required("ext_text_out")?
                    .extract::<PyRef<'_, PyExtTextOut>>()?
                    .to_core::<u16>(py)?,
            ),
            "poly_text_out_a" => CoreRecordData::PolyTextOutA(
                fields
                    .required("poly_text_out")?
                    .extract::<PyRef<'_, PyPolyTextOut>>()?
                    .to_core::<u8>(py)?,
            ),
            "poly_text_out_w" => CoreRecordData::PolyTextOutW(
                fields
                    .required("poly_text_out")?
                    .extract::<PyRef<'_, PyPolyTextOut>>()?
                    .to_core::<u16>(py)?,
            ),
            "set_color_adjustment" => CoreRecordData::SetColorAdjustment(
                fields
                    .required("color_adjustment")?
                    .extract::<PyRef<'_, PyColorAdjustment>>()?
                    .to_core(),
            ),
            "eof" => CoreRecordData::Eof(
                fields
                    .required("eof")?
                    .extract::<PyRef<'_, PyEofRecord>>()?
                    .to_core(),
            ),
            "scale_viewport_ext_ex" => CoreRecordData::ScaleViewportExtEx {
                scale: scale_value(&fields.required("scale")?)?,
            },
            "scale_window_ext_ex" => CoreRecordData::ScaleWindowExtEx {
                scale: scale_value(&fields.required("scale")?)?,
            },
            "set_world_transform" => CoreRecordData::SetWorldTransform {
                xform: xform_value(&fields.required("xform")?)?,
            },
            "modify_world_transform" => CoreRecordData::ModifyWorldTransform {
                xform: xform_value(&fields.required("xform")?)?,
                modify_mode: fields.required("modify_mode")?.extract::<u32>()?,
            },
            "angle_arc" => CoreRecordData::AngleArc {
                center: point_value(&fields.required("center")?)?,
                radius: fields.required("radius")?.extract::<u32>()?,
                start_angle: emf::Float32::from_f32(
                    fields.required("start_angle")?.extract::<f64>()? as f32,
                ),
                sweep_angle: emf::Float32::from_f32(
                    fields.required("sweep_angle")?.extract::<f64>()? as f32,
                ),
            },
            "set_miter_limit" => CoreRecordData::SetMiterLimit {
                miter_limit: emf::Float32::from_f32(
                    fields.required("miter_limit")?.extract::<f64>()? as f32,
                ),
            },
            "set_window_ext_ex" => CoreRecordData::SetWindowExtEx {
                extent: size_value(&fields.required("extent")?)?,
            },
            "set_window_org_ex" => CoreRecordData::SetWindowOrgEx {
                origin: point_value(&fields.required("origin")?)?,
            },
            "set_viewport_ext_ex" => CoreRecordData::SetViewportExtEx {
                extent: size_value(&fields.required("extent")?)?,
            },
            "set_viewport_org_ex" => CoreRecordData::SetViewportOrgEx {
                origin: point_value(&fields.required("origin")?)?,
            },
            "set_brush_org_ex" => CoreRecordData::SetBrushOrgEx {
                origin: point_value(&fields.required("origin")?)?,
            },
            "offset_clip_rgn" => CoreRecordData::OffsetClipRgn {
                offset: point_value(&fields.required("offset")?)?,
            },
            "move_to_ex" => CoreRecordData::MoveToEx {
                origin: point_value(&fields.required("origin")?)?,
            },
            "set_map_mode" => CoreRecordData::SetMapMode {
                map_mode: fields.required("map_mode")?.extract::<u32>()?,
            },
            "set_bk_mode" => CoreRecordData::SetBkMode {
                bk_mode: fields.required("bk_mode")?.extract::<u32>()?,
            },
            "set_poly_fill_mode" => CoreRecordData::SetPolyFillMode {
                poly_fill_mode: fields.required("poly_fill_mode")?.extract::<u32>()?,
            },
            "set_rop2" => CoreRecordData::SetRop2 {
                rop2: fields.required("rop2")?.extract::<u32>()?,
            },
            "set_stretch_blt_mode" => CoreRecordData::SetStretchBltMode {
                stretch_mode: fields.required("stretch_mode")?.extract::<u32>()?,
            },
            "set_text_color" => CoreRecordData::SetTextColor {
                color: color_value(&fields.required("color")?)?,
            },
            "set_bk_color" => CoreRecordData::SetBkColor {
                color: color_value(&fields.required("color")?)?,
            },
            "poly_bezier" => CoreRecordData::PolyBezier {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points_value(&fields.required("points")?)?,
            },
            "polygon" => CoreRecordData::Polygon {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points_value(&fields.required("points")?)?,
            },
            "poly_bezier_to" => CoreRecordData::PolyBezierTo {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points_value(&fields.required("points")?)?,
            },
            "polyline_to" => CoreRecordData::PolylineTo {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points_value(&fields.required("points")?)?,
            },
            "poly_bezier16" => CoreRecordData::PolyBezier16 {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points16_value(&fields.required("points")?)?,
            },
            "polygon16" => CoreRecordData::Polygon16 {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points16_value(&fields.required("points")?)?,
            },
            "polyline16" => CoreRecordData::Polyline16 {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points16_value(&fields.required("points")?)?,
            },
            "poly_bezier_to16" => CoreRecordData::PolyBezierTo16 {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points16_value(&fields.required("points")?)?,
            },
            "polyline_to16" => CoreRecordData::PolylineTo16 {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points16_value(&fields.required("points")?)?,
            },
            "polyline" => CoreRecordData::Polyline {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points_value(&fields.required("points")?)?,
            },
            "poly_polyline" => CoreRecordData::PolyPolyline {
                bounds: rect_value(&fields.required("bounds")?)?,
                poly_counts: fields.required("poly_counts")?.extract::<Vec<u32>>()?,
                points: points_value(&fields.required("points")?)?,
            },
            "poly_polygon" => CoreRecordData::PolyPolygon {
                bounds: rect_value(&fields.required("bounds")?)?,
                poly_counts: fields.required("poly_counts")?.extract::<Vec<u32>>()?,
                points: points_value(&fields.required("points")?)?,
            },
            "poly_polyline16" => CoreRecordData::PolyPolyline16 {
                bounds: rect_value(&fields.required("bounds")?)?,
                poly_counts: fields.required("poly_counts")?.extract::<Vec<u32>>()?,
                points: points16_value(&fields.required("points")?)?,
            },
            "poly_polygon16" => CoreRecordData::PolyPolygon16 {
                bounds: rect_value(&fields.required("bounds")?)?,
                poly_counts: fields.required("poly_counts")?.extract::<Vec<u32>>()?,
                points: points16_value(&fields.required("points")?)?,
            },
            "poly_draw" => CoreRecordData::PolyDraw {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points_value(&fields.required("points")?)?,
                ab_types: fields.required("ab_types")?.extract::<Vec<u8>>()?,
            },
            "poly_draw16" => CoreRecordData::PolyDraw16 {
                bounds: rect_value(&fields.required("bounds")?)?,
                points: points16_value(&fields.required("points")?)?,
                ab_types: fields.required("ab_types")?.extract::<Vec<u8>>()?,
            },
            "fill_rgn" => CoreRecordData::FillRgn {
                bounds: rect_value(&fields.required("bounds")?)?,
                ih_brush: fields.required("ih_brush")?.extract::<u32>()?,
                region: region_value(py, &fields.required("region")?)?,
            },
            "frame_rgn" => CoreRecordData::FrameRgn {
                bounds: rect_value(&fields.required("bounds")?)?,
                ih_brush: fields.required("ih_brush")?.extract::<u32>()?,
                stroke: size_value(&fields.required("stroke")?)?,
                region: region_value(py, &fields.required("region")?)?,
            },
            "invert_rgn" => CoreRecordData::InvertRgn {
                bounds: rect_value(&fields.required("bounds")?)?,
                region: region_value(py, &fields.required("region")?)?,
            },
            "paint_rgn" => CoreRecordData::PaintRgn {
                bounds: rect_value(&fields.required("bounds")?)?,
                region: region_value(py, &fields.required("region")?)?,
            },
            "ext_select_clip_rgn" => CoreRecordData::ExtSelectClipRgn {
                region_mode: fields.required("region_mode")?.extract::<u32>()?,
                region: match fields.take("region")? {
                    Some(value) if !value.is_none() => Some(region_value(py, &value)?),
                    _ => None,
                },
            },
            "comment" => CoreRecordData::Comment {
                data: bytes_value(&fields.required("data")?)?,
            },
            "ellipse" => CoreRecordData::Ellipse {
                bounds: rect_value(&fields.required("bounds")?)?,
            },
            "rectangle" => CoreRecordData::Rectangle {
                bounds: rect_value(&fields.required("bounds")?)?,
            },
            "round_rect" => CoreRecordData::RoundRect {
                bounds: rect_value(&fields.required("bounds")?)?,
                corner: size_value(&fields.required("corner")?)?,
            },
            "set_text_align" => CoreRecordData::SetTextAlign {
                text_align_mode: fields.required("text_align_mode")?.extract::<u32>()?,
            },
            "restore_dc" => CoreRecordData::RestoreDc {
                saved_dc: fields.required("saved_dc")?.extract::<i32>()?,
            },
            "select_object" => CoreRecordData::SelectObject {
                ih_object: fields.required("ih_object")?.extract::<u32>()?,
            },
            "delete_object" => CoreRecordData::DeleteObject {
                ih_object: fields.required("ih_object")?.extract::<u32>()?,
            },
            "set_arc_direction" => CoreRecordData::SetArcDirection {
                arc_direction: fields.required("arc_direction")?.extract::<u32>()?,
            },
            "select_clip_path" => CoreRecordData::SelectClipPath {
                region_mode: fields.required("region_mode")?.extract::<u32>()?,
            },
            "set_mapper_flags" => CoreRecordData::SetMapperFlags {
                flags: fields.required("flags")?.extract::<u32>()?,
            },
            "set_layout" => CoreRecordData::SetLayout {
                mode: fields.required("mode")?.extract::<u32>()?,
            },
            "set_icm_mode" => CoreRecordData::SetIcmMode {
                mode: fields.required("mode")?.extract::<u32>()?,
            },
            "ext_flood_fill" => CoreRecordData::ExtFloodFill {
                start: point_value(&fields.required("start")?)?,
                color: color_value(&fields.required("color")?)?,
                flood_fill_mode: fields.required("flood_fill_mode")?.extract::<u32>()?,
            },
            "set_text_justification" => CoreRecordData::SetTextJustification {
                break_extra: fields.required("break_extra")?.extract::<i32>()?,
                break_count: fields.required("break_count")?.extract::<i32>()?,
            },
            "set_meta_rgn" => CoreRecordData::SetMetaRgn,
            "flatten_path" => CoreRecordData::FlattenPath,
            "widen_path" => CoreRecordData::WidenPath,
            "save_dc" => CoreRecordData::SaveDc,
            "begin_path" => CoreRecordData::BeginPath,
            "end_path" => CoreRecordData::EndPath,
            "close_figure" => CoreRecordData::CloseFigure,
            "abort_path" => CoreRecordData::AbortPath,
            "fill_path" => CoreRecordData::FillPath {
                bounds: rect_value(&fields.required("bounds")?)?,
            },
            "stroke_and_fill_path" => CoreRecordData::StrokeAndFillPath {
                bounds: rect_value(&fields.required("bounds")?)?,
            },
            "stroke_path" => CoreRecordData::StrokePath {
                bounds: rect_value(&fields.required("bounds")?)?,
            },
            "line_to" => CoreRecordData::LineTo {
                origin: point_value(&fields.required("origin")?)?,
            },
            "arc" => CoreRecordData::Arc {
                bounds: rect_value(&fields.required("bounds")?)?,
                start: point_value(&fields.required("start")?)?,
                end: point_value(&fields.required("end")?)?,
            },
            "arc_to" => CoreRecordData::ArcTo {
                bounds: rect_value(&fields.required("bounds")?)?,
                start: point_value(&fields.required("start")?)?,
                end: point_value(&fields.required("end")?)?,
            },
            "chord" => CoreRecordData::Chord {
                bounds: rect_value(&fields.required("bounds")?)?,
                start: point_value(&fields.required("start")?)?,
                end: point_value(&fields.required("end")?)?,
            },
            "pie" => CoreRecordData::Pie {
                bounds: rect_value(&fields.required("bounds")?)?,
                start: point_value(&fields.required("start")?)?,
                end: point_value(&fields.required("end")?)?,
            },
            "exclude_clip_rect" => CoreRecordData::ExcludeClipRect {
                clip: rect_value(&fields.required("clip")?)?,
            },
            "intersect_clip_rect" => CoreRecordData::IntersectClipRect {
                clip: rect_value(&fields.required("clip")?)?,
            },
            "create_pen" => CoreRecordData::CreatePen {
                ih_pen: fields.required("ih_pen")?.extract::<u32>()?,
                pen_style: fields.required("pen_style")?.extract::<u32>()?,
                width: point_value(&fields.required("width")?)?,
                color: color_value(&fields.required("color")?)?,
            },
            "create_brush_indirect" => CoreRecordData::CreateBrushIndirect {
                ih_brush: fields.required("ih_brush")?.extract::<u32>()?,
                brush_style: fields.required("brush_style")?.extract::<u32>()?,
                color: color_value(&fields.required("color")?)?,
                brush_hatch: fields.required("brush_hatch")?.extract::<u32>()?,
            },
            "set_pixel_v" => CoreRecordData::SetPixelV {
                pixel: point_value(&fields.required("pixel")?)?,
                color: color_value(&fields.required("color")?)?,
            },
            other => {
                return Err(py_value_error(format!(
                    "unknown record data kind {other:?}"
                )))
            }
        };
        fields.finish()?;
        Ok(Self { data })
    }

    /// The record data kind (the enum variant tag in snake_case).
    #[getter]
    fn kind(&self) -> &'static str {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::Raw => "raw",
            R::GradientFill(_) => "gradient_fill",
            R::Bitmap(_) => "bitmap",
            R::CreateFontIndirectW(_) => "create_font_indirect_w",
            R::ExtCreatePen(_) => "ext_create_pen",
            R::RealizePalette => "realize_palette",
            R::SelectPalette { .. } => "select_palette",
            R::CreatePalette { .. } => "create_palette",
            R::SetPaletteEntries { .. } => "set_palette_entries",
            R::ResizePalette { .. } => "resize_palette",
            R::ExtTextOutA(_) => "ext_text_out_a",
            R::ExtTextOutW(_) => "ext_text_out_w",
            R::PolyTextOutA(_) => "poly_text_out_a",
            R::PolyTextOutW(_) => "poly_text_out_w",
            R::SetColorAdjustment(_) => "set_color_adjustment",
            R::Eof(_) => "eof",
            R::ScaleViewportExtEx { .. } => "scale_viewport_ext_ex",
            R::ScaleWindowExtEx { .. } => "scale_window_ext_ex",
            R::SetWorldTransform { .. } => "set_world_transform",
            R::ModifyWorldTransform { .. } => "modify_world_transform",
            R::AngleArc { .. } => "angle_arc",
            R::SetMiterLimit { .. } => "set_miter_limit",
            R::SetWindowExtEx { .. } => "set_window_ext_ex",
            R::SetWindowOrgEx { .. } => "set_window_org_ex",
            R::SetViewportExtEx { .. } => "set_viewport_ext_ex",
            R::SetViewportOrgEx { .. } => "set_viewport_org_ex",
            R::SetBrushOrgEx { .. } => "set_brush_org_ex",
            R::OffsetClipRgn { .. } => "offset_clip_rgn",
            R::MoveToEx { .. } => "move_to_ex",
            R::SetMapMode { .. } => "set_map_mode",
            R::SetBkMode { .. } => "set_bk_mode",
            R::SetPolyFillMode { .. } => "set_poly_fill_mode",
            R::SetRop2 { .. } => "set_rop2",
            R::SetStretchBltMode { .. } => "set_stretch_blt_mode",
            R::SetTextColor { .. } => "set_text_color",
            R::SetBkColor { .. } => "set_bk_color",
            R::PolyBezier { .. } => "poly_bezier",
            R::Polygon { .. } => "polygon",
            R::PolyBezierTo { .. } => "poly_bezier_to",
            R::PolylineTo { .. } => "polyline_to",
            R::PolyBezier16 { .. } => "poly_bezier16",
            R::Polygon16 { .. } => "polygon16",
            R::Polyline16 { .. } => "polyline16",
            R::PolyBezierTo16 { .. } => "poly_bezier_to16",
            R::PolylineTo16 { .. } => "polyline_to16",
            R::Polyline { .. } => "polyline",
            R::PolyPolyline { .. } => "poly_polyline",
            R::PolyPolygon { .. } => "poly_polygon",
            R::PolyPolyline16 { .. } => "poly_polyline16",
            R::PolyPolygon16 { .. } => "poly_polygon16",
            R::PolyDraw { .. } => "poly_draw",
            R::PolyDraw16 { .. } => "poly_draw16",
            R::FillRgn { .. } => "fill_rgn",
            R::FrameRgn { .. } => "frame_rgn",
            R::InvertRgn { .. } => "invert_rgn",
            R::PaintRgn { .. } => "paint_rgn",
            R::ExtSelectClipRgn { .. } => "ext_select_clip_rgn",
            R::Comment { .. } => "comment",
            R::Ellipse { .. } => "ellipse",
            R::Rectangle { .. } => "rectangle",
            R::RoundRect { .. } => "round_rect",
            R::SetTextAlign { .. } => "set_text_align",
            R::RestoreDc { .. } => "restore_dc",
            R::SelectObject { .. } => "select_object",
            R::DeleteObject { .. } => "delete_object",
            R::SetArcDirection { .. } => "set_arc_direction",
            R::SelectClipPath { .. } => "select_clip_path",
            R::SetMapperFlags { .. } => "set_mapper_flags",
            R::SetLayout { .. } => "set_layout",
            R::SetIcmMode { .. } => "set_icm_mode",
            R::ExtFloodFill { .. } => "ext_flood_fill",
            R::SetTextJustification { .. } => "set_text_justification",
            R::SetMetaRgn => "set_meta_rgn",
            R::FlattenPath => "flatten_path",
            R::WidenPath => "widen_path",
            R::SaveDc => "save_dc",
            R::BeginPath => "begin_path",
            R::EndPath => "end_path",
            R::CloseFigure => "close_figure",
            R::AbortPath => "abort_path",
            R::FillPath { .. } => "fill_path",
            R::StrokeAndFillPath { .. } => "stroke_and_fill_path",
            R::StrokePath { .. } => "stroke_path",
            R::LineTo { .. } => "line_to",
            R::Arc { .. } => "arc",
            R::ArcTo { .. } => "arc_to",
            R::Chord { .. } => "chord",
            R::Pie { .. } => "pie",
            R::ExcludeClipRect { .. } => "exclude_clip_rect",
            R::IntersectClipRect { .. } => "intersect_clip_rect",
            R::CreatePen { .. } => "create_pen",
            R::CreateBrushIndirect { .. } => "create_brush_indirect",
            R::SetPixelV { .. } => "set_pixel_v",
        }
    }

    #[getter]
    fn ab_types(&self) -> Option<Vec<u8>> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::PolyDraw { ab_types, .. } | R::PolyDraw16 { ab_types, .. } => Some(ab_types.clone()),
            _ => None,
        }
    }
    #[getter]
    fn arc_direction(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetArcDirection { arc_direction, .. } => Some(*arc_direction),
            _ => None,
        }
    }
    #[getter]
    fn bk_mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetBkMode { bk_mode, .. } => Some(*bk_mode),
            _ => None,
        }
    }
    #[getter]
    fn bounds(&self) -> Option<PyRect> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::PolyBezier { bounds, .. }
            | R::Polygon { bounds, .. }
            | R::PolyBezierTo { bounds, .. }
            | R::PolylineTo { bounds, .. }
            | R::PolyBezier16 { bounds, .. }
            | R::Polygon16 { bounds, .. }
            | R::Polyline16 { bounds, .. }
            | R::PolyBezierTo16 { bounds, .. }
            | R::PolylineTo16 { bounds, .. }
            | R::Polyline { bounds, .. }
            | R::PolyPolyline { bounds, .. }
            | R::PolyPolygon { bounds, .. }
            | R::PolyPolyline16 { bounds, .. }
            | R::PolyPolygon16 { bounds, .. }
            | R::PolyDraw { bounds, .. }
            | R::PolyDraw16 { bounds, .. }
            | R::FillRgn { bounds, .. }
            | R::FrameRgn { bounds, .. }
            | R::InvertRgn { bounds, .. }
            | R::PaintRgn { bounds, .. }
            | R::Ellipse { bounds, .. }
            | R::Rectangle { bounds, .. }
            | R::RoundRect { bounds, .. }
            | R::FillPath { bounds, .. }
            | R::StrokeAndFillPath { bounds, .. }
            | R::StrokePath { bounds, .. }
            | R::Arc { bounds, .. }
            | R::ArcTo { bounds, .. }
            | R::Chord { bounds, .. }
            | R::Pie { bounds, .. } => Some(PyRect::from_core(bounds)),
            _ => None,
        }
    }
    #[getter]
    fn break_count(&self) -> Option<i32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetTextJustification { break_count, .. } => Some(*break_count),
            _ => None,
        }
    }
    #[getter]
    fn break_extra(&self) -> Option<i32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetTextJustification { break_extra, .. } => Some(*break_extra),
            _ => None,
        }
    }
    #[getter]
    fn brush_hatch(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::CreateBrushIndirect { brush_hatch, .. } => Some(*brush_hatch),
            _ => None,
        }
    }
    #[getter]
    fn brush_style(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::CreateBrushIndirect { brush_style, .. } => Some(*brush_style),
            _ => None,
        }
    }
    #[getter]
    fn center(&self) -> Option<PyPoint> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::AngleArc { center, .. } => Some(PyPoint::from_core(center)),
            _ => None,
        }
    }
    #[getter]
    fn clip(&self) -> Option<PyRect> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::ExcludeClipRect { clip, .. } | R::IntersectClipRect { clip, .. } => {
                Some(PyRect::from_core(clip))
            }
            _ => None,
        }
    }
    #[getter]
    fn color(&self) -> Option<PyColorRef> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetTextColor { color, .. }
            | R::SetBkColor { color, .. }
            | R::ExtFloodFill { color, .. }
            | R::CreatePen { color, .. }
            | R::CreateBrushIndirect { color, .. }
            | R::SetPixelV { color, .. } => Some(PyColorRef::from_core(color)),
            _ => None,
        }
    }
    #[getter]
    fn corner(&self) -> Option<PySize> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::RoundRect { corner, .. } => Some(PySize::from_core(corner)),
            _ => None,
        }
    }
    #[getter]
    fn data(&self) -> Option<Vec<u8>> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::Comment { data, .. } => Some(data.clone()),
            _ => None,
        }
    }
    #[getter]
    fn end(&self) -> Option<PyPoint> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::Arc { end, .. }
            | R::ArcTo { end, .. }
            | R::Chord { end, .. }
            | R::Pie { end, .. } => Some(PyPoint::from_core(end)),
            _ => None,
        }
    }
    #[getter]
    fn entries(&self) -> Option<Vec<PyPaletteEntry>> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::CreatePalette { entries, .. } | R::SetPaletteEntries { entries, .. } => {
                Some(entries.iter().map(PyPaletteEntry::from_core).collect())
            }
            _ => None,
        }
    }
    #[getter]
    fn entry_count(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::ResizePalette { entry_count, .. } => Some(*entry_count),
            _ => None,
        }
    }
    #[getter]
    fn extent(&self) -> Option<PySize> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetWindowExtEx { extent, .. } | R::SetViewportExtEx { extent, .. } => {
                Some(PySize::from_core(extent))
            }
            _ => None,
        }
    }
    #[getter]
    fn flags(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetMapperFlags { flags, .. } => Some(*flags),
            _ => None,
        }
    }
    #[getter]
    fn flood_fill_mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::ExtFloodFill {
                flood_fill_mode, ..
            } => Some(*flood_fill_mode),
            _ => None,
        }
    }
    #[getter]
    fn ih_brush(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::FillRgn { ih_brush, .. }
            | R::FrameRgn { ih_brush, .. }
            | R::CreateBrushIndirect { ih_brush, .. } => Some(*ih_brush),
            _ => None,
        }
    }
    #[getter]
    fn ih_object(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SelectObject { ih_object, .. } | R::DeleteObject { ih_object, .. } => {
                Some(*ih_object)
            }
            _ => None,
        }
    }
    #[getter]
    fn ih_pal(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SelectPalette { ih_pal, .. }
            | R::CreatePalette { ih_pal, .. }
            | R::SetPaletteEntries { ih_pal, .. }
            | R::ResizePalette { ih_pal, .. } => Some(*ih_pal),
            _ => None,
        }
    }
    #[getter]
    fn ih_pen(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::CreatePen { ih_pen, .. } => Some(*ih_pen),
            _ => None,
        }
    }
    #[getter]
    fn map_mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetMapMode { map_mode, .. } => Some(*map_mode),
            _ => None,
        }
    }
    #[getter]
    fn miter_limit(&self) -> Option<f64> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetMiterLimit { miter_limit, .. } => Some(f64::from(miter_limit.to_f32())),
            _ => None,
        }
    }
    #[getter]
    fn mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetLayout { mode, .. } | R::SetIcmMode { mode, .. } => Some(*mode),
            _ => None,
        }
    }
    #[getter]
    fn modify_mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::ModifyWorldTransform { modify_mode, .. } => Some(*modify_mode),
            _ => None,
        }
    }
    #[getter]
    fn offset(&self) -> Option<PyPoint> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::OffsetClipRgn { offset, .. } => Some(PyPoint::from_core(offset)),
            _ => None,
        }
    }
    #[getter]
    fn origin(&self) -> Option<PyPoint> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetWindowOrgEx { origin, .. }
            | R::SetViewportOrgEx { origin, .. }
            | R::SetBrushOrgEx { origin, .. }
            | R::MoveToEx { origin, .. }
            | R::LineTo { origin, .. } => Some(PyPoint::from_core(origin)),
            _ => None,
        }
    }
    #[getter]
    fn pen_style(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::CreatePen { pen_style, .. } => Some(*pen_style),
            _ => None,
        }
    }
    #[getter]
    fn pixel(&self) -> Option<PyPoint> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetPixelV { pixel, .. } => Some(PyPoint::from_core(pixel)),
            _ => None,
        }
    }
    #[getter]
    fn poly_counts(&self) -> Option<Vec<u32>> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::PolyPolyline { poly_counts, .. }
            | R::PolyPolygon { poly_counts, .. }
            | R::PolyPolyline16 { poly_counts, .. }
            | R::PolyPolygon16 { poly_counts, .. } => Some(poly_counts.clone()),
            _ => None,
        }
    }
    #[getter]
    fn poly_fill_mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetPolyFillMode { poly_fill_mode, .. } => Some(*poly_fill_mode),
            _ => None,
        }
    }
    #[getter]
    fn radius(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::AngleArc { radius, .. } => Some(*radius),
            _ => None,
        }
    }
    #[getter]
    fn region_mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::ExtSelectClipRgn { region_mode, .. } | R::SelectClipPath { region_mode, .. } => {
                Some(*region_mode)
            }
            _ => None,
        }
    }
    #[getter]
    fn rop2(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetRop2 { rop2, .. } => Some(*rop2),
            _ => None,
        }
    }
    #[getter]
    fn saved_dc(&self) -> Option<i32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::RestoreDc { saved_dc, .. } => Some(*saved_dc),
            _ => None,
        }
    }
    #[getter]
    fn scale(&self) -> Option<PyScaleFactors> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::ScaleViewportExtEx { scale, .. } | R::ScaleWindowExtEx { scale, .. } => {
                Some(PyScaleFactors::from_core(scale))
            }
            _ => None,
        }
    }
    #[getter]
    fn start_angle(&self) -> Option<f64> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::AngleArc { start_angle, .. } => Some(f64::from(start_angle.to_f32())),
            _ => None,
        }
    }
    #[getter]
    fn stretch_mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetStretchBltMode { stretch_mode, .. } => Some(*stretch_mode),
            _ => None,
        }
    }
    #[getter]
    fn stroke(&self) -> Option<PySize> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::FrameRgn { stroke, .. } => Some(PySize::from_core(stroke)),
            _ => None,
        }
    }
    #[getter]
    fn sweep_angle(&self) -> Option<f64> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::AngleArc { sweep_angle, .. } => Some(f64::from(sweep_angle.to_f32())),
            _ => None,
        }
    }
    #[getter]
    fn text_align_mode(&self) -> Option<u32> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetTextAlign {
                text_align_mode, ..
            } => Some(*text_align_mode),
            _ => None,
        }
    }
    #[getter]
    fn version(&self) -> Option<u16> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::CreatePalette { version, .. } => Some(*version),
            _ => None,
        }
    }
    #[getter]
    fn width(&self) -> Option<PyPoint> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::CreatePen { width, .. } => Some(PyPoint::from_core(width)),
            _ => None,
        }
    }
    #[getter]
    fn xform(&self) -> Option<PyXForm> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetWorldTransform { xform, .. } | R::ModifyWorldTransform { xform, .. } => {
                Some(PyXForm::from_core(xform))
            }
            _ => None,
        }
    }

    /// The `start` field: a palette entry index (`int`) or a `Point`.
    #[getter]
    fn start<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::SetPaletteEntries { start, .. } => Ok(Some(start.into_pyobject(py)?.into_any())),
            R::ExtFloodFill { start, .. }
            | R::Arc { start, .. }
            | R::ArcTo { start, .. }
            | R::Chord { start, .. }
            | R::Pie { start, .. } => Ok(Some(
                Py::new(py, PyPoint::from_core(start))?
                    .into_bound(py)
                    .into_any(),
            )),
            _ => Ok(None),
        }
    }

    /// The `points` field: `Point` values or `Point16` values by record kind.
    #[getter]
    fn points<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::PolyBezier { points, .. }
            | R::Polygon { points, .. }
            | R::PolyBezierTo { points, .. }
            | R::PolylineTo { points, .. }
            | R::Polyline { points, .. }
            | R::PolyPolyline { points, .. }
            | R::PolyPolygon { points, .. }
            | R::PolyDraw { points, .. } => Ok(Some(
                PyList::new(py, points.iter().map(PyPoint::from_core))?.into_any(),
            )),
            R::PolyBezier16 { points, .. }
            | R::Polygon16 { points, .. }
            | R::Polyline16 { points, .. }
            | R::PolyBezierTo16 { points, .. }
            | R::PolylineTo16 { points, .. }
            | R::PolyPolyline16 { points, .. }
            | R::PolyPolygon16 { points, .. }
            | R::PolyDraw16 { points, .. } => Ok(Some(
                PyList::new(py, points.iter().map(PyPoint16::from_core))?.into_any(),
            )),
            _ => Ok(None),
        }
    }

    /// The region payload of the region record kinds.
    #[getter]
    fn region<'py>(&self, py: Python<'py>) -> PyResult<Option<PyRegionData>> {
        use ::eikogram_emf::RecordData as R;
        match &self.data {
            R::FillRgn { region, .. }
            | R::FrameRgn { region, .. }
            | R::InvertRgn { region, .. }
            | R::PaintRgn { region, .. } => Ok(Some(PyRegionData::from_core(py, region)?)),
            R::ExtSelectClipRgn {
                region: Some(region),
                ..
            } => Ok(Some(PyRegionData::from_core(py, region)?)),
            R::ExtSelectClipRgn { region: None, .. } => Ok(None),
            _ => Ok(None),
        }
    }

    /// The gradient payload of a gradient fill record.
    #[getter]
    fn gradient_fill(&self, py: Python<'_>) -> PyResult<Option<PyGradientFill>> {
        match &self.data {
            CoreRecordData::GradientFill(fill) => Ok(Some(PyGradientFill::from_core(py, fill)?)),
            _ => Ok(None),
        }
    }

    /// The bitmap payload of a bitmap record.
    #[getter]
    fn bitmap(&self, py: Python<'_>) -> PyResult<Option<PyBitmapRecord>> {
        match &self.data {
            CoreRecordData::Bitmap(bitmap) => Ok(Some(PyBitmapRecord::from_core(py, bitmap)?)),
            _ => Ok(None),
        }
    }

    /// The font payload of a create-font record.
    #[getter]
    fn font_record(&self, py: Python<'_>) -> PyResult<Option<PyFontRecord>> {
        match &self.data {
            CoreRecordData::CreateFontIndirectW(font) => {
                Ok(Some(PyFontRecord::from_core(py, font)?))
            }
            _ => Ok(None),
        }
    }

    /// The extended pen payload of an EMR_EXTCREATEPEN record.
    #[getter]
    fn ext_create_pen(&self, py: Python<'_>) -> PyResult<Option<PyExtCreatePen>> {
        match &self.data {
            CoreRecordData::ExtCreatePen(pen) => Ok(Some(PyExtCreatePen::from_core(py, pen)?)),
            _ => Ok(None),
        }
    }

    /// The text payload of EMR_EXTTEXTOUTA / EMR_EXTTEXTOUTW.
    #[getter]
    fn ext_text_out(&self, py: Python<'_>) -> PyResult<Option<PyExtTextOut>> {
        match &self.data {
            CoreRecordData::ExtTextOutA(text) => Ok(Some(PyExtTextOut::from_core(py, text)?)),
            CoreRecordData::ExtTextOutW(text) => Ok(Some(PyExtTextOut::from_core(py, text)?)),
            _ => Ok(None),
        }
    }

    /// The text payload of EMR_POLYTEXTOUTA / EMR_POLYTEXTOUTW.
    #[getter]
    fn poly_text_out(&self, py: Python<'_>) -> PyResult<Option<PyPolyTextOut>> {
        match &self.data {
            CoreRecordData::PolyTextOutA(text) => Ok(Some(PyPolyTextOut::from_core(py, text)?)),
            CoreRecordData::PolyTextOutW(text) => Ok(Some(PyPolyTextOut::from_core(py, text)?)),
            _ => Ok(None),
        }
    }

    /// The colour adjustment payload of an EMR_SETCOLORADJUSTMENT record.
    #[getter]
    fn color_adjustment(&self) -> Option<PyColorAdjustment> {
        match &self.data {
            CoreRecordData::SetColorAdjustment(adjustment) => {
                Some(PyColorAdjustment::from_core(adjustment))
            }
            _ => None,
        }
    }

    /// The EOF payload of an EMR_EOF record.
    #[getter]
    fn eof(&self) -> Option<PyEofRecord> {
        match &self.data {
            CoreRecordData::Eof(eof) => Some(PyEofRecord::from_core(eof)),
            _ => None,
        }
    }

    fn __repr__(&self) -> String {
        format!("RecordData(kind={:?})", self.kind())
    }
}
