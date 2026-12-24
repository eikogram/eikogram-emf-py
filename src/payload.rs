//! Typed record payload classes: regions, gradients, extended pens, text
//! output and palette structures.
//!
//! Value classes hold their class-typed fields as live Python object handles
//! (`Py<...>`), so `payload.bounds.left = 5` updates the object you edited.
//! Collection fields return fresh lists; assign a new list to change them.

use pyo3::prelude::*;
use pyo3::PyClass;

use ::eikogram_emf as emf;

use crate::values::{PyColorRef, PyPoint, PyRect};

/// Coerce an `Option<Py<T>>` constructor argument, allocating a default.
pub(crate) fn or_default<T>(py: Python<'_>, value: Option<Py<T>>) -> PyResult<Py<T>>
where
    T: PyClass + Default + Send,
    pyo3::pyclass_init::PyClassInitializer<T>: From<T>,
{
    match value {
        Some(value) => Ok(value),
        None => Py::new(py, T::default()),
    }
}

/// Convert a `Vec<u32>`-style Python argument (sequence of ints) to wire values.
pub(crate) fn py_value_error(message: impl Into<String>) -> PyErr {
    crate::EmfError::new_err(message.into())
}

// --------------------------------------------------------------------------
// RegionData
// --------------------------------------------------------------------------

/// Region rectangles and their original metadata.
#[pyclass(name = "RegionData", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyRegionData {
    #[pyo3(get, set)]
    pub region_type: u32,
    #[pyo3(get, set)]
    pub bounds: Py<PyRect>,
    #[pyo3(get, set)]
    pub rectangles: Vec<Py<PyRect>>,
    #[pyo3(get, set)]
    pub trailing_bytes: Vec<u8>,
}

