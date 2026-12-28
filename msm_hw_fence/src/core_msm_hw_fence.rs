// ===========================================================================
// LAYER 1: Module Core Logic — msm_hw_fence
// Source: qcom/opensource/mm-drivers/hw_fence/src/msm_hw_fence.c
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
    pub static mut hw_fence_drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    #[unsafe(no_mangle)]
    pub static mut hw_fence_driver_enable: bool = false;
    pub static msm_hw_fence_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 104u8;
__init[0].compatible[10] = 119u8;
__init[0].compatible[11] = 45u8;
__init[0].compatible[12] = 102u8;
__init[0].compatible[13] = 101u8;
__init[0].compatible[14] = 110u8;
__init[0].compatible[15] = 99u8;
__init[0].compatible[16] = 101u8;
__init } };
    pub static mut msm_hw_fence_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_hw_fence_probe);
__init.remove = Some(msm_hw_fence_remove);
__init.driver.name = ((b"msm-hw-fence\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_hw_fence_dt_match))) as *const of_device_id);
__init } };
    pub static __param_str_enable: [u8; 7] = [101u8, 110u8, 97u8, 98u8, 108u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_enable: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_enable))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (hw_fence_driver_enable))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
}
pub use __globals::hw_fence_drv_data;
pub use __globals::hw_fence_driver_enable;
use __globals::msm_hw_fence_dt_match;
use __globals::msm_hw_fence_driver;
use __globals::__param_str_enable;
use __globals::__param_enable;

core::arch::global_asm!(".globl init_module\n.set init_module, msm_hw_fence_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_hw_fence_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_register: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_deregister: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_create: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_destroy: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_destroy_with_handle: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_destroy_with_handle ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_wait_update_v2: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_wait_update_v2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_wait_update: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_wait_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_reset_client: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_reset_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_reset_client_by_id: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_reset_client_by_id ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_update_txq: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_update_txq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_update_txq_error: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_update_txq_error ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_trigger_signal: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_trigger_signal ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_register_error_cb: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_register_error_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_deregister_error_cb: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_deregister_error_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_dump_debug_data: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_dump_debug_data ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_dump_fence: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_dump_fence ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hw_fence_driver_doorbell_sim: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hw_fence_driver_doorbell_sim ; .previous");

// source line 30
unsafe extern "C" fn _set_power_vote_if_needed(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32, mut state: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((((((*(drv_data)).has_soccp) as i32)) != 0) && (((client_id) >= ((((8 as i32)) as u32)))))) && (((client_id) <= ((((14 as i32)) as u32))))) {
        ret = hw_fence_utils_set_power_vote(drv_data, state);
    }
    return ret;
}

