use core::slice;
use std::{
    borrow::Cow,
    ffi::{CStr, CString, c_char, c_int},
    fmt,
    marker::PhantomData,
    mem, ptr,
};

use bumpalo::Bump;
use serde::{
    Deserialize,
    de::{self, IntoDeserializer as _},
};

#[derive(Debug, Clone, thiserror::Error)]
pub enum NodeError {
    #[error("missing field `{0}`")]
    MissingField(String),

    #[error("expected {expected}, got {got}")]
    Mismatch { expected: String, got: String },

    #[error("list length is > i64::MAX")]
    ListTooLong,

    #[error("unknown format: {0}")]
    UnknownFormat(u32),

    #[error("{0}")]
    Custom(String),
}

impl de::Error for NodeError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        NodeError::Custom(msg.to_string())
    }
}

/// A node tree built in Rust.
#[derive(Debug, Clone, PartialEq)]
pub enum Node<'a> {
    None,
    String(Cow<'a, CStr>),
    Flag(bool),
    Int64(i64),
    Double(f64),
    Array(Box<[Node<'a>]>),
    Map(Box<[(Cow<'a, CStr>, Node<'a>)]>),
    ByteArray(Cow<'a, [u8]>),
}

pub trait ToNode {
    fn to_node(&self) -> Node<'_>;
}

impl<'a> From<&'a CStr> for Node<'a> {
    fn from(value: &'a CStr) -> Self {
        Self::String(Cow::Borrowed(value))
    }
}

impl From<CString> for Node<'static> {
    fn from(value: CString) -> Self {
        Self::String(Cow::Owned(value))
    }
}

impl From<bool> for Node<'_> {
    fn from(value: bool) -> Self {
        Self::Flag(value)
    }
}

impl From<i64> for Node<'_> {
    fn from(value: i64) -> Self {
        Self::Int64(value)
    }
}

impl<'a> From<&'a [u8]> for Node<'a> {
    fn from(value: &'a [u8]) -> Self {
        Self::ByteArray(Cow::Borrowed(value))
    }
}

impl<'a> From<Box<[Node<'a>]>> for Node<'a> {
    fn from(value: Box<[Node<'a>]>) -> Self {
        Self::Array(value)
    }
}

impl<'a> From<Vec<Node<'a>>> for Node<'a> {
    fn from(value: Vec<Node<'a>>) -> Self {
        Self::Array(value.into_boxed_slice())
    }
}

impl<'de> de::Deserialize<'de> for Node<'static> {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct NodeVisitor;

        impl<'de> de::Visitor<'de> for NodeVisitor {
            type Value = Node<'static>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an mpv node")
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(Node::None)
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(Node::None)
            }

            fn visit_some<D: de::Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<Self::Value, D::Error> {
                Node::deserialize(deserializer)
            }

            fn visit_bool<E: de::Error>(self, v: bool) -> Result<Self::Value, E> {
                Ok(Node::Flag(v))
            }

            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(Node::Int64(v))
            }

            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
                match i64::try_from(v) {
                    Ok(v) => Ok(Node::Int64(v)),
                    Err(_) => Err(E::custom("integer out of range for int64")),
                }
            }

            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Self::Value, E> {
                Ok(Node::Double(v))
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                CString::new(v)
                    .map(|s| Node::String(Cow::Owned(s)))
                    .map_err(E::custom)
            }

            fn visit_bytes<E: de::Error>(self, v: &[u8]) -> Result<Self::Value, E> {
                Ok(match CString::new(v) {
                    Ok(s) => Node::String(Cow::Owned(s)),
                    Err(_) => Node::ByteArray(Cow::Owned(v.to_vec())),
                })
            }

            fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut items = Vec::with_capacity(seq.size_hint().unwrap_or(0));

                while let Some(item) = seq.next_element()? {
                    items.push(item);
                }

                Ok(Node::Array(items.into_boxed_slice()))
            }

            fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::with_capacity(map.size_hint().unwrap_or(0));

                while let Some((k, v)) = map.next_entry::<CString, Node<'static>>()? {
                    entries.push((Cow::Owned(k), v));
                }

                Ok(Node::Map(entries.into_boxed_slice()))
            }
        }

        deserializer.deserialize_any(NodeVisitor)
    }
}

