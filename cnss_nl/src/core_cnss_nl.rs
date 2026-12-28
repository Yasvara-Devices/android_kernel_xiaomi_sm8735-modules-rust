// ===========================================================================
// LAYER 1: Module Core Logic — cnss_nl
// Source: qcom/opensource/wlan/platform/cnss_genl/cnss_nl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static nl_mcgrps: [genl_multicast_group; 8] = unsafe { { let mut __init: [genl_multicast_group; 8] = core::mem::zeroed();
__init[0].name[0] = 115u8;
__init[0].name[1] = 118u8;
__init[0].name[2] = 99u8;
__init[0].name[3] = 95u8;
__init[0].name[4] = 109u8;
__init[0].name[5] = 115u8;
__init[0].name[6] = 103u8;
__init[0].name[7] = 115u8;
__init[1].name[0] = 104u8;
__init[1].name[1] = 111u8;
__init[1].name[2] = 115u8;
__init[1].name[3] = 116u8;
__init[1].name[4] = 95u8;
__init[1].name[5] = 108u8;
__init[1].name[6] = 111u8;
__init[1].name[7] = 103u8;
__init[1].name[8] = 115u8;
__init[2].name[0] = 102u8;
__init[2].name[1] = 119u8;
__init[2].name[2] = 95u8;
__init[2].name[3] = 108u8;
__init[2].name[4] = 111u8;
__init[2].name[5] = 103u8;
__init[2].name[6] = 115u8;
__init[3].name[0] = 112u8;
__init[3].name[1] = 101u8;
__init[3].name[2] = 114u8;
__init[3].name[3] = 95u8;
__init[3].name[4] = 112u8;
__init[3].name[5] = 107u8;
__init[3].name[6] = 116u8;
__init[3].name[7] = 95u8;
__init[3].name[8] = 115u8;
__init[3].name[9] = 116u8;
__init[3].name[10] = 97u8;
__init[3].name[11] = 116u8;
__init[3].name[12] = 115u8;
__init[4].name[0] = 100u8;
__init[4].name[1] = 105u8;
__init[4].name[2] = 97u8;
__init[4].name[3] = 103u8;
__init[4].name[4] = 95u8;
__init[4].name[5] = 101u8;
__init[4].name[6] = 118u8;
__init[4].name[7] = 101u8;
__init[4].name[8] = 110u8;
__init[4].name[9] = 116u8;
__init[4].name[10] = 115u8;
__init[5].name[0] = 102u8;
__init[5].name[1] = 97u8;
__init[5].name[2] = 116u8;
__init[5].name[3] = 97u8;
__init[5].name[4] = 108u8;
__init[5].name[5] = 95u8;
__init[5].name[6] = 101u8;
__init[5].name[7] = 118u8;
__init[5].name[8] = 101u8;
__init[5].name[9] = 110u8;
__init[5].name[10] = 116u8;
__init[5].name[11] = 115u8;
__init[6].name[0] = 111u8;
__init[6].name[1] = 101u8;
__init[6].name[2] = 109u8;
__init[6].name[3] = 95u8;
__init[6].name[4] = 109u8;
__init[6].name[5] = 115u8;
__init[6].name[6] = 103u8;
__init[6].name[7] = 115u8;
__init[7].name[0] = 111u8;
__init[7].name[1] = 112u8;
__init[7].name[2] = 116u8;
__init[7].name[3] = 95u8;
__init[7].name[4] = 100u8;
__init[7].name[5] = 112u8;
__init[7].name[6] = 95u8;
__init[7].name[7] = 108u8;
__init[7].name[8] = 111u8;
__init[7].name[9] = 103u8;
__init[7].name[10] = 115u8;
__init } };
    pub static mut nl_data: cld80211_nl_data = unsafe { core::mem::zeroed() };
    pub static mut nl_ops: [genl_ops; 40] = [unsafe { core::mem::zeroed() }; 40];
    pub static cld80211_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((8 as i32)) as u8);
__init[2].r#type = (((11 as i32)) as u8);
__init[2].len = (((4096 as i32)) as u16);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].len = (((4096 as i32)) as u16);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((8 as i32)) as u8);
__init } };
    #[unsafe(link_section = ".data..ro_after_init")]
    #[used(compiler)]
    pub static mut cld80211_fam: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.name[0] = 99u8;
__init.name[1] = 108u8;
__init.name[2] = 100u8;
__init.name[3] = 56u8;
__init.name[4] = 48u8;
__init.name[5] = 50u8;
__init.name[6] = 49u8;
__init.name[7] = 49u8;
__init.hdrsize = (0 as u32);
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((6 as i32)) as u32);
__init.policy = (((&raw const (cld80211_policy))) as *const nla_policy);
genl_family::__bf_set_netnsok(&raw mut __init, (((1 as i32)) as u8));
__init.pre_doit = Some(cld80211_pre_doit);
__init.post_doit = (Option::<unsafe extern "C" fn(*const genl_split_ops, *mut sk_buff, *mut genl_info)>::None);
__init.module = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((((&raw mut (nl_ops))) as *mut genl_ops)) as *const genl_ops);
__init.n_ops = (((40 as u64)) as u8);
__init.mcgrps = (((&raw const (nl_mcgrps))) as *const genl_multicast_group);
__init.n_mcgrps = (((8 as u64)) as u8);
__init } };
}
use __globals::nl_mcgrps;
use __globals::nl_data;
use __globals::nl_ops;
use __globals::cld80211_policy;
use __globals::cld80211_fam;

core::arch::global_asm!(".globl init_module\n.set init_module, cld80211_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, cld80211_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_register_cld_cmd_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad register_cld_cmd_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_deregister_cld_cmd_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad deregister_cld_cmd_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cld80211_get_genl_family: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cld80211_get_genl_family ; .previous");

