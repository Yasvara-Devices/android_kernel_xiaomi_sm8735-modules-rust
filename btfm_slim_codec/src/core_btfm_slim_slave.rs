// ===========================================================================
// LAYER 1: Module Core Logic — btfm_slim_slave
// Source: qcom/opensource/bt-kernel/slimbus/btfm_slim_slave.c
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
    pub static mut slave_rxport: [btfmslim_ch; 3] = unsafe { { let mut __init: [btfmslim_ch; 3] = core::mem::zeroed();
__init[0].id = (2 as i32);
__init[0].name = ((b"SCO_A2P_Rx\0".as_ptr()) as *mut u8);
__init[0].port = (((16 as i32)) as u16);
__init[1].id = (3 as i32);
__init[1].name = ((b"A2P_Rx\0".as_ptr()) as *mut u8);
__init[1].port = (((17 as i32)) as u16);
__init[2].id = (4 as i32);
__init[2].name = ((b"\0".as_ptr()) as *mut u8);
__init[2].port = (((255 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static mut slave_txport: [btfmslim_ch; 4] = unsafe { { let mut __init: [btfmslim_ch; 4] = core::mem::zeroed();
__init[0].id = (1 as i32);
__init[0].name = ((b"SCO_Tx\0".as_ptr()) as *mut u8);
__init[0].port = (0 as u16);
__init[1].id = (0 as i32);
__init[1].name = ((b"FM_Tx1\0".as_ptr()) as *mut u8);
__init[1].port = (((1 as i32)) as u16);
__init[2].id = (0 as i32);
__init[2].name = ((b"FM_Tx2\0".as_ptr()) as *mut u8);
__init[2].port = (((2 as i32)) as u16);
__init[3].id = (4 as i32);
__init[3].name = ((b"\0".as_ptr()) as *mut u8);
__init[3].port = (((255 as i32)) as u16);
__init } };
}
pub use __globals::slave_rxport;
pub use __globals::slave_txport;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_slave_hw_init(mut btfmslim: *mut btfmslim) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut reg: u32 = 0 as u32;
    (0 as i32);
    if (!(!(btfmslim).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    reg = (((1 as i32)) as u32);
    ret = btfm_slim_read(btfmslim, reg, (0 as u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: failed to read (%d) reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_hw_init\0".as_ptr()) as *const u8), ret, reg) };
    }
    (0 as i32);
    reg = (((2 as i32)) as u32);
    ret = btfm_slim_read(btfmslim, reg, (0 as u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: failed to read (%d) reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_hw_init\0".as_ptr()) as *const u8), ret, reg) };
    } else {
        { {
}
_printk(((b"\x016%s: read (%d) reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_hw_init\0".as_ptr()) as *const u8), ret, reg) };
        ret = (0 as i32);
    }
    return ret;
}

// source line 64
#[inline(always)]
unsafe extern "C" fn is_fm_port(mut port_num: u8) -> i32 {
    if ((((((((((port_num) as i32)) == ((1 as i32)))) || (((((port_num) as i32)) == ((5 as i32)))))) || (((((port_num) as i32)) == ((4 as i32)))))) || (((((port_num) as i32)) == ((2 as i32))))) {
        return (1 as i32);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_slave_enable_port(mut btfmslim: *mut btfmslim, mut port_num: u8, mut rxport: u8, mut enable: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut reg_val: u8 = 0 as u8;
    let mut en: u8 = 0 as u8;
    let mut rxport_num: u8 = 0 as u8;
    let mut reg: u16 = 0 as u16;
    '__lbl_error: {
        '__lbl_enable_disable_rxport: {
            '__lbl_enable_disable_txport: {
                ret = (0 as i32);
                reg_val = (0 as u8);
                rxport_num = (0 as u8);
                (0 as i32);
                if (rxport) != 0 {
                    (0 as i32);
                    if (((((((enable) as i32)) != 0) && ((((*(btfmslim)).sample_rate) != ((((44100 as i32)) as u32)))))) && ((((*(btfmslim)).sample_rate) != ((((88200 as i32)) as u32))))) {
                        (0 as i32);
                        if ((((port_num) as i32)) < ((24 as i32))) {
                            rxport_num = ((((((port_num) as i32)).wrapping_sub((16 as i32)))) as u8);
                            reg_val = (((((1 as i32)) << ((((rxport_num) as i32)) as u32))) as u8);
                            reg = (((((384 as i32)).wrapping_add((((4 as i32)).wrapping_mul(((rxport_num) as i32)))))) as u16);
                        } else {
                            rxport_num = ((((((port_num) as i32)).wrapping_sub((24 as i32)))) as u8);
                            reg_val = (((((1 as i32)) << ((((rxport_num) as i32)) as u32))) as u8);
                            reg = (((((385 as i32)).wrapping_add((((4 as i32)).wrapping_mul(((rxport_num) as i32)))))) as u16);
                        }
                        (0 as i32);
                        ret = btfm_slim_write(btfmslim, reg, reg_val, (0 as u8));
                        if ((ret) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s: failed to write (%d) reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_enable_port\0".as_ptr()) as *const u8), ret, ((reg) as i32)) };
                            break '__lbl_error;
                        }
                    }
                    reg = (((((((64 as i32)).wrapping_add(((port_num) as i32)))).wrapping_sub((16 as i32)))) as u16);
                    break '__lbl_enable_disable_rxport;
                }
                if (!((enable) != 0)) {
                    break '__lbl_enable_disable_txport;
                }
                if (is_fm_port(port_num)) != 0 {
                    if ((((port_num) as i32)) == ((5 as i32))) {
                        reg_val = (((32 as i32)) as u8);
                    } else {
                        if ((((port_num) as i32)) == ((4 as i32))) {
                            reg_val = (((16 as i32)) as u8);
                        } else {
                            reg_val = (((6 as i32)) as u8);
                        }
                    }
                    reg = (((((256 as i32)).wrapping_add((((4 as i32)).wrapping_mul(((port_num) as i32)))))) as u16);
                    { {
}
_printk(((b"\x016%s: writing reg_val (%d) to reg(%x)\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_enable_port\0".as_ptr()) as *const u8), ((reg_val) as i32), ((reg) as i32)) };
                    ret = btfm_slim_write(btfmslim, reg, reg_val, (0 as u8));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: failed to write (%d) reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_enable_port\0".as_ptr()) as *const u8), ret, ((reg) as i32)) };
                        break '__lbl_error;
                    }
                } else {
                    if ((((port_num) as i32)) == ((0 as i32))) {
                        reg_val = (((1 as i32)) as u8);
                        reg = (((((256 as i32)).wrapping_add((((4 as i32)).wrapping_mul(((port_num) as i32)))))) as u16);
                        (0 as i32);
                        ret = btfm_slim_write(btfmslim, reg, reg_val, (0 as u8));
                        if ((ret) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s: failed to write (%d) reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_enable_port\0".as_ptr()) as *const u8), ret, ((reg) as i32)) };
                            break '__lbl_error;
                        }
                    }
                }
                reg_val = (((3 as i32)) as u8);
                reg = (((((496 as i32)).wrapping_add(((port_num) as i32)))) as u16);
                ret = btfm_slim_write(btfmslim, reg, reg_val, (0 as u8));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to write (%d) reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_enable_port\0".as_ptr()) as *const u8), ret, ((reg) as i32)) };
                    break '__lbl_error;
                }
            } // label: enable_disable_txport
            reg = (((((80 as i32)).wrapping_add(((port_num) as i32)))) as u16);
        } // label: enable_disable_rxport
        if (enable) != 0 {
            en = (((1 as i32)) as u8);
        } else {
            en = (0 as u8);
        }
        if (is_fm_port(port_num)) != 0 {
            reg_val = ((((((en) as i32)) | ((16 as i32)))) as u8);
        } else {
            if ((((port_num) as i32)) == ((0 as i32))) {
                reg_val = (((if (((enable) as i32)) != 0 { ((((en) as i32)) | ((2 as i32))) } else { ((en) as i32) })) as u8);
            } else {
                reg_val = (((if (((enable) as i32)) != 0 { ((((en) as i32)) | ((22 as i32))) } else { ((en) as i32) })) as u8);
            }
        }
        if (((((enable) as i32)) != 0) && (((((port_num) as i32)) == ((0 as i32))))) {
            { {
}
_printk(((b"\x016%s: programming SCO Tx with reg_val %d to reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_enable_port\0".as_ptr()) as *const u8), ((reg_val) as i32), ((reg) as i32)) };
        }
        ret = btfm_slim_write(btfmslim, reg, reg_val, (0 as u8));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: failed to write (%d) reg 0x%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_slave_enable_port\0".as_ptr()) as *const u8), ret, ((reg) as i32)) };
        }
    } // label: error
    return ret;
    0 as i32
}

