mod array;
mod bulk_string;
mod decode;
mod encode;
mod map;
mod null;
mod set;
mod simple_error;
mod simple_string;

use anyhow::Result;
use enum_dispatch::enum_dispatch;

use crate::resp::array::{RespArray, RespNullArray};
use crate::resp::bulk_string::{BulkString, RespNullBulkString};
use crate::resp::map::RespMap;
use crate::resp::null::RespNull;
use crate::resp::set::RespSet;
use crate::resp::simple_error::SimpleError;
use crate::resp::simple_string::SimpleString;

// NOTE: 为什么采用enum, 而不是定义各个struct
// 为了方便后续trait实现处理
#[enum_dispatch(RespEncode)]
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

pub trait RespDecode {
    // 需要解析二进制数据, 使用bytes库的BytesMut
    fn decode(buf: Self) -> Result<RespFrame, String>;
}
