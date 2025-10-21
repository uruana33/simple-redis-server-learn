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
        let ret = if self.abs() >= 1e6 || (self.abs() < 1e-4 && self.abs() > 0.0) {
            let formatted = format!(",{:e}\r\n", self);
            // 将 "e" 替换为 "e+"，但保留 "e-" 不变
            let formatted = formatted.replace("e", "e+").replace("e+-", "e-");
            formatted.into_bytes()
        } else {
            format!(",{}\r\n", self).into_bytes()
        };
        ret
    }
}

// map
// key only supports simple string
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
        let frame: RespFrame = SimpleString::new("Hello".to_string()).into();
        assert_eq!(frame.encode(), b"+Hello\r\n");

        let frame: RespFrame = SimpleString::new("World".to_string()).into();
        assert_eq!(frame.encode(), b"+World\r\n");

        let frame: RespFrame = SimpleString::new("Hello World".to_string()).into();
        assert_eq!(frame.encode(), b"+Hello World\r\n");

        let frame: RespFrame = SimpleString::new("".to_string()).into();
        assert_eq!(frame.encode(), b"+\r\n");
    }

    #[test]
    fn test_encode_simple_error() {
        let frame: RespFrame = SimpleError::new("Error".to_string()).into();
        assert_eq!(frame.encode(), b"-Error\r\n");
        let frame: RespFrame = SimpleError::new("".to_string()).into();
        assert_eq!(frame.encode(), b"-\r\n");
        let frame: RespFrame = SimpleError::new("Hello World".to_string()).into();
        assert_eq!(frame.encode(), b"-Hello World\r\n");
    }

    #[test]
    fn test_encode_i64() {
        let frame: RespFrame = RespFrame::Integer(100);
        assert_eq!(frame.encode(), b":100\r\n");
        let frame: RespFrame = RespFrame::Integer(-100);
        assert_eq!(frame.encode(), b":-100\r\n");
        let frame: RespFrame = 0.into();
        assert_eq!(frame.encode(), b":0\r\n");
        let frame: RespFrame = i64::MAX.into();
        assert_eq!(frame.encode(), b":9223372036854775807\r\n");
        let frame: RespFrame = i64::MIN.into();
        assert_eq!(frame.encode(), b":-9223372036854775808\r\n");
    }

    #[test]
    fn test_encode_bulk_string() {
        let frame: RespFrame = BulkString::new(b"Hello".to_vec()).into();
        assert_eq!(frame.encode(), b"$5\r\nHello\r\n");
        let frame: RespFrame = BulkString::new(b"".to_vec()).into();
        assert_eq!(frame.encode(), b"$0\r\n\r\n");
        let frame: RespFrame = RespFrame::BulkString(BulkString::new(b"Hello World".to_vec()));
        assert_eq!(frame.encode(), b"$11\r\nHello World\r\n");
    }

    #[test]
    fn test_encode_null_bulk_string() {
        let frame: RespFrame = RespNullBulkString.into();
        assert_eq!(frame.encode(), b"$-1\r\n");
    }

    #[test]
    fn test_encode_array() {
        let frame: RespFrame = RespArray::new(vec![]).into();
        assert_eq!(frame.encode(), b"*0\r\n");
        let frame: RespFrame = RespArray::new(vec![
            SimpleString::new("Hello".to_string()).into(),
            SimpleString::new("World".to_string()).into(),
        ])
        .into();
        assert_eq!(frame.encode(), b"*2\r\n+Hello\r\n+World\r\n");
    }

    #[test]
    fn test_encode_null_array() {
        let frame: RespFrame = RespNullArray.into();
        assert_eq!(frame.encode(), b"*-1\r\n");
    }

    #[test]
    fn test_encode_null() {
        let frame: RespFrame = RespNull.into();
        assert_eq!(frame.encode(), b"_\r\n");
    }

    #[test]
    fn test_encode_boolean() {
        let frame: RespFrame = true.into();
        assert_eq!(frame.encode(), b"#t\r\n");
        let frame: RespFrame = false.into();
        assert_eq!(frame.encode(), b"#f\r\n");
    }

    #[test]
    fn test_encode_double() {
        let frame: RespFrame = RespFrame::Double(1.23);
        assert_eq!(frame.encode(), b",1.23\r\n");
        let frame: RespFrame = RespFrame::Double(1.23e10);
        assert_eq!(frame.encode(), b",1.23e+10\r\n");
        let frame: RespFrame = RespFrame::Double(1.23e-10);
        assert_eq!(frame.encode(), b",1.23e-10\r\n");
        let frame: RespFrame = f64::INFINITY.into();
        assert_eq!(frame.encode(), b",+inf\r\n");
        let frame: RespFrame = f64::NEG_INFINITY.into();
        assert_eq!(frame.encode(), b",-inf\r\n");
        let frame: RespFrame = f64::NAN.into();
        assert_eq!(frame.encode(), b",nan\r\n");

        let frame: RespFrame = 123.456.into();
        assert_eq!(frame.encode(), b",123.456\r\n");
        let frame: RespFrame = (-123.456).into();
        assert_eq!(frame.encode(), b",-123.456\r\n");
        let frame: RespFrame = 1.23e+6.into();
        assert_eq!(frame.encode(), b",1.23e+6\r\n");
        let frame: RespFrame = 1.23e+0.into();
        assert_eq!(frame.encode(), b",1.23\r\n");
        let frame: RespFrame = 1.23e+1.into();
        assert_eq!(frame.encode(), b",12.3\r\n");
        let frame: RespFrame = 1.23e-0.into();
        assert_eq!(frame.encode(), b",1.23\r\n");
        let frame: RespFrame = 1.23e-1.into();
        assert_eq!(frame.encode(), b",0.123\r\n");
        let frame: RespFrame = (-1.23e-5).into();
        assert_eq!(frame.encode(), b",-1.23e-5\r\n");
    }

    #[test]
    fn test_encode_map() {
        let frame: RespFrame = RespMap::new().into();
        assert_eq!(frame.encode(), b"%0\r\n");
        let mut m = RespMap::new();
        m.insert("first".to_string(), 1.into());
        m.insert("second".to_string(), 2.into());
        let frame: RespFrame = m.into();
        assert_eq!(frame.encode(), b"%2\r\n+first\r\n:1\r\n+second\r\n:2\r\n");

        let mut inner_map = RespMap::new();
        inner_map.insert("a".to_string(), 1.into());
        let mut m = RespMap::new();
        m.insert(
            "hello".to_string(),
            BulkString::new(b"world".to_vec()).into(),
        );
        m.insert("foo".to_string(), (-123456.78).into());
        m.insert("boo".to_string(), true.into());
        m.insert("zar".to_string(), inner_map.into());
        let frame: RespFrame = m.into();
        assert_eq!(frame.encode(), b"%4\r\n+boo\r\n#t\r\n+foo\r\n,-123456.78\r\n+hello\r\n$5\r\nworld\r\n+zar\r\n%1\r\n+a\r\n:1\r\n")
    }

    #[test]
    fn test_encode_set() {
        let frame: RespFrame = RespSet::new(vec![]).into();
        assert_eq!(frame.encode(), b"~0\r\n");
        let s = RespSet::new(vec![1.into(), 2.into()]);
        let frame: RespFrame = s.into();
        assert_eq!(frame.encode(), b"~2\r\n:1\r\n:2\r\n");

        let s = RespSet::new(vec![RespArray::new(vec![1.into(), 2.into()]).into()]);
        let frame: RespFrame = s.into();
        assert_eq!(frame.encode(), b"~1\r\n*2\r\n:1\r\n:2\r\n");
    }
}
