// ===========================================================================
// LAYER 1: Module Core Logic — ipa_mhi_client
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/ipa_mhi_client.c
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
    pub static mut ipa_mhi_state_str: [*mut u8; 6] = unsafe { { let mut __init: [*mut u8; 6] = core::mem::zeroed();
__init[0] = ((b"IPA_MHI_STATE_INITIALIZED\0".as_ptr()) as *mut u8);
__init[1] = ((b"IPA_MHI_STATE_READY\0".as_ptr()) as *mut u8);
__init[2] = ((b"IPA_MHI_STATE_STARTED\0".as_ptr()) as *mut u8);
__init[3] = ((b"IPA_MHI_STATE_SUSPEND_IN_PROGRESS\0".as_ptr()) as *mut u8);
__init[4] = ((b"IPA_MHI_STATE_SUSPENDED\0".as_ptr()) as *mut u8);
__init[5] = ((b"IPA_MHI_STATE_RESUME_IN_PROGRESS\0".as_ptr()) as *mut u8);
__init } };
    pub static mut ipa_mhi_client_ctx: *mut ipa_mhi_client_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_client_ctx);
    pub static mut mhi_client_general_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut ipa_mhi_channel_state_str: [*mut u8; 6] = unsafe { { let mut __init: [*mut u8; 6] = core::mem::zeroed();
__init[0] = ((b"IPA_HW_MHI_CHANNEL_STATE_DISABLE\0".as_ptr()) as *mut u8);
__init[1] = ((b"IPA_HW_MHI_CHANNEL_STATE_ENABLE\0".as_ptr()) as *mut u8);
__init[2] = ((b"IPA_HW_MHI_CHANNEL_STATE_RUN\0".as_ptr()) as *mut u8);
__init[3] = ((b"IPA_HW_MHI_CHANNEL_STATE_SUSPEND\0".as_ptr()) as *mut u8);
__init[4] = ((b"IPA_HW_MHI_CHANNEL_STATE_STOP\0".as_ptr()) as *mut u8);
__init[5] = ((b"IPA_HW_MHI_CHANNEL_STATE_ERROR\0".as_ptr()) as *mut u8);
__init } };
    pub static mut dbg_buff: [u8; 512] = [0 as u8; 512];
    pub static mut dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    #[unsafe(no_mangle)]
    pub static ipa_mhi_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_mhi_debugfs_stats);
__init } };
    #[unsafe(no_mangle)]
    pub static ipa_mhi_dump_host_ch_ctx_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_mhi_debugfs_dump_host_ch_ctx_arr);
__init } };
    pub static mut ipa_cached_dl_ul_sync_info: IpaHwMhiDlUlSyncCmdData_t = unsafe { core::mem::zeroed() };
    pub static mut ipa_mhi_notify_wakeup_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa_mhi_notify_wakeup_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa_mhi_notify_wakeup_work).entry)) as *mut list_head);
__init.func = Some(ipa_mhi_wq_notify_wakeup);
__init } };
    pub static mut ipa_mhi_notify_ready_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa_mhi_notify_ready_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa_mhi_notify_ready_work).entry)) as *mut list_head);
__init.func = Some(ipa_mhi_wq_notify_ready);
__init } };
}
use __globals::ipa_mhi_state_str;
use __globals::ipa_mhi_client_ctx;
use __globals::mhi_client_general_mutex;
use __globals::ipa_mhi_channel_state_str;
use __globals::dbg_buff;
use __globals::dent;
pub use __globals::ipa_mhi_stats_ops;
pub use __globals::ipa_mhi_dump_host_ch_ctx_ops;
use __globals::ipa_cached_dl_ul_sync_info;
use __globals::ipa_mhi_notify_wakeup_work;
use __globals::ipa_mhi_notify_ready_work;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_start: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_connect_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_connect_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_disconnect_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_disconnect_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_suspend ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_resume: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_resume ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_handle_ipa_config_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_handle_ipa_config_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_mhi_update_mstate: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_mhi_update_mstate ; .previous");

// source line 173
unsafe extern "C" fn ipa_mhi_set_lock_unlock(mut is_lock: bool) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_lock_unlock\0".as_ptr()) as *const u8), (175 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_lock_unlock\0".as_ptr()) as *const u8), (175 as i32));
            }
        }
    }
    if is_lock {
        mutex_lock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
    } else {
        mutex_unlock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_lock_unlock\0".as_ptr()) as *const u8), (180 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_lock_unlock\0".as_ptr()) as *const u8), (180 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 185
unsafe extern "C" fn ipa_mhi_read_write_host(mut dir: u32, mut dev_addr: *mut core::ffi::c_void, mut host_addr: u64, mut size: i32) -> i32 {
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut res: i32 = 0 as i32;
    let mut pdev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut host_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_fail_dma_enable: {
        '__lbl_fail_memcopy: {
            '__lbl_dma_succeed: {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (192 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (192 as i32));
                        }
                    }
                }
                if ((*(ipa_mhi_client_ctx)).use_ipadma) != 0 {
                    pdev = ipa3_get_dma_dev();
                    host_addr = (if ((((*(ipa_mhi_client_ctx)).assert_bit40) as i32)) != 0 { ((host_addr) | ((1099511627776 as u64))) } else { host_addr });
                    (mem).size = ((size) as u32);
                    if !(pdev).is_null() {
                        (mem).base = dma_alloc_coherent(pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
                    } else {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d platform dev is not valid\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (203 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d platform dev is not valid\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (203 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d platform dev is not valid\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (203 as i32));
                                }
                            }
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    if (!(!((mem).base).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d dma_alloc_coherent failed, DMA buff size %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (209 as i32), (mem).size) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d dma_alloc_coherent failed, DMA buff size %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (209 as i32), (mem).size);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d dma_alloc_coherent failed, DMA buff size %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (209 as i32), (mem).size);
                                }
                            }
                        }
                        return ((12 as i32)).wrapping_neg();
                    }
                    res = ipa_dma_enable();
                    if (res) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to enable IPA DMA rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (215 as i32), res) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to enable IPA DMA rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (215 as i32), res);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to enable IPA DMA rc=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (215 as i32), res);
                                }
                            }
                        }
                        break '__lbl_fail_dma_enable;
                    }
                    if ((dir) == ((((1 as i32)) as u32))) {
                        res = ipa_dma_sync_memcpy((mem).phys_base, host_addr, size);
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_dma_sync_memcpy from host fail%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (225 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_dma_sync_memcpy from host fail%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (225 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_dma_sync_memcpy from host fail%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (225 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_memcopy;
                        }
                        memcpy(dev_addr, (((mem).base) as *const core::ffi::c_void), ((size) as u64));
                    } else {
                        memcpy((mem).base, ((dev_addr) as *const core::ffi::c_void), ((size) as u64));
                        res = ipa_dma_sync_memcpy(host_addr, (mem).phys_base, size);
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_dma_sync_memcpy to host fail %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (236 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_dma_sync_memcpy to host fail %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (236 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_dma_sync_memcpy to host fail %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (236 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_memcopy;
                        }
                    }
                    break '__lbl_dma_succeed;
                } else {
                    if (!((*(ipa_mhi_client_ctx)).test_mode)) {
                        host_ptr = __ioremap_prot(host_addr, ((size) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                    } else {
                        host_ptr = phys_to_virt(host_addr);
                    }
                    if (!(!(host_ptr).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ioremap failed for 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (249 as i32), host_addr) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ioremap failed for 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (249 as i32), host_addr);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ioremap failed for 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (249 as i32), host_addr);
                                }
                            }
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    if ((dir) == ((((1 as i32)) as u32))) {
                        memcpy(dev_addr, ((host_ptr) as *const core::ffi::c_void), ((size) as u64));
                    } else {
                        memcpy(host_ptr, ((dev_addr) as *const core::ffi::c_void), ((size) as u64));
                    }
                    if (!((*(ipa_mhi_client_ctx)).test_mode)) {
                        iounmap(((host_ptr) as *mut core::ffi::c_void));
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (260 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (260 as i32));
                        }
                    }
                }
                return (0 as i32);
            } // label: dma_succeed
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (264 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (264 as i32));
                    }
                }
            }
            res = (0 as i32);
        } // label: fail_memcopy
        if (ipa_dma_disable()) != 0 {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to disable IPA DMA\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (268 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to disable IPA DMA\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (268 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to disable IPA DMA\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_write_host\0".as_ptr()) as *const u8), (268 as i32));
                }
            }
        }
    } // label: fail_dma_enable
    dma_free_coherent(pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
    return res;
    0 as i32
}

// source line 279
unsafe extern "C" fn ipa_mhi_print_channel_info(mut channel: *mut ipa_mhi_channel_ctx, mut buff: *mut u8, mut len: i32) -> i32 {
    let mut nbytes: i32 = (0 as i32);
    if (*(channel)).valid {
        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"channel idx=%d ch_id=%d client=%d state=%s\n\0".as_ptr()) as *const u8), (((*(channel)).index) as i32), (((*(channel)).id) as i32), (*(channel)).client, (if (((((*(channel)).state) >= ((0 as u32)))) && ((((*(channel)).state) <= ((((5 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_channel_state_str))) as *mut *mut u8)).wrapping_offset(((*(channel)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }))); nbytes = __nv; __nv };
        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"\tch_ctx=%llx\n\0".as_ptr()) as *const u8), (*(channel)).channel_context_addr)); nbytes = __nv; __nv };
        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"\tgsi_evt_ring_hdl=%ld ev_ctx=%llx\n\0".as_ptr()) as *const u8), (*(channel)).cached_gsi_evt_ring_hdl, (*(channel)).event_context_addr)); nbytes = __nv; __nv };
    }
    return nbytes;
}

