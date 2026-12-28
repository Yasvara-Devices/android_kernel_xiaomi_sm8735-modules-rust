// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_pll_snps
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_pll_snps.c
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
    pub static mpll_list: [hdmi_pll_snps_mpll_wrapper; 21] = unsafe { { let mut __init: [hdmi_pll_snps_mpll_wrapper; 21] = core::mem::zeroed();
__init[0].clk = (((25200 as i32)) as u32);
__init[0].mpll.multiplier = (((176 as i32)) as u32);
__init[0].mpll.quotient = (((58661 as i32)) as u32);
__init[0].mpll.remainder = (0 as u32);
__init[0].mpll.denominator = (((1 as i32)) as u32);
__init[0].mpll.tx_clk_div = (((5 as i32)) as u32);
__init[0].mpll.vco_freq = (((2 as i32)) as u32);
__init[0].mpll.clk_pat = (0 as u32);
__init[0].mpll.rxvcosel = (((3 as i32)) as u32);
__init[0].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[0].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[1].clk = (((27000 as i32)) as u32);
__init[1].mpll.multiplier = (((192 as i32)) as u32);
__init[1].mpll.quotient = (((32768 as i32)) as u32);
__init[1].mpll.remainder = (0 as u32);
__init[1].mpll.denominator = (((1 as i32)) as u32);
__init[1].mpll.tx_clk_div = (((5 as i32)) as u32);
__init[1].mpll.vco_freq = (((2 as i32)) as u32);
__init[1].mpll.clk_pat = (0 as u32);
__init[1].mpll.rxvcosel = (((3 as i32)) as u32);
__init[1].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[1].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[2].clk = (((27027 as i32)) as u32);
__init[2].mpll.multiplier = (((192 as i32)) as u32);
__init[2].mpll.quotient = (((40140 as i32)) as u32);
__init[2].mpll.remainder = (((4 as i32)) as u32);
__init[2].mpll.denominator = (((1 as i32)) as u32);
__init[2].mpll.tx_clk_div = (((5 as i32)) as u32);
__init[2].mpll.vco_freq = (((2 as i32)) as u32);
__init[2].mpll.clk_pat = (0 as u32);
__init[2].mpll.rxvcosel = (((3 as i32)) as u32);
__init[2].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[2].mpll.cp_prop_holder = (((18 as i32)) as u32);
__init[3].clk = (((54000 as i32)) as u32);
__init[3].mpll.multiplier = (((192 as i32)) as u32);
__init[3].mpll.quotient = (((32768 as i32)) as u32);
__init[3].mpll.remainder = (0 as u32);
__init[3].mpll.denominator = (((1 as i32)) as u32);
__init[3].mpll.tx_clk_div = (((4 as i32)) as u32);
__init[3].mpll.vco_freq = (((2 as i32)) as u32);
__init[3].mpll.clk_pat = (0 as u32);
__init[3].mpll.rxvcosel = (((3 as i32)) as u32);
__init[3].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[3].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[4].clk = (((59400 as i32)) as u32);
__init[4].mpll.multiplier = (((214 as i32)) as u32);
__init[4].mpll.quotient = (((49152 as i32)) as u32);
__init[4].mpll.remainder = (0 as u32);
__init[4].mpll.denominator = (((1 as i32)) as u32);
__init[4].mpll.tx_clk_div = (((4 as i32)) as u32);
__init[4].mpll.vco_freq = (((2 as i32)) as u32);
__init[4].mpll.clk_pat = (0 as u32);
__init[4].mpll.rxvcosel = (((3 as i32)) as u32);
__init[4].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[4].mpll.cp_prop_holder = (((18 as i32)) as u32);
__init[5].clk = (((72000 as i32)) as u32);
__init[5].mpll.multiplier = (((118 as i32)) as u32);
__init[5].mpll.quotient = (0 as u32);
__init[5].mpll.remainder = (0 as u32);
__init[5].mpll.denominator = (((1 as i32)) as u32);
__init[5].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[5].mpll.vco_freq = (((3 as i32)) as u32);
__init[5].mpll.clk_pat = (0 as u32);
__init[5].mpll.rxvcosel = (((4 as i32)) as u32);
__init[5].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[5].mpll.cp_prop_holder = (((16 as i32)) as u32);
__init[6].clk = (((74250 as i32)) as u32);
__init[6].mpll.multiplier = (((122 as i32)) as u32);
__init[6].mpll.quotient = (((22528 as i32)) as u32);
__init[6].mpll.remainder = (0 as u32);
__init[6].mpll.denominator = (((1 as i32)) as u32);
__init[6].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[6].mpll.vco_freq = (((3 as i32)) as u32);
__init[6].mpll.clk_pat = (0 as u32);
__init[6].mpll.rxvcosel = (((4 as i32)) as u32);
__init[6].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[6].mpll.cp_prop_holder = (((18 as i32)) as u32);
__init[7].clk = (((82500 as i32)) as u32);
__init[7].mpll.multiplier = (((138 as i32)) as u32);
__init[7].mpll.quotient = (((61440 as i32)) as u32);
__init[7].mpll.remainder = (0 as u32);
__init[7].mpll.denominator = (((1 as i32)) as u32);
__init[7].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[7].mpll.vco_freq = (((3 as i32)) as u32);
__init[7].mpll.clk_pat = (0 as u32);
__init[7].mpll.rxvcosel = (((4 as i32)) as u32);
__init[7].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[7].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[8].clk = (((90000 as i32)) as u32);
__init[8].mpll.multiplier = (((154 as i32)) as u32);
__init[8].mpll.quotient = (((49152 as i32)) as u32);
__init[8].mpll.remainder = (0 as u32);
__init[8].mpll.denominator = (((1 as i32)) as u32);
__init[8].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[8].mpll.vco_freq = (((2 as i32)) as u32);
__init[8].mpll.clk_pat = (0 as u32);
__init[8].mpll.rxvcosel = (((4 as i32)) as u32);
__init[8].mpll.cp_int_holder = (((13 as i32)) as u32);
__init[8].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[9].clk = (((99000 as i32)) as u32);
__init[9].mpll.multiplier = (((174 as i32)) as u32);
__init[9].mpll.quotient = (((8192 as i32)) as u32);
__init[9].mpll.remainder = (0 as u32);
__init[9].mpll.denominator = (((1 as i32)) as u32);
__init[9].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[9].mpll.vco_freq = (((2 as i32)) as u32);
__init[9].mpll.clk_pat = (0 as u32);
__init[9].mpll.rxvcosel = (((4 as i32)) as u32);
__init[9].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[9].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[10].clk = (((108000 as i32)) as u32);
__init[10].mpll.multiplier = (((192 as i32)) as u32);
__init[10].mpll.quotient = (((32768 as i32)) as u32);
__init[10].mpll.remainder = (0 as u32);
__init[10].mpll.denominator = (((1 as i32)) as u32);
__init[10].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[10].mpll.vco_freq = (((2 as i32)) as u32);
__init[10].mpll.clk_pat = (0 as u32);
__init[10].mpll.rxvcosel = (((3 as i32)) as u32);
__init[10].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[10].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[11].clk = (((118800 as i32)) as u32);
__init[11].mpll.multiplier = (((214 as i32)) as u32);
__init[11].mpll.quotient = (((49152 as i32)) as u32);
__init[11].mpll.remainder = (0 as u32);
__init[11].mpll.denominator = (((1 as i32)) as u32);
__init[11].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[11].mpll.vco_freq = (((2 as i32)) as u32);
__init[11].mpll.clk_pat = (0 as u32);
__init[11].mpll.rxvcosel = (((3 as i32)) as u32);
__init[11].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[11].mpll.cp_prop_holder = (((18 as i32)) as u32);
__init[12].clk = (((148500 as i32)) as u32);
__init[12].mpll.multiplier = (((122 as i32)) as u32);
__init[12].mpll.quotient = (((22528 as i32)) as u32);
__init[12].mpll.remainder = (0 as u32);
__init[12].mpll.denominator = (((1 as i32)) as u32);
__init[12].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[12].mpll.vco_freq = (((3 as i32)) as u32);
__init[12].mpll.clk_pat = (0 as u32);
__init[12].mpll.rxvcosel = (((4 as i32)) as u32);
__init[12].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[12].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[13].clk = (((165000 as i32)) as u32);
__init[13].mpll.multiplier = (((138 as i32)) as u32);
__init[13].mpll.quotient = (((61440 as i32)) as u32);
__init[13].mpll.remainder = (0 as u32);
__init[13].mpll.denominator = (((1 as i32)) as u32);
__init[13].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[13].mpll.vco_freq = (((3 as i32)) as u32);
__init[13].mpll.clk_pat = (0 as u32);
__init[13].mpll.rxvcosel = (((4 as i32)) as u32);
__init[13].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[13].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[14].clk = (((185625 as i32)) as u32);
__init[14].mpll.multiplier = (((160 as i32)) as u32);
__init[14].mpll.quotient = (((44544 as i32)) as u32);
__init[14].mpll.remainder = (0 as u32);
__init[14].mpll.denominator = (((1 as i32)) as u32);
__init[14].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[14].mpll.vco_freq = (((2 as i32)) as u32);
__init[14].mpll.clk_pat = (0 as u32);
__init[14].mpll.rxvcosel = (((4 as i32)) as u32);
__init[14].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[14].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[15].clk = (((198000 as i32)) as u32);
__init[15].mpll.multiplier = (((174 as i32)) as u32);
__init[15].mpll.quotient = (((8192 as i32)) as u32);
__init[15].mpll.remainder = (0 as u32);
__init[15].mpll.denominator = (((1 as i32)) as u32);
__init[15].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[15].mpll.vco_freq = (((2 as i32)) as u32);
__init[15].mpll.clk_pat = (0 as u32);
__init[15].mpll.rxvcosel = (((4 as i32)) as u32);
__init[15].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[15].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[16].clk = (((297000 as i32)) as u32);
__init[16].mpll.multiplier = (((122 as i32)) as u32);
__init[16].mpll.quotient = (((22528 as i32)) as u32);
__init[16].mpll.remainder = (0 as u32);
__init[16].mpll.denominator = (((1 as i32)) as u32);
__init[16].mpll.tx_clk_div = (((1 as i32)) as u32);
__init[16].mpll.vco_freq = (((3 as i32)) as u32);
__init[16].mpll.clk_pat = (0 as u32);
__init[16].mpll.rxvcosel = (((4 as i32)) as u32);
__init[16].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[16].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[17].clk = (((371250 as i32)) as u32);
__init[17].mpll.multiplier = (((160 as i32)) as u32);
__init[17].mpll.quotient = (((44544 as i32)) as u32);
__init[17].mpll.remainder = (0 as u32);
__init[17].mpll.denominator = (((1 as i32)) as u32);
__init[17].mpll.tx_clk_div = (((1 as i32)) as u32);
__init[17].mpll.vco_freq = (((2 as i32)) as u32);
__init[17].mpll.clk_pat = (((1 as i32)) as u32);
__init[17].mpll.rxvcosel = (((4 as i32)) as u32);
__init[17].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[17].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[18].clk = (((396000 as i32)) as u32);
__init[18].mpll.multiplier = (((174 as i32)) as u32);
__init[18].mpll.quotient = (((8192 as i32)) as u32);
__init[18].mpll.remainder = (0 as u32);
__init[18].mpll.denominator = (((1 as i32)) as u32);
__init[18].mpll.tx_clk_div = (((1 as i32)) as u32);
__init[18].mpll.vco_freq = (((2 as i32)) as u32);
__init[18].mpll.clk_pat = (((1 as i32)) as u32);
__init[18].mpll.rxvcosel = (((4 as i32)) as u32);
__init[18].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[18].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[19].clk = (((495000 as i32)) as u32);
__init[19].mpll.multiplier = (((224 as i32)) as u32);
__init[19].mpll.quotient = (((59392 as i32)) as u32);
__init[19].mpll.remainder = (0 as u32);
__init[19].mpll.denominator = (((1 as i32)) as u32);
__init[19].mpll.tx_clk_div = (((1 as i32)) as u32);
__init[19].mpll.vco_freq = (((2 as i32)) as u32);
__init[19].mpll.clk_pat = (((1 as i32)) as u32);
__init[19].mpll.rxvcosel = (((3 as i32)) as u32);
__init[19].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[19].mpll.cp_prop_holder = (((18 as i32)) as u32);
__init[20].clk = (((594000 as i32)) as u32);
__init[20].mpll.multiplier = (((122 as i32)) as u32);
__init[20].mpll.quotient = (((22528 as i32)) as u32);
__init[20].mpll.remainder = (0 as u32);
__init[20].mpll.denominator = (((1 as i32)) as u32);
__init[20].mpll.tx_clk_div = (0 as u32);
__init[20].mpll.vco_freq = (((3 as i32)) as u32);
__init[20].mpll.clk_pat = (((1 as i32)) as u32);
__init[20].mpll.rxvcosel = (((4 as i32)) as u32);
__init[20].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[20].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init } };
    pub static mpll_list_dc: [hdmi_pll_snps_mpll_wrapper; 18] = unsafe { { let mut __init: [hdmi_pll_snps_mpll_wrapper; 18] = core::mem::zeroed();
__init[0].clk = (((25200 as i32)) as u32);
__init[0].mpll.multiplier = (((98 as i32)) as u32);
__init[0].mpll.quotient = (((40960 as i32)) as u32);
__init[0].mpll.remainder = (0 as u32);
__init[0].mpll.denominator = (((1 as i32)) as u32);
__init[0].mpll.tx_clk_div = (((4 as i32)) as u32);
__init[0].mpll.vco_freq = (((3 as i32)) as u32);
__init[0].mpll.clk_pat = (0 as u32);
__init[0].mpll.rxvcosel = (((4 as i32)) as u32);
__init[0].mpll.cp_int_holder = (((13 as i32)) as u32);
__init[0].mpll.cp_prop_holder = (((16 as i32)) as u32);
__init[1].clk = (((27000 as i32)) as u32);
__init[1].mpll.multiplier = (((108 as i32)) as u32);
__init[1].mpll.quotient = (((20480 as i32)) as u32);
__init[1].mpll.remainder = (0 as u32);
__init[1].mpll.denominator = (((1 as i32)) as u32);
__init[1].mpll.tx_clk_div = (((4 as i32)) as u32);
__init[1].mpll.vco_freq = (((3 as i32)) as u32);
__init[1].mpll.clk_pat = (0 as u32);
__init[1].mpll.rxvcosel = (((4 as i32)) as u32);
__init[1].mpll.cp_int_holder = (((13 as i32)) as u32);
__init[1].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[2].clk = (((54000 as i32)) as u32);
__init[2].mpll.multiplier = (((108 as i32)) as u32);
__init[2].mpll.quotient = (((20480 as i32)) as u32);
__init[2].mpll.remainder = (0 as u32);
__init[2].mpll.denominator = (((1 as i32)) as u32);
__init[2].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[2].mpll.vco_freq = (((3 as i32)) as u32);
__init[2].mpll.clk_pat = (0 as u32);
__init[2].mpll.rxvcosel = (((4 as i32)) as u32);
__init[2].mpll.cp_int_holder = (((13 as i32)) as u32);
__init[2].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[3].clk = (((59400 as i32)) as u32);
__init[3].mpll.multiplier = (((122 as i32)) as u32);
__init[3].mpll.quotient = (((22528 as i32)) as u32);
__init[3].mpll.remainder = (0 as u32);
__init[3].mpll.denominator = (((1 as i32)) as u32);
__init[3].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[3].mpll.vco_freq = (((3 as i32)) as u32);
__init[3].mpll.clk_pat = (0 as u32);
__init[3].mpll.rxvcosel = (((4 as i32)) as u32);
__init[3].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[3].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[4].clk = (((72000 as i32)) as u32);
__init[4].mpll.multiplier = (((154 as i32)) as u32);
__init[4].mpll.quotient = (((49152 as i32)) as u32);
__init[4].mpll.remainder = (0 as u32);
__init[4].mpll.denominator = (((1 as i32)) as u32);
__init[4].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[4].mpll.vco_freq = (((2 as i32)) as u32);
__init[4].mpll.clk_pat = (0 as u32);
__init[4].mpll.rxvcosel = (((4 as i32)) as u32);
__init[4].mpll.cp_int_holder = (((13 as i32)) as u32);
__init[4].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[5].clk = (((74250 as i32)) as u32);
__init[5].mpll.multiplier = (((160 as i32)) as u32);
__init[5].mpll.quotient = (((44544 as i32)) as u32);
__init[5].mpll.remainder = (0 as u32);
__init[5].mpll.denominator = (((1 as i32)) as u32);
__init[5].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[5].mpll.vco_freq = (((2 as i32)) as u32);
__init[5].mpll.clk_pat = (0 as u32);
__init[5].mpll.rxvcosel = (((4 as i32)) as u32);
__init[5].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[5].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[6].clk = (((82500 as i32)) as u32);
__init[6].mpll.multiplier = (((182 as i32)) as u32);
__init[6].mpll.quotient = (((27648 as i32)) as u32);
__init[6].mpll.remainder = (0 as u32);
__init[6].mpll.denominator = (((1 as i32)) as u32);
__init[6].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[6].mpll.vco_freq = (((2 as i32)) as u32);
__init[6].mpll.clk_pat = (0 as u32);
__init[6].mpll.rxvcosel = (((3 as i32)) as u32);
__init[6].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[6].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[7].clk = (((90000 as i32)) as u32);
__init[7].mpll.multiplier = (((202 as i32)) as u32);
__init[7].mpll.quotient = (((12288 as i32)) as u32);
__init[7].mpll.remainder = (0 as u32);
__init[7].mpll.denominator = (((1 as i32)) as u32);
__init[7].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[7].mpll.vco_freq = (((2 as i32)) as u32);
__init[7].mpll.clk_pat = (0 as u32);
__init[7].mpll.rxvcosel = (((3 as i32)) as u32);
__init[7].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[7].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[8].clk = (((99000 as i32)) as u32);
__init[8].mpll.multiplier = (((224 as i32)) as u32);
__init[8].mpll.quotient = (((59392 as i32)) as u32);
__init[8].mpll.remainder = (0 as u32);
__init[8].mpll.denominator = (((1 as i32)) as u32);
__init[8].mpll.tx_clk_div = (((3 as i32)) as u32);
__init[8].mpll.vco_freq = (((2 as i32)) as u32);
__init[8].mpll.clk_pat = (0 as u32);
__init[8].mpll.rxvcosel = (((3 as i32)) as u32);
__init[8].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[8].mpll.cp_prop_holder = (((18 as i32)) as u32);
__init[9].clk = (((108000 as i32)) as u32);
__init[9].mpll.multiplier = (((108 as i32)) as u32);
__init[9].mpll.quotient = (((20480 as i32)) as u32);
__init[9].mpll.remainder = (0 as u32);
__init[9].mpll.denominator = (((1 as i32)) as u32);
__init[9].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[9].mpll.vco_freq = (((3 as i32)) as u32);
__init[9].mpll.clk_pat = (0 as u32);
__init[9].mpll.rxvcosel = (((4 as i32)) as u32);
__init[9].mpll.cp_int_holder = (((13 as i32)) as u32);
__init[9].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[10].clk = (((118800 as i32)) as u32);
__init[10].mpll.multiplier = (((122 as i32)) as u32);
__init[10].mpll.quotient = (((22528 as i32)) as u32);
__init[10].mpll.remainder = (0 as u32);
__init[10].mpll.denominator = (((1 as i32)) as u32);
__init[10].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[10].mpll.vco_freq = (((3 as i32)) as u32);
__init[10].mpll.clk_pat = (0 as u32);
__init[10].mpll.rxvcosel = (((4 as i32)) as u32);
__init[10].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[10].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[11].clk = (((148500 as i32)) as u32);
__init[11].mpll.multiplier = (((160 as i32)) as u32);
__init[11].mpll.quotient = (((44544 as i32)) as u32);
__init[11].mpll.remainder = (0 as u32);
__init[11].mpll.denominator = (((1 as i32)) as u32);
__init[11].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[11].mpll.vco_freq = (((2 as i32)) as u32);
__init[11].mpll.clk_pat = (0 as u32);
__init[11].mpll.rxvcosel = (((4 as i32)) as u32);
__init[11].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[11].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[12].clk = (((165000 as i32)) as u32);
__init[12].mpll.multiplier = (((182 as i32)) as u32);
__init[12].mpll.quotient = (((27648 as i32)) as u32);
__init[12].mpll.remainder = (0 as u32);
__init[12].mpll.denominator = (((1 as i32)) as u32);
__init[12].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[12].mpll.vco_freq = (((2 as i32)) as u32);
__init[12].mpll.clk_pat = (0 as u32);
__init[12].mpll.rxvcosel = (((3 as i32)) as u32);
__init[12].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[12].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[13].clk = (((185625 as i32)) as u32);
__init[13].mpll.multiplier = (((208 as i32)) as u32);
__init[13].mpll.quotient = (((55680 as i32)) as u32);
__init[13].mpll.remainder = (0 as u32);
__init[13].mpll.denominator = (((1 as i32)) as u32);
__init[13].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[13].mpll.vco_freq = (((2 as i32)) as u32);
__init[13].mpll.clk_pat = (0 as u32);
__init[13].mpll.rxvcosel = (((3 as i32)) as u32);
__init[13].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[13].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[14].clk = (((198000 as i32)) as u32);
__init[14].mpll.multiplier = (((224 as i32)) as u32);
__init[14].mpll.quotient = (((59392 as i32)) as u32);
__init[14].mpll.remainder = (0 as u32);
__init[14].mpll.denominator = (((1 as i32)) as u32);
__init[14].mpll.tx_clk_div = (((2 as i32)) as u32);
__init[14].mpll.vco_freq = (((2 as i32)) as u32);
__init[14].mpll.clk_pat = (0 as u32);
__init[14].mpll.rxvcosel = (((3 as i32)) as u32);
__init[14].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[14].mpll.cp_prop_holder = (((18 as i32)) as u32);
__init[15].clk = (((297000 as i32)) as u32);
__init[15].mpll.multiplier = (((160 as i32)) as u32);
__init[15].mpll.quotient = (((44544 as i32)) as u32);
__init[15].mpll.remainder = (0 as u32);
__init[15].mpll.denominator = (((1 as i32)) as u32);
__init[15].mpll.tx_clk_div = (((1 as i32)) as u32);
__init[15].mpll.vco_freq = (((2 as i32)) as u32);
__init[15].mpll.clk_pat = (((1 as i32)) as u32);
__init[15].mpll.rxvcosel = (((4 as i32)) as u32);
__init[15].mpll.cp_int_holder = (((12 as i32)) as u32);
__init[15].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[16].clk = (((371250 as i32)) as u32);
__init[16].mpll.multiplier = (((208 as i32)) as u32);
__init[16].mpll.quotient = (((55680 as i32)) as u32);
__init[16].mpll.remainder = (0 as u32);
__init[16].mpll.denominator = (((1 as i32)) as u32);
__init[16].mpll.tx_clk_div = (((1 as i32)) as u32);
__init[16].mpll.vco_freq = (((2 as i32)) as u32);
__init[16].mpll.clk_pat = (((1 as i32)) as u32);
__init[16].mpll.rxvcosel = (((3 as i32)) as u32);
__init[16].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[16].mpll.cp_prop_holder = (((17 as i32)) as u32);
__init[17].clk = (((396000 as i32)) as u32);
__init[17].mpll.multiplier = (((224 as i32)) as u32);
__init[17].mpll.quotient = (((59392 as i32)) as u32);
__init[17].mpll.remainder = (0 as u32);
__init[17].mpll.denominator = (((1 as i32)) as u32);
__init[17].mpll.tx_clk_div = (((1 as i32)) as u32);
__init[17].mpll.vco_freq = (((2 as i32)) as u32);
__init[17].mpll.clk_pat = (((1 as i32)) as u32);
__init[17].mpll.rxvcosel = (((3 as i32)) as u32);
__init[17].mpll.cp_int_holder = (((11 as i32)) as u32);
__init[17].mpll.cp_prop_holder = (((18 as i32)) as u32);
__init } };
    pub static hdmi_phy_pll_clk_ops: clk_ops = unsafe { { let mut __init: clk_ops = core::mem::zeroed();
__init.recalc_rate = Some(hdmi_pll_vco_div_clk_recalc_rate);
__init.determine_rate = Some(hdmi_pll_vco_div_clk_determine_rate);
__init } };
    pub static mut phy_pll_clks: [clk_init_data; 1] = unsafe { { let mut __init: [clk_init_data; 1] = core::mem::zeroed();
__init[0].name = ((b"_phy_pll_clk\0".as_ptr()) as *const u8);
__init[0].ops = (((&raw const (hdmi_phy_pll_clk_ops))) as *const clk_ops);
__init } };
}
use __globals::mpll_list;
use __globals::mpll_list_dc;
use __globals::hdmi_phy_pll_clk_ops;
use __globals::phy_pll_clks;

