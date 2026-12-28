// ===========================================================================
// LAYER 1: Module Core Logic — audio_ext_clk_up
// Source: qcom/opensource/audio-kernel/asoc/codecs/audio-ext-clk-up.c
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
    pub static audio_ext_clk_ops: clk_ops = unsafe { { let mut __init: clk_ops = core::mem::zeroed();
__init.prepare = Some(audio_ext_clk_prepare);
__init.unprepare = Some(audio_ext_clk_unprepare);
__init.get_parent = Some(audio_ext_clk_get_parent);
__init } };
    pub static lpass_hw_vote_ops: clk_ops = unsafe { { let mut __init: clk_ops = core::mem::zeroed();
__init.prepare = Some(lpass_hw_vote_prepare);
__init.unprepare = Some(lpass_hw_vote_unprepare);
__init } };
    pub static mut audio_ext_pmi_div_clk: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"qpnp_clkdiv_1\0".as_ptr()) as *const u8);
__init[1] = ((b"pms405_div_clk1\0".as_ptr()) as *const u8);
__init[2] = ((b"pm6150_div_clk1\0".as_ptr()) as *const u8);
__init[3] = ((b"pm6125_div_clk1\0".as_ptr()) as *const u8);
__init } };
    pub static audio_ext_clk_dummy_ops: clk_ops = unsafe { { let mut __init: clk_ops = core::mem::zeroed();
__init.prepare = Some(audio_ext_clk_dummy_prepare);
__init.unprepare = Some(audio_ext_clk_dummy_unprepare);
__init } };
    pub static mut __kforge_cl_0: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_ext_pmi_clk\0".as_ptr()) as *const u8);
