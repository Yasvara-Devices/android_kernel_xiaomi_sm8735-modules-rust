// ===========================================================================
// LAYER 1: Module Core Logic — focaltech_core
// Source: qcom/opensource/touch-drivers/focaltech_touch/focaltech_core.c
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
    pub static mut fts_data: *mut fts_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
    pub static mut active_panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    pub static mut ctype: [ft_chip_t; 3] = unsafe { { let mut __init: [ft_chip_t; 3] = core::mem::zeroed();
__init[0].r#type = (((136 as i32)) as u64);
__init[0].chip_idh = (((86 as i32)) as u8);
__init[0].chip_idl = (((82 as i32)) as u8);
__init[0].rom_idh = (0 as u8);
__init[0].rom_idl = (0 as u8);
__init[0].pb_idh = (0 as u8);
__init[0].pb_idl = (0 as u8);
__init[0].bl_idh = (((86 as i32)) as u8);
__init[0].bl_idl = (((178 as i32)) as u8);
__init[1].r#type = (((129 as i32)) as u64);
__init[1].chip_idh = (((84 as i32)) as u8);
__init[1].chip_idl = (((82 as i32)) as u8);
__init[1].rom_idh = (((84 as i32)) as u8);
__init[1].rom_idl = (((82 as i32)) as u8);
__init[1].pb_idh = (0 as u8);
__init[1].pb_idl = (0 as u8);
__init[1].bl_idh = (((84 as i32)) as u8);
__init[1].bl_idl = (((92 as i32)) as u8);
__init[2].r#type = (((28 as i32)) as u64);
__init[2].chip_idh = (((135 as i32)) as u8);
__init[2].chip_idl = (((38 as i32)) as u8);
__init[2].rom_idh = (((135 as i32)) as u8);
__init[2].rom_idl = (((32 as i32)) as u8);
__init[2].pb_idh = (((135 as i32)) as u8);
__init[2].pb_idl = (((160 as i32)) as u8);
__init[2].bl_idh = (0 as u8);
__init[2].bl_idl = (0 as u8);
__init } };
    pub static fts_ts_i2c_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 102u8;
__init[0].name[1] = 116u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 95u8;
__init[0].name[4] = 116u8;
__init[0].name[5] = 115u8;
__init[0].driver_data = (0 as u64);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static fts_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 102u8;
__init[0].compatible[1] = 111u8;
__init[0].compatible[2] = 99u8;
__init[0].compatible[3] = 97u8;
__init[0].compatible[4] = 108u8;
__init[0].compatible[5] = 116u8;
__init[0].compatible[6] = 101u8;
__init[0].compatible[7] = 99u8;
__init[0].compatible[8] = 104u8;
__init[0].compatible[9] = 44u8;
__init[0].compatible[10] = 102u8;
__init[0].compatible[11] = 116u8;
__init[0].compatible[12] = 115u8;
__init[0].compatible[13] = 95u8;
__init[0].compatible[14] = 116u8;
__init[0].compatible[15] = 115u8;
__init } };
    pub static mut fts_ts_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.probe = Some(fts_ts_i2c_probe);
__init.remove = Some(fts_ts_i2c_remove);
__init.driver.name = ((b"fts_ts\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (fts_dt_match))) as *const of_device_id);
__init.id_table = (((&raw const (fts_ts_i2c_id))) as *const i2c_device_id);
__init } };
    pub static fts_ts_spi_id: [spi_device_id; 2] = unsafe { { let mut __init: [spi_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 102u8;
__init[0].name[1] = 116u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 95u8;
__init[0].name[4] = 116u8;
__init[0].name[5] = 115u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static mut fts_ts_spi_driver: spi_driver = unsafe { { let mut __init: spi_driver = core::mem::zeroed();
__init.probe = Some(fts_ts_spi_probe);
__init.remove = Some(fts_ts_spi_remove);
__init.driver.name = ((b"fts_ts\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (fts_dt_match))) as *const of_device_id);
__init.id_table = (((&raw const (fts_ts_spi_id))) as *const spi_device_id);
__init } };
}
pub use __globals::fts_data;
use __globals::active_panel;
use __globals::ctype;
use __globals::fts_ts_i2c_id;
use __globals::fts_dt_match;
use __globals::fts_ts_i2c_driver;
use __globals::fts_ts_spi_id;
use __globals::fts_ts_spi_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_focaltech_fts__of__fts_dt_match\n.set __mod_device_table__kmod_focaltech_fts__of__fts_dt_match, fts_dt_match\n.type __mod_device_table__kmod_focaltech_fts__of__fts_dt_match, %object\n.size __mod_device_table__kmod_focaltech_fts__of__fts_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, fts_ts_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, fts_ts_exit");

// source line 121
unsafe extern "C" fn fts_ts_register_for_panel_events(mut dp: *mut device_node, mut ts_data: *mut fts_ts_data) {
    let mut touch_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = (0 as i32);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    rc = of_property_read_string(((dp) as *const device_node), ((b"focaltech,touch-type\0".as_ptr()) as *const u8), (((&raw mut (touch_type))) as *mut *const u8));
    if (rc) != 0 {
        { {
}
_dev_warn((((((&raw mut (*((*(fts_data)).client)).dev)) as *mut device)) as *const device), ((b"%s: No touch type\n\0".as_ptr()) as *const u8), ((b"fts_ts_register_for_panel_events\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (strcmp(touch_type, ((b"primary\0".as_ptr()) as *const u8))) != 0 {
        { {
}
_printk(((b"\x013Invalid touch type\n\0".as_ptr()) as *const u8)) };
        return;
    }
    cookie = panel_event_notifier_register((((1 as i32)) as u32), (0 as u32), active_panel, Some(fts_ts_panel_notifier_callback), ((ts_data) as *mut core::ffi::c_void));
    if (!(!(cookie).is_null())) {
        { {
}
_printk(((b"\x013Failed to register for panel events\n\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(ts_data)).notifier_cookie = cookie;
}

// source line 1318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_wait_tp_to_valid() -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut idh: u8 = (0 as u8);
    let mut idl: u8 = (0 as u8);
    let mut chip_idh: u8 = (((*(fts_data)).ic_info).ids).chip_idh;
    let mut chip_idl: u8 = (((*(fts_data)).ic_info).ids).chip_idl;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = fts_read_reg((((163 as i32)) as u8), (((&raw mut (idh))) as *mut u8));
            ret = fts_read_reg((((159 as i32)) as u8), (((&raw mut (idl))) as *mut u8));
            if ((((((ret) < ((0 as i32)))) || (((((idh) as i32)) != (((chip_idh) as i32)))))) || (((((idl) as i32)) != (((chip_idl) as i32))))) {
            } else {
                if ((((((idh) as i32)) == (((chip_idh) as i32)))) && (((((idl) as i32)) == (((chip_idl) as i32))))) {
                    {
                        { {
}
_printk(((b"\x016[FTS_TS/I]%s:TP Ready,Device ID:0x%02x%02x\n\0".as_ptr()) as *const u8), ((b"fts_wait_tp_to_valid\0".as_ptr()) as *const u8), ((idh) as i32), ((idl) as i32)) };
                    }
                    return (0 as i32);
                }
            }
            { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            msleep((((200 as i32)) as u32));
        }
        if !(((((cnt).wrapping_mul((200 as i32)))) < ((1000 as i32)))) { break '__kf_loop_1; }
    }
    return ((5 as i32)).wrapping_neg();
}

// source line 1350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_tp_state_recovery(mut ts_data: *mut fts_ts_data) {
    fts_wait_tp_to_valid();
    fts_ex_mode_recovery(ts_data);
    fts_gesture_recovery(ts_data);
}

// source line 1364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_reset_proc(mut hdelayms: i32) -> i32 {
    gpio_direction_output((*((*(fts_data)).pdata)).reset_gpio, (0 as i32));
    msleep((((1 as i32)) as u32));
    gpio_direction_output((*((*(fts_data)).pdata)).reset_gpio, (1 as i32));
    if (hdelayms) != 0 {
        msleep(((hdelayms) as u32));
    }
    return (0 as i32);
}

// source line 1377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_irq_disable() {
    let mut irqflags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            irqflags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fts_data)).irq_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!((*(fts_data)).irq_disabled)) {
        disable_irq_nosync((((*(fts_data)).irq) as u32));
        (*(fts_data)).irq_disabled = ((1 as i32)) != 0;
    }
    spin_unlock_irqrestore((((&raw mut (*(fts_data)).irq_lock)) as *mut spinlock), irqflags);
}

// source line 1400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_irq_enable() {
    let mut irqflags: u64 = (0 as u64);
    {
        {
            (1 as i32);
            irqflags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(fts_data)).irq_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (*(fts_data)).irq_disabled {
        enable_irq((((*(fts_data)).irq) as u32));
        (*(fts_data)).irq_disabled = ((0 as i32)) != 0;
    }
    spin_unlock_irqrestore((((&raw mut (*(fts_data)).irq_lock)) as *mut spinlock), irqflags);
}

// source line 1423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_hid2std() {
    let mut ret: i32 = (0 as i32);
    let mut buf: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (((235 as i32)) as u8);
__init[1] = (((170 as i32)) as u8);
__init[2] = (((9 as i32)) as u8);
__init };
    if (((*(fts_data)).bus_type) != ((1 as i32))) {
        return;
    }
    ret = fts_write((((&raw mut (buf))) as *mut u8), (((3 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:hid2std cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_hid2std\0".as_ptr()) as *const u8)) };
        }
        return;
    }
    msleep((((20 as i32)) as u32));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = { let __lp = ((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __v: u8 = { let __lp = ((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8; let __v: u8 = (0 as u8); *__lp = __v; __v }; *__lp = __v; __v };
    ret = fts_read((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u32), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:hid2std cmd read fail\n\0".as_ptr()) as *const u8), ((b"fts_hid2std\0".as_ptr()) as *const u8)) };
    } else {
        if (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((235 as i32)))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32)))))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((8 as i32))))) {
        } else {
        }
    }
}

// source line 1448
unsafe extern "C" fn fts_get_chip_types(mut ts_data: *mut fts_ts_data, mut id_h: u8, mut id_l: u8, mut fw_valid: bool) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ctype_entries: u32 = (((3 as u64)) as u32);
    if (((((0 as i32)) == (((id_h) as i32)))) || ((((0 as i32)) == (((id_l) as i32))))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:id_h/id_l is 0\n\0".as_ptr()) as *const u8), ((b"fts_get_chip_types\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ctype_entries))) { break '__kf_loop_1; }
            if (((1 as i32)) == (((fw_valid) as i32))) {
                if ((((((id_h) as i32)) == (((((*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize))).chip_idh) as i32)))) && (((((id_l) as i32)) == (((((*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize))).chip_idl) as i32))))) {
                    break '__kf_loop_1;
                }
            } else {
                if ((((((((((id_h) as i32)) == (((((*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize))).rom_idh) as i32)))) && (((((id_l) as i32)) == (((((*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize))).rom_idl) as i32)))))) || (((((((id_h) as i32)) == (((((*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize))).pb_idh) as i32)))) && (((((id_l) as i32)) == (((((*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize))).pb_idl) as i32)))))))) || (((((((id_h) as i32)) == (((((*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize))).bl_idh) as i32)))) && (((((id_l) as i32)) == (((((*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize))).bl_idl) as i32))))))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    if ((((i) as u32)) >= (ctype_entries)) {
        return ((61 as i32)).wrapping_neg();
    }
    ((*(ts_data)).ic_info).ids = (*((((&raw mut (ctype))) as *mut ft_chip_t)).wrapping_offset((i) as isize));
    return (0 as i32);
}