pub struct RawNode<'b> {
    root: mpv_sys::mpv_node,
    _bump: Bump,
    _node: PhantomData<&'b Node<'b>>,
}

impl<'b> RawNode<'b> {
    pub fn new(node: &'b Node<'_>) -> Result<Self, NodeError> {
        let bump = Bump::new();
        let root = build(&bump, node)?;

        Ok(Self {
            root,
            _bump: bump,
            _node: PhantomData,
        })
    }

    pub fn as_ptr(&self) -> *mut mpv_sys::mpv_node {
        (&raw const self.root).cast_mut()
    }
}

pub(crate) fn empty() -> mpv_sys::mpv_node {
    let mut n: mpv_sys::mpv_node = unsafe { mem::zeroed() };
    n.format = mpv_sys::MPV_FORMAT_NONE;
    n
}

fn build(bump: &Bump, node: &Node<'_>) -> Result<mpv_sys::mpv_node, NodeError> {
    let mut n = empty();

    match node {
        Node::None => n.format = mpv_sys::MPV_FORMAT_NONE,
        Node::String(value) => {
            n.format = mpv_sys::MPV_FORMAT_STRING;
            n.u.string = value.as_ptr().cast_mut();
        }
        Node::Flag(value) => {
            n.format = mpv_sys::MPV_FORMAT_FLAG;
            n.u.flag = *value as c_int;
        }
        Node::Int64(value) => {
            n.format = mpv_sys::MPV_FORMAT_INT64;
            n.u.int64 = *value;
        }
        Node::Double(value) => {
            n.format = mpv_sys::MPV_FORMAT_DOUBLE;
            n.u.double_ = *value;
        }
        Node::Array(items) => {
            n.format = mpv_sys::MPV_FORMAT_NODE_ARRAY;
            n.u.list = build_list(bump, items.iter(), None)?;
        }
        Node::Map(entries) => {
            n.format = mpv_sys::MPV_FORMAT_NODE_MAP;

            let keys =
                bump.alloc_slice_fill_iter(entries.iter().map(|(k, _)| k.as_ptr().cast_mut()));
            let values = entries.iter().map(|(_, v)| v);
            n.u.list = build_list(bump, values, Some(keys))?;
        }
        Node::ByteArray(value) => {
            n.format = mpv_sys::MPV_FORMAT_BYTE_ARRAY;
            n.u.ba = bump.alloc(mpv_sys::mpv_byte_array {
                data: value.as_ptr().cast_mut().cast(),
                size: value.len(),
            })
        }
    }

    Ok(n)
}

fn build_list<'n, 'a: 'n>(
    bump: &Bump,
    items: impl ExactSizeIterator<Item = &'n Node<'a>>,
    keys: Option<&mut [*mut c_char]>,
) -> Result<*mut mpv_sys::mpv_node_list, NodeError> {
    let len = c_int::try_from(items.len()).map_err(|_| NodeError::ListTooLong)?;

    let values = bump.alloc_slice_fill_copy(items.len(), empty());
    for (slot, v) in values.iter_mut().zip(items) {
        *slot = build(bump, v)?;
    }

    Ok(bump.alloc(mpv_sys::mpv_node_list {
        num: len,
        values: values.as_mut_ptr(),
        keys: keys.map_or(ptr::null_mut(), |k| k.as_mut_ptr()),
    }))
}

#[derive(Debug, Clone, Copy)]
pub struct ArrayRef<'a>(&'a [mpv_sys::mpv_node]);