// source line 305
unsafe extern "C" fn ipa_mhi_print_host_channel_ctx_info(mut channel: *mut ipa_mhi_channel_ctx, mut buff: *mut u8, mut len: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut nbytes: i32 = (0 as i32);
    let mut ch_ctx_host: ipa_mhi_ch_ctx = core::mem::zeroed::<ipa_mhi_ch_ctx>();
    memset((((((&raw mut (ch_ctx_host))) as *mut ipa_mhi_ch_ctx)) as *mut core::ffi::c_void), (0 as i32), (44u64));
    res = ipa_mhi_read_write_host((((1 as i32)) as u32), (((((&raw mut (ch_ctx_host))) as *mut ipa_mhi_ch_ctx)) as *mut core::ffi::c_void), (*(channel)).channel_context_addr, (((44u64)) as i32));
    if (res) != 0 {
        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"Failed to read from host %d\n\0".as_ptr()) as *const u8), res)); nbytes = __nv; __nv };
        return nbytes;
    }
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"ch_id: %d\n\0".as_ptr()) as *const u8), (((*(channel)).id) as i32))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"chstate: 0x%x\n\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (ch_ctx_host).chstate)) as *const u8)) as i32))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"brstmode: 0x%x\n\0".as_ptr()) as *const u8), ((ipa_mhi_ch_ctx::__bf_get_brstmode((((&raw mut (ch_ctx_host))) as *const ipa_mhi_ch_ctx))) as i32))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"chtype: 0x%x\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ch_ctx_host).chtype)) as *const u32))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"erindex: 0x%x\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ch_ctx_host).erindex)) as *const u32))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"rbase: 0x%llx\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ch_ctx_host).rbase)) as *const u64))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"rlen: 0x%llx\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ch_ctx_host).rlen)) as *const u64))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"rp: 0x%llx\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ch_ctx_host).rp)) as *const u64))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((buff).wrapping_offset((nbytes) as isize))) as *mut u8), ((((len).wrapping_sub(nbytes))) as u64), ((b"wp: 0x%llx\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ch_ctx_host).wp)) as *const u64))); nbytes = __nv; __nv };
    return nbytes;
}

// source line 345
unsafe extern "C" fn ipa_mhi_debugfs_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"IPA MHI state: %s\n\0".as_ptr()) as *const u8), (if (((((*(ipa_mhi_client_ctx)).state) >= ((0 as u32)))) && ((((*(ipa_mhi_client_ctx)).state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset(((*(ipa_mhi_client_ctx)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }))); nbytes = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            channel = (((((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            { let __old = nbytes; let __nv = __old.wrapping_add(ipa_mhi_print_channel_info(channel, (((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((512 as i32)).wrapping_sub(nbytes)))); nbytes = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            channel = (((((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            { let __old = nbytes; let __nv = __old.wrapping_add(ipa_mhi_print_channel_info(channel, (((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((512 as i32)).wrapping_sub(nbytes)))); nbytes = __nv; __nv };
        }
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 374
unsafe extern "C" fn ipa_mhi_debugfs_dump_host_ch_ctx_arr(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut nbytes: i32 = (0 as i32);
    let mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    if (((((*(ipa_mhi_client_ctx)).state) == ((0 as u32)))) || ((((*(ipa_mhi_client_ctx)).state) == ((((1 as i32)) as u32))))) {
        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"Cannot dump host channel context \0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"before IPA MHI was STARTED\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
    }
    if (((*(ipa_mhi_client_ctx)).state) == ((((4 as i32)) as u32))) {
        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"IPA MHI is suspended, cannot dump channel ctx array\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b" from host -PCIe can be in D3 state\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
    }
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"channel contex array - dump from host\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"***** UL channels *******\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            channel = (((((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            if (!((*(channel)).valid)) {
                continue '__kf_loop_1;
            }
            { let __old = nbytes; let __nv = __old.wrapping_add(ipa_mhi_print_host_channel_ctx_info(channel, (((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((512 as i32)).wrapping_sub(nbytes)))); nbytes = __nv; __nv };
        }
    }
    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((((512 as i32)).wrapping_sub(nbytes))) as u64), ((b"\n***** DL channels *******\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            channel = (((((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            if (!((*(channel)).valid)) {
                continue '__kf_loop_2;
            }
            { let __old = nbytes; let __nv = __old.wrapping_add(ipa_mhi_print_host_channel_ctx_info(channel, (((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize))) as *mut u8), (((512 as i32)).wrapping_sub(nbytes)))); nbytes = __nv; __nv };
        }
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 444
unsafe extern "C" fn ipa_mhi_debugfs_init() {
    let mut read_only_mode: u32 = 0 as u32;
    let mut read_write_mode: u32 = 0 as u32;
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_fail: {
        read_only_mode = (((292 as i32)) as u32);
        read_write_mode = (((436 as i32)) as u32);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (450 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (450 as i32));
                }
            }
        }
        dent = debugfs_create_dir(((b"ipa_mhi\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((dent) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to create folder ipa_mhi\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (454 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to create folder ipa_mhi\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (454 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to create folder ipa_mhi\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (454 as i32));
                    }
                }
            }
            return;
        }
        file = debugfs_create_file_full(((b"stats\0".as_ptr()) as *const u8), ((read_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa_mhi_stats_ops))) as *const file_operations));
        if (((!(!(file).is_null()))) || ((((__kforge_is_err(((file) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (461 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (461 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to create file stats\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (461 as i32));
                    }
                }
            }
            break '__lbl_fail;
        }
        debugfs_create_u32(((b"use_ipadma\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (((&raw mut (*(ipa_mhi_client_ctx)).use_ipadma)) as *mut u32));
        file = debugfs_create_file_full(((b"dump_host_channel_ctx_array\0".as_ptr()) as *const u8), ((read_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa_mhi_dump_host_ch_ctx_ops))) as *const file_operations));
        if (((!(!(file).is_null()))) || ((((__kforge_is_err(((file) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to create file dump_host_channel_ctx_arr\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (471 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to create file dump_host_channel_ctx_arr\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (471 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to create file dump_host_channel_ctx_arr\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (471 as i32));
                    }
                }
            }
            break '__lbl_fail;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (475 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_debugfs_init\0".as_ptr()) as *const u8), (475 as i32));
                }
            }
        }
        return;
    } // label: fail
    debugfs_remove(dent);
}

// source line 502
unsafe extern "C" fn ipa_mhi_notify_wakeup() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_wakeup\0".as_ptr()) as *const u8), (504 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_wakeup\0".as_ptr()) as *const u8), (504 as i32));
            }
        }
    }
    if (*(ipa_mhi_client_ctx)).wakeup_notified {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d wakeup already called\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_wakeup\0".as_ptr()) as *const u8), (506 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d wakeup already called\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_wakeup\0".as_ptr()) as *const u8), (506 as i32));
                }
            }
        }
        return;
    }
    queue_work((*(ipa_mhi_client_ctx)).wq, (((&raw mut (ipa_mhi_notify_wakeup_work))) as *mut work_struct));
    (*(ipa_mhi_client_ctx)).wakeup_notified = ((1 as i32)) != 0;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_wakeup\0".as_ptr()) as *const u8), (511 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_wakeup\0".as_ptr()) as *const u8), (511 as i32));
            }
        }
    }
}

// source line 520
unsafe extern "C" fn ipa_mhi_wq_notify_wakeup(mut work: *mut work_struct) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wq_notify_wakeup\0".as_ptr()) as *const u8), (522 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wq_notify_wakeup\0".as_ptr()) as *const u8), (522 as i32));
            }
        }
    }
    (((*(ipa_mhi_client_ctx)).cb_notify).unwrap_unchecked())((*(ipa_mhi_client_ctx)).cb_priv, (((1 as i32)) as u32), (0 as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wq_notify_wakeup\0".as_ptr()) as *const u8), (525 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wq_notify_wakeup\0".as_ptr()) as *const u8), (525 as i32));
            }
        }
    }
}

// source line 534
unsafe extern "C" fn ipa_mhi_wq_notify_ready(mut work: *mut work_struct) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wq_notify_ready\0".as_ptr()) as *const u8), (536 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wq_notify_ready\0".as_ptr()) as *const u8), (536 as i32));
            }
        }
    }
    (((*(ipa_mhi_client_ctx)).cb_notify).unwrap_unchecked())((*(ipa_mhi_client_ctx)).cb_priv, (0 as u32), (0 as u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wq_notify_ready\0".as_ptr()) as *const u8), (539 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wq_notify_ready\0".as_ptr()) as *const u8), (539 as i32));
            }
        }
    }
}

// source line 547
unsafe extern "C" fn ipa_mhi_notify_ready() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_ready\0".as_ptr()) as *const u8), (549 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_ready\0".as_ptr()) as *const u8), (549 as i32));
            }
        }
    }
    queue_work((*(ipa_mhi_client_ctx)).wq, (((&raw mut (ipa_mhi_notify_ready_work))) as *mut work_struct));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_ready\0".as_ptr()) as *const u8), (551 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_notify_ready\0".as_ptr()) as *const u8), (551 as i32));
            }
        }
    }
}