impl PyRegionData {
    pub fn from_core(py: Python<'_>, region: &emf::RegionData) -> PyResult<Self> {
        Ok(Self {
            region_type: region.region_type,
            bounds: Py::new(py, PyRect::from_core(&region.bounds))?,
            rectangles: region
                .rectangles
                .iter()
                .map(|rect| Py::new(py, PyRect::from_core(rect)))
                .collect::<PyResult<Vec<_>>>()?,
            trailing_bytes: region.trailing_bytes.clone(),
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::RegionData {
        emf::RegionData {
            region_type: self.region_type,
            bounds: self.bounds.borrow(py).to_core(),
            rectangles: self
                .rectangles
                .iter()
                .map(|rect| rect.borrow(py).to_core())
                .collect(),
            trailing_bytes: self.trailing_bytes.clone(),
        }
    }
}

#[pymethods]
impl PyRegionData {
    #[new]
    #[pyo3(signature = (region_type = 0, bounds = None, rectangles = None, trailing_bytes = None))]
    fn new(
        py: Python<'_>,
        region_type: u32,
        bounds: Option<Py<PyRect>>,
        rectangles: Option<Vec<Py<PyRect>>>,
        trailing_bytes: Option<Vec<u8>>,
    ) -> PyResult<Self> {
        Ok(Self {
            region_type,
            bounds: or_default(py, bounds)?,
            rectangles: rectangles.unwrap_or_default(),
            trailing_bytes: trailing_bytes.unwrap_or_default(),
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyRegionData>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        format!(
            "RegionData(region_type={}, rectangles={})",
            self.region_type,
            self.rectangles.len()
        )
    }
}

// --------------------------------------------------------------------------
// GradientFill, GradientMesh, TriVertex
// --------------------------------------------------------------------------

/// One gradient vertex: position and 16-bit colour channels.
#[pyclass(name = "TriVertex", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyTriVertex {
    #[pyo3(get, set)]
    pub position: Py<PyPoint>,
    #[pyo3(get, set)]
    pub red: u16,
    #[pyo3(get, set)]
    pub green: u16,
    #[pyo3(get, set)]
    pub blue: u16,
    #[pyo3(get, set)]
    pub alpha: u16,
}

impl PyTriVertex {
    pub fn from_core(py: Python<'_>, vertex: &emf::TriVertex) -> PyResult<Self> {
        Ok(Self {
            position: Py::new(py, PyPoint::from_core(&vertex.position))?,
            red: vertex.red,
            green: vertex.green,
            blue: vertex.blue,
            alpha: vertex.alpha,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::TriVertex {
        emf::TriVertex {
            position: self.position.borrow(py).to_core(),
            red: self.red,
            green: self.green,
            blue: self.blue,
            alpha: self.alpha,
        }
    }
}

#[pymethods]
impl PyTriVertex {
    #[new]
    #[pyo3(signature = (position = None, red = 0, green = 0, blue = 0, alpha = 0))]
    fn new(
        py: Python<'_>,
        position: Option<Py<PyPoint>>,
        red: u16,
        green: u16,
        blue: u16,
        alpha: u16,
    ) -> PyResult<Self> {
        Ok(Self {
            position: or_default(py, position)?,
            red,
            green,
            blue,
            alpha,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyTriVertex>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        let position = self.position.borrow(py);
        format!(
            "TriVertex(position=Point(x={}, y={}), red={}, green={}, blue={}, alpha={})",
            position.x, position.y, self.red, self.green, self.blue, self.alpha
        )
    }
}

/// The gradient mesh: rectangles (with indices into `GradientFill.vertices`)
/// or triangles.
///
/// Built with `GradientMesh("rectangles", vertical=..., rectangles=[(i, j), ...],
/// padding=[...])` or `GradientMesh("triangles", triangles=[(i, j, k), ...])`.
#[pyclass(name = "GradientMesh", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyGradientMesh {
    kind: u8,
    vertical: bool,
    rectangles: Vec<(u32, u32)>,
    triangles: Vec<(u32, u32, u32)>,
    padding: Vec<u32>,
}

impl PyGradientMesh {
    pub fn from_core(mesh: &emf::GradientMesh) -> Self {
        match mesh {
            emf::GradientMesh::Rectangles {
                vertical,
                rectangles,
                padding,
            } => Self {
                kind: 0,
                vertical: *vertical,
                rectangles: rectangles.iter().map(|pair| (pair[0], pair[1])).collect(),
                triangles: Vec::new(),
                padding: padding.clone(),
            },
            emf::GradientMesh::Triangles(triangles) => Self {
                kind: 1,
                vertical: false,
                rectangles: Vec::new(),
                triangles: triangles
                    .iter()
                    .map(|triple| (triple[0], triple[1], triple[2]))
                    .collect(),
                padding: Vec::new(),
            },
        }
    }

    pub fn to_core(&self) -> emf::GradientMesh {
        if self.kind == 0 {
            emf::GradientMesh::Rectangles {
                vertical: self.vertical,
                rectangles: self.rectangles.iter().map(|(a, b)| [*a, *b]).collect(),
                padding: self.padding.clone(),
            }
        } else {
            emf::GradientMesh::Triangles(
                self.triangles
                    .iter()
                    .map(|(a, b, c)| [*a, *b, *c])
                    .collect(),
            )
        }
    }
}

#[pymethods]
impl PyGradientMesh {
    #[new]
    #[pyo3(signature = (kind, vertical = None, rectangles = None, triangles = None, padding = None))]
    fn new(
        kind: &str,
        vertical: Option<bool>,
        rectangles: Option<Vec<(u32, u32)>>,
        triangles: Option<Vec<(u32, u32, u32)>>,
        padding: Option<Vec<u32>>,
    ) -> PyResult<Self> {
        match kind {
            "rectangles" => {
                if triangles.is_some() {
                    return Err(py_value_error(
                        "GradientMesh(kind='rectangles') takes vertical, rectangles and padding; got triangles",
                    ));
                }
                Ok(Self {
                    kind: 0,
                    vertical: vertical.unwrap_or(false),
                    rectangles: rectangles.unwrap_or_default(),
                    triangles: Vec::new(),
                    padding: padding.unwrap_or_default(),
                })
            }
            "triangles" => {
                if vertical.is_some() || rectangles.is_some() || padding.is_some() {
                    return Err(py_value_error(
                        "GradientMesh(kind='triangles') takes triangles only",
                    ));
                }
                let triangles = triangles.ok_or_else(|| {
                    py_value_error("GradientMesh(kind='triangles') requires the triangles argument")
                })?;
                Ok(Self {
                    kind: 1,
                    vertical: false,
                    rectangles: Vec::new(),
                    triangles,
                    padding: Vec::new(),
                })
            }
            other => Err(py_value_error(format!(
                "unknown gradient mesh kind {other:?} (expected 'rectangles' or 'triangles')"
            ))),
        }
    }

    /// `"rectangles"` or `"triangles"`.
    #[getter]
    fn kind(&self) -> &'static str {
        if self.kind == 0 {
            "rectangles"
        } else {
            "triangles"
        }
    }

    /// Whether the rectangle mesh is vertical (`None` for a triangle mesh).
    #[getter]
    fn vertical(&self) -> Option<bool> {
        (self.kind == 0).then_some(self.vertical)
    }

    /// Rectangle vertex index pairs (`None` for a triangle mesh).
    #[getter]
    fn rectangles(&self) -> Option<Vec<(u32, u32)>> {
        (self.kind == 0).then(|| self.rectangles.clone())
    }

    /// Triangle vertex index triples (`None` for a rectangle mesh).
    #[getter]
    fn triangles(&self) -> Option<Vec<(u32, u32, u32)>> {
        (self.kind == 1).then(|| self.triangles.clone())
    }

    /// Wire padding words after the rectangle indices (`None` for a triangle mesh).
    #[getter]
    fn padding(&self) -> Option<Vec<u32>> {
        (self.kind == 0).then(|| self.padding.clone())
    }

    fn __repr__(&self) -> String {
        if self.kind == 0 {
            format!(
                "GradientMesh(kind='rectangles', vertical={}, rectangles={})",
                self.vertical,
                self.rectangles.len()
            )
        } else {
            format!(
                "GradientMesh(kind='triangles', triangles={})",
                self.triangles.len()
            )
        }
    }
}

/// EMR_GRADIENTFILL: vertices (positions and colours) and the mesh that
/// indexes them.
#[pyclass(name = "GradientFill", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyGradientFill {
    #[pyo3(get, set)]
    pub bounds: Py<PyRect>,
    #[pyo3(get, set)]
    pub vertices: Vec<Py<PyTriVertex>>,
    #[pyo3(get, set)]
    pub mesh: Py<PyGradientMesh>,
}

impl PyGradientFill {
    pub fn from_core(py: Python<'_>, fill: &emf::GradientFill) -> PyResult<Self> {
        Ok(Self {
            bounds: Py::new(py, PyRect::from_core(&fill.bounds))?,
            vertices: fill
                .vertices
                .iter()
                .map(|vertex| Py::new(py, PyTriVertex::from_core(py, vertex)?))
                .collect::<PyResult<Vec<_>>>()?,
            mesh: Py::new(py, PyGradientMesh::from_core(&fill.mesh))?,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::GradientFill {
        emf::GradientFill {
            bounds: self.bounds.borrow(py).to_core(),
            vertices: self
                .vertices
                .iter()
                .map(|vertex| vertex.borrow(py).to_core(py))
                .collect(),
            mesh: self.mesh.borrow(py).to_core(),
        }
    }
}

#[pymethods]
impl PyGradientFill {
    #[new]
    #[pyo3(signature = (bounds = None, vertices = None, mesh = None))]
    fn new(
        py: Python<'_>,
        bounds: Option<Py<PyRect>>,
        vertices: Option<Vec<Py<PyTriVertex>>>,
        mesh: Option<Py<PyGradientMesh>>,
    ) -> PyResult<Self> {
        let mesh = match mesh {
            Some(mesh) => mesh,
            None => Py::new(
                py,
                PyGradientMesh {
                    kind: 0,
                    vertical: false,
                    rectangles: Vec::new(),
                    triangles: Vec::new(),
                    padding: Vec::new(),
                },
            )?,
        };
        Ok(Self {
            bounds: or_default(py, bounds)?,
            vertices: vertices.unwrap_or_default(),
            mesh,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyGradientFill>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        format!(
            "GradientFill(vertices={}, mesh_kind={:?})",
            self.vertices.len(),
            self.mesh.borrow(py).kind()
        )
    }
}

// --------------------------------------------------------------------------
// ExtCreatePen
// --------------------------------------------------------------------------

/// EMR_EXTCREATEPEN: an extended logical pen.
#[pyclass(name = "ExtCreatePen", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyExtCreatePen {
    #[pyo3(get, set)]
    pub ih_pen: u32,
    #[pyo3(get, set)]
    pub pen_style: u32,
    #[pyo3(get, set)]
    pub width: u32,
    #[pyo3(get, set)]
    pub brush_style: u32,
    #[pyo3(get, set)]
    pub color: Py<PyColorRef>,
    #[pyo3(get, set)]
    pub brush_hatch: u32,
    #[pyo3(get, set)]
    pub style_entries: Vec<u32>,
    #[pyo3(get, set)]
    pub bitmap_info: Option<Vec<u8>>,
    #[pyo3(get, set)]
    pub bitmap_bits: Option<Vec<u8>>,
    #[pyo3(get, set)]
    pub info_padding: Vec<u8>,
    #[pyo3(get, set)]
    pub bits_padding: Vec<u8>,
    #[pyo3(get, set)]
    pub bits_first: bool,
}

impl PyExtCreatePen {
    pub fn from_core(py: Python<'_>, pen: &emf::ExtCreatePen) -> PyResult<Self> {
        Ok(Self {
            ih_pen: pen.ih_pen,
            pen_style: pen.pen_style,
            width: pen.width,
            brush_style: pen.brush_style,
            color: Py::new(py, PyColorRef::from_core(&pen.color))?,
            brush_hatch: pen.brush_hatch,
            style_entries: pen.style_entries.clone(),
            bitmap_info: pen.bitmap_info.clone(),
            bitmap_bits: pen.bitmap_bits.clone(),
            info_padding: pen.info_padding.clone(),
            bits_padding: pen.bits_padding.clone(),
            bits_first: pen.bits_first,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::ExtCreatePen {
        emf::ExtCreatePen {
            ih_pen: self.ih_pen,
            pen_style: self.pen_style,
            width: self.width,
            brush_style: self.brush_style,
            color: self.color.borrow(py).to_core(),
            brush_hatch: self.brush_hatch,
            style_entries: self.style_entries.clone(),
            bitmap_info: self.bitmap_info.clone(),
            bitmap_bits: self.bitmap_bits.clone(),
            info_padding: self.info_padding.clone(),
            bits_padding: self.bits_padding.clone(),
            bits_first: self.bits_first,
        }
    }
}

#[pymethods]
impl PyExtCreatePen {
    #[new]
    #[pyo3(signature = (
        ih_pen = 0,
        pen_style = 0,
        width = 0,
        brush_style = 0,
        color = None,
        brush_hatch = 0,
        style_entries = None,
        bitmap_info = None,
        bitmap_bits = None,
        info_padding = None,
        bits_padding = None,
        bits_first = false,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python<'_>,
        ih_pen: u32,
        pen_style: u32,
        width: u32,
        brush_style: u32,
        color: Option<Py<PyColorRef>>,
        brush_hatch: u32,
        style_entries: Option<Vec<u32>>,
        bitmap_info: Option<Vec<u8>>,
        bitmap_bits: Option<Vec<u8>>,
        info_padding: Option<Vec<u8>>,
        bits_padding: Option<Vec<u8>>,
        bits_first: bool,
    ) -> PyResult<Self> {
        Ok(Self {
            ih_pen,
            pen_style,
            width,
            brush_style,
            color: or_default(py, color)?,
            brush_hatch,
            style_entries: style_entries.unwrap_or_default(),
            bitmap_info,
            bitmap_bits,
            info_padding: info_padding.unwrap_or_default(),
            bits_padding: bits_padding.unwrap_or_default(),
            bits_first,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyExtCreatePen>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        format!(
            "ExtCreatePen(ih_pen={}, pen_style={}, width={}, style_entries={})",
            self.ih_pen,
            self.pen_style,
            self.width,
            self.style_entries.len()
        )
    }
}

// --------------------------------------------------------------------------
// ExtTextOut
// --------------------------------------------------------------------------

/// EMR_EXTTEXTOUTA / EMR_EXTTEXTOUTW: one extended text record.
///
/// `text` holds the wire text units: bytes (0..=255) for the A record and
/// UTF-16 code units (0..=65535) for the W record. The constructor accepts a
/// sequence of integers, `bytes`, or a `str` (encoded as UTF-16 code units).
#[pyclass(name = "ExtTextOut", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyExtTextOut {
    #[pyo3(get, set)]
    pub bounds: Py<PyRect>,
    #[pyo3(get, set)]
    pub graphics_mode: u32,
    #[pyo3(get, set)]
    pub ex_scale: f64,
    #[pyo3(get, set)]
    pub ey_scale: f64,
    #[pyo3(get, set)]
    pub reference: Py<PyPoint>,
    #[pyo3(get, set)]
    pub options: u32,
    #[pyo3(get, set)]
    pub rectangle: Option<Py<PyRect>>,
    #[pyo3(get, set)]
    pub text: Vec<u32>,
    #[pyo3(get, set)]
    pub dx: Option<Vec<u32>>,
    #[pyo3(get, set)]
    pub string_padding: Vec<u8>,
    #[pyo3(get, set)]
    pub dx_padding: Vec<u8>,
    #[pyo3(get, set)]
    pub dx_first: bool,
    #[pyo3(get, set)]
    pub string_present: bool,
}

impl PyExtTextOut {
    pub fn from_core<T: Copy + Into<u32>>(
        py: Python<'_>,
        text: &emf::ExtTextOut<T>,
    ) -> PyResult<Self> {
        Ok(Self {
            bounds: Py::new(py, PyRect::from_core(&text.bounds))?,
            graphics_mode: text.graphics_mode,
            ex_scale: f64::from(text.ex_scale.to_f32()),
            ey_scale: f64::from(text.ey_scale.to_f32()),
            reference: Py::new(py, PyPoint::from_core(&text.reference))?,
            options: text.options,
            rectangle: match &text.rectangle {
                Some(rect) => Some(Py::new(py, PyRect::from_core(rect))?),
                None => None,
            },
            text: text.text.iter().map(|unit| (*unit).into()).collect(),
            dx: text.dx.clone(),
            string_padding: text.string_padding.clone(),
            dx_padding: text.dx_padding.clone(),
            dx_first: text.dx_first,
            string_present: text.string_present,
        })
    }

    pub fn to_core<T: TryFrom<u32>>(&self, py: Python<'_>) -> PyResult<emf::ExtTextOut<T>>
    where
        <T as TryFrom<u32>>::Error: std::fmt::Display,
    {
        Ok(emf::ExtTextOut {
            bounds: self.bounds.borrow(py).to_core(),
            graphics_mode: self.graphics_mode,
            ex_scale: emf::Float32::from_f32(self.ex_scale as f32),
            ey_scale: emf::Float32::from_f32(self.ey_scale as f32),
            reference: self.reference.borrow(py).to_core(),
            options: self.options,
            rectangle: self
                .rectangle
                .as_ref()
                .map(|rect| rect.borrow(py).to_core()),
            text: self
                .text
                .iter()
                .map(|unit| {
                    T::try_from(*unit).map_err(|error| {
                        py_value_error(format!("invalid text unit {unit}: {error}"))
                    })
                })
                .collect::<PyResult<Vec<T>>>()?,
            dx: self.dx.clone(),
            string_padding: self.string_padding.clone(),
            dx_padding: self.dx_padding.clone(),
            dx_first: self.dx_first,
            string_present: self.string_present,
        })
    }
}

#[pymethods]
impl PyExtTextOut {
    #[new]
    #[pyo3(signature = (
        bounds = None,
        graphics_mode = 0,
        ex_scale = 0.0,
        ey_scale = 0.0,
        reference = None,
        options = 0,
        rectangle = None,
        text = None,
        dx = None,
        string_padding = None,
        dx_padding = None,
        dx_first = false,
        string_present = false,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python<'_>,
        bounds: Option<Py<PyRect>>,
        graphics_mode: u32,
        ex_scale: f64,
        ey_scale: f64,
        reference: Option<Py<PyPoint>>,
        options: u32,
        rectangle: Option<Py<PyRect>>,
        text: Option<&Bound<'_, PyAny>>,
        dx: Option<Vec<u32>>,
        string_padding: Option<Vec<u8>>,
        dx_padding: Option<Vec<u8>>,
        dx_first: bool,
        string_present: bool,
    ) -> PyResult<Self> {
        Ok(Self {
            bounds: or_default(py, bounds)?,
            graphics_mode,
            ex_scale,
            ey_scale,
            reference: or_default(py, reference)?,
            options,
            rectangle,
            text: match text {
                Some(value) => crate::text_units(value)?,
                None => Vec::new(),
            },
            dx,
            string_padding: string_padding.unwrap_or_default(),
            dx_padding: dx_padding.unwrap_or_default(),
            dx_first,
            string_present,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyExtTextOut>>() else {
            return Ok(false);
        };
        Ok(
            self.to_core::<u16>(py).ok() == other.to_core::<u16>(py).ok()
                && self.bounds.borrow(py).to_core() == other.bounds.borrow(py).to_core()
                && self.text == other.text
                && self.dx == other.dx
                && self.options == other.options
                && self.graphics_mode == other.graphics_mode
                && self.ex_scale == other.ex_scale
                && self.ey_scale == other.ey_scale
                && self.reference.borrow(py).to_core() == other.reference.borrow(py).to_core()
                && self.rectangle.as_ref().map(|r| r.borrow(py).to_core())
                    == other.rectangle.as_ref().map(|r| r.borrow(py).to_core())
                && self.string_padding == other.string_padding
                && self.dx_padding == other.dx_padding
                && self.dx_first == other.dx_first
                && self.string_present == other.string_present,
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "ExtTextOut(graphics_mode={}, options={}, text_units={})",
            self.graphics_mode,
            self.options,
            self.text.len()
        )
    }
}

// --------------------------------------------------------------------------
// PolyTextOut and PolyTextEntry
// --------------------------------------------------------------------------

/// One EMRTEXT descriptor of a PolyTextOut record.
#[pyclass(name = "PolyTextEntry", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyPolyTextEntry {
    #[pyo3(get, set)]
    pub reference: Py<PyPoint>,
    #[pyo3(get, set)]
    pub options: u32,
    #[pyo3(get, set)]
    pub rectangle: Option<Py<PyRect>>,
    #[pyo3(get, set)]
    pub text: Vec<u32>,
    #[pyo3(get, set)]
    pub dx: Option<Vec<u32>>,
    #[pyo3(get, set)]
    pub string_present: bool,
    #[pyo3(get, set)]
    pub string_padding: Vec<u8>,
    #[pyo3(get, set)]
    pub dx_padding: Vec<u8>,
    #[pyo3(get, set)]
    pub dx_first: bool,
}

impl PyPolyTextEntry {
    pub fn from_core<T: Copy + Into<u32>>(
        py: Python<'_>,
        entry: &emf::PolyTextEntry<T>,
    ) -> PyResult<Self> {
        Ok(Self {
            reference: Py::new(py, PyPoint::from_core(&entry.reference))?,
            options: entry.options,
            rectangle: match &entry.rectangle {
                Some(rect) => Some(Py::new(py, PyRect::from_core(rect))?),
                None => None,
            },
            text: entry.text.iter().map(|unit| (*unit).into()).collect(),
            dx: entry.dx.clone(),
            string_present: entry.string_present,
            string_padding: entry.string_padding.clone(),
            dx_padding: entry.dx_padding.clone(),
            dx_first: entry.dx_first,
        })
    }

    pub fn to_core<T: TryFrom<u32>>(&self, py: Python<'_>) -> PyResult<emf::PolyTextEntry<T>>
    where
        <T as TryFrom<u32>>::Error: std::fmt::Display,
    {
        Ok(emf::PolyTextEntry {
            reference: self.reference.borrow(py).to_core(),
            options: self.options,
            rectangle: self
                .rectangle
                .as_ref()
                .map(|rect| rect.borrow(py).to_core()),
            text: self
                .text
                .iter()
                .map(|unit| {
                    T::try_from(*unit).map_err(|error| {
                        py_value_error(format!("invalid text unit {unit}: {error}"))
                    })
                })
                .collect::<PyResult<Vec<T>>>()?,
            dx: self.dx.clone(),
            string_present: self.string_present,
            string_padding: self.string_padding.clone(),
            dx_padding: self.dx_padding.clone(),
            dx_first: self.dx_first,
        })
    }
}

#[pymethods]
impl PyPolyTextEntry {
    #[new]
    #[pyo3(signature = (
        reference = None,
        options = 0,
        rectangle = None,
        text = None,
        dx = None,
        string_present = false,
        string_padding = None,
        dx_padding = None,
        dx_first = false,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python<'_>,
        reference: Option<Py<PyPoint>>,
        options: u32,
        rectangle: Option<Py<PyRect>>,
        text: Option<&Bound<'_, PyAny>>,
        dx: Option<Vec<u32>>,
        string_present: bool,
        string_padding: Option<Vec<u8>>,
        dx_padding: Option<Vec<u8>>,
        dx_first: bool,
    ) -> PyResult<Self> {
        Ok(Self {
            reference: or_default(py, reference)?,
            options,
            rectangle,
            text: match text {
                Some(value) => crate::text_units(value)?,
                None => Vec::new(),
            },
            dx,
            string_present,
            string_padding: string_padding.unwrap_or_default(),
            dx_padding: dx_padding.unwrap_or_default(),
            dx_first,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyPolyTextEntry>>() else {
            return Ok(false);
        };
        Ok(
            self.reference.borrow(py).to_core() == other.reference.borrow(py).to_core()
                && self.options == other.options
                && self.rectangle.as_ref().map(|r| r.borrow(py).to_core())
                    == other.rectangle.as_ref().map(|r| r.borrow(py).to_core())
                && self.text == other.text
                && self.dx == other.dx
                && self.string_present == other.string_present
                && self.string_padding == other.string_padding
                && self.dx_padding == other.dx_padding
                && self.dx_first == other.dx_first,
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "PolyTextEntry(options={}, text_units={})",
            self.options,
            self.text.len()
        )
    }
}

/// EMR_POLYTEXTOUTA / EMR_POLYTEXTOUTW: several text runs in one record.
#[pyclass(name = "PolyTextOut", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyPolyTextOut {
    #[pyo3(get, set)]
    pub bounds: Py<PyRect>,
    #[pyo3(get, set)]
    pub graphics_mode: u32,
    #[pyo3(get, set)]
    pub ex_scale: f64,
    #[pyo3(get, set)]
    pub ey_scale: f64,
    #[pyo3(get, set)]
    pub entries: Vec<Py<PyPolyTextEntry>>,
}

impl PyPolyTextOut {
    pub fn from_core<T: Copy + Into<u32>>(
        py: Python<'_>,
        text: &emf::PolyTextOut<T>,
    ) -> PyResult<Self> {
        Ok(Self {
            bounds: Py::new(py, PyRect::from_core(&text.bounds))?,
            graphics_mode: text.graphics_mode,
            ex_scale: f64::from(text.ex_scale.to_f32()),
            ey_scale: f64::from(text.ey_scale.to_f32()),
            entries: text
                .entries
                .iter()
                .map(|entry| Py::new(py, PyPolyTextEntry::from_core(py, entry)?))
                .collect::<PyResult<Vec<_>>>()?,
        })
    }

    pub fn to_core<T: TryFrom<u32>>(&self, py: Python<'_>) -> PyResult<emf::PolyTextOut<T>>
    where
        <T as TryFrom<u32>>::Error: std::fmt::Display,
    {
        Ok(emf::PolyTextOut {
            bounds: self.bounds.borrow(py).to_core(),
            graphics_mode: self.graphics_mode,
            ex_scale: emf::Float32::from_f32(self.ex_scale as f32),
            ey_scale: emf::Float32::from_f32(self.ey_scale as f32),
            entries: self
                .entries
                .iter()
                .map(|entry| entry.borrow(py).to_core(py))
                .collect::<PyResult<Vec<_>>>()?,
        })
    }
}

#[pymethods]
impl PyPolyTextOut {
    #[new]
    #[pyo3(signature = (bounds = None, graphics_mode = 0, ex_scale = 0.0, ey_scale = 0.0, entries = None))]
    fn new(
        py: Python<'_>,
        bounds: Option<Py<PyRect>>,
        graphics_mode: u32,
        ex_scale: f64,
        ey_scale: f64,
        entries: Option<Vec<Py<PyPolyTextEntry>>>,
    ) -> PyResult<Self> {
        Ok(Self {
            bounds: or_default(py, bounds)?,
            graphics_mode,
            ex_scale,
            ey_scale,
            entries: entries.unwrap_or_default(),
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyPolyTextOut>>() else {
            return Ok(false);
        };
        Ok(
            self.bounds.borrow(py).to_core() == other.bounds.borrow(py).to_core()
                && self.graphics_mode == other.graphics_mode
                && self.ex_scale == other.ex_scale
                && self.ey_scale == other.ey_scale
                && self.entries.len() == other.entries.len()
                && self.entries.iter().zip(other.entries.iter()).all(|(a, b)| {
                    a.borrow(py).to_core::<u16>(py).ok() == b.borrow(py).to_core::<u16>(py).ok()
                }),
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "PolyTextOut(graphics_mode={}, entries={})",
            self.graphics_mode,
            self.entries.len()
        )
    }
}
