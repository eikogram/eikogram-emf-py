//! Python bindings for the `eikogram-emf` EMF (Enhanced Metafile) model:
//! lossless record parsing and a byte-faithful serializer.
//!
//! The extension module is a thin PyO3 shell over `eikogram-emf`: detection,
//! framing, typed record decoding, checked edits and serialization all come
//! from the Rust core; this crate only converts between Python objects and the
//! core's data model.
//!
//! ```python
//! import eikogram_emf
//!
//! eikogram_emf.detect_format(data)        # "emf"
//! doc = eikogram_emf.parse(data)
//! doc.header.n_bytes                      # declared file size
//! doc.records[-1].is_eof                  # True (EMR_EOF framed)
//! eikogram_emf.serialize(doc) == data     # unchanged bytes round-trip
//! ```

use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyByteArray, PyBytes};

use ::eikogram_emf as emf;

mod bitmap;
mod document;
mod fields;
mod fonts;
mod payload;
mod record;
mod values;

use bitmap::{
    PyBitmapBuffer, PyBitmapBuffers, PyBitmapMask, PyBitmapRecord, PyBitmapSource,
    PyBitmapTransfer, PyBlendFunction, PyDibTransfer,
};
use document::{
    PyDiagnostic, PyDocument, PyEmfHeader, PyParseLimits, PyRecordSpan, PySerializeLimits,
};
use fonts::{
    PyDesignVector, PyFont, PyFontRecord, PyLogFont, PyLogFontEx, PyLogFontExDv, PyLogFontPanose,
};
use payload::{
    PyExtCreatePen, PyExtTextOut, PyGradientFill, PyGradientMesh, PyPolyTextEntry, PyPolyTextOut,
    PyRegionData, PyTriVertex,
};
use record::PyRecordData;
use values::{
    PyColorAdjustment, PyColorRef, PyEofRecord, PyPaletteEntry, PyPixelFormatFields, PyPoint,
    PyPoint16, PyRect, PyScaleFactors, PySize, PyXForm,
};

create_exception!(
    eikogram_emf,
    EmfError,
    PyValueError,
    "Base class for eikogram-emf errors. Subclasses ValueError."
);
create_exception!(
    eikogram_emf,
    ParseError,
    EmfError,
    "An EMF detection or parse failure. Subclasses EmfError."
);
create_exception!(
    eikogram_emf,
    SerializeError,
    EmfError,
    "An EMF serialization failure. Subclasses EmfError."
);
create_exception!(
    eikogram_emf,
    EditError,
    EmfError,
    "An EMF document edit failure. Subclasses EmfError."
);

pub(crate) fn parse_error(failure: emf::ParseFailure) -> PyErr {
    ParseError::new_err(failure.to_string())
}

pub(crate) fn serialize_error(failure: emf::SerializeFailure) -> PyErr {
    SerializeError::new_err(failure.to_string())
}

pub(crate) fn edit_error(failure: emf::EditFailure) -> PyErr {
    EditError::new_err(failure.to_string())
}

/// Convert a sequence of integers or a string (as UTF-16 code units) to units.
pub(crate) fn text_units(value: &Bound<'_, PyAny>) -> PyResult<Vec<u32>> {
    fields::text_units(value)
}

/// Bytes-like input: `bytes`, `bytearray`, a buffer-protocol object or a
/// sequence of integers.
fn data_bytes(value: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
    if let Ok(bytes) = value.cast::<PyBytes>() {
        return Ok(bytes.as_bytes().to_vec());
    }
    if let Ok(bytearray) = value.cast::<PyByteArray>() {
        return Ok(bytearray.to_vec());
    }
    value.extract::<Vec<u8>>()
}

/// Detect the container format from the leading bytes.
///
/// Returns `"emf"`, `"wmf_apm"` (Aldus placeable metafile) or
/// `"wmf_standard"`. Raises `ParseError` when no known signature is present.
/// Detecting a WMF format does not mean the crate parses WMF input.
#[pyfunction]
fn detect_format(data: &Bound<'_, PyAny>) -> PyResult<&'static str> {
    let bytes = data_bytes(data)?;
    match emf::detect_format(&bytes).map_err(parse_error)? {
        emf::Format::Emf => Ok("emf"),
        emf::Format::WmfApm => Ok("wmf_apm"),
        emf::Format::WmfStandard => Ok("wmf_standard"),
    }
}

/// Parse an EMF document.
///
/// `data` is the metafile bytes (`bytes`, `bytearray`, a buffer or a sequence
/// of integers). `limits` sets the resource ceilings; `None` uses the engine
/// defaults (`ParseLimits()`).
///
/// Returns a `Document`. Recoverable framing and payload problems are reported
/// in `Document.diagnostics`; unrecoverable failures raise `ParseError`.
#[pyfunction]
#[pyo3(signature = (data, limits = None))]
fn parse(data: &Bound<'_, PyAny>, limits: Option<PyParseLimits>) -> PyResult<PyDocument> {
    let bytes = data_bytes(data)?;
    let limits = match limits {
        Some(limits) => limits.to_core(),
        None => emf::ParseLimits::default(),
    };
    emf::parse(&bytes, &limits)
        .map(|doc| PyDocument { doc })
        .map_err(parse_error)
}

/// Serialize a document back to EMF bytes.
///
/// Unchanged documents reproduce the original bytes exactly, including
/// padding, unknown payloads and trailing data. `limits` sets the output and
/// work ceilings; `None` uses the engine defaults (`SerializeLimits()`).
///
/// Raises `SerializeError` on failure.
#[pyfunction]
#[pyo3(signature = (document, limits = None))]
fn serialize<'py>(
    py: Python<'py>,
    document: PyRef<'_, PyDocument>,
    limits: Option<PySerializeLimits>,
) -> PyResult<Bound<'py, PyBytes>> {
    let result = match limits {
        Some(limits) => emf::serialize_with_limits(&document.doc, &limits.to_core()),
        None => emf::serialize(&document.doc),
    };
    let out = result.map_err(serialize_error)?;
    Ok(PyBytes::new(py, &out))
}