// source line 45
unsafe extern "C" fn msm_hw_fence_client_destroy(mut kref: *mut kref) {
    let mut hw_fence_client: *mut msm_hw_fence_client = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((220 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_hw_fence_client) };
    hw_fence_cleanup_client(hw_fence_drv_data, hw_fence_client);
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_register(mut client_id_ext: u32, mut mem_descriptor: *mut msm_hw_fence_mem_addr) -> *mut core::ffi::c_void {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut client_id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        if (!(hw_fence_driver_enable)) {
            return __kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64);
        }
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]++ client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (62 as i32), client_id_ext) };
                }
            }
        }
        ret = hw_fence_check_hw_fence_driver(hw_fence_drv_data);
        if (ret) != 0 {
            return __kforge_err_ptr((((ret) as i64)) as i64);
        }
        if ((client_id_ext) >= ((((975 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (69 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id_ext) };
            return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
        }
        client_id = hw_fence_utils_get_client_id_priv(hw_fence_drv_data, client_id_ext);
        if ((client_id) >= ((((975 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid params: client_id:%d client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (76 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, client_id_ext) };
            return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
        }
        hw_fence_client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_hw_fence_client);
        if (!(!(hw_fence_client).is_null())) {
            return __kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64);
        }
        kref_init((((&raw mut (*(hw_fence_client)).kref)) as *mut kref));
        mutex_lock((((&raw mut (*(hw_fence_drv_data)).clients_register_lock)) as *mut mutex));
        if ((!((*((*(hw_fence_drv_data)).clients).wrapping_offset((client_id) as isize))).is_null()) && ((kref_get_unless_zero((((&raw mut (*((*((*(hw_fence_drv_data)).clients).wrapping_offset((client_id) as isize)))).kref)) as *mut kref))) != 0)) {
            mutex_unlock((((&raw mut (*(hw_fence_drv_data)).clients_register_lock)) as *mut mutex));
            {
                if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]client with id %d already registered\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (91 as i32), client_id) };
                    }
                }
            }
            kfree(((hw_fence_client) as *const core::ffi::c_void));
            hw_fence_client = (*((*(hw_fence_drv_data)).clients).wrapping_offset((client_id) as isize));
            if (!(IS_ERR_OR_NULL(((mem_descriptor) as *const core::ffi::c_void)))) {
                memcpy(((mem_descriptor) as *mut core::ffi::c_void), (((((&raw mut (*(hw_fence_client)).mem_descriptor)) as *mut msm_hw_fence_mem_addr)) as *const core::ffi::c_void), (32u64));
            } else {
                if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]null mem descriptor, skipping copy\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (102 as i32)) };
                    }
                }
            }
            return ((hw_fence_client) as *mut core::ffi::c_void);
        }
        (*((*(hw_fence_drv_data)).clients).wrapping_offset((client_id) as isize)) = hw_fence_client;
        mutex_unlock((((&raw mut (*(hw_fence_drv_data)).clients_register_lock)) as *mut mutex));
        (*(hw_fence_client)).client_id = client_id;
        (*(hw_fence_client)).client_id_ext = client_id_ext;
        (*(hw_fence_client)).ipc_client_vid = hw_fence_ipcc_get_client_virt_id(hw_fence_drv_data, client_id);
        (*(hw_fence_client)).ipc_client_pid = hw_fence_ipcc_get_client_phys_id(hw_fence_drv_data, client_id);
        if (((((*(hw_fence_client)).ipc_client_vid) <= ((0 as i32)))) || ((((*(hw_fence_client)).ipc_client_pid) <= ((0 as i32))))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to find client:%d ipc vid:%d pid:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (120 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(hw_fence_client)).ipc_client_vid, (*(hw_fence_client)).ipc_client_pid) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(hw_fence_client)).ipc_signal_id = hw_fence_ipcc_get_signal_id(hw_fence_drv_data, client_id);
        if (((*(hw_fence_client)).ipc_signal_id) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to find client:%d signal\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (127 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(hw_fence_client)).update_rxq = hw_fence_ipcc_needs_rxq_update(hw_fence_drv_data, ((client_id) as i32));
        (*(hw_fence_client)).signaled_update_rxq = hw_fence_ipcc_signaled_needs_rxq_update(hw_fence_drv_data, ((client_id) as i32));
        (*(hw_fence_client)).signaled_send_ipc = hw_fence_ipcc_signaled_needs_ipc_irq(hw_fence_drv_data, ((client_id) as i32));
        (*(hw_fence_client)).txq_update_send_ipc = hw_fence_ipcc_txq_update_needs_ipc_irq(hw_fence_drv_data, ((client_id) as i32));
        (*(hw_fence_client)).queues_num = hw_fence_utils_get_queues_num(hw_fence_drv_data, ((client_id) as i32));
        if (!(((*(hw_fence_client)).queues_num) != 0)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d invalid q_num:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (142 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(hw_fence_client)).queues_num) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((*(hw_fence_client)).queues_num) < ((2 as i32))) {
            (*(hw_fence_client)).update_rxq = ((0 as i32)) != 0;
            (*(hw_fence_client)).signaled_update_rxq = ((0 as i32)) != 0;
        }
        (*(hw_fence_client)).skip_fctl_ref = (hw_fence_utils_get_skip_fctl_ref(hw_fence_drv_data, ((client_id) as i32))) != 0;
        ret = hw_fence_alloc_client_resources(hw_fence_drv_data, hw_fence_client, mem_descriptor);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = hw_fence_init_controller_signal(hw_fence_drv_data, hw_fence_client);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = hw_fence_init_controller_resources(hw_fence_client);
        if (ret) != 0 {
            break '__lbl_error;
        }
        (*(hw_fence_client)).context_id = dma_fence_context_alloc((((1 as i32)) as u32));
        {
            __mutex_init((((&raw mut (*(hw_fence_client)).error_cb_lock)) as *mut mutex), ((b"&hw_fence_client->error_cb_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]Initialized ptr:0x%p client_id:%d q_num:%d ipc signal:%d vid:%d pid:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (179 as i32), hw_fence_client, (*(hw_fence_client)).client_id, (*(hw_fence_client)).queues_num, (*(hw_fence_client)).ipc_signal_id, (*(hw_fence_client)).ipc_client_vid, (*(hw_fence_client)).ipc_client_pid) };
                }
            }
        }
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]update_rxq:%s signaled update_rxq:%s send_ipc:%s txq_update_send_ipc:%s\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (185 as i32), (if ((((*(hw_fence_client)).update_rxq) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (if ((((*(hw_fence_client)).signaled_update_rxq) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (if ((((*(hw_fence_client)).signaled_send_ipc) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (if ((((*(hw_fence_client)).txq_update_send_ipc) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
                }
            }
        }
        {
            __init_waitqueue_head((((&raw mut (*(hw_fence_client)).wait_queue)) as *mut wait_queue_head), ((b"&hw_fence_client->wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        ret = _set_power_vote_if_needed(hw_fence_drv_data, (*(hw_fence_client)).client_id_ext, ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] set soccp power vote failed, fail client:%u registration ret:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (194 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id_ext, ret) };
            break '__lbl_error;
        }
        return ((hw_fence_client) as *mut core::ffi::c_void);
    } // label: error
    kref_put((((&raw mut (*(hw_fence_client)).kref)) as *mut kref), Some(msm_hw_fence_client_destroy));
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed with error:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register\0".as_ptr()) as *const u8), (204 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
    return __kforge_err_ptr((((ret) as i64)) as i64);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_deregister(mut client_handle: *mut core::ffi::c_void) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut destroyed_client: bool = false;
    let mut client_id: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    ret = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    client_id = (*(hw_fence_client)).client_id_ext;
    if (((*(hw_fence_client)).client_id) >= ((*(hw_fence_drv_data)).clients_num)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client_id:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_deregister\0".as_ptr()) as *const u8), (224 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_deregister\0".as_ptr()) as *const u8), (228 as i32)) };
            }
        }
    }
    destroyed_client = (kref_put((((&raw mut (*(hw_fence_client)).kref)) as *mut kref), Some(msm_hw_fence_client_destroy))) != 0;
    if destroyed_client {
        ret = _set_power_vote_if_needed(hw_fence_drv_data, client_id, ((0 as i32)) != 0);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] remove soccp power vote failed, fail client:%u deregistration ret:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_deregister\0".as_ptr()) as *const u8), (237 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id_ext, ret) };
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_deregister\0".as_ptr()) as *const u8), (239 as i32)) };
            }
        }
    }
    return (0 as i32);
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_create(mut client_handle: *mut core::ffi::c_void, mut params: *mut msm_hw_fence_create_params) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut ret: i32 = hw_fence_check_valid_fctl(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    if (((!(!(params).is_null()))) || ((!(!((*(params)).handle).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid input\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_create\0".as_ptr()) as *const u8), (258 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_create\0".as_ptr()) as *const u8), (262 as i32)) };
            }
        }
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    fence = (((*(params)).fence) as *mut dma_fence);
    if (!(!(fence).is_null())) {
        fence = hw_fence_internal_dma_fence_create(hw_fence_drv_data, hw_fence_client, (*(params)).handle);
        if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to create internal dma-fence for client:%d err:%ld\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_create\0".as_ptr()) as *const u8), (273 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, __kforge_ptr_err(((fence) as *const core::ffi::c_void))) };
            return ((__kforge_ptr_err(((fence) as *const core::ffi::c_void))) as i32);
        }
        return (0 as i32);
    }
    array = to_dma_fence_array(fence);
    if !(array).is_null() {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] HW Fence must be created for individual fences\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_create\0".as_ptr()) as *const u8), (283 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] DMA Fence already has HW Fence Flag set\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_create\0".as_ptr()) as *const u8), (289 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = hw_fence_create(hw_fence_drv_data, hw_fence_client, ((fence) as u64), (*(fence)).context, (*(fence)).seqno, (*(params)).handle);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error creating HW fence\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_create\0".as_ptr()) as *const u8), (297 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ret;
    }
    ret = hw_fence_add_callback(hw_fence_drv_data, fence, (*((*(params)).handle)));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Fail to add dma-fence signal cb client:%d ctx:%llu seq:%llu ret:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_create\0".as_ptr()) as *const u8), (304 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, (*(fence)).context, (*(fence)).seqno, ret) };
        hw_fence_destroy_refcount(hw_fence_drv_data, (*((*(params)).handle)), (((2147483648 as u64)) as u32));
        hw_fence_destroy_with_hash(hw_fence_drv_data, hw_fence_client, (*((*(params)).handle)));
        return ret;
    }
    set_bit((((31 as i32)) as i64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *mut u64));
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_create\0".as_ptr()) as *const u8), (316 as i32)) };
            }
        }
    }
    return ret;
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_destroy(mut client_handle: *mut core::ffi::c_void, mut fence: *mut dma_fence) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut ret: i32 = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    if (!(!(fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid data\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy\0".as_ptr()) as *const u8), (334 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy\0".as_ptr()) as *const u8), (339 as i32)) };
            }
        }
    }
    array = to_dma_fence_array(fence);
    if !(array).is_null() {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] HW Fence must be destroy for individual fences\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy\0".as_ptr()) as *const u8), (344 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] DMA Fence is not a HW Fence flags:0x%lx\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy\0".as_ptr()) as *const u8), (350 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).flags) };
        return ((22 as i32)).wrapping_neg();
    }
    if dma_fence_is_hw_dma(fence) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] deprecated api cannot destroy hw_dma_fence ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy\0".as_ptr()) as *const u8), (356 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).context, (*(fence)).seqno) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = hw_fence_destroy(hw_fence_drv_data, hw_fence_client, ((fence) as u64), (*(fence)).context, (*(fence)).seqno);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error destroying the HW fence\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy\0".as_ptr()) as *const u8), (364 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ret;
    }
    clear_bit((((31 as i32)) as i64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *mut u64));
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy\0".as_ptr()) as *const u8), (371 as i32)) };
            }
        }
    }
    return (0 as i32);
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_destroy_with_handle(mut client_handle: *mut core::ffi::c_void, mut handle: u64) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut ret: i32 = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    if (((*(hw_fence_client)).client_id) >= ((*(hw_fence_drv_data)).clients_num)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client_id:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy_with_handle\0".as_ptr()) as *const u8), (389 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy_with_handle\0".as_ptr()) as *const u8), (393 as i32)) };
            }
        }
    }
    ret = hw_fence_destroy_with_hash(hw_fence_drv_data, hw_fence_client, handle);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error destroying the HW fence handle:%llu client_id:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy_with_handle\0".as_ptr()) as *const u8), (399 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle, (*(hw_fence_client)).client_id) };
        return ret;
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_destroy_with_handle\0".as_ptr()) as *const u8), (403 as i32)) };
            }
        }
    }
    return (0 as i32);
}

