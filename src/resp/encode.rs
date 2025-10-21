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

use crate::resp::array::{RespArray, RespNullArray};
use crate::resp::bulk_string::{BulkString, RespNullBulkString};
use crate::resp::map::RespMap;
use crate::resp::null::RespNull;
use crate::resp::set::RespSet;
use crate::resp::RespEncode;

use crate::resp::{simple_error::SimpleError, simple_string::SimpleString};

const BUFF_CAPACITY: usize = 4096;

// 使用了enum_dispatch后, 这里不需要实现了
// impl RespEncode for RespFrame {
//     fn encode(self) -> Vec<u8> {
//         match self {
//             RespFrame::SimpleString(simple_string) => simple_string.encode(),
//             RespFrame::SimpleError(simple_error) => simple_error.encode(),
//             RespFrame::Integer(integer) => integer.encode(),
//             RespFrame::BulkString(bulk_string) => bulk_string.encode(),
//             RespFrame::NullBulkString(null_bulk_string) => null_bulk_string.encode(),
//             RespFrame::Array(array) => array.encode(),
//             RespFrame::NullArray(null_array) => null_array.encode(),
//             RespFrame::Null(null) => null.encode(),
//             RespFrame::Boolean(boolean) => boolean.encode(),
//             RespFrame::Double(double) => double.encode(),
//             RespFrame::Map(map) => map.encode(),
//             RespFrame::Set(set) => set.encode(),
//         }
//     }
// }

// simple string
impl RespEncode for SimpleString {
    fn encode(self) -> Vec<u8> {
        format!("+{}\r\n", self.0).into_bytes()
    }
}

// simple error
impl RespEncode for SimpleError {
    fn encode(self) -> Vec<u8> {
        format!("-{}\r\n", self.0).into_bytes()
    }
}

// integer
impl RespEncode for i64 {
    fn encode(self) -> Vec<u8> {
        format!(":{}\r\n", self).into_bytes()
    }
}

// bulk string
impl RespEncode for BulkString {
    fn encode(self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.len() + 13);
        buf.extend_from_slice(b"$"); // 1byte
        buf.extend_from_slice(self.len().to_string().as_bytes()); // bit64, 8bytes
        buf.extend_from_slice(b"\r\n"); // 2bytes
        buf.extend_from_slice(&self.0);
        buf.extend_from_slice(b"\r\n"); // 2bytes
        buf
    }
}

// null bulk string
impl RespEncode for RespNullBulkString {
    fn encode(self) -> Vec<u8> {
        b"$-1\r\n".to_vec()
    }
}

// array
impl RespEncode for RespArray {
    fn encode(self) -> Vec<u8> {
        if self.is_empty() {
            b"*0\r\n".to_vec()
        } else {
            let mut buf = Vec::with_capacity(BUFF_CAPACITY);
            buf.extend_from_slice(b"*"); // 1byte
            buf.extend_from_slice(self.len().to_string().as_bytes()); // bit64, 8bytes
            buf.extend_from_slice(b"\r\n"); // 2bytes
            for frame in self {
                buf.extend_from_slice(&frame.encode());
            }
            buf
        }
    }
}

// null array
impl RespEncode for RespNullArray {
    fn encode(self) -> Vec<u8> {
        b"*-1\r\n".to_vec()
    }
}

// null
impl RespEncode for RespNull {
    fn encode(self) -> Vec<u8> {
        b"_\r\n".to_vec()
    }
}

// boolean
impl RespEncode for bool {
    fn encode(self) -> Vec<u8> {
        if self {
            return b"#t\r\n".to_vec();
        }
        b"#f\r\n".to_vec()
    }
}

// double
impl RespEncode for f64 {
    fn encode(self) -> Vec<u8> {
        if self.is_nan() {
            return b",nan\r\n".to_vec();
        }
        if self.is_infinite() {
            if self.is_sign_positive() {
                return b",+inf\r\n".to_vec();
            }
            return b",-inf\r\n".to_vec();
        }
        // 对于大数或小数使用科学记数法，否则使用定点表示法
        let ret = if self.abs() >= 1e10 || (self.abs() < 1e-4 && self.abs() > 0.0) {
            format!(",{:e}\r\n", self).into_bytes()
        } else {
            format!(",{}\r\n", self).into_bytes()
        };
        ret
    }
}

// map
impl RespEncode for RespMap {
    fn encode(self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(BUFF_CAPACITY);
        buf.extend_from_slice(b"%"); // 1byte
        buf.extend_from_slice(self.len().to_string().as_bytes()); // bit64, 8bytes
        buf.extend_from_slice(b"\r\n"); // 2bytes
        for (key, value) in self {
            buf.extend_from_slice(&SimpleString::new(key).encode());
            buf.extend_from_slice(&value.encode());
        }
        buf
    }
}