// source line 563
unsafe extern "C" fn ipa_mhi_set_state(mut new_state: u32) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut res: i32 = ((1 as i32)).wrapping_neg();
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Current state: %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (570 as i32), (if (((((*(ipa_mhi_client_ctx)).state) >= ((0 as u32)))) && ((((*(ipa_mhi_client_ctx)).state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset(((*(ipa_mhi_client_ctx)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Current state: %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (570 as i32), (if (((((*(ipa_mhi_client_ctx)).state) >= ((0 as u32)))) && ((((*(ipa_mhi_client_ctx)).state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset(((*(ipa_mhi_client_ctx)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    match (((*(ipa_mhi_client_ctx)).state) as i128) {
        0 => '__kf_sw_1: {
            if ((new_state) == ((((1 as i32)) as u32))) {
                ipa_mhi_notify_ready();
                res = (0 as i32);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((new_state) == ((((1 as i32)) as u32))) {
                res = (0 as i32);
            }
            if ((new_state) == ((((2 as i32)) as u32))) {
                res = (0 as i32);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((new_state) == ((0 as u32))) {
                res = (0 as i32);
            } else {
                if ((new_state) == ((((3 as i32)) as u32))) {
                    res = (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((new_state) == ((((4 as i32)) as u32))) {
                if (*(ipa_mhi_client_ctx)).trigger_wakeup {
                    (*(ipa_mhi_client_ctx)).trigger_wakeup = ((0 as i32)) != 0;
                    ipa_mhi_notify_wakeup();
                }
                res = (0 as i32);
            } else {
                if ((new_state) == ((((2 as i32)) as u32))) {
                    (*(ipa_mhi_client_ctx)).wakeup_notified = ((0 as i32)) != 0;
                    (*(ipa_mhi_client_ctx)).trigger_wakeup = ((0 as i32)) != 0;
                    res = (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((new_state) == ((((5 as i32)) as u32))) {
                res = (0 as i32);
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((new_state) == ((((4 as i32)) as u32))) {
                if (*(ipa_mhi_client_ctx)).trigger_wakeup {
                    (*(ipa_mhi_client_ctx)).trigger_wakeup = ((0 as i32)) != 0;
                    ipa_mhi_notify_wakeup();
                }
                res = (0 as i32);
            } else {
                if ((new_state) == ((((2 as i32)) as u32))) {
                    (*(ipa_mhi_client_ctx)).trigger_wakeup = ((0 as i32)) != 0;
                    (*(ipa_mhi_client_ctx)).wakeup_notified = ((0 as i32)) != 0;
                    res = (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Invalid state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (628 as i32), (*(ipa_mhi_client_ctx)).state) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Invalid state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (628 as i32), (*(ipa_mhi_client_ctx)).state);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Invalid state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (628 as i32), (*(ipa_mhi_client_ctx)).state);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_mhi_client_222();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        },
    }
    if (res) != 0 {
        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Invalid state change to %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (634 as i32), (if ((((new_state) >= ((0 as u32)))) && (((new_state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset((new_state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) })) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Invalid state change to %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (634 as i32), (if ((((new_state) >= ((0 as u32)))) && (((new_state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset((new_state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Invalid state change to %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (634 as i32), (if ((((new_state) >= ((0 as u32)))) && (((new_state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset((new_state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
            }
        }
    } else {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d New state change to %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (637 as i32), (if ((((new_state) >= ((0 as u32)))) && (((new_state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset((new_state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d New state change to %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_set_state\0".as_ptr()) as *const u8), (637 as i32), (if ((((new_state) >= ((0 as u32)))) && (((new_state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset((new_state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
                }
            }
        }
        (*(ipa_mhi_client_ctx)).state = new_state;
    }
    spin_unlock_irqrestore((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock), flags);
    return res;
}

// source line 656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_start(mut params: *mut ipa_mhi_start_params) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut init_params: ipa_mhi_init_engine = core::mem::zeroed::<ipa_mhi_init_engine>();
    '__lbl_fail_pm_activate: {
        '__lbl_fail_pm_activate_modem: {
            '__lbl_fail_init_engine: {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (661 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (661 as i32));
                        }
                    }
                }
                if (!(!(params).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (664 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (664 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (664 as i32));
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(!(ipa_mhi_client_ctx).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (669 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (669 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (669 as i32));
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                res = ipa_mhi_set_state((((2 as i32)) as u32));
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_set_state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (675 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (675 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (675 as i32), res);
                            }
                        }
                    }
                    return res;
                }
                (*(ipa_mhi_client_ctx)).host_ctrl_addr = (*(params)).host_ctrl_addr;
                (*(ipa_mhi_client_ctx)).host_data_addr = (*(params)).host_data_addr;
                (*(ipa_mhi_client_ctx)).channel_context_array_addr = (*(params)).channel_context_array_addr;
                (*(ipa_mhi_client_ctx)).event_context_array_addr = (*(params)).event_context_array_addr;
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d host_ctrl_addr 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (686 as i32), (*(ipa_mhi_client_ctx)).host_ctrl_addr);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d host_ctrl_addr 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (686 as i32), (*(ipa_mhi_client_ctx)).host_ctrl_addr);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d host_data_addr 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (688 as i32), (*(ipa_mhi_client_ctx)).host_data_addr);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d host_data_addr 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (688 as i32), (*(ipa_mhi_client_ctx)).host_data_addr);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d channel_context_array_addr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (690 as i32), (*(ipa_mhi_client_ctx)).channel_context_array_addr);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d channel_context_array_addr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (690 as i32), (*(ipa_mhi_client_ctx)).channel_context_array_addr);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d event_context_array_addr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (692 as i32), (*(ipa_mhi_client_ctx)).event_context_array_addr);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d event_context_array_addr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (692 as i32), (*(ipa_mhi_client_ctx)).event_context_array_addr);
                        }
                    }
                }
                res = ipa_pm_activate_sync((*(ipa_mhi_client_ctx)).pm_hdl);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (696 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (696 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (696 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail_pm_activate;
                }
                res = ipa_pm_activate_sync((*(ipa_mhi_client_ctx)).modem_pm_hdl);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed activate modem client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (701 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed activate modem client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (701 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed activate modem client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (701 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail_pm_activate_modem;
                }
                ((init_params).gsi).first_ch_idx = (*(ipa_mhi_client_ctx)).first_ch_idx;
                ((init_params).uC).first_ch_idx = (*(ipa_mhi_client_ctx)).first_ch_idx;
                ((init_params).uC).first_er_idx = (*(ipa_mhi_client_ctx)).first_er_idx;
                ((init_params).uC).host_ctrl_addr = (*(params)).host_ctrl_addr;
                ((init_params).uC).host_data_addr = (*(params)).host_data_addr;
                ((init_params).uC).mmio_addr = (*(ipa_mhi_client_ctx)).mmio_addr;
                ((init_params).uC).msi = (((&raw mut (*(ipa_mhi_client_ctx)).msi)) as *mut ipa_mhi_msi_info);
                ((init_params).uC).ipa_cached_dl_ul_sync_info = (((&raw mut (ipa_cached_dl_ul_sync_info))) as *mut IpaHwMhiDlUlSyncCmdData_t);
                res = ipa3_mhi_init_engine((((&raw mut (init_params))) as *mut ipa_mhi_init_engine));
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d IPA core failed to start MHI %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (722 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d IPA core failed to start MHI %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (722 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d IPA core failed to start MHI %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (722 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail_init_engine;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (726 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start\0".as_ptr()) as *const u8), (726 as i32));
                        }
                    }
                }
                return (0 as i32);
            } // label: fail_init_engine
            ipa_pm_deactivate_sync((*(ipa_mhi_client_ctx)).modem_pm_hdl);
        } // label: fail_pm_activate_modem
        ipa_pm_deactivate_sync((*(ipa_mhi_client_ctx)).pm_hdl);
    } // label: fail_pm_activate
    ipa_mhi_set_state((0 as u32));
    return res;
    0 as i32
}

// source line 747
unsafe extern "C" fn ipa_mhi_get_channel_context(mut client: u32, mut channel_id: u8) -> *mut ipa_mhi_channel_ctx {
    let mut ch_idx: i32 = 0 as i32;
    let mut channels: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    let mut max_channels: i32 = 0 as i32;
    if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
        channels = (((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx);
        max_channels = (2 as i32);
    } else {
        channels = (((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx);
        max_channels = (4 as i32);
    }
    {
        ch_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_idx; let __nv = (__old).wrapping_add(1); ch_idx = __nv; __old }; }
            if !(((ch_idx) < (max_channels))) { break '__kf_loop_1; }
            if (((((((*(channels).wrapping_offset((ch_idx) as isize))).valid) as i32)) != 0) && (((((((*(channels).wrapping_offset((ch_idx) as isize))).id) as i32)) == (((channel_id) as i32))))) {
                return ((((channels).wrapping_offset((ch_idx) as isize))) as *mut ipa_mhi_channel_ctx);
            }
        }
    }
    {
        ch_idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ch_idx; let __nv = (__old).wrapping_add(1); ch_idx = __nv; __old }; }
            if !(((ch_idx) < (max_channels))) { break '__kf_loop_2; }
            if (!(((*(channels).wrapping_offset((ch_idx) as isize))).valid)) {
                break '__kf_loop_2;
            }
        }
    }
    if ((ch_idx) == (max_channels)) {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d no more channels available\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_get_channel_context\0".as_ptr()) as *const u8), (776 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d no more channels available\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_get_channel_context\0".as_ptr()) as *const u8), (776 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d no more channels available\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_get_channel_context\0".as_ptr()) as *const u8), (776 as i32));
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    }
    ((*(channels).wrapping_offset((ch_idx) as isize))).valid = ((1 as i32)) != 0;
    ((*(channels).wrapping_offset((ch_idx) as isize))).id = channel_id;
    ((*(channels).wrapping_offset((ch_idx) as isize))).index = (({ let __lp = ((&raw mut (*(ipa_mhi_client_ctx)).total_channels)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as u8);
    ((*(channels).wrapping_offset((ch_idx) as isize))).client = client;
    ((*(channels).wrapping_offset((ch_idx) as isize))).state = (((255 as i32)) as u32);
    return ((((channels).wrapping_offset((ch_idx) as isize))) as *mut ipa_mhi_channel_ctx);
}

// source line 797
unsafe extern "C" fn ipa_mhi_get_channel_context_by_clnt_hdl(mut clnt_hdl: u32) -> *mut ipa_mhi_channel_ctx {
    let mut ch_idx: i32 = 0 as i32;
    {
        ch_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_idx; let __nv = (__old).wrapping_add(1); ch_idx = __nv; __old }; }
            if !(((ch_idx) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((ch_idx) as isize))).valid) as i32)) != 0) && (((((ipa_get_ep_mapping(((*((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((ch_idx) as isize))).client)) as u32)) == (clnt_hdl)))) {
                return (((((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((ch_idx) as isize))) as *mut ipa_mhi_channel_ctx);
            }
        }
    }
    {
        ch_idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ch_idx; let __nv = (__old).wrapping_add(1); ch_idx = __nv; __old }; }
            if !(((ch_idx) < ((4 as i32)))) { break '__kf_loop_2; }
            if (((((((*((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((ch_idx) as isize))).valid) as i32)) != 0) && (((((ipa_get_ep_mapping(((*((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((ch_idx) as isize))).client)) as u32)) == (clnt_hdl)))) {
                return (((((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((ch_idx) as isize))) as *mut ipa_mhi_channel_ctx);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
}

// source line 821
unsafe extern "C" fn ipa_mhi_dump_ch_ctx(mut channel: *mut ipa_mhi_channel_ctx) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ch_id %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (823 as i32), (((*(channel)).id) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ch_id %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (823 as i32), (((*(channel)).id) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d chstate 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (824 as i32), ((core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).chstate)) as *const u8)) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d chstate 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (824 as i32), ((core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).chstate)) as *const u8)) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d brstmode 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (825 as i32), ((ipa_mhi_ch_ctx::__bf_get_brstmode((((&raw mut (*(channel)).ch_ctx_host)) as *const ipa_mhi_ch_ctx))) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d brstmode 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (825 as i32), ((ipa_mhi_ch_ctx::__bf_get_brstmode((((&raw mut (*(channel)).ch_ctx_host)) as *const ipa_mhi_ch_ctx))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d pollcfg 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (826 as i32), ((ipa_mhi_ch_ctx::__bf_get_pollcfg((((&raw mut (*(channel)).ch_ctx_host)) as *const ipa_mhi_ch_ctx))) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d pollcfg 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (826 as i32), ((ipa_mhi_ch_ctx::__bf_get_pollcfg((((&raw mut (*(channel)).ch_ctx_host)) as *const ipa_mhi_ch_ctx))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d chtype 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (827 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).chtype)) as *const u32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d chtype 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (827 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).chtype)) as *const u32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d erindex 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (828 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).erindex)) as *const u32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d erindex 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (828 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).erindex)) as *const u32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d rbase 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (829 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).rbase)) as *const u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d rbase 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (829 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).rbase)) as *const u64));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d rlen 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (830 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).rlen)) as *const u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d rlen 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (830 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).rlen)) as *const u64));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d rp 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (831 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).rp)) as *const u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d rp 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (831 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).rp)) as *const u64));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d wp 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (832 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).wp)) as *const u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d wp 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ch_ctx\0".as_ptr()) as *const u8), (832 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).wp)) as *const u64));
            }
        }
    }
}

// source line 835
unsafe extern "C" fn ipa_mhi_dump_ev_ctx(mut channel: *mut ipa_mhi_channel_ctx) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ch_id %d event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (838 as i32), (((*(channel)).id) as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).erindex)) as *const u32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ch_id %d event id %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (838 as i32), (((*(channel)).id) as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).erindex)) as *const u32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d intmodc 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (840 as i32), ((ipa_mhi_ev_ctx::__bf_get_intmodc((((&raw mut (*(channel)).ev_ctx_host)) as *const ipa_mhi_ev_ctx))) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d intmodc 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (840 as i32), ((ipa_mhi_ev_ctx::__bf_get_intmodc((((&raw mut (*(channel)).ev_ctx_host)) as *const ipa_mhi_ev_ctx))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d intmodt 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (841 as i32), ((ipa_mhi_ev_ctx::__bf_get_intmodt((((&raw mut (*(channel)).ev_ctx_host)) as *const ipa_mhi_ev_ctx))) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d intmodt 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (841 as i32), ((ipa_mhi_ev_ctx::__bf_get_intmodt((((&raw mut (*(channel)).ev_ctx_host)) as *const ipa_mhi_ev_ctx))) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ertype 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (842 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).ertype)) as *const u32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ertype 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (842 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).ertype)) as *const u32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d msivec 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (843 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).msivec)) as *const u32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d msivec 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (843 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).msivec)) as *const u32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d rbase 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (844 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).rbase)) as *const u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d rbase 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (844 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).rbase)) as *const u64));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d rlen 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (845 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).rlen)) as *const u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d rlen 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (845 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).rlen)) as *const u64));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d rp 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (846 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).rp)) as *const u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d rp 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (846 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).rp)) as *const u64));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d wp 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (847 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).wp)) as *const u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d wp 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_dump_ev_ctx\0".as_ptr()) as *const u8), (847 as i32), core::ptr::read_unaligned(((&raw mut ((*(channel)).ev_ctx_host).wp)) as *const u64));
            }
        }
    }
}

// source line 850
unsafe extern "C" fn ipa_mhi_read_ch_ctx(mut channel: *mut ipa_mhi_channel_ctx) -> i32 {
    let mut res: i32 = ipa_mhi_read_write_host((((1 as i32)) as u32), (((((&raw mut (*(channel)).ch_ctx_host)) as *mut ipa_mhi_ch_ctx)) as *mut core::ffi::c_void), (*(channel)).channel_context_addr, (((44u64)) as i32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_ch_ctx\0".as_ptr()) as *const u8), (858 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_ch_ctx\0".as_ptr()) as *const u8), (858 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_ch_ctx\0".as_ptr()) as *const u8), (858 as i32), res);
                }
            }
        }
        return res;
    }
    ipa_mhi_dump_ch_ctx(channel);
    (*(channel)).event_context_addr = (((*(ipa_mhi_client_ctx)).event_context_array_addr).wrapping_add(((((core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).erindex)) as *const u32)) as u64)).wrapping_mul((44u64)))));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ch %d event_context_addr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_ch_ctx\0".as_ptr()) as *const u8), (868 as i32), (((*(channel)).id) as i32), (*(channel)).event_context_addr);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ch %d event_context_addr 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_ch_ctx\0".as_ptr()) as *const u8), (868 as i32), (((*(channel)).id) as i32), (*(channel)).event_context_addr);
            }
        }
    }
    res = ipa_mhi_read_write_host((((1 as i32)) as u32), (((((&raw mut (*(channel)).ev_ctx_host)) as *mut ipa_mhi_ev_ctx)) as *mut core::ffi::c_void), (*(channel)).event_context_addr, (((44u64)) as i32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_ch_ctx\0".as_ptr()) as *const u8), (874 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_ch_ctx\0".as_ptr()) as *const u8), (874 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_read_ch_ctx\0".as_ptr()) as *const u8), (874 as i32), res);
                }
            }
        }
        return res;
    }
    ipa_mhi_dump_ev_ctx(channel);
    return (0 as i32);
}

