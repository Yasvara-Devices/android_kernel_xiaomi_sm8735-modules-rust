// ===========================================================================
// LAYER 1: Module Core Logic — qdf_mem
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_mem.c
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
    pub static mut qdf_mem_stat: __qdf_mem_stat = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut prealloc_disabled: bool = ((1 as i32)) != 0;
    pub static __param_str_prealloc_disabled: [u8; 18] = [112u8, 114u8, 101u8, 97u8, 108u8, 108u8, 111u8, 99u8, 95u8, 100u8, 105u8, 115u8, 97u8, 98u8, 108u8, 101u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_prealloc_disabled: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_prealloc_disabled))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (prealloc_disabled))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
    pub static mut qdf_mem_debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}
use __globals::qdf_mem_stat;
pub use __globals::prealloc_disabled;
use __globals::__param_str_prealloc_disabled;
use __globals::__param_prealloc_disabled;
use __globals::qdf_mem_debugfs_root;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_prealloc_disabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad prealloc_disabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_malloc_flags: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_malloc_flags ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_prealloc_disabled_config_get: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_prealloc_disabled_config_get ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mempool_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mempool_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mempool_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mempool_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mempool_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mempool_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mempool_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mempool_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_malloc_atomic_fl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_malloc_atomic_fl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_multi_pages_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_multi_pages_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_multi_pages_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_multi_pages_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_multi_pages_zero: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_multi_pages_zero ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mem_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mem_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mem_malloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mem_malloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_aligned_malloc_fl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_aligned_malloc_fl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_multi_page_link: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_multi_page_link ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_copy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_copy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_shared_mem_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_shared_mem_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_copy_toio: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_copy_toio ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_set_io: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_set_io ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_set: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_set ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_move: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_move ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_cmp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_cmp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mem_free_consistent: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mem_free_consistent ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mem_alloc_consistent: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mem_alloc_consistent ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_aligned_mem_alloc_consistent_fl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_aligned_mem_alloc_consistent_fl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_dma_sync_single_for_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_dma_sync_single_for_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_dma_sync_single_for_cpu: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_dma_sync_single_for_cpu ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_exit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_exit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_ether_addr_copy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_ether_addr_copy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_dma_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_dma_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_heap_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_heap_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_skb_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_skb_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_skb_total_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_skb_total_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_skb_max_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_skb_max_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_dp_tx_skb_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_dp_tx_skb_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_dp_rx_skb_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_dp_rx_skb_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_dp_tx_skb_cnt_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_dp_tx_skb_cnt_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_dp_tx_skb_max_cnt_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_dp_tx_skb_max_cnt_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_dp_rx_skb_cnt_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_dp_rx_skb_cnt_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_dp_rx_skb_max_cnt_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_dp_rx_skb_max_cnt_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_dp_tx_skb_max_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_dp_tx_skb_max_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_dp_rx_skb_max_mem_stats_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_dp_rx_skb_max_mem_stats_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_tx_desc_cnt_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_tx_desc_cnt_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_tx_desc_max_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_tx_desc_max_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_tx_desc_cnt_update: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_tx_desc_cnt_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mem_stats_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mem_stats_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mem_valloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mem_valloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_mem_vfree: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_mem_vfree ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_iommu_domain_get_attr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_iommu_domain_get_attr ; .previous");

// source line 510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_malloc_flags() -> i32 {
    if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || ((!(((((preempt_count()) == ((0 as i32)))) && ((!({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }))))))))) || (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(get_current())).rcu_read_lock_nesting)) as *mut i32)) as *const i32)) as *const i32) }) != 0)) {
        return (((2080 as u32)) as i32);
    }
    return (((3264 as u32)) as i32);
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_prealloc_disabled_config_get() -> bool {
    return prealloc_disabled;
}

// source line 1015
unsafe extern "C" fn qdf_mem_debug_debugfs_init() -> u32 {
    return (((11 as i32)) as u32);
}

// source line 1020
unsafe extern "C" fn qdf_mem_debug_debugfs_exit() -> u32 {
    return (((11 as i32)) as u32);
}

// source line 1028
unsafe extern "C" fn qdf_mem_debugfs_exit() {
    debugfs_remove(qdf_mem_debugfs_root);
    qdf_mem_debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 1034
unsafe extern "C" fn qdf_mem_debugfs_init() -> u32 {
    let mut qdf_debugfs_root: *mut dentry = qdf_debugfs_get_root();
    if (!(!(qdf_debugfs_root).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_debugfs_root = debugfs_create_dir(((b"mem\0".as_ptr()) as *const u8), qdf_debugfs_root);
    if (!(!(qdf_mem_debugfs_root).is_null())) {
        return (((16 as i32)) as u32);
    }
    debugfs_create_atomic_t(((b"kmalloc\0".as_ptr()) as *const u8), (((256 as i32)) as u16), qdf_mem_debugfs_root, (((&raw mut (qdf_mem_stat).kmalloc)) as *mut atomic_t));
    debugfs_create_atomic_t(((b"dma\0".as_ptr()) as *const u8), (((256 as i32)) as u16), qdf_mem_debugfs_root, (((&raw mut (qdf_mem_stat).dma)) as *mut atomic_t));
    debugfs_create_atomic_t(((b"skb\0".as_ptr()) as *const u8), (((256 as i32)) as u16), qdf_mem_debugfs_root, (((&raw mut (qdf_mem_stat).skb)) as *mut atomic_t));
    return (0 as u32);
}

// source line 1086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_kmalloc_inc(mut size: u64) {
    qdf_atomic_add(((size) as i32), (((&raw mut (qdf_mem_stat).kmalloc)) as *mut atomic_t));
}

// source line 1091
unsafe extern "C" fn qdf_mem_dma_inc(mut size: u64) {
    qdf_atomic_add(((size) as i32), (((&raw mut (qdf_mem_stat).dma)) as *mut atomic_t));
}

// source line 1097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_skb_inc(mut size: u64) {
    qdf_atomic_add(((size) as i32), (((&raw mut (qdf_mem_stat).skb)) as *mut atomic_t));
}

// source line 1102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_skb_dec(mut size: u64) {
    qdf_atomic_sub(((size) as i32), (((&raw mut (qdf_mem_stat).skb)) as *mut atomic_t));
}

