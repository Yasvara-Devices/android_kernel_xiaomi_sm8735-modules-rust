// ===========================================================================
// LAYER 1: Module Core Logic — wlan_crypto_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_init() -> u32 {
    return __wlan_crypto_init();
}

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_deinit() -> u32 {
    return __wlan_crypto_deinit();
}

