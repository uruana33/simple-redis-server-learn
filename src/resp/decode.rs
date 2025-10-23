// Redis 序列化协议规范(RESP)
// Simple Strings, 格式:`+<str>\r\n`, 示例:`+OK\r\n`
// Simple Errors, 格式:`-<str>\r\n`, 示例:`-Error message\r\n`
// Integers, 格式:`:[<+|->]<value>\r\n`, 示例:`:-1000\r\n`
// Bulk Strings, 格式:`$<length>\r\n<data>\r\n`, 示例:`$5\r\nhello\r\n`(字符串hello); `$0\r\n\r\n`(空字符串); `$-1\r\n`(表示不存在)
// Arrays, 格式:`*<nums>\r\n<element-1>...<element-n>`,每个element是一个RESP类型的数据. 示例:`*0\r\n`(空数组); `*2\r\n$5\r\nhello\r\n$5\r\nworld\r\n`(有两个元素，每个元素是一个Bulk String);
// Null Array, 格式:`*-1\r\n`, 表示不存在的数组
// Nulls, 格式:`_\r\n`, 表示不存在的值(仅RESP3)
// Booleans, 格式:`#<t|f>\r\n`, 示例:`#t\r\n`(true); `#f\r\n`(false)
// Doubles, 格式:`,[<+|->]<integral>[.<fractional>][<E|e>[sign]<exponent>]\r\n`, 示例:`,1.23\r\n`(数字1.23); `,inf\r\n`(正无穷); `,-inf\r\n`(负无穷); `,nan\r\n`(NaN值)
// Big Numbers, 格式:`([+|-]<number>\r\n`, 示例:`(3492890328409238509324850943850943825024385\r\n`(大整数3492890328409238509324850943850943825024385)
// Bulk Errors, 格式:`!<length>\r\n<error>\r\n`, 示例:`!13\r\nError message\r\n`(错误信息Error message)
// Verbatim Strings, 格式:`=<length>\r\n<encoding>:<data>\r\n`,encoding:3字节代表数据的编码, 示例:`=15\r\ntxt:Some string\r\n`
// Maps, 格式:`%<nums>\r\n<key-1><value-1>...<key-n><value-n>`, 其中key和value都是一个RESP类型的数据. 示例:`%2\r\n+first\r\n:1\r\n+second\r\n:2\r\n` , 对应于json `{"first": 1, "second": 2}`
// Attributes, 格式:`|<nums>\r\n<key-1><value-1>...<key-n><value-n>`, 与 Map 类型完全相同，主要用于携带元数据（如耗时、失效通知）
// Sets, 格式:`~<nums>\r\n<element-1>...<element-n>`,每个element是一个RESP类型的数据. 示例:`~2\r\n$5\r\nhello\r\n$5\r\nworld\r\n`(有两个元素，每个元素是一个Bulk String); `~0\r\n`(空集合)
// Pushes, 格式:`><nums>\r\n<element-1>...<element-n>`, 每个element是一个RESP类型的数据, 推送的数据可以位于 RESP 任何数据类型之前或之后，但绝不会位于其中. 客户端不会在 map 回复的中间找到推送数据.

use crate::{
    resp::{
        array::{RespArray, RespNullArray},
        bulk_string::{BulkString, RespNullBulkString},
        map::RespMap,
        null::RespNull,
        set::RespSet,
        simple_error::SimpleError,
        simple_string::SimpleString,
    },
    RespDecode, RespDecodeError, RespFrame,
};
use bytes::BytesMut;

impl RespDecode for RespFrame {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let prefix = buf.first();
        match prefix {
            Some(p) if *p == b'+' => Ok(SimpleString::decode(buf)?.into()),
            Some(p) if *p == b'-' => Ok(SimpleError::decode(buf)?.into()),
            Some(p) if *p == b':' => Ok(i64::decode(buf)?.into()),
            Some(p) if *p == b'$' => {
                let index = extract_frame_eof_index(buf)?;
                let length: i64 = String::from_utf8_lossy(&buf[1..index - 2])
                    .to_string()
                    .parse()
                    .unwrap();
                if length < 0 {
                    Ok(RespNullBulkString.into())
                } else {
                    Ok(BulkString::decode(buf)?.into())
                }
            }
            Some(p) if *p == b'*' => {
                let index = extract_frame_eof_index(buf)?;
                let length: i64 = String::from_utf8_lossy(&buf[1..index - 2])
                    .to_string()
                    .parse()
                    .unwrap();
                if length < 0 {
                    Ok(RespNullArray.into())
                } else {
                    Ok(RespArray::decode(buf)?.into())
                }
            }
            Some(p) if *p == b'_' => Ok(RespNull::decode(buf)?.into()),
            Some(p) if *p == b'#' => Ok(bool::decode(buf)?.into()),
            Some(p) if *p == b',' => Ok(f64::decode(buf)?.into()),
            Some(p) if *p == b'%' => Ok(RespMap::decode(buf)?.into()),
            Some(p) if *p == b'~' => Ok(RespSet::decode(buf)?.into()),
            None => Err(RespDecodeError::NotComplete), // TODO: 不能少,因为如果buf为空,数据还没来,则返回NotComplete
            _ => Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: <{:?}>",
                buf
            ))),
        }
    }
}

