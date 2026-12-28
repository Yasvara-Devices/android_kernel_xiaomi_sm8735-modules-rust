// ===========================================================================
// LAYER 1: Module Core Logic — cnss_plat_ipc_qmi
// Source: qcom/opensource/wlan/platform/cnss_utils/cnss_plat_ipc_qmi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut plat_ipc_qmi_svc: cnss_plat_ipc_qmi_svc_ctx = unsafe { core::mem::zeroed() };
    pub static mut daemon_cfg: cnss_plat_ipc_daemon_config = unsafe { core::mem::zeroed() };
    pub static mut cnss_plat_ipc_log_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut cnss_plat_ipc_qmi_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.bye = Some(cnss_plat_ipc_qmi_bye_cb);
__init.del_client = Some(cnss_plat_ipc_qmi_disconnect_cb);
__init } };
    pub static mut cnss_plat_ipc_qmi_req_handlers: [qmi_msg_handler; 5] = unsafe { { let mut __init: [qmi_msg_handler; 5] = core::mem::zeroed();
__init[0].r#type = (0 as u32);
__init[0].msg_id = (((6 as i32)) as u32);
__init[0].ei = (((((&raw mut (cnss_plat_ipc_qmi_reg_client_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (8u64);
__init[0].r#fn = Some(cnss_plat_ipc_qmi_reg_client_req_handler);
__init[1].r#type = (0 as u32);
__init[1].msg_id = (((1 as i32)) as u32);
__init[1].ei = (((((&raw mut (cnss_plat_ipc_qmi_init_setup_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (8u64);
__init[1].r#fn = Some(cnss_plat_ipc_qmi_init_setup_req_handler);
__init[2].r#type = (0 as u32);
__init[2].msg_id = (((3 as i32)) as u32);
__init[2].ei = (((((&raw mut (cnss_plat_ipc_qmi_file_download_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[2].decoded_size = (61460u64);
__init[2].r#fn = Some(cnss_plat_ipc_qmi_file_download_req_handler);
__init[3].r#type = (0 as u32);
__init[3].msg_id = (((5 as i32)) as u32);
__init[3].ei = (((((&raw mut (cnss_plat_ipc_qmi_file_upload_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[3].decoded_size = (8u64);
__init[3].r#fn = Some(cnss_plat_ipc_qmi_file_upload_req_handler);
__init } };
    pub static mut cnss_plat_ipc_init_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (cnss_plat_ipc_init_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (cnss_plat_ipc_init_work).entry)) as *mut list_head);
__init.func = Some(cnss_plat_ipc_init_fn);
__init } };
}
use __globals::plat_ipc_qmi_svc;
use __globals::daemon_cfg;
use __globals::cnss_plat_ipc_log_context;
use __globals::cnss_plat_ipc_qmi_ops;
use __globals::cnss_plat_ipc_qmi_req_handlers;
use __globals::cnss_plat_ipc_init_work;

core::arch::global_asm!(".globl init_module\n.set init_module, cnss_plat_ipc_qmi_svc_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, cnss_plat_ipc_qmi_svc_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_plat_ipc_qmi_file_upload: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_plat_ipc_qmi_file_upload ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_plat_ipc_qmi_file_download: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_plat_ipc_qmi_file_download ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_plat_ipc_qmi_daemon_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_plat_ipc_qmi_daemon_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_plat_ipc_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_plat_ipc_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_plat_ipc_unregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_plat_ipc_unregister ; .previous");

// source line 121
unsafe extern "C" fn cnss_plat_ipc_logging_init() {
    cnss_plat_ipc_log_context = ipc_log_context_create((10 as i32), ((b"cnss_plat\0".as_ptr()) as *const u8), (0 as u32));
    if (!(!(cnss_plat_ipc_log_context).is_null())) {
        { {
}
_printk(((b"\x013cnss_plat: Unable to create log context\n\0".as_ptr()) as *const u8)) };
    }
}

// source line 129
unsafe extern "C" fn cnss_plat_ipc_logging_deinit() {
    if !(cnss_plat_ipc_log_context).is_null() {
        ipc_log_context_destroy(cnss_plat_ipc_log_context);
        cnss_plat_ipc_log_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 137
unsafe extern "C" fn cnss_plat_ipc_debug_log_print(mut log_ctx: *mut core::ffi::c_void, mut process: *mut u8, mut r#fn: *const u8, mut log_level: *const u8, mut fmt: *mut u8, mut __kforge_va: ...) {
    let mut vaf: va_format = core::mem::zeroed::<va_format>();
    let mut va_args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (va_args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    (vaf).fmt = ((fmt) as *const u8);
    (vaf).va = (((&raw mut (va_args))) as *mut __va_list);
    if !(log_level).is_null() {
        { {
}
_printk(((b"%scnss_plat: %pV\0".as_ptr()) as *const u8), log_level, (((&raw mut (vaf))) as *mut va_format)) };
    }
    ipc_log_string(log_ctx, ((b"[%s] %s: %pV\0".as_ptr()) as *const u8), process, r#fn, (((&raw mut (vaf))) as *mut va_format));
    ();
}

// source line 213
unsafe extern "C" fn cnss_plat_ipc_init_file_data(mut name: *mut u8, mut buf: *mut u8, mut buf_size: u32, mut file_size: u32, mut rddm_seg: *mut *mut u8, mut rddm_entries: u32, mut rddm_seg_len: u32) -> *mut cnss_plat_ipc_file_data {
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut fd: *mut cnss_plat_ipc_file_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        svc = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
        fd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((96u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((96u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_plat_ipc_file_data);
        if (!(!(fd).is_null())) {
            break '__lbl_end;
        }
        (*(fd)).name = name;
        (*(fd)).buf = buf;
        (*(fd)).buf_size = buf_size;
        (*(fd)).file_size = file_size;
        (*(fd)).seg_index = (0 as u32);
        (*(fd)).end = (0 as u32);
        (*(fd)).rddm_seg = rddm_seg;
        (*(fd)).rddm_entries = rddm_entries;
        (*(fd)).rddm_seg_len = rddm_seg_len;
        if (file_size) != 0 {
            (*(fd)).seg_len = (({ let __a: u32 = file_size; let __b: u32 = (((61440 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((!((!(({ let __a: u32 = file_size; let __b: u32 = (((61440 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))))) as u32)));
        } else {
            (*(fd)).seg_len = (0 as u32);
        }
        init_completion((((&raw mut (*(fd)).complete)) as *mut completion));
        atomic_set((((&raw mut (*(fd)).timeout)) as *mut atomic_t), (0 as i32));
        mutex_lock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
        (*(fd)).id = ((idr_alloc_cyclic((((&raw mut (*(svc)).file_idr)) as *mut idr), ((fd) as *mut core::ffi::c_void), (0 as i32), (((!((0 as u32)))) as i32), (3264 as u32))) as u32);
        if (((*(fd)).id) < ((0 as u32))) {
            kfree(((fd) as *const core::ffi::c_void));
            fd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data);
        }
        mutex_unlock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
    } // label: end
    return fd;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data)
}

// source line 261
unsafe extern "C" fn cnss_plat_ipc_deinit_file_data(mut fd: *mut cnss_plat_ipc_file_data) -> i32 {
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut ret: i32 = (0 as i32);
    if core::hint::unlikely((!(!(fd).is_null()))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
    idr_remove((((&raw mut (*(svc)).file_idr)) as *mut idr), (((*(fd)).id) as u64));
    mutex_unlock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
    if (!(((*(fd)).end) != 0)) {
        ret = ((22 as i32)).wrapping_neg();
    }
    kfree(((fd) as *const core::ffi::c_void));
    return ret;
}

// source line 288
unsafe extern "C" fn cnss_plat_ipc_qmi_update_user(mut client_id: i32) {
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (((((((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx)).wrapping_offset((client_id) as isize))) as *mut cnss_plat_ipc_qmi_client_ctx);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(qmi_client)).num_user))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(qmi_client)).connection_update_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>)).wrapping_offset((i) as isize))).is_some() {
                (((*((((&raw mut (*(qmi_client)).connection_update_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>)).wrapping_offset((i) as isize))).unwrap_unchecked())((*((((&raw mut (*(qmi_client)).cb_ctx)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)), (*(qmi_client)).client_connected);
            }
        }
    }
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_plat_ipc_qmi_file_upload(mut client_id: i32, mut file_name: *mut u8, mut file_buf: *mut u8, mut file_size: u32, mut rddm_seg: *mut *mut u8, mut rddm_entries: u32, mut rddm_seg_len: u32) -> i32 {
    let mut ind: cnss_plat_ipc_qmi_file_upload_ind_msg_v01 = core::mem::zeroed::<cnss_plat_ipc_qmi_file_upload_ind_msg_v01>();
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_client_ctx);
    let mut ret: i32 = 0 as i32;
    let mut fd: *mut cnss_plat_ipc_file_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data);
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_end: {
        svc = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
        if ((client_id) > ((1 as i32))) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Invalid Client ID: %d\n\0".as_ptr()) as *mut u8), client_id);
            return ((22 as i32)).wrapping_neg();
        }
        qmi_client = (((((((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx)).wrapping_offset((client_id) as isize))) as *mut cnss_plat_ipc_qmi_client_ctx);
        if (((!((*(qmi_client)).client_connected))) || ((!(!(file_name).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *const u8), ((b"File name: %s Size: %d\n\0".as_ptr()) as *mut u8), file_name, file_size);
        if ((((file_size) == ((0 as u32)))) || (((file_size) > ((((33554432 as i32)) as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        fd = cnss_plat_ipc_init_file_data(file_name, file_buf, file_size, file_size, rddm_seg, rddm_entries, rddm_seg_len);
        if (!(!(fd).is_null())) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Unable to initialize file transfer data\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        scnprintf((((&raw mut (ind).file_name)) as *mut u8), (((32 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), (*(fd)).name);
        (ind).file_size = (*(fd)).file_size;
        (ind).file_id = (*(fd)).id;
        ret = ((qmi_send_indication((*(svc)).svc_hdl, (((&raw mut (*(qmi_client)).client_sq)) as *mut sockaddr_qrtr), (4 as i32), (((49 as i32)) as u64), (((((&raw mut (cnss_plat_ipc_qmi_file_upload_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut cnss_plat_ipc_qmi_file_upload_ind_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"QMI failed: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_end;
        }
        ret = ((wait_for_completion_timeout((((&raw mut (*(fd)).complete)) as *mut completion), msecs_to_jiffies((((20000 as i32)) as u32)))) as i32);
        if (!((ret) != 0)) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Timeout Uploading file: %s\n\0".as_ptr()) as *mut u8), (*(fd)).name);
            {
                {
                    { {
}
_printk(((b"\x013ASSERT at line %d\n\0".as_ptr()) as *const u8), (369 as i32)) };
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss_plat_ipc_qmi_svc_cnss_plat_ipc_qmi_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
            atomic_set((((&raw mut (*(fd)).timeout)) as *mut atomic_t), (1 as i32));
            return ((110 as i32)).wrapping_neg();
        }
    } // label: end
    ret = cnss_plat_ipc_deinit_file_data(fd);
    cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload\0".as_ptr()) as *const u8), ((b"\x017\0".as_ptr()) as *const u8), ((b"Status: %d\n\0".as_ptr()) as *mut u8), ret);
    return ret;
    0 as i32
}

// source line 389
unsafe extern "C" fn cnss_plat_ipc_qmi_seg_copy(mut buffer: *mut u8, mut copy_len: u32, mut seg_index: u32, mut rddm_seg: *mut *mut u8, mut rddm_entries: u32, mut rddm_seg_len: u32, mut max_seg_len: u32, mut copy_to_seg: bool) {
    let mut total_processed: u32 = (0 as u32);
    let mut current_seg_idx: u32 = 0 as u32;
    let mut offset_in_seg: u32 = 0 as u32;
    let mut bytes_to_process: u32 = 0 as u32;
    let mut remaining_in_seg: u32 = 0 as u32;
    let mut start_offset: u64 = 0 as u64;
    let mut operation: *const u8 = (((if (((copy_to_seg) as i32)) != 0 { ((b"save\0".as_ptr()) as *mut u8) } else { ((b"copy\0".as_ptr()) as *mut u8) })) as *const u8);
    if (((((((((((!(!(buffer).is_null()))) || ((!(!(rddm_seg).is_null()))))) || ((!((copy_len) != 0))))) || ((!((rddm_entries) != 0))))) || ((!((rddm_seg_len) != 0))))) || ((!((max_seg_len) != 0)))) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_seg_copy\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"%s: Invalid parameters\n\0".as_ptr()) as *mut u8), ((b"cnss_plat_ipc_qmi_seg_copy\0".as_ptr()) as *const u8));
        return;
    }
    start_offset = ((((seg_index) as u64)).wrapping_mul(((max_seg_len) as u64)));
    current_seg_idx = (({ let __a: u64 = start_offset; let __b: u64 = ((rddm_seg_len) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    offset_in_seg = (({ let __a: u64 = start_offset; let __b: u64 = ((rddm_seg_len) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    if ((current_seg_idx) >= (rddm_entries)) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_seg_copy\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Starting segment index %u exceeds total entries %u\n\0".as_ptr()) as *mut u8), current_seg_idx, rddm_entries);
        return;
    }
    '__kf_loop_1: while ((total_processed) < (copy_len)) {
        if ((current_seg_idx) >= (rddm_entries)) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_seg_copy\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Ran out of segments, %sed %u of %u bytes\n\0".as_ptr()) as *mut u8), operation, total_processed, copy_len);
            break '__kf_loop_1;
        }
        if (!(!((*(rddm_seg).wrapping_offset((current_seg_idx) as isize))).is_null())) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_seg_copy\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"NULL pointer at segment %u\n\0".as_ptr()) as *mut u8), current_seg_idx);
            break '__kf_loop_1;
        }
        remaining_in_seg = ((rddm_seg_len).wrapping_sub(offset_in_seg));
        bytes_to_process = { let mut __UNIQUE_ID_x__473: u32 = remaining_in_seg;
let mut __UNIQUE_ID_y__474: u32 = ((copy_len).wrapping_sub(total_processed));
{
    {
    }
}
(if ((__UNIQUE_ID_x__473) < (__UNIQUE_ID_y__474)) { __UNIQUE_ID_x__473 } else { __UNIQUE_ID_y__474 }) };
        if copy_to_seg {
            memcpy(((((*(rddm_seg).wrapping_offset((current_seg_idx) as isize))).wrapping_offset((offset_in_seg) as isize)) as *mut core::ffi::c_void), (((buffer).wrapping_offset((total_processed) as isize)) as *const core::ffi::c_void), ((bytes_to_process) as u64));
        } else {
            memcpy((((buffer).wrapping_offset((total_processed) as isize)) as *mut core::ffi::c_void), ((((*(rddm_seg).wrapping_offset((current_seg_idx) as isize))).wrapping_offset((offset_in_seg) as isize)) as *const core::ffi::c_void), ((bytes_to_process) as u64));
        }
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_seg_copy\0".as_ptr()) as *const u8), ((b"\x017\0".as_ptr()) as *const u8), ((b"%s[%d] <0x%p - 0x%p>, 0x%x bytes\n\0".as_ptr()) as *mut u8), (if (((copy_to_seg) as i32)) != 0 { ((b"->\0".as_ptr()) as *mut u8) } else { ((b"<-\0".as_ptr()) as *mut u8) }), current_seg_idx, ((*(rddm_seg).wrapping_offset((current_seg_idx) as isize))).wrapping_offset((offset_in_seg) as isize), (((*(rddm_seg).wrapping_offset((current_seg_idx) as isize))).wrapping_offset((offset_in_seg) as isize)).wrapping_offset((bytes_to_process) as isize), bytes_to_process);
        { let __old = total_processed; let __nv = __old.wrapping_add(bytes_to_process); total_processed = __nv; __nv };
        if ((bytes_to_process) == (remaining_in_seg)) {
            { let __old = current_seg_idx; let __nv = (__old).wrapping_add(1); current_seg_idx = __nv; __old };
            offset_in_seg = (0 as u32);
        } else {
            { let __old = offset_in_seg; let __nv = __old.wrapping_add(bytes_to_process); offset_in_seg = __nv; __nv };
        }
    }
    if ((total_processed) == (copy_len)) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_seg_copy\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *const u8), ((b"Successfully %sed %u bytes %s segment array\n\0".as_ptr()) as *mut u8), operation, copy_len, (if (((copy_to_seg) as i32)) != 0 { ((b"to\0".as_ptr()) as *mut u8) } else { ((b"from\0".as_ptr()) as *mut u8) }));
    } else {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_seg_copy\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Partial done - %sed %u of %u bytes\n\0".as_ptr()) as *mut u8), operation, total_processed, copy_len);
    }
}

// source line 513
unsafe extern "C" fn cnss_plat_ipc_qmi_file_upload_req_handler(mut handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut req_msg: *mut cnss_plat_ipc_qmi_file_upload_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_file_upload_req_msg_v01);
    let mut resp: *mut cnss_plat_ipc_qmi_file_upload_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_file_upload_resp_msg_v01);
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut ret: i32 = 0 as i32;
    let mut fd: *mut cnss_plat_ipc_file_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        svc = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
        ret = (0 as i32);
        req_msg = ((decoded_msg) as *mut cnss_plat_ipc_qmi_file_upload_req_msg_v01);
        if (!(!(req_msg).is_null())) {
            return;
        }
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload_req_handler\0".as_ptr()) as *const u8), ((b"\x017\0".as_ptr()) as *const u8), ((b"File ID: %d Seg Index: %d\n\0".as_ptr()) as *mut u8), (*(req_msg)).file_id, (*(req_msg)).seg_index);
        mutex_lock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
        fd = ((idr_find((((((&raw mut (*(svc)).file_idr)) as *mut idr)) as *const idr), (((*(req_msg)).file_id) as u64))) as *mut cnss_plat_ipc_file_data);
        mutex_unlock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
        if (!(!(fd).is_null())) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Invalid File ID %d\n\0".as_ptr()) as *mut u8), (*(req_msg)).file_id);
            return;
        }
        if (atomic_read((((((&raw mut (*(fd)).timeout)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"File ID %d upload timed out, aborting\n\0".as_ptr()) as *mut u8), (*(req_msg)).file_id);
            cnss_plat_ipc_deinit_file_data(fd);
            return;
        }
        if (((*(req_msg)).seg_index) != ((*(fd)).seg_index)) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"File %s transfer segment failure\n\0".as_ptr()) as *mut u8), (*(fd)).name);
            complete((((&raw mut (*(fd)).complete)) as *mut completion));
        }
        resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((61460u64));
    {
    }
} else {
    _res = vzalloc_noprof((61460u64));
}
_res } }) as *mut cnss_plat_ipc_qmi_file_upload_resp_msg_v01);
        if (!(!(resp).is_null())) {
            return;
        }
        (*(resp)).file_id = (*(fd)).id;
        (*(resp)).seg_index = { let __lp = ((&raw mut (*(fd)).seg_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(resp)).seg_buf_len = (if (((*(fd)).buf_size) > ((((61440 as i32)) as u32))) { (((61440 as i32)) as u32) } else { (*(fd)).buf_size });
        (*(resp)).end = (((((*(fd)).seg_index) == ((*(fd)).seg_len))) as u8);
        if !((*(fd)).buf).is_null() {
            memcpy((((((&raw mut (*(resp)).seg_buf)) as *mut u8)) as *mut core::ffi::c_void), (((*(fd)).buf) as *const core::ffi::c_void), (((*(resp)).seg_buf_len) as u64));
        } else {
            cnss_plat_ipc_qmi_seg_copy((((&raw mut (*(resp)).seg_buf)) as *mut u8), (*(resp)).seg_buf_len, (*(resp)).seg_index, (*(fd)).rddm_seg, (*(fd)).rddm_entries, (*(fd)).rddm_seg_len, (((61440 as i32)) as u32), ((0 as i32)) != 0);
        }
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload_req_handler\0".as_ptr()) as *const u8), ((b"\x017\0".as_ptr()) as *const u8), ((b"ID: %d Seg ID: %d Len: %d End: %d\n\0".as_ptr()) as *mut u8), (*(resp)).file_id, (*(resp)).seg_index, (*(resp)).seg_buf_len, (((*(resp)).end) as i32));
        ret = ((qmi_send_response((*(svc)).svc_hdl, sq, txn, (5 as i32), (((61470 as i32)) as u64), (((((&raw mut (cnss_plat_ipc_qmi_file_upload_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_upload_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"QMI failed: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_end;
        }
        { let __lp = ((&raw mut (*(fd)).buf_size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(resp)).seg_buf_len); *__lp = __nv; __nv };
        if !((*(fd)).buf).is_null() {
            { let __lp = ((&raw mut (*(fd)).buf)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((*(resp)).seg_buf_len) as isize); *__lp = __nv; __nv };
        }
        if ((*(resp)).end) != 0 {
            (*(fd)).end = (((1 as i32)) as u32);
            if (atomic_read((((((&raw mut (*(fd)).timeout)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                cnss_plat_ipc_deinit_file_data(fd);
            } else {
                complete((((&raw mut (*(fd)).complete)) as *mut completion));
            }
        }
    } // label: end
    vfree(((resp) as *const core::ffi::c_void));
}

// source line 611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_plat_ipc_qmi_file_download(mut client_id: i32, mut file_name: *mut u8, mut buf: *mut u8, mut size: *mut u32, mut rddm_seg: *mut *mut u8, mut rddm_entries: u32, mut rddm_seg_len: u32) -> i32 {
    let mut ind: cnss_plat_ipc_qmi_file_download_ind_msg_v01 = core::mem::zeroed::<cnss_plat_ipc_qmi_file_download_ind_msg_v01>();
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_client_ctx);
    let mut ret: i32 = 0 as i32;
    let mut fd: *mut cnss_plat_ipc_file_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data);
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_end: {
        svc = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
        if ((client_id) > ((1 as i32))) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Invalid Client ID: %d\n\0".as_ptr()) as *mut u8), client_id);
            return ((22 as i32)).wrapping_neg();
        }
        qmi_client = (((((((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx)).wrapping_offset((client_id) as isize))) as *mut cnss_plat_ipc_qmi_client_ctx);
        if (((!((*(qmi_client)).client_connected))) || ((!(!(file_name).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        fd = cnss_plat_ipc_init_file_data(file_name, buf, (*(size)), (0 as u32), rddm_seg, rddm_entries, rddm_seg_len);
        if (!(!(fd).is_null())) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Unable to initialize file transfer data\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        scnprintf((((&raw mut (ind).file_name)) as *mut u8), (((32 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), file_name);
        (ind).file_id = (*(fd)).id;
        ret = ((qmi_send_indication((*(svc)).svc_hdl, (((&raw mut (*(qmi_client)).client_sq)) as *mut sockaddr_qrtr), (2 as i32), (((42 as i32)) as u64), (((((&raw mut (cnss_plat_ipc_qmi_file_download_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (ind))) as *mut cnss_plat_ipc_qmi_file_download_ind_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"QMI failed: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_end;
        }
        ret = ((wait_for_completion_timeout((((&raw mut (*(fd)).complete)) as *mut completion), msecs_to_jiffies((((20000 as i32)) as u32)))) as i32);
        if (!((ret) != 0)) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Timeout downloading file: %s\n\0".as_ptr()) as *mut u8), (*(fd)).name);
            {
                {
                    { {
}
_printk(((b"\x013ASSERT at line %d\n\0".as_ptr()) as *const u8), (658 as i32)) };
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss_plat_ipc_qmi_svc_cnss_plat_ipc_qmi_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
            atomic_set((((&raw mut (*(fd)).timeout)) as *mut atomic_t), (1 as i32));
            return ((110 as i32)).wrapping_neg();
        }
    } // label: end
    (*(size)) = (*(fd)).file_size;
    ret = cnss_plat_ipc_deinit_file_data(fd);
    cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download\0".as_ptr()) as *const u8), ((b"\x017\0".as_ptr()) as *const u8), ((b"Status: %d Size: %d\n\0".as_ptr()) as *mut u8), ret, (*(size)));
    return ret;
    0 as i32
}

// source line 686
unsafe extern "C" fn cnss_plat_ipc_qmi_file_download_req_handler(mut handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut req_msg: *mut cnss_plat_ipc_qmi_file_download_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_file_download_req_msg_v01);
    let mut resp: cnss_plat_ipc_qmi_file_download_resp_msg_v01 = core::mem::zeroed::<cnss_plat_ipc_qmi_file_download_resp_msg_v01>();
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut ret: i32 = 0 as i32;
    let mut fd: *mut cnss_plat_ipc_file_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data);
    '__lbl_file_error: {
        resp = { let mut __init: cnss_plat_ipc_qmi_file_download_resp_msg_v01 = core::mem::zeroed();
__init };
        svc = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
        ret = (0 as i32);
        req_msg = ((decoded_msg) as *mut cnss_plat_ipc_qmi_file_download_req_msg_v01);
        if (!(!(req_msg).is_null())) {
            return;
        }
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download_req_handler\0".as_ptr()) as *const u8), ((b"\x017\0".as_ptr()) as *const u8), ((b"File ID: %d Size: %d Seg Len: %d Index: %d End: %d\n\0".as_ptr()) as *mut u8), (*(req_msg)).file_id, (*(req_msg)).file_size, (*(req_msg)).seg_buf_len, (*(req_msg)).seg_index, (((*(req_msg)).end) as i32));
        mutex_lock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
        fd = ((idr_find((((((&raw mut (*(svc)).file_idr)) as *mut idr)) as *const idr), (((*(req_msg)).file_id) as u64))) as *mut cnss_plat_ipc_file_data);
        mutex_unlock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
        if (!(!(fd).is_null())) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Invalid File ID: %d\n\0".as_ptr()) as *mut u8), (*(req_msg)).file_id);
            return;
        }
        if (atomic_read((((((&raw mut (*(fd)).timeout)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"File ID %d download timed out, aborting\n\0".as_ptr()) as *mut u8), (*(req_msg)).file_id);
            cnss_plat_ipc_deinit_file_data(fd);
            return;
        }
        if (((*(req_msg)).file_size) > ((*(fd)).buf_size)) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"File %s size %d larger than buffer size %d\n\0".as_ptr()) as *mut u8), (*(fd)).name, (*(req_msg)).file_size, (*(fd)).buf_size);
            break '__lbl_file_error;
        }
        if (((((*(req_msg)).seg_buf_len) > ((((61440 as i32)) as u32)))) || ((((((*(req_msg)).seg_buf_len).wrapping_add((*(fd)).file_size))) > ((*(fd)).buf_size)))) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Segment buf ID: %d buffer size %d not allowed\n\0".as_ptr()) as *mut u8), (*(req_msg)).seg_index, (*(req_msg)).seg_buf_len);
            break '__lbl_file_error;
        }
        if (((*(req_msg)).seg_index) != ((*(fd)).seg_index)) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"File %s transfer segment failure\n\0".as_ptr()) as *mut u8), (*(fd)).name);
            break '__lbl_file_error;
        }
        if !((*(fd)).buf).is_null() {
            memcpy((((*(fd)).buf) as *mut core::ffi::c_void), (((((&raw mut (*(req_msg)).seg_buf)) as *mut u8)) as *const core::ffi::c_void), (((*(req_msg)).seg_buf_len) as u64));
        } else {
            cnss_plat_ipc_qmi_seg_copy((((&raw mut (*(req_msg)).seg_buf)) as *mut u8), (*(req_msg)).seg_buf_len, (*(req_msg)).seg_index, (*(fd)).rddm_seg, (*(fd)).rddm_entries, (*(fd)).rddm_seg_len, (((61440 as i32)) as u32), ((1 as i32)) != 0);
        }
        { let __lp = ((&raw mut (*(fd)).seg_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if !((*(fd)).buf).is_null() {
            { let __lp = ((&raw mut (*(fd)).buf)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((*(req_msg)).seg_buf_len) as isize); *__lp = __nv; __nv };
        }
        { let __lp = ((&raw mut (*(fd)).file_size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(req_msg)).seg_buf_len); *__lp = __nv; __nv };
        (resp).file_id = (*(fd)).id;
        (resp).seg_index = (*(fd)).seg_index;
        ret = ((qmi_send_response((*(svc)).svc_hdl, sq, txn, (3 as i32), (((21 as i32)) as u64), (((((&raw mut (cnss_plat_ipc_qmi_file_download_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut cnss_plat_ipc_qmi_file_download_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_file_download_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"QMI failed: %d\n\0".as_ptr()) as *mut u8), ret);
        }
        if ((*(req_msg)).end) != 0 {
            (*(fd)).end = (((1 as i32)) as u32);
            if (atomic_read((((((&raw mut (*(fd)).timeout)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                cnss_plat_ipc_deinit_file_data(fd);
            } else {
                complete((((&raw mut (*(fd)).complete)) as *mut completion));
            }
        }
        return;
    } // label: file_error
    complete((((&raw mut (*(fd)).complete)) as *mut completion));
}

// source line 791
unsafe extern "C" fn cnss_plat_ipc_qmi_init_setup_req_handler(mut handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut req_msg: *mut cnss_plat_ipc_qmi_init_setup_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_init_setup_req_msg_v01);
    let mut resp: cnss_plat_ipc_qmi_init_setup_resp_msg_v01 = { let mut __init: cnss_plat_ipc_qmi_init_setup_resp_msg_v01 = core::mem::zeroed();
__init };
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut cfg: *mut cnss_plat_ipc_daemon_config = (((&raw mut (daemon_cfg))) as *mut cnss_plat_ipc_daemon_config);
    let mut ret: i32 = (0 as i32);
    req_msg = ((decoded_msg) as *mut cnss_plat_ipc_qmi_init_setup_req_msg_v01);
    cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_init_setup_req_handler\0".as_ptr()) as *const u8), ((b"\x017\0".as_ptr()) as *const u8), ((b"MAC: %d HW_TRC: %d CAL: %d\n\0".as_ptr()) as *mut u8), (((*(req_msg)).dms_mac_addr_supported) as i32), (((*(req_msg)).qdss_hw_trace_override) as i32), (*(req_msg)).cal_file_available_bitmask);
    (*(cfg)).dms_mac_addr_supported = (*(req_msg)).dms_mac_addr_supported;
    (*(cfg)).qdss_hw_trace_override = (*(req_msg)).qdss_hw_trace_override;
    (*(cfg)).cal_file_available_bitmask = (*(req_msg)).cal_file_available_bitmask;
    (*(cfg)).initialized = (((1 as i32)) as u8);
    ret = ((qmi_send_response((*(svc)).svc_hdl, sq, txn, (1 as i32), (((18 as i32)) as u64), (((((&raw mut (cnss_plat_ipc_qmi_init_setup_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut cnss_plat_ipc_qmi_init_setup_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((ret) < ((0 as i32))) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_init_setup_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"%s: QMI failed: %d\n\0".as_ptr()) as *mut u8), ((b"cnss_plat_ipc_qmi_init_setup_req_handler\0".as_ptr()) as *const u8), ret);
    }
}

// source line 835
unsafe extern "C" fn cnss_plat_ipc_qmi_reg_client_req_handler(mut handle: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut decoded_msg: *const core::ffi::c_void) {
    let mut req_msg: *mut cnss_plat_ipc_qmi_reg_client_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_reg_client_req_msg_v01);
    let mut resp: cnss_plat_ipc_qmi_reg_client_resp_msg_v01 = { let mut __init: cnss_plat_ipc_qmi_reg_client_resp_msg_v01 = core::mem::zeroed();
__init };
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx);
    let mut ret: i32 = (0 as i32);
    req_msg = ((decoded_msg) as *mut cnss_plat_ipc_qmi_reg_client_req_msg_v01);
    if ((*(req_msg)).client_id_valid) != 0 {
        if (((((*(req_msg)).client_id) <= ((1 as i32)))) && ((!(((*(qmi_client).wrapping_offset(((*(req_msg)).client_id) as isize))).client_connected)))) {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_reg_client_req_handler\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *const u8), ((b"%s: QMI Client Connected. QMI Socket Node: %d Port: %d ID: %d\n\0".as_ptr()) as *mut u8), ((b"cnss_plat_ipc_qmi_reg_client_req_handler\0".as_ptr()) as *const u8), (*(sq)).sq_node, (*(sq)).sq_port, (*(req_msg)).client_id);
            ((*(qmi_client).wrapping_offset(((*(req_msg)).client_id) as isize))).client_sq = (*(sq));
            ((*(qmi_client).wrapping_offset(((*(req_msg)).client_id) as isize))).client_connected = ((1 as i32)) != 0;
            cnss_plat_ipc_qmi_update_user((*(req_msg)).client_id);
        } else {
            cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_reg_client_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"QMI client already connected or Invalid client id\n\0".as_ptr()) as *mut u8));
            return;
        }
    }
    ret = ((qmi_send_response((*(svc)).svc_hdl, sq, txn, (6 as i32), (((7 as i32)) as u64), (((((&raw mut (cnss_plat_ipc_qmi_reg_client_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut cnss_plat_ipc_qmi_reg_client_resp_msg_v01)) as *const core::ffi::c_void))) as i32);
    if ((ret) < ((0 as i32))) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_reg_client_req_handler\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"QMI failed: %d\n\0".as_ptr()) as *mut u8), ret);
    }
}

// source line 886
unsafe extern "C" fn cnss_plat_ipc_qmi_disconnect_cb(mut handle: *mut qmi_handle, mut node: u32, mut port: u32) {
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx);
    let mut fd: *mut cnss_plat_ipc_file_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data);
    let mut file_id: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (((*(svc)).svc_hdl) != (handle)) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_disconnect_cb\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Invalid QMI Handle\n\0".as_ptr()) as *mut u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((1 as i32)))) { break '__kf_loop_1; }
            if (((((((((*(qmi_client).wrapping_offset((i) as isize))).client_connected) as i32)) != 0) && ((((((*(qmi_client).wrapping_offset((i) as isize))).client_sq).sq_node) == (node))))) && ((((((*(qmi_client).wrapping_offset((i) as isize))).client_sq).sq_port) == (port)))) {
                cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_qmi_disconnect_cb\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"%s: QMI client disconnect. QMI Socket Node:%d Port:%d ID: %d\n\0".as_ptr()) as *mut u8), ((b"cnss_plat_ipc_qmi_disconnect_cb\0".as_ptr()) as *const u8), node, port, i);
                (((*(qmi_client).wrapping_offset((i) as isize))).client_sq).sq_node = (0 as u32);
                (((*(qmi_client).wrapping_offset((i) as isize))).client_sq).sq_port = (0 as u32);
                (((*(qmi_client).wrapping_offset((i) as isize))).client_sq).sq_family = (0 as u16);
                ((*(qmi_client).wrapping_offset((i) as isize))).client_connected = ((0 as i32)) != 0;
                mutex_lock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
                {
                    file_id = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = file_id; let __nv = __old.wrapping_add((1 as u32)); file_id = __nv; __nv }; }
                        if !((({ let __v: *mut cnss_plat_ipc_file_data = ((idr_get_next((((&raw mut (*(svc)).file_idr)) as *mut idr), (((((&raw mut (file_id))) as *mut u32)) as *mut i32))) as *mut cnss_plat_ipc_file_data); fd = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_file_data)))) { break '__kf_loop_2; }
                        complete((((&raw mut (*(fd)).complete)) as *mut completion));
                    }
                }
                mutex_unlock((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex));
                cnss_plat_ipc_qmi_update_user(i);
            }
        }
    }
}

// source line 934
unsafe extern "C" fn cnss_plat_ipc_qmi_bye_cb(mut handle: *mut qmi_handle, mut node: u32) {
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((1 as i32)))) { break '__kf_loop_1; }
            cnss_plat_ipc_qmi_disconnect_cb(handle, node, (((*(qmi_client).wrapping_offset((i) as isize))).client_sq).sq_port);
        }
    }
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_plat_ipc_qmi_daemon_config() -> *mut cnss_plat_ipc_daemon_config {
    let mut i: i32 = 0 as i32;
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (((((((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx)).wrapping_offset(((1 as i32)) as isize))) as *mut cnss_plat_ipc_qmi_client_ctx);
    if (!((*(qmi_client)).client_connected)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_daemon_config);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((200 as i32)))) { break '__kf_loop_1; }
            if (((((daemon_cfg).initialized) as i32)) == ((1 as i32))) {
                break '__kf_loop_1;
            }
            msleep((((50 as i32)) as u32));
        }
    }
    return (((&raw mut (daemon_cfg))) as *mut cnss_plat_ipc_daemon_config);
}

// source line 1026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_plat_ipc_register(mut client_id: i32, mut connection_update_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>, mut cb_ctx: *mut core::ffi::c_void) -> i32 {
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_client_ctx);
    let mut num_user: i32 = 0 as i32;
    if ((((client_id) < ((0 as i32)))) || (((client_id) > ((1 as i32))))) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_register\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Invalid Client ID: %d\n\0".as_ptr()) as *mut u8), client_id);
        return ((22 as i32)).wrapping_neg();
    }
    qmi_client = (((((((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx)).wrapping_offset((client_id) as isize))) as *mut cnss_plat_ipc_qmi_client_ctx);
    num_user = (((*(qmi_client)).num_user) as i32);
    if ((num_user) >= ((1 as i32))) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_register\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Max Service users reached\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(qmi_client)).connection_update_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>)).wrapping_offset((num_user) as isize)) = connection_update_cb;
    (*((((&raw mut (*(qmi_client)).cb_ctx)) as *mut *mut core::ffi::c_void)).wrapping_offset((num_user) as isize)) = cb_ctx;
    { let __lp = ((&raw mut (*(qmi_client)).num_user)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_plat_ipc_unregister(mut client_id: i32, mut cb_ctx: *mut core::ffi::c_void) {
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut qmi_client: *mut cnss_plat_ipc_qmi_client_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_client_ctx);
    let mut i: i32 = 0 as i32;
    if ((((client_id) < ((0 as i32)))) || (((client_id) > ((1 as i32))))) {
        cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_unregister\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Invalid Client ID: %d\n\0".as_ptr()) as *mut u8), client_id);
        return;
    }
    qmi_client = (((((((&raw mut (*(svc)).qmi_client_ctx)) as *mut cnss_plat_ipc_qmi_client_ctx)).wrapping_offset((client_id) as isize))) as *mut cnss_plat_ipc_qmi_client_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(qmi_client)).num_user))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(qmi_client)).cb_ctx)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) == (cb_ctx)) {
                (*((((&raw mut (*(qmi_client)).cb_ctx)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*((((&raw mut (*(qmi_client)).connection_update_cb)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>)).wrapping_offset((i) as isize)) = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>::None);
                { let __lp = ((&raw mut (*(qmi_client)).num_user)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1095
unsafe extern "C" fn cnss_plat_ipc_init_fn(mut work: *mut work_struct) {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_ipc_qmi_svc_ctx);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                retry = (0 as i32);
                svc = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
                (*(svc)).svc_hdl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qmi_handle);
                if (!(!((*(svc)).svc_hdl).is_null())) {
                    return;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = qmi_handle_init((*(svc)).svc_hdl, (((65535 as i32)) as u64), (((((&raw mut (cnss_plat_ipc_qmi_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (cnss_plat_ipc_qmi_req_handlers))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
                if ((ret) < ((0 as i32))) {
                    if (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((240 as i32))) {
                        msleep((((250 as i32)) as u32));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_init_fn\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Failed to init QMI handle after %d ms * %d, err = %d\n\0".as_ptr()) as *mut u8), (250 as i32), (240 as i32), ret);
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                ret = qmi_add_server((*(svc)).svc_hdl, (((1070 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                if ((ret) < ((0 as i32))) {
                    cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_init_fn\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *const u8), ((b"Server add fail: %d\n\0".as_ptr()) as *mut u8), ret);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                cnss_plat_ipc_debug_log_print(cnss_plat_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_plat_ipc_init_fn\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *const u8), ((b"CNSS Platform IPC QMI Service is started\n\0".as_ptr()) as *mut u8));
                idr_init((((&raw mut (*(svc)).file_idr)) as *mut idr));
                {
                    __mutex_init((((&raw mut (*(svc)).file_idr_lock)) as *mut mutex), ((b"&svc->file_idr_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                return;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: release_svc_hdl
            2 => {
                qmi_handle_release((*(svc)).svc_hdl);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: free_svc_hdl
            3 => {
                kfree((((*(svc)).svc_hdl) as *const core::ffi::c_void));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1151
unsafe extern "C" fn cnss_plat_ipc_is_valid_dt_node_found() -> bool {
    let mut dn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        dn = of_find_node_with_property((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"qcom,wlan\0".as_ptr()) as *const u8));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_node_with_property(dn, ((b"qcom,wlan\0".as_ptr()) as *const u8)); dn = __v; __v }; }
            if !(!(dn).is_null()) { break '__kf_loop_1; }
            if of_device_is_available(((dn) as *const device_node)) {
                break '__kf_loop_1;
            }
        }
    }
    if !(dn).is_null() {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1168
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn cnss_plat_ipc_qmi_svc_init() -> i32 {
    if (!(cnss_plat_ipc_is_valid_dt_node_found())) {
        return ((19 as i32)).wrapping_neg();
    }
    cnss_plat_ipc_logging_init();
    schedule_work((((&raw mut (cnss_plat_ipc_init_work))) as *mut work_struct));
    return (0 as i32);
}

// source line 1186
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn cnss_plat_ipc_qmi_svc_exit() {
    let mut svc: *mut cnss_plat_ipc_qmi_svc_ctx = (((&raw mut (plat_ipc_qmi_svc))) as *mut cnss_plat_ipc_qmi_svc_ctx);
    cancel_work_sync((((&raw mut (cnss_plat_ipc_init_work))) as *mut work_struct));
    if !((*(svc)).svc_hdl).is_null() {
        qmi_handle_release((*(svc)).svc_hdl);
        kfree((((*(svc)).svc_hdl) as *const core::ffi::c_void));
        idr_destroy((((&raw mut (*(svc)).file_idr)) as *mut idr));
    }
    cnss_plat_ipc_logging_deinit();
}