// sets
impl RespEncode for RespSet {
    fn encode(self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(BUFF_CAPACITY);
        buf.extend_from_slice(b"~"); // 1byte
        buf.extend_from_slice(self.len().to_string().as_bytes()); // bit64, 8bytes
        buf.extend_from_slice(b"\r\n"); // 2bytes
        for frame in self {
            buf.extend_from_slice(&frame.encode());
        }
        buf
    }
}

#[cfg(test)]
mod tests {
    use crate::RespFrame;

    use super::*;

    #[test]
    fn test_encode_simple_string() {
        assert_eq!(
            SimpleString::encode(SimpleString::new("Hello".to_string())),
            b"+Hello\r\n"
        );
        assert_eq!(
            SimpleString::encode(SimpleString::new("World".to_string())),
            b"+World\r\n"
        );
        assert_eq!(
            SimpleString::encode(SimpleString::new("Hello World".to_string())),
            b"+Hello World\r\n"
        );
        assert_eq!(
            SimpleString::encode(SimpleString::new("".to_string())),
            b"+\r\n"
        );
    }

    #[test]
    fn test_encode_simple_error() {
        assert_eq!(
            SimpleError::encode(SimpleError::new("Error".to_string())),
            b"-Error\r\n"
        );
        assert_eq!(
            SimpleError::encode(SimpleError::new("".to_string())),
            b"-\r\n"
        );
        assert_eq!(
            SimpleError::encode(SimpleError::new("Hello World".to_string())),
            b"-Hello World\r\n"
        );
    }

    #[test]
    fn test_encode_i64() {
        assert_eq!(i64::encode(100), b":100\r\n");
        assert_eq!(i64::encode(-100), b":-100\r\n");
        assert_eq!(i64::encode(0), b":0\r\n");
        assert_eq!(i64::encode(i64::MAX), b":9223372036854775807\r\n");
        assert_eq!(i64::encode(i64::MIN), b":-9223372036854775808\r\n");
    }

    #[test]
    fn test_encode_bulk_string() {
        assert_eq!(
            BulkString::encode(BulkString::new(b"Hello".to_vec())),
            b"$5\r\nHello\r\n"
        );
        assert_eq!(
            BulkString::encode(BulkString::new(b"".to_vec())),
            b"$0\r\n\r\n"
        );
        assert_eq!(
            BulkString::encode(BulkString::new(b"Hello World".to_vec())),
            b"$11\r\nHello World\r\n"
        );
    }

    #[test]
    fn test_encode_null_bulk_string() {
        assert_eq!(RespNullBulkString::encode(RespNullBulkString), b"$-1\r\n");
    }

    #[test]
    fn test_encode_array() {
        assert_eq!(RespArray::encode(RespArray::new(vec![])), b"*0\r\n");
        assert_eq!(
            RespArray::encode(RespArray::new(vec![RespFrame::SimpleString(
                SimpleString::new("Hello".to_string())
            )])),
            b"*1\r\n+Hello\r\n"
        );
        assert_eq!(
            RespArray::encode(RespArray::new(vec![
                RespFrame::SimpleString(SimpleString::new("Hello".to_string())),
                RespFrame::SimpleString(SimpleString::new("World".to_string()))
            ])),
            b"*2\r\n+Hello\r\n+World\r\n"
        );
    }

    #[test]
    fn test_encode_null_array() {
        assert_eq!(RespNullArray::encode(RespNullArray), b"*-1\r\n");
    }

    #[test]
    fn test_encode_null() {
        assert_eq!(RespNull::encode(RespNull), b"_\r\n");
    }

    #[test]
    fn test_encode_boolean() {
        assert_eq!(bool::encode(true), b"#t\r\n");
        assert_eq!(bool::encode(false), b"#f\r\n");
    }

    #[test]
    fn test_encode_double() {
        assert_eq!(f64::encode(1.23), b",1.23\r\n");
        // 科学计数法测试
        assert_eq!(f64::encode(1.23e10), b",1.23e10\r\n");
        assert_eq!(f64::encode(1.23e-10), b",1.23e-10\r\n");
        assert_eq!(f64::encode(f64::INFINITY), b",+inf\r\n");
        assert_eq!(f64::encode(f64::NEG_INFINITY), b",-inf\r\n");
        assert_eq!(f64::encode(f64::NAN), b",nan\r\n");
    }
}
