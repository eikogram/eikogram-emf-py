//! Typed font payload classes (EMR_CREATEFONTINDIRECTW and its variants).

use pyo3::prelude::*;

use ::eikogram_emf as emf;

use crate::payload::or_default;

/// The 92-byte LOGFONTW payload. `face_name` holds 32 UTF-16 code units.
#[pyclass(name = "LogFont", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PyLogFont {
    #[pyo3(get, set)]
    pub height: i32,
    #[pyo3(get, set)]
    pub width: i32,
    #[pyo3(get, set)]
    pub escapement: i32,
    #[pyo3(get, set)]
    pub orientation: i32,
    #[pyo3(get, set)]
    pub weight: i32,
    #[pyo3(get, set)]
    pub italic: u8,
    #[pyo3(get, set)]
    pub underline: u8,
    #[pyo3(get, set)]
    pub strike_out: u8,
    #[pyo3(get, set)]
    pub char_set: u8,
    #[pyo3(get, set)]
    pub out_precision: u8,
    #[pyo3(get, set)]
    pub clip_precision: u8,
    #[pyo3(get, set)]
    pub quality: u8,
    #[pyo3(get, set)]
    pub pitch_and_family: u8,
    pub face_name: [u16; 32],
}

impl PyLogFont {
    pub fn from_core(font: &emf::LogFont) -> Self {
        Self {
            height: font.height,
            width: font.width,
            escapement: font.escapement,
            orientation: font.orientation,
            weight: font.weight,
            italic: font.italic,
            underline: font.underline,
            strike_out: font.strike_out,
            char_set: font.char_set,
            out_precision: font.out_precision,
            clip_precision: font.clip_precision,
            quality: font.quality,
            pitch_and_family: font.pitch_and_family,
            face_name: font.face_name,
        }
    }

    pub fn to_core(&self) -> emf::LogFont {
        emf::LogFont {
            height: self.height,
            width: self.width,
            escapement: self.escapement,
            orientation: self.orientation,
            weight: self.weight,
            italic: self.italic,
            underline: self.underline,
            strike_out: self.strike_out,
            char_set: self.char_set,
            out_precision: self.out_precision,
            clip_precision: self.clip_precision,
            quality: self.quality,
            pitch_and_family: self.pitch_and_family,
            face_name: self.face_name,
        }
    }
}

#[pymethods]
impl PyLogFont {
    #[new]
    #[pyo3(signature = (
        height = 0,
        width = 0,
        escapement = 0,
        orientation = 0,
        weight = 0,
        italic = 0,
        underline = 0,
        strike_out = 0,
        char_set = 0,
        out_precision = 0,
        clip_precision = 0,
        quality = 0,
        pitch_and_family = 0,
        face_name = None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u8,
        underline: u8,
        strike_out: u8,
        char_set: u8,
        out_precision: u8,
        clip_precision: u8,
        quality: u8,
        pitch_and_family: u8,
        face_name: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        Ok(Self {
            height,
            width,
            escapement,
            orientation,
            weight,
            italic,
            underline,
            strike_out,
            char_set,
            out_precision,
            clip_precision,
            quality,
            pitch_and_family,
            face_name: match face_name {
                Some(value) => crate::fields::u16_units_n::<32>(value, "face_name")?,
                None => [0u16; 32],
            },
        })
    }

    /// The 32 UTF-16 code units of the face name.
    #[getter]
    fn face_name(&self) -> Vec<u16> {
        self.face_name.to_vec()
    }

    /// A `str` becomes UTF-16 code units; a sequence of integers is taken as units.
    #[setter]
    fn set_face_name(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.face_name = crate::fields::u16_units_n::<32>(value, "face_name")?;
        Ok(())
    }

    fn __repr__(&self) -> String {
        format!(
            "LogFont(height={}, width={}, weight={}, face_name={:?})",
            self.height, self.width, self.weight, self.face_name
        )
    }
}

/// The extended LOGFONTW layout (EMR_CREATEFONTINDIRECTW with full name,
/// style and script names).
#[pyclass(name = "LogFontEx", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyLogFontEx {
    #[pyo3(get, set)]
    pub log_font: Py<PyLogFont>,
    pub full_name: [u16; 64],
    pub style: [u16; 32],
    pub script: [u16; 32],
}

