use anyhow::Result;
use bytes::BytesMut;
use futures::SinkExt;
use tokio::net::TcpStream;
use tokio_stream::StreamExt;
use tokio_util::codec::{Decoder, Encoder, Framed};
use tracing::info;

use crate::{
    cmd::{Command, CommandExecutor},
    Backend, RespDecode, RespDecodeError, RespEncode, RespFrame,
};

#[derive(Debug)]
struct RedisRequest {
    req: RespFrame,
    backend: Backend,
}

#[derive(Debug)]
struct RedisResponse {
    resp: RespFrame,
}

struct RespCodec;

impl RespCodec {
    fn new() -> Self {
        Self {}
    }
}

impl Encoder<RespFrame> for RespCodec {
    type Error = std::io::Error;

    fn encode(&mut self, item: RespFrame, dst: &mut BytesMut) -> Result<(), Self::Error> {
        dst.extend_from_slice(&item.encode());
        Ok(())
    }
}

impl Decoder for RespCodec {
    type Item = RespFrame;
    type Error = anyhow::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        match RespFrame::decode(src) {
            Ok(frame) => Ok(Some(frame)),
            Err(RespDecodeError::NotComplete) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}

pub async fn stream_handler(stream: TcpStream, backend: Backend) -> Result<()> {
    // 1. 读取请求
    // 2. 解析请求
    let mut framed = Framed::new(stream, RespCodec::new());
    // 3. 执行请求
    // 4. 返回响应
    // 这里next() 需要引入use tokio_stream::StreamExt; TODO: 需要去了解 cargo add tokio-stream
    loop {
        match framed.next().await {
            Some(Ok(frame)) => {
                info!("Received frame: {:?}", frame);
                let request = RedisRequest {
                    req: frame,
                    backend: backend.clone(),
                };
                let response = request_handler(request).await?;
                info!("Sending response: {:?}", response.resp);
                framed.send(response.resp).await?;
            }
            Some(Err(e)) => return Err(e),
            None => return Ok(()),
        }
    }
}

async fn request_handler(req: RedisRequest) -> Result<RedisResponse> {
    let cmd = Command::try_from(req.req)?;
    let resp = cmd.execute(req.backend.clone());
    Ok(RedisResponse { resp })
}
