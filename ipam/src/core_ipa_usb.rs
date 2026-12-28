// ===========================================================================
// LAYER 1: Module Core Logic — ipa_usb
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/ipa_usb.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t46_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static teth_type_switch_tbl_ipa45: [[bool; 7]; 7] = unsafe { { let mut __init: [[bool; 7]; 7] = core::mem::zeroed();
__init[0][0] = ((1 as i32)) != 0;
__init[0][1] = ((0 as i32)) != 0;
__init[0][2] = ((1 as i32)) != 0;
__init[0][3] = ((0 as i32)) != 0;
__init[0][4] = ((0 as i32)) != 0;
__init[1][0] = ((0 as i32)) != 0;
__init[1][1] = ((1 as i32)) != 0;
__init[1][2] = ((0 as i32)) != 0;
__init[1][3] = ((0 as i32)) != 0;
__init[1][4] = ((0 as i32)) != 0;
__init[2][0] = ((1 as i32)) != 0;
__init[2][1] = ((0 as i32)) != 0;
__init[2][2] = ((1 as i32)) != 0;
__init[2][3] = ((0 as i32)) != 0;
__init[2][4] = ((0 as i32)) != 0;
__init[3][0] = ((1 as i32)) != 0;
__init[3][1] = ((1 as i32)) != 0;
__init[3][2] = ((1 as i32)) != 0;
__init[3][3] = ((1 as i32)) != 0;
__init[3][4] = ((0 as i32)) != 0;
__init[4][0] = ((0 as i32)) != 0;
__init[4][1] = ((0 as i32)) != 0;
__init[4][2] = ((0 as i32)) != 0;
__init[4][3] = ((0 as i32)) != 0;
__init[4][4] = ((1 as i32)) != 0;
__init } };
    pub static mut ipa3_usb_notify_remote_wakeup_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa3_usb_notify_remote_wakeup_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa3_usb_notify_remote_wakeup_work).entry)) as *mut list_head);
__init.func = Some(ipa3_usb_wq_notify_remote_wakeup);
__init } };
    pub static mut ipa3_usb_dpl_notify_remote_wakeup_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa3_usb_dpl_notify_remote_wakeup_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa3_usb_dpl_notify_remote_wakeup_work).entry)) as *mut list_head);
__init.func = Some(ipa3_usb_wq_dpl_notify_remote_wakeup);
__init } };
    pub static mut ipa3_usb_ctx: *mut ipa3_usb_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_context);
    pub static mut dbg_buff: [u8; 4096] = [0 as u8; 4096];
    pub static ipa3_ipa_usb_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa3_read_usb_state_info);
__init } };
    pub static mut usb_ops: ipa_usb_ops = unsafe { { let mut __init: ipa_usb_ops = core::mem::zeroed();
__init.init_teth_prot = Some(ipa_usb_init_teth_prot);
__init.xdci_connect = Some(ipa_usb_xdci_connect);
__init.xdci_disconnect = Some(ipa_usb_xdci_disconnect);
__init.deinit_teth_prot = Some(ipa_usb_deinit_teth_prot);
__init.xdci_suspend = Some(ipa_usb_xdci_suspend);
__init.xdci_resume = Some(ipa_usb_xdci_resume);
__init.ipa_usb_is_teth_prot_connected = Some(ipa_usb_is_teth_prot_connected);
__init } };
}
use __globals::teth_type_switch_tbl_ipa45;
use __globals::ipa3_usb_notify_remote_wakeup_work;
use __globals::ipa3_usb_dpl_notify_remote_wakeup_work;
use __globals::ipa3_usb_ctx;
use __globals::dbg_buff;
use __globals::ipa3_ipa_usb_ops;
use __globals::usb_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_usb_init_teth_prot: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_usb_init_teth_prot ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_usb_xdci_connect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_usb_xdci_connect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_usb_xdci_disconnect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_usb_xdci_disconnect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_usb_deinit_teth_prot: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_usb_deinit_teth_prot ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_usb_xdci_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_usb_xdci_suspend ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_usb_xdci_resume: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_usb_xdci_resume ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_usb_is_teth_prot_connected: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_usb_is_teth_prot_connected ; .previous");

// source line 227
unsafe extern "C" fn ipa3_usb_op_to_string(mut op: u32) -> *mut u8 {
    match ((op) as i128) {
        0 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_INIT_TETH_PROT\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_REQUEST_CHANNEL\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_CONNECT\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_DISCONNECT\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_RELEASE_CHANNEL\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_DEINIT_TETH_PROT\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_SUSPEND\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_SUSPEND_NO_RWAKEUP\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"IPA_USB_OP_RESUME\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNSUPPORTED\0".as_ptr()) as *mut u8);
}

// source line 253
unsafe extern "C" fn ipa3_usb_state_to_string(mut state: u32) -> *mut u8 {
    match ((state) as i128) {
        0 => '__kf_sw_1: {
            return ((b"IPA_USB_INVALID\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"IPA_USB_INITIALIZED\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"IPA_USB_CONNECTED\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"IPA_USB_STOPPED\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"IPA_USB_SUSPEND_REQUESTED\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"IPA_USB_SUSPENDED\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"IPA_USB_SUSPENDED_NO_RWAKEUP\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"IPA_USB_RESUME_IN_PROGRESS\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNSUPPORTED\0".as_ptr()) as *mut u8);
}

// source line 277
unsafe extern "C" fn ipa3_usb_notify_event_to_string(mut event: u32) -> *mut u8 {
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            return ((b"IPA_USB_DEVICE_READY\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"IPA_USB_REMOTE_WAKEUP\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"IPA_USB_SUSPEND_COMPLETED\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNSUPPORTED\0".as_ptr()) as *mut u8);
}

// source line 291
unsafe extern "C" fn ipa3_usb_get_teth_port_state() -> bool {
    if ((ipa3_usb_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_context))) {
        return ((0 as i32)) != 0;
    }
    if ((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset(((0 as i32)) as isize))).state) == ((((2 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 302
unsafe extern "C" fn ipa3_usb_set_state(mut new_state: u32, mut err_permit: bool, mut ttype: u32) -> bool {
    let mut flags: u64 = 0 as u64;
    let mut state_legal: i32 = (0 as i32);
    let mut state: u32 = 0 as u32;
    let mut rwakeup_pending: bool = false;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    state = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).state;
    rwakeup_pending = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).rwakeup_pending;
    match ((new_state) as i128) {
        0 => '__kf_sw_1: {
            if ((state) == ((((1 as i32)) as u32))) {
                state_legal = (1 as i32);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((((state) == ((((3 as i32)) as u32)))) || (((state) == ((0 as u32)))))) || ((((!(((ttype) == ((((1 as i32)) as u32)))))) && (((state) == ((((1 as i32)) as u32))))))) {
                state_legal = (1 as i32);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((((((((state) == ((((1 as i32)) as u32)))) || (((state) == ((((3 as i32)) as u32)))))) || (((state) == ((((7 as i32)) as u32)))))) || (((state) == ((((6 as i32)) as u32)))))) || ((((((err_permit) as i32)) != 0) && (((state) == ((((4 as i32)) as u32))))))) {
                state_legal = (1 as i32);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((((state) == ((((2 as i32)) as u32)))) || (((state) == ((((5 as i32)) as u32)))))) || (((state) == ((((6 as i32)) as u32))))) {
                state_legal = (1 as i32);
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((state) == ((((2 as i32)) as u32))) {
                state_legal = (1 as i32);
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((((state) == ((((4 as i32)) as u32)))) || ((((((err_permit) as i32)) != 0) && (((state) == ((((7 as i32)) as u32))))))) {
                state_legal = (1 as i32);
                rwakeup_pending = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((state) == ((((2 as i32)) as u32))) {
                state_legal = (1 as i32);
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if ((state) == ((((5 as i32)) as u32))) {
                state_legal = (1 as i32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            state_legal = (0 as i32);
            break '__kf_sw_1;
        },
    }
    if (state_legal) != 0 {
        if ((state) != (new_state)) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d ipa_usb %s state changed %s -> %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_set_state\0".as_ptr()) as *const u8), (375 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), ipa3_usb_state_to_string(state), ipa3_usb_state_to_string(new_state));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d ipa_usb %s state changed %s -> %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_set_state\0".as_ptr()) as *const u8), (375 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), ipa3_usb_state_to_string(state), ipa3_usb_state_to_string(new_state));
                    }
                }
            }
            ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).state = new_state;
            ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).rwakeup_pending = rwakeup_pending;
        }
    } else {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d invalid state change %s -> %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_set_state\0".as_ptr()) as *const u8), (383 as i32), ipa3_usb_state_to_string(state), ipa3_usb_state_to_string(new_state)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d invalid state change %s -> %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_set_state\0".as_ptr()) as *const u8), (383 as i32), ipa3_usb_state_to_string(state), ipa3_usb_state_to_string(new_state));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d invalid state change %s -> %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_set_state\0".as_ptr()) as *const u8), (383 as i32), ipa3_usb_state_to_string(state), ipa3_usb_state_to_string(new_state));
                }
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
    return (state_legal) != 0;
}

// source line 390
unsafe extern "C" fn ipa3_usb_check_legal_op(mut op: u32, mut ttype: u32) -> bool {
    let mut flags: u64 = 0 as u64;
    let mut is_legal: bool = ((0 as i32)) != 0;
    let mut state: u32 = 0 as u32;
    let mut is_dpl: bool = false;
    if ((ipa3_usb_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_context))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d ipa_usb_ctx is not initialized!\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_legal_op\0".as_ptr()) as *const u8), (399 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d ipa_usb_ctx is not initialized!\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_legal_op\0".as_ptr()) as *const u8), (399 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d ipa_usb_ctx is not initialized!\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_legal_op\0".as_ptr()) as *const u8), (399 as i32));
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    is_dpl = ((ttype) == ((((1 as i32)) as u32)));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    state = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).state;
    match ((op) as i128) {
        0 => '__kf_sw_1: {
            if ((((state) == ((0 as u32)))) || ((((!(is_dpl))) && (((state) == ((((1 as i32)) as u32))))))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((state) == ((((1 as i32)) as u32))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((state) == ((((1 as i32)) as u32)))) || (((state) == ((((3 as i32)) as u32))))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((((state) == ((((2 as i32)) as u32)))) || (((state) == ((((5 as i32)) as u32)))))) || (((state) == ((((6 as i32)) as u32))))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((((state) == ((((3 as i32)) as u32)))) || ((((!(is_dpl))) && (((state) == ((((1 as i32)) as u32))))))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((!(is_dpl))) || (((state) == ((((1 as i32)) as u32))))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((state) == ((((2 as i32)) as u32))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if ((state) == ((((2 as i32)) as u32))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((((state) == ((((5 as i32)) as u32)))) || (((state) == ((((6 as i32)) as u32))))) {
                is_legal = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            is_legal = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    if (!(is_legal)) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal %s operation: state=%s operation=%s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_legal_op\0".as_ptr()) as *const u8), (465 as i32), (if (((is_dpl) as i32)) != 0 { ((b"DPL\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), ipa3_usb_state_to_string(state), ipa3_usb_op_to_string(op)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal %s operation: state=%s operation=%s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_legal_op\0".as_ptr()) as *const u8), (465 as i32), (if (((is_dpl) as i32)) != 0 { ((b"DPL\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), ipa3_usb_state_to_string(state), ipa3_usb_op_to_string(op));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal %s operation: state=%s operation=%s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_legal_op\0".as_ptr()) as *const u8), (465 as i32), (if (((is_dpl) as i32)) != 0 { ((b"DPL\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), ipa3_usb_state_to_string(state), ipa3_usb_op_to_string(op));
                }
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
    return is_legal;
}

// source line 472
unsafe extern "C" fn ipa3_usb_notify_do(mut ttype: u32, mut event: u32) {
    let mut cb: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void) -> i32> = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void) -> i32>::None);
    let mut user_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Trying to notify USB with %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_notify_do\0".as_ptr()) as *const u8), (480 as i32), ipa3_usb_notify_event_to_string(event));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Trying to notify USB with %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_notify_do\0".as_ptr()) as *const u8), (480 as i32), ipa3_usb_notify_event_to_string(event));
            }
        }
    }
    cb = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).ipa_usb_notify_cb;
    user_data = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data;
    if (cb).is_some() {
        res = ((cb).unwrap_unchecked())(event, user_data);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Notified USB with %s. is_dpl=%d result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_notify_do\0".as_ptr()) as *const u8), (489 as i32), ipa3_usb_notify_event_to_string(event), ((((ttype) == ((((1 as i32)) as u32)))) as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Notified USB with %s. is_dpl=%d result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_notify_do\0".as_ptr()) as *const u8), (489 as i32), ipa3_usb_notify_event_to_string(event), ((((ttype) == ((((1 as i32)) as u32)))) as i32), res);
                }
            }
        }
    }
}

// source line 497
unsafe extern "C" fn ipa3_usb_device_ready_notify_cb() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_device_ready_notify_cb\0".as_ptr()) as *const u8), (499 as i32));
            }
        }
    }
    ipa3_usb_notify_do((0 as u32), (0 as u32));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_device_ready_notify_cb\0".as_ptr()) as *const u8), (502 as i32));
            }
        }
    }
}

// source line 505
unsafe extern "C" fn ipa3_usb_wq_notify_remote_wakeup(mut work: *mut work_struct) {
    let mut rwakeup_pending: bool = false;
    let mut flags: u64 = 0 as u64;
    let mut ttype: u32 = (0 as u32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    rwakeup_pending = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).rwakeup_pending;
    if (!(rwakeup_pending)) {
        rwakeup_pending = ((1 as i32)) != 0;
        ipa3_usb_notify_do(ttype, (((1 as i32)) as u32));
    }
    ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).rwakeup_pending = rwakeup_pending;
    spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
}

