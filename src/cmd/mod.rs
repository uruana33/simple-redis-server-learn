mod hmap;
mod map;

use crate::{Backend, RespArray, RespDecodeError, RespFrame, SimpleString};
use anyhow::Result;
use enum_dispatch::enum_dispatch;
use std::string::FromUtf8Error;
use thiserror::Error;

#[enum_dispatch]
pub trait CommandExecutor {
    fn execute(self, backend: Backend) -> RespFrame;
}

// 使用enum_dispatch实现CommandExecutor trait,以下代码都不需要了
/*
impl CommandExecutor for Command {
    fn execute(self, backend: Backend) -> RespFrame {
        match self {
            Command::Get(cmd) => cmd.execute(backend),
            Command::Set(cmd) => cmd.execute(backend),
            Command::HGet(cmd) => cmd.execute(backend),
            Command::HSet(cmd) => cmd.execute(backend),
            Command::HGetAll(cmd) => cmd.execute(backend),
            Command::Unknown(_) => SimpleString::new("OK").into(),
        }
    }
}
*/

// redis 客户端command是一个RespArray
// PING => "*1\r\n$4\r\nPING\r\n"
// SET key val => "*3\r\n$3\r\nset\r\n$3\r\nkey\r\n$3\r\nval\r\n"
// SET hello world => "*3\r\n$3\r\nset\r\n$5\r\nhello\r\n$5\r\nworld\r\n"
// GET key => "*2\r\n$3\r\nget\r\n$3\r\nkey\r\n"
// HSET aa bb 1 => "*4\r\n$4\r\nhset\r\n$2\r\naa\r\n$2\r\nbb\r\n$1\r\n1\r\n"
// HGET aa bb => "*3\r\n$4\r\nhget\r\n$2\r\naa\r\n$2\r\nbb\r\n"
// HGETALL aa => "*2\r\n$7\r\nHGETALL\r\n$2\r\naa\r\n"
// HSET xx 1 haha => "*4\r\n$4\r\nhset\r\n$2\r\nxx\r\n$1\r\n1\r\n$4\r\nhaha\r\n"
// HSET yy 2 0.12345 => "*4\r\n$4\r\nhset\r\n$2\r\nyy\r\n$1\r\n2\r\n$7\r\n0.12345\r\n"
// 从上面的例子可以看出RespArray的第一个元素是命令, 后面是命令的参数, 其中key, field的值是BulkString, value的类型可以是任何RespFrame
// TODO: 需要将这些RespArray转换为Command, 即要实现From<RespArray> for Command
#[derive(Debug)]
#[enum_dispatch(CommandExecutor)]
pub enum Command {
    Get(CommandGet),
    Set(CommandSet),
    HGet(CommandHGet),
    HSet(CommandHSet),
    HGetAll(CommandHGetAll),
    Unknown(UnknownCommand),
}

#[derive(Debug)]
pub struct CommandGet {
    key: String,
}

#[derive(Debug)]
pub struct CommandSet {
    key: String,
    value: RespFrame,
}

#[derive(Debug)]
pub struct CommandHGet {
    key: String,
    field: String,
}

#[derive(Debug)]
pub struct CommandHSet {
    key: String,
    field: String,
    value: RespFrame,
}

#[derive(Debug)]
pub struct CommandHGetAll {
    key: String,
}

#[derive(Debug)]
pub struct UnknownCommand;

impl CommandExecutor for UnknownCommand {
    fn execute(self, _backend: Backend) -> RespFrame {
        SimpleString::new("OK").into()
    }
}

#[derive(Error, Debug)]
pub enum CommandError {
    #[error("invalid command: {0}")]
    InvalidCommand(String),

    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    #[error("{0}")]
    RespError(#[from] RespDecodeError), // TODO:什么意思

    #[error("from utf8 error: {0}")]
    FromUtf8Error(#[from] FromUtf8Error),
}

impl TryFrom<RespFrame> for Command {
    type Error = CommandError;

    fn try_from(value: RespFrame) -> Result<Self, Self::Error> {
        match value {
            RespFrame::Array(ref arr) => Ok(Command::try_from(arr.clone())?),
            _ => Err(CommandError::InvalidCommand(format!(
                "invalid redis-cli command: {:?}",
                value
            ))),
        }
    }
}

impl TryFrom<RespArray> for Command {
    type Error = CommandError;

    fn try_from(value: RespArray) -> Result<Self, Self::Error> {
        match value.first() {
            Some(RespFrame::BulkString(ref cmd_name)) => {
                let cmd_name = cmd_name.as_ref();
                match cmd_name {
                    b"GET" => Ok(CommandGet::try_from(value)?.into()),
                    b"SET" => Ok(CommandSet::try_from(value)?.into()),
                    b"HGET" => Ok(CommandHGet::try_from(value)?.into()),
                    b"HSET" => Ok(CommandHSet::try_from(value)?.into()),
                    b"HGETALL" => Ok(CommandHGetAll::try_from(value)?.into()),
                    _ => Ok(UnknownCommand.into()),
                }
            }
            _ => Err(CommandError::InvalidCommand(format!(
                "invalid command: {:?}",
                value[0]
            ))),
        }
    }
}

// 使用enum_dispatch实现From trait,以下代码都不需要了
/*
// 为 Command 枚举实现 From trait
impl From<CommandGet> for Command {
    fn from(cmd: CommandGet) -> Self {
        Command::Get(cmd)
    }
}

impl From<CommandSet> for Command {
    fn from(cmd: CommandSet) -> Self {
        Command::Set(cmd)
    }
}

impl From<CommandHGet> for Command {
    fn from(cmd: CommandHGet) -> Self {
        Command::HGet(cmd)
    }
}

impl From<CommandHSet> for Command {
    fn from(cmd: CommandHSet) -> Self {
        Command::HSet(cmd)
    }
}

impl From<CommandHGetAll> for Command {
    fn from(cmd: CommandHGetAll) -> Self {
        Command::HGetAll(cmd)
    }
}

impl From<UnknownCommand> for Command {
    fn from(_cmd: UnknownCommand) -> Self {
        Command::Unknown(UnknownCommand)
    }
}
 */

pub fn check_and_parse_command(
    value: RespArray,
    command: &'static str,
    number_of_args: usize,
) -> Result<Vec<RespFrame>, CommandError> {
    if value.len() != number_of_args + 1 {
        return Err(CommandError::InvalidArgument(format!(
            "invalid command: {command}"
        )));
    }
    match value[0] {
        RespFrame::BulkString(ref cmd_name) => {
            let cmd_name = cmd_name.as_ref().to_ascii_uppercase();
            if cmd_name == command.as_bytes().to_ascii_uppercase() {
                let args = value.into_iter().skip(1).collect();
                Ok(args)
            } else {
                Err(CommandError::InvalidArgument(format!(
                    "invalid command: {command}"
                )))
            }
        }
        _ => Err(CommandError::InvalidArgument(format!(
            "invalid command: {command}"
        ))),
    }
}