// source line 883
unsafe extern "C" fn ipa_mhi_gsi_ev_err_cb(mut notify: *mut gsi_evt_err_notify) {
    let mut channel: *mut ipa_mhi_channel_ctx = (((*(notify)).user_data) as *mut ipa_mhi_channel_ctx);
    {
        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d channel id=%d client=%d state=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (888 as i32), (((*(channel)).id) as i32), (*(channel)).client, (*(channel)).state) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d channel id=%d client=%d state=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (888 as i32), (((*(channel)).id) as i32), (*(channel)).client, (*(channel)).state);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d channel id=%d client=%d state=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (888 as i32), (((*(channel)).id) as i32), (*(channel)).client, (*(channel)).state);
            }
        }
    }
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (891 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (891 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (891 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (894 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (894 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (894 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (897 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (897 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (897 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (900 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (900 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (900 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (903 as i32), (*(notify)).evt_id) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (903 as i32), (*(notify)).evt_id);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (903 as i32), (*(notify)).evt_id);
                    }
                }
            }
        },
    }
    {
        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d err_desc=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (905 as i32), (((*(notify)).err_desc) as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d err_desc=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (905 as i32), (((*(notify)).err_desc) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d err_desc=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ev_err_cb\0".as_ptr()) as *const u8), (905 as i32), (((*(notify)).err_desc) as i32));
            }
        }
    }
    ipa_assert();
}

// source line 909
unsafe extern "C" fn ipa_mhi_gsi_ch_err_cb(mut notify: *mut gsi_chan_err_notify) {
    let mut channel: *mut ipa_mhi_channel_ctx = (((*(notify)).chan_user_data) as *mut ipa_mhi_channel_ctx);
    {
        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d channel id=%d client=%d state=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (914 as i32), (((*(channel)).id) as i32), (*(channel)).client, (*(channel)).state) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d channel id=%d client=%d state=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (914 as i32), (((*(channel)).id) as i32), (*(channel)).client, (*(channel)).state);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d channel id=%d client=%d state=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (914 as i32), (((*(channel)).id) as i32), (*(channel)).client, (*(channel)).state);
            }
        }
    }
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (917 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (917 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (917 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (920 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (920 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (920 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (923 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (923 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (923 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (926 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (926 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (926 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (929 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (929 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (929 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Received GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (932 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (932 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Received GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (932 as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (935 as i32), (*(notify)).evt_id) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (935 as i32), (*(notify)).evt_id);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (935 as i32), (*(notify)).evt_id);
                    }
                }
            }
        },
    }
    {
        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d err_desc=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (937 as i32), (((*(notify)).err_desc) as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d err_desc=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (937 as i32), (((*(notify)).err_desc) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d err_desc=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_ch_err_cb\0".as_ptr()) as *const u8), (937 as i32), (((*(notify)).err_desc) as i32));
            }
        }
    }
    ipa_assert();
}

// source line 942
unsafe extern "C" fn ipa_mhi_gsi_channel_empty(mut channel: *mut ipa_mhi_channel_ctx) -> bool {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_channel_empty\0".as_ptr()) as *const u8), (944 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_channel_empty\0".as_ptr()) as *const u8), (944 as i32));
            }
        }
    }
    if (!((*(channel)).stop_in_proc)) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Channel is not in STOP_IN_PROC\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_channel_empty\0".as_ptr()) as *const u8), (947 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Channel is not in STOP_IN_PROC\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_gsi_channel_empty\0".as_ptr()) as *const u8), (947 as i32));
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    if ipa3_mhi_stop_gsi_channel((*(channel)).client) {
        (*(channel)).stop_in_proc = ((0 as i32)) != 0;
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 969
unsafe extern "C" fn ipa_mhi_wait_for_ul_empty_timeout(mut msecs: u32) -> bool {
    let mut jiffies_timeout: u64 = msecs_to_jiffies(msecs);
    let mut jiffies_start: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    let mut empty: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wait_for_ul_empty_timeout\0".as_ptr()) as *const u8), (976 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wait_for_ul_empty_timeout\0".as_ptr()) as *const u8), (976 as i32));
            }
        }
    }
    '__kf_loop_1: while (!(empty)) {
        empty = ((1 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                if (!(((*((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))).valid)) {
                    continue '__kf_loop_2;
                }
                { let __old = empty; let __nv = (__old & ((((ipa_mhi_gsi_channel_empty((((((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx))) as i32)) != 0)); empty = __nv; __nv };
            }
        }
        if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((jiffies_start).wrapping_add(jiffies_timeout))).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64))))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d finished waiting for UL empty\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wait_for_ul_empty_timeout\0".as_ptr()) as *const u8), (987 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d finished waiting for UL empty\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wait_for_ul_empty_timeout\0".as_ptr()) as *const u8), (987 as i32));
                    }
                }
            }
            break '__kf_loop_1;
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d IPA UL is %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wait_for_ul_empty_timeout\0".as_ptr()) as *const u8), (996 as i32), (if (((empty) as i32)) != 0 { ((b"empty\0".as_ptr()) as *mut u8) } else { ((b"not empty\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d IPA UL is %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wait_for_ul_empty_timeout\0".as_ptr()) as *const u8), (996 as i32), (if (((empty) as i32)) != 0 { ((b"empty\0".as_ptr()) as *mut u8) } else { ((b"not empty\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wait_for_ul_empty_timeout\0".as_ptr()) as *const u8), (998 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_wait_for_ul_empty_timeout\0".as_ptr()) as *const u8), (998 as i32));
            }
        }
    }
    return empty;
}

// source line 1002
unsafe extern "C" fn ipa_mhi_enable_force_clear(mut request_id: u32, mut throttle_source: bool) -> i32 {
    let mut req: ipa_enable_force_clear_datapath_req_msg_v01 = core::mem::zeroed::<ipa_enable_force_clear_datapath_req_msg_v01>();
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut source_pipe_bitmask: u32 = (0 as u32);
    let mut source_pipe_reg_idx: u32 = (0 as u32);
    let mut client: u32 = 0 as u32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1011 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1011 as i32));
            }
        }
    }
    memset((((((&raw mut (req))) as *mut ipa_enable_force_clear_datapath_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (28u64));
    (req).request_id = request_id;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))).valid)) {
                continue '__kf_loop_1;
            }
            client = ((*((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))).client;
            source_pipe_bitmask = ipahal_get_ep_bit(client);
            source_pipe_reg_idx = ipahal_get_ep_reg_idx(client);
            if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
                { let mut __ret_warn_on: i32 = (((!((!((source_pipe_reg_idx) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_mhi_client_223();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                { let __lp = ((&raw mut (req).source_pipe_bitmask)) as *mut u32; let __old = *__lp; let __nv = (__old | (source_pipe_bitmask)); *__lp = __nv; __nv };
            } else {
                (req).source_pipe_bitmask_ext_valid = (((1 as i32)) as u8);
                { let __lp = ((((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset((source_pipe_reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (source_pipe_bitmask)); *__lp = __nv; __nv };
            }
        }
    }
    if throttle_source {
        (req).throttle_source_valid = (((1 as i32)) as u8);
        (req).throttle_source = (((1 as i32)) as u8);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d req_id=0x%x src_pipe_btmk=0x%x,0x%x,0x%x,0x%x throt_src=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1039 as i32), (req).request_id, (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (((req).throttle_source) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d req_id=0x%x src_pipe_btmk=0x%x,0x%x,0x%x,0x%x throt_src=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1039 as i32), (req).request_id, (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (((req).throttle_source) as i32));
            }
        }
    }
    res = ipa3_qmi_enable_force_clear_datapath_send((((&raw mut (req))) as *mut ipa_enable_force_clear_datapath_req_msg_v01));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_qmi_enable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1044 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_qmi_enable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1044 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_qmi_enable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1044 as i32), res);
                }
            }
        }
        return res;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1048 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_enable_force_clear\0".as_ptr()) as *const u8), (1048 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1052
unsafe extern "C" fn ipa_mhi_disable_force_clear(mut request_id: u32) -> i32 {
    let mut req: ipa_disable_force_clear_datapath_req_msg_v01 = core::mem::zeroed::<ipa_disable_force_clear_datapath_req_msg_v01>();
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1057 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1057 as i32));
            }
        }
    }
    memset((((((&raw mut (req))) as *mut ipa_disable_force_clear_datapath_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (req).request_id = request_id;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d req_id=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1060 as i32), (req).request_id);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d req_id=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1060 as i32), (req).request_id);
            }
        }
    }
    res = ipa3_qmi_disable_force_clear_datapath_send((((&raw mut (req))) as *mut ipa_disable_force_clear_datapath_req_msg_v01));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa3_qmi_disable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1065 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa3_qmi_disable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1065 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa3_qmi_disable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1065 as i32), res);
                }
            }
        }
        return res;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1069 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disable_force_clear\0".as_ptr()) as *const u8), (1069 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1073
unsafe extern "C" fn ipa_mhi_suspend_gsi_channel(mut channel: *mut ipa_mhi_channel_ctx) -> i32 {
    let mut clnt_hdl: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1078 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1078 as i32));
            }
        }
    }
    clnt_hdl = ipa_get_ep_mapping((*(channel)).client);
    if ((clnt_hdl) < ((0 as i32))) {
        return ((14 as i32)).wrapping_neg();
    }
    res = ipa_stop_gsi_channel(((clnt_hdl) as u32));
    if ((((((res) != ((0 as i32)))) && (((res) != (((12 as i32)).wrapping_neg()))))) && (((res) != (((11 as i32)).wrapping_neg())))) {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d GSI stop channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1086 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d GSI stop channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1086 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d GSI stop channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1086 as i32), res);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (res) != 0 {
        (*(channel)).stop_in_proc = ((1 as i32)) != 0;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d GSI channel is %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1095 as i32), (if ((((*(channel)).stop_in_proc) as i32)) != 0 { ((b"STOP_IN_PROC\0".as_ptr()) as *mut u8) } else { ((b"STOP\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d GSI channel is %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1095 as i32), (if ((((*(channel)).stop_in_proc) as i32)) != 0 { ((b"STOP_IN_PROC\0".as_ptr()) as *mut u8) } else { ((b"STOP\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1097 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_gsi_channel\0".as_ptr()) as *const u8), (1097 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1101
unsafe extern "C" fn ipa_mhi_reset_ul_channel(mut channel: *mut ipa_mhi_channel_ctx) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut empty: bool = false;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1106 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1106 as i32));
            }
        }
    }
    res = ipa_mhi_suspend_gsi_channel(channel);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_suspend_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1111 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1111 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1111 as i32), res);
                }
            }
        }
        return res;
    }
    empty = ipa_mhi_wait_for_ul_empty_timeout((((10 as i32)) as u32));
    if (!(empty)) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d not empty\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1118 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d not empty\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1118 as i32));
                }
            }
        }
        res = ipa_mhi_enable_force_clear((*(ipa_mhi_client_ctx)).qmi_req_id, ((0 as i32)) != 0);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_enable_force_clear failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1123 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_enable_force_clear failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1123 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_enable_force_clear failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1123 as i32), res);
                    }
                }
            }
            ipa_assert();
            return res;
        }
        empty = ipa_mhi_wait_for_ul_empty_timeout((((10 as i32)) as u32));
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d empty=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1130 as i32), ((empty) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d empty=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1130 as i32), ((empty) as i32));
                }
            }
        }
        res = ipa_mhi_disable_force_clear((*(ipa_mhi_client_ctx)).qmi_req_id);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_disable_force_clear failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1136 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_disable_force_clear failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1136 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_disable_force_clear failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1136 as i32), res);
                    }
                }
            }
            ipa_assert();
            return res;
        }
        { let __lp = ((&raw mut (*(ipa_mhi_client_ctx)).qmi_req_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    res = ipa3_mhi_reset_channel_internal((*(channel)).client);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_reset_ul_channel_internal failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1146 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_reset_ul_channel_internal failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1146 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_reset_ul_channel_internal failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1146 as i32), res);
                }
            }
        }
        return res;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1150 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_ul_channel\0".as_ptr()) as *const u8), (1150 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1155
unsafe extern "C" fn ipa_mhi_reset_dl_channel(mut channel: *mut ipa_mhi_channel_ctx) -> i32 {
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1159 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1159 as i32));
            }
        }
    }
    res = ipa_mhi_suspend_gsi_channel(channel);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_suspend_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1163 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1163 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1163 as i32), res);
                }
            }
        }
        return res;
    }
    res = ipa3_mhi_reset_channel_internal((*(channel)).client);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_reset_ul_channel_internal failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1171 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_reset_ul_channel_internal failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1171 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_reset_ul_channel_internal failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1171 as i32), res);
                }
            }
        }
        return res;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1175 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_dl_channel\0".as_ptr()) as *const u8), (1175 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1179
unsafe extern "C" fn ipa_mhi_reset_channel(mut channel: *mut ipa_mhi_channel_ctx, mut update_state: bool) -> i32 {
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1184 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1184 as i32));
            }
        }
    }
    if (((((*(channel)).client) < ((((134 as i32)) as u32)))) && ((((((*(channel)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
        res = ipa_mhi_reset_ul_channel(channel);
    } else {
        res = ipa_mhi_reset_dl_channel(channel);
    }
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to reset channel error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1190 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to reset channel error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1190 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to reset channel error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1190 as i32), res);
                }
            }
        }
        return res;
    }
    (*(channel)).state = (0 as u32);
    if update_state {
        res = ipa_mhi_read_write_host((0 as u32), (((((&raw mut (*(channel)).state)) as *mut u32)) as *mut core::ffi::c_void), (*(channel)).channel_context_addr, (((1u64)) as i32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1202 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1202 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1202 as i32), res);
                    }
                }
            }
            return res;
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1207 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_reset_channel\0".as_ptr()) as *const u8), (1207 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1211
unsafe extern "C" fn ipa3_mhi_get_client_by_chid(mut chid: u32) -> u32 {
    let mut client: u32 = 0 as u32;
    match ((chid) as i128) {
        102 => '__kf_sw_1: {
            client = (((81 as i32)) as u32);
            break '__kf_sw_1;
        },
        103 => '__kf_sw_1: {
            client = (((107 as i32)) as u32);
            break '__kf_sw_1;
        },
        100 => '__kf_sw_1: {
            client = (((42 as i32)) as u32);
            break '__kf_sw_1;
        },
        101 => '__kf_sw_1: {
            client = (((43 as i32)) as u32);
            break '__kf_sw_1;
        },
        105 => '__kf_sw_1: {
            if (((!((*(ipa3_ctx)).ipa_config_is_auto))) && ((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))))) {
                client = (((110 as i32)) as u32);
            } else {
                client = (((112 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        106 => '__kf_sw_1: {
            if (((!((*(ipa3_ctx)).ipa_config_is_auto))) && ((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))))) {
                client = (((111 as i32)) as u32);
            } else {
                client = (((113 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        109 => '__kf_sw_1: {
            client = (((110 as i32)) as u32);
            break '__kf_sw_1;
        },
        110 => '__kf_sw_1: {
            client = (((111 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Invalid channel = 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_get_client_by_chid\0".as_ptr()) as *const u8), (1251 as i32), chid) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Invalid channel = 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_get_client_by_chid\0".as_ptr()) as *const u8), (1251 as i32), chid);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Invalid channel = 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_get_client_by_chid\0".as_ptr()) as *const u8), (1251 as i32), chid);
                    }
                }
            }
            client = (((134 as i32)) as u32);
        },
    }
    return client;
}

