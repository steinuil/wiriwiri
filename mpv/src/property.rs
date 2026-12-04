use std::ffi::CStr;

pub trait Property {
    type Value;

    const NAME: &'static CStr;
}

pub trait GetProperty: Property {}
pub trait SetProperty: Property {}

pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub alpha: u8,
}
