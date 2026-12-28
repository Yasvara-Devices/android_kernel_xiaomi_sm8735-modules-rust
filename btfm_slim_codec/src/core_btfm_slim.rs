// ===========================================================================
// LAYER 1: Module Core Logic — btfm_slim
// Source: qcom/opensource/bt-kernel/slimbus/btfm_slim.c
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
    pub static mut btfm_slim_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut btfm_slim_major: i32 = 0 as i32;
    #[unsafe(no_mangle)]
    pub static mut btfm_slim_drv_data: *mut btfmslim = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim);
    pub static mut btfm_num_ports_open: i32 = 0 as i32;
    pub static mut is_registered: bool = false;
    pub static bt_dev_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.unlocked_ioctl = Some(btfm_slim_ioctl);
__init.compat_ioctl = Some(btfm_slim_ioctl);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static btfm_slim_id: [slim_device_id; 3] = unsafe { { let mut __init: [slim_device_id; 3] = core::mem::zeroed();
__init[0].manf_id = (((535 as i32)) as u16);
__init[0].prod_code = (((545 as i32)) as u16);
__init[0].dev_index = (((1 as i32)) as u16);
__init[0].instance = (0 as u16);
__init[1].manf_id = (((535 as i32)) as u16);
__init[1].prod_code = (((544 as i32)) as u16);
__init[1].dev_index = (((1 as i32)) as u16);
__init[1].instance = (0 as u16);
__init } };
    pub static mut btfm_slim_driver: slim_driver = unsafe { { let mut __init: slim_driver = core::mem::zeroed();
__init.driver.name = ((b"btfmslim-driver\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.probe = Some(btfm_slim_probe);
__init.device_status = Some(btfm_slim_status);
__init.remove = Some(btfm_slim_remove);
__init.id_table = (((&raw const (btfm_slim_id))) as *const slim_device_id);
__init } };
}
pub use __globals::btfm_slim_class;
use __globals::btfm_slim_major;
pub use __globals::btfm_slim_drv_data;
use __globals::btfm_num_ports_open;
use __globals::is_registered;
use __globals::bt_dev_fops;
use __globals::btfm_slim_id;
use __globals::btfm_slim_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_btfm_slim_codec__slim__btfm_slim_id\n.set __mod_device_table__kmod_btfm_slim_codec__slim__btfm_slim_id, btfm_slim_id\n.type __mod_device_table__kmod_btfm_slim_codec__slim__btfm_slim_id, %object\n.size __mod_device_table__kmod_btfm_slim_codec__slim__btfm_slim_id, 48");
core::arch::global_asm!(".globl init_module\n.set init_module, btfm_slim_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, btfm_slim_driver_exit");

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_write(mut btfmslim: *mut btfmslim, mut reg: u16, mut reg_val: u8, mut pgd: u8) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_addr: u32 = 0 as u32;
    let mut slim_write_tries: i32 = (3 as i32);
    { {
}
_printk(((b"\x016%s: Write to %s\n\0".as_ptr()) as *const u8), ((b"btfm_slim_write\0".as_ptr()) as *const u8), (if (((pgd) as i32)) != 0 { ((b"PGD\0".as_ptr()) as *mut u8) } else { ((b"IFD\0".as_ptr()) as *mut u8) })) };
    reg_addr = (((((2048 as i32)).wrapping_add(((reg) as i32)))) as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = slim_write_tries; let __nv = (__old).wrapping_sub(1); slim_write_tries = __nv; __old }; }
            if !(((slim_write_tries) != ((0 as i32)))) { break '__kf_loop_1; }
            mutex_lock((((&raw mut (*(btfmslim)).xfer_lock)) as *mut mutex));
            ret = slim_writeb((if (((pgd) as i32)) != 0 { (*(btfmslim)).slim_pgd } else { (((&raw mut (*(btfmslim)).slim_ifd)) as *mut slim_device) }), reg_addr, reg_val);
            mutex_unlock((((&raw mut (*(btfmslim)).xfer_lock)) as *mut mutex));
            if (ret) != 0 {
                (0 as i32);
            } else {
                (0 as i32);
                break '__kf_loop_1;
            }
            usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
        }
    }
    if (ret) != 0 {
        (0 as i32);
    }
    return ret;
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_read(mut btfmslim: *mut btfmslim, mut reg: u32, mut pgd: u8) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut slim_read_tries: i32 = (3 as i32);
    let mut reg_addr: u32 = 0 as u32;
    (0 as i32);
    reg_addr = (((((2048 as i32)) as u32)).wrapping_add(reg));
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = slim_read_tries; let __nv = (__old).wrapping_sub(1); slim_read_tries = __nv; __old }; }
            if !(((slim_read_tries) != ((0 as i32)))) { break '__kf_loop_1; }
            mutex_lock((((&raw mut (*(btfmslim)).xfer_lock)) as *mut mutex));
            ret = slim_readb((if (((pgd) as i32)) != 0 { (*(btfmslim)).slim_pgd } else { (((&raw mut (*(btfmslim)).slim_ifd)) as *mut slim_device) }), reg_addr);
            (0 as i32);
            mutex_unlock((((&raw mut (*(btfmslim)).xfer_lock)) as *mut mutex));
            if ((ret) > ((0 as i32))) {
                break '__kf_loop_1;
            }
            usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
        }
    }
    return ret;
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_enable_ch(mut btfmslim: *mut btfmslim, mut ch: *mut btfmslim_ch, mut rxport: u8, mut rates: u32, mut nchan: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut chan: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    let mut chipset_ver: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        ret = ((1 as i32)).wrapping_neg();
        i = (0 as i32);
        chan = ch;
        if (((!(!(btfmslim).is_null()))) || ((!(!(ch).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        (0 as i32);
        ((*(chan)).dai).sruntime = slim_stream_allocate((*(btfmslim)).slim_pgd, ((b"BTFM_SLIM\0".as_ptr()) as *const u8));
        if ((((*(chan)).dai).sruntime) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut slim_stream_runtime))) {
            { {
}
_printk(((b"\x013%s: slim_stream_allocate failed\n\0".as_ptr()) as *const u8), ((b"btfm_slim_enable_ch\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        (((*(chan)).dai).sconfig).bps = (*(btfmslim)).bps;
        (((*(chan)).dai).sconfig).direction = (((*(btfmslim)).direction) as i32);
        (((*(chan)).dai).sconfig).rate = rates;
        (((*(chan)).dai).sconfig).ch_count = ((nchan) as u32);
        (((*(chan)).dai).sconfig).chs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((nchan) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((nchan) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!((((*(chan)).dai).sconfig).chs).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = ch; let __nv = (__old).wrapping_offset(1); ch = __nv; __old } }; }
                if !(((i) < (((nchan) as i32)))) { break '__kf_loop_1; }
                if ((*(btfmslim)).vendor_port_en).is_some() {
                    ret = (((*(btfmslim)).vendor_port_en).unwrap_unchecked())(btfmslim, (((*(ch)).port) as u8), rxport, (((1 as i32)) as u8));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: vendor_port_en failed ret[%d]\n\0".as_ptr()) as *const u8), ((b"btfm_slim_enable_ch\0".as_ptr()) as *const u8), ret) };
                        break '__lbl_error;
                    }
                }
                (*((((*(chan)).dai).sconfig).chs).wrapping_offset((i) as isize)) = (((*(ch)).ch) as u32);
                { let __lp = ((&raw mut (((*(chan)).dai).sconfig).port_mask)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as u64)) << (((((*(ch)).port) as i32)) as u32)))); *__lp = __nv; __nv };
            }
        }
        { {
}
_printk(((b"\x016%s: port: %d, ch: %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_enable_ch\0".as_ptr()) as *const u8), (((*(chan)).port) as i32), (((*(chan)).ch) as i32)) };
        chipset_ver = btpower_get_chipset_version();
        { {
}
_printk(((b"\x016%s: chipset soc version:%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_enable_ch\0".as_ptr()) as *const u8), chipset_ver) };
        if (btfm_feedback_ch_setting) != 0 {
            (0 as i32);
            btfm_feedback_ch_setting = (0 as i32);
        }
        ret = slim_stream_prepare(((*(chan)).dai).sruntime, (((&raw mut ((*(chan)).dai).sconfig)) as *mut slim_stream_config));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: slim_stream_prepare failed = %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_enable_ch\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        ret = slim_stream_enable(((*(chan)).dai).sruntime);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: slim_stream_enable failed = %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_enable_ch\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        if ((ret) == ((0 as i32))) {
            { let __old = btfm_num_ports_open; let __nv = (__old).wrapping_add(1); btfm_num_ports_open = __nv; __old };
        }
        { {
}
_printk(((b"\x016%s: btfm_num_ports_open: %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_enable_ch\0".as_ptr()) as *const u8), btfm_num_ports_open) };
        return ret;
    } // label: error
    { {
}
_printk(((b"\x016%s: error %d while opening port, btfm_num_ports_open: %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_enable_ch\0".as_ptr()) as *const u8), ret, btfm_num_ports_open) };
    kfree((((((*(chan)).dai).sconfig).chs) as *const core::ffi::c_void));
    (((*(chan)).dai).sconfig).chs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    return ret;
    0 as i32
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_disable_ch(mut btfmslim: *mut btfmslim, mut ch: *mut btfmslim_ch, mut rxport: u8, mut nchan: u8) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    let mut chan: *mut btfmslim_ch = ch;
    let mut chipset_ver: i32 = (0 as i32);
    if (((!(!(btfmslim).is_null()))) || ((!(!(ch).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016%s: port:%d \n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8), (((*(ch)).port) as i32)) };
    if ((((*(ch)).dai).sruntime) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut slim_stream_runtime))) {
        { {
}
_printk(((b"\x013%s: Channel not enabled yet. returning\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((rxport) as i32)) != 0) && ((((((*(btfmslim)).sample_rate) == ((((44100 as i32)) as u32)))) || ((((*(btfmslim)).sample_rate) == ((((88200 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x016%s: disconnecting the ports, removing the channel\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8)) };
        ret = slim_stream_unprepare_disconnect_port(((*(ch)).dai).sruntime, ((1 as i32)) != 0, ((0 as i32)) != 0);
        if ((ret) != ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: slim_stream_unprepare failed %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8), ret) };
        }
    }
    ret = slim_stream_disable(((*(ch)).dai).sruntime);
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: slim_stream_disable failed returned val = %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8), ret) };
        if (((((*(btfmslim)).sample_rate) != ((((44100 as i32)) as u32)))) && ((((*(btfmslim)).sample_rate) != ((((88200 as i32)) as u32))))) {
            ret = slim_stream_unprepare_disconnect_port(((*(ch)).dai).sruntime, ((1 as i32)) != 0, ((0 as i32)) != 0);
            if ((ret) != ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: slim_stream_unprepare failed %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8), ret) };
            }
        }
    }
    ret = slim_stream_unprepare_disconnect_port(((*(ch)).dai).sruntime, ((0 as i32)) != 0, ((1 as i32)) != 0);
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: slim_stream_unprepare failed returned val = %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8), ret) };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = chan; let __nv = (__old).wrapping_offset(1); chan = __nv; __old } }; }
            if !(((i) < (((nchan) as i32)))) { break '__kf_loop_1; }
            if ((*(btfmslim)).vendor_port_en).is_some() {
                ret = (((*(btfmslim)).vendor_port_en).unwrap_unchecked())(btfmslim, (((*(chan)).port) as u8), rxport, (0 as u8));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: vendor_port_en failed [%d]\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8), ret) };
                    break '__kf_loop_1;
                }
            }
        }
    }
    (((*(ch)).dai).sconfig).port_mask = (0 as u64);
    if (((((*(ch)).dai).sconfig).chs) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        kfree((((((*(ch)).dai).sconfig).chs) as *const core::ffi::c_void));
        { {
}
_printk(((b"\x016%s: setting ch->dai.sconfig.chs to NULL\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8)) };
        (((*(ch)).dai).sconfig).chs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    } else {
        { {
}
_printk(((b"\x013%s: ch->dai.sconfig.chs is already NULL\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8)) };
    }
    if ((btfm_num_ports_open) > ((0 as i32))) {
        { let __old = btfm_num_ports_open; let __nv = (__old).wrapping_sub(1); btfm_num_ports_open = __nv; __old };
    }
    if ((((*(ch)).dai).sruntime) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut slim_stream_runtime))) {
        slim_stream_free(((*(ch)).dai).sruntime);
        ((*(ch)).dai).sruntime = (core::ptr::null_mut::<core::ffi::c_void>() as *mut slim_stream_runtime);
    }
    { {
}
_printk(((b"\x016%s: btfm_num_ports_open: %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8), btfm_num_ports_open) };
    chipset_ver = btpower_get_chipset_version();
    if ((((btfm_num_ports_open) == ((0 as i32)))) && (((((((((((((((((((((((((((chipset_ver) == ((1074528768 as i32)))) || (((chipset_ver) == ((1074528784 as i32)))))) || (((chipset_ver) == ((1074532865 as i32)))))) || (((chipset_ver) == ((1074532881 as i32)))))) || (((chipset_ver) == ((1075249408 as i32)))))) || (((chipset_ver) == ((1075249409 as i32)))))) || (((chipset_ver) == ((1075249664 as i32)))))) || (((chipset_ver) == ((1073873184 as i32)))))) || (((chipset_ver) == ((1073873200 as i32)))))) || (((chipset_ver) == ((1073873232 as i32)))))) || (((chipset_ver) == ((1075052800 as i32)))))) || (((chipset_ver) == ((1075052816 as i32)))))) || (((chipset_ver) == ((1075052832 as i32))))))) {
        { {
}
_printk(((b"\x016%s: SB reset needed after all ports disabled, sleeping\n\0".as_ptr()) as *const u8), ((b"btfm_slim_disable_ch\0".as_ptr()) as *const u8)) };
        msleep((((200 as i32)) as u32));
    }
    return ret;
}

// source line 269
unsafe extern "C" fn btfm_slim_alloc_port(mut btfmslim: *mut btfmslim) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    let mut chipset_ver: i32 = 0 as i32;
    let mut rx_chs: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    let mut tx_chs: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    if (!(!(btfmslim).is_null())) {
        return ret;
    }
    chipset_ver = btpower_get_chipset_version();
    { {
}
_printk(((b"\x016%s: chipset soc version:%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_alloc_port\0".as_ptr()) as *const u8), chipset_ver) };
    rx_chs = (*(btfmslim)).rx_chs;
    tx_chs = (*(btfmslim)).tx_chs;
    if ((((chipset_ver) >= ((1073808144 as i32)))) && (((chipset_ver) <= ((1073808176 as i32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = tx_chs; let __nv = (__old).wrapping_offset(1); tx_chs = __nv; __old } }; }
                if !((((((((*(tx_chs)).port) as i32)) != ((255 as i32)))) && (((i) < ((4 as i32)))))) { break '__kf_loop_1; }
                if (((((*(tx_chs)).port) as i32)) == ((1 as i32))) {
                    (*(tx_chs)).port = (((5 as i32)) as u16);
                } else {
                    if (((((*(tx_chs)).port) as i32)) == ((2 as i32))) {
                        (*(tx_chs)).port = (((4 as i32)) as u16);
                    }
                }
                { {
}
_printk(((b"\x016%s: Tx port:%d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_alloc_port\0".as_ptr()) as *const u8), (((*(tx_chs)).port) as i32)) };
            }
        }
        tx_chs = (*(btfmslim)).tx_chs;
    }
    if (((!(!(rx_chs).is_null()))) || ((!(!(tx_chs).is_null())))) {
        return ret;
    }
    return (0 as i32);
}

// source line 302
unsafe extern "C" fn btfm_slim_get_logical_addr(mut slim: *mut slim_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut timeout: u64 = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32))));
    { {
}
_printk(((b"\x016%s: \n\0".as_ptr()) as *const u8), ((b"btfm_slim_get_logical_addr\0".as_ptr()) as *const u8)) };
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = slim_get_logical_addr(slim);
            if (!((ret) != 0)) {
                (0 as i32);
                break '__kf_loop_1;
            }
            usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
            (0 as i32);
        }
        if !(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub(timeout))) as i64)) < ((0 as i64)))))) { break '__kf_loop_1; }
    }
    return ret;
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_hw_init(mut btfmslim: *mut btfmslim) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut chipset_ver: i32 = 0 as i32;
    let mut slim: *mut slim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut slim_device);
    let mut slim_ifd: *mut slim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut slim_device);
    '__lbl_error: {
        ret = ((1 as i32)).wrapping_neg();
        (0 as i32);
        if (!(!(btfmslim).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((*(btfmslim)).enabled) != 0 {
            (0 as i32);
            return (0 as i32);
        }
        slim = (*(btfmslim)).slim_pgd;
        slim_ifd = (((&raw mut (*(btfmslim)).slim_ifd)) as *mut slim_device);
        mutex_lock((((&raw mut (*(btfmslim)).io_lock)) as *mut mutex));
        { {
}
_printk(((b"\x016%s: PGD Enum Addr: mfr id:%.02x prod code:%.02x dev ind:%.02x ins:%.02x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*(slim)).e_addr).manf_id)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim)).e_addr).prod_code)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim)).e_addr).dev_index)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim)).e_addr).instance)) as *const u8)) as i32)) };
        chipset_ver = btpower_get_chipset_version();
        { {
}
_printk(((b"\x016%s: chipset soc version:%x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8), chipset_ver) };
        if ((((((((((((chipset_ver) == ((1074528512 as i32)))) || (((chipset_ver) == ((1074528528 as i32)))))) || (((chipset_ver) == ((1074528768 as i32)))))) || (((chipset_ver) == ((1074528784 as i32)))))) || (((chipset_ver) == ((1074532865 as i32)))))) || (((chipset_ver) == ((1074532881 as i32))))) {
            { {
}
_printk(((b"\x016%s: chipset is hastings prime, overwriting EA\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8)) };
            (*(slim)).is_laddr_valid = ((0 as i32)) != 0;
            core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).manf_id)) as *mut u16, (((535 as i32)) as u16));
            core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).prod_code)) as *mut u16, (((545 as i32)) as u16));
            core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).dev_index)) as *mut u8, (((1 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).instance)) as *mut u8, (0 as u8));
            ((*(slim_ifd)).dev).driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_driver);
            (*(slim_ifd)).ctrl = (*((*(btfmslim)).slim_pgd)).ctrl;
            (*(slim_ifd)).is_laddr_valid = ((0 as i32)) != 0;
            core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).manf_id)) as *mut u16, (((535 as i32)) as u16));
            core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).prod_code)) as *mut u16, (((545 as i32)) as u16));
            core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).dev_index)) as *mut u8, (0 as u8));
            core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).instance)) as *mut u8, (0 as u8));
            (*(slim_ifd)).laddr = (0 as u8);
        } else {
            if ((((((chipset_ver) == ((1075052800 as i32)))) || (((chipset_ver) == ((1075052816 as i32)))))) || (((chipset_ver) == ((1075052832 as i32))))) {
                { {
}
_printk(((b"\x016%s: chipset is Moselle, overwriting EA\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8)) };
                (*(slim)).is_laddr_valid = ((0 as i32)) != 0;
                core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).manf_id)) as *mut u16, (((535 as i32)) as u16));
                core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).prod_code)) as *mut u16, (((546 as i32)) as u16));
                core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).dev_index)) as *mut u8, (((1 as i32)) as u8));
                core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).instance)) as *mut u8, (0 as u8));
                ((*(slim_ifd)).dev).driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_driver);
                (*(slim_ifd)).ctrl = (*((*(btfmslim)).slim_pgd)).ctrl;
                (*(slim_ifd)).is_laddr_valid = ((0 as i32)) != 0;
                core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).manf_id)) as *mut u16, (((535 as i32)) as u16));
                core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).prod_code)) as *mut u16, (((546 as i32)) as u16));
                core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).dev_index)) as *mut u8, (0 as u8));
                core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).instance)) as *mut u8, (0 as u8));
                (*(slim_ifd)).laddr = (0 as u8);
            } else {
                if ((((((chipset_ver) == ((1075249408 as i32)))) || (((chipset_ver) == ((1075249409 as i32)))))) || (((chipset_ver) == ((1075249664 as i32))))) {
                    { {
}
_printk(((b"\x016%s: chipset is Hamliton, overwriting EA\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8)) };
                    (*(slim)).is_laddr_valid = ((0 as i32)) != 0;
                    core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).manf_id)) as *mut u16, (((535 as i32)) as u16));
                    core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).prod_code)) as *mut u16, (((544 as i32)) as u16));
                    core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).dev_index)) as *mut u8, (((1 as i32)) as u8));
                    core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).instance)) as *mut u8, (0 as u8));
                    ((*(slim_ifd)).dev).driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_driver);
                    (*(slim_ifd)).ctrl = (*((*(btfmslim)).slim_pgd)).ctrl;
                    (*(slim_ifd)).is_laddr_valid = ((0 as i32)) != 0;
                    core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).manf_id)) as *mut u16, (((535 as i32)) as u16));
                    core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).prod_code)) as *mut u16, (((544 as i32)) as u16));
                    core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).dev_index)) as *mut u8, (0 as u8));
                    core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).instance)) as *mut u8, (0 as u8));
                    (*(slim_ifd)).laddr = (0 as u8);
                } else {
                    if ((((((((((((((((((((((((((((((((((((((chipset_ver) == ((1073807872 as i32)))) || (((chipset_ver) == ((1073807873 as i32)))))) || (((chipset_ver) == ((1073807892 as i32)))))) || (((chipset_ver) == ((1073807908 as i32)))))) || (((chipset_ver) == ((1073808144 as i32)))))) || (((chipset_ver) == ((1073808160 as i32)))))) || (((chipset_ver) == ((1073824544 as i32)))))) || (((chipset_ver) == ((1073808176 as i32)))))) || (((chipset_ver) == ((1073873184 as i32)))))) || (((chipset_ver) == ((1073873200 as i32)))))) || (((chipset_ver) == ((1073873216 as i32)))))) || (((chipset_ver) == ((1073873232 as i32)))))) || (((chipset_ver) == ((1074200833 as i32)))))) || (((chipset_ver) == ((1074200848 as i32)))))) || (((chipset_ver) == ((1074200864 as i32)))))) || (((chipset_ver) == ((1074200880 as i32)))))) || (((chipset_ver) == ((1074217264 as i32)))))) || (((chipset_ver) == ((1074221344 as i32)))))) || (((chipset_ver) == ((1074221360 as i32))))) {
                        { {
}
_printk(((b"\x016%s: chipset is Chk/Apache/CMC, overwriting EA\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8)) };
                        (*(slim)).is_laddr_valid = ((0 as i32)) != 0;
                        core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).manf_id)) as *mut u16, (((535 as i32)) as u16));
                        core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).prod_code)) as *mut u16, (((544 as i32)) as u16));
                        core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).dev_index)) as *mut u8, (((1 as i32)) as u8));
                        core::ptr::write_unaligned(((&raw mut ((*(slim)).e_addr).instance)) as *mut u8, (0 as u8));
                        ((*(slim_ifd)).dev).driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_driver);
                        (*(slim_ifd)).ctrl = (*((*(btfmslim)).slim_pgd)).ctrl;
                        (*(slim_ifd)).is_laddr_valid = ((0 as i32)) != 0;
                        core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).manf_id)) as *mut u16, (((535 as i32)) as u16));
                        core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).prod_code)) as *mut u16, (((544 as i32)) as u16));
                        core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).dev_index)) as *mut u8, (0 as u8));
                        core::ptr::write_unaligned(((&raw mut ((*(slim_ifd)).e_addr).instance)) as *mut u8, (0 as u8));
                        (*(slim_ifd)).laddr = (0 as u8);
                    }
                }
            }
        }
        { {
}
_printk(((b"\x016%s: PGD Enum Addr: manu id:%.02x prod code:%.02x dev idx:%.02x instance:%.02x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*(slim)).e_addr).manf_id)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim)).e_addr).prod_code)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim)).e_addr).dev_index)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim)).e_addr).instance)) as *const u8)) as i32)) };
        { {
}
_printk(((b"\x016%s: IFD Enum Addr: manu id:%.02x prod code:%.02x dev idx:%.02x instance:%.02x\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*(slim_ifd)).e_addr).manf_id)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim_ifd)).e_addr).prod_code)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim_ifd)).e_addr).dev_index)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(slim_ifd)).e_addr).instance)) as *const u8)) as i32)) };
        ret = btfm_slim_get_logical_addr((*(btfmslim)).slim_pgd);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: failed to get slimbus logical address: %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        ret = btfm_slim_get_logical_addr((((&raw mut (*(btfmslim)).slim_ifd)) as *mut slim_device));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: failed to get slimbus logical address: %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_init\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        ret = btfm_slim_alloc_port(btfmslim);
        if ((ret) != ((0 as i32))) {
            break '__lbl_error;
        }
        if ((*(btfmslim)).vendor_init).is_some() {
            ret = (((*(btfmslim)).vendor_init).unwrap_unchecked())(btfmslim);
        }
        (*(btfmslim)).enabled = (((1 as i32)) as u8);
    } // label: error
    mutex_unlock((((&raw mut (*(btfmslim)).io_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_hw_deinit(mut btfmslim: *mut btfmslim) -> i32 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016%s: \n\0".as_ptr()) as *const u8), ((b"btfm_slim_hw_deinit\0".as_ptr()) as *const u8)) };
    if (!(!(btfmslim).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(btfmslim)).enabled) != 0)) {
        (0 as i32);
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(btfmslim)).io_lock)) as *mut mutex));
    (*(btfmslim)).enabled = (0 as u8);
    mutex_unlock((((&raw mut (*(btfmslim)).io_lock)) as *mut mutex));
    return ret;
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_get_hwep_details(mut slim: *mut slim_device, mut btfm_slim: *mut btfmslim) {
    let mut np: *mut device_node = ((*(slim)).dev).of_node;
    let mut prop: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut rx_chs: *mut btfmslim_ch = (*(btfm_slim)).rx_chs;
    let mut tx_chs: *mut btfmslim_ch = (*(btfm_slim)).tx_chs;
    let mut len: i32 = 0 as i32;
    prop = ((of_get_property(((np) as *const device_node), ((b"qcom,btslim-address\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
    if !(prop).is_null() {
        (*(btfm_slim)).device_id = ((__be32_to_cpup(((((prop).wrapping_offset(((0 as i32)) as isize))) as *const u32))) as i32);
        (0 as i32);
    } else {
        { {
}
_printk(((b"\x013%s: btslim-address is not defined in dt using default address\n\0".as_ptr()) as *const u8), ((b"btfm_slim_get_hwep_details\0".as_ptr()) as *const u8)) };
        (*(btfm_slim)).device_id = (0 as i32);
    }
    if (((!(!(rx_chs).is_null()))) || ((!(!(tx_chs).is_null())))) {
        { {
}
_printk(((b"\x013%s: either rx/tx channels are configured to null\n\0".as_ptr()) as *const u8), ((b"btfm_slim_get_hwep_details\0".as_ptr()) as *const u8)) };
        return;
    }
    prop = ((of_get_property(((np) as *const device_node), ((b"qcom,btslimrx-channels\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
    if !(prop).is_null() {
        ((*(rx_chs).wrapping_offset(((0 as i32)) as isize))).ch = ((__be32_to_cpup(((((prop).wrapping_offset(((0 as i32)) as isize))) as *const u32))) as u8);
        ((*(rx_chs).wrapping_offset(((1 as i32)) as isize))).ch = ((__be32_to_cpup(((((prop).wrapping_offset(((1 as i32)) as isize))) as *const u32))) as u8);
        (0 as i32);
        (0 as i32);
        (0 as i32);
    } else {
        { {
}
_printk(((b"\x013%s: btslimrx channels are missing in dt using default values\n\0".as_ptr()) as *const u8), ((b"btfm_slim_get_hwep_details\0".as_ptr()) as *const u8)) };
    }
    prop = ((of_get_property(((np) as *const device_node), ((b"qcom,btslimtx-channels\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
    if !(prop).is_null() {
        ((*(tx_chs).wrapping_offset(((0 as i32)) as isize))).ch = ((__be32_to_cpup(((((prop).wrapping_offset(((0 as i32)) as isize))) as *const u32))) as u8);
        ((*(tx_chs).wrapping_offset(((1 as i32)) as isize))).ch = ((__be32_to_cpup(((((prop).wrapping_offset(((1 as i32)) as isize))) as *const u32))) as u8);
        (0 as i32);
        (0 as i32);
        (0 as i32);
    } else {
        { {
}
_printk(((b"\x013%s: btslimtx channels are missing in dt using default values\n\0".as_ptr()) as *const u8), ((b"btfm_slim_get_hwep_details\0".as_ptr()) as *const u8)) };
    }
}

// source line 580
unsafe extern "C" fn btfm_slim_status(mut sdev: *mut slim_device, mut status: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut dev: *mut device = (((&raw mut (*(sdev)).dev)) as *mut device);
    let mut btfm_slim: *mut btfmslim = ((dev_get_drvdata(((dev) as *const device))) as *mut btfmslim);
    if (!(is_registered)) {
        btfm_slim_get_hwep_details(sdev, btfm_slim);
        ret = btfm_slim_register_hw_ep(btfm_slim);
    }
    if (!((ret) != 0)) {
        is_registered = ((1 as i32)) != 0;
    } else {
        { {
}
_printk(((b"\x013%s: error, registering slimbus codec failed\n\0".as_ptr()) as *const u8), ((b"btfm_slim_status\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

// source line 606
unsafe extern "C" fn btfm_slim_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    match ((cmd) as i128) {
        49068 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016%s: cmd BT_CMD_SLIM_TEST, call btfm_slim_hw_init\n\0".as_ptr()) as *const u8), ((b"btfm_slim_ioctl\0".as_ptr()) as *const u8)) };
            ret = btfm_slim_hw_init(btfm_slim_drv_data);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ((ret) as i64);
}

// source line 624
unsafe extern "C" fn btfm_slim_probe(mut slim: *mut slim_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut btfm_slim: *mut btfmslim = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_dealloc: {
        '__lbl_register_err: {
            '__lbl_class_err: {
                '__lbl_device_err: {
                    ret = (0 as i32);
                    { {
}
_printk(((b"\x016%s: name = %s\n\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(slim)).dev)) as *mut device)) as *const device))) };
                    (*(slim)).is_laddr_valid = ((1 as i32)) != 0;
                    is_registered = ((0 as i32)) != 0;
                    dev_set_name((((&raw mut (*(slim)).dev)) as *mut device), ((b"%s\0".as_ptr()) as *const u8), ((b"btfmslim\0".as_ptr()) as *mut u8));
                    { {
}
_printk(((b"\x016%s: name = %s\n\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(slim)).dev)) as *mut device)) as *const device))) };
                    (0 as i32);
                    { {
}
_printk(((b"\x013%s: is_laddr_valid is true\n\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8)) };
                    if (!(!((*(slim)).ctrl).is_null())) {
                        return ((22 as i32)).wrapping_neg();
                    }
                    btfm_slim = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1000u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1000u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut btfmslim);
                    if ((btfm_slim) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim))) {
                        { {
}
_printk(((b"\x013%s: error, allocation failed\n\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8)) };
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*(btfm_slim)).slim_pgd = slim;
                    (*(btfm_slim)).rx_chs = (((((((&raw mut (slave_rxport))) as *mut btfmslim_ch)).wrapping_offset(((0 as i32)) as isize))) as *mut btfmslim_ch);
                    (*(btfm_slim)).tx_chs = (((((((&raw mut (slave_txport))) as *mut btfmslim_ch)).wrapping_offset(((0 as i32)) as isize))) as *mut btfmslim_ch);
                    (*(btfm_slim)).vendor_init = Some(btfm_slim_slave_hw_init);
                    (*(btfm_slim)).vendor_port_en = Some(btfm_slim_slave_enable_port);
                    {
                        __mutex_init((((&raw mut (*(btfm_slim)).io_lock)) as *mut mutex), ((b"&btfm_slim->io_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    {
                        __mutex_init((((&raw mut (*(btfm_slim)).xfer_lock)) as *mut mutex), ((b"&btfm_slim->xfer_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                    }
                    dev_set_drvdata((((&raw mut (*(slim)).dev)) as *mut device), ((btfm_slim) as *mut core::ffi::c_void));
                    (*(btfm_slim)).dev = (((&raw mut (*(slim)).dev)) as *mut device);
                    ret = btpower_register_slimdev((((&raw mut (*(slim)).dev)) as *mut device));
                    if ((ret) < ((0 as i32))) {
                        btfm_slim_unregister_hwep();
                        ret = ((517 as i32)).wrapping_neg();
                        break '__lbl_dealloc;
                    }
                    btfm_slim_drv_data = btfm_slim;
                    btfm_slim_major = register_chrdev((0 as u32), ((b"btfm_slim\0".as_ptr()) as *const u8), (((&raw const (bt_dev_fops))) as *const file_operations));
                    if ((btfm_slim_major) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: %s: failed to allocate char dev\n\n\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8)) };
                        ret = ((1 as i32)).wrapping_neg();
                        break '__lbl_register_err;
                    }
                    btfm_slim_class = class_create(((b"btfmslim-dev\0".as_ptr()) as *const u8));
                    if __kforge_is_err(((btfm_slim_class) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013%s: %s: coudn't create class\n\n\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8)) };
                        ret = ((1 as i32)).wrapping_neg();
                        break '__lbl_class_err;
                    }
                    if ((device_create(((btfm_slim_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), ((((btfm_slim_major) as u32)) << (((20 as i32)) as u32)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"btfmslim\0".as_ptr()) as *const u8))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))) {
                        { {
}
_printk(((b"\x013%s: %s: failed to allocate char dev\n\n\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8), ((b"btfm_slim_probe\0".as_ptr()) as *const u8)) };
                        ret = ((1 as i32)).wrapping_neg();
                        break '__lbl_device_err;
                    }
                    return ret;
                } // label: device_err
                class_destroy(((btfm_slim_class) as *const class));
            } // label: class_err
            unregister_chrdev(((btfm_slim_major) as u32), ((b"btfm_slim\0".as_ptr()) as *const u8));
        } // label: register_err
        btfm_slim_unregister_hwep();
    } // label: dealloc
    mutex_destroy((((&raw mut (*(btfm_slim)).io_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(btfm_slim)).xfer_lock)) as *mut mutex));
    kfree(((btfm_slim) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 714
unsafe extern "C" fn btfm_slim_remove(mut slim: *mut slim_device) {
    let mut dev: *mut device = (((&raw mut (*(slim)).dev)) as *mut device);
    let mut btfm_slim: *mut btfmslim = ((dev_get_drvdata(((dev) as *const device))) as *mut btfmslim);
    (0 as i32);
    mutex_destroy((((&raw mut (*(btfm_slim)).io_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(btfm_slim)).xfer_lock)) as *mut mutex));
    snd_soc_unregister_component_by_driver((((&raw mut (*(slim)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
    kfree(((btfm_slim) as *const core::ffi::c_void));
}

// source line 14
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn btfm_slim_driver_init() -> i32 {
    return __slim_driver_register((((&raw mut (btfm_slim_driver))) as *mut slim_driver), (((&raw mut (__this_module))) as *mut module));
}

// source line 22
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn btfm_slim_driver_exit() {
    slim_driver_unregister((((&raw mut (btfm_slim_driver))) as *mut slim_driver));
}

