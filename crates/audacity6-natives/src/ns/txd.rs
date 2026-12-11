//! GTA VI `TXD` native functions (4 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `TXD::DOES_STREAMED_TXD_EXIST` — Native ID `0x883D2D2F45FE9C4D` (`corroborated`).
///
/// - FiveM Lua alias: `DoesStreamedTxdExist`
/// - C++ signature: `BOOL DOES_STREAMED_TXD_EXIST(Hash p0)`
#[doc(alias = "DOES_STREAMED_TXD_EXIST")]
#[doc(alias = "DoesStreamedTxdExist")]
#[inline]
pub fn does_streamed_txd_exist(p0: Hash) -> bool {
    invoke(0x883D2D2F45FE9C4D, |args| {
        push_arg(args, &p0);
    })
}

/// `TXD::HAS_STREAMED_TXD_LOADED` — Native ID `0xEAF6001B418DA6E2` (`corroborated`).
///
/// - FiveM Lua alias: `HasStreamedTxdLoaded`
/// - C++ signature: `BOOL HAS_STREAMED_TXD_LOADED(Hash p0)`
#[doc(alias = "HAS_STREAMED_TXD_LOADED")]
#[doc(alias = "HasStreamedTxdLoaded")]
#[inline]
pub fn has_streamed_txd_loaded(p0: Hash) -> bool {
    invoke(0xEAF6001B418DA6E2, |args| {
        push_arg(args, &p0);
    })
}

/// `TXD::REQUEST_STREAMED_TXD` — Native ID `0x4B9BA7B224E42F80` (`corroborated`).
///
/// - FiveM Lua alias: `RequestStreamedTxd`
/// - C++ signature: `void REQUEST_STREAMED_TXD(Hash p0, BOOL p1)`
#[doc(alias = "REQUEST_STREAMED_TXD")]
#[doc(alias = "RequestStreamedTxd")]
#[inline]
pub fn request_streamed_txd(p0: Hash, p1: bool) {
    invoke(0x4B9BA7B224E42F80, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `TXD::SET_STREAMED_TXD_AS_NO_LONGER_NEEDED` — Native ID `0x089D534D7DCD0C82` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `SetStreamedTxdAsNoLongerNeeded`
/// - C++ signature: `void SET_STREAMED_TXD_AS_NO_LONGER_NEEDED(Hash p0)`
#[doc(alias = "SET_STREAMED_TXD_AS_NO_LONGER_NEEDED")]
#[doc(alias = "SetStreamedTxdAsNoLongerNeeded")]
#[inline]
pub fn set_streamed_txd_as_no_longer_needed(p0: Hash) {
    invoke(0x089D534D7DCD0C82, |args| {
        push_arg(args, &p0);
    })
}