// source line 58
#[inline(always)]
unsafe extern "C" fn get_local_ctx() -> *mut cld80211_nl_data {
    return (((&raw mut (nl_data))) as *mut cld80211_nl_data);
}

// source line 77
unsafe extern "C" fn cld80211_pre_doit(mut ops: *const genl_split_ops, mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut cmd_id: u8 = (*(ops)).cmd;
    let mut nl: *mut cld80211_nl_data = get_local_ctx();
    if ((((((cmd_id) as i32)) < ((1 as i32)))) || (((((cmd_id) as i32)) > ((40 as i32))))) {
        { {
}
_printk(((b"\x013CLD80211: Command Not supported: %u\n\0".as_ptr()) as *const u8), ((cmd_id) as i32)) };
        return ((95 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(info)).user_ptr)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = ((match (((*((((&raw mut (*(nl)).cld_ops)) as *mut cld_ops)).wrapping_offset((((((cmd_id) as i32)).wrapping_sub((1 as i32)))) as isize))).cb) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void);
    (*((((&raw mut (*(info)).user_ptr)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)) = ((*((((&raw mut (*(nl)).cld_ops)) as *mut cld_ops)).wrapping_offset((((((cmd_id) as i32)).wrapping_sub((1 as i32)))) as isize))).cb_ctx;
    return (0 as i32);
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_cld_cmd_cb(mut cmd_id: u8, mut func: Option<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)>, mut cb_ctx: *mut core::ffi::c_void) -> i32 {
    let mut nl: *mut cld80211_nl_data = get_local_ctx();
    (0 as i32);
    if (((!((cmd_id) != 0))) || (((((cmd_id) as i32)) > ((40 as i32))))) {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(nl)).cld_ops)) as *mut cld_ops)).wrapping_offset((((((cmd_id) as i32)).wrapping_sub((1 as i32)))) as isize))).cb = func;
    ((*((((&raw mut (*(nl)).cld_ops)) as *mut cld_ops)).wrapping_offset((((((cmd_id) as i32)).wrapping_sub((1 as i32)))) as isize))).cb_ctx = cb_ctx;
    return (0 as i32);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn deregister_cld_cmd_cb(mut cmd_id: u8) -> i32 {
    let mut nl: *mut cld80211_nl_data = get_local_ctx();
    (0 as i32);
    if (((!((cmd_id) != 0))) || (((((cmd_id) as i32)) > ((40 as i32))))) {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(nl)).cld_ops)) as *mut cld_ops)).wrapping_offset((((((cmd_id) as i32)).wrapping_sub((1 as i32)))) as isize))).cb = (Option::<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)>::None);
    ((*((((&raw mut (*(nl)).cld_ops)) as *mut cld_ops)).wrapping_offset((((((cmd_id) as i32)).wrapping_sub((1 as i32)))) as isize))).cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cld80211_get_genl_family() -> *mut genl_family {
    return (((&raw mut (cld80211_fam))) as *mut genl_family);
}

// source line 167
unsafe extern "C" fn cld80211_doit(mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut cld_cb: Option<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)> = (Option::<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)>::None);
    let mut cld_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    cld_cb = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)>>(((*((((&raw mut (*(info)).user_ptr)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *const ());
    if (!((cld_cb).is_some())) {
        { {
}
_printk(((b"\x013CLD80211: Not supported\n\0".as_ptr()) as *const u8)) };
        return ((95 as i32)).wrapping_neg();
    }
    cld_ctx = (*((((&raw mut (*(info)).user_ptr)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize));
    if !((*((*(info)).attrs).wrapping_offset(((1 as i32)) as isize))).is_null() {
        ((cld_cb).unwrap_unchecked())(((nla_data((((*((*(info)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), ((nla_len((((*((*(info)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as i32), cld_ctx, (((*(info)).snd_portid) as i32));
    } else {
        { {
}
_printk(((b"\x013CLD80211: No CLD80211_ATTR_VENDOR_DATA\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 191
unsafe extern "C" fn __cld80211_init() -> i32 {
    let mut err: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    memset((((((((((&raw mut (nl_ops))) as *mut genl_ops)).wrapping_offset(((0 as i32)) as isize))) as *mut genl_ops)) as *mut core::ffi::c_void), (0 as i32), (1920u64));
    { {
}
_printk(((b"\x016CLD80211: Initializing\n\0".as_ptr()) as *const u8)) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((40 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (nl_ops))) as *mut genl_ops)).wrapping_offset((i) as isize))).cmd = ((((i).wrapping_add((1 as i32)))) as u8);
            ((*((((&raw mut (nl_ops))) as *mut genl_ops)).wrapping_offset((i) as isize))).doit = Some(cld80211_doit);
            ((*((((&raw mut (nl_ops))) as *mut genl_ops)).wrapping_offset((i) as isize))).flags = (((1 as i32)) as u8);
        }
    }
    err = genl_register_family((((&raw mut (cld80211_fam))) as *mut genl_family));
    if (err) != 0 {
        { {
}
_printk(((b"\x013CLD80211: Failed to register cld80211 family: %d\n\0".as_ptr()) as *const u8), err) };
    }
    return err;
}

// source line 213
unsafe extern "C" fn __cld80211_exit() {
    genl_unregister_family((((((&raw mut (cld80211_fam))) as *mut genl_family)) as *const genl_family));
}

// source line 226
unsafe extern "C" fn cld80211_is_valid_dt_node_found() -> bool {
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

// source line 241
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn cld80211_init() -> i32 {
    if (!(cld80211_is_valid_dt_node_found())) {
        return ((19 as i32)).wrapping_neg();
    }
    return __cld80211_init();
}

// source line 249
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn cld80211_exit() {
    __cld80211_exit();
}