// source line 1270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_connect_pipe(mut r#in: *mut ipa_mhi_connect_params, mut clnt_hdl: *mut u32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    let mut internal: ipa_mhi_connect_params_internal = core::mem::zeroed::<ipa_mhi_connect_params_internal>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__3: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail_start_channel: {
        '__lbl_fail_connect_pipe: {
            channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1277 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1277 as i32));
                    }
                }
            }
            if (((!(!(r#in).is_null()))) || ((!(!(clnt_hdl).is_null())))) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1280 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1280 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1280 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d channel=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1284 as i32), (((*(r#in)).channel_id) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d channel=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1284 as i32), (((*(r#in)).channel_id) as i32));
                    }
                }
            }
            ((*(r#in)).sys).client = ipa3_mhi_get_client_by_chid((((*(r#in)).channel_id) as u32));
            if ((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d bad param client:%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1288 as i32), ((*(r#in)).sys).client) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d bad param client:%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1288 as i32), ((*(r#in)).sys).client);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d bad param client:%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1288 as i32), ((*(r#in)).sys).client);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!(((((((((((((((((((((*(r#in)).sys).client) == ((((43 as i32)) as u32)))) || (((((*(r#in)).sys).client) == ((((42 as i32)) as u32)))))) || (((((*(r#in)).sys).client) == ((((112 as i32)) as u32)))))) || (((((*(r#in)).sys).client) == ((((113 as i32)) as u32)))))) || (((((*(r#in)).sys).client) == ((((81 as i32)) as u32)))))) || (((((*(r#in)).sys).client) == ((((111 as i32)) as u32)))))) || (((((*(r#in)).sys).client) == ((((110 as i32)) as u32)))))) || (((((*(r#in)).sys).client) == ((((107 as i32)) as u32)))))) || (((((*(r#in)).sys).client) == ((((101 as i32)) as u32))))))) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Invalid MHI client, client: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1294 as i32), ((*(r#in)).sys).client) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Invalid MHI client, client: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1294 as i32), ((*(r#in)).sys).client);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Invalid MHI client, client: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1294 as i32), ((*(r#in)).sys).client);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if (((!(!(ipa_mhi_client_ctx).is_null()))) || ((((*(ipa_mhi_client_ctx)).state) != ((((2 as i32)) as u32))))) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d IPA MHI was not started\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1301 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d IPA MHI was not started\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1301 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d IPA MHI was not started\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1301 as i32));
                        }
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock), flags);
                return ((22 as i32)).wrapping_neg();
            }
            spin_unlock_irqrestore((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock), flags);
            channel = ipa_mhi_get_channel_context(((*(r#in)).sys).client, (*(r#in)).channel_id);
            if (!(!(channel).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_get_channel_context failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1309 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_get_channel_context failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1309 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_get_channel_context failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1309 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (((((*(channel)).state) != ((((255 as i32)) as u32)))) && ((((*(channel)).state) != ((0 as u32))))) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Invalid channel state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1315 as i32), (*(channel)).state) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Invalid channel state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1315 as i32), (*(channel)).state);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Invalid channel state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1315 as i32), (*(channel)).state);
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            (*(channel)).channel_context_addr = (((*(ipa_mhi_client_ctx)).channel_context_array_addr).wrapping_add((((((*(channel)).id) as u64)).wrapping_mul((44u64)))));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d client %d channelIndex %d channelID %d, state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1326 as i32), (*(channel)).client, (((*(channel)).index) as i32), (((*(channel)).id) as i32), (*(channel)).state);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d client %d channelIndex %d channelID %d, state %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1326 as i32), (*(channel)).client, (((*(channel)).index) as i32), (((*(channel)).id) as i32), (*(channel)).state);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d channel_context_addr 0x%llx cached_gsi_evt_ring_hdl %lu\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1329 as i32), (*(channel)).channel_context_addr, (*(channel)).cached_gsi_evt_ring_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d channel_context_addr 0x%llx cached_gsi_evt_ring_hdl %lu\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1329 as i32), (*(channel)).channel_context_addr, (*(channel)).cached_gsi_evt_ring_hdl);
                    }
                }
            }
            {
                (log_info).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (1331 as i32);
                (log_info).r#type = (0 as u32);
                (log_info).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            mutex_lock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d reading ch/ev context from host\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1335 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d reading ch/ev context from host\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1335 as i32));
                    }
                }
            }
            res = ipa_mhi_read_ch_ctx(channel);
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_ch_ctx failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1338 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_ch_ctx failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1338 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_ch_ctx failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1338 as i32), res);
                        }
                    }
                }
                break '__lbl_fail_start_channel;
            }
            (internal).channel_id = (*(r#in)).channel_id;
            (internal).sys = (((&raw mut (*(r#in)).sys)) as *mut ipa_sys_connect_params);
            (((internal).start).gsi).state = (*(channel)).state;
            (((internal).start).gsi).msi = (((&raw mut (*(ipa_mhi_client_ctx)).msi)) as *mut ipa_mhi_msi_info);
            (((internal).start).gsi).ev_ctx_host = (((&raw mut (*(channel)).ev_ctx_host)) as *mut ipa_mhi_ev_ctx);
            (((internal).start).gsi).event_context_addr = (*(channel)).event_context_addr;
            (((internal).start).gsi).ch_ctx_host = (((&raw mut (*(channel)).ch_ctx_host)) as *mut ipa_mhi_ch_ctx);
            (((internal).start).gsi).channel_context_addr = (*(channel)).channel_context_addr;
            (((internal).start).gsi).ch_err_cb = Some(ipa_mhi_gsi_ch_err_cb);
            (((internal).start).gsi).channel = ((channel) as *mut core::ffi::c_void);
            (((internal).start).gsi).ev_err_cb = Some(ipa_mhi_gsi_ev_err_cb);
            (((internal).start).gsi).assert_bit40 = (*(ipa_mhi_client_ctx)).assert_bit40;
            (((internal).start).gsi).mhi = (((&raw mut ((*(channel)).ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch);
            (((internal).start).gsi).cached_gsi_evt_ring_hdl = (((&raw mut (*(channel)).cached_gsi_evt_ring_hdl)) as *mut u64);
            (((internal).start).gsi).evchid = (*(channel)).index;
            res = ipa3_connect_mhi_pipe((((&raw mut (internal))) as *mut ipa_mhi_connect_params_internal), clnt_hdl);
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_connect_mhi_pipe failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1364 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_connect_mhi_pipe failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1364 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_connect_mhi_pipe failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1364 as i32), res);
                        }
                    }
                }
                break '__lbl_fail_connect_pipe;
            }
            (*(channel)).state = (((2 as i32)) as u32);
            (*(channel)).brstmode_enabled = (gsi_mhi_channel_scratch::__bf_get_burst_mode_enabled((((&raw mut ((*(channel)).ch_scratch).mhi)) as *const gsi_mhi_channel_scratch))) != 0;
            res = ipa_mhi_read_write_host((0 as u32), (((((&raw mut (*(channel)).state)) as *mut u32)) as *mut core::ffi::c_void), (*(channel)).channel_context_addr, (((1u64)) as i32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1376 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1376 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1376 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
                {
                    (log_info__1).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
                    (log_info__1).line = (1378 as i32);
                    (log_info__1).r#type = (0 as u32);
                    (log_info__1).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
                    ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                }
                return res;
            }
            if ((((*(r#in)).sys).client) == ((((110 as i32)) as u32))) {
                ipa3_update_mhi_ctrl_state((((2 as i32)) as u8), ((1 as i32)) != 0);
            } else {
                if ((((*(r#in)).sys).client) == ((((111 as i32)) as u32))) {
                    ipa3_update_mhi_ctrl_state((((4 as i32)) as u8), ((1 as i32)) != 0);
                }
            }
            mutex_unlock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
            if (!(((*(r#in)).sys).keep_ipa_awake)) {
                (log_info__2).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
                (log_info__2).line = (1391 as i32);
                (log_info__2).r#type = (0 as u32);
                (log_info__2).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
                ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1393 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_connect_pipe\0".as_ptr()) as *const u8), (1393 as i32));
                    }
                }
            }
            return (0 as i32);
        } // label: fail_connect_pipe
        ipa_mhi_reset_channel(channel, ((1 as i32)) != 0);
    } // label: fail_start_channel
    mutex_unlock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
    {
        (log_info__3).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
        (log_info__3).line = (1400 as i32);
        (log_info__3).r#type = (0 as u32);
        (log_info__3).id_string = (if ((((((*(r#in)).sys).client) < ((0 as u32)))) || (((((*(r#in)).sys).client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((((*(r#in)).sys).client) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__3))) as *mut ipa_active_client_logging_info));
    }
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_disconnect_pipe(mut clnt_hdl: u32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut client: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    static mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    '__lbl_fail_reset_channel: {
        '__lbl_fail_disconnect_pipe: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1425 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1425 as i32));
                    }
                }
            }
            if (!(!(ipa_mhi_client_ctx).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d IPA MHI was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1428 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d IPA MHI was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1428 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d IPA MHI was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1428 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            client = ipa3_get_client_mapping(((clnt_hdl) as i32));
            if (!(((((((((((((((((((client) == ((((43 as i32)) as u32)))) || (((client) == ((((42 as i32)) as u32)))))) || (((client) == ((((112 as i32)) as u32)))))) || (((client) == ((((113 as i32)) as u32)))))) || (((client) == ((((81 as i32)) as u32)))))) || (((client) == ((((111 as i32)) as u32)))))) || (((client) == ((((110 as i32)) as u32)))))) || (((client) == ((((107 as i32)) as u32)))))) || (((client) == ((((101 as i32)) as u32))))))) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d invalid IPA MHI client, client: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1435 as i32), client) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d invalid IPA MHI client, client: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1435 as i32), client);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d invalid IPA MHI client, client: %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1435 as i32), client);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            channel = ipa_mhi_get_channel_context_by_clnt_hdl(clnt_hdl);
            if (!(!(channel).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d invalid clnt index\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1441 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d invalid clnt index\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1441 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d invalid clnt index\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1441 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if ((client) == ((((110 as i32)) as u32))) {
                ipa3_update_mhi_ctrl_state((((2 as i32)) as u8), ((0 as i32)) != 0);
            } else {
                if ((client) == ((((111 as i32)) as u32))) {
                    ipa3_update_mhi_ctrl_state((((4 as i32)) as u8), ((0 as i32)) != 0);
                }
            }
            {
                (log_info).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (1449 as i32);
                (log_info).r#type = (0 as u32);
                (log_info).id_string = (if ((((client) < ((0 as u32)))) || (((client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client) as isize)) });
                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            res = ipa_mhi_reset_channel(channel, ((0 as i32)) != 0);
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_reset_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1453 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_reset_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1453 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_reset_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1453 as i32), res);
                        }
                    }
                }
                break '__lbl_fail_reset_channel;
            }
            mutex_lock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
            res = ipa3_disconnect_mhi_pipe(clnt_hdl);
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d IPA core driver failed to disconnect the pipe hdl %d, res %d\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1462 as i32), clnt_hdl, res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d IPA core driver failed to disconnect the pipe hdl %d, res %d\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1462 as i32), clnt_hdl, res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d IPA core driver failed to disconnect the pipe hdl %d, res %d\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1462 as i32), clnt_hdl, res);
                        }
                    }
                }
                break '__lbl_fail_disconnect_pipe;
            }
            mutex_unlock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
            {
                (log_info__1).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
                (log_info__1).line = (1467 as i32);
                (log_info__1).r#type = (0 as u32);
                (log_info__1).id_string = (if ((((client) < ((0 as u32)))) || (((client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client) as isize)) });
                ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1469 as i32), clnt_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1469 as i32), clnt_hdl);
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1470 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_disconnect_pipe\0".as_ptr()) as *const u8), (1470 as i32));
                    }
                }
            }
            return (0 as i32);
        } // label: fail_disconnect_pipe
        mutex_unlock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
    } // label: fail_reset_channel
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1475 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((client) < ((0 as u32)))) || (((client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

// source line 1480
unsafe extern "C" fn ipa_mhi_suspend_channels(mut channels: *mut ipa_mhi_channel_ctx, mut max_channels: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1486 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1486 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (max_channels))) { break '__kf_loop_1; }
            if (!(((*(channels).wrapping_offset((i) as isize))).valid)) {
                continue '__kf_loop_1;
            }
            if ((((*(channels).wrapping_offset((i) as isize))).state) != ((((2 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d suspending channel %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1494 as i32), ((((*(channels).wrapping_offset((i) as isize))).id) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d suspending channel %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1494 as i32), ((((*(channels).wrapping_offset((i) as isize))).id) as i32));
                    }
                }
            }
            res = ipa_mhi_suspend_gsi_channel(((((channels).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to suspend channel %d error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1500 as i32), i, res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to suspend channel %d error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1500 as i32), i, res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to suspend channel %d error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1500 as i32), i, res);
                        }
                    }
                }
                return res;
            }
            ((*(channels).wrapping_offset((i) as isize))).state = (((3 as i32)) as u32);
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1507 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_channels\0".as_ptr()) as *const u8), (1507 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1511
unsafe extern "C" fn ipa_mhi_stop_event_update_channels(mut channels: *mut ipa_mhi_channel_ctx, mut max_channels: i32) -> i32 {
    return (0 as i32);
}

