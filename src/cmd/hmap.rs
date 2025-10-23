use crate::{
    cmd::{
        check_and_parse_command, CommandError, CommandExecutor, CommandHGet, CommandHGetAll,
        CommandHSet,
    },
    Backend, RespArray, RespFrame, RespMap, RespNull, SimpleString,
};

impl CommandExecutor for CommandHGet {
    fn execute(self, backend: Backend) -> RespFrame {
        backend
            .hget(&self.key, &self.field)
            .unwrap_or(RespNull.into())
    }
}

impl CommandExecutor for CommandHSet {
    fn execute(self, backend: Backend) -> RespFrame {
        backend.hset(&self.key, &self.field, self.value);
        SimpleString::new("OK").into()
    }
}

impl CommandExecutor for CommandHGetAll {
    fn execute(self, backend: Backend) -> RespFrame {
        let mut result = RespMap::new();
        match backend.hgetall(&self.key) {
            Some(m) => {
                for (k, v) in m {
                    result.insert(k, v);
                }
            }
            None => {
                return RespNull.into();
            }
        }
        result.into()
    }
}

impl TryFrom<RespArray> for CommandHGet {
    type Error = CommandError;

    fn try_from(value: RespArray) -> Result<Self, Self::Error> {
        let mut args = check_and_parse_command(value, "HGET", 2)?.into_iter();
        match args.next() {
            Some(RespFrame::BulkString(ref key)) => {
                let key = String::from_utf8(key.0.to_vec())?.to_string();
                match args.next() {
                    Some(RespFrame::BulkString(ref field)) => {
                        let field = String::from_utf8(field.0.to_vec())?.to_string();
                        println!("run command <hget {key} {field}>");
                        Ok(CommandHGet { key, field })
                    }
                    _ => Err(CommandError::InvalidArgument(
                        "invalid argument field".to_string(),
                    )),
                }
            }
            _ => Err(CommandError::InvalidArgument(
                "invalid argument key".to_string(),
            )),
        }
    }
}

impl TryFrom<RespArray> for CommandHSet {
    type Error = CommandError;

    fn try_from(value: RespArray) -> Result<Self, Self::Error> {
        let mut args = check_and_parse_command(value, "HSET", 3)?.into_iter();
        match args.next() {
            Some(RespFrame::BulkString(ref key)) => {
                let key = String::from_utf8(key.0.to_vec())?.to_string();
                match args.next() {
                    Some(RespFrame::BulkString(ref field)) => {
                        let field = String::from_utf8(field.0.to_vec())?.to_string();
                        let val = args.next().ok_or(CommandError::InvalidArgument(
                            "invalid argument value".to_string(),
                        ))?;
                        println!("run command <hset {key} {field} {:?}>", val);
                        Ok(CommandHSet {
                            key,
                            field,
                            value: val,
                        })
                    }
                    _ => Err(CommandError::InvalidArgument(
                        "invalid argument field".to_string(),
                    )),
                }
            }
            _ => Err(CommandError::InvalidArgument(
                "invalid argument key".to_string(),
            )),
        }
    }
}

impl TryFrom<RespArray> for CommandHGetAll {
    type Error = CommandError;

    fn try_from(value: RespArray) -> Result<Self, Self::Error> {
        let mut args = check_and_parse_command(value, "HGETALL", 1)?.into_iter();
        match args.next() {
            Some(RespFrame::BulkString(ref key)) => {
                let key = String::from_utf8(key.0.to_vec())?.to_string();
                println!("run command <hgetall {key}>");
                Ok(CommandHGetAll { key })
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
        buf.extend_from_slice(b"*3\r\n$4\r\nhget\r\n$3\r\nkey\r\n$5\r\nfield\r\n");
        let frame = RespArray::decode(&mut buf)?;
        let hget: CommandHGet = frame.try_into()?;
        assert_eq!(hget.key, "key");
        assert_eq!(hget.field, "field");

        buf.clear();
        buf.extend_from_slice(b"*4\r\n$4\r\nhset\r\n$3\r\nkey\r\n$5\r\nfield\r\n$5\r\nvalue\r\n");
        let frame = RespArray::decode(&mut buf)?;
        let hset: CommandHSet = frame.try_into()?;
        assert_eq!(hset.key, "key");
        assert_eq!(hset.field, "field");
        assert_eq!(hset.value, BulkString::new(b"value").into());

        buf.clear();
        buf.extend_from_slice(b"*2\r\n$7\r\nhgetall\r\n$3\r\nkey\r\n");
        let frame = RespArray::decode(&mut buf)?;
        let hgetall: CommandHGetAll = frame.try_into()?;
        assert_eq!(hgetall.key, "key");

        Ok(())
    }

    #[test]
    fn test_hset_and_hget_and_hgetall() -> Result<()> {
        let backend = Backend::new();
        let hset = CommandHSet {
            key: "key".to_string(),
            field: "field".to_string(),
            value: BulkString::new(b"value").into(),
        };
        let result = hset.execute(backend.clone());
        assert_eq!(result, SimpleString::new("OK").into());
        let hget = CommandHGet {
            key: "key".to_string(),
            field: "field".to_string(),
        };
        let result = hget.execute(backend.clone());
        assert_eq!(result, BulkString::new(b"value").into());
        let hgetall = CommandHGetAll {
            key: "key".to_string(),
        };
        let result = hgetall.execute(backend.clone());
        let mut m = RespMap::new();
        m.insert("field".to_string(), BulkString::new(b"value").into());
        assert_eq!(result, m.into());
        Ok(())
    }
}
