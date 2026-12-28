// ===========================================================================
// LAYER 1: Module Core Logic — btfm_codec
// Source: qcom/opensource/bt-kernel/btfmcodec/btfm_codec.c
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
    pub static mut dev_minor: idr = unsafe { { let mut __init: idr = core::mem::zeroed();
__init.idr_rt.xa_lock.rlock.raw_lock.val.counter = (0 as i32);
__init.idr_rt.xa_flags = (16777220 as u32);
__init.idr_rt.xa_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init.idr_base = (0 as u32);
__init.idr_next = (0 as u32);
__init } };
    pub static mut dev_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut dev_major: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut btfmcodec: *mut btfmcodec_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_data);
    #[unsafe(no_mangle)]
    pub static mut driver: device_driver = unsafe { { let mut __init: device_driver = core::mem::zeroed();
__init.name = ((b"btfmcodec-driver\0".as_ptr()) as *const u8);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init } };
    #[unsafe(no_mangle)]
    pub static mut btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    #[unsafe(no_mangle)]
    pub static mut is_cp_supported: bool = ((1 as i32)) != 0;
    pub static mut log_lvl: u8 = (((3 as i32)) as u8);
    pub static btfmcodec_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(btfmcodec_dev_open);
__init.release = Some(btfmcodec_dev_release);
__init.write = Some(btfmcodec_dev_write);
__init.poll = Some(btfmcodec_dev_poll);
__init.read = Some(btfmcodec_dev_read);
__init.unlocked_ioctl = Some(btfmcodec_ioctl);
__init.compat_ioctl = Some(btfmcodec_ioctl);
__init } };
    pub static mut dev_attr_btfmcodec_attributes: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"btfmcodec_attributes\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(btfmcodec_attributes_show);
__init.store = Some(btfmcodec_attributes_store);
__init } };
}
use __globals::dev_minor;
use __globals::dev_class;
use __globals::dev_major;
pub use __globals::btfmcodec;
pub use __globals::driver;
pub use __globals::btfmcodec_dev;
pub use __globals::is_cp_supported;
use __globals::log_lvl;
use __globals::btfmcodec_fops;
use __globals::dev_attr_btfmcodec_attributes;