// source line 1517
unsafe extern "C" fn ipa_mhi_check_pending_packets_from_host() -> bool {
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1523 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1523 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            channel = (((((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            if (!((*(channel)).valid)) {
                continue '__kf_loop_1;
            }
            res = ipa3_mhi_query_ch_info((*(channel)).client, (((&raw mut (*(channel)).ch_info)) as *mut gsi_chan_info));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1532 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1532 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1532 as i32));
                        }
                    }
                }
                return ((1 as i32)) != 0;
            }
            res = ipa_mhi_read_ch_ctx(channel);
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_ch_ctx failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1537 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_ch_ctx failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1537 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_ch_ctx failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1537 as i32), res);
                        }
                    }
                }
                return ((1 as i32)) != 0;
            }
            if ((((*(channel)).ch_info).rp) != (core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).wp)) as *const u64))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d There are pending packets from host\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1542 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d There are pending packets from host\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1542 as i32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d device rp 0x%llx host 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1544 as i32), ((*(channel)).ch_info).rp, core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).wp)) as *const u64));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d device rp 0x%llx host 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1544 as i32), ((*(channel)).ch_info).rp, core::ptr::read_unaligned(((&raw mut ((*(channel)).ch_ctx_host).wp)) as *const u64));
                        }
                    }
                }
                return ((1 as i32)) != 0;
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1550 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_check_pending_packets_from_host\0".as_ptr()) as *const u8), (1550 as i32));
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1554
unsafe extern "C" fn ipa_mhi_resume_channels(mut LPTransitionRejected: bool, mut channels: *mut ipa_mhi_channel_ctx, mut max_channels: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut res: i32 = (0 as i32);
    let mut is_switch_to_dbmode: bool = false;
    let mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1562 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1562 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (max_channels))) { break '__kf_loop_1; }
            if (!(((*(channels).wrapping_offset((i) as isize))).valid)) {
                continue '__kf_loop_1;
            }
            if ((((((*(channels).wrapping_offset((i) as isize))).state) != ((((3 as i32)) as u32)))) && ((!(((*(channels).wrapping_offset((i) as isize))).stop_in_proc)))) {
                continue '__kf_loop_1;
            }
            channel = ((((channels).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            mutex_lock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d resuming channel %d, mstate = %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1572 as i32), (((*(channel)).id) as i32), (*(ipa_mhi_client_ctx)).mhi_mstate);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d resuming channel %d, mstate = %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1572 as i32), (((*(channel)).id) as i32), (*(ipa_mhi_client_ctx)).mhi_mstate);
                    }
                }
            }
            match (((*(ipa_mhi_client_ctx)).mhi_mstate) as i128) {
                3 => '__kf_sw_2: {
                    is_switch_to_dbmode = ((1 as i32)) != 0;
                    break '__kf_sw_2;
                },
                2 | 1 => '__kf_sw_2: {
                    is_switch_to_dbmode = ((0 as i32)) != 0;
                    break '__kf_sw_2;
                },
                0 => '__kf_sw_2: {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Resume in M0 - not expected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1582 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Resume in M0 - not expected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1582 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Resume in M0 - not expected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1582 as i32));
                            }
                        }
                    }
                    res = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d No knowledge of M state\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1586 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d No knowledge of M state\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1586 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d No knowledge of M state\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1586 as i32));
                            }
                        }
                    }
                    res = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Unknown Mstart %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1591 as i32), (*(ipa_mhi_client_ctx)).mhi_mstate) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Unknown Mstart %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1591 as i32), (*(ipa_mhi_client_ctx)).mhi_mstate);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Unknown Mstart %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1591 as i32), (*(ipa_mhi_client_ctx)).mhi_mstate);
                            }
                        }
                    }
                    res = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
            }
            mutex_unlock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
            if (res) != 0 {
                return res;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d is DB mode? %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1600 as i32), ((is_switch_to_dbmode) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d is DB mode? %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1600 as i32), ((is_switch_to_dbmode) as i32));
                    }
                }
            }
            res = ipa3_mhi_resume_channels_internal((*(channel)).client, LPTransitionRejected, (*(channel)).brstmode_enabled, (*(channel)).ch_scratch, (*(channel)).index, is_switch_to_dbmode);
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to resume channel %d error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1608 as i32), i, res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to resume channel %d error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1608 as i32), i, res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to resume channel %d error %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1608 as i32), i, res);
                        }
                    }
                }
                return res;
            }
            (*(channel)).stop_in_proc = ((0 as i32)) != 0;
            (*(channel)).state = (((2 as i32)) as u32);
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1616 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume_channels\0".as_ptr()) as *const u8), (1616 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1636
unsafe extern "C" fn ipa_mhi_suspend_ul(mut force: bool, mut empty: *mut bool, mut force_clear: *mut bool) -> i32 {
    let mut res: i32 = 0 as i32;
    '__lbl_fail_suspend_ul_channel: {
        (*(force_clear)) = ((0 as i32)) != 0;
        res = ipa_mhi_suspend_channels((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx), (2 as i32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_suspend_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1645 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1645 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1645 as i32), res);
                    }
                }
            }
            break '__lbl_fail_suspend_ul_channel;
        }
        (*(empty)) = ipa_mhi_wait_for_ul_empty_timeout((((10 as i32)) as u32));
        if (!((*(empty)))) {
            if force {
                res = ipa_mhi_enable_force_clear((*(ipa_mhi_client_ctx)).qmi_req_id, ((0 as i32)) != 0);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to enable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1657 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to enable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1657 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to enable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1657 as i32));
                            }
                        }
                    }
                    ipa_assert();
                    return res;
                }
                (*(force_clear)) = ((1 as i32)) != 0;
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d force clear datapath enabled\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1662 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d force clear datapath enabled\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1662 as i32));
                        }
                    }
                }
                (*(empty)) = ipa_mhi_wait_for_ul_empty_timeout((((10 as i32)) as u32));
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d empty=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1666 as i32), (((*(empty))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d empty=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1666 as i32), (((*(empty))) as i32));
                        }
                    }
                }
                if (!((*(empty)))) {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Failed to suspend UL channels\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1668 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Failed to suspend UL channels\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1668 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Failed to suspend UL channels\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1668 as i32));
                            }
                        }
                    }
                    if (*(ipa_mhi_client_ctx)).test_mode {
                        res = ((11 as i32)).wrapping_neg();
                        break '__lbl_fail_suspend_ul_channel;
                    }
                    ipa_assert();
                }
            } else {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d IPA not empty\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1677 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d IPA not empty\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1677 as i32));
                        }
                    }
                }
                res = ((11 as i32)).wrapping_neg();
                break '__lbl_fail_suspend_ul_channel;
            }
        }
        if (*(force_clear)) {
            res = ipa_mhi_disable_force_clear((*(ipa_mhi_client_ctx)).qmi_req_id);
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to disable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1687 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to disable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1687 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to disable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1687 as i32));
                        }
                    }
                }
                ipa_assert();
                return res;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d force clear datapath disabled\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1691 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d force clear datapath disabled\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1691 as i32));
                    }
                }
            }
            { let __lp = ((&raw mut (*(ipa_mhi_client_ctx)).qmi_req_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if (!(force)) {
            if ipa_mhi_check_pending_packets_from_host() {
                res = ((11 as i32)).wrapping_neg();
                break '__lbl_fail_suspend_ul_channel;
            }
        }
        res = ipa_mhi_stop_event_update_channels((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx), (2 as i32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_stop_event_update_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1707 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_stop_event_update_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1707 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_stop_event_update_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_ul\0".as_ptr()) as *const u8), (1707 as i32), res);
                    }
                }
            }
            break '__lbl_fail_suspend_ul_channel;
        }
        return (0 as i32);
    } // label: fail_suspend_ul_channel
    return res;
    0 as i32
}

// source line 1717
unsafe extern "C" fn ipa_mhi_has_open_aggr_frame() -> bool {
    let mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            channel = (((((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            if (!((*(channel)).valid)) {
                continue '__kf_loop_1;
            }
            if ipa3_has_open_aggr_frame((*(channel)).client) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1735
unsafe extern "C" fn ipa_mhi_update_host_ch_state(mut update_rp: bool) {
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            channel = (((((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            if (!((*(channel)).valid)) {
                continue '__kf_loop_1;
            }
            if update_rp {
                res = ipa3_mhi_query_ch_info((*(channel)).client, (((&raw mut (*(channel)).ch_info)) as *mut gsi_chan_info));
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1750 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1750 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1750 as i32));
                            }
                        }
                    }
                    ipa_assert();
                    return;
                }
                res = ipa_mhi_read_write_host((0 as u32), (((((&raw mut ((*(channel)).ch_info).rp)) as *mut u64)) as *mut core::ffi::c_void), (((*(channel)).channel_context_addr).wrapping_add((28 as u64))), (((8u64)) as i32));
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1761 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1761 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1761 as i32));
                            }
                        }
                    }
                    ipa_assert();
                    return;
                }
            }
            res = ipa_mhi_read_write_host((0 as u32), (((((&raw mut (*(channel)).state)) as *mut u32)) as *mut core::ffi::c_void), (*(channel)).channel_context_addr, (((1u64)) as i32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1772 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1772 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1772 as i32));
                        }
                    }
                }
                ipa_assert();
                return;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Updated UL CH=%d state to %s on host\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1777 as i32), i, (if (((((*(channel)).state) >= ((0 as u32)))) && ((((*(channel)).state) <= ((((5 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_channel_state_str))) as *mut *mut u8)).wrapping_offset(((*(channel)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Updated UL CH=%d state to %s on host\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1777 as i32), i, (if (((((*(channel)).state) >= ((0 as u32)))) && ((((*(channel)).state) <= ((((5 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_channel_state_str))) as *mut *mut u8)).wrapping_offset(((*(channel)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            channel = (((((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx)).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
            if (!((*(channel)).valid)) {
                continue '__kf_loop_2;
            }
            if update_rp {
                res = ipa3_mhi_query_ch_info((*(channel)).client, (((&raw mut (*(channel)).ch_info)) as *mut gsi_chan_info));
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1789 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1789 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1789 as i32));
                            }
                        }
                    }
                    ipa_assert();
                    return;
                }
                res = ipa_mhi_read_write_host((0 as u32), (((((&raw mut ((*(channel)).ch_info).rp)) as *mut u64)) as *mut core::ffi::c_void), (((*(channel)).channel_context_addr).wrapping_add((28 as u64))), (((8u64)) as i32));
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1800 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1800 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1800 as i32));
                            }
                        }
                    }
                    ipa_assert();
                    return;
                }
            }
            res = ipa_mhi_read_write_host((0 as u32), (((((&raw mut (*(channel)).state)) as *mut u32)) as *mut core::ffi::c_void), (*(channel)).channel_context_addr, (((1u64)) as i32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1811 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1811 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_read_write_host failed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1811 as i32));
                        }
                    }
                }
                ipa_assert();
                return;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Updated DL CH=%d state to %s on host\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1816 as i32), i, (if (((((*(channel)).state) >= ((0 as u32)))) && ((((*(channel)).state) <= ((((5 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_channel_state_str))) as *mut *mut u8)).wrapping_offset(((*(channel)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Updated DL CH=%d state to %s on host\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_host_ch_state\0".as_ptr()) as *const u8), (1816 as i32), i, (if (((((*(channel)).state) >= ((0 as u32)))) && ((((*(channel)).state) <= ((((5 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_channel_state_str))) as *mut *mut u8)).wrapping_offset(((*(channel)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
        }
    }
}

// source line 1820
unsafe extern "C" fn ipa_mhi_suspend_dl(mut force: bool) -> i32 {
    let mut res: i32 = 0 as i32;
    '__lbl_fail_suspend_dl_channel: {
        '__lbl_fail_stop_event_update_dl_channel: {
            res = ipa_mhi_suspend_channels((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx), (4 as i32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_suspend_channels for dl failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_dl\0".as_ptr()) as *const u8), (1828 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_channels for dl failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_dl\0".as_ptr()) as *const u8), (1828 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_channels for dl failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_dl\0".as_ptr()) as *const u8), (1828 as i32), res);
                        }
                    }
                }
                break '__lbl_fail_suspend_dl_channel;
            }
            res = ipa_mhi_stop_event_update_channels((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx), (4 as i32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to stop event update on DL %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_dl\0".as_ptr()) as *const u8), (1836 as i32), res) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to stop event update on DL %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_dl\0".as_ptr()) as *const u8), (1836 as i32), res);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to stop event update on DL %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_dl\0".as_ptr()) as *const u8), (1836 as i32), res);
                        }
                    }
                }
                break '__lbl_fail_stop_event_update_dl_channel;
            }
            if ipa_mhi_has_open_aggr_frame() {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d There is an open aggr frame\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_dl\0".as_ptr()) as *const u8), (1841 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d There is an open aggr frame\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend_dl\0".as_ptr()) as *const u8), (1841 as i32));
                        }
                    }
                }
                if force {
                    (*(ipa_mhi_client_ctx)).trigger_wakeup = ((1 as i32)) != 0;
                } else {
                    res = ((11 as i32)).wrapping_neg();
                    break '__lbl_fail_stop_event_update_dl_channel;
                }
            }
            return (0 as i32);
        } // label: fail_stop_event_update_dl_channel
        ipa_mhi_resume_channels(((1 as i32)) != 0, (((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx), (4 as i32));
    } // label: fail_suspend_dl_channel
    return res;
    0 as i32
}