// source line 1480
unsafe extern "C" fn fts_read_bootid(mut ts_data: *mut fts_ts_data, mut id: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut chip_id: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut id_cmd: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut id_cmd_len: u32 = (0 as u32);
    (*((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((85 as i32)) as u8);
    (*((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((170 as i32)) as u8);
    ret = fts_write((((&raw mut (id_cmd))) as *mut u8), (((2 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:start cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_read_bootid\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    msleep((((12 as i32)) as u32));
    (*((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((144 as i32)) as u8);
    (*((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = { let __lp = ((((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8; let __v: u8 = { let __lp = ((((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8; let __v: u8 = (0 as u8); *__lp = __v; __v }; *__lp = __v; __v };
    if ((*(ts_data)).ic_info).is_incell {
        id_cmd_len = (((1 as i32)) as u32);
    } else {
        id_cmd_len = (((4 as i32)) as u32);
    }
    ret = fts_read((((&raw mut (id_cmd))) as *mut u8), id_cmd_len, (((&raw mut (chip_id))) as *mut u8), (((2 as i32)) as u32));
    if ((((((ret) < ((0 as i32)))) || ((((0 as i32)) == ((((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))))) || ((((0 as i32)) == ((((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read boot id fail,read:0x%02x%02x\n\0".as_ptr()) as *const u8), ((b"fts_read_bootid\0".as_ptr()) as *const u8), (((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    (*(id).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    (*(id).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
    return (0 as i32);
}

// source line 1523
unsafe extern "C" fn fts_get_ic_information(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut chip_id: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut r#type: u32 = (*((*(ts_data)).pdata)).r#type;
    ((*(ts_data)).ic_info).is_incell = ((((r#type) & ((((2048 as i32)) as u32)))) == ((((2048 as i32)) as u32)));
    ((*(ts_data)).ic_info).hid_supported = ((((r#type) & ((((1024 as i32)) as u32)))) == ((((1024 as i32)) as u32)));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = fts_read_reg((((163 as i32)) as u8), (((((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            ret = fts_read_reg((((159 as i32)) as u8), (((((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8));
            if ((((((ret) < ((0 as i32)))) || ((((0 as i32)) == ((((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))))) || ((((0 as i32)) == ((((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
            } else {
                ret = fts_get_chip_types(ts_data, (*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)), ((1 as i32)) != 0);
                if (!((ret) != 0)) {
                    break '__kf_loop_1;
                } else {
                }
            }
            { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            msleep((((200 as i32)) as u32));
        }
        if !(((((cnt).wrapping_mul((200 as i32)))) < ((1000 as i32)))) { break '__kf_loop_1; }
    }
    if ((((cnt).wrapping_mul((200 as i32)))) >= ((1000 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw is invalid, need read boot id\n\0".as_ptr()) as *const u8), ((b"fts_get_ic_information\0".as_ptr()) as *const u8)) };
        }
        if ((*(ts_data)).ic_info).hid_supported {
            fts_hid2std();
        }
        ret = fts_read_bootid(ts_data, (((((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:read boot id fail\n\0".as_ptr()) as *const u8), ((b"fts_get_ic_information\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
        ret = fts_get_chip_types(ts_data, (*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)), ((0 as i32)) != 0);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:can't get ic informaton\n\0".as_ptr()) as *const u8), ((b"fts_get_ic_information\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:get ic information, chip id = 0x%02x%02x\n\0".as_ptr()) as *const u8), ((b"fts_get_ic_information\0".as_ptr()) as *const u8), (((((*(ts_data)).ic_info).ids).chip_idh) as i32), (((((*(ts_data)).ic_info).ids).chip_idl) as i32)) };
    }
    return (0 as i32);
}

// source line 1580
unsafe extern "C" fn fts_show_touch_buffer(mut data: *mut u8, mut datalen: i32) {
    let mut i: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut tmpbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    tmpbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((1024 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((1024 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(tmpbuf).is_null())) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:tmpbuf zalloc fail\n\0".as_ptr()) as *const u8), ((b"fts_show_touch_buffer\0".as_ptr()) as *const u8)) };
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (datalen))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add(snprintf((tmpbuf).wrapping_offset((count) as isize), (((((1024 as i32)).wrapping_sub(count))) as u64), ((b"%02X,\0".as_ptr()) as *const u8), (((*(data).wrapping_offset((i) as isize))) as i32))); count = __nv; __nv };
            if ((count) >= ((1024 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if !(tmpbuf).is_null() {
        kfree(((tmpbuf) as *const core::ffi::c_void));
        tmpbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
}

// source line 1605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_release_all_finger() {
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    let mut finger_count: u32 = (0 as u32);
    let mut max_touches: u32 = (*((*(fts_data)).pdata)).max_touch_number;
    mutex_lock((((&raw mut (*(fts_data)).report_mutex)) as *mut mutex));
    {
        finger_count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = finger_count; let __nv = (__old).wrapping_add(1); finger_count = __nv; __old }; }
            if !(((finger_count) < (max_touches))) { break '__kf_loop_1; }
            input_mt_slot(input_dev, ((finger_count) as i32));
            input_mt_report_slot_state(input_dev, (0 as u32), ((0 as i32)) != 0);
        }
    }
    input_report_key(input_dev, (((330 as i32)) as u32), (0 as i32));
    input_sync(input_dev);
    (*(fts_data)).touchs = (0 as i32);
    (*(fts_data)).key_state = (0 as i32);
    mutex_unlock((((&raw mut (*(fts_data)).report_mutex)) as *mut mutex));
}

// source line 1643
unsafe extern "C" fn fts_input_report_key(mut data: *mut fts_ts_data, mut index: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut x: i32 = ((*((*(data)).events).wrapping_offset((index) as isize))).x;
    let mut y: i32 = ((*((*(data)).events).wrapping_offset((index) as isize))).y;
    let mut x_dim: *mut i32 = (((((((((&raw mut (*((*(data)).pdata)).key_x_coords)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut i32);
    let mut y_dim: *mut i32 = (((((((((&raw mut (*((*(data)).pdata)).key_y_coords)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut i32);
    if (!((*((*(data)).pdata)).have_key)) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(data)).pdata)).key_number))) { break '__kf_loop_1; }
            if ((((((((x) >= ((((*(x_dim).wrapping_offset((i) as isize))).wrapping_sub((10 as i32)))))) && (((x) <= ((((*(x_dim).wrapping_offset((i) as isize))).wrapping_add((10 as i32)))))))) && (((y) >= ((((*(y_dim).wrapping_offset((i) as isize))).wrapping_sub((10 as i32)))))))) && (((y) <= ((((*(y_dim).wrapping_offset((i) as isize))).wrapping_add((10 as i32))))))) {
                if (((((((0 as i32)) == (((*((*(data)).events).wrapping_offset((index) as isize))).flag))) || ((((2 as i32)) == (((*((*(data)).events).wrapping_offset((index) as isize))).flag))))) && ((!(((((*(data)).key_state) & ((((1 as i32)) << ((i) as u32))))) != 0)))) {
                    input_report_key((*(data)).input_dev, (*((((&raw mut (*((*(data)).pdata)).keys)) as *mut u32)).wrapping_offset((i) as isize)), (1 as i32));
                    { let __lp = ((&raw mut (*(data)).key_state)) as *mut i32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) << ((i) as u32)))); *__lp = __nv; __nv };
                } else {
                    if (((((1 as i32)) == (((*((*(data)).events).wrapping_offset((index) as isize))).flag))) && (((((*(data)).key_state) & ((((1 as i32)) << ((i) as u32))))) != 0)) {
                        input_report_key((*(data)).input_dev, (*((((&raw mut (*((*(data)).pdata)).keys)) as *mut u32)).wrapping_offset((i) as isize)), (0 as i32));
                        { let __lp = ((&raw mut (*(data)).key_state)) as *mut i32; let __old = *__lp; let __nv = (__old & ((!((((1 as i32)) << ((i) as u32)))))); *__lp = __nv; __nv };
                    }
                }
                return (0 as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 1676
unsafe extern "C" fn fts_input_report_b(mut data: *mut fts_ts_data) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut uppoint: i32 = (0 as i32);
    let mut touchs: i32 = (0 as i32);
    let mut va_reported: bool = ((0 as i32)) != 0;
    let mut max_touch_num: u32 = (*((*(data)).pdata)).max_touch_number;
    let mut events: *mut ts_event = (*(data)).events;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(data)).touch_point))) { break '__kf_loop_1; }
            if ((fts_input_report_key(data, i)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            va_reported = ((1 as i32)) != 0;
            input_mt_slot((*(data)).input_dev, ((*(events).wrapping_offset((i) as isize))).id);
            if (((((0 as i32)) == (((*(events).wrapping_offset((i) as isize))).flag))) || ((((2 as i32)) == (((*(events).wrapping_offset((i) as isize))).flag)))) {
                input_mt_report_slot_state((*(data)).input_dev, (0 as u32), ((1 as i32)) != 0);
                if ((((*(events).wrapping_offset((i) as isize))).p) <= ((0 as i32))) {
                    ((*(events).wrapping_offset((i) as isize))).p = (63 as i32);
                }
                input_report_abs((*(data)).input_dev, (((58 as i32)) as u32), ((*(events).wrapping_offset((i) as isize))).p);
                if ((((*(events).wrapping_offset((i) as isize))).area) <= ((0 as i32))) {
                    ((*(events).wrapping_offset((i) as isize))).area = (9 as i32);
                }
                input_report_abs((*(data)).input_dev, (((48 as i32)) as u32), ((*(events).wrapping_offset((i) as isize))).area);
                input_report_abs((*(data)).input_dev, (((53 as i32)) as u32), ((*(events).wrapping_offset((i) as isize))).x);
                input_report_abs((*(data)).input_dev, (((54 as i32)) as u32), ((*(events).wrapping_offset((i) as isize))).y);
                { let __old = touchs; let __nv = (__old | ((((((1 as u64)) << ((((*(events).wrapping_offset((i) as isize))).id) as u32))) as i32))); touchs = __nv; __nv };
                { let __lp = ((&raw mut (*(data)).touchs)) as *mut i32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((*(events).wrapping_offset((i) as isize))).id) as u32))) as i32))); *__lp = __nv; __nv };
                if (((((*(data)).log_level) >= ((2 as i32)))) || ((((((1 as i32)) == ((*(data)).log_level))) && ((((0 as i32)) == (((*(events).wrapping_offset((i) as isize))).flag)))))) {
                }
            } else {
                { let __old = uppoint; let __nv = (__old).wrapping_add(1); uppoint = __nv; __old };
                input_mt_report_slot_state((*(data)).input_dev, (0 as u32), ((0 as i32)) != 0);
                { let __lp = ((&raw mut (*(data)).touchs)) as *mut i32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((((*(events).wrapping_offset((i) as isize))).id) as u32))))) as i32))); *__lp = __nv; __nv };
                if (((*(data)).log_level) >= ((1 as i32))) {
                }
            }
        }
    }
    if core::hint::unlikely(((((*(data)).touchs) ^ (touchs))) != 0) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (max_touch_num))) { break '__kf_loop_2; }
                if ((((((1 as u64)) << ((i) as u32))) & ((((((*(data)).touchs) ^ (touchs))) as u64)))) != 0 {
                    if (((*(data)).log_level) >= ((1 as i32))) {
                    }
                    va_reported = ((1 as i32)) != 0;
                    input_mt_slot((*(data)).input_dev, i);
                    input_mt_report_slot_state((*(data)).input_dev, (0 as u32), ((0 as i32)) != 0);
                }
            }
        }
    }
    (*(data)).touchs = touchs;
    if va_reported {
        if (((!(((*(data)).point_num) != 0))) || ((!((touchs) != 0)))) {
            if (((*(data)).log_level) >= ((1 as i32))) {
            }
            input_report_key((*(data)).input_dev, (((330 as i32)) as u32), (0 as i32));
        } else {
            input_report_key((*(data)).input_dev, (((330 as i32)) as u32), (1 as i32));
        }
    }
    input_sync((*(data)).input_dev);
    return (0 as i32);
}

// source line 1824
unsafe extern "C" fn fts_read_touchdata(mut data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut buf: *mut u8 = (*(data)).point_buf;
    memset(((buf) as *mut core::ffi::c_void), (255 as i32), (((*(data)).pnt_buf_size) as u64));
    (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
    if (*(data)).gesture_mode {
        if (((0 as i32)) == (fts_gesture_readdata(data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) {
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:succuss to get gesture data in irq handler\n\0".as_ptr()) as *const u8), ((b"fts_read_touchdata\0".as_ptr()) as *const u8)) };
            }
            return (1 as i32);
        }
    }
    ret = fts_read(buf, (((1 as i32)) as u32), (buf).wrapping_offset(((1 as i32)) as isize), (((((*(data)).pnt_buf_size).wrapping_sub((1 as i32)))) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read touchdata failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"fts_read_touchdata\0".as_ptr()) as *const u8), ret) };
        }
        return ret;
    }
    if (((*(data)).log_level) >= ((3 as i32))) {
        fts_show_touch_buffer(buf, (*(data)).pnt_buf_size);
    }
    return (0 as i32);
}

// source line 1852
unsafe extern "C" fn fts_read_parse_touchdata(mut data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut pointid: u8 = (0 as u8);
    let mut base: i32 = (0 as i32);
    let mut events: *mut ts_event = (*(data)).events;
    let mut max_touch_num: i32 = (((*((*(data)).pdata)).max_touch_number) as i32);
    let mut buf: *mut u8 = (*(data)).point_buf;
    ret = fts_read_touchdata(data);
    if (ret) != 0 {
        return ret;
    }
    (*(data)).point_num = (((((*(buf).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((15 as i32)));
    (*(data)).touch_point = (0 as i32);
    if ((*(data)).ic_info).is_incell {
        if (((((((((((((*(data)).point_num) == ((15 as i32)))) && ((((((*(buf).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(buf).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(buf).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(buf).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(buf).wrapping_offset(((6 as i32)) as isize))) as i32)) == ((255 as i32))))) {
            fts_release_all_finger();
            fts_tp_state_recovery(data);
            return ((5 as i32)).wrapping_neg();
        }
    }
    if (((*(data)).point_num) > (max_touch_num)) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:invalid point_num(%d)\n\0".as_ptr()) as *const u8), ((b"fts_read_parse_touchdata\0".as_ptr()) as *const u8), (*(data)).point_num) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (max_touch_num))) { break '__kf_loop_1; }
            base = (((6 as i32)).wrapping_mul(i));
            pointid = (((((((*(buf).wrapping_offset(((((5 as i32)).wrapping_add(base))) as isize))) as i32)) >> (((4 as i32)) as u32))) as u8);
            if ((((pointid) as i32)) >= ((10 as i32))) {
                break '__kf_loop_1;
            } else {
                if ((((pointid) as i32)) >= (max_touch_num)) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:ID(%d) beyond max_touch_number\n\0".as_ptr()) as *const u8), ((b"fts_read_parse_touchdata\0".as_ptr()) as *const u8), ((pointid) as i32)) };
                    }
                    return ((22 as i32)).wrapping_neg();
                }
            }
            { let __lp = ((&raw mut (*(data)).touch_point)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            ((*(events).wrapping_offset((i) as isize))).x = (((((((((*(buf).wrapping_offset(((((3 as i32)).wrapping_add(base))) as isize))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))).wrapping_add((((((*(buf).wrapping_offset(((((4 as i32)).wrapping_add(base))) as isize))) as i32)) & ((255 as i32)))));
            ((*(events).wrapping_offset((i) as isize))).y = (((((((((*(buf).wrapping_offset(((((5 as i32)).wrapping_add(base))) as isize))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))).wrapping_add((((((*(buf).wrapping_offset(((((6 as i32)).wrapping_add(base))) as isize))) as i32)) & ((255 as i32)))));
            ((*(events).wrapping_offset((i) as isize))).flag = (((((*(buf).wrapping_offset(((((3 as i32)).wrapping_add(base))) as isize))) as i32)) >> (((6 as i32)) as u32));
            ((*(events).wrapping_offset((i) as isize))).id = (((((*(buf).wrapping_offset(((((5 as i32)).wrapping_add(base))) as isize))) as i32)) >> (((4 as i32)) as u32));
            ((*(events).wrapping_offset((i) as isize))).area = (((((*(buf).wrapping_offset(((((8 as i32)).wrapping_add(base))) as isize))) as i32)) >> (((4 as i32)) as u32));
            ((*(events).wrapping_offset((i) as isize))).p = (((*(buf).wrapping_offset(((((7 as i32)).wrapping_add(base))) as isize))) as i32);
            if (((((((0 as i32)) == (((*(events).wrapping_offset((i) as isize))).flag))) || ((((2 as i32)) == (((*(events).wrapping_offset((i) as isize))).flag))))) && ((((*(data)).point_num) == ((0 as i32))))) {
                {
                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:abnormal touch data from fw\n\0".as_ptr()) as *const u8), ((b"fts_read_parse_touchdata\0".as_ptr()) as *const u8)) };
                }
                return ((5 as i32)).wrapping_neg();
            }
        }
    }
    if (((*(data)).touch_point) == ((0 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:no touch point information\n\0".as_ptr()) as *const u8), ((b"fts_read_parse_touchdata\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1919
unsafe extern "C" fn fts_irq_read_report() {
    let mut ret: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = fts_data;
    ret = fts_read_parse_touchdata(ts_data);
    if ((ret) == ((0 as i32))) {
        mutex_lock((((&raw mut (*(ts_data)).report_mutex)) as *mut mutex));
        fts_input_report_b(ts_data);
        mutex_unlock((((&raw mut (*(ts_data)).report_mutex)) as *mut mutex));
    }
}

// source line 1948
unsafe extern "C" fn fts_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut __loc_fts_data: *mut fts_ts_data = ((data) as *mut fts_ts_data);
    if (!(!(__loc_fts_data).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid fts_data\n\0".as_ptr()) as *const u8), ((b"fts_irq_handler\0".as_ptr()) as *const u8)) };
        return (((1 as i32)) as u32);
    }
    if (!((mutex_trylock((((&raw mut (*(__loc_fts_data)).transition_lock)) as *mut mutex))) != 0)) {
        return (((1 as i32)) as u32);
    }
    fts_irq_read_report();
    mutex_unlock((((&raw mut (*(__loc_fts_data)).transition_lock)) as *mut mutex));
    return (((1 as i32)) as u32);
}

// source line 1966
unsafe extern "C" fn fts_irq_registration(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pdata: *mut fts_ts_platform_data = (*(ts_data)).pdata;
    (*(ts_data)).irq = gpio_to_irq((*(pdata)).irq_gpio);
    (*(pdata)).irq_gpio_flags = (((8194 as i32)) as u32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:irq:%d, flag:%x\n\0".as_ptr()) as *const u8), ((b"fts_irq_registration\0".as_ptr()) as *const u8), (*(ts_data)).irq, (*(pdata)).irq_gpio_flags) };
    }
    ret = request_threaded_irq((((*(ts_data)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(fts_ts_irq_handler), (((*(pdata)).irq_gpio_flags) as u64), ((b"fts_ts\0".as_ptr()) as *const u8), ((ts_data) as *mut core::ffi::c_void));
    return ret;
}

// source line 1988
unsafe extern "C" fn fts_input_init(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut key_num: i32 = (0 as i32);
    let mut pdata: *mut fts_ts_platform_data = (*(ts_data)).pdata;
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    input_dev = input_allocate_device();
    if (!(!(input_dev).is_null())) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Failed to allocate memory for input device\n\0".as_ptr()) as *const u8), ((b"fts_input_init\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(input_dev)).name = ((b"fts_ts\0".as_ptr()) as *const u8);
    if (((*(ts_data)).bus_type) == ((1 as i32))) {
        ((*(input_dev)).id).bustype = (((24 as i32)) as u16);
    } else {
        ((*(input_dev)).id).bustype = (((28 as i32)) as u16);
    }
    ((*(input_dev)).dev).parent = (*(ts_data)).dev;
    input_set_drvdata(input_dev, ((ts_data) as *mut core::ffi::c_void));
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((0 as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((0 as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((3 as i32)) as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((3 as i32)) as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((330 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((330 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as *mut u64)); } });
    if (*(pdata)).have_key {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:set key capabilities\n\0".as_ptr()) as *const u8), ((b"fts_input_init\0".as_ptr()) as *const u8)) };
        }
        {
            key_num = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = key_num; let __nv = (__old).wrapping_add(1); key_num = __nv; __old }; }
                if !(((((key_num) as u32)) < ((*(pdata)).key_number))) { break '__kf_loop_1; }
                input_set_capability(input_dev, (((1 as i32)) as u32), (*((((&raw mut (*(pdata)).keys)) as *mut u32)).wrapping_offset((key_num) as isize)));
            }
        }
    }
    input_mt_init_slots(input_dev, (*(pdata)).max_touch_number, (((2 as i32)) as u32));
    input_set_abs_params(input_dev, (((53 as i32)) as u32), (((*(pdata)).x_min) as i32), (((*(pdata)).x_max) as i32), (0 as i32), (0 as i32));
    input_set_abs_params(input_dev, (((54 as i32)) as u32), (((*(pdata)).y_min) as i32), (((*(pdata)).y_max) as i32), (0 as i32), (0 as i32));
    input_set_abs_params(input_dev, (((48 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
    input_set_abs_params(input_dev, (((58 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
    ret = input_register_device(input_dev);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Input device registration failed\n\0".as_ptr()) as *const u8), ((b"fts_input_init\0".as_ptr()) as *const u8)) };
        }
        input_set_drvdata(input_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        input_free_device(input_dev);
        input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
        return ret;
    }
    (*(ts_data)).input_dev = input_dev;
    return (0 as i32);
}

// source line 2051
unsafe extern "C" fn fts_report_buffer_init(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut point_num: i32 = (0 as i32);
    let mut events_num: i32 = (0 as i32);
    point_num = (10 as i32);
    (*(ts_data)).pnt_buf_size = (91 as i32);
    (*(ts_data)).point_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((*(ts_data)).pnt_buf_size).wrapping_add((1 as i32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((*(ts_data)).pnt_buf_size).wrapping_add((1 as i32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!((*(ts_data)).point_buf).is_null())) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:failed to alloc memory for point buf\n\0".as_ptr()) as *const u8), ((b"fts_report_buffer_init\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    events_num = ((((((point_num) as u64)).wrapping_mul((24u64)))) as i32);
    (*(ts_data)).events = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((events_num) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((events_num) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ts_event);
    if (!(!((*(ts_data)).events).is_null())) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:failed to alloc memory for point events\n\0".as_ptr()) as *const u8), ((b"fts_report_buffer_init\0".as_ptr()) as *const u8)) };
        }
        {
            if !((*(ts_data)).point_buf).is_null() {
                kfree((((*(ts_data)).point_buf) as *const core::ffi::c_void));
                (*(ts_data)).point_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2080
unsafe extern "C" fn fts_pinctrl_init(mut ts: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err_pinctrl_get: {
        '__lbl_err_pinctrl_lookup: {
            ret = (0 as i32);
            (*(ts)).pinctrl = devm_pinctrl_get((*(ts)).dev);
            if IS_ERR_OR_NULL((((*(ts)).pinctrl) as *const core::ffi::c_void)) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:Failed to get pinctrl, please check dts\n\0".as_ptr()) as *const u8), ((b"fts_pinctrl_init\0".as_ptr()) as *const u8)) };
                }
                ret = ((__kforge_ptr_err((((*(ts)).pinctrl) as *const core::ffi::c_void))) as i32);
                break '__lbl_err_pinctrl_get;
            }
            (*(ts)).pins_active = pinctrl_lookup_state((*(ts)).pinctrl, ((b"pmx_ts_active\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(ts)).pins_active) as *const core::ffi::c_void)) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:Pin state[active] not found\n\0".as_ptr()) as *const u8), ((b"fts_pinctrl_init\0".as_ptr()) as *const u8)) };
                }
                ret = ((__kforge_ptr_err((((*(ts)).pins_active) as *const core::ffi::c_void))) as i32);
                break '__lbl_err_pinctrl_lookup;
            }
            (*(ts)).pins_suspend = pinctrl_lookup_state((*(ts)).pinctrl, ((b"pmx_ts_suspend\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(ts)).pins_suspend) as *const core::ffi::c_void)) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:Pin state[suspend] not found\n\0".as_ptr()) as *const u8), ((b"fts_pinctrl_init\0".as_ptr()) as *const u8)) };
                }
                ret = ((__kforge_ptr_err((((*(ts)).pins_suspend) as *const core::ffi::c_void))) as i32);
                break '__lbl_err_pinctrl_lookup;
            }
            (*(ts)).pins_release = pinctrl_lookup_state((*(ts)).pinctrl, ((b"pmx_ts_release\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(ts)).pins_release) as *const core::ffi::c_void)) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:Pin state[release] not found\n\0".as_ptr()) as *const u8), ((b"fts_pinctrl_init\0".as_ptr()) as *const u8)) };
                }
                ret = ((__kforge_ptr_err((((*(ts)).pins_release) as *const core::ffi::c_void))) as i32);
            }
            return (0 as i32);
        } // label: err_pinctrl_lookup
        if !((*(ts)).pinctrl).is_null() {
            devm_pinctrl_put((*(ts)).pinctrl);
        }
    } // label: err_pinctrl_get
    (*(ts)).pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
    (*(ts)).pins_release = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    (*(ts)).pins_suspend = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    (*(ts)).pins_active = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    return ret;
    0 as i32
}

// source line 2124
unsafe extern "C" fn fts_pinctrl_select_normal(mut ts: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((!((*(ts)).pinctrl).is_null()) && (!((*(ts)).pins_active).is_null())) {
        ret = pinctrl_select_state((*(ts)).pinctrl, (*(ts)).pins_active);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:Set normal pin state error:%d\n\0".as_ptr()) as *const u8), ((b"fts_pinctrl_select_normal\0".as_ptr()) as *const u8), ret) };
            }
        }
    }
    return ret;
}

// source line 2139
unsafe extern "C" fn fts_pinctrl_select_suspend(mut ts: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((!((*(ts)).pinctrl).is_null()) && (!((*(ts)).pins_suspend).is_null())) {
        ret = pinctrl_select_state((*(ts)).pinctrl, (*(ts)).pins_suspend);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:Set suspend pin state error:%d\n\0".as_ptr()) as *const u8), ((b"fts_pinctrl_select_suspend\0".as_ptr()) as *const u8), ret) };
            }
        }
    }
    return ret;
}

// source line 2154
unsafe extern "C" fn fts_pinctrl_select_release(mut ts: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    if !((*(ts)).pinctrl).is_null() {
        if IS_ERR_OR_NULL((((*(ts)).pins_release) as *const core::ffi::c_void)) {
            devm_pinctrl_put((*(ts)).pinctrl);
            (*(ts)).pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        } else {
            ret = pinctrl_select_state((*(ts)).pinctrl, (*(ts)).pins_release);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:Set gesture pin state error:%d\n\0".as_ptr()) as *const u8), ((b"fts_pinctrl_select_release\0".as_ptr()) as *const u8), ret) };
            }
        }
    }
    return ret;
}

// source line 2173
unsafe extern "C" fn fts_power_configure(mut ts_data: *mut fts_ts_data, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err_vdd_load: {
        '__lbl_err_vcc_load: {
            ret = (0 as i32);
            if enable {
                if ((regulator_count_voltages((*(ts_data)).vdd)) > ((0 as i32))) {
                    ret = regulator_set_load((*(ts_data)).vdd, (30000 as i32));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:vdd regulator set_load failed ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_configure\0".as_ptr()) as *const u8), ret) };
                        }
                        return ret;
                    }
                    ret = regulator_set_voltage((*(ts_data)).vdd, (3000000 as i32), (3300000 as i32));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:vdd regulator set_vtg failed ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_configure\0".as_ptr()) as *const u8), ret) };
                        }
                        break '__lbl_err_vdd_load;
                    }
                }
                if (!(IS_ERR_OR_NULL((((*(ts_data)).vcc_i2c) as *const core::ffi::c_void)))) {
                    if ((regulator_count_voltages((*(ts_data)).vcc_i2c)) > ((0 as i32))) {
                        ret = regulator_set_load((*(ts_data)).vcc_i2c, (10000 as i32));
                        if (ret) != 0 {
                            {
                                { {
}
_printk(((b"\x013[FTS_TS/E]%s:vcc_i2c regulator set_load failed ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_configure\0".as_ptr()) as *const u8), ret) };
                            }
                            break '__lbl_err_vdd_load;
                        }
                        ret = regulator_set_voltage((*(ts_data)).vcc_i2c, (1800000 as i32), (1800000 as i32));
                        if (ret) != 0 {
                            {
                                { {
}
_printk(((b"\x013[FTS_TS/E]%s:vcc_i2c regulator set_vtg failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_configure\0".as_ptr()) as *const u8), ret) };
                            }
                            break '__lbl_err_vcc_load;
                        }
                    }
                }
            } else {
                if ((regulator_count_voltages((*(ts_data)).vdd)) > ((0 as i32))) {
                    ret = regulator_set_load((*(ts_data)).vdd, (0 as i32));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:vdd regulator set_load failed ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_configure\0".as_ptr()) as *const u8), ret) };
                        }
                        return ret;
                    }
                }
                if (!(IS_ERR_OR_NULL((((*(ts_data)).vcc_i2c) as *const core::ffi::c_void)))) {
                    if ((regulator_count_voltages((*(ts_data)).vcc_i2c)) > ((0 as i32))) {
                        ret = regulator_set_load((*(ts_data)).vcc_i2c, (0 as i32));
                        if (ret) != 0 {
                            {
                                { {
}
_printk(((b"\x013[FTS_TS/E]%s:vcc_i2c regulator set_load failed ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_configure\0".as_ptr()) as *const u8), ret) };
                            }
                            return ret;
                        }
                    }
                }
            }
            return ret;
        } // label: err_vcc_load
        regulator_set_load((*(ts_data)).vcc_i2c, (0 as i32));
    } // label: err_vdd_load
    regulator_set_load((*(ts_data)).vdd, (0 as i32));
    return ret;
    0 as i32
}

// source line 2242
unsafe extern "C" fn fts_ts_enable_reg(mut ts_data: *mut fts_ts_data, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if IS_ERR_OR_NULL((((*(ts_data)).vdd) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:vdd is invalid\n\0".as_ptr()) as *const u8), ((b"fts_ts_enable_reg\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        fts_power_configure(ts_data, ((1 as i32)) != 0);
        ret = regulator_enable((*(ts_data)).vdd);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:enable vdd regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_ts_enable_reg\0".as_ptr()) as *const u8), ret) };
        }
        if (!(IS_ERR_OR_NULL((((*(ts_data)).vcc_i2c) as *const core::ffi::c_void)))) {
            ret = regulator_enable((*(ts_data)).vcc_i2c);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:enable vcc_i2c regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_ts_enable_reg\0".as_ptr()) as *const u8), ret) };
            }
        }
    } else {
        ret = regulator_disable((*(ts_data)).vdd);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:disable vdd regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_ts_enable_reg\0".as_ptr()) as *const u8), ret) };
        }
        if (!(IS_ERR_OR_NULL((((*(ts_data)).vcc_i2c) as *const core::ffi::c_void)))) {
            ret = regulator_disable((*(ts_data)).vcc_i2c);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:disable vcc_i2c regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_ts_enable_reg\0".as_ptr()) as *const u8), ret) };
            }
        }
        fts_power_configure(ts_data, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 2277
unsafe extern "C" fn fts_power_source_ctrl(mut ts_data: *mut fts_ts_data, mut enable: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if IS_ERR_OR_NULL((((*(ts_data)).vdd) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:vdd is invalid\n\0".as_ptr()) as *const u8), ((b"fts_power_source_ctrl\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (enable) != 0 {
        if (*(ts_data)).power_disabled {
            gpio_direction_output((*((*(ts_data)).pdata)).reset_gpio, (0 as i32));
            msleep((((1 as i32)) as u32));
            ret = fts_ts_enable_reg(ts_data, ((1 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:Touch reg enable failed\n\n\0".as_ptr()) as *const u8), ((b"fts_power_source_ctrl\0".as_ptr()) as *const u8)) };
            }
            (*(ts_data)).power_disabled = ((0 as i32)) != 0;
        }
    } else {
        if (!((*(ts_data)).power_disabled)) {
            gpio_direction_output((*((*(ts_data)).pdata)).reset_gpio, (0 as i32));
            msleep((((1 as i32)) as u32));
            ret = fts_ts_enable_reg(ts_data, ((0 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:Touch reg disable failed\n\0".as_ptr()) as *const u8), ((b"fts_power_source_ctrl\0".as_ptr()) as *const u8)) };
            }
            (*(ts_data)).power_disabled = ((1 as i32)) != 0;
        }
    }
    return ret;
}

// source line 2323
unsafe extern "C" fn fts_power_source_init(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    (*(ts_data)).vdd = regulator_get((*(ts_data)).dev, ((b"vdd\0".as_ptr()) as *const u8));
    if IS_ERR_OR_NULL((((*(ts_data)).vdd) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(ts_data)).vdd) as *const core::ffi::c_void))) as i32);
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:get vdd regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_source_init\0".as_ptr()) as *const u8), ret) };
        }
        return ret;
    }
    (*(ts_data)).vcc_i2c = regulator_get((*(ts_data)).dev, ((b"vcc_i2c\0".as_ptr()) as *const u8));
    if IS_ERR_OR_NULL((((*(ts_data)).vcc_i2c) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:get vcc_i2c regulator failed\n\0".as_ptr()) as *const u8), ((b"fts_power_source_init\0".as_ptr()) as *const u8)) };
    }
    fts_pinctrl_init(ts_data);
    fts_pinctrl_select_normal(ts_data);
    (*(ts_data)).power_disabled = ((1 as i32)) != 0;
    ret = fts_power_source_ctrl(ts_data, (1 as i32));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fail to enable power(regulator)\n\0".as_ptr()) as *const u8), ((b"fts_power_source_init\0".as_ptr()) as *const u8)) };
        }
    }
    return ret;
}

// source line 2354
unsafe extern "C" fn fts_power_source_exit(mut ts_data: *mut fts_ts_data) -> i32 {
    fts_pinctrl_select_release(ts_data);
    fts_power_source_ctrl(ts_data, (0 as i32));
    if (!(IS_ERR_OR_NULL((((*(ts_data)).vdd) as *const core::ffi::c_void)))) {
        if ((regulator_count_voltages((*(ts_data)).vdd)) > ((0 as i32))) {
            regulator_set_voltage((*(ts_data)).vdd, (0 as i32), (3300000 as i32));
        }
        regulator_put((*(ts_data)).vdd);
    }
    if (!(IS_ERR_OR_NULL((((*(ts_data)).vcc_i2c) as *const core::ffi::c_void)))) {
        if ((regulator_count_voltages((*(ts_data)).vcc_i2c)) > ((0 as i32))) {
            regulator_set_voltage((*(ts_data)).vcc_i2c, (0 as i32), (1800000 as i32));
        }
        regulator_put((*(ts_data)).vcc_i2c);
    }
    return (0 as i32);
}

// source line 2378
unsafe extern "C" fn fts_power_source_suspend(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    fts_pinctrl_select_suspend(ts_data);
    ret = fts_power_source_ctrl(ts_data, (0 as i32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:power off fail, ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_source_suspend\0".as_ptr()) as *const u8), ret) };
        }
    }
    return ret;
}

// source line 2394
unsafe extern "C" fn fts_power_source_resume(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    fts_pinctrl_select_normal(ts_data);
    ret = fts_power_source_ctrl(ts_data, (1 as i32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:power on fail, ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_power_source_resume\0".as_ptr()) as *const u8), ret) };
        }
    }
    return ret;
}

// source line 2412
unsafe extern "C" fn fts_gpio_configure(mut data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err_irq_gpio_req: {
        '__lbl_err_irq_gpio_dir: {
            '__lbl_err_reset_gpio_dir: {
                ret = (0 as i32);
                if gpio_is_valid((((*((*(data)).pdata)).irq_gpio) as i32)) {
                    ret = gpio_request((*((*(data)).pdata)).irq_gpio, ((b"fts_irq_gpio\0".as_ptr()) as *const u8));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:[GPIO]irq gpio request failed\n\0".as_ptr()) as *const u8), ((b"fts_gpio_configure\0".as_ptr()) as *const u8)) };
                        }
                        break '__lbl_err_irq_gpio_req;
                    }
                    ret = gpio_direction_input((*((*(data)).pdata)).irq_gpio);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:[GPIO]set_direction for irq gpio failed\n\0".as_ptr()) as *const u8), ((b"fts_gpio_configure\0".as_ptr()) as *const u8)) };
                        }
                        break '__lbl_err_irq_gpio_dir;
                    }
                }
                if gpio_is_valid((((*((*(data)).pdata)).reset_gpio) as i32)) {
                    ret = gpio_request((*((*(data)).pdata)).reset_gpio, ((b"fts_reset_gpio\0".as_ptr()) as *const u8));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:[GPIO]reset gpio request failed\n\0".as_ptr()) as *const u8), ((b"fts_gpio_configure\0".as_ptr()) as *const u8)) };
                        }
                        break '__lbl_err_irq_gpio_dir;
                    }
                    ret = gpio_direction_output((*((*(data)).pdata)).reset_gpio, (1 as i32));
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:[GPIO]set_direction for reset gpio failed\n\0".as_ptr()) as *const u8), ((b"fts_gpio_configure\0".as_ptr()) as *const u8)) };
                        }
                        break '__lbl_err_reset_gpio_dir;
                    }
                }
                return (0 as i32);
            } // label: err_reset_gpio_dir
            if gpio_is_valid((((*((*(data)).pdata)).reset_gpio) as i32)) {
                gpio_free((*((*(data)).pdata)).reset_gpio);
            }
        } // label: err_irq_gpio_dir
        if gpio_is_valid((((*((*(data)).pdata)).irq_gpio) as i32)) {
            gpio_free((*((*(data)).pdata)).irq_gpio);
        }
    } // label: err_irq_gpio_req
    return ret;
    0 as i32
}

// source line 2461
unsafe extern "C" fn fts_get_dt_coords(mut dev: *mut device, mut name: *mut u8, mut pdata: *mut fts_ts_platform_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut coords: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut np: *mut device_node = (*(dev)).of_node;
    let mut coords_size: i32 = 0 as i32;
    prop = of_find_property(((np) as *const device_node), ((name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    if (!(!(prop).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(prop)).value).is_null())) {
        return ((61 as i32)).wrapping_neg();
    }
    coords_size = (({ let __a: u64 = (((*(prop)).length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    if ((coords_size) != ((4 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:invalid:%s, size:%d\n\0".as_ptr()) as *const u8), ((b"fts_get_dt_coords\0".as_ptr()) as *const u8), name, coords_size) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32_array(((np) as *const device_node), ((name) as *const u8), (((&raw mut (coords))) as *mut u32), ((coords_size) as u64));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Unable to read %s, please check dts\n\0".as_ptr()) as *const u8), ((b"fts_get_dt_coords\0".as_ptr()) as *const u8), name) };
        }
        (*(pdata)).x_min = (0 as u32);
        (*(pdata)).y_min = (0 as u32);
        (*(pdata)).x_max = (((720 as i32)) as u32);
        (*(pdata)).y_max = (((1280 as i32)) as u32);
        return ((61 as i32)).wrapping_neg();
    } else {
        (*(pdata)).x_min = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(pdata)).y_min = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*(pdata)).x_max = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
        (*(pdata)).y_max = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:display x(%d %d) y(%d %d)\n\0".as_ptr()) as *const u8), ((b"fts_get_dt_coords\0".as_ptr()) as *const u8), (*(pdata)).x_min, (*(pdata)).x_max, (*(pdata)).y_min, (*(pdata)).y_max) };
    }
    return (0 as i32);
}

// source line 2502
unsafe extern "C" fn fts_parse_dt(mut dev: *mut device, mut pdata: *mut fts_ts_platform_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut np: *mut device_node = (*(dev)).of_node;
    let mut temp_val: u32 = (0 as u32);
    ret = fts_get_dt_coords(dev, ((b"focaltech,display-coords\0".as_ptr()) as *mut u8), pdata);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:Unable to get display-coords\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8)) };
    }
    (*(pdata)).have_key = of_property_read_bool(((np) as *const device_node), ((b"focaltech,have-key\0".as_ptr()) as *const u8));
    if (*(pdata)).have_key {
        ret = of_property_read_u32(((np) as *const device_node), ((b"focaltech,key-number\0".as_ptr()) as *const u8), (((&raw mut (*(pdata)).key_number)) as *mut u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Key number undefined!\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8)) };
        }
        ret = of_property_read_u32_array(((np) as *const device_node), ((b"focaltech,keys\0".as_ptr()) as *const u8), (((&raw mut (*(pdata)).keys)) as *mut u32), (((*(pdata)).key_number) as u64));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Keys undefined!\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8)) };
        } else {
            if (((*(pdata)).key_number) > ((((4 as i32)) as u32))) {
                (*(pdata)).key_number = (((4 as i32)) as u32);
            }
        }
        ret = of_property_read_u32_array(((np) as *const device_node), ((b"focaltech,key-x-coords\0".as_ptr()) as *const u8), (((&raw mut (*(pdata)).key_x_coords)) as *mut u32), (((*(pdata)).key_number) as u64));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Key Y Coords undefined!\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8)) };
        }
        ret = of_property_read_u32_array(((np) as *const device_node), ((b"focaltech,key-y-coords\0".as_ptr()) as *const u8), (((&raw mut (*(pdata)).key_y_coords)) as *mut u32), (((*(pdata)).key_number) as u64));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Key X Coords undefined!\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8)) };
        }
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:VK Number:%d, key:(%d,%d,%d), coords:(%d,%d),(%d,%d),(%d,%d)\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8), (*(pdata)).key_number, (*((((&raw mut (*(pdata)).keys)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(pdata)).keys)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(pdata)).keys)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(pdata)).key_x_coords)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(pdata)).key_y_coords)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(pdata)).key_x_coords)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(pdata)).key_y_coords)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(pdata)).key_x_coords)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(pdata)).key_y_coords)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) };
        }
    }
    (*(pdata)).reset_gpio = ((of_get_named_gpio(((np) as *const device_node), ((b"focaltech,reset-gpio\0".as_ptr()) as *const u8), (0 as i32))) as u32);
    if (((*(pdata)).reset_gpio) < ((0 as u32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:Unable to get reset_gpio\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8)) };
    }
    (*(pdata)).irq_gpio = ((of_get_named_gpio(((np) as *const device_node), ((b"focaltech,irq-gpio\0".as_ptr()) as *const u8), (0 as i32))) as u32);
    if (((*(pdata)).irq_gpio) < ((0 as u32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:Unable to get irq_gpio\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8)) };
    }
    ret = of_property_read_u32(((np) as *const device_node), ((b"focaltech,max-touch-number\0".as_ptr()) as *const u8), (((&raw mut (temp_val))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Unable to get max-touch-number, please check dts\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8)) };
        }
        (*(pdata)).max_touch_number = (((10 as i32)) as u32);
    } else {
        if ((temp_val) < ((((2 as i32)) as u32))) {
            (*(pdata)).max_touch_number = (((2 as i32)) as u32);
        } else {
            if ((temp_val) > ((((10 as i32)) as u32))) {
                (*(pdata)).max_touch_number = (((10 as i32)) as u32);
            } else {
                (*(pdata)).max_touch_number = temp_val;
            }
        }
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:max touch number:%d, irq gpio:%d, reset gpio:%d\n\0".as_ptr()) as *const u8), ((b"fts_parse_dt\0".as_ptr()) as *const u8), (*(pdata)).max_touch_number, (*(pdata)).irq_gpio, (*(pdata)).reset_gpio) };
    }
    ret = of_property_read_u32(((np) as *const device_node), ((b"focaltech,ic-type\0".as_ptr()) as *const u8), (((&raw mut (temp_val))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        (*(pdata)).r#type = (((890766465 as i32)) as u32);
    } else {
        (*(pdata)).r#type = temp_val;
    }
    return (0 as i32);
}

// source line 2589
unsafe extern "C" fn fts_resume_work(mut work: *mut work_struct) {
    let mut ts_data: *mut fts_ts_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((280 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fts_ts_data) };
    fts_ts_resume((*(ts_data)).dev);
}

// source line 2597
unsafe extern "C" fn fts_ts_panel_notifier_callback(mut tag: u32, mut notification: *mut panel_event_notification, mut client_data: *mut core::ffi::c_void) {
    let mut ts_data: *mut fts_ts_data = ((client_data) as *mut fts_ts_data);
    if (!(!(notification).is_null())) {
        { {
}
_printk(((b"\x013Invalid notification\n\0".as_ptr()) as *const u8)) };
        return;
    }
    match (((*(notification)).notif_type) as i128) {
        2 => '__kf_sw_1: {
            if ((*(notification)).notif_data).early_trigger {
            } else {
                queue_work((*(fts_data)).ts_workqueue, (((&raw mut (*(fts_data)).resume_work)) as *mut work_struct));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((*(notification)).notif_data).early_trigger {
                cancel_work_sync((((&raw mut (*(fts_data)).resume_work)) as *mut work_struct));
                fts_ts_suspend((*(ts_data)).dev);
            } else {
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 2707
unsafe extern "C" fn fts_ts_probe_delayed(mut __loc_fts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err_gpio_config: {
        '__lbl_err_power_init: {
            '__lbl_err_irq_req: {
                ret = (0 as i32);
                ret = fts_gpio_configure(__loc_fts_data);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:configure the gpios fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_delayed\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_err_gpio_config;
                }
                ret = fts_power_source_init(__loc_fts_data);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:fail to get power(regulator)\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_delayed\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_err_power_init;
                }
                fts_reset_proc((200 as i32));
                ret = fts_get_ic_information(__loc_fts_data);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:not focal IC, unregister driver\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_delayed\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_err_irq_req;
                }
                ret = fts_irq_registration(__loc_fts_data);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:request irq failed\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_delayed\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_err_irq_req;
                }
                ret = fts_fwupg_init(__loc_fts_data);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:init fw upgrade fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_delayed\0".as_ptr()) as *const u8)) };
                }
                return (0 as i32);
            } // label: err_irq_req
            if gpio_is_valid((((*((*(__loc_fts_data)).pdata)).reset_gpio) as i32)) {
                gpio_free((*((*(__loc_fts_data)).pdata)).reset_gpio);
            }
            if gpio_is_valid((((*((*(__loc_fts_data)).pdata)).irq_gpio) as i32)) {
                gpio_free((*((*(__loc_fts_data)).pdata)).irq_gpio);
            }
        } // label: err_power_init
        fts_power_source_exit(__loc_fts_data);
    } // label: err_gpio_config
    return ret;
    0 as i32
}

// source line 2780
unsafe extern "C" fn fts_ts_probe_entry(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut pdata_size: i32 = 0 as i32;
    let mut qts_vendor_data: qts_vendor_data = core::mem::zeroed::<qts_vendor_data>();
    let mut qts_en: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_bus_init: {
        '__lbl_err_input_init: {
            '__lbl_err_report_buffer: {
                '__lbl_err_probe_delayed: {
                    ret = (0 as i32);
                    dp = (*((*(ts_data)).dev)).of_node;
                    pdata_size = (((96u64)) as i32);
                    qts_en = ((0 as i32)) != 0;
                    {
                        { {
}
_printk(((b"\x016[FTS_TS/I]%s:%s\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8), ((b"Focaltech V3.2 20200422\0".as_ptr()) as *mut u8)) };
                    }
                    (*(ts_data)).pdata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pdata_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pdata_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fts_ts_platform_data);
                    if (!(!((*(ts_data)).pdata).is_null())) {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:allocate memory for platform_data fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                        return ((12 as i32)).wrapping_neg();
                    }
                    if !((*((*(ts_data)).dev)).of_node).is_null() {
                        ret = fts_parse_dt((*(ts_data)).dev, (*(ts_data)).pdata);
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:device-tree parse fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                    } else {
                        if !((*((*(ts_data)).dev)).platform_data).is_null() {
                            memcpy((((*(ts_data)).pdata) as *mut core::ffi::c_void), (((*((*(ts_data)).dev)).platform_data) as *const core::ffi::c_void), ((pdata_size) as u64));
                        } else {
                            {
                                { {
}
_printk(((b"\x013[FTS_TS/E]%s:platform_data is null\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                            }
                            return ((19 as i32)).wrapping_neg();
                        }
                    }
                    (*(ts_data)).ts_workqueue = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"fts_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"fts_wq\0".as_ptr()) as *mut u8));
}
_res__1 } };
                    if (!(!((*(ts_data)).ts_workqueue).is_null())) {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:create fts workqueue fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                    }
                    {
                        spinlock_check((((&raw mut (*(ts_data)).irq_lock)) as *mut spinlock));
                        (*((((&raw mut (*(ts_data)).irq_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                    }
                    {
                        __mutex_init((((&raw mut (*(ts_data)).report_mutex)) as *mut mutex), ((b"&ts_data->report_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    {
                        __mutex_init((((&raw mut (*(ts_data)).bus_lock)) as *mut mutex), ((b"&ts_data->bus_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
                    }
                    {
                        __mutex_init((((&raw mut (*(ts_data)).transition_lock)) as *mut mutex), ((b"&ts_data->transition_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__4))) as *mut lock_class_key));
                    }
                    ret = fts_bus_init(ts_data);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:bus initialize fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                        break '__lbl_err_bus_init;
                    }
                    ret = fts_input_init(ts_data);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:input initialize fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                        break '__lbl_err_input_init;
                    }
                    ret = fts_report_buffer_init(ts_data);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:report buffer init fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                        break '__lbl_err_report_buffer;
                    }
                    ret = fts_create_apk_debug_channel(ts_data);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:create apk debug node fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                    }
                    ret = fts_create_sysfs(ts_data);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:create sysfs node fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                    }
                    ret = fts_ex_mode_init(ts_data);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:init glove/cover/charger fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                    }
                    ret = fts_gesture_init(ts_data);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:init gesture fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                        }
                    }
                    if (((*((*(ts_data)).pdata)).r#type) == ((2267416604 as u32))) {
                        atomic_set((((&raw mut (*(ts_data)).delayed_vm_probe_pending)) as *mut atomic_t), (1 as i32));
                        (*(ts_data)).suspended = ((1 as i32)) != 0;
                    } else {
                        ret = fts_ts_probe_delayed(ts_data);
                        if (ret) != 0 {
                            {
                                { {
}
_printk(((b"\x013[FTS_TS/E]%s:Failed to enable resources\n\n\0".as_ptr()) as *const u8), ((b"fts_ts_probe_entry\0".as_ptr()) as *const u8)) };
                            }
                            break '__lbl_err_probe_delayed;
                        }
                    }
                    qts_en = of_property_read_bool(((dp) as *const device_node), ((b"focaltech,qts_en\0".as_ptr()) as *const u8));
                    if qts_en {
                        {
                            __mutex_init((((&raw mut (*(ts_data)).tui_transition_lock)) as *mut mutex), ((b"&ts_data->tui_transition_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                        }
                        fts_ts_fill_qts_vendor_data((((&raw mut (qts_vendor_data))) as *mut qts_vendor_data), ts_data);
                        ret = qts_client_register((((&raw mut (qts_vendor_data))) as *mut qts_vendor_data));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013qts client register failed, rc %d\n\0".as_ptr()) as *const u8), ret) };
                            break '__lbl_err_probe_delayed;
                        }
                        (*(ts_data)).qts_en = qts_en;
                    }
                    if !((*(ts_data)).ts_workqueue).is_null() {
                        {
                            __init_work((((&raw mut (*(ts_data)).resume_work)) as *mut work_struct), (0 as i32));
                            (*((((&raw mut (*(ts_data)).resume_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(ts_data)).resume_work)) as *mut work_struct))).entry)) as *mut list_head));
                            (*((((&raw mut (*(ts_data)).resume_work)) as *mut work_struct))).func = Some(fts_resume_work);
                        }
                    }
                    if !(active_panel).is_null() {
                        fts_ts_register_for_panel_events((*((*(ts_data)).dev)).of_node, ts_data);
                    }
                    return (0 as i32);
                } // label: err_probe_delayed
                {
                    if !((*(ts_data)).point_buf).is_null() {
                        kfree((((*(ts_data)).point_buf) as *const core::ffi::c_void));
                        (*(ts_data)).point_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                }
                {
                    if !((*(ts_data)).events).is_null() {
                        kfree((((*(ts_data)).events) as *const core::ffi::c_void));
                        (*(ts_data)).events = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ts_event);
                    }
                }
            } // label: err_report_buffer
            input_unregister_device((*(ts_data)).input_dev);
        } // label: err_input_init
        if !((*(ts_data)).ts_workqueue).is_null() {
            destroy_workqueue((*(ts_data)).ts_workqueue);
        }
    } // label: err_bus_init
    {
        if !((*(ts_data)).bus_tx_buf).is_null() {
            kfree((((*(ts_data)).bus_tx_buf) as *const core::ffi::c_void));
            (*(ts_data)).bus_tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    {
        if !((*(ts_data)).bus_rx_buf).is_null() {
            kfree((((*(ts_data)).bus_rx_buf) as *const core::ffi::c_void));
            (*(ts_data)).bus_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    {
        if !((*(ts_data)).pdata).is_null() {
            kfree((((*(ts_data)).pdata) as *const core::ffi::c_void));
            (*(ts_data)).pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_platform_data);
        }
    }
    return ret;
    0 as i32
}

// source line 2955
unsafe extern "C" fn fts_ts_remove_entry(mut ts_data: *mut fts_ts_data) -> i32 {
    fts_release_apk_debug_channel(ts_data);
    fts_remove_sysfs(ts_data);
    fts_ex_mode_exit(ts_data);
    fts_fwupg_exit(ts_data);
    fts_gesture_exit(ts_data);
    fts_bus_exit(ts_data);
    free_irq((((*(ts_data)).irq) as u32), ((ts_data) as *mut core::ffi::c_void));
    input_unregister_device((*(ts_data)).input_dev);
    if !((*(ts_data)).ts_workqueue).is_null() {
        destroy_workqueue((*(ts_data)).ts_workqueue);
    }
    if ((!(active_panel).is_null()) && (!((*(ts_data)).notifier_cookie).is_null())) {
        panel_event_notifier_unregister((*(ts_data)).notifier_cookie);
    }
    if gpio_is_valid((((*((*(ts_data)).pdata)).reset_gpio) as i32)) {
        gpio_free((*((*(ts_data)).pdata)).reset_gpio);
    }
    if gpio_is_valid((((*((*(ts_data)).pdata)).irq_gpio) as i32)) {
        gpio_free((*((*(ts_data)).pdata)).irq_gpio);
    }
    fts_power_source_exit(ts_data);
    {
        if !((*(ts_data)).point_buf).is_null() {
            kfree((((*(ts_data)).point_buf) as *const core::ffi::c_void));
            (*(ts_data)).point_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    {
        if !((*(ts_data)).events).is_null() {
            kfree((((*(ts_data)).events) as *const core::ffi::c_void));
            (*(ts_data)).events = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ts_event);
        }
    }
    {
        if !((*(ts_data)).pdata).is_null() {
            kfree((((*(ts_data)).pdata) as *const core::ffi::c_void));
            (*(ts_data)).pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_platform_data);
        }
    }
    {
        if !(ts_data).is_null() {
            kfree(((ts_data) as *const core::ffi::c_void));
            ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
        }
    }
    return (0 as i32);
}

// source line 3017
unsafe extern "C" fn fts_ts_suspend(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = fts_data;
    if (*(ts_data)).suspended {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:Already in suspend state\n\0".as_ptr()) as *const u8), ((b"fts_ts_suspend\0".as_ptr()) as *const u8)) };
        }
        return (0 as i32);
    }
    if (*(ts_data)).fw_loading {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw upgrade in process, can't suspend\n\0".as_ptr()) as *const u8), ((b"fts_ts_suspend\0".as_ptr()) as *const u8)) };
        }
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ts_data)).transition_lock)) as *mut mutex));
    if (*(ts_data)).gesture_mode {
        fts_gesture_suspend(ts_data);
    } else {
        fts_irq_disable();
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:make TP enter into sleep mode\n\0".as_ptr()) as *const u8), ((b"fts_ts_suspend\0".as_ptr()) as *const u8)) };
        }
        ret = fts_write_reg((((165 as i32)) as u8), (((3 as i32)) as u8));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:set TP to sleep mode fail, ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_ts_suspend\0".as_ptr()) as *const u8), ret) };
        }
        if (!(((*(ts_data)).ic_info).is_incell)) {
            ret = fts_power_source_suspend(ts_data);
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:power enter suspend fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_suspend\0".as_ptr()) as *const u8)) };
                }
            }
        } else {
            fts_pinctrl_select_suspend(ts_data);
            gpio_direction_output((*((*(ts_data)).pdata)).reset_gpio, (0 as i32));
        }
    }
    fts_release_all_finger();
    (*(ts_data)).suspended = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(ts_data)).transition_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3080
