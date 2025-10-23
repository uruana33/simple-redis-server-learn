use crate::cmd::{check_and_parse_command, CommandError, CommandExecutor, CommandGet, CommandSet};
use crate::{Backend, RespArray, RespFrame, RespNull, SimpleString};
use anyhow::Result;

impl CommandExecutor for CommandGet {
    fn execute(self, backend: Backend) -> RespFrame {
        backend.get(&self.key).unwrap_or(RespNull.into())
    }
}

impl CommandExecutor for CommandSet {
    fn execute(self, backend: Backend) -> RespFrame {
        backend.set(&self.key, self.value);
        SimpleString::new("OK").into()
    }
}

impl TryFrom<RespArray> for CommandGet {
    type Error = CommandError;

    fn try_from(value: RespArray) -> Result<Self, Self::Error> {
        // 示例:GET key => "*2\r\n$3\r\nget\r\n$3\r\nkey\r\n"
        // 1.判断value的长度是否为2
        // 2.判断value的第一个元素类型是BulkString, 并且值是否为“get”
        // 3.判断value的第二个元素类型是BulkString, 并获取其值
        // 4.输出CommandHGet
        let mut args = check_and_parse_command(value, "GET", 1)?.into_iter();
        match args.next() {
            Some(RespFrame::BulkString(ref key)) => {
                let key = String::from_utf8(key.0.to_vec())?.to_string();
                println!("run command <get {key}>");
                Ok(CommandGet { key })
            }
            _ => Err(CommandError::InvalidArgument(
                "invalid argument key".to_string(),
            )),
        }
    }
}

impl TryFrom<RespArray> for CommandSet {
    type Error = CommandError;

    fn try_from(value: RespArray) -> Result<Self, Self::Error> {
        let mut args = check_and_parse_command(value, "SET", 2)?.into_iter();
        match args.next() {
            Some(RespFrame::BulkString(ref key)) => {
                let key = String::from_utf8(key.0.to_vec())?.to_string();
                let val = args.next().ok_or(CommandError::InvalidArgument(
                    "invalid argument value".to_string(),
                ))?;
                println!("run command <set {key} {:?}>", val);
                Ok(CommandSet { key, value: val })
            }
            _ => Err(CommandError::InvalidArgument(
                "invalid argument key".to_string(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::RespDecode;

    use super::*;
    use crate::BulkString;
    use anyhow::Result;
    use bytes::BytesMut;

    #[test]
    fn test_check_and_parse_command() -> Result<()> {
        let mut buf = BytesMut::new();
        buf.extend_from_slice(b"*2\r\n$3\r\nget\r\n$3\r\nkey\r\n");
        let frame = RespArray::decode(&mut buf)?;
        let get: CommandGet = frame.try_into()?;
        assert_eq!(get.key, "key");

        buf.clear();
        buf.extend_from_slice(b"*3\r\n$3\r\nset\r\n$3\r\nkey\r\n$3\r\nval\r\n");
        let frame = RespArray::decode(&mut buf)?;
        let set: CommandSet = frame.try_into()?;
        assert_eq!(set.key, "key");
        assert_eq!(set.value, BulkString::new(b"val").into());

        Ok(())
    }

    #[test]
    fn test_set_and_get() -> Result<()> {
        let backend = Backend::new();
        let set = CommandSet {
            key: "key".to_string(),
            value: BulkString::new(b"val").into(),
        };
        let result = set.execute(backend.clone());
        assert_eq!(result, SimpleString::new("OK").into());
        let get = CommandGet {
            key: "key".to_string(),
        };
        let result = get.execute(backend.clone());
        assert_eq!(result, BulkString::new(b"val").into());
        Ok(())
    }
}
