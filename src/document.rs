//! The document model: parsed EMF documents, headers, record spans,
//! diagnostics and the parse/serialize resource limits.

use pyo3::prelude::*;
use pyo3::types::PyBytes;

use ::eikogram_emf as emf;

use crate::edit_error;
use crate::record::PyRecordData;
use crate::values::{PyPixelFormatFields, PyRect, PySize};

/// Decoded EMF header. Values are as stored; none are normalized.
///
/// A `Document.header` snapshot; modify the fields (or the nested value
/// objects) and pass it back to `Document.edit_header()` to apply an edit.
#[pyclass(name = "EmfHeader", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyEmfHeader {
    #[pyo3(get, set)]
    pub n_size: u32,
    #[pyo3(get, set)]
    pub bounds: Py<PyRect>,
    #[pyo3(get, set)]
    pub frame: Py<PyRect>,
    #[pyo3(get, set)]
    pub signature: u32,
    #[pyo3(get, set)]
    pub version: u32,
    #[pyo3(get, set)]
    pub n_bytes: u32,
    #[pyo3(get, set)]
    pub n_records: u32,
    #[pyo3(get, set)]
    pub n_handles: u16,
    #[pyo3(get, set)]
    pub reserved: u16,
    #[pyo3(get, set)]
    pub n_description: u32,
    #[pyo3(get, set)]
    pub off_description: u32,
    #[pyo3(get, set)]
    pub n_pal_entries: u32,
    #[pyo3(get, set)]
    pub device: Py<PySize>,
    #[pyo3(get, set)]
    pub millimeters: Py<PySize>,
    #[pyo3(get, set)]
    pub pixel_format: Option<Py<PyPixelFormatFields>>,
    #[pyo3(get, set)]
    pub micrometers: Option<Py<PySize>>,
}