impl<'a> ArrayRef<'a> {
    pub fn len(self) -> usize {
        self.0.len()
    }

    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    pub fn get(self, i: usize) -> Option<Result<NodeRef<'a>, NodeError>> {
        self.0.get(i).map(|n| unsafe { NodeRef::from_raw(n) })
    }

    pub fn iter(self) -> impl ExactSizeIterator<Item = Result<NodeRef<'a>, NodeError>> {
        self.0.iter().map(|n| unsafe { NodeRef::from_raw(n) })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MapRef<'a> {
    keys: &'a [*mut c_char],
    values: &'a [mpv_sys::mpv_node],
}

impl<'a> MapRef<'a> {
    pub fn len(self) -> usize {
        self.values.len()
    }

    pub fn is_empty(self) -> bool {
        self.values.is_empty()
    }

    pub fn get(self, key: &CStr) -> Option<Result<NodeRef<'a>, NodeError>> {
        let i = self
            .keys
            .iter()
            .position(|&k| unsafe { CStr::from_ptr(k) } == key)?;
        Some(unsafe { NodeRef::from_raw(&self.values[i]) })
    }

    pub fn iter(self) -> impl ExactSizeIterator<Item = Result<(&'a CStr, NodeRef<'a>), NodeError>> {
        self.keys
            .iter()
            .zip(self.values)
            .map(|(&k, v)| unsafe { Ok((CStr::from_ptr(k), NodeRef::from_raw(v)?)) })
    }
}

#[derive(Debug, Clone, Copy)]
pub enum NodeRef<'a> {
    None,
    String(&'a CStr),
    Flag(bool),
    Int64(i64),
    Double(f64),
    Array(ArrayRef<'a>),
    Map(MapRef<'a>),
    ByteArray(&'a [u8]),
}

impl<'a> NodeRef<'a> {
    pub(crate) unsafe fn from_raw(n: &'a mpv_sys::mpv_node) -> Result<Self, NodeError> {
        Ok(match n.format {
            mpv_sys::MPV_FORMAT_NONE => Self::None,
            mpv_sys::MPV_FORMAT_STRING => Self::String(unsafe { CStr::from_ptr(n.u.string) }),
            mpv_sys::MPV_FORMAT_FLAG => Self::Flag(unsafe { n.u.flag } != 0),
            mpv_sys::MPV_FORMAT_INT64 => Self::Int64(unsafe { n.u.int64 }),
            mpv_sys::MPV_FORMAT_DOUBLE => Self::Double(unsafe { n.u.double_ }),
            mpv_sys::MPV_FORMAT_NODE_ARRAY => {
                let list = unsafe { &*n.u.list };
                Self::Array(ArrayRef(unsafe {
                    slice_or_empty(list.values, list.num as usize)
                }))
            }
            mpv_sys::MPV_FORMAT_NODE_MAP => {
                let list = unsafe { &*n.u.list };
                let len = list.num as usize;

                Self::Map(MapRef {
                    keys: unsafe { slice_or_empty(list.keys, len) },
                    values: unsafe { slice_or_empty(list.values, len) },
                })
            }
            mpv_sys::MPV_FORMAT_BYTE_ARRAY => {
                let array = unsafe { &*n.u.ba };

                Self::ByteArray(unsafe { slice_or_empty(array.data.cast(), array.size) })
            }
            f => return Err(NodeError::UnknownFormat(f)),
        })
    }

    pub fn to_owned(self) -> Result<Node<'static>, NodeError> {
        Ok(match self {
            NodeRef::None => Node::None,
            NodeRef::String(value) => Node::String(Cow::Owned(value.to_owned())),
            NodeRef::Flag(value) => Node::Flag(value),
            NodeRef::Int64(value) => Node::Int64(value),
            NodeRef::Double(value) => Node::Double(value),
            NodeRef::Array(array) => Node::Array(
                array
                    .iter()
                    .map(|v| v?.to_owned())
                    .collect::<Result<_, _>>()?,
            ),
            NodeRef::Map(map) => Node::Map(
                map.iter()
                    .map(|e| {
                        let (k, v) = e?;
                        Ok((Cow::Owned(k.to_owned()), v.to_owned()?))
                    })
                    .collect::<Result<_, _>>()?,
            ),
            NodeRef::ByteArray(value) => Node::ByteArray(Cow::Owned(value.to_vec())),
        })
    }

    fn kind_name(self) -> &'static str {
        match self {
            NodeRef::None => "NONE",
            NodeRef::String(_) => "STRING",
            NodeRef::Flag(_) => "FLAG",
            NodeRef::Int64(_) => "INT64",
            NodeRef::Double(_) => "DOUBLE",
            NodeRef::Array(_) => "NODE_ARRAY",
            NodeRef::Map(_) => "NODE_MAP",
            NodeRef::ByteArray(_) => "BYTE_ARRAY",
        }
    }
}

unsafe fn slice_or_empty<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(ptr, len) }
    }
}