core::arch::global_asm!(".globl init_module\n.set init_module, btfmcodec_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, btfmcodec_deinit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_btfm_get_btfmcodec: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad btfm_get_btfmcodec ; .previous");

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn coverttostring(mut state: u32) -> *mut u8 {
    match ((state) as i128) {
        0 => '__kf_sw_1: {
            return ((b"IDLE\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            return ((b"BT_CONNECTED\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            return ((b"BT_CONNECTING\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            return ((b"BTADV_AUDIO_CONNECTED\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            return ((b"BTADV_AUDIO_CONNECTING\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID_STATE\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 65
unsafe extern "C" fn btfmcodec_dev_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = { {
}
((((((((*(inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut btfmcodec_char_device) };
    let mut __loc_btfmcodec: *mut btfmcodec_data = (((*(__loc_btfmcodec_dev)).btfmcodec) as *mut btfmcodec_data);
    let mut active_clients: u32 = refcount_read((((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct));
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: for %s by %s:%d active_clients[%d]\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_open\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current()), refcount_read((((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) };
        } else {
            { {
}
_printk(((b"\x016%s: for %s by %s:%d active_clients[%d]\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_open\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current()), refcount_read((((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) };
        }
    }
    if ((active_clients) > ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x014%s: %s: Not honoring open as other client is active\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_open\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_open\0".as_ptr()) as *const u8)) };
        return (13 as i32);
    }
    (*(file)).private_data = ((__loc_btfmcodec) as *mut core::ffi::c_void);
    refcount_inc((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct));
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: current_state %s prev_state %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_open\0".as_ptr()) as *const u8), coverttostring(((*(__loc_btfmcodec)).states).current_state), coverttostring(((*(__loc_btfmcodec)).states).prev_state)) };
        } else {
            { {
}
_printk(((b"\x016%s: current_state %s prev_state %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_open\0".as_ptr()) as *const u8), coverttostring(((*(__loc_btfmcodec)).states).current_state), coverttostring(((*(__loc_btfmcodec)).states).prev_state)) };
        }
    }
    if ((((((*(__loc_btfmcodec)).states).current_state) == ((((4 as i32)) as u32)))) || (((((*(__loc_btfmcodec)).states).current_state) == ((((3 as i32)) as u32))))) {
        ((*(__loc_btfmcodec)).states).current_state = (0 as u32);
    }
    ((*(__loc_btfmcodec)).states).prev_state = (0 as u32);
    return (0 as i32);
}

// source line 107
unsafe extern "C" fn btfmcodec_dev_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = { {
}
((((((((*(inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut btfmcodec_char_device) };
    let mut flags: u64 = 0 as u64;
    let mut idx: i32 = 0 as i32;
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: for %s by %s:%d active_clients[%u]\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_release\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current()), refcount_read((((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) };
        } else {
            { {
}
_printk(((b"\x016%s: for %s by %s:%d active_clients[%u]\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_release\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current()), refcount_read((((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) };
        }
    }
    refcount_dec((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct));
    if ((refcount_read((((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) == ((((1 as i32)) as u32))) {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        skb_queue_purge((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head));
        __wake_up((((&raw mut (*(__loc_btfmcodec_dev)).readq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        spin_unlock_irqrestore((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock), flags);
        skb_queue_purge((((&raw mut (*(__loc_btfmcodec_dev)).rxq)) as *mut sk_buff_head));
        skb_queue_purge((((&raw mut (*(__loc_btfmcodec_dev)).trans_rxq)) as *mut sk_buff_head));
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((9 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((3 as i32)) as u8);
            __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    if (((*(__loc_btfmcodec_dev)).wq_hwep_shutdown).func).is_some() {
        cancel_work_sync((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_shutdown)) as *mut work_struct));
    }
    if (((*(__loc_btfmcodec_dev)).wq_hwep_configure).func).is_some() {
        cancel_work_sync((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_configure)) as *mut work_struct));
    }
    if (((*(__loc_btfmcodec_dev)).wq_prepare_bearer).func).is_some() {
        cancel_work_sync((((&raw mut (*(__loc_btfmcodec_dev)).wq_prepare_bearer)) as *mut work_struct));
    }
    return (0 as i32);
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn STREAM_TO_UINT32(mut skb: *mut sk_buff) -> u32 {
    return (((((((((((*((*(skb)).data).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*((*(skb)).data).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*((*(skb)).data).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((*(skb)).data).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
}

// source line 151
unsafe extern "C" fn btfmcodec_dev_rxwork(mut work: *mut work_struct) {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((288 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut btfmcodec_char_device) };
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut len: u32 = 0 as u32;
    let mut status: u8 = 0 as u8;
    let mut idx: i32 = 0 as i32;
    let mut bearer_switch_ind: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dma_rsp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: start\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    '__kf_loop_1: while !({ let __v: *mut sk_buff = skb_dequeue((((&raw mut (*(__loc_btfmcodec_dev)).rxq)) as *mut sk_buff_head)); skb = __v; __v }).is_null() {
        let mut opcode: u32 = STREAM_TO_UINT32(skb);
        skb_pull(skb, (((4u64)) as u32));
        len = STREAM_TO_UINT32(skb);
        skb_pull(skb, (((4u64)) as u32));
        match ((opcode) as i128) {
            1342177280 => '__kf_sw_2: {
                idx = (0 as i32);
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: BTM_BTFMCODEC_PREPARE_AUDIO_BEARER_SWITCH_REQ\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                if ((len) == ((((1 as i32)) as u32))) {
                    bearer_switch_ind = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8);
                    (*(bearer_switch_ind)) = (0 as u8);
                    btfmcodec_enqueue_transport(__loc_btfmcodec_dev, (*((*(skb)).data).wrapping_offset(((0 as i32)) as isize)));
                    if (((((((((*((*(skb)).data).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((3 as i32)))) && (((btfmcodec_get_current_transport(state)) == ((((1 as i32)) as u32)))))) && (((btfmcodec_get_prev_transport(state)) == ((((4 as i32)) as u32))))) {
                        {
                            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                { {
}
_printk(((b"\x013%s: KP might be awaiting for codec dma rsp\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
                            } else {
                                { {
}
_printk(((b"\x016%s: KP might be awaiting for codec dma rsp\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
                            }
                        }
                        idx = (6 as i32);
                        dma_rsp = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8);
                        (*(dma_rsp)) = (((2 as i32)) as u8);
                        __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    }
                    queue_work((*(__loc_btfmcodec_dev)).workqueue, (((&raw mut (*(__loc_btfmcodec_dev)).wq_prepare_bearer)) as *mut work_struct));
                } else {
                    { {
}
_printk(((b"\x013%s: wrong packet format with len:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), len) };
                }
                break '__kf_sw_2;
            },
            1342177283 => '__kf_sw_2: {
                idx = (1 as i32);
                if ((len) == ((((2 as i32)) as u32))) {
                    status = (*((*(skb)).data).wrapping_offset(((1 as i32)) as isize));
                    if ((((status) as i32)) == ((0 as i32))) {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
                    } else {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                    }
                } else {
                    { {
}
_printk(((b"\x013%s: wrong packet format with len:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), len) };
                    (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: Rx BTM_BTFMCODEC_MASTER_CONFIG_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: Rx BTM_BTFMCODEC_MASTER_CONFIG_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    }
                }
                __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_2;
            },
            1476395015 => '__kf_sw_2: {
                idx = (6 as i32);
                if ((len) == ((((2 as i32)) as u32))) {
                    status = (*((*(skb)).data).wrapping_offset(((1 as i32)) as isize));
                    if ((((status) as i32)) == ((0 as i32))) {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
                    } else {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                    }
                } else {
                    { {
}
_printk(((b"\x013%s: wrong packet format with len:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), len) };
                    (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: Rx BTM_BTFMCODEC_CODEC_CONFIG_DMA_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: Rx BTM_BTFMCODEC_CODEC_CONFIG_DMA_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    }
                }
                __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_2;
            },
            1476395019 => '__kf_sw_2: {
                idx = (8 as i32);
                if ((len) == ((((2 as i32)) as u32))) {
                    status = (*((*(skb)).data).wrapping_offset(((1 as i32)) as isize));
                    if ((((status) as i32)) == ((0 as i32))) {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
                    } else {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                    }
                } else {
                    { {
}
_printk(((b"\x013%s: wrong packet format with len:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), len) };
                    (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: Rx BTM_BTFMCODEC_CODEC_CONFIG_I2S_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: Rx BTM_BTFMCODEC_CODEC_CONFIG_I2S_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    }
                }
                __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_2;
            },
            1342177285 => '__kf_sw_2: {
                idx = (2 as i32);
                if ((len) == ((((2 as i32)) as u32))) {
                    status = (*((*(skb)).data).wrapping_offset(((1 as i32)) as isize));
                    if ((((status) as i32)) == ((0 as i32))) {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
                    } else {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                    }
                } else {
                    { {
}
_printk(((b"\x013%s: wrong packet format with len:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), len) };
                    (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: Rx BTM_BTFMCODEC_CTRL_MASTER_SHUTDOWN_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: Rx BTM_BTFMCODEC_CTRL_MASTER_SHUTDOWN_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    }
                }
                __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: %s: waiting to cancel prepare bearer wq\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: %s: waiting to cancel prepare bearer wq\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
                    }
                }
                cancel_work_sync((((&raw mut (*(__loc_btfmcodec_dev)).wq_prepare_bearer)) as *mut work_struct));
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: %s: prepare bearer wq canceled\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: %s: prepare bearer wq canceled\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__kf_sw_2;
            },
            1476395009 => '__kf_sw_2: {
                idx = (3 as i32);
                if ((len) == ((((1 as i32)) as u32))) {
                    status = (*((*(skb)).data).wrapping_offset(((0 as i32)) as isize));
                    if ((((status) as i32)) == ((0 as i32))) {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
                    } else {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                    }
                } else {
                    { {
}
_printk(((b"\x013%s: wrong packet format with len:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), len) };
                    (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: Rx BTM_BTFMCODEC_BEARER_SWITCH_IND status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: Rx BTM_BTFMCODEC_BEARER_SWITCH_IND status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    }
                }
                __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_2;
            },
            1476395012 => '__kf_sw_2: {
                if ((len) == ((((1 as i32)) as u32))) {
                    log_lvl = (*((*(skb)).data).wrapping_offset(((0 as i32)) as isize));
                } else {
                    { {
}
_printk(((b"\x013%s: wrong packet format with len:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), len) };
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: Rx BTM_BTFMCODEC_CTRL_LOG_LVL_IND status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((log_lvl) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: Rx BTM_BTFMCODEC_CTRL_LOG_LVL_IND status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((log_lvl) as i32)) };
                    }
                }
                __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_2;
            },
            1476395017 => '__kf_sw_2: {
                idx = (7 as i32);
                if ((len) == ((((1 as i32)) as u32))) {
                    status = (*((*(skb)).data).wrapping_offset(((0 as i32)) as isize));
                    if ((((status) as i32)) == ((0 as i32))) {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
                    } else {
                        (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                    }
                } else {
                    { {
}
_printk(((b"\x013%s: wrong packet format with len:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), len) };
                    (*((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: Rx BTM_BTFMCODEC_USECASE_START_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: Rx BTM_BTFMCODEC_USECASE_START_RSP status:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), ((status) as i32)) };
                    }
                }
                __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((idx) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                { {
}
_printk(((b"\x013%s: wrong opcode:%08x\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8), opcode) };
            },
        }
        kfree_skb(skb);
    }
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: end\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_rxwork\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
}

// source line 321
unsafe extern "C" fn btfmcodec_dev_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_data);
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut kbuf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    '__lbl_free_kbuf: {
        __loc_btfmcodec = (((*(file)).private_data) as *mut btfmcodec_data);
        __loc_btfmcodec_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
        ret = (0 as i32);
        if (((((!(!(__loc_btfmcodec).is_null()))) || ((!(!((*(__loc_btfmcodec)).btfmcodec_dev).is_null()))))) || (((refcount_read((((((&raw mut (*((*(__loc_btfmcodec)).btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) == ((((1 as i32)) as u32))))) {
            {
                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                    { {
}
_printk(((b"\x013%s: %s: %d\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_write\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current())) };
                } else {
                    { {
}
_printk(((b"\x016%s: %s: %d\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_write\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current())) };
                }
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        } else {
            __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
        }
        if (mutex_lock_interruptible((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_free_kbuf;
        }
        if ((count) < ((((9 as i32)) as u64))) {
            { {
}
_printk(((b"\x013%s: minimum packet len should be greater than 3 bytes\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_write\0".as_ptr()) as *const u8)) };
            break '__lbl_free_kbuf;
        }
        if ((refcount_read((((((&raw mut (*((*(__loc_btfmcodec)).btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) == ((0 as u32))) {
            { {
}
_printk(((b"\x014%s: Client disconnected\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_write\0".as_ptr()) as *const u8)) };
            ret = ((102 as i32)).wrapping_neg();
            break '__lbl_free_kbuf;
        }
        {
            if ((((log_lvl) as i32)) >= ((4 as i32))) {
                { {
}
_printk(((b"\x013%s: begin to %s buffer_size %zu\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_write\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), count) };
            } else {
                (0 as i32);
            }
        }
        kbuf = memdup_user(((buf) as *const core::ffi::c_void), count);
        if __kforge_is_err(((kbuf) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((kbuf) as *const core::ffi::c_void))) as i32);
            break '__lbl_free_kbuf;
        }
        skb = alloc_skb(((((count).wrapping_mul((8u64)))) as u32), (3264 as u32));
        if (!(!(skb).is_null())) {
            { {
}
_printk(((b"\x013%s: failed to allocate memory for recevied packet\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_write\0".as_ptr()) as *const u8)) };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_free_kbuf;
        }
        skb_put_data(skb, ((((kbuf) as *mut u8)) as *const core::ffi::c_void), ((count) as u32));
        skb_queue_tail((((&raw mut (*(__loc_btfmcodec_dev)).rxq)) as *mut sk_buff_head), skb);
        schedule_work((((&raw mut (*(__loc_btfmcodec_dev)).rx_work)) as *mut work_struct));
        kfree(((kbuf) as *const core::ffi::c_void));
    } // label: free_kbuf
    mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex));
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: finish to %s ret %d\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_write\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), ret) };
        } else {
            (0 as i32);
        }
    }
    return (((if ((ret) < ((0 as i32))) { ((ret) as u64) } else { count })) as i64);
    0 as i64
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_dev_enqueue_pkt(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device, mut buf: *mut core::ffi::c_void, mut len: i32) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut flags: u64 = 0 as u64;
    let mut cmd: *mut u8 = ((buf) as *mut u8);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: start\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_enqueue_pkt\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((refcount_read((((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) == ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x014%s: no active clients discarding the packet\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_enqueue_pkt\0".as_ptr()) as *const u8)) };
        spin_unlock_irqrestore((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock), flags);
        return ((22 as i32)).wrapping_neg();
    }
    skb = alloc_skb(((len) as u32), (2080 as u32));
    if (!(!(skb).is_null())) {
        { {
}
_printk(((b"\x013%s: failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_enqueue_pkt\0".as_ptr()) as *const u8)) };
        spin_unlock_irqrestore((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock), flags);
        return ((12 as i32)).wrapping_neg();
    }
    skb_put_data(skb, ((cmd) as *const core::ffi::c_void), ((len) as u32));
    skb_queue_tail((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head), skb);
    __wake_up((((&raw mut (*(__loc_btfmcodec_dev)).readq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_unlock_irqrestore((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock), flags);
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: end\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_enqueue_pkt\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_enqueue_transport(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device, mut transport: u8) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    mutex_lock((((&raw mut (*(__loc_btfmcodec_dev)).trans_lock)) as *mut mutex));
    skb = alloc_skb((((1 as i32)) as u32), (2080 as u32));
    if (!(!(skb).is_null())) {
        { {
}
_printk(((b"\x013%s: failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"btfmcodec_enqueue_transport\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).trans_lock)) as *mut mutex));
        return ((12 as i32)).wrapping_neg();
    }
    skb_put_data(skb, (((((&raw mut (transport))) as *mut u8)) as *const core::ffi::c_void), (((1 as i32)) as u32));
    skb_queue_tail((((&raw mut (*(__loc_btfmcodec_dev)).trans_rxq)) as *mut sk_buff_head), skb);
    mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).trans_lock)) as *mut mutex));
    __wake_up((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((3 as i32)) as isize))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_dequeue_transport(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device) -> i32 {
    let mut transport: u8 = (((255 as i32)) as u8);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    mutex_lock((((&raw mut (*(__loc_btfmcodec_dev)).trans_lock)) as *mut mutex));
    skb = skb_dequeue((((&raw mut (*(__loc_btfmcodec_dev)).trans_rxq)) as *mut sk_buff_head));
    if (!(!(skb).is_null())) {
        mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).trans_lock)) as *mut mutex));
        return ((transport) as i32);
    }
    transport = (*((*(skb)).data).wrapping_offset(((0 as i32)) as isize));
    skb_pull(skb, (((1 as i32)) as u32));
    kfree_skb(skb);
    mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).trans_lock)) as *mut mutex));
    return ((transport) as i32);
}

// source line 455
unsafe extern "C" fn btfmcodec_dev_poll(mut file: *mut file, mut wait: *mut poll_table_struct) -> u32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (((*(file)).private_data) as *mut btfmcodec_data);
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut mask: u32 = (0 as u32);
    let mut flags: u64 = 0 as u64;
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: start\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_poll\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    }
    if (((((!(!(__loc_btfmcodec).is_null()))) || ((!(!((*(__loc_btfmcodec)).btfmcodec_dev).is_null()))))) || (((refcount_read((((((&raw mut (*((*(__loc_btfmcodec)).btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) == ((((1 as i32)) as u32))))) {
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: %s: %d\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_poll\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current())) };
            } else {
                { {
}
_printk(((b"\x016%s: %s: %d\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_poll\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current())) };
            }
        }
        return ((((22 as i32)).wrapping_neg()) as u32);
    } else {
        __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
    }
    poll_wait(file, (((&raw mut (*(__loc_btfmcodec_dev)).readq)) as *mut wait_queue_head), wait);
    mutex_lock((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex));
    if ((refcount_read((((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) == ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x014%s: port has been closed already\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_poll\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex));
        return (((16 as i32)) as u32);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!((skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
        { let __old = mask; let __nv = (__old | ((((65 as i32)) as u32))); mask = __nv; __nv };
    }
    spin_unlock_irqrestore((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock), flags);
    mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex));
    {
        if ((((log_lvl) as i32)) >= ((4 as i32))) {
            { {
}
_printk(((b"\x013%s: end with reason %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_poll\0".as_ptr()) as *const u8), mask) };
        } else {
            (0 as i32);
        }
    }
    return mask;
}

// source line 504
unsafe extern "C" fn btfmcodec_dev_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_data);
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut flags: u64 = 0 as u64;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut r#use: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __UNIQUE_ID_x__604: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__605: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                __loc_btfmcodec = (((*(file)).private_data) as *mut btfmcodec_data);
                __loc_btfmcodec_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: start\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_read\0".as_ptr()) as *const u8)) };
                    } else {
                        (0 as i32);
                    }
                }
                if (((((!(!(__loc_btfmcodec).is_null()))) || ((!(!((*(__loc_btfmcodec)).btfmcodec_dev).is_null()))))) || (((refcount_read((((((&raw mut (*((*(__loc_btfmcodec)).btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) == ((((1 as i32)) as u32))))) {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: %s: %d\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_read\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current())) };
                        } else {
                            { {
}
_printk(((b"\x016%s: %s: %d\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_read\0".as_ptr()) as *const u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current())) };
                        }
                    }
                    return ((((22 as i32)).wrapping_neg()) as i64);
                } else {
                    __loc_btfmcodec_dev = (*(__loc_btfmcodec)).btfmcodec_dev;
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                if (skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0 {
                    spin_unlock_irqrestore((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock), flags);
                    if ((((*(file)).f_flags) & ((((2048 as i32)) as u32)))) != 0 {
                        return ((((11 as i32)).wrapping_neg()) as i64);
                    }
                    if ({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((!((skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(__loc_btfmcodec_dev)).readq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (!((skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (!((skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(__loc_btfmcodec_dev)).readq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret }) != 0 {
                        return ((((512 as i32)).wrapping_neg()) as i64);
                    }
                    if ((refcount_read((((((&raw mut (*((*(__loc_btfmcodec)).btfmcodec_dev)).active_clients)) as *mut refcount_struct)) as *const refcount_struct))) == ((((1 as i32)) as u32))) {
                        return ((((102 as i32)).wrapping_neg()) as i64);
                    }
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                }
                skb = skb_dequeue((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head));
                spin_unlock_irqrestore((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock), flags);
                if (!(!(skb).is_null())) {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                r#use = (({ let mut __UNIQUE_ID_x__604: u64 = count;
let mut __UNIQUE_ID_y__605: u64 = (((*(skb)).len) as u64);
(if ((__UNIQUE_ID_x__604) < (__UNIQUE_ID_y__605)) { __UNIQUE_ID_x__604 } else { __UNIQUE_ID_y__605 }) }) as i32);
                if (copy_to_user(((buf) as *mut core::ffi::c_void), (((*(skb)).data) as *const core::ffi::c_void), ((r#use) as u64))) != 0 {
                    r#use = ((14 as i32)).wrapping_neg();
                }
                kfree_skb(skb);
                {
                    if ((((log_lvl) as i32)) >= ((4 as i32))) {
                        { {
}
_printk(((b"\x013%s: end for %s by %s:%d ret[%d]\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_dev_read\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), (((&raw mut (*(get_current())).comm)) as *mut u8), task_pid_nr(get_current()), r#use) };
                    } else {
                        (0 as i32);
                    }
                }
                return ((r#use) as i64);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn isCpSupported() -> bool {
    return is_cp_supported;
}

// source line 563
unsafe extern "C" fn btfmcodec_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (((*(file)).private_data) as *mut btfmcodec_data);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: %s: command %04x\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), cmd) };
        } else {
            { {
}
_printk(((b"\x016%s: %s: command %04x\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), cmd) };
        }
    }
    mutex_lock((((&raw mut (*(__loc_btfmcodec)).hwep_drv_lock)) as *mut mutex));
    hwep_info = (*(__loc_btfmcodec)).hwep_info;
    if (!(!(hwep_info).is_null())) {
        { {
}
_printk(((b"\x014%s: %s: HWEP is not registered with btfmcodec\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8)) };
        { {
}
_printk(((b"\x014%s: %s: caching required info\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8)) };
        is_cp_supported = ((if ((((arg) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
        mutex_unlock((((&raw mut (*(__loc_btfmcodec)).hwep_drv_lock)) as *mut mutex));
        return (0 as i64);
    }
    mutex_unlock((((&raw mut (*(__loc_btfmcodec)).hwep_drv_lock)) as *mut mutex));
    match ((cmd) as i128) {
        49071 => '__kf_sw_1: {
            {
                if ((((arg) as i32)) == ((1 as i32))) {
                    if (!((strcmp((((((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) as *const u8), ((b"btfmslim\0".as_ptr()) as *const u8))) != 0)) {
                        set_bit((0 as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
                    } else {
                        if (!((strcmp((((((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) as *const u8), ((b"btfmswr_slave\0".as_ptr()) as *const u8))) != 0)) {
                            set_bit((((1 as i32)) as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
                        } else {
                            if (!((strcmp((((((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) as *const u8), ((b"btfmi2s_slave\0".as_ptr()) as *const u8))) != 0)) {
                                set_bit((((2 as i32)) as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
                            }
                        }
                    }
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: %s: This target support CP hwep %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), (((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: %s: This target support CP hwep %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), (((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) };
                        }
                    }
                } else {
                    clear_bit((0 as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
                    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
                    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *mut u64));
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: %s: This target support doesn't CP\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: %s: This target support doesn't CP\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: %s: mastr %d dma codec %d i2s codec %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) };
                    } else {
                        { {
}
_printk(((b"\x016%s: %s: mastr %d dma codec %d i2s codec %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) };
                    }
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013%s: %s unhandled cmd %04x\n\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), ((b"btfmcodec_ioctl\0".as_ptr()) as *const u8), cmd) };
            }
        },
    }
    return (0 as i64);
}

// source line 623
unsafe extern "C" fn btfmcodec_attributes_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut n: u64) -> i64 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut btfmcodec_data) };
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (*(__loc_btfmcodec)).btfmcodec_dev;
    let mut tmp: i64 = 0 as i64;
    mutex_lock((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex));
    if (kstrtol(buf, (0 as u32), (((&raw mut (tmp))) as *mut i64))) != 0 {
        mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mutex_unlock((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex));
    return ((n) as i64);
}

// source line 641
unsafe extern "C" fn btfmcodec_attributes_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return (0 as i64);
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_get_btfmcodec() -> *mut btfmcodec_data {
    return btfmcodec;
}

// source line 658
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn btfmcodec_init() -> i32 {
    let mut states: *mut btfmcodec_state_machine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_state_machine);
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__10: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__11: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__8: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__9: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_info_cleanup: {
        '__lbl_dev_cleanup: {
            '__lbl_deinit_chrdev: {
                '__lbl_deinit_class: {
                    '__lbl_idr_cleanup: {
                        '__lbl_free_device: {
                            {
                                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                    { {
}
_printk(((b"\x013%s: starting up the module\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                } else {
                                    { {
}
_printk(((b"\x016%s: starting up the module\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                }
                            }
                            btfmcodec = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((952u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((952u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut btfmcodec_data);
                            if (!(!(btfmcodec).is_null())) {
                                { {
}
_printk(((b"\x013%s: failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                return ((12 as i32)).wrapping_neg();
                            }
                            {
                                __mutex_init((((&raw mut (*(btfmcodec)).hwep_drv_lock)) as *mut mutex), ((b"&btfmcodec->hwep_drv_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                            }
                            states = (((&raw mut (*(btfmcodec)).states)) as *mut btfmcodec_state_machine);
                            (*(states)).current_state = (0 as u32);
                            (*(states)).next_state = (0 as u32);
                            {
                                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                    { {
}
_printk(((b"\x013%s: creating device node\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                } else {
                                    { {
}
_printk(((b"\x016%s: creating device node\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                }
                            }
                            __loc_btfmcodec_dev = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((712u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((712u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut btfmcodec_char_device);
                            if (!(!(__loc_btfmcodec_dev).is_null())) {
                                { {
}
_printk(((b"\x013%s: failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_info_cleanup;
                            }
                            {
                                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                    { {
}
_printk(((b"\x013%s: trying to get major number\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                } else {
                                    { {
}
_printk(((b"\x016%s: trying to get major number\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                }
                            }
                            ret = alloc_chrdev_region((((&raw mut (dev_major))) as *mut u32), (0 as u32), (0 as u32), ((b"btfmcodec\0".as_ptr()) as *const u8));
                            if ((ret) < ((0 as i32))) {
                                { {
}
_printk(((b"\x013%s: failed to allocate character device region\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                break '__lbl_dev_cleanup;
                            }
                            {
                                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                    { {
}
_printk(((b"\x013%s: creating btfm codec class\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                } else {
                                    { {
}
_printk(((b"\x016%s: creating btfm codec class\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                }
                            }
                            dev_class = class_create(((b"btfmcodec\0".as_ptr()) as *const u8));
                            if __kforge_is_err(((dev_class) as *const core::ffi::c_void)) {
                                ret = ((__kforge_ptr_err(((dev_class) as *const core::ffi::c_void))) as i32);
                                { {
}
_printk(((b"\x013%s: class_create failed ret:%d\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8), ret) };
                                break '__lbl_deinit_chrdev;
                            }
                            (*(__loc_btfmcodec_dev)).reuse_minor = idr_alloc((((&raw mut (dev_minor))) as *mut idr), ((btfmcodec) as *mut core::ffi::c_void), (1 as i32), (0 as i32), (3264 as u32));
                            if ((ret) < ((0 as i32))) {
                                { {
}
_printk(((b"\x013%s: failed to allocated minor number\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                break '__lbl_deinit_class;
                            }
                            dev = (((&raw mut (*(btfmcodec)).dev)) as *mut device);
                            (*(dev)).driver = (((&raw mut (driver))) as *mut device_driver);
                            (*(btfmcodec)).btfmcodec_dev = __loc_btfmcodec_dev;
                            refcount_set((((&raw mut (*(__loc_btfmcodec_dev)).active_clients)) as *mut refcount_struct), (1 as i32));
                            {
                                __mutex_init((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex), ((b"&btfmcodec_dev->lock\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
                            }
                            {
                                __mutex_init((((&raw mut (*(__loc_btfmcodec_dev)).trans_lock)) as *mut mutex), ((b"&btfmcodec_dev->trans_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__4))) as *mut lock_class_key));
                            }
                            sized_strscpy((((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), ((b"btfmcodec_dev\0".as_ptr()) as *const u8), (((64 as i32)) as u64));
                            device_initialize(dev);
                            (*(dev)).class = ((dev_class) as *const class);
                            (*(dev)).devt = ((((((dev_major) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32))) | ((((*(__loc_btfmcodec_dev)).reuse_minor) as u32)));
                            dev_set_drvdata(dev, ((btfmcodec) as *mut core::ffi::c_void));
                            cdev_init((((&raw mut (*(__loc_btfmcodec_dev)).cdev)) as *mut cdev), (((&raw const (btfmcodec_fops))) as *const file_operations));
                            ((*(__loc_btfmcodec_dev)).cdev).owner = (((&raw mut (__this_module))) as *mut module);
                            (*(__loc_btfmcodec_dev)).btfmcodec = ((btfmcodec) as *mut core::ffi::c_void);
                            dev_set_name(dev, (((((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8)) as *const u8), (*(__loc_btfmcodec_dev)).reuse_minor);
                            ret = cdev_add((((&raw mut (*(__loc_btfmcodec_dev)).cdev)) as *mut cdev), (*(dev)).devt, (((1 as i32)) as u32));
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013%s: cdev_add failed with error no %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8), ret) };
                                break '__lbl_idr_cleanup;
                            }
                            (*(dev)).release = (Option::<unsafe extern "C" fn(*mut device)>::None);
                            ret = device_add(dev);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013%s: Failed to add device error no %d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8), ret) };
                                break '__lbl_free_device;
                            }
                            { {
}
_printk(((b"\x013%s: Creating a sysfs entry with name: %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8)) };
                            ret = device_create_file(dev, (((((&raw mut (dev_attr_btfmcodec_attributes))) as *mut device_attribute)) as *const device_attribute));
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013%s: Failed to create a devicd node: %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8)) };
                                break '__lbl_free_device;
                            }
                            {
                                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                    { {
}
_printk(((b"\x013%s: created a node at /dev/%s with %u:%u\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), dev_major, (*(__loc_btfmcodec_dev)).reuse_minor) };
                                } else {
                                    { {
}
_printk(((b"\x016%s: created a node at /dev/%s with %u:%u\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8), (((&raw mut (*(__loc_btfmcodec_dev)).dev_name)) as *mut u8), dev_major, (*(__loc_btfmcodec_dev)).reuse_minor) };
                                }
                            }
                            skb_queue_head_init((((&raw mut (*(__loc_btfmcodec_dev)).rxq)) as *mut sk_buff_head));
                            skb_queue_head_init((((&raw mut (*(__loc_btfmcodec_dev)).trans_rxq)) as *mut sk_buff_head));
                            {
                                __mutex_init((((&raw mut (*(__loc_btfmcodec_dev)).lock)) as *mut mutex), ((b"&btfmcodec_dev->lock\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                            }
                            {
                                {
                                    __init_work((((&raw mut (*(__loc_btfmcodec_dev)).rx_work)) as *mut work_struct), (0 as i32));
                                    (*((((&raw mut (*(__loc_btfmcodec_dev)).rx_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(__loc_btfmcodec_dev)).rx_work)) as *mut work_struct))).entry)) as *mut list_head));
                                    (*((((&raw mut (*(__loc_btfmcodec_dev)).rx_work)) as *mut work_struct))).func = Some(btfmcodec_dev_rxwork);
                                }
                            }
                            {
                                __init_waitqueue_head((((&raw mut (*(__loc_btfmcodec_dev)).readq)) as *mut wait_queue_head), ((b"&btfmcodec_dev->readq\0".as_ptr()) as *const u8), (((&raw mut (__key__7))) as *mut lock_class_key));
                            }
                            {
                                spinlock_check((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock));
                                (*((((&raw mut (*(__loc_btfmcodec_dev)).tx_queue_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                            }
                            skb_queue_head_init((((&raw mut (*(__loc_btfmcodec_dev)).txq)) as *mut sk_buff_head));
                            INIT_LIST_HEAD((((&raw mut (*(btfmcodec)).config_head)) as *mut list_head));
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
                                    {
                                        __init_waitqueue_head((((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset((i) as isize))) as *mut wait_queue_head), ((b"&btfmcodec_dev->rsp_wait_q[i]\0".as_ptr()) as *const u8), (((&raw mut (__key__8))) as *mut lock_class_key));
                                    }
                                }
                            }
                            {
                                __mutex_init((((&raw mut (*(states)).state_machine_lock)) as *mut mutex), ((b"&states->state_machine_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__9))) as *mut lock_class_key));
                            }
                            (*(__loc_btfmcodec_dev)).workqueue = { { let mut _res__10: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__11: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__10 = alloc_workqueue_noprof(((b"btfmcodec_wq\0".as_ptr()) as *const u8), (((131074 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__10 = alloc_workqueue_noprof(((b"btfmcodec_wq\0".as_ptr()) as *const u8), (((131074 as i32)) as u32), (1 as i32));
}
_res__10 } };
                            if (!(!((*(__loc_btfmcodec_dev)).workqueue).is_null())) {
                                { {
}
_printk(((b"\x013%s: btfmcodec_dev Workqueue not initialized properly\n\0".as_ptr()) as *const u8), ((b"btfmcodec_init\0".as_ptr()) as *const u8)) };
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_free_device;
                            }
                            return ret;
                        } // label: free_device
                        put_device(dev);
                    } // label: idr_cleanup
                    idr_remove((((&raw mut (dev_minor))) as *mut idr), (((*(__loc_btfmcodec_dev)).reuse_minor) as u64));
                } // label: deinit_class
                class_destroy(((dev_class) as *const class));
            } // label: deinit_chrdev
            unregister_chrdev_region(((dev_major) >> (((20 as i32)) as u32)), (0 as u32));
        } // label: dev_cleanup
        kfree(((__loc_btfmcodec_dev) as *const core::ffi::c_void));
    } // label: info_cleanup
    kfree(((btfmcodec) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 785
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn btfmcodec_deinit() {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_char_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    '__lbl_info_cleanup: {
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: %s: cleaning up btfm codec driver\n\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x016%s: %s: cleaning up btfm codec driver\n\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8)) };
            }
        }
        if (!(!(btfmcodec).is_null())) {
            { {
}
_printk(((b"\x013%s: %s: skiping driver cleanup\n\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8)) };
            break '__lbl_info_cleanup;
        }
        dev = (((&raw mut (*(btfmcodec)).dev)) as *mut device);
        device_remove_file(dev, (((((&raw mut (dev_attr_btfmcodec_attributes))) as *mut device_attribute)) as *const device_attribute));
        put_device(dev);
        if (!(!((*(btfmcodec)).btfmcodec_dev).is_null())) {
            { {
}
_printk(((b"\x013%s: %s: skiping device node cleanup\n\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8)) };
            break '__lbl_info_cleanup;
        }
        __loc_btfmcodec_dev = (*(btfmcodec)).btfmcodec_dev;
        skb_queue_purge((((&raw mut (*(__loc_btfmcodec_dev)).rxq)) as *mut sk_buff_head));
        idr_remove((((&raw mut (dev_minor))) as *mut idr), (((*(__loc_btfmcodec_dev)).reuse_minor) as u64));
        class_destroy(((dev_class) as *const class));
        unregister_chrdev_region(((dev_major) >> (((20 as i32)) as u32)), (0 as u32));
        kfree(((__loc_btfmcodec_dev) as *const core::ffi::c_void));
    } // label: info_cleanup
    kfree(((btfmcodec) as *const core::ffi::c_void));
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: %s: btfm codec driver cleanup completed\n\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x016%s: %s: btfm codec driver cleanup completed\n\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8), ((b"btfmcodec_deinit\0".as_ptr()) as *const u8)) };
        }
    }
    return;
}

