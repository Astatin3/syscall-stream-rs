use std::mem::transmute;
use std::ptr;
use std::{fmt::Debug, marker::PhantomData};

use bincode::{BorrowDecode, Decode, Encode};

use crate::AsPtr;

pub struct Ptr<T>(pub libc::c_ulong, PhantomData<T>);

impl<T> Ptr<T>
where
    T: Debug,
{
    pub fn new(location: libc::c_ulong) -> Self {
        Self(location, PhantomData) // ooo
    }
}

impl<T: Debug> Debug for Ptr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        unsafe {
            let ptr = transmute::<libc::c_ulong, *const T>(self.0);

            f.write_str(format!("0x{:X} -> {:?}", self.0, *ptr).as_str())
        }
    }
}

impl<T: Debug> AsPtr for Ptr<T> {
    fn as_ptr(&self) -> libc::c_ulong {
        self.0 as libc::c_ulong
    }
}

impl<T: Encode> Encode for Ptr<T> {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        let ptr = unsafe { transmute::<libc::c_ulong, *const T>(self.0) };
        let data = unsafe { ptr::read(ptr) };

        data.encode(encoder)?;
        Ok(())
    }
}

impl<T: Decode<Context> + Debug, Context> Decode<Context> for Ptr<T> {
    fn decode<D: bincode::de::Decoder<Context = Context>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        let data = <T>::decode(decoder)?;
        let ptr = &data as *const T;
        let ptr = unsafe { transmute::<*const T, libc::c_ulong>(ptr) };
        Ok(Ptr::new(ptr))
    }
}

impl<'de, T: BorrowDecode<'de, Context> + Debug, Context> BorrowDecode<'de, Context> for Ptr<T> {
    fn borrow_decode<D: bincode::de::BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        let data = <T>::borrow_decode(decoder)?;
        let ptr = &data as *const T;
        let ptr = unsafe { transmute::<*const T, libc::c_ulong>(ptr) };
        Ok(Ptr::new(ptr))
    }
}
