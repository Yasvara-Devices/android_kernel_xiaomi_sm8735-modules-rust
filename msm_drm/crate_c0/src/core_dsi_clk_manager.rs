// ===========================================================================
// LAYER 1: Module Core Logic — dsi_clk_manager
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_clk_manager.c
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
    #[unsafe(no_mangle)]
    pub static mut dsi_mngr_clk_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
}
pub use __globals::dsi_mngr_clk_mutex;

// source line 78
unsafe extern "C" fn _get_clk_mngr_index(mut mngr: *mut dsi_clk_mngr, mut dsi_ctrl_index: u32, mut clk_mngr_index: *mut u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mngr)).dsi_ctrl_count))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(mngr)).ctrl_index)) as *mut u32)).wrapping_offset((i) as isize))) == (dsi_ctrl_index)) {
                (*(clk_mngr_index)) = ((i) as u32);
                return (0 as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_clk_set_link_frequencies(mut client: *mut core::ffi::c_void, mut freq: link_clk_freq, mut index: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut clk_mngr_index: i32 = (0 as i32);
    let mut c: *mut dsi_clk_client_info = ((client) as *mut dsi_clk_client_info);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    if (!(!(client).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mngr = (*(c)).mngr;
    rc = _get_clk_mngr_index(mngr, index, (((((&raw mut (clk_mngr_index))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to map control index %d\n\0".as_ptr()) as *const u8), index);
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut ((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((clk_mngr_index) as isize))).freq)) as *mut link_clk_freq)) as *mut core::ffi::c_void), (((((&raw mut (freq))) as *mut link_clk_freq)) as *const core::ffi::c_void), (16u64));
    return rc;
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_clk_set_esync_frequency(mut client: *mut core::ffi::c_void, mut freq: u64, mut index: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut clk_mngr_index: i32 = (0 as i32);
    let mut c: *mut dsi_clk_client_info = ((client) as *mut dsi_clk_client_info);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    if (!(!(client).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mngr = (*(c)).mngr;
    rc = _get_clk_mngr_index(mngr, index, (((((&raw mut (clk_mngr_index))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to map control index %d\n\0".as_ptr()) as *const u8), index);
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(mngr)).esync_clks)) as *mut dsi_esync_clk)).wrapping_offset((clk_mngr_index) as isize))).freq = freq;
    return rc;
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_clk_set_pixel_clk_rate(mut client: *mut core::ffi::c_void, mut pixel_clk: u64, mut index: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut c: *mut dsi_clk_client_info = ((client) as *mut dsi_clk_client_info);
    let mut mngr: *mut dsi_clk_mngr = (*(c)).mngr;
    if (*(mngr)).phy_pll_bypass {
        return (0 as i32);
    }
    rc = clk_set_rate((((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((index) as isize))).hs_clks).pixel_clk, pixel_clk);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set clk rate for pixel clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
    } else {
        (((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((index) as isize))).freq).pix_clk_rate = ((pixel_clk) as u32);
    }
    return rc;
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_clk_set_byte_clk_rate(mut client: *mut core::ffi::c_void, mut byte_clk: u64, mut byte_intf_clk: u64, mut index: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut c: *mut dsi_clk_client_info = ((client) as *mut dsi_clk_client_info);
    let mut mngr: *mut dsi_clk_mngr = (*(c)).mngr;
    if (*(mngr)).phy_pll_bypass {
        return (0 as i32);
    }
    rc = clk_set_rate((((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((index) as isize))).hs_clks).byte_clk, byte_clk);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set clk rate for byte clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
    } else {
        (((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((index) as isize))).freq).byte_clk_rate = ((byte_clk) as u32);
    }
    if !((((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((index) as isize))).hs_clks).byte_intf_clk).is_null() {
        rc = clk_set_rate((((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((index) as isize))).hs_clks).byte_intf_clk, byte_intf_clk);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set clk rate for byte intf clk=%d\n\0".as_ptr()) as *const u8), rc);
        } else {
            (((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((index) as isize))).freq).byte_intf_clk_rate = ((byte_intf_clk) as u32);
        }
    }
    return rc;
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_clk_update_parent(mut parent: *mut dsi_clk_link_set, mut child: *mut dsi_clk_link_set) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        rc = clk_set_parent((*(child)).byte_clk, (*(parent)).byte_clk);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set byte clk parent\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        rc = clk_set_parent((*(child)).pixel_clk, (*(parent)).pixel_clk);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set pixel clk parent\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_clk_prepare_enable(mut clk: *mut dsi_clk_link_set) -> i32 {
    let mut rc: i32 = clk_prepare_enable((*(clk)).byte_clk);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable byte src clk %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    rc = clk_prepare_enable((*(clk)).pixel_clk);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable pixel src clk %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return (0 as i32);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_clk_disable_unprepare(mut clk: *mut dsi_clk_link_set) {
    clk_disable_unprepare((*(clk)).pixel_clk);
    clk_disable_unprepare((*(clk)).byte_clk);
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_core_clk_start(mut c_clks: *mut dsi_core_clks) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_error_disable_core_clk: {
            '__lbl_error_disable_mnoc_clk: {
                '__lbl_error_disable_iface_clk: {
                    '__lbl_error_disable_bus_clk: {
                        rc = (0 as i32);
                        if !(((*(c_clks)).clks).mdp_core_clk).is_null() {
                            rc = clk_prepare_enable(((*(c_clks)).clks).mdp_core_clk);
                            if (rc) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable mdp_core_clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                                break '__lbl_error;
                            }
                        }
                        if !(((*(c_clks)).clks).mnoc_clk).is_null() {
                            rc = clk_prepare_enable(((*(c_clks)).clks).mnoc_clk);
                            if (rc) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable mnoc_clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                                break '__lbl_error_disable_core_clk;
                            }
                        }
                        if !(((*(c_clks)).clks).iface_clk).is_null() {
                            rc = clk_prepare_enable(((*(c_clks)).clks).iface_clk);
                            if (rc) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable iface_clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                                break '__lbl_error_disable_mnoc_clk;
                            }
                        }
                        if !(((*(c_clks)).clks).bus_clk).is_null() {
                            rc = clk_prepare_enable(((*(c_clks)).clks).bus_clk);
                            if (rc) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable bus_clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                                break '__lbl_error_disable_iface_clk;
                            }
                        }
                        if !(((*(c_clks)).clks).core_mmss_clk).is_null() {
                            rc = clk_prepare_enable(((*(c_clks)).clks).core_mmss_clk);
                            if (rc) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable core_mmss_clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                                break '__lbl_error_disable_bus_clk;
                            }
                        }
                        return rc;
                    } // label: error_disable_bus_clk
                    if !(((*(c_clks)).clks).bus_clk).is_null() {
                        clk_disable_unprepare(((*(c_clks)).clks).bus_clk);
                    }
                } // label: error_disable_iface_clk
                if !(((*(c_clks)).clks).iface_clk).is_null() {
                    clk_disable_unprepare(((*(c_clks)).clks).iface_clk);
                }
            } // label: error_disable_mnoc_clk
            if !(((*(c_clks)).clks).mnoc_clk).is_null() {
                clk_disable_unprepare(((*(c_clks)).clks).mnoc_clk);
            }
        } // label: error_disable_core_clk
        if !(((*(c_clks)).clks).mdp_core_clk).is_null() {
            clk_disable_unprepare(((*(c_clks)).clks).mdp_core_clk);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_core_clk_stop(mut c_clks: *mut dsi_core_clks) -> i32 {
    let mut rc: i32 = (0 as i32);
    if !(((*(c_clks)).clks).core_mmss_clk).is_null() {
        clk_disable_unprepare(((*(c_clks)).clks).core_mmss_clk);
    }
    if !(((*(c_clks)).clks).bus_clk).is_null() {
        clk_disable_unprepare(((*(c_clks)).clks).bus_clk);
    }
    if !(((*(c_clks)).clks).iface_clk).is_null() {
        clk_disable_unprepare(((*(c_clks)).clks).iface_clk);
    }
    if !(((*(c_clks)).clks).mnoc_clk).is_null() {
        clk_disable_unprepare(((*(c_clks)).clks).mnoc_clk);
    }
    if !(((*(c_clks)).clks).mdp_core_clk).is_null() {
        clk_disable_unprepare(((*(c_clks)).clks).mdp_core_clk);
    }
    return rc;
}

// source line 372
unsafe extern "C" fn dsi_link_hs_clk_set_rate(mut link_hs_clks: *mut dsi_link_hs_clk_info, mut index: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    let mut l_clks: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    '__lbl_error: {
        rc = (0 as i32);
        if ((index) >= ((2 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid DSI ctrl index\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        l_clks = { {
}
(((((((link_hs_clks) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_link_clks) };
        mngr = { {
}
(((((((l_clks) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((176 as u64)).wrapping_add(((((index) as u64)).wrapping_mul((48 as u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_mngr) };
        if (*(mngr)).is_cont_splash_enabled {
            return (0 as i32);
        }
        if (*(mngr)).phy_pll_bypass {
            return (0 as i32);
        }
        rc = clk_set_rate((*(link_hs_clks)).byte_clk, ((((*(l_clks)).freq).byte_clk_rate) as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: clk_set_rate failed for byte_clk rc = %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = clk_set_rate((*(link_hs_clks)).pixel_clk, ((((*(l_clks)).freq).pix_clk_rate) as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: clk_set_rate failed for pixel_clk rc = %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        if !((*(link_hs_clks)).byte_intf_clk).is_null() {
            rc = clk_set_rate((*(link_hs_clks)).byte_intf_clk, ((((*(l_clks)).freq).byte_intf_clk_rate) as u64));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: set_rate failed for byte_intf_clk rc = %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 429
unsafe extern "C" fn dsi_link_hs_clk_prepare(mut link_hs_clks: *mut dsi_link_hs_clk_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_byte_clk_err: {
        '__lbl_pixel_clk_err: {
            '__lbl_byte_intf_clk_err: {
                rc = (0 as i32);
                rc = clk_prepare((*(link_hs_clks)).byte_clk);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to prepare dsi byte clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_byte_clk_err;
                }
                rc = clk_prepare((*(link_hs_clks)).pixel_clk);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to prepare dsi pixel clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_pixel_clk_err;
                }
                if !((*(link_hs_clks)).byte_intf_clk).is_null() {
                    rc = clk_prepare((*(link_hs_clks)).byte_intf_clk);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to prepare dsi byte intf clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_byte_intf_clk_err;
                    }
                }
                return rc;
            } // label: byte_intf_clk_err
            clk_unprepare((*(link_hs_clks)).pixel_clk);
        } // label: pixel_clk_err
        clk_unprepare((*(link_hs_clks)).byte_clk);
    } // label: byte_clk_err
    return rc;
    0 as i32
}

// source line 464
unsafe extern "C" fn dsi_link_hs_clk_unprepare(mut link_hs_clks: *mut dsi_link_hs_clk_info) {
    if !((*(link_hs_clks)).byte_intf_clk).is_null() {
        clk_unprepare((*(link_hs_clks)).byte_intf_clk);
    }
    clk_unprepare((*(link_hs_clks)).pixel_clk);
    clk_unprepare((*(link_hs_clks)).byte_clk);
}

// source line 472
unsafe extern "C" fn dsi_link_hs_clk_enable(mut link_hs_clks: *mut dsi_link_hs_clk_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_byte_clk_err: {
        '__lbl_pixel_clk_err: {
            '__lbl_byte_intf_clk_err: {
                rc = (0 as i32);
                rc = clk_enable((*(link_hs_clks)).byte_clk);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to enable dsi byte clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_byte_clk_err;
                }
                rc = clk_enable((*(link_hs_clks)).pixel_clk);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to enable dsi pixel clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_pixel_clk_err;
                }
                if !((*(link_hs_clks)).byte_intf_clk).is_null() {
                    rc = clk_enable((*(link_hs_clks)).byte_intf_clk);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to enable dsi byte intf clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_byte_intf_clk_err;
                    }
                }
                return rc;
            } // label: byte_intf_clk_err
            clk_disable((*(link_hs_clks)).pixel_clk);
        } // label: pixel_clk_err
        clk_disable((*(link_hs_clks)).byte_clk);
    } // label: byte_clk_err
    return rc;
    0 as i32
}

// source line 507
unsafe extern "C" fn dsi_link_hs_clk_disable(mut link_hs_clks: *mut dsi_link_hs_clk_info) {
    if !((*(link_hs_clks)).byte_intf_clk).is_null() {
        clk_disable((*(link_hs_clks)).byte_intf_clk);
    }
    clk_disable((*(link_hs_clks)).pixel_clk);
    clk_disable((*(link_hs_clks)).byte_clk);
}

// source line 518
unsafe extern "C" fn dsi_link_hs_clk_start(mut link_hs_clks: *mut dsi_link_hs_clk_info, mut op_type: u32, mut index: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_error_unprepare: {
            rc = (0 as i32);
            if ((index) >= ((2 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid DSI ctrl index\n\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (((op_type) & ((((1 as i32)) as u32)))) != 0 {
                rc = dsi_link_hs_clk_set_rate(link_hs_clks, index);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set HS clk rates, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
            }
            if (((op_type) & ((((2 as i32)) as u32)))) != 0 {
                rc = dsi_link_hs_clk_prepare(link_hs_clks);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to prepare link HS clks, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
            }
            if (((op_type) & ((((4 as i32)) as u32)))) != 0 {
                rc = dsi_link_hs_clk_enable(link_hs_clks);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable link HS clks, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error_unprepare;
                }
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: HS Link clocks are enabled\n\0".as_ptr()) as *const u8));
            return rc;
        } // label: error_unprepare
        dsi_link_hs_clk_unprepare(link_hs_clks);
    } // label: error
    return rc;
    0 as i32
}

// source line 564
unsafe extern "C" fn dsi_link_hs_clk_stop(mut link_hs_clks: *mut dsi_link_hs_clk_info) -> i32 {
    dsi_link_hs_clk_disable(link_hs_clks);
    dsi_link_hs_clk_unprepare(link_hs_clks);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: HS Link clocks disabled\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 574
unsafe extern "C" fn dsi_link_lp_clk_start(mut link_lp_clks: *mut dsi_link_lp_clk_info, mut index: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    let mut l_clks: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    '__lbl_error: {
        '__lbl_prepare: {
            rc = (0 as i32);
            if ((index) >= ((2 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid DSI ctrl index\n\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            l_clks = { {
}
(((((((link_lp_clks) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_link_clks) };
            mngr = { {
}
(((((((l_clks) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((176 as u64)).wrapping_add(((((index) as u64)).wrapping_mul((48 as u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_mngr) };
            if (!(!(mngr).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            if (*(mngr)).is_cont_splash_enabled {
                break '__lbl_prepare;
            }
            rc = clk_set_rate((*(link_lp_clks)).esc_clk, ((((*(l_clks)).freq).esc_clk_rate) as u64));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: clk_set_rate failed for esc_clk rc = %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        } // label: prepare
        rc = clk_prepare_enable((*(link_lp_clks)).esc_clk);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to enable dsi esc clk\n\0".as_ptr()) as *const u8));
            clk_unprepare(((*(l_clks)).lp_clks).esc_clk);
        }
    } // label: error
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: LP Link clocks are enabled\n\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 620
unsafe extern "C" fn dsi_link_lp_clk_stop(mut link_lp_clks: *mut dsi_link_lp_clk_info) -> i32 {
    let mut l_clks: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    l_clks = { {
}
(((((((link_lp_clks) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_link_clks) };
    clk_disable_unprepare(((*(l_clks)).lp_clks).esc_clk);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: LP Link clocks are disabled\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 633
unsafe extern "C" fn dsi_display_core_clk_enable(mut clks: *mut dsi_core_clks, mut ctrl_count: u32, mut master_ndx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut clk: *mut dsi_core_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_core_clks);
    let mut m_clks: *mut dsi_core_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_core_clks);
    '__lbl_error: {
        '__lbl_error_disable_master: {
            rc = (0 as i32);
            m_clks = ((((clks).wrapping_offset((master_ndx) as isize))) as *mut dsi_core_clks);
            rc = dsi_core_clk_start(m_clks);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn on master clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (ctrl_count))) { break '__kf_loop_1; }
                    clk = ((((clks).wrapping_offset((i) as isize))) as *mut dsi_core_clks);
                    if (((!(!(clk).is_null()))) || (((clk) == (m_clks)))) {
                        continue '__kf_loop_1;
                    }
                    rc = dsi_core_clk_start(clk);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn on clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_error_disable_master;
                    }
                }
            }
            return rc;
        } // label: error_disable_master
        dsi_core_clk_stop(m_clks);
    } // label: error
    return rc;
    0 as i32
}

// source line 674
unsafe extern "C" fn dsi_display_link_clk_enable(mut clks: *mut dsi_link_clks, mut l_type: u32, mut ctrl_count: u32, mut master_ndx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut clk: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    let mut m_clks: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    '__lbl_error: {
        '__lbl_error_disable_master: {
            rc = (0 as i32);
            mngr = { {
}
(((((((clks) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((176 as u64)).wrapping_add(((((master_ndx) as u64)).wrapping_mul((48 as u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_mngr) };
            m_clks = ((((clks).wrapping_offset((master_ndx) as isize))) as *mut dsi_link_clks);
            if (((l_type) & ((((1 as i32)) as u32)))) != 0 {
                rc = dsi_link_lp_clk_start((((&raw mut (*(m_clks)).lp_clks)) as *mut dsi_link_lp_clk_info), ((master_ndx) as i32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn on master lp link clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
            }
            if (((l_type) & ((((2 as i32)) as u32)))) != 0 {
                if (!((*(mngr)).is_cont_splash_enabled)) {
                    (((*(mngr)).phy_config_cb).unwrap_unchecked())((*(mngr)).priv_data, ((1 as i32)) != 0);
                    (((*(mngr)).phy_pll_toggle_cb).unwrap_unchecked())((*(mngr)).priv_data, ((1 as i32)) != 0);
                }
                rc = dsi_link_hs_clk_start((((&raw mut (*(m_clks)).hs_clks)) as *mut dsi_link_hs_clk_info), (((7 as i32)) as u32), ((master_ndx) as i32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn on master hs link clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (ctrl_count))) { break '__kf_loop_1; }
                    clk = ((((clks).wrapping_offset((i) as isize))) as *mut dsi_link_clks);
                    if (((!(!(clk).is_null()))) || (((clk) == (m_clks)))) {
                        continue '__kf_loop_1;
                    }
                    if (((l_type) & ((((1 as i32)) as u32)))) != 0 {
                        rc = dsi_link_lp_clk_start((((&raw mut (*(clk)).lp_clks)) as *mut dsi_link_lp_clk_info), i);
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn on lp link clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_error_disable_master;
                        }
                    }
                    if (((l_type) & ((((2 as i32)) as u32)))) != 0 {
                        rc = dsi_link_hs_clk_start((((&raw mut (*(clk)).hs_clks)) as *mut dsi_link_hs_clk_info), (((7 as i32)) as u32), i);
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn on hs link clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_error_disable_master;
                        }
                    }
                }
            }
            return rc;
        } // label: error_disable_master
        if ((l_type) == ((((1 as i32)) as u32))) {
            dsi_link_lp_clk_stop((((&raw mut (*(m_clks)).lp_clks)) as *mut dsi_link_lp_clk_info));
        } else {
            if ((l_type) == ((((2 as i32)) as u32))) {
                dsi_link_hs_clk_stop((((&raw mut (*(m_clks)).hs_clks)) as *mut dsi_link_hs_clk_info));
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 750
unsafe extern "C" fn dsi_display_core_clk_disable(mut clks: *mut dsi_core_clks, mut ctrl_count: u32, mut master_ndx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut clk: *mut dsi_core_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_core_clks);
    let mut m_clks: *mut dsi_core_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_core_clks);
    '__lbl_error: {
        rc = (0 as i32);
        m_clks = ((((clks).wrapping_offset((master_ndx) as isize))) as *mut dsi_core_clks);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (ctrl_count))) { break '__kf_loop_1; }
                clk = ((((clks).wrapping_offset((i) as isize))) as *mut dsi_core_clks);
                if (((!(!(clk).is_null()))) || (((clk) == (m_clks)))) {
                    continue '__kf_loop_1;
                }
                rc = dsi_core_clk_stop(clk);
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: failed to turn off clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
            }
        }
        rc = dsi_core_clk_stop(m_clks);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn off master clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 789
unsafe extern "C" fn dsi_display_link_clk_disable(mut clks: *mut dsi_link_clks, mut l_type: u32, mut ctrl_count: u32, mut master_ndx: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut clk: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    let mut m_clks: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    mngr = { {
}
(((((((clks) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((176 as u64)).wrapping_add(((((master_ndx) as u64)).wrapping_mul((48 as u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_mngr) };
    m_clks = ((((clks).wrapping_offset((master_ndx) as isize))) as *mut dsi_link_clks);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ctrl_count))) { break '__kf_loop_1; }
            clk = ((((clks).wrapping_offset((i) as isize))) as *mut dsi_link_clks);
            if (((!(!(clk).is_null()))) || (((clk) == (m_clks)))) {
                continue '__kf_loop_1;
            }
            if (((l_type) & ((((1 as i32)) as u32)))) != 0 {
                rc = dsi_link_lp_clk_stop((((&raw mut (*(clk)).lp_clks)) as *mut dsi_link_lp_clk_info));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn off lp link clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                }
            }
            if (((l_type) & ((((2 as i32)) as u32)))) != 0 {
                rc = dsi_link_hs_clk_stop((((&raw mut (*(clk)).hs_clks)) as *mut dsi_link_hs_clk_info));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn off hs link clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
                }
            }
        }
    }
    if (((l_type) & ((((1 as i32)) as u32)))) != 0 {
        rc = dsi_link_lp_clk_stop((((&raw mut (*(m_clks)).lp_clks)) as *mut dsi_link_lp_clk_info));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn off master lp link clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
    }
    if (((l_type) & ((((2 as i32)) as u32)))) != 0 {
        rc = dsi_link_hs_clk_stop((((&raw mut (*(m_clks)).hs_clks)) as *mut dsi_link_hs_clk_info));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn off master hs link clocks, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        (((*(mngr)).phy_pll_toggle_cb).unwrap_unchecked())((*(mngr)).priv_data, ((0 as i32)) != 0);
    }
    return rc;
}

// source line 847
unsafe extern "C" fn dsi_clk_update_link_clk_state(mut mngr: *mut dsi_clk_mngr, mut l_clks: *mut dsi_link_clks, mut l_type: u32, mut l_state: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(mngr).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if enable {
            if ((*(mngr)).pre_clkon_cb).is_some() {
                rc = (((*(mngr)).pre_clkon_cb).unwrap_unchecked())((*(mngr)).priv_data, (((2 as i32)) as u32), l_type, l_state);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: pre link clk on cb failed for type %d\n\0".as_ptr()) as *const u8), l_type);
                    break '__lbl_error;
                }
            }
            rc = dsi_display_link_clk_enable(l_clks, l_type, (*(mngr)).dsi_ctrl_count, (*(mngr)).master_ndx);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to start link clk type %d rc=%d\n\0".as_ptr()) as *const u8), l_type, rc);
                break '__lbl_error;
            }
            if ((*(mngr)).post_clkon_cb).is_some() {
                rc = (((*(mngr)).post_clkon_cb).unwrap_unchecked())((*(mngr)).priv_data, (((2 as i32)) as u32), l_type, l_state);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: post link clk on cb failed for type %d\n\0".as_ptr()) as *const u8), l_type);
                    break '__lbl_error;
                }
            }
        } else {
            if ((*(mngr)).pre_clkoff_cb).is_some() {
                rc = (((*(mngr)).pre_clkoff_cb).unwrap_unchecked())((*(mngr)).priv_data, (((2 as i32)) as u32), l_type, l_state);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: pre link clk off cb failed\n\0".as_ptr()) as *const u8));
                }
            }
            rc = dsi_display_link_clk_disable(l_clks, l_type, (*(mngr)).dsi_ctrl_count, (*(mngr)).master_ndx);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to stop link clk type %d, rc = %d\n\0".as_ptr()) as *const u8), l_type, rc);
                break '__lbl_error;
            }
            if ((*(mngr)).post_clkoff_cb).is_some() {
                rc = (((*(mngr)).post_clkoff_cb).unwrap_unchecked())((*(mngr)).priv_data, (((2 as i32)) as u32), l_type, l_state);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: post link clk off cb failed\n\0".as_ptr()) as *const u8));
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 911
unsafe extern "C" fn dsi_clk_esync_clk_enable(mut mngr: *mut dsi_clk_mngr, mut index: i32) -> i32 {
    let mut esync_clk: *mut dsi_esync_clk = (((((((&raw mut (*(mngr)).esync_clks)) as *mut dsi_esync_clk)).wrapping_offset((index) as isize))) as *mut dsi_esync_clk);
    let mut rc: i32 = 0 as i32;
    if IS_ERR_OR_NULL(((((*(esync_clk)).clks).clk) as *const core::ffi::c_void)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: esync clock enable attempt with null clock handle\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(mngr)).is_cont_splash_enabled)) {
        rc = clk_set_rate(((*(esync_clk)).clks).clk, (*(esync_clk)).freq);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set rate for esync clk, freq = %llu, rc = %d\n\0".as_ptr()) as *const u8), (*(esync_clk)).freq, rc);
            return rc;
        }
    }
    rc = clk_prepare_enable(((*(esync_clk)).clks).clk);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable esync_clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return (0 as i32);
}

// source line 939
unsafe extern "C" fn dsi_clk_esync_clk_disable(mut mngr: *mut dsi_clk_mngr, mut index: i32) {
    let mut esync_clk: *mut dsi_esync_clk = (((((((&raw mut (*(mngr)).esync_clks)) as *mut dsi_esync_clk)).wrapping_offset((index) as isize))) as *mut dsi_esync_clk);
    if IS_ERR_OR_NULL(((((*(esync_clk)).clks).clk) as *const core::ffi::c_void)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: esync clock disable attempt with null clock handle\n\0".as_ptr()) as *const u8));
        return;
    }
    clk_disable_unprepare(((*(esync_clk)).clks).clk);
}

// source line 951
unsafe extern "C" fn dsi_clk_update_esync_clk_state(mut mngr: *mut dsi_clk_mngr, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(mngr).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if enable {
            rc = dsi_clk_esync_clk_enable(mngr, (((*(mngr)).master_ndx) as i32));
            if (rc) != 0 {
                break '__lbl_exit;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(mngr)).dsi_ctrl_count))) { break '__kf_loop_1; }
                    if ((((i) as u32)) == ((*(mngr)).master_ndx)) {
                        continue '__kf_loop_1;
                    }
                    rc = dsi_clk_esync_clk_enable(mngr, i);
                    if (rc) != 0 {
                        break '__lbl_exit;
                    }
                }
            }
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(mngr)).dsi_ctrl_count))) { break '__kf_loop_2; }
                    if ((((i) as u32)) == ((*(mngr)).master_ndx)) {
                        continue '__kf_loop_2;
                    }
                    dsi_clk_esync_clk_disable(mngr, i);
                }
            }
            dsi_clk_esync_clk_disable(mngr, (((*(mngr)).master_ndx) as i32));
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 989
unsafe extern "C" fn dsi_clk_update_osc_clk_state(mut mngr: *mut dsi_clk_mngr, mut enable: bool) -> i32 {
    let mut osc_clk: *mut dsi_osc_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_osc_clk);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        osc_clk = (((&raw mut (*(mngr)).osc_clk)) as *mut dsi_osc_clk);
        rc = (0 as i32);
        if enable {
            rc = clk_set_rate(((*(osc_clk)).clks).clk, (*(osc_clk)).freq);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set osc_clk rate, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_exit;
            }
            rc = clk_prepare_enable(((*(osc_clk)).clks).clk);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable osc_clk, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_exit;
            }
        } else {
            clk_disable_unprepare(((*(osc_clk)).clks).clk);
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 1014
unsafe extern "C" fn dsi_update_core_clks(mut mngr: *mut dsi_clk_mngr, mut c_clks: *mut dsi_core_clks) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((*(mngr)).core_clk_state) == ((0 as u32))) {
            rc = (((*(mngr)).pre_clkon_cb).unwrap_unchecked())((*(mngr)).priv_data, (((1 as i32)) as u32), (0 as u32), (((1 as i32)) as u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn on MDP FS rc= %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        }
        rc = dsi_display_core_clk_enable(c_clks, (*(mngr)).dsi_ctrl_count, (*(mngr)).master_ndx);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn on core clks rc = %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        if ((*(mngr)).post_clkon_cb).is_some() {
            rc = (((*(mngr)).post_clkon_cb).unwrap_unchecked())((*(mngr)).priv_data, (((1 as i32)) as u32), (0 as u32), (((1 as i32)) as u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: post clk on cb failed, rc = %d\n\0".as_ptr()) as *const u8), rc);
            }
        }
        (*(mngr)).core_clk_state = (((1 as i32)) as u32);
    } // label: error
    return rc;
    0 as i32
}

// source line 1049
unsafe extern "C" fn dsi_update_clk_state(mut mngr: *mut dsi_clk_mngr, mut c_clks: *mut dsi_core_clks, mut c_state: u32, mut l_clks: *mut dsi_link_clks, mut l_state: u32, mut e_clks: *mut dsi_esync_clk, mut e_state: u32, mut o_clk: *mut dsi_osc_clk, mut o_state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut l_c_on: bool = false;
    '__lbl_error: {
        rc = (0 as i32);
        l_c_on = ((0 as i32)) != 0;
        if (!(!(mngr).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: c_state = %d, l_state = %d, e_state = %d, o_state = %d\n\0".as_ptr()) as *const u8), (if !(c_clks).is_null() { c_state } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(l_clks).is_null() { l_state } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(e_clks).is_null() { e_state } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(o_clk).is_null() { o_state } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        if ((!(c_clks).is_null()) && (((c_state) == ((((1 as i32)) as u32))))) {
            rc = dsi_update_core_clks(mngr, c_clks);
        }
        if (rc) != 0 {
            break '__lbl_error;
        }
        if !(l_clks).is_null() {
            if ((l_state) == ((((1 as i32)) as u32))) {
                rc = dsi_clk_update_link_clk_state(mngr, l_clks, (((1 as i32)) as u32), l_state, ((1 as i32)) != 0);
                if (rc) != 0 {
                    break '__lbl_error;
                }
                rc = dsi_clk_update_link_clk_state(mngr, l_clks, (((2 as i32)) as u32), l_state, ((1 as i32)) != 0);
                if (rc) != 0 {
                    break '__lbl_error;
                }
            } else {
                if ((((((l_state) == ((0 as u32)))) && ((((*(mngr)).link_clk_state) == ((((2 as i32)) as u32)))))) && ((((*(mngr)).core_clk_state) != ((((1 as i32)) as u32))))) {
                    rc = dsi_display_core_clk_enable((((&raw mut (*(mngr)).core_clks)) as *mut dsi_core_clks), (*(mngr)).dsi_ctrl_count, (*(mngr)).master_ndx);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: core clks did not start\n\0".as_ptr()) as *const u8));
                        break '__lbl_error;
                    }
                    rc = dsi_display_link_clk_enable(l_clks, (0 as u32), (*(mngr)).dsi_ctrl_count, (*(mngr)).master_ndx);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: LP Link clks did not start\n\0".as_ptr()) as *const u8));
                        break '__lbl_error;
                    }
                    l_c_on = ((1 as i32)) != 0;
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ECG: core and Link_on\n\0".as_ptr()) as *const u8));
                }
                rc = dsi_clk_update_link_clk_state(mngr, l_clks, (((2 as i32)) as u32), l_state, ((0 as i32)) != 0);
                if (rc) != 0 {
                    break '__lbl_error;
                }
                rc = dsi_clk_update_link_clk_state(mngr, l_clks, (((1 as i32)) as u32), l_state, ((0 as i32)) != 0);
                if (rc) != 0 {
                    break '__lbl_error;
                }
                if (((((l_c_on) as i32)) != 0) && ((!(((((!(c_clks).is_null()) && (((c_state) == ((0 as u32)))))) && ((((*(mngr)).core_clk_state) == ((((2 as i32)) as u32))))))))) {
                    rc = dsi_display_core_clk_disable((((&raw mut (*(mngr)).core_clks)) as *mut dsi_core_clks), (*(mngr)).dsi_ctrl_count, (*(mngr)).master_ndx);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: core clks did not stop\n\0".as_ptr()) as *const u8));
                        break '__lbl_error;
                    }
                    l_c_on = ((0 as i32)) != 0;
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ECG: core off\n\0".as_ptr()) as *const u8));
                } else {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ECG: core off skip\n\0".as_ptr()) as *const u8));
                }
            }
            (*(mngr)).link_clk_state = l_state;
        }
        if !(e_clks).is_null() {
            rc = dsi_clk_update_esync_clk_state(mngr, ((e_state) == ((((1 as i32)) as u32))));
            if (rc) != 0 {
                break '__lbl_error;
            }
            (*(mngr)).esync_clk_state = e_state;
        }
        if !(o_clk).is_null() {
            rc = dsi_clk_update_osc_clk_state(mngr, ((o_state) == ((((1 as i32)) as u32))));
            if (rc) != 0 {
                break '__lbl_error;
            }
            (*(mngr)).osc_clk_state = o_state;
        }
        if ((!(c_clks).is_null()) && (((c_state) != ((((1 as i32)) as u32))))) {
            if ((((((c_state) == ((0 as u32)))) && ((((*(mngr)).core_clk_state) == ((((2 as i32)) as u32)))))) && ((!(l_c_on)))) {
                rc = dsi_display_core_clk_enable((((&raw mut (*(mngr)).core_clks)) as *mut dsi_core_clks), (*(mngr)).dsi_ctrl_count, (*(mngr)).master_ndx);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: core clks did not start\n\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ECG: core on\n\0".as_ptr()) as *const u8));
            } else {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ECG: core on skip\n\0".as_ptr()) as *const u8));
            }
            if ((*(mngr)).pre_clkoff_cb).is_some() {
                rc = (((*(mngr)).pre_clkoff_cb).unwrap_unchecked())((*(mngr)).priv_data, (((1 as i32)) as u32), (0 as u32), c_state);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: pre core clk off cb failed\n\0".as_ptr()) as *const u8));
                }
            }
            rc = dsi_display_core_clk_disable(c_clks, (*(mngr)).dsi_ctrl_count, (*(mngr)).master_ndx);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to turn off core clks rc = %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
            if ((c_state) == ((0 as u32))) {
                if ((*(mngr)).post_clkoff_cb).is_some() {
                    rc = (((*(mngr)).post_clkoff_cb).unwrap_unchecked())((*(mngr)).priv_data, (((1 as i32)) as u32), (0 as u32), (0 as u32));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: post clkoff cb fail, rc = %d\n\0".as_ptr()) as *const u8), rc);
                    }
                }
            }
            (*(mngr)).core_clk_state = c_state;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1248
unsafe extern "C" fn dsi_recheck_clk_state(mut mngr: *mut dsi_clk_mngr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut c: *mut dsi_clk_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_client_info);
    let mut new_core_clk_state: u32 = 0 as u32;
    let mut new_link_clk_state: u32 = 0 as u32;
    let mut new_esync_clk_state: u32 = 0 as u32;
    let mut new_osc_clk_state: u32 = 0 as u32;
    let mut old_c_clk_state: u32 = 0 as u32;
    let mut old_l_clk_state: u32 = 0 as u32;
    let mut old_e_clk_state: u32 = 0 as u32;
    let mut old_o_clk_state: u32 = 0 as u32;
    let mut c_clks: *mut dsi_core_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_core_clks);
    let mut l_clks: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    let mut e_clks: *mut dsi_esync_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_esync_clk);
    let mut o_clk: *mut dsi_osc_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_osc_clk);
    '__lbl_error: {
        rc = (0 as i32);
        pos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        new_core_clk_state = (0 as u32);
        new_link_clk_state = (0 as u32);
        new_esync_clk_state = (0 as u32);
        new_osc_clk_state = (0 as u32);
        old_c_clk_state = (0 as u32);
        old_l_clk_state = (0 as u32);
        old_e_clk_state = (0 as u32);
        old_o_clk_state = (0 as u32);
        c_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_core_clks);
        l_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
        e_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_esync_clk);
        o_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_osc_clk);
        {
            pos = (*((((&raw mut (*(mngr)).client_list)) as *mut list_head))).next;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
                if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(mngr)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                c = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_client_info) };
                if (((*(c)).core_clk_state) == ((((1 as i32)) as u32))) {
                    new_core_clk_state = (((1 as i32)) as u32);
                    break '__kf_loop_1;
                } else {
                    if (((*(c)).core_clk_state) == ((((2 as i32)) as u32))) {
                        new_core_clk_state = (((2 as i32)) as u32);
                    }
                }
            }
        }
        {
            pos = (*((((&raw mut (*(mngr)).client_list)) as *mut list_head))).next;
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
                if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(mngr)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                c = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_client_info) };
                if (((*(c)).link_clk_state) == ((((1 as i32)) as u32))) {
                    new_link_clk_state = (((1 as i32)) as u32);
                    break '__kf_loop_2;
                } else {
                    if (((*(c)).link_clk_state) == ((((2 as i32)) as u32))) {
                        new_link_clk_state = (((2 as i32)) as u32);
                    }
                }
            }
        }
        {
            pos = (*((((&raw mut (*(mngr)).client_list)) as *mut list_head))).next;
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
                if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(mngr)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                c = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_client_info) };
                if (((*(c)).esync_clk_state) == ((((1 as i32)) as u32))) {
                    new_esync_clk_state = (((1 as i32)) as u32);
                    break '__kf_loop_3;
                } else {
                    if (((*(c)).esync_clk_state) == ((((2 as i32)) as u32))) {
                        new_esync_clk_state = (((2 as i32)) as u32);
                    }
                }
            }
        }
        {
            pos = (*((((&raw mut (*(mngr)).client_list)) as *mut list_head))).next;
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
                if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(mngr)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                c = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_client_info) };
                if (((*(c)).osc_clk_state) == ((((1 as i32)) as u32))) {
                    new_osc_clk_state = (((1 as i32)) as u32);
                    break '__kf_loop_4;
                } else {
                    if (((*(c)).osc_clk_state) == ((((2 as i32)) as u32))) {
                        new_osc_clk_state = (((2 as i32)) as u32);
                    }
                }
            }
        }
        if ((new_core_clk_state) != ((*(mngr)).core_clk_state)) {
            c_clks = (((&raw mut (*(mngr)).core_clks)) as *mut dsi_core_clks);
        }
        if ((new_link_clk_state) != ((*(mngr)).link_clk_state)) {
            l_clks = (((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks);
        }
        if ((new_esync_clk_state) != ((*(mngr)).esync_clk_state)) {
            e_clks = (((&raw mut (*(mngr)).esync_clks)) as *mut dsi_esync_clk);
        }
        if ((new_osc_clk_state) != ((*(mngr)).osc_clk_state)) {
            o_clk = (((&raw mut (*(mngr)).osc_clk)) as *mut dsi_osc_clk);
        }
        old_c_clk_state = (*(mngr)).core_clk_state;
        old_l_clk_state = (*(mngr)).link_clk_state;
        old_e_clk_state = (*(mngr)).esync_clk_state;
        old_o_clk_state = (*(mngr)).osc_clk_state;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: c_clk_state (%d -> %d), l_clk_state (%d -> %d)\n\0".as_ptr()) as *const u8), old_c_clk_state, new_core_clk_state, old_l_clk_state, new_link_clk_state);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: e_clk_state (%d -> %d), o_clk_state (%d -> %d)\n\0".as_ptr()) as *const u8), old_e_clk_state, new_esync_clk_state, old_o_clk_state, new_osc_clk_state);
        if ((((((!(c_clks).is_null()) || (!(l_clks).is_null()))) || (!(e_clks).is_null()))) || (!(o_clk).is_null())) {
            rc = dsi_update_clk_state(mngr, c_clks, new_core_clk_state, l_clks, new_link_clk_state, e_clks, new_esync_clk_state, o_clk, new_osc_clk_state);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to update clock state, rc = %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_clk_req_state(mut client: *mut core::ffi::c_void, mut clk: u32, mut state: u32, mut take_lock: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut c: *mut dsi_clk_client_info = ((client) as *mut dsi_clk_client_info);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    let mut changed: bool = ((0 as i32)) != 0;
    if (((((((!(!(client).is_null()))) || ((!((clk) != 0))))) || (((clk) >= ((((16 as i32)) as u32)))))) || (((state) > ((((2 as i32)) as u32))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params, client = %pK, clk = 0x%x, state = %d\n\0".as_ptr()) as *const u8), client, clk, state);
        return ((22 as i32)).wrapping_neg();
    }
    mngr = (*(c)).mngr;
    if take_lock {
        mutex_lock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s]%s: CLK=%d, new_state=%d, core=%d, linkl=%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(mngr)).name)) as *mut u8), (((&raw mut (*(c)).name)) as *mut u8), clk, state, (*(c)).core_clk_state, (*(c)).link_clk_state);
    if ((state) == ((((1 as i32)) as u32))) {
        if (((clk) & ((((1 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(c)).core_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(c)).core_clk_state) != ((((1 as i32)) as u32))) {
                (*(c)).core_clk_state = (((1 as i32)) as u32);
                changed = ((1 as i32)) != 0;
            }
        }
        if (((clk) & ((((2 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(c)).link_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(c)).link_clk_state) != ((((1 as i32)) as u32))) {
                (*(c)).link_clk_state = (((1 as i32)) as u32);
                changed = ((1 as i32)) != 0;
            }
        }
        if (((clk) & ((((4 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(c)).esync_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(c)).esync_clk_state) != ((((1 as i32)) as u32))) {
                (*(c)).esync_clk_state = (((1 as i32)) as u32);
                changed = ((1 as i32)) != 0;
            }
        }
        if (((clk) & ((((8 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(c)).osc_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(c)).osc_clk_state) != ((((1 as i32)) as u32))) {
                (*(c)).osc_clk_state = (((1 as i32)) as u32);
                changed = ((1 as i32)) != 0;
            }
        }
    } else {
        if ((((state) == ((((2 as i32)) as u32)))) || (((state) == ((0 as u32))))) {
            if (((clk) & ((((1 as i32)) as u32)))) != 0 {
                if (((*(c)).core_refcount) == ((0 as u32))) {
                    if (((((*(c)).core_clk_state) == ((((2 as i32)) as u32)))) && (((state) == ((0 as u32))))) {
                        changed = ((1 as i32)) != 0;
                        (*(c)).core_clk_state = (0 as u32);
                    } else {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Core refcount is zero for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(c)).name)) as *mut u8));
                    }
                } else {
                    { let __lp = ((&raw mut (*(c)).core_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    if (((*(c)).core_refcount) == ((0 as u32))) {
                        (*(c)).core_clk_state = state;
                        changed = ((1 as i32)) != 0;
                    }
                }
            }
            if (((clk) & ((((2 as i32)) as u32)))) != 0 {
                if (((*(c)).link_refcount) == ((0 as u32))) {
                    if (((((*(c)).link_clk_state) == ((((2 as i32)) as u32)))) && (((state) == ((0 as u32))))) {
                        changed = ((1 as i32)) != 0;
                        (*(c)).link_clk_state = (0 as u32);
                    } else {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Link refcount is zero for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(c)).name)) as *mut u8));
                    }
                } else {
                    { let __lp = ((&raw mut (*(c)).link_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    if (((*(c)).link_refcount) == ((0 as u32))) {
                        (*(c)).link_clk_state = state;
                        changed = ((1 as i32)) != 0;
                    }
                }
            }
            if (((clk) & ((((4 as i32)) as u32)))) != 0 {
                if (((*(c)).esync_refcount) == ((0 as u32))) {
                    if (((((*(c)).esync_clk_state) == ((((2 as i32)) as u32)))) && (((state) == ((0 as u32))))) {
                        changed = ((1 as i32)) != 0;
                        (*(c)).esync_clk_state = (0 as u32);
                    } else {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Esync refcount is zero for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(c)).name)) as *mut u8));
                    }
                } else {
                    { let __lp = ((&raw mut (*(c)).esync_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    if (((*(c)).esync_refcount) == ((0 as u32))) {
                        (*(c)).esync_clk_state = state;
                        changed = ((1 as i32)) != 0;
                    }
                }
            }
            if (((clk) & ((((8 as i32)) as u32)))) != 0 {
                if (((*(c)).osc_refcount) == ((0 as u32))) {
                    if (((((*(c)).osc_clk_state) == ((((2 as i32)) as u32)))) && (((state) == ((0 as u32))))) {
                        changed = ((1 as i32)) != 0;
                        (*(c)).osc_clk_state = (0 as u32);
                    } else {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Osc refcount is zero for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(c)).name)) as *mut u8));
                    }
                } else {
                    { let __lp = ((&raw mut (*(c)).osc_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    if (((*(c)).osc_refcount) == ((0 as u32))) {
                        (*(c)).osc_clk_state = state;
                        changed = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s]%s: changed=%d\0".as_ptr()) as *const u8), (((&raw mut (*(mngr)).name)) as *mut u8), (((&raw mut (*(c)).name)) as *mut u8), ((changed) as i32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Core  (ref=%d, state=%d), Link (ref=%d, state=%d)\0".as_ptr()) as *const u8), (*(c)).core_refcount, (*(c)).core_clk_state, (*(c)).link_refcount, (*(c)).link_clk_state);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Esync (ref=%d, state=%d), Osc  (ref=%d, state=%d)\0".as_ptr()) as *const u8), (*(c)).esync_refcount, (*(c)).esync_clk_state, (*(c)).osc_refcount, (*(c)).osc_clk_state);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_clk_req_state\0".as_ptr()) as *const u8), (1503 as i32), ((-1i128) as i32), client, (*(c)).core_refcount, (*(c)).link_refcount, ((changed) as i32), (3235823343 as u32));
    if changed {
        rc = dsi_recheck_clk_state(mngr);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to adjust clock state rc = %d\n\0".as_ptr()) as *const u8), rc);
        }
    }
    if take_lock {
        mutex_unlock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    }
    return rc;
}

// source line 1517
unsafe extern "C" fn dsi_display_link_clk_force_update(mut client: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut c: *mut dsi_clk_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_client_info);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    let mut l_clks: *mut dsi_link_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_clks);
    '__lbl_error: {
        rc = (0 as i32);
        c = ((client) as *mut dsi_clk_client_info);
        mngr = (*(c)).mngr;
        mutex_lock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
        l_clks = (((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks);
        if (((*(mngr)).link_clk_state) == ((0 as u32))) {
            rc = ((11 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = dsi_clk_update_link_clk_state(mngr, l_clks, (((3 as i32)) as u32), (0 as u32), ((0 as i32)) != 0);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = dsi_clk_update_link_clk_state(mngr, l_clks, (((3 as i32)) as u32), (((1 as i32)) as u32), ((1 as i32)) != 0);
        if (rc) != 0 {
            break '__lbl_error;
        }
    } // label: error
    mutex_unlock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_link_clk_force_update_ctrl(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(handle).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid arg\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (dsi_mngr_clk_mutex))) as *mut mutex));
    rc = dsi_display_link_clk_force_update(handle);
    mutex_unlock((((&raw mut (dsi_mngr_clk_mutex))) as *mut mutex));
    return rc;
}

