//! Helpers for keyword-driven union constructors and Python value coercion.

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};

use ::eikogram_emf as emf;

use crate::payload::PyRegionData;
use crate::values::{
    PyColorRef, PyPaletteEntry, PyPoint, PyPoint16, PyRect, PyScaleFactors, PySize, PyXForm,
};

/// Keyword fields of a union constructor such as `RecordData(kind, **fields)`.
///
/// Fields are removed as they are consumed so that leftover keys surface as an
/// unexpected-field `TypeError`.
pub(crate) struct Fields<'py> {
    dict: Bound<'py, PyDict>,
    label: &'static str,
    kind: String,
}

impl<'py> Fields<'py> {
    pub(crate) fn new(
        py: Python<'py>,
        kwargs: Option<Bound<'py, PyDict>>,
        label: &'static str,
        kind: &str,
    ) -> Self {
        Self {
            dict: kwargs.unwrap_or_else(|| PyDict::new(py)),
            label,
            kind: kind.to_string(),
        }
    }

    pub(crate) fn take(&self, name: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
        let value = self.dict.get_item(name)?;
        if value.is_some() {
            self.dict.del_item(name)?;
        }
        Ok(value)
    }

    pub(crate) fn required(&self, name: &str) -> PyResult<Bound<'py, PyAny>> {
        self.take(name)?.ok_or_else(|| {
            PyTypeError::new_err(format!(
                "missing field {name:?} for {} kind {:?}",
                self.label, self.kind
            ))
        })
    }

    /// Fail when unconsumed keyword fields remain.
    pub(crate) fn finish(&self) -> PyResult<()> {
        if self.dict.is_empty() {
            return Ok(());
        }
        let mut names = Vec::new();
        for key in self.dict.keys() {
            names.push(
                key.extract::<String>()
                    .unwrap_or_else(|_| "<field>".to_string()),
            );
        }
        Err(PyTypeError::new_err(format!(
            "unexpected field(s) {} for {} kind {:?}",
            names.join(", "),
            self.label,
            self.kind
        )))
    }
}

/// Accept a sequence of integers, `bytes`, or a `str` (as UTF-16 code units).
pub(crate) fn text_units(value: &Bound<'_, PyAny>) -> PyResult<Vec<u32>> {
    if let Ok(text) = value.cast::<PyString>() {
        return Ok(text.to_str()?.encode_utf16().map(u32::from).collect());
    }
    value.extract::<Vec<u32>>()
}

/// A fixed-length UTF-16 code unit array: a `str` or a sequence of integers,
/// zero-padded to `N` units.
pub(crate) fn u16_units_n<const N: usize>(
    value: &Bound<'_, PyAny>,
    name: &str,
) -> PyResult<[u16; N]> {
    let units: Vec<u16> = if let Ok(text) = value.cast::<PyString>() {
        text.to_str()?.encode_utf16().collect()
    } else {
        value.extract::<Vec<u16>>()?
    };
    if units.len() > N {
        return Err(crate::EmfError::new_err(format!(
            "{name} must be at most {N} UTF-16 code units, got {}",
            units.len()
        )));
    }
    let mut out = [0u16; N];
    out[..units.len()].copy_from_slice(&units);
    Ok(out)
}

/// A fixed-length byte array: `bytes`, a `str` (UTF-8) or a sequence of
/// integers, zero-padded to `N` bytes.
pub(crate) fn u8_units_n<const N: usize>(
    value: &Bound<'_, PyAny>,
    name: &str,
) -> PyResult<[u8; N]> {
    let units: Vec<u8> = if let Ok(text) = value.cast::<PyString>() {
        text.to_str()?.as_bytes().to_vec()
    } else {
        value.extract::<Vec<u8>>()?
    };
    if units.len() > N {
        return Err(crate::EmfError::new_err(format!(
            "{name} must be at most {N} bytes, got {}",
            units.len()
        )));
    }
    let mut out = [0u8; N];
    out[..units.len()].copy_from_slice(&units);
    Ok(out)
}

// ---------------------------------------------------------------------------
// Core-value extraction helpers used by the union constructors.
// ---------------------------------------------------------------------------

pub(crate) fn rect_value(value: &Bound<'_, PyAny>) -> PyResult<emf::Rect> {
    Ok(value.extract::<PyRef<'_, PyRect>>()?.to_core())
}

pub(crate) fn point_value(value: &Bound<'_, PyAny>) -> PyResult<emf::Point> {
    Ok(value.extract::<PyRef<'_, PyPoint>>()?.to_core())
}

pub(crate) fn size_value(value: &Bound<'_, PyAny>) -> PyResult<emf::Size> {
    Ok(value.extract::<PyRef<'_, PySize>>()?.to_core())
}

pub(crate) fn color_value(value: &Bound<'_, PyAny>) -> PyResult<emf::ColorRef> {
    Ok(value.extract::<PyRef<'_, PyColorRef>>()?.to_core())
}

pub(crate) fn scale_value(value: &Bound<'_, PyAny>) -> PyResult<emf::ScaleFactors> {
    Ok(value.extract::<PyRef<'_, PyScaleFactors>>()?.to_core())
}

pub(crate) fn xform_value(value: &Bound<'_, PyAny>) -> PyResult<emf::XForm> {
    Ok(value.extract::<PyRef<'_, PyXForm>>()?.to_core())
}

pub(crate) fn region_value(py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<emf::RegionData> {
    Ok(value.extract::<PyRef<'_, PyRegionData>>()?.to_core(py))
}

pub(crate) fn points_value(value: &Bound<'_, PyAny>) -> PyResult<Vec<emf::Point>> {
    let items = value.extract::<Vec<PyRef<'_, PyPoint>>>()?;
    Ok(items.iter().map(|point| point.to_core()).collect())
}

pub(crate) fn points16_value(value: &Bound<'_, PyAny>) -> PyResult<Vec<emf::Point16>> {
    let items = value.extract::<Vec<PyRef<'_, PyPoint16>>>()?;
    Ok(items.iter().map(|point| point.to_core()).collect())
}

pub(crate) fn palette_entries_value(value: &Bound<'_, PyAny>) -> PyResult<Vec<emf::PaletteEntry>> {
    let items = value.extract::<Vec<PyRef<'_, PyPaletteEntry>>>()?;
    Ok(items.iter().map(|entry| entry.to_core()).collect())
}

/// A byte payload: `bytes`/`bytearray`/integers, or a `str` encoded as UTF-8.
pub(crate) fn bytes_value(value: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
    if let Ok(text) = value.cast::<PyString>() {
        return Ok(text.to_str()?.as_bytes().to_vec());
    }
    value.extract::<Vec<u8>>()
}
