// ===========================================================================
// LAYER 1: Module Core Logic — hw_fence_drv_utils
// Source: qcom/opensource/mm-drivers/hw_fence/src/hw_fence_drv_utils.c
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
    pub static mut hw_fence_client_types: [hw_fence_client_type_desc; 18] = unsafe { { let mut __init: [hw_fence_client_type_desc; 18] = core::mem::zeroed();
__init[0].name = ((b"gpu\0".as_ptr()) as *mut u8);
__init[0].init_id = (((1 as i32)) as u32);
__init[0].max_clients_num = (((1 as i32)) as u32);
__init[0].clients_num = (((1 as i32)) as u32);
__init[0].queues_num = (((2 as i32)) as u32);
__init[0].queue_entries = (0 as u32);
__init[0].start_padding = (0 as u32);
__init[0].end_padding = (0 as u32);
__init[0].mem_size = (0 as u32);
__init[0].txq_idx_start = (0 as u32);
__init[0].txq_idx_factor = (0 as u32);
__init[0].skip_txq_wr_idx = ((0 as i32)) != 0;
__init[0].skip_fctl_ref = ((0 as i32)) != 0;
__init[1].name = ((b"dpu\0".as_ptr()) as *mut u8);
__init[1].init_id = (((2 as i32)) as u32);
__init[1].max_clients_num = (((6 as i32)) as u32);
__init[1].clients_num = (((6 as i32)) as u32);
__init[1].queues_num = (((2 as i32)) as u32);
__init[1].queue_entries = (0 as u32);
__init[1].start_padding = (0 as u32);
__init[1].end_padding = (0 as u32);
__init[1].mem_size = (0 as u32);
__init[1].txq_idx_start = (0 as u32);
__init[1].txq_idx_factor = (0 as u32);
__init[1].skip_txq_wr_idx = ((0 as i32)) != 0;
__init[1].skip_fctl_ref = ((0 as i32)) != 0;
__init[2].name = ((b"val\0".as_ptr()) as *mut u8);
__init[2].init_id = (((8 as i32)) as u32);
__init[2].max_clients_num = (((7 as i32)) as u32);
__init[2].clients_num = (((7 as i32)) as u32);
__init[2].queues_num = (((2 as i32)) as u32);
__init[2].queue_entries = (0 as u32);
__init[2].start_padding = (0 as u32);
__init[2].end_padding = (0 as u32);
__init[2].mem_size = (0 as u32);
__init[2].txq_idx_start = (0 as u32);
__init[2].txq_idx_factor = (0 as u32);
__init[2].skip_txq_wr_idx = ((0 as i32)) != 0;
__init[2].skip_fctl_ref = ((0 as i32)) != 0;
__init[3].name = ((b"ipe\0".as_ptr()) as *mut u8);
__init[3].init_id = (((15 as i32)) as u32);
__init[3].max_clients_num = (((32 as i32)) as u32);
__init[3].clients_num = (0 as u32);
__init[3].queues_num = (((2 as i32)) as u32);
__init[3].queue_entries = (0 as u32);
__init[3].start_padding = (0 as u32);
__init[3].end_padding = (0 as u32);
__init[3].mem_size = (0 as u32);
__init[3].txq_idx_start = (0 as u32);
__init[3].txq_idx_factor = (0 as u32);
__init[3].skip_txq_wr_idx = ((0 as i32)) != 0;
__init[3].skip_fctl_ref = ((0 as i32)) != 0;
__init[4].name = ((b"vpu\0".as_ptr()) as *mut u8);
__init[4].init_id = (((79 as i32)) as u32);
__init[4].max_clients_num = (((32 as i32)) as u32);
__init[4].clients_num = (0 as u32);
__init[4].queues_num = (((2 as i32)) as u32);
__init[4].queue_entries = (0 as u32);
__init[4].start_padding = (0 as u32);
__init[4].end_padding = (0 as u32);
__init[4].mem_size = (0 as u32);
__init[4].txq_idx_start = (0 as u32);
__init[4].txq_idx_factor = (0 as u32);
__init[4].skip_txq_wr_idx = ((0 as i32)) != 0;
__init[4].skip_fctl_ref = ((0 as i32)) != 0;
__init[5].name = ((b"ipa\0".as_ptr()) as *mut u8);
__init[5].init_id = (((143 as i32)) as u32);
__init[5].max_clients_num = (((32 as i32)) as u32);
__init[5].clients_num = (0 as u32);
__init[5].queues_num = (((1 as i32)) as u32);
__init[5].queue_entries = (0 as u32);
__init[5].start_padding = (0 as u32);
__init[5].end_padding = (0 as u32);
__init[5].mem_size = (0 as u32);
__init[5].txq_idx_start = (0 as u32);
__init[5].txq_idx_factor = (0 as u32);
__init[5].skip_txq_wr_idx = ((0 as i32)) != 0;
__init[5].skip_fctl_ref = ((0 as i32)) != 0;
__init[6].name = ((b"ife0\0".as_ptr()) as *mut u8);
__init[6].init_id = (((207 as i32)) as u32);
__init[6].max_clients_num = (((32 as i32)) as u32);
__init[6].clients_num = (0 as u32);
__init[6].queues_num = (((1 as i32)) as u32);
__init[6].queue_entries = (0 as u32);
__init[6].start_padding = (0 as u32);
__init[6].end_padding = (0 as u32);
__init[6].mem_size = (0 as u32);
__init[6].txq_idx_start = (0 as u32);
__init[6].txq_idx_factor = (0 as u32);
__init[6].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[6].skip_fctl_ref = ((0 as i32)) != 0;
__init[7].name = ((b"ife1\0".as_ptr()) as *mut u8);
__init[7].init_id = (((271 as i32)) as u32);
__init[7].max_clients_num = (((32 as i32)) as u32);
__init[7].clients_num = (0 as u32);
__init[7].queues_num = (((1 as i32)) as u32);
__init[7].queue_entries = (0 as u32);
__init[7].start_padding = (0 as u32);
__init[7].end_padding = (0 as u32);
__init[7].mem_size = (0 as u32);
__init[7].txq_idx_start = (0 as u32);
__init[7].txq_idx_factor = (0 as u32);
__init[7].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[7].skip_fctl_ref = ((0 as i32)) != 0;
__init[8].name = ((b"ife2\0".as_ptr()) as *mut u8);
__init[8].init_id = (((335 as i32)) as u32);
__init[8].max_clients_num = (((32 as i32)) as u32);
__init[8].clients_num = (0 as u32);
__init[8].queues_num = (((1 as i32)) as u32);
__init[8].queue_entries = (0 as u32);
__init[8].start_padding = (0 as u32);
__init[8].end_padding = (0 as u32);
__init[8].mem_size = (0 as u32);
__init[8].txq_idx_start = (0 as u32);
__init[8].txq_idx_factor = (0 as u32);
__init[8].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[8].skip_fctl_ref = ((0 as i32)) != 0;
__init[9].name = ((b"ife3\0".as_ptr()) as *mut u8);
__init[9].init_id = (((399 as i32)) as u32);
__init[9].max_clients_num = (((32 as i32)) as u32);
__init[9].clients_num = (0 as u32);
__init[9].queues_num = (((1 as i32)) as u32);
__init[9].queue_entries = (0 as u32);
__init[9].start_padding = (0 as u32);
__init[9].end_padding = (0 as u32);
__init[9].mem_size = (0 as u32);
__init[9].txq_idx_start = (0 as u32);
__init[9].txq_idx_factor = (0 as u32);
__init[9].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[9].skip_fctl_ref = ((0 as i32)) != 0;
__init[10].name = ((b"ife4\0".as_ptr()) as *mut u8);
__init[10].init_id = (((463 as i32)) as u32);
__init[10].max_clients_num = (((32 as i32)) as u32);
__init[10].clients_num = (0 as u32);
__init[10].queues_num = (((1 as i32)) as u32);
__init[10].queue_entries = (0 as u32);
__init[10].start_padding = (0 as u32);
__init[10].end_padding = (0 as u32);
__init[10].mem_size = (0 as u32);
__init[10].txq_idx_start = (0 as u32);
__init[10].txq_idx_factor = (0 as u32);
__init[10].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[10].skip_fctl_ref = ((0 as i32)) != 0;
__init[11].name = ((b"ife5\0".as_ptr()) as *mut u8);
__init[11].init_id = (((527 as i32)) as u32);
__init[11].max_clients_num = (((32 as i32)) as u32);
__init[11].clients_num = (0 as u32);
__init[11].queues_num = (((1 as i32)) as u32);
__init[11].queue_entries = (0 as u32);
__init[11].start_padding = (0 as u32);
__init[11].end_padding = (0 as u32);
__init[11].mem_size = (0 as u32);
__init[11].txq_idx_start = (0 as u32);
__init[11].txq_idx_factor = (0 as u32);
__init[11].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[11].skip_fctl_ref = ((0 as i32)) != 0;
__init[12].name = ((b"ife6\0".as_ptr()) as *mut u8);
__init[12].init_id = (((591 as i32)) as u32);
__init[12].max_clients_num = (((32 as i32)) as u32);
__init[12].clients_num = (0 as u32);
__init[12].queues_num = (((1 as i32)) as u32);
__init[12].queue_entries = (0 as u32);
__init[12].start_padding = (0 as u32);
__init[12].end_padding = (0 as u32);
__init[12].mem_size = (0 as u32);
__init[12].txq_idx_start = (0 as u32);
__init[12].txq_idx_factor = (0 as u32);
__init[12].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[12].skip_fctl_ref = ((0 as i32)) != 0;
__init[13].name = ((b"ife7\0".as_ptr()) as *mut u8);
__init[13].init_id = (((655 as i32)) as u32);
__init[13].max_clients_num = (((32 as i32)) as u32);
__init[13].clients_num = (0 as u32);
__init[13].queues_num = (((1 as i32)) as u32);
__init[13].queue_entries = (0 as u32);
__init[13].start_padding = (0 as u32);
__init[13].end_padding = (0 as u32);
__init[13].mem_size = (0 as u32);
__init[13].txq_idx_start = (0 as u32);
__init[13].txq_idx_factor = (0 as u32);
__init[13].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[13].skip_fctl_ref = ((0 as i32)) != 0;
__init[14].name = ((b"ife8\0".as_ptr()) as *mut u8);
__init[14].init_id = (((719 as i32)) as u32);
__init[14].max_clients_num = (((32 as i32)) as u32);
__init[14].clients_num = (0 as u32);
__init[14].queues_num = (((1 as i32)) as u32);
__init[14].queue_entries = (0 as u32);
__init[14].start_padding = (0 as u32);
__init[14].end_padding = (0 as u32);
__init[14].mem_size = (0 as u32);
__init[14].txq_idx_start = (0 as u32);
__init[14].txq_idx_factor = (0 as u32);
__init[14].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[14].skip_fctl_ref = ((0 as i32)) != 0;
__init[15].name = ((b"ife9\0".as_ptr()) as *mut u8);
__init[15].init_id = (((783 as i32)) as u32);
__init[15].max_clients_num = (((32 as i32)) as u32);
__init[15].clients_num = (0 as u32);
__init[15].queues_num = (((1 as i32)) as u32);
__init[15].queue_entries = (0 as u32);
__init[15].start_padding = (0 as u32);
__init[15].end_padding = (0 as u32);
__init[15].mem_size = (0 as u32);
__init[15].txq_idx_start = (0 as u32);
__init[15].txq_idx_factor = (0 as u32);
__init[15].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[15].skip_fctl_ref = ((0 as i32)) != 0;
__init[16].name = ((b"ife10\0".as_ptr()) as *mut u8);
__init[16].init_id = (((847 as i32)) as u32);
__init[16].max_clients_num = (((32 as i32)) as u32);
__init[16].clients_num = (0 as u32);
__init[16].queues_num = (((1 as i32)) as u32);
__init[16].queue_entries = (0 as u32);
__init[16].start_padding = (0 as u32);
__init[16].end_padding = (0 as u32);
__init[16].mem_size = (0 as u32);
__init[16].txq_idx_start = (0 as u32);
__init[16].txq_idx_factor = (0 as u32);
__init[16].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[16].skip_fctl_ref = ((0 as i32)) != 0;
__init[17].name = ((b"ife11\0".as_ptr()) as *mut u8);
__init[17].init_id = (((911 as i32)) as u32);
__init[17].max_clients_num = (((32 as i32)) as u32);
__init[17].clients_num = (0 as u32);
__init[17].queues_num = (((1 as i32)) as u32);
__init[17].queue_entries = (0 as u32);
__init[17].start_padding = (0 as u32);
__init[17].end_padding = (0 as u32);
__init[17].mem_size = (0 as u32);
__init[17].txq_idx_start = (0 as u32);
__init[17].txq_idx_factor = (0 as u32);
__init[17].skip_txq_wr_idx = ((1 as i32)) != 0;
__init[17].skip_fctl_ref = ((0 as i32)) != 0;
__init } };
}
pub use __globals::hw_fence_client_types;

