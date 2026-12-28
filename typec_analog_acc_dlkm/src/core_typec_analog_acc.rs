// ===========================================================================
// LAYER 1: Module Core Logic — typec_analog_acc
// Source: qcom/opensource/audio-kernel/asoc/codecs/typec_analog_acc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut acc_priv: *mut typec_analog_acc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut typec_analog_acc_priv);
}
use __globals::acc_priv;

core::arch::global_asm!(".globl init_module\n.set init_module, analog_acc_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, analog_acc_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_typec_analog_acc_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad typec_analog_acc_init ; .previous");

// source line 29
unsafe extern "C" fn typec_analog_acc_jack_report(mut jack: *mut snd_soc_jack, mut status: i32, mut mask: i32) {
    { {
}
_printk(((b"\x016%s: enter, jack->status: %d, status: %d, mask: %d\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_jack_report\0".as_ptr()) as *const u8), (*(jack)).status, status, mask) };
    snd_soc_jack_report(jack, status, mask);
}

// source line 37
unsafe extern "C" fn typec_analog_acc_event_changed(mut nb: *mut notifier_block, mut event: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut typec_analog_acc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut typec_analog_acc_priv);
    let mut acc: u32 = (0 as u32);
    { {
}
_printk(((b"\x016%s: enter\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_event_changed\0".as_ptr()) as *const u8)) };
    r#priv = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut typec_analog_acc_priv) };
    if (!(!(r#priv).is_null())) {
        { {
}
_printk(((b"\x013%s: priv is NULL\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_event_changed\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    acc = ((event) as u32);
    { {
}
_printk(((b"\x016%s: acc = %d\0".as_ptr()) as *const u8), ((b"typec_analog_acc_event_changed\0".as_ptr()) as *const u8), acc) };
    match ((acc) as i128) {
        1 => '__kf_sw_1: {
            if (((*(r#priv)).current_jack_type) != ((1 as i32))) {
                typec_analog_acc_jack_report((((&raw mut (*(r#priv)).typec_analog_jack)) as *mut snd_soc_jack), (19 as i32), (19 as i32));
                (*(r#priv)).current_jack_type = (1 as i32);
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if (((*(r#priv)).current_jack_type) != ((0 as i32))) {
                typec_analog_acc_jack_report((((&raw mut (*(r#priv)).typec_analog_jack)) as *mut snd_soc_jack), (0 as i32), (19 as i32));
                (*(r#priv)).current_jack_type = (0 as i32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    { {
}
_printk(((b"\x016%s: exit\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_event_changed\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn typec_analog_acc_init(mut component: *mut snd_soc_component) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut fsa_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_err: {
        ret = (0 as i32);
        { {
}
_printk(((b"\x016%s: enter\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_init\0".as_ptr()) as *const u8)) };
        acc_priv = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut typec_analog_acc_priv);
        if (!(!(acc_priv).is_null())) {
            { {
}
_printk(((b"\x013%s: acc_priv is NULL\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_init\0".as_ptr()) as *const u8)) };
            return ((12 as i32)).wrapping_neg();
        }
        ((*(acc_priv)).ucsi_nb).notifier_call = Some(typec_analog_acc_event_changed);
        ((*(acc_priv)).ucsi_nb).priority = (0 as i32);
        {
            fsa_np = of_parse_phandle((((*((*(component)).dev)).of_node) as *const device_node), ((b"qcom,usbc-analog-en\0".as_ptr()) as *const u8), (0 as i32));
            if !(fsa_np).is_null() {
                ret = fsa4480_reg_notifier((((&raw mut (*(acc_priv)).ucsi_nb)) as *mut notifier_block), fsa_np);
                of_node_put(fsa_np);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s: fsa4480 notifier registration failed: %d\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_init\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_err;
                }
            }
        }
        ret = snd_soc_card_jack_new((*(component)).card, ((b"Typec_analog Jack\0".as_ptr()) as *const u8), (19 as i32), (((&raw mut (*(acc_priv)).typec_analog_jack)) as *mut snd_soc_jack));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: Failed to create new jack Typec_analog Jack: %d\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_init\0".as_ptr()) as *const u8), ret) };
            break '__lbl_err;
        }
        { {
}
_printk(((b"\x016%s: exit\n\0".as_ptr()) as *const u8), ((b"typec_analog_acc_init\0".as_ptr()) as *const u8)) };
    } // label: err
    return ret;
    0 as i32
}

// source line 124
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn analog_acc_init() -> i32 {
    return (0 as i32);
}

// source line 129
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn analog_acc_exit() {
    kfree(((acc_priv) as *const core::ffi::c_void));
}

