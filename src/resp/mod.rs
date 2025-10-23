mod array;
mod bulk_string;
mod decode;
mod encode;
mod map;
mod null;
mod set;
mod simple_error;
mod simple_string;

use bytes::BytesMut;
use enum_dispatch::enum_dispatch;
use thiserror::Error;

// 重新导出类型，使其在 crate 根级别可用
pub use crate::resp::array::{RespArray, RespNullArray};
pub use crate::resp::bulk_string::{BulkString, RespNullBulkString};
pub use crate::resp::map::RespMap;
pub use crate::resp::null::RespNull;
pub use crate::resp::set::RespSet;
pub use crate::resp::simple_error::SimpleError;
pub use crate::resp::simple_string::SimpleString;

// NOTE: 为什么采用enum, 而不是定义各个struct
// 为了方便后续trait实现处理
#[enum_dispatch(RespEncode)]
#[derive(Debug, PartialEq, Clone)]
pub enum RespFrame {
    SimpleString(SimpleString),
    SimpleError(SimpleError),
    Integer(i64),
    BulkString(BulkString),
    NullBulkString(RespNullBulkString),
    Array(RespArray),
    NullArray(RespNullArray),
    Null(RespNull),
    Boolean(bool),
    Double(f64),
    Map(RespMap),
    Set(RespSet),
}

#[enum_dispatch]
pub trait RespEncode {
    fn encode(self) -> Vec<u8>;
}

pub trait RespDecode: Sized {
    // 需要解析二进制数据, 使用bytes库的BytesMut
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError>;
}

#[derive(Error, Debug, PartialEq, Eq)]
pub enum RespDecodeError {
    #[error("invalid frame: {0}")]
    InvalidFrame(String),
    #[error("invalid frame type: {0}")]
    InvalidFrameType(String),
    #[error("invalid frame length: {0}")]
    InvalidFrameLength(isize),
    #[error("Frame is not complete")]
    NotComplete,
    #[error("invalid integer: {0}")]
    ParseIntError(String),
}
