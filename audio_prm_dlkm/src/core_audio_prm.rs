// ===========================================================================
// LAYER 1: Module Core Logic — audio_prm
// Source: qcom/opensource/audio-kernel/dsp/audio_prm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut g_prm: audio_prm = unsafe { core::mem::zeroed() };
    pub static mut is_apm_ready_check_done: bool = ((0 as i32)) != 0;
    pub static mut service_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(audio_prm_service_cb);
__init.priority = ((((2147483647 as u32)) as i32)).wrapping_neg();
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static audio_prm_device_id: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 97u8;
__init[0].compatible[6] = 117u8;
__init[0].compatible[7] = 100u8;
__init[0].compatible[8] = 105u8;
__init[0].compatible[9] = 111u8;
__init[0].compatible[10] = 95u8;
__init[0].compatible[11] = 112u8;
__init[0].compatible[12] = 114u8;
__init[0].compatible[13] = 109u8;
__init } };
    pub static mut qcom_audio_prm_driver: gpr_driver = unsafe { { let mut __init: gpr_driver = core::mem::zeroed();
__init.probe = Some(audio_prm_probe);
__init.remove = Some(audio_prm_remove);
__init.callback = Some(audio_prm_callback);
__init.driver.name = ((b"qcom-audio_prm\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (audio_prm_device_id))) as *const of_device_id);
__init } };
}
use __globals::g_prm;
use __globals::is_apm_ready_check_done;
use __globals::service_nb;
use __globals::audio_prm_device_id;
use __globals::qcom_audio_prm_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_audio_prm_dlkm__of__audio_prm_device_id\n.set __mod_device_table__kmod_audio_prm_dlkm__of__audio_prm_device_id, audio_prm_device_id\n.type __mod_device_table__kmod_audio_prm_dlkm__of__audio_prm_device_id, %object\n.size __mod_device_table__kmod_audio_prm_dlkm__of__audio_prm_device_id, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, audio_prm_module_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, audio_prm_module_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_prm_set_lpi_logging_status: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_prm_set_lpi_logging_status ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_prm_set_lpass_hw_core_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_prm_set_lpass_hw_core_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_prm_set_cdc_earpa_duty_cycling_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_prm_set_cdc_earpa_duty_cycling_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_prm_set_vote_against_sleep: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_prm_set_vote_against_sleep ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_prm_set_lpass_clk_cfg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_prm_set_lpass_clk_cfg ; .previous");

// source line 43
unsafe extern "C" fn audio_prm_callback(mut adev: *mut gpr_device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut hdr: *mut gpr_hdr = ((data) as *mut gpr_hdr);
    let mut payload: *mut u32 = (((((data) as *mut u8)).wrapping_offset((((((((core::ptr::read_unaligned(((&raw mut (*(((data) as *mut gpr_hdr))).header)) as *const u32)) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) << (((2 as i32)) as u32))) as isize)) as *mut u32);
    match ((core::ptr::read_unaligned(((&raw mut (*(hdr)).opcode)) as *const u32)) as i128) {
        33558533 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: Failed response received\0".as_ptr()) as *const u8), ((b"audio_prm_callback\0".as_ptr()) as *const u8)) };
            atomic_set((((&raw mut (g_prm).status)) as *mut atomic_t), (((*(payload).wrapping_offset(((1 as i32)) as isize))) as i32));
            (g_prm).resp_received = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        33558530 | 33558531 => '__kf_sw_1: {
            if (((*(payload).wrapping_offset(((1 as i32)) as isize))) != ((0 as u32))) {
                atomic_set((((&raw mut (g_prm).status)) as *mut atomic_t), (((*(payload).wrapping_offset(((1 as i32)) as isize))) as i32));
                { {
}
_printk(((b"\x013%s: cmd = 0x%x returned error = 0x%x\n\0".as_ptr()) as *const u8), ((b"audio_prm_callback\0".as_ptr()) as *const u8), (*(payload).wrapping_offset(((0 as i32)) as isize)), (*(payload).wrapping_offset(((1 as i32)) as isize))) };
            }
            (g_prm).resp_received = ((1 as i32)) != 0;
            match (((*(payload).wrapping_offset(((0 as i32)) as isize))) as i128) {
                134221868 | 134221867 | 134221874 | 134224494 => '__kf_sw_2: {
                    if (((*(payload).wrapping_offset(((1 as i32)) as isize))) != ((0 as u32))) {
                        { {
}
_printk(((b"\x013%s: PRM command failed with error %d\n\0".as_ptr()) as *const u8), ((b"audio_prm_callback\0".as_ptr()) as *const u8), (*(payload).wrapping_offset(((1 as i32)) as isize))) };
                    }
                    atomic_set((((&raw mut (g_prm).state)) as *mut atomic_t), (((*(payload).wrapping_offset(((1 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { {
}
_printk(((b"\x013%s: hit default case\0".as_ptr()) as *const u8), ((b"audio_prm_callback\0".as_ptr()) as *const u8)) };
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (g_prm).resp_received {
        __wake_up((((&raw mut (g_prm).wait)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 87
unsafe extern "C" fn prm_gpr_send_pkt(mut pkt: *mut gpr_pkt, mut wait: *mut wait_queue_head) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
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
                ret = (0 as i32);
                mutex_lock((((&raw mut (g_prm).lock)) as *mut mutex));
                (0 as i32);
                if !(wait).is_null() {
                    atomic_set((((&raw mut (g_prm).state)) as *mut atomic_t), (1 as i32));
                }
                atomic_set((((&raw mut (g_prm).status)) as *mut atomic_t), (0 as i32));
                if (((g_prm).adev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_device))) {
                    { {
}
_printk(((b"\x013%s: apr is unregistered\n\0".as_ptr()) as *const u8), ((b"prm_gpr_send_pkt\0".as_ptr()) as *const u8)) };
                    mutex_unlock((((&raw mut (g_prm).lock)) as *mut mutex));
                    return ((19 as i32)).wrapping_neg();
                }
                if (((((!(is_apm_ready_check_done))) && (((((g_prm).is_adsp_up) as i32)) != 0))) && (((gpr_get_q6_state()) == ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x016%s: apm ready check not done\n\0".as_ptr()) as *const u8), ((b"prm_gpr_send_pkt\0".as_ptr()) as *const u8)) };
                    retry = (0 as i32);
                    '__kf_loop_1: while (((!(spf_core_is_apm_ready((0 as i32))))) && (((retry) < ((3 as i32))))) {
                        msleep((((2 as i32)) as u32));
                        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __nv };
                    }
                    is_apm_ready_check_done = ((1 as i32)) != 0;
                    { {
}
_printk(((b"\x016%s: apm ready check done\n\0".as_ptr()) as *const u8), ((b"prm_gpr_send_pkt\0".as_ptr()) as *const u8)) };
                }
                (g_prm).resp_received = ((0 as i32)) != 0;
                ret = gpr_send_pkt((g_prm).adev, pkt);
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: packet not transmitted %d\n\0".as_ptr()) as *const u8), ((b"prm_gpr_send_pkt\0".as_ptr()) as *const u8), ret) };
                    mutex_unlock((((&raw mut (g_prm).lock)) as *mut mutex));
                    return ret;
                }
                if !(wait).is_null() {
                    ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((450 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (g_prm).resp_received;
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
__ret__1 = ((msecs_to_jiffies((((450 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (g_prm).wait)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (g_prm).resp_received;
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
        if ({ let mut __cond__3: bool = (g_prm).resp_received;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (g_prm).wait)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                    if (!((ret) != 0)) {
                        { {
}
_printk(((b"\x013%s: pkt send timeout\n\0".as_ptr()) as *const u8), ((b"prm_gpr_send_pkt\0".as_ptr()) as *const u8)) };
                        ret = ((110 as i32)).wrapping_neg();
                    } else {
                        if ((atomic_read((((((&raw mut (g_prm).status)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s: DSP returned error %d\n\0".as_ptr()) as *const u8), ((b"prm_gpr_send_pkt\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (g_prm).status)) as *mut atomic_t)) as *const atomic_t))) };
                            ret = ((22 as i32)).wrapping_neg();
                        } else {
                            ret = (0 as i32);
                        }
                    }
                }
                (0 as i32);
                mutex_unlock((((&raw mut (g_prm).lock)) as *mut mutex));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_prm_set_lpi_logging_status(mut lpi_pcm_logging_enable: i32) {
    (g_prm).lpi_pcm_logging_enable = lpi_pcm_logging_enable;
}

// source line 150
unsafe extern "C" fn _audio_prm_set_lpass_cpu_lpr_req(mut enable: u8) -> i32 {
    let mut pkt: *mut gpr_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_pkt);
    let mut prm_lpr_request: prm_cpu_lpr_request_t = core::mem::zeroed::<prm_cpu_lpr_request_t>();
    let mut ret: i32 = (0 as i32);
    let mut size: u32 = (((60 as u64)) as u32);
    pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gpr_pkt);
    if (!(!(pkt).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).header)) as *mut u32, (((((96 as u64)) | (((((((size) << (((8 as i32)) as u32))) & ((4294967040 as u32)))) as u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_port)) as *mut u32, (((7 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_port)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_domain_id)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_domain_id)) as *mut u8, (((3 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).token)) as *mut u32, (0 as u32));
    if (enable) != 0 {
        core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).opcode)) as *mut u32, (((16781327 as i32)) as u32));
    } else {
        core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).opcode)) as *mut u32, (((16781328 as i32)) as u32));
    }
    ((prm_lpr_request).payload_header).payload_address_lsw = (0 as u32);
    ((prm_lpr_request).payload_header).payload_address_msw = (0 as u32);
    ((prm_lpr_request).payload_header).mem_map_handle = (0 as u32);
    ((prm_lpr_request).payload_header).payload_size = (((20 as u64)) as u32);
    ((prm_lpr_request).module_payload_0).module_instance_id = (((2 as i32)) as u32);
    ((prm_lpr_request).module_payload_0).error_code = (0 as u32);
    ((prm_lpr_request).module_payload_0).param_id = (((134224494 as i32)) as u32);
    ((prm_lpr_request).module_payload_0).param_size = (((4 as u64)) as u32);
    (prm_lpr_request).lpr_state = (((1 as i32)) as u32);
    memcpy((((((&raw mut (*(pkt)).payload)) as *mut [u8; 0])) as *mut core::ffi::c_void), (((((&raw mut (prm_lpr_request))) as *mut prm_cpu_lpr_request_t)) as *const core::ffi::c_void), (36u64));
    ret = prm_gpr_send_pkt(pkt, (((&raw mut (g_prm).wait)) as *mut wait_queue_head));
    kfree(((pkt) as *const core::ffi::c_void));
    return ret;
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _audio_prm_set_lpass_hw_core_req(mut hw_core_id: u32, mut enable: u8) -> i32 {
    let mut pkt: *mut gpr_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_pkt);
    let mut prm_rsc_request: prm_cmd_request_hw_core_t = core::mem::zeroed::<prm_cmd_request_hw_core_t>();
    let mut ret: i32 = (0 as i32);
    let mut size: u32 = (((60 as u64)) as u32);
    pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gpr_pkt);
    if (!(!(pkt).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).header)) as *mut u32, (((((96 as u64)) | (((((((size) << (((8 as i32)) as u32))) & ((4294967040 as u32)))) as u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_port)) as *mut u32, (((7 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_port)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_domain_id)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_domain_id)) as *mut u8, (((3 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).token)) as *mut u32, (0 as u32));
    if (enable) != 0 {
        core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).opcode)) as *mut u32, (((16781327 as i32)) as u32));
    } else {
        core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).opcode)) as *mut u32, (((16781328 as i32)) as u32));
    }
    ((prm_rsc_request).payload_header).payload_address_lsw = (0 as u32);
    ((prm_rsc_request).payload_header).payload_address_msw = (0 as u32);
    ((prm_rsc_request).payload_header).mem_map_handle = (0 as u32);
    ((prm_rsc_request).payload_header).payload_size = (((20 as u64)) as u32);
    ((prm_rsc_request).module_payload_0).module_instance_id = (((2 as i32)) as u32);
    ((prm_rsc_request).module_payload_0).error_code = (0 as u32);
    ((prm_rsc_request).module_payload_0).param_id = (((134221874 as i32)) as u32);
    ((prm_rsc_request).module_payload_0).param_size = (((4 as u64)) as u32);
    (prm_rsc_request).hw_core_id = hw_core_id;
    memcpy((((((&raw mut (*(pkt)).payload)) as *mut [u8; 0])) as *mut core::ffi::c_void), (((((&raw mut (prm_rsc_request))) as *mut prm_cmd_request_hw_core_t)) as *const core::ffi::c_void), (36u64));
    ret = prm_gpr_send_pkt(pkt, (((&raw mut (g_prm).wait)) as *mut wait_queue_head));
    kfree(((pkt) as *const core::ffi::c_void));
    return ret;
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_prm_set_lpass_hw_core_req(mut cfg: *mut clk_cfg, mut hw_core_id: u32, mut enable: u8) -> i32 {
    if ((hw_core_id) == ((((1 as i32)) as u32))) {
        if ((g_prm).prm_sleep_api_supported) != 0 {
            return _audio_prm_set_lpass_cpu_lpr_req(enable);
        } else {
            return _audio_prm_set_lpass_hw_core_req(hw_core_id, enable);
        }
    }
    return _audio_prm_set_lpass_hw_core_req(hw_core_id, enable);
}

// source line 271
unsafe extern "C" fn audio_prm_set_lpass_clk_cfg_req(mut cfg: *mut clk_cfg) -> i32 {
    let mut pkt: *mut gpr_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_pkt);
    let mut prm_rsc_request: prm_cmd_request_rsc_t = core::mem::zeroed::<prm_cmd_request_rsc_t>();
    let mut ret: i32 = (0 as i32);
    let mut size: u32 = (((76 as u64)) as u32);
    pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gpr_pkt);
    if (!(!(pkt).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).header)) as *mut u32, (((((96 as u64)) | (((((((size) << (((8 as i32)) as u32))) & ((4294967040 as u32)))) as u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_port)) as *mut u32, (((7 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_port)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_domain_id)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_domain_id)) as *mut u8, (((3 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).token)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).opcode)) as *mut u32, (((16781327 as i32)) as u32));
    ((prm_rsc_request).payload_header).payload_address_lsw = (0 as u32);
    ((prm_rsc_request).payload_header).payload_address_msw = (0 as u32);
    ((prm_rsc_request).payload_header).mem_map_handle = (0 as u32);
    ((prm_rsc_request).payload_header).payload_size = (((36 as u64)) as u32);
    ((prm_rsc_request).module_payload_0).module_instance_id = (((2 as i32)) as u32);
    ((prm_rsc_request).module_payload_0).error_code = (0 as u32);
    ((prm_rsc_request).module_payload_0).param_id = (((134221868 as i32)) as u32);
    ((prm_rsc_request).module_payload_0).param_size = (((20 as u64)) as u32);
    ((prm_rsc_request).num_clk_id_t).num_clock_id = (((1 as i32)) as u32);
    ((*((((&raw mut (prm_rsc_request).clock_ids_t)) as *mut audio_hw_clk_cfg_t)).wrapping_offset(((0 as i32)) as isize))).clock_id = (*(cfg)).clk_id;
    ((*((((&raw mut (prm_rsc_request).clock_ids_t)) as *mut audio_hw_clk_cfg_t)).wrapping_offset(((0 as i32)) as isize))).clock_freq = (*(cfg)).clk_freq_in_hz;
    ((*((((&raw mut (prm_rsc_request).clock_ids_t)) as *mut audio_hw_clk_cfg_t)).wrapping_offset(((0 as i32)) as isize))).clock_attri = (*(cfg)).clk_attri;
    if ((((g_prm).lpi_pcm_logging_enable) != 0) && ((((((((((*(cfg)).clk_id) == ((((780 as i32)) as u32)))) || ((((*(cfg)).clk_id) == ((((788 as i32)) as u32)))))) || ((((*(cfg)).clk_id) == ((((790 as i32)) as u32)))))) || ((((*(cfg)).clk_id) == ((((786 as i32)) as u32))))))) {
        ((*((((&raw mut (prm_rsc_request).clock_ids_t)) as *mut audio_hw_clk_cfg_t)).wrapping_offset(((0 as i32)) as isize))).clock_root = (((2 as i32)) as u32);
    } else {
        ((*((((&raw mut (prm_rsc_request).clock_ids_t)) as *mut audio_hw_clk_cfg_t)).wrapping_offset(((0 as i32)) as isize))).clock_root = (*(cfg)).clk_root;
    }
    memcpy((((((&raw mut (*(pkt)).payload)) as *mut [u8; 0])) as *mut core::ffi::c_void), (((((&raw mut (prm_rsc_request))) as *mut prm_cmd_request_rsc_t)) as *const core::ffi::c_void), (52u64));
    ret = prm_gpr_send_pkt(pkt, (((&raw mut (g_prm).wait)) as *mut wait_queue_head));
    kfree(((pkt) as *const core::ffi::c_void));
    return ret;
}

