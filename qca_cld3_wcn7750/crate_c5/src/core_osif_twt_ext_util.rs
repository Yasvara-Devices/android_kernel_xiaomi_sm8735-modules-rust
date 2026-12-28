// ===========================================================================
// LAYER 1: Module Core Logic — osif_twt_ext_util
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/twt/src/osif_twt_ext_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut twt_ops: mlme_twt_ops = unsafe { { let mut __init: mlme_twt_ops = core::mem::zeroed();
__init.mlme_twt_enable_complete_cb = Some(osif_twt_enable_complete_cb);
__init.mlme_twt_disable_complete_cb = Some(osif_twt_disable_complete_cb);
__init.mlme_twt_setup_complete_cb = Some(osif_twt_setup_complete_cb);
__init.mlme_twt_teardown_complete_cb = Some(osif_twt_teardown_complete_cb);
__init.mlme_twt_pause_complete_cb = Some(osif_twt_pause_complete_cb);
__init.mlme_twt_resume_complete_cb = Some(osif_twt_resume_complete_cb);
__init.mlme_twt_nudge_complete_cb = Some(osif_twt_nudge_complete_cb);
__init.mlme_twt_notify_complete_cb = Some(osif_twt_notify_complete_cb);
__init.mlme_twt_ack_complete_cb = Some(osif_twt_ack_complete_cb);
__init.mlme_twt_vdev_create_cb = Some(osif_twt_create_work);
__init.mlme_twt_vdev_destroy_cb = Some(osif_twt_destroy_work);
__init } };
}
use __globals::twt_ops;

// source line 46
unsafe extern "C" fn osif_twt_get_global_ops() -> *mut mlme_twt_ops {
    return (((&raw mut (twt_ops))) as *mut mlme_twt_ops);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_register_cb() -> u32 {
    return ucfg_twt_set_osif_cb(Some(osif_twt_get_global_ops));
}