__init.parent_names = (((&raw mut (audio_ext_pmi_div_clk))) as *const *const u8);
__init.num_parents = (((4 as u64)) as u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_1: [*const u8; 1] = unsafe { { let mut __init: [*const u8; 1] = core::mem::zeroed();
__init[0] = ((b"ln_bb_clk2\0".as_ptr()) as *const u8);
__init } };
    pub static mut __kforge_cl_2: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_ext_pmi_lnbb_clk\0".as_ptr()) as *const u8);
__init.parent_names = (((((&raw mut (__kforge_cl_1))) as *mut *const u8)) as *const *const u8);
__init.num_parents = (((1 as i32)) as u8);
__init.ops = (((&raw const (audio_ext_clk_dummy_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_3: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_4: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk2\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_5: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk3\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_6: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk4\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_7: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk5\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_8: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk6\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_9: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk7\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_10: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"lpass_hw_vote_clk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (lpass_hw_vote_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_11: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk8\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_12: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"lpass_audio_hw_vote_clk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (lpass_hw_vote_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_13: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk9\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_14: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk10\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_15: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk11\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_16: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk12\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_17: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk13\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_18: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk14\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_19: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk15\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_20: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_lpass_mclk16\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut __kforge_cl_21: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"audio_external_pll_clk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (audio_ext_clk_ops))) as *const clk_ops);
__init } };
    pub static mut audio_clk_array: [audio_ext_clk; 21] = unsafe { { let mut __init: [audio_ext_clk; 21] = core::mem::zeroed();
__init[0].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[0].fact.mult = (((1 as i32)) as u32);
__init[0].fact.div = (((1 as i32)) as u32);
__init[0].fact.hw.init = (((((&raw mut (__kforge_cl_0))) as *mut clk_init_data)) as *const clk_init_data);
__init[1].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[1].fact.mult = (((1 as i32)) as u32);
__init[1].fact.div = (((1 as i32)) as u32);
__init[1].fact.hw.init = (((((&raw mut (__kforge_cl_2))) as *mut clk_init_data)) as *const clk_init_data);
__init[2].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[2].fact.mult = (((1 as i32)) as u32);
__init[2].fact.div = (((1 as i32)) as u32);
__init[2].fact.hw.init = (((((&raw mut (__kforge_cl_3))) as *mut clk_init_data)) as *const clk_init_data);
__init[3].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[3].fact.mult = (((1 as i32)) as u32);
__init[3].fact.div = (((1 as i32)) as u32);
__init[3].fact.hw.init = (((((&raw mut (__kforge_cl_4))) as *mut clk_init_data)) as *const clk_init_data);
__init[4].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[4].fact.mult = (((1 as i32)) as u32);
__init[4].fact.div = (((1 as i32)) as u32);
__init[4].fact.hw.init = (((((&raw mut (__kforge_cl_5))) as *mut clk_init_data)) as *const clk_init_data);
__init[5].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[5].fact.mult = (((1 as i32)) as u32);
__init[5].fact.div = (((1 as i32)) as u32);
__init[5].fact.hw.init = (((((&raw mut (__kforge_cl_6))) as *mut clk_init_data)) as *const clk_init_data);
__init[6].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[6].fact.mult = (((1 as i32)) as u32);
__init[6].fact.div = (((1 as i32)) as u32);
__init[6].fact.hw.init = (((((&raw mut (__kforge_cl_7))) as *mut clk_init_data)) as *const clk_init_data);
__init[7].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[7].fact.mult = (((1 as i32)) as u32);
__init[7].fact.div = (((1 as i32)) as u32);
__init[7].fact.hw.init = (((((&raw mut (__kforge_cl_8))) as *mut clk_init_data)) as *const clk_init_data);
__init[8].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[8].fact.mult = (((1 as i32)) as u32);
__init[8].fact.div = (((1 as i32)) as u32);
__init[8].fact.hw.init = (((((&raw mut (__kforge_cl_9))) as *mut clk_init_data)) as *const clk_init_data);
__init[9].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[9].fact.hw.init = (((((&raw mut (__kforge_cl_10))) as *mut clk_init_data)) as *const clk_init_data);
__init[10].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[10].fact.mult = (((1 as i32)) as u32);
__init[10].fact.div = (((1 as i32)) as u32);
__init[10].fact.hw.init = (((((&raw mut (__kforge_cl_11))) as *mut clk_init_data)) as *const clk_init_data);
__init[11].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[11].fact.hw.init = (((((&raw mut (__kforge_cl_12))) as *mut clk_init_data)) as *const clk_init_data);
__init[12].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[12].fact.mult = (((1 as i32)) as u32);
__init[12].fact.div = (((1 as i32)) as u32);
__init[12].fact.hw.init = (((((&raw mut (__kforge_cl_13))) as *mut clk_init_data)) as *const clk_init_data);
__init[13].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[13].fact.mult = (((1 as i32)) as u32);
__init[13].fact.div = (((1 as i32)) as u32);
__init[13].fact.hw.init = (((((&raw mut (__kforge_cl_14))) as *mut clk_init_data)) as *const clk_init_data);
__init[14].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[14].fact.mult = (((1 as i32)) as u32);
__init[14].fact.div = (((1 as i32)) as u32);
__init[14].fact.hw.init = (((((&raw mut (__kforge_cl_15))) as *mut clk_init_data)) as *const clk_init_data);
__init[15].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[15].fact.mult = (((1 as i32)) as u32);
__init[15].fact.div = (((1 as i32)) as u32);
__init[15].fact.hw.init = (((((&raw mut (__kforge_cl_16))) as *mut clk_init_data)) as *const clk_init_data);
__init[16].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[16].fact.mult = (((1 as i32)) as u32);
__init[16].fact.div = (((1 as i32)) as u32);
__init[16].fact.hw.init = (((((&raw mut (__kforge_cl_17))) as *mut clk_init_data)) as *const clk_init_data);
__init[17].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[17].fact.mult = (((1 as i32)) as u32);
__init[17].fact.div = (((1 as i32)) as u32);
__init[17].fact.hw.init = (((((&raw mut (__kforge_cl_18))) as *mut clk_init_data)) as *const clk_init_data);
__init[18].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[18].fact.mult = (((1 as i32)) as u32);
__init[18].fact.div = (((1 as i32)) as u32);
__init[18].fact.hw.init = (((((&raw mut (__kforge_cl_19))) as *mut clk_init_data)) as *const clk_init_data);
__init[19].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[19].fact.mult = (((1 as i32)) as u32);
__init[19].fact.div = (((1 as i32)) as u32);
__init[19].fact.hw.init = (((((&raw mut (__kforge_cl_20))) as *mut clk_init_data)) as *const clk_init_data);
__init[20].pnctrl_info.pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init[20].fact.mult = (((1 as i32)) as u32);
__init[20].fact.div = (((1 as i32)) as u32);
__init[20].fact.hw.init = (((((&raw mut (__kforge_cl_21))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static audio_ref_clk_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 114u8;
__init[0].compatible[12] = 101u8;
__init[0].compatible[13] = 102u8;
__init[0].compatible[14] = 45u8;
__init[0].compatible[15] = 99u8;
__init[0].compatible[16] = 108u8;
__init[0].compatible[17] = 107u8;
__init } };
    pub static mut audio_ref_clk_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"audio-ref-clk\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (audio_ref_clk_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(audio_ref_clk_probe);
__init.remove = Some(audio_ref_clk_remove);
__init } };
}
use __globals::audio_ext_clk_ops;
use __globals::lpass_hw_vote_ops;
use __globals::audio_ext_pmi_div_clk;
use __globals::audio_ext_clk_dummy_ops;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::__kforge_cl_4;
use __globals::__kforge_cl_5;
use __globals::__kforge_cl_6;
use __globals::__kforge_cl_7;
use __globals::__kforge_cl_8;
use __globals::__kforge_cl_9;
use __globals::__kforge_cl_10;
use __globals::__kforge_cl_11;
use __globals::__kforge_cl_12;
use __globals::__kforge_cl_13;
use __globals::__kforge_cl_14;
use __globals::__kforge_cl_15;
use __globals::__kforge_cl_16;
use __globals::__kforge_cl_17;
use __globals::__kforge_cl_18;
use __globals::__kforge_cl_19;
use __globals::__kforge_cl_20;
use __globals::__kforge_cl_21;
use __globals::audio_clk_array;
use __globals::audio_ref_clk_match;
use __globals::audio_ref_clk_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_wcd9xxx_dlkm__of__audio_ref_clk_match\n.set __mod_device_table__kmod_wcd9xxx_dlkm__of__audio_ref_clk_match, audio_ref_clk_match\n.type __mod_device_table__kmod_wcd9xxx_dlkm__of__audio_ref_clk_match, %object\n.size __mod_device_table__kmod_wcd9xxx_dlkm__of__audio_ref_clk_match, 400");

// source line 74
#[inline(always)]
unsafe extern "C" fn to_audio_clk(mut hw: *mut clk_hw) -> *mut audio_ext_clk_priv {
    return { {
}
(((((((hw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut audio_ext_clk_priv) };
}

// source line 79
unsafe extern "C" fn audio_ext_clk_prepare(mut hw: *mut clk_hw) -> i32 {
    let mut clk_priv: *mut audio_ext_clk_priv = to_audio_clk(hw);
    let mut pnctrl_info: *mut pinctrl_info = (((&raw mut ((*(clk_priv)).audio_clk).pnctrl_info)) as *mut pinctrl_info);
    let mut ret: i32 = 0 as i32;
    static mut rtl: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    if (((((((*(clk_priv)).clk_src) >= ((2 as i32)))) && ((((*(clk_priv)).clk_src) < ((20 as i32)))))) && ((!(((*(clk_priv)).enable) != 0)))) {
        (0 as i32);
        ret = audio_prm_set_lpass_clk_cfg((((&raw mut (*(clk_priv)).prm_clk_cfg)) as *mut clk_cfg), (((1 as i32)) as u8));
        if ((ret) < ((0 as i32))) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"audio_ext_clk_prepare\0".as_ptr()) as *const u8))) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_ext_clk_prepare\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s prm set lpass clk failed\n\0".as_ptr()) as *const u8), ((b"audio_ext_clk_prepare\0".as_ptr()) as *const u8)) };
}
 };
            }
            return ret;
        }
        (*(clk_priv)).enable = (((1 as i32)) as u32);
    }
    if !((*(pnctrl_info)).pinctrl).is_null() {
        ret = pinctrl_select_state((*(pnctrl_info)).pinctrl, (*(pnctrl_info)).active);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: active state select failed with %d\n\0".as_ptr()) as *const u8), ((b"audio_ext_clk_prepare\0".as_ptr()) as *const u8), ret) };
            return ((5 as i32)).wrapping_neg();
        }
    }
    if !((*(pnctrl_info)).base).is_null() {
        iowrite32((((1 as i32)) as u32), (((*(pnctrl_info)).base) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 119
unsafe extern "C" fn audio_ext_clk_unprepare(mut hw: *mut clk_hw) {
    let mut clk_priv: *mut audio_ext_clk_priv = to_audio_clk(hw);
    let mut pnctrl_info: *mut pinctrl_info = (((&raw mut ((*(clk_priv)).audio_clk).pnctrl_info)) as *mut pinctrl_info);
    let mut ret: i32 = 0 as i32;
    static mut rtl: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    if !((*(pnctrl_info)).pinctrl).is_null() {
        ret = pinctrl_select_state((*(pnctrl_info)).pinctrl, (*(pnctrl_info)).sleep);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: active state select failed with %d\n\0".as_ptr()) as *const u8), ((b"audio_ext_clk_unprepare\0".as_ptr()) as *const u8), ret) };
            return;
        }
    }
    if (((((*(clk_priv)).clk_src) >= ((2 as i32)))) && ((((*(clk_priv)).clk_src) < ((20 as i32))))) {
        (*(clk_priv)).enable = (0 as u32);
        (0 as i32);
        ret = audio_prm_set_lpass_clk_cfg((((&raw mut (*(clk_priv)).prm_clk_cfg)) as *mut clk_cfg), (0 as u8));
        if ((ret) < ((0 as i32))) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"audio_ext_clk_unprepare\0".as_ptr()) as *const u8))) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_ext_clk_unprepare\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: unset lpass clk cfg failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"audio_ext_clk_unprepare\0".as_ptr()) as *const u8), ret) };
}
 };
            }
        }
    }
    if !((*(pnctrl_info)).base).is_null() {
        iowrite32((0 as u32), (((*(pnctrl_info)).base) as *mut core::ffi::c_void));
    }
}