// source line 409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_wait_update_v2(mut client_handle: *mut core::ffi::c_void, mut fence_list: *mut *mut dma_fence, mut handles: *mut u64, mut client_data_list: *mut u64, mut num_fences: u32, mut create: bool) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut destroy_ret: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut data_id: u32 = 0 as u32;
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut hash: u64 = 0 as u64;
    let mut client_data: u64 = 0 as u64;
    '__lbl_error: {
        ret = (0 as i32);
        ret = hw_fence_check_valid_fctl(hw_fence_drv_data, client_handle);
        if (ret) != 0 {
            return ret;
        }
        if (((!(!(fence_list).is_null()))) || ((!(!((*(fence_list))).is_null())))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid data\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update_v2\0".as_ptr()) as *const u8), (423 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            return ((22 as i32)).wrapping_neg();
        }
        hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
        data_id = hw_fence_get_client_data_id((*(hw_fence_client)).client_id_ext);
        if ((!(client_data_list).is_null()) && (((data_id) >= ((((1 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Populating non-NULL client_data_list with invalid client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update_v2\0".as_ptr()) as *const u8), (431 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id_ext) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update_v2\0".as_ptr()) as *const u8), (435 as i32)) };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_1; }
                fence = (*(fence_list).wrapping_offset((i) as isize));
                client_data = (0 as u64);
                if !(client_data_list).is_null() {
                    client_data = (*(client_data_list).wrapping_offset((i) as isize));
                }
                array = to_dma_fence_array(fence);
                if !(array).is_null() {
                    ret = hw_fence_process_fence_array(hw_fence_drv_data, hw_fence_client, array, (((&raw mut (hash))) as *mut u64), client_data);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to process FenceArray\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update_v2\0".as_ptr()) as *const u8), (451 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                        break '__lbl_error;
                    }
                } else {
                    ret = hw_fence_process_fence(hw_fence_drv_data, hw_fence_client, fence, (((&raw mut (hash))) as *mut u64), client_data);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to process Fence\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update_v2\0".as_ptr()) as *const u8), (459 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                        break '__lbl_error;
                    }
                }
                if !(handles).is_null() {
                    (*(handles).wrapping_offset((i) as isize)) = hash;
                }
            }
        }
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update_v2\0".as_ptr()) as *const u8), (468 as i32)) };
                }
            }
        }
        return (0 as i32);
    } // label: error
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (i))) { break '__kf_loop_2; }
            destroy_ret = hw_fence_destroy_with_hash(hw_fence_drv_data, hw_fence_client, (*(handles).wrapping_offset((j) as isize)));
            if (destroy_ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed decr fence ref ctx:%llu seq:%llu h:%llu idx:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update_v2\0".as_ptr()) as *const u8), (478 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if !((*(fence_list).wrapping_offset((j) as isize))).is_null() { (*((*(fence_list).wrapping_offset((j) as isize)))).context } else { ((((1 as i32)).wrapping_neg()) as u64) }), (if !((*(fence_list).wrapping_offset((j) as isize))).is_null() { (*((*(fence_list).wrapping_offset((j) as isize)))).seqno } else { ((((1 as i32)).wrapping_neg()) as u64) }), (*(handles).wrapping_offset((j) as isize)), j, destroy_ret) };
            }
        }
    }
    return ret;
    0 as i32
}