impl PyEmfHeader {
    pub fn from_core(py: Python<'_>, header: &emf::EmfHeader) -> PyResult<Self> {
        Ok(Self {
            n_size: header.n_size,
            bounds: Py::new(py, PyRect::from_core(&header.bounds))?,
            frame: Py::new(py, PyRect::from_core(&header.frame))?,
            signature: header.signature,
            version: header.version,
            n_bytes: header.n_bytes,
            n_records: header.n_records,
            n_handles: header.n_handles,
            reserved: header.reserved,
            n_description: header.n_description,
            off_description: header.off_description,
            n_pal_entries: header.n_pal_entries,
            device: Py::new(py, PySize::from_core(&header.device))?,
            millimeters: Py::new(py, PySize::from_core(&header.millimeters))?,
            pixel_format: match &header.pixel_format {
                Some(fields) => Some(Py::new(py, PyPixelFormatFields::from_core(fields))?),
                None => None,
            },
            micrometers: match &header.micrometers {
                Some(size) => Some(Py::new(py, PySize::from_core(size))?),
                None => None,
            },
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::EmfHeader {
        emf::EmfHeader {
            n_size: self.n_size,
            bounds: self.bounds.borrow(py).to_core(),
            frame: self.frame.borrow(py).to_core(),
            signature: self.signature,
            version: self.version,
            n_bytes: self.n_bytes,
            n_records: self.n_records,
            n_handles: self.n_handles,
            reserved: self.reserved,
            n_description: self.n_description,
            off_description: self.off_description,
            n_pal_entries: self.n_pal_entries,
            device: self.device.borrow(py).to_core(),
            millimeters: self.millimeters.borrow(py).to_core(),
            pixel_format: self
                .pixel_format
                .as_ref()
                .map(|fields| fields.borrow(py).to_core()),
            micrometers: self
                .micrometers
                .as_ref()
                .map(|size| size.borrow(py).to_core()),
        }
    }
}

#[pymethods]
impl PyEmfHeader {
    #[new]
    #[pyo3(signature = (
        n_size = 0,
        bounds = None,
        frame = None,
        signature = 0,
        version = 0,
        n_bytes = 0,
        n_records = 0,
        n_handles = 0,
        reserved = 0,
        n_description = 0,
        off_description = 0,
        n_pal_entries = 0,
        device = None,
        millimeters = None,
        pixel_format = None,
        micrometers = None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python<'_>,
        n_size: u32,
        bounds: Option<Py<PyRect>>,
        frame: Option<Py<PyRect>>,
        signature: u32,
        version: u32,
        n_bytes: u32,
        n_records: u32,
        n_handles: u16,
        reserved: u16,
        n_description: u32,
        off_description: u32,
        n_pal_entries: u32,
        device: Option<Py<PySize>>,
        millimeters: Option<Py<PySize>>,
        pixel_format: Option<Py<PyPixelFormatFields>>,
        micrometers: Option<Py<PySize>>,
    ) -> PyResult<Self> {
        Ok(Self {
            n_size,
            bounds: match bounds {
                Some(value) => value,
                None => Py::new(py, PyRect::default())?,
            },
            frame: match frame {
                Some(value) => value,
                None => Py::new(py, PyRect::default())?,
            },
            signature,
            version,
            n_bytes,
            n_records,
            n_handles,
            reserved,
            n_description,
            off_description,
            n_pal_entries,
            device: match device {
                Some(value) => value,
                None => Py::new(py, PySize::default())?,
            },
            millimeters: match millimeters {
                Some(value) => value,
                None => Py::new(py, PySize::default())?,
            },
            pixel_format,
            micrometers,
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "EmfHeader(n_size={}, n_records={}, n_bytes={}, version={})",
            self.n_size, self.n_records, self.n_bytes, self.version
        )
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyEmfHeader>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }
}

/// A framing failure or a malformed supported payload.
#[pyclass(name = "Diagnostic", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyDiagnostic {
    pub offset: usize,
    pub record_type: Option<u32>,
    pub kind: &'static str,
    pub available: Option<usize>,
    pub claimed: Option<u32>,
    pub size: Option<u32>,
}

impl PyDiagnostic {
    pub fn from_core(diagnostic: &emf::Diagnostic) -> Self {
        use emf::DiagnosticKind::*;
        let (kind, available, claimed, size) = match diagnostic.kind {
            InvalidRecordPayload => ("invalid_record_payload", None, None, None),
            TruncatedRecordHead { available } => {
                ("truncated_record_head", Some(available), None, None)
            }
            RecordSizeTooSmall { size } => ("record_size_too_small", None, None, Some(size)),
            TruncatedRecord { claimed, available } => {
                ("truncated_record", Some(available), Some(claimed), None)
            }
        };
        Self {
            offset: diagnostic.offset,
            record_type: diagnostic.record_type,
            kind,
            available,
            claimed,
            size,
        }
    }
}

#[pymethods]
impl PyDiagnostic {
    #[getter]
    fn offset(&self) -> usize {
        self.offset
    }

    #[getter]
    fn record_type(&self) -> Option<u32> {
        self.record_type
    }

    #[getter]
    fn kind(&self) -> &'static str {
        self.kind
    }

    #[getter]
    fn available(&self) -> Option<usize> {
        self.available
    }

    #[getter]
    fn claimed(&self) -> Option<u32> {
        self.claimed
    }

    #[getter]
    fn size(&self) -> Option<u32> {
        self.size
    }

    fn __repr__(&self) -> String {
        match self.record_type {
            Some(record_type) => format!(
                "Diagnostic(offset={}, record_type={record_type}, kind={:?})",
                self.offset, self.kind
            ),
            None => format!(
                "Diagnostic(offset={}, record_type=None, kind={:?})",
                self.offset, self.kind
            ),
        }
    }
}

/// One framed record: its type and where its bytes live in the source copy.
#[pyclass(name = "RecordSpan", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyRecordSpan {
    pub span: emf::RecordSpan,
}

impl PyRecordSpan {
    pub fn from_core(span: &emf::RecordSpan) -> Self {
        Self { span: span.clone() }
    }
}

#[pymethods]
impl PyRecordSpan {
    /// Offset of the record in the source bytes.
    #[getter]
    fn offset(&self) -> usize {
        self.span.offset()
    }

    /// Original declared `nSize`; edited output can have a different length.
    #[getter]
    fn size(&self) -> u32 {
        self.span.size()
    }

    /// The EMR record type number (the first `u32` of the record).
    #[getter]
    fn record_type(&self) -> u32 {
        self.span.record_type()
    }

    /// Whether this record decoded as EOF.
    #[getter]
    fn is_eof(&self) -> bool {
        self.span.is_eof()
    }

    /// Whether this record carries an applied edit.
    #[getter]
    fn is_edited(&self) -> bool {
        self.span.is_edited()
    }