// source line 1875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_suspend(mut force: bool) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut empty: bool = false;
    let mut force_clear: bool = false;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail_suspend_dl_channel: {
        '__lbl_fail_suspend_ul_channel: {
            '__lbl_fail_deactivate_pm: {
                '__lbl_fail_deactivate_modem_pm: {
                    '__lbl_fail_release_cons: {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1881 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1881 as i32));
                                }
                            }
                        }
                        res = ipa_mhi_set_state((((3 as i32)) as u32));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1885 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1885 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1885 as i32), res);
                                    }
                                }
                            }
                            return res;
                        }
                        res = ipa_mhi_suspend_dl(force);
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_suspend_dl failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1891 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_dl failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1891 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_dl failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1891 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_suspend_dl_channel;
                        }
                        usleep_range((((900 as i32)) as u64), (((1100 as i32)) as u64));
                        res = ipa_mhi_suspend_ul(force, (((&raw mut (empty))) as *mut bool), (((&raw mut (force_clear))) as *mut bool));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_suspend_ul failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1899 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_ul failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1899 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_suspend_ul failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1899 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_suspend_ul_channel;
                        }
                        ipa_mhi_update_host_ch_state(((1 as i32)) != 0);
                        {
                            (log_info).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
                            (log_info).line = (1910 as i32);
                            (log_info).r#type = (((1 as i32)) as u32);
                            (log_info).id_string = ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8);
                            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                        }
                        res = ipa_pm_deactivate_sync((*(ipa_mhi_client_ctx)).pm_hdl);
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to deactivate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1914 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to deactivate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1914 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to deactivate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1914 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_deactivate_pm;
                        }
                        res = ipa_pm_deactivate_sync((*(ipa_mhi_client_ctx)).modem_pm_hdl);
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to deactivate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1919 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to deactivate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1919 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to deactivate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1919 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_deactivate_modem_pm;
                        }
                        usleep_range((((900 as i32)) as u64), (((1100 as i32)) as u64));
                        if (!(empty)) {
                            ipa3_set_tag_process_before_gating(((0 as i32)) != 0);
                        }
                        res = ipa_mhi_set_state((((4 as i32)) as u32));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1929 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1929 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1929 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_release_cons;
                        }
                        {
                            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
                            (log_info__1).line = (1933 as i32);
                            (log_info__1).r#type = (((1 as i32)) as u32);
                            (log_info__1).id_string = ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1934 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1934 as i32));
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: fail_release_cons
                    ipa_pm_activate_sync((*(ipa_mhi_client_ctx)).modem_pm_hdl);
                } // label: fail_deactivate_modem_pm
                ipa_pm_activate_sync((*(ipa_mhi_client_ctx)).pm_hdl);
            } // label: fail_deactivate_pm
            {
                (log_info__2).file = (if !(strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_clients/ipa_mhi_client.c\0".as_ptr()) as *mut u8) });
                (log_info__2).line = (1942 as i32);
                (log_info__2).r#type = (((1 as i32)) as u32);
                (log_info__2).id_string = ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8);
                ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
            }
        } // label: fail_suspend_ul_channel
        ipa_mhi_resume_channels(((1 as i32)) != 0, (((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx), (2 as i32));
        if force_clear {
            if (ipa_mhi_disable_force_clear((*(ipa_mhi_client_ctx)).qmi_req_id)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to disable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1949 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to disable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1949 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to disable force clear\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1949 as i32));
                        }
                    }
                }
                ipa_assert();
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d force clear datapath disabled\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1952 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d force clear datapath disabled\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_suspend\0".as_ptr()) as *const u8), (1952 as i32));
                    }
                }
            }
            { let __lp = ((&raw mut (*(ipa_mhi_client_ctx)).qmi_req_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } // label: fail_suspend_dl_channel
    ipa_mhi_resume_channels(((1 as i32)) != 0, (((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx), (4 as i32));
    ipa_mhi_set_state((((2 as i32)) as u32));
    return res;
    0 as i32
}

// source line 1977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_resume() -> i32 {
    let mut res: i32 = 0 as i32;
    '__lbl_fail_pm_activate: {
        '__lbl_fail_pm_activate_modem: {
            '__lbl_fail_resume_ul_channels: {
                '__lbl_fail_resume_dl_channels: {
                    '__lbl_fail_set_state: {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1981 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1981 as i32));
                                }
                            }
                        }
                        res = ipa_mhi_set_state((((5 as i32)) as u32));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1985 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1985 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1985 as i32), res);
                                    }
                                }
                            }
                            return res;
                        }
                        res = ipa_pm_activate_sync((*(ipa_mhi_client_ctx)).pm_hdl);
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1991 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1991 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1991 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_pm_activate;
                        }
                        res = ipa_pm_activate_sync((*(ipa_mhi_client_ctx)).modem_pm_hdl);
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1997 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1997 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to activate client %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (1997 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_pm_activate_modem;
                        }
                        res = ipa_mhi_resume_channels(((0 as i32)) != 0, (((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx), (2 as i32));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_resume_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2006 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_resume_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2006 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_resume_ul_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2006 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_resume_ul_channels;
                        }
                        res = ipa_mhi_resume_channels(((0 as i32)) != 0, (((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx), (4 as i32));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_resume_dl_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2015 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_resume_dl_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2015 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_resume_dl_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2015 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_resume_dl_channels;
                        }
                        ipa_mhi_update_host_ch_state(((0 as i32)) != 0);
                        res = ipa_mhi_set_state((((2 as i32)) as u32));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2023 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2023 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_set_state failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2023 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_set_state;
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2027 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_resume\0".as_ptr()) as *const u8), (2027 as i32));
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: fail_set_state
                    ipa_mhi_suspend_channels((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx), (4 as i32));
                } // label: fail_resume_dl_channels
                ipa_mhi_suspend_channels((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx), (2 as i32));
            } // label: fail_resume_ul_channels
            ipa_pm_deactivate_sync((*(ipa_mhi_client_ctx)).modem_pm_hdl);
        } // label: fail_pm_activate_modem
        ipa_pm_deactivate_sync((*(ipa_mhi_client_ctx)).pm_hdl);
    } // label: fail_pm_activate
    ipa_mhi_set_state((((4 as i32)) as u32));
    return res;
    0 as i32
}

// source line 2047
unsafe extern "C" fn ipa_mhi_destroy_channels(mut channels: *mut ipa_mhi_channel_ctx, mut num_of_channels: i32) -> i32 {
    let mut channel: *mut ipa_mhi_channel_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_channel_ctx);
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut clnt_hdl: u32 = 0 as u32;
    '__lbl_fail: {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_of_channels))) { break '__kf_loop_1; }
                channel = ((((channels).wrapping_offset((i) as isize))) as *mut ipa_mhi_channel_ctx);
                if (!((*(channel)).valid)) {
                    continue '__kf_loop_1;
                }
                if (((*(channel)).state) == ((((255 as i32)) as u32))) {
                    continue '__kf_loop_1;
                }
                if (((*(channel)).state) != ((0 as u32))) {
                    clnt_hdl = ((ipa_get_ep_mapping((*(channel)).client)) as u32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d disconnect pipe (ep: %d)\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_channels\0".as_ptr()) as *const u8), (2062 as i32), clnt_hdl);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d disconnect pipe (ep: %d)\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_channels\0".as_ptr()) as *const u8), (2062 as i32), clnt_hdl);
                            }
                        }
                    }
                    res = ipa_mhi_disconnect_pipe(clnt_hdl);
                    if (res) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to disconnect pipe %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_channels\0".as_ptr()) as *const u8), (2067 as i32), clnt_hdl, res) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to disconnect pipe %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_channels\0".as_ptr()) as *const u8), (2067 as i32), clnt_hdl, res);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to disconnect pipe %d, err %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_channels\0".as_ptr()) as *const u8), (2067 as i32), clnt_hdl, res);
                                }
                            }
                        }
                        break '__lbl_fail;
                    }
                }
                res = ipa3_mhi_destroy_channel((*(channel)).client);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa3_mhi_destroy_channel failed %d\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_channels\0".as_ptr()) as *const u8), (2075 as i32), res) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa3_mhi_destroy_channel failed %d\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_channels\0".as_ptr()) as *const u8), (2075 as i32), res);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa3_mhi_destroy_channel failed %d\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_channels\0".as_ptr()) as *const u8), (2075 as i32), res);
                            }
                        }
                    }
                    break '__lbl_fail;
                }
            }
        }
        return (0 as i32);
    } // label: fail
    return res;
    0 as i32
}

// source line 2090
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_destroy_all_channels() -> i32 {
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2094 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2094 as i32));
            }
        }
    }
    res = ipa_mhi_destroy_channels((((&raw mut (*(ipa_mhi_client_ctx)).ul_channels)) as *mut ipa_mhi_channel_ctx), (2 as i32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_destroy_channels(ul_channels) failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2100 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_destroy_channels(ul_channels) failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2100 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_destroy_channels(ul_channels) failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2100 as i32), res);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d All UL channels are disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2103 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d All UL channels are disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2103 as i32));
            }
        }
    }
    res = ipa_mhi_destroy_channels((((&raw mut (*(ipa_mhi_client_ctx)).dl_channels)) as *mut ipa_mhi_channel_ctx), (4 as i32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_destroy_channels(dl_channels) failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2109 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_destroy_channels(dl_channels) failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2109 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_destroy_channels(dl_channels) failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2109 as i32), res);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d All DL channels are disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2112 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d All DL channels are disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2112 as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2114 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy_all_channels\0".as_ptr()) as *const u8), (2114 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 2119
unsafe extern "C" fn ipa_mhi_debugfs_destroy() {
    debugfs_remove(dent);
}

// source line 2125
unsafe extern "C" fn ipa_mhi_deregister_pm() {
    ipa_pm_deactivate_sync((*(ipa_mhi_client_ctx)).pm_hdl);
    ipa_pm_deregister((*(ipa_mhi_client_ctx)).pm_hdl);
    (*(ipa_mhi_client_ctx)).pm_hdl = (((!((0 as i32)))) as u32);
    ipa_pm_deactivate_sync((*(ipa_mhi_client_ctx)).modem_pm_hdl);
    ipa_pm_deregister((*(ipa_mhi_client_ctx)).modem_pm_hdl);
    (*(ipa_mhi_client_ctx)).modem_pm_hdl = (((!((0 as i32)))) as u32);
}

