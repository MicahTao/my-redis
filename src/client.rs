// use mini_redis::cmd::{Get, Publish, Set, Subscribe, Unsubscribe};
use crate::cmd::{Get, Set};
use crate::{Connection, Frame};

// use async_stream::try_stream;
use bytes::Bytes;
use std::io::{Error, ErrorKind};
use std::time::Duration;
use tokio::net::{TcpStream, ToSocketAddrs};
// use tokio_stream::Stream;
use tracing::{debug, instrument};


pub struct Client {
    connection: Connection,
}

pub async fn connect<T: ToSocketAddrs>(addr: T) -> crate::Result<Client> {
    let socket = TcpStream::connect(addr).await?;

    Ok(Client {
        connection: Connection::new(socket),
    })
}

impl Client { 
    #[instrument(skip(self))]
    pub async fn get(&mut self, key: &str) -> crate::Result<Option<Bytes>> {
        let frame = Get::new(key).into_frame();

        debug!(request = ?frame); // debug! macro is used to print the request frame

        self.connection.write_frame(&frame).await?;

        match self.read_response().await? {
            Frame::Simple(val) => Ok(Some(val.into())),
            Frame::Bulk(val) => Ok(Some(val)),
            Frame::Null => Ok(None),
            frame => Err(frame.to_error()),
        }

    }

    #[instrument(skip(self))]
    pub async fn set(&mut self, key: &str, val: Bytes) -> crate::Result<()> {
        self.set_cmd(Set::new(key, val, None)).await
    }

    pub async fn set_expires(&mut self, key: &str, val: Bytes, expire: Duration) -> crate::Result<()> {
        self.set_cmd(Set::new(key, val, Some(expire))).await
    }

    async fn set_cmd(&mut self, cmd: Set) -> crate::Result<()> { 
        let frame = cmd.into_frame();

        debug!(request = ?frame);

        self.connection.write_frame(&frame).await?;

        match self.read_response().await? {
            Frame::Simple(response) if response == "OK" => Ok(()),
            frame => Err(frame.to_error()),
        }
    }


    


    async fn read_response(&mut self) -> crate::Result<Frame> {
        let response = self.connection.read_frame().await?;
        debug!(response = ?response);

        match response {
            Some(Frame::Error(msg)) => Err(msg.into()),
            Some(frame) => Ok(frame),
            None => Err(Error::new(ErrorKind::ConnectionReset, "Connection reset by peer").into()),
        }
    }





}
