// ===========================================================================
// LAYER 1: Module Core Logic — wcd_mbhc_adc
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd-mbhc-adc.c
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
    pub static mut mbhc_fn: wcd_mbhc_fn = unsafe { { let mut __init: wcd_mbhc_fn = core::mem::zeroed();
__init.wcd_mbhc_hs_ins_irq = Some(wcd_mbhc_adc_hs_ins_irq);
__init.wcd_mbhc_hs_rem_irq = Some(wcd_mbhc_adc_hs_rem_irq);
__init.wcd_mbhc_detect_plug_type = Some(wcd_mbhc_adc_detect_plug_type);
__init.wcd_mbhc_detect_anc_plug_type = Some(wcd_mbhc_adc_detect_anc_plug_type);
__init.wcd_cancel_hs_detect_plug = Some(wcd_cancel_hs_detect_plug);
__init } };
}
use __globals::mbhc_fn;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_mbhc_adc_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_mbhc_adc_init ; .previous");

// source line 33
unsafe extern "C" fn wcd_mbhc_get_micbias(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut micbias: i32 = (0 as i32);
    let mut vout_ctl: u8 = (0 as u8);
    if ((*((*(mbhc)).mbhc_cb)).get_micbias_val).is_some() {
        (((*((*(mbhc)).mbhc_cb)).get_micbias_val).unwrap_unchecked())(mbhc, (((&raw mut (micbias))) as *mut i32));
        { {
}
_printk(((b"\x017%s: micbias: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_get_micbias\0".as_ptr()) as *const u8), micbias) };
    } else {
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((45 as i32)) as isize))).reg) != 0 {
                vout_ctl = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((45 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((45 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((45 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                vout_ctl = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        micbias = (((1000 as i32)).wrapping_add(((((vout_ctl) as i32)).wrapping_mul((50 as i32)))));
        { {
}
_printk(((b"\x017%s: vout_ctl: %d, micbias: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_get_micbias\0".as_ptr()) as *const u8), ((vout_ctl) as i32), micbias) };
    }
    return micbias;
}

// source line 55
unsafe extern "C" fn wcd_get_voltage_from_adc(mut val: u8, mut micbias: i32) -> i32 {
    return { let __a: i32 = ((((((val) as i32)).wrapping_mul((125 as i32)))).wrapping_mul(micbias)); let __b: i32 = (18000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 63
unsafe extern "C" fn wcd_measure_adc_continuous(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut adc_result: u8 = (0 as u8);
    let mut output_mv: i32 = (0 as i32);
    let mut retry: i32 = (3 as i32);
    let mut adc_en: u8 = (0 as u8);
    { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_measure_adc_continuous\0".as_ptr()) as *const u8)) };
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            adc_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u8);
        } else {
            adc_en = ((((22 as i32)).wrapping_neg()) as u8);
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    if ((*((*(mbhc)).mbhc_cb)).mbhc_comp_autozero_control).is_some() {
        (((*((*(mbhc)).mbhc_cb)).mbhc_comp_autozero_control).unwrap_unchecked())(mbhc, ((1 as i32)) != 0);
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    if ((*((*(mbhc)).mbhc_cb)).mbhc_comp_autozero_control).is_some() {
        (((*((*(mbhc)).mbhc_cb)).mbhc_comp_autozero_control).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        usleep_range((((3000 as i32)) as u64), (((3100 as i32)) as u64));
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((44 as i32)) as isize))).reg) != 0 {
                adc_result = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((44 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((44 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((44 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                adc_result = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), ((((((adc_en) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    output_mv = wcd_get_voltage_from_adc(adc_result, wcd_mbhc_get_micbias(mbhc));
    { {
}
_printk(((b"\x017%s: adc_result: 0x%x, output_mv: %d\n\0".as_ptr()) as *const u8), ((b"wcd_measure_adc_continuous\0".as_ptr()) as *const u8), ((adc_result) as i32), output_mv) };
    return output_mv;
}

// source line 123
unsafe extern "C" fn wcd_measure_adc_once(mut mbhc: *mut wcd_mbhc, mut mux_ctl: i32) -> i32 {
    let mut adc_timeout: u8 = (0 as u8);
    let mut adc_complete: u8 = (0 as u8);
    let mut adc_result: u8 = (0 as u8);
    let mut retry: i32 = (6 as i32);
    let mut ret: i32 = (0 as i32);
    let mut output_mv: i32 = (0 as i32);
    let mut adc_en: u8 = (0 as u8);
    { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_measure_adc_once\0".as_ptr()) as *const u8)) };
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            adc_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u8);
        } else {
            adc_en = ((((22 as i32)).wrapping_neg()) as u8);
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).mask) as u32), ((((mux_ctl) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        usleep_range((((600 as i32)) as u64), (((610 as i32)) as u64));
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((43 as i32)) as isize))).reg) != 0 {
                adc_timeout = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((43 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((43 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((43 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                adc_timeout = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        if (adc_timeout) != 0 {
            continue '__kf_loop_1;
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((42 as i32)) as isize))).reg) != 0 {
                adc_complete = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((42 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((42 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((42 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                adc_complete = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        if (!((adc_complete) != 0)) {
            continue '__kf_loop_1;
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((44 as i32)) as isize))).reg) != 0 {
                adc_result = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((44 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((44 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((44 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                adc_result = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        { {
}
_printk(((b"\x017%s: ADC result: 0x%x\n\0".as_ptr()) as *const u8), ((b"wcd_measure_adc_once\0".as_ptr()) as *const u8), ((adc_result) as i32)) };
        output_mv = wcd_get_voltage_from_adc(adc_result, wcd_mbhc_get_micbias(mbhc));
        break '__kf_loop_1;
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), ((((((adc_en) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    if ((retry) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: adc complete: %d, adc timeout: %d\n\0".as_ptr()) as *const u8), ((b"wcd_measure_adc_once\0".as_ptr()) as *const u8), ((adc_complete) as i32), ((adc_timeout) as i32)) };
        ret = ((22 as i32)).wrapping_neg();
    } else {
        { {
}
_printk(((b"\x017%s: adc complete: %d, adc timeout: %d output_mV: %d\n\0".as_ptr()) as *const u8), ((b"wcd_measure_adc_once\0".as_ptr()) as *const u8), ((adc_complete) as i32), ((adc_timeout) as i32), output_mv) };
        ret = output_mv;
    }
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_measure_adc_once\0".as_ptr()) as *const u8)) };
    return ret;
}

// source line 188
unsafe extern "C" fn wcd_mbhc_adc_detect_anc_plug_type(mut mbhc: *mut wcd_mbhc) -> bool {
    let mut anc_mic_found: bool = false;
    let mut fsm_en: u16 = 0 as u16;
    let mut det: u8 = 0 as u8;
    let mut retry: u64 = 0 as u64;
    let mut valid_plug_cnt: i32 = 0 as i32;
    let mut invalid_plug_cnt: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut elect_ctl: u8 = 0 as u8;
    let mut adc_mode: u8 = 0 as u8;
    let mut vref: u8 = 0 as u8;
    let mut vref_mv: [i32; 4] = core::mem::zeroed::<[i32; 4]>();
    '__lbl_done: {
        anc_mic_found = ((0 as i32)) != 0;
        fsm_en = (0 as u16);
        det = (0 as u8);
        retry = (0 as u64);
        valid_plug_cnt = (0 as i32);
        invalid_plug_cnt = (0 as i32);
        ret = (0 as i32);
        elect_ctl = (0 as u8);
        adc_mode = (0 as u8);
        vref = (0 as u8);
        vref_mv = { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (1650 as i32);
__init[1] = (1500 as i32);
__init[2] = (1600 as i32);
__init[3] = (1700 as i32);
__init };
        if (((((*((*(mbhc)).mbhc_cfg)).anc_micbias) < ((1 as i32)))) || ((((*((*(mbhc)).mbhc_cfg)).anc_micbias) > ((4 as i32))))) {
            return ((0 as i32)) != 0;
        }
        if (!(((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some())) {
            return ((0 as i32)) != 0;
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
                det = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                det = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        wcd_mbhc_hs_elec_irq(mbhc, (0 as i32), ((0 as i32)) != 0);
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                fsm_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u16);
            } else {
                fsm_en = ((((22 as i32)).wrapping_neg()) as u16);
            }
        }
        (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).mbhc_cfg)).anc_micbias, (2 as i32));
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
                elect_ctl = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                elect_ctl = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((31 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((31 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((31 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((31 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
                adc_mode = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                adc_mode = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((14 as i32)) as isize))).reg) != 0 {
                vref = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((14 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((14 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((14 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                vref = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                if wcd_swch_level_remove(mbhc) {
                    { {
}
_printk(((b"\x017%s: Switch level is low\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_detect_anc_plug_type\0".as_ptr()) as *const u8)) };
                    break '__lbl_done;
                }
                { {
}
_printk(((b"\x017%s: Retry attempt %lu\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_detect_anc_plug_type\0".as_ptr()) as *const u8), ((retry).wrapping_add((((1 as i32)) as u64)))) };
                ret = wcd_measure_adc_once(mbhc, (2 as i32));
                if (((ret) != 0) && (((ret) < ((*((((&raw mut (vref_mv))) as *mut i32)).wrapping_offset((vref) as isize)))))) {
                    { let __old = valid_plug_cnt; let __nv = (__old).wrapping_add(1); valid_plug_cnt = __nv; __old };
                } else {
                    { let __old = invalid_plug_cnt; let __nv = (__old).wrapping_add(1); invalid_plug_cnt = __nv; __old };
                }
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
            }
            if !(((retry) < ((((7 as i32)) as u64)))) { break '__kf_loop_1; }
        }
        { {
}
_printk(((b"\x017%s: valid: %d, invalid: %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_detect_anc_plug_type\0".as_ptr()) as *const u8), valid_plug_cnt, invalid_plug_cnt) };
        if ((valid_plug_cnt) > (invalid_plug_cnt)) {
            anc_mic_found = ((1 as i32)) != 0;
        }
    } // label: done
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32), ((((((adc_mode) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((31 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((31 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((31 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((31 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), ((((((fsm_en) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32), ((((((det) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), ((((((elect_ctl) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).mbhc_cfg)).anc_micbias, (3 as i32));
    { {
}
_printk(((b"\x017%s: anc mic %sfound\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_detect_anc_plug_type\0".as_ptr()) as *const u8), (if (((anc_mic_found) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b"not \0".as_ptr()) as *mut u8) })) };
    return anc_mic_found;
    false
}

// source line 287
unsafe extern "C" fn wcd_check_cross_conn(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut plug_type: i32 = 0 as i32;
    let mut hphl_adc_res: i32 = 0 as i32;
    let mut hphr_adc_res: i32 = 0 as i32;
    let mut fsm_en: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut adc_mode: u8 = 0 as u8;
    let mut elect_ctl: u8 = 0 as u8;
    let mut adc_en: u8 = 0 as u8;
    '__lbl_done: {
        plug_type = (0 as i32);
        hphl_adc_res = (0 as i32);
        hphr_adc_res = (0 as i32);
        fsm_en = (0 as u8);
        ret = (0 as i32);
        adc_mode = (0 as u8);
        elect_ctl = (0 as u8);
        adc_en = (0 as u8);
        { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_check_cross_conn\0".as_ptr()) as *const u8)) };
        if wcd_swch_level_remove(mbhc) {
            { {
}
_printk(((b"\x017%s: Switch level is low\n\0".as_ptr()) as *const u8), ((b"wcd_check_cross_conn\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if ((*((*(mbhc)).mbhc_cb)).hph_pa_on_status).is_some() {
            if (((*((*(mbhc)).mbhc_cb)).hph_pa_on_status).unwrap_unchecked())((*(mbhc)).component) {
                return ((22 as i32)).wrapping_neg();
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
                elect_ctl = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                elect_ctl = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        if ((*((*(mbhc)).mbhc_cb)).mbhc_surge_ctl).is_some() {
            (((*((*(mbhc)).mbhc_cb)).mbhc_surge_ctl).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
                adc_mode = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                adc_mode = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
                adc_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                adc_en = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                fsm_en = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u8);
            } else {
                fsm_en = ((((22 as i32)).wrapping_neg()) as u8);
            }
        }
        hphl_adc_res = wcd_measure_adc_once(mbhc, (4 as i32));
        if ((hphl_adc_res) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: hphl_adc_res adc measurement failed\n\0".as_ptr()) as *const u8), ((b"wcd_check_cross_conn\0".as_ptr()) as *const u8)) };
            ret = hphl_adc_res;
            break '__lbl_done;
        }
        hphr_adc_res = wcd_measure_adc_once(mbhc, (5 as i32));
        if ((hphr_adc_res) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: hphr_adc_res adc measurement failed\n\0".as_ptr()) as *const u8), ((b"wcd_check_cross_conn\0".as_ptr()) as *const u8)) };
            ret = hphr_adc_res;
            break '__lbl_done;
        }
        if ((*((*(mbhc)).mbhc_cb)).update_cross_conn_thr).is_some() {
            (((*((*(mbhc)).mbhc_cb)).update_cross_conn_thr).unwrap_unchecked())(mbhc);
        }
        if ((((((hphl_adc_res) as u32)) > ((*(mbhc)).hphl_cross_conn_thr))) && (((((hphr_adc_res) as u32)) > ((*(mbhc)).hphr_cross_conn_thr)))) {
            plug_type = (4 as i32);
            { {
}
_printk(((b"\x017%s: Cross connection identified\n\0".as_ptr()) as *const u8), ((b"wcd_check_cross_conn\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x017%s: No Cross connection found\n\0".as_ptr()) as *const u8), ((b"wcd_check_cross_conn\0".as_ptr()) as *const u8)) };
        }
    } // label: done
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((33 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), ((((((adc_en) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32), ((((((adc_mode) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), ((((((fsm_en) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    if ((*((*(mbhc)).mbhc_cb)).mbhc_surge_ctl).is_some() {
        (((*((*(mbhc)).mbhc_cb)).mbhc_surge_ctl).unwrap_unchecked())(mbhc, ((1 as i32)) != 0);
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), ((((((elect_ctl) as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    { {
}
_printk(((b"\x017%s: leave, plug type: %d\n\0".as_ptr()) as *const u8), ((b"wcd_check_cross_conn\0".as_ptr()) as *const u8), plug_type) };
    return (if ((plug_type) == ((4 as i32))) { (1 as i32) } else { (0 as i32) });
    0 as i32
}

// source line 379
unsafe extern "C" fn wcd_mbhc_adc_get_spl_hs_thres(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut hs_threshold: i32 = 0 as i32;
    let mut micbias_mv: i32 = 0 as i32;
    micbias_mv = wcd_mbhc_get_micbias(mbhc);
    if ((((*(mbhc)).hs_thr) != 0) && ((((*(mbhc)).micb_mv) != ((((1800 as i32)) as u32))))) {
        if (((*(mbhc)).micb_mv) == (((micbias_mv) as u32))) {
            hs_threshold = (((*(mbhc)).hs_thr) as i32);
        } else {
            hs_threshold = (({ let __a: u32 = (((*(mbhc)).hs_thr).wrapping_mul(((micbias_mv) as u32))); let __b: u32 = (*(mbhc)).micb_mv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        }
    } else {
        hs_threshold = { let __a: i32 = (((1700 as i32)).wrapping_mul(micbias_mv)); let __b: i32 = (1800 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    }
    return hs_threshold;
}

// source line 397
unsafe extern "C" fn wcd_mbhc_adc_get_hs_thres(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut hs_threshold: i32 = 0 as i32;
    let mut micbias_mv: i32 = 0 as i32;
    micbias_mv = wcd_mbhc_get_micbias(mbhc);
    if ((*(mbhc)).hs_thr) != 0 {
        if (((*(mbhc)).micb_mv) == (((micbias_mv) as u32))) {
            hs_threshold = (((*(mbhc)).hs_thr) as i32);
        } else {
            hs_threshold = (({ let __a: u32 = (((*(mbhc)).hs_thr).wrapping_mul(((micbias_mv) as u32))); let __b: u32 = (*(mbhc)).micb_mv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        }
    } else {
        hs_threshold = { let __a: i32 = (((1700 as i32)).wrapping_mul(micbias_mv)); let __b: i32 = (1800 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    }
    return hs_threshold;
}

// source line 415
unsafe extern "C" fn wcd_mbhc_adc_get_hph_thres(mut mbhc: *mut wcd_mbhc) -> i32 {
    let mut hph_threshold: i32 = 0 as i32;
    let mut micbias_mv: i32 = 0 as i32;
    micbias_mv = wcd_mbhc_get_micbias(mbhc);
    if ((*(mbhc)).hph_thr) != 0 {
        if (((*(mbhc)).micb_mv) == (((micbias_mv) as u32))) {
            hph_threshold = (((*(mbhc)).hph_thr) as i32);
        } else {
            hph_threshold = (({ let __a: u32 = (((*(mbhc)).hph_thr).wrapping_mul(((micbias_mv) as u32))); let __b: u32 = (*(mbhc)).micb_mv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        }
    } else {
        hph_threshold = { let __a: i32 = (((75 as i32)).wrapping_mul(micbias_mv)); let __b: i32 = (1800 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    }
    return hph_threshold;
}

// source line 433
unsafe extern "C" fn wcd_mbhc_adc_check_for_spl_headset(mut mbhc: *mut wcd_mbhc, mut spl_hs_cnt: *mut i32) -> bool {
    let mut spl_hs: bool = false;
    let mut output_mv: i32 = 0 as i32;
    let mut adc_threshold: i32 = 0 as i32;
    let mut adc_hph_threshold: i32 = 0 as i32;
    '__lbl_exit: {
        spl_hs = ((0 as i32)) != 0;
        output_mv = (0 as i32);
        adc_threshold = (0 as i32);
        adc_hph_threshold = (0 as i32);
        { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_check_for_spl_headset\0".as_ptr()) as *const u8)) };
        if (!(((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).is_some())) {
            break '__lbl_exit;
        }
        (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).mbhc_cfg)).mbhc_micbias, ((1 as i32)) != 0);
        usleep_range((((10000 as i32)) as u64), (((10100 as i32)) as u64));
        output_mv = wcd_measure_adc_once(mbhc, (1 as i32));
        adc_threshold = wcd_mbhc_adc_get_spl_hs_thres(mbhc);
        adc_hph_threshold = wcd_mbhc_adc_get_hph_thres(mbhc);
        if ((((output_mv) > (adc_threshold))) || (((output_mv) < (adc_hph_threshold)))) {
            spl_hs = ((0 as i32)) != 0;
        } else {
            spl_hs = ((1 as i32)) != 0;
            if !(spl_hs_cnt).is_null() {
                { let __lp = (spl_hs_cnt) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
            }
        }
        if ((!(spl_hs_cnt).is_null()) && ((((*(spl_hs_cnt))) != ((1 as i32))))) {
            (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).unwrap_unchecked())((*(mbhc)).component, (*((*(mbhc)).mbhc_cfg)).mbhc_micbias, ((0 as i32)) != 0);
            usleep_range((((10000 as i32)) as u64), (((10100 as i32)) as u64));
        }
        if spl_hs {
            { {
}
_printk(((b"\x017%s: Detected special HS (%d)\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_check_for_spl_headset\0".as_ptr()) as *const u8), ((spl_hs) as i32)) };
        }
    } // label: exit
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_check_for_spl_headset\0".as_ptr()) as *const u8)) };
    return spl_hs;
    false
}

// source line 481
unsafe extern "C" fn wcd_is_special_headset(mut mbhc: *mut wcd_mbhc) -> bool {
    let mut delay: i32 = (0 as i32);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut is_spl_hs: bool = ((0 as i32)) != 0;
    let mut output_mv: i32 = (0 as i32);
    let mut adc_threshold: i32 = (0 as i32);
    if ((((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some()) && ((!(((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).is_some())))) {
        { {
}
_printk(((b"\x017%s: callback fn micb_ctrl_thr_mic not defined\n\0".as_ptr()) as *const u8), ((b"wcd_is_special_headset\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    } else {
        if ((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).is_some() {
            ret = ((((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).unwrap_unchecked())((*(mbhc)).component, (2 as i32), ((1 as i32)) != 0)) != 0;
            if ret {
                { {
}
_printk(((b"\x013%s: mbhc_micb_ctrl_thr_mic failed, ret: %d [TF-HEADSET]\n\0".as_ptr()) as *const u8), ((b"wcd_is_special_headset\0".as_ptr()) as *const u8), ((ret) as i32)) };
                return ((0 as i32)) != 0;
            }
        }
    }
    adc_threshold = wcd_mbhc_adc_get_spl_hs_thres(mbhc);
    '__kf_loop_1: while (!(is_spl_hs)) {
        if (*(mbhc)).hs_detect_work_stop {
            { {
}
_printk(((b"\x017%s: stop requested: %d\n\0".as_ptr()) as *const u8), ((b"wcd_is_special_headset\0".as_ptr()) as *const u8), (((*(mbhc)).hs_detect_work_stop) as i32)) };
            break '__kf_loop_1;
        }
        { let __old = delay; let __nv = __old.wrapping_add((50 as i32)); delay = __nv; __nv };
        msleep((((50 as i32)) as u32));
        output_mv = wcd_measure_adc_once(mbhc, (1 as i32));
        if ((output_mv) <= (adc_threshold)) {
            { {
}
_printk(((b"\x017%s: Special headset detected in %d msecs\n\0".as_ptr()) as *const u8), ((b"wcd_is_special_headset\0".as_ptr()) as *const u8), delay) };
            is_spl_hs = ((1 as i32)) != 0;
        }
        if ((delay) == ((2000 as i32))) {
            { {
}
_printk(((b"\x017%s: Spl headset not found in 2 sec\n\0".as_ptr()) as *const u8), ((b"wcd_is_special_headset\0".as_ptr()) as *const u8)) };
            break '__kf_loop_1;
        }
    }
    if is_spl_hs {
        { {
}
_printk(((b"\x017%s: Headset with threshold found\n\0".as_ptr()) as *const u8), ((b"wcd_is_special_headset\0".as_ptr()) as *const u8)) };
        (*(mbhc)).micbias_enable = ((1 as i32)) != 0;
        ret = ((1 as i32)) != 0;
    }
    if ((((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).is_some()) && ((!((*(mbhc)).micbias_enable)))) {
        (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).unwrap_unchecked())((*(mbhc)).component, (2 as i32), ((0 as i32)) != 0);
    }
    { {
}
_printk(((b"\x017%s: leave, micb_enable: %d\n\0".as_ptr()) as *const u8), ((b"wcd_is_special_headset\0".as_ptr()) as *const u8), (((*(mbhc)).micbias_enable) as i32)) };
    return ret;
}

// source line 547
unsafe extern "C" fn wcd_mbhc_adc_update_fsm_source(mut mbhc: *mut wcd_mbhc, mut plug_type: i32) {
    let mut micbias2: bool = (((*((*(mbhc)).mbhc_cb)).micbias_enable_status).unwrap_unchecked())(mbhc, (2 as i32));
    match ((plug_type) as i128) {
        2 => '__kf_sw_1: {
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            break '__kf_sw_1;
        },
        1 | 5 => '__kf_sw_1: {
            if (((!((*(mbhc)).is_hs_recording))) && ((!(micbias2)))) {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 571
unsafe extern "C" fn wcd_schedule_hs_detect_plug(mut mbhc: *mut wcd_mbhc, mut work: *mut work_struct) {
    { {
}
_printk(((b"\x017%s: scheduling correct_swch_plug\n\0".as_ptr()) as *const u8), ((b"wcd_schedule_hs_detect_plug\0".as_ptr()) as *const u8)) };
    {
        { let mut __ret_do_once: bool = (!((!((!(mutex_is_locked((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex))))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s: BCL should have acquired\n\0".as_ptr()) as *const u8), ((b"wcd_schedule_hs_detect_plug\0".as_ptr()) as *const u8));
    __kabi_asm_mbhc_dlkm_wcd_mbhc_adc_7();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    }
    (*(mbhc)).hs_detect_work_stop = ((0 as i32)) != 0;
    (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((1 as i32)) != 0);
    schedule_work(work);
}

// source line 582
unsafe extern "C" fn wcd_cancel_hs_detect_plug(mut mbhc: *mut wcd_mbhc, mut work: *mut work_struct) {
    { {
}
_printk(((b"\x017%s: Canceling correct_plug_swch\n\0".as_ptr()) as *const u8), ((b"wcd_cancel_hs_detect_plug\0".as_ptr()) as *const u8)) };
    (*(mbhc)).hs_detect_work_stop = ((1 as i32)) != 0;
    {
        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_cancel_hs_detect_plug\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
    }
    if cancel_work_sync(work) {
        { {
}
_printk(((b"\x017%s: correct_plug_swch is canceled\n\0".as_ptr()) as *const u8), ((b"wcd_cancel_hs_detect_plug\0".as_ptr()) as *const u8)) };
        (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
    }
    {
        { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_cancel_hs_detect_plug\0".as_ptr()) as *const u8)) };
        mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
        { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_cancel_hs_detect_plug\0".as_ptr()) as *const u8)) };
    }
}

// source line 597
unsafe extern "C" fn wcd_mbhc_adc_detect_plug_type(mut mbhc: *mut wcd_mbhc) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_detect_plug_type\0".as_ptr()) as *const u8)) };
    {
        { let mut __ret_do_once: bool = (!((!((!(mutex_is_locked((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex))))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s: BCL should have acquired\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_detect_plug_type\0".as_ptr()) as *const u8));
    __kabi_asm_mbhc_dlkm_wcd_mbhc_adc_8();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    }
    if ((*((*(mbhc)).mbhc_cb)).hph_pull_down_ctrl).is_some() {
        (((*((*(mbhc)).mbhc_cb)).hph_pull_down_ctrl).unwrap_unchecked())(component, ((0 as i32)) != 0);
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
        (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())(component, (2 as i32), (2 as i32));
    } else {
        { {
}
_printk(((b"\x013%s: Mic Bias is not enabled\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_detect_plug_type\0".as_ptr()) as *const u8)) };
        return;
    }
    reinit_completion((((&raw mut (*(mbhc)).btn_press_compl)) as *mut completion));
    wcd_schedule_hs_detect_plug(mbhc, (((&raw mut (*(mbhc)).correct_plug_swch)) as *mut work_struct));
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_detect_plug_type\0".as_ptr()) as *const u8)) };
}

// source line 623
unsafe extern "C" fn wcd_micbias_disable(mut mbhc: *mut wcd_mbhc) {
    if (*(mbhc)).micbias_enable {
        (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).unwrap_unchecked())((*(mbhc)).component, (2 as i32), ((0 as i32)) != 0);
        if ((*((*(mbhc)).mbhc_cb)).set_micbias_value).is_some() {
            (((*((*(mbhc)).mbhc_cb)).set_micbias_value).unwrap_unchecked())((*(mbhc)).component);
        }
        (*(mbhc)).micbias_enable = ((0 as i32)) != 0;
    }
}

// source line 635
unsafe extern "C" fn wcd_mbhc_get_plug_from_adc(mut mbhc: *mut wcd_mbhc, mut adc_result: i32) -> i32 {
    let mut plug_type: i32 = ((-1i128) as i32);
    let mut hph_thr: u32 = (0 as u32);
    let mut hs_thr: u32 = (0 as u32);
    hs_thr = ((wcd_mbhc_adc_get_hs_thres(mbhc)) as u32);
    hph_thr = ((wcd_mbhc_adc_get_hph_thres(mbhc)) as u32);
    { {
}
_printk(((b"\x017%s: hs_thr %d, hph_thr %d, adc_result %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_get_plug_from_adc\0".as_ptr()) as *const u8), hs_thr, hph_thr, adc_result) };
    if ((((adc_result) as u32)) < (hph_thr)) {
        plug_type = (2 as i32);
    } else {
        if ((((adc_result) as u32)) > (hs_thr)) {
            plug_type = (3 as i32);
        } else {
            plug_type = (1 as i32);
        }
    }
    { {
}
_printk(((b"\x017%s: plug type is %d found\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_get_plug_from_adc\0".as_ptr()) as *const u8), plug_type) };
    return plug_type;
}

// source line 656
unsafe extern "C" fn wcd_correct_swch_plug(mut work: *mut work_struct) {
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut plug_type: i32 = 0 as i32;
    let mut timeout: u64 = 0 as u64;
    let mut wrk_complete: bool = false;
    let mut pt_gnd_mic_swap_cnt: i32 = 0 as i32;
    let mut no_gnd_mic_swap_cnt: i32 = 0 as i32;
    let mut is_pa_on: bool = false;
    let mut spl_hs: bool = false;
    let mut spl_hs_reported: bool = false;
    let mut swap_gnd_and_mic: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut spl_hs_count: i32 = 0 as i32;
    let mut output_mv: i32 = 0 as i32;
    let mut cross_conn: i32 = 0 as i32;
    let mut r#try: i32 = 0 as i32;
    let mut hs_threshold: i32 = 0 as i32;
    let mut micbias_mv: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                plug_type = ((-1i128) as i32);
                wrk_complete = ((0 as i32)) != 0;
                pt_gnd_mic_swap_cnt = (0 as i32);
                no_gnd_mic_swap_cnt = (0 as i32);
                is_pa_on = ((0 as i32)) != 0;
                spl_hs = ((0 as i32)) != 0;
                spl_hs_reported = ((0 as i32)) != 0;
                swap_gnd_and_mic = ((1 as i32)) != 0;
                ret = (0 as i32);
                spl_hs_count = (0 as i32);
                output_mv = (0 as i32);
                r#try = (0 as i32);
                { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: try_again
            1 => {
                mbhc = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd_mbhc) };
                component = (*(mbhc)).component;
                micbias_mv = wcd_mbhc_get_micbias(mbhc);
                hs_threshold = wcd_mbhc_adc_get_hs_thres(mbhc);
                {
                    { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                    mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                    { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                }
                wcd_mbhc_hs_elec_irq(mbhc, (0 as i32), ((0 as i32)) != 0);
                {
                    { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                    mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                }
                '__kf_loop_1: loop {
                    '__kf_dw_1: {
                        cross_conn = wcd_check_cross_conn(mbhc);
                        { let __old = r#try; let __nv = (__old).wrapping_add(1); r#try = __nv; __old };
                    }
                    if !(((((r#try) as u32)) < ((*(mbhc)).swap_thr))) { break '__kf_loop_1; }
                }
                if ((cross_conn) > ((0 as i32))) {
                    if (((((swap_gnd_and_mic) as i32)) != 0) && (((*((*(mbhc)).mbhc_cfg)).swap_gnd_mic).is_some())) {
                        (((*((*(mbhc)).mbhc_cfg)).swap_gnd_mic).unwrap_unchecked())(component, swap_gnd_and_mic);
                        swap_gnd_and_mic = ((0 as i32)) != 0;
                        r#try = (0 as i32);
                        msleep((((10 as i32)) as u32));
                        { {
}
_printk(((b"\x016%s: swap gnd and mic, and try again\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    plug_type = (4 as i32);
                    { {
}
_printk(((b"\x017%s: cross connection found, Plug type %d\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), plug_type) };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                output_mv = wcd_measure_adc_continuous(mbhc);
                plug_type = wcd_mbhc_get_plug_from_adc(mbhc, output_mv);
                if ((((((plug_type) == ((1 as i32)))) || (((plug_type) == ((2 as i32)))))) && ((!(wcd_swch_level_remove(mbhc))))) {
                    {
                        { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                        mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                        { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                    }
                    wcd_mbhc_find_plug_and_report(mbhc, plug_type);
                    {
                        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                    }
                }
                if (((((((*(mbhc)).current_plug) as i32)) == ((1 as i32)))) || ((((((*(mbhc)).current_plug) as i32)) == ((5 as i32))))) {
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: correct_plug_type
            2 => {
                if ((*((*(mbhc)).mbhc_cb)).bcs_enable).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).bcs_enable).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
                }
                timeout = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((3000 as i32)) as u32))));
                '__kf_loop_2: while (!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((timeout).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64))))))) {
                    if (*(mbhc)).hs_detect_work_stop {
                        { {
}
_printk(((b"\x017%s: stop requested: %d\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), (((*(mbhc)).hs_detect_work_stop) as i32)) };
                        wcd_micbias_disable(mbhc);
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    msleep((((20 as i32)) as u32));
                    if (*(mbhc)).hs_detect_work_stop {
                        { {
}
_printk(((b"\x017%s: stop requested: %d\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), (((*(mbhc)).hs_detect_work_stop) as i32)) };
                        wcd_micbias_disable(mbhc);
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    msleep((((180 as i32)) as u32));
                    if ((((((match ((*((*(mbhc)).mbhc_cfg)).swap_gnd_mic) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64)))) && (((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0)) {
                        msleep((((200 as i32)) as u32));
                    }
                    output_mv = wcd_measure_adc_once(mbhc, (1 as i32));
                    plug_type = wcd_mbhc_get_plug_from_adc(mbhc, output_mv);
                    if ((((output_mv) > (hs_threshold))) && (((spl_hs_count) < ((1 as i32))))) {
                        spl_hs = wcd_mbhc_adc_check_for_spl_headset(mbhc, (((&raw mut (spl_hs_count))) as *mut i32));
                        if spl_hs {
                            { {
}
_printk(((b"\x017%s: Detected special HS (%d)\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), ((spl_hs) as i32)) };
                        }
                        output_mv = wcd_measure_adc_once(mbhc, (1 as i32));
                        if ((spl_hs_count) == ((1 as i32))) {
                            hs_threshold = { let __a: i32 = ((hs_threshold).wrapping_mul(wcd_mbhc_get_micbias(mbhc))); let __b: i32 = micbias_mv; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
                            spl_hs = ((1 as i32)) != 0;
                            (*(mbhc)).micbias_enable = ((1 as i32)) != 0;
                        }
                    }
                    if ((*((*(mbhc)).mbhc_cb)).hph_pa_on_status).is_some() {
                        is_pa_on = (((*((*(mbhc)).mbhc_cb)).hph_pa_on_status).unwrap_unchecked())((*(mbhc)).component);
                    }
                    if ((((output_mv) <= (hs_threshold))) && ((!(is_pa_on)))) {
                        ret = wcd_check_cross_conn(mbhc);
                        if ((ret) < ((0 as i32))) {
                            continue '__kf_loop_2;
                        } else {
                            if ((ret) > ((0 as i32))) {
                                { let __old = pt_gnd_mic_swap_cnt; let __nv = (__old).wrapping_add(1); pt_gnd_mic_swap_cnt = __nv; __old };
                                no_gnd_mic_swap_cnt = (0 as i32);
                                if ((((pt_gnd_mic_swap_cnt) as u32)) < ((*(mbhc)).swap_thr)) {
                                    continue '__kf_loop_2;
                                } else {
                                    if ((((pt_gnd_mic_swap_cnt) as u32)) > ((*(mbhc)).swap_thr)) {
                                        { {
}
_printk(((b"\x017%s: switch did not work [TF-HEADSET]\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                                        plug_type = (4 as i32);
                                        __kforge_lbl = 3; continue '__kforge_sm;
                                    } else {
                                        plug_type = (4 as i32);
                                    }
                                }
                            } else {
                                { let __old = no_gnd_mic_swap_cnt; let __nv = (__old).wrapping_add(1); no_gnd_mic_swap_cnt = __nv; __old };
                                pt_gnd_mic_swap_cnt = (0 as i32);
                                plug_type = wcd_mbhc_get_plug_from_adc(mbhc, output_mv);
                                if ((((((no_gnd_mic_swap_cnt) as u32)) < ((*(mbhc)).swap_thr))) && (((spl_hs_count) != ((1 as i32))))) {
                                    continue '__kf_loop_2;
                                } else {
                                    no_gnd_mic_swap_cnt = (0 as i32);
                                }
                            }
                        }
                        if ((((((pt_gnd_mic_swap_cnt) as u32)) == ((*(mbhc)).swap_thr))) && (((plug_type) == ((4 as i32))))) {
                            if ((((*((*(mbhc)).mbhc_cfg)).swap_gnd_mic).is_some()) && (((((((*((*(mbhc)).mbhc_cfg)).swap_gnd_mic).unwrap_unchecked())(component, ((1 as i32)) != 0)) as i32)) != 0)) {
                                { {
}
_printk(((b"\x017%s: US_EU gpio present,flip switch\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                                continue '__kf_loop_2;
                            }
                        }
                    }
                    if ((output_mv) > (hs_threshold)) {
                        { {
}
_printk(((b"\x017%s: cable is extension cable\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                        plug_type = (3 as i32);
                        wrk_complete = ((1 as i32)) != 0;
                    } else {
                        { {
}
_printk(((b"\x017%s: cable might be headset: %d\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), plug_type) };
                        if ((plug_type) != ((4 as i32))) {
                            plug_type = wcd_mbhc_get_plug_from_adc(mbhc, output_mv);
                            if (((!(spl_hs_reported))) && (((spl_hs_count) == ((1 as i32))))) {
                                spl_hs_reported = ((1 as i32)) != 0;
                                {
                                    { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                                    mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                                    { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                                }
                                wcd_mbhc_find_plug_and_report(mbhc, plug_type);
                                {
                                    { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                                    mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                                }
                                continue '__kf_loop_2;
                            } else {
                                if spl_hs_reported {
                                    continue '__kf_loop_2;
                                }
                            }
                            if (((((((((*(mbhc)).current_plug) as i32)) != ((1 as i32)))) && ((((((*(mbhc)).current_plug) as i32)) != ((5 as i32)))))) && ((!(wcd_swch_level_remove(mbhc))))) {
                                { {
}
_printk(((b"\x017%s: cable is %s headset\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), (if ((spl_hs_count) == ((1 as i32))) { ((b"special \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) })) };
                                __kforge_lbl = 3; continue '__kforge_sm;
                            }
                        }
                        wrk_complete = ((0 as i32)) != 0;
                    }
                }
                if (!(wrk_complete)) {
                    if ((((plug_type) == ((1 as i32)))) || (((plug_type) == ((5 as i32))))) {
                        { {
}
_printk(((b"\x017%s: plug_type:0x%x current_plug: 0x%x already reported\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), plug_type, (((*(mbhc)).current_plug) as i32)) };
                        if (((((*(mbhc)).current_plug) as i32)) != (plug_type)) {
                            __kforge_lbl = 3; continue '__kforge_sm;
                        }
                        {
                            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
                                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                            }
                        }
                        {
                            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
                                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                            }
                        }
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                }
                if ((plug_type) == ((3 as i32))) {
                    if wcd_is_special_headset(mbhc) {
                        { {
}
_printk(((b"\x017%s: Special headset found %d\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), plug_type) };
                        plug_type = (1 as i32);
                    } else {
                        {
                            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).reg) != 0 {
                                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                            }
                        }
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: report
            3 => {
                if wcd_swch_level_remove(mbhc) {
                    { {
}
_printk(((b"\x017%s: Switch level is low\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                { {
}
_printk(((b"\x017%s: Valid plug found, plug type %d wrk_cmpt %d btn_intr %d\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), plug_type, ((wrk_complete) as i32), (((*(mbhc)).btn_press_intr) as i32)) };
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
                if (*(mbhc)).hs_detect_work_stop {
                    { {
}
_printk(((b"\x017%s: stop requested: %d\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8), (((*(mbhc)).hs_detect_work_stop) as i32)) };
                    wcd_micbias_disable(mbhc);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                {
                    { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                    mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                    { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                }
                wcd_mbhc_find_plug_and_report(mbhc, plug_type);
                {
                    { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                    mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: enable_supply
            4 => {
                if ((((plug_type) == ((1 as i32)))) || (((plug_type) == ((5 as i32))))) {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                } else {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
                if ((plug_type) == ((1 as i32))) {
                    (*(mbhc)).micbias_enable = ((1 as i32)) != 0;
                }
                if ((*((*(mbhc)).mbhc_cb)).bcs_enable).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).bcs_enable).unwrap_unchecked())(mbhc, ((1 as i32)) != 0);
                }
                if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
                    wcd_mbhc_adc_update_fsm_source(mbhc, plug_type);
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: exit
            5 => {
                if ((((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some()) && ((!((*(mbhc)).micbias_enable)))) {
                    (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())(component, (2 as i32), (3 as i32));
                }
                if ((((plug_type) == ((2 as i32)))) && (((((*(mbhc)).micbias_enable) as i32)) != 0)) {
                    if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
                        (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())(component, (2 as i32), (3 as i32));
                    }
                    if ((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).is_some() {
                        (((*((*(mbhc)).mbhc_cb)).mbhc_micb_ctrl_thr_mic).unwrap_unchecked())(component, (2 as i32), ((0 as i32)) != 0);
                    }
                    if ((*((*(mbhc)).mbhc_cb)).set_micbias_value).is_some() {
                        (((*((*(mbhc)).mbhc_cb)).set_micbias_value).unwrap_unchecked())(component);
                        {
                            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) != 0 {
                                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((24 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                            }
                        }
                    }
                    (*(mbhc)).micbias_enable = ((0 as i32)) != 0;
                }
                if ((((((((*((*(mbhc)).mbhc_cfg)).detect_extn_cable) as i32)) != 0) && (((((plug_type) == ((2 as i32)))) || (((plug_type) == ((1 as i32)))))))) && ((!((*(mbhc)).hs_detect_work_stop)))) {
                    {
                        { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                        mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                        { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                    }
                    wcd_mbhc_hs_elec_irq(mbhc, (1 as i32), ((1 as i32)) != 0);
                    {
                        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                    }
                }
                if ((plug_type) == ((2 as i32))) {
                    {
                        { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                        mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                        { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                    }
                    wcd_mbhc_hs_elec_irq(mbhc, (0 as i32), ((1 as i32)) != 0);
                    {
                        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
                    }
                }
                if ((*((*(mbhc)).mbhc_cb)).hph_pull_down_ctrl).is_some() {
                    (((*((*(mbhc)).mbhc_cb)).hph_pull_down_ctrl).unwrap_unchecked())(component, ((1 as i32)) != 0);
                }
                (((*((*(mbhc)).mbhc_cb)).lock_sleep).unwrap_unchecked())(mbhc, ((0 as i32)) != 0);
                { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_correct_swch_plug\0".as_ptr()) as *const u8)) };
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1021
unsafe extern "C" fn wcd_mbhc_adc_hs_rem_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut timeout: u64 = 0 as u64;
    let mut adc_threshold: i32 = 0 as i32;
    let mut output_mv: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut hphpa_on: bool = false;
    let mut moisture_status: u8 = 0 as u8;
    '__lbl_exit: {
        mbhc = ((data) as *mut wcd_mbhc);
        retry = (0 as i32);
        hphpa_on = ((0 as i32)) != 0;
        moisture_status = (0 as u8);
        { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
        {
            { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
            mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
            { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
        }
        timeout = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32))));
        adc_threshold = wcd_mbhc_adc_get_hs_thres(mbhc);
        { {
}
_printk(((b"\x017%s: adc_threshold %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8), adc_threshold) };
        if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
            (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())((*(mbhc)).component, (2 as i32), (2 as i32));
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                usleep_range((((10000 as i32)) as u64), (((10100 as i32)) as u64));
                output_mv = wcd_measure_adc_once(mbhc, (1 as i32));
                { {
}
_printk(((b"\x017%s: Check for fake removal: output_mv %d\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8), output_mv) };
                if ((((output_mv) <= (adc_threshold))) && (((retry) > ((3 as i32))))) {
                    { {
}
_printk(((b"\x017%s: headset is NOT actually removed\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
                    if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
                        (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())((*(mbhc)).component, (2 as i32), (3 as i32));
                    }
                    break '__lbl_exit;
                }
            }
            if !((!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((timeout).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64)))))))) { break '__kf_loop_1; }
        }
        if ((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).is_some() {
            (((*((*(mbhc)).mbhc_cb)).mbhc_micbias_control).unwrap_unchecked())((*(mbhc)).component, (2 as i32), (3 as i32));
        }
        if wcd_swch_level_remove(mbhc) {
            { {
}
_printk(((b"\x017%s: Switch level is low \0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            { {
}
_printk(((b"\x017%s: plug removal already reported.\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        if ((((((*((*(mbhc)).mbhc_cfg)).moisture_en) as i32)) != 0) || (((((*((*(mbhc)).mbhc_cfg)).moisture_duty_cycle_en) as i32)) != 0)) {
            if ((*((*(mbhc)).mbhc_cb)).hph_pa_on_status).is_some() {
                if (((*((*(mbhc)).mbhc_cb)).hph_pa_on_status).unwrap_unchecked())((*(mbhc)).component) {
                    hphpa_on = ((1 as i32)) != 0;
                    {
                        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).reg) != 0 {
                            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                        }
                    }
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((35 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((35 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((35 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((35 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((36 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((36 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((36 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((36 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            usleep_range((((50000 as i32)) as u64), (((50100 as i32)) as u64));
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((34 as i32)) as isize))).reg) != 0 {
                    moisture_status = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((34 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((34 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((34 as i32)) as isize))).offset) as i32)) as u32))) as u8);
                } else {
                    moisture_status = ((((22 as i32)).wrapping_neg()) as u8);
                }
            }
        }
        if ((((((((*((*(mbhc)).mbhc_cfg)).moisture_en) as i32)) != 0) || (((((*((*(mbhc)).mbhc_cfg)).moisture_duty_cycle_en) as i32)) != 0))) && ((!((moisture_status) != 0)))) {
            { {
}
_printk(((b"\x017%s: moisture present in jack\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((2 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((0 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((11 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            (*(mbhc)).btn_press_intr = ((0 as i32)) != 0;
            (*(mbhc)).is_btn_press = ((0 as i32)) != 0;
            if (((((*(mbhc)).current_plug) as i32)) == ((1 as i32))) {
                wcd_mbhc_report_plug(mbhc, (0 as i32), (((3 as i32)) as u32));
                extcon_set_state_sync((*(mbhc)).extdev, (((20 as i32)) as u32), ((0 as i32)) != 0);
            } else {
                if (((((*(mbhc)).current_plug) as i32)) == ((2 as i32))) {
                    wcd_mbhc_report_plug(mbhc, (0 as i32), (((1 as i32)) as u32));
                    extcon_set_state_sync((*(mbhc)).extdev, (((21 as i32)) as u32), ((0 as i32)) != 0);
                } else {
                    if (((((*(mbhc)).current_plug) as i32)) == ((4 as i32))) {
                        extcon_set_state_sync((*(mbhc)).extdev, (((62 as i32)) as u32), ((0 as i32)) != 0);
                    } else {
                        if (((((*(mbhc)).current_plug) as i32)) == ((3 as i32))) {
                            wcd_mbhc_report_plug(mbhc, (0 as i32), (((4 as i32)) as u32));
                            extcon_set_state_sync((*(mbhc)).extdev, (((23 as i32)) as u32), ((0 as i32)) != 0);
                        }
                    }
                }
            }
        } else {
            if (((((*(mbhc)).current_plug) as i32)) == ((2 as i32))) {
                (*(mbhc)).extn_cable_hph_rem = ((1 as i32)) != 0;
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((46 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((41 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            wcd_mbhc_elec_hs_report_unplug(mbhc);
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) != 0 {
                    snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((22 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                }
            }
            if hphpa_on {
                hphpa_on = ((0 as i32)) != 0;
                {
                    if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).reg) != 0 {
                        snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).mask) as u32), (((((3 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((28 as i32)) as isize))).offset) as i32)) as u32))) as u32));
                    }
                }
            }
        }
    } // label: exit
    {
        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
    }
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_rem_irq\0".as_ptr()) as *const u8)) };
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1145
unsafe extern "C" fn wcd_mbhc_adc_hs_ins_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut mbhc: *mut wcd_mbhc = ((data) as *mut wcd_mbhc);
    let mut clamp_state: u8 = (0 as u8);
    let mut clamp_retry: u8 = (((4 as i32)) as u8);
    { {
}
_printk(((b"\x017%s: enter\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
    if (((((*(mbhc)).extn_cable_hph_rem) as i32)) == ((1 as i32))) {
        (*(mbhc)).extn_cable_hph_rem = ((0 as i32)) != 0;
        { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
        return (((1 as i32)) as u32);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            {
                if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((16 as i32)) as isize))).reg) != 0 {
                    clamp_state = ((((((snd_soc_component_read((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((16 as i32)) as isize))).reg) as u32))) & (((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((16 as i32)) as isize))).mask) as u32)))) >> ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((16 as i32)) as isize))).offset) as i32)) as u32))) as u8);
                } else {
                    clamp_state = ((((22 as i32)).wrapping_neg()) as u8);
                }
            }
            if (clamp_state) != 0 {
                { {
}
_printk(((b"\x017%s: fake insertion irq, leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
                return (((1 as i32)) as u32);
            }
            usleep_range((((30000 as i32)) as u64), (((30100 as i32)) as u64));
        }
        if !(({ let __old = clamp_retry; let __nv = (__old).wrapping_sub(1); clamp_retry = __nv; __nv }) != 0) { break '__kf_loop_1; }
    }
    {
        { {
}
_printk(((b"\x017%s: Acquiring BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
        mutex_lock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
        { {
}
_printk(((b"\x017%s: Acquiring BCL done\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mbhc)).intr_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
            mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
        }
        return (((1 as i32)) as u32);
    }
    if (((((*(mbhc)).current_plug) as i32)) == ((2 as i32))) {
        wcd_mbhc_hs_elec_irq(mbhc, (0 as i32), ((0 as i32)) != 0);
        {
            if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) != 0 {
                snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).mask) as u32), (((((1 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((47 as i32)) as isize))).offset) as i32)) as u32))) as u32));
            }
        }
        wcd_mbhc_find_plug_and_report(mbhc, (1 as i32));
        {
            { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
            mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
        }
        return (((1 as i32)) as u32);
    }
    if (!((*((*(mbhc)).mbhc_cfg)).detect_extn_cable)) {
        { {
}
_printk(((b"\x017%s: Returning as Extension cable feature not enabled\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
        {
            { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
            mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
        }
        return (((1 as i32)) as u32);
    }
    { {
}
_printk(((b"\x017%s: Disable electrical headset insertion interrupt\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
    wcd_mbhc_hs_elec_irq(mbhc, (0 as i32), ((0 as i32)) != 0);
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((10 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    {
        if (((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).reg) != 0 {
            snd_soc_component_update_bits((*(mbhc)).component, ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).reg) as u32), ((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).mask) as u32), (((((0 as i32)) << ((((((*((*(mbhc)).wcd_mbhc_regs).wrapping_offset(((48 as i32)) as isize))).offset) as i32)) as u32))) as u32));
        }
    }
    (*(mbhc)).is_extn_cable = ((1 as i32)) != 0;
    (*(mbhc)).btn_press_intr = ((0 as i32)) != 0;
    (*(mbhc)).force_linein = ((0 as i32)) != 0;
    wcd_mbhc_adc_detect_plug_type(mbhc);
    {
        { {
}
_printk(((b"\x017%s: Release BCL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex));
    }
    { {
}
_printk(((b"\x017%s: leave\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_hs_ins_irq\0".as_ptr()) as *const u8)) };
    return (((1 as i32)) as u32);
}

// source line 1229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_mbhc_adc_init(mut mbhc: *mut wcd_mbhc) {
    if (!(!(mbhc).is_null())) {
        { {
}
_printk(((b"\x013%s: mbhc is NULL\n\0".as_ptr()) as *const u8), ((b"wcd_mbhc_adc_init\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(mbhc)).mbhc_fn = (((&raw mut (mbhc_fn))) as *mut wcd_mbhc_fn);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(mbhc)).correct_plug_swch)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(mbhc)).correct_plug_swch)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(mbhc)).correct_plug_swch)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(mbhc)).correct_plug_swch)) as *mut work_struct))).func = Some(wcd_correct_swch_plug);
        }
    }
}