// source line 158
unsafe extern "C" fn audio_ext_clk_get_parent(mut hw: *mut clk_hw) -> u8 {
    let mut clk_priv: *mut audio_ext_clk_priv = to_audio_clk(hw);
    let mut num_parents: i32 = ((clk_hw_get_num_parents(((hw) as *const clk_hw))) as i32);
    let mut parent_names: *const *const u8 = (*((*(hw)).init)).parent_names;
    let mut i: u8 = (0 as u8);
    let mut ret: u8 = (((((((*((*(hw)).init)).num_parents) as i32)).wrapping_add((1 as i32)))) as u8);
    if (((((*(clk_priv)).clk_src) == ((0 as i32)))) && (!((*(clk_priv)).clk_name).is_null())) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (num_parents))) { break '__kf_loop_1; }
                if (!((strcmp((*(parent_names).wrapping_offset((i) as isize)), (*(clk_priv)).clk_name)) != 0)) {
                    ret = i;
                }
            }
        }
        (0 as i32);
        return ret;
    } else {
        return (0 as u8);
    }
    0 as u8
}

// source line 176
unsafe extern "C" fn lpass_hw_vote_prepare(mut hw: *mut clk_hw) -> i32 {
    let mut clk_priv: *mut audio_ext_clk_priv = to_audio_clk(hw);
    let mut ret: i32 = 0 as i32;
    static mut rtl: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    if (((*(clk_priv)).clk_src) == ((9 as i32))) {
        (0 as i32);
        ret = audio_prm_set_lpass_hw_core_req((((&raw mut (*(clk_priv)).prm_clk_cfg)) as *mut clk_cfg), (((1 as i32)) as u32), (((1 as i32)) as u8));
        if ((ret) < ((0 as i32))) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"lpass_hw_vote_prepare\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_printk(((b"\x013%s lpass core hw vote failed %d\n\0".as_ptr()) as *const u8), ((b"lpass_hw_vote_prepare\0".as_ptr()) as *const u8), ret) };
            }
            return ret;
        }
    }
    if (((*(clk_priv)).clk_src) == ((11 as i32))) {
        (0 as i32);
        ret = audio_prm_set_lpass_hw_core_req((((&raw mut (*(clk_priv)).prm_clk_cfg)) as *mut clk_cfg), (((2 as i32)) as u32), (((1 as i32)) as u8));
        if ((ret) < ((0 as i32))) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"lpass_hw_vote_prepare\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_printk(((b"\x013%s lpass audio hw vote failed %d\n\0".as_ptr()) as *const u8), ((b"lpass_hw_vote_prepare\0".as_ptr()) as *const u8), ret) };
            }
            return ret;
        }
    }
    return (0 as i32);
}

