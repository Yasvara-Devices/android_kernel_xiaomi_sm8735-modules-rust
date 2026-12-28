// ===========================================================================
// LAYER 1: Module Core Logic — wcd9xxx_soc_init
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd9xxx-soc-init.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".globl init_module\n.set init_module, wcd9xxx_soc_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, wcd9xxx_soc_exit");

// source line 9
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn wcd9xxx_soc_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = audio_ref_clk_platform_init();
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: init extclk fail: %d\n\0".as_ptr()) as *const u8), ((b"wcd9xxx_soc_init\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 21
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn wcd9xxx_soc_exit() {
    audio_ref_clk_platform_exit();
}