// source line 208
unsafe extern "C" fn _lock(mut wait: *mut u64) {
    __kabi_asm_msm_hw_fence_hw_fence_drv_utils_1(((wait) as *mut core::ffi::c_void));
}

// source line 229
unsafe extern "C" fn _unlock_vm(mut drv_data: *mut hw_fence_driver_data, mut lock: *mut u64) {
    let mut lock_val: u64 = 0 as u64;
    __kabi_asm_msm_hw_fence_hw_fence_drv_utils_2(((lock) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    lock_val = (*(lock));
    {
        if (((msm_hw_fence_debug_level) & ((((128 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbglock:%s:%d]unlock: lock_val after:0x%llx\n\0".as_ptr()) as *const u8), ((b"_unlock_vm\0".as_ptr()) as *const u8), (250 as i32), lock_val) };
            }
        }
    }
    if (((lock_val) & ((2 as u64)))) != 0 {
        { let __lp = ((&raw mut ((*(drv_data)).debugfs_data).lock_wake_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            if (((msm_hw_fence_debug_level) & ((((128 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbglock:%s:%d]triggering ipc to unblock SVM lock_val:%llu cnt:%llu\n\0".as_ptr()) as *const u8), ((b"_unlock_vm\0".as_ptr()) as *const u8), (259 as i32), lock_val, ((*(drv_data)).debugfs_data).lock_wake_cnt) };
                }
            }
        }
        hw_fence_ipcc_trigger_signal(drv_data, (*(drv_data)).ipcc_client_pid, (*(drv_data)).ipcc_fctl_vid, (((30 as i32)) as u32));
    }
}

// source line 267
unsafe extern "C" fn _unlock_soccp(mut lock: *mut u64) {
    __kabi_asm_msm_hw_fence_hw_fence_drv_utils_3(((lock) as *mut core::ffi::c_void));
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn global_atomic_store(mut drv_data: *mut hw_fence_driver_data, mut lock: *mut u64, mut val: bool) {
    if val {
        {
            __preempt_count_add((1 as i32));
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        }
        _lock(lock);
    } else {
        if (*(drv_data)).has_soccp {
            _unlock_soccp(lock);
        } else {
            _unlock_vm(drv_data, lock);
        }
        {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            if core::hint::unlikely(__preempt_count_dec_and_test()) {
                preempt_schedule();
            }
        }
    }
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_fence_error_cb(mut hw_fence_client: *mut msm_hw_fence_client, mut ctxt_id: u64, mut seqno: u64, mut hash: u64, mut flags: u64, mut error: u32) -> i32 {
    let mut cb_data: msm_hw_fence_cb_data = core::mem::zeroed::<msm_hw_fence_cb_data>();
    let mut fence: dma_fence = core::mem::zeroed::<dma_fence>();
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        ret = (0 as i32);
        if IS_ERR_OR_NULL(((hw_fence_client) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid client:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_fence_error_cb\0".as_ptr()) as *const u8), (303 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hw_fence_client) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(hw_fence_client)).error_cb_lock)) as *mut mutex));
        if (((!((error) != 0))) || ((!(((*(hw_fence_client)).fence_error_cb).is_some())))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid error:%d fence_error_cb:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_fence_error_cb\0".as_ptr()) as *const u8), (310 as i32), core::ptr::null_mut::<core::ffi::c_void>(), error, (*(hw_fence_client)).fence_error_cb) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (fence).context = ctxt_id;
        (fence).seqno = seqno;
        (fence).flags = flags;
        (fence).error = ((error) as i32);
        (cb_data).fence = (((&raw mut (fence))) as *mut dma_fence);
        (cb_data).data = (*(hw_fence_client)).fence_error_cb_userdata;
        {
            if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]invoking cb for client:%d ctx:%llu seq:%llu flags:%llu e:%u data:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_fence_error_cb\0".as_ptr()) as *const u8), (325 as i32), (*(hw_fence_client)).client_id, ctxt_id, seqno, flags, error, (*(hw_fence_client)).fence_error_cb_userdata) };
                }
            }
        }
        (((*(hw_fence_client)).fence_error_cb).unwrap_unchecked())(((hash) as u32), ((error) as i32), (((((&raw mut (cb_data))) as *mut msm_hw_fence_cb_data)) as *mut core::ffi::c_void));
    } // label: exit
    mutex_unlock((((&raw mut (*(hw_fence_client)).error_cb_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 335
unsafe extern "C" fn _process_fence_error_payload(mut drv_data: *mut hw_fence_driver_data, mut payload: *mut msm_hw_fence_queue_payload) -> i32 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut client_id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((((!(!(drv_data).is_null()))) || ((!(!(payload).is_null()))))) || ((((((*(payload)).r#type) as i32)) != ((2 as i32))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK payload:0x%pK type:%d expected type:%d\n\0".as_ptr()) as *const u8), ((b"_process_fence_error_payload\0".as_ptr()) as *const u8), (344 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, payload, (if !(payload).is_null() { (((*(payload)).r#type) as i32) } else { ((1 as i32)).wrapping_neg() }), (2 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(payload)).client_data) < ((((1 as i32)) as u64)))) || ((((*(payload)).client_data) >= ((((*(drv_data)).clients_num) as u64))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] read invalid client_id:%llu from ctrl rxq min:%u max:%u\n\0".as_ptr()) as *const u8), ((b"_process_fence_error_payload\0".as_ptr()) as *const u8), (352 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(payload)).client_data, (1 as i32), (*(drv_data)).clients_num) };
        return ((22 as i32)).wrapping_neg();
    }
    client_id = (((*(payload)).client_data) as u32);
    {
        if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]ctrl rxq rd: h:%llu ctx:%llu seq:%llu f:%llu e:%u client:%u\n\0".as_ptr()) as *const u8), ((b"_process_fence_error_payload\0".as_ptr()) as *const u8), (358 as i32), (*(payload)).hash, (*(payload)).ctxt_id, (*(payload)).seqno, (*(payload)).flags, (*(payload)).error, client_id) };
            }
        }
    }
    hw_fence_client = (*((*(drv_data)).clients).wrapping_offset((client_id) as isize));
    if (!(!(hw_fence_client).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] processing fence error cb for unregistered client_id:%u\n\0".as_ptr()) as *const u8), ((b"_process_fence_error_payload\0".as_ptr()) as *const u8), (363 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = hw_fence_utils_fence_error_cb(hw_fence_client, (*(payload)).ctxt_id, (*(payload)).seqno, (*(payload)).hash, (*(payload)).flags, (*(payload)).error);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] fence_error_cb failed for client:%u ctx:%llu seq:%llu err:%u\n\0".as_ptr()) as *const u8), ((b"_process_fence_error_payload\0".as_ptr()) as *const u8), (371 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(payload)).ctxt_id, (*(payload)).seqno, (*(payload)).error) };
    }
    return ret;
}

// source line 376
unsafe extern "C" fn _process_init_soccp_payload(mut drv_data: *mut hw_fence_driver_data, mut payload: *mut msm_hw_fence_queue_payload) -> i32 {
    let mut soccp_props: *mut hw_fence_soccp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_soccp);
    if (((((((!(!(drv_data).is_null()))) || ((!((*(drv_data)).has_soccp))))) || ((!(!(payload).is_null()))))) || ((!((((((((*(payload)).r#type) as i32)) == ((3 as i32)))) || ((((((*(payload)).r#type) as i32)) == ((4 as i32))))))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK has_soccp:%d payload:0x%pK type:%d expected:%d\n\0".as_ptr()) as *const u8), ((b"_process_init_soccp_payload\0".as_ptr()) as *const u8), (386 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (((*(drv_data)).has_soccp) as i32) } else { ((1 as i32)).wrapping_neg() }), payload, (if !(payload).is_null() { (((*(payload)).r#type) as i32) } else { ((1 as i32)).wrapping_neg() }), (3 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    soccp_props = (((&raw mut (*(drv_data)).soccp_props)) as *mut hw_fence_soccp);
    if (((((((*(payload)).r#type) as i32)) == ((4 as i32)))) && ((!(((*(soccp_props)).ssr_cnt) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] incorrectly received type:%d when ssr error is not happening\n\0".as_ptr()) as *const u8), ((b"_process_init_soccp_payload\0".as_ptr()) as *const u8), (393 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (((*(payload)).r#type) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]Received ctrlq msg type:%d that soccp is initialized\n\0".as_ptr()) as *const u8), ((b"_process_init_soccp_payload\0".as_ptr()) as *const u8), (397 as i32), (((*(payload)).r#type) as i32)) };
            }
        }
    }
    (*(drv_data)).fctl_ready = ((1 as i32)) != 0;
    __wake_up((((&raw mut (*(soccp_props)).ssr_wait_queue)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 404
unsafe extern "C" fn _process_ctrl_rx_queue(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut payload: msm_hw_fence_queue_payload = core::mem::zeroed::<msm_hw_fence_queue_payload>();
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut read: i32 = (1 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((read) != 0) && (((i) < ((100 as i32)))))) { break '__kf_loop_1; }
            read = hw_fence_read_queue_helper(drv_data, (((((((&raw mut (*(drv_data)).ctrl_queues)) as *mut msm_hw_fence_queue)).wrapping_offset(((1 as i32)) as isize))) as *mut msm_hw_fence_queue), (((&raw mut (payload))) as *mut msm_hw_fence_queue_payload));
            if ((read) < ((0 as i32))) {
                {
                    if (((msm_hw_fence_debug_level) & ((((16 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgq:%s:%d]unable to read ctrl rxq\n\0".as_ptr()) as *const u8), ((b"_process_ctrl_rx_queue\0".as_ptr()) as *const u8), (413 as i32)) };
                        }
                    }
                }
                return (0 as i32);
            }
            match (((((payload).r#type) as i32)) as i128) {
                2 => '__kf_sw_2: {
                    ret = _process_fence_error_payload(drv_data, (((&raw mut (payload))) as *mut msm_hw_fence_queue_payload));
                    break '__kf_sw_2;
                },
                3 | 4 => '__kf_sw_2: {
                    ret = _process_init_soccp_payload(drv_data, (((&raw mut (payload))) as *mut msm_hw_fence_queue_payload));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] received unexpected ctrl queue payload type:%d\n\0".as_ptr()) as *const u8), ((b"_process_ctrl_rx_queue\0".as_ptr()) as *const u8), (425 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (((payload).r#type) as i32)) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
            }
        }
    }
    return ret;
}

// source line 434
unsafe extern "C" fn _process_signaled_client_id(mut drv_data: *mut hw_fence_driver_data, mut client_id: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]Processing signaled client mask id:%d\n\0".as_ptr()) as *const u8), ((b"_process_signaled_client_id\0".as_ptr()) as *const u8), (438 as i32), client_id) };
            }
        }
    }
    match ((client_id) as i128) {
        0 => '__kf_sw_1: {
            ret = _process_ctrl_rx_queue(drv_data);
            break '__kf_sw_1;
        },
        8 | 9 | 10 | 11 | 12 | 13 | 14 => '__kf_sw_1: {
            ret = process_validation_client_loopback(drv_data, client_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unknown mask id:%d\n\0".as_ptr()) as *const u8), ((b"_process_signaled_client_id\0".as_ptr()) as *const u8), (455 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_process_signaled_clients_mask(mut drv_data: *mut hw_fence_driver_data, mut signaled_clients_mask: u64) {
    let mut signaled_client_id: i32 = 0 as i32;
    let mut mask: u64 = 0 as u64;
    {
        signaled_client_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = signaled_client_id; let __nv = (__old).wrapping_add(1); signaled_client_id = __nv; __old }; }
            if !(((signaled_client_id) <= ((14 as i32)))) { break '__kf_loop_1; }
            mask = (((((1 as i32)) << ((signaled_client_id) as u32))) as u64);
            if (((mask) & (signaled_clients_mask))) != 0 {
                {
                    if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]received signaled_client:%d mask:0x%llx\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_process_signaled_clients_mask\0".as_ptr()) as *const u8), (474 as i32), signaled_client_id, signaled_clients_mask) };
                        }
                    }
                }
                if (_process_signaled_client_id(drv_data, signaled_client_id)) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to process signaled_client:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_process_signaled_clients_mask\0".as_ptr()) as *const u8), (478 as i32), core::ptr::null_mut::<core::ffi::c_void>(), signaled_client_id) };
                }
                signaled_clients_mask = ((signaled_clients_mask) & ((!(mask))));
                {
                    if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]signaled_client:%d cleared flags:0x%llx mask:0x%llx\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_process_signaled_clients_mask\0".as_ptr()) as *const u8), (483 as i32), signaled_client_id, signaled_clients_mask, mask) };
                        }
                    }
                }
                if (!((signaled_clients_mask) != 0)) {
                    break '__kf_loop_1;
                }
            }
        }
    }
}

// source line 491
unsafe extern "C" fn _hw_fence_cb(mut irq: i32, mut data: *mut core::ffi::c_void) {
    let mut drv_data: *mut hw_fence_driver_data = ((data) as *mut hw_fence_driver_data);
    let mut clear_flags: u64 = (32767 as u64);
    let mut ret: i32 = 0 as i32;
    if (!(!(drv_data).is_null())) {
        return;
    }
    ret = gh_dbl_read_and_clean((*(drv_data)).rx_dbl, (((&raw mut (clear_flags))) as *mut u64), (0 as u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hw_fence db callback, retrieve flags fail ret:%d\n\0".as_ptr()) as *const u8), ((b"_hw_fence_cb\0".as_ptr()) as *const u8), (502 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return;
    }
    {
        if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]db callback label:%d irq:%d flags:0x%llx qtime:%llu\n\0".as_ptr()) as *const u8), ((b"_hw_fence_cb\0".as_ptr()) as *const u8), (507 as i32), (*(drv_data)).db_label, irq, clear_flags, hw_fence_get_qtime(drv_data)) };
            }
        }
    }
    hw_fence_utils_process_signaled_clients_mask(drv_data, clear_flags);
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_init_virq(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut node: *mut device_node = (*((*(drv_data)).dev)).of_node;
    let mut node_compat: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut compat: *const u8 = ((b"qcom,msm-hw-fence-db\0".as_ptr()) as *const u8);
    let mut ret: i32 = 0 as i32;
    node_compat = of_find_compatible_node(node, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), compat);
    if (!(!(node_compat).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to find dev node with compat:%s\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_virq\0".as_ptr()) as *const u8), (521 as i32), core::ptr::null_mut::<core::ffi::c_void>(), compat) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((node_compat) as *const device_node), ((b"gunyah-label\0".as_ptr()) as *const u8), (((&raw mut (*(drv_data)).db_label)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to find label info %d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_virq\0".as_ptr()) as *const u8), (527 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return ret;
    }
    {
        if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]registering doorbell db_label:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_virq\0".as_ptr()) as *const u8), (531 as i32), (*(drv_data)).db_label) };
            }
        }
    }
    (*(drv_data)).rx_dbl = gh_dbl_rx_register((*(drv_data)).db_label, Some(_hw_fence_cb), ((drv_data) as *mut core::ffi::c_void));
    if IS_ERR_OR_NULL((((*(drv_data)).rx_dbl) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(drv_data)).rx_dbl) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to register doorbell\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_virq\0".as_ptr()) as *const u8), (535 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ret;
    }
    return (0 as i32);
}

// source line 542
unsafe extern "C" fn hw_fence_soccp_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut drv_data: *mut hw_fence_driver_data = ((data) as *mut hw_fence_driver_data);
    let mut mask: u32 = ((hw_fence_ipcc_get_signaled_clients_mask(drv_data)) as u32);
    atomic_or(((mask) as i32), (((&raw mut (*(drv_data)).signaled_clients_mask)) as *mut atomic_t));
    __wake_up((((&raw mut (*(drv_data)).soccp_wait_queue)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (((1 as i32)) as u32);
}

// source line 554
unsafe extern "C" fn hw_fence_soccp_listener(mut data: *mut core::ffi::c_void) -> i32 {
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut mask: u32 = 0 as u32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                drv_data = ((data) as *mut hw_fence_driver_data);
                '__kf_loop_1: while (*(drv_data)).has_soccp {
                    '__kf_loop_2: loop {
                        '__kf_dw_2: {
                            {
                                {
                                }
                            }
                            if ((atomic_read((((((&raw mut (*(drv_data)).signaled_clients_mask)) as *mut atomic_t)) as *const atomic_t))) != ((0 as i32))) {
                                break '__kf_loop_2;
                            }
                            { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
{
}
__ret = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_103: loop {
        __int = prepare_to_wait_event((((&raw mut (*(drv_data)).soccp_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ((atomic_read((((((&raw mut (*(drv_data)).signaled_clients_mask)) as *mut atomic_t)) as *const atomic_t))) != ((0 as i32))) {
            break '__kf_loop_103;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret = __int;
            __kforge_lbl_1 = 1; continue '__kforge_sm_1;
        }
        schedule();
        if ((atomic_read((((((&raw mut (*(drv_data)).signaled_clients_mask)) as *mut atomic_t)) as *const atomic_t))) != ((0 as i32))) {
            break '__kf_loop_103;
        }
    }
}
finish_wait((((&raw mut (*(drv_data)).soccp_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__ret };
                        }
                        if !(((0 as i32)) != 0) { break '__kf_loop_2; }
                    }
                    mask = ((atomic_xchg((((&raw mut (*(drv_data)).signaled_clients_mask)) as *mut atomic_t), (0 as i32))) as u32);
                    if (mask) != 0 {
                        hw_fence_utils_process_signaled_clients_mask(drv_data, ((mask) as u64));
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 570
unsafe extern "C" fn _send_bootup_ctrl_txq_msg(mut drv_data: *mut hw_fence_driver_data, mut payload_type: u32) -> i32 {
    let mut queue: *mut msm_hw_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_queue);
    let mut ret: i32 = 0 as i32;
    let mut cur_ktime: i64 = 0 as i64;
    let mut exp_ktime: i64 = 0 as i64;
    let mut wait_time_jiffies: i64 = 0 as i64;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (*(drv_data)).fctl_ready {
                    return (0 as i32);
                }
                ret = hw_fence_utils_set_power_vote(drv_data, ((1 as i32)) != 0);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to set power vote to send ctrlq message ret:%d\n\0".as_ptr()) as *const u8), ((b"_send_bootup_ctrl_txq_msg\0".as_ptr()) as *const u8), (580 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(((*(drv_data)).soccp_props).is_awake)) {
                    {
                        if (((msm_hw_fence_debug_level) & ((((4 as i32)) as u32)))) != 0 {
                            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x013[hwfence_dbgi:%s:%d]rproc_set_state call failed to wake up soccp\n\0".as_ptr()) as *const u8), ((b"_send_bootup_ctrl_txq_msg\0".as_ptr()) as *const u8), (586 as i32)) };
                            }
                        }
                    }
                    ret = hw_fence_utils_set_power_vote(drv_data, ((0 as i32)) != 0);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to remove power vote for ctrlq msg ret:%d\n\0".as_ptr()) as *const u8), ((b"_send_bootup_ctrl_txq_msg\0".as_ptr()) as *const u8), (589 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                queue = (((((((&raw mut (*(drv_data)).ctrl_queues)) as *mut msm_hw_fence_queue)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_hw_fence_queue);
                ret = hw_fence_update_queue_helper(drv_data, (0 as u32), queue, ((payload_type) as u16), (0 as u64), (0 as u64), (0 as u64), (0 as u64), (0 as u64), (0 as u32), (0 as i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unable to update ctrl txq message\n\0".as_ptr()) as *const u8), ((b"_send_bootup_ctrl_txq_msg\0".as_ptr()) as *const u8), (598 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                    return ret;
                }
                hw_fence_ipcc_trigger_signal(drv_data, (*(drv_data)).ipcc_client_pid, (*(drv_data)).ipcc_fctl_vid, ((hw_fence_ipcc_get_signal_id(drv_data, (0 as u32))) as u32));
                {
                    wait_time_jiffies = ((msecs_to_jiffies((((50 as i32)) as u32))) as i64);
                    exp_ktime = ktime_add_ms(ktime_get(), (((50 as i32)) as u64));
                    '__kf_loop_1: loop {
                        '__kf_dw_1: {
                            ret = (({ let mut __ret: i64 = wait_time_jiffies;
{
    {
    }
}
if (!(({ let mut __cond: bool = (*(drv_data)).fctl_ready;
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = wait_time_jiffies;
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut ((*(drv_data)).soccp_props).ssr_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (*(drv_data)).fctl_ready;
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (*(drv_data)).fctl_ready;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut ((*(drv_data)).soccp_props).ssr_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                            cur_ktime = ktime_get();
                        }
                        if !((((((!((*(drv_data)).fctl_ready))) && (((ret) == ((0 as i32)))))) && (((ktime_compare(((exp_ktime).wrapping_sub(cur_ktime)), ktime_set((0 as i64), (0 as u64)))) > ((0 as i32)))))) { break '__kf_loop_1; }
                    }
                }
                ret = hw_fence_utils_set_power_vote(drv_data, ((0 as i32)) != 0);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to remove power vote for ctrlq msg ret:%d\n\0".as_ptr()) as *const u8), ((b"_send_bootup_ctrl_txq_msg\0".as_ptr()) as *const u8), (611 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
                }
                if (!((*(drv_data)).fctl_ready)) {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to receive ctrlq message for bootup event ret:%d\n\0".as_ptr()) as *const u8), ((b"_send_bootup_ctrl_txq_msg\0".as_ptr()) as *const u8), (614 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
                    ret = ((22 as i32)).wrapping_neg();
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_init_soccp_irq(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut thread: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut irq: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((((!(!(drv_data).is_null()))) || ((!(!((*(drv_data)).dev).is_null()))))) || ((!((*(drv_data)).has_soccp)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK dev:0x%pK has_soccp:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_soccp_irq\0".as_ptr()) as *const u8), (629 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (*(drv_data)).dev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut device) }), (if !(drv_data).is_null() { (((*(drv_data)).has_soccp) as i32) } else { ((1 as i32)).wrapping_neg() })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(drv_data)).soccp_wait_queue)) as *mut wait_queue_head), ((b"&drv_data->soccp_wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    pdev = { {
}
((((((((*(drv_data)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    irq = platform_get_irq(pdev, (0 as u32));
    if ((irq) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to get the irq\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_soccp_irq\0".as_ptr()) as *const u8), (638 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return irq;
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]Registering irq:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_soccp_irq\0".as_ptr()) as *const u8), (641 as i32), irq) };
            }
        }
    }
    ret = devm_request_irq((*(drv_data)).dev, ((irq) as u32), Some(hw_fence_soccp_irq_handler), (((4 as i32)) as u64), ((b"hwfence-driver\0".as_ptr()) as *const u8), ((drv_data) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to register irq:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_soccp_irq\0".as_ptr()) as *const u8), (646 as i32), core::ptr::null_mut::<core::ffi::c_void>(), irq, ret) };
        return ret;
    }
    thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(hw_fence_soccp_listener), ((drv_data) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"msm_hw_fence_soccp_listener\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
    if __kforge_is_err(((thread) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to create thread to process signals received from soccp\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_init_soccp_irq\0".as_ptr()) as *const u8), (653 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((__kforge_ptr_err(((thread) as *const core::ffi::c_void))) as i32);
    }
    (*(drv_data)).soccp_listener_thread = thread;
    return ret;
}

// source line 666
unsafe extern "C" fn _set_intended_soccp_state(mut soccp_props: *mut hw_fence_soccp) -> i32 {
    let mut intended_state: bool = false;
    let mut ret: i32 = 0 as i32;
    intended_state = ((refcount_read((((((&raw mut (*(soccp_props)).usage_cnt)) as *mut refcount_struct)) as *const refcount_struct))) > ((((1 as i32)) as u32)));
    if ((((intended_state) as i32)) == ((((*(soccp_props)).is_awake) as i32))) {
        return (0 as i32);
    }
    if IS_ERR_OR_NULL((((*(soccp_props)).rproc) as *const core::ffi::c_void)) {
        {
            if (((msm_hw_fence_debug_level) & ((((256 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgssr:%s:%d]Cannot set power vote before after_powerup notification\n\0".as_ptr()) as *const u8), ((b"_set_intended_soccp_state\0".as_ptr()) as *const u8), (678 as i32)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = rproc_set_state((*(soccp_props)).rproc, intended_state);
    if (!((ret) != 0)) {
        (*(soccp_props)).is_awake = intended_state;
    }
    return ret;
}

// source line 689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_set_power_vote(mut drv_data: *mut hw_fence_driver_data, mut state: bool) -> i32 {
    let mut soccp_props: *mut hw_fence_soccp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_soccp);
    let mut prev_state: bool = false;
    let mut cur_state: bool = false;
    let mut ret: i32 = 0 as i32;
    if (((!(!(drv_data).is_null()))) || ((!((*(drv_data)).has_soccp)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params: drv_data:0x%pK has_soccp:%d state:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_set_power_vote\0".as_ptr()) as *const u8), (697 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (((*(drv_data)).has_soccp) as i32) } else { ((1 as i32)).wrapping_neg() }), ((state) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    soccp_props = (((&raw mut (*(drv_data)).soccp_props)) as *mut hw_fence_soccp);
    mutex_lock((((&raw mut (*(soccp_props)).rproc_lock)) as *mut mutex));
    if state {
        refcount_inc((((&raw mut (*(soccp_props)).usage_cnt)) as *mut refcount_struct));
    } else {
        if ((refcount_read((((((&raw mut (*(soccp_props)).usage_cnt)) as *mut refcount_struct)) as *const refcount_struct))) == ((((1 as i32)) as u32))) {
            mutex_unlock((((&raw mut (*(soccp_props)).rproc_lock)) as *mut mutex));
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] removing usage cnt that was never set\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_set_power_vote\0".as_ptr()) as *const u8), (708 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            return ((22 as i32)).wrapping_neg();
        }
        refcount_dec((((&raw mut (*(soccp_props)).usage_cnt)) as *mut refcount_struct));
    }
    prev_state = (*(soccp_props)).is_awake;
    ret = _set_intended_soccp_state(soccp_props);
    cur_state = (*(soccp_props)).is_awake;
    mutex_unlock((((&raw mut (*(soccp_props)).rproc_lock)) as *mut mutex));
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]Set power vote prev:%d curr:%d req_state:%d votes:0x%x ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_set_power_vote\0".as_ptr()) as *const u8), (722 as i32), ((prev_state) as i32), ((cur_state) as i32), ((state) as i32), refcount_read((((((&raw mut (*(soccp_props)).usage_cnt)) as *mut refcount_struct)) as *const refcount_struct)), ret) };
            }
        }
    }
    return (0 as i32);
}

// source line 734
unsafe extern "C" fn _set_soccp_rproc(mut soccp_props: *mut hw_fence_soccp, mut ph: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(soccp_props)).rproc_lock)) as *mut mutex));
    if IS_ERR_OR_NULL((((*(soccp_props)).rproc) as *const core::ffi::c_void)) {
        (*(soccp_props)).rproc = rproc_get_by_phandle(ph);
    }
    if IS_ERR_OR_NULL((((*(soccp_props)).rproc) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(soccp_props)).rproc) as *const core::ffi::c_void))) as i32);
        if (!((ret) != 0)) {
            ret = ((22 as i32)).wrapping_neg();
        }
        (*(soccp_props)).rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    }
    mutex_unlock((((&raw mut (*(soccp_props)).rproc_lock)) as *mut mutex));
    return ret;
}

// source line 752
unsafe extern "C" fn hw_fence_notify_ssr(mut nb: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut soccp_props: *mut hw_fence_soccp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_soccp);
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut notify_data: *mut qcom_ssr_notify_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcom_ssr_notify_data);
    let mut payload_type: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        soccp_props = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hw_fence_soccp) };
        drv_data = { {
}
(((((((soccp_props) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((33472 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hw_fence_driver_data) };
        notify_data = ((data) as *mut qcom_ssr_notify_data);
        ret = (0 as i32);
        match ((action) as i128) {
            0 => '__kf_sw_1: {
                {
                    if (((msm_hw_fence_debug_level) & ((((256 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgssr:%s:%d]received soccp starting event\n\0".as_ptr()) as *const u8), ((b"hw_fence_notify_ssr\0".as_ptr()) as *const u8), (763 as i32)) };
                        }
                    }
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                {
                    if (((msm_hw_fence_debug_level) & ((((256 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgssr:%s:%d]received soccp running event\n\0".as_ptr()) as *const u8), ((b"hw_fence_notify_ssr\0".as_ptr()) as *const u8), (766 as i32)) };
                        }
                    }
                }
                ret = _set_soccp_rproc(soccp_props, (*(soccp_props)).rproc_ph);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed getting soccp_rproc:0x%pK ph:%d usage_cnt:0x%x ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_notify_ssr\0".as_ptr()) as *const u8), (772 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(soccp_props)).rproc, (*(soccp_props)).rproc_ph, refcount_read((((((&raw mut (*(soccp_props)).usage_cnt)) as *mut refcount_struct)) as *const refcount_struct)), ret) };
                }
                payload_type = (((if ((*(soccp_props)).ssr_cnt) != 0 { (4 as i32) } else { (3 as i32) })) as u32);
                ret = _send_bootup_ctrl_txq_msg(drv_data, payload_type);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to send ctrlq message for bootup event\n\0".as_ptr()) as *const u8), ((b"hw_fence_notify_ssr\0".as_ptr()) as *const u8), (778 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                    break '__lbl_end;
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                {
                    if (((msm_hw_fence_debug_level) & ((((256 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgssr:%s:%d]received soccp %s event ssr_cnt:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_notify_ssr\0".as_ptr()) as *const u8), (784 as i32), (if ((((*(notify_data)).crashed) as i32)) != 0 { ((b"crashed\0".as_ptr()) as *mut u8) } else { ((b"stopping\0".as_ptr()) as *mut u8) }), (*(soccp_props)).ssr_cnt) };
                        }
                    }
                }
                (*(drv_data)).fctl_ready = ((0 as i32)) != 0;
                { let __lp = ((&raw mut (*(soccp_props)).ssr_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                {
                    if (((msm_hw_fence_debug_level) & ((((256 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbgssr:%s:%d]received soccp offline event\n\0".as_ptr()) as *const u8), ((b"hw_fence_notify_ssr\0".as_ptr()) as *const u8), (790 as i32)) };
                        }
                    }
                }
                mutex_lock((((&raw mut (*(soccp_props)).rproc_lock)) as *mut mutex));
                if (!(IS_ERR_OR_NULL((((*(soccp_props)).rproc) as *const core::ffi::c_void)))) {
                    rproc_put((*(soccp_props)).rproc);
                }
                (*(soccp_props)).rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
                (*(soccp_props)).is_awake = ((0 as i32)) != 0;
                mutex_unlock((((&raw mut (*(soccp_props)).rproc_lock)) as *mut mutex));
                ret = hw_fence_ssr_cleanup_table(drv_data, (*(drv_data)).hw_fences_tbl, (*(drv_data)).hw_fence_table_entries, (2 as u64));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to cleanup hw-fence table for soccp ssr\n\0".as_ptr()) as *const u8), ((b"hw_fence_notify_ssr\0".as_ptr()) as *const u8), (800 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] received unrecognized event %lu\n\0".as_ptr()) as *const u8), ((b"hw_fence_notify_ssr\0".as_ptr()) as *const u8), (803 as i32), core::ptr::null_mut::<core::ffi::c_void>(), action) };
                break '__kf_sw_1;
            },
        }
    } // label: end
    return (if (ret) != 0 { (32770 as i32) } else { (1 as i32) });
    0 as i32
}

// source line 811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_register_soccp_ssr_notifier(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut notifier: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soccp_props: *mut hw_fence_soccp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_soccp);
    let mut ret: i32 = 0 as i32;
    if (((!(!(drv_data).is_null()))) || ((!((*(drv_data)).has_soccp)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK has_soccp:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_register_soccp_ssr_notifier\0".as_ptr()) as *const u8), (819 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (((*(drv_data)).has_soccp) as i32) } else { ((1 as i32)).wrapping_neg() })) };
        return ((22 as i32)).wrapping_neg();
    }
    soccp_props = (((&raw mut (*(drv_data)).soccp_props)) as *mut hw_fence_soccp);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(soccp_props)).rproc_lock)) as *mut mutex), ((b"&soccp_props->rproc_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    refcount_set((((&raw mut (*(soccp_props)).usage_cnt)) as *mut refcount_struct), (1 as i32));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(soccp_props)).ssr_wait_queue)) as *mut wait_queue_head), ((b"&soccp_props->ssr_wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    ((*(soccp_props)).ssr_nb).priority = (1 as i32);
    ((*(soccp_props)).ssr_nb).notifier_call = Some(hw_fence_notify_ssr);
    notifier = qcom_register_ssr_notifier(((b"soccp\0".as_ptr()) as *const u8), (((&raw mut (*(soccp_props)).ssr_nb)) as *mut notifier_block));
    if __kforge_is_err(((notifier) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to register soccp ssr notifier\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_register_soccp_ssr_notifier\0".as_ptr()) as *const u8), (831 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((__kforge_ptr_err(((notifier) as *const core::ffi::c_void))) as i32);
    }
    (*(soccp_props)).ssr_notifier = notifier;
    {
        if (((msm_hw_fence_debug_level) & ((((256 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgssr:%s:%d]registered for soccp ssr notification notifier:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_register_soccp_ssr_notifier\0".as_ptr()) as *const u8), (835 as i32), notifier) };
            }
        }
    }
    ret = _set_soccp_rproc(soccp_props, (*(soccp_props)).rproc_ph);
    if (ret) != 0 {
        {
            if (((msm_hw_fence_debug_level) & ((((4 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgi:%s:%d]failed getting soccp_rproc:0x%pK ph:%d at probe time ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_register_soccp_ssr_notifier\0".as_ptr()) as *const u8), (841 as i32), (*(soccp_props)).rproc, (*(soccp_props)).rproc_ph, ret) };
                }
            }
        }
        return (0 as i32);
    }
    ret = _send_bootup_ctrl_txq_msg(drv_data, (((3 as i32)) as u32));
    if (ret) != 0 {
        if (((msm_hw_fence_debug_level) & ((((4 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgi:%s:%d]can't send ctrl tx queue msg to inform soccp of mem map\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_register_soccp_ssr_notifier\0".as_ptr()) as *const u8), (847 as i32)) };
            }
        }
    }
    return (0 as i32);
}

// source line 852
unsafe extern "C" fn hw_fence_gunyah_share_mem(mut drv_data: *mut hw_fence_driver_data, mut __kw_self: u16, mut peer: u16) -> i32 {
    let mut src_vmlist: [qcom_scm_vmperm; 1] = { let mut __init: [qcom_scm_vmperm; 1] = core::mem::zeroed();
__init[0].vmid = ((__kw_self) as i32);
__init[0].perm = (7 as i32);
__init };
    let mut dst_vmlist: [qcom_scm_vmperm; 2] = { let mut __init: [qcom_scm_vmperm; 2] = core::mem::zeroed();
__init[0].vmid = ((__kw_self) as i32);
__init[0].perm = (6 as i32);
__init[1].vmid = ((peer) as i32);
__init[1].perm = (6 as i32);
__init };
    let mut srcvmids: u64 = 0 as u64;
    let mut dstvmids: u64 = 0 as u64;
    let mut acl: *mut gh_acl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_acl_desc);
    let mut sgl: *mut gh_sgl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_sgl_desc);
    let mut ret: i32 = 0 as i32;
    srcvmids = (((1 as u64)) << ((((*((((&raw mut (src_vmlist))) as *mut qcom_scm_vmperm)).wrapping_offset(((0 as i32)) as isize))).vmid) as u32));
    dstvmids = (((((1 as u64)) << ((((*((((&raw mut (dst_vmlist))) as *mut qcom_scm_vmperm)).wrapping_offset(((0 as i32)) as isize))).vmid) as u32))) | ((((1 as u64)) << ((((*((((&raw mut (dst_vmlist))) as *mut qcom_scm_vmperm)).wrapping_offset(((1 as i32)) as isize))).vmid) as u32))));
    ret = qcom_scm_assign_mem(((*(drv_data)).res).start, resource_size((((((&raw mut (*(drv_data)).res)) as *mut resource)) as *const resource)), (((&raw mut (srcvmids))) as *mut u64), (((((&raw mut (dst_vmlist))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((2 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s: qcom_scm_assign_mem failed addr=0x%llx size=%lu err=%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_gunyah_share_mem\0".as_ptr()) as *const u8), (873 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ((b"hw_fence_gunyah_share_mem\0".as_ptr()) as *const u8), ((*(drv_data)).res).start, (*(drv_data)).size, ret) };
        return ret;
    }
    acl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gh_acl_desc);
    if (!(!(acl).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    sgl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((22 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((22 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gh_sgl_desc);
    if (!(!(sgl).is_null())) {
        kfree(((acl) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*(acl)).n_acl_entries)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(acl)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset(((0 as i32)) as isize))).vmid)) as *mut u16, __kw_self);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(acl)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset(((0 as i32)) as isize))).perms)) as *mut u8, (((6 as u64)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(acl)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset(((1 as i32)) as isize))).vmid)) as *mut u16, peer);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(acl)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset(((1 as i32)) as isize))).perms)) as *mut u8, (((6 as u64)) as u8));
    (*(sgl)).n_sgl_entries = (((1 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(sgl)).sgl_entries)) as *mut gh_sgl_entry)).wrapping_offset(((0 as i32)) as isize))).ipa_base)) as *mut u64, ((*(drv_data)).res).start);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(sgl)).sgl_entries)) as *mut gh_sgl_entry)).wrapping_offset(((0 as i32)) as isize))).size)) as *mut u64, resource_size((((((&raw mut (*(drv_data)).res)) as *mut resource)) as *const resource)));
    ret = ghd_rm_mem_share((0 as u8), (0 as u8), (*(drv_data)).label, acl, sgl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_mem_attr_desc), (((&raw mut (*(drv_data)).memparcel)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s: gh_rm_mem_share failed addr=%llx size=%lu err=%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_gunyah_share_mem\0".as_ptr()) as *const u8), (904 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ((b"hw_fence_gunyah_share_mem\0".as_ptr()) as *const u8), ((*(drv_data)).res).start, (*(drv_data)).size, ret) };
        qcom_scm_assign_mem(((*(drv_data)).res).start, resource_size((((((&raw mut (*(drv_data)).res)) as *mut resource)) as *const resource)), (((&raw mut (dstvmids))) as *mut u64), (((((&raw mut (src_vmlist))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((1 as u64)) as u32));
        ret = ((517 as i32)).wrapping_neg();
    }
    kfree(((acl) as *const core::ffi::c_void));
    kfree(((sgl) as *const core::ffi::c_void));
    return ret;
}

// source line 917
unsafe extern "C" fn _is_mem_shared(mut res: *mut resource) -> i32 {
    return gh_cpusys_vm_get_share_mem_info(res);
}

// source line 926
unsafe extern "C" fn hw_fence_rm_cb(mut nb: *mut notifier_block, mut cmd: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut vm_status_payload: *mut gh_rm_notif_vm_status_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_rm_notif_vm_status_payload);
    let mut drv_data: *mut hw_fence_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_driver_data);
    let mut res: resource = core::mem::zeroed::<resource>();
    let mut peer_vmid: u16 = 0 as u16;
    let mut self_vmid: u16 = 0 as u16;
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        drv_data = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((392 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hw_fence_driver_data) };
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]cmd:0x%lx ++\n\0".as_ptr()) as *const u8), ((b"hw_fence_rm_cb\0".as_ptr()) as *const u8), (937 as i32), cmd) };
                }
            }
        }
        if ((cmd) != ((((1443889160 as i32)) as u64))) {
            break '__lbl_end;
        }
        vm_status_payload = ((data) as *mut gh_rm_notif_vm_status_payload);
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]payload vm_status:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_rm_cb\0".as_ptr()) as *const u8), (942 as i32), ((core::ptr::read_unaligned(((&raw mut (*(vm_status_payload)).vm_status)) as *const u8)) as i32)) };
                }
            }
        }
        if ((((((core::ptr::read_unaligned(((&raw mut (*(vm_status_payload)).vm_status)) as *const u8)) as i32)) != ((2 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(vm_status_payload)).vm_status)) as *const u8)) as i32)) != ((11 as i32))))) {
            break '__lbl_end;
        }
        if (ghd_rm_get_vmid((*(drv_data)).peer_name, (((&raw mut (peer_vmid))) as *mut u16))) != 0 {
            break '__lbl_end;
        }
        if (ghd_rm_get_vmid((((1 as i32)) as u32), (((&raw mut (self_vmid))) as *mut u16))) != 0 {
            break '__lbl_end;
        }
        if ((((peer_vmid) as i32)) != (((core::ptr::read_unaligned(((&raw mut (*(vm_status_payload)).vmid)) as *const u16)) as i32))) {
            break '__lbl_end;
        }
        match ((((core::ptr::read_unaligned(((&raw mut (*(vm_status_payload)).vm_status)) as *const u8)) as i32)) as i128) {
            2 => '__kf_sw_1: {
                ret = _is_mem_shared((((&raw mut (res))) as *mut resource));
                if (ret) != 0 {
                    {
                        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]mem not shared ret:%d, attempt share\n\0".as_ptr()) as *const u8), ((b"hw_fence_rm_cb\0".as_ptr()) as *const u8), (968 as i32), ret) };
                            }
                        }
                    }
                    if (hw_fence_gunyah_share_mem(drv_data, self_vmid, peer_vmid)) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to share memory\n\0".as_ptr()) as *const u8), ((b"hw_fence_rm_cb\0".as_ptr()) as *const u8), (970 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
                    } else {
                        (*(drv_data)).fctl_ready = ((1 as i32)) != 0;
                    }
                } else {
                    if ((((((*(drv_data)).res).start) == ((res).start))) && (((resource_size((((((&raw mut (*(drv_data)).res)) as *mut resource)) as *const resource))) == (resource_size((((((&raw mut (res))) as *mut resource)) as *const resource)))))) {
                        (*(drv_data)).fctl_ready = ((1 as i32)) != 0;
                        {
                            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]mem_ready: add:0x%llx size:%llu ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_rm_cb\0".as_ptr()) as *const u8), (978 as i32), (res).start, resource_size((((((&raw mut (res))) as *mut resource)) as *const resource)), ret) };
                                }
                            }
                        }
                    } else {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] mem-shared:[0x%llx,%llu] expected:[0x%llx,%llu]\n\0".as_ptr()) as *const u8), ((b"hw_fence_rm_cb\0".as_ptr()) as *const u8), (982 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (res).start, resource_size((((((&raw mut (res))) as *mut resource)) as *const resource)), ((*(drv_data)).res).start, resource_size((((((&raw mut (*(drv_data)).res)) as *mut resource)) as *const resource))) };
                    }
                }
                break '__kf_sw_1;
            },
            11 => '__kf_sw_1: {
                {
                    if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                        if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]reset\n\0".as_ptr()) as *const u8), ((b"hw_fence_rm_cb\0".as_ptr()) as *const u8), (987 as i32)) };
                        }
                    }
                }
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 995
unsafe extern "C" fn _register_vm_mem_with_hyp(mut drv_data: *mut hw_fence_driver_data, mut node_compat: *mut device_node) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut notifier_ret: i32 = 0 as i32;
    if (((!(!(drv_data).is_null()))) || ((!(!(node_compat).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params drv_data:0x%pK node_compat:0x%pK\n\0".as_ptr()) as *const u8), ((b"_register_vm_mem_with_hyp\0".as_ptr()) as *const u8), (1002 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, node_compat) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((node_compat) as *const device_node), ((b"gunyah-label\0".as_ptr()) as *const u8), (((&raw mut (*(drv_data)).label)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to find label info %d\n\0".as_ptr()) as *const u8), ((b"_register_vm_mem_with_hyp\0".as_ptr()) as *const u8), (1008 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return ret;
    }
    ret = of_property_read_u32(((node_compat) as *const device_node), ((b"peer-name\0".as_ptr()) as *const u8), (((&raw mut (*(drv_data)).peer_name)) as *mut u32));
    if (ret) != 0 {
        (*(drv_data)).peer_name = (0 as u32);
    }
    ((*(drv_data)).rm_nb).notifier_call = Some(hw_fence_rm_cb);
    ((*(drv_data)).rm_nb).priority = (((2147483647 as u32)) as i32);
    notifier_ret = gh_rm_register_notifier((((&raw mut (*(drv_data)).rm_nb)) as *mut notifier_block));
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]notifier: ret:%d peer_name:%d notifier_ret:%d\n\0".as_ptr()) as *const u8), ((b"_register_vm_mem_with_hyp\0".as_ptr()) as *const u8), (1021 as i32), ret, (*(drv_data)).peer_name, notifier_ret) };
            }
        }
    }
    if (notifier_ret) != 0 {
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
_printk(((b"\x013[hwfence_error:%s:%d][%pS] fail to register notifier ret:%d\n\0".as_ptr()) as *const u8), ((b"_register_vm_mem_with_hyp\0".as_ptr()) as *const u8), (1023 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
        return ((517 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1030
unsafe extern "C" fn _init_soccp_mem(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut shbuf_soccp_va: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(!(drv_data).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params drv_data:0x%pK\n\0".as_ptr()) as *const u8), ((b"_init_soccp_mem\0".as_ptr()) as *const u8), (1037 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32((((*((*(drv_data)).dev)).of_node) as *const device_node), ((b"shbuf_soccp_va\0".as_ptr()) as *const u8), (((&raw mut (shbuf_soccp_va))) as *mut u32));
    if (((ret) != 0) || ((!((shbuf_soccp_va) != 0)))) {
        if !((*(drv_data)).cpu_addr_cookie).is_null() {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] non-static mem allocation w/out soccp_va dt ret:%d val:%d\n\0".as_ptr()) as *const u8), ((b"_init_soccp_mem\0".as_ptr()) as *const u8), (1045 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret, shbuf_soccp_va) };
            return ((22 as i32)).wrapping_neg();
        }
        shbuf_soccp_va = ((((*(drv_data)).res).start) as u32);
    }
    domain = iommu_get_domain_for_dev((*(drv_data)).dev);
    if IS_ERR_OR_NULL(((domain) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to get iommu domain for device ret:%ld\n\0".as_ptr()) as *const u8), ((b"_init_soccp_mem\0".as_ptr()) as *const u8), (1054 as i32), core::ptr::null_mut::<core::ffi::c_void>(), __kforge_ptr_err(((domain) as *const core::ffi::c_void))) };
        return ((__kforge_ptr_err(((domain) as *const core::ffi::c_void))) as i32);
    }
    ret = iommu_map(domain, ((shbuf_soccp_va) as u64), ((*(drv_data)).res).start, (*(drv_data)).size, (7 as i32), (3264 as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to map for soccp smmu phys_addr:0x%llx va:0x%x sz:%lx ret:%d\n\0".as_ptr()) as *const u8), ((b"_init_soccp_mem\0".as_ptr()) as *const u8), (1067 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ((*(drv_data)).res).start, shbuf_soccp_va, (*(drv_data)).size, ret) };
    } else {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]mapped for soccp smmu phys_addr:0x%llx va:0x%x sz:%lx ret:%d\n\0".as_ptr()) as *const u8), ((b"_init_soccp_mem\0".as_ptr()) as *const u8), (1070 as i32), ((*(drv_data)).res).start, shbuf_soccp_va, (*(drv_data)).size, ret) };
            }
        }
    }
    return ret;
}

// source line 1076
unsafe extern "C" fn _alloc_mem_static(mut drv_data: *mut hw_fence_driver_data, mut node_compat: *mut device_node) -> i32 {
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = 0 as i32;
    if (((!(!(drv_data).is_null()))) || ((!(!(node_compat).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK node_compat:0x%pK\n\0".as_ptr()) as *const u8), ((b"_alloc_mem_static\0".as_ptr()) as *const u8), (1082 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, node_compat) };
        return ((22 as i32)).wrapping_neg();
    }
    np = of_parse_phandle(((node_compat) as *const device_node), ((b"shared-buffer\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(np).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to read shared-buffer info\n\0".as_ptr()) as *const u8), ((b"_alloc_mem_static\0".as_ptr()) as *const u8), (1088 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((12 as i32)).wrapping_neg();
    }
    ret = of_address_to_resource(np, (0 as i32), (((&raw mut (*(drv_data)).res)) as *mut resource));
    of_node_put(np);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] of_address_to_resource failed %d\n\0".as_ptr()) as *const u8), ((b"_alloc_mem_static\0".as_ptr()) as *const u8), (1095 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1103
unsafe extern "C" fn _alloc_mem_dynamic(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut events_size: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    if (((!(!(drv_data).is_null()))) || ((!((*(drv_data)).has_soccp)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK has_soccp:%d\n\0".as_ptr()) as *const u8), ((b"_alloc_mem_dynamic\0".as_ptr()) as *const u8), (1109 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (((*(drv_data)).has_soccp) as i32) } else { ((1 as i32)).wrapping_neg() })) };
        return ((22 as i32)).wrapping_neg();
    }
    events_size = (((64000 as u64)) as u32);
    if (((*(drv_data)).used_mem_size) >= ((((!((0 as u32)))).wrapping_sub(events_size)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid used_mem_size:%u events_size:%u\n\0".as_ptr()) as *const u8), ((b"_alloc_mem_dynamic\0".as_ptr()) as *const u8), (1116 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(drv_data)).used_mem_size, events_size) };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((((((*(drv_data)).used_mem_size).wrapping_add(events_size))).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
    (*(drv_data)).cpu_addr_cookie = dma_alloc_attrs((*(drv_data)).dev, ((size) as u64), (((&raw mut ((*(drv_data)).res).start)) as *mut u64), (3264 as u32), (16 as u64));
    if (!(!((*(drv_data)).cpu_addr_cookie).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] memory allocation failed!\n\0".as_ptr()) as *const u8), ((b"_alloc_mem_dynamic\0".as_ptr()) as *const u8), (1124 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((12 as i32)).wrapping_neg();
    }
    ((*(drv_data)).res).end = ((((((*(drv_data)).res).start).wrapping_add(((size) as u64)))).wrapping_sub((((1 as i32)) as u64)));
    ((*(drv_data)).res).name = ((b"hwfence_shbuf\0".as_ptr()) as *const u8);
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]allocated memory start:0x%llx end:0x%llx size:0x%x\n\0".as_ptr()) as *const u8), ((b"_alloc_mem_dynamic\0".as_ptr()) as *const u8), (1131 as i32), ((*(drv_data)).res).start, ((*(drv_data)).res).end, size) };
            }
        }
    }
    return (0 as i32);
}

// source line 1137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_alloc_mem(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut node: *mut device_node = (*((*(drv_data)).dev)).of_node;
    let mut node_compat: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut compat: *const u8 = ((b"qcom,msm-hw-fence-mem\0".as_ptr()) as *const u8);
    let mut ret: i32 = 0 as i32;
    node_compat = of_find_compatible_node(node, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), compat);
    if (((!(!(node_compat).is_null()))) && ((!((*(drv_data)).has_soccp)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to find dev node with compat:%s\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_alloc_mem\0".as_ptr()) as *const u8), (1146 as i32), core::ptr::null_mut::<core::ffi::c_void>(), compat) };
        return ((22 as i32)).wrapping_neg();
    }
    if !(node_compat).is_null() {
        ret = _alloc_mem_static(drv_data, node_compat);
    } else {
        ret = _alloc_mem_dynamic(drv_data);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to allocate static or dynamic memory ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_alloc_mem\0".as_ptr()) as *const u8), (1156 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return ret;
    }
    if (*(drv_data)).has_soccp {
        (*(drv_data)).io_mem_base = memremap(((*(drv_data)).res).start, resource_size((((((&raw mut (*(drv_data)).res)) as *mut resource)) as *const resource)), (((1 as i32)) as u64));
    } else {
        (*(drv_data)).io_mem_base = devm_ioremap_wc((*(drv_data)).dev, ((*(drv_data)).res).start, resource_size((((((&raw mut (*(drv_data)).res)) as *mut resource)) as *const resource)));
    }
    if (!(!((*(drv_data)).io_mem_base).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] ioremap failed!\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_alloc_mem\0".as_ptr()) as *const u8), (1168 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((6 as i32)).wrapping_neg();
    }
    (*(drv_data)).size = resource_size((((((&raw mut (*(drv_data)).res)) as *mut resource)) as *const resource));
    if (((*(drv_data)).size) < ((((*(drv_data)).used_mem_size) as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] 0x%lx size of carved-out memory region less than required size:0x%x\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_alloc_mem\0".as_ptr()) as *const u8), (1174 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(drv_data)).size, (*(drv_data)).used_mem_size) };
        return ((12 as i32)).wrapping_neg();
    }
    memset_io((((*(drv_data)).io_mem_base) as *mut core::ffi::c_void), (0 as i32), (*(drv_data)).size);
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]va:0x%pK start:0x%llx sz:0x%lx name:%s cookie:0x%pK has_soccp:%s\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_alloc_mem\0".as_ptr()) as *const u8), (1182 as i32), (*(drv_data)).io_mem_base, ((*(drv_data)).res).start, (*(drv_data)).size, ((*(drv_data)).res).name, (*(drv_data)).cpu_addr_cookie, (if ((((*(drv_data)).has_soccp) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
            }
        }
    }
    if (*(drv_data)).has_soccp {
        ret = _init_soccp_mem(drv_data);
    } else {
        ret = _register_vm_mem_with_hyp(drv_data, node_compat);
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to share mem with %s cpu_va:0x%pK pa:0x%llx sz:0x%lx name:%s\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_alloc_mem\0".as_ptr()) as *const u8), (1192 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (if ((((*(drv_data)).has_soccp) as i32)) != 0 { ((b"soccp\0".as_ptr()) as *mut u8) } else { ((b"vm\0".as_ptr()) as *mut u8) }), (*(drv_data)).io_mem_base, ((*(drv_data)).res).start, (*(drv_data)).size, ((*(drv_data)).res).name) };
    }
    return ret;
}

// source line 1197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _get_mem_reserve_type(mut r#type: u32) -> *mut u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"HW_FENCE_MEM_RESERVE_CTRL_QUEUE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"HW_FENCE_MEM_RESERVE_LOCKS_REGION\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"HW_FENCE_MEM_RESERVE_TABLE\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"HW_FENCE_MEM_RESERVE_CLIENT_QUEUE\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"HW_FENCE_MEM_RESERVE_EVENTS_BUFF\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"Unknown\0".as_ptr()) as *mut u8);
}

// source line 1216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_reserve_mem(mut drv_data: *mut hw_fence_driver_data, mut r#type: u32, mut phys: *mut u64, mut pa: *mut *mut core::ffi::c_void, mut size: *mut u32, mut client_id: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut start_offset: u32 = 0 as u32;
    let mut remaining_size_bytes: u32 = 0 as u32;
    let mut total_events: u32 = 0 as u32;
    '__lbl_exit: {
        ret = (0 as i32);
        start_offset = (0 as u32);
        match ((r#type) as i128) {
            0 => '__kf_sw_1: {
                start_offset = (0 as u32);
                (*(size)) = (*(drv_data)).hw_fence_mem_ctrl_queues_size;
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                start_offset = (*(drv_data)).hw_fence_mem_ctrl_queues_size;
                (*(size)) = (((((64 as u64)).wrapping_mul((((*(drv_data)).rxq_clients_num) as u64)))) as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                start_offset = (((((((*(drv_data)).hw_fence_mem_ctrl_queues_size) as u64)).wrapping_add((((64 as u64)).wrapping_mul((((*(drv_data)).rxq_clients_num) as u64)))))) as u32);
                (*(size)) = (*(drv_data)).hw_fence_mem_fences_table_size;
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if ((((((client_id) as u32)) >= ((*(drv_data)).clients_num))) || ((!(!(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).r#type).is_null())))) {
                    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unexpected client_id:%d for clients_num:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reserve_mem\0".as_ptr()) as *const u8), (1244 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (*(drv_data)).clients_num) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                start_offset = ((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).start_offset;
                (*(size)) = (*(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).r#type)).mem_size;
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                start_offset = (*(drv_data)).used_mem_size;
                remaining_size_bytes = (((((*(drv_data)).size).wrapping_sub(((start_offset) as u64)))) as u32);
                if ((((((start_offset) as u64)) >= ((*(drv_data)).size))) || (((((remaining_size_bytes) as u64)) < ((64u64))))) {
                    {
                        if (((msm_hw_fence_debug_level) & ((((4 as i32)) as u32)))) != 0 {
                            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x013[hwfence_dbgi:%s:%d]no space for events total_sz:%lu offset:%u evt_sz:%lu\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reserve_mem\0".as_ptr()) as *const u8), (1258 as i32), (*(drv_data)).size, start_offset, (64u64)) };
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                total_events = (({ let __a: u64 = ((remaining_size_bytes) as u64); let __b: u64 = (64u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                if ((total_events) > ((((1000 as i32)) as u32))) {
                    total_events = (((1000 as i32)) as u32);
                }
                (*(size)) = ((((((total_events) as u64)).wrapping_mul((64u64)))) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid mem reserve type:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reserve_mem\0".as_ptr()) as *const u8), (1269 as i32), core::ptr::null_mut::<core::ffi::c_void>(), r#type) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
        if ((((((start_offset).wrapping_add((*(size))))) as u64)) > ((*(drv_data)).size)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] reservation request exceeds total size:%lu\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reserve_mem\0".as_ptr()) as *const u8), (1276 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(drv_data)).size) };
            return ((12 as i32)).wrapping_neg();
        }
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]type:%s (%d) start:0x%llx start_offset:%u size:0x%x\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reserve_mem\0".as_ptr()) as *const u8), (1282 as i32), _get_mem_reserve_type(r#type), r#type, ((*(drv_data)).res).start, start_offset, (*(size))) };
                }
            }
        }
        (*(phys)) = ((((*(drv_data)).res).start).wrapping_add(((start_offset) as u64)));
        (*(pa)) = ((((*(drv_data)).io_mem_base) as *mut u8).wrapping_offset((start_offset) as isize) as *mut core::ffi::c_void);
        {
            if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]phys:0x%llx pa:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_reserve_mem\0".as_ptr()) as *const u8), (1287 as i32), (*(phys)), (*(pa))) };
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 1293
unsafe extern "C" fn _parse_client_queue_dt_props_extra(mut drv_data: *mut hw_fence_driver_data, mut desc: *mut hw_fence_client_type_desc) -> i32 {
    let mut max_idx_from_zero: u32 = 0 as u32;
    let mut payload_size_u32: u32 = 0 as u32;
    let mut name: [u8; 43] = core::mem::zeroed::<[u8; 43]>();
    let mut tmp: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut idx_by_payload: bool = false;
    let mut count: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        payload_size_u32 = (((16 as u64)) as u32);
        idx_by_payload = ((0 as i32)) != 0;
        snprintf((((&raw mut (name))) as *mut u8), (43u64), ((b"qcom,hw-fence-client-type-%s-extra\0".as_ptr()) as *const u8), (*(desc)).name);
        ret = ((of_property_read_bool((((*((*(drv_data)).dev)).of_node) as *const device_node), (((((&raw mut (name))) as *mut u8)) as *const u8))) as i32);
        if (!((ret) != 0)) {
            return (0 as i32);
        }
        count = of_property_count_u32_elems((((*((*(drv_data)).dev)).of_node) as *const device_node), (((((&raw mut (name))) as *mut u8)) as *const u8));
        if ((((count) <= ((0 as i32)))) || (((count) > ((5 as i32))))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid %s extra dt props count:%d\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1311 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, count) };
            return ((22 as i32)).wrapping_neg();
        }
        ret = of_property_read_u32_array((((*((*(drv_data)).dev)).of_node) as *const device_node), (((((&raw mut (name))) as *mut u8)) as *const u8), (((&raw mut (tmp))) as *mut u32), ((count) as u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to read %s extra dt properties ret=%d count=%d\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1318 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, ret, count) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(desc)).start_padding = (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        if ((count) >= ((2 as i32))) {
            (*(desc)).end_padding = (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        }
        if ((count) >= ((3 as i32))) {
            (*(desc)).txq_idx_start = (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
        }
        if ((count) >= ((4 as i32))) {
            if (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) > ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s invalid txq_idx_by_payload prop:%u\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1330 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            idx_by_payload = ((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) != 0;
            (*(desc)).txq_idx_factor = (if (((idx_by_payload) as i32)) != 0 { payload_size_u32 } else { (((1 as i32)) as u32) });
        }
        if ((count) >= ((5 as i32))) {
            if (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) > ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s invalid skip_fctl_ref prop:%u\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1339 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            (*(desc)).skip_fctl_ref = ((1 as i32)) != 0;
        }
        if ((((({ let __a: u64 = (((*(desc)).start_padding) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: u64 = (((*(desc)).end_padding) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || (({ let __a: u64 = (((((*(desc)).start_padding).wrapping_add((*(desc)).end_padding))) as u64); let __b: u64 = (8u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s start_padding:%u end_padding:%u violates mem alignment\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1349 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*(desc)).start_padding, (*(desc)).end_padding) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((((*(desc)).start_padding) as u64)) >= ((((((!((0 as u32)))) as u64)).wrapping_sub((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })).wrapping_mul((((*(desc)).queues_num) as u64))))))))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s client queues_num:%u start_padding:%u will overflow mem_size\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1357 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*(desc)).queues_num, (*(desc)).start_padding) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((((*(desc)).end_padding) as u64)) >= ((((((((!((0 as u32)))) as u64)).wrapping_sub((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })).wrapping_mul((((*(desc)).queues_num) as u64)))))))).wrapping_sub((((*(desc)).start_padding) as u64))))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s client q_num:%u start_p:%u end_p:%u will overflow mem_size\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1365 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*(desc)).queues_num, (*(desc)).start_padding, (*(desc)).end_padding) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        max_idx_from_zero = (if (((idx_by_payload) as i32)) != 0 { (*(desc)).queue_entries } else { (((*(desc)).queue_entries).wrapping_mul(payload_size_u32)) });
        if (((*(desc)).txq_idx_start) >= ((((!((0 as u32)))).wrapping_sub(max_idx_from_zero)))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s txq_idx start:%u by_payload:%s q_entries:%u will overflow txq_idx\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1375 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*(desc)).txq_idx_start, (if (((idx_by_payload) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (*(desc)).queue_entries) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]%s: start_p=%u end_p=%u txq_idx_start:%u idx_by_payload:%s skip_ref:%s\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_extra\0".as_ptr()) as *const u8), (1382 as i32), (*(desc)).name, (*(desc)).start_padding, (*(desc)).end_padding, (*(desc)).txq_idx_start, (if (((idx_by_payload) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (if ((((*(desc)).skip_fctl_ref) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 1388
unsafe extern "C" fn _parse_client_queue_dt_props_indv(mut drv_data: *mut hw_fence_driver_data, mut desc: *mut hw_fence_client_type_desc) -> i32 {
    let mut name: [u8; 37] = core::mem::zeroed::<[u8; 37]>();
    let mut tmp: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut queue_size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    snprintf((((&raw mut (name))) as *mut u8), (37u64), ((b"qcom,hw-fence-client-type-%s\0".as_ptr()) as *const u8), (*(desc)).name);
    ret = of_property_read_u32_array((((*((*(drv_data)).dev)).of_node) as *const device_node), (((((&raw mut (name))) as *mut u8)) as *const u8), (((&raw mut (tmp))) as *mut u32), (((4 as i32)) as u64));
    if (ret) != 0 {
        {
            if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]missing %s client queue entry or invalid ret:%d\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_indv\0".as_ptr()) as *const u8), (1401 as i32), (*(desc)).name, ret) };
                }
            }
        }
        (*(desc)).queue_entries = (*(drv_data)).hw_fence_queue_entries;
    } else {
        (*(desc)).clients_num = (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(desc)).queues_num = (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*(desc)).queue_entries = (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
        if (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) > ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s invalid skip_txq_wr_idx prop:%u\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_indv\0".as_ptr()) as *const u8), (1409 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(desc)).skip_txq_wr_idx = ((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) != 0;
    }
    if (((((((((*(desc)).clients_num) > ((*(desc)).max_clients_num))) || ((!(((*(desc)).queues_num) != 0))))) || ((((*(desc)).queues_num) > ((((2 as i32)) as u32)))))) || ((!(((*(desc)).queue_entries) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s invalid dt: clients_num:%u queues_num:%u, queue_entries:%u\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_indv\0".as_ptr()) as *const u8), (1418 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*(desc)).clients_num, (*(desc)).queues_num, (*(desc)).queue_entries) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = _parse_client_queue_dt_props_extra(drv_data, desc);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s failed to parse extra dt props\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_indv\0".as_ptr()) as *const u8), (1425 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(desc)).queue_entries) as u64)) >= ((67108863 as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s client queue entries:%u will overflow client queue size\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_indv\0".as_ptr()) as *const u8), (1432 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*(desc)).queue_entries) };
        return ((22 as i32)).wrapping_neg();
    }
    queue_size = (((((64u64)).wrapping_mul((((*(desc)).queue_entries) as u64)))) as u32);
    if ((((queue_size) as u64)) >= ({ let __a: u64 = (((4294963200 as u64)).wrapping_sub((((((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })).wrapping_mul((((*(desc)).queues_num) as u64)))))).wrapping_add((((*(desc)).start_padding) as u64)))).wrapping_add((((*(desc)).end_padding) as u64))))); let __b: u64 = (((*(desc)).queues_num) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s client queue_sz:%u start_p:%u end_p:%u will overflow mem size\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_indv\0".as_ptr()) as *const u8), (1441 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, queue_size, (*(desc)).start_padding, (*(desc)).end_padding) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(desc)).mem_size = (((((((((((((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })).wrapping_mul((((*(desc)).queues_num) as u64)))))).wrapping_add(((((queue_size).wrapping_mul((*(desc)).queues_num))) as u64)))).wrapping_add((((*(desc)).start_padding) as u64)))).wrapping_add((((*(desc)).end_padding) as u64)))).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))) as u32);
    if (((*(desc)).mem_size) > ((((1048576 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s client queue mem_size:%u greater than max mem size:%d\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_indv\0".as_ptr()) as *const u8), (1451 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name, (*(desc)).mem_size, (1048576 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]%s: clients=%u q_num=%u q_entries=%u mem_sz=%u skips_wr_ptr:%s\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props_indv\0".as_ptr()) as *const u8), (1457 as i32), (*(desc)).name, (*(desc)).clients_num, (*(desc)).queues_num, (*(desc)).queue_entries, (*(desc)).mem_size, (if ((((*(desc)).skip_txq_wr_idx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
            }
        }
    }
    return (0 as i32);
}

// source line 1462
unsafe extern "C" fn _parse_client_queue_dt_props(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut desc: *mut hw_fence_client_type_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_client_type_desc);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut start_offset: u32 = 0 as u32;
    let mut size: u64 = 0 as u64;
    let mut configurable_clients_num: i32 = (0 as i32);
    (*(drv_data)).rxq_clients_num = (((14 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_1; }
            desc = (((((((&raw mut (hw_fence_client_types))) as *mut hw_fence_client_type_desc)).wrapping_offset((i) as isize))) as *mut hw_fence_client_type_desc);
            ret = _parse_client_queue_dt_props_indv(drv_data, desc);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to initialize %s client queue size properties\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props\0".as_ptr()) as *const u8), (1476 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(desc)).name) };
                return ret;
            }
            if ((((i) >= ((3 as i32)))) && ((((*(desc)).queues_num) == ((((2 as i32)) as u32))))) {
                { let __lp = ((&raw mut (*(drv_data)).rxq_clients_num)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(desc)).clients_num); *__lp = __nv; __nv };
            }
            if ((i) >= ((3 as i32))) {
                { let __old = configurable_clients_num; let __nv = __old.wrapping_add((((*(desc)).clients_num) as i32)); configurable_clients_num = __nv; __nv };
            }
        }
    }
    (*(drv_data)).hw_fence_client_types = (((&raw mut (hw_fence_client_types))) as *mut hw_fence_client_type_desc);
    (*(drv_data)).clients_num = (((((15 as i32)).wrapping_add(configurable_clients_num))) as u32);
    size = (((((*(drv_data)).clients_num) as u64)).wrapping_mul((16u64)));
    (*(drv_data)).hw_fence_client_queue_size = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hw_fence_client_queue_desc);
    if (!(!((*(drv_data)).hw_fence_client_queue_size).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    start_offset = (((((((((((((*(drv_data)).hw_fence_mem_ctrl_queues_size) as u64)).wrapping_add((((64 as u64)).wrapping_mul((((*(drv_data)).rxq_clients_num) as u64)))))).wrapping_add((((*(drv_data)).hw_fence_mem_fences_table_size) as u64)))).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_2; }
            desc = (((((((&raw mut (hw_fence_client_types))) as *mut hw_fence_client_type_desc)).wrapping_offset((i) as isize))) as *mut hw_fence_client_type_desc);
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(desc)).clients_num))) { break '__kf_loop_3; }
                    let mut client_id_ext: u32 = (((*(desc)).init_id).wrapping_add(((j) as u32)));
                    let mut client_id: u32 = hw_fence_utils_get_client_id_priv(drv_data, client_id_ext);
                    (*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize)) = { let mut __init: hw_fence_client_queue_desc = core::mem::zeroed();
__init.r#type = desc;
__init.start_offset = start_offset;
__init };
                    {
                        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]%s client_id_ext:%u client_id:%u start_offset:%u\n\0".as_ptr()) as *const u8), ((b"_parse_client_queue_dt_props\0".as_ptr()) as *const u8), (1514 as i32), (*(desc)).name, client_id_ext, client_id, start_offset) };
                            }
                        }
                    }
                    { let __old = start_offset; let __nv = __old.wrapping_add((*(desc)).mem_size); start_offset = __nv; __nv };
                }
            }
        }
    }
    (*(drv_data)).used_mem_size = start_offset;
    return (0 as i32);
}

// source line 1523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_parse_dt_props(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut size: u64 = 0 as u64;
    let mut val: u32 = (0 as u32);
    let mut soccp_props: *mut hw_fence_soccp = (((&raw mut (*(drv_data)).soccp_props)) as *mut hw_fence_soccp);
    ret = of_property_read_u32((((*((*(drv_data)).dev)).of_node) as *const device_node), ((b"soccp_controller\0".as_ptr()) as *const u8), (((&raw mut (*(soccp_props)).rproc_ph)) as *mut u32));
    if (((!((ret) != 0))) && (((*(soccp_props)).rproc_ph) != 0)) {
        (*(drv_data)).has_soccp = ((1 as i32)) != 0;
    }
    ret = of_property_read_u32((((*((*(drv_data)).dev)).of_node) as *const device_node), ((b"qcom,hw-fence-table-entries\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (((ret) != 0) || ((!((val) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] missing hw fences table entry or invalid ret:%d val:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1538 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret, val) };
        return ret;
    }
    (*(drv_data)).hw_fence_table_entries = val;
    if (((((*(drv_data)).hw_fence_table_entries) as u64)) >= ((33554431 as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] table entries:%u will overflow table size\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1545 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(drv_data)).hw_fence_table_entries) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(drv_data)).hw_fence_mem_fences_table_size = (((((128u64)).wrapping_mul((((*(drv_data)).hw_fence_table_entries) as u64)))) as u32);
    ret = of_property_read_u32((((*((*(drv_data)).dev)).of_node) as *const device_node), ((b"qcom,hw-fence-queue-entries\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (((ret) != 0) || ((!((val) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] missing queue entries table entry or invalid ret:%d val:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1553 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret, val) };
        return ret;
    }
    (*(drv_data)).hw_fence_queue_entries = val;
    if (((((*(drv_data)).hw_fence_queue_entries) as u64)) >= ((67108863 as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] queue entries:%u will overflow ctrl queue size\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1562 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(drv_data)).hw_fence_queue_entries) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(drv_data)).hw_fence_ctrl_queue_size = (((4096 as u64)) as u32);
    if (((((*(drv_data)).hw_fence_ctrl_queue_size) as u64)) >= ({ let __a: u64 = (((((!((0 as u32)))) as u64)).wrapping_sub((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })).wrapping_mul((((2 as i32)) as u64))))))); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] queue size:%u will overflow ctrl queue mem size\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1572 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(drv_data)).hw_fence_ctrl_queue_size) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(drv_data)).hw_fence_mem_ctrl_queues_size = (((((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (64u64) } else { (24u64) })).wrapping_add((((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (192u64) } else { (56u64) })).wrapping_mul((((2 as i32)) as u64)))))).wrapping_add((((((((2 as i32)) as u32)).wrapping_mul((*(drv_data)).hw_fence_ctrl_queue_size))) as u64)))) as u32);
    ret = _parse_client_queue_dt_props(drv_data);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to parse client queue properties\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1583 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((((*(drv_data)).clients_num) as u64)).wrapping_mul((8u64)));
    (*(drv_data)).clients = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut msm_hw_fence_client);
    if (!(!((*(drv_data)).clients).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]table: entries=%u mem_size=%u queue: entries=%u\x08\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1596 as i32), (*(drv_data)).hw_fence_table_entries, (*(drv_data)).hw_fence_mem_fences_table_size, (*(drv_data)).hw_fence_queue_entries) };
            }
        }
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]ctrl queue: size=%u mem_size=%u\x08\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1598 as i32), (*(drv_data)).hw_fence_ctrl_queue_size, (*(drv_data)).hw_fence_mem_ctrl_queues_size) };
            }
        }
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]clients_num: %u, total_mem_size:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1600 as i32), (*(drv_data)).clients_num, (*(drv_data)).used_mem_size) };
            }
        }
    }
    {
        if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]has_soccp:%s\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_parse_dt_props\0".as_ptr()) as *const u8), (1601 as i32), (if ((((*(drv_data)).has_soccp) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) };
            }
        }
    }
    return (0 as i32);
}