// source line 485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_wait_update(mut client_handle: *mut core::ffi::c_void, mut fence_list: *mut *mut dma_fence, mut num_fences: u32, mut create: bool) -> i32 {
    let mut handle: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_1; }
            ret = msm_hw_fence_wait_update_v2(client_handle, ((((fence_list).wrapping_offset((i) as isize))) as *mut *mut dma_fence), (((&raw mut (handle))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (((1 as i32)) as u32), create);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed reg for wait on fence ctx:%llu seq:%llu idx:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update\0".as_ptr()) as *const u8), (498 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if !((*(fence_list).wrapping_offset((i) as isize))).is_null() { (*((*(fence_list).wrapping_offset((i) as isize)))).context } else { ((((1 as i32)).wrapping_neg()) as u64) }), (if !((*(fence_list).wrapping_offset((i) as isize))).is_null() { (*((*(fence_list).wrapping_offset((i) as isize)))).seqno } else { ((((1 as i32)).wrapping_neg()) as u64) }), i, ret) };
                return ret;
            }
            ret = msm_hw_fence_destroy_with_handle(client_handle, handle);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed decr fence ref ctx:%llu seq:%llu h:%llu idx:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_wait_update\0".as_ptr()) as *const u8), (507 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if !((*(fence_list).wrapping_offset((i) as isize))).is_null() { (*((*(fence_list).wrapping_offset((i) as isize)))).context } else { ((((1 as i32)).wrapping_neg()) as u64) }), (if !((*(fence_list).wrapping_offset((i) as isize))).is_null() { (*((*(fence_list).wrapping_offset((i) as isize)))).seqno } else { ((((1 as i32)).wrapping_neg()) as u64) }), handle, i, ret) };
                return ret;
            }
        }
    }
    return ret;
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_reset_client(mut client_handle: *mut core::ffi::c_void, mut reset_flags: u32) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut hw_fences_tbl: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    ret = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    hw_fences_tbl = (*(hw_fence_drv_data)).hw_fences_tbl;
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]reset fences and queues for client:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_reset_client\0".as_ptr()) as *const u8), (529 as i32), (*(hw_fence_client)).client_id) };
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_fence_drv_data)).hw_fences_tbl_cnt))) { break '__kf_loop_1; }
            hw_fence_utils_cleanup_fence(hw_fence_drv_data, hw_fence_client, ((((hw_fences_tbl).wrapping_offset((i) as isize))) as *mut msm_hw_fence), ((i) as u64), reset_flags);
        }
    }
    hw_fence_utils_reset_queues(hw_fence_drv_data, hw_fence_client);
    return (0 as i32);
}