impl RespDecode for SimpleString {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b'+' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        Ok(SimpleString::new(
            String::from_utf8_lossy(&data[1..index - 2]).to_string(),
        ))
    }
}

impl RespDecode for SimpleError {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b'-' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        Ok(SimpleError::new(
            String::from_utf8_lossy(&data[1..index - 2]).to_string(),
        ))
    }
}

fn extract_frame_eof_index(buf: &mut BytesMut) -> Result<usize, RespDecodeError> {
    if buf.is_empty() || buf.len() < 3 {
        return Err(RespDecodeError::NotComplete);
    }
    // 先找到\r\n的位置
    let mut found_index = 0;
    for i in 1..buf.len() - 1 {
        if buf[i] == b'\r' && buf[i + 1] == b'\n' {
            found_index = i;
            break;
        }
    }
    if found_index == 0 {
        return Err(RespDecodeError::NotComplete);
    }
    Ok(found_index + 2)
}

impl RespDecode for i64 {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b':' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        Ok(String::from_utf8_lossy(&data[1..index - 2])
            .to_string()
            .parse()
            .unwrap())
    }
}

impl RespDecode for BulkString {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b'$' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        let length = String::from_utf8_lossy(&data[1..index - 2])
            .to_string()
            .parse::<i64>()
            .map_err(|e| RespDecodeError::ParseIntError(e.to_string()))?;
        let value = buf.split_to(length as usize + 2);
        Ok(BulkString::new(&value[..length as usize]))
    }
}

impl RespDecode for RespArray {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b'*' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        let length: i64 = String::from_utf8_lossy(&data[1..index - 2])
            .to_string()
            .parse()
            .unwrap();
        if length < 0 {
            return Ok(RespArray::new(vec![])); // null array
        }
        let mut result = Vec::with_capacity(length as usize);
        for _ in 0..length {
            let frame = RespFrame::decode(buf)?;
            result.push(frame);
        }
        Ok(RespArray::new(result))
    }
}

impl RespDecode for RespNull {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b'_' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        Ok(RespNull)
    }
}

impl RespDecode for bool {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b'#' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        Ok(String::from_utf8_lossy(&data[1..index - 2]) == "t")
    }
}

impl RespDecode for f64 {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b',' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        Ok(String::from_utf8_lossy(&data[1..index - 2])
            .to_string()
            .parse()
            .unwrap())
    }
}

impl RespDecode for RespMap {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b'%' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        let length: i64 = String::from_utf8_lossy(&data[1..index - 2])
            .to_string()
            .parse()
            .unwrap();
        let mut result = RespMap::new();
        for _ in 0..length {
            let key = SimpleString::decode(buf)?;
            let value = RespFrame::decode(buf)?;
            result.insert(key.0, value);
        }
        Ok(result)
    }
}