// source line 219
unsafe extern "C" fn lpass_hw_vote_unprepare(mut hw: *mut clk_hw) {
    let mut clk_priv: *mut audio_ext_clk_priv = to_audio_clk(hw);
    let mut ret: i32 = (0 as i32);
    if (((*(clk_priv)).clk_src) == ((9 as i32))) {
        (0 as i32);
        ret = audio_prm_set_lpass_hw_core_req((((&raw mut (*(clk_priv)).prm_clk_cfg)) as *mut clk_cfg), (((1 as i32)) as u32), (0 as u8));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s lpass core hw vote failed %d\n\0".as_ptr()) as *const u8), ((b"lpass_hw_vote_unprepare\0".as_ptr()) as *const u8), ret) };
        }
    }
    if (((*(clk_priv)).clk_src) == ((11 as i32))) {
        (0 as i32);
        ret = audio_prm_set_lpass_hw_core_req((((&raw mut (*(clk_priv)).prm_clk_cfg)) as *mut clk_cfg), (((2 as i32)) as u32), (0 as u8));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s lpass audio hw unvote failed %d\n\0".as_ptr()) as *const u8), ((b"lpass_hw_vote_unprepare\0".as_ptr()) as *const u8), ret) };
        }
    }
}

// source line 274
unsafe extern "C" fn audio_ext_clk_dummy_prepare(mut hw: *mut clk_hw) -> i32 {
    return (0 as i32);
}