// source line 540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_reset_client_by_id(mut client_id_ext: u32, mut reset_flags: u32) -> i32 {
    let mut client_id: u32 = 0 as u32;
    let mut ret: i32 = hw_fence_check_hw_fence_driver(hw_fence_drv_data);
    if (ret) != 0 {
        return ret;
    }
    if ((client_id_ext) >= ((((975 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_reset_client_by_id\0".as_ptr()) as *const u8), (550 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id_ext) };
        return ((22 as i32)).wrapping_neg();
    }
    client_id = hw_fence_utils_get_client_id_priv(hw_fence_drv_data, client_id_ext);
    if ((client_id) >= ((((975 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client_id:%d client_id_ext:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_reset_client_by_id\0".as_ptr()) as *const u8), (557 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, client_id_ext) };
        return ((22 as i32)).wrapping_neg();
    }
    return msm_hw_fence_reset_client((((*((*(hw_fence_drv_data)).clients).wrapping_offset((client_id) as isize))) as *mut core::ffi::c_void), reset_flags);
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_update_txq(mut client_handle: *mut core::ffi::c_void, mut handle: u64, mut flags: u64, mut error: u32) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut ret: i32 = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    if ((handle) >= ((((*(hw_fence_drv_data)).hw_fences_tbl_cnt) as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid handle:%llu max:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_update_txq\0".as_ptr()) as *const u8), (577 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle, (*(hw_fence_drv_data)).hw_fences_tbl_cnt) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    hw_fence_update_queue(hw_fence_drv_data, hw_fence_client, ((*((*(hw_fence_drv_data)).hw_fences_tbl).wrapping_offset((handle) as isize))).ctx_id, ((*((*(hw_fence_drv_data)).hw_fences_tbl).wrapping_offset((handle) as isize))).seq_id, handle, flags, (0 as u64), error, (0 as i32));
    return (0 as i32);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_update_txq_error(mut client_handle: *mut core::ffi::c_void, mut handle: u64, mut error: u32, mut update_flags: u32) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut ret: i32 = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    if ((((handle) >= ((((*(hw_fence_drv_data)).hw_fences_tbl_cnt) as u64)))) || ((!((error) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid fence handle:%llu max:%d or error:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_update_txq_error\0".as_ptr()) as *const u8), (604 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle, (*(hw_fence_drv_data)).hw_fences_tbl_cnt, error) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((update_flags) as u64)) != ((1 as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid flags:0x%x expected:0x%lx no support of in-place error update\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_update_txq_error\0".as_ptr()) as *const u8), (610 as i32), core::ptr::null_mut::<core::ffi::c_void>(), update_flags, (1 as u64)) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    hw_fence_update_existing_txq_payload(hw_fence_drv_data, hw_fence_client, handle, error);
    return (0 as i32);
}

// source line 624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_trigger_signal(mut client_handle: *mut core::ffi::c_void, mut tx_client_pid: u32, mut rx_client_vid: u32, mut signal_id: u32) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut ret: i32 = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]sending ipc for client:%d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_trigger_signal\0".as_ptr()) as *const u8), (637 as i32), (*(hw_fence_client)).client_id) };
            }
        }
    }
    hw_fence_ipcc_trigger_signal(hw_fence_drv_data, tx_client_pid, rx_client_vid, signal_id);
    return (0 as i32);
}

// source line 645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_register_error_cb(mut client_handle: *mut core::ffi::c_void, mut cb: Option<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>, mut data: *mut core::ffi::c_void) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut ret: i32 = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    if (((((IS_ERR_OR_NULL(((match (cb) { Some(__f) => __f as usize, None => 0usize }) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((data) as *const core::ffi::c_void))) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid params cb_func:0x%pK data:0x%pK\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register_error_cb\0".as_ptr()) as *const u8), (655 as i32), core::ptr::null_mut::<core::ffi::c_void>(), cb, data) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    if ((*(hw_fence_client)).fence_error_cb).is_some() {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client_id:%d client_id_ext:%d already registered cb_func:%pK data:%pK\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_register_error_cb\0".as_ptr()) as *const u8), (663 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, (*(hw_fence_client)).client_id_ext, (*(hw_fence_client)).fence_error_cb, (*(hw_fence_client)).fence_error_cb_userdata) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hw_fence_client)).fence_error_cb_userdata = data;
    (*(hw_fence_client)).fence_error_cb = cb;
    return (0 as i32);
}

// source line 674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_deregister_error_cb(mut client_handle: *mut core::ffi::c_void) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        ret = (0 as i32);
        ret = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
        if (ret) != 0 {
            return ret;
        }
        hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
        if (!((mutex_trylock((((&raw mut (*(hw_fence_client)).error_cb_lock)) as *mut mutex))) != 0)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client_id:%d is modifying or using fence_error_cb:0x%pK data:0x%pK\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_deregister_error_cb\0".as_ptr()) as *const u8), (687 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, (*(hw_fence_client)).fence_error_cb, (*(hw_fence_client)).fence_error_cb_userdata) };
            return ((11 as i32)).wrapping_neg();
        }
        if (!(((*(hw_fence_client)).fence_error_cb).is_some())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client_id:%d client_id_ext:%d did not register cb:%pK data:%pK\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_deregister_error_cb\0".as_ptr()) as *const u8), (694 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, (*(hw_fence_client)).client_id_ext, (*(hw_fence_client)).fence_error_cb, (*(hw_fence_client)).fence_error_cb_userdata) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(hw_fence_client)).fence_error_cb = (Option::<unsafe extern "C" fn(u32, i32, *mut core::ffi::c_void)>::None);
        (*(hw_fence_client)).fence_error_cb_userdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: exit
    mutex_unlock((((&raw mut (*(hw_fence_client)).error_cb_lock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_dump_debug_data(mut client_handle: *mut core::ffi::c_void, mut dump_flags: u32, mut dump_clients_mask: u32) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut client_id: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    ret = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    if (((((dump_flags) as u64)) & ((1 as u64)))) != 0 {
        hw_fence_debug_dump_queues(hw_fence_drv_data, (((65536 as i32)) as u32), hw_fence_client);
        if (dump_clients_mask) != 0 {
            {
                client_id = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = client_id; let __nv = (__old).wrapping_add(1); client_id = __nv; __old }; }
                    if !(((client_id) < ((975 as i32)))) { break '__kf_loop_1; }
                    if (((((dump_clients_mask) & ((((((1 as i32)) << ((client_id) as u32))) as u32)))) != 0) && (!((*((*(hw_fence_drv_data)).clients).wrapping_offset((client_id) as isize))).is_null())) {
                        hw_fence_debug_dump_queues(hw_fence_drv_data, (((65536 as i32)) as u32), (*((*(hw_fence_drv_data)).clients).wrapping_offset((client_id) as isize)));
                    }
                }
            }
        }
    }
    if (((((dump_flags) as u64)) & ((2 as u64)))) != 0 {
        hw_fence_debug_dump_table((((65536 as i32)) as u32), hw_fence_drv_data);
    }
    if (((((dump_flags) as u64)) & ((4 as u64)))) != 0 {
        hw_fence_debug_dump_events((((65536 as i32)) as u32), hw_fence_drv_data);
    }
    return (0 as i32);
}

// source line 743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_dump_fence(mut client_handle: *mut core::ffi::c_void, mut fence: *mut dma_fence) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut hash: u64 = 0 as u64;
    let mut ret: i32 = hw_fence_check_valid_client(hw_fence_drv_data, client_handle);
    if (ret) != 0 {
        return ret;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] DMA Fence is not a HW Fence ctx:%llu seqno:%llu flags:0x%lx\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_dump_fence\0".as_ptr()) as *const u8), (756 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).context, (*(fence)).seqno, (*(fence)).flags) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_client = ((client_handle) as *mut msm_hw_fence_client);
    hw_fence = msm_hw_fence_find(hw_fence_drv_data, hw_fence_client, ((fence) as u64), (*(fence)).context, (*(fence)).seqno, (((&raw mut (hash))) as *mut u64));
    if (!(!(hw_fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to find hw-fence client_id:%d fence:0x%pK ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_dump_fence\0".as_ptr()) as *const u8), (765 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, fence, (*(fence)).context, (*(fence)).seqno) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_debug_dump_fence((((65536 as i32)) as u32), hw_fence, hash, (0 as u32));
    msm_hw_fence_destroy_with_handle(client_handle, hash);
    return (0 as i32);
}

// source line 778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_driver_doorbell_sim(mut db_mask: u64) -> i32 {
    let mut ret: i32 = hw_fence_check_hw_fence_driver(hw_fence_drv_data);
    if (ret) != 0 {
        return ret;
    }
    {
        if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]db callback sim-mode flags:0x%llx qtime:%llu\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_driver_doorbell_sim\0".as_ptr()) as *const u8), (787 as i32), db_mask, hw_fence_get_qtime(hw_fence_drv_data)) };
            }
        }
    }
    hw_fence_utils_process_signaled_clients_mask(hw_fence_drv_data, db_mask);
    return (0 as i32);
}

// source line 795
unsafe extern "C" fn msm_hw_fence_probe_init(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_do_once__1: bool = false;
    let mut __ret_once__3: bool = false;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe_init\0".as_ptr()) as *const u8), (799 as i32)) };
                }
            }
        }
        hw_fence_drv_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((33584u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((33584u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hw_fence_driver_data);
        if (!(!(hw_fence_drv_data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((hw_fence_drv_data) as *mut core::ffi::c_void));
        (*(hw_fence_drv_data)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        if hw_fence_driver_enable {
            rc = hw_fence_init(hw_fence_drv_data);
            if (rc) != 0 {
                break '__lbl_error;
            }
            {
                __mutex_init((((&raw mut (*(hw_fence_drv_data)).clients_register_lock)) as *mut mutex), ((b"&hw_fence_drv_data->clients_register_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            (*(hw_fence_drv_data)).resources_ready = ((1 as i32)) != 0;
        } else {
            (*(hw_fence_drv_data)).has_soccp = of_property_read_bool((((*((*(hw_fence_drv_data)).dev)).of_node) as *const device_node), ((b"soccp_controller\0".as_ptr()) as *const u8));
            rc = hw_fence_utils_alloc_mem(hw_fence_drv_data);
            if (rc) != 0 {
                { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to alloc base memory\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe_init\0".as_ptr()) as *const u8), (826 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
                break '__lbl_error;
            }
            {
                if (((msm_hw_fence_debug_level) & ((((4 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgi:%s:%d]hw fence driver not enabled\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe_init\0".as_ptr()) as *const u8), (830 as i32)) };
                    }
                }
            }
        }
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe_init\0".as_ptr()) as *const u8), (833 as i32)) };
                }
            }
        }
        return rc;
    } // label: error
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kfree((((*(hw_fence_drv_data)).ipc_clients_table) as *const core::ffi::c_void));
    kfree((((*(hw_fence_drv_data)).hw_fence_client_queue_size) as *const core::ffi::c_void));
    if !((*(hw_fence_drv_data)).cpu_addr_cookie).is_null() {
        dma_free_attrs((*(hw_fence_drv_data)).dev, (*(hw_fence_drv_data)).size, (*(hw_fence_drv_data)).cpu_addr_cookie, ((*(hw_fence_drv_data)).res).start, (16 as u64));
    }
    kfree(((hw_fence_drv_data) as *const core::ffi::c_void));
    hw_fence_drv_data = ((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hw_fence_driver_data);
    { let mut __ret_do_once__1: bool = true;
if ((core::hint::unlikely(__ret_do_once__1)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done__2: bool = false;
let mut __ret_once__3: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done__2))) {
    __already_done__2 = ((1 as i32)) != 0;
    __ret_once__3 = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once__3)) as i64) }) != 0)) {
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] error %d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe_init\0".as_ptr()) as *const u8), (848 as i32), core::ptr::null_mut::<core::ffi::c_void>(), rc) };
}
((core::hint::unlikely(__ret_do_once__1)) as i64) };
    return rc;
    0 as i32
}

// source line 853
unsafe extern "C" fn msm_hw_fence_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    '__lbl_err_exit: {
        rc = ((22 as i32)).wrapping_neg();
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe\0".as_ptr()) as *const u8), (857 as i32)) };
                }
            }
        }
        if (!(!(pdev).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] null platform dev\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe\0".as_ptr()) as *const u8), (860 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            return ((22 as i32)).wrapping_neg();
        }
        if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,msm-hw-fence\0".as_ptr()) as *const u8))) != 0 {
            rc = msm_hw_fence_probe_init(pdev);
        }
        if (rc) != 0 {
            break '__lbl_err_exit;
        }
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe\0".as_ptr()) as *const u8), (869 as i32)) };
                }
            }
        }
        return (0 as i32);
    } // label: err_exit
    { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] error %d\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_probe\0".as_ptr()) as *const u8), (874 as i32), core::ptr::null_mut::<core::ffi::c_void>(), rc) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    return rc;
    0 as i32
}