impl PyLogFontEx {
    pub fn from_core(py: Python<'_>, font: &emf::LogFontEx) -> PyResult<Self> {
        Ok(Self {
            log_font: Py::new(py, PyLogFont::from_core(&font.log_font))?,
            full_name: font.full_name,
            style: font.style,
            script: font.script,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::LogFontEx {
        emf::LogFontEx {
            log_font: self.log_font.borrow(py).to_core(),
            full_name: self.full_name,
            style: self.style,
            script: self.script,
        }
    }
}

#[pymethods]
impl PyLogFontEx {
    #[new]
    #[pyo3(signature = (log_font = None, full_name = None, style = None, script = None))]
    fn new(
        py: Python<'_>,
        log_font: Option<Py<PyLogFont>>,
        full_name: Option<&Bound<'_, PyAny>>,
        style: Option<&Bound<'_, PyAny>>,
        script: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        Ok(Self {
            log_font: or_default(py, log_font)?,
            full_name: match full_name {
                Some(value) => crate::fields::u16_units_n::<64>(value, "full_name")?,
                None => [0u16; 64],
            },
            style: match style {
                Some(value) => crate::fields::u16_units_n::<32>(value, "style")?,
                None => [0u16; 32],
            },
            script: match script {
                Some(value) => crate::fields::u16_units_n::<32>(value, "script")?,
                None => [0u16; 32],
            },
        })
    }

    #[getter]
    fn full_name(&self) -> Vec<u16> {
        self.full_name.to_vec()
    }

    #[setter]
    fn set_full_name(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.full_name = crate::fields::u16_units_n::<64>(value, "full_name")?;
        Ok(())
    }

    #[getter]
    fn style(&self) -> Vec<u16> {
        self.style.to_vec()
    }

    #[setter]
    fn set_style(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.style = crate::fields::u16_units_n::<32>(value, "style")?;
        Ok(())
    }

    #[getter]
    fn script(&self) -> Vec<u16> {
        self.script.to_vec()
    }

    #[setter]
    fn set_script(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.script = crate::fields::u16_units_n::<32>(value, "script")?;
        Ok(())
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyLogFontEx>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        format!("LogFontEx(full_name={:?})", self.full_name)
    }
}

/// The PANOSE font descriptor layout.
#[pyclass(name = "LogFontPanose", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyLogFontPanose {
    #[pyo3(get, set)]
    pub encoded_size: usize,
    #[pyo3(get, set)]
    pub log_font: Py<PyLogFont>,
    pub full_name: [u16; 64],
    pub style: [u16; 32],
    #[pyo3(get, set)]
    pub version: u32,
    #[pyo3(get, set)]
    pub style_size: u32,
    #[pyo3(get, set)]
    pub match_value: u32,
    #[pyo3(get, set)]
    pub reserved: u32,
    pub vendor_id: [u8; 4],
    #[pyo3(get, set)]
    pub culture: u32,
    pub panose: [u8; 10],
    pub padding: [u8; 2],
}

impl PyLogFontPanose {
    pub fn from_core(py: Python<'_>, font: &emf::LogFontPanose) -> PyResult<Self> {
        Ok(Self {
            encoded_size: font.encoded_size,
            log_font: Py::new(py, PyLogFont::from_core(&font.log_font))?,
            full_name: font.full_name,
            style: font.style,
            version: font.version,
            style_size: font.style_size,
            match_value: font.match_value,
            reserved: font.reserved,
            vendor_id: font.vendor_id,
            culture: font.culture,
            panose: font.panose,
            padding: font.padding,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::LogFontPanose {
        emf::LogFontPanose {
            encoded_size: self.encoded_size,
            log_font: self.log_font.borrow(py).to_core(),
            full_name: self.full_name,
            style: self.style,
            version: self.version,
            style_size: self.style_size,
            match_value: self.match_value,
            reserved: self.reserved,
            vendor_id: self.vendor_id,
            culture: self.culture,
            panose: self.panose,
            padding: self.padding,
        }
    }
}

#[pymethods]
impl PyLogFontPanose {
    #[new]
    #[pyo3(signature = (
        encoded_size = 0,
        log_font = None,
        full_name = None,
        style = None,
        version = 0,
        style_size = 0,
        match_value = 0,
        reserved = 0,
        vendor_id = None,
        culture = 0,
        panose = None,
        padding = None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python<'_>,
        encoded_size: usize,
        log_font: Option<Py<PyLogFont>>,
        full_name: Option<&Bound<'_, PyAny>>,
        style: Option<&Bound<'_, PyAny>>,
        version: u32,
        style_size: u32,
        match_value: u32,
        reserved: u32,
        vendor_id: Option<&Bound<'_, PyAny>>,
        culture: u32,
        panose: Option<&Bound<'_, PyAny>>,
        padding: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        Ok(Self {
            encoded_size,
            log_font: or_default(py, log_font)?,
            full_name: match full_name {
                Some(value) => crate::fields::u16_units_n::<64>(value, "full_name")?,
                None => [0u16; 64],
            },
            style: match style {
                Some(value) => crate::fields::u16_units_n::<32>(value, "style")?,
                None => [0u16; 32],
            },
            version,
            style_size,
            match_value,
            reserved,
            vendor_id: match vendor_id {
                Some(value) => crate::fields::u8_units_n::<4>(value, "vendor_id")?,
                None => [0u8; 4],
            },
            culture,
            panose: match panose {
                Some(value) => crate::fields::u8_units_n::<10>(value, "panose")?,
                None => [0u8; 10],
            },
            padding: match padding {
                Some(value) => crate::fields::u8_units_n::<2>(value, "padding")?,
                None => [0u8; 2],
            },
        })
    }

    #[getter]
    fn full_name(&self) -> Vec<u16> {
        self.full_name.to_vec()
    }

    #[setter]
    fn set_full_name(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.full_name = crate::fields::u16_units_n::<64>(value, "full_name")?;
        Ok(())
    }

    #[getter]
    fn style(&self) -> Vec<u16> {
        self.style.to_vec()
    }

    #[setter]
    fn set_style(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.style = crate::fields::u16_units_n::<32>(value, "style")?;
        Ok(())
    }

    #[getter]
    fn vendor_id(&self) -> Vec<u8> {
        self.vendor_id.to_vec()
    }

    #[setter]
    fn set_vendor_id(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.vendor_id = crate::fields::u8_units_n::<4>(value, "vendor_id")?;
        Ok(())
    }

    #[getter]
    fn panose(&self) -> Vec<u8> {
        self.panose.to_vec()
    }

    #[setter]
    fn set_panose(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.panose = crate::fields::u8_units_n::<10>(value, "panose")?;
        Ok(())
    }

    #[getter]
    fn padding(&self) -> Vec<u8> {
        self.padding.to_vec()
    }

    #[setter]
    fn set_padding(&mut self, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.padding = crate::fields::u8_units_n::<2>(value, "padding")?;
        Ok(())
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyLogFontPanose>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        format!(
            "LogFontPanose(encoded_size={}, version={})",
            self.encoded_size, self.version
        )
    }
}

/// The DESIGNVECTOR of an EMR_CREATEFONTINDIRECTW extended font.
#[pyclass(name = "DesignVector", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PyDesignVector {
    #[pyo3(get, set)]
    pub signature: u32,
    #[pyo3(get, set)]
    pub values: Vec<i32>,
}

impl PyDesignVector {
    pub fn from_core(vector: &emf::DesignVector) -> Self {
        Self {
            signature: vector.signature,
            values: vector.values.clone(),
        }
    }

    pub fn to_core(&self) -> emf::DesignVector {
        emf::DesignVector {
            signature: self.signature,
            values: self.values.clone(),
        }
    }
}

#[pymethods]
impl PyDesignVector {
    #[new]
    #[pyo3(signature = (signature = 0, values = None))]
    fn new(signature: u32, values: Option<Vec<i32>>) -> Self {
        Self {
            signature,
            values: values.unwrap_or_default(),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "DesignVector(signature={}, values={})",
            self.signature,
            self.values.len()
        )
    }
}

/// An extended LOGFONTW plus its design vector.
#[pyclass(name = "LogFontExDv", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyLogFontExDv {
    #[pyo3(get, set)]
    pub log_font_ex: Py<PyLogFontEx>,
    #[pyo3(get, set)]
    pub design_vector: Py<PyDesignVector>,
}

impl PyLogFontExDv {
    pub fn from_core(py: Python<'_>, font: &emf::LogFontExDv) -> PyResult<Self> {
        Ok(Self {
            log_font_ex: Py::new(py, PyLogFontEx::from_core(py, &font.log_font_ex)?)?,
            design_vector: Py::new(py, PyDesignVector::from_core(&font.design_vector))?,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> emf::LogFontExDv {
        emf::LogFontExDv {
            log_font_ex: self.log_font_ex.borrow(py).to_core(py),
            design_vector: self.design_vector.borrow(py).to_core(),
        }
    }
}

#[pymethods]
impl PyLogFontExDv {
    #[new]
    #[pyo3(signature = (log_font_ex = None, design_vector = None))]
    fn new(
        py: Python<'_>,
        log_font_ex: Option<Py<PyLogFontEx>>,
        design_vector: Option<Py<PyDesignVector>>,
    ) -> PyResult<Self> {
        let log_font_ex = match log_font_ex {
            Some(value) => value,
            None => Py::new(
                py,
                PyLogFontEx {
                    log_font: Py::new(py, PyLogFont::default())?,
                    full_name: [0u16; 64],
                    style: [0u16; 32],
                    script: [0u16; 32],
                },
            )?,
        };
        Ok(Self {
            log_font_ex,
            design_vector: or_default(py, design_vector)?,
        })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyLogFontExDv>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py) == other.to_core(py))
    }

    fn __repr__(&self) -> String {
        "LogFontExDv()".to_string()
    }
}

/// One of the three font layouts carried by EMR_CREATEFONTINDIRECTW.
#[pyclass(name = "Font", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyFont {
    kind: u8,
    log_font: Option<Py<PyLogFont>>,
    panose: Option<Py<PyLogFontPanose>>,
    ex_dv: Option<Py<PyLogFontExDv>>,
}

impl PyFont {
    pub fn from_core(py: Python<'_>, font: &emf::Font) -> PyResult<Self> {
        match font {
            emf::Font::LogFont(font) => Ok(Self {
                kind: 0,
                log_font: Some(Py::new(py, PyLogFont::from_core(font))?),
                panose: None,
                ex_dv: None,
            }),
            emf::Font::Panose(font) => Ok(Self {
                kind: 1,
                log_font: None,
                panose: Some(Py::new(py, PyLogFontPanose::from_core(py, font)?)?),
                ex_dv: None,
            }),
            emf::Font::ExDv(font) => Ok(Self {
                kind: 2,
                log_font: None,
                panose: None,
                ex_dv: Some(Py::new(py, PyLogFontExDv::from_core(py, font)?)?),
            }),
        }
    }

    pub fn to_core(&self, py: Python<'_>) -> PyResult<emf::Font> {
        match self.kind {
            0 => Ok(emf::Font::LogFont(
                self.log_font
                    .as_ref()
                    .ok_or_else(|| crate::EmfError::new_err("font payload is missing"))?
                    .borrow(py)
                    .to_core(),
            )),
            1 => Ok(emf::Font::Panose(
                self.panose
                    .as_ref()
                    .ok_or_else(|| crate::EmfError::new_err("font payload is missing"))?
                    .borrow(py)
                    .to_core(py),
            )),
            _ => Ok(emf::Font::ExDv(
                self.ex_dv
                    .as_ref()
                    .ok_or_else(|| crate::EmfError::new_err("font payload is missing"))?
                    .borrow(py)
                    .to_core(py),
            )),
        }
    }
}

#[pymethods]
impl PyFont {
    #[new]
    #[pyo3(signature = (kind, log_font = None, panose = None, ex_dv = None))]
    fn new(
        kind: &str,
        log_font: Option<Py<PyLogFont>>,
        panose: Option<Py<PyLogFontPanose>>,
        ex_dv: Option<Py<PyLogFontExDv>>,
    ) -> PyResult<Self> {
        match kind {
            "log_font" => {
                if panose.is_some() || ex_dv.is_some() {
                    return Err(crate::payload::py_value_error(
                        "Font(kind='log_font') takes the log_font argument only",
                    ));
                }
                let log_font = log_font.ok_or_else(|| {
                    crate::payload::py_value_error("Font(kind='log_font') requires log_font")
                })?;
                Ok(Self {
                    kind: 0,
                    log_font: Some(log_font),
                    panose: None,
                    ex_dv: None,
                })
            }
            "panose" => {
                if log_font.is_some() || ex_dv.is_some() {
                    return Err(crate::payload::py_value_error(
                        "Font(kind='panose') takes the panose argument only",
                    ));
                }
                let panose = panose.ok_or_else(|| {
                    crate::payload::py_value_error("Font(kind='panose') requires panose")
                })?;
                Ok(Self {
                    kind: 1,
                    log_font: None,
                    panose: Some(panose),
                    ex_dv: None,
                })
            }
            "ex_dv" => {
                if log_font.is_some() || panose.is_some() {
                    return Err(crate::payload::py_value_error(
                        "Font(kind='ex_dv') takes the ex_dv argument only",
                    ));
                }
                let ex_dv = ex_dv.ok_or_else(|| {
                    crate::payload::py_value_error("Font(kind='ex_dv') requires ex_dv")
                })?;
                Ok(Self {
                    kind: 2,
                    log_font: None,
                    panose: None,
                    ex_dv: Some(ex_dv),
                })
            }
            other => Err(crate::payload::py_value_error(format!(
                "unknown font kind {other:?} (expected 'log_font', 'panose' or 'ex_dv')"
            ))),
        }
    }

    #[getter]
    fn kind(&self) -> &'static str {
        match self.kind {
            0 => "log_font",
            1 => "panose",
            _ => "ex_dv",
        }
    }

    #[getter]
    fn log_font(&self) -> Option<Py<PyLogFont>> {
        self.log_font.clone()
    }

    #[getter]
    fn panose(&self) -> Option<Py<PyLogFontPanose>> {
        self.panose.clone()
    }

    #[getter]
    fn ex_dv(&self) -> Option<Py<PyLogFontExDv>> {
        self.ex_dv.clone()
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyFont>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py).ok() == other.to_core(py).ok())
    }

    fn __repr__(&self) -> String {
        format!("Font(kind={:?})", self.kind())
    }
}