// source line 279
unsafe extern "C" fn audio_ext_clk_dummy_unprepare(mut hw: *mut clk_hw) {
}

// source line 525
unsafe extern "C" fn audio_get_pinctrl(mut pdev: *mut platform_device) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut clk_priv: *mut audio_ext_clk_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_ext_clk_priv);
    let mut pnctrl_info: *mut pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_info);
    let mut pinctrl: *mut pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
    let mut ret: i32 = 0 as i32;
    let mut reg: u32 = 0 as u32;
    '__lbl_err: {
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        clk_priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut audio_ext_clk_priv);
        pnctrl_info = (((&raw mut ((*(clk_priv)).audio_clk).pnctrl_info)) as *mut pinctrl_info);
        if !((*(pnctrl_info)).pinctrl).is_null() {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: already requested before\n\0".as_ptr()) as *const u8), ((b"audio_get_pinctrl\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        pinctrl = devm_pinctrl_get(dev);
        if IS_ERR_OR_NULL(((pinctrl) as *const core::ffi::c_void)) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: Unable to get pinctrl handle\n\0".as_ptr()) as *const u8), ((b"audio_get_pinctrl\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(pnctrl_info)).pinctrl = pinctrl;
        (*(pnctrl_info)).sleep = pinctrl_lookup_state(pinctrl, ((b"sleep\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(pnctrl_info)).sleep) as *const core::ffi::c_void)) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: could not get sleep pinstate\n\0".as_ptr()) as *const u8), ((b"audio_get_pinctrl\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        (*(pnctrl_info)).active = pinctrl_lookup_state(pinctrl, ((b"active\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(pnctrl_info)).active) as *const core::ffi::c_void)) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: could not get active pinstate\n\0".as_ptr()) as *const u8), ((b"audio_get_pinctrl\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        ret = pinctrl_select_state((*(pnctrl_info)).pinctrl, (*(pnctrl_info)).sleep);
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: Disable TLMM pins failed with %d\n\0".as_ptr()) as *const u8), ((b"audio_get_pinctrl\0".as_ptr()) as *const u8), ret);
 };
            break '__lbl_err;
        }
        ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,mclk-clk-reg\0".as_ptr()) as *const u8), (((&raw mut (reg))) as *mut u32));
        if ((ret) < ((0 as i32))) {
            {  };
        } else {
            (*(pnctrl_info)).base = ((__ioremap_prot(((reg) as u64), (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init })) as *mut u8);
            if (((*(pnctrl_info)).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s ioremap failed\n\0".as_ptr()) as *const u8), ((b"audio_get_pinctrl\0".as_ptr()) as *const u8));
 };
                break '__lbl_err;
            }
        }
        return (0 as i32);
    } // label: err
    devm_pinctrl_put((*(pnctrl_info)).pinctrl);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 588