// source line 1107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_skb_total_inc(mut size: u64) {
    let mut skb_mem_max: i32 = (0 as i32);
    qdf_atomic_add(((size) as i32), (((&raw mut (qdf_mem_stat).skb_total)) as *mut atomic_t));
    skb_mem_max = qdf_atomic_read((((&raw mut (qdf_mem_stat).skb_total)) as *mut atomic_t));
    if (((qdf_mem_stat).skb_mem_max) < (skb_mem_max)) {
        (qdf_mem_stat).skb_mem_max = skb_mem_max;
    }
}

// source line 1117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_skb_total_dec(mut size: u64) {
    qdf_atomic_sub(((size) as i32), (((&raw mut (qdf_mem_stat).skb_total)) as *mut atomic_t));
}

// source line 1122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_tx_skb_inc(mut size: u64) {
    let mut curr_dp_tx_skb_mem_max: i32 = (0 as i32);
    qdf_atomic_add(((size) as i32), (((&raw mut (qdf_mem_stat).dp_tx_skb)) as *mut atomic_t));
    curr_dp_tx_skb_mem_max = qdf_atomic_read((((&raw mut (qdf_mem_stat).dp_tx_skb)) as *mut atomic_t));
    if (((qdf_mem_stat).dp_tx_skb_mem_max) < (curr_dp_tx_skb_mem_max)) {
        (qdf_mem_stat).dp_tx_skb_mem_max = curr_dp_tx_skb_mem_max;
    }
}

// source line 1132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_tx_skb_dec(mut size: u64) {
    qdf_atomic_sub(((size) as i32), (((&raw mut (qdf_mem_stat).dp_tx_skb)) as *mut atomic_t));
}

// source line 1137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_rx_skb_inc(mut size: u64) {
    let mut curr_dp_rx_skb_mem_max: i32 = (0 as i32);
    qdf_atomic_add(((size) as i32), (((&raw mut (qdf_mem_stat).dp_rx_skb)) as *mut atomic_t));
    curr_dp_rx_skb_mem_max = qdf_atomic_read((((&raw mut (qdf_mem_stat).dp_rx_skb)) as *mut atomic_t));
    if (((qdf_mem_stat).dp_rx_skb_mem_max) < (curr_dp_rx_skb_mem_max)) {
        (qdf_mem_stat).dp_rx_skb_mem_max = curr_dp_rx_skb_mem_max;
    }
}

// source line 1147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_rx_skb_dec(mut size: u64) {
    qdf_atomic_sub(((size) as i32), (((&raw mut (qdf_mem_stat).dp_rx_skb)) as *mut atomic_t));
}

// source line 1152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_tx_skb_cnt_inc() {
    let mut curr_dp_tx_skb_count_max: i32 = (0 as i32);
    qdf_atomic_add((1 as i32), (((&raw mut (qdf_mem_stat).dp_tx_skb_count)) as *mut atomic_t));
    curr_dp_tx_skb_count_max = qdf_atomic_read((((&raw mut (qdf_mem_stat).dp_tx_skb_count)) as *mut atomic_t));
    if (((qdf_mem_stat).dp_tx_skb_count_max) < (curr_dp_tx_skb_count_max)) {
        (qdf_mem_stat).dp_tx_skb_count_max = curr_dp_tx_skb_count_max;
    }
}

// source line 1163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_tx_skb_cnt_dec() {
    qdf_atomic_sub((1 as i32), (((&raw mut (qdf_mem_stat).dp_tx_skb_count)) as *mut atomic_t));
}

// source line 1168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_rx_skb_cnt_inc() {
    let mut curr_dp_rx_skb_count_max: i32 = (0 as i32);
    qdf_atomic_add((1 as i32), (((&raw mut (qdf_mem_stat).dp_rx_skb_count)) as *mut atomic_t));
    curr_dp_rx_skb_count_max = qdf_atomic_read((((&raw mut (qdf_mem_stat).dp_rx_skb_count)) as *mut atomic_t));
    if (((qdf_mem_stat).dp_rx_skb_count_max) < (curr_dp_rx_skb_count_max)) {
        (qdf_mem_stat).dp_rx_skb_count_max = curr_dp_rx_skb_count_max;
    }
}

// source line 1179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_rx_skb_cnt_dec() {
    qdf_atomic_sub((1 as i32), (((&raw mut (qdf_mem_stat).dp_rx_skb_count)) as *mut atomic_t));
}

// source line 1185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_kmalloc_dec(mut size: u64) {
    qdf_atomic_sub(((size) as i32), (((&raw mut (qdf_mem_stat).kmalloc)) as *mut atomic_t));
}

// source line 1190
#[inline(always)]
unsafe extern "C" fn qdf_mem_dma_dec(mut size: u64) {
    qdf_atomic_sub(((size) as i32), (((&raw mut (qdf_mem_stat).dma)) as *mut atomic_t));
}