    /// The decoded payload; `RecordData.kind == "raw"` when it stayed opaque.
    #[getter]
    fn data(&self) -> PyRecordData {
        PyRecordData {
            data: self.span.data().clone(),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "RecordSpan(offset={}, size={}, record_type={}, is_eof={})",
            self.span.offset(),
            self.span.size(),
            self.span.record_type(),
            if self.span.is_eof() { "True" } else { "False" }
        )
    }

    fn __eq__(&self, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyRecordSpan>>() else {
            return Ok(false);
        };
        Ok(self.span == other.span)
    }
}

/// A parsed EMF document: header, ordered framed records, diagnostics and the
/// leftover bytes.
///
/// The original bytes are retained through edits, so unchanged records
/// serialize byte for byte.
#[pyclass(name = "Document", module = "eikogram_emf")]
pub struct PyDocument {
    pub doc: emf::Document,
}

#[pymethods]
impl PyDocument {
    /// The decoded header (a fresh snapshot; edits go through `edit_header()`).
    #[getter]
    fn header(&self, py: Python<'_>) -> PyResult<PyEmfHeader> {
        PyEmfHeader::from_core(py, self.doc.header())
    }

    /// The original raw bytes of the header record.
    #[getter]
    fn header_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.doc.header_bytes())
    }

    /// Records after the header, in file order, including `EMR_EOF`.
    #[getter]
    fn records(&self) -> Vec<PyRecordSpan> {
        self.doc
            .records()
            .iter()
            .map(PyRecordSpan::from_core)
            .collect()
    }

    /// Recoverable framing and payload diagnostics.
    #[getter]
    fn diagnostics(&self) -> Vec<PyDiagnostic> {
        self.doc
            .diagnostics()
            .iter()
            .map(PyDiagnostic::from_core)
            .collect()
    }

    /// Whether an `EMR_EOF` record was framed.
    #[getter]
    fn has_eof(&self) -> bool {
        self.doc.has_eof()
    }

    /// Whether any header or record edit has been applied.
    #[getter]
    fn is_edited(&self) -> bool {
        self.doc.is_edited()
    }

    /// Bytes after `EMR_EOF`; empty unless the file has data past it.
    #[getter]
    fn trailing_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.doc.trailing_bytes())
    }

    /// Bytes left unframed after a stop.
    #[getter]
    fn unframed_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.doc.unframed_bytes())
    }

    /// Original raw bytes of a record from `records`.
    ///
    /// Returns `None` when the record does not belong to this document.
    fn record_bytes<'py>(
        &self,
        py: Python<'py>,
        record: PyRecordSpan,
    ) -> Option<Bound<'py, PyBytes>> {
        let records = self.doc.records();
        let index = records
            .iter()
            .position(|span| span == &record.span)
            .or_else(|| {
                records.iter().position(|span| {
                    span.offset() == record.span.offset()
                        && span.size() == record.span.size()
                        && span.record_type() == record.span.record_type()
                })
            })?;
        self.doc
            .record_bytes(&records[index])
            .map(|bytes| PyBytes::new(py, bytes))
    }

    /// Replace the header fields, preserving the original layout and opaque bytes.
    ///
    /// Raises `EditError` when the header layout is inconsistent; the document
    /// is left unchanged on failure.
    fn edit_header(&mut self, py: Python<'_>, header: PyEmfHeader) -> PyResult<()> {
        self.doc.edit_header(header.to_core(py)).map_err(edit_error)
    }

    /// Replace a supported record payload by index (the record list excludes
    /// the header).
    ///
    /// Raises `EditError` when the record index, record family or payload
    /// layout is invalid; the document is left unchanged on failure.
    fn edit_record(&mut self, index: i64, data: PyRecordData) -> PyResult<()> {
        let index = usize::try_from(index)
            .map_err(|_| edit_error(emf::EditFailure::RecordIndex { index: usize::MAX }))?;
        self.doc.edit_record(index, data.data).map_err(edit_error)
    }

    /// EMF+ streams carried in comments, without their four-byte identifier.
    fn emf_plus_chunks<'py>(&self, py: Python<'py>) -> Vec<Bound<'py, PyBytes>> {
        self.doc
            .emf_plus_chunks()
            .map(|chunk| PyBytes::new(py, chunk))
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "Document(records={}, diagnostics={}, has_eof={}, edited={})",
            self.doc.records().len(),
            self.doc.diagnostics().len(),
            if self.doc.has_eof() { "True" } else { "False" },
            if self.doc.is_edited() {
                "True"
            } else {
                "False"
            }
        )
    }
}