impl<'de> de::Deserializer<'de> for NodeRef<'de> {
    type Error = NodeError;

    fn deserialize_any<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self {
            NodeRef::None => visitor.visit_unit(),
            NodeRef::String(s) => match s.to_str() {
                Ok(s) => visitor.visit_borrowed_str(s),
                Err(_) => visitor.visit_borrowed_bytes(s.to_bytes()),
            },
            NodeRef::Flag(b) => visitor.visit_bool(b),
            NodeRef::Int64(i) => visitor.visit_i64(i),
            NodeRef::Double(d) => visitor.visit_f64(d),
            NodeRef::Array(a) => visitor.visit_seq(ArrayRefDe(a.iter())),
            NodeRef::Map(m) => visitor.visit_map(MapRefDe {
                iter: m.iter(),
                value: None,
            }),
            NodeRef::ByteArray(b) => visitor.visit_borrowed_bytes(b),
        }
    }

    fn deserialize_option<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        if matches!(self, NodeRef::None) {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_bytes<V: de::Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self {
            NodeRef::String(s) => visitor.visit_borrowed_bytes(s.to_bytes()),
            other => other.deserialize_any(visitor),
        }
    }

    fn deserialize_byte_buf<V: de::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_bytes(visitor)
    }

    fn deserialize_enum<V: de::Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        match self {
            NodeRef::String(s) => {
                visitor.visit_enum(s.to_str().map_err(de::Error::custom)?.into_deserializer())
            }
            other => Err(NodeError::Mismatch {
                expected: "enum".to_string(),
                got: other.kind_name().to_string(),
            }),
        }
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        unit unit_struct newtype_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

struct ArrayRefDe<I>(I);

impl<'de, I: Iterator<Item = Result<NodeRef<'de>, NodeError>>> de::SeqAccess<'de>
    for ArrayRefDe<I>
{
    type Error = NodeError;

    fn next_element_seed<T: de::DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Self::Error> {
        self.0.next().map(|n| seed.deserialize(n?)).transpose()
    }
}

struct MapRefDe<'de, I> {
    iter: I,
    value: Option<NodeRef<'de>>,
}

impl<'de, I: Iterator<Item = Result<(&'de CStr, NodeRef<'de>), NodeError>>> de::MapAccess<'de>
    for MapRefDe<'de, I>
{
    type Error = NodeError;

    fn next_key_seed<K: de::DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        let Some(entry) = self.iter.next() else {
            return Ok(None);
        };

        let (k, v) = entry?;

        self.value = Some(v);
        seed.deserialize(NodeRef::String(k)).map(Some)
    }

    fn next_value_seed<V: de::DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let val = self
            .value
            .take()
            .ok_or_else(|| NodeError::Custom("value requested before key".to_string()))?;

        seed.deserialize(val)
    }
}

pub struct MpvOwnedNode(mpv_sys::mpv_node);

impl MpvOwnedNode {
    pub(crate) unsafe fn from_raw(raw: mpv_sys::mpv_node) -> Self {
        Self(raw)
    }

    pub fn get(&self) -> Result<NodeRef<'_>, NodeError> {
        unsafe { NodeRef::from_raw(&self.0) }
    }

    pub fn deserialize<'de, T: de::Deserialize<'de>>(&'de self) -> Result<T, NodeError> {
        T::deserialize(self.get()?)
    }
}
