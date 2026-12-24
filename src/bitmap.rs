//! Typed bitmap record payload classes (EMR_BITBLT and friends).

use pyo3::prelude::*;
use pyo3::types::PyDict;

use ::eikogram_emf as emf;

use crate::fields::Fields;
use crate::payload::{or_default, py_value_error};
use crate::values::{PyColorRef, PyPoint, PyRect, PyXForm};

fn buffer_kind_name(kind: emf::BitmapBufferKind) -> &'static str {
    match kind {
        emf::BitmapBufferKind::SourceInfo => "source_info",
        emf::BitmapBufferKind::SourceBits => "source_bits",
        emf::BitmapBufferKind::MaskInfo => "mask_info",
        emf::BitmapBufferKind::MaskBits => "mask_bits",
    }
}

fn parse_buffer_kind(name: &str) -> Option<emf::BitmapBufferKind> {
    match name {
        "source_info" => Some(emf::BitmapBufferKind::SourceInfo),
        "source_bits" => Some(emf::BitmapBufferKind::SourceBits),
        "mask_info" => Some(emf::BitmapBufferKind::MaskInfo),
        "mask_bits" => Some(emf::BitmapBufferKind::MaskBits),
        _ => None,
    }
}

fn parse_order(value: &Bound<'_, PyAny>) -> PyResult<[emf::BitmapBufferKind; 4]> {
    let names: Vec<String> = value.extract()?;
    if names.len() != 4 {
        return Err(py_value_error(format!(
            "buffer order must have four entries, got {}",
            names.len()
        )));
    }
    let mut order = [
        emf::BitmapBufferKind::SourceInfo,
        emf::BitmapBufferKind::SourceBits,
        emf::BitmapBufferKind::MaskInfo,
        emf::BitmapBufferKind::MaskBits,
    ];
    for (index, name) in names.iter().enumerate() {
        let Some(kind) = parse_buffer_kind(name) else {
            return Err(py_value_error(format!(
                "unknown bitmap buffer kind {name:?} (expected 'source_info', 'source_bits', 'mask_info' or 'mask_bits')"
            )));
        };
        if order[..index].contains(&kind) {
            return Err(py_value_error(format!(
                "duplicate bitmap buffer kind {name:?} in order"
            )));
        }
        order[index] = kind;
    }
    Ok(order)
}

/// One bitmap buffer: its bytes and the ignored padding before them.
#[pyclass(name = "BitmapBuffer", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PyBitmapBuffer {
    #[pyo3(get, set)]
    pub data: Vec<u8>,
    #[pyo3(get, set)]
    pub padding: Vec<u8>,
}

impl PyBitmapBuffer {
    pub fn from_core(buffer: &emf::BitmapBuffer) -> Self {
        Self {
            data: buffer.data.clone(),
            padding: buffer.padding.clone(),
        }
    }

    pub fn to_core(&self) -> emf::BitmapBuffer {
        emf::BitmapBuffer {
            data: self.data.clone(),
            padding: self.padding.clone(),
        }
    }
}

#[pymethods]
impl PyBitmapBuffer {
    #[new]
    #[pyo3(signature = (data = None, padding = None))]
    fn new(data: Option<Vec<u8>>, padding: Option<Vec<u8>>) -> Self {
        Self {
            data: data.unwrap_or_default(),
            padding: padding.unwrap_or_default(),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "BitmapBuffer(data={} bytes, padding={} bytes)",
            self.data.len(),
            self.padding.len()
        )
    }
}

/// The four optional bitmap buffers and their wire order.
#[pyclass(name = "BitmapBuffers", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyBitmapBuffers {
    #[pyo3(get, set)]
    pub source_info: Option<Py<PyBitmapBuffer>>,
    #[pyo3(get, set)]
    pub source_bits: Option<Py<PyBitmapBuffer>>,
    #[pyo3(get, set)]
    pub mask_info: Option<Py<PyBitmapBuffer>>,
    #[pyo3(get, set)]
    pub mask_bits: Option<Py<PyBitmapBuffer>>,
    pub order: [emf::BitmapBufferKind; 4],
}

impl Default for PyBitmapBuffers {
    fn default() -> Self {
        Self {
            source_info: None,
            source_bits: None,
            mask_info: None,
            mask_bits: None,
            order: [
                emf::BitmapBufferKind::SourceInfo,
                emf::BitmapBufferKind::SourceBits,
                emf::BitmapBufferKind::MaskInfo,
                emf::BitmapBufferKind::MaskBits,
            ],
        }
    }
}