unsafe extern "C" fn audio_put_pinctrl(mut pdev: *mut platform_device) -> i32 {
    let mut clk_priv: *mut audio_ext_clk_priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut audio_ext_clk_priv);
    let mut pnctrl_info: *mut pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_info);
    pnctrl_info = (((&raw mut ((*(clk_priv)).audio_clk).pnctrl_info)) as *mut pinctrl_info);
    if ((!(pnctrl_info).is_null()) && (!((*(pnctrl_info)).pinctrl).is_null())) {
        devm_pinctrl_put((*(pnctrl_info)).pinctrl);
        (*(pnctrl_info)).pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
    }
    return (0 as i32);
}

// source line 602
unsafe extern "C" fn audio_get_clk_data(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut audio_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut clkhw: *mut clk_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_hw);
    let mut clk_data: *mut clk_onecell_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_onecell_data);
    let mut clk_priv: *mut audio_ext_clk_priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut audio_ext_clk_priv);
    clk_data = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (16u64), (3264 as u32))) as *mut clk_onecell_data);
    if (!(!(clk_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(clk_data)).clk_num = (((1 as i32)) as u32);
    (*(clk_data)).clks = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (8u64), (3264 as u32))) as *mut *mut clk);
    if (!(!((*(clk_data)).clks).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    clkhw = (((&raw mut (((*(clk_priv)).audio_clk).fact).hw)) as *mut clk_hw);
    audio_clk = devm_clk_register((((&raw mut (*(pdev)).dev)) as *mut device), clkhw);
    if __kforge_is_err(((audio_clk) as *const core::ffi::c_void)) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: clock register failed for clk_src = %d\\n\0".as_ptr()) as *const u8), ((b"audio_get_clk_data\0".as_ptr()) as *const u8), (*(clk_priv)).clk_src);
 };
        ret = ((__kforge_ptr_err(((audio_clk) as *const core::ffi::c_void))) as i32);
        return ret;
    }
    (*((*(clk_data)).clks).wrapping_offset(((0 as i32)) as isize)) = audio_clk;
    ret = of_clk_add_provider(((*(pdev)).dev).of_node, Some(of_clk_src_onecell_get), ((clk_data) as *mut core::ffi::c_void));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: clock add failed for clk_src = %d\n\0".as_ptr()) as *const u8), ((b"audio_get_clk_data\0".as_ptr()) as *const u8), (*(clk_priv)).clk_src);
 };
    }
    return ret;
}