// source line 1574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_clk_ctrl(mut handle: *mut core::ffi::c_void, mut clk_type: u32, mut clk_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(handle).is_null()))) || (((clk_type) >= ((((16 as i32)) as u32)))))) || (((clk_state) > ((((2 as i32)) as u32))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid arg\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (dsi_mngr_clk_mutex))) as *mut mutex));
    rc = dsi_clk_req_state(handle, clk_type, clk_state, ((1 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed set clk state, rc = %d\n\0".as_ptr()) as *const u8), rc);
    }
    mutex_unlock((((&raw mut (dsi_mngr_clk_mutex))) as *mut mutex));
    return rc;
}

// source line 1594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_clk_ctrl_nolock(mut handle: *mut core::ffi::c_void, mut clk_type: u32, mut clk_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(handle).is_null()))) || (((clk_type) >= ((((16 as i32)) as u32)))))) || (((clk_state) > ((((2 as i32)) as u32))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid arg\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rc = dsi_clk_req_state(handle, clk_type, clk_state, ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed set clk state, rc = %d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 1612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_clk_mngr_get_clk_rate(mut handle: *mut core::ffi::c_void, mut idx: u32, mut clk_type: u32, mut clk_rate: *mut u64) -> i32 {
    let mut client: *mut dsi_clk_client_info = ((handle) as *mut dsi_clk_client_info);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    if (!(!(client).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid client\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mngr = (*(client)).mngr;
    if (!(!(mngr).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid manager\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((clk_type) == ((((4 as i32)) as u32))) {
        (*(clk_rate)) = clk_get_rate((((*((((&raw mut (*(mngr)).esync_clks)) as *mut dsi_esync_clk)).wrapping_offset((idx) as isize))).clks).clk);
    } else {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: getting clock rate not supported for clk_type %d\0".as_ptr()) as *const u8), clk_type);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_register_clk_handle(mut clk_mngr: *mut core::ffi::c_void, mut client: *mut u8) -> *mut core::ffi::c_void {
    let mut handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    let mut c: *mut dsi_clk_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_client_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        mngr = ((clk_mngr) as *mut dsi_clk_mngr);
        if (!(!(mngr).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: bad params\n\0".as_ptr()) as *const u8));
            return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
        }
        mutex_lock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
        c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dsi_clk_client_info);
        if (!(!(c).is_null())) {
            handle = __kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64);
            break '__lbl_error;
        }
        sized_strscpy((((&raw mut (*(c)).name)) as *mut u8), ((client) as *const u8), (((32 as i32)) as u64));
        (*(c)).mngr = mngr;
        list_add((((&raw mut (*(c)).list)) as *mut list_head), (((&raw mut (*(mngr)).client_list)) as *mut list_head));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s]: Added new client (%s)\n\0".as_ptr()) as *const u8), (((&raw mut (*(mngr)).name)) as *mut u8), (((&raw mut (*(c)).name)) as *mut u8));
        handle = ((c) as *mut core::ffi::c_void);
    } // label: error
    mutex_unlock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    return handle;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_deregister_clk_handle(mut client: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut c: *mut dsi_clk_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_client_info);
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut node: *mut dsi_clk_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_client_info);
    '__lbl_error: {
        rc = (0 as i32);
        c = ((client) as *mut dsi_clk_client_info);
        pos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_client_info);
        if (!(!(client).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mngr = (*(c)).mngr;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: ENTER\n\0".as_ptr()) as *const u8), (((&raw mut (*(mngr)).name)) as *mut u8));
        mutex_lock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
        (*(c)).core_clk_state = (0 as u32);
        (*(c)).link_clk_state = (0 as u32);
        rc = dsi_recheck_clk_state(mngr);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: clock state recheck failed rc = %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        {
            { { let __v: *mut list_head = (*((((&raw mut (*(mngr)).client_list)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
                if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(mngr)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                node = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_client_info) };
                if ((node) == (c)) {
                    list_del((((&raw mut (*(node)).list)) as *mut list_head));
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Removed device (%s)\n\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
                    kfree(((node) as *const core::ffi::c_void));
                    break '__kf_loop_1;
                }
            }
        }
    } // label: error
    mutex_unlock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: EXIT, rc = %d\n\0".as_ptr()) as *const u8), (((&raw mut (*(mngr)).name)) as *mut u8), rc);
    return rc;
    0 as i32
}

// source line 1713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_clk_mngr_update_splash_status(mut clk_mgr: *mut core::ffi::c_void, mut status: bool) {
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    if (!(!(clk_mgr).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return;
    }
    mngr = ((clk_mgr) as *mut dsi_clk_mngr);
    (*(mngr)).is_cont_splash_enabled = status;
}

// source line 1726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_dump_clk_handle_state(mut client: *mut core::ffi::c_void) -> i32 {
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    let mut c: *mut dsi_clk_client_info = ((client) as *mut dsi_clk_client_info);
    if (((!(!(c).is_null()))) || ((!(!((*(c)).mngr).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mngr = (*(c)).mngr;
    mutex_lock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: [%s]%s: Core (ref=%d, state=%d), Link (ref=%d, state=%d)\n\0".as_ptr()) as *const u8), (((&raw mut (*(mngr)).name)) as *mut u8), (((&raw mut (*(c)).name)) as *mut u8), (*(c)).core_refcount, (*(c)).core_clk_state, (*(c)).link_refcount, (*(c)).link_clk_state);
    mutex_unlock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 1747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_clk_mngr_register(mut info: *mut dsi_clk_info) -> *mut core::ffi::c_void {
    let mut mngr: *mut dsi_clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_mngr);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        i = (0 as i32);
        if (!(!(info).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
        }
        mngr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((408u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((408u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dsi_clk_mngr);
        if (!(!(mngr).is_null())) {
            mngr = ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dsi_clk_mngr);
            break '__lbl_error;
        }
        {
            __mutex_init((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex), ((b"&mngr->clk_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*(mngr)).dsi_ctrl_count = (*(info)).dsi_ctrl_count;
        (*(mngr)).master_ndx = (*(info)).master_ndx;
        if (((*(mngr)).dsi_ctrl_count) > ((((2 as i32)) as u32))) {
            kfree(((mngr) as *const core::ffi::c_void));
            return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(mngr)).dsi_ctrl_count))) { break '__kf_loop_1; }
                memcpy((((((&raw mut ((*((((&raw mut (*(mngr)).core_clks)) as *mut dsi_core_clks)).wrapping_offset((i) as isize))).clks)) as *mut dsi_core_clk_info)) as *mut core::ffi::c_void), (((((((((&raw mut (*(info)).c_clks)) as *mut dsi_core_clk_info)).wrapping_offset((i) as isize))) as *mut dsi_core_clk_info)) as *const core::ffi::c_void), (48u64));
                memcpy((((((&raw mut ((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((i) as isize))).hs_clks)) as *mut dsi_link_hs_clk_info)) as *mut core::ffi::c_void), (((((((((&raw mut (*(info)).l_hs_clks)) as *mut dsi_link_hs_clk_info)).wrapping_offset((i) as isize))) as *mut dsi_link_hs_clk_info)) as *const core::ffi::c_void), (24u64));
                memcpy((((((&raw mut ((*((((&raw mut (*(mngr)).link_clks)) as *mut dsi_link_clks)).wrapping_offset((i) as isize))).lp_clks)) as *mut dsi_link_lp_clk_info)) as *mut core::ffi::c_void), (((((((((&raw mut (*(info)).l_lp_clks)) as *mut dsi_link_lp_clk_info)).wrapping_offset((i) as isize))) as *mut dsi_link_lp_clk_info)) as *const core::ffi::c_void), (8u64));
                memcpy((((((&raw mut ((*((((&raw mut (*(mngr)).esync_clks)) as *mut dsi_esync_clk)).wrapping_offset((i) as isize))).clks)) as *mut dsi_esync_clk_info)) as *mut core::ffi::c_void), (((((((((&raw mut (*(info)).e_clks)) as *mut dsi_esync_clk_info)).wrapping_offset((i) as isize))) as *mut dsi_esync_clk_info)) as *const core::ffi::c_void), (8u64));
                (*((((&raw mut (*(mngr)).ctrl_index)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(info)).ctrl_index)) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        memcpy((((((&raw mut ((*(mngr)).osc_clk).clks)) as *mut dsi_osc_clk_info)) as *mut core::ffi::c_void), (((((&raw mut (*(info)).o_clk)) as *mut dsi_osc_clk_info)) as *const core::ffi::c_void), (8u64));
        INIT_LIST_HEAD((((&raw mut (*(mngr)).client_list)) as *mut list_head));
        (*(mngr)).pre_clkon_cb = (*(info)).pre_clkon_cb;
        (*(mngr)).post_clkon_cb = (*(info)).post_clkon_cb;
        (*(mngr)).pre_clkoff_cb = (*(info)).pre_clkoff_cb;
        (*(mngr)).post_clkoff_cb = (*(info)).post_clkoff_cb;
        (*(mngr)).phy_config_cb = (*(info)).phy_config_cb;
        (*(mngr)).phy_pll_toggle_cb = (*(info)).phy_pll_toggle_cb;
        (*(mngr)).priv_data = (*(info)).priv_data;
        (*(mngr)).phy_pll_bypass = (*(info)).phy_pll_bypass;
        memcpy((((((&raw mut (*(mngr)).name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(info)).name)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    } // label: error
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: EXIT, rc = %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err(((mngr) as *const core::ffi::c_void)));
    return ((mngr) as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_clk_mngr_deregister(mut clk_mngr: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mngr: *mut dsi_clk_mngr = ((clk_mngr) as *mut dsi_clk_mngr);
    let mut position: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut node: *mut dsi_clk_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_client_info);
    if (!(!(mngr).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: ENTER\n\0".as_ptr()) as *const u8), (((&raw mut (*(mngr)).name)) as *mut u8));
    mutex_lock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut (*(mngr)).client_list)) as *mut list_head))).next; position = __v; __v }; { let __v: *mut list_head = (*(position)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; position = __v; __v }; { let __v: *mut list_head = (*(position)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((position) as *const list_head), (((((&raw mut (*(mngr)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            node = { {
}
(((((((position) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_clk_client_info) };
            list_del((((&raw mut (*(node)).list)) as *mut list_head));
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Removed device (%s)\n\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
            kfree(((node) as *const core::ffi::c_void));
        }
    }
    rc = dsi_recheck_clk_state(mngr);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable all clocks\n\0".as_ptr()) as *const u8));
    }
    mutex_unlock((((&raw mut (*(mngr)).clk_mutex)) as *mut mutex));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: EXIT, rc = %d\n\0".as_ptr()) as *const u8), (((&raw mut (*(mngr)).name)) as *mut u8), rc);
    kfree(((mngr) as *const core::ffi::c_void));
    return rc;
}