// source line 526
unsafe extern "C" fn ipa3_usb_wq_dpl_notify_remote_wakeup(mut work: *mut work_struct) {
    let mut rwakeup_pending: bool = false;
    let mut flags: u64 = 0 as u64;
    let mut ttype: u32 = (((1 as i32)) as u32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    rwakeup_pending = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).rwakeup_pending;
    if (!(rwakeup_pending)) {
        rwakeup_pending = ((1 as i32)) != 0;
        ipa3_usb_notify_do(ttype, (((1 as i32)) as u32));
    }
    ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).rwakeup_pending = rwakeup_pending;
    spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
}

// source line 547
unsafe extern "C" fn ipa3_usb_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    let mut ttype_ctx: *mut ipa3_usb_transport_type_ctx = ((p) as *mut ipa3_usb_transport_type_ctx);
    let mut flags: u64 = 0 as u64;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_pm_cb\0".as_ptr()) as *const u8), (553 as i32));
            }
        }
    }
    if ((event) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_pm_cb\0".as_ptr()) as *const u8), (556 as i32), event) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_pm_cb\0".as_ptr()) as *const u8), (556 as i32), event);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Unexpected event %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_pm_cb\0".as_ptr()) as *const u8), (556 as i32), event);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_usb_211();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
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
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d state is %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_pm_cb\0".as_ptr()) as *const u8), (563 as i32), ipa3_usb_state_to_string((*(ttype_ctx)).state));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d state is %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_pm_cb\0".as_ptr()) as *const u8), (563 as i32), ipa3_usb_state_to_string((*(ttype_ctx)).state));
            }
        }
    }
    if (((*(ttype_ctx)).state) == ((((5 as i32)) as u32))) {
        queue_work((*(ipa3_usb_ctx)).wq, ((*(ttype_ctx)).pm_ctx).remote_wakeup_work);
    }
    spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_pm_cb\0".as_ptr()) as *const u8), (568 as i32));
            }
        }
    }
}

// source line 571
unsafe extern "C" fn ipa3_usb_teth_prot_to_string(mut teth_prot: u32) -> *mut u8 {
    match ((teth_prot) as i128) {
        0 => '__kf_sw_1: {
            return ((b"rndis_ipa\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"ecm_ipa\0".as_ptr()) as *mut u8);
        },
        2 | 3 => '__kf_sw_1: {
            return ((b"teth_bridge\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"teth_bridge_cv2x\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"dpl\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((b"unsupported\0".as_ptr()) as *mut u8);
}

// source line 592
unsafe extern "C" fn ipa3_usb_teth_bridge_prot_to_string(mut teth_prot: u32) -> *mut u8 {
    match ((teth_prot) as i128) {
        2 => '__kf_sw_1: {
            return ((b"rmnet\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"rmnet_cv2x\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"mbim\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((b"unsupported\0".as_ptr()) as *mut u8);
}

// source line 609
unsafe extern "C" fn ipa3_usb_init_teth_bridge(mut teth_prot: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    if ((teth_prot) == ((((5 as i32)) as u32))) {
        result = ipa3_teth_bridge_init((((((((&raw mut (*(ipa3_usb_ctx)).teth_bridge_params)) as *mut teth_bridge_init_params)).wrapping_offset(((1 as i32)) as isize))) as *mut teth_bridge_init_params));
    } else {
        result = ipa3_teth_bridge_init((((((((&raw mut (*(ipa3_usb_ctx)).teth_bridge_params)) as *mut teth_bridge_init_params)).wrapping_offset(((0 as i32)) as isize))) as *mut teth_bridge_init_params));
    }
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Failed to initialize teth_bridge\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_init_teth_bridge\0".as_ptr()) as *const u8), (622 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Failed to initialize teth_bridge\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_init_teth_bridge\0".as_ptr()) as *const u8), (622 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Failed to initialize teth_bridge\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_init_teth_bridge\0".as_ptr()) as *const u8), (622 as i32));
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 629
unsafe extern "C" fn ipa3_usb_register_pm(mut ttype: u32) -> i32 {
    let mut ttype_ctx: *mut ipa3_usb_transport_type_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_transport_type_ctx);
    let mut result: i32 = 0 as i32;
    let mut consumer: u32 = 0 as u32;
    '__lbl_fail_pm_reg: {
        '__lbl_fail_pm_cons: {
            ttype_ctx = (((((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))) as *mut ipa3_usb_transport_type_ctx);
            if (((((!(((ttype) == ((((1 as i32)) as u32)))))) && ((((*(ipa3_usb_ctx)).num_init_prot) > ((0 as i32)))))) && (((ttype) != ((((2 as i32)) as u32))))) {
                return (0 as i32);
            }
            memset((((((&raw mut ((*(ttype_ctx)).pm_ctx).reg_params)) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
            (((*(ttype_ctx)).pm_ctx).reg_params).name = (((if ((ttype) == ((((1 as i32)) as u32))) { ((b"USB DPL\0".as_ptr()) as *mut u8) } else { (if ((ttype) == ((((2 as i32)) as u32))) { ((b"USB2\0".as_ptr()) as *mut u8) } else { ((b"USB\0".as_ptr()) as *mut u8) }) })) as *const u8);
            (((*(ttype_ctx)).pm_ctx).reg_params).callback = Some(ipa3_usb_pm_cb);
            (((*(ttype_ctx)).pm_ctx).reg_params).user_data = ((ttype_ctx) as *mut core::ffi::c_void);
            (((*(ttype_ctx)).pm_ctx).reg_params).group = (0 as u32);
            result = ipa_pm_register((((&raw mut ((*(ttype_ctx)).pm_ctx).reg_params)) as *mut ipa_pm_register_params), (((&raw mut ((*(ttype_ctx)).pm_ctx).hdl)) as *mut u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_pm\0".as_ptr()) as *const u8), (661 as i32), result) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_pm\0".as_ptr()) as *const u8), (661 as i32), result);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_pm\0".as_ptr()) as *const u8), (661 as i32), result);
                        }
                    }
                }
                break '__lbl_fail_pm_reg;
            }
            consumer = (((if ((ttype) == ((((1 as i32)) as u32))) { (27 as i32) } else { (if ((ttype) == ((((2 as i32)) as u32))) { (21 as i32) } else { (19 as i32) }) })) as u32);
            result = ipa_pm_associate_ipa_cons_to_client(((*(ttype_ctx)).pm_ctx).hdl, consumer);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_pm\0".as_ptr()) as *const u8), (672 as i32), result) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_pm\0".as_ptr()) as *const u8), (672 as i32), result);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_pm\0".as_ptr()) as *const u8), (672 as i32), result);
                        }
                    }
                }
                break '__lbl_fail_pm_cons;
            }
            return (0 as i32);
        } // label: fail_pm_cons
        ipa_pm_deregister(((*(ttype_ctx)).pm_ctx).hdl);
    } // label: fail_pm_reg
    memset((((((&raw mut ((*(ttype_ctx)).pm_ctx).reg_params)) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    return result;
    0 as i32
}

// source line 686
unsafe extern "C" fn ipa3_usb_deregister_pm(mut ttype: u32) -> i32 {
    let mut pm_ctx: *mut ipa3_usb_pm_context = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx)) as *mut ipa3_usb_pm_context);
    let mut result: i32 = ipa_pm_deregister((*(pm_ctx)).hdl);
    if (result) != 0 {
        return result;
    }
    memset((((((&raw mut (*(pm_ctx)).reg_params)) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    return (0 as i32);
}

// source line 700
unsafe extern "C" fn ipa3_usb_is_teth_switch_valid(mut new_teth: u32) -> bool {
    let mut old_teth: u32 = 0 as u32;
    let mut ipa_r_rev: u32 = 0 as u32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Start new_teth=%s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (706 as i32), ipa3_usb_teth_prot_to_string(new_teth));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Start new_teth=%s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (706 as i32), ipa3_usb_teth_prot_to_string(new_teth));
            }
        }
    }
    if (((if ((new_teth) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((new_teth) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) == ((1 as i32))) {
        return ((1 as i32)) != 0;
    }
    if ((ipa_get_hw_type()) != ((((17 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    ipa_r_rev = ipa3_get_r_rev_version();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d ipa_r_rev=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (715 as i32), ipa_r_rev);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d ipa_r_rev=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (715 as i32), ipa_r_rev);
            }
        }
    }
    if ((((ipa_r_rev) != ((((10 as i32)) as u32)))) && (((ipa_r_rev) != ((((13 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    if ((ipa3_usb_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_context))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Invalid context\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (722 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Invalid context\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (722 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Invalid context\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (722 as i32));
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    if ((((new_teth) < ((0 as u32)))) || (((new_teth) >= ((((7 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Invalid new_teth %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (727 as i32), new_teth) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Invalid new_teth %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (727 as i32), new_teth);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Invalid new_teth %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (727 as i32), new_teth);
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    if (!(((*(ipa3_usb_ctx)).prev_teth).valid)) {
        ((*(ipa3_usb_ctx)).prev_teth).teth = new_teth;
        ((*(ipa3_usb_ctx)).prev_teth).valid = ((1 as i32)) != 0;
        return ((1 as i32)) != 0;
    }
    old_teth = ((*(ipa3_usb_ctx)).prev_teth).teth;
    if (*((((((((&raw const (teth_type_switch_tbl_ipa45))) as *mut [bool; 7])).wrapping_offset((old_teth) as isize))) as *const bool)).wrapping_offset((new_teth) as isize)) {
        ((*(ipa3_usb_ctx)).prev_teth).teth = new_teth;
        return ((1 as i32)) != 0;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Invalid teth switch %s -> %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (745 as i32), ipa3_usb_teth_prot_to_string(old_teth), ipa3_usb_teth_prot_to_string(new_teth));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Invalid teth switch %s -> %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_is_teth_switch_valid\0".as_ptr()) as *const u8), (745 as i32), ipa3_usb_teth_prot_to_string(old_teth), ipa3_usb_teth_prot_to_string(new_teth));
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 750
unsafe extern "C" fn ipa_usb_set_lock_unlock(mut is_lock: bool) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_set_lock_unlock\0".as_ptr()) as *const u8), (752 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_set_lock_unlock\0".as_ptr()) as *const u8), (752 as i32));
            }
        }
    }
    if is_lock {
        mutex_lock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    } else {
        mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_set_lock_unlock\0".as_ptr()) as *const u8), (757 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_set_lock_unlock\0".as_ptr()) as *const u8), (757 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_usb_init_teth_prot(mut teth_prot: u32, mut teth_params: *mut ipa_usb_teth_params, mut ipa_usb_notify_cb: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void) -> i32>, mut user_data: *mut core::ffi::c_void) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ttype: u32 = 0 as u32;
    let mut teth_prot_ptr: *mut ipa3_usb_teth_prot_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_teth_prot_context);
    let mut rndis_ptr: *mut ipa_usb_init_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_init_params);
    let mut ecm_ptr: *mut ecm_ipa_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ecm_ipa_params);
    '__lbl_bad_params: {
        '__lbl_teth_prot_init_fail: {
            result = ((14 as i32)).wrapping_neg();
            mutex_lock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (773 as i32));
                    }
                }
            }
            if ((((((((((teth_prot) < ((0 as u32)))) || (((teth_prot) >= ((((7 as i32)) as u32)))))) || (((((((teth_prot) == ((0 as u32)))) || (((teth_prot) == ((((1 as i32)) as u32)))))) && (((teth_params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_teth_params)))))))) || (((((match (ipa_usb_notify_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64)))))) || (((user_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (778 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (778 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (778 as i32));
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bad_params;
            }
            ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
            if (!(ipa3_usb_check_legal_op((0 as u32), ttype))) {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (786 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (786 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (786 as i32));
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bad_params;
            }
            teth_prot_ptr = (((((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))) as *mut ipa3_usb_teth_prot_context);
            result = ipa3_usb_register_pm(ttype);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d Failed registering IPA PM\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (795 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Failed registering IPA PM\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (795 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Failed registering IPA PM\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (795 as i32));
                        }
                    }
                }
                break '__lbl_bad_params;
            }
            if (!((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).ipa_usb_notify_cb).is_some())) {
                ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).ipa_usb_notify_cb = ipa_usb_notify_cb;
            } else {
                if (!(((ttype) == ((((1 as i32)) as u32))))) {
                    if ((((match (((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).ipa_usb_notify_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) != (((match (ipa_usb_notify_cb) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
                        {
                            { {
}
_printk(((b"\x013ipa_usb %s:%d Got different notify_cb\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (805 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Got different notify_cb\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (805 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Got different notify_cb\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (805 as i32));
                                }
                            }
                        }
                        result = ((22 as i32)).wrapping_neg();
                        break '__lbl_bad_params;
                    }
                } else {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d Already has dpl_notify_cb\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (810 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Already has dpl_notify_cb\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (810 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Already has dpl_notify_cb\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (810 as i32));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
            }
            match ((teth_prot) as i128) {
                0 | 1 => '__kf_sw_1: {
                    if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state) != ((((2 as i32)) as u32))) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (822 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (822 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                }
                            }
                        }
                        result = ((1 as i32)).wrapping_neg();
                        break '__lbl_bad_params;
                    }
                    ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).user_data = user_data;
                    if ((teth_prot) == ((0 as u32))) {
                        rndis_ptr = (((&raw mut ((*(teth_prot_ptr)).teth_prot_params).rndis)) as *mut ipa_usb_init_params);
                        (*(rndis_ptr)).device_ready_notify = Some(ipa3_usb_device_ready_notify_cb);
                        memcpy((((((&raw mut (*(rndis_ptr)).host_ethaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(teth_params)).host_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
                        memcpy((((((&raw mut (*(rndis_ptr)).device_ethaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(teth_params)).device_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
                        result = rndis_ipa_init(rndis_ptr);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d Failed to initialize %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (844 as i32), ipa3_usb_teth_prot_to_string(teth_prot)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Failed to initialize %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (844 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Failed to initialize %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (844 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                    }
                                }
                            }
                            break '__lbl_teth_prot_init_fail;
                        }
                    } else {
                        ecm_ptr = (((&raw mut ((*(teth_prot_ptr)).teth_prot_params).ecm)) as *mut ecm_ipa_params);
                        (*(ecm_ptr)).device_ready_notify = Some(ipa3_usb_device_ready_notify_cb);
                        memcpy((((((&raw mut (*(ecm_ptr)).host_ethaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(teth_params)).host_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
                        memcpy((((((&raw mut (*(ecm_ptr)).device_ethaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(teth_params)).device_ethaddr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
                        result = ecm_ipa_init(ecm_ptr);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d Failed to initialize %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (864 as i32), ipa3_usb_teth_prot_to_string(teth_prot)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Failed to initialize %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (864 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Failed to initialize %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (864 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                    }
                                }
                            }
                            break '__lbl_teth_prot_init_fail;
                        }
                    }
                    (*(teth_prot_ptr)).state = (0 as u32);
                    { let __lp = ((&raw mut (*(ipa3_usb_ctx)).num_init_prot)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d initialized %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (872 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d initialized %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (872 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                            }
                        }
                    }
                    break '__kf_sw_1;
                },
                2 | 3 => '__kf_sw_1: {
                    if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state) != ((((2 as i32)) as u32))) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (879 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (879 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                }
                            }
                        }
                        result = ((1 as i32)).wrapping_neg();
                        break '__lbl_bad_params;
                    }
                    ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).user_data = user_data;
                    result = ipa3_usb_init_teth_bridge(teth_prot);
                    if (result) != 0 {
                        break '__lbl_teth_prot_init_fail;
                    }
                    ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state = (0 as u32);
                    { let __lp = ((&raw mut (*(ipa3_usb_ctx)).num_init_prot)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d initialized %s %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (894 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d initialized %s %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (894 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                            }
                        }
                    }
                    ipa3_register_client_callback(Some(ipa_usb_set_lock_unlock), Some(ipa3_usb_get_teth_port_state), (((18 as i32)) as u32));
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state) != ((((2 as i32)) as u32))) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (908 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (908 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                                }
                            }
                        }
                        result = ((1 as i32)).wrapping_neg();
                        break '__lbl_bad_params;
                    }
                    ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).user_data = user_data;
                    result = ipa3_usb_init_teth_bridge(teth_prot);
                    if (result) != 0 {
                        break '__lbl_teth_prot_init_fail;
                    }
                    ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state = (0 as u32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d initialized %s %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (922 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d initialized %s %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (922 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                            }
                        }
                    }
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state) != ((((2 as i32)) as u32))) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d DPL already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (927 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d DPL already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (927 as i32));
                                }
                            }
                        }
                        result = ((1 as i32)).wrapping_neg();
                        break '__lbl_bad_params;
                    }
                    ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).user_data = user_data;
                    ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state = (0 as u32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d initialized DPL\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (934 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d initialized DPL\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (934 as i32));
                            }
                        }
                    }
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d unexpected tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (937 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d unexpected tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (937 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d unexpected tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (937 as i32));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                },
            }
            if (!(ipa3_usb_set_state((((1 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (943 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (943 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (943 as i32));
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_init_teth_prot\0".as_ptr()) as *const u8), (945 as i32));
                    }
                }
            }
            mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
            return (0 as i32);
        } // label: teth_prot_init_fail
        if ((((((ttype) == ((((1 as i32)) as u32)))) || ((((*(ipa3_usb_ctx)).num_init_prot) == ((0 as i32)))))) || (((teth_prot) == ((((5 as i32)) as u32))))) {
            ipa3_usb_deregister_pm(ttype);
        }
    } // label: bad_params
    mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    return result;
    0 as i32
}

// source line 961
unsafe extern "C" fn ipa3_usb_gsi_evt_err_cb(mut notify: *mut gsi_evt_err_notify) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_evt_err_cb\0".as_ptr()) as *const u8), (963 as i32));
            }
        }
    }
    if (!(!(notify).is_null())) {
        return;
    }
    {
        { {
}
_printk(((b"\x013ipa_usb %s:%d Received event error %d, description: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_evt_err_cb\0".as_ptr()) as *const u8), (967 as i32), (*(notify)).evt_id, (((*(notify)).err_desc) as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Received event error %d, description: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_evt_err_cb\0".as_ptr()) as *const u8), (967 as i32), (*(notify)).evt_id, (((*(notify)).err_desc) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Received event error %d, description: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_evt_err_cb\0".as_ptr()) as *const u8), (967 as i32), (*(notify)).evt_id, (((*(notify)).err_desc) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_evt_err_cb\0".as_ptr()) as *const u8), (968 as i32));
            }
        }
    }
}

// source line 971
unsafe extern "C" fn ipa3_usb_gsi_chan_err_cb(mut notify: *mut gsi_chan_err_notify) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_chan_err_cb\0".as_ptr()) as *const u8), (973 as i32));
            }
        }
    }
    if (!(!(notify).is_null())) {
        return;
    }
    {
        { {
}
_printk(((b"\x013ipa_usb %s:%d Received channel error %d, description: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_chan_err_cb\0".as_ptr()) as *const u8), (977 as i32), (*(notify)).evt_id, (((*(notify)).err_desc) as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Received channel error %d, description: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_chan_err_cb\0".as_ptr()) as *const u8), (977 as i32), (*(notify)).evt_id, (((*(notify)).err_desc) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Received channel error %d, description: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_chan_err_cb\0".as_ptr()) as *const u8), (977 as i32), (*(notify)).evt_id, (((*(notify)).err_desc) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_gsi_chan_err_cb\0".as_ptr()) as *const u8), (978 as i32));
            }
        }
    }
}