// source line 1195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mempool_init(mut osdev: *mut __qdf_device, mut pool_addr: *mut *mut __qdf_mempool_ctxt, mut elem_cnt: i32, mut elem_size: u64, mut flags: u32) -> i32 {
    let mut new_pool: *mut __qdf_mempool_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_mempool_ctxt);
    let mut align: u32 = (((64 as i32)) as u32);
    let mut aligned_pool_mem: u64 = 0 as u64;
    let mut pool_id: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if prealloc_disabled {
        new_pool = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut __qdf_mempool_ctxt);
        if (!(!(new_pool).is_null())) {
            return (2 as i32);
        }
        memset(((new_pool) as *mut core::ffi::c_void), (0 as i32), (64u64));
        (*(new_pool)).flags = flags;
        (*(new_pool)).elem_size = elem_size;
        (*(new_pool)).max_elem = ((elem_cnt) as u32);
        (*(pool_addr)) = new_pool;
        return (0 as i32);
    }
    {
        pool_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((pool_id) < ((64 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(osdev)).mem_pool)) as *mut *mut __qdf_mempool_ctxt)).wrapping_offset((pool_id) as isize))).is_null())) {
                break '__kf_loop_1;
            }
        }
    }
    if ((pool_id) == ((64 as i32))) {
        return ((12 as i32)).wrapping_neg();
    }
    new_pool = { let __lp = ((((((&raw mut (*(osdev)).mem_pool)) as *mut *mut __qdf_mempool_ctxt)).wrapping_offset((pool_id) as isize))) as *mut *mut __qdf_mempool_ctxt; let __v: *mut __qdf_mempool_ctxt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut __qdf_mempool_ctxt); *__lp = __v; __v };
    if (!(!(new_pool).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    memset(((new_pool) as *mut core::ffi::c_void), (0 as i32), (64u64));
    (*(new_pool)).flags = flags;
    (*(new_pool)).pool_id = pool_id;
    (*(new_pool)).elem_size = { let mut __y: i32 = (64 as i32);
(({ let __a: u64 = ((elem_size).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u64))); let __b: u64 = ((__y) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u64))) };
    (*(new_pool)).mem_size = ((((((((elem_cnt) as u64)).wrapping_mul((*(new_pool)).elem_size))).wrapping_add((((if (align) != 0 { ((align).wrapping_sub((((1 as i32)) as u32))) } else { (0 as u32) })) as u64)))) as u32);
    (*(new_pool)).pool_mem = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((*(new_pool)).mem_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((*(new_pool)).mem_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    if (!(!((*(new_pool)).pool_mem).is_null())) {
        kfree(((new_pool) as *const core::ffi::c_void));
        (*((((&raw mut (*(osdev)).mem_pool)) as *mut *mut __qdf_mempool_ctxt)).wrapping_offset((pool_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_mempool_ctxt);
        return ((12 as i32)).wrapping_neg();
    }
    {
        spinlock_check((((&raw mut (*(new_pool)).lock)) as *mut spinlock));
        (*((((&raw mut (*(new_pool)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    aligned_pool_mem = (((((*(new_pool)).pool_mem) as u64)).wrapping_add((if (align) != 0 { { let __a: u64 = (((*(new_pool)).pool_mem) as u64); let __b: u64 = ((align) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b } } else { (0 as u64) })));
    {
        (*((((&raw mut (*(new_pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool_elem);
        (*((((&raw mut (*(new_pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_last = (((&raw mut (*((((&raw mut (*(new_pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_first)) as *mut *mut mempool_elem);
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (elem_cnt))) { break '__kf_loop_2; }
            ((*(((((aligned_pool_mem).wrapping_add((((*(new_pool)).elem_size).wrapping_mul(((i) as u64)))))) as *mut mempool_elem))).mempool_entry).stqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool_elem);
            (*((*((((&raw mut (*(new_pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_last)) = ((((aligned_pool_mem).wrapping_add((((*(new_pool)).elem_size).wrapping_mul(((i) as u64)))))) as *mut mempool_elem);
            (*((((&raw mut (*(new_pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_last = (((&raw mut ((*(((((aligned_pool_mem).wrapping_add((((*(new_pool)).elem_size).wrapping_mul(((i) as u64)))))) as *mut mempool_elem))).mempool_entry).stqe_next)) as *mut *mut mempool_elem);
        }
    }
    (*(new_pool)).free_cnt = ((elem_cnt) as u32);
    (*(pool_addr)) = new_pool;
    return (0 as i32);
}

// source line 1273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mempool_destroy(mut osdev: *mut __qdf_device, mut pool: *mut __qdf_mempool_ctxt) {
    let mut pool_id: i32 = (0 as i32);
    if (!(!(pool).is_null())) {
        return;
    }
    if prealloc_disabled {
        kfree(((pool) as *const core::ffi::c_void));
        return;
    }
    pool_id = (*(pool)).pool_id;
    kfree((((*(pool)).pool_mem) as *const core::ffi::c_void));
    kfree(((pool) as *const core::ffi::c_void));
    (*((((&raw mut (*(osdev)).mem_pool)) as *mut *mut __qdf_mempool_ctxt)).wrapping_offset((pool_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_mempool_ctxt);
}

// source line 1294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mempool_alloc(mut osdev: *mut __qdf_device, mut pool: *mut __qdf_mempool_ctxt) -> *mut core::ffi::c_void {
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(pool).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if prealloc_disabled {
        return __qdf_mem_malloc((*(pool)).elem_size, ((b"__qdf_mempool_alloc\0".as_ptr()) as *const u8), (((1302 as i32)) as u32));
    }
    spin_lock_bh((((&raw mut (*(pool)).lock)) as *mut spinlock));
    buf = (((*((((&raw mut (*(pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_first) as *mut core::ffi::c_void);
    if !(buf).is_null() {
        {
            if (({ let __lp = ((&raw mut (*((((&raw mut (*(pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_first)) as *mut *mut mempool_elem; let __v: *mut mempool_elem = ((*((*((((&raw mut (*(pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_first)).mempool_entry).stqe_next; *__lp = __v; __v }) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool_elem))) {
                (*((((&raw mut (*(pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_last = (((&raw mut (*((((&raw mut (*(pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_first)) as *mut *mut mempool_elem);
            }
        }
        { let __lp = ((&raw mut (*(pool)).free_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    spin_unlock_bh((((&raw mut (*(pool)).lock)) as *mut spinlock));
    return buf;
}

// source line 1319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mempool_free(mut osdev: *mut __qdf_device, mut pool: *mut __qdf_mempool_ctxt, mut buf: *mut core::ffi::c_void) {
    if (!(!(pool).is_null())) {
        return;
    }
    if prealloc_disabled {
        __qdf_mem_free(buf);
        return;
    }
    spin_lock_bh((((&raw mut (*(pool)).lock)) as *mut spinlock));
    { let __lp = ((&raw mut (*(pool)).free_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        ((*(((buf) as *mut mempool_elem))).mempool_entry).stqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mempool_elem);
        (*((*((((&raw mut (*(pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_last)) = ((buf) as *mut mempool_elem);
        (*((((&raw mut (*(pool)).free_list)) as *mut __anon_rec_79481163d462))).stqh_last = (((&raw mut ((*(((buf) as *mut mempool_elem))).mempool_entry).stqe_next)) as *mut *mut mempool_elem);
    }
    spin_unlock_bh((((&raw mut (*(pool)).lock)) as *mut spinlock));
}

// source line 1339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_check_prealloc_leaks() {
    wcnss_check_pool_lists();
}

// source line 1350
unsafe extern "C" fn qdf_might_be_prealloc(mut ptr: *mut core::ffi::c_void) -> bool {
    if ((ksize(((ptr) as *const core::ffi::c_void))) > ((((8192 as i32)) as u64))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 1368
unsafe extern "C" fn qdf_mem_prealloc_get(mut size: u64) -> *mut core::ffi::c_void {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((size) <= ((((8192 as i32)) as u64))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    ptr = wcnss_prealloc_get(size);
    if (!(!(ptr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    memset(ptr, (0 as i32), size);
    return ptr;
}

// source line 1384
#[inline(always)]
unsafe extern "C" fn qdf_mem_prealloc_put(mut ptr: *mut core::ffi::c_void) -> bool {
    return (wcnss_prealloc_put(ptr)) != 0;
}

// source line 1850
unsafe extern "C" fn qdf_mem_debug_init() {
}

// source line 1852
unsafe extern "C" fn qdf_mem_debug_exit() {
}

// source line 1854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_malloc_atomic_fl(mut size: u64, mut func: *const u8, mut line: u32) -> *mut core::ffi::c_void {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((!((size) != 0))) || (((size) > ((((4194304 as i32)) as u64))))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Cannot malloc %zu bytes @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    ptr = qdf_mem_prealloc_get(size);
    if !(ptr).is_null() {
        return ptr;
    }
    ptr = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    if (!(!(ptr).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to malloc %zuB @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    qdf_mem_kmalloc_inc(ksize(((ptr) as *const core::ffi::c_void)));
    return ptr;
}

// source line 1882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_multi_pages_alloc(mut osdev: *mut __qdf_device, mut pages: *mut qdf_mem_multi_page_t, mut element_size: u64, mut element_num: u32, mut memctxt: u64, mut cacheable: bool) {
    let mut page_idx: u16 = 0 as u16;
    let mut dma_pages: *mut qdf_mem_dma_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
    let mut cacheable_pages: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut i: u16 = 0 as u16;
    '__lbl_out_fail: {
        '__lbl_page_alloc_fail: {
            cacheable_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
            if (!(((*(pages)).page_size) != 0)) {
                (*(pages)).page_size = (4096 as u64);
            }
            (*(pages)).num_element_per_page = (({ let __a: u64 = (*(pages)).page_size; let __b: u64 = element_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
            if (!(((*(pages)).num_element_per_page) != 0)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid page %d or element size %d\0".as_ptr()) as *const u8), ((b"qdf_mem_multi_pages_alloc\0".as_ptr()) as *const u8), (((*(pages)).page_size) as i32), ((element_size) as i32));
                break '__lbl_out_fail;
            }
            (*(pages)).num_pages = (({ let __a: u32 = element_num; let __b: u32 = (((*(pages)).num_element_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
            if ({ let __a: u32 = element_num; let __b: u32 = (((*(pages)).num_element_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                { let __lp = ((&raw mut (*(pages)).num_pages)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if cacheable {
                (*(pages)).cacheable_pages = ((__qdf_mem_malloc((((((*(pages)).num_pages) as u64)).wrapping_mul((8u64))), ((b"qdf_mem_multi_pages_alloc\0".as_ptr()) as *const u8), (((1909 as i32)) as u32))) as *mut *mut core::ffi::c_void);
                if (!(!((*(pages)).cacheable_pages).is_null())) {
                    break '__lbl_out_fail;
                }
                cacheable_pages = (*(pages)).cacheable_pages;
                {
                    page_idx = (0 as u16);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old }; }
                        if !(((((page_idx) as i32)) < ((((*(pages)).num_pages) as i32)))) { break '__kf_loop_1; }
                        (*(cacheable_pages).wrapping_offset((page_idx) as isize)) = __qdf_mem_malloc((*(pages)).page_size, ((b"qdf_mem_multi_pages_alloc\0".as_ptr()) as *const u8), (((1916 as i32)) as u32));
                        if (!(!((*(cacheable_pages).wrapping_offset((page_idx) as isize))).is_null())) {
                            break '__lbl_page_alloc_fail;
                        }
                    }
                }
                (*(pages)).dma_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
            } else {
                (*(pages)).dma_pages = ((__qdf_mem_malloc((((((*(pages)).num_pages) as u64)).wrapping_mul((24u64))), ((b"qdf_mem_multi_pages_alloc\0".as_ptr()) as *const u8), (((1923 as i32)) as u32))) as *mut qdf_mem_dma_page_t);
                if (!(!((*(pages)).dma_pages).is_null())) {
                    break '__lbl_out_fail;
                }
                dma_pages = (*(pages)).dma_pages;
                {
                    page_idx = (0 as u16);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old }; }
                        if !(((((page_idx) as i32)) < ((((*(pages)).num_pages) as i32)))) { break '__kf_loop_2; }
                        (*(dma_pages)).page_v_addr_start = ((__qdf_mem_alloc_consistent(osdev, (((*(osdev)).dev) as *mut core::ffi::c_void), (*(pages)).page_size, (((&raw mut (*(dma_pages)).page_p_addr)) as *mut u64), ((b"qdf_mem_multi_pages_alloc\0".as_ptr()) as *const u8), (((1932 as i32)) as u32))) as *mut u8);
                        if (!(!((*(dma_pages)).page_v_addr_start).is_null())) {
                            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dmaable page alloc fail pi %d\0".as_ptr()) as *const u8), ((b"qdf_mem_multi_pages_alloc\0".as_ptr()) as *const u8), ((page_idx) as i32));
                            break '__lbl_page_alloc_fail;
                        }
                        (*(dma_pages)).page_v_addr_end = ((*(dma_pages)).page_v_addr_start).wrapping_offset(((*(pages)).page_size) as isize);
                        { let __old = dma_pages; let __nv = (__old).wrapping_offset(1); dma_pages = __nv; __old };
                    }
                }
                (*(pages)).cacheable_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
            }
            return;
        } // label: page_alloc_fail
        if cacheable {
            {
                i = (0 as u16);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((page_idx) as i32)))) { break '__kf_loop_3; }
                    __qdf_mem_free((*((*(pages)).cacheable_pages).wrapping_offset((i) as isize)));
                }
            }
            __qdf_mem_free((((*(pages)).cacheable_pages) as *mut core::ffi::c_void));
        } else {
            dma_pages = (*(pages)).dma_pages;
            {
                i = (0 as u16);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((page_idx) as i32)))) { break '__kf_loop_4; }
                    __qdf_mem_free_consistent(osdev, (((*(osdev)).dev) as *mut core::ffi::c_void), (*(pages)).page_size, (((*(dma_pages)).page_v_addr_start) as *mut core::ffi::c_void), (*(dma_pages)).page_p_addr, memctxt);
                    { let __old = dma_pages; let __nv = (__old).wrapping_offset(1); dma_pages = __nv; __old };
                }
            }
            __qdf_mem_free((((*(pages)).dma_pages) as *mut core::ffi::c_void));
        }
    } // label: out_fail
    (*(pages)).cacheable_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    (*(pages)).dma_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
    (*(pages)).num_pages = (0 as u16);
    return;
}

// source line 2094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_multi_pages_free(mut osdev: *mut __qdf_device, mut pages: *mut qdf_mem_multi_page_t, mut memctxt: u64, mut cacheable: bool) {
    let mut page_idx: u32 = 0 as u32;
    let mut dma_pages: *mut qdf_mem_dma_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
    if (!(((*(pages)).page_size) != 0)) {
        (*(pages)).page_size = (4096 as u64);
    }
    if cacheable {
        {
            page_idx = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old }; }
                if !(((page_idx) < ((((*(pages)).num_pages) as u32)))) { break '__kf_loop_1; }
                __qdf_mem_free((*((*(pages)).cacheable_pages).wrapping_offset((page_idx) as isize)));
            }
        }
        __qdf_mem_free((((*(pages)).cacheable_pages) as *mut core::ffi::c_void));
    } else {
        dma_pages = (*(pages)).dma_pages;
        {
            page_idx = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old }; }
                if !(((page_idx) < ((((*(pages)).num_pages) as u32)))) { break '__kf_loop_2; }
                __qdf_mem_free_consistent(osdev, (((*(osdev)).dev) as *mut core::ffi::c_void), (*(pages)).page_size, (((*(dma_pages)).page_v_addr_start) as *mut core::ffi::c_void), (*(dma_pages)).page_p_addr, memctxt);
                { let __old = dma_pages; let __nv = (__old).wrapping_offset(1); dma_pages = __nv; __old };
            }
        }
        __qdf_mem_free((((*(pages)).dma_pages) as *mut core::ffi::c_void));
    }
    (*(pages)).cacheable_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    (*(pages)).dma_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
    (*(pages)).num_pages = (0 as u16);
    return;
}

// source line 2170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_multi_pages_zero(mut pages: *mut qdf_mem_multi_page_t, mut cacheable: bool) {
    let mut page_idx: u32 = 0 as u32;
    let mut dma_pages: *mut qdf_mem_dma_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
    if (!(((*(pages)).page_size) != 0)) {
        (*(pages)).page_size = (4096 as u64);
    }
    if cacheable {
        {
            page_idx = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old }; }
                if !(((page_idx) < ((((*(pages)).num_pages) as u32)))) { break '__kf_loop_1; }
                qdf_mem_zero((*((*(pages)).cacheable_pages).wrapping_offset((page_idx) as isize)), (((*(pages)).page_size) as u32));
            }
        }
    } else {
        dma_pages = (*(pages)).dma_pages;
        {
            page_idx = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old }; }
                if !(((page_idx) < ((((*(pages)).num_pages) as u32)))) { break '__kf_loop_2; }
                qdf_mem_zero((((*(dma_pages)).page_v_addr_start) as *mut core::ffi::c_void), (((*(pages)).page_size) as u32));
                { let __old = dma_pages; let __nv = (__old).wrapping_offset(1); dma_pages = __nv; __old };
            }
        }
    }
}

// source line 2195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mem_free(mut ptr: *mut core::ffi::c_void) {
    if (!(!(ptr).is_null())) {
        return;
    }
    if qdf_might_be_prealloc(ptr) {
        if qdf_mem_prealloc_put(ptr) {
            return;
        }
    }
    qdf_mem_kmalloc_dec(ksize(((ptr) as *const core::ffi::c_void)));
    kfree(((ptr) as *const core::ffi::c_void));
}

// source line 2212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mem_malloc(mut size: u64, mut func: *const u8, mut line: u32) -> *mut core::ffi::c_void {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((!((size) != 0))) || (((size) > ((((4194304 as i32)) as u64))))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Cannot malloc %zu bytes @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    ptr = qdf_mem_prealloc_get(size);
    if !(ptr).is_null() {
        return ptr;
    }
    ptr = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, ((qdf_mem_malloc_flags()) as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, ((qdf_mem_malloc_flags()) as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    if (!(!(ptr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    qdf_mem_kmalloc_inc(ksize(((ptr) as *const core::ffi::c_void)));
    return ptr;
}

// source line 2264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_aligned_malloc_fl(mut size: *mut u32, mut vaddr_unaligned: *mut *mut core::ffi::c_void, mut paddr_unaligned: *mut u64, mut paddr_aligned: *mut u64, mut align: u32, mut func: *const u8, mut line: u32) -> *mut core::ffi::c_void {
    let mut vaddr_aligned: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut align_alloc_size: u32 = 0 as u32;
    (*(vaddr_unaligned)) = __qdf_mem_malloc((((*(size))) as u64), func, line);
    if (!(!((*(vaddr_unaligned))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to alloc %uB @ %s:%d\0".as_ptr()) as *const u8), ((b"qdf_aligned_malloc_fl\0".as_ptr()) as *const u8), (*(size)), func, line);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(paddr_unaligned)) = virt_to_phys((((*(vaddr_unaligned))) as *const core::ffi::c_void));
    if ((((*(paddr_unaligned))) & (((((align).wrapping_sub((((1 as i32)) as u32)))) as u64)))) != 0 {
        align_alloc_size = (((((*(size))).wrapping_add(align))).wrapping_sub((((1 as i32)) as u32)));
        __qdf_mem_free((*(vaddr_unaligned)));
        (*(vaddr_unaligned)) = __qdf_mem_malloc(((align_alloc_size) as u64), func, line);
        if (!(!((*(vaddr_unaligned))).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to alloc %uB @ %s:%d\0".as_ptr()) as *const u8), ((b"qdf_aligned_malloc_fl\0".as_ptr()) as *const u8), align_alloc_size, func, line);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        (*(paddr_unaligned)) = virt_to_phys((((*(vaddr_unaligned))) as *const core::ffi::c_void));
        (*(size)) = align_alloc_size;
    }
    (*(paddr_aligned)) = (((((*(paddr_unaligned))).wrapping_add(((((align) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((align) as u64)).wrapping_sub((((1 as i32)) as u64)))))));
    vaddr_aligned = (((((((*(vaddr_unaligned))) as u64)).wrapping_add((((*(paddr_aligned))).wrapping_sub((*(paddr_unaligned))))))) as *mut core::ffi::c_void);
    return vaddr_aligned;
}

// source line 2359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_multi_page_link(mut osdev: *mut __qdf_device, mut pages: *mut qdf_mem_multi_page_t, mut elem_size: u32, mut elem_count: u32, mut cacheable: u8) -> i32 {
    let mut i: u16 = 0 as u16;
    let mut i_int: u16 = 0 as u16;
    let mut page_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut c_elem: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut num_link: u32 = (0 as u32);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(pages)).num_pages) as i32)))) { break '__kf_loop_1; }
            if (cacheable) != 0 {
                page_info = (*((*(pages)).cacheable_pages).wrapping_offset((i) as isize));
            } else {
                page_info = ((((*((*(pages)).dma_pages).wrapping_offset((i) as isize))).page_v_addr_start) as *mut core::ffi::c_void);
            }
            if (!(!(page_info).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            c_elem = ((page_info) as *mut *mut core::ffi::c_void);
            {
                i_int = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i_int; let __nv = (__old).wrapping_add(1); i_int = __nv; __old }; }
                    if !(((((i_int) as i32)) < ((((*(pages)).num_element_per_page) as i32)))) { break '__kf_loop_2; }
                    if ((((i_int) as i32)) == ((((((*(pages)).num_element_per_page) as i32)).wrapping_sub((1 as i32))))) {
                        if ((((((i) as i32)).wrapping_add((1 as i32)))) == ((((*(pages)).num_pages) as i32))) {
                            break '__kf_loop_2;
                        }
                        if (cacheable) != 0 {
                            (*(c_elem)) = (*((*(pages)).cacheable_pages).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize));
                        } else {
                            (*(c_elem)) = ((((*((*(pages)).dma_pages).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize))).page_v_addr_start) as *mut core::ffi::c_void);
                        }
                        { let __old = num_link; let __nv = (__old).wrapping_add(1); num_link = __nv; __old };
                        break '__kf_loop_2;
                    } else {
                        (*(c_elem)) = (((((c_elem) as *mut u8)).wrapping_offset((elem_size) as isize)) as *mut core::ffi::c_void);
                    }
                    { let __old = num_link; let __nv = (__old).wrapping_add(1); num_link = __nv; __old };
                    c_elem = (((*(c_elem))) as *mut *mut core::ffi::c_void);
                    if ((num_link) == (((elem_count).wrapping_sub((((1 as i32)) as u32))))) {
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
    if !(c_elem).is_null() {
        (*(c_elem)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (0 as i32);
}

// source line 2412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_copy(mut dst_addr: *mut core::ffi::c_void, mut src_addr: *const core::ffi::c_void, mut num_bytes: u32) {
    if (!((num_bytes) != 0)) {
        return;
    }
    {
        if (!(!(dst_addr).is_null())) {
        }
    }
    {
        if (!(!(src_addr).is_null())) {
        }
    }
    if (((!(!(dst_addr).is_null()))) || ((!(!(src_addr).is_null())))) {
        return;
    }
    memcpy(dst_addr, src_addr, ((num_bytes) as u64));
}

// source line 2427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_shared_mem_alloc(mut osdev: *mut __qdf_device, mut size: u32) -> *mut qdf_shared_mem {
    let mut shared_mem: *mut qdf_shared_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_shared_mem);
    let mut dma_addr: u64 = 0 as u64;
    let mut paddr: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    shared_mem = ((__qdf_mem_malloc((64u64), ((b"qdf_mem_shared_mem_alloc\0".as_ptr()) as *const u8), (((2433 as i32)) as u32))) as *mut qdf_shared_mem);
    if (!(!(shared_mem).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_shared_mem);
    }
    (*(shared_mem)).vaddr = __qdf_mem_alloc_consistent(osdev, (((*(osdev)).dev) as *mut core::ffi::c_void), ((size) as u64), qdf_mem_get_dma_addr_ptr(osdev, (((&raw mut (*(shared_mem)).mem_info)) as *mut __qdf_shared_mem_info)), ((b"qdf_mem_shared_mem_alloc\0".as_ptr()) as *const u8), (((2439 as i32)) as u32));
    if (!(!((*(shared_mem)).vaddr).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate DMA memory for shared resource\0".as_ptr()) as *const u8), ((b"qdf_mem_shared_mem_alloc\0".as_ptr()) as *const u8));
        __qdf_mem_free(((shared_mem) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_shared_mem);
    }
    qdf_mem_set_dma_size(osdev, (((&raw mut (*(shared_mem)).mem_info)) as *mut __qdf_shared_mem_info), size);
    size = qdf_mem_get_dma_size(osdev, (((&raw mut (*(shared_mem)).mem_info)) as *mut __qdf_shared_mem_info));
    qdf_mem_zero((*(shared_mem)).vaddr, size);
    dma_addr = qdf_mem_get_dma_addr(osdev, (((&raw mut (*(shared_mem)).mem_info)) as *mut __qdf_shared_mem_info));
    paddr = qdf_mem_paddr_from_dmaaddr(osdev, dma_addr);
    qdf_mem_set_dma_pa(osdev, (((&raw mut (*(shared_mem)).mem_info)) as *mut __qdf_shared_mem_info), paddr);
    ret = qdf_mem_dma_get_sgtable((*(osdev)).dev, (((((&raw mut (*(shared_mem)).sgtable)) as *mut sg_table)) as *mut core::ffi::c_void), (*(shared_mem)).vaddr, dma_addr, ((size) as u64));
    if (ret) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DMA sgtable\0".as_ptr()) as *const u8), ((b"qdf_mem_shared_mem_alloc\0".as_ptr()) as *const u8));
        __qdf_mem_free_consistent(osdev, (((*(osdev)).dev) as *mut core::ffi::c_void), ((*(shared_mem)).mem_info).size, (*(shared_mem)).vaddr, dma_addr, (*(shared_mem)).memctx);
        __qdf_mem_free(((shared_mem) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_shared_mem);
    }
    qdf_dma_get_sgtable_dma_addr((((&raw mut (*(shared_mem)).sgtable)) as *mut sg_table));
    return shared_mem;
}

// source line 2475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_copy_toio(mut dst_addr: *mut core::ffi::c_void, mut src_addr: *const core::ffi::c_void, mut num_bytes: u32) {
    if (((0 as u32)) == (num_bytes)) {
        return;
    }
    if (((!(!(dst_addr).is_null()))) || ((!(!(src_addr).is_null())))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s called with NULL parameter, source:%pK destination:%pK\0".as_ptr()) as *const u8), ((b"qdf_mem_copy_toio\0".as_ptr()) as *const u8), src_addr, dst_addr);
        {
            {
            }
        }
        return;
    }
    memcpy_toio(((dst_addr) as *mut core::ffi::c_void), src_addr, ((num_bytes) as u64));
}

// source line 2494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_set_io(mut ptr: *mut core::ffi::c_void, mut num_bytes: u32, mut value: u32) {
    if (!(!(ptr).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s called with NULL parameter ptr\0".as_ptr()) as *const u8), ((b"qdf_mem_set_io\0".as_ptr()) as *const u8), ((b"qdf_mem_set_io\0".as_ptr()) as *const u8));
        return;
    }
    memset_io(((ptr) as *mut core::ffi::c_void), ((value) as i32), ((num_bytes) as u64));
}

// source line 2505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_set(mut ptr: *mut core::ffi::c_void, mut num_bytes: u32, mut value: u32) {
    {
        if (!(!(ptr).is_null())) {
        }
    }
    if (!(!(ptr).is_null())) {
        return;
    }
    memset(ptr, ((value) as i32), ((num_bytes) as u64));
}

// source line 2515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_move(mut dst_addr: *mut core::ffi::c_void, mut src_addr: *const core::ffi::c_void, mut num_bytes: u32) {
    if (!((num_bytes) != 0)) {
        return;
    }
    {
        if (!(!(dst_addr).is_null())) {
        }
    }
    {
        if (!(!(src_addr).is_null())) {
        }
    }
    if (((!(!(dst_addr).is_null()))) || ((!(!(src_addr).is_null())))) {
        return;
    }
    memmove(dst_addr, src_addr, ((num_bytes) as u64));
}

// source line 2530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_cmp(mut left: *const core::ffi::c_void, mut right: *const core::ffi::c_void, mut size: u64) -> i32 {
    {
        if (!(!(left).is_null())) {
        }
    }
    {
        if (!(!(right).is_null())) {
        }
    }
    return memcmp(left, right, size);
}

// source line 2695
#[inline(always)]
unsafe extern "C" fn qdf_mem_dma_alloc(mut osdev: *mut __qdf_device, mut dev: *mut core::ffi::c_void, mut size: u64, mut paddr: *mut u64) -> *mut core::ffi::c_void {
    return dma_alloc_coherent(((dev) as *mut device), size, paddr, ((qdf_mem_malloc_flags()) as u32));
}

// source line 2711
#[inline(always)]
unsafe extern "C" fn qdf_mem_dma_free(mut dev: *mut core::ffi::c_void, mut size: u64, mut vaddr: *mut core::ffi::c_void, mut paddr: u64) {
    dma_free_coherent(((dev) as *mut device), size, vaddr, paddr);
}

// source line 2814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mem_free_consistent(mut osdev: *mut __qdf_device, mut dev: *mut core::ffi::c_void, mut size: u64, mut vaddr: *mut core::ffi::c_void, mut paddr: u64, mut memctx: u64) {
    qdf_mem_dma_dec(size);
    qdf_mem_dma_free(dev, size, vaddr, paddr);
}

// source line 2824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mem_alloc_consistent(mut osdev: *mut __qdf_device, mut dev: *mut core::ffi::c_void, mut size: u64, mut paddr: *mut u64, mut func: *const u8, mut line: u32) -> *mut core::ffi::c_void {
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((!((size) != 0))) || (((size) > ((((4194304 as i32)) as u64))))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Cannot malloc %zu bytes @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    vaddr = qdf_mem_dma_alloc(osdev, dev, size, paddr);
    if !(vaddr).is_null() {
        qdf_mem_dma_inc(size);
    }
    return vaddr;
}

// source line 2846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_aligned_mem_alloc_consistent_fl(mut osdev: *mut __qdf_device, mut size: *mut u32, mut vaddr_unaligned: *mut *mut core::ffi::c_void, mut paddr_unaligned: *mut u64, mut paddr_aligned: *mut u64, mut align: u32, mut func: *const u8, mut line: u32) -> *mut core::ffi::c_void {
    let mut vaddr_aligned: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut align_alloc_size: u32 = 0 as u32;
    (*(vaddr_unaligned)) = __qdf_mem_alloc_consistent(osdev, (((*(osdev)).dev) as *mut core::ffi::c_void), (((*(size))) as u64), paddr_unaligned, ((b"qdf_aligned_mem_alloc_consistent_fl\0".as_ptr()) as *const u8), (((2856 as i32)) as u32));
    if (!(!((*(vaddr_unaligned))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to alloc %uB @ %s:%d\0".as_ptr()) as *const u8), ((b"qdf_aligned_mem_alloc_consistent_fl\0".as_ptr()) as *const u8), (*(size)), func, line);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((((*(paddr_unaligned))) & (((((align).wrapping_sub((((1 as i32)) as u32)))) as u64)))) != 0 {
        align_alloc_size = (((((*(size))).wrapping_add(align))).wrapping_sub((((1 as i32)) as u32)));
        __qdf_mem_free_consistent(osdev, (((*(osdev)).dev) as *mut core::ffi::c_void), (((*(size))) as u64), (*(vaddr_unaligned)), (*(paddr_unaligned)), (0 as u64));
        (*(vaddr_unaligned)) = __qdf_mem_alloc_consistent(osdev, (((*(osdev)).dev) as *mut core::ffi::c_void), ((align_alloc_size) as u64), paddr_unaligned, ((b"qdf_aligned_mem_alloc_consistent_fl\0".as_ptr()) as *const u8), (((2881 as i32)) as u32));
        if (!(!((*(vaddr_unaligned))).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to alloc %uB @ %s:%d\0".as_ptr()) as *const u8), ((b"qdf_aligned_mem_alloc_consistent_fl\0".as_ptr()) as *const u8), align_alloc_size, func, line);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        (*(size)) = align_alloc_size;
    }
    (*(paddr_aligned)) = (((((*(paddr_unaligned))).wrapping_add(((((align) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((align) as u64)).wrapping_sub((((1 as i32)) as u64)))))));
    vaddr_aligned = (((((((*(vaddr_unaligned))) as u64)).wrapping_add((((*(paddr_aligned))).wrapping_sub((*(paddr_unaligned))))))) as *mut core::ffi::c_void);
    return vaddr_aligned;
}

// source line 2902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dma_sync_single_for_device(mut osdev: *mut __qdf_device, mut bus_addr: u64, mut size: u64, mut direction: u32) {
    dma_sync_single_for_device((*(osdev)).dev, bus_addr, size, direction);
}

// source line 2911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dma_sync_single_for_cpu(mut osdev: *mut __qdf_device, mut bus_addr: u64, mut size: u64, mut direction: u32) {
    dma_sync_single_for_cpu((*(osdev)).dev, bus_addr, size, direction);
}

// source line 2920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_init() {
    qdf_mem_debug_init();
    qdf_net_buf_debug_init();
    qdf_frag_debug_init();
    qdf_mem_debugfs_init();
    qdf_mem_debug_debugfs_init();
}

// source line 2930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_exit() {
    qdf_mem_debug_debugfs_exit();
    qdf_mem_debugfs_exit();
    qdf_frag_debug_exit();
    qdf_net_buf_debug_exit();
    qdf_mem_debug_exit();
}

// source line 2940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ether_addr_copy(mut dst_addr: *mut core::ffi::c_void, mut src_addr: *const core::ffi::c_void) {
    if (((!(!(dst_addr).is_null()))) || ((!(!(src_addr).is_null())))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s called with NULL parameter, source:%pK destination:%pK\0".as_ptr()) as *const u8), ((b"qdf_ether_addr_copy\0".as_ptr()) as *const u8), src_addr, dst_addr);
        {
            {
            }
        }
        return;
    }
    ether_addr_copy(((dst_addr) as *mut u8), ((src_addr) as *const u8));
}

// source line 2953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_dma_mem_stats_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).dma)) as *mut atomic_t));
}

// source line 2960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_heap_mem_stats_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).kmalloc)) as *mut atomic_t));
}

// source line 2967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_skb_mem_stats_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).skb)) as *mut atomic_t));
}

// source line 2974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_skb_total_mem_stats_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).skb_total)) as *mut atomic_t));
}

// source line 2981
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_skb_max_mem_stats_read() -> i32 {
    return (qdf_mem_stat).skb_mem_max;
}

// source line 2988
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_dp_tx_skb_mem_stats_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).dp_tx_skb)) as *mut atomic_t));
}

// source line 2995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_dp_rx_skb_mem_stats_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).dp_rx_skb)) as *mut atomic_t));
}

// source line 3002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_tx_skb_cnt_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).dp_tx_skb_count)) as *mut atomic_t));
}

// source line 3009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_tx_skb_max_cnt_read() -> i32 {
    return (qdf_mem_stat).dp_tx_skb_count_max;
}

// source line 3016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_rx_skb_cnt_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).dp_rx_skb_count)) as *mut atomic_t));
}

// source line 3023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_dp_rx_skb_max_cnt_read() -> i32 {
    return (qdf_mem_stat).dp_rx_skb_count_max;
}

// source line 3030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_dp_tx_skb_max_mem_stats_read() -> i32 {
    return (qdf_mem_stat).dp_tx_skb_mem_max;
}

// source line 3037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_dp_rx_skb_max_mem_stats_read() -> i32 {
    return (qdf_mem_stat).dp_rx_skb_mem_max;
}

// source line 3044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_tx_desc_cnt_read() -> i32 {
    return qdf_atomic_read((((&raw mut (qdf_mem_stat).tx_descs_outstanding)) as *mut atomic_t));
}

// source line 3051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_tx_desc_max_read() -> i32 {
    return (qdf_mem_stat).tx_descs_max;
}

// source line 3058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_tx_desc_cnt_update(mut pending_tx_descs: atomic_t, mut tx_descs_max: i32) {
    (qdf_mem_stat).tx_descs_outstanding = pending_tx_descs;
    (qdf_mem_stat).tx_descs_max = tx_descs_max;
}

// source line 3067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mem_stats_init() {
    (qdf_mem_stat).skb_mem_max = (0 as i32);
    (qdf_mem_stat).dp_tx_skb_mem_max = (0 as i32);
    (qdf_mem_stat).dp_rx_skb_mem_max = (0 as i32);
    (qdf_mem_stat).dp_tx_skb_count_max = (0 as i32);
    (qdf_mem_stat).dp_rx_skb_count_max = (0 as i32);
    (qdf_mem_stat).tx_descs_max = (0 as i32);
}

// source line 3079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mem_valloc(mut size: u64, mut func: *const u8, mut line: u32) -> *mut core::ffi::c_void {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!((size) != 0)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Valloc called with 0 bytes @ %s:%d\0".as_ptr()) as *const u8), ((b"__qdf_mem_valloc\0".as_ptr()) as *const u8), func, line);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    ptr = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(size);
    {
    }
} else {
    _res = vzalloc_noprof(size);
}
_res } };
    return ptr;
}

// source line 3095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_mem_vfree(mut ptr: *mut core::ffi::c_void) {
    if core::hint::unlikely((!(!(ptr).is_null()))) {
        return;
    }
    vfree(((ptr) as *const core::ffi::c_void));
}

// source line 3107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_iommu_domain_get_attr(mut domain: *mut iommu_domain, mut attr: u32, mut data: *mut core::ffi::c_void) -> i32 {
    return __qdf_iommu_domain_get_attr(domain, attr, data);
}

// source line 3189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_kmem_cache_create(mut cache_name: *const u8, mut size: u64) -> *mut kmem_cache {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
}

// source line 3196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_kmem_cache_destroy(mut cache: *mut kmem_cache) {
}

// source line 3201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_kmem_cache_alloc(mut cache: *mut kmem_cache) -> *mut core::ffi::c_void {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 3207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_kmem_cache_free(mut cache: *mut kmem_cache, mut node: *mut core::ffi::c_void) {
}