// source line 334
unsafe extern "C" fn audio_prm_set_lpass_clk_cfg_rel(mut cfg: *mut clk_cfg) -> i32 {
    let mut pkt: *mut gpr_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_pkt);
    let mut prm_rsc_release: prm_cmd_release_rsc_t = core::mem::zeroed::<prm_cmd_release_rsc_t>();
    let mut ret: i32 = (0 as i32);
    let mut size: u32 = (((64 as u64)) as u32);
    pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gpr_pkt);
    if (!(!(pkt).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).header)) as *mut u32, (((((96 as u64)) | (((((((size) << (((8 as i32)) as u32))) & ((4294967040 as u32)))) as u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_port)) as *mut u32, (((7 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_port)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_domain_id)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_domain_id)) as *mut u8, (((3 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).token)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).opcode)) as *mut u32, (((16781328 as i32)) as u32));
    ((prm_rsc_release).payload_header).payload_address_lsw = (0 as u32);
    ((prm_rsc_release).payload_header).payload_address_msw = (0 as u32);
    ((prm_rsc_release).payload_header).mem_map_handle = (0 as u32);
    ((prm_rsc_release).payload_header).payload_size = (((24 as u64)) as u32);
    ((prm_rsc_release).module_payload_0).module_instance_id = (((2 as i32)) as u32);
    ((prm_rsc_release).module_payload_0).error_code = (0 as u32);
    ((prm_rsc_release).module_payload_0).param_id = (((134221868 as i32)) as u32);
    ((prm_rsc_release).module_payload_0).param_size = (((8 as u64)) as u32);
    ((prm_rsc_release).num_clk_id_t).num_clock_id = (((1 as i32)) as u32);
    ((*((((&raw mut (prm_rsc_release).clock_ids_t)) as *mut audio_hw_clk_rel_cfg_t)).wrapping_offset(((0 as i32)) as isize))).clock_id = (*(cfg)).clk_id;
    memcpy((((((&raw mut (*(pkt)).payload)) as *mut [u8; 0])) as *mut core::ffi::c_void), (((((&raw mut (prm_rsc_release))) as *mut prm_cmd_release_rsc_t)) as *const core::ffi::c_void), (40u64));
    ret = prm_gpr_send_pkt(pkt, (((&raw mut (g_prm).wait)) as *mut wait_queue_head));
    kfree(((pkt) as *const core::ffi::c_void));
    return ret;
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_prm_set_cdc_earpa_duty_cycling_req(mut earpa_config: *mut prm_earpa_hw_intf_config, mut enable: u32) -> i32 {
    let mut pkt: *mut gpr_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_pkt);
    let mut prm_rsc_request_reg_info: prm_cmd_request_cdc_duty_cycling_t = core::mem::zeroed::<prm_cmd_request_cdc_duty_cycling_t>();
    let mut ret: i32 = (0 as i32);
    let mut size: u32 = (((124 as u64)) as u32);
    pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gpr_pkt);
    if (!(!(pkt).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).header)) as *mut u32, (((((96 as u64)) | (((((((size) << (((8 as i32)) as u32))) & ((4294967040 as u32)))) as u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_port)) as *mut u32, (((7 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_port)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).dst_domain_id)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).src_domain_id)) as *mut u8, (((3 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).token)) as *mut u32, (0 as u32));
    if (enable) != 0 {
        core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).opcode)) as *mut u32, (((16781327 as i32)) as u32));
    } else {
        core::ptr::write_unaligned(((&raw mut ((*(pkt)).hdr).opcode)) as *mut u32, (((16781328 as i32)) as u32));
    }
    memset((((((&raw mut (prm_rsc_request_reg_info))) as *mut prm_cmd_request_cdc_duty_cycling_t)) as *mut core::ffi::c_void), (0 as i32), (100u64));
    ((prm_rsc_request_reg_info).payload_header).payload_address_lsw = (0 as u32);
    ((prm_rsc_request_reg_info).payload_header).payload_address_msw = (0 as u32);
    ((prm_rsc_request_reg_info).payload_header).mem_map_handle = (0 as u32);
    ((prm_rsc_request_reg_info).payload_header).payload_size = (((84 as u64)) as u32);
    ((prm_rsc_request_reg_info).module_payload_0).module_instance_id = (((2 as i32)) as u32);
    ((prm_rsc_request_reg_info).module_payload_0).error_code = (0 as u32);
    ((prm_rsc_request_reg_info).module_payload_0).param_id = (((134222619 as i32)) as u32);
    ((prm_rsc_request_reg_info).module_payload_0).param_size = (((68 as u64)) as u32);
    ((prm_rsc_request_reg_info).hw_codec_reg_info_t).num_reg_info_t = (((2 as i32)) as u32);
    ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_reg_id = (((1 as i32)) as u32);
    ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_reg_addr_msw = (0 as u32);
    ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_reg_addr_lsw = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(earpa_config)).ear_pa_hw_reg_cfg)) as *mut lpass_swr_ear_pa_reg_cfg_t)).lpass_cdc_rx0_rx_path_ctl_phy_addr)) as *const u32);
    ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((0 as i32)) as isize))).num_ops = (((2 as i32)) as u32);
    ((*((((&raw mut ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_op)) as *mut audio_hw_codec_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_op_id = (((1 as i32)) as u32);
    ((*((((&raw mut ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_op)) as *mut audio_hw_codec_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_op_value = (((52 as i32)) as u32);
    ((*((((&raw mut ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_op)) as *mut audio_hw_codec_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_op_id = (((2 as i32)) as u32);
    ((*((((&raw mut ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_op)) as *mut audio_hw_codec_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_op_value = (((36 as i32)) as u32);
    ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_reg_id = (((2 as i32)) as u32);
    ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_reg_addr_msw = (0 as u32);
    ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_reg_addr_lsw = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(earpa_config)).ear_pa_hw_reg_cfg)) as *mut lpass_swr_ear_pa_reg_cfg_t)).lpass_wr_fifo_reg_phy_addr)) as *const u32);
    ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((1 as i32)) as isize))).num_ops = (((2 as i32)) as u32);
    ((*((((&raw mut ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_op)) as *mut audio_hw_codec_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_op_id = (((3 as i32)) as u32);
    ((*((((&raw mut ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_op)) as *mut audio_hw_codec_op_info_t)).wrapping_offset(((0 as i32)) as isize))).hw_codec_op_value = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(earpa_config)).ear_pa_pkd_cfg)) as *mut lpass_swr_ear_pa_dep_cfg_t)).ear_pa_enable_pkd_reg_addr)) as *const u32);
    ((*((((&raw mut ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_op)) as *mut audio_hw_codec_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_op_id = (((4 as i32)) as u32);
    ((*((((&raw mut ((*((((&raw mut ((prm_rsc_request_reg_info).hw_codec_reg_info_t).hw_codec_reg)) as *mut audio_hw_codec_reg_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_op)) as *mut audio_hw_codec_op_info_t)).wrapping_offset(((1 as i32)) as isize))).hw_codec_op_value = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(earpa_config)).ear_pa_pkd_cfg)) as *mut lpass_swr_ear_pa_dep_cfg_t)).ear_pa_disable_pkd_reg_addr)) as *const u32);
    memcpy((((((&raw mut (*(pkt)).payload)) as *mut [u8; 0])) as *mut core::ffi::c_void), (((((&raw mut (prm_rsc_request_reg_info))) as *mut prm_cmd_request_cdc_duty_cycling_t)) as *const core::ffi::c_void), (100u64));
    ret = prm_gpr_send_pkt(pkt, (((&raw mut (g_prm).wait)) as *mut wait_queue_head));
    kfree(((pkt) as *const core::ffi::c_void));
    return ret;
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_prm_set_vote_against_sleep(mut enable: u8) -> i32 {
    if ((g_prm).prm_sleep_api_supported) != 0 {
        return _audio_prm_set_lpass_cpu_lpr_req(enable);
    } else {
        return _audio_prm_set_lpass_hw_core_req((((1 as i32)) as u32), enable);
    }
    0 as i32
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_prm_set_lpass_clk_cfg(mut clk: *mut clk_cfg, mut enable: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (enable) != 0 {
        ret = audio_prm_set_lpass_clk_cfg_req(clk);
    } else {
        ret = audio_prm_set_lpass_clk_cfg_rel(clk);
    }
    return ret;
}

// source line 495
unsafe extern "C" fn audio_prm_service_cb(mut this: *mut notifier_block, mut opcode: u64, mut data: *mut core::ffi::c_void) -> i32 {
    { {
}
_printk(((b"\x016%s: Service opcode 0x%lx\n\0".as_ptr()) as *const u8), ((b"audio_prm_service_cb\0".as_ptr()) as *const u8), opcode) };
    match ((opcode) as i128) {
        0 => '__kf_sw_1: {
            mutex_lock((((&raw mut (g_prm).lock)) as *mut mutex));
            (0 as i32);
            is_apm_ready_check_done = ((0 as i32)) != 0;
            (g_prm).is_adsp_up = ((0 as i32)) != 0;
            mutex_unlock((((&raw mut (g_prm).lock)) as *mut mutex));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            mutex_lock((((&raw mut (g_prm).lock)) as *mut mutex));
            (g_prm).is_adsp_up = ((1 as i32)) != 0;
            mutex_unlock((((&raw mut (g_prm).lock)) as *mut mutex));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (1 as i32);
}

// source line 524
unsafe extern "C" fn audio_prm_probe(mut adev: *mut gpr_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(audio_notifier_probe_status())) {
        { {
}
_printk(((b"\x013%s: Audio notify probe not completed, defer audio prm probe\n\0".as_ptr()) as *const u8), ((b"audio_prm_probe\0".as_ptr()) as *const u8)) };
        return ((517 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((((*(adev)).dev).of_node) as *const device_node), ((b"qcom,sleep-api-supported\0".as_ptr()) as *const u8), (((&raw mut (g_prm).prm_sleep_api_supported)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        (0 as i32);
    }
    ret = audio_notifier_register(((b"audio_prm\0".as_ptr()) as *mut u8), (0 as i32), (((&raw mut (service_nb))) as *mut notifier_block));
    if ((ret) < ((0 as i32))) {
        if ((ret) != (((517 as i32)).wrapping_neg())) {
            { {
}
_printk(((b"\x013%s: Audio notifier register failed ret = %d\n\0".as_ptr()) as *const u8), ((b"audio_prm_probe\0".as_ptr()) as *const u8), ret) };
        }
        return ret;
    }
    dev_set_drvdata((((&raw mut (*(adev)).dev)) as *mut device), (((((&raw mut (g_prm))) as *mut audio_prm)) as *mut core::ffi::c_void));
    (g_prm).adev = adev;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (g_prm).wait)) as *mut wait_queue_head), ((b"&g_prm.wait\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (g_prm).is_adsp_up = ((1 as i32)) != 0;
    { {
}
_printk(((b"\x013%s: prm probe success, Sleep API supported :%d\n\0".as_ptr()) as *const u8), ((b"audio_prm_probe\0".as_ptr()) as *const u8), (g_prm).prm_sleep_api_supported) };
    return ret;
}

// source line 559
unsafe extern "C" fn audio_prm_remove(mut adev: *mut gpr_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    audio_notifier_deregister(((b"audio_prm\0".as_ptr()) as *mut u8));
    mutex_lock((((&raw mut (g_prm).lock)) as *mut mutex));
    (g_prm).is_adsp_up = ((0 as i32)) != 0;
    (g_prm).adev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpr_device);
    mutex_unlock((((&raw mut (g_prm).lock)) as *mut mutex));
    return ret;
}

// source line 587
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn audio_prm_module_init() -> i32 {
    let mut ret: i32 = __gpr_driver_register((((&raw mut (qcom_audio_prm_driver))) as *mut gpr_driver), (((&raw mut (__this_module))) as *mut module));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: gpr driver register failed = %d\n\0".as_ptr()) as *const u8), ((b"audio_prm_module_init\0".as_ptr()) as *const u8), ret) };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (g_prm).lock)) as *mut mutex), ((b"&g_prm.lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return ret;
}

// source line 600
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn audio_prm_module_exit() {
    mutex_destroy((((&raw mut (g_prm).lock)) as *mut mutex));
    gpr_driver_unregister((((&raw mut (qcom_audio_prm_driver))) as *mut gpr_driver));
}