// source line 981
unsafe extern "C" fn ipa3_usb_check_chan_params(mut params: *mut ipa_usb_xdci_chan_params) -> bool {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d gevntcount_low_addr = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (984 as i32), (*(params)).gevntcount_low_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d gevntcount_hi_addr = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (986 as i32), (((*(params)).gevntcount_hi_addr) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d dir = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (987 as i32), (*(params)).dir);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d xfer_ring_len = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (988 as i32), (((*(params)).xfer_ring_len) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d last_trb_addr_iova = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (990 as i32), ((((*(params)).xfer_scratch).last_trb_addr_iova) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d const_buffer_size = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (992 as i32), ((((*(params)).xfer_scratch).const_buffer_size) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d depcmd_low_addr = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (994 as i32), ((*(params)).xfer_scratch).depcmd_low_addr);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d depcmd_hi_addr = %x\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (996 as i32), ((((*(params)).xfer_scratch).depcmd_hi_addr) as i32));
            }
        }
    }
    if (((((((((((*(params)).teth_prot) < ((0 as u32)))) || ((((*(params)).teth_prot) >= ((((7 as i32)) as u32)))))) || (({ let __a: i32 = (((*(params)).xfer_ring_len) as i32); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || (((((((*(params)).xfer_scratch).const_buffer_size) as i32)) < ((1 as i32)))))) || (((((((*(params)).xfer_scratch).const_buffer_size) as i32)) > ((31 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1003 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1003 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1003 as i32));
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    match (((*(params)).teth_prot) as i128) {
        4 | 0 | 1 => '__kf_sw_1: {
            if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset(((*(params)).teth_prot) as isize))).state) == ((((2 as i32)) as u32))) {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1016 as i32), ipa3_usb_teth_prot_to_string((*(params)).teth_prot)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1016 as i32), ipa3_usb_teth_prot_to_string((*(params)).teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1016 as i32), ipa3_usb_teth_prot_to_string((*(params)).teth_prot));
                        }
                    }
                }
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 | 5 | 3 => '__kf_sw_1: {
            if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset(((*(params)).teth_prot) as isize))).state) == ((((2 as i32)) as u32))) {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1029 as i32), ipa3_usb_teth_bridge_prot_to_string((*(params)).teth_prot)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1029 as i32), ipa3_usb_teth_bridge_prot_to_string((*(params)).teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1029 as i32), ipa3_usb_teth_bridge_prot_to_string((*(params)).teth_prot));
                        }
                    }
                }
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d Unknown tethering protocol (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1035 as i32), (*(params)).teth_prot) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Unknown tethering protocol (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1035 as i32), (*(params)).teth_prot);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Unknown tethering protocol (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_chan_params\0".as_ptr()) as *const u8), (1035 as i32), (*(params)).teth_prot);
                    }
                }
            }
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 1041
unsafe extern "C" fn ipa3_usb_smmu_map_xdci_channel(mut params: *mut ipa_usb_xdci_chan_params, mut map: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut gevntcount_r: u32 = (({ let mut __x: u32 = (*(params)).gevntcount_low_addr;
((((__x) as u64)).wrapping_sub({ let __a: u64 = ((__x) as u64); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }) as u32);
    let mut xfer_scratch_r: u32 = (({ let mut __x: u32 = ((*(params)).xfer_scratch).depcmd_low_addr;
((((__x) as u64)).wrapping_sub({ let __a: u64 = ((__x) as u64); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }) as u32);
    if ((gevntcount_r) != (xfer_scratch_r)) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d No support more than 1 page map for USB regs\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1050 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d No support more than 1 page map for USB regs\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1050 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d No support more than 1 page map for USB regs\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1050 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_usb_212();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((22 as i32)).wrapping_neg();
    }
    if map {
        if ((((*(ipa3_usb_ctx)).smmu_reg_map).cnt) == ((0 as i32))) {
            ((*(ipa3_usb_ctx)).smmu_reg_map).addr = ((gevntcount_r) as u64);
            result = ipa3_smmu_map_peer_reg(((*(ipa3_usb_ctx)).smmu_reg_map).addr, ((1 as i32)) != 0, (0 as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to map USB regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1063 as i32), result) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to map USB regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1063 as i32), result);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to map USB regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1063 as i32), result);
                        }
                    }
                }
                return result;
            }
        } else {
            if ((((gevntcount_r) as u64)) != (((*(ipa3_usb_ctx)).smmu_reg_map).addr)) {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d No support for map different reg\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1069 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d No support for map different reg\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1069 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d No support for map different reg\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1069 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
        { let __lp = ((&raw mut ((*(ipa3_usb_ctx)).smmu_reg_map).cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if ((((gevntcount_r) as u64)) != (((*(ipa3_usb_ctx)).smmu_reg_map).addr)) {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d No support for map different reg\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1077 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d No support for map different reg\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1077 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d No support for map different reg\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1077 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((*(ipa3_usb_ctx)).smmu_reg_map).cnt) == ((1 as i32))) {
            result = ipa3_smmu_map_peer_reg(((*(ipa3_usb_ctx)).smmu_reg_map).addr, ((0 as i32)) != 0, (0 as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to unmap USB regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1087 as i32), result) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to unmap USB regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1087 as i32), result);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to unmap USB regs %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1087 as i32), result);
                        }
                    }
                }
                return result;
            }
        }
        { let __lp = ((&raw mut ((*(ipa3_usb_ctx)).smmu_reg_map).cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    result = ipa3_smmu_map_peer_buff((*(params)).xfer_ring_base_addr_iova, (((*(params)).xfer_ring_len) as u32), map, (*(params)).sgt_xfer_rings, (0 as u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to map Xfer ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1098 as i32), result) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to map Xfer ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1098 as i32), result);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to map Xfer ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1098 as i32), result);
                }
            }
        }
        return result;
    }
    result = ipa3_smmu_map_peer_buff((*(params)).data_buff_base_addr_iova, (*(params)).data_buff_base_len, map, (*(params)).sgt_data_buff, (0 as u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to map TRBs buff %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1106 as i32), result) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to map TRBs buff %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1106 as i32), result);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to map TRBs buff %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_smmu_map_xdci_channel\0".as_ptr()) as *const u8), (1106 as i32), result);
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 1113
unsafe extern "C" fn ipa3_usb_request_xdci_channel(mut params: *mut ipa_usb_xdci_chan_params, mut dir: u32, mut out_params: *mut ipa_req_chan_out_params) -> i32 {
    let mut result: i32 = ((14 as i32)).wrapping_neg();
    let mut chan_params: ipa_request_gsi_channel_params = core::mem::zeroed::<ipa_request_gsi_channel_params>();
    let mut ttype: u32 = 0 as u32;
    let mut teth_prot: u32 = 0 as u32;
    let mut rndis_ptr: *mut ipa_usb_init_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_init_params);
    let mut ecm_ptr: *mut ecm_ipa_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ecm_ipa_params);
    let mut xdci_ch_params: *mut ipa_usb_xdci_chan_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_xdci_chan_params);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1126 as i32));
            }
        }
    }
    if ((((((params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_xdci_chan_params)))) || (((out_params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_req_chan_out_params)))))) || ((!(ipa3_usb_check_chan_params(params))))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1129 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1129 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1129 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ttype = (((if (((*(params)).teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if (((*(params)).teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
    teth_prot = (*(params)).teth_prot;
    if (!(ipa3_usb_check_legal_op((((1 as i32)) as u32), ttype))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1137 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1137 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1137 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    rndis_ptr = (((&raw mut (((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).teth_prot_params).rndis)) as *mut ipa_usb_init_params);
    ecm_ptr = (((&raw mut (((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).teth_prot_params).ecm)) as *mut ecm_ipa_params);
    memset((((((&raw mut (chan_params))) as *mut ipa_request_gsi_channel_params)) as *mut core::ffi::c_void), (0 as i32), (504u64));
    (((chan_params).ipa_ep_cfg).mode).mode = (0 as u32);
    if (((*(params)).dir) == ((((1 as i32)) as u32))) {
        (chan_params).client = (((18 as i32)) as u32);
    } else {
        (chan_params).client = (((if (((*(params)).teth_prot) == ((((4 as i32)) as u32))) { (27 as i32) } else { (19 as i32) })) as u32);
    }
    match (((*(params)).teth_prot) as i128) {
        0 => '__kf_sw_1: {
            (chan_params).r#priv = (*(rndis_ptr)).private;
            if (((*(params)).dir) == ((0 as u32))) {
                (chan_params).notify = (*(rndis_ptr)).ipa_tx_notify;
            } else {
                (chan_params).notify = (*(rndis_ptr)).ipa_rx_notify;
            }
            (chan_params).skip_ep_cfg = (*(rndis_ptr)).skip_ep_cfg;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (chan_params).r#priv = (*(ecm_ptr)).private;
            if (((*(params)).dir) == ((0 as u32))) {
                (chan_params).notify = (*(ecm_ptr)).ecm_ipa_tx_dp_notify;
            } else {
                (chan_params).notify = (*(ecm_ptr)).ecm_ipa_rx_dp_notify;
            }
            (chan_params).skip_ep_cfg = (*(ecm_ptr)).skip_ep_cfg;
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            (chan_params).r#priv = ((*((((&raw mut (*(ipa3_usb_ctx)).teth_bridge_params)) as *mut teth_bridge_init_params)).wrapping_offset(((0 as i32)) as isize))).private_data;
            (chan_params).notify = ((*((((&raw mut (*(ipa3_usb_ctx)).teth_bridge_params)) as *mut teth_bridge_init_params)).wrapping_offset(((0 as i32)) as isize))).usb_notify_cb;
            (chan_params).skip_ep_cfg = ((*((((&raw mut (*(ipa3_usb_ctx)).teth_bridge_params)) as *mut teth_bridge_init_params)).wrapping_offset(((0 as i32)) as isize))).skip_ep_cfg;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (chan_params).r#priv = ((*((((&raw mut (*(ipa3_usb_ctx)).teth_bridge_params)) as *mut teth_bridge_init_params)).wrapping_offset(((1 as i32)) as isize))).private_data;
            (chan_params).notify = ((*((((&raw mut (*(ipa3_usb_ctx)).teth_bridge_params)) as *mut teth_bridge_init_params)).wrapping_offset(((1 as i32)) as isize))).usb_notify_cb;
            (chan_params).skip_ep_cfg = ((*((((&raw mut (*(ipa3_usb_ctx)).teth_bridge_params)) as *mut teth_bridge_init_params)).wrapping_offset(((1 as i32)) as isize))).skip_ep_cfg;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (chan_params).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (chan_params).notify = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>::None);
            (chan_params).skip_ep_cfg = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    result = ipa3_usb_smmu_map_xdci_channel(params, ((1 as i32)) != 0);
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to smmu map %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1198 as i32), result) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to smmu map %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1198 as i32), result);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to smmu map %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1198 as i32), result);
                }
            }
        }
        return result;
    }
    if ((dir) == ((0 as u32))) {
        xdci_ch_params = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).ul_ch_params)) as *mut ipa_usb_xdci_chan_params);
    } else {
        xdci_ch_params = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).dl_ch_params)) as *mut ipa_usb_xdci_chan_params);
    }
    (*(xdci_ch_params)) = (*(params));
    result = ipa_smmu_store_sgt((((&raw mut (*(xdci_ch_params)).sgt_xfer_rings)) as *mut *mut sg_table), (*(params)).sgt_xfer_rings);
    if (result) != 0 {
        return result;
    }
    result = ipa_smmu_store_sgt((((&raw mut (*(xdci_ch_params)).sgt_data_buff)) as *mut *mut sg_table), (*(params)).sgt_data_buff);
    if (result) != 0 {
        ipa_smmu_free_sgt((((&raw mut (*(xdci_ch_params)).sgt_xfer_rings)) as *mut *mut sg_table));
        return result;
    }
    (chan_params).keep_ipa_awake = (*(params)).keep_ipa_awake;
    ((chan_params).evt_ring_params).intf = (((3 as i32)) as u32);
    ((chan_params).evt_ring_params).intr = (0 as u32);
    ((chan_params).evt_ring_params).re_size = (((16 as i32)) as u32);
    ((chan_params).evt_ring_params).ring_len = (((((*(params)).xfer_ring_len) as u32)).wrapping_sub(((chan_params).evt_ring_params).re_size));
    ((chan_params).evt_ring_params).ring_base_addr = (*(params)).xfer_ring_base_addr_iova;
    ((chan_params).evt_ring_params).ring_base_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((chan_params).evt_ring_params).int_modt = (0 as u16);
    ((chan_params).evt_ring_params).int_modt = (0 as u16);
    ((chan_params).evt_ring_params).intvec = (0 as u32);
    ((chan_params).evt_ring_params).msi_addr = ((((((*(params)).xfer_scratch).depcmd_low_addr) as u64)).wrapping_add(((((((*(params)).xfer_scratch).depcmd_hi_addr) as u64)) << (((32 as i32)) as u32))));
    ((chan_params).evt_ring_params).rp_update_addr = (0 as u64);
    ((chan_params).evt_ring_params).exclusive = ((1 as i32)) != 0;
    ((chan_params).evt_ring_params).err_cb = Some(ipa3_usb_gsi_evt_err_cb);
    ((chan_params).evt_ring_params).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((chan_params).evt_scratch).xdci)) as *mut gsi_xdci_evt_scratch)).gevntcount_low_addr)) as *mut u32, (*(params)).gevntcount_low_addr);
    gsi_xdci_evt_scratch::__bf_set_gevntcount_hi_addr((((&raw mut ((chan_params).evt_scratch).xdci)) as *mut gsi_xdci_evt_scratch), (((*(params)).gevntcount_hi_addr) as u32));
    ((chan_params).chan_params).prot = (((3 as i32)) as u32);
    ((chan_params).chan_params).dir = (*(params)).dir;
    ((chan_params).chan_params).re_size = (((16 as i32)) as u32);
    ((chan_params).chan_params).ring_len = (((*(params)).xfer_ring_len) as u32);
    ((chan_params).chan_params).ring_base_addr = (*(params)).xfer_ring_base_addr_iova;
    ((chan_params).chan_params).ring_base_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((ipa_get_hw_type()) >= ((((14 as i32)) as u32))) {
        ((chan_params).chan_params).use_db_eng = (0 as u32);
    } else {
        ((chan_params).chan_params).use_db_eng = (((1 as i32)) as u32);
    }
    ((chan_params).chan_params).db_in_bytes = (((1 as i32)) as u8);
    ((chan_params).chan_params).max_prefetch = (0 as u32);
    if (((*(params)).dir) == ((0 as u32))) {
        ((chan_params).chan_params).low_weight = (((5 as i32)) as u8);
    } else {
        ((chan_params).chan_params).low_weight = (((4 as i32)) as u8);
    }
    ((chan_params).chan_params).xfer_cb = (Option::<unsafe extern "C" fn(*mut gsi_chan_xfer_notify)>::None);
    ((chan_params).chan_params).err_cb = Some(ipa3_usb_gsi_chan_err_cb);
    ((chan_params).chan_params).chan_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    gsi_xdci_channel_scratch::__bf_set_last_trb_addr((((&raw mut ((chan_params).chan_scratch).xdci)) as *mut gsi_xdci_channel_scratch), ((((*(params)).xfer_scratch).last_trb_addr_iova) as u32));
    gsi_xdci_channel_scratch::__bf_set_xferrscidx((((&raw mut ((chan_params).chan_scratch).xdci)) as *mut gsi_xdci_channel_scratch), (0 as u32));
    gsi_xdci_channel_scratch::__bf_set_const_buffer_size((((&raw mut ((chan_params).chan_scratch).xdci)) as *mut gsi_xdci_channel_scratch), ((((*(params)).xfer_scratch).const_buffer_size) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((chan_params).chan_scratch).xdci)) as *mut gsi_xdci_channel_scratch)).depcmd_low_addr)) as *mut u32, ((*(params)).xfer_scratch).depcmd_low_addr);
    gsi_xdci_channel_scratch::__bf_set_depcmd_hi_addr((((&raw mut ((chan_params).chan_scratch).xdci)) as *mut gsi_xdci_channel_scratch), ((((*(params)).xfer_scratch).depcmd_hi_addr) as u32));
    if ((ipa_get_hw_type()) < ((((14 as i32)) as u32))) {
        gsi_xdci_channel_scratch::__bf_set_outstanding_threshold((((&raw mut ((chan_params).chan_scratch).xdci)) as *mut gsi_xdci_channel_scratch), (((((if (((*(params)).teth_prot) == ((((3 as i32)) as u32))) { (1 as i32) } else { (2 as i32) })) as u32)).wrapping_mul(((chan_params).chan_params).re_size)));
    }
    result = ipa3_request_gsi_channel((((&raw mut (chan_params))) as *mut ipa_request_gsi_channel_params), out_params);
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to allocate GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1294 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to allocate GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1294 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to allocate GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1294 as i32));
                }
            }
        }
        ipa3_usb_smmu_map_xdci_channel(params, ((0 as i32)) != 0);
        return result;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_request_xdci_channel\0".as_ptr()) as *const u8), (1299 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1303