unsafe extern "C" fn fts_ts_resume(mut dev: *mut device) -> i32 {
    let mut ts_data: *mut fts_ts_data = fts_data;
    let mut ret: i32 = (0 as i32);
    if (!((*(ts_data)).suspended)) {
        return (0 as i32);
    }
    if (((((*((*(ts_data)).pdata)).r#type) == ((2267416604 as u32)))) && ((atomic_read((((((&raw mut (*(ts_data)).delayed_vm_probe_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        ret = fts_ts_probe_delayed(ts_data);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:Failed to enable resources\n\n\0".as_ptr()) as *const u8), ((b"fts_ts_resume\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
        (*(ts_data)).suspended = ((0 as i32)) != 0;
        atomic_set((((&raw mut (*(ts_data)).delayed_vm_probe_pending)) as *mut atomic_t), (0 as i32));
        return ret;
    }
    mutex_lock((((&raw mut (*(ts_data)).transition_lock)) as *mut mutex));
    fts_release_all_finger();
    if (!(((*(ts_data)).ic_info).is_incell)) {
        fts_power_source_resume(ts_data);
    } else {
        fts_pinctrl_select_normal(ts_data);
    }
    fts_reset_proc((200 as i32));
    fts_wait_tp_to_valid();
    fts_ex_mode_recovery(ts_data);
    if (*(ts_data)).gesture_mode {
        fts_gesture_resume(ts_data);
    } else {
        fts_irq_enable();
    }
    (*(ts_data)).suspended = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(ts_data)).transition_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3149
unsafe extern "C" fn fts_ts_check_dt(mut np: *mut device_node) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    count = of_count_phandle_with_args(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if ((count) <= ((0 as i32))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            node = of_parse_phandle(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), i);
            panel = of_drm_find_panel(((node) as *const device_node));
            of_node_put(node);
            if (!(__kforge_is_err(((panel) as *const core::ffi::c_void)))) {
                active_panel = panel;
                return (0 as i32);
            }
        }
    }
    return ((__kforge_ptr_err(((panel) as *const core::ffi::c_void))) as i32);
}

// source line 3173
unsafe extern "C" fn fts_ts_check_default_tp(mut dt: *mut device_node, mut prop: *const u8) -> i32 {
    let mut active_tp: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut count: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut score: i32 = 0 as i32;
    let mut active: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        active_tp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
        score = (0 as i32);
        count = of_property_count_strings((((*(dt)).parent) as *const device_node), prop);
        if ((((count) <= ((0 as i32)))) || (((count) > ((3 as i32))))) {
            return ((19 as i32)).wrapping_neg();
        }
        active_tp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        if (!(!(active_tp).is_null())) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:FTS alloc failed\n\n\0".as_ptr()) as *const u8), ((b"fts_ts_check_default_tp\0".as_ptr()) as *const u8)) };
            }
            return ((12 as i32)).wrapping_neg();
        }
        ret = of_property_read_string_array((((*(dt)).parent) as *const device_node), prop, active_tp, ((count) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:fail to read %s %d\n\n\0".as_ptr()) as *const u8), ((b"fts_ts_check_default_tp\0".as_ptr()) as *const u8), prop, ret) };
            }
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                active = (*(active_tp).wrapping_offset((i) as isize));
                if ((active) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
                    tmp = of_device_is_compatible(((dt) as *const device_node), active);
                    if ((tmp) > ((0 as i32))) {
                        { let __old = score; let __nv = (__old).wrapping_add(1); score = __nv; __old };
                    }
                }
            }
        }
        if ((score) <= ((0 as i32))) {
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:not match this driver\n\n\0".as_ptr()) as *const u8), ((b"fts_ts_check_default_tp\0".as_ptr()) as *const u8)) };
            }
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((active_tp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3218
unsafe extern "C" fn fts_ts_suspend_helper(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ts_data: *mut fts_ts_data = ((data) as *mut fts_ts_data);
    return fts_ts_suspend((*(ts_data)).dev);
}

// source line 3226
unsafe extern "C" fn fts_ts_resume_helper(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ts_data: *mut fts_ts_data = ((data) as *mut fts_ts_data);
    return fts_ts_resume((*(ts_data)).dev);
}

// source line 3233
unsafe extern "C" fn fts_ts_enable_touch_irq(mut data: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    if enable {
        fts_irq_enable();
    } else {
        fts_irq_disable();
    }
    return (0 as i32);
}

// source line 3243
unsafe extern "C" fn fts_ts_pre_la_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ts_data: *mut fts_ts_data = ((data) as *mut fts_ts_data);
    mutex_lock((((&raw mut (*(ts_data)).tui_transition_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3252
unsafe extern "C" fn fts_ts_post_la_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ts_data: *mut fts_ts_data = ((data) as *mut fts_ts_data);
    mutex_unlock((((&raw mut (*(ts_data)).tui_transition_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3260
unsafe extern "C" fn fts_ts_post_le_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    return (0 as i32);
}

// source line 3266
unsafe extern "C" fn fts_ts_post_le_tui_disable(mut data: *mut core::ffi::c_void) -> i32 {
    fts_release_all_finger();
    return (0 as i32);
}

// source line 3274
unsafe extern "C" fn fts_ts_get_irq_num(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ts_data: *mut fts_ts_data = ((data) as *mut fts_ts_data);
    return (*(ts_data)).irq;
}

// source line 3281
unsafe extern "C" fn fts_ts_set_irq_num(mut data: *mut core::ffi::c_void, mut irq: i32) -> i32 {
    let mut ts_data: *mut fts_ts_data = ((data) as *mut fts_ts_data);
    (*(ts_data)).irq = irq;
    return (0 as i32);
}

// source line 3290
unsafe extern "C" fn fts_ts_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut ts_data: *mut fts_ts_data = ((data) as *mut fts_ts_data);
    if (!((mutex_trylock((((&raw mut (*(ts_data)).tui_transition_lock)) as *mut mutex))) != 0)) {
        return (((1 as i32)) as u32);
    }
    fts_irq_handler(irq, data);
    mutex_unlock((((&raw mut (*(ts_data)).tui_transition_lock)) as *mut mutex));
    return (((1 as i32)) as u32);
}

// source line 3304
unsafe extern "C" fn fts_ts_fill_qts_vendor_data(mut qts_vendor_data: *mut qts_vendor_data, mut ts_data: *mut fts_ts_data) {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut touch_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = (0 as i32);
    node = (*((*(ts_data)).dev)).of_node;
    rc = of_property_read_string(((node) as *const device_node), ((b"focaltech,touch-type\0".as_ptr()) as *const u8), (((&raw mut (touch_type))) as *mut *const u8));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:No touch type\n\n\0".as_ptr()) as *const u8), ((b"fts_ts_fill_qts_vendor_data\0".as_ptr()) as *const u8)) };
        }
        return;
    }
    if (!((strcmp(touch_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
        (*(qts_vendor_data)).client_type = (0 as u32);
    } else {
        (*(qts_vendor_data)).client_type = (((1 as i32)) as u32);
    }
    if (((*(ts_data)).bus_type) == ((1 as i32))) {
        (*(qts_vendor_data)).client = (*(ts_data)).client;
        (*(qts_vendor_data)).spi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spi_device);
        (*(qts_vendor_data)).bus_type = (((1 as i32)) as u32);
    }
    (*(qts_vendor_data)).vendor_data = ((ts_data) as *mut core::ffi::c_void);
    (*(qts_vendor_data)).schedule_suspend = ((0 as i32)) != 0;
    (*(qts_vendor_data)).schedule_resume = ((1 as i32)) != 0;
    ((*(qts_vendor_data)).qts_vendor_ops).suspend = Some(fts_ts_suspend_helper);
    ((*(qts_vendor_data)).qts_vendor_ops).resume = Some(fts_ts_resume_helper);
    ((*(qts_vendor_data)).qts_vendor_ops).enable_touch_irq = Some(fts_ts_enable_touch_irq);
    ((*(qts_vendor_data)).qts_vendor_ops).get_irq_num = Some(fts_ts_get_irq_num);
    ((*(qts_vendor_data)).qts_vendor_ops).set_irq_num = Some(fts_ts_set_irq_num);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_la_tui_enable = Some(fts_ts_pre_la_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).post_la_tui_enable = Some(fts_ts_post_la_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_la_tui_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).post_la_tui_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_le_tui_enable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).post_le_tui_enable = Some(fts_ts_post_le_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_le_tui_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).post_le_tui_disable = Some(fts_ts_post_le_tui_disable);
    ((*(qts_vendor_data)).qts_vendor_ops).irq_handler = Some(fts_ts_irq_handler);
}

// source line 3349
unsafe extern "C" fn fts_ts_i2c_probe(mut client: *mut i2c_client) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
    let mut dp: *mut device_node = ((*(client)).dev).of_node;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:Touch Screen(I2C BUS) driver prboe...\n\0".as_ptr()) as *const u8), ((b"fts_ts_i2c_probe\0".as_ptr()) as *const u8)) };
    }
    if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:I2C not supported\n\0".as_ptr()) as *const u8), ((b"fts_ts_i2c_probe\0".as_ptr()) as *const u8)) };
        }
        return ((19 as i32)).wrapping_neg();
    }
    ret = fts_ts_check_dt(dp);
    if ((ret) == (((517 as i32)).wrapping_neg())) {
        return ret;
    }
    if (ret) != 0 {
        if (!((fts_ts_check_default_tp(dp, ((b"qcom,i2c-touch-active\0".as_ptr()) as *const u8))) != 0)) {
            ret = ((517 as i32)).wrapping_neg();
        } else {
            ret = ((19 as i32)).wrapping_neg();
        }
        return ret;
    }
    ts_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((672u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((672u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fts_ts_data);
    if (!(!(ts_data).is_null())) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:allocate memory for fts_data fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_i2c_probe\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    fts_data = ts_data;
    (*(ts_data)).client = client;
    (*(ts_data)).dev = (((&raw mut (*(client)).dev)) as *mut device);
    (*(ts_data)).log_level = (1 as i32);
    (*(ts_data)).fw_is_running = (0 as i32);
    (*(ts_data)).bus_type = (1 as i32);
    i2c_set_clientdata(client, ((ts_data) as *mut core::ffi::c_void));
    ret = fts_ts_probe_entry(ts_data);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Touch Screen(I2C BUS) driver probe fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_i2c_probe\0".as_ptr()) as *const u8)) };
        }
        {
            if !(ts_data).is_null() {
                kfree(((ts_data) as *const core::ffi::c_void));
                ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
            }
        }
        return ret;
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:Touch Screen(I2C BUS) driver prboe successfully\n\0".as_ptr()) as *const u8), ((b"fts_ts_i2c_probe\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 3401
unsafe extern "C" fn fts_ts_i2c_remove(mut client: *mut i2c_client) {
    let mut rc: i32 = (0 as i32);
    rc = fts_ts_remove_entry(((i2c_get_clientdata(((client) as *const i2c_client))) as *mut fts_ts_data));
}

// source line 3436
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn fts_ts_i2c_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (fts_ts_i2c_driver))) as *mut i2c_driver));
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:Focaltech touch screen driver init failed!\n\0".as_ptr()) as *const u8), ((b"fts_ts_i2c_init\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

// source line 3449
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn fts_ts_i2c_exit() {
    i2c_del_driver((((&raw mut (fts_ts_i2c_driver))) as *mut i2c_driver));
}

// source line 3454
unsafe extern "C" fn fts_ts_spi_probe(mut spi: *mut spi_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
    let mut dp: *mut device_node = ((*(spi)).dev).of_node;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:Touch Screen(SPI BUS) driver prboe...\n\0".as_ptr()) as *const u8), ((b"fts_ts_spi_probe\0".as_ptr()) as *const u8)) };
    }
    ret = fts_ts_check_dt(dp);
    if ((ret) == (((517 as i32)).wrapping_neg())) {
        return ret;
    }
    if (ret) != 0 {
        if (!((fts_ts_check_default_tp(dp, ((b"qcom,spi-touch-active\0".as_ptr()) as *const u8))) != 0)) {
            ret = ((517 as i32)).wrapping_neg();
        } else {
            ret = ((19 as i32)).wrapping_neg();
        }
        return ret;
    }
    (*(spi)).mode = (0 as u32);
    (*(spi)).bits_per_word = (((8 as i32)) as u8);
    ret = spi_setup(spi);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:spi setup fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_spi_probe\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    ts_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((672u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((672u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fts_ts_data);
    if (!(!(ts_data).is_null())) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:allocate memory for fts_data fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_spi_probe\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    fts_data = ts_data;
    (*(ts_data)).spi = spi;
    (*(ts_data)).dev = (((&raw mut (*(spi)).dev)) as *mut device);
    (*(ts_data)).log_level = (1 as i32);
    (*(ts_data)).bus_type = (3 as i32);
    spi_set_drvdata(spi, ((ts_data) as *mut core::ffi::c_void));
    ret = fts_ts_probe_entry(ts_data);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:Touch Screen(SPI BUS) driver probe fail\n\0".as_ptr()) as *const u8), ((b"fts_ts_spi_probe\0".as_ptr()) as *const u8)) };
        }
        {
            if !(ts_data).is_null() {
                kfree(((ts_data) as *const core::ffi::c_void));
                ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
            }
        }
        return ret;
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:Touch Screen(SPI BUS) driver prboe successfully\n\0".as_ptr()) as *const u8), ((b"fts_ts_spi_probe\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 3510
unsafe extern "C" fn fts_ts_spi_remove(mut spi: *mut spi_device) {
    let mut rc: i32 = (0 as i32);
    rc = fts_ts_remove_entry(((spi_get_drvdata(((spi) as *const spi_device))) as *mut fts_ts_data));
}

// source line 3544
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn fts_ts_spi_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = __spi_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (fts_ts_spi_driver))) as *mut spi_driver));
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:Focaltech touch screen driver init failed!\n\0".as_ptr()) as *const u8), ((b"fts_ts_spi_init\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

// source line 3557
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn fts_ts_spi_exit() {
    spi_unregister_driver((((&raw mut (fts_ts_spi_driver))) as *mut spi_driver));
}

// source line 3562
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn fts_ts_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = fts_ts_i2c_init();
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:Focaltech I2C driver init failed!\n\0".as_ptr()) as *const u8), ((b"fts_ts_init\0".as_ptr()) as *const u8)) };
    }
    ret = fts_ts_spi_init();
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:Focaltech SPI driver init failed!\n\0".as_ptr()) as *const u8), ((b"fts_ts_init\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

// source line 3577
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn fts_ts_exit() {
    fts_ts_i2c_exit();
    fts_ts_spi_exit();
}