impl PyBitmapBuffers {
    pub fn from_core(py: Python<'_>, buffers: &emf::BitmapBuffers) -> PyResult<Self> {
        fn convert(
            py: Python<'_>,
            buffer: &Option<emf::BitmapBuffer>,
        ) -> PyResult<Option<Py<PyBitmapBuffer>>> {
            match buffer {
                Some(buffer) => Ok(Some(Py::new(py, PyBitmapBuffer::from_core(buffer))?)),
                None => Ok(None),
            }
        }
        Ok(Self {
            source_info: convert(py, &buffers.source_info)?,
            source_bits: convert(py, &buffers.source_bits)?,
            mask_info: convert(py, &buffers.mask_info)?,
            mask_bits: convert(py, &buffers.mask_bits)?,
            order: buffers.order,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::BitmapBuffers {
        emf::BitmapBuffers {
            source_info: self.source_info.as_ref().map(|b| b.borrow(py).to_core()),
            source_bits: self.source_bits.as_ref().map(|b| b.borrow(py).to_core()),
            mask_info: self.mask_info.as_ref().map(|b| b.borrow(py).to_core()),
            mask_bits: self.mask_bits.as_ref().map(|b| b.borrow(py).to_core()),
            order: self.order,
        }
    }
}

#[pymethods]
impl PyBitmapBuffers {
    #[new]
    #[pyo3(signature = (source_info = None, source_bits = None, mask_info = None, mask_bits = None, order = None))]
    fn new(
        source_info: Option<Py<PyBitmapBuffer>>,
        source_bits: Option<Py<PyBitmapBuffer>>,
        mask_info: Option<Py<PyBitmapBuffer>>,
        mask_bits: Option<Py<PyBitmapBuffer>>,
        order: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let default = PyBitmapBuffers::default();
        Ok(Self {
            source_info,
            source_bits,
            mask_info,
            mask_bits,
            order: match order {
                Some(value) => parse_order(value)?,
                None => default.order,
            },
        })
    }

    /// The wire buffer order: a permutation of the four buffer kind names.
    #[getter]
    fn order(&self) -> Vec<&'static str> {
        self.order
            .iter()
            .map(|kind| buffer_kind_name(*kind))
            .collect()
    }

    #[setter]
    fn set_order(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.order = parse_order(value)?;
        Ok(())
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyBitmapBuffers>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        format!(
            "BitmapBuffers(source_info={}, source_bits={}, mask_info={}, mask_bits={})",
            self.source_info.is_some(),
            self.source_bits.is_some(),
            self.mask_info.is_some(),
            self.mask_bits.is_some()
        )
    }
}

/// Source placement and colour mapping of a bitmap transfer.
#[pyclass(name = "BitmapSource", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyBitmapSource {
    #[pyo3(get, set)]
    pub position: Py<PyPoint>,
    #[pyo3(get, set)]
    pub transform: Py<PyXForm>,
    #[pyo3(get, set)]
    pub background_color: Py<PyColorRef>,
    #[pyo3(get, set)]
    pub usage: u32,
}

impl PyBitmapSource {
    pub fn from_core(py: Python<'_>, source: &emf::BitmapSource) -> PyResult<Self> {
        Ok(Self {
            position: Py::new(py, PyPoint::from_core(&source.position))?,
            transform: Py::new(py, PyXForm::from_core(&source.transform))?,
            background_color: Py::new(py, PyColorRef::from_core(&source.background_color))?,
            usage: source.usage,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::BitmapSource {
        emf::BitmapSource {
            position: self.position.borrow(py).to_core(),
            transform: self.transform.borrow(py).to_core(),
            background_color: self.background_color.borrow(py).to_core(),
            usage: self.usage,
        }
    }
}

#[pymethods]
impl PyBitmapSource {
    #[new]
    #[pyo3(signature = (position = None, transform = None, background_color = None, usage = 0))]
    fn new(
        py: Python<'_>,
        position: Option<Py<PyPoint>>,
        transform: Option<Py<PyXForm>>,
        background_color: Option<Py<PyColorRef>>,
        usage: u32,
    ) -> PyResult<Self> {
        Ok(Self {
            position: or_default(py, position)?,
            transform: or_default(py, transform)?,
            background_color: or_default(py, background_color)?,
            usage,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyBitmapSource>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        format!("BitmapSource(usage={})", self.usage)
    }
}

/// The mask position of a mask-based bitmap transfer.
#[pyclass(name = "BitmapMask", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyBitmapMask {
    #[pyo3(get, set)]
    pub position: Py<PyPoint>,
    #[pyo3(get, set)]
    pub usage: u32,
}

impl PyBitmapMask {
    pub fn from_core(py: Python<'_>, mask: &emf::BitmapMask) -> PyResult<Self> {
        Ok(Self {
            position: Py::new(py, PyPoint::from_core(&mask.position))?,
            usage: mask.usage,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::BitmapMask {
        emf::BitmapMask {
            position: self.position.borrow(py).to_core(),
            usage: self.usage,
        }
    }
}

#[pymethods]
impl PyBitmapMask {
    #[new]
    #[pyo3(signature = (position = None, usage = 0))]
    fn new(py: Python<'_>, position: Option<Py<PyPoint>>, usage: u32) -> PyResult<Self> {
        Ok(Self {
            position: or_default(py, position)?,
            usage,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyBitmapMask>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        format!("BitmapMask(usage={})", self.usage)
    }
}

/// The common transfer header of the bitmap blit records.
#[pyclass(name = "BitmapTransfer", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyBitmapTransfer {
    #[pyo3(get, set)]
    pub bounds: Py<PyRect>,
    #[pyo3(get, set)]
    pub destination: Py<PyPoint>,
    #[pyo3(get, set)]
    pub destination_extent: Py<PyPoint>,
    #[pyo3(get, set)]
    pub source: Py<PyBitmapSource>,
    #[pyo3(get, set)]
    pub buffers: Py<PyBitmapBuffers>,
}

impl PyBitmapTransfer {
    pub fn from_core(py: Python<'_>, transfer: &emf::BitmapTransfer) -> PyResult<Self> {
        Ok(Self {
            bounds: Py::new(py, PyRect::from_core(&transfer.bounds))?,
            destination: Py::new(py, PyPoint::from_core(&transfer.destination))?,
            destination_extent: Py::new(py, PyPoint::from_core(&transfer.destination_extent))?,
            source: Py::new(py, PyBitmapSource::from_core(py, &transfer.source)?)?,
            buffers: Py::new(py, PyBitmapBuffers::from_core(py, &transfer.buffers)?)?,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::BitmapTransfer {
        emf::BitmapTransfer {
            bounds: self.bounds.borrow(py).to_core(),
            destination: self.destination.borrow(py).to_core(),
            destination_extent: self.destination_extent.borrow(py).to_core(),
            source: self.source.borrow(py).to_core(py),
            buffers: self.buffers.borrow(py).to_core(py),
        }
    }
}

#[pymethods]
impl PyBitmapTransfer {
    #[new]
    #[pyo3(signature = (bounds = None, destination = None, destination_extent = None, source = None, buffers = None))]
    fn new(
        py: Python<'_>,
        bounds: Option<Py<PyRect>>,
        destination: Option<Py<PyPoint>>,
        destination_extent: Option<Py<PyPoint>>,
        source: Option<Py<PyBitmapSource>>,
        buffers: Option<Py<PyBitmapBuffers>>,
    ) -> PyResult<Self> {
        let source = match source {
            Some(value) => value,
            None => Py::new(
                py,
                PyBitmapSource {
                    position: Py::new(py, PyPoint::default())?,
                    transform: Py::new(py, PyXForm::default())?,
                    background_color: Py::new(py, PyColorRef::default())?,
                    usage: 0,
                },
            )?,
        };
        Ok(Self {
            bounds: or_default(py, bounds)?,
            destination: or_default(py, destination)?,
            destination_extent: or_default(py, destination_extent)?,
            source,
            buffers: or_default(py, buffers)?,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyBitmapTransfer>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        "BitmapTransfer()".to_string()
    }
}

/// The transfer header of the DIB blit records.
#[pyclass(name = "DibTransfer", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyDibTransfer {
    #[pyo3(get, set)]
    pub bounds: Py<PyRect>,
    #[pyo3(get, set)]
    pub destination: Py<PyPoint>,
    #[pyo3(get, set)]
    pub source: Py<PyPoint>,
    #[pyo3(get, set)]
    pub source_extent: Py<PyPoint>,
    #[pyo3(get, set)]
    pub usage: u32,
    #[pyo3(get, set)]
    pub buffers: Py<PyBitmapBuffers>,
}

impl PyDibTransfer {
    pub fn from_core(py: Python<'_>, transfer: &emf::DibTransfer) -> PyResult<Self> {
        Ok(Self {
            bounds: Py::new(py, PyRect::from_core(&transfer.bounds))?,
            destination: Py::new(py, PyPoint::from_core(&transfer.destination))?,
            source: Py::new(py, PyPoint::from_core(&transfer.source))?,
            source_extent: Py::new(py, PyPoint::from_core(&transfer.source_extent))?,
            usage: transfer.usage,
            buffers: Py::new(py, PyBitmapBuffers::from_core(py, &transfer.buffers)?)?,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::DibTransfer {
        emf::DibTransfer {
            bounds: self.bounds.borrow(py).to_core(),
            destination: self.destination.borrow(py).to_core(),
            source: self.source.borrow(py).to_core(),
            source_extent: self.source_extent.borrow(py).to_core(),
            usage: self.usage,
            buffers: self.buffers.borrow(py).to_core(py),
        }
    }
}

#[pymethods]
impl PyDibTransfer {
    #[new]
    #[pyo3(signature = (bounds = None, destination = None, source = None, source_extent = None, usage = 0, buffers = None))]
    fn new(
        py: Python<'_>,
        bounds: Option<Py<PyRect>>,
        destination: Option<Py<PyPoint>>,
        source: Option<Py<PyPoint>>,
        source_extent: Option<Py<PyPoint>>,
        usage: u32,
        buffers: Option<Py<PyBitmapBuffers>>,
    ) -> PyResult<Self> {
        Ok(Self {
            bounds: or_default(py, bounds)?,
            destination: or_default(py, destination)?,
            source: or_default(py, source)?,
            source_extent: or_default(py, source_extent)?,
            usage,
            buffers: or_default(py, buffers)?,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyDibTransfer>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        format!("DibTransfer(usage={})", self.usage)
    }
}

/// The BLENDFUNCTION of an AlphaBlend record.
#[pyclass(name = "BlendFunction", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PyBlendFunction {
    #[pyo3(get, set)]
    pub operation: u8,
    #[pyo3(get, set)]
    pub flags: u8,
    #[pyo3(get, set)]
    pub source_constant_alpha: u8,
    #[pyo3(get, set)]
    pub alpha_format: u8,
}

impl PyBlendFunction {
    pub fn from_core(blend: &emf::BlendFunction) -> Self {
        Self {
            operation: blend.operation,
            flags: blend.flags,
            source_constant_alpha: blend.source_constant_alpha,
            alpha_format: blend.alpha_format,
        }
    }

    pub fn to_core(&self) -> emf::BlendFunction {
        emf::BlendFunction {
            operation: self.operation,
            flags: self.flags,
            source_constant_alpha: self.source_constant_alpha,
            alpha_format: self.alpha_format,
        }
    }
}

#[pymethods]
impl PyBlendFunction {
    #[new]
    #[pyo3(signature = (operation = 0, flags = 0, source_constant_alpha = 0, alpha_format = 0))]
    fn new(operation: u8, flags: u8, source_constant_alpha: u8, alpha_format: u8) -> Self {
        Self {
            operation,
            flags,
            source_constant_alpha,
            alpha_format,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "BlendFunction(operation={}, flags={}, source_constant_alpha={}, alpha_format={})",
            self.operation, self.flags, self.source_constant_alpha, self.alpha_format
        )
    }
}

/// One of the ten bitmap blit records, keyed by `kind`.
///
/// Built with `BitmapRecord(kind, **fields)` — for example
/// `BitmapRecord("bit_blt", transfer=BitmapTransfer(...), raster_operation=0x00CC0020)`.
#[pyclass(name = "BitmapRecord", module = "eikogram_emf")]
#[derive(Clone, Debug)]
pub struct PyBitmapRecord {
    kind: &'static str,
    transfer: Option<Py<PyAny>>,
    raster_operation: Option<u32>,
    source_extent: Option<Py<PyPoint>>,
    mask: Option<Py<PyBitmapMask>>,
    bounds: Option<Py<PyRect>>,
    destination: Option<Vec<Py<PyPoint>>>,
    source: Option<Py<PyBitmapSource>>,
    buffers: Option<Py<PyBitmapBuffers>>,
    start_scan: Option<u32>,
    scan_count: Option<u32>,
    destination_extent: Option<Py<PyPoint>>,
    blend: Option<Py<PyBlendFunction>>,
    transparent_color: Option<Py<PyColorRef>>,
    ih_brush: Option<u32>,
    usage: Option<u32>,
}

impl PyBitmapRecord {
    pub fn from_core(py: Python<'_>, record: &emf::BitmapRecord) -> PyResult<Self> {
        let mut out = Self {
            kind: "",
            transfer: None,
            raster_operation: None,
            source_extent: None,
            mask: None,
            bounds: None,
            destination: None,
            source: None,
            buffers: None,
            start_scan: None,
            scan_count: None,
            destination_extent: None,
            blend: None,
            transparent_color: None,
            ih_brush: None,
            usage: None,
        };
        match record {
            emf::BitmapRecord::BitBlt {
                transfer,
                raster_operation,
            } => {
                out.kind = "bit_blt";
                out.transfer =
                    Some(Py::new(py, PyBitmapTransfer::from_core(py, transfer)?)?.into_any());
                out.raster_operation = Some(*raster_operation);
            }
            emf::BitmapRecord::StretchBlt {
                transfer,
                raster_operation,
                source_extent,
            } => {
                out.kind = "stretch_blt";
                out.transfer =
                    Some(Py::new(py, PyBitmapTransfer::from_core(py, transfer)?)?.into_any());
                out.raster_operation = Some(*raster_operation);
                out.source_extent = Some(Py::new(py, PyPoint::from_core(source_extent))?);
            }
            emf::BitmapRecord::MaskBlt {
                transfer,
                raster_operation,
                mask,
            } => {
                out.kind = "mask_blt";
                out.transfer =
                    Some(Py::new(py, PyBitmapTransfer::from_core(py, transfer)?)?.into_any());
                out.raster_operation = Some(*raster_operation);
                out.mask = Some(Py::new(py, PyBitmapMask::from_core(py, mask)?)?);
            }
            emf::BitmapRecord::PlgBlt {
                bounds,
                destination,
                source,
                source_extent,
                mask,
                buffers,
            } => {
                out.kind = "plg_blt";
                out.bounds = Some(Py::new(py, PyRect::from_core(bounds))?);
                out.destination = Some(
                    destination
                        .iter()
                        .map(|point| Py::new(py, PyPoint::from_core(point)))
                        .collect::<PyResult<Vec<_>>>()?,
                );
                out.source = Some(Py::new(py, PyBitmapSource::from_core(py, source)?)?);
                out.source_extent = Some(Py::new(py, PyPoint::from_core(source_extent))?);
                out.mask = Some(Py::new(py, PyBitmapMask::from_core(py, mask)?)?);
                out.buffers = Some(Py::new(py, PyBitmapBuffers::from_core(py, buffers)?)?);
            }
            emf::BitmapRecord::SetDibitsToDevice {
                transfer,
                start_scan,
                scan_count,
            } => {
                out.kind = "set_dibits_to_device";
                out.transfer =
                    Some(Py::new(py, PyDibTransfer::from_core(py, transfer)?)?.into_any());
                out.start_scan = Some(*start_scan);
                out.scan_count = Some(*scan_count);
            }
            emf::BitmapRecord::StretchDibits {
                transfer,
                raster_operation,
                destination_extent,
            } => {
                out.kind = "stretch_dibits";
                out.transfer =
                    Some(Py::new(py, PyDibTransfer::from_core(py, transfer)?)?.into_any());
                out.raster_operation = Some(*raster_operation);
                out.destination_extent = Some(Py::new(py, PyPoint::from_core(destination_extent))?);
            }
            emf::BitmapRecord::AlphaBlend {
                transfer,
                blend,
                source_extent,
            } => {
                out.kind = "alpha_blend";
                out.transfer =
                    Some(Py::new(py, PyBitmapTransfer::from_core(py, transfer)?)?.into_any());
                out.blend = Some(Py::new(py, PyBlendFunction::from_core(blend))?);
                out.source_extent = Some(Py::new(py, PyPoint::from_core(source_extent))?);
            }
            emf::BitmapRecord::TransparentBlt {
                transfer,
                transparent_color,
                source_extent,
            } => {
                out.kind = "transparent_blt";
                out.transfer =
                    Some(Py::new(py, PyBitmapTransfer::from_core(py, transfer)?)?.into_any());
                out.transparent_color =
                    Some(Py::new(py, PyColorRef::from_core(transparent_color))?);
                out.source_extent = Some(Py::new(py, PyPoint::from_core(source_extent))?);
            }
            emf::BitmapRecord::CreateMonoBrush {
                ih_brush,
                usage,
                buffers,
            } => {
                out.kind = "create_mono_brush";
                out.ih_brush = Some(*ih_brush);
                out.usage = Some(*usage);
                out.buffers = Some(Py::new(py, PyBitmapBuffers::from_core(py, buffers)?)?);
            }
            emf::BitmapRecord::CreateDibPatternBrushPt {
                ih_brush,
                usage,
                buffers,
            } => {
                out.kind = "create_dib_pattern_brush_pt";
                out.ih_brush = Some(*ih_brush);
                out.usage = Some(*usage);
                out.buffers = Some(Py::new(py, PyBitmapBuffers::from_core(py, buffers)?)?);
            }
        }
        Ok(out)
    }

    pub fn to_core(&self, py: Python<'_>) -> PyResult<emf::BitmapRecord> {
        let bitmap_transfer = || -> PyResult<emf::BitmapTransfer> {
            let transfer = self
                .transfer
                .as_ref()
                .ok_or_else(|| py_value_error("bitmap record transfer is missing"))?;
            let transfer = transfer.bind(py);
            Ok(transfer
                .extract::<PyRef<'_, PyBitmapTransfer>>()?
                .to_core(py))
        };
        let dib_transfer = || -> PyResult<emf::DibTransfer> {
            let transfer = self
                .transfer
                .as_ref()
                .ok_or_else(|| py_value_error("bitmap record transfer is missing"))?;
            let transfer = transfer.bind(py);
            Ok(transfer.extract::<PyRef<'_, PyDibTransfer>>()?.to_core(py))
        };
        let source_extent = || -> PyResult<emf::Point> {
            match &self.source_extent {
                Some(point) => Ok(point.borrow(py).to_core()),
                None => Err(py_value_error("bitmap record source_extent is missing")),
            }
        };
        match self.kind {
            "bit_blt" => Ok(emf::BitmapRecord::BitBlt {
                transfer: bitmap_transfer()?,
                raster_operation: self
                    .raster_operation
                    .ok_or_else(|| py_value_error("bitmap record raster_operation is missing"))?,
            }),
            "stretch_blt" => Ok(emf::BitmapRecord::StretchBlt {
                transfer: bitmap_transfer()?,
                raster_operation: self
                    .raster_operation
                    .ok_or_else(|| py_value_error("bitmap record raster_operation is missing"))?,
                source_extent: source_extent()?,
            }),
            "mask_blt" => Ok(emf::BitmapRecord::MaskBlt {
                transfer: bitmap_transfer()?,
                raster_operation: self
                    .raster_operation
                    .ok_or_else(|| py_value_error("bitmap record raster_operation is missing"))?,
                mask: match &self.mask {
                    Some(mask) => mask.borrow(py).to_core(py),
                    None => return Err(py_value_error("bitmap record mask is missing")),
                },
            }),
            "plg_blt" => {
                let destination = match &self.destination {
                    Some(points) if points.len() == 3 => {
                        let mut out = [emf::Point { x: 0, y: 0 }; 3];
                        for (slot, point) in out.iter_mut().zip(points.iter()) {
                            *slot = point.borrow(py).to_core();
                        }
                        out
                    }
                    _ => {
                        return Err(py_value_error(
                            "plg_blt destination must be three Point values",
                        ))
                    }
                };
                Ok(emf::BitmapRecord::PlgBlt {
                    bounds: match &self.bounds {
                        Some(bounds) => bounds.borrow(py).to_core(),
                        None => return Err(py_value_error("plg_blt bounds is missing")),
                    },
                    destination,
                    source: match &self.source {
                        Some(source) => source.borrow(py).to_core(py),
                        None => return Err(py_value_error("plg_blt source is missing")),
                    },
                    source_extent: source_extent()?,
                    mask: match &self.mask {
                        Some(mask) => mask.borrow(py).to_core(py),
                        None => return Err(py_value_error("plg_blt mask is missing")),
                    },
                    buffers: match &self.buffers {
                        Some(buffers) => buffers.borrow(py).to_core(py),
                        None => return Err(py_value_error("plg_blt buffers is missing")),
                    },
                })
            }
            "set_dibits_to_device" => Ok(emf::BitmapRecord::SetDibitsToDevice {
                transfer: dib_transfer()?,
                start_scan: self
                    .start_scan
                    .ok_or_else(|| py_value_error("bitmap record start_scan is missing"))?,
                scan_count: self
                    .scan_count
                    .ok_or_else(|| py_value_error("bitmap record scan_count is missing"))?,
            }),
            "stretch_dibits" => Ok(emf::BitmapRecord::StretchDibits {
                transfer: dib_transfer()?,
                raster_operation: self
                    .raster_operation
                    .ok_or_else(|| py_value_error("bitmap record raster_operation is missing"))?,
                destination_extent: match &self.destination_extent {
                    Some(point) => point.borrow(py).to_core(),
                    None => {
                        return Err(py_value_error(
                            "bitmap record destination_extent is missing",
                        ))
                    }
                },
            }),
            "alpha_blend" => Ok(emf::BitmapRecord::AlphaBlend {
                transfer: bitmap_transfer()?,
                blend: match &self.blend {
                    Some(blend) => blend.borrow(py).to_core(),
                    None => return Err(py_value_error("bitmap record blend is missing")),
                },
                source_extent: source_extent()?,
            }),
            "transparent_blt" => Ok(emf::BitmapRecord::TransparentBlt {
                transfer: bitmap_transfer()?,
                transparent_color: match &self.transparent_color {
                    Some(color) => color.borrow(py).to_core(),
                    None => {
                        return Err(py_value_error("bitmap record transparent_color is missing"))
                    }
                },
                source_extent: source_extent()?,
            }),
            "create_mono_brush" => Ok(emf::BitmapRecord::CreateMonoBrush {
                ih_brush: self
                    .ih_brush
                    .ok_or_else(|| py_value_error("bitmap record ih_brush is missing"))?,
                usage: self
                    .usage
                    .ok_or_else(|| py_value_error("bitmap record usage is missing"))?,
                buffers: match &self.buffers {
                    Some(buffers) => buffers.borrow(py).to_core(py),
                    None => return Err(py_value_error("bitmap record buffers is missing")),
                },
            }),
            "create_dib_pattern_brush_pt" => Ok(emf::BitmapRecord::CreateDibPatternBrushPt {
                ih_brush: self
                    .ih_brush
                    .ok_or_else(|| py_value_error("bitmap record ih_brush is missing"))?,
                usage: self
                    .usage
                    .ok_or_else(|| py_value_error("bitmap record usage is missing"))?,
                buffers: match &self.buffers {
                    Some(buffers) => buffers.borrow(py).to_core(py),
                    None => return Err(py_value_error("bitmap record buffers is missing")),
                },
            }),
            other => Err(py_value_error(format!(
                "unknown bitmap record kind {other:?}"
            ))),
        }
    }
}

#[pymethods]
impl PyBitmapRecord {
    #[new]
    #[pyo3(signature = (kind, **fields))]
    fn new(py: Python<'_>, kind: &str, fields: Option<Bound<'_, PyDict>>) -> PyResult<Self> {
        let fields = Fields::new(py, fields, "bitmap record", kind);
        let mut out = Self {
            kind: "",
            transfer: None,
            raster_operation: None,
            source_extent: None,
            mask: None,
            bounds: None,
            destination: None,
            source: None,
            buffers: None,
            start_scan: None,
            scan_count: None,
            destination_extent: None,
            blend: None,
            transparent_color: None,
            ih_brush: None,
            usage: None,
        };
        macro_rules! take_required {
            ($name:literal) => {
                fields.required($name)?
            };
        }
        match kind {
            "bit_blt" => {
                out.kind = "bit_blt";
                let transfer: Py<PyBitmapTransfer> = take_required!("transfer").extract()?;
                out.transfer = Some(transfer.into_any());
                out.raster_operation = Some(take_required!("raster_operation").extract::<u32>()?);
            }
            "stretch_blt" => {
                out.kind = "stretch_blt";
                let transfer: Py<PyBitmapTransfer> = take_required!("transfer").extract()?;
                out.transfer = Some(transfer.into_any());
                out.raster_operation = Some(take_required!("raster_operation").extract::<u32>()?);
                out.source_extent = Some(take_required!("source_extent").extract::<Py<PyPoint>>()?);
            }
            "mask_blt" => {
                out.kind = "mask_blt";
                let transfer: Py<PyBitmapTransfer> = take_required!("transfer").extract()?;
                out.transfer = Some(transfer.into_any());
                out.raster_operation = Some(take_required!("raster_operation").extract::<u32>()?);
                out.mask = Some(take_required!("mask").extract::<Py<PyBitmapMask>>()?);
            }
            "plg_blt" => {
                out.kind = "plg_blt";
                out.bounds = Some(take_required!("bounds").extract::<Py<PyRect>>()?);
                let destination = take_required!("destination");
                out.destination = Some(destination.extract::<Vec<Py<PyPoint>>>()?);
                out.source = Some(take_required!("source").extract::<Py<PyBitmapSource>>()?);
                out.source_extent = Some(take_required!("source_extent").extract::<Py<PyPoint>>()?);
                out.mask = Some(take_required!("mask").extract::<Py<PyBitmapMask>>()?);
                out.buffers = Some(take_required!("buffers").extract::<Py<PyBitmapBuffers>>()?);
            }
            "set_dibits_to_device" => {
                out.kind = "set_dibits_to_device";
                let transfer: Py<PyDibTransfer> = take_required!("transfer").extract()?;
                out.transfer = Some(transfer.into_any());
                out.start_scan = Some(take_required!("start_scan").extract::<u32>()?);
                out.scan_count = Some(take_required!("scan_count").extract::<u32>()?);
            }
            "stretch_dibits" => {
                out.kind = "stretch_dibits";
                let transfer: Py<PyDibTransfer> = take_required!("transfer").extract()?;
                out.transfer = Some(transfer.into_any());
                out.raster_operation = Some(take_required!("raster_operation").extract::<u32>()?);
                out.destination_extent =
                    Some(take_required!("destination_extent").extract::<Py<PyPoint>>()?);
            }
            "alpha_blend" => {
                out.kind = "alpha_blend";
                let transfer: Py<PyBitmapTransfer> = take_required!("transfer").extract()?;
                out.transfer = Some(transfer.into_any());
                out.blend = Some(take_required!("blend").extract::<Py<PyBlendFunction>>()?);
                out.source_extent = Some(take_required!("source_extent").extract::<Py<PyPoint>>()?);
            }
            "transparent_blt" => {
                out.kind = "transparent_blt";
                let transfer: Py<PyBitmapTransfer> = take_required!("transfer").extract()?;
                out.transfer = Some(transfer.into_any());
                out.transparent_color =
                    Some(take_required!("transparent_color").extract::<Py<PyColorRef>>()?);
                out.source_extent = Some(take_required!("source_extent").extract::<Py<PyPoint>>()?);
            }
            "create_mono_brush" => {
                out.kind = "create_mono_brush";
                out.ih_brush = Some(take_required!("ih_brush").extract::<u32>()?);
                out.usage = Some(take_required!("usage").extract::<u32>()?);
                out.buffers = Some(take_required!("buffers").extract::<Py<PyBitmapBuffers>>()?);
            }
            "create_dib_pattern_brush_pt" => {
                out.kind = "create_dib_pattern_brush_pt";
                out.ih_brush = Some(take_required!("ih_brush").extract::<u32>()?);
                out.usage = Some(take_required!("usage").extract::<u32>()?);
                out.buffers = Some(take_required!("buffers").extract::<Py<PyBitmapBuffers>>()?);
            }
            other => {
                return Err(py_value_error(format!(
                    "unknown bitmap record kind {other:?}"
                )))
            }
        }
        fields.finish()?;
        Ok(out)
    }

    /// The bitmap record kind.
    #[getter]
    fn kind(&self) -> &'static str {
        self.kind
    }

    #[getter]
    fn transfer(&self, py: Python<'_>) -> Option<Py<PyAny>> {
        self.transfer.as_ref().map(|value| value.clone_ref(py))
    }

    #[getter]
    fn raster_operation(&self) -> Option<u32> {
        self.raster_operation
    }

    #[getter]
    fn source_extent(&self, py: Python<'_>) -> Option<Py<PyPoint>> {
        self.source_extent.as_ref().map(|value| value.clone_ref(py))
    }

    #[getter]
    fn mask(&self, py: Python<'_>) -> Option<Py<PyBitmapMask>> {
        self.mask.as_ref().map(|value| value.clone_ref(py))
    }

    #[getter]
    fn bounds(&self, py: Python<'_>) -> Option<Py<PyRect>> {
        self.bounds.as_ref().map(|value| value.clone_ref(py))
    }

    #[getter]
    fn destination(&self, py: Python<'_>) -> Option<Vec<Py<PyPoint>>> {
        self.destination
            .as_ref()
            .map(|points| points.iter().map(|p| p.clone_ref(py)).collect())
    }

    #[getter]
    fn source(&self, py: Python<'_>) -> Option<Py<PyBitmapSource>> {
        self.source.as_ref().map(|value| value.clone_ref(py))
    }

    #[getter]
    fn buffers(&self, py: Python<'_>) -> Option<Py<PyBitmapBuffers>> {
        self.buffers.as_ref().map(|value| value.clone_ref(py))
    }

    #[getter]
    fn start_scan(&self) -> Option<u32> {
        self.start_scan
    }

    #[getter]
    fn scan_count(&self) -> Option<u32> {
        self.scan_count
    }

    #[getter]
    fn destination_extent(&self, py: Python<'_>) -> Option<Py<PyPoint>> {
        self.destination_extent
            .as_ref()
            .map(|value| value.clone_ref(py))
    }

    #[getter]
    fn blend(&self, py: Python<'_>) -> Option<Py<PyBlendFunction>> {
        self.blend.as_ref().map(|value| value.clone_ref(py))
    }

    #[getter]
    fn transparent_color(&self, py: Python<'_>) -> Option<Py<PyColorRef>> {
        self.transparent_color
            .as_ref()
            .map(|value| value.clone_ref(py))
    }

    #[getter]
    fn ih_brush(&self) -> Option<u32> {
        self.ih_brush
    }

    #[getter]
    fn usage(&self) -> Option<u32> {
        self.usage
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyBitmapRecord>>() else {
            return Ok(false);
        };
        Ok(match (self.to_core(py), other.to_core(py)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        })
    }

    fn __repr__(&self) -> String {
        format!("BitmapRecord(kind={:?})", self.kind)
    }
}