impl RespDecode for RespSet {
    fn decode(buf: &mut BytesMut) -> Result<Self, RespDecodeError> {
        let index = extract_frame_eof_index(buf)?;
        let data = buf.split_to(index);
        if data[0] != b'~' {
            return Err(RespDecodeError::InvalidFrameType(format!(
                "invalid frame: {:?}",
                data
            )));
        }
        let length: i64 = String::from_utf8_lossy(&data[1..index - 2])
            .to_string()
            .parse()
            .unwrap();
        let mut result = Vec::with_capacity(length as usize);
        for _ in 0..length {
            let frame = RespFrame::decode(buf)?;
            result.push(frame);
        }
        Ok(RespSet::new(result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use bytes::{BufMut, BytesMut};

    #[test]
    fn test_decode_simple_string() -> Result<()> {
        let mut buf = BytesMut::from(&b"+Hello\r\n"[..]);
        let frame = SimpleString::decode(&mut buf)?;
        assert_eq!(frame.0, "Hello");

        let mut buf2 = BytesMut::from(&b"+World\r"[..]);
        let ret = SimpleString::decode(&mut buf2);
        assert_eq!(ret.unwrap_err(), RespDecodeError::NotComplete);

        // buf2.extend_from_slice(b"\n");
        buf2.put_u8(b'\n');
        let frame = SimpleString::decode(&mut buf2)?;
        assert_eq!(frame, SimpleString::new("World"));
        Ok(())
    }

    #[test]
    fn test_decode_simple_error() -> Result<()> {
        let mut buf = BytesMut::from(&b"-Error\r\n"[..]);
        let frame = SimpleError::decode(&mut buf)?;
        assert_eq!(frame.0, "Error");

        let mut buf2 = BytesMut::from(&b"-World\r"[..]);
        let ret = SimpleError::decode(&mut buf2);
        assert_eq!(ret.unwrap_err(), RespDecodeError::NotComplete);

        buf2.put_u8(b'\n');
        let frame = SimpleError::decode(&mut buf2)?;
        assert_eq!(frame, SimpleError::new("World"));
        Ok(())
    }

    #[test]
    fn test_decode_i64() -> Result<()> {
        let mut buf = BytesMut::from(&b":100\r\n"[..]);
        let frame = i64::decode(&mut buf)?;
        assert_eq!(frame, 100);
        Ok(())
    }

    #[test]
    fn test_decode_bulk_string() -> Result<()> {
        let mut buf = BytesMut::from(&b"$5\r\nhello\r\n"[..]);
        let frame = BulkString::decode(&mut buf)?;
        assert_eq!(frame.0, b"hello");
        Ok(())
    }

    #[test]
    fn test_decode_null_bulk_string() -> Result<()> {
        let mut buf = BytesMut::from(&b"$-1\r\n"[..]);
        let frame = RespFrame::decode(&mut buf)?;
        assert_eq!(frame, RespNullBulkString.into());
        Ok(())
    }

    #[test]
    fn test_decode_array() -> Result<()> {
        let mut buf = BytesMut::from(&b"*2\r\n$5\r\nhello\r\n$5\r\nworld\r\n"[..]);
        let frame = RespArray::decode(&mut buf)?;
        assert_eq!(
            frame,
            RespArray::new(vec![
                BulkString::new(b"hello".to_vec()).into(),
                BulkString::new(b"world".to_vec()).into()
            ])
        );
        Ok(())
    }

    #[test]
    fn test_decode_null_array() -> Result<()> {
        let mut buf = BytesMut::from(&b"*-1\r\n"[..]);
        let frame = RespFrame::decode(&mut buf)?;
        assert_eq!(frame, RespNullArray.into());
        Ok(())
    }

    #[test]
    fn test_decode_null() -> Result<()> {
        let mut buf = BytesMut::from(&b"_\r\n"[..]);
        let frame = RespNull::decode(&mut buf)?;
        assert_eq!(frame, RespNull);
        Ok(())
    }

    #[test]
    fn test_decode_bool() -> Result<()> {
        let mut buf = BytesMut::from(&b"#t\r\n"[..]);
        let frame = bool::decode(&mut buf)?;
        assert!(frame);
        Ok(())
    }

    #[test]
    fn test_decode_f64() -> Result<()> {
        let mut buf = BytesMut::from(&b",1.23\r\n"[..]);
        let frame = f64::decode(&mut buf)?;
        assert_eq!(frame, 1.23);
        Ok(())
    }

    #[test]
    fn test_decode_map() -> Result<()> {
        let mut buf = BytesMut::from(&b"%2\r\n+first\r\n:1\r\n+second\r\n:2\r\n"[..]);
        let frame = RespMap::decode(&mut buf)?;
        let mut m = RespMap::new();
        m.insert("first".to_string(), 1.into());
        m.insert("second".to_string(), 2.into());
        assert_eq!(frame, m);
        Ok(())
    }

    #[test]
    fn test_decode_set() -> Result<()> {
        let mut buf = BytesMut::from(&b"~2\r\n:1\r\n:2\r\n"[..]);
        let frame = RespSet::decode(&mut buf)?;
        assert_eq!(frame, RespSet::new(vec![1.into(), 2.into()]));
        Ok(())
    }
}
