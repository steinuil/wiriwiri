use std::ffi::CString;

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::property::{Color, Decode, DefaultOr, GetProperty, SetProperty};

macro_rules! plain_property {
    ($t:ident: Self = $name:expr; impl $trait:ident $(+ $trait2:ident)*) => {
        impl crate::property::PlainProperty for $t {
            type Value = Self;

            type Codec = $crate::property::PlainCodec;

            const NAME: &'static ::std::ffi::CStr = $name;
        }

        impl $trait for $t {}

        $(
            impl $trait2 for $t {}
        )*
    };

    ($t:ident: $value:ty = $name:expr; impl $trait:ident $(+ $trait2:ident)*) => {
        pub struct $t;

        impl crate::property::PlainProperty for $t {
            type Value = $value;

            type Codec = $crate::property::PlainCodec;

            const NAME: &'static ::std::ffi::CStr = $name;
        }

        impl $trait for $t {}

        $(
            impl $trait2 for $t {}
        )*
    };

    ($t:ident: $value:ty as $codec:ty = $name:expr; impl $trait:ident $(+ $trait2:ident)*) => {
        pub struct $t;

        impl crate::property::PlainProperty for $t {
            type Value = $value;

            type Codec = $codec;

            const NAME: &'static ::std::ffi::CStr = $name;
        }

        impl $trait for $t {}

        $(
            impl $trait2 for $t {}
        )*
    };
}

pub struct OrNo;

impl<T: DeserializeOwned> Decode<Option<T>> for OrNo {
    fn decode<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw<T> {
            No(No),
            Value(T),
        }

        #[derive(Deserialize)]
        enum No {
            #[serde(rename = "no")]
            No,
        }

        Ok(match Raw::<T>::deserialize(deserializer)? {
            Raw::No(No::No) => None,
            Raw::Value(v) => Some(v),
        })
    }
}

include!("properties.gen.rs");

plain_property!(FilenameNoExt: CString = c"filename/no-ext"; impl GetProperty);

plain_property!(ClipboardText: CString = c"clipboard/text"; impl GetProperty + SetProperty);
plain_property!(ClipboardTextPrimary: CString = c"clipboard/text-primary"; impl GetProperty + SetProperty);

plain_property!(TermSizeW: i64 = c"term-size/w"; impl GetProperty);
plain_property!(TermSizeH: i64 = c"term-size/h"; impl GetProperty);

plain_property!(WorkingDirectory: CString = c"working-directory"; impl GetProperty);