// source line 878
unsafe extern "C" fn msm_hw_fence_remove(mut pdev: *mut platform_device) {
    let mut soccp_props: *mut hw_fence_soccp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_soccp);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_remove\0".as_ptr()) as *const u8), (882 as i32)) };
            }
        }
    }
    if (!(!(pdev).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] null platform dev\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_remove\0".as_ptr()) as *const u8), (885 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return;
    }
    hw_fence_drv_data = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut hw_fence_driver_data);
    if (!(!(hw_fence_drv_data).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] null driver data\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_remove\0".as_ptr()) as *const u8), (891 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return;
    }
    soccp_props = (((&raw mut (*(hw_fence_drv_data)).soccp_props)) as *mut hw_fence_soccp);
    if !((*(soccp_props)).ssr_notifier).is_null() {
        if (qcom_unregister_ssr_notifier((*(soccp_props)).ssr_notifier, (((&raw mut (*(soccp_props)).ssr_nb)) as *mut notifier_block))) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to unregister soccp ssr notifier\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_remove\0".as_ptr()) as *const u8), (898 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        }
    }
    (*(hw_fence_drv_data)).has_soccp = ((0 as i32)) != 0;
    if !((*(hw_fence_drv_data)).soccp_listener_thread).is_null() {
        kthread_stop((*(hw_fence_drv_data)).soccp_listener_thread);
    }
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kfree((((*(hw_fence_drv_data)).ipc_clients_table) as *const core::ffi::c_void));
    kfree((((*(hw_fence_drv_data)).hw_fence_client_queue_size) as *const core::ffi::c_void));
    kfree((((*(hw_fence_drv_data)).hlos_key_tbl) as *const core::ffi::c_void));
    if !((*(hw_fence_drv_data)).cpu_addr_cookie).is_null() {
        dma_free_attrs((*(hw_fence_drv_data)).dev, (*(hw_fence_drv_data)).size, (*(hw_fence_drv_data)).cpu_addr_cookie, ((*(hw_fence_drv_data)).res).start, (16 as u64));
    }
    kfree(((hw_fence_drv_data) as *const core::ffi::c_void));
    hw_fence_drv_data = ((((((517 as i32)).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hw_fence_driver_data);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_remove\0".as_ptr()) as *const u8), (919 as i32)) };
            }
        }
    }
}

// source line 937
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_hw_fence_init() -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_init\0".as_ptr()) as *const u8), (941 as i32)) };
            }
        }
    }
    rc = __platform_driver_register((((&raw mut (msm_hw_fence_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_hw_fence\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s: failed to register platform driver\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_init\0".as_ptr()) as *const u8), (946 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_hw_fence_init\0".as_ptr()) as *const u8)) };
        return rc;
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_init\0".as_ptr()) as *const u8), (950 as i32)) };
            }
        }
    }
    return (0 as i32);
}

// source line 955
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_hw_fence_exit() {
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]+\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_exit\0".as_ptr()) as *const u8), (957 as i32)) };
            }
        }
    }
    platform_driver_unregister((((&raw mut (msm_hw_fence_driver))) as *mut platform_driver));
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]-\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_exit\0".as_ptr()) as *const u8), (961 as i32)) };
            }
        }
    }
}