// source line 141
unsafe extern "C" fn hdmi_pll_snps_mpll_lut_decoder(mut pclk_khz: u32, mut bpp: u32) -> *const hdmi_pll_snps_mpll {
    let mut mpll: *const hdmi_pll_snps_mpll = (core::ptr::null_mut::<core::ffi::c_void>() as *const hdmi_pll_snps_mpll);
    let mut arr: *const hdmi_pll_snps_mpll_wrapper = (((&raw const (mpll_list))) as *const hdmi_pll_snps_mpll_wrapper);
    let mut i: i32 = 0 as i32;
    let mut arr_size: i32 = (((21 as u64)) as i32);
    if ((bpp) == ((((30 as i32)) as u32))) {
        arr = (((&raw const (mpll_list_dc))) as *const hdmi_pll_snps_mpll_wrapper);
        arr_size = (((18 as u64)) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (arr_size))) { break '__kf_loop_1; }
            if ((pclk_khz) == (((*(arr).wrapping_offset((i) as isize))).clk)) {
                mpll = (((&raw const ((*(arr).wrapping_offset((i) as isize))).mpll)) as *const hdmi_pll_snps_mpll);
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]pclk: %u entry: %i\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(arr).wrapping_offset((i) as isize))).clk, i);
                    } else {
                        (0 as i32);
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    return mpll;
}