/// EMR_CREATEFONTINDIRECTW: the object handle and the font layout.
#[pyclass(name = "FontRecord", module = "eikogram_emf", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyFontRecord {
    #[pyo3(get, set)]
    pub ih_object: u32,
    #[pyo3(get, set)]
    pub font: Py<PyFont>,
}

impl PyFontRecord {
    pub fn from_core(py: Python<'_>, record: &emf::FontRecord) -> PyResult<Self> {
        Ok(Self {
            ih_object: record.ih_object,
            font: Py::new(py, PyFont::from_core(py, &record.font)?)?,
        })
    }

    pub fn to_core(&self, py: Python<'_>) -> PyResult<emf::FontRecord> {
        Ok(emf::FontRecord {
            ih_object: self.ih_object,
            font: self.font.borrow(py).to_core(py)?,
        })
    }
}

#[pymethods]
impl PyFontRecord {
    #[new]
    #[pyo3(signature = (ih_object = 0, font = None))]
    fn new(py: Python<'_>, ih_object: u32, font: Option<Py<PyFont>>) -> PyResult<Self> {
        let font = match font {
            Some(value) => value,
            None => Py::new(
                py,
                PyFont {
                    kind: 0,
                    log_font: Some(Py::new(py, PyLogFont::default())?),
                    panose: None,
                    ex_dv: None,
                },
            )?,
        };
        Ok(Self { ih_object, font })
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let Ok(other) = other.extract::<PyRef<'_, PyFontRecord>>() else {
            return Ok(false);
        };
        Ok(self.to_core(py).ok() == other.to_core(py).ok())
    }

    fn __repr__(&self) -> String {
        format!("FontRecord(ih_object={})", self.ih_object)
    }
}