// source line 1606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_map_ipcc(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut reg_config: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ret = of_property_read_u32_array((((*((*(drv_data)).dev)).of_node) as *const device_node), ((b"qcom,ipcc-reg\0".as_ptr()) as *const u8), (((&raw mut (reg_config))) as *mut u32), (((2 as i32)) as u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to read ipcc reg: %d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_map_ipcc\0".as_ptr()) as *const u8), (1616 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return ret;
    }
    (*(drv_data)).ipcc_reg_base = (((*((((&raw mut (reg_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    (*(drv_data)).ipcc_size = (*((((&raw mut (reg_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ptr = devm_ioremap((*(drv_data)).dev, (*(drv_data)).ipcc_reg_base, (((*(drv_data)).ipcc_size) as u64));
    if (!(!(ptr).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to ioremap ipcc regs\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_map_ipcc\0".as_ptr()) as *const u8), (1625 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((12 as i32)).wrapping_neg();
    }
    (*(drv_data)).ipcc_io_mem = ptr;
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]mapped address:0x%llx size:0x%x io_mem:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_map_ipcc\0".as_ptr()) as *const u8), (1632 as i32), (*(drv_data)).ipcc_reg_base, (*(drv_data)).ipcc_size, (*(drv_data)).ipcc_io_mem) };
            }
        }
    }
    hw_fence_ipcc_enable_signaling(drv_data);
    return ret;
}

// source line 1639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_map_qtime(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut reg_config: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ret = of_property_read_u32_array((((*((*(drv_data)).dev)).of_node) as *const device_node), ((b"qcom,qtime-reg\0".as_ptr()) as *const u8), (((&raw mut (reg_config))) as *mut u32), (((2 as i32)) as u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to read qtimer reg: %d\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_map_qtime\0".as_ptr()) as *const u8), (1648 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret) };
        return ret;
    }
    (*(drv_data)).qtime_reg_base = (((*((((&raw mut (reg_config))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    (*(drv_data)).qtime_size = (*((((&raw mut (reg_config))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ptr = devm_ioremap((*(drv_data)).dev, (*(drv_data)).qtime_reg_base, (((*(drv_data)).qtime_size) as u64));
    if (!(!(ptr).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to ioremap qtime regs\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_map_qtime\0".as_ptr()) as *const u8), (1657 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((12 as i32)).wrapping_neg();
    }
    (*(drv_data)).qtime_io_mem = ptr;
    return ret;
}

// source line 1666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_get_client_id_priv(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut client_type: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    let mut client_id_priv: u32 = 0 as u32;
    if ((client_id) < ((((15 as i32)) as u32))) {
        return client_id;
    }
    client_type = (((((((3 as i32)) as u32)).wrapping_add({ let __a: u32 = ((client_id).wrapping_sub((((15 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as i32);
    offset = (({ let __a: u32 = ((client_id).wrapping_sub((((15 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    if ((((offset) as u32)) >= (((*((*(drv_data)).hw_fence_client_types).wrapping_offset((client_type) as isize))).clients_num)) {
        return (((975 as i32)) as u32);
    }
    client_id_priv = (((((15 as i32)).wrapping_add(offset))) as u32);
    {
        i = (3 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (client_type))) { break '__kf_loop_1; }
            { let __old = client_id_priv; let __nv = __old.wrapping_add(((*((*(drv_data)).hw_fence_client_types).wrapping_offset((i) as isize))).clients_num); client_id_priv = __nv; __nv };
        }
    }
    return client_id_priv;
}

// source line 1694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_get_queues_num(mut drv_data: *mut hw_fence_driver_data, mut client_id: i32) -> i32 {
    if (((((!(!(drv_data).is_null()))) || (((((client_id) as u32)) >= ((*(drv_data)).clients_num))))) || ((!(!(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).r#type).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid access to client:%d queues_num\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_get_queues_num\0".as_ptr()) as *const u8), (1698 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
        return (0 as i32);
    }
    return (((*(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).r#type)).queues_num) as i32);
}

// source line 1705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_utils_get_skip_fctl_ref(mut drv_data: *mut hw_fence_driver_data, mut client_id: i32) -> i32 {
    if (((((!(!(drv_data).is_null()))) || (((((client_id) as u32)) >= ((*(drv_data)).clients_num))))) || ((!(!(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).r#type).is_null())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid access to client:%d skip_fctl_ref\n\0".as_ptr()) as *const u8), ((b"hw_fence_utils_get_skip_fctl_ref\0".as_ptr()) as *const u8), (1709 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
        return (0 as i32);
    }
    return (((*(((*((*(drv_data)).hw_fence_client_queue_size).wrapping_offset((client_id) as isize))).r#type)).skip_fctl_ref) as i32);
}