// source line 165
#[inline(always)]
unsafe extern "C" fn hdmi_pll_snps_operation(mut value: u32, mut val: u32, mut op: i32) -> u32 {
    match ((op) as i128) {
        2 => '__kf_sw_1: {
            return ((value) | (val));
        },
        3 => '__kf_sw_1: {
            return ((value) & ((!(val))));
        },
        _ => '__kf_sw_1: {
            return val;
        },
    }
    0 as u32
}

// source line 178
#[inline(always)]
unsafe extern "C" fn HDMI_PLL_CFG_REG(mut pll: *mut hdmi_pll, mut off: u32, mut val: u32, mut op: i32) {
    let mut reg_val: u32 = readl_relaxed((((((((*((*(pll)).io_data)).io).base) as *mut u8).wrapping_offset((off) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    reg_val = hdmi_pll_snps_operation(reg_val, val, op);
    writel_relaxed(reg_val, (((((((*((*(pll)).io_data)).io).base) as *mut u8).wrapping_offset((off) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 188
unsafe extern "C" fn hdmi_pll_snps_mpll_config(mut pll: *mut hdmi_pll) {
    let mut mpll: *mut hdmi_pll_snps_mpll = (((*(pll)).mpll) as *mut hdmi_pll_snps_mpll);
    HDMI_PLL_CFG_REG(pll, (((32 as i32)) as u32), (((*(mpll)).rxvcosel) << (((4 as i32)) as u32)), (2 as i32));
    HDMI_PLL_CFG_REG(pll, (((28 as i32)) as u32), (((68 as i32)) as u32), (2 as i32));
    HDMI_PLL_CFG_REG(pll, (((24 as i32)) as u32), (((5 as i32)) as u32), (1 as i32));
}

// source line 200
unsafe extern "C" fn hdmi_pll_snps_mpll_mnd_config(mut pll: *mut hdmi_pll) {
    let mut mpll: *mut hdmi_pll_snps_mpll = (((*(pll)).mpll) as *mut hdmi_pll_snps_mpll);
    let mut offset: u32 = (((100 as i32)) as u32);
    if (*((*(pll)).parser)).alternate_pll {
        offset = (0 as u32);
    }
    HDMI_PLL_CFG_REG(pll, (((((160 as i32)) as u32)).wrapping_add(offset)), (((*(mpll)).cp_int_holder) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((168 as i32)) as u32)).wrapping_add(offset)), (((*(mpll)).cp_prop_holder) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((120 as i32)) as u32)).wrapping_add(offset)), (((1 as u64)) as u32), (2 as i32));
    HDMI_PLL_CFG_REG(pll, (((((128 as i32)) as u32)).wrapping_add(offset)), (((*(mpll)).multiplier) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((132 as i32)) as u32)).wrapping_add(offset)), (((((*(mpll)).multiplier) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((120 as i32)) as u32)).wrapping_add(offset)), (((4 as u64)) as u32), (2 as i32));
    HDMI_PLL_CFG_REG(pll, (((((144 as i32)) as u32)).wrapping_add(offset)), (((*(mpll)).quotient) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((148 as i32)) as u32)).wrapping_add(offset)), (((((*(mpll)).quotient) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((152 as i32)) as u32)).wrapping_add(offset)), (((*(mpll)).remainder) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((156 as i32)) as u32)).wrapping_add(offset)), (((((*(mpll)).remainder) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((136 as i32)) as u32)).wrapping_add(offset)), (((*(mpll)).denominator) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((140 as i32)) as u32)).wrapping_add(offset)), (((((*(mpll)).denominator) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((124 as i32)) as u32)).wrapping_add(offset)), (((*(mpll)).tx_clk_div) & ((((7 as i32)) as u32))), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((176 as i32)) as u32)).wrapping_add(offset)), (((130 as i32)) as u32), (1 as i32));
    HDMI_PLL_CFG_REG(pll, (((((120 as i32)) as u32)).wrapping_add(offset)), (((64 as u64)) as u32), (3 as i32));
    HDMI_PLL_CFG_REG(pll, (((((120 as i32)) as u32)).wrapping_add(offset)), (((((*(mpll)).vco_freq) & ((((3 as i32)) as u32)))) << (((3 as i32)) as u32)), (2 as i32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d][OK]\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
}

