//! Scalar value types mirroring the core EMF model's plain structs.
//!
//! Each Python class mirrors a `#[derive(Clone, PartialEq)]` struct of the
//! `eikogram-emf` crate: the same field names (in Python, the same attribute
//! names), value equality and a constructor with defaults.

use pyo3::prelude::*;

use ::eikogram_emf as emf;

macro_rules! int_class {
    (
        $rust:ident as $python:literal {
            $($field:ident : $ty:ty),+ $(,)?
        }
    ) => {
        #[pyclass(name = $python, module = "eikogram_emf", eq, from_py_object)]
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct $rust {
            $(
                #[pyo3(get, set)]
                pub $field: $ty,
            )+
        }

        #[pymethods]
        impl $rust {
            #[new]
            #[pyo3(signature = ($($field = Default::default()),+))]
            #[allow(clippy::too_many_arguments)]
            fn new($($field: $ty),+) -> Self {
                Self { $($field),+ }
            }

            fn __repr__(&self) -> String {
                let fields = vec![$(format!("{}={}", stringify!($field), self.$field)),+];
                format!("{}({})", $python, fields.join(", "))
            }
        }
    };
}

int_class!(
    PyRect as "Rect" {
            left: i32, top: i32, right: i32, bottom: i32,
        }
);

int_class!(
    PySize as "Size" {
            cx: i32, cy: i32,
        }
);

int_class!(
    PyPoint as "Point" {
            x: i32, y: i32,
        }
);

int_class!(
    PyPoint16 as "Point16" {
            x: i16, y: i16,
        }
);

int_class!(
    PyPixelFormatFields as "PixelFormatFields" {
            cb_pixel_format: u32, off_pixel_format: u32, b_open_gl: u32,
        }
);

int_class!(
    PyScaleFactors as "ScaleFactors" {
            x_num: i32, x_denom: i32, y_num: i32, y_denom: i32,
        }
);

int_class!(
    PyColorRef as "ColorRef" {
            red: u8, green: u8, blue: u8, reserved: u8,
        }
);

int_class!(
    PyPaletteEntry as "PaletteEntry" {
            red: u8, green: u8, blue: u8, flags: u8,
        }
);

int_class!(
    PyEofRecord as "EofRecord" {
            n_pal_entries: u32, off_pal_entries: u32, n_size_last: u32,
        }
);

int_class!(
    PyColorAdjustment as "ColorAdjustment" {
            adjustment_size: u16,
            values: u16,
            illuminant_index: u16,
            red_gamma: u16,
            green_gamma: u16,
            blue_gamma: u16,
            reference_black: u16,
            reference_white: u16,
            contrast: i16,
            brightness: i16,
            colorfulness: i16,
            red_green_tint: i16,
        }
);

impl PyRect {
    pub fn from_core(rect: &emf::Rect) -> Self {
        Self {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }

    pub fn to_core(&self) -> emf::Rect {
        emf::Rect {
            left: self.left,
            top: self.top,
            right: self.right,
            bottom: self.bottom,
        }
    }
}

impl PySize {
    pub fn from_core(size: &emf::Size) -> Self {
        Self {
            cx: size.cx,
            cy: size.cy,
        }
    }

    pub fn to_core(&self) -> emf::Size {
        emf::Size {
            cx: self.cx,
            cy: self.cy,
        }
    }
}

impl PyPoint {
    pub fn from_core(point: &emf::Point) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }

    pub fn to_core(&self) -> emf::Point {
        emf::Point {
            x: self.x,
            y: self.y,
        }
    }
}

impl PyPoint16 {
    pub fn from_core(point: &emf::Point16) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }

    pub fn to_core(&self) -> emf::Point16 {
        emf::Point16 {
            x: self.x,
            y: self.y,
        }
    }
}

impl PyPixelFormatFields {
    pub fn from_core(fields: &emf::PixelFormatFields) -> Self {
        Self {
            cb_pixel_format: fields.cb_pixel_format,
            off_pixel_format: fields.off_pixel_format,
            b_open_gl: fields.b_open_gl,
        }
    }

    pub fn to_core(&self) -> emf::PixelFormatFields {
        emf::PixelFormatFields {
            cb_pixel_format: self.cb_pixel_format,
            off_pixel_format: self.off_pixel_format,
            b_open_gl: self.b_open_gl,
        }
    }
}

impl PyScaleFactors {
    pub fn from_core(scale: &emf::ScaleFactors) -> Self {
        Self {
            x_num: scale.x_num,
            x_denom: scale.x_denom,
            y_num: scale.y_num,
            y_denom: scale.y_denom,
        }
    }

    pub fn to_core(&self) -> emf::ScaleFactors {
        emf::ScaleFactors {
            x_num: self.x_num,
            x_denom: self.x_denom,
            y_num: self.y_num,
            y_denom: self.y_denom,
        }
    }
}

