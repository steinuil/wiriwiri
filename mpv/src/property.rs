use std::{borrow::Cow, ffi::CStr, fmt};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

pub trait Property {
    type Value;

    type Params: ?Sized;

    fn name(params: &Self::Params) -> Cow<'static, CStr>;
}

pub trait GetProperty: Property<Value: DeserializeOwned> {}
pub trait SetProperty: Property<Value: Serialize> {}

pub trait PlainProperty {
    type Value;

    const NAME: &'static CStr;
}

impl<P: PlainProperty> Property for P {
    type Value = P::Value;

    type Params = ();

    fn name((): &()) -> Cow<'static, CStr> {
        Cow::Borrowed(P::NAME)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub alpha: u8,
}

impl Color {
    pub fn parse(c: &str) -> Option<Color> {
        if c.len() != 9 {
            return None;
        }

        if c.as_bytes()[0] != b'#' {
            return None;
        }

        if !c.bytes().skip(1).all(|b| b.is_ascii_hexdigit()) {
            return None;
        }

        let alpha = u8::from_str_radix(&c[1..3], 16).ok()?;
        let r = u8::from_str_radix(&c[3..5], 16).ok()?;
        let g = u8::from_str_radix(&c[5..7], 16).ok()?;
        let b = u8::from_str_radix(&c[7..9], 16).ok()?;

        Some(Color { alpha, r, g, b })
    }
}

#[test]
fn test_parse_color() {
    assert_eq!(
        Some(Color {
            alpha: 0xFF,
            r: 0xFA,
            g: 0xBD,
            b: 0x2F
        }),
        Color::parse("#FFFABD2F")
    );
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "#{:02x}{:02x}{:02x}{:02x}",
            self.alpha, self.r, self.g, self.b
        )
    }
}

impl Serialize for Color {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Color::parse(&String::deserialize(deserializer)?).ok_or(serde::de::Error::custom(
            "expected a color in the #AARRGGBB format",
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DefaultOr<T> {
    #[serde(rename = "default")]
    Default,

    #[serde(untagged)]
    Value(T),
}

impl<T> From<DefaultOr<T>> for Option<T> {
    fn from(value: DefaultOr<T>) -> Self {
        match value {
            DefaultOr::Default => None,
            DefaultOr::Value(v) => Some(v),
        }
    }
}

impl<T> From<Option<T>> for DefaultOr<T> {
    fn from(value: Option<T>) -> Self {
        match value {
            Some(v) => DefaultOr::Value(v),
            None => DefaultOr::Default,
        }
    }
}