// source line 258
unsafe extern "C" fn hdmi_pll_snps_clk_pattern_en(mut pll: *mut hdmi_pll, mut enable: bool) {
    let mut operation: i32 = (3 as i32);
    if enable {
        operation = (1 as i32);
    }
    HDMI_PLL_CFG_REG(pll, (((552 as i32)) as u32), (((2 as u64)) as u32), operation);
}

// source line 270
unsafe extern "C" fn hdmi_pll_snps_mpll_calculator(mut pll: *mut hdmi_pll, mut clock_khz: u32) -> i32 {
    let mut max_unscrambled_clk: u32 = (((340000.0 as f64)) as u32);
    let mut bit_rate_multiplier: i64 = (((1000 as i32)) as i64);
    let mut bit_rate_divider: i64 = (((1000 as i32)) as i64);
    let mut cp_int_param: [i64; 3] = { let mut __init: [i64; 3] = core::mem::zeroed();
__init[0] = (((4524 as i32)) as i64);
__init[1] = ((((679588 as i32)).wrapping_neg()) as i64);
__init[2] = (((30860643 as i32)) as i64);
__init };
    let mut cp_prop_param: [i64; 3] = { let mut __init: [i64; 3] = core::mem::zeroed();
__init[0] = (((8023 as i32)) as i64);
__init[1] = ((((1160252 as i32)).wrapping_neg()) as i64);
__init[2] = (((51717042 as i32)) as i64);
__init };
    let mut gmult: u64 = (((10000.0 as f64)) as u64);
    let mut expon: i64 = 0 as i64;
    let mut base_rate: i64 = 0 as i64;
    let mut bit_rate: i64 = 0 as i64;
    let mut ref_clk: i64 = 0 as i64;
    let mut ref_clk_int: i64 = 0 as i64;
    let mut ref_clk_div: i64 = 0 as i64;
    let mut aux0: u64 = 0 as u64;
    let mut aux1: u64 = 0 as u64;
    let mut aux2: u64 = 0 as u64;
    let mut vco_freq: u64 = 0 as u64;
    let mut utemp: u64 = 0 as u64;
    let mut utemp2: u64 = 0 as u64;
    let mut multiplier: u64 = 0 as u64;
    let mut f_rx_vco: u64 = 0 as u64;
    let mut stemp: i64 = 0 as i64;
    let mut stemp2: i64 = 0 as i64;
    let mut stemp3: i64 = 0 as i64;
    let mut choice1: i32 = 0 as i32;
    let mut ref_ana_mpll_div: i32 = 0 as i32;
    let mut precision3: i64 = (((1000.0 as f64)) as i64);
    let mut precision6: i64 = (((1000000.0 as f64)) as i64);
    let mut mpll: *mut hdmi_pll_snps_mpll = (((*(pll)).mpll) as *mut hdmi_pll_snps_mpll);
    if ((clock_khz) > (max_unscrambled_clk)) {
        (*(mpll)).clk_pat = (((1 as i32)) as u32);
    } else {
        (*(mpll)).clk_pat = (0 as u32);
    }
    base_rate = ((((((clock_khz) as u64)).wrapping_mul(gmult))) as i64);
    utemp = (({ let __a: i64 = ((((bit_rate_multiplier).wrapping_add(bit_rate_divider))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = bit_rate_divider; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    bit_rate = ((((((((clock_khz) as u64)).wrapping_mul(gmult))).wrapping_mul((({ let __a: i64 = ((((bit_rate_multiplier).wrapping_add(bit_rate_divider))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = bit_rate_divider; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)))) as i64);
    ref_clk = (((((38.4 as f64)) * ((1000000.0 as f64)))) as i64);
    choice1 = ((1 as i32)).wrapping_neg();
    ref_ana_mpll_div = { let mut __UNIQUE_ID_x__666: i32 = choice1;
let mut __UNIQUE_ID_y__667: i32 = (0 as i32);
(if ((__UNIQUE_ID_x__666) > (__UNIQUE_ID_y__667)) { __UNIQUE_ID_x__666 } else { __UNIQUE_ID_y__667 }) };
    ref_clk_div = (((((1 as u64)) << ((ref_ana_mpll_div) as u32))) as i64);
    ref_clk_int = { let __a: i64 = ((((ref_clk).wrapping_add(ref_clk_div))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = ref_clk_div; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    utemp = (((4999999000.0 as f64)) as u64);
    expon = (((({ let mut __x: u64 = utemp;
let mut __d: i64 = base_rate;
{ let __a: u64 = ((__x).wrapping_add((({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64))); let __b: u64 = ((__d) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } }).wrapping_sub((((1 as i32)) as u64)))) as i64);
    if ((expon) > ((0 as i64))) {
        expon = ((__ilog2_u64(((expon) as u64))) as i64);
    } else {
        expon = ((((1 as i32)).wrapping_neg()) as i64);
    }
    if ((expon) >= ((0 as i64))) {
        vco_freq = ((((base_rate) as u64)).wrapping_mul((((1 as u64)) << ((expon) as u32))));
    } else {
        vco_freq = ((((base_rate) >> (((1 as i32)) as u32))) as u64);
    }
    multiplier = { let __a: u64 = ((((vco_freq).wrapping_add(((ref_clk_int) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = ((ref_clk_int) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    multiplier = (((((2 as i32)) as u64)).wrapping_mul(((((multiplier).wrapping_sub((((16 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))));
    (*(mpll)).multiplier = ((multiplier) as u32);
    utemp = (((6000000000.0 as f64)) as u64);
    f_rx_vco = { let __a: u64 = ((((utemp).wrapping_add(((bit_rate) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = ((bit_rate) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    f_rx_vco = ((__ilog2_u64(f_rx_vco)) as u64);
    f_rx_vco = ((((bit_rate) as u64)).wrapping_mul((((1 as u64)) << ((f_rx_vco) as u32))));
    utemp = (((4000000000.0 as f64)) as u64);
    if ((f_rx_vco) < (utemp)) {
        { let __old = f_rx_vco; let __nv = __old.wrapping_mul((((2 as i32)) as u64)); f_rx_vco = __nv; __nv };
    }
    utemp = (((5000000000.0 as f64)) as u64);
    if ((f_rx_vco) > (utemp)) {
        (*(mpll)).rxvcosel = (((4 as i32)) as u32);
    } else {
        (*(mpll)).rxvcosel = (((3 as i32)) as u32);
    }
    if ((expon) >= ((0 as i64))) {
        utemp = ((((bit_rate) as u64)).wrapping_mul((((1 as u64)) << ((expon) as u32))));
    } else {
        utemp = ((((bit_rate) >> (((1 as i32)) as u32))) as u64);
    }
    { let __old = utemp; let __nv = __old.wrapping_mul(((precision6) as u64)); utemp = __nv; __nv };
    utemp = { let __a: u64 = ((((utemp).wrapping_add(((ref_clk_int) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = ((ref_clk_int) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    aux0 = ((utemp).wrapping_sub(((((((multiplier) >> (((1 as i32)) as u32))).wrapping_add((((16 as i32)) as u64)))).wrapping_mul(((precision6) as u64)))));
    (*(mpll)).quotient = (({ let __a: u64 = ((aux0).wrapping_mul((65536 as u64))); let __b: u64 = ((precision6) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    aux1 = ((((ref_clk_int).wrapping_mul(bit_rate_divider))) as u64);
    if ((expon) >= ((0 as i64))) {
        aux2 = ((((bit_rate) as u64)).wrapping_mul((((1 as u64)) << ((expon) as u32))));
    } else {
        aux2 = ((((bit_rate) >> (((1 as i32)) as u32))) as u64);
    }
    { let __old = aux2; let __nv = __old.wrapping_mul(((bit_rate_divider) as u64)); aux2 = __nv; __nv };
    utemp = ((((((multiplier) >> (((1 as i32)) as u32))).wrapping_add((((16 as i32)) as u64)))).wrapping_mul(aux1));
    aux2 = ((((((aux2).wrapping_sub(utemp))).wrapping_mul((65536 as u64)))).wrapping_sub((((((*(mpll)).quotient) as u64)).wrapping_mul(aux1))));
    if ((aux2) == ((0 as u64))) {
        (*(mpll)).remainder = (0 as u32);
        (*(mpll)).denominator = (((1 as i32)) as u32);
    } else {
        (*(mpll)).remainder = (({ let __a: u64 = ((((aux2).wrapping_add(gcd(aux1, aux2)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = gcd(aux1, aux2); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        (*(mpll)).denominator = (({ let __a: u64 = ((((aux1).wrapping_add(gcd(aux1, aux2)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = gcd(aux1, aux2); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    }
    utemp = { let __a: u64 = ((((vco_freq).wrapping_add(((base_rate) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = ((base_rate) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(mpll)).tx_clk_div = ((__ilog2_u64(((utemp).wrapping_mul((((2 as i32)) as u64))))) as u32);
    utemp = (((3389000000.0 as f64)) as u64);
    utemp2 = (((5000000000.0 as f64)) as u64);
    if ((vco_freq) <= (utemp)) {
        (*(mpll)).vco_freq = (((2 as i32)) as u32);
    } else {
        if ((vco_freq) < (utemp2)) {
            (*(mpll)).vco_freq = (((3 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]bit_rate and vco_freq combination not supported: %llu\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_mpll_calculator\0".as_ptr()) as *const u8), (*(get_current())).pid, vco_freq) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    stemp = (((((38.4 as f64)) * (((precision3) as f64)))) as i64);
    stemp = (({ let mut __x: i64 = stemp;
let mut __d: u64 = (((1 as u64)) << ((ref_ana_mpll_div) as u32));
{ let __a: u64 = ((((__x) as u64)).wrapping_add({ let __a: u64 = __d; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })); let __b: u64 = __d; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } }) as i64);
    stemp2 = ((((stemp).wrapping_mul(stemp))).wrapping_mul((*((((&raw mut (cp_int_param))) as *const i64)).wrapping_offset(((0 as i32)) as isize))));
    stemp2 = { let mut __x: i64 = stemp2;
let mut __d: i64 = precision6;
(if ((false) || (((((__x) > ((0 as i64)))) == (((__d) > ((0 as i64))))))) { { let __a: i64 = ((__x).wrapping_add({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i64 = __d; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: i64 = ((__x).wrapping_sub({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i64 = __d; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } }) };
    stemp3 = ((stemp).wrapping_mul((*((((&raw mut (cp_int_param))) as *const i64)).wrapping_offset(((1 as i32)) as isize))));
    { let __old = stemp3; let __nv = { let __b: i64 = precision3; if __b == 0 || (__old == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; stemp3 = __nv; __nv };
    { let __old = stemp3; let __nv = __old.wrapping_add((*((((&raw mut (cp_int_param))) as *const i64)).wrapping_offset(((2 as i32)) as isize))); stemp3 = __nv; __nv };
    { let __old = stemp3; let __nv = __old.wrapping_add(stemp2); stemp3 = __nv; __nv };
    (*(mpll)).cp_int_holder = (({ let mut __x: i64 = stemp3;
let mut __d: i64 = precision6;
(if ((false) || (((((__x) > ((0 as i64)))) == (((__d) > ((0 as i64))))))) { { let __a: i64 = ((__x).wrapping_add({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i64 = __d; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: i64 = ((__x).wrapping_sub({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i64 = __d; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } }) }) as u32);
    stemp2 = ((((stemp).wrapping_mul(stemp))).wrapping_mul((*((((&raw mut (cp_prop_param))) as *const i64)).wrapping_offset(((0 as i32)) as isize))));
    stemp2 = { let mut __x: i64 = stemp2;
let mut __d: i64 = precision6;
(if ((false) || (((((__x) > ((0 as i64)))) == (((__d) > ((0 as i64))))))) { { let __a: i64 = ((__x).wrapping_add({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i64 = __d; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: i64 = ((__x).wrapping_sub({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i64 = __d; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } }) };
    stemp3 = { let __a: i64 = ((stemp).wrapping_mul((*((((&raw mut (cp_prop_param))) as *const i64)).wrapping_offset(((1 as i32)) as isize)))); let __b: i64 = precision3; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = stemp3; let __nv = __old.wrapping_add(((stemp2).wrapping_add((*((((&raw mut (cp_prop_param))) as *const i64)).wrapping_offset(((2 as i32)) as isize))))); stemp3 = __nv; __nv };
    (*(mpll)).cp_prop_holder = (((({ let mut __x: i64 = stemp3;
let mut __d: i64 = precision6;
(if ((false) || (((((__x) > ((0 as i64)))) == (((__d) > ((0 as i64))))))) { { let __a: i64 = ((__x).wrapping_add({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i64 = __d; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: i64 = ((__x).wrapping_sub({ let __a: i64 = __d; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })); let __b: i64 = __d; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } }) }).wrapping_sub((((1 as i32)) as i64)))) as u32);
    return (0 as i32);
}

// source line 492
unsafe extern "C" fn hdmi_pll_vco_div_clk_recalc_rate(mut hw: *mut clk_hw, mut parent_rate: u64) -> u64 {
    let mut pll: *mut hdmi_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_pll);
    let mut pll_vco: *mut hdmi_pll_vco_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_pll_vco_clk);
    if (!(!(hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input parameters\0".as_ptr()) as *const u8), ((b"hdmi_pll_vco_div_clk_recalc_rate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    pll_vco = to_hdmi_vco_hw(hw);
    pll = (((*(pll_vco)).r#priv) as *mut hdmi_pll);
    return (*(pll)).vco_rate;
}

// source line 509
unsafe extern "C" fn hdmi_pll_vco_div_clk_determine_rate(mut hw: *mut clk_hw, mut req: *mut clk_rate_request) -> i32 {
    (*(req)).rate = hdmi_pll_vco_div_clk_recalc_rate(hw, (*(req)).best_parent_rate);
    return (0 as i32);
}

// source line 521
#[inline(always)]
unsafe extern "C" fn hdmi_pll_snps_set_rate(mut pll: *mut hdmi_pll) {
    hdmi_pll_snps_mpll_mnd_config(pll);
    clk_set_rate((*((*((*(pll)).clk_data)).clks).wrapping_offset(((0 as i32)) as isize)), (*(pll)).vco_rate);
}

// source line 540
unsafe extern "C" fn hdmi_pll_snps_configure(mut pll: *mut hdmi_pll, mut clock_khz: u32, mut bpp: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut lut_dec: *const hdmi_pll_snps_mpll = (core::ptr::null_mut::<core::ffi::c_void>() as *const hdmi_pll_snps_mpll);
    let mut mpll: *mut hdmi_pll_snps_mpll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_pll_snps_mpll);
    '__lbl_config: {
        rc = (0 as i32);
        lut_dec = hdmi_pll_snps_mpll_lut_decoder(clock_khz, bpp);
        if (!(!(lut_dec).is_null())) {
            { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]no valid mpll entry fall back to calculator\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_configure\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = hdmi_pll_snps_mpll_calculator(pll, clock_khz);
            if (!((rc) != 0)) {
                break '__lbl_config;
            } else {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pll calculation failed\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_configure\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                return rc;
            }
        } else {
            memcpy((*(pll)).mpll, ((lut_dec) as *const core::ffi::c_void), (40u64));
        }
        mpll = (((*(pll)).mpll) as *mut hdmi_pll_snps_mpll);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]TMDS: VCOFREQ|RXVCOSEL|TX_CLK_DIV|INT_HOLDER|PROP_HOLDER\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%u kHz: 0x%x|0x%x|0x%x|0x%x|0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, clock_khz, (*(mpll)).vco_freq, (*(mpll)).rxvcosel, (*(mpll)).tx_clk_div, (*(mpll)).cp_int_holder, (*(mpll)).cp_prop_holder);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]quotient: 0x%x|remainder: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mpll)).quotient, (*(mpll)).remainder);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]multiplier: 0x%x|denominator: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mpll)).multiplier, (*(mpll)).denominator);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]clk_pat: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mpll)).clk_pat);
            } else {
                (0 as i32);
            }
        }
    } // label: config
    hdmi_pll_snps_mpll_config(pll);
    (*(pll)).vco_rate = ((((clock_khz).wrapping_mul((((*(pll)).clk_factor) as u32)))) as u64);
    hdmi_pll_snps_set_rate(pll);
    return rc;
    0 as i32
}

// source line 587
unsafe extern "C" fn hdmi_pll_snps_prepare(mut pll: *mut hdmi_pll) -> i32 {
    if (!(!(pll).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi_pll_snps_clk_pattern_en(pll, ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 598
unsafe extern "C" fn hdmi_pll_snps_unprepare(mut pll: *mut hdmi_pll) -> i32 {
    if (!(!(pll).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_unprepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi_pll_snps_clk_pattern_en(pll, ((0 as i32)) != 0);
    (*(pll)).vco_rate = (0 as u64);
    return (0 as i32);
}

// source line 623
unsafe extern "C" fn hdmi_pll_get_clks(mut pll: *mut hdmi_pll) -> *mut hdmi_pll_vco_clk {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            snprintf((((&raw mut ((*((((&raw mut (*(pll)).pll_clks)) as *mut hdmi_pll_vco_clk)).wrapping_offset((i) as isize))).name)) as *mut u8), (((32 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (*(pll)).name, ((*((((&raw mut (phy_pll_clks))) as *mut clk_init_data)).wrapping_offset((i) as isize))).name);
            (((*((((&raw mut (*(pll)).pll_clks)) as *mut hdmi_pll_vco_clk)).wrapping_offset((i) as isize))).init_data).name = (((((&raw mut ((*((((&raw mut (*(pll)).pll_clks)) as *mut hdmi_pll_vco_clk)).wrapping_offset((i) as isize))).name)) as *mut u8)) as *const u8);
            (((*((((&raw mut (*(pll)).pll_clks)) as *mut hdmi_pll_vco_clk)).wrapping_offset((i) as isize))).init_data).ops = ((*((((&raw mut (phy_pll_clks))) as *mut clk_init_data)).wrapping_offset((i) as isize))).ops;
            (((*((((&raw mut (*(pll)).pll_clks)) as *mut hdmi_pll_vco_clk)).wrapping_offset((i) as isize))).hw).init = (((((&raw mut ((*((((&raw mut (*(pll)).pll_clks)) as *mut hdmi_pll_vco_clk)).wrapping_offset((i) as isize))).init_data)) as *mut clk_init_data)) as *const clk_init_data);
        }
    }
    return (((&raw mut (*(pll)).pll_clks)) as *mut hdmi_pll_vco_clk);
}

// source line 638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_pll_snps_register(mut pll: *mut hdmi_pll) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pll_clks: *mut hdmi_pll_vco_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_pll_vco_clk);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_clk_reg_fail: {
        '__lbl_err_clk_data: {
            '__lbl_err_clk: {
                rc = (0 as i32);
                if (!(!(pll).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input: %i\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_register\0".as_ptr()) as *const u8), (*(get_current())).pid, ((22 as i32)).wrapping_neg()) };
                    return ((22 as i32)).wrapping_neg();
                }
                pdev = (*(pll)).pdev;
                (*(pll)).mpll = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
                if (!(!((*(pll)).mpll).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]mpll memory allocation failed\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_register\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    return ((12 as i32)).wrapping_neg();
                }
                (*(pll)).clk_data = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut clk_onecell_data);
                if (!(!((*(pll)).clk_data).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pll clk data memory allocation failed\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_register\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_clk_data;
                }
                (*((*(pll)).clk_data)).clks = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((1 as i32)) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((1 as i32)) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut *mut clk);
                if (!(!((*((*(pll)).clk_data)).clks).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]clk memory allocation failed\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_register\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_clk;
                }
                { { { { let __lp = ((&raw mut (*(pll)).config)) as *mut Option<unsafe extern "C" fn(*mut hdmi_pll, u32, u32) -> i32>; let __v: Option<unsafe extern "C" fn(*mut hdmi_pll, u32, u32) -> i32> = Some(hdmi_pll_snps_configure); *__lp = __v; __v }; { let __lp = ((&raw mut (*(pll)).prepare)) as *mut Option<unsafe extern "C" fn(*mut hdmi_pll) -> i32>; let __v: Option<unsafe extern "C" fn(*mut hdmi_pll) -> i32> = Some(hdmi_pll_snps_prepare); *__lp = __v; __v } }; { let __lp = ((&raw mut (*(pll)).unprepare)) as *mut Option<unsafe extern "C" fn(*mut hdmi_pll) -> i32>; let __v: Option<unsafe extern "C" fn(*mut hdmi_pll) -> i32> = Some(hdmi_pll_snps_unprepare); *__lp = __v; __v } }; { let __lp = ((&raw mut (*((*(pll)).clk_data)).clk_num)) as *mut u32; let __v: u32 = (((1 as i32)) as u32); *__lp = __v; __v } };
                pll_clks = hdmi_pll_get_clks(pll);
                rc = hdmi_pll_clock_register_helper(pll, pll_clks, (1 as i32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Clock registration failed: %i\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_register\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                    break '__lbl_clk_reg_fail;
                }
                rc = of_clk_add_provider(((*(pdev)).dev).of_node, Some(of_clk_src_onecell_get), (((*(pll)).clk_data) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Clock add provider failed rc: %i\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_register\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                    break '__lbl_clk_reg_fail;
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]success\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
                return rc;
            } // label: err_clk
            kfree((((*(pll)).clk_data) as *const core::ffi::c_void));
        } // label: err_clk_data
        kfree((((*(pll)).mpll) as *const core::ffi::c_void));
    } // label: clk_reg_fail
    hdmi_pll_snps_unregister(pll);
    return rc;
    0 as i32
}

// source line 705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_pll_snps_unregister(mut pll: *mut hdmi_pll) {
    if (!(!(pll).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_pll_snps_unregister\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    kfree((((*(pll)).mpll) as *const core::ffi::c_void));
    kfree((((*((*(pll)).clk_data)).clks) as *const core::ffi::c_void));
    kfree((((*(pll)).clk_data) as *const core::ffi::c_void));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]complete\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
}