impl PyColorRef {
    pub fn from_core(color: &emf::ColorRef) -> Self {
        Self {
            red: color.red,
            green: color.green,
            blue: color.blue,
            reserved: color.reserved,
        }
    }

    pub fn to_core(&self) -> emf::ColorRef {
        emf::ColorRef {
            red: self.red,
            green: self.green,
            blue: self.blue,
            reserved: self.reserved,
        }
    }
}

impl PyPaletteEntry {
    pub fn from_core(entry: &emf::PaletteEntry) -> Self {
        Self {
            red: entry.red,
            green: entry.green,
            blue: entry.blue,
            flags: entry.flags,
        }
    }

    pub fn to_core(&self) -> emf::PaletteEntry {
        emf::PaletteEntry {
            red: self.red,
            green: self.green,
            blue: self.blue,
            flags: self.flags,
        }
    }
}

impl PyEofRecord {
    pub fn from_core(eof: &emf::EofRecord) -> Self {
        Self {
            n_pal_entries: eof.n_pal_entries,
            off_pal_entries: eof.off_pal_entries,
            n_size_last: eof.n_size_last,
        }
    }

    pub fn to_core(&self) -> emf::EofRecord {
        emf::EofRecord {
            n_pal_entries: self.n_pal_entries,
            off_pal_entries: self.off_pal_entries,
            n_size_last: self.n_size_last,
        }
    }
}

impl PyColorAdjustment {
    pub fn from_core(adjustment: &emf::ColorAdjustment) -> Self {
        Self {
            adjustment_size: adjustment.adjustment_size,
            values: adjustment.values,
            illuminant_index: adjustment.illuminant_index,
            red_gamma: adjustment.red_gamma,
            green_gamma: adjustment.green_gamma,
            blue_gamma: adjustment.blue_gamma,
            reference_black: adjustment.reference_black,
            reference_white: adjustment.reference_white,
            contrast: adjustment.contrast,
            brightness: adjustment.brightness,
            colorfulness: adjustment.colorfulness,
            red_green_tint: adjustment.red_green_tint,
        }
    }

    pub fn to_core(&self) -> emf::ColorAdjustment {
        emf::ColorAdjustment {
            adjustment_size: self.adjustment_size,
            values: self.values,
            illuminant_index: self.illuminant_index,
            red_gamma: self.red_gamma,
            green_gamma: self.green_gamma,
            blue_gamma: self.blue_gamma,
            reference_black: self.reference_black,
            reference_white: self.reference_white,
            contrast: self.contrast,
            brightness: self.brightness,
            colorfulness: self.colorfulness,
            red_green_tint: self.red_green_tint,
        }
    }
}

/// World transform coefficients in wire order, retaining every float bit as
/// an IEEE 754 single-precision value (exposed in Python as a `float`).
#[pyclass(name = "XForm", module = "eikogram_emf", eq, from_py_object)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PyXForm {
    #[pyo3(get, set)]
    pub m11: f64,
    #[pyo3(get, set)]
    pub m12: f64,
    #[pyo3(get, set)]
    pub m21: f64,
    #[pyo3(get, set)]
    pub m22: f64,
    #[pyo3(get, set)]
    pub dx: f64,
    #[pyo3(get, set)]
    pub dy: f64,
}

impl PyXForm {
    pub fn from_core(xform: &emf::XForm) -> Self {
        Self {
            m11: f64::from(xform.m11.to_f32()),
            m12: f64::from(xform.m12.to_f32()),
            m21: f64::from(xform.m21.to_f32()),
            m22: f64::from(xform.m22.to_f32()),
            dx: f64::from(xform.dx.to_f32()),
            dy: f64::from(xform.dy.to_f32()),
        }
    }

    pub fn to_core(&self) -> emf::XForm {
        emf::XForm {
            m11: emf::Float32::from_f32(self.m11 as f32),
            m12: emf::Float32::from_f32(self.m12 as f32),
            m21: emf::Float32::from_f32(self.m21 as f32),
            m22: emf::Float32::from_f32(self.m22 as f32),
            dx: emf::Float32::from_f32(self.dx as f32),
            dy: emf::Float32::from_f32(self.dy as f32),
        }
    }
}

#[pymethods]
impl PyXForm {
    #[new]
    #[pyo3(signature = (m11 = 0.0, m12 = 0.0, m21 = 0.0, m22 = 0.0, dx = 0.0, dy = 0.0))]
    fn new(m11: f64, m12: f64, m21: f64, m22: f64, dx: f64, dy: f64) -> Self {
        Self {
            m11,
            m12,
            m21,
            m22,
            dx,
            dy,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "XForm(m11={}, m12={}, m21={}, m22={}, dx={}, dy={})",
            self.m11, self.m12, self.m21, self.m22, self.dx, self.dy
        )
    }
}
