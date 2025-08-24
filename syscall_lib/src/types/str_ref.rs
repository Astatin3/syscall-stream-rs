use std::fmt::Debug;
use std::ptr;
use std::{ffi::CStr, mem::transmute};

use bincode::de::read::Reader;
use bincode::enc::write::Writer;
use bincode::error::DecodeError;
use bincode::{BorrowDecode, Decode, Encode};
use log::trace;

use crate::{AsPtr, types::MAX_STR_LEN};

fn trunc(str: &str) -> String {
    let mut out_str = str[0..MAX_STR_LEN.min(str.len())].to_string();

    if str.len() > MAX_STR_LEN {
        out_str += "...";
    }

    out_str
}

pub struct StrRef(pub *const libc::c_char);

impl StrRef {
    pub fn new(ptr: libc::c_ulong) -> Self {
        Self(ptr as *const libc::c_char)
    }
    pub fn read(&self) -> String {
        let ptr = self.0 as *const libc::c_char;

        let c_str = unsafe { CStr::from_ptr(ptr) };

        c_str.to_string_lossy().to_string()
    }
}

impl Debug for StrRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(format!("\"{}\"", trunc(self.read().as_str())).as_str())
        // f.debug_tuple("Buf").field(self.read().len()).finish()
    }
}

impl AsPtr for StrRef {
    fn as_ptr(&self) -> libc::c_ulong {
        self.0 as libc::c_ulong
    }
}

impl<'de> Encode for StrRef {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        let data = unsafe { CStr::from_ptr(self.0 as *const libc::c_char) };
        let data = data.to_bytes_with_nul();

        // println!("len: {}, data: {:?}", data.len(), data);
        encoder.writer().write(&data.len().to_be_bytes())?;
        data.encode(encoder)?;
        Ok(())
    }
}

impl<'de, Context> Decode<Context> for StrRef {
    fn decode<D: bincode::de::Decoder<Context = Context>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        let mut len = [0u8; 8];
        decoder.reader().read(&mut len)?;
        let len = usize::from_be_bytes(len) + 1;

        let data = &decoder.reader().peek_read(len).unwrap()[1..];

        // [0u8; 32];
        // decoder.reader().read(&mut data)?;
        // trace!("len: {}, data: {:?}", len, data);
        let data = CStr::from_bytes_with_nul(&data).unwrap();

        let ptr = data.as_ptr();

        Ok(StrRef(ptr))
    }
}

impl<'de, Context> BorrowDecode<'de, Context> for StrRef {
    fn borrow_decode<D: bincode::de::BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        let mut len = [0u8; 8];
        decoder.reader().read(&mut len)?;
        let len = usize::from_be_bytes(len) + 1;

        let data = &decoder.reader().peek_read(len).unwrap()[1..];
        let data = CStr::from_bytes_with_nul(&data).unwrap();

        let ptr = data.as_ptr();

        Ok(StrRef(ptr))
    }
}