// source line 2143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_destroy() {
    let mut res: i32 = 0 as i32;
    '__lbl_fail: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2147 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2147 as i32));
                }
            }
        }
        if (!(!(ipa_mhi_client_ctx).is_null())) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d IPA MHI was not initialized, already destroyed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2149 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d IPA MHI was not initialized, already destroyed\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2149 as i32));
                    }
                }
            }
            return;
        }
        ipa3_deregister_client_callback((((42 as i32)) as u32));
        res = ipa_mhi_destroy_all_channels();
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_destroy_all_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2159 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_destroy_all_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2159 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_destroy_all_channels failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2159 as i32), res);
                    }
                }
            }
            break '__lbl_fail;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d All channels are disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2162 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d All channels are disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2162 as i32));
                }
            }
        }
        ipa_mhi_deregister_pm();
        ipa_dma_destroy();
        ipa_mhi_debugfs_destroy();
        destroy_workqueue((*(ipa_mhi_client_ctx)).wq);
        kfree(((ipa_mhi_client_ctx) as *const core::ffi::c_void));
        ipa_mhi_client_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_client_ctx);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d IPA MHI was reset, ready for re-init\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2170 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d IPA MHI was reset, ready for re-init\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2170 as i32));
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2172 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_destroy\0".as_ptr()) as *const u8), (2172 as i32));
                }
            }
        }
        return;
    } // label: fail
    ipa_assert();
}

// source line 2179
unsafe extern "C" fn ipa_mhi_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    let mut flags: u64 = 0 as u64;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2183 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2183 as i32));
            }
        }
    }
    if ((event) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2186 as i32), event) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2186 as i32), event);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2186 as i32), event);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_mhi_client_224();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2191 as i32), (if (((((*(ipa_mhi_client_ctx)).state) >= ((0 as u32)))) && ((((*(ipa_mhi_client_ctx)).state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset(((*(ipa_mhi_client_ctx)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d %s\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2191 as i32), (if (((((*(ipa_mhi_client_ctx)).state) >= ((0 as u32)))) && ((((*(ipa_mhi_client_ctx)).state) < ((((6 as i32)) as u32))))) { (*((((&raw mut (ipa_mhi_state_str))) as *mut *mut u8)).wrapping_offset(((*(ipa_mhi_client_ctx)).state) as isize)) } else { ((b"INVALID\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(ipa_mhi_client_ctx)).state) == ((((4 as i32)) as u32))) {
        ipa_mhi_notify_wakeup();
    } else {
        if (((*(ipa_mhi_client_ctx)).state) == ((((3 as i32)) as u32))) {
            (*(ipa_mhi_client_ctx)).trigger_wakeup = ((1 as i32)) != 0;
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2201 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\0".as_ptr()) as *const u8), ((b"ipa_mhi_pm_cb\0".as_ptr()) as *const u8), (2201 as i32));
            }
        }
    }
}

// source line 2204
unsafe extern "C" fn ipa_mhi_register_pm() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    '__lbl_fail_pm_cons: {
        memset((((((&raw mut (params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
        (params).name = ((b"MHI\0".as_ptr()) as *const u8);
        (params).callback = Some(ipa_mhi_pm_cb);
        (params).group = (0 as u32);
        res = ipa_pm_register((((&raw mut (params))) as *mut ipa_pm_register_params), (((&raw mut (*(ipa_mhi_client_ctx)).pm_hdl)) as *mut u32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2215 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2215 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2215 as i32), res);
                    }
                }
            }
            return res;
        }
        res = ipa_pm_associate_ipa_cons_to_client((*(ipa_mhi_client_ctx)).pm_hdl, (((43 as i32)) as u32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2222 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2222 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2222 as i32), res);
                    }
                }
            }
            break '__lbl_fail_pm_cons;
        }
        res = ipa_pm_associate_ipa_cons_to_client((*(ipa_mhi_client_ctx)).pm_hdl, (((111 as i32)) as u32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to associate low_lat_cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2229 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to associate low_lat_cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2229 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to associate low_lat_cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2229 as i32), res);
                    }
                }
            }
            break '__lbl_fail_pm_cons;
        }
        res = ipa_pm_set_throughput((*(ipa_mhi_client_ctx)).pm_hdl, (1000 as i32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to set perf profile to PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2235 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to set perf profile to PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2235 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to set perf profile to PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2235 as i32), res);
                    }
                }
            }
            break '__lbl_fail_pm_cons;
        }
        memset((((((&raw mut (params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
        (params).name = ((b"MODEM (MHI)\0".as_ptr()) as *const u8);
        (params).group = (((2 as i32)) as u32);
        (params).skip_clk_vote = ((1 as i32)) != 0;
        res = ipa_pm_register((((&raw mut (params))) as *mut ipa_pm_register_params), (((&raw mut (*(ipa_mhi_client_ctx)).modem_pm_hdl)) as *mut u32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi_client %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2246 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2246 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_register_pm\0".as_ptr()) as *const u8), (2246 as i32), res);
                    }
                }
            }
            break '__lbl_fail_pm_cons;
        }
        return (0 as i32);
    } // label: fail_pm_cons
    ipa_pm_deregister((*(ipa_mhi_client_ctx)).pm_hdl);
    (*(ipa_mhi_client_ctx)).pm_hdl = (((!((0 as i32)))) as u32);
    return res;
    0 as i32
}

// source line 2272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_init(mut params: *mut ipa_mhi_init_params) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_alloc_ctx: {
        '__lbl_fail_create_wq: {
            '__lbl_fail_dma_init: {
                '__lbl_fail_pm: {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2276 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2276 as i32));
                            }
                        }
                    }
                    if (!(!(params).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2279 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2279 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2279 as i32));
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!(((*(params)).notify).is_some())) {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d null notify function\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2284 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d null notify function\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2284 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d null notify function\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2284 as i32));
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if !(ipa_mhi_client_ctx).is_null() {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2289 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2289 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2289 as i32));
                                }
                            }
                        }
                        return ((1 as i32)).wrapping_neg();
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d notify = %pS priv = %pK\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2293 as i32), (*(params)).notify, (*(params)).r#priv);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d notify = %pS priv = %pK\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2293 as i32), (*(params)).notify, (*(params)).r#priv);
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d msi: addr_lo = 0x%x addr_hi = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2295 as i32), ((*(params)).msi).addr_low, ((*(params)).msi).addr_hi);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d msi: addr_lo = 0x%x addr_hi = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2295 as i32), ((*(params)).msi).addr_low, ((*(params)).msi).addr_hi);
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d msi: data = 0x%x mask = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2297 as i32), ((*(params)).msi).data, ((*(params)).msi).mask);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d msi: data = 0x%x mask = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2297 as i32), ((*(params)).msi).data, ((*(params)).msi).mask);
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d mmio_addr = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2298 as i32), (*(params)).mmio_addr);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d mmio_addr = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2298 as i32), (*(params)).mmio_addr);
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d first_ch_idx = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2299 as i32), (*(params)).first_ch_idx);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d first_ch_idx = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2299 as i32), (*(params)).first_ch_idx);
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d first_er_idx = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2300 as i32), (*(params)).first_er_idx);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d first_er_idx = 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2300 as i32), (*(params)).first_er_idx);
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d assert_bit40=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2301 as i32), (((*(params)).assert_bit40) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d assert_bit40=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2301 as i32), (((*(params)).assert_bit40) as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d test_mode=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2302 as i32), (((*(params)).test_mode) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d test_mode=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2302 as i32), (((*(params)).test_mode) as i32));
                            }
                        }
                    }
                    ipa_mhi_client_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1320u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1320u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_mhi_client_ctx);
                    if (!(!(ipa_mhi_client_ctx).is_null())) {
                        res = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_alloc_ctx;
                    }
                    (*(ipa_mhi_client_ctx)).state = (0 as u32);
                    (*(ipa_mhi_client_ctx)).cb_notify = (*(params)).notify;
                    (*(ipa_mhi_client_ctx)).cb_priv = (*(params)).r#priv;
                    {
                        spinlock_check((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock));
                        (*((((&raw mut (*(ipa_mhi_client_ctx)).state_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                    }
                    (*(ipa_mhi_client_ctx)).msi = (*(params)).msi;
                    (*(ipa_mhi_client_ctx)).mmio_addr = (*(params)).mmio_addr;
                    (*(ipa_mhi_client_ctx)).first_ch_idx = (*(params)).first_ch_idx;
                    (*(ipa_mhi_client_ctx)).first_er_idx = (*(params)).first_er_idx;
                    (*(ipa_mhi_client_ctx)).qmi_req_id = (0 as u32);
                    (*(ipa_mhi_client_ctx)).use_ipadma = (((1 as i32)) as u32);
                    (*(ipa_mhi_client_ctx)).assert_bit40 = (!((!((*(params)).assert_bit40))));
                    (*(ipa_mhi_client_ctx)).test_mode = (*(params)).test_mode;
                    (*(ipa_mhi_client_ctx)).mhi_mstate = (0 as u32);
                    (*(ipa_mhi_client_ctx)).wq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_mhi_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_mhi_wq\0".as_ptr()) as *mut u8));
}
_res__1 } };
                    if (!(!((*(ipa_mhi_client_ctx)).wq).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to create workqueue\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2327 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to create workqueue\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2327 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to create workqueue\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2327 as i32));
                                }
                            }
                        }
                        res = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_create_wq;
                    }
                    res = ipa_dma_init();
                    if (res) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to init ipa dma %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2334 as i32), res) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to init ipa dma %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2334 as i32), res);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to init ipa dma %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2334 as i32), res);
                                }
                            }
                        }
                        break '__lbl_fail_dma_init;
                    }
                    res = ipa_mhi_register_pm();
                    if (res) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d failed to create PM resources\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2340 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d failed to create PM resources\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2340 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d failed to create PM resources\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2340 as i32));
                                }
                            }
                        }
                        res = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_pm;
                    }
                    ipa_mhi_set_state((((1 as i32)) as u32));
                    ipa3_register_client_callback(Some(ipa_mhi_set_lock_unlock), (Option::<unsafe extern "C" fn() -> bool>::None), (((42 as i32)) as u32));
                    ipa_mhi_debugfs_init();
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2353 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_init\0".as_ptr()) as *const u8), (2353 as i32));
                            }
                        }
                    }
                    return (0 as i32);
                } // label: fail_pm
                ipa_dma_destroy();
            } // label: fail_dma_init
            destroy_workqueue((*(ipa_mhi_client_ctx)).wq);
        } // label: fail_create_wq
        kfree(((ipa_mhi_client_ctx) as *const core::ffi::c_void));
        ipa_mhi_client_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_client_ctx);
    } // label: fail_alloc_ctx
    return res;
    0 as i32
}

// source line 2378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_handle_ipa_config_req(mut config_req: *mut ipa_config_req_msg_v01) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_handle_ipa_config_req\0".as_ptr()) as *const u8), (2380 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_handle_ipa_config_req\0".as_ptr()) as *const u8), (2380 as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_handle_ipa_config_req\0".as_ptr()) as *const u8), (2381 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_handle_ipa_config_req\0".as_ptr()) as *const u8), (2381 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 2386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_is_using_dma(mut flag: *mut bool) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_is_using_dma\0".as_ptr()) as *const u8), (2388 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_is_using_dma\0".as_ptr()) as *const u8), (2388 as i32));
            }
        }
    }
    if (!(!(ipa_mhi_client_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_is_using_dma\0".as_ptr()) as *const u8), (2391 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_is_using_dma\0".as_ptr()) as *const u8), (2391 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_is_using_dma\0".as_ptr()) as *const u8), (2391 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*(flag)) = ((if ((*(ipa_mhi_client_ctx)).use_ipadma) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_is_using_dma\0".as_ptr()) as *const u8), (2397 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_is_using_dma\0".as_ptr()) as *const u8), (2397 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 2418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_mhi_update_mstate(mut mstate_info: u32) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2420 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2420 as i32));
            }
        }
    }
    if (!(!(ipa_mhi_client_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_mhi_client %s:%d ipa_mhi_client_ctx not created yet %d mstate\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2424 as i32), mstate_info) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d ipa_mhi_client_ctx not created yet %d mstate\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2424 as i32), mstate_info);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d ipa_mhi_client_ctx not created yet %d mstate\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2424 as i32), mstate_info);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d Req update mstate to %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2428 as i32), mstate_info);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d Req update mstate to %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2428 as i32), mstate_info);
            }
        }
    }
    mutex_lock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
    (*(ipa_mhi_client_ctx)).mhi_mstate = mstate_info;
    mutex_unlock((((&raw mut (mhi_client_general_mutex))) as *mut mutex));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2432 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi_client %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_update_mstate\0".as_ptr()) as *const u8), (2432 as i32));
            }
        }
    }
    return (0 as i32);
}