const DEFAULT_MAX_INPUT_BYTES: usize = 200 * 1024 * 1024;
const DEFAULT_MAX_RECORD_BYTES: usize = 128 * 1024 * 1024;
const DEFAULT_MAX_RECORDS: usize = 4 * 1024 * 1024;
const DEFAULT_MAX_ALLOCATED_BYTES: usize = 640 * 1024 * 1024;
const DEFAULT_MAX_WORK_UNITS: u64 = 64 * 1024 * 1024;
const DEFAULT_MAX_OUTPUT_BYTES: usize = 200 * 1024 * 1024;

/// Resource ceilings checked while parsing (defaults match the engine).
#[pyclass(name = "ParseLimits", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyParseLimits {
    #[pyo3(get, set)]
    pub max_input_bytes: usize,
    #[pyo3(get, set)]
    pub max_record_bytes: usize,
    #[pyo3(get, set)]
    pub max_records: usize,
    #[pyo3(get, set)]
    pub max_allocated_bytes: usize,
    #[pyo3(get, set)]
    pub max_work_units: u64,
}

impl Default for PyParseLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
            max_record_bytes: DEFAULT_MAX_RECORD_BYTES,
            max_records: DEFAULT_MAX_RECORDS,
            max_allocated_bytes: DEFAULT_MAX_ALLOCATED_BYTES,
            max_work_units: DEFAULT_MAX_WORK_UNITS,
        }
    }
}

impl PyParseLimits {
    pub fn to_core(&self) -> emf::ParseLimits {
        emf::ParseLimits {
            max_input_bytes: self.max_input_bytes,
            max_record_bytes: self.max_record_bytes,
            max_records: self.max_records,
            max_allocated_bytes: self.max_allocated_bytes,
            max_work_units: self.max_work_units,
        }
    }
}

#[pymethods]
impl PyParseLimits {
    #[new]
    #[pyo3(signature = (
        max_input_bytes = DEFAULT_MAX_INPUT_BYTES,
        max_record_bytes = DEFAULT_MAX_RECORD_BYTES,
        max_records = DEFAULT_MAX_RECORDS,
        max_allocated_bytes = DEFAULT_MAX_ALLOCATED_BYTES,
        max_work_units = DEFAULT_MAX_WORK_UNITS,
    ))]
    fn new(
        max_input_bytes: usize,
        max_record_bytes: usize,
        max_records: usize,
        max_allocated_bytes: usize,
        max_work_units: u64,
    ) -> Self {
        Self {
            max_input_bytes,
            max_record_bytes,
            max_records,
            max_allocated_bytes,
            max_work_units,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "ParseLimits(max_input_bytes={}, max_record_bytes={}, max_records={}, max_allocated_bytes={}, max_work_units={})",
            self.max_input_bytes,
            self.max_record_bytes,
            self.max_records,
            self.max_allocated_bytes,
            self.max_work_units
        )
    }
}

/// Resource ceilings checked before serialization allocates or copies output.
#[pyclass(name = "SerializeLimits", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySerializeLimits {
    #[pyo3(get, set)]
    pub max_output_bytes: usize,
    #[pyo3(get, set)]
    pub max_work_units: u64,
}

impl Default for PySerializeLimits {
    fn default() -> Self {
        Self {
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            max_work_units: DEFAULT_MAX_WORK_UNITS,
        }
    }
}

impl PySerializeLimits {
    pub fn to_core(&self) -> emf::SerializeLimits {
        emf::SerializeLimits {
            max_output_bytes: self.max_output_bytes,
            max_work_units: self.max_work_units,
        }
    }
}

#[pymethods]
impl PySerializeLimits {
    #[new]
    #[pyo3(signature = (
        max_output_bytes = DEFAULT_MAX_OUTPUT_BYTES,
        max_work_units = DEFAULT_MAX_WORK_UNITS,
    ))]
    fn new(max_output_bytes: usize, max_work_units: u64) -> Self {
        Self {
            max_output_bytes,
            max_work_units,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "SerializeLimits(max_output_bytes={}, max_work_units={})",
            self.max_output_bytes, self.max_work_units
        )
    }
}