unsafe extern "C" fn ipa3_usb_release_xdci_channel(mut clnt_hdl: u32, mut dir: u32, mut ttype: u32) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut xdci_ch_params: *mut ipa_usb_xdci_chan_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_xdci_chan_params);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1310 as i32));
            }
        }
    }
    if ((((ttype) < ((0 as u32)))) || (((ttype) >= ((((3 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1312 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1312 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1312 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ipa3_usb_check_legal_op((((4 as i32)) as u32), ttype))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1317 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1317 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1317 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    result = ipa3_release_gsi_channel(clnt_hdl);
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to deallocate channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1324 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to deallocate channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1324 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to deallocate channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1324 as i32));
                }
            }
        }
        return result;
    }
    if ((dir) == ((0 as u32))) {
        xdci_ch_params = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).ul_ch_params)) as *mut ipa_usb_xdci_chan_params);
    } else {
        xdci_ch_params = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).dl_ch_params)) as *mut ipa_usb_xdci_chan_params);
    }
    result = ipa3_usb_smmu_map_xdci_channel(xdci_ch_params, ((0 as i32)) != 0);
    if (((*(xdci_ch_params)).sgt_xfer_rings) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table))) {
        ipa_smmu_free_sgt((((&raw mut (*(xdci_ch_params)).sgt_xfer_rings)) as *mut *mut sg_table));
    }
    if (((*(xdci_ch_params)).sgt_data_buff) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table))) {
        ipa_smmu_free_sgt((((&raw mut (*(xdci_ch_params)).sgt_data_buff)) as *mut *mut sg_table));
    }
    if (!(ipa3_usb_set_state((((1 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
        { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1342 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1342 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1342 as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_release_xdci_channel\0".as_ptr()) as *const u8), (1344 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1349
unsafe extern "C" fn ipa3_usb_check_connect_params(mut params: *mut ipa_usb_xdci_connect_params_internal) -> bool {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d ul xferrscidx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1352 as i32), (((*(params)).usb_to_ipa_xferrscidx) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d dl xferrscidx = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1353 as i32), (((*(params)).ipa_to_usb_xferrscidx) as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d max_supported_bandwidth_mbps = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1355 as i32), (*(params)).max_supported_bandwidth_mbps);
            }
        }
    }
    if (((((((((((((*(params)).max_pkt_size) < ((((64 as i32)) as u32)))) || ((((*(params)).max_pkt_size) > ((((1024 as i32)) as u32)))))) || ((((((*(params)).ipa_to_usb_xferrscidx) as i32)) > ((127 as i32)))))) || ((((((*(params)).teth_prot) != ((((4 as i32)) as u32)))) && ((((((*(params)).usb_to_ipa_xferrscidx) as i32)) > ((127 as i32)))))))) || ((((*(params)).teth_prot) < ((0 as u32)))))) || ((((*(params)).teth_prot) >= ((((7 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1364 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1364 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1364 as i32));
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset(((*(params)).teth_prot) as isize))).state) == ((((2 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1372 as i32), ipa3_usb_teth_prot_to_string((*(params)).teth_prot)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1372 as i32), ipa3_usb_teth_prot_to_string((*(params)).teth_prot));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_connect_params\0".as_ptr()) as *const u8), (1372 as i32), ipa3_usb_teth_prot_to_string((*(params)).teth_prot));
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1379
unsafe extern "C" fn ipa3_usb_connect_teth_bridge(mut params: *mut teth_bridge_connect_params) -> i32 {
    let mut result: i32 = ipa3_teth_bridge_connect(params);
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to connect teth_bridge (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_bridge\0".as_ptr()) as *const u8), (1388 as i32), (if (((*(params)).tethering_mode) == ((0 as u32))) { ((b"rmnet\0".as_ptr()) as *mut u8) } else { ((b"mbim\0".as_ptr()) as *mut u8) })) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to connect teth_bridge (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_bridge\0".as_ptr()) as *const u8), (1388 as i32), (if (((*(params)).tethering_mode) == ((0 as u32))) { ((b"rmnet\0".as_ptr()) as *mut u8) } else { ((b"mbim\0".as_ptr()) as *mut u8) }));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to connect teth_bridge (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_bridge\0".as_ptr()) as *const u8), (1388 as i32), (if (((*(params)).tethering_mode) == ((0 as u32))) { ((b"rmnet\0".as_ptr()) as *mut u8) } else { ((b"mbim\0".as_ptr()) as *mut u8) }));
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 1395
unsafe extern "C" fn ipa3_get_tethering_mode(mut teth_prot: u32) -> i32 {
    if ((teth_prot) == ((((2 as i32)) as u32))) {
        return (0 as i32);
    } else {
        if ((teth_prot) == ((((5 as i32)) as u32))) {
            return (2 as i32);
        } else {
            return (1 as i32);
        }
    }
    0 as i32
}

// source line 1405
unsafe extern "C" fn ipa3_usb_connect_teth_prot(mut teth_prot: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut teth_bridge_params: teth_bridge_connect_params = core::mem::zeroed::<teth_bridge_connect_params>();
    let mut teth_conn_params: *mut ipa3_usb_teth_prot_conn_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_teth_prot_conn_params);
    let mut ttype: u32 = 0 as u32;
    let mut teth_prot_ptr: *mut ipa3_usb_teth_prot_context = (((((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))) as *mut ipa3_usb_teth_prot_context);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d connecting protocol = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1415 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d connecting protocol = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1415 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
            }
        }
    }
    ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
    teth_conn_params = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).teth_conn_params)) as *mut ipa3_usb_teth_prot_conn_params);
    match ((teth_prot) as i128) {
        0 => '__kf_sw_1: {
            if (((*(teth_prot_ptr)).state) == ((((1 as i32)) as u32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is already connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1426 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is already connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1426 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            }
            ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data = (*(teth_prot_ptr)).user_data;
            result = rndis_ipa_pipe_connect_notify((*(teth_conn_params)).usb_to_ipa_clnt_hdl, (*(teth_conn_params)).ipa_to_usb_clnt_hdl, ((*(teth_conn_params)).params).max_xfer_size_bytes_to_dev, ((*(teth_conn_params)).params).max_packet_number_to_dev, ((*(teth_conn_params)).params).max_xfer_size_bytes_to_host, (((*(teth_prot_ptr)).teth_prot_params).rndis).private);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to connect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1440 as i32), ipa3_usb_teth_prot_to_string(teth_prot)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to connect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1440 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to connect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1440 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                return result;
            }
            (*(teth_prot_ptr)).state = (((1 as i32)) as u32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1447 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1447 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((*(teth_prot_ptr)).state) == ((((1 as i32)) as u32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is already connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1453 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is already connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1453 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            }
            ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data = (*(teth_prot_ptr)).user_data;
            result = ecm_ipa_connect((*(teth_conn_params)).usb_to_ipa_clnt_hdl, (*(teth_conn_params)).ipa_to_usb_clnt_hdl, (((*(teth_prot_ptr)).teth_prot_params).ecm).private);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to connect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1463 as i32), ipa3_usb_teth_prot_to_string(teth_prot)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to connect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1463 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to connect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1463 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                return result;
            }
            (*(teth_prot_ptr)).state = (((1 as i32)) as u32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1470 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1470 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 | 5 | 3 => '__kf_sw_1: {
            if (((*(teth_prot_ptr)).state) == ((((1 as i32)) as u32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is already connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1478 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is already connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1478 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            }
            result = ipa3_usb_init_teth_bridge(teth_prot);
            if (result) != 0 {
                return result;
            }
            ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data = (*(teth_prot_ptr)).user_data;
            (teth_bridge_params).ipa_usb_pipe_hdl = (*(teth_conn_params)).ipa_to_usb_clnt_hdl;
            (teth_bridge_params).usb_ipa_pipe_hdl = (*(teth_conn_params)).usb_to_ipa_clnt_hdl;
            (teth_bridge_params).tethering_mode = ((ipa3_get_tethering_mode(teth_prot)) as u32);
            if ((teth_prot) == ((((5 as i32)) as u32))) {
                (teth_bridge_params).client_type = (((20 as i32)) as u32);
            } else {
                (teth_bridge_params).client_type = (((18 as i32)) as u32);
            }
            result = ipa3_usb_connect_teth_bridge((((&raw mut (teth_bridge_params))) as *mut teth_bridge_connect_params));
            if (result) != 0 {
                ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                return result;
            }
            ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state = (((1 as i32)) as u32);
            ipa3_usb_notify_do(ttype, (0 as u32));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s (%s) is connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1511 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s (%s) is connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1511 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset(((4 as i32)) as isize))).state) == ((((1 as i32)) as u32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is already connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1517 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is already connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1517 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            }
            ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data = ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).user_data;
            ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset(((4 as i32)) as isize))).state = (((1 as i32)) as u32);
            ipa3_usb_notify_do(ttype, (0 as u32));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1527 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1527 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d Invalid tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1530 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Invalid tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1530 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Invalid tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_connect_teth_prot\0".as_ptr()) as *const u8), (1530 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1537
