// ===========================================================================
// LAYER 1: Module Core Logic — ipa_net
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_net.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

core::arch::global_asm!(".globl init_module\n.set init_module, ipa_late_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, ipa_late_exit");

// source line 26
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn ipa_late_init() -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA late init\n\0".as_ptr()) as *const u8), ((b"ipa_late_init\0".as_ptr()) as *const u8), (30 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA late init\n\0".as_ptr()) as *const u8), ((b"ipa_late_init\0".as_ptr()) as *const u8), (30 as i32));
                }
            }
        }
    }
    rc = ipa3_wwan_platform_driver_register();
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa3_wwan_platform_driver_register failed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_late_init\0".as_ptr()) as *const u8), (35 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_wwan_platform_driver_register failed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_late_init\0".as_ptr()) as *const u8), (35 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_wwan_platform_driver_register failed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_late_init\0".as_ptr()) as *const u8), (35 as i32), rc);
                    }
                }
            }
        }
        ipa3_wwan_cleanup();
    }
    rc = rndis_ipa_init_module();
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d rndis_ipa_init_module failed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_late_init\0".as_ptr()) as *const u8), (42 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rndis_ipa_init_module failed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_late_init\0".as_ptr()) as *const u8), (42 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rndis_ipa_init_module failed: %d\n\0".as_ptr()) as *const u8), ((b"ipa_late_init\0".as_ptr()) as *const u8), (42 as i32), rc);
                    }
                }
            }
        }
        rndis_ipa_cleanup_module();
    }
    return rc;
}

// source line 50
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn ipa_late_exit() {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA late exit\n\0".as_ptr()) as *const u8), ((b"ipa_late_exit\0".as_ptr()) as *const u8), (52 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA late exit\n\0".as_ptr()) as *const u8), ((b"ipa_late_exit\0".as_ptr()) as *const u8), (52 as i32));
                }
            }
        }
    }
    ipa3_wwan_cleanup();
    rndis_ipa_cleanup_module();
}

