use std::{ffi::CStr, path::Path, ptr::NonNull};

use crate::{
    MpvError,
    node::{self, MpvOwnedNode, NodeRef},
    property::{GetProperty, SetProperty},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to create mpv client API handle")]
    Create,

    #[error("config file not found")]
    ConfigFileNotFound,

    #[error("failed to load config file")]
    LoadConfigFile,

    #[error("property not found")]
    PropertyNotFound,
}

pub struct Handle(NonNull<mpv_sys::mpv_handle>);

unsafe impl Send for Handle {}

impl Handle {
    fn new() -> Result<Self, Error> {
        Ok(Self(
            NonNull::new(unsafe { mpv_sys::mpv_create() }).ok_or(Error::Create)?,
        ))
    }

    fn as_ptr(&self) -> *mut mpv_sys::mpv_handle {
        self.0.as_ptr()
    }

    /// Returns the name of this client handle.
    ///
    /// Every client has its own unique name, which is mostly used for user interface purposes.
    pub fn client_name(&self) -> &CStr {
        unsafe { CStr::from_ptr(mpv_sys::mpv_client_name(self.as_ptr())) }
    }

    /// Returns the ID of this client handle.
    ///
    /// Every client has its own unique ID. This ID is never reused by the core,
    /// even if the `mpv_handle` at hand gets destroyed and new handles
    /// get allocated.
    ///
    /// IDs are never 0 nor negative.
    pub fn client_id(&self) -> i64 {
        unsafe { mpv_sys::mpv_client_id(self.as_ptr()) }
    }

    pub fn get_time_ns(&self) -> i64 {
        unsafe { mpv_sys::mpv_get_time_ns(self.as_ptr()) }
    }

    pub fn get_time_us(&self) -> i64 {
        unsafe { mpv_sys::mpv_get_time_us(self.as_ptr()) }
    }

    pub fn get<T: GetProperty<Params = ()>>(&self) -> Result<T::Value, Error> {
        let mut node = node::empty();

        let res = MpvError::result(unsafe {
            mpv_sys::mpv_get_property(
                self.as_ptr(),
                T::name(&()).as_ptr(),
                mpv_sys::MPV_FORMAT_NODE,
                (&raw mut node).cast(),
            )
        });

        match res {
            Ok(_) => {}
            Err(MpvError::PropertyNotFound) => return Err(Error::PropertyNotFound),
            Err(e) => panic!("unexpected error: {e}"),
        }

        Ok(unsafe { MpvOwnedNode::from_raw(node) }
            .deserialize()
            .unwrap())
    }

    pub fn get_property<T: serde::de::DeserializeOwned>(&self, name: &CStr) -> Result<T, Error> {
        let mut node = node::empty();

        let res = MpvError::result(unsafe {
            mpv_sys::mpv_get_property(
                self.as_ptr(),
                name.as_ptr(),
                mpv_sys::MPV_FORMAT_NODE,
                (&raw mut node).cast(),
            )
        });

        match res {
            Ok(_) => {}
            Err(MpvError::PropertyNotFound) => return Err(Error::PropertyNotFound),
            Err(e) => panic!("unexpected error: {e}"),
        }

        Ok(unsafe { MpvOwnedNode::from_raw(node) }
            .deserialize()
            .unwrap())
    }

    fn load_config_file<P: AsRef<Path>>(&self, path: P) -> Result<(), Error> {
        let res = MpvError::result(unsafe {
            mpv_sys::mpv_load_config_file(
                self.as_ptr(),
                path.as_ref().as_os_str().as_encoded_bytes().as_ptr().cast(),
            )
        });

        match res {
            Ok(_) => Ok(()),
            Err(MpvError::InvalidParameter) => Err(Error::ConfigFileNotFound),
            Err(_) => Err(Error::LoadConfigFile),
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            mpv_sys::mpv_terminate_destroy(self.as_ptr());
        }
    }
}

pub struct Builder {
    handle: Handle,
}

impl Builder {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            handle: Handle::new()?,
        })
    }

    pub fn build(self) -> Result<Client, MpvError> {
        MpvError::result(unsafe { mpv_sys::mpv_initialize(self.handle.as_ptr()) })?;

        Ok(Client {
            handle: self.handle,
        })
    }
}

pub struct Client {
    handle: Handle,
}

impl std::ops::Deref for Client {
    type Target = Handle;

    fn deref(&self) -> &Self::Target {
        &self.handle
    }
}

#[test]
fn test_mpv_get_property() {
    use std::path::PathBuf;

    let client = Builder::new().unwrap().build().unwrap();

    let scale: f64 = client.get_property(c"sub-scale").unwrap();
    assert_eq!(1.0, scale);

    let config_dir: PathBuf = client.get_property(c"config-dir").unwrap();
    assert_eq!(PathBuf::new(), config_dir);

    let selected_color: String = client.get_property(c"osd-selected-color").unwrap();
    assert_eq!(selected_color, "#FFFABD2F");

    let selected_color = client
        .get::<crate::options_generated::OsdSelectedColor>()
        .unwrap();
    assert_eq!(
        selected_color,
        crate::property::Color {
            r: 0xFA,
            g: 0xBD,
            b: 0x2F,
            alpha: 0xFF,
        }
    );

    let duration = client.get::<crate::properties::Duration>().unwrap();
    assert_eq!(duration, "");
}
