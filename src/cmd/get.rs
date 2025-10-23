use crate::{Connection, Frame, Parse};
use bytes::Bytes;
use tracing::{debug, instrument};



#[derive(Debug)]
pub struct Get {
    key: String,

}

impl Get { 
    pub fn new(key: impl ToString) -> Get {
        Get {
            key: key.to_string(),
        }
    }

    pub(crate) fn into_frame(self) -> Frame {
        let mut frame = Frame::array();
        frame.push_bulk(Bytes::from("get".as_bytes()));
        frame.push_bulk(Bytes::from(self.key.into_bytes()));
        frame
    }
}