unsafe extern "C" fn ipa3_usb_disconnect_teth_bridge(mut teth_prot: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    if ((teth_prot) == ((((5 as i32)) as u32))) {
        result = ipa3_teth_bridge_disconnect((((20 as i32)) as u32));
    } else {
        result = ipa3_teth_bridge_disconnect((((18 as i32)) as u32));
    }
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to disconnect teth_bridge\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_bridge\0".as_ptr()) as *const u8), (1547 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to disconnect teth_bridge\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_bridge\0".as_ptr()) as *const u8), (1547 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to disconnect teth_bridge\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_bridge\0".as_ptr()) as *const u8), (1547 as i32));
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 1554
unsafe extern "C" fn ipa3_usb_disconnect_teth_prot(mut teth_prot: u32) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut ttype: u32 = 0 as u32;
    let mut teth_prot_ptr: *mut ipa3_usb_teth_prot_context = (((((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))) as *mut ipa3_usb_teth_prot_context);
    ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
    match ((teth_prot) as i128) {
        0 | 1 => '__kf_sw_1: {
            if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state) != ((((1 as i32)) as u32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1569 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1569 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if ((teth_prot) == ((0 as u32))) {
                result = rndis_ipa_pipe_disconnect_notify((((*(teth_prot_ptr)).teth_prot_params).rndis).private);
            } else {
                result = ecm_ipa_disconnect((((*(teth_prot_ptr)).teth_prot_params).ecm).private);
            }
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to disconnect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1581 as i32), ipa3_usb_teth_prot_to_string(teth_prot)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to disconnect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1581 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to disconnect %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1581 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            }
            (*(teth_prot_ptr)).state = (0 as u32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d disconnected %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1586 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d disconnected %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1586 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 | 5 | 3 => '__kf_sw_1: {
            if (((*(teth_prot_ptr)).state) != ((((1 as i32)) as u32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s (%s) is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1594 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s (%s) is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1594 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            result = ipa3_usb_disconnect_teth_bridge(teth_prot);
            if (result) != 0 {
                break '__kf_sw_1;
            }
            (*(teth_prot_ptr)).state = (0 as u32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d disconnected %s (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1605 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d disconnected %s (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1605 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (((*(teth_prot_ptr)).state) != ((((1 as i32)) as u32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1610 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1610 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            (*(teth_prot_ptr)).state = (0 as u32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d disconnected %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1615 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d disconnected %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_disconnect_teth_prot\0".as_ptr()) as *const u8), (1615 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return result;
}

// source line 1625
unsafe extern "C" fn ipa3_usb_xdci_connect_internal(mut params: *mut ipa_usb_xdci_connect_params_internal) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ttype: u32 = 0 as u32;
    let mut teth_prot_ptr: *mut ipa3_usb_teth_prot_conn_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_teth_prot_conn_params);
    '__lbl_connect_fail: {
        '__lbl_connect_ul_fail: {
            '__lbl_connect_dl_fail: {
                '__lbl_connect_teth_prot_fail: {
                    '__lbl_state_change_connected_fail: {
                        result = ((14 as i32)).wrapping_neg();
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1632 as i32));
                                }
                            }
                        }
                        if ((((params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_xdci_connect_params_internal)))) || ((!(ipa3_usb_check_connect_params(params))))) {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1634 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1634 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1634 as i32));
                                    }
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        ttype = (((if (((*(params)).teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if (((*(params)).teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
                        if (!(ipa3_usb_check_legal_op((((2 as i32)) as u32), ttype))) {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1641 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1641 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1641 as i32));
                                    }
                                }
                            }
                            return ((1 as i32)).wrapping_neg();
                        }
                        teth_prot_ptr = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).teth_conn_params)) as *mut ipa3_usb_teth_prot_conn_params);
                        (*(teth_prot_ptr)).ipa_to_usb_clnt_hdl = (*(params)).ipa_to_usb_clnt_hdl;
                        if (!(((ttype) == ((((1 as i32)) as u32))))) {
                            (*(teth_prot_ptr)).usb_to_ipa_clnt_hdl = (*(params)).usb_to_ipa_clnt_hdl;
                        }
                        (*(teth_prot_ptr)).params = (*(params)).teth_prot_params;
                        result = ipa3_set_usb_max_packet_size((*(params)).max_pkt_size);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed setting xDCI EE scratch field\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1656 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed setting xDCI EE scratch field\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1656 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed setting xDCI EE scratch field\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1656 as i32));
                                    }
                                }
                            }
                            return result;
                        }
                        if ((ttype) != ((((1 as i32)) as u32))) {
                            result = ipa_pm_set_throughput((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl, (((*(params)).max_supported_bandwidth_mbps) as i32));
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1665 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1665 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1665 as i32));
                                        }
                                    }
                                }
                                return result;
                            }
                        }
                        result = ipa_pm_activate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1673 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1673 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1673 as i32));
                                    }
                                }
                            }
                            return result;
                        }
                        if (ipa3_is_mhip_offload_enabled()) != 0 {
                            result = ipa_mpm_mhip_xdci_pipe_enable((*(params)).teth_prot);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to enable MHIP UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1683 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to enable MHIP UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1683 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to enable MHIP UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1683 as i32));
                                        }
                                    }
                                }
                                break '__lbl_connect_fail;
                            }
                        }
                        if (((*(params)).teth_prot) != ((((4 as i32)) as u32))) {
                            result = ipa3_xdci_start((*(params)).usb_to_ipa_clnt_hdl, (*(params)).usb_to_ipa_xferrscidx, (*(params)).usb_to_ipa_xferrscidx_valid);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to connect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1694 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to connect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1694 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to connect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1694 as i32));
                                        }
                                    }
                                }
                                break '__lbl_connect_ul_fail;
                            }
                        }
                        result = ipa3_xdci_start((*(params)).ipa_to_usb_clnt_hdl, (*(params)).ipa_to_usb_xferrscidx, (*(params)).ipa_to_usb_xferrscidx_valid);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to connect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1704 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to connect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1704 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to connect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1704 as i32));
                                    }
                                }
                            }
                            break '__lbl_connect_dl_fail;
                        }
                        result = ipa3_usb_connect_teth_prot((*(params)).teth_prot);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to connect teth protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1711 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to connect teth protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1711 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to connect teth protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1711 as i32));
                                    }
                                }
                            }
                            break '__lbl_connect_teth_prot_fail;
                        }
                        if (!(ipa3_usb_set_state((((2 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1717 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1717 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1717 as i32));
                                    }
                                }
                            }
                            break '__lbl_state_change_connected_fail;
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_xdci_connect_internal\0".as_ptr()) as *const u8), (1721 as i32));
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: state_change_connected_fail
                    ipa3_usb_disconnect_teth_prot((*(params)).teth_prot);
                } // label: connect_teth_prot_fail
                ipa3_xdci_disconnect((*(params)).ipa_to_usb_clnt_hdl, ((0 as i32)) != 0, ((((1 as i32)).wrapping_neg()) as u32));
                ipa3_reset_gsi_channel((*(params)).ipa_to_usb_clnt_hdl);
                ipa3_reset_gsi_event_ring((*(params)).ipa_to_usb_clnt_hdl);
            } // label: connect_dl_fail
            if (((*(params)).teth_prot) != ((((4 as i32)) as u32))) {
                ipa3_xdci_disconnect((*(params)).usb_to_ipa_clnt_hdl, ((0 as i32)) != 0, ((((1 as i32)).wrapping_neg()) as u32));
                ipa3_reset_gsi_channel((*(params)).usb_to_ipa_clnt_hdl);
                ipa3_reset_gsi_event_ring((*(params)).usb_to_ipa_clnt_hdl);
            }
        } // label: connect_ul_fail
        if (ipa3_is_mhip_offload_enabled()) != 0 {
            ipa_mpm_mhip_xdci_pipe_disable((*(params)).teth_prot);
        }
    } // label: connect_fail
    ipa_pm_deactivate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
    return result;
    0 as i32
}

// source line 1749
unsafe extern "C" fn ipa3_usb_get_status_dbg_info(mut status: *mut ipa3_usb_status_dbg_info) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    '__lbl_bail: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_get_status_dbg_info\0".as_ptr()) as *const u8), (1755 as i32));
                }
            }
        }
        if ((ipa3_usb_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_context))) {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d IPA USB was not inited yet\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_get_status_dbg_info\0".as_ptr()) as *const u8), (1758 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d IPA USB was not inited yet\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_get_status_dbg_info\0".as_ptr()) as *const u8), (1758 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d IPA USB was not inited yet\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_get_status_dbg_info\0".as_ptr()) as *const u8), (1758 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
        if (!(!(status).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_get_status_dbg_info\0".as_ptr()) as *const u8), (1765 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_get_status_dbg_info\0".as_ptr()) as *const u8), (1765 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_get_status_dbg_info\0".as_ptr()) as *const u8), (1765 as i32));
                    }
                }
            }
            res = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        memset(((status) as *mut core::ffi::c_void), (0 as i32), (96u64));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*(status)).teth_state = ((ipa3_usb_state_to_string(((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset(((0 as i32)) as isize))).state)) as *const u8);
        (*(status)).dpl_state = ((ipa3_usb_state_to_string(((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset(((1 as i32)) as isize))).state)) as *const u8);
        spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((i) as isize))).state) == ((0 as u32))) {
                    if ((((((i) == ((2 as i32)))) || (((i) == ((3 as i32)))))) || (((i) == ((5 as i32))))) {
                        (*((((&raw mut (*(status)).inited_prots)) as *mut *const u8)).wrapping_offset(({ let __lp = ((&raw mut (*(status)).num_init_prot)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((ipa3_usb_teth_bridge_prot_to_string(((i) as u32))) as *const u8);
                    } else {
                        (*((((&raw mut (*(status)).inited_prots)) as *mut *const u8)).wrapping_offset(({ let __lp = ((&raw mut (*(status)).num_init_prot)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((ipa3_usb_teth_prot_to_string(((i) as u32))) as *const u8);
                    }
                } else {
                    if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((i) as isize))).state) == ((((1 as i32)) as u32))) {
                        match ((i) as i128) {
                            2 | 5 | 3 => '__kf_sw_2: {
                                (*(status)).teth_connected_prot = ((ipa3_usb_teth_bridge_prot_to_string(((i) as u32))) as *const u8);
                                break '__kf_sw_2;
                            },
                            4 => '__kf_sw_2: {
                                (*(status)).dpl_connected_prot = ((ipa3_usb_teth_prot_to_string(((i) as u32))) as *const u8);
                                break '__kf_sw_2;
                            },
                            _ => '__kf_sw_2: {
                                (*(status)).teth_connected_prot = ((ipa3_usb_teth_prot_to_string(((i) as u32))) as *const u8);
                            },
                        }
                    }
                }
            }
        }
        res = (0 as i32);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_get_status_dbg_info\0".as_ptr()) as *const u8), (1811 as i32));
                }
            }
        }
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    return res;
    0 as i32
}

// source line 1817
unsafe extern "C" fn ipa3_read_usb_state_info(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut status: ipa3_usb_status_dbg_info = core::mem::zeroed::<ipa3_usb_status_dbg_info>();
    let mut result: i32 = 0 as i32;
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    result = ipa3_usb_get_status_dbg_info((((&raw mut (status))) as *mut ipa3_usb_status_dbg_info));
    if (result) != 0 {
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read IPA USB status\n\0".as_ptr()) as *const u8));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    } else {
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Tethering Data State: %s\nDPL State: %s\nProtocols in Initialized State: \0".as_ptr()) as *const u8), (status).teth_state, (status).dpl_state);
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((status).num_init_prot))) { break '__kf_loop_1; }
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%s \0".as_ptr()) as *const u8), (*((((&raw mut (status).inited_prots)) as *mut *const u8)).wrapping_offset((i) as isize)));
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            }
        }
        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), (((if ((status).num_init_prot) != 0 { ((b"\n\0".as_ptr()) as *mut u8) } else { ((b"None\n\0".as_ptr()) as *mut u8) })) as *const u8));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"Protocols in Connected State: \0".as_ptr()) as *const u8));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        if !((status).teth_connected_prot).is_null() {
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%s \0".as_ptr()) as *const u8), (status).teth_connected_prot);
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
        if !((status).dpl_connected_prot).is_null() {
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%s \0".as_ptr()) as *const u8), (status).dpl_connected_prot);
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), (((if ((!((status).teth_connected_prot).is_null()) || (!((status).dpl_connected_prot).is_null())) { ((b"\n\0".as_ptr()) as *mut u8) } else { ((b"None\n\0".as_ptr()) as *mut u8) })) as *const u8));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 1878
unsafe extern "C" fn ipa_usb_debugfs_init() {
    let mut read_only_mode: u32 = 0 as u32;
    '__lbl_fail: {
        read_only_mode = (((292 as i32)) as u32);
        (*(ipa3_usb_ctx)).dent = debugfs_create_dir(((b"ipa_usb\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err((((*(ipa3_usb_ctx)).dent) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013fail to create folder in debug_fs\n\0".as_ptr()) as *const u8)) };
            return;
        }
        (*(ipa3_usb_ctx)).dfile_state_info = debugfs_create_file_full(((b"state_info\0".as_ptr()) as *const u8), ((read_only_mode) as u16), (*(ipa3_usb_ctx)).dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa3_ipa_usb_ops))) as *const file_operations));
        if (((!(!((*(ipa3_usb_ctx)).dfile_state_info).is_null()))) || ((((__kforge_is_err((((*(ipa3_usb_ctx)).dfile_state_info) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013failed to create file for state_info\n\0".as_ptr()) as *const u8)) };
            break '__lbl_fail;
        }
        return;
    } // label: fail
    debugfs_remove((*(ipa3_usb_ctx)).dent);
    (*(ipa3_usb_ctx)).dent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 1904
unsafe extern "C" fn ipa_usb_debugfs_remove() {
    if __kforge_is_err((((*(ipa3_usb_ctx)).dent) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d ipa_usb debugfs folder was not created\n\0".as_ptr()) as *const u8), ((b"ipa_usb_debugfs_remove\0".as_ptr()) as *const u8), (1907 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d ipa_usb debugfs folder was not created\n\0".as_ptr()) as *const u8), ((b"ipa_usb_debugfs_remove\0".as_ptr()) as *const u8), (1907 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d ipa_usb debugfs folder was not created\n\0".as_ptr()) as *const u8), ((b"ipa_usb_debugfs_remove\0".as_ptr()) as *const u8), (1907 as i32));
                }
            }
        }
        return;
    }
    debugfs_remove((*(ipa3_usb_ctx)).dent);
}

// source line 1918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_usb_xdci_connect(mut ul_chan_params: *mut ipa_usb_xdci_chan_params, mut dl_chan_params: *mut ipa_usb_xdci_chan_params, mut ul_out_params: *mut ipa_req_chan_out_params, mut dl_out_params: *mut ipa_req_chan_out_params, mut connect_params: *mut ipa_usb_xdci_connect_params) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut conn_params: ipa_usb_xdci_connect_params_internal = core::mem::zeroed::<ipa_usb_xdci_connect_params_internal>();
    '__lbl_bad_params: {
        '__lbl_alloc_dl_chan_fail: {
            '__lbl_connect_fail: {
                result = ((14 as i32)).wrapping_neg();
                mutex_lock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1928 as i32));
                        }
                    }
                }
                if ((((((((connect_params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_xdci_connect_params)))) || (((dl_chan_params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_xdci_chan_params)))))) || (((dl_out_params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_req_chan_out_params)))))) || ((((((*(connect_params)).teth_prot) != ((((4 as i32)) as u32)))) && (((((ul_chan_params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_usb_xdci_chan_params)))) || (((ul_out_params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_req_chan_out_params))))))))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1933 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1933 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1933 as i32));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
                if (!(ipa3_usb_is_teth_switch_valid((*(connect_params)).teth_prot))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d Invalid teth type switch\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1939 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Invalid teth type switch\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1939 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Invalid teth type switch\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1939 as i32));
                            }
                        }
                    }
                    break '__lbl_bad_params;
                }
                if (((*(connect_params)).teth_prot) != ((((4 as i32)) as u32))) {
                    result = ipa3_usb_request_xdci_channel(ul_chan_params, (0 as u32), ul_out_params);
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to allocate UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1947 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to allocate UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1947 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to allocate UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1947 as i32));
                                }
                            }
                        }
                        break '__lbl_bad_params;
                    }
                }
                result = ipa3_usb_request_xdci_channel(dl_chan_params, (((1 as i32)) as u32), dl_out_params);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d failed to allocate DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1955 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to allocate DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1955 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to allocate DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1955 as i32));
                            }
                        }
                    }
                    break '__lbl_alloc_dl_chan_fail;
                }
                memset((((((&raw mut (conn_params))) as *mut ipa_usb_xdci_connect_params_internal)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                (conn_params).max_pkt_size = (*(connect_params)).max_pkt_size;
                (conn_params).ipa_to_usb_clnt_hdl = (*(dl_out_params)).clnt_hdl;
                (conn_params).ipa_to_usb_xferrscidx = (*(connect_params)).ipa_to_usb_xferrscidx;
                (conn_params).ipa_to_usb_xferrscidx_valid = (*(connect_params)).ipa_to_usb_xferrscidx_valid;
                if (((*(connect_params)).teth_prot) != ((((4 as i32)) as u32))) {
                    (conn_params).usb_to_ipa_clnt_hdl = (*(ul_out_params)).clnt_hdl;
                    (conn_params).usb_to_ipa_xferrscidx = (*(connect_params)).usb_to_ipa_xferrscidx;
                    (conn_params).usb_to_ipa_xferrscidx_valid = (*(connect_params)).usb_to_ipa_xferrscidx_valid;
                }
                (conn_params).teth_prot = (*(connect_params)).teth_prot;
                (conn_params).teth_prot_params = (*(connect_params)).teth_prot_params;
                (conn_params).max_supported_bandwidth_mbps = (*(connect_params)).max_supported_bandwidth_mbps;
                result = ipa3_usb_xdci_connect_internal((((&raw mut (conn_params))) as *mut ipa_usb_xdci_connect_params_internal));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d failed to connect\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1980 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to connect\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1980 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to connect\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1980 as i32));
                            }
                        }
                    }
                    break '__lbl_connect_fail;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_connect\0".as_ptr()) as *const u8), (1984 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
                return (0 as i32);
            } // label: connect_fail
            ipa3_usb_release_xdci_channel((*(dl_out_params)).clnt_hdl, (((1 as i32)) as u32), (((if (((*(dl_chan_params)).teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if (((*(dl_chan_params)).teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32));
        } // label: alloc_dl_chan_fail
        if (((*(connect_params)).teth_prot) != ((((4 as i32)) as u32))) {
            ipa3_usb_release_xdci_channel((*(ul_out_params)).clnt_hdl, (0 as u32), (((if (((*(ul_chan_params)).teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if (((*(ul_chan_params)).teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32));
        }
    } // label: bad_params
    mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    return result;
    0 as i32
}

// source line 2002
unsafe extern "C" fn ipa3_usb_check_disconnect_prot(mut teth_prot: u32) -> i32 {
    if ((((teth_prot) < ((0 as u32)))) || (((teth_prot) >= ((((7 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_disconnect_prot\0".as_ptr()) as *const u8), (2005 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_disconnect_prot\0".as_ptr()) as *const u8), (2005 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_disconnect_prot\0".as_ptr()) as *const u8), (2005 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d %s is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_disconnect_prot\0".as_ptr()) as *const u8), (2012 as i32), ipa3_usb_teth_prot_to_string(teth_prot)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_disconnect_prot\0".as_ptr()) as *const u8), (2012 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is not connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_check_disconnect_prot\0".as_ptr()) as *const u8), (2012 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2020
unsafe extern "C" fn ipa_usb_xdci_dismiss_channels(mut ul_clnt_hdl: u32, mut dl_clnt_hdl: u32, mut teth_prot: u32) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut ttype: u32 = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2028 as i32));
            }
        }
    }
    result = ipa3_reset_gsi_channel(dl_clnt_hdl);
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to reset DL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2033 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to reset DL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2033 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to reset DL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2033 as i32));
                }
            }
        }
        return result;
    }
    result = ipa3_reset_gsi_event_ring(dl_clnt_hdl);
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to reset DL event ring\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2040 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to reset DL event ring\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2040 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to reset DL event ring\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2040 as i32));
                }
            }
        }
        return result;
    }
    if (!(((ttype) == ((((1 as i32)) as u32))))) {
        ipa3_xdci_ep_delay_rm(ul_clnt_hdl);
        result = ipa3_reset_gsi_channel(ul_clnt_hdl);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to reset UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2049 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to reset UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2049 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to reset UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2049 as i32));
                    }
                }
            }
            return result;
        }
        result = ipa3_reset_gsi_event_ring(ul_clnt_hdl);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to reset UL event ring\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2056 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to reset UL event ring\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2056 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to reset UL event ring\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2056 as i32));
                    }
                }
            }
            return result;
        }
    }
    if (!(ipa3_usb_set_state((((3 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
        { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to stopped\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2063 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to stopped\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2063 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to stopped\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2063 as i32));
            }
        }
    }
    if (!(((ttype) == ((((1 as i32)) as u32))))) {
        result = ipa3_usb_release_xdci_channel(ul_clnt_hdl, (0 as u32), ttype);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to release UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2069 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to release UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2069 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to release UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2069 as i32));
                    }
                }
            }
            return result;
        }
    }
    result = ipa3_usb_release_xdci_channel(dl_clnt_hdl, (((1 as i32)) as u32), ttype);
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to release DL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2077 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to release DL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2077 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to release DL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2077 as i32));
                }
            }
        }
        return result;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_dismiss_channels\0".as_ptr()) as *const u8), (2081 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 2086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_usb_xdci_disconnect(mut ul_clnt_hdl: u32, mut dl_clnt_hdl: u32, mut teth_prot: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    let mut flags: u64 = 0 as u64;
    let mut orig_state: u32 = 0 as u32;
    let mut ttype: u32 = 0 as u32;
    '__lbl_bad_params: {
        result = (0 as i32);
        mutex_lock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2096 as i32));
                }
            }
        }
        ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
        if (!(ipa3_usb_check_legal_op((((3 as i32)) as u32), ttype))) {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2101 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2101 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2101 as i32));
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bad_params;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).state) == ((((6 as i32)) as u32))) {
            spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
            result = ipa_usb_xdci_dismiss_channels(ul_clnt_hdl, dl_clnt_hdl, teth_prot);
            mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
            return result;
        }
        if (ipa3_usb_check_disconnect_prot(teth_prot)) != 0 {
            spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bad_params;
        }
        if ((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).state) != ((((5 as i32)) as u32))) {
            spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
            result = ipa3_xdci_disconnect(dl_clnt_hdl, ((0 as i32)) != 0, ((((1 as i32)).wrapping_neg()) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to disconnect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2127 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to disconnect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2127 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to disconnect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2127 as i32));
                        }
                    }
                }
                break '__lbl_bad_params;
            }
        } else {
            spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
            memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (holb_cfg).en = (((1 as i32)) as u16);
            (holb_cfg).tmr_val = (0 as u32);
            ipa3_cfg_ep_holb(dl_clnt_hdl, (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        orig_state = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).state;
        if (!(((ttype) == ((((1 as i32)) as u32))))) {
            if ((orig_state) != ((((5 as i32)) as u32))) {
                spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
                result = ipa3_xdci_disconnect(ul_clnt_hdl, ((1 as i32)) != 0, (*(ipa3_usb_ctx)).qmi_req_id);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d failed disconnect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2149 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed disconnect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2149 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed disconnect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2149 as i32));
                            }
                        }
                    }
                    break '__lbl_bad_params;
                }
                { let __lp = ((&raw mut (*(ipa3_usb_ctx)).qmi_req_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
            }
        } else {
            spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
        }
        if (ipa3_is_mhip_offload_enabled()) != 0 {
            result = ipa_mpm_mhip_xdci_pipe_disable(teth_prot);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to disconnect MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2163 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to disconnect MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2163 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to disconnect MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2163 as i32));
                        }
                    }
                }
                break '__lbl_bad_params;
            }
        }
        result = ipa_usb_xdci_dismiss_channels(ul_clnt_hdl, dl_clnt_hdl, teth_prot);
        if (result) != 0 {
            break '__lbl_bad_params;
        }
        result = ipa3_usb_disconnect_teth_prot(teth_prot);
        if (result) != 0 {
            break '__lbl_bad_params;
        }
        if ((orig_state) != ((((5 as i32)) as u32))) {
            result = ipa_pm_deactivate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to deactivate PM\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2182 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to deactivate PM\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2182 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to deactivate PM\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2182 as i32));
                        }
                    }
                }
                break '__lbl_bad_params;
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_disconnect\0".as_ptr()) as *const u8), (2187 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
        return (0 as i32);
    } // label: bad_params
    mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    return result;
    0 as i32
}

// source line 2198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_usb_deinit_teth_prot(mut teth_prot: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ttype: u32 = 0 as u32;
    let mut teth_prot_ptr: *mut ipa3_usb_teth_prot_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_teth_prot_context);
    '__lbl_bad_params: {
        result = ((14 as i32)).wrapping_neg();
        mutex_lock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2205 as i32));
                }
            }
        }
        if ((((teth_prot) < ((0 as u32)))) || (((teth_prot) >= ((((7 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2207 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2207 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2207 as i32));
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bad_params;
        }
        ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
        if (!(ipa3_usb_check_legal_op((((5 as i32)) as u32), ttype))) {
            {
                { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2215 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2215 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2215 as i32));
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bad_params;
        }
        teth_prot_ptr = (((((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))) as *mut ipa3_usb_teth_prot_context);
        match ((teth_prot) as i128) {
            0 | 1 => '__kf_sw_1: {
                if (((*(teth_prot_ptr)).state) != ((0 as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2229 as i32), ipa3_usb_teth_prot_to_string(teth_prot)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2229 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2229 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
                if ((teth_prot) == ((0 as u32))) {
                    rndis_ipa_cleanup((((*(teth_prot_ptr)).teth_prot_params).rndis).private);
                } else {
                    ecm_ipa_cleanup((((*(teth_prot_ptr)).teth_prot_params).ecm).private);
                }
                (*(teth_prot_ptr)).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(teth_prot_ptr)).state = (((2 as i32)) as u32);
                { let __lp = ((&raw mut (*(ipa3_usb_ctx)).num_init_prot)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d deinitialized %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2243 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d deinitialized %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2243 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            },
            2 | 3 => '__kf_sw_1: {
                if (((*(teth_prot_ptr)).state) != ((0 as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d %s (%s) is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2251 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s (%s) is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2251 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s (%s) is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2251 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
                (*(teth_prot_ptr)).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(teth_prot_ptr)).state = (((2 as i32)) as u32);
                { let __lp = ((&raw mut (*(ipa3_usb_ctx)).num_init_prot)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d deinitialized %s (%s)\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2261 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d deinitialized %s (%s)\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2261 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state) != ((0 as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d %s (%s) is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2268 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s (%s) is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2268 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s (%s) is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2268 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
                ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((teth_prot) as isize))).state = (((2 as i32)) as u32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d deinitialized %s (%s)\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2279 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d deinitialized %s (%s)\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2279 as i32), ipa3_usb_teth_prot_to_string(teth_prot), ipa3_usb_teth_bridge_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if (((*(teth_prot_ptr)).state) != ((0 as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2285 as i32), ipa3_usb_teth_prot_to_string(teth_prot)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2285 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d %s is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2285 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
                (*(teth_prot_ptr)).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(teth_prot_ptr)).state = (((2 as i32)) as u32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d deinitialized %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2292 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d deinitialized %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2292 as i32), ipa3_usb_teth_prot_to_string(teth_prot));
                        }
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d unexpected tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2295 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d unexpected tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2295 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d unexpected tethering protocol\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2295 as i32));
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bad_params;
            },
        }
        if ((((((ttype) == ((((1 as i32)) as u32)))) || ((((*(ipa3_usb_ctx)).num_init_prot) == ((0 as i32)))))) || (((teth_prot) == ((((5 as i32)) as u32))))) {
            if (!(ipa3_usb_set_state((0 as u32), ((0 as i32)) != 0, ttype))) {
                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to invalid\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2305 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to invalid\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2305 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to invalid\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2305 as i32));
                    }
                }
            }
            ipa3_usb_deregister_pm(ttype);
            ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).ipa_usb_notify_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void) -> i32>::None);
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_deinit_teth_prot\0".as_ptr()) as *const u8), (2310 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
        return (0 as i32);
    } // label: bad_params
    mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    return result;
    0 as i32
}

// source line 2321
unsafe extern "C" fn ipa3_usb_suspend_no_remote_wakeup(mut ul_clnt_hdl: u32, mut dl_clnt_hdl: u32, mut teth_prot: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ttype: u32 = 0 as u32;
    '__lbl_fail_exit: {
        '__lbl_start_dl: {
            '__lbl_start_ul: {
                '__lbl_enable_mhip: {
                    '__lbl_connect_teth: {
                        result = (0 as i32);
                        ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
                        if (!(ipa3_usb_check_legal_op((((7 as i32)) as u32), ttype))) {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2330 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2330 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2330 as i32));
                                    }
                                }
                            }
                            result = ((1 as i32)).wrapping_neg();
                            break '__lbl_fail_exit;
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Start suspend with no remote wakeup sequence: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2337 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL channel\0".as_ptr()) as *mut u8) } else { ((b"Data Tethering channels\0".as_ptr()) as *mut u8) }));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Start suspend with no remote wakeup sequence: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2337 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL channel\0".as_ptr()) as *mut u8) } else { ((b"Data Tethering channels\0".as_ptr()) as *mut u8) }));
                                }
                            }
                        }
                        if (ipa3_usb_check_disconnect_prot(teth_prot)) != 0 {
                            result = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_exit;
                        }
                        result = ipa3_xdci_disconnect(dl_clnt_hdl, ((0 as i32)) != 0, ((((1 as i32)).wrapping_neg()) as u32));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to disconnect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2347 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to disconnect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2347 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to disconnect DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2347 as i32));
                                    }
                                }
                            }
                            break '__lbl_fail_exit;
                        }
                        if (!(((ttype) == ((((1 as i32)) as u32))))) {
                            result = ipa3_xdci_disconnect(ul_clnt_hdl, ((1 as i32)) != 0, (*(ipa3_usb_ctx)).qmi_req_id);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed disconnect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2356 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed disconnect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2356 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed disconnect UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2356 as i32));
                                        }
                                    }
                                }
                                break '__lbl_start_dl;
                            }
                            { let __lp = ((&raw mut (*(ipa3_usb_ctx)).qmi_req_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                        if (ipa3_is_mhip_offload_enabled()) != 0 {
                            result = ipa_mpm_mhip_xdci_pipe_disable(teth_prot);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to disconnect MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2366 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to disconnect MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2366 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to disconnect MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2366 as i32));
                                        }
                                    }
                                }
                                break '__lbl_start_ul;
                            }
                        }
                        result = ipa3_usb_disconnect_teth_prot(teth_prot);
                        if (result) != 0 {
                            break '__lbl_enable_mhip;
                        }
                        result = ipa_pm_deactivate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to deactivate PM\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2379 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to deactivate PM\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2379 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to deactivate PM\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2379 as i32));
                                    }
                                }
                            }
                            break '__lbl_connect_teth;
                        }
                        if (!(ipa3_usb_set_state((((6 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
                            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to suspend no rwakeup\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2385 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to suspend no rwakeup\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2385 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to suspend no rwakeup\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2385 as i32));
                                }
                            }
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_suspend_no_remote_wakeup\0".as_ptr()) as *const u8), (2387 as i32));
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: connect_teth
                    ipa3_usb_connect_teth_prot(teth_prot);
                } // label: enable_mhip
                if (ipa3_is_mhip_offload_enabled()) != 0 {
                    ipa_mpm_mhip_xdci_pipe_enable(teth_prot);
                }
            } // label: start_ul
            if (!(((ttype) == ((((1 as i32)) as u32))))) {
                ipa3_xdci_connect(ul_clnt_hdl);
            }
        } // label: start_dl
        ipa3_xdci_connect(dl_clnt_hdl);
    } // label: fail_exit
    return result;
    0 as i32
}

// source line 2404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_usb_xdci_suspend(mut ul_clnt_hdl: u32, mut dl_clnt_hdl: u32, mut teth_prot: u32, mut with_remote_wakeup: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ttype: u32 = 0 as u32;
    '__lbl_bad_params: {
        '__lbl_suspend_fail: {
            '__lbl_pm_deactivate_fail: {
                result = (0 as i32);
                mutex_lock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2411 as i32));
                        }
                    }
                }
                if ((((teth_prot) < ((0 as u32)))) || (((teth_prot) >= ((((7 as i32)) as u32))))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2414 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2414 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2414 as i32));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
                if (!(with_remote_wakeup)) {
                    result = ipa3_usb_suspend_no_remote_wakeup(ul_clnt_hdl, dl_clnt_hdl, teth_prot);
                    mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
                    return result;
                }
                ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
                if (!(ipa3_usb_check_legal_op((((6 as i32)) as u32), ttype))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2429 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2429 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2429 as i32));
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Start suspend sequence: %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2436 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL channel\0".as_ptr()) as *mut u8) } else { ((b"Data Tethering channels\0".as_ptr()) as *mut u8) }));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Start suspend sequence: %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2436 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL channel\0".as_ptr()) as *mut u8) } else { ((b"Data Tethering channels\0".as_ptr()) as *mut u8) }));
                        }
                    }
                }
                if (!(ipa3_usb_set_state((((4 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d fail changing state to suspend_req\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2441 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d fail changing state to suspend_req\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2441 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d fail changing state to suspend_req\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2441 as i32));
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_bad_params;
                }
                result = ipa3_xdci_suspend(ul_clnt_hdl, dl_clnt_hdl, ((1 as i32)) != 0, (*(ipa3_usb_ctx)).qmi_req_id, ((ttype) == ((((1 as i32)) as u32))));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d failed to suspend\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2451 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to suspend\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2451 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to suspend\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2451 as i32));
                            }
                        }
                    }
                    break '__lbl_suspend_fail;
                }
                { let __lp = ((&raw mut (*(ipa3_usb_ctx)).qmi_req_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                result = ipa_pm_deactivate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d failed to deactivate PM IPA client\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2459 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to deactivate PM IPA client\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2459 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to deactivate PM IPA client\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2459 as i32));
                            }
                        }
                    }
                    break '__lbl_pm_deactivate_fail;
                }
                if (!(ipa3_usb_set_state((((5 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to suspended\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2465 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to suspended\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2465 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to suspended\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2465 as i32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2468 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
                return (0 as i32);
            } // label: pm_deactivate_fail
            ipa3_xdci_resume(ul_clnt_hdl, dl_clnt_hdl, ((ttype) == ((((1 as i32)) as u32))));
        } // label: suspend_fail
        if (!(ipa3_usb_set_state((((2 as i32)) as u32), ((1 as i32)) != 0, ttype))) {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state back to connected\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2478 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state back to connected\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2478 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state back to connected\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_suspend\0".as_ptr()) as *const u8), (2478 as i32));
                }
            }
        }
    } // label: bad_params
    mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    return result;
    0 as i32
}

// source line 2486
unsafe extern "C" fn ipa3_usb_resume_no_remote_wakeup(mut ul_clnt_hdl: u32, mut dl_clnt_hdl: u32, mut teth_prot: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ttype: u32 = 0 as u32;
    '__lbl_fail_exit: {
        '__lbl_release_prod: {
            '__lbl_disconn_teth: {
                '__lbl_stop_ul: {
                    '__lbl_stop_dl: {
                        '__lbl_stop_mhip: {
                            result = ((14 as i32)).wrapping_neg();
                            ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Start resume with no remote wakeup sequence: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2496 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL channel\0".as_ptr()) as *mut u8) } else { ((b"Data Tethering channels\0".as_ptr()) as *mut u8) }));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Start resume with no remote wakeup sequence: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2496 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL channel\0".as_ptr()) as *mut u8) } else { ((b"Data Tethering channels\0".as_ptr()) as *mut u8) }));
                                    }
                                }
                            }
                            result = ipa_pm_activate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
                            if (result) != 0 {
                                break '__lbl_fail_exit;
                            }
                            result = ipa3_usb_connect_teth_prot(teth_prot);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to connect teth protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2507 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to connect teth protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2507 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to connect teth protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2507 as i32));
                                        }
                                    }
                                }
                                break '__lbl_release_prod;
                            }
                            if (!(((ttype) == ((((1 as i32)) as u32))))) {
                                result = ipa3_xdci_connect(ul_clnt_hdl);
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa_usb %s:%d failed to start UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2515 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to start UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2515 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to start UL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2515 as i32));
                                            }
                                        }
                                    }
                                    break '__lbl_disconn_teth;
                                }
                            }
                            result = ipa3_xdci_connect(dl_clnt_hdl);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to start DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2523 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to start DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2523 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to start DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2523 as i32));
                                        }
                                    }
                                }
                                break '__lbl_stop_ul;
                            }
                            if (ipa3_is_mhip_offload_enabled()) != 0 {
                                result = ipa_mpm_mhip_xdci_pipe_enable(teth_prot);
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa_usb %s:%d failed to enable MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2531 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to enable MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2531 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to enable MHIP pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2531 as i32));
                                            }
                                        }
                                    }
                                    break '__lbl_stop_dl;
                                }
                            }
                            if (!(ipa3_usb_set_state((((2 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2537 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2537 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_resume_no_remote_wakeup\0".as_ptr()) as *const u8), (2537 as i32));
                                        }
                                    }
                                }
                                result = ((14 as i32)).wrapping_neg();
                                break '__lbl_stop_mhip;
                            }
                            return (0 as i32);
                        } // label: stop_mhip
                        if (ipa3_is_mhip_offload_enabled()) != 0 {
                            ipa_mpm_mhip_xdci_pipe_disable(teth_prot);
                        }
                    } // label: stop_dl
                    ipa3_xdci_disconnect(dl_clnt_hdl, ((0 as i32)) != 0, ((((1 as i32)).wrapping_neg()) as u32));
                } // label: stop_ul
                if (!(((ttype) == ((((1 as i32)) as u32))))) {
                    ipa3_xdci_disconnect(ul_clnt_hdl, ((1 as i32)) != 0, (*(ipa3_usb_ctx)).qmi_req_id);
                    { let __lp = ((&raw mut (*(ipa3_usb_ctx)).qmi_req_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            } // label: disconn_teth
            ipa3_usb_disconnect_teth_prot(teth_prot);
        } // label: release_prod
        ipa_pm_deactivate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
    } // label: fail_exit
    return result;
    0 as i32
}

// source line 2563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_usb_xdci_resume(mut ul_clnt_hdl: u32, mut dl_clnt_hdl: u32, mut teth_prot: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut prev_state: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut ttype: u32 = 0 as u32;
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    '__lbl_bad_params: {
        '__lbl_activate_pm_fail: {
            '__lbl_start_ul_fail: {
                '__lbl_start_dl_fail: {
                    '__lbl_state_change_connected_fail: {
                        result = ((14 as i32)).wrapping_neg();
                        mutex_lock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2573 as i32));
                                }
                            }
                        }
                        if ((((teth_prot) < ((0 as u32)))) || (((teth_prot) >= ((((7 as i32)) as u32))))) {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2576 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2576 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2576 as i32));
                                    }
                                }
                            }
                            result = ((22 as i32)).wrapping_neg();
                            break '__lbl_bad_params;
                        }
                        ttype = (((if ((teth_prot) == ((((4 as i32)) as u32))) { (1 as i32) } else { (if ((teth_prot) == ((((5 as i32)) as u32))) { (2 as i32) } else { (0 as i32) }) })) as u32);
                        if (!(ipa3_usb_check_legal_op((((8 as i32)) as u32), ttype))) {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2584 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2584 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Illegal operation\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2584 as i32));
                                    }
                                }
                            }
                            result = ((1 as i32)).wrapping_neg();
                            break '__lbl_bad_params;
                        }
                        {
                            {
                                (1 as i32);
                                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        prev_state = ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).state;
                        spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
                        if ((prev_state) == ((((6 as i32)) as u32))) {
                            result = ipa3_usb_resume_no_remote_wakeup(ul_clnt_hdl, dl_clnt_hdl, teth_prot);
                            break '__lbl_bad_params;
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Start resume sequence: %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2600 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL channel\0".as_ptr()) as *mut u8) } else { ((b"Data Tethering channels\0".as_ptr()) as *mut u8) }));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Start resume sequence: %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2600 as i32), (if ((ttype) == ((((1 as i32)) as u32))) { ((b"DPL channel\0".as_ptr()) as *mut u8) } else { ((b"Data Tethering channels\0".as_ptr()) as *mut u8) }));
                                }
                            }
                        }
                        if (!(ipa3_usb_set_state((((7 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to resume_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2604 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to resume_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2604 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to resume_in_progress\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2604 as i32));
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_bad_params;
                        }
                        result = ipa_pm_activate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
                        if (result) != 0 {
                            break '__lbl_activate_pm_fail;
                        }
                        if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                            (ep_cfg_ctrl).ipa_ep_suspend = ((0 as i32)) != 0;
                            ipa_cfg_ep_ctrl(dl_clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                        }
                        if (!(((ttype) == ((((1 as i32)) as u32))))) {
                            result = ipa3_start_gsi_channel(ul_clnt_hdl);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_usb %s:%d failed to start UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2626 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to start UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2626 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to start UL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2626 as i32));
                                        }
                                    }
                                }
                                break '__lbl_start_ul_fail;
                            }
                        }
                        result = ipa3_start_gsi_channel(dl_clnt_hdl);
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to start DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2634 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to start DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2634 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to start DL/DPL channel\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2634 as i32));
                                    }
                                }
                            }
                            break '__lbl_start_dl_fail;
                        }
                        if (!(ipa3_usb_set_state((((2 as i32)) as u32), ((0 as i32)) != 0, ttype))) {
                            {
                                { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2640 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2640 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state to connected\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2640 as i32));
                                    }
                                }
                            }
                            result = ((14 as i32)).wrapping_neg();
                            break '__lbl_state_change_connected_fail;
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2645 as i32));
                                }
                            }
                        }
                        mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
                        return (0 as i32);
                    } // label: state_change_connected_fail
                    result = ipa_stop_gsi_channel(dl_clnt_hdl);
                    if (result) != 0 {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d Error stopping DL/DPL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2653 as i32), result) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Error stopping DL/DPL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2653 as i32), result);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Error stopping DL/DPL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2653 as i32), result);
                            }
                        }
                    }
                } // label: start_dl_fail
                if (!(((ttype) == ((((1 as i32)) as u32))))) {
                    result = ipa_stop_gsi_channel(ul_clnt_hdl);
                    if (result) != 0 {
                        { {
}
_printk(((b"\x013ipa_usb %s:%d Error stopping UL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2658 as i32), result) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Error stopping UL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2658 as i32), result);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Error stopping UL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2658 as i32), result);
                            }
                        }
                    }
                }
            } // label: start_ul_fail
            ipa_pm_deactivate_sync((((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((ttype) as isize))).pm_ctx).hdl);
        } // label: activate_pm_fail
        if (!(ipa3_usb_set_state(prev_state, ((1 as i32)) != 0, ttype))) {
            { {
}
_printk(((b"\x013ipa_usb %s:%d failed to change state back to %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2667 as i32), ipa3_usb_state_to_string(prev_state)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d failed to change state back to %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2667 as i32), ipa3_usb_state_to_string(prev_state));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d failed to change state back to %s\n\0".as_ptr()) as *const u8), ((b"ipa_usb_xdci_resume\0".as_ptr()) as *const u8), (2667 as i32), ipa3_usb_state_to_string(prev_state));
                }
            }
        }
    } // label: bad_params
    mutex_unlock((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex));
    return result;
    0 as i32
}

// source line 2674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_usb_is_teth_prot_connected(mut usb_teth_prot: u32) -> bool {
    if !(ipa3_usb_ctx).is_null() {
        if ((((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((usb_teth_prot) as isize))).state) == ((((1 as i32)) as u32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_usb_init() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut res: i32 = 0 as i32;
    let mut pm_ctx: *mut ipa3_usb_pm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_pm_context);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_ipa_usb_workqueue_fail: {
        { {
}
_printk(((b"\x016ipa_usb driver init\n\0".as_ptr()) as *const u8)) };
        ipa3_usb_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1448u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1448u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_usb_context);
        if ((ipa3_usb_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_usb_context))) {
            { {
}
_printk(((b"\x013:ipa_usb init failed\n\0".as_ptr()) as *const u8)) };
            return ((12 as i32)).wrapping_neg();
        }
        memset(((ipa3_usb_ctx) as *mut core::ffi::c_void), (0 as i32), (1448u64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(ipa3_usb_ctx)).teth_prot_ctx)) as *mut ipa3_usb_teth_prot_context)).wrapping_offset((i) as isize))).state = (((2 as i32)) as u32);
            }
        }
        (*(ipa3_usb_ctx)).num_init_prot = (0 as i32);
        init_completion((((&raw mut (*(ipa3_usb_ctx)).dev_ready_comp)) as *mut completion));
        (*(ipa3_usb_ctx)).qmi_req_id = (0 as u32);
        {
            spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock));
            (*((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        (*(ipa3_usb_ctx)).dl_data_pending = ((0 as i32)) != 0;
        {
            __mutex_init((((&raw mut (*(ipa3_usb_ctx)).general_mutex)) as *mut mutex), ((b"&ipa3_usb_ctx->general_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        pm_ctx = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset(((0 as i32)) as isize))).pm_ctx)) as *mut ipa3_usb_pm_context);
        (*(pm_ctx)).hdl = (((!((0 as i32)))) as u32);
        (*(pm_ctx)).remote_wakeup_work = (((&raw mut (ipa3_usb_notify_remote_wakeup_work))) as *mut work_struct);
        pm_ctx = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset(((2 as i32)) as isize))).pm_ctx)) as *mut ipa3_usb_pm_context);
        (*(pm_ctx)).hdl = (((!((0 as i32)))) as u32);
        (*(pm_ctx)).remote_wakeup_work = (((&raw mut (ipa3_usb_notify_remote_wakeup_work))) as *mut work_struct);
        pm_ctx = (((&raw mut ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset(((1 as i32)) as isize))).pm_ctx)) as *mut ipa3_usb_pm_context);
        (*(pm_ctx)).hdl = (((!((0 as i32)))) as u32);
        (*(pm_ctx)).remote_wakeup_work = (((&raw mut (ipa3_usb_dpl_notify_remote_wakeup_work))) as *mut work_struct);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
                ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((i) as isize))).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_3; }
                ((*((((&raw mut (*(ipa3_usb_ctx)).ttype_ctx)) as *mut ipa3_usb_transport_type_ctx)).wrapping_offset((i) as isize))).state = (0 as u32);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(ipa3_usb_ctx)).state_lock)) as *mut spinlock), flags);
        (*(ipa3_usb_ctx)).wq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_usb_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_usb_wq\0".as_ptr()) as *mut u8));
}
_res__1 } };
        if (!(!((*(ipa3_usb_ctx)).wq).is_null())) {
            { {
}
_printk(((b"\x013failed to create workqueue\n\0".as_ptr()) as *const u8)) };
            res = ((14 as i32)).wrapping_neg();
            break '__lbl_ipa_usb_workqueue_fail;
        }
        ipa_usb_debugfs_init();
        res = ipa3_usb_register_ready_cb();
        if ((res) < ((0 as i32))) {
            break '__lbl_ipa_usb_workqueue_fail;
        }
        { {
}
_printk(((b"\x016exit: IPA_USB init success!\n\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    } // label: ipa_usb_workqueue_fail
    { {
}
_printk(((b"\x013init failed (%d)\n\0".as_ptr()) as *const u8), (res).wrapping_neg()) };
    kfree(((ipa3_usb_ctx) as *const core::ffi::c_void));
    return res;
    0 as i32
}

// source line 2762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_usb_exit() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d IPA_USB exit\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_exit\0".as_ptr()) as *const u8), (2764 as i32));
            }
        }
    }
    ipa3_deregister_client_callback((((18 as i32)) as u32));
    ipa_usb_debugfs_remove();
    kfree(((ipa3_usb_ctx) as *const core::ffi::c_void));
}

// source line 2781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_usb_register_ready_cb() -> i32 {
    let mut res: i32 = ipa_register_ipa_ready_cb(Some(ipa_ready_callback), (((((&raw mut (usb_ops))) as *mut ipa_usb_ops)) as *mut core::ffi::c_void));
    if ((res) < ((0 as i32))) {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d Failed to register USB ops CB\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_ready_cb\0".as_ptr()) as *const u8), (2787 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d Failed to register USB ops CB\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_ready_cb\0".as_ptr()) as *const u8), (2787 as i32));
            }
        }
    } else {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_usb %s:%d ipa_ready_callback registered\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_ready_cb\0".as_ptr()) as *const u8), (2789 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_usb %s:%d ipa_ready_callback registered\n\0".as_ptr()) as *const u8), ((b"ipa3_usb_register_ready_cb\0".as_ptr()) as *const u8), (2789 as i32));
            }
        }
    }
    return res;
}