// source line 641
unsafe extern "C" fn audio_ref_clk_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut clk_priv: *mut audio_ext_clk_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut audio_ext_clk_priv);
    let mut clk_freq: u32 = (0 as u32);
    let mut clk_id: u32 = (0 as u32);
    let mut clk_src: u32 = (0 as u32);
    let mut use_pinctrl: u32 = (0 as u32);
    clk_priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (128u64), (3264 as u32))) as *mut audio_ext_clk_priv);
    if (!(!(clk_priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,codec-ext-clk-src\0".as_ptr()) as *const u8), (((&raw mut (clk_src))) as *mut u32));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not get clk source, ret = %d\n\0".as_ptr()) as *const u8), ((b"audio_ref_clk_probe\0".as_ptr()) as *const u8), ret);
 };
        return ret;
    }
    if ((clk_src) >= ((((21 as i32)) as u32))) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Invalid clk source = %d\n\0".as_ptr()) as *const u8), ((b"audio_ref_clk_probe\0".as_ptr()) as *const u8), clk_src);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(clk_priv)).clk_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    (*(clk_priv)).clk_src = ((clk_src) as i32);
    memcpy((((((&raw mut (*(clk_priv)).audio_clk)) as *mut audio_ext_clk)) as *mut core::ffi::c_void), (((((((((&raw mut (audio_clk_array))) as *mut audio_ext_clk)).wrapping_offset((clk_src) as isize))) as *mut audio_ext_clk)) as *const core::ffi::c_void), (80u64));
    ((*(clk_priv)).prm_clk_cfg).clk_id = (((266 as i32)) as u32);
    ((*(clk_priv)).prm_clk_cfg).clk_freq_in_hz = (((9600000 as i32)) as u32);
    ((*(clk_priv)).prm_clk_cfg).clk_attri = (((1 as i32)) as u32);
    ((*(clk_priv)).prm_clk_cfg).clk_root = (0 as u32);
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,codec-lpass-ext-clk-freq\0".as_ptr()) as *const u8), (((&raw mut (clk_freq))) as *mut u32));
    if (!((ret) != 0)) {
        ((*(clk_priv)).prm_clk_cfg).clk_freq_in_hz = clk_freq;
    }
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,codec-lpass-clk-id\0".as_ptr()) as *const u8), (((&raw mut (clk_id))) as *mut u32));
    if (!((ret) != 0)) {
        ((*(clk_priv)).prm_clk_cfg).clk_id = clk_id;
        {  };
    }
    {  };
    platform_set_drvdata(pdev, ((clk_priv) as *mut core::ffi::c_void));
    ret = of_property_read_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"pmic-clock-names\0".as_ptr()) as *const u8), (((&raw mut (*(clk_priv)).clk_name)) as *mut *const u8));
    if (ret) != 0 {
        {  };
    }
    of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,use-pinctrl\0".as_ptr()) as *const u8), (((&raw mut (use_pinctrl))) as *mut u32));
    {  };
    if (use_pinctrl) != 0 {
        ret = audio_get_pinctrl(pdev);
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Parsing PMI pinctrl failed\n\0".as_ptr()) as *const u8), ((b"audio_ref_clk_probe\0".as_ptr()) as *const u8));
 };
            return ret;
        }
    }
    ret = audio_get_clk_data(pdev);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: clk_init is failed\n\0".as_ptr()) as *const u8), ((b"audio_ref_clk_probe\0".as_ptr()) as *const u8));
 };
        audio_put_pinctrl(pdev);
        return ret;
    }
    return (0 as i32);
}

// source line 738
unsafe extern "C" fn audio_ref_clk_remove(mut pdev: *mut platform_device) {
    audio_put_pinctrl(pdev);
}

// source line 761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_ref_clk_platform_init() -> i32 {
    return __platform_driver_register((((&raw mut (audio_ref_clk_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"wcd9xxx_dlkm\0".as_ptr()) as *const u8));
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_ref_clk_platform_exit() {
    platform_driver_unregister((((&raw mut (audio_ref_clk_driver))) as *mut platform_driver));
}

