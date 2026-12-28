// ===========================================================================
// LAYER 1: Module Core Logic — msm_stub
// Source: qcom/opensource/audio-kernel/asoc/codecs/msm_stub.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut msm_stub_dais: [snd_soc_dai_driver; 2] = unsafe { { let mut __init: [snd_soc_dai_driver; 2] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init[0].playback.stream_name = ((b"Playback\0".as_ptr()) as *const u8);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((8 as i32)) as u32);
__init[0].playback.rates = (2046 as u32);
__init[0].playback.formats = (4294968388 as u64);
__init[1].name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init[1].capture.stream_name = ((b"Record\0".as_ptr()) as *const u8);
__init[1].capture.channels_min = (((1 as i32)) as u32);
__init[1].capture.channels_max = (((8 as i32)) as u32);
__init[1].capture.rates = (2046 as u32);
__init[1].capture.formats = (4294968388 as u64);
__init } };
    pub static soc_msm_stub: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = ((b"msm-stub-codec\0".as_ptr()) as *const u8);
__init } };
    pub static msm_stub_codec_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 116u8;
__init[0].compatible[11] = 117u8;
__init[0].compatible[12] = 98u8;
__init[0].compatible[13] = 45u8;
__init[0].compatible[14] = 99u8;
__init[0].compatible[15] = 111u8;
__init[0].compatible[16] = 100u8;
__init[0].compatible[17] = 101u8;
__init[0].compatible[18] = 99u8;
__init } };
    pub static mut msm_stub_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"msm-stub-codec\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (msm_stub_codec_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(msm_stub_dev_probe);
__init.remove = Some(msm_stub_dev_remove);
__init } };
}
use __globals::msm_stub_dais;
use __globals::soc_msm_stub;
use __globals::msm_stub_codec_dt_match;
use __globals::msm_stub_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, msm_stub_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_stub_exit");

// source line 84
unsafe extern "C" fn msm_stub_dev_probe(mut pdev: *mut platform_device) -> i32 {
    {  };
    return snd_soc_register_component((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (soc_msm_stub))) as *const snd_soc_component_driver), (((&raw mut (msm_stub_dais))) as *mut snd_soc_dai_driver), (((2 as u64)) as i32));
}

// source line 92
unsafe extern "C" fn msm_stub_dev_remove(mut pdev: *mut platform_device) {
    snd_soc_unregister_component_by_driver((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
}

// source line 112
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_stub_init() -> i32 {
    return __platform_driver_register((((&raw mut (msm_stub_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"stub_dlkm\0".as_ptr()) as *const u8));
}

// source line 118
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_stub_exit() {
    platform_driver_unregister((((&raw mut (msm_stub_driver))) as *mut platform_driver));
}