/// Bytes after the 8-byte record head that form the fixed prefix of
/// `record_type`; `None` when the record type has no opaque prefix.
#[pyfunction]
fn opaque_prefix_len(record_type: u32) -> Option<usize> {
    emf::opaque_prefix_len(record_type)
}

/// Python bindings for the eikogram-emf EMF model.
#[pymodule]
fn eikogram_emf(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add("EmfError", module.py().get_type::<EmfError>())?;
    module.add("ParseError", module.py().get_type::<ParseError>())?;
    module.add("SerializeError", module.py().get_type::<SerializeError>())?;
    module.add("EditError", module.py().get_type::<EditError>())?;

    module.add_class::<PyRect>()?;
    module.add_class::<PySize>()?;
    module.add_class::<PyPoint>()?;
    module.add_class::<PyPoint16>()?;
    module.add_class::<PyPixelFormatFields>()?;
    module.add_class::<PyScaleFactors>()?;
    module.add_class::<PyXForm>()?;
    module.add_class::<PyColorRef>()?;
    module.add_class::<PyPaletteEntry>()?;
    module.add_class::<PyEofRecord>()?;
    module.add_class::<PyColorAdjustment>()?;
    module.add_class::<PyEmfHeader>()?;
    module.add_class::<PyDiagnostic>()?;
    module.add_class::<PyRecordSpan>()?;
    module.add_class::<PyDocument>()?;
    module.add_class::<PyParseLimits>()?;
    module.add_class::<PySerializeLimits>()?;
    module.add_class::<PyRecordData>()?;
    module.add_class::<PyRegionData>()?;
    module.add_class::<PyTriVertex>()?;
    module.add_class::<PyGradientMesh>()?;
    module.add_class::<PyGradientFill>()?;
    module.add_class::<PyExtCreatePen>()?;
    module.add_class::<PyExtTextOut>()?;
    module.add_class::<PyPolyTextEntry>()?;
    module.add_class::<PyPolyTextOut>()?;
    module.add_class::<PyLogFont>()?;
    module.add_class::<PyLogFontEx>()?;
    module.add_class::<PyLogFontPanose>()?;
    module.add_class::<PyDesignVector>()?;
    module.add_class::<PyLogFontExDv>()?;
    module.add_class::<PyFont>()?;
    module.add_class::<PyFontRecord>()?;
    module.add_class::<PyBitmapBuffer>()?;
    module.add_class::<PyBitmapBuffers>()?;
    module.add_class::<PyBitmapSource>()?;
    module.add_class::<PyBitmapMask>()?;
    module.add_class::<PyBitmapTransfer>()?;
    module.add_class::<PyDibTransfer>()?;
    module.add_class::<PyBlendFunction>()?;
    module.add_class::<PyBitmapRecord>()?;

    module.add_function(wrap_pyfunction!(detect_format, module)?)?;
    module.add_function(wrap_pyfunction!(parse, module)?)?;
    module.add_function(wrap_pyfunction!(serialize, module)?)?;
    module.add_function(wrap_pyfunction!(opaque_prefix_len, module)?)?;

    // maturin's generated package wrapper re-exports through `import *`,
    // which follows `__all__` — keep `__version__` in it so
    // `eikogram_emf.__version__` is visible. Set it last: PyO3 appends every
    // name added through `PyModule::add` to an existing list-valued `__all__`.
    module.add(
        "__all__",
        vec![
            "BitmapBuffer",
            "BitmapBuffers",
            "BitmapMask",
            "BitmapRecord",
            "BitmapSource",
            "BitmapTransfer",
            "BlendFunction",
            "ColorAdjustment",
            "ColorRef",
            "DesignVector",
            "Diagnostic",
            "DibTransfer",
            "Document",
            "EditError",
            "EmfError",
            "EmfHeader",
            "EofRecord",
            "ExtCreatePen",
            "ExtTextOut",
            "Font",
            "FontRecord",
            "GradientFill",
            "GradientMesh",
            "LogFont",
            "LogFontEx",
            "LogFontExDv",
            "LogFontPanose",
            "PaletteEntry",
            "ParseError",
            "ParseLimits",
            "PixelFormatFields",
            "Point",
            "Point16",
            "PolyTextEntry",
            "PolyTextOut",
            "RecordData",
            "RecordSpan",
            "Rect",
            "RegionData",
            "ScaleFactors",
            "SerializeError",
            "SerializeLimits",
            "Size",
            "TriVertex",
            "XForm",
            "detect_format",
            "opaque_prefix_len",
            "parse",
            "serialize",
            "__version__",
        ],
    )?;
    Ok(())
}
