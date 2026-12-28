// ===========================================================================
// LAYER 1: Module Core Logic — common_nxp
// Source: nxp/opensource/driver/nfc/common_nxp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 38
unsafe extern "C" fn get_nfcc_chip_type_dl(mut nfc_dev: *mut nfc_dev) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rsp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut chip_type: u32 = 0 as u32;
    '__lbl_err: {
        ret = (0 as i32);
        cmd = (*(nfc_dev)).write_kbuf;
        rsp = (*(nfc_dev)).read_kbuf;
        chip_type = (((255 as i32)) as u32);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((4 as i32)) as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((241 as i32)) as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((110 as i32)) as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((239 as i32)) as u8);
        (0 as i32);
        ret = (((*(nfc_dev)).nfc_write).unwrap_unchecked())(nfc_dev, (((*(nfc_dev)).write_kbuf) as *const u8), (((8 as i32)) as u64), (3 as i32));
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013NxpDrv: %s: - nfc get version cmd error ret %d\n\0".as_ptr()) as *const u8), ((b"get_nfcc_chip_type_dl\0".as_ptr()) as *const u8), ret) };
            break '__lbl_err;
        }
        memset(((rsp) as *mut core::ffi::c_void), (0 as i32), (((20 as i32)) as u64));
        (0 as i32);
        ret = (((*(nfc_dev)).nfc_read).unwrap_unchecked())(nfc_dev, rsp, (((20 as i32)) as u64), (2000 as i32));
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013NxpDrv: %s: - nfc get version rsp error ret %d\n\0".as_ptr()) as *const u8), ((b"get_nfcc_chip_type_dl\0".as_ptr()) as *const u8), ret) };
            break '__lbl_err;
        }
        if (((((((*(rsp).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32)))) && (((ret) >= ((20 as i32))))) {
            (*(nfc_dev)).fw_major_version = (*(rsp).wrapping_offset(((7 as i32)) as isize));
            if (((((((*(rsp).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((1 as i32)))) && ((((((*(rsp).wrapping_offset(((7 as i32)) as isize))) as i32)) == ((16 as i32))))) {
                chip_type = (((1 as i32)) as u32);
            } else {
                if (((((((*(rsp).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((1 as i32)))) && ((((((*(rsp).wrapping_offset(((7 as i32)) as isize))) as i32)) == ((1 as i32))))) {
                    chip_type = (((2 as i32)) as u32);
                }
            }
            (0 as i32);
            (((*(nfc_dev)).nqx_info).info).chip_type = (*(rsp).wrapping_offset(((3 as i32)) as isize));
            (((*(nfc_dev)).nqx_info).info).rom_version = (*(rsp).wrapping_offset(((4 as i32)) as isize));
            (((*(nfc_dev)).nqx_info).info).fw_minor = (*(rsp).wrapping_offset(((6 as i32)) as isize));
            (((*(nfc_dev)).nqx_info).info).fw_major = (*(rsp).wrapping_offset(((7 as i32)) as isize));
        }
    } // label: err
    return chip_type;
    0 as u32
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_nfcc_session_state_dl(mut nfc_dev: *mut nfc_dev) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rsp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nfc_state: u32 = 0 as u32;
    '__lbl_err: {
        ret = (0 as i32);
        cmd = (*(nfc_dev)).write_kbuf;
        rsp = (*(nfc_dev)).read_kbuf;
        nfc_state = (0 as u32);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((4 as i32)) as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((242 as i32)) as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((245 as i32)) as u8);
        (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((51 as i32)) as u8);
        (0 as i32);
        ret = (((*(nfc_dev)).nfc_write).unwrap_unchecked())(nfc_dev, (((*(nfc_dev)).write_kbuf) as *const u8), (((8 as i32)) as u64), (3 as i32));
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013NxpDrv: %s: - nfc get session cmd error ret %d\n\0".as_ptr()) as *const u8), ((b"get_nfcc_session_state_dl\0".as_ptr()) as *const u8), ret) };
            break '__lbl_err;
        }
        memset(((rsp) as *mut core::ffi::c_void), (0 as i32), (((8 as i32)) as u64));
        (0 as i32);
        ret = (((*(nfc_dev)).nfc_read).unwrap_unchecked())(nfc_dev, rsp, (((8 as i32)) as u64), (2000 as i32));
        if ((ret) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013NxpDrv: %s: - nfc get session rsp error ret %d\n\0".as_ptr()) as *const u8), ((b"get_nfcc_session_state_dl\0".as_ptr()) as *const u8), ret) };
            break '__lbl_err;
        }
        if (((((*(rsp).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
            { {
}
_printk(((b"\x013NxpDrv: %s: - nfc invalid get session state rsp\n\0".as_ptr()) as *const u8), ((b"get_nfcc_session_state_dl\0".as_ptr()) as *const u8)) };
            break '__lbl_err;
        }
        (0 as i32);
        if (((((*(rsp).wrapping_offset(((3 as i32)) as isize))) as i32)) != ((0 as i32))) {
            { {
}
_printk(((b"\x013NxpDrv: %s NFCC booted in FW teared state\n\0".as_ptr()) as *const u8), ((b"get_nfcc_session_state_dl\0".as_ptr()) as *const u8)) };
            nfc_state = (((4 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x016NxpDrv: %s NFCC booted in FW DN mode\n\0".as_ptr()) as *const u8), ((b"get_nfcc_session_state_dl\0".as_ptr()) as *const u8)) };
            nfc_state = (((1 as i32)) as u32);
        }
    } // label: err
    return nfc_state;
    0 as u32
}

// source line 165
unsafe extern "C" fn get_nfcc_chip_type(mut nfc_dev: *mut nfc_dev) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut major_version: u8 = 0 as u8;
    let mut rom_version: u8 = 0 as u8;
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rsp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut chip_type: u32 = 0 as u32;
    '__lbl_err: {
        '__lbl_err_disable_intr: {
            ret = (0 as i32);
            major_version = (0 as u8);
            rom_version = (0 as u8);
            cmd = (*(nfc_dev)).write_kbuf;
            rsp = (*(nfc_dev)).read_kbuf;
            chip_type = (((255 as i32)) as u32);
            (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((32 as i32)) as u8);
            (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
            (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (((1 as i32)) as u8);
            (*({ let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old })) = (0 as u8);
            (0 as i32);
            ret = (((*(nfc_dev)).nfc_write).unwrap_unchecked())(nfc_dev, (((*(nfc_dev)).write_kbuf) as *const u8), (((4 as i32)) as u64), (1 as i32));
            if ((ret) <= ((0 as i32))) {
                { {
}
_printk(((b"\x013NxpDrv: %s: - nfc nci core reset cmd error ret %d\n\0".as_ptr()) as *const u8), ((b"get_nfcc_chip_type\0".as_ptr()) as *const u8), ret) };
                break '__lbl_err;
            }
            usleep_range((((10000 as i32)) as u64), (((10100 as i32)) as u64));
            (((*(nfc_dev)).nfc_enable_intr).unwrap_unchecked())(nfc_dev);
            memset(((rsp) as *mut core::ffi::c_void), (0 as i32), (((4 as i32)) as u64));
            (0 as i32);
            ret = (((*(nfc_dev)).nfc_read).unwrap_unchecked())(nfc_dev, rsp, (((4 as i32)) as u64), (2000 as i32));
            if ((ret) <= ((0 as i32))) {
                { {
}
_printk(((b"\x013NxpDrv: %s: - nfc nci core reset rsp error ret %d\n\0".as_ptr()) as *const u8), ((b"get_nfcc_chip_type\0".as_ptr()) as *const u8), ret) };
                break '__lbl_err_disable_intr;
            }
            (0 as i32);
            if (((((*(rsp).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((64 as i32))) {
                { {
}
_printk(((b"\x013NxpDrv: %s invalid nci core reset response\n\0".as_ptr()) as *const u8), ((b"get_nfcc_chip_type\0".as_ptr()) as *const u8)) };
                break '__lbl_err_disable_intr;
            }
            memset(((rsp) as *mut core::ffi::c_void), (0 as i32), (((13 as i32)) as u64));
            ret = (((*(nfc_dev)).nfc_read).unwrap_unchecked())(nfc_dev, rsp, (((13 as i32)) as u64), (2000 as i32));
            if ((ret) <= ((0 as i32))) {
                { {
}
_printk(((b"\x013NxpDrv: %s - nfc nci rest rsp ntf error status %d\n\0".as_ptr()) as *const u8), ((b"get_nfcc_chip_type\0".as_ptr()) as *const u8), ret) };
                break '__lbl_err_disable_intr;
            }
            if (((((*(rsp).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((96 as i32))) {
                rom_version = (*(rsp).wrapping_offset(((((((3 as i32)).wrapping_add((((*(rsp).wrapping_offset(((2 as i32)) as isize))) as i32)))).wrapping_sub((3 as i32)))) as isize));
                major_version = (*(rsp).wrapping_offset(((((((3 as i32)).wrapping_add((((*(rsp).wrapping_offset(((2 as i32)) as isize))) as i32)))).wrapping_sub((2 as i32)))) as isize));
                if ((((((rom_version) as i32)) == ((1 as i32)))) && (((((major_version) as i32)) == ((16 as i32))))) {
                    chip_type = (((1 as i32)) as u32);
                } else {
                    if ((((((rom_version) as i32)) == ((1 as i32)))) && (((((major_version) as i32)) == ((1 as i32))))) {
                        chip_type = (((2 as i32)) as u32);
                    } else {
                        if ((((((rom_version) as i32)) == ((2 as i32)))) && (((((major_version) as i32)) == ((32 as i32))))) {
                            chip_type = (((211 as i32)) as u32);
                        }
                    }
                }
                (0 as i32);
                (((*(nfc_dev)).nqx_info).info).chip_type = (*(rsp).wrapping_offset(((((((3 as i32)).wrapping_add((((*(rsp).wrapping_offset(((2 as i32)) as isize))) as i32)))).wrapping_sub((4 as i32)))) as isize));
                (((*(nfc_dev)).nqx_info).info).rom_version = rom_version;
                (((*(nfc_dev)).nqx_info).info).fw_major = major_version;
                (((*(nfc_dev)).nqx_info).info).fw_minor = (*(rsp).wrapping_offset(((((((3 as i32)).wrapping_add((((*(rsp).wrapping_offset(((2 as i32)) as isize))) as i32)))).wrapping_sub((1 as i32)))) as isize));
            }
        } // label: err_disable_intr
        (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
    } // label: err
    return chip_type;
    0 as u32
}

// source line 253
unsafe extern "C" fn validate_download_gpio(mut nfc_dev: *mut nfc_dev, mut chip_type: u32) -> bool {
    let mut status: bool = ((0 as i32)) != 0;
    let mut nfc_gpio: *mut platform_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_gpio);
    if ((nfc_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nfc_dev))) {
        { {
}
_printk(((b"\x013NxpDrv: %s nfc devices structure is null\n\0".as_ptr()) as *const u8), ((b"validate_download_gpio\0".as_ptr()) as *const u8)) };
        return status;
    }
    nfc_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
    if ((chip_type) == ((((1 as i32)) as u32))) {
        status = gpio_is_valid((((*(nfc_gpio)).dwl_req) as i32));
    } else {
        if ((((chip_type) == ((((2 as i32)) as u32)))) || (((chip_type) == ((((211 as i32)) as u32))))) {
            (*(nfc_gpio)).dwl_req = ((((22 as i32)).wrapping_neg()) as u32);
            status = ((1 as i32)) != 0;
        }
    }
    return status;
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfcc_hw_check(mut nfc_dev: *mut nfc_dev) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut nfc_state: u32 = 0 as u32;
    let mut chip_type: u32 = 0 as u32;
    let mut nfc_gpio: *mut platform_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_gpio);
    '__lbl_err: {
        ret = (0 as i32);
        nfc_state = (0 as u32);
        chip_type = (((255 as i32)) as u32);
        nfc_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
        gpio_set_ven(nfc_dev, (1 as i32));
        gpio_set_ven(nfc_dev, (0 as i32));
        gpio_set_ven(nfc_dev, (1 as i32));
        chip_type = get_nfcc_chip_type(nfc_dev);
        if ((chip_type) == ((((255 as i32)) as u32))) {
            (((*(nfc_dev)).nfc_enable_intr).unwrap_unchecked())(nfc_dev);
            set_valid_gpio((((*(nfc_gpio)).dwl_req) as i32), (1 as i32));
            gpio_set_ven(nfc_dev, (0 as i32));
            gpio_set_ven(nfc_dev, (1 as i32));
            chip_type = get_nfcc_chip_type_dl(nfc_dev);
        } else {
            nfc_state = (((2 as i32)) as u32);
        }
        if (!(validate_download_gpio(nfc_dev, chip_type))) {
            { {
}
_printk(((b"\x016NxpDrv: %s gpio validation fail\n\0".as_ptr()) as *const u8), ((b"nfcc_hw_check\0".as_ptr()) as *const u8)) };
            ret = ((6 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if ((nfc_state) != ((((2 as i32)) as u32))) {
            nfc_state = get_nfcc_session_state_dl(nfc_dev);
        }
        match ((nfc_state) as i128) {
            4 => '__kf_sw_1: {
                { {
}
_printk(((b"\x014NxpDrv: %s: - NFCC FW Teared State\n\0".as_ptr()) as *const u8), ((b"nfcc_hw_check\0".as_ptr()) as *const u8)) };
                break '__kf_sw_1;
            },
            1 | 2 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                ret = ((6 as i32)).wrapping_neg();
                { {
}
_printk(((b"\x013NxpDrv: %s: - NFCC HW not available\n\0".as_ptr()) as *const u8), ((b"nfcc_hw_check\0".as_ptr()) as *const u8)) };
                break '__lbl_err;
            },
        }
        (*(nfc_dev)).nfc_state = ((nfc_state) as u8);
    } // label: err
    (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
    set_valid_gpio((((*(nfc_gpio)).dwl_req) as i32), (0 as i32));
    gpio_set_ven(nfc_dev, (0 as i32));
    gpio_set_ven(nfc_dev, (1 as i32));
    (*(nfc_dev)).nfc_ven_enabled = ((1 as i32)) != 0;
    return ret;
    0 as i32
}

