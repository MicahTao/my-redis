use crate::Frame;
use bytes::Bytes;
use std::time::Duration;
use tracing::{debug, instrument};

#[derive(Debug)]
pub struct Set {
    key: String,
    val: Bytes,
    expire: Option<Duration>,
}

impl Set {
    pub fn new(key: impl ToString, val: Bytes, expire: Option<Duration>) -> Set {
        Set { key: key.to_string(), val, expire }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn val(&self) -> &Bytes {
        &self.val
    }

    pub(crate) fn into_frame(self) -> Frame {
        let mut frame = Frame::array();
        frame.push_bulk(Bytes::from("set".as_bytes()));
        frame.push_bulk(Bytes::from(self.key.into_bytes()));
        frame.push_bulk(Bytes::from(self.val));
        frame
    }
}