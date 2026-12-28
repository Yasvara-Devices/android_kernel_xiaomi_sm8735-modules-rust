// ===========================================================================
// LAYER 1: Module Core Logic — smem_mailbox
// Source: qcom/opensource/data-kernel/drivers/smem-mailbox/smem-mailbox.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut IRQ_NAMES: [*mut u8; 4] = unsafe { { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = ((b"smem-mailbox-smp2p-1-in\0".as_ptr()) as *mut u8);
__init[1] = ((b"smem-mailbox-smp2p-2-in\0".as_ptr()) as *mut u8);
__init[2] = ((b"smem-mailbox-smp2p-3-in\0".as_ptr()) as *mut u8);
__init[3] = ((b"smem-mailbox-smp2p-4-in\0".as_ptr()) as *mut u8);
__init } };
    pub static mut smem_client_channel_list_head: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (smem_client_channel_list_head))) as *mut list_head);
__init.prev = (((&raw mut (smem_client_channel_list_head))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut mailbox: *mut mailbox_smp2p = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mailbox_smp2p);
    #[unsafe(no_mangle)]
    pub static mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    #[unsafe(no_mangle)]
    pub static mut info_validated: bool = false;
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static qcm_smem_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 109u8;
__init[0].compatible[7] = 101u8;
__init[0].compatible[8] = 109u8;
__init[0].compatible[9] = 95u8;
__init[0].compatible[10] = 109u8;
__init[0].compatible[11] = 97u8;
__init[0].compatible[12] = 105u8;
__init[0].compatible[13] = 108u8;
__init[0].compatible[14] = 98u8;
__init[0].compatible[15] = 111u8;
__init[0].compatible[16] = 120u8;
__init } };
    pub static mut qcom_smem_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(smem_probe);
__init.remove = Some(smem_remove);
__init.driver.name = ((b"smem_mailbox\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (qcm_smem_match))) as *const of_device_id);
__init } };
}
use __globals::IRQ_NAMES;
use __globals::smem_client_channel_list_head;
pub use __globals::mailbox;
pub use __globals::dev;
pub use __globals::info_validated;
use __globals::qcm_smem_match;
use __globals::qcom_smem_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_smem_mailbox__of__qcm_smem_match\n.set __mod_device_table__kmod_smem_mailbox__of__qcm_smem_match, qcm_smem_match\n.type __mod_device_table__kmod_smem_mailbox__of__qcm_smem_match, %object\n.size __mod_device_table__kmod_smem_mailbox__of__qcm_smem_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, qcom_smem_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, qcom_smem_driver_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_smem_mailbox_start: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad smem_mailbox_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_smem_mailbox_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad smem_mailbox_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_smem_mailbox_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad smem_mailbox_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_smem_mailbox_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad smem_mailbox_write ; .previous");

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_bytes(mut head: u32, mut tail: u32, mut max: u32) -> i32 {
    let mut free_bytes: i32 = (0 as i32);
    if ((head) >= (tail)) {
        free_bytes = ((((((max).wrapping_sub(head))).wrapping_add(tail))) as i32);
    } else {
        free_bytes = ((((tail).wrapping_sub(head))) as i32);
    }
    return free_bytes;
}

// source line 115
unsafe extern "C" fn smem_read_ready(mut irq: i32, mut channel: *mut core::ffi::c_void) -> u32 {
    let mut id: i32 = (0 as i32);
    let mut pending_bytes: i32 = (0 as i32);
    let mut smem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u64 = 0 as u64;
    let mut entry: *mut smem_client_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel);
    id = (((*(((channel) as *mut smem_client_channel))).id) as i32);
    {
        entry = { {
}
((((((((*((((&raw mut (smem_client_channel_list_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut smem_client_channel = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (smem_client_channel_list_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).id) == (((id) as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel)))) || ((((*(entry)).id) != (((id) as u32))))) {
        { {
}
_printk(((b"\x013\x011smem: ID does not match any smem sub allocation %d\n\0".as_ptr()) as *const u8), id) };
        return (((1 as i32)) as u32);
    }
    if (!((*(entry)).client_connected)) {
        { {
}
_printk(((b"\x013\x011smem: there is no connected client for ID %d, ignore\n\0".as_ptr()) as *const u8), id) };
        return (((1 as i32)) as u32);
    }
    smem = qcom_smem_get((((1 as i32)) as u32), (((655 as i32)) as u32), (((&raw mut (size))) as *mut u64));
    if __kforge_is_err(((smem) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: smem qcom_smem_get fail.\n\0".as_ptr()) as *const u8), ((b"smem_read_ready\0".as_ptr()) as *const u8)) };
        return (((1 as i32)) as u32);
    }
    pending_bytes = (((((*(entry)).read_size).wrapping_sub(((free_bytes((*((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u32))), (*(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32))), (*(entry)).read_size)) as u32)))) as i32);
    (((*(entry)).urgent_cb).unwrap_unchecked())(((pending_bytes) as u16));
    return (((1 as i32)) as u32);
}

// source line 152
unsafe extern "C" fn read_client_info_map() -> bool {
    let mut ret: i32 = (0 as i32);
    let mut irq: i32 = 0 as i32;
    let mut info_size: u64 = 0 as u64;
    let mut smem_info: smem_info = core::mem::zeroed::<smem_info>();
    let mut node: *mut device_node = (*(dev)).of_node;
    let mut entry: *mut smem_client_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel);
    let mut smem: *mut core::ffi::c_void = qcom_smem_get((((1 as i32)) as u32), (((655 as i32)) as u32), (((&raw mut (info_size))) as *mut u64));
    if __kforge_is_err(((smem) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: smem qcom_smem_get fail.\n\0".as_ptr()) as *const u8), ((b"read_client_info_map\0".as_ptr()) as *const u8)) };
        return (((1 as i32)).wrapping_neg()) != 0;
    }
    memcpy_fromio((((((&raw mut (smem_info))) as *mut smem_info)) as *mut core::ffi::c_void), ((smem) as *const core::ffi::c_void), (80u64));
    info_validated = ((0 as i32)) != 0;
    if (((smem_info).start_cookie) != ((3203386110 as u32))) {
        { {
}
_printk(((b"\x013\x011smem: start cookie does not match %d\n\0".as_ptr()) as *const u8), (smem_info).start_cookie) };
        return ((0 as i32)) != 0;
    }
    if (((smem_info).version) != ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x013\x011smem: version does not match %d\n\0".as_ptr()) as *const u8), (smem_info).version) };
        return ((0 as i32)) != 0;
    }
    {
        let mut i: u32 = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((smem_info).num_of_clients))) && (((i) < ((((4 as i32)) as u32)))))) { break '__kf_loop_1; }
            let mut client: client_info = (*((((&raw mut (smem_info).clients)) as *mut client_info)).wrapping_offset((i) as isize));
            let mut id: u32 = (client).id;
            let mut start_loc: u32 = (client).start_loc;
            let mut read_size: u32 = (client).read_size;
            let mut write_size: u32 = (client).write_size;
            let mut new_entry: *mut smem_client_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel);
            new_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut smem_client_channel);
            (*(new_entry)).id = id;
            (*(new_entry)).start_loc = start_loc;
            (*(new_entry)).read_size = read_size;
            (*(new_entry)).write_size = write_size;
            sized_strscpy((((&raw mut (*(new_entry)).irq_name)) as *mut u8), (((*((((&raw mut (IRQ_NAMES))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const u8), (24 as u64));
            INIT_LIST_HEAD((((&raw mut (*(new_entry)).list)) as *mut list_head));
            list_add_tail((((&raw mut (*(new_entry)).list)) as *mut list_head), (((&raw mut (smem_client_channel_list_head))) as *mut list_head));
        }
    }
    if (((smem_info).end_cookie) != ((((267194349 as i32)) as u32))) {
        { {
}
_printk(((b"\x013\x011smem: end cookie does not match %d\n\0".as_ptr()) as *const u8), (smem_info).end_cookie) };
        return ((0 as i32)) != 0;
    }
    info_validated = ((1 as i32)) != 0;
    {
        entry = { {
}
((((((((*((((&raw mut (smem_client_channel_list_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut smem_client_channel = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (smem_client_channel_list_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            irq = { let __v: i32 = of_irq_get_byname(node, (((((&raw mut (*(entry)).irq_name)) as *mut u8)) as *const u8)); ret = __v; __v };
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: smem platform_get_irq_byname fail. %d %s\n\0".as_ptr()) as *const u8), ((b"read_client_info_map\0".as_ptr()) as *const u8), ret, (((&raw mut (*(entry)).irq_name)) as *mut u8)) };
                return ((1 as i32)) != 0;
            }
            ret = devm_request_threaded_irq(dev, ((irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(smem_read_ready), (((3 as i32)) as u64), (((((&raw mut (*(entry)).irq_name)) as *mut u8)) as *const u8), ((entry) as *mut core::ffi::c_void));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: smem request_threaded_irq fail. %d\n\0".as_ptr()) as *const u8), ((b"read_client_info_map\0".as_ptr()) as *const u8), ret) };
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 226
unsafe extern "C" fn smem_probe(mut pdev: *mut platform_device) -> i32 {
    dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    if ((mailbox) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mailbox_smp2p))) {
        mailbox = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut mailbox_smp2p);
    }
    (*(mailbox)).smem_state = qcom_smem_state_get(dev, ((b"smem-mailbox-smp2p-out\0".as_ptr()) as *const u8), (((&raw mut (*(mailbox)).smem_bit)) as *mut u32));
    if __kforge_is_err((((*(mailbox)).smem_state) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: smem fail to get smp2p clk resp bit %ld\n\0".as_ptr()) as *const u8), ((b"smem_probe\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(mailbox)).smem_state) as *const core::ffi::c_void))) };
        return (1 as i32);
    }
    read_client_info_map();
    return (0 as i32);
}

// source line 246
unsafe extern "C" fn smem_remove(mut pdev: *mut platform_device) {
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smem_mailbox_start(mut id: i32, mut urgent_cb: Option<unsafe extern "C" fn(u16)>) -> i32 {
    let mut entry: *mut smem_client_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel);
    if (((!(info_validated))) && ((!(read_client_info_map())))) {
        { {
}
_printk(((b"\x013\x011smem: client info map has not been setup by modem.\n\0".as_ptr()) as *const u8)) };
        return ((11 as i32)).wrapping_neg();
    }
    {
        entry = { {
}
((((((((*((((&raw mut (smem_client_channel_list_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut smem_client_channel = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (smem_client_channel_list_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).id) == (((id) as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel)))) || ((((*(entry)).id) != (((id) as u32))))) {
        { {
}
_printk(((b"\x013\x011smem: ID does not match any smem sub allocation %d\n\0".as_ptr()) as *const u8), id) };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(entry)).client_connected {
        { {
}
_printk(((b"\x013\x011smem: there is already a client connected to this ID %d\n\0".as_ptr()) as *const u8), id) };
        return ((1 as i32)).wrapping_neg();
    }
    (*(entry)).urgent_cb = urgent_cb;
    (*(entry)).client_connected = ((1 as i32)) != 0;
    return (1 as i32);
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smem_mailbox_stop(mut id: i32) -> i32 {
    let mut smem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u64 = 0 as u64;
    let mut read_head_index: u32 = 0 as u32;
    let mut read_tail_index: u32 = 0 as u32;
    let mut write_head_index: u32 = 0 as u32;
    let mut write_tail_index: u32 = 0 as u32;
    let mut entry: *mut smem_client_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel);
    {
        entry = { {
}
((((((((*((((&raw mut (smem_client_channel_list_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut smem_client_channel = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (smem_client_channel_list_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).id) == (((id) as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel)))) || ((((*(entry)).id) != (((id) as u32))))) {
        { {
}
_printk(((b"\x013\x011smem: ID does not match any smem sub allocation %d\n\0".as_ptr()) as *const u8), id) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(entry)).client_connected)) {
        { {
}
_printk(((b"\x013\x011smem: client never started this ID %d\n\0".as_ptr()) as *const u8), id) };
        return ((1 as i32)).wrapping_neg();
    }
    smem = qcom_smem_get((((1 as i32)) as u32), (((655 as i32)) as u32), (((&raw mut (size))) as *mut u64));
    if __kforge_is_err(((smem) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: smem qcom_smem_get fail.\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_stop\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    read_head_index = (*((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u32)));
    read_tail_index = (*(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32)));
    if ((read_head_index) != (read_tail_index)) {
        { {
}
_printk(((b"\x013%s: smem read_head_index %d does not equal read_tail_index %d.\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_stop\0".as_ptr()) as *const u8), read_head_index, read_tail_index) };
        memcpy_toio(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (read_head_index))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    }
    write_head_index = (*(((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut u32)));
    write_tail_index = (*((((((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32)));
    if ((write_head_index) != (write_tail_index)) {
        { {
}
_printk(((b"\x013%s: smem write_head_index %d does not equal write_tail_index %d.\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_stop\0".as_ptr()) as *const u8), write_head_index, write_tail_index) };
        memcpy_toio(((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (write_tail_index))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    }
    (*(entry)).client_connected = ((0 as i32)) != 0;
    return (1 as i32);
}

// source line 327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_item(mut entry: *mut smem_client_channel, mut item: *mut core::ffi::c_void, mut item_size: u16) -> bool {
    let mut offset: i32 = 0 as i32;
    let mut smem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut read_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u64 = 0 as u64;
    let mut head_index: u32 = 0 as u32;
    let mut tail_index: u32 = 0 as u32;
    smem = qcom_smem_get((((1 as i32)) as u32), (((655 as i32)) as u32), (((&raw mut (size))) as *mut u64));
    if __kforge_is_err(((smem) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: smem qcom_smem_get fail.\n\0".as_ptr()) as *const u8), ((b"read_item\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    head_index = (*((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u32)));
    tail_index = (*(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32)));
    offset = ((((((tail_index).wrapping_add(((item_size) as u32)))).wrapping_sub((*(entry)).read_size))) as i32);
    read_buf = (((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void);
    if ((offset) > ((0 as i32))) {
        if ((((offset) as u32)) > (head_index)) {
            { {
}
_printk(((b"\x013%s: smem item size is greater than remaining buffer. head %d\n\0".as_ptr()) as *const u8), ((b"read_item\0".as_ptr()) as *const u8), head_index) };
            tail_index = head_index;
            memcpy_toio(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (tail_index))) as *mut u32)) as *const core::ffi::c_void), (4u64));
            return ((0 as i32)) != 0;
        }
        memcpy_fromio(item, (((((read_buf) as *mut u8).wrapping_offset((tail_index) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((((item_size) as i32)).wrapping_sub(offset))) as u64));
        memcpy_fromio((((item) as *mut u8).wrapping_offset((((((item_size) as i32)).wrapping_sub(offset))) as isize) as *mut core::ffi::c_void), ((read_buf) as *const core::ffi::c_void), ((offset) as u64));
        memcpy_toio(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (offset))) as *mut i32)) as *const core::ffi::c_void), (4u64));
    } else {
        if ((((tail_index).wrapping_add(((item_size) as u32)))) > (head_index)) {
            { {
}
_printk(((b"\x013%s: smem item size is greater than remaining buffer. head %d\n\0".as_ptr()) as *const u8), ((b"read_item\0".as_ptr()) as *const u8), head_index) };
            tail_index = head_index;
            memcpy_toio(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (tail_index))) as *mut u32)) as *const core::ffi::c_void), (4u64));
            return ((0 as i32)) != 0;
        }
        memcpy_fromio(item, (((((read_buf) as *mut u8).wrapping_offset((tail_index) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((item_size) as u64));
        tail_index = ((tail_index).wrapping_add(((item_size) as u32)));
        memcpy_toio(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (tail_index))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    }
    return ((1 as i32)) != 0;
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smem_mailbox_read(mut id: i32, mut data: *mut *mut u8, mut data_length: *mut u16, mut xo_time: *mut u64) -> i32 {
    let mut ret: bool = false;
    let mut size: u64 = 0 as u64;
    let mut smem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut entry: *mut smem_client_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel);
    let mut head_index: u32 = 0 as u32;
    let mut tail_index: u32 = 0 as u32;
    let mut word_offset: i32 = 0 as i32;
    let mut temp_tlv: tlv = core::mem::zeroed::<tlv>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_loop: {
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel);
        {
            entry = { {
}
((((((((*((((&raw mut (smem_client_channel_list_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut smem_client_channel = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) }; entry = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (smem_client_channel_list_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(entry)).id) == (((id) as u32))) {
                    break '__kf_loop_1;
                }
            }
        }
        if ((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel)))) || ((((*(entry)).id) != (((id) as u32))))) {
            { {
}
_printk(((b"\x013\x011smem: incorrect ID %d\n\0".as_ptr()) as *const u8), id) };
            return ((22 as i32)).wrapping_neg();
        }
        if (!((*(entry)).client_connected)) {
            { {
}
_printk(((b"\x013\x011smem: client never started this ID %d\n\0".as_ptr()) as *const u8), id) };
            return ((1 as i32)).wrapping_neg();
        }
        smem = qcom_smem_get((((1 as i32)) as u32), (((655 as i32)) as u32), (((&raw mut (size))) as *mut u64));
        if __kforge_is_err(((smem) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013%s: smem qcom_smem_get fail.\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_read\0".as_ptr()) as *const u8)) };
            return ((12 as i32)).wrapping_neg();
        }
        head_index = (*((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u32)));
        tail_index = (*(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32)));
        if ((head_index) == (tail_index)) {
            { {
}
_printk(((b"\x013%s: smem qcom_smem_get nothing to read for this client %d. %d %d \n\0".as_ptr()) as *const u8), ((b"smem_mailbox_read\0".as_ptr()) as *const u8), id, head_index, tail_index) };
            return ((42 as i32)).wrapping_neg();
        }
        '__kf_loop_2: while ((1 as i32)) != 0 {
            ret = read_item(entry, (((((&raw mut (temp_tlv))) as *mut tlv)) as *mut core::ffi::c_void), (((4u64)) as u16));
            if (!(ret)) {
                break '__lbl_exit_loop;
            }
            match (((((temp_tlv).r#type) as i32)) as i128) {
                0 => '__kf_sw_3: {
                    ret = read_item(entry, ((xo_time) as *mut core::ffi::c_void), (((8u64)) as u16));
                    if (!(ret)) {
                        break '__lbl_exit_loop;
                    }
                    break '__kf_sw_3;
                },
                1 => '__kf_sw_3: {
                    (*(data_length)) = (((((((temp_tlv).length) as u64)).wrapping_sub((4u64)))) as u16);
                    (*(data)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((*(data_length))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((*(data_length))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                    ret = read_item(entry, (((*(data))) as *mut core::ffi::c_void), (*(data_length)));
                    if (!(ret)) {
                        break '__lbl_exit_loop;
                    }
                    word_offset = (((4 as i32)).wrapping_sub({ let __a: i32 = (((*(data_length))) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }));
                    if ((word_offset) > ((0 as i32))) {
                        tail_index = (((*(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32)))).wrapping_add(((word_offset) as u32)));
                        memcpy_toio(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (tail_index))) as *mut u32)) as *const core::ffi::c_void), (4u64));
                    }
                    break '__lbl_exit_loop;
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    { {
}
_printk(((b"\x013\x011smem: invalid TLV type %d.\n\0".as_ptr()) as *const u8), (((temp_tlv).r#type) as i32)) };
                    return ((42 as i32)).wrapping_neg();
                    break '__kf_sw_3;
                },
            }
        }
    } // label: exit_loop
    return (((((*(entry)).read_size).wrapping_sub(((free_bytes((*((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u32))), (*(((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32))), (*(entry)).read_size)) as u32)))) as i32);
    0 as i32
}

// source line 448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smem_mailbox_write(mut id: i32, mut flags: i32, mut data: *mut u8, mut data_length: u16) -> i32 {
    let mut size: u64 = 0 as u64;
    let mut smem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut write_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut head_index: u32 = 0 as u32;
    let mut tail_index: u32 = 0 as u32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut time_tlv: tlv = core::mem::zeroed::<tlv>();
    let mut data_tlv: tlv = core::mem::zeroed::<tlv>();
    let mut entry: *mut smem_client_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel);
    let mut xo_time: u64 = (0 as u64);
    let mut overflow_bytes: i32 = 0 as i32;
    let mut buf_length: i32 = 0 as i32;
    let mut word_offset: i32 = 0 as i32;
    {
        entry = { {
}
((((((((*((((&raw mut (smem_client_channel_list_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut smem_client_channel = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut smem_client_channel) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (smem_client_channel_list_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).id) == (((id) as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut smem_client_channel)))) || ((((*(entry)).id) != (((id) as u32))))) {
        { {
}
_printk(((b"\x013\x011smem: incorrect ID %d\n\0".as_ptr()) as *const u8), id) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(entry)).client_connected)) {
        { {
}
_printk(((b"\x013\x011smem: client never started this ID %d\n\0".as_ptr()) as *const u8), id) };
        return ((1 as i32)).wrapping_neg();
    }
    if ((((data_length) as u64)) > ((((((*(entry)).write_size) as u64)).wrapping_sub((4u64))))) {
        { {
}
_printk(((b"\x013\x011smem: data size is larger than write buffer size %d, smem allocation %d\n\0".as_ptr()) as *const u8), ((data_length) as i32), (*(entry)).write_size) };
        return ((28 as i32)).wrapping_neg();
    }
    smem = qcom_smem_get((((1 as i32)) as u32), (((655 as i32)) as u32), (((&raw mut (size))) as *mut u64));
    if __kforge_is_err(((smem) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013%s: smem qcom_smem_get fail.\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_write\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    head_index = (*(((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut u32)));
    tail_index = (*((((((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32)));
    buf_length = (((((16 as u64)).wrapping_add(((data_length) as u64)))) as i32);
    if ((head_index) > (tail_index)) {
        if ((((((tail_index).wrapping_add((((*(entry)).write_size).wrapping_sub(head_index))))) as u64)) < (((((buf_length) as u64)).wrapping_sub((4u64))))) {
            { {
}
_printk(((b"\x013%s: smem qcom_smem_get fail, not enough room in write buffer. %d %d\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_write\0".as_ptr()) as *const u8), ((tail_index).wrapping_sub(head_index)), buf_length) };
            return ((28 as i32)).wrapping_neg();
        }
    } else {
        if ((head_index) != (tail_index)) {
            if ((((((tail_index).wrapping_sub(head_index))) as u64)) < (((((buf_length) as u64)).wrapping_sub((4u64))))) {
                { {
}
_printk(((b"\x013%s: smem qcom_smem_get2 fail, not enough room in write buffer. %d %d\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_write\0".as_ptr()) as *const u8), ((tail_index).wrapping_sub(head_index)), buf_length) };
                return ((28 as i32)).wrapping_neg();
            }
        }
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((buf_length) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((buf_length) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        { {
}
_printk(((b"\x013%s: smem kmalloc fail.\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_write\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    xo_time = arch_timer_read_cntvct_el0();
    (time_tlv).r#type = (0 as u16);
    (time_tlv).length = (((12 as u64)) as u16);
    memcpy(((buf) as *mut core::ffi::c_void), (((((&raw mut (time_tlv))) as *mut tlv)) as *const core::ffi::c_void), (4u64));
    memcpy((((buf).wrapping_offset(((4u64)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (xo_time))) as *mut u64)) as *const core::ffi::c_void), (8u64));
    (data_tlv).r#type = (((1 as i32)) as u16);
    (data_tlv).length = ((((((data_length) as u64)).wrapping_add((4u64)))) as u16);
    memcpy(((((buf).wrapping_offset(((4u64)) as isize)).wrapping_offset(((8u64)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (data_tlv))) as *mut tlv)) as *const core::ffi::c_void), (4u64));
    memcpy((((((buf).wrapping_offset(((4u64)) as isize)).wrapping_offset(((8u64)) as isize)).wrapping_offset(((4u64)) as isize)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((data_length) as u64));
    word_offset = (((!((4 as i32)))) & ((((4 as i32)).wrapping_sub({ let __a: i32 = buf_length; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }))));
    write_buf = ((((((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void);
    overflow_bytes = ((((((head_index).wrapping_add(((buf_length) as u32)))).wrapping_sub((*(entry)).write_size))) as i32);
    if ((overflow_bytes) < ((0 as i32))) {
        memcpy_toio((((((write_buf) as *mut u8).wrapping_offset((head_index) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((buf_length) as u64));
        head_index = ((((head_index).wrapping_add(((buf_length) as u32)))).wrapping_add(((word_offset) as u32)));
        memcpy_toio(((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (head_index))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    } else {
        memcpy_toio((((((write_buf) as *mut u8).wrapping_offset((head_index) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((((buf_length).wrapping_sub(overflow_bytes))) as u64));
        memcpy_toio(((write_buf) as *mut core::ffi::c_void), ((((buf).wrapping_offset((buf_length) as isize)).wrapping_offset(((overflow_bytes) as isize).wrapping_neg())) as *const core::ffi::c_void), ((overflow_bytes) as u64));
        head_index = ((((overflow_bytes).wrapping_add(word_offset))) as u32);
        memcpy_toio(((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), (((((&raw mut (head_index))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    }
    if ((((flags) & ((1 as i32)))) == ((1 as i32))) {
        if !((*(mailbox)).smem_state).is_null() {
            (*(mailbox)).smem_bit = (((*(mailbox)).smem_bit) ^ ((((((1 as i32)) << ((id) as u32))) as u32)));
            qcom_smem_state_update_bits((*(mailbox)).smem_state, (((255 as i32)) as u32), (*(mailbox)).smem_bit);
        } else {
            { {
}
_printk(((b"\x013%s: smem smem_state is not setup.\n\0".as_ptr()) as *const u8), ((b"smem_mailbox_write\0".as_ptr()) as *const u8)) };
        }
    }
    return free_bytes((*(((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut u32))), (*((((((((((((((((((smem) as *mut u8).wrapping_offset(((*(entry)).start_loc) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*(entry)).read_size) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32))), (*(entry)).read_size);
}

// source line 4
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn qcom_smem_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (qcom_smem_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"smem_mailbox\0".as_ptr()) as *const u8));
}

// source line 12
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn qcom_smem_driver_exit() {
    platform_driver_unregister((((&raw mut (qcom_smem_driver))) as *mut platform_driver));
}

