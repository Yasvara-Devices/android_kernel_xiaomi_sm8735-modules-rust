// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_catalog
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_catalog.c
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
    pub static mut sde_hw_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-hw-version\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,hw-fence-sw-version\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut sde_prop: [sde_prop_type; 38] = unsafe { { let mut __init: [sde_prop_type; 38] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-len\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-sspp-linewidth\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-vig-sspp-linewidth\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((1 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-scaling-linewidth\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((1 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-mixer-linewidth\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((1 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-mixer-blendstages\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((1 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-wb-linewidth\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((1 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-wb-linewidth-linear\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((1 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-highest-bank-bit\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((5 as i32)) as u32);
__init[10].id = (((10 as i32)) as u8);
__init[10].prop_name = ((b"qcom,sde-ubwc-version\0".as_ptr()) as *mut u8);
__init[10].is_mandatory = (0 as u32);
__init[10].r#type = (((1 as i32)) as u32);
__init[11].id = (((11 as i32)) as u8);
__init[11].prop_name = ((b"qcom,sde-ubwc-static\0".as_ptr()) as *mut u8);
__init[11].is_mandatory = (0 as u32);
__init[11].r#type = (((1 as i32)) as u32);
__init[12].id = (((12 as i32)) as u8);
__init[12].prop_name = ((b"qcom,sde-ubwc-swizzle\0".as_ptr()) as *mut u8);
__init[12].is_mandatory = (0 as u32);
__init[12].r#type = (((1 as i32)) as u32);
__init[13].id = (((13 as i32)) as u8);
__init[13].prop_name = ((b"qcom,sde-qseed-sw-lib-rev\0".as_ptr()) as *mut u8);
__init[13].is_mandatory = (0 as u32);
__init[13].r#type = (((3 as i32)) as u32);
__init[14].id = (((14 as i32)) as u8);
__init[14].prop_name = ((b"qcom,sde-qseed-scalar-version\0".as_ptr()) as *mut u8);
__init[14].is_mandatory = (0 as u32);
__init[14].r#type = (((1 as i32)) as u32);
__init[15].id = (((15 as i32)) as u8);
__init[15].prop_name = ((b"qcom,sde-csc-type\0".as_ptr()) as *mut u8);
__init[15].is_mandatory = (0 as u32);
__init[15].r#type = (((3 as i32)) as u32);
__init[16].id = (((16 as i32)) as u8);
__init[16].prop_name = ((b"qcom,sde-panic-per-pipe\0".as_ptr()) as *mut u8);
__init[16].is_mandatory = (0 as u32);
__init[16].r#type = (0 as u32);
__init[17].id = (((17 as i32)) as u8);
__init[17].prop_name = ((b"qcom,sde-has-src-split\0".as_ptr()) as *mut u8);
__init[17].is_mandatory = (0 as u32);
__init[17].r#type = (0 as u32);
__init[18].id = (((18 as i32)) as u8);
__init[18].prop_name = ((b"qcom,sde-has-dim-layer\0".as_ptr()) as *mut u8);
__init[18].is_mandatory = (0 as u32);
__init[18].r#type = (0 as u32);
__init[19].id = (((19 as i32)) as u8);
__init[19].prop_name = ((b"qcom,sde-smart-dma-rev\0".as_ptr()) as *mut u8);
__init[19].is_mandatory = (0 as u32);
__init[19].r#type = (((3 as i32)) as u32);
__init[20].id = (((20 as i32)) as u8);
__init[20].prop_name = ((b"qcom,sde-has-idle-pc\0".as_ptr()) as *mut u8);
__init[20].is_mandatory = (0 as u32);
__init[20].r#type = (0 as u32);
__init[21].id = (((21 as i32)) as u8);
__init[21].prop_name = ((b"qcom,sde-wakeup-with-touch\0".as_ptr()) as *mut u8);
__init[21].is_mandatory = (0 as u32);
__init[21].r#type = (0 as u32);
__init[22].id = (((22 as i32)) as u8);
__init[22].prop_name = ((b"qcom,sde-has-dest-scaler\0".as_ptr()) as *mut u8);
__init[22].is_mandatory = (0 as u32);
__init[22].r#type = (0 as u32);
__init[23].id = (((23 as i32)) as u8);
__init[23].prop_name = ((b"qcom,sde-smart-panel-align-mode\0".as_ptr()) as *mut u8);
__init[23].is_mandatory = (0 as u32);
__init[23].r#type = (((1 as i32)) as u32);
__init[24].id = (((24 as i32)) as u8);
__init[24].prop_name = ((b"qcom,sde-macrotile-mode\0".as_ptr()) as *mut u8);
__init[24].is_mandatory = (0 as u32);
__init[24].r#type = (((1 as i32)) as u32);
__init[25].id = (((25 as i32)) as u8);
__init[25].prop_name = ((b"qcom,sde-ubwc-bw-calc-version\0".as_ptr()) as *mut u8);
__init[25].is_mandatory = (0 as u32);
__init[25].r#type = (((1 as i32)) as u32);
__init[26].id = (((26 as i32)) as u8);
__init[26].prop_name = ((b"qcom,sde-pipe-order-version\0".as_ptr()) as *mut u8);
__init[26].is_mandatory = (0 as u32);
__init[26].r#type = (((1 as i32)) as u32);
__init[27].id = (((27 as i32)) as u8);
__init[27].prop_name = ((b"qcom,sde-secure-sid-mask\0".as_ptr()) as *mut u8);
__init[27].is_mandatory = (0 as u32);
__init[27].r#type = (((2 as i32)) as u32);
__init[28].id = (((28 as i32)) as u8);
__init[28].prop_name = ((b"qcom,sde-mixer-stage-base-layer\0".as_ptr()) as *mut u8);
__init[28].is_mandatory = (0 as u32);
__init[28].r#type = (0 as u32);
__init[29].id = (((29 as i32)) as u8);
__init[29].prop_name = ((b"qcom,sde-trusted-vm-env\0".as_ptr()) as *mut u8);
__init[29].is_mandatory = (0 as u32);
__init[29].r#type = (0 as u32);
__init[30].id = (((30 as i32)) as u8);
__init[30].prop_name = ((b"qcom,sde-max-trusted-vm-displays\0".as_ptr()) as *mut u8);
__init[30].is_mandatory = (0 as u32);
__init[30].r#type = (((1 as i32)) as u32);
__init[31].id = (((31 as i32)) as u8);
__init[31].prop_name = ((b"qcom,tvm-include-reg\0".as_ptr()) as *mut u8);
__init[31].is_mandatory = (0 as u32);
__init[31].r#type = (((2 as i32)) as u32);
__init[32].id = (((32 as i32)) as u8);
__init[32].prop_name = ((b"qcom,sde-ipcc-protocol-id\0".as_ptr()) as *mut u8);
__init[32].is_mandatory = (0 as u32);
__init[32].r#type = (((1 as i32)) as u32);
__init[33].id = (((33 as i32)) as u8);
__init[33].prop_name = ((b"qcom,sde-emulated-env\0".as_ptr()) as *mut u8);
__init[33].is_mandatory = (0 as u32);
__init[33].r#type = (0 as u32);
__init[34].id = (((34 as i32)) as u8);
__init[34].prop_name = ((b"qcom,sde-ipcc-client-dpu-phys-id\0".as_ptr()) as *mut u8);
__init[34].is_mandatory = (0 as u32);
__init[34].r#type = (((1 as i32)) as u32);
__init[35].id = (((35 as i32)) as u8);
__init[35].prop_name = ((b"qcom,sde-has-line-insertion\0".as_ptr()) as *mut u8);
__init[35].is_mandatory = (0 as u32);
__init[35].r#type = (0 as u32);
__init[36].id = (((36 as i32)) as u8);
__init[36].prop_name = ((b"qcom,sde-soccp-controller\0".as_ptr()) as *mut u8);
__init[36].is_mandatory = (0 as u32);
__init[36].r#type = (((1 as i32)) as u32);
__init[37].id = (((37 as i32)) as u8);
__init[37].prop_name = ((b"qcom,sde-hw-fence-mdp-ctl-offset\0".as_ptr()) as *mut u8);
__init[37].is_mandatory = (0 as u32);
__init[37].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut sde_perf_prop: [sde_prop_type; 26] = unsafe { { let mut __init: [sde_prop_type; 26] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-max-bw-low-kbps\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-max-bw-high-kbps\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-min-core-ib-kbps\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-min-llcc-ib-kbps\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((1 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-min-dram-ib-kbps\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((1 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-core-ib-ff\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((3 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-core-clk-ff\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((3 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-comp-ratio-rt\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((3 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-comp-ratio-nrt\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((3 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-undersizedprefill-lines\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((1 as i32)) as u32);
__init[10].id = (((10 as i32)) as u8);
__init[10].prop_name = ((b"qcom,sde-dest-scaleprefill-lines\0".as_ptr()) as *mut u8);
__init[10].is_mandatory = (0 as u32);
__init[10].r#type = (((1 as i32)) as u32);
__init[11].id = (((11 as i32)) as u8);
__init[11].prop_name = ((b"qcom,sde-macrotileprefill-lines\0".as_ptr()) as *mut u8);
__init[11].is_mandatory = (0 as u32);
__init[11].r#type = (((1 as i32)) as u32);
__init[12].id = (((12 as i32)) as u8);
__init[12].prop_name = ((b"qcom,sde-yuv-nv12prefill-lines\0".as_ptr()) as *mut u8);
__init[12].is_mandatory = (0 as u32);
__init[12].r#type = (((1 as i32)) as u32);
__init[13].id = (((13 as i32)) as u8);
__init[13].prop_name = ((b"qcom,sde-linearprefill-lines\0".as_ptr()) as *mut u8);
__init[13].is_mandatory = (0 as u32);
__init[13].r#type = (((1 as i32)) as u32);
__init[14].id = (((14 as i32)) as u8);
__init[14].prop_name = ((b"qcom,sde-downscalingprefill-lines\0".as_ptr()) as *mut u8);
__init[14].is_mandatory = (0 as u32);
__init[14].r#type = (((1 as i32)) as u32);
__init[15].id = (((15 as i32)) as u8);
__init[15].prop_name = ((b"qcom,sde-xtra-prefill-lines\0".as_ptr()) as *mut u8);
__init[15].is_mandatory = (0 as u32);
__init[15].r#type = (((1 as i32)) as u32);
__init[16].id = (((16 as i32)) as u8);
__init[16].prop_name = ((b"qcom,sde-num-ddr-channels\0".as_ptr()) as *mut u8);
__init[16].is_mandatory = (0 as u32);
__init[16].r#type = (((1 as i32)) as u32);
__init[17].id = (((17 as i32)) as u8);
__init[17].prop_name = ((b"qcom,sde-dram-efficiency\0".as_ptr()) as *mut u8);
__init[17].is_mandatory = (0 as u32);
__init[17].r#type = (((1 as i32)) as u32);
__init[18].id = (((18 as i32)) as u8);
__init[18].prop_name = ((b"qcom,sde-amortizable-threshold\0".as_ptr()) as *mut u8);
__init[18].is_mandatory = (0 as u32);
__init[18].r#type = (((1 as i32)) as u32);
__init[19].id = (((19 as i32)) as u8);
__init[19].prop_name = ((b"qcom,sde-num-mnoc-ports\0".as_ptr()) as *mut u8);
__init[19].is_mandatory = (0 as u32);
__init[19].r#type = (((1 as i32)) as u32);
__init[20].id = (((20 as i32)) as u8);
__init[20].prop_name = ((b"qcom,sde-axi-bus-width\0".as_ptr()) as *mut u8);
__init[20].is_mandatory = (0 as u32);
__init[20].r#type = (((1 as i32)) as u32);
__init[21].id = (((21 as i32)) as u8);
__init[21].prop_name = ((b"qcom,sde-cdp-setting\0".as_ptr()) as *mut u8);
__init[21].is_mandatory = (0 as u32);
__init[21].r#type = (((2 as i32)) as u32);
__init[22].id = (((22 as i32)) as u8);
__init[22].prop_name = ((b"qcom,sde-qos-cpu-mask\0".as_ptr()) as *mut u8);
__init[22].is_mandatory = (0 as u32);
__init[22].r#type = (((1 as i32)) as u32);
__init[23].id = (((23 as i32)) as u8);
__init[23].prop_name = ((b"qcom,sde-qos-cpu-mask-performance\0".as_ptr()) as *mut u8);
__init[23].is_mandatory = (0 as u32);
__init[23].r#type = (((1 as i32)) as u32);
__init[24].id = (((24 as i32)) as u8);
__init[24].prop_name = ((b"qcom,sde-qos-cpu-dma-latency\0".as_ptr()) as *mut u8);
__init[24].is_mandatory = (0 as u32);
__init[24].r#type = (((1 as i32)) as u32);
__init[25].id = (((25 as i32)) as u8);
__init[25].prop_name = ((b"qcom,sde-qos-cpu-irq-latency\0".as_ptr()) as *mut u8);
__init[25].is_mandatory = (0 as u32);
__init[25].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut sde_qos_prop: [sde_prop_type; 4] = unsafe { { let mut __init: [sde_prop_type; 4] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-qos-refresh-rates\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-danger-lut\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((2 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-safe-lut\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-creq-lut\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut sspp_prop: [sde_prop_type; 16] = unsafe { { let mut __init: [sde_prop_type; 16] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-sspp-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-sspp-src-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-sspp-type\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (((1 as i32)) as u32);
__init[2].r#type = (((4 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-sspp-xin-id\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (((1 as i32)) as u32);
__init[3].r#type = (((2 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-sspp-clk-ctrl\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((5 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-sspp-clk-status\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((5 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-sspp-scale-size\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((1 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-sspp-vig-blocks\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((6 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-sspp-dma-blocks\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((6 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-sspp-excl-rect\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((2 as i32)) as u32);
__init[10].id = (((10 as i32)) as u8);
__init[10].prop_name = ((b"qcom,sde-sspp-smart-dma-priority\0".as_ptr()) as *mut u8);
__init[10].is_mandatory = (0 as u32);
__init[10].r#type = (((2 as i32)) as u32);
__init[11].id = (((11 as i32)) as u8);
__init[11].prop_name = ((b"qcom,sde-max-per-pipe-bw-kbps\0".as_ptr()) as *mut u8);
__init[11].is_mandatory = (0 as u32);
__init[11].r#type = (((2 as i32)) as u32);
__init[12].id = (((12 as i32)) as u8);
__init[12].prop_name = ((b"qcom,sde-max-per-pipe-bw-high-kbps\0".as_ptr()) as *mut u8);
__init[12].is_mandatory = (0 as u32);
__init[12].r#type = (((2 as i32)) as u32);
__init[13].id = (((13 as i32)) as u8);
__init[13].prop_name = ((b"qcom,sde-sspp-cac-mode\0".as_ptr()) as *mut u8);
__init[13].is_mandatory = (0 as u32);
__init[13].r#type = (((2 as i32)) as u32);
__init[14].id = (((14 as i32)) as u8);
__init[14].prop_name = ((b"qcom,sde-sspp-parent-rec\0".as_ptr()) as *mut u8);
__init[14].is_mandatory = (0 as u32);
__init[14].r#type = (((5 as i32)) as u32);
__init[15].id = (((15 as i32)) as u8);
__init[15].prop_name = ((b"qcom,sde-sspp-cac-lm-pref\0".as_ptr()) as *mut u8);
__init[15].is_mandatory = (0 as u32);
__init[15].r#type = (((5 as i32)) as u32);
__init } };
    pub static mut vig_prop: [sde_prop_type; 20] = unsafe { { let mut __init: [sde_prop_type; 20] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"cell-index\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-vig-top-off\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-vig-qseed-off\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-vig-qseed-size\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((1 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-vig-csc-off\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((1 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-vig-hsic\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((2 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-vig-memcolor\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((2 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-vig-pcc\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((2 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-vig-gamut\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((2 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-vig-igc\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((2 as i32)) as u32);
__init[10].id = (((10 as i32)) as u8);
__init[10].prop_name = ((b"qcom,sde-vig-inverse-pma\0".as_ptr()) as *mut u8);
__init[10].is_mandatory = (0 as u32);
__init[10].r#type = (0 as u32);
__init[11].id = (((11 as i32)) as u8);
__init[11].prop_name = ((b"qcom,sde-fp16-igc\0".as_ptr()) as *mut u8);
__init[11].is_mandatory = (0 as u32);
__init[11].r#type = (((2 as i32)) as u32);
__init[12].id = (((12 as i32)) as u8);
__init[12].prop_name = ((b"qcom,sde-fp16-gc\0".as_ptr()) as *mut u8);
__init[12].is_mandatory = (0 as u32);
__init[12].r#type = (((2 as i32)) as u32);
__init[13].id = (((13 as i32)) as u8);
__init[13].prop_name = ((b"qcom,sde-fp16-csc\0".as_ptr()) as *mut u8);
__init[13].is_mandatory = (0 as u32);
__init[13].r#type = (((2 as i32)) as u32);
__init[14].id = (((14 as i32)) as u8);
__init[14].prop_name = ((b"qcom,sde-fp16-unmult\0".as_ptr()) as *mut u8);
__init[14].is_mandatory = (0 as u32);
__init[14].r#type = (((2 as i32)) as u32);
__init[15].id = (((15 as i32)) as u8);
__init[15].prop_name = ((b"qcom,sde-ucsc-igc\0".as_ptr()) as *mut u8);
__init[15].is_mandatory = (0 as u32);
__init[15].r#type = (((2 as i32)) as u32);
__init[16].id = (((16 as i32)) as u8);
__init[16].prop_name = ((b"qcom,sde-ucsc-gc\0".as_ptr()) as *mut u8);
__init[16].is_mandatory = (0 as u32);
__init[16].r#type = (((2 as i32)) as u32);
__init[17].id = (((17 as i32)) as u8);
__init[17].prop_name = ((b"qcom,sde-ucsc-csc\0".as_ptr()) as *mut u8);
__init[17].is_mandatory = (0 as u32);
__init[17].r#type = (((2 as i32)) as u32);
__init[18].id = (((18 as i32)) as u8);
__init[18].prop_name = ((b"qcom,sde-ucsc-unmult\0".as_ptr()) as *mut u8);
__init[18].is_mandatory = (0 as u32);
__init[18].r#type = (((2 as i32)) as u32);
__init[19].id = (((19 as i32)) as u8);
__init[19].prop_name = ((b"qcom,sde-ucsc-alpha-dither\0".as_ptr()) as *mut u8);
__init[19].is_mandatory = (0 as u32);
__init[19].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut dma_prop: [sde_prop_type; 15] = unsafe { { let mut __init: [sde_prop_type; 15] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"cell-index\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dma-top-off\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dma-igc\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-dma-gc\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((2 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-dma-inverse-pma\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (0 as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-dma-csc-off\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((1 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-fp16-igc\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((2 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-fp16-gc\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((2 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-fp16-csc\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((2 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-fp16-unmult\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((2 as i32)) as u32);
__init[10].id = (((10 as i32)) as u8);
__init[10].prop_name = ((b"qcom,sde-ucsc-igc\0".as_ptr()) as *mut u8);
__init[10].is_mandatory = (0 as u32);
__init[10].r#type = (((2 as i32)) as u32);
__init[11].id = (((11 as i32)) as u8);
__init[11].prop_name = ((b"qcom,sde-ucsc-gc\0".as_ptr()) as *mut u8);
__init[11].is_mandatory = (0 as u32);
__init[11].r#type = (((2 as i32)) as u32);
__init[12].id = (((12 as i32)) as u8);
__init[12].prop_name = ((b"qcom,sde-ucsc-csc\0".as_ptr()) as *mut u8);
__init[12].is_mandatory = (0 as u32);
__init[12].r#type = (((2 as i32)) as u32);
__init[13].id = (((13 as i32)) as u8);
__init[13].prop_name = ((b"qcom,sde-ucsc-unmult\0".as_ptr()) as *mut u8);
__init[13].is_mandatory = (0 as u32);
__init[13].r#type = (((2 as i32)) as u32);
__init[14].id = (((14 as i32)) as u8);
__init[14].prop_name = ((b"qcom,sde-ucsc-alpha-dither\0".as_ptr()) as *mut u8);
__init[14].is_mandatory = (0 as u32);
__init[14].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut ctl_prop: [sde_prop_type; 3] = unsafe { { let mut __init: [sde_prop_type; 3] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-ctl-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-ctl-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-ctl-display-pref\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((4 as i32)) as u32);
__init } };
    pub static mut ctl_hyp_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-ctl-hyp-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-ctl-hyp-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut mixer_blend_prop: [sde_prop_type; 1] = unsafe { { let mut __init: [sde_prop_type; 1] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-mixer-blend-op-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut mixer_prop: [sde_prop_type; 8] = unsafe { { let mut __init: [sde_prop_type; 8] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-mixer-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-mixer-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-mixer-pair-mask\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (((1 as i32)) as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-mixer-blocks\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((6 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-mixer-display-pref\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((4 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-mixer-cwb-pref\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((4 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-mixer-dcwb-pref\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((4 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-mixer-cac-lb-lm-pair-pref\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((5 as i32)) as u32);
__init } };
    pub static mut mixer_blocks_prop: [sde_prop_type; 1] = unsafe { { let mut __init: [sde_prop_type; 1] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-mixer-gc\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut dspp_top_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-top-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-top-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut dspp_prop: [sde_prop_type; 3] = unsafe { { let mut __init: [sde_prop_type; 3] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dspp-blocks\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((6 as i32)) as u32);
__init } };
    pub static mut dspp_blocks_prop: [sde_prop_type; 10] = unsafe { { let mut __init: [sde_prop_type; 10] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-igc\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-pcc\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((2 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dspp-gc\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-dspp-hsic\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((2 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-dspp-memcolor\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((2 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-dspp-sixzone\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((2 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-dspp-gamut\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((2 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-dspp-dither\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((2 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-dspp-hist\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((2 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-dspp-vlut\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut ad_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-ad-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-ad-version\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut ltm_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-ltm-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-ltm-version\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut rc_prop: [sde_prop_type; 5] = unsafe { { let mut __init: [sde_prop_type; 5] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-rc-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-rc-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dspp-rc-version\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-dspp-rc-mem-size\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((1 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-dspp-rc-min-region-width\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut spr_prop: [sde_prop_type; 3] = unsafe { { let mut __init: [sde_prop_type; 3] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-spr-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-spr-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dspp-spr-version\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut ds_top_prop: [sde_prop_type; 4] = unsafe { { let mut __init: [sde_prop_type; 4] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dest-scaler-top-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dest-scaler-top-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-max-dest-scaler-input-linewidth\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-max-dest-scaler-output-linewidth\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut ds_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dest-scaler-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dest-scaler-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut pp_prop: [sde_prop_type; 13] = unsafe { { let mut __init: [sde_prop_type; 13] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-pp-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-pp-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-pp-cwb\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-te-off\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((2 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-te-size\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((1 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-te2-off\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((2 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-te2-size\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((1 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-pp-slave\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((2 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-dither-off\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((2 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-dither-size\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((1 as i32)) as u32);
__init[10].id = (((10 as i32)) as u8);
__init[10].prop_name = ((b"qcom,sde-dither-version\0".as_ptr()) as *mut u8);
__init[10].is_mandatory = (0 as u32);
__init[10].r#type = (((1 as i32)) as u32);
__init[11].id = (((11 as i32)) as u8);
__init[11].prop_name = ((b"qcom,sde-cwb-dither\0".as_ptr()) as *mut u8);
__init[11].is_mandatory = (0 as u32);
__init[11].r#type = (((2 as i32)) as u32);
__init[12].id = (((12 as i32)) as u8);
__init[12].prop_name = ((b"qcom,sde-pp-merge-3d-id\0".as_ptr()) as *mut u8);
__init[12].is_mandatory = (0 as u32);
__init[12].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut dsc_prop: [sde_prop_type; 10] = unsafe { { let mut __init: [sde_prop_type; 10] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dsc-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dsc-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dsc-pair-mask\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-dsc-hw-rev\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((3 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-dsc-enc\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((2 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-dsc-enc-size\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((1 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-dsc-ctl\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((2 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-dsc-ctl-size\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((1 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-dsc-native422-supp\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((2 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-dsc-linewidth\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut vdc_prop: [sde_prop_type; 7] = unsafe { { let mut __init: [sde_prop_type; 7] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-vdc-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-vdc-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-vdc-hw-rev\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((3 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-vdc-enc\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((2 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-vdc-enc-size\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((1 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-vdc-ctl\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((2 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-vdc-ctl-size\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut cdm_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-cdm-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-cdm-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut intf_prop: [sde_prop_type; 5] = unsafe { { let mut __init: [sde_prop_type; 5] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-intf-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-intf-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-intf-max-prefetch-lines\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-intf-type\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((4 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-intf-tear-irq-off\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut wb_prop: [sde_prop_type; 6] = unsafe { { let mut __init: [sde_prop_type; 6] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-wb-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-wb-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-wb-id\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-wb-xin-id\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((2 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-wb-clk-ctrl\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((5 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-wb-clk-status\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((5 as i32)) as u32);
__init } };
    pub static mut dnsc_blur_prop: [sde_prop_type; 7] = unsafe { { let mut __init: [sde_prop_type; 7] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dnsc-blur-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dnsc-blur-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dnsc-blur-version\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-dnsc-blur-gaus-lut-off\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((2 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-dnsc-blur-gaus-lut-size\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((1 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-dnsc-blur-dither-off\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((2 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-dnsc-blur-dither-size\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut vbif_prop: [sde_prop_type; 16] = unsafe { { let mut __init: [sde_prop_type; 16] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-vbif-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (((1 as i32)) as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-vbif-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-vbif-id\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-vbif-default-ot-rd-limit\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((1 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-vbif-default-ot-wr-limit\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (((1 as i32)) as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-vbif-dynamic-ot-rd-limit\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((2 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-vbif-dynamic-ot-wr-limit\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((2 as i32)) as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-vbif-memtype-0\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((2 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-vbif-memtype-1\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((2 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-vbif-qos-rt-remap\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((2 as i32)) as u32);
__init[10].id = (((10 as i32)) as u8);
__init[10].prop_name = ((b"qcom,sde-vbif-qos-nrt-remap\0".as_ptr()) as *mut u8);
__init[10].is_mandatory = (0 as u32);
__init[10].r#type = (((2 as i32)) as u32);
__init[11].id = (((11 as i32)) as u8);
__init[11].prop_name = ((b"qcom,sde-vbif-qos-cwb-remap\0".as_ptr()) as *mut u8);
__init[11].is_mandatory = (0 as u32);
__init[11].r#type = (((2 as i32)) as u32);
__init[12].id = (((12 as i32)) as u8);
__init[12].prop_name = ((b"qcom,sde-vbif-qos-lutdma-remap\0".as_ptr()) as *mut u8);
__init[12].is_mandatory = (0 as u32);
__init[12].r#type = (((2 as i32)) as u32);
__init[13].id = (((13 as i32)) as u8);
__init[13].prop_name = ((b"qcom,sde-vbif-qos-cnoc-remap\0".as_ptr()) as *mut u8);
__init[13].is_mandatory = (0 as u32);
__init[13].r#type = (((2 as i32)) as u32);
__init[14].id = (((14 as i32)) as u8);
__init[14].prop_name = ((b"qcom,sde-vbif-qos-offline-wb-remap\0".as_ptr()) as *mut u8);
__init[14].is_mandatory = (0 as u32);
__init[14].r#type = (((2 as i32)) as u32);
__init[15].id = (((15 as i32)) as u8);
__init[15].prop_name = ((b"qcom,sde-vbif-qos-wb-rot-remap\0".as_ptr()) as *mut u8);
__init[15].is_mandatory = (0 as u32);
__init[15].r#type = (((2 as i32)) as u32);
__init } };
    pub static mut uidle_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-uidle-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-uidle-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut reg_dma_prop: [sde_prop_type; 7] = unsafe { { let mut __init: [sde_prop_type; 7] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-reg-dma-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-reg-dma-id\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((2 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-reg-dma-version\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-reg-dma-trigger-off\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (((1 as i32)) as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-reg-dma-broadcast-disabled\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (0 as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-reg-dma-xin-id\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (((1 as i32)) as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-reg-dma-clk-ctrl\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (((5 as i32)) as u32);
__init } };
    pub static mut merge_3d_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-merge-3d-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-merge-3d-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut qdss_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-qdss-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-qdss-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut demura_prop: [sde_prop_type; 3] = unsafe { { let mut __init: [sde_prop_type; 3] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-demura-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-demura-size\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dspp-demura-version\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut noise_layer_prop: [sde_prop_type; 2] = unsafe { { let mut __init: [sde_prop_type; 2] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-lm-noise-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((1 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-lm-noise-version\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut aiqe_prop: [sde_prop_type; 13] = unsafe { { let mut __init: [sde_prop_type; 13] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-aiqe-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-aiqe-version\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dspp-aiqe-size\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-aiqe-has-feature-mdnie\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (0 as u32);
__init[4].id = (((4 as i32)) as u8);
__init[4].prop_name = ((b"qcom,sde-aiqe-has-feature-abc\0".as_ptr()) as *mut u8);
__init[4].is_mandatory = (0 as u32);
__init[4].r#type = (0 as u32);
__init[5].id = (((5 as i32)) as u8);
__init[5].prop_name = ((b"qcom,sde-aiqe-has-feature-ssrc\0".as_ptr()) as *mut u8);
__init[5].is_mandatory = (0 as u32);
__init[5].r#type = (0 as u32);
__init[6].id = (((6 as i32)) as u8);
__init[6].prop_name = ((b"qcom,sde-aiqe-has-feature-copr\0".as_ptr()) as *mut u8);
__init[6].is_mandatory = (0 as u32);
__init[6].r#type = (0 as u32);
__init[7].id = (((7 as i32)) as u8);
__init[7].prop_name = ((b"qcom,sde-dspp-aiqe-dither-off\0".as_ptr()) as *mut u8);
__init[7].is_mandatory = (0 as u32);
__init[7].r#type = (((2 as i32)) as u32);
__init[8].id = (((8 as i32)) as u8);
__init[8].prop_name = ((b"qcom,sde-dspp-aiqe-dither-version\0".as_ptr()) as *mut u8);
__init[8].is_mandatory = (0 as u32);
__init[8].r#type = (((1 as i32)) as u32);
__init[9].id = (((9 as i32)) as u8);
__init[9].prop_name = ((b"qcom,sde-dspp-aiqe-dither-size\0".as_ptr()) as *mut u8);
__init[9].is_mandatory = (0 as u32);
__init[9].r#type = (((1 as i32)) as u32);
__init[10].id = (((10 as i32)) as u8);
__init[10].prop_name = ((b"qcom,sde-dspp-aiqe-wrapper-off\0".as_ptr()) as *mut u8);
__init[10].is_mandatory = (0 as u32);
__init[10].r#type = (((2 as i32)) as u32);
__init[11].id = (((11 as i32)) as u8);
__init[11].prop_name = ((b"qcom,sde-dspp-aiqe-wrapper-version\0".as_ptr()) as *mut u8);
__init[11].is_mandatory = (0 as u32);
__init[11].r#type = (((1 as i32)) as u32);
__init[12].id = (((12 as i32)) as u8);
__init[12].prop_name = ((b"qcom,sde-dspp-aiqe-wrapper-size\0".as_ptr()) as *mut u8);
__init[12].is_mandatory = (0 as u32);
__init[12].r#type = (((1 as i32)) as u32);
__init } };
    pub static mut ai_scaler_prop: [sde_prop_type; 4] = unsafe { { let mut __init: [sde_prop_type; 4] = core::mem::zeroed();
__init[0].id = (0 as u8);
__init[0].prop_name = ((b"qcom,sde-dspp-aiqe-aiscaler-off\0".as_ptr()) as *mut u8);
__init[0].is_mandatory = (0 as u32);
__init[0].r#type = (((2 as i32)) as u32);
__init[1].id = (((1 as i32)) as u8);
__init[1].prop_name = ((b"qcom,sde-dspp-aiqe-aiscaler-version\0".as_ptr()) as *mut u8);
__init[1].is_mandatory = (0 as u32);
__init[1].r#type = (((1 as i32)) as u32);
__init[2].id = (((2 as i32)) as u8);
__init[2].prop_name = ((b"qcom,sde-dspp-aiqe-aiscaler-size\0".as_ptr()) as *mut u8);
__init[2].is_mandatory = (0 as u32);
__init[2].r#type = (((1 as i32)) as u32);
__init[3].id = (((3 as i32)) as u8);
__init[3].prop_name = ((b"qcom,sde-aiqe-has-feature-aiscaler\0".as_ptr()) as *mut u8);
__init[3].is_mandatory = (0 as u32);
__init[3].r#type = (0 as u32);
__init } };
    pub static plane_formats: [sde_format_extended; 42] = unsafe { { let mut __init: [sde_format_extended; 42] = core::mem::zeroed();
__init[0].fourcc_format = (875713089 as u32);
__init[0].modifier = (0 as u64);
__init[1].fourcc_format = (875708993 as u32);
__init[1].modifier = (0 as u64);
__init[2].fourcc_format = (875708754 as u32);
__init[2].modifier = (0 as u64);
__init[3].fourcc_format = (875708993 as u32);
__init[3].modifier = (360287970189639681 as u64);
__init[4].fourcc_format = (875708738 as u32);
__init[4].modifier = (0 as u64);
__init[5].fourcc_format = (875713112 as u32);
__init[5].modifier = (0 as u64);
__init[6].fourcc_format = (875714642 as u32);
__init[6].modifier = (0 as u64);
__init[7].fourcc_format = (875714626 as u32);
__init[7].modifier = (0 as u64);
__init[8].fourcc_format = (875709016 as u32);
__init[8].modifier = (0 as u64);
__init[9].fourcc_format = (875709016 as u32);
__init[9].modifier = (360287970189639681 as u64);
__init[10].fourcc_format = (875710290 as u32);
__init[10].modifier = (0 as u64);
__init[11].fourcc_format = (875710274 as u32);
__init[11].modifier = (0 as u64);
__init[12].fourcc_format = (909199186 as u32);
__init[12].modifier = (0 as u64);
__init[13].fourcc_format = (909199170 as u32);
__init[13].modifier = (360287970189639681 as u64);
__init[14].fourcc_format = (909199170 as u32);
__init[14].modifier = (0 as u64);
__init[15].fourcc_format = (892424769 as u32);
__init[15].modifier = (0 as u64);
__init[16].fourcc_format = (892420673 as u32);
__init[16].modifier = (0 as u64);
__init[17].fourcc_format = (892420434 as u32);
__init[17].modifier = (0 as u64);
__init[18].fourcc_format = (892420418 as u32);
__init[18].modifier = (0 as u64);
__init[19].fourcc_format = (892424792 as u32);
__init[19].modifier = (0 as u64);
__init[20].fourcc_format = (892420696 as u32);
__init[20].modifier = (0 as u64);
__init[21].fourcc_format = (892426322 as u32);
__init[21].modifier = (0 as u64);
__init[22].fourcc_format = (892426306 as u32);
__init[22].modifier = (0 as u64);
__init[23].fourcc_format = (842093121 as u32);
__init[23].modifier = (0 as u64);
__init[24].fourcc_format = (842089025 as u32);
__init[24].modifier = (0 as u64);
__init[25].fourcc_format = (842088786 as u32);
__init[25].modifier = (0 as u64);
__init[26].fourcc_format = (842088770 as u32);
__init[26].modifier = (0 as u64);
__init[27].fourcc_format = (842093144 as u32);
__init[27].modifier = (0 as u64);
__init[28].fourcc_format = (842089048 as u32);
__init[28].modifier = (0 as u64);
__init[29].fourcc_format = (842094674 as u32);
__init[29].modifier = (0 as u64);
__init[30].fourcc_format = (842094658 as u32);
__init[30].modifier = (0 as u64);
__init[31].fourcc_format = (808665410 as u32);
__init[31].modifier = (0 as u64);
__init[32].fourcc_format = (808671298 as u32);
__init[32].modifier = (0 as u64);
__init[33].fourcc_format = (808665426 as u32);
__init[33].modifier = (0 as u64);
__init[34].fourcc_format = (808671314 as u32);
__init[34].modifier = (0 as u64);
__init[35].fourcc_format = (808665665 as u32);
__init[35].modifier = (0 as u64);
__init[36].fourcc_format = (808665665 as u32);
__init[36].modifier = (360287970189639681 as u64);
__init[37].fourcc_format = (808665688 as u32);
__init[37].modifier = (0 as u64);
__init[38].fourcc_format = (808665688 as u32);
__init[38].modifier = (360287970189639681 as u64);
__init[39].fourcc_format = (808669761 as u32);
__init[39].modifier = (0 as u64);
__init[40].fourcc_format = (808669784 as u32);
__init[40].modifier = (0 as u64);
__init[41].fourcc_format = (0 as u32);
__init[41].modifier = (0 as u64);
__init } };
    pub static fp16_formats: [sde_format_extended; 6] = unsafe { { let mut __init: [sde_format_extended; 6] = core::mem::zeroed();
__init[0].fourcc_format = (1211388481 as u32);
__init[0].modifier = (0 as u64);
__init[1].fourcc_format = (1211388481 as u32);
__init[1].modifier = (360287970189639696 as u64);
__init[2].fourcc_format = (1211384385 as u32);
__init[2].modifier = (0 as u64);
__init[3].fourcc_format = (1211384385 as u32);
__init[3].modifier = (360287970189639696 as u64);
__init[4].fourcc_format = (1211384385 as u32);
__init[4].modifier = (360287970189639681 as u64);
__init[5].fourcc_format = (0 as u32);
__init[5].modifier = (0 as u64);
__init } };
    pub static rgb_lossy_formats: [sde_format_extended; 3] = unsafe { { let mut __init: [sde_format_extended; 3] = core::mem::zeroed();
__init[0].fourcc_format = (875708993 as u32);
__init[0].modifier = (360287970189639713 as u64);
__init[1].fourcc_format = (875708993 as u32);
__init[1].modifier = (360287970189640193 as u64);
__init[2].fourcc_format = (0 as u32);
__init[2].modifier = (0 as u64);
__init } };
    pub static plane_formats_vig: [sde_format_extended; 53] = unsafe { { let mut __init: [sde_format_extended; 53] = core::mem::zeroed();
__init[0].fourcc_format = (875713089 as u32);
__init[0].modifier = (0 as u64);
__init[1].fourcc_format = (875708993 as u32);
__init[1].modifier = (0 as u64);
__init[2].fourcc_format = (875708754 as u32);
__init[2].modifier = (0 as u64);
__init[3].fourcc_format = (875708993 as u32);
__init[3].modifier = (360287970189639681 as u64);
__init[4].fourcc_format = (875708738 as u32);
__init[4].modifier = (0 as u64);
__init[5].fourcc_format = (875713112 as u32);
__init[5].modifier = (0 as u64);
__init[6].fourcc_format = (875714642 as u32);
__init[6].modifier = (0 as u64);
__init[7].fourcc_format = (875714626 as u32);
__init[7].modifier = (0 as u64);
__init[8].fourcc_format = (875709016 as u32);
__init[8].modifier = (0 as u64);
__init[9].fourcc_format = (875709016 as u32);
__init[9].modifier = (360287970189639681 as u64);
__init[10].fourcc_format = (875710290 as u32);
__init[10].modifier = (0 as u64);
__init[11].fourcc_format = (875710274 as u32);
__init[11].modifier = (0 as u64);
__init[12].fourcc_format = (909199186 as u32);
__init[12].modifier = (0 as u64);
__init[13].fourcc_format = (909199170 as u32);
__init[13].modifier = (360287970189639681 as u64);
__init[14].fourcc_format = (909199170 as u32);
__init[14].modifier = (0 as u64);
__init[15].fourcc_format = (892424769 as u32);
__init[15].modifier = (0 as u64);
__init[16].fourcc_format = (892420673 as u32);
__init[16].modifier = (0 as u64);
__init[17].fourcc_format = (892420434 as u32);
__init[17].modifier = (0 as u64);
__init[18].fourcc_format = (892420418 as u32);
__init[18].modifier = (0 as u64);
__init[19].fourcc_format = (892424792 as u32);
__init[19].modifier = (0 as u64);
__init[20].fourcc_format = (892420696 as u32);
__init[20].modifier = (0 as u64);
__init[21].fourcc_format = (892426322 as u32);
__init[21].modifier = (0 as u64);
__init[22].fourcc_format = (892426306 as u32);
__init[22].modifier = (0 as u64);
__init[23].fourcc_format = (842093121 as u32);
__init[23].modifier = (0 as u64);
__init[24].fourcc_format = (842089025 as u32);
__init[24].modifier = (0 as u64);
__init[25].fourcc_format = (842088786 as u32);
__init[25].modifier = (0 as u64);
__init[26].fourcc_format = (842088770 as u32);
__init[26].modifier = (0 as u64);
__init[27].fourcc_format = (842093144 as u32);
__init[27].modifier = (0 as u64);
__init[28].fourcc_format = (842089048 as u32);
__init[28].modifier = (0 as u64);
__init[29].fourcc_format = (842094674 as u32);
__init[29].modifier = (0 as u64);
__init[30].fourcc_format = (842094658 as u32);
__init[30].modifier = (0 as u64);
__init[31].fourcc_format = (842094158 as u32);
__init[31].modifier = (0 as u64);
__init[32].fourcc_format = (842094158 as u32);
__init[32].modifier = (360287970189639681 as u64);
__init[33].fourcc_format = (825382478 as u32);
__init[33].modifier = (0 as u64);
__init[34].fourcc_format = (1498765654 as u32);
__init[34].modifier = (0 as u64);
__init[35].fourcc_format = (1498831189 as u32);
__init[35].modifier = (0 as u64);
__init[36].fourcc_format = (1448695129 as u32);
__init[36].modifier = (0 as u64);
__init[37].fourcc_format = (1431918169 as u32);
__init[37].modifier = (0 as u64);
__init[38].fourcc_format = (842093913 as u32);
__init[38].modifier = (0 as u64);
__init[39].fourcc_format = (842094169 as u32);
__init[39].modifier = (0 as u64);
__init[40].fourcc_format = (808665410 as u32);
__init[40].modifier = (0 as u64);
__init[41].fourcc_format = (808671298 as u32);
__init[41].modifier = (0 as u64);
__init[42].fourcc_format = (808665426 as u32);
__init[42].modifier = (0 as u64);
__init[43].fourcc_format = (808671314 as u32);
__init[43].modifier = (0 as u64);
__init[44].fourcc_format = (808665665 as u32);
__init[44].modifier = (0 as u64);
__init[45].fourcc_format = (808665665 as u32);
__init[45].modifier = (360287970189639681 as u64);
__init[46].fourcc_format = (808665688 as u32);
__init[46].modifier = (0 as u64);
__init[47].fourcc_format = (808665688 as u32);
__init[47].modifier = (360287970189639681 as u64);
__init[48].fourcc_format = (808669761 as u32);
__init[48].modifier = (0 as u64);
__init[49].fourcc_format = (808669784 as u32);
__init[49].modifier = (0 as u64);
__init[50].fourcc_format = (842094158 as u32);
__init[50].modifier = (360287970189639687 as u64);
__init[51].fourcc_format = (842094158 as u32);
__init[51].modifier = (360287970189639682 as u64);
__init[52].fourcc_format = (0 as u32);
__init[52].modifier = (0 as u64);
__init } };
    pub static p010_ubwc_formats: [sde_format_extended; 1] = unsafe { { let mut __init: [sde_format_extended; 1] = core::mem::zeroed();
__init[0].fourcc_format = (842094158 as u32);
__init[0].modifier = (360287970189639683 as u64);
__init } };
    pub static wb2_formats: [sde_format_extended; 50] = unsafe { { let mut __init: [sde_format_extended; 50] = core::mem::zeroed();
__init[0].fourcc_format = (909199186 as u32);
__init[0].modifier = (0 as u64);
__init[1].fourcc_format = (909199170 as u32);
__init[1].modifier = (360287970189639681 as u64);
__init[2].fourcc_format = (875710290 as u32);
__init[2].modifier = (0 as u64);
__init[3].fourcc_format = (875713089 as u32);
__init[3].modifier = (0 as u64);
__init[4].fourcc_format = (875708754 as u32);
__init[4].modifier = (0 as u64);
__init[5].fourcc_format = (875708993 as u32);
__init[5].modifier = (360287970189639681 as u64);
__init[6].fourcc_format = (875708993 as u32);
__init[6].modifier = (360287970189639688 as u64);
__init[7].fourcc_format = (875709016 as u32);
__init[7].modifier = (360287970189639688 as u64);
__init[8].fourcc_format = (808665665 as u32);
__init[8].modifier = (360287970189639688 as u64);
__init[9].fourcc_format = (808665688 as u32);
__init[9].modifier = (360287970189639688 as u64);
__init[10].fourcc_format = (875713112 as u32);
__init[10].modifier = (0 as u64);
__init[11].fourcc_format = (875714642 as u32);
__init[11].modifier = (0 as u64);
__init[12].fourcc_format = (875709016 as u32);
__init[12].modifier = (360287970189639681 as u64);
__init[13].fourcc_format = (892424769 as u32);
__init[13].modifier = (0 as u64);
__init[14].fourcc_format = (892420434 as u32);
__init[14].modifier = (0 as u64);
__init[15].fourcc_format = (892424792 as u32);
__init[15].modifier = (0 as u64);
__init[16].fourcc_format = (892426322 as u32);
__init[16].modifier = (0 as u64);
__init[17].fourcc_format = (842093121 as u32);
__init[17].modifier = (0 as u64);
__init[18].fourcc_format = (842088786 as u32);
__init[18].modifier = (0 as u64);
__init[19].fourcc_format = (842094674 as u32);
__init[19].modifier = (0 as u64);
__init[20].fourcc_format = (842093144 as u32);
__init[20].modifier = (0 as u64);
__init[21].fourcc_format = (909199170 as u32);
__init[21].modifier = (0 as u64);
__init[22].fourcc_format = (875710274 as u32);
__init[22].modifier = (0 as u64);
__init[23].fourcc_format = (875708993 as u32);
__init[23].modifier = (0 as u64);
__init[24].fourcc_format = (875708738 as u32);
__init[24].modifier = (0 as u64);
__init[25].fourcc_format = (875714626 as u32);
__init[25].modifier = (0 as u64);
__init[26].fourcc_format = (875709016 as u32);
__init[26].modifier = (0 as u64);
__init[27].fourcc_format = (892420673 as u32);
__init[27].modifier = (0 as u64);
__init[28].fourcc_format = (892420418 as u32);
__init[28].modifier = (0 as u64);
__init[29].fourcc_format = (892420696 as u32);
__init[29].modifier = (0 as u64);
__init[30].fourcc_format = (892426306 as u32);
__init[30].modifier = (0 as u64);
__init[31].fourcc_format = (842089025 as u32);
__init[31].modifier = (0 as u64);
__init[32].fourcc_format = (842088770 as u32);
__init[32].modifier = (0 as u64);
__init[33].fourcc_format = (842094658 as u32);
__init[33].modifier = (0 as u64);
__init[34].fourcc_format = (842089048 as u32);
__init[34].modifier = (0 as u64);
__init[35].fourcc_format = (842093913 as u32);
__init[35].modifier = (0 as u64);
__init[36].fourcc_format = (842094158 as u32);
__init[36].modifier = (0 as u64);
__init[37].fourcc_format = (842094158 as u32);
__init[37].modifier = (360287970189639681 as u64);
__init[38].fourcc_format = (808665410 as u32);
__init[38].modifier = (0 as u64);
__init[39].fourcc_format = (808671298 as u32);
__init[39].modifier = (0 as u64);
__init[40].fourcc_format = (808665426 as u32);
__init[40].modifier = (0 as u64);
__init[41].fourcc_format = (808671314 as u32);
__init[41].modifier = (0 as u64);
__init[42].fourcc_format = (808665665 as u32);
__init[42].modifier = (0 as u64);
__init[43].fourcc_format = (808665665 as u32);
__init[43].modifier = (360287970189639681 as u64);
__init[44].fourcc_format = (808665688 as u32);
__init[44].modifier = (0 as u64);
__init[45].fourcc_format = (808665688 as u32);
__init[45].modifier = (360287970189639681 as u64);
__init[46].fourcc_format = (808669761 as u32);
__init[46].modifier = (0 as u64);
__init[47].fourcc_format = (808669784 as u32);
__init[47].modifier = (0 as u64);
__init[48].fourcc_format = (842094158 as u32);
__init[48].modifier = (360287970189639687 as u64);
__init[49].fourcc_format = (0 as u32);
__init[49].modifier = (0 as u64);
__init } };
    pub static wb_rot_formats: [sde_format_extended; 5] = unsafe { { let mut __init: [sde_format_extended; 5] = core::mem::zeroed();
__init[0].fourcc_format = (875708993 as u32);
__init[0].modifier = (360287970189639688 as u64);
__init[1].fourcc_format = (875709016 as u32);
__init[1].modifier = (360287970189639688 as u64);
__init[2].fourcc_format = (808665665 as u32);
__init[2].modifier = (360287970189639688 as u64);
__init[3].fourcc_format = (808665688 as u32);
__init[3].modifier = (360287970189639688 as u64);
__init[4].fourcc_format = (0 as u32);
__init[4].modifier = (0 as u64);
__init } };
    pub static true_inline_rot_v1_fmts: [sde_format_extended; 3] = unsafe { { let mut __init: [sde_format_extended; 3] = core::mem::zeroed();
__init[0].fourcc_format = (842094158 as u32);
__init[0].modifier = (360287970189639681 as u64);
__init[1].fourcc_format = (842094158 as u32);
__init[1].modifier = (360287970189639687 as u64);
__init[2].fourcc_format = (0 as u32);
__init[2].modifier = (0 as u64);
__init } };
    pub static true_inline_rot_v2_fmts: [sde_format_extended; 6] = unsafe { { let mut __init: [sde_format_extended; 6] = core::mem::zeroed();
__init[0].fourcc_format = (875708993 as u32);
__init[0].modifier = (360287970189639681 as u64);
__init[1].fourcc_format = (842094158 as u32);
__init[1].modifier = (360287970189639681 as u64);
__init[2].fourcc_format = (808665665 as u32);
__init[2].modifier = (360287970189639681 as u64);
__init[3].fourcc_format = (842094158 as u32);
__init[3].modifier = (360287970189639687 as u64);
__init[4].fourcc_format = (842094158 as u32);
__init[4].modifier = (360287970189639683 as u64);
__init[5].fourcc_format = (0 as u32);
__init[5].modifier = (0 as u64);
__init } };
    pub static true_inline_rot_v201_fmts: [sde_format_extended; 7] = unsafe { { let mut __init: [sde_format_extended; 7] = core::mem::zeroed();
__init[0].fourcc_format = (842094158 as u32);
__init[0].modifier = (360287970189639681 as u64);
__init[1].fourcc_format = (875708993 as u32);
__init[1].modifier = (360287970189639681 as u64);
__init[2].fourcc_format = (808665665 as u32);
__init[2].modifier = (360287970189639681 as u64);
__init[3].fourcc_format = (842094158 as u32);
__init[3].modifier = (360287970189639687 as u64);
__init[4].fourcc_format = (842094158 as u32);
__init[4].modifier = (360287970189639683 as u64);
__init[5].fourcc_format = (1211384385 as u32);
__init[5].modifier = (360287970189639681 as u64);
__init[6].fourcc_format = (0 as u32);
__init[6].modifier = (0 as u64);
__init } };
    pub static true_inline_rot_v201_restricted_fmts: [sde_format_extended; 5] = unsafe { { let mut __init: [sde_format_extended; 5] = core::mem::zeroed();
__init[0].fourcc_format = (875708993 as u32);
__init[0].modifier = (360287970189639681 as u64);
__init[1].fourcc_format = (808665665 as u32);
__init[1].modifier = (360287970189639681 as u64);
__init[2].fourcc_format = (842094158 as u32);
__init[2].modifier = (360287970189639683 as u64);
__init[3].fourcc_format = (1211384385 as u32);
__init[3].modifier = (360287970189639681 as u64);
__init[4].fourcc_format = (0 as u32);
__init[4].modifier = (0 as u64);
__init } };
    pub static true_inline_rot_v202_fmts: [sde_format_extended; 9] = unsafe { { let mut __init: [sde_format_extended; 9] = core::mem::zeroed();
__init[0].fourcc_format = (842094158 as u32);
__init[0].modifier = (360287970189639681 as u64);
__init[1].fourcc_format = (875708993 as u32);
__init[1].modifier = (360287970189639681 as u64);
__init[2].fourcc_format = (808665665 as u32);
__init[2].modifier = (360287970189639681 as u64);
__init[3].fourcc_format = (842094158 as u32);
__init[3].modifier = (360287970189639687 as u64);
__init[4].fourcc_format = (842094158 as u32);
__init[4].modifier = (360287970189639683 as u64);
__init[5].fourcc_format = (1211384385 as u32);
__init[5].modifier = (360287970189639681 as u64);
__init[6].fourcc_format = (875708993 as u32);
__init[6].modifier = (360287970189639713 as u64);
__init[7].fourcc_format = (875708993 as u32);
__init[7].modifier = (360287970189640193 as u64);
__init[8].fourcc_format = (0 as u32);
__init[8].modifier = (0 as u64);
__init } };
    pub static true_inline_rot_v202_restricted_fmts: [sde_format_extended; 7] = unsafe { { let mut __init: [sde_format_extended; 7] = core::mem::zeroed();
__init[0].fourcc_format = (875708993 as u32);
__init[0].modifier = (360287970189639681 as u64);
__init[1].fourcc_format = (808665665 as u32);
__init[1].modifier = (360287970189639681 as u64);
__init[2].fourcc_format = (842094158 as u32);
__init[2].modifier = (360287970189639683 as u64);
__init[3].fourcc_format = (1211384385 as u32);
__init[3].modifier = (360287970189639681 as u64);
__init[4].fourcc_format = (875708993 as u32);
__init[4].modifier = (360287970189639713 as u64);
__init[5].fourcc_format = (875708993 as u32);
__init[5].modifier = (360287970189640193 as u64);
__init[6].fourcc_format = (0 as u32);
__init[6].modifier = (0 as u64);
__init } };
    pub static cac_formats: [sde_format_extended; 3] = unsafe { { let mut __init: [sde_format_extended; 3] = core::mem::zeroed();
__init[0].fourcc_format = (875708993 as u32);
__init[0].modifier = (360287970189639681 as u64);
__init[1].fourcc_format = (808665665 as u32);
__init[1].modifier = (360287970189639681 as u64);
__init[2].fourcc_format = (0 as u32);
__init[2].modifier = (0 as u64);
__init } };
    pub static dnsc_blur_v100_filters: [sde_dnsc_blur_filter_info; 2] = unsafe { { let mut __init: [sde_dnsc_blur_filter_info; 2] = core::mem::zeroed();
__init[0].filter = (((1 as i32)) as u32);
__init[0].src_min = (((16 as i32)) as u32);
__init[0].src_max = (((8192 as i32)) as u32);
__init[0].dst_min = (((1 as i32)) as u32);
__init[0].dst_max = (((8192 as i32)) as u32);
__init[0].min_ratio = (((8 as i32)) as u32);
__init[0].max_ratio = (((64 as i32)) as u32);
__init[0].fraction_support = ((0 as i32)) != 0;
__init[0].ratio_count = (((7 as i32)) as u32);
__init[0].ratio[0] = (((8 as i32)) as u32);
__init[0].ratio[1] = (((12 as i32)) as u32);
__init[0].ratio[2] = (((16 as i32)) as u32);
__init[0].ratio[3] = (((24 as i32)) as u32);
__init[0].ratio[4] = (((32 as i32)) as u32);
__init[0].ratio[5] = (((48 as i32)) as u32);
__init[0].ratio[6] = (((64 as i32)) as u32);
__init[1].filter = (((2 as i32)) as u32);
__init[1].src_min = (((16 as i32)) as u32);
__init[1].src_max = (((8192 as i32)) as u32);
__init[1].dst_min = (((1 as i32)) as u32);
__init[1].dst_max = (((8192 as i32)) as u32);
__init[1].min_ratio = (((1 as i32)) as u32);
__init[1].max_ratio = (((128 as i32)) as u32);
__init[1].fraction_support = ((1 as i32)) != 0;
__init[1].ratio_count = (0 as u32);
__init[1].ratio[0] = (0 as u32);
__init } };
}
use __globals::sde_hw_prop;
use __globals::sde_prop;
use __globals::sde_perf_prop;
use __globals::sde_qos_prop;
use __globals::sspp_prop;
use __globals::vig_prop;
use __globals::dma_prop;
use __globals::ctl_prop;
use __globals::ctl_hyp_prop;
pub use __globals::mixer_blend_prop;
use __globals::mixer_prop;
use __globals::mixer_blocks_prop;
use __globals::dspp_top_prop;
use __globals::dspp_prop;
use __globals::dspp_blocks_prop;
use __globals::ad_prop;
use __globals::ltm_prop;
use __globals::rc_prop;
use __globals::spr_prop;
use __globals::ds_top_prop;
use __globals::ds_prop;
use __globals::pp_prop;
use __globals::dsc_prop;
use __globals::vdc_prop;
use __globals::cdm_prop;
use __globals::intf_prop;
use __globals::wb_prop;
use __globals::dnsc_blur_prop;
use __globals::vbif_prop;
use __globals::uidle_prop;
use __globals::reg_dma_prop;
use __globals::merge_3d_prop;
use __globals::qdss_prop;
use __globals::demura_prop;
use __globals::noise_layer_prop;
use __globals::aiqe_prop;
use __globals::ai_scaler_prop;
use __globals::plane_formats;
use __globals::fp16_formats;
use __globals::rgb_lossy_formats;
use __globals::plane_formats_vig;
use __globals::p010_ubwc_formats;
use __globals::wb2_formats;
use __globals::wb_rot_formats;
use __globals::true_inline_rot_v1_fmts;
use __globals::true_inline_rot_v2_fmts;
use __globals::true_inline_rot_v201_fmts;
use __globals::true_inline_rot_v201_restricted_fmts;
use __globals::true_inline_rot_v202_fmts;
use __globals::true_inline_rot_v202_restricted_fmts;
use __globals::cac_formats;
use __globals::dnsc_blur_v100_filters;

// source line 1122
unsafe extern "C" fn _parse_dt_u32_handler(mut np: *mut device_node, mut prop_name: *mut u8, mut offsets: *mut u32, mut len: i32, mut mandatory: bool) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if ((len) > ((64 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]prop: %s tries out of bound access for u32 array read len: %d\n\0".as_ptr()) as *const u8), ((b"_parse_dt_u32_handler\0".as_ptr()) as *const u8), (1130 as i32), prop_name, len) };
        return ((7 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((np) as *const device_node), ((prop_name) as *const u8), offsets, ((len) as u64));
    if (((rc) != 0) && ((((mandatory) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]mandatory prop: %s u32 array read len:%d\n\0".as_ptr()) as *const u8), ((b"_parse_dt_u32_handler\0".as_ptr()) as *const u8), (1137 as i32), prop_name, len) };
    } else {
        if (rc) != 0 {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"optional prop: %s u32 array read len:%d\n\0".as_ptr()) as *const u8), prop_name, len);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 1145
unsafe extern "C" fn _parse_dt_bit_offset(mut np: *mut device_node, mut prop_name: *mut u8, mut prop_value: *mut sde_prop_value, mut prop_index: u32, mut count: u32, mut mandatory: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut arr: *const u32 = ((of_get_property(((np) as *const device_node), ((prop_name) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
    if !(arr).is_null() {
        { let __old = len; let __nv = { let __b: i32 = (((4u64)) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; len = __nv; __nv };
        { let __old = len; let __nv = (__old & ((!((1 as i32))))); len = __nv; __nv };
        if ((len) > ((128 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]prop: %s len: %d will lead to out of bound access\n\0".as_ptr()) as *const u8), ((b"_parse_dt_bit_offset\0".as_ptr()) as *const u8), (1160 as i32), prop_name, { let __a: i32 = len; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) };
            return ((7 as i32)).wrapping_neg();
        }
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_1; }
                (*((((((((&raw mut (*((prop_value).wrapping_offset((prop_index) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __fswab32((*(arr).wrapping_offset((i) as isize)));
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                (*((((((((&raw mut (*((prop_value).wrapping_offset((prop_index) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = __fswab32((*(arr).wrapping_offset((i) as isize)));
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
        }
    } else {
        if mandatory {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error mandatory property '%s' not found\n\0".as_ptr()) as *const u8), ((b"_parse_dt_bit_offset\0".as_ptr()) as *const u8), (1175 as i32), prop_name) };
            rc = ((22 as i32)).wrapping_neg();
        } else {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"error optional property '%s' not found\n\0".as_ptr()) as *const u8), prop_name);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    return rc;
}

// source line 1186
unsafe extern "C" fn _validate_dt_entry(mut np: *mut device_node, mut __loc_sde_prop: *mut sde_prop_type, mut prop_size: u32, mut prop_count: *mut i32, mut off_count: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut snp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_end: {
        rc = (0 as i32);
        snp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        if !(off_count).is_null() {
            (*(off_count)) = of_property_count_u32_elems(((np) as *const device_node), ((((*(__loc_sde_prop).wrapping_offset(((0 as i32)) as isize))).prop_name) as *const u8));
            if (((((*(off_count))) > ((12 as i32)))) || ((((*(off_count))) < ((0 as i32))))) {
                if (((*(__loc_sde_prop).wrapping_offset(((0 as i32)) as isize))).is_mandatory) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw offset prop name:%s count: %d\n\0".as_ptr()) as *const u8), ((b"_validate_dt_entry\0".as_ptr()) as *const u8), (1200 as i32), ((*(__loc_sde_prop).wrapping_offset(((0 as i32)) as isize))).prop_name, (*(off_count))) };
                    rc = ((22 as i32)).wrapping_neg();
                }
                (*(off_count)) = (0 as i32);
                memset(((prop_count) as *mut core::ffi::c_void), (0 as i32), (((4u64)).wrapping_mul(((prop_size) as u64))));
                return rc;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (prop_size))) { break '__kf_loop_1; }
                match ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type) as i128) {
                    1 => '__kf_sw_2: {
                        rc = of_property_read_u32(((np) as *const device_node), ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
                        if (!((rc) != 0)) {
                            (*(prop_count).wrapping_offset((i) as isize)) = (1 as i32);
                        }
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        (*(prop_count).wrapping_offset((i) as isize)) = of_property_count_u32_elems(((np) as *const device_node), ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) as *const u8));
                        if (((*(prop_count).wrapping_offset((i) as isize))) < ((0 as i32))) {
                            rc = (*(prop_count).wrapping_offset((i) as isize));
                        }
                        break '__kf_sw_2;
                    },
                    4 => '__kf_sw_2: {
                        (*(prop_count).wrapping_offset((i) as isize)) = of_property_count_strings(((np) as *const device_node), ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) as *const u8));
                        if (((*(prop_count).wrapping_offset((i) as isize))) < ((0 as i32))) {
                            rc = (*(prop_count).wrapping_offset((i) as isize));
                        }
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        if !(of_get_property(((np) as *const device_node), ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) as *const u8), (((&raw mut (val))) as *mut i32))).is_null() {
                            (*(prop_count).wrapping_offset((i) as isize)) = (({ let __a: u64 = ((val) as u64); let __b: u64 = (8 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                        } else {
                            (*(prop_count).wrapping_offset((i) as isize)) = (0 as i32);
                        }
                        break '__kf_sw_2;
                    },
                    6 => '__kf_sw_2: {
                        snp = of_get_child_by_name(((np) as *const device_node), ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) as *const u8));
                        if (!(!(snp).is_null())) {
                            rc = ((22 as i32)).wrapping_neg();
                        }
                        break '__kf_sw_2;
                    },
                    0 => '__kf_sw_2: {
                        (*(prop_count).wrapping_offset((i) as isize)) = (1 as i32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid property type:%d\n\0".as_ptr()) as *const u8), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type);
                            } else {
                                (0 as i32);
                            }
                        }
                        break '__kf_sw_2;
                    },
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"prop id:%d prop name:%s prop type:%d prop_count:%d\n\0".as_ptr()) as *const u8), i, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type, (*(prop_count).wrapping_offset((i) as isize)));
                    } else {
                        (0 as i32);
                    }
                }
                if (((((rc) != 0) && ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).is_mandatory) != 0))) && (((((((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32)))) || (((((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type) == ((((6 as i32)) as u32))))))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]prop:%s not present\n\0".as_ptr()) as *const u8), ((b"_validate_dt_entry\0".as_ptr()) as *const u8), (1263 as i32), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) };
                    break '__lbl_end;
                } else {
                    if ((((((((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32)))) || (((((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type) == ((0 as u32)))))) || (((((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type) == ((((6 as i32)) as u32))))) {
                        rc = (0 as i32);
                        continue '__kf_loop_1;
                    }
                }
                if ((((!(off_count).is_null()) && ((((*(prop_count).wrapping_offset((i) as isize))) != ((*(off_count))))))) && ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).is_mandatory) != 0)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]prop:%s count:%d is different compared to offset array:%d\n\0".as_ptr()) as *const u8), ((b"_validate_dt_entry\0".as_ptr()) as *const u8), (1277 as i32), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, (*(prop_count).wrapping_offset((i) as isize)), (*(off_count))) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                } else {
                    if ((!(off_count).is_null()) && ((((*(prop_count).wrapping_offset((i) as isize))) != ((*(off_count)))))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"prop:%s count:%d is different compared to offset array:%d\n\0".as_ptr()) as *const u8), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, (*(prop_count).wrapping_offset((i) as isize)), (*(off_count)));
                            } else {
                                (0 as i32);
                            }
                        }
                        rc = (0 as i32);
                    }
                }
                if (((*(prop_count).wrapping_offset((i) as isize))) < ((0 as i32))) {
                    (*(prop_count).wrapping_offset((i) as isize)) = (0 as i32);
                    if (((*(__loc_sde_prop).wrapping_offset((i) as isize))).is_mandatory) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]prop:%s count:%d is negative\n\0".as_ptr()) as *const u8), ((b"_validate_dt_entry\0".as_ptr()) as *const u8), (1291 as i32), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, (*(prop_count).wrapping_offset((i) as isize))) };
                        rc = ((22 as i32)).wrapping_neg();
                    } else {
                        rc = (0 as i32);
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"prop:%s count:%d is negative\n\0".as_ptr()) as *const u8), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, (*(prop_count).wrapping_offset((i) as isize)));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1305
unsafe extern "C" fn _read_dt_entry(mut np: *mut device_node, mut __loc_sde_prop: *mut sde_prop_type, mut prop_size: u32, mut prop_count: *mut i32, mut prop_exists: *mut bool, mut prop_value: *mut sde_prop_value) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (prop_size))) { break '__kf_loop_1; }
                (*(prop_exists).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
                match ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type) as i128) {
                    1 => '__kf_sw_2: {
                        rc = of_property_read_u32(((np) as *const device_node), ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) as *const u8), (((((((&raw mut (*((prop_value).wrapping_offset((i) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"prop id:%d prop name:%s prop type:%d value:0x%x\n\0".as_ptr()) as *const u8), i, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type, (*((((&raw mut (*((prop_value).wrapping_offset((i) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                            } else {
                                (0 as i32);
                            }
                        }
                        if (rc) != 0 {
                            (*(prop_exists).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
                        }
                        break '__kf_sw_2;
                    },
                    0 => '__kf_sw_2: {
                        (*((((&raw mut (*((prop_value).wrapping_offset((i) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((of_property_read_bool(((np) as *const device_node), ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) as *const u8))) as u32);
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"prop id:%d prop name:%s prop type:%d value:0x%x\n\0".as_ptr()) as *const u8), i, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type, (*((((&raw mut (*((prop_value).wrapping_offset((i) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                            } else {
                                (0 as i32);
                            }
                        }
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        rc = _parse_dt_u32_handler(np, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, (((((((&raw mut (*((prop_value).wrapping_offset((i) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (*(prop_count).wrapping_offset((i) as isize)), (((*(__loc_sde_prop).wrapping_offset((i) as isize))).is_mandatory) != 0);
                        if (((rc) != 0) && ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).is_mandatory) != 0)) {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s prop validation success but read failed\n\0".as_ptr()) as *const u8), ((b"_read_dt_entry\0".as_ptr()) as *const u8), (1343 as i32), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) };
                            (*(prop_exists).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
                            break '__lbl_end;
                        } else {
                            if (rc) != 0 {
                                (*(prop_exists).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
                            }
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"prop id:%d prop name:%s prop type:%d\0".as_ptr()) as *const u8), i, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type);
                                } else {
                                    (0 as i32);
                                }
                            }
                            {
                                j = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < ((*(prop_count).wrapping_offset((i) as isize))))) { break '__kf_loop_3; }
                                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b" value[%d]:0x%x \0".as_ptr()) as *const u8), j, (*((((&raw mut (*((prop_value).wrapping_offset((i) as isize))).value)) as *mut u32)).wrapping_offset((j) as isize)));
                                    } else {
                                        (0 as i32);
                                    }
                                }
                            }
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
                                } else {
                                    (0 as i32);
                                }
                            }
                        }
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        rc = _parse_dt_bit_offset(np, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, prop_value, ((i) as u32), (((*(prop_count).wrapping_offset((i) as isize))) as u32), (((*(__loc_sde_prop).wrapping_offset((i) as isize))).is_mandatory) != 0);
                        if (((rc) != 0) && ((((*(__loc_sde_prop).wrapping_offset((i) as isize))).is_mandatory) != 0)) {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s prop validation success but read failed\n\0".as_ptr()) as *const u8), ((b"_read_dt_entry\0".as_ptr()) as *const u8), (1368 as i32), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name) };
                            (*(prop_exists).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
                            break '__lbl_end;
                        } else {
                            if (rc) != 0 {
                                (*(prop_exists).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
                            }
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"prop id:%d prop name:%s prop type:%d\0".as_ptr()) as *const u8), i, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).prop_name, ((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type);
                                } else {
                                    (0 as i32);
                                }
                            }
                            {
                                j = (0 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < ((*(prop_count).wrapping_offset((i) as isize))))) { break '__kf_loop_4; }
                                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"count[%d]: bit:0x%x off:0x%x\n\0".as_ptr()) as *const u8), j, (*((((((((&raw mut (*((prop_value).wrapping_offset((i) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((((((&raw mut (*((prop_value).wrapping_offset((i) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
                                    } else {
                                        (0 as i32);
                                    }
                                }
                            }
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
                                } else {
                                    (0 as i32);
                                }
                            }
                        }
                        break '__kf_sw_2;
                    },
                    6 => '__kf_sw_2: {
                        rc = (0 as i32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid property type:%d\n\0".as_ptr()) as *const u8), ((*(__loc_sde_prop).wrapping_offset((i) as isize))).r#type);
                            } else {
                                (0 as i32);
                            }
                        }
                        break '__kf_sw_2;
                    },
                }
                rc = (0 as i32);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1417
unsafe extern "C" fn sde_get_dt_props(mut np: *mut device_node, mut prop_max: u64, mut __loc_sde_prop: *mut sde_prop_type, mut prop_size: u32, mut off_count: *mut u32) -> *mut sde_dt_props {
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_props: {
        '__lbl_free_vals: {
            rc = ((12 as i32)).wrapping_neg();
            props = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((328u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((328u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_dt_props);
            if (!(!(props).is_null())) {
                return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut sde_dt_props);
            }
            (*(props)).values = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(prop_max, (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(prop_max, (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_prop_value);
            if (!(!((*(props)).values).is_null())) {
                break '__lbl_free_props;
            }
            rc = _validate_dt_entry(np, __loc_sde_prop, prop_size, (((&raw mut (*(props)).counts)) as *mut i32), ((off_count) as *mut i32));
            if (rc) != 0 {
                break '__lbl_free_vals;
            }
            rc = _read_dt_entry(np, __loc_sde_prop, prop_size, (((&raw mut (*(props)).counts)) as *mut i32), (((&raw mut (*(props)).exists)) as *mut bool), (*(props)).values);
            if (rc) != 0 {
                break '__lbl_free_vals;
            }
            return props;
        } // label: free_vals
        kvfree((((*(props)).values) as *const core::ffi::c_void));
    } // label: free_props
    kvfree(((props) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut sde_dt_props);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props)
}

// source line 1453
unsafe extern "C" fn sde_put_dt_props(mut props: *mut sde_dt_props) {
    if (!(!(props).is_null())) {
        return;
    }
    kvfree((((*(props)).values) as *const core::ffi::c_void));
    kvfree(((props) as *const core::ffi::c_void));
}

// source line 1462
unsafe extern "C" fn _add_to_irq_offset_list(mut sde_cfg: *mut sde_mdss_cfg, mut blk_type: u32, mut instance: u32, mut offset: u32) -> i32 {
    let mut item: *mut sde_intr_irq_offsets = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_intr_irq_offsets);
    let mut err: bool = ((0 as i32)) != 0;
    match ((blk_type) as i128) {
        0 => '__kf_sw_1: {
            if ((instance) >= ((((4 as i32)) as u32))) {
                err = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((instance) >= ((((13 as i32)) as u32))) {
                err = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((instance) >= ((((3 as i32)) as u32))) {
                err = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((instance) >= ((((13 as i32)) as u32))) {
                err = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((instance) >= ((((5 as i32)) as u32))) {
                err = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((instance) >= ((((5 as i32)) as u32))) {
                err = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hwblk_type: %d\0".as_ptr()) as *const u8), ((b"_add_to_irq_offset_list\0".as_ptr()) as *const u8), (1494 as i32), blk_type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    if err {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unable to map instance %d for blk type %d\0".as_ptr()) as *const u8), ((b"_add_to_irq_offset_list\0".as_ptr()) as *const u8), (1500 as i32), instance, blk_type) };
        return ((22 as i32)).wrapping_neg();
    }
    item = sde_hw_intr_list_lookup(sde_cfg, blk_type, instance);
    if IS_ERR_OR_NULL(((item) as *const core::ffi::c_void)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"adding intr type %d idx %d offset 0x%x\n\0".as_ptr()) as *const u8), blk_type, instance, offset);
            } else {
                (0 as i32);
            }
        }
    } else {
        if (((*(item)).base_offset) == (offset)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] duplicate intr %d/%d offset 0x%x, skipping\n\0".as_ptr()) as *const u8), blk_type, instance, offset) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s:%d] duplicate intr %d/%d offset 0x%x, skipping\n\0".as_ptr()) as *const u8), ((b"_add_to_irq_offset_list\0".as_ptr()) as *const u8), (1511 as i32), blk_type, instance, offset) };
                }
            }
            return (0 as i32);
        } else {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]type %d, idx %d in list with offset 0x%x != 0x%x\n\0".as_ptr()) as *const u8), ((b"_add_to_irq_offset_list\0".as_ptr()) as *const u8), (1515 as i32), blk_type, instance, (*(item)).base_offset, offset) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    item = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_intr_irq_offsets);
    if (!(!(item).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]memory allocation failed!\n\0".as_ptr()) as *const u8), ((b"_add_to_irq_offset_list\0".as_ptr()) as *const u8), (1521 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(item)).list)) as *mut list_head));
    (*(item)).r#type = blk_type;
    (*(item)).instance_idx = instance;
    (*(item)).base_offset = offset;
    list_add_tail((((&raw mut (*(item)).list)) as *mut list_head), (((&raw mut (*(sde_cfg)).irq_offset_list)) as *mut list_head));
    return (0 as i32);
}

// source line 1535
unsafe extern "C" fn _sde_sspp_setup_vcm(mut sspp: *mut sde_sspp_cfg, mut props: *const sde_dt_props, mut name: *const u8, mut blk: *mut sde_pp_blk, mut r#type: u32, mut prop: u32, mut versioned: bool) -> bool {
    let mut exists: bool = (*((((&raw const (*(props)).exists)) as *const bool)).wrapping_offset((prop) as isize));
    if exists {
        (*(blk)).id = r#type;
        (*(blk)).len = (0 as u32);
        set_bit(((r#type) as i64), ((((sde_sspp_cfg::__fld_ptr_features_ext(((sspp) as *mut sde_sspp_cfg))) as *mut u64)) as *mut u64));
        (*(blk)).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset((prop) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(blk)).regdma_base = (if (((*(blk)).base) >= ((*((*(sspp)).sblk)).top_off)) { (((*(blk)).base).wrapping_sub((*((*(sspp)).sblk)).top_off)) } else { (*(blk)).base });
        snprintf((((&raw mut (*(blk)).name)) as *mut u8), (((16 as i32)) as u64), ((b"%s%u\0".as_ptr()) as *const u8), name, (((*(sspp)).id).wrapping_sub((((1 as i32)) as u32))));
        if versioned {
            (*(blk)).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset((prop) as isize))).value)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        }
    } else {
        (*(blk)).id = (0 as u32);
    }
    return exists;
}

// source line 1559
unsafe extern "C" fn _sde_sspp_setup_vigs_pp(mut props: *mut sde_dt_props, mut sde_cfg: *mut sde_mdss_cfg, mut sspp: *mut sde_sspp_cfg) {
    let mut sblk: *mut sde_sspp_sub_blks = (*(sspp)).sblk;
    if (!(!(props).is_null())) {
        return;
    }
    if (((*(sde_cfg)).csc_type) == ((((4 as i32)) as u32))) {
        _sde_sspp_setup_vcm(sspp, ((props) as *const sde_dt_props), ((b"sspp_csc\0".as_ptr()) as *const u8), (((&raw mut (*(sblk)).csc_blk)) as *mut sde_pp_blk), (((4 as i32)) as u32), (((4 as i32)) as u32), ((0 as i32)) != 0);
    } else {
        if (((*(sde_cfg)).csc_type) == ((((5 as i32)) as u32))) {
            _sde_sspp_setup_vcm(sspp, ((props) as *const sde_dt_props), ((b"sspp_csc\0".as_ptr()) as *const u8), (((&raw mut (*(sblk)).csc_blk)) as *mut sde_pp_blk), (((5 as i32)) as u32), (((4 as i32)) as u32), ((0 as i32)) != 0);
        }
    }
    _sde_sspp_setup_vcm(sspp, ((props) as *const sde_dt_props), ((b"sspp_hsic\0".as_ptr()) as *const u8), (((&raw mut (*(sblk)).hsic_blk)) as *mut sde_pp_blk), (((6 as i32)) as u32), (((5 as i32)) as u32), ((1 as i32)) != 0);
    _sde_sspp_setup_vcm(sspp, ((props) as *const sde_dt_props), ((b"sspp_memcolor\0".as_ptr()) as *const u8), (((&raw mut (*(sblk)).memcolor_blk)) as *mut sde_pp_blk), (((7 as i32)) as u32), (((6 as i32)) as u32), ((1 as i32)) != 0);
    _sde_sspp_setup_vcm(sspp, ((props) as *const sde_dt_props), ((b"sspp_pcc\0".as_ptr()) as *const u8), (((&raw mut (*(sblk)).pcc_blk)) as *mut sde_pp_blk), (((8 as i32)) as u32), (((7 as i32)) as u32), ((1 as i32)) != 0);
    _sde_sspp_setup_vcm(sspp, ((props) as *const sde_dt_props), ((b"sspp_vig_gamut\0".as_ptr()) as *const u8), (((&raw mut (*(sblk)).gamut_blk)) as *mut sde_pp_blk), (((14 as i32)) as u32), (((8 as i32)) as u32), ((1 as i32)) != 0);
    _sde_sspp_setup_vcm(sspp, ((props) as *const sde_dt_props), ((b"sspp_vig_igc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_pp_blk), (((13 as i32)) as u32), (((9 as i32)) as u32), ((1 as i32)) != 0);
    if (*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((10 as i32)) as isize)) {
        set_bit((((17 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
        (*((((&raw mut (*(sblk)).unmult_offset)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((7840 as i32)) as u32);
    }
}

// source line 1594
unsafe extern "C" fn _sde_sspp_setup_vigs(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut props: [*mut sde_dt_props; 2] = core::mem::zeroed::<[*mut sde_dt_props; 2]>();
    let mut props_tmp: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut snp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut vig_count: i32 = 0 as i32;
    let mut vcm_count: i32 = 0 as i32;
    let mut r#type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut vcm_snp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut sspp: *mut sde_sspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_cfg);
    let mut sblk: *mut sde_sspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_sub_blks);
    '__lbl_end: {
        i = (0 as i32);
        j = (0 as i32);
        rc = (0 as i32);
        props = { let mut __init: [*mut sde_dt_props; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
__init };
        props_tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
        snp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        vig_count = (0 as i32);
        vcm_count = (0 as i32);
        snp = of_get_child_by_name(((np) as *const device_node), ((((*((((&raw mut (sspp_prop))) as *mut sde_prop_type)).wrapping_offset(((7 as i32)) as isize))).prop_name) as *const u8));
        if (!(!(snp).is_null())) {
            return (0 as i32);
        }
        vcm_count = of_get_child_count(((snp) as *const device_node));
        if ((vcm_count) > ((0 as i32))) {
            if ((vcm_count) > ((2 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]exceeded max vcm sub-block count!\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_vigs\0".as_ptr()) as *const u8), (1614 as i32)) };
                vcm_count = (2 as i32);
            }
            {
                vcm_snp = of_get_next_child(((snp) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((snp) as *const device_node), vcm_snp); vcm_snp = __v; __v }; }
                    if !(((vcm_snp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                    props_tmp = sde_get_dt_props(vcm_snp, (((20 as i32)) as u64), (((&raw mut (vig_prop))) as *mut sde_prop_type), (((20 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
                    if __kforge_is_err(((props_tmp) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((props_tmp) as *const core::ffi::c_void))) as i32);
                        props_tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
                        break '__lbl_end;
                    }
                    if (!((*((((&raw mut (*(props_tmp)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vcm rect index must be specified!\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_vigs\0".as_ptr()) as *const u8), (1629 as i32)) };
                        break '__lbl_end;
                    }
                    i = (((*((((&raw mut (*(((*(props_tmp)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
                    if ((i) >= ((2 as i32))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid vcm rect index: %d\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_vigs\0".as_ptr()) as *const u8), (1635 as i32), i) };
                        break '__lbl_end;
                    } else {
                        if (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props))) {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vcm rect index must be unique! repeat: %d\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_vigs\0".as_ptr()) as *const u8), (1638 as i32), i) };
                            break '__lbl_end;
                        }
                    }
                    (*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((i) as isize)) = props_tmp;
                    props_tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
                }
            }
        } else {
            (*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize)) = sde_get_dt_props(snp, (((20 as i32)) as u64), (((&raw mut (vig_prop))) as *mut sde_prop_type), (((20 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).sspp_count))) { break '__kf_loop_2; }
                sspp = ((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize);
                sblk = (*(sspp)).sblk;
                of_property_read_string_index(((np) as *const device_node), ((((*((((&raw mut (sspp_prop))) as *mut sde_prop_type)).wrapping_offset(((2 as i32)) as isize))).prop_name) as *const u8), i, (((&raw mut (r#type))) as *mut *const u8));
                if (strcmp(r#type, ((b"vig\0".as_ptr()) as *const u8))) != 0 {
                    continue '__kf_loop_2;
                }
                (*(sblk)).maxlinewidth = (*(sde_cfg)).vig_sspp_linewidth;
                (*(sblk)).scaling_linewidth = (*(sde_cfg)).scaling_linewidth;
                (*(sblk)).maxupscale = (((20 as i32)) as u32);
                (*(sblk)).maxdwnscale = (((4 as i32)) as u32);
                (*(sspp)).id = (((((1 as i32)).wrapping_add(vig_count))) as u32);
                snprintf((((&raw mut (*(sspp)).name)) as *mut u8), (((16 as i32)) as u64), ((b"sspp_%u\0".as_ptr()) as *const u8), (((*(sspp)).id).wrapping_sub((((1 as i32)) as u32))));
                (*(sspp)).clk_ctrl = (((((1 as i32)).wrapping_add(vig_count))) as u32);
                (*(sspp)).r#type = (0 as u32);
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
                if (((*(sde_cfg)).vbif_qos_nlvl) == ((((8 as i32)) as u32))) {
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
                }
                { let __old = vig_count; let __nv = (__old).wrapping_add(1); vig_count = __nv; __old };
                if ((!((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize))).is_null()) && (((((*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize)))).exists)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0)) {
                    (*(sblk)).top_off = (*((((&raw mut (*(((*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize)))).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                } else {
                    (*(sblk)).top_off = (((512 as i32)) as u32);
                }
                (*(sblk)).format_list = (((*(sde_cfg)).vig_formats) as *const sde_format_extended);
                (*(sblk)).virt_format_list = (((*(sde_cfg)).virt_vig_formats) as *const sde_format_extended);
                (*(sblk)).num_fp16_igc_blk = (0 as u32);
                (*(sblk)).num_fp16_gc_blk = (0 as u32);
                (*(sblk)).num_fp16_csc_blk = (0 as u32);
                (*(sblk)).num_fp16_unmult_blk = (0 as u32);
                (*(sblk)).num_ucsc_igc_blk = (0 as u32);
                (*(sblk)).num_ucsc_gc_blk = (0 as u32);
                (*(sblk)).num_ucsc_csc_blk = (0 as u32);
                (*(sblk)).num_ucsc_unmult_blk = (0 as u32);
                (*(sblk)).num_ucsc_alpha_dither_blk = (0 as u32);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_3; }
                        if (!(!((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))).is_null())) {
                            continue '__kf_loop_3;
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_fp16_igc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).fp16_igc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((28 as i32)) as u32), (((11 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_fp16_igc_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_fp16_gc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).fp16_gc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((29 as i32)) as u32), (((12 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_fp16_gc_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_fp16_csc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).fp16_csc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((30 as i32)) as u32), (((13 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_fp16_csc_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_fp16_unmult\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).fp16_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((31 as i32)) as u32), (((14 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_fp16_unmult_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_ucsc_igc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_igc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((35 as i32)) as u32), (((15 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_ucsc_igc_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_ucsc_gc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_gc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((36 as i32)) as u32), (((16 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_ucsc_gc_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_ucsc_csc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((37 as i32)) as u32), (((17 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_ucsc_csc_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_ucsc_unmult\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((38 as i32)) as u32), (((18 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_ucsc_unmult_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                        if _sde_sspp_setup_vcm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_vig_ucsc_alpha_dither\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_alpha_dither_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((39 as i32)) as u32), (((19 as i32)) as u32), ((1 as i32)) != 0) {
                            { let __lp = ((&raw mut (*(sblk)).num_ucsc_alpha_dither_blk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                }
                if ((!((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize))).is_null()) && ((((((((*(sde_cfg)).qseed_sw_lib_rev) == ((((2 as i32)) as u32)))) || ((((*(sde_cfg)).qseed_sw_lib_rev) == ((((3 as i32)) as u32)))))) || ((((*(sde_cfg)).qseed_sw_lib_rev) == ((((22 as i32)) as u32))))))) {
                    set_bit((((*(sde_cfg)).qseed_sw_lib_rev) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
                    ((*(sblk)).scaler_blk).id = (*(sde_cfg)).qseed_sw_lib_rev;
                    ((*(sblk)).scaler_blk).base = (*((((&raw mut (*(((*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize)))).values).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    ((*(sblk)).scaler_blk).len = (*((((&raw mut (*(((*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize)))).values).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    ((*(sblk)).scaler_blk).regdma_base = (if ((((*(sblk)).scaler_blk).base) >= ((*(sblk)).top_off)) { ((((*(sblk)).scaler_blk).base).wrapping_sub((*(sblk)).top_off)) } else { ((*(sblk)).scaler_blk).base });
                    snprintf((((&raw mut ((*(sblk)).scaler_blk).name)) as *mut u8), (((16 as i32)) as u64), ((b"sspp_scaler%u\0".as_ptr()) as *const u8), (((*(sspp)).id).wrapping_sub((((1 as i32)) as u32))));
                }
                _sde_sspp_setup_vigs_pp((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize)), sde_cfg, sspp);
                if (((*(sde_cfg)).true_inline_rot_rev) > ((0 as u32))) {
                    set_bit((((23 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
                    (*(sblk)).in_rot_format_list = (((*(sde_cfg)).inline_rot_formats) as *const sde_format_extended);
                    (*(sblk)).in_rot_maxheight = (((1088 as i32)) as u32);
                }
                if (((((((*(sde_cfg)).true_inline_rot_rev) == ((((512 as i32)) as u32)))) || ((((*(sde_cfg)).true_inline_rot_rev) == ((((513 as i32)) as u32)))))) || ((((*(sde_cfg)).true_inline_rot_rev) == ((((514 as i32)) as u32))))) {
                    set_bit((((25 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
                    (*(sblk)).in_rot_maxdwnscale_rt_num = (((4 as i32)) as u32);
                    (*(sblk)).in_rot_maxdwnscale_rt_denom = (((1 as i32)) as u32);
                    (*(sblk)).in_rot_maxdwnscale_nrt = (((4 as i32)) as u32);
                    (*(sblk)).in_rot_maxdwnscale_rt_nopd_num = (((11 as i32)) as u32);
                    (*(sblk)).in_rot_maxdwnscale_rt_nopd_denom = (((5 as i32)) as u32);
                } else {
                    if (((*(sde_cfg)).true_inline_rot_rev) == ((((256 as i32)) as u32))) {
                        (*(sblk)).in_rot_maxdwnscale_rt_num = (((11 as i32)) as u32);
                        (*(sblk)).in_rot_maxdwnscale_rt_denom = (((5 as i32)) as u32);
                        (*(sblk)).in_rot_maxdwnscale_nrt = (((4 as i32)) as u32);
                    }
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((27 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((27 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    set_bit((((27 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
                }
            }
        }
    } // label: end
    sde_put_dt_props(props_tmp);
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
            sde_put_dt_props((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((i) as isize)));
        }
    }
    return rc;
    0 as i32
}

// source line 1822
unsafe extern "C" fn _sde_sspp_setup_dgm(mut sspp: *mut sde_sspp_cfg, mut props: *const sde_dt_props, mut name: *const u8, mut blk: *mut sde_pp_blk, mut r#type: u32, mut prop: u32, mut versioned: bool) {
    (*(blk)).id = r#type;
    (*(blk)).len = (0 as u32);
    set_bit(((r#type) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
    (*(blk)).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset((prop) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(blk)).regdma_base = (if (((*(blk)).base) >= ((*((*(sspp)).sblk)).top_off)) { (((*(blk)).base).wrapping_sub((*((*(sspp)).sblk)).top_off)) } else { (*(blk)).base });
    snprintf((((&raw mut (*(blk)).name)) as *mut u8), (((16 as i32)) as u64), ((b"%s%u\0".as_ptr()) as *const u8), name, (((*(sspp)).id).wrapping_sub((((9 as i32)) as u32))));
    if versioned {
        (*(blk)).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset((prop) as isize))).value)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    }
}

// source line 1837
unsafe extern "C" fn _sde_sspp_setup_dmas(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut dma_count: i32 = 0 as i32;
    let mut dgm_count: i32 = 0 as i32;
    let mut props: [*mut sde_dt_props; 2] = core::mem::zeroed::<[*mut sde_dt_props; 2]>();
    let mut props_tmp: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut snp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut r#type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dgm_snp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut sspp: *mut sde_sspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_cfg);
    let mut sblk: *mut sde_sspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_sub_blks);
    '__lbl_end: {
        i = (0 as i32);
        rc = (0 as i32);
        dma_count = (0 as i32);
        dgm_count = (0 as i32);
        props = { let mut __init: [*mut sde_dt_props; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
__init };
        props_tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
        snp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        snp = of_get_child_by_name(((np) as *const device_node), ((((*((((&raw mut (sspp_prop))) as *mut sde_prop_type)).wrapping_offset(((8 as i32)) as isize))).prop_name) as *const u8));
        if !(snp).is_null() {
            dgm_count = of_get_child_count(((snp) as *const device_node));
            if ((dgm_count) > ((0 as i32))) {
                if ((dgm_count) > ((2 as i32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]too many dgm subblocks defined\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_dmas\0".as_ptr()) as *const u8), (1854 as i32)) };
                    break '__lbl_end;
                }
                {
                    dgm_snp = of_get_next_child(((snp) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((snp) as *const device_node), dgm_snp); dgm_snp = __v; __v }; }
                        if !(((dgm_snp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                        props_tmp = sde_get_dt_props(dgm_snp, (((15 as i32)) as u64), (((&raw mut (dma_prop))) as *mut sde_prop_type), (((15 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
                        if __kforge_is_err(((props_tmp) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err(((props_tmp) as *const core::ffi::c_void))) as i32);
                            props_tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
                            break '__lbl_end;
                        } else {
                            if (!((*((((&raw mut (*(props_tmp)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)))) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dgm sub-block index must be defined\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_dmas\0".as_ptr()) as *const u8), (1867 as i32)) };
                                break '__lbl_end;
                            }
                        }
                        i = (((*((((&raw mut (*(((*(props_tmp)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
                        if ((i) >= ((2 as i32))) {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dgm sub-block index greater than max: %d\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_dmas\0".as_ptr()) as *const u8), (1873 as i32), i) };
                            break '__lbl_end;
                        } else {
                            if (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props))) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dgm sub-block index already defined: %d\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_dmas\0".as_ptr()) as *const u8), (1876 as i32), i) };
                                break '__lbl_end;
                            }
                        }
                        (*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((i) as isize)) = props_tmp;
                        props_tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).sspp_count))) { break '__kf_loop_2; }
                sspp = ((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize);
                sblk = (*(sspp)).sblk;
                of_property_read_string_index(((np) as *const device_node), ((((*((((&raw mut (sspp_prop))) as *mut sde_prop_type)).wrapping_offset(((2 as i32)) as isize))).prop_name) as *const u8), i, (((&raw mut (r#type))) as *mut *const u8));
                if (strcmp(r#type, ((b"dma\0".as_ptr()) as *const u8))) != 0 {
                    continue '__kf_loop_2;
                }
                (*(sblk)).maxupscale = (((1 as i32)) as u32);
                (*(sblk)).maxdwnscale = (((1 as i32)) as u32);
                (*(sblk)).format_list = (((*(sde_cfg)).dma_formats) as *const sde_format_extended);
                (*(sblk)).virt_format_list = (((*(sde_cfg)).dma_formats) as *const sde_format_extended);
                (*(sspp)).id = (((((9 as i32)).wrapping_add(dma_count))) as u32);
                (*(sspp)).clk_ctrl = (((((9 as i32)).wrapping_add(dma_count))) as u32);
                snprintf((((&raw mut (*(sspp)).name)) as *mut u8), (((16 as i32)) as u64), ((b"sspp_%u\0".as_ptr()) as *const u8), (((*(sspp)).id).wrapping_sub((((1 as i32)) as u32))));
                (*(sspp)).r#type = (((1 as i32)) as u32);
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
                if (((*(sde_cfg)).vbif_qos_nlvl) == ((((8 as i32)) as u32))) {
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
                }
                { let __old = dma_count; let __nv = (__old).wrapping_add(1); dma_count = __nv; __old };
                if ((((*(sblk)).cac_mode) & ((1 as i32)))) != 0 {
                    (*(sblk)).cac_format_list = (((*(sde_cfg)).cac_formats) as *const sde_format_extended);
                }
                if ((!((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize))).is_null()) && (((((*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize)))).exists)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0)) {
                    (*(sblk)).top_off = (*((((&raw mut (*(((*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset(((0 as i32)) as isize)))).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                } else {
                    (*(sblk)).top_off = (((512 as i32)) as u32);
                }
                (*(sblk)).num_igc_blk = ((dgm_count) as u32);
                (*(sblk)).num_gc_blk = ((dgm_count) as u32);
                (*(sblk)).num_dgm_csc_blk = ((dgm_count) as u32);
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_3; }
                        if (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props))) {
                            continue '__kf_loop_3;
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((2 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_igc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((15 as i32)) as u32), (((2 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_gc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).gc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((16 as i32)) as u32), (((3 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if ((*((((&raw mut (*(((*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).values).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                            set_bit((((18 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
                            if (((*(sde_cfg)).hw_rev) >= ((2147549184 as u32))) {
                                (*((((&raw mut (*(sblk)).unmult_offset)) as *mut u32)).wrapping_offset((j) as isize)) = (((((3588 as i32)).wrapping_add(((j).wrapping_mul((4096 as i32)))))) as u32);
                            } else {
                                (*((((&raw mut (*(sblk)).unmult_offset)) as *mut u32)).wrapping_offset((j) as isize)) = (((((2052 as i32)).wrapping_add(((j).wrapping_mul((4096 as i32)))))) as u32);
                            }
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((5 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dgm_csc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).dgm_csc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((19 as i32)) as u32), (((5 as i32)) as u32), ((0 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((6 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_fp16_igc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).fp16_igc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((28 as i32)) as u32), (((6 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((7 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_fp16_gc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).fp16_gc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((29 as i32)) as u32), (((7 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((8 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_fp16_csc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).fp16_csc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((30 as i32)) as u32), (((8 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((9 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_fp16_unmult\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).fp16_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((31 as i32)) as u32), (((9 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((10 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_ucsc_igc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_igc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((35 as i32)) as u32), (((10 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((11 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_ucsc_gc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_gc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((36 as i32)) as u32), (((11 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((12 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_ucsc_csc\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((37 as i32)) as u32), (((12 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((13 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_ucsc_unmult\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((38 as i32)) as u32), (((13 as i32)) as u32), ((1 as i32)) != 0);
                        }
                        if (*((((&raw mut (*((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize)))).exists)) as *mut bool)).wrapping_offset(((14 as i32)) as isize)) {
                            _sde_sspp_setup_dgm(sspp, (((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((j) as isize))) as *const sde_dt_props), ((b"sspp_dma_ucsc_alpha_dither\0".as_ptr()) as *const u8), (((((((&raw mut (*(sblk)).ucsc_alpha_dither_blk)) as *mut sde_pp_blk)).wrapping_offset((j) as isize))) as *mut sde_pp_blk), (((39 as i32)) as u32), (((14 as i32)) as u32), ((1 as i32)) != 0);
                        }
                    }
                }
            }
        }
    } // label: end
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
            sde_put_dt_props((*((((&raw mut (props))) as *mut *mut sde_dt_props)).wrapping_offset((i) as isize)));
        }
    }
    sde_put_dt_props(props_tmp);
    return rc;
    0 as i32
}

// source line 2023
unsafe extern "C" fn sde_sspp_set_features(mut sde_cfg: *mut sde_mdss_cfg, mut props: *const sde_dt_props) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).sspp_count))) { break '__kf_loop_1; }
            let mut sspp: *mut sde_sspp_cfg = ((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize);
            let mut sblk: *mut sde_sspp_sub_blks = (*(sspp)).sblk;
            (*(sblk)).maxlinewidth = (*(sde_cfg)).max_sspp_linewidth;
            if (*(sde_cfg)).has_line_insertion {
                set_bit((((34 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
            }
            (*(sblk)).smart_dma_priority = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((10 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
            if ((((*(sblk)).smart_dma_priority) != 0) && (((*(sde_cfg)).smart_dma_rev) != 0)) {
                set_bit((((*(sde_cfg)).smart_dma_rev) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
            }
            ((*(sblk)).src_blk).id = (((1 as i32)) as u32);
            set_bit((((1 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                set_bit((((5 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
            }
            if (((*(sde_cfg)).ts_prefill_rev) == ((((1 as i32)) as u32))) {
                set_bit((((3 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
            } else {
                if (((*(sde_cfg)).ts_prefill_rev) == ((((2 as i32)) as u32))) {
                    set_bit((((3 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
                    set_bit((((4 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
                }
            }
            if (((*(sde_cfg)).uidle_cfg).uidle_rev) != 0 {
                set_bit((((7 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
                if ((((*(sde_cfg)).uidle_cfg).uidle_rev) >= ((((259 as i32)) as u32))) {
                    set_bit((((8 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
                }
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                set_bit((((6 as i32)) as i64), (((((&raw mut (*(sspp)).perf_features)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                set_bit((((24 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                (*(sblk)).maxhdeciexp = (((4 as i32)) as u32);
                (*(sblk)).maxvdeciexp = (((4 as i32)) as u32);
            } else {
                (*(sblk)).maxhdeciexp = (0 as u32);
                (*(sblk)).maxvdeciexp = (0 as u32);
            }
            (*(sblk)).pixel_ram_size = (((51200 as i32)) as u32);
            if (((*((((&raw mut (*(((*(props)).values).wrapping_offset(((9 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) == ((((1 as i32)) as u32))) {
                set_bit((((9 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
            }
            if (*((((&raw const (*(props)).exists)) as *const bool)).wrapping_offset(((11 as i32)) as isize)) {
                (*(sblk)).max_per_pipe_bw = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((11 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
            } else {
                (*(sblk)).max_per_pipe_bw = (((2400000 as i32)) as u32);
            }
            if (*((((&raw const (*(props)).exists)) as *const bool)).wrapping_offset(((12 as i32)) as isize)) {
                (*(sblk)).max_per_pipe_bw_high = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((12 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
            } else {
                (*(sblk)).max_per_pipe_bw_high = (*(sblk)).max_per_pipe_bw;
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((37 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((37 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                set_bit((((32 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
            }
            if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((9 as u32))) {
                set_bit((((33 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
}

// source line 2101
unsafe extern "C" fn _sde_sspp_setup_cmn(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut sspp: *mut sde_sspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_cfg);
    let mut sblk: *mut sde_sspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_sub_blks);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        props = sde_get_dt_props(np, (((16 as i32)) as u64), (((&raw mut (sspp_prop))) as *mut sde_prop_type), (((16 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
        if __kforge_is_err(((props) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
        }
        if ((off_count) > ((12 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%d off_count exceeds MAX_BLOCKS, limiting to %d\n\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_cmn\0".as_ptr()) as *const u8), (2116 as i32), off_count, (12 as i32)) };
            off_count = (12 as i32);
        }
        (*(sde_cfg)).sspp_count = ((off_count) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (off_count))) { break '__kf_loop_1; }
                sspp = ((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize);
                sblk = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((1328u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((1328u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_sspp_sub_blks);
                if (!(!(sblk).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(sspp)).sblk = sblk;
            }
        }
        sde_sspp_set_features(sde_cfg, ((props) as *const sde_dt_props));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (off_count))) { break '__kf_loop_2; }
                sspp = ((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize);
                sblk = (*(sspp)).sblk;
                (*(sspp)).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(sspp)).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                snprintf((((&raw mut ((*(sblk)).src_blk).name)) as *mut u8), (((16 as i32)) as u64), ((b"sspp_src_%u\0".as_ptr()) as *const u8), (((*(sspp)).id).wrapping_sub((((1 as i32)) as u32))));
                if (((*(sspp)).clk_ctrl) >= ((((20 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: invalid clk ctrl: %d\n\0".as_ptr()) as *const u8), ((b"_sde_sspp_setup_cmn\0".as_ptr()) as *const u8), (2147 as i32), (((&raw mut ((*(sblk)).src_blk).name)) as *mut u8), (*(sspp)).clk_ctrl) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(sspp)).xin_id = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).src_blk).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    {
                        j = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*(sde_cfg)).mdp_count))) { break '__kf_loop_3; }
                            ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((j) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(sspp)).clk_ctrl) as isize))).reg_off = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((4 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                            ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((j) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(sspp)).clk_ctrl) as isize))).bit_off = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((4 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                            ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((j) as isize))).clk_status)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(sspp)).clk_ctrl) as isize))).reg_off = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((5 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                            ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((j) as isize))).clk_status)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(sspp)).clk_ctrl) as isize))).bit_off = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((5 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                        }
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"xin:%d ram:%d clk%d:%x/%d\n\0".as_ptr()) as *const u8), (*(sspp)).xin_id, (*(sblk)).pixel_ram_size, (*(sspp)).clk_ctrl, ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(sspp)).clk_ctrl) as isize))).reg_off, ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(sspp)).clk_ctrl) as isize))).bit_off);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                if (((((((((*(sde_cfg)).cac_version) == ((((40 as i32)) as u32)))) && (((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((13 as i32)) as isize))) as i32)) != 0))) && (((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((14 as i32)) as isize))) as i32)) != 0))) && ((((*((((&raw mut (*(props)).counts)) as *mut i32)).wrapping_offset(((15 as i32)) as isize))) == (((off_count).wrapping_mul((2 as i32))))))) {
                    (*(sblk)).cac_mode = (((*((((&raw mut (*(((*(props)).values).wrapping_offset(((13 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                    {
                        j = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((2 as i32)))) { break '__kf_loop_4; }
                            (*((((&raw mut (*(sblk)).cac_parent_rec)) as *mut u32)).wrapping_offset((j) as isize)) = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((14 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                            {
                                k = (0 as i32);
                                let mut __kf_first_5: bool = true;
                                '__kf_loop_5: loop {
                                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                    if !(((k) < ((2 as i32)))) { break '__kf_loop_5; }
                                    (*((((((((&raw mut (*(sblk)).cac_lm_pref)) as *mut [u32; 2])).wrapping_offset((k) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((15 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((((((off_count).wrapping_mul(k))).wrapping_add(i))) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                                }
                            }
                        }
                    }
                    set_bit((((40 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
                } else {
                    if (((((((*(sde_cfg)).cac_version) == ((((41 as i32)) as u32)))) && (((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((13 as i32)) as isize))) as i32)) != 0))) && ((((*((((&raw mut (*(props)).counts)) as *mut i32)).wrapping_offset(((15 as i32)) as isize))) == (((off_count).wrapping_mul((2 as i32))))))) {
                        (*(sblk)).cac_mode = (((*((((&raw mut (*(((*(props)).values).wrapping_offset(((13 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                        {
                            j = (0 as i32);
                            let mut __kf_first_6: bool = true;
                            '__kf_loop_6: loop {
                                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < ((2 as i32)))) { break '__kf_loop_6; }
                                {
                                    k = (0 as i32);
                                    let mut __kf_first_7: bool = true;
                                    '__kf_loop_7: loop {
                                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                        if !(((k) < ((2 as i32)))) { break '__kf_loop_7; }
                                        (*((((((((&raw mut (*(sblk)).cac_lm_pref)) as *mut [u32; 2])).wrapping_offset((k) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((15 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((((((off_count).wrapping_mul(k))).wrapping_add(i))) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                                    }
                                }
                            }
                        }
                        set_bit((((41 as i32)) as i64), (((((&raw mut (*(sspp)).features)) as *mut u64)) as *mut u64));
                    }
                }
            }
        }
    } // label: end
    sde_put_dt_props(props);
    return rc;
    0 as i32
}

// source line 2211
unsafe extern "C" fn sde_sspp_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = _sde_sspp_setup_cmn(np, sde_cfg);
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_sspp_setup_vigs(np, sde_cfg);
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_sspp_setup_dmas(np, sde_cfg);
    return rc;
}

// source line 2229
unsafe extern "C" fn sde_ctl_hyp_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut ctl_hyp: *mut sde_ctl_hyp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ctl_hyp_cfg);
    let mut off_count: u32 = 0 as u32;
    if (!(!(sde_cfg).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument input param\n\0".as_ptr()) as *const u8), ((b"sde_ctl_hyp_parse_dt\0".as_ptr()) as *const u8), (2237 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    props = sde_get_dt_props(np, (((2 as i32)) as u64), (((&raw mut (ctl_hyp_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (off_count))) as *mut u32));
    if __kforge_is_err(((props) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
    }
    if (!((off_count) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid ctl hyp dt entry\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    ctl_hyp = (((&raw mut (*(sde_cfg)).ctl_hyp)) as *mut sde_ctl_hyp_cfg);
    (*(ctl_hyp)).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(ctl_hyp)).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(ctl_hyp)).id = (((1 as i32)) as u32);
    snprintf((((&raw mut (*(ctl_hyp)).name)) as *mut u8), (((16 as i32)) as u64), ((b"ctl_hyp\0".as_ptr()) as *const u8));
    sde_put_dt_props(props);
    return (0 as i32);
}

// source line 2262
unsafe extern "C" fn sde_ctl_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut ctl: *mut sde_ctl_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ctl_cfg);
    let mut off_count: u32 = 0 as u32;
    if (!(!(sde_cfg).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument input param\n\0".as_ptr()) as *const u8), ((b"sde_ctl_parse_dt\0".as_ptr()) as *const u8), (2271 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    props = sde_get_dt_props(np, (((3 as i32)) as u64), (((&raw mut (ctl_prop))) as *mut sde_prop_type), (((3 as u64)) as u32), (((&raw mut (off_count))) as *mut u32));
    if __kforge_is_err(((props) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
    }
    (*(sde_cfg)).ctl_count = off_count;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
            let mut disp_pref: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            ctl = ((((&raw mut (*(sde_cfg)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize);
            (*(ctl)).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
            (*(ctl)).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*(ctl)).id = (((((1 as i32)).wrapping_add(i))) as u32);
            snprintf((((&raw mut (*(ctl)).name)) as *mut u8), (((16 as i32)) as u64), ((b"ctl_%u\0".as_ptr()) as *const u8), (((*(ctl)).id).wrapping_sub((((1 as i32)) as u32))));
            of_property_read_string_index(((np) as *const device_node), ((((*((((&raw mut (ctl_prop))) as *mut sde_prop_type)).wrapping_offset(((2 as i32)) as isize))).prop_name) as *const u8), i, (((&raw mut (disp_pref))) as *mut *const u8));
            if ((!(disp_pref).is_null()) && ((!((strcmp(disp_pref, ((b"primary\0".as_ptr()) as *const u8))) != 0)))) {
                set_bit((((3 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
            if ((((i) < ((2 as i32)))) && ((!((((*(sde_cfg)).ctl_rev) == ((((256 as i32)) as u32))))))) {
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
            if ((i) < ((1 as i32))) {
                set_bit((((2 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
            if (((*(sde_cfg)).ctl_rev) == ((((256 as i32)) as u32))) {
                set_bit((((4 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
            if (((((((*(sde_cfg)).uidle_cfg).uidle_rev) >> (((8 as i32)) as u32))) != 0) && (((((*(sde_cfg)).uidle_cfg).uidle_rev) < ((((260 as i32)) as u32))))) {
                set_bit((((5 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
            if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((7 as u32))) {
                set_bit((((6 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
            if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((12 as u32))) {
                set_bit((((11 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
            if (((((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((12 as u32)))) && ((!((!((((*(sde_cfg)).ctl_hyp).base) != 0)))))) {
                set_bit((((12 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
            if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((11 as u32))) {
                set_bit((((10 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
    sde_put_dt_props(props);
    return (0 as i32);
}

// source line 2321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_mixer_set_preference(mut sde_cfg: *mut sde_mdss_cfg, mut num_lm: u32, mut disp_type: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut cnt: u32 = (0 as u32);
    let mut sec_cnt: u32 = (0 as u32);
    let mut lm_mask: u32 = (0 as u32);
    if ((disp_type) == ((((1 as i32)) as u32))) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sde_cfg)).mixer_count))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).features) & ((64 as u64)))) != 0 {
                    clear_bit((((6 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).features)) as *mut u64)) as *mut u64));
                    { let __old = sec_cnt; let __nv = (__old).wrapping_add(1); sec_cnt = __nv; __old };
                }
                clear_bit((((5 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).features)) as *mut u64)) as *mut u64));
                if ((cnt) < (num_lm)) {
                    set_bit((((5 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).features)) as *mut u64)) as *mut u64));
                    { let __old = lm_mask; let __nv = (__old | ((((((1 as u64)) << ((((((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).id).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); lm_mask = __nv; __nv };
                    { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                }
                if ((((((cnt) == (num_lm))) && (((sec_cnt) > ((((1 as i32)) as u32)))))) && ((!((((generic_test_bit(((((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))).id) as u64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).lm_pair_mask)) as *mut u64)) as *const u64))) as i32)) != 0)))) {
                    continue '__kf_loop_1;
                }
                if ((((cnt) >= (num_lm))) && (((cnt) < (((num_lm).wrapping_add(sec_cnt)))))) {
                    set_bit((((6 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).features)) as *mut u64)) as *mut u64));
                    { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                }
            }
        }
    } else {
        if ((disp_type) == ((((2 as i32)) as u32))) {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(sde_cfg)).mixer_count))) { break '__kf_loop_2; }
                    clear_bit((((6 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).features)) as *mut u64)) as *mut u64));
                    if ((((((cnt) == ((0 as u32)))) && (((num_lm) > ((((1 as i32)) as u32)))))) && ((!((((generic_test_bit(((((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))).id) as u64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).lm_pair_mask)) as *mut u64)) as *const u64))) as i32)) != 0)))) {
                        continue '__kf_loop_2;
                    }
                    if ((((cnt) < (num_lm))) && ((!((((((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).features) & ((32 as u64)))) != 0)))) {
                        set_bit((((6 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).features)) as *mut u64)) as *mut u64));
                        { let __old = lm_mask; let __nv = (__old | ((((((1 as u64)) << ((((((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).id).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); lm_mask = __nv; __nv };
                        { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                    }
                }
            }
        }
    }
    return lm_mask;
}

// source line 2391
unsafe extern "C" fn sde_mixer_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut off_count: u32 = 0 as u32;
    let mut blend_off_count: u32 = 0 as u32;
    let mut max_blendstages: u32 = 0 as u32;
    let mut lm_pair_mask: u32 = 0 as u32;
    let mut mixer: *mut sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_lm_cfg);
    let mut sblk: *mut sde_lm_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_lm_sub_blks);
    let mut pp_count: i32 = 0 as i32;
    let mut dspp_count: i32 = 0 as i32;
    let mut ds_count: i32 = 0 as i32;
    let mut mixer_count: i32 = 0 as i32;
    let mut pp_idx: u32 = 0 as u32;
    let mut dspp_idx: u32 = 0 as u32;
    let mut ds_idx: u32 = 0 as u32;
    let mut merge_3d_idx: u32 = 0 as u32;
    let mut mixer_base: u32 = 0 as u32;
    let mut mixer_id: u32 = 0 as u32;
    let mut parent_lm: u32 = 0 as u32;
    let mut snp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut blend_props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut blocks_props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut disp_pref: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cwb_pref: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dcwb_pref: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dummy_mixer_base: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_put_props: {
        '__lbl_put_blocks: {
            '__lbl_end: {
                rc = (0 as i32);
                snp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                blocks_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
                if (!(!(sde_cfg).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument input param\n\0".as_ptr()) as *const u8), ((b"sde_mixer_parse_dt\0".as_ptr()) as *const u8), (2404 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
                max_blendstages = (*(sde_cfg)).max_mixer_blendstages;
                props = sde_get_dt_props(np, (((8 as i32)) as u64), (((&raw mut (mixer_prop))) as *mut sde_prop_type), (((8 as u64)) as u32), (((&raw mut (off_count))) as *mut u32));
                if __kforge_is_err(((props) as *const core::ffi::c_void)) {
                    return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
                }
                pp_count = (((*(sde_cfg)).pingpong_count) as i32);
                dspp_count = (((*(sde_cfg)).dspp_count) as i32);
                ds_count = (((*(sde_cfg)).ds_count) as i32);
                snp = of_get_child_by_name(((np) as *const device_node), ((((*((((&raw mut (mixer_prop))) as *mut sde_prop_type)).wrapping_offset(((3 as i32)) as isize))).prop_name) as *const u8));
                if !(snp).is_null() {
                    blocks_props = sde_get_dt_props(snp, (((8 as i32)) as u64), (((&raw mut (mixer_blocks_prop))) as *mut sde_prop_type), (((1 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
                    if __kforge_is_err(((blocks_props) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((blocks_props) as *const core::ffi::c_void))) as i32);
                        break '__lbl_put_props;
                    }
                }
                blend_props = sde_get_dt_props(np, (((1 as i32)) as u64), (((&raw mut (mixer_blend_prop))) as *mut sde_prop_type), (((1 as u64)) as u32), (((&raw mut (blend_off_count))) as *mut u32));
                if __kforge_is_err(((blend_props) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((blend_props) as *const core::ffi::c_void))) as i32);
                    break '__lbl_put_blocks;
                }
                {
                    { { { { { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); mixer_count = __v; __v } }; { let __v: u32 = (0 as u32); pp_idx = __v; __v } }; { let __v: u32 = (0 as u32); dspp_idx = __v; __v } }; { let __v: u32 = (0 as u32); ds_idx = __v; __v } }; { let __v: u32 = (0 as u32); merge_3d_idx = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                        disp_pref = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                        cwb_pref = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                        dcwb_pref = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                        dummy_mixer_base = (((3855 as i32)) as u32);
                        mixer_base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                        if (!((mixer_base) != 0)) {
                            continue '__kf_loop_1;
                        }
                        mixer = ((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((mixer_count) as isize);
                        sblk = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_lm_sub_blks);
                        if (!(!(sblk).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        (*(mixer)).sblk = sblk;
                        (*(mixer)).base = mixer_base;
                        (*(mixer)).len = (if (!((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)))) { (((256 as i32)) as u32) } else { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) });
                        (*(mixer)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                        snprintf((((&raw mut (*(mixer)).name)) as *mut u8), (((16 as i32)) as u64), ((b"lm_%u\0".as_ptr()) as *const u8), (((*(mixer)).id).wrapping_sub((((1 as i32)) as u32))));
                        lm_pair_mask = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                        if (lm_pair_mask) != 0 {
                            (*(mixer)).lm_pair_mask = (((((1 as i32)) << ((lm_pair_mask) as u32))) as u64);
                        }
                        (*(sblk)).maxblendstages = max_blendstages;
                        (*(sblk)).maxwidth = (*(sde_cfg)).max_mixer_width;
                        {
                            j = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (blend_off_count))) { break '__kf_loop_2; }
                                (*((((&raw mut (*(sblk)).blendstage_base)) as *mut u32)).wrapping_offset((j) as isize)) = (*((((&raw mut (*(((*(blend_props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((j) as isize));
                            }
                        }
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            set_bit((((2 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                        }
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            set_bit((((4 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                        }
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            set_bit((((9 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                        }
                        if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((11 as u32))) {
                            set_bit((((11 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                        }
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((45 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((45 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            set_bit((((12 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                            set_bit((((13 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                        }
                        of_property_read_string_index(((np) as *const device_node), ((((*((((&raw mut (mixer_prop))) as *mut sde_prop_type)).wrapping_offset(((4 as i32)) as isize))).prop_name) as *const u8), i, (((&raw mut (disp_pref))) as *mut *const u8));
                        if ((!(disp_pref).is_null()) && ((!((strcmp(disp_pref, ((b"primary\0".as_ptr()) as *const u8))) != 0)))) {
                            set_bit((((5 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                        }
                        of_property_read_string_index(((np) as *const device_node), ((((*((((&raw mut (mixer_prop))) as *mut sde_prop_type)).wrapping_offset(((5 as i32)) as isize))).prop_name) as *const u8), i, (((&raw mut (cwb_pref))) as *mut *const u8));
                        if ((!(cwb_pref).is_null()) && ((!((strcmp(cwb_pref, ((b"cwb\0".as_ptr()) as *const u8))) != 0)))) {
                            set_bit((((7 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                        }
                        of_property_read_string_index(((np) as *const device_node), ((((*((((&raw mut (mixer_prop))) as *mut sde_prop_type)).wrapping_offset(((6 as i32)) as isize))).prop_name) as *const u8), i, (((&raw mut (dcwb_pref))) as *mut *const u8));
                        if ((!(dcwb_pref).is_null()) && ((!((strcmp(dcwb_pref, ((b"dcwb\0".as_ptr()) as *const u8))) != 0)))) {
                            set_bit((((8 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                            if (((*(mixer)).base) == (dummy_mixer_base)) {
                                (*(mixer)).base = (0 as u32);
                                (*(mixer)).len = (0 as u32);
                                (*(mixer)).dummy_mixer = ((1 as i32)) != 0;
                            }
                        }
                        (*(mixer)).pingpong = (if ((pp_count) > ((0 as i32))) { ((pp_idx).wrapping_add((((1 as i32)) as u32))) } else { (((14 as i32)) as u32) });
                        (*(mixer)).dspp = (if ((dspp_count) > ((0 as i32))) { ((dspp_idx).wrapping_add((((1 as i32)) as u32))) } else { (((5 as i32)) as u32) });
                        (*(mixer)).ds = (if ((ds_count) > ((0 as i32))) { ((ds_idx).wrapping_add((((1 as i32)) as u32))) } else { (((5 as i32)) as u32) });
                        (*(mixer)).merge_3d = ((merge_3d_idx).wrapping_add((((1 as i32)) as u32)));
                        { let __old = pp_count; let __nv = (__old).wrapping_sub(1); pp_count = __nv; __old };
                        { let __old = dspp_count; let __nv = (__old).wrapping_sub(1); dspp_count = __nv; __old };
                        { let __old = ds_count; let __nv = (__old).wrapping_sub(1); ds_count = __nv; __old };
                        { let __old = pp_idx; let __nv = (__old).wrapping_add(1); pp_idx = __nv; __old };
                        { let __old = dspp_idx; let __nv = (__old).wrapping_add(1); dspp_idx = __nv; __old };
                        { let __old = ds_idx; let __nv = (__old).wrapping_add(1); ds_idx = __nv; __old };
                        { let __old = mixer_count; let __nv = (__old).wrapping_add(1); mixer_count = __nv; __old };
                        if ((((mixer_count) & ((1 as i32)))) == ((0 as i32))) {
                            { let __old = merge_3d_idx; let __nv = (__old).wrapping_add(1); merge_3d_idx = __nv; __old };
                        }
                        ((*(sblk)).gc).id = (((3 as i32)) as u32);
                        if ((!(blocks_props).is_null()) && (((((*((((&raw mut (*(blocks_props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0)) {
                            ((*(sblk)).gc).base = (*((((&raw mut (*(((*(blocks_props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                            ((*(sblk)).gc).version = (*((((&raw mut (*(((*(blocks_props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                            ((*(sblk)).gc).len = (0 as u32);
                            set_bit((((3 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                        }
                    }
                }
                if (((*(sde_cfg)).cac_version) == ((((41 as i32)) as u32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((*((((&raw mut (*(props)).counts)) as *mut i32)).wrapping_offset(((7 as i32)) as isize))))) { break '__kf_loop_3; }
                            {
                                j = (0 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < ((2 as i32)))) { break '__kf_loop_4; }
                                    mixer_id = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((7 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                                    mixer = ((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((mixer_id) as isize);
                                    if (j) != 0 {
                                        set_bit((((14 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                                        (*(mixer)).parent_mixer_id = parent_lm;
                                    } else {
                                        set_bit((((15 as i32)) as i64), (((((&raw mut (*(mixer)).features)) as *mut u64)) as *mut u64));
                                        parent_lm = mixer_id;
                                    }
                                }
                            }
                        }
                    }
                }
                (*(sde_cfg)).mixer_count = ((mixer_count) as u32);
                _sde_lm_noise_parse_dt(np, sde_cfg);
            } // label: end
            sde_put_dt_props(blend_props);
        } // label: put_blocks
        sde_put_dt_props(blocks_props);
    } // label: put_props
    sde_put_dt_props(props);
    return rc;
    0 as i32
}

// source line 2577
unsafe extern "C" fn sde_intf_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 5] = core::mem::zeroed::<[i32; 5]>();
    let mut i: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 5] = core::mem::zeroed::<[bool; 5]>();
    let mut off_count: u32 = 0 as u32;
    let mut dsi_count: u32 = 0 as u32;
    let mut none_count: u32 = 0 as u32;
    let mut hdmi_count: u32 = 0 as u32;
    let mut dp_count: u32 = 0 as u32;
    let mut r#type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut intf: *mut sde_intf_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_intf_cfg);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        dsi_count = (0 as u32);
        none_count = (0 as u32);
        hdmi_count = (0 as u32);
        dp_count = (0 as u32);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_intf_parse_dt\0".as_ptr()) as *const u8), (2589 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((3840 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((3840 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (intf_prop))) as *mut sde_prop_type), (((5 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).intf_count = off_count;
        rc = _read_dt_entry(np, (((&raw mut (intf_prop))) as *mut sde_prop_type), (((5 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                intf = ((((&raw mut (*(sde_cfg)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize);
                (*(intf)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(intf)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                (*(intf)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                snprintf((((&raw mut (*(intf)).name)) as *mut u8), (((16 as i32)) as u64), ((b"intf_%u\0".as_ptr()) as *const u8), (((*(intf)).id).wrapping_sub((((1 as i32)) as u32))));
                if (!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize)))) {
                    (*(intf)).len = (((256 as i32)) as u32);
                }
                rc = _add_to_irq_offset_list(sde_cfg, (((1 as i32)) as u32), (*(intf)).id, (*(intf)).base);
                if (rc) != 0 {
                    break '__lbl_end;
                }
                (*(intf)).prog_fetch_lines_worst_case = (if (!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((2 as i32)) as isize)))) { ((*(sde_cfg)).perf).min_prefill_lines } else { (*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize)) });
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    (*(intf)).hw_flush_sync_val = (((10 as i32)) as u32);
                }
                of_property_read_string_index(((np) as *const device_node), ((((*((((&raw mut (intf_prop))) as *mut sde_prop_type)).wrapping_offset(((3 as i32)) as isize))).prop_name) as *const u8), i, (((&raw mut (r#type))) as *mut *const u8));
                if (!((strcmp(r#type, ((b"dsi\0".as_ptr()) as *const u8))) != 0)) {
                    (*(intf)).r#type = (((1 as i32)) as u32);
                    (*(intf)).controller_id = dsi_count;
                    { let __old = dsi_count; let __nv = (__old).wrapping_add(1); dsi_count = __nv; __old };
                } else {
                    if (!((strcmp(r#type, ((b"hdmi\0".as_ptr()) as *const u8))) != 0)) {
                        (*(intf)).r#type = (((3 as i32)) as u32);
                        (*(intf)).controller_id = hdmi_count;
                        { let __old = hdmi_count; let __nv = (__old).wrapping_add(1); hdmi_count = __nv; __old };
                    } else {
                        if (!((strcmp(r#type, ((b"dp\0".as_ptr()) as *const u8))) != 0)) {
                            (*(intf)).r#type = (((10 as i32)) as u32);
                            (*(intf)).controller_id = dp_count;
                            { let __old = dp_count; let __nv = (__old).wrapping_add(1); dp_count = __nv; __old };
                        } else {
                            (*(intf)).r#type = (0 as u32);
                            (*(intf)).controller_id = none_count;
                            { let __old = none_count; let __nv = (__old).wrapping_add(1); none_count = __nv; __old };
                        }
                    }
                }
                if (((*(sde_cfg)).ctl_rev) == ((((256 as i32)) as u32))) {
                    set_bit((((1 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
                if (*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((4 as i32)) as isize)) {
                    (*(intf)).te_irq_offset = (*((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                }
                if ((*(intf)).te_irq_offset) != 0 {
                    rc = _add_to_irq_offset_list(sde_cfg, (((3 as i32)) as u32), (*(intf)).id, (*(intf)).te_irq_offset);
                    if (rc) != 0 {
                        break '__lbl_end;
                    }
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((5 as u32))) {
                    set_bit((((7 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((7 as u32))) {
                    set_bit((((3 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((8 as u32))) {
                    set_bit((((6 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((8 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((9 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((12 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((9 as u32))) {
                    set_bit((((10 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((14 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((10 as u32))) {
                    set_bit((((11 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((4 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((5 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((15 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((16 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((17 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((18 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((22 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((10 as u32))) {
                    set_bit((((21 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((12 as u32))) {
                    set_bit((((13 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((19 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                    set_bit((((23 as i32)) as i64), (((((&raw mut (*(intf)).features)) as *mut u64)) as *mut u64));
                }
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 2717
unsafe extern "C" fn sde_wb_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 6] = core::mem::zeroed::<[i32; 6]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 6] = core::mem::zeroed::<[bool; 6]>();
    let mut off_count: u32 = 0 as u32;
    let mut major_version: u32 = 0 as u32;
    let mut wb: *mut sde_wb_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_cfg);
    let mut sblk: *mut sde_wb_sub_blocks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_sub_blocks);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_wb_parse_dt\0".as_ptr()) as *const u8), (2727 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((4608 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((4608 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (wb_prop))) as *mut sde_prop_type), (((6 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).wb_count = off_count;
        rc = _read_dt_entry(np, (((&raw mut (wb_prop))) as *mut sde_prop_type), (((6 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        major_version = (((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                wb = ((((&raw mut (*(sde_cfg)).wb)) as *mut sde_wb_cfg)).wrapping_offset((i) as isize);
                sblk = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((8u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((8u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } }) as *mut sde_wb_sub_blocks);
                if (!(!(sblk).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(wb)).sblk = ((sblk) as *const sde_wb_sub_blocks);
                (*(wb)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(wb)).id = (((((1 as i32)) as u32)).wrapping_add((*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))));
                snprintf((((&raw mut (*(wb)).name)) as *mut u8), (((16 as i32)) as u64), ((b"wb_%u\0".as_ptr()) as *const u8), (((*(wb)).id).wrapping_sub((((1 as i32)) as u32))));
                (*(wb)).clk_ctrl = (((((15 as i32)) as u32)).wrapping_add((*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))));
                (*(wb)).xin_id = (*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if (((*(wb)).clk_ctrl) >= ((((20 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: invalid clk ctrl: %d\n\0".as_ptr()) as *const u8), ((b"sde_wb_parse_dt\0".as_ptr()) as *const u8), (2772 as i32), (((&raw mut (*(wb)).name)) as *mut u8), (*(wb)).clk_ctrl) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (((((*(sde_cfg)).hw_rev) >> (((16 as i32)) as u32))) == ((4103 as u32))) {
                    (*(wb)).vbif_idx = (((1 as i32)) as u32);
                } else {
                    (*(wb)).vbif_idx = (0 as u32);
                }
                (*(wb)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                if (!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize)))) {
                    (*(wb)).len = (((256 as i32)) as u32);
                }
                (*(sblk)).maxlinewidth = (*(sde_cfg)).max_wb_linewidth;
                (*(sblk)).maxlinewidth_linear = (*(sde_cfg)).max_wb_linewidth_linear;
                if (((*(wb)).id) >= ((((2 as i32)) as u32))) {
                    set_bit((((1 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                } else {
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    set_bit((((10 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                }
                if (((*(sde_cfg)).vbif_qos_nlvl) == ((((8 as i32)) as u32))) {
                    set_bit((((9 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    set_bit((((7 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    set_bit((((15 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                }
                if (((*(sde_cfg)).ctl_rev) == ((((256 as i32)) as u32))) {
                    set_bit((((11 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((9 as u32))) {
                    set_bit((((20 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                    set_bit((((16 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((11 as u32))) {
                    set_bit((((22 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                }
                rc = _add_to_irq_offset_list(sde_cfg, (((5 as i32)) as u32), (*(wb)).id, (*(wb)).base);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    set_bit((((13 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        set_bit((((14 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                    }
                    if (((*(sde_cfg)).ctl_rev) == ((((256 as i32)) as u32))) {
                        set_bit((((18 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                    }
                    if ((major_version) >= ((10 as u32))) {
                        (*((((&raw mut (*(sde_cfg)).cwb_blk_off)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((422400 as i32)) as u32);
                        (*((((&raw mut (*(sde_cfg)).cwb_blk_off)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((520704 as i32)) as u32);
                        (*(sde_cfg)).cwb_blk_stride = (((1024 as i32)) as u32);
                    } else {
                        if ((major_version) >= ((9 as u32))) {
                            (*((((&raw mut (*(sde_cfg)).cwb_blk_off)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((422400 as i32)) as u32);
                            (*(sde_cfg)).cwb_blk_stride = (((1024 as i32)) as u32);
                        } else {
                            if ((major_version) >= ((8 as u32))) {
                                (*((((&raw mut (*(sde_cfg)).cwb_blk_off)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((420352 as i32)) as u32);
                                (*(sde_cfg)).cwb_blk_stride = (((1024 as i32)) as u32);
                            } else {
                                (*((((&raw mut (*(sde_cfg)).cwb_blk_off)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((536576 as i32)) as u32);
                                (*(sde_cfg)).cwb_blk_stride = (((256 as i32)) as u32);
                            }
                        }
                    }
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        set_bit((((19 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                    }
                } else {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        set_bit((((12 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                        if (((*(sde_cfg)).ctl_rev) == ((((256 as i32)) as u32))) {
                            set_bit((((17 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                        }
                        if ((major_version) >= ((7 as u32))) {
                            (*((((&raw mut (*(sde_cfg)).cwb_blk_off)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((434688 as i32)) as u32);
                            (*(sde_cfg)).cwb_blk_stride = (((4096 as i32)) as u32);
                        } else {
                            (*((((&raw mut (*(sde_cfg)).cwb_blk_off)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((536576 as i32)) as u32);
                            (*(sde_cfg)).cwb_blk_stride = (((256 as i32)) as u32);
                        }
                    }
                }
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    {
                        j = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*(sde_cfg)).mdp_count))) { break '__kf_loop_2; }
                            ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((j) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(wb)).clk_ctrl) as isize))).reg_off = (*((((((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                            ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((j) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(wb)).clk_ctrl) as isize))).bit_off = (*((((((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                            ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((j) as isize))).clk_status)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(wb)).clk_ctrl) as isize))).reg_off = (*((((((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                            ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((j) as isize))).clk_status)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(wb)).clk_ctrl) as isize))).bit_off = (*((((((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                        }
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"wb:%d xin:%d vbif:%d clk%d:%x/%d\n\0".as_ptr()) as *const u8), (((*(wb)).id).wrapping_sub((((1 as i32)) as u32))), (*(wb)).xin_id, (*(wb)).vbif_idx, (*(wb)).clk_ctrl, ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(wb)).clk_ctrl) as isize))).reg_off, ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset(((*(wb)).clk_ctrl) as isize))).bit_off);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    set_bit((((21 as i32)) as i64), (((((&raw mut (*(wb)).features)) as *mut u64)) as *mut u64));
                    (*(wb)).rot_format_list = (((*(sde_cfg)).wb_rot_formats) as *const sde_format_extended);
                }
                (*(wb)).format_list = (((*(sde_cfg)).wb_formats) as *const sde_format_extended);
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 2890
unsafe extern "C" fn sde_dspp_top_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut prop_exists: [bool; 2] = core::mem::zeroed::<[bool; 2]>();
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut off_count: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_dspp_top_parse_dt\0".as_ptr()) as *const u8), (2899 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (dspp_top_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _read_dt_entry(np, (((&raw mut (dspp_top_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if ((off_count) != ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dspp_top off_count:%d\n\0".as_ptr()) as *const u8), ((b"sde_dspp_top_parse_dt\0".as_ptr()) as *const u8), (2922 as i32), off_count) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ((*(sde_cfg)).dspp_top).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*(sde_cfg)).dspp_top).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        snprintf((((&raw mut ((*(sde_cfg)).dspp_top).name)) as *mut u8), (((16 as i32)) as u64), ((b"dspp_top\0".as_ptr()) as *const u8));
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 2938
unsafe extern "C" fn _sde_ad_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut dspp: *mut sde_dspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_cfg);
    let mut sblk: *mut sde_dspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_sub_blks);
    '__lbl_end: {
        rc = (0 as i32);
        props = sde_get_dt_props(np, (((2 as i32)) as u64), (((&raw mut (ad_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
        if __kforge_is_err(((props) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
        }
        (*(sde_cfg)).ad_count = ((off_count) as u32);
        if ((((off_count) as u32)) > ((*(sde_cfg)).dspp_count)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]limiting %d AD blocks to %d DSPP instances\n\0".as_ptr()) as *const u8), ((b"_sde_ad_parse_dt\0".as_ptr()) as *const u8), (2953 as i32), off_count, (*(sde_cfg)).dspp_count) };
            (*(sde_cfg)).ad_count = (*(sde_cfg)).dspp_count;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
                dspp = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
                sblk = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
                ((*(sblk)).ad).id = (((11 as i32)) as u32);
                if (!((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)))) {
                    continue '__kf_loop_1;
                }
                if ((i) < (off_count)) {
                    ((*(sblk)).ad).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                    ((*(sblk)).ad).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    set_bit((((11 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
                    rc = _add_to_irq_offset_list(sde_cfg, (((2 as i32)) as u32), (*(dspp)).id, (((*(dspp)).base).wrapping_add(((*(sblk)).ad).base)));
                    if (rc) != 0 {
                        break '__lbl_end;
                    }
                }
            }
        }
    } // label: end
    sde_put_dt_props(props);
    return rc;
    0 as i32
}

// source line 2984
unsafe extern "C" fn _sde_ltm_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut dspp: *mut sde_dspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_cfg);
    let mut sblk: *mut sde_dspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_sub_blks);
    '__lbl_end: {
        rc = (0 as i32);
        props = sde_get_dt_props(np, (((2 as i32)) as u64), (((&raw mut (ltm_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
        if __kforge_is_err(((props) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
        }
        (*(sde_cfg)).ltm_count = ((off_count) as u32);
        if ((((off_count) as u32)) > ((*(sde_cfg)).dspp_count)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]limiting %d LTM blocks to %d DSPP instances\n\0".as_ptr()) as *const u8), ((b"_sde_ltm_parse_dt\0".as_ptr()) as *const u8), (2999 as i32), off_count, (*(sde_cfg)).dspp_count) };
            (*(sde_cfg)).ltm_count = (*(sde_cfg)).dspp_count;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
                dspp = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
                sblk = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
                ((*(sblk)).ltm).id = (((12 as i32)) as u32);
                if (!((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)))) {
                    continue '__kf_loop_1;
                }
                if ((i) < (off_count)) {
                    ((*(sblk)).ltm).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                    ((*(sblk)).ltm).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    set_bit((((12 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
                    rc = _add_to_irq_offset_list(sde_cfg, (((4 as i32)) as u32), (*(dspp)).id, (((*(dspp)).base).wrapping_add(((*(sblk)).ltm).base)));
                    if (rc) != 0 {
                        break '__lbl_end;
                    }
                }
            }
        }
    } // label: end
    sde_put_dt_props(props);
    return rc;
    0 as i32
}

// source line 3030
unsafe extern "C" fn _sde_dspp_demura_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut dspp: *mut sde_dspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_cfg);
    let mut sblk: *mut sde_dspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_sub_blks);
    props = sde_get_dt_props(np, (((3 as i32)) as u64), (((&raw mut (demura_prop))) as *mut sde_prop_type), (((3 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
    if __kforge_is_err(((props) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
    }
    (*(sde_cfg)).demura_count = ((off_count) as u32);
    if ((((off_count) as u32)) > ((*(sde_cfg)).dspp_count)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]limiting %d demura blocks to %d DSPP instances\n\0".as_ptr()) as *const u8), ((b"_sde_dspp_demura_parse_dt\0".as_ptr()) as *const u8), (3046 as i32), off_count, (*(sde_cfg)).dspp_count) };
        (*(sde_cfg)).demura_count = (*(sde_cfg)).dspp_count;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
            dspp = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
            sblk = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
            ((*(sblk)).demura).id = (((14 as i32)) as u32);
            if ((((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0) && (((i) < (off_count)))) {
                ((*(sblk)).demura).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).demura).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).demura).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                set_bit((((14 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
    sde_put_dt_props(props);
    return (0 as i32);
}

// source line 3070
unsafe extern "C" fn _sde_dspp_spr_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut dspp: *mut sde_dspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_cfg);
    let mut sblk: *mut sde_dspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_sub_blks);
    props = sde_get_dt_props(np, (((3 as i32)) as u64), (((&raw mut (spr_prop))) as *mut sde_prop_type), (((3 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
    if __kforge_is_err(((props) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
    }
    (*(sde_cfg)).spr_count = ((off_count) as u32);
    if ((((off_count) as u32)) > ((*(sde_cfg)).dspp_count)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]limiting %d spr blocks to %d DSPP instances\n\0".as_ptr()) as *const u8), ((b"_sde_dspp_spr_parse_dt\0".as_ptr()) as *const u8), (3086 as i32), off_count, (*(sde_cfg)).dspp_count) };
        (*(sde_cfg)).spr_count = (*(sde_cfg)).dspp_count;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
            dspp = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
            sblk = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
            ((*(sblk)).spr).id = (((13 as i32)) as u32);
            if ((((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0) && (((i) < (off_count)))) {
                ((*(sblk)).spr).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).spr).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).spr).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                set_bit((((13 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
    sde_put_dt_props(props);
    return (0 as i32);
}

// source line 3110
unsafe extern "C" fn _sde_rc_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = sde_get_dt_props(np, (((5 as i32)) as u64), (((&raw mut (rc_prop))) as *mut sde_prop_type), (((5 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
    if __kforge_is_err(((props) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
    }
    (*(sde_cfg)).rc_count = ((off_count) as u32);
    if ((((off_count) as u32)) > ((*(sde_cfg)).dspp_count)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]limiting %d RC blocks to %d DSPP instances\n\0".as_ptr()) as *const u8), ((b"_sde_rc_parse_dt\0".as_ptr()) as *const u8), (3124 as i32), off_count, (*(sde_cfg)).dspp_count) };
        (*(sde_cfg)).rc_count = (*(sde_cfg)).dspp_count;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
            let mut dspp: *mut sde_dspp_cfg = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
            let mut sblk: *mut sde_dspp_sub_blks = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
            ((*(sblk)).rc).id = (((15 as i32)) as u32);
            if (!((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)))) {
                continue '__kf_loop_1;
            }
            if ((i) < (off_count)) {
                ((*(sblk)).rc).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).rc).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).rc).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).rc).mem_total_size = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                if (!((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((4 as i32)) as isize)))) {
                    ((*(sblk)).rc).min_region_width = (((4 as i32)) as u32);
                } else {
                    ((*(sblk)).rc).min_region_width = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                }
                ((*(sblk)).rc).idx = ((i) as u32);
                set_bit((((15 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
    sde_put_dt_props(props);
    return (0 as i32);
}

// source line 3161
unsafe extern "C" fn _sde_lm_noise_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut lm: *mut sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_lm_cfg);
    let mut sblk: *mut sde_lm_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_lm_sub_blks);
    '__lbl_exit: {
        props = sde_get_dt_props(np, (((2 as i32)) as u64), (((&raw mut (noise_layer_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
        if __kforge_is_err(((props) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]noise: failed to get dt props\n\0".as_ptr()) as *const u8), ((b"_sde_lm_noise_parse_dt\0".as_ptr()) as *const u8), (3170 as i32)) };
            return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
        }
        if (((!((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))))) || ((!((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] noise: prop doesnt exist %d %d\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s:%d] noise: prop doesnt exist %d %d\n\0".as_ptr()) as *const u8), ((b"_sde_lm_noise_parse_dt\0".as_ptr()) as *const u8), (3178 as i32), (((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
                }
            }
            break '__lbl_exit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).mixer_count))) { break '__kf_loop_1; }
                lm = (((((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))) as *mut sde_lm_cfg);
                sblk = (*(lm)).sblk;
                ((*(sblk)).nlayer).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).nlayer).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).nlayer).len = (((4u64)) as u32);
                set_bit((((10 as i32)) as i64), (((((&raw mut (*(lm)).features)) as *mut u64)) as *mut u64));
            }
        }
    } // label: exit
    sde_put_dt_props(props);
    return (0 as i32);
    0 as i32
}

// source line 3197
unsafe extern "C" fn _sde_aiqe_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    (*(sde_cfg)).abc_count = (0 as u32);
    props = sde_get_dt_props(np, (((13 as i32)) as u64), (((&raw mut (aiqe_prop))) as *mut sde_prop_type), (((13 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
    if __kforge_is_err(((props) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
    }
    (*(sde_cfg)).aiqe_count = ((off_count) as u32);
    if ((((off_count) as u32)) > ((*(sde_cfg)).dspp_count)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]limiting %d AIQE blocks to %d DSPP instances\n\0".as_ptr()) as *const u8), ((b"_sde_aiqe_parse_dt\0".as_ptr()) as *const u8), (3212 as i32), off_count, (*(sde_cfg)).dspp_count) };
        (*(sde_cfg)).aiqe_count = (*(sde_cfg)).dspp_count;
    }
    if (*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
                let mut dspp: *mut sde_dspp_cfg = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
                let mut sblk: *mut sde_dspp_sub_blks = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
                if ((i) >= (off_count)) {
                    break '__kf_loop_1;
                }
                ((*(sblk)).aiqe).id = (((19 as i32)) as u32);
                ((*(sblk)).aiqe).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if ((((*(sblk)).aiqe).base) >= ((4294967295 as u32))) {
                    ((*(sblk)).aiqe).base = (0 as u32);
                    continue '__kf_loop_1;
                }
                ((*(sblk)).aiqe).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).aiqe).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                    ((*(sblk)).aiqe).mdnie_supported = ((1 as i32)) != 0;
                }
                if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                    { let __lp = ((&raw mut (*(sde_cfg)).abc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    ((*(sblk)).aiqe).abc_supported = ((1 as i32)) != 0;
                }
                if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                    ((*(sblk)).aiqe).ssrc_supported = ((1 as i32)) != 0;
                }
                if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((6 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                    ((*(sblk)).aiqe).copr_supported = ((1 as i32)) != 0;
                }
                set_bit((((19 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
    if (*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((7 as i32)) as isize)) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_2; }
                let mut dspp: *mut sde_dspp_cfg = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
                let mut sblk: *mut sde_dspp_sub_blks = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
                if ((i) >= (off_count)) {
                    break '__kf_loop_2;
                }
                ((*(sblk)).aiqe_dither).id = (((20 as i32)) as u32);
                ((*(sblk)).aiqe_dither).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((7 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if ((((*(sblk)).aiqe_dither).base) >= ((4294967295 as u32))) {
                    ((*(sblk)).aiqe_dither).base = (0 as u32);
                    continue '__kf_loop_2;
                }
                ((*(sblk)).aiqe_dither).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((8 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).aiqe_dither).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((9 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                set_bit((((20 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
    if (*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((10 as i32)) as isize)) {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_3; }
                let mut dspp: *mut sde_dspp_cfg = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
                let mut sblk: *mut sde_dspp_sub_blks = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
                if ((i) >= (off_count)) {
                    break '__kf_loop_3;
                }
                ((*(sblk)).aiqe_wrapper).id = (((21 as i32)) as u32);
                ((*(sblk)).aiqe_wrapper).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((10 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if ((((*(sblk)).aiqe_wrapper).base) >= ((4294967295 as u32))) {
                    ((*(sblk)).aiqe_wrapper).base = (0 as u32);
                    continue '__kf_loop_3;
                }
                ((*(sblk)).aiqe_wrapper).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((11 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).aiqe_wrapper).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((12 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                set_bit((((21 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
    sde_put_dt_props(props);
    return (0 as i32);
}

// source line 3299
unsafe extern "C" fn _sde_ai_scaler_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = sde_get_dt_props(np, (((4 as i32)) as u64), (((&raw mut (ai_scaler_prop))) as *mut sde_prop_type), (((4 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
    if __kforge_is_err(((props) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
    }
    (*(sde_cfg)).ai_scaler_count = (0 as u32);
    if (((!(((*((((&raw mut (*(((*(props)).values).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0))) || (((off_count) == ((0 as i32))))) {
        sde_put_dt_props(props);
        return (0 as i32);
    }
    if ((((off_count) as u32)) > ((*(sde_cfg)).dspp_count)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]limiting %d AI Scaler blocks to %d DSPP instances\n\0".as_ptr()) as *const u8), ((b"_sde_ai_scaler_parse_dt\0".as_ptr()) as *const u8), (3319 as i32), off_count, (*(sde_cfg)).dspp_count) };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
            let mut dspp: *mut sde_dspp_cfg = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
            let mut sblk: *mut sde_dspp_sub_blks = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
            ((*(sblk)).ai_scaler).id = (((22 as i32)) as u32);
            if ((((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0) && (((i) < (off_count)))) {
                ((*(sblk)).ai_scaler).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if ((((*(sblk)).ai_scaler).base) >= ((4294967295 as u32))) {
                    ((*(sblk)).ai_scaler).base = (0 as u32);
                    continue '__kf_loop_1;
                }
                ((*(sblk)).ai_scaler).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).ai_scaler).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).ai_scaler).ai_scaler_supported = ((1 as i32)) != 0;
                set_bit((((22 as i32)) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
                (*(sde_cfg)).ai_scaler_count = (((*(sde_cfg)).ai_scaler_count).wrapping_add((((1 as i32)) as u32)));
            }
        }
    }
    sde_put_dt_props(props);
    return (0 as i32);
}

// source line 3348
unsafe extern "C" fn _sde_init_dspp_sblk(mut dspp: *mut sde_dspp_cfg, mut pp_blk: *mut sde_pp_blk, mut prop_id: i32, mut blk_id: i32, mut props: *mut sde_dt_props) {
    (*(pp_blk)).id = ((prop_id) as u32);
    if (*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset((blk_id) as isize)) {
        (*(pp_blk)).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset((blk_id) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(pp_blk)).version = (*((((&raw mut (*(((*(props)).values).wrapping_offset((blk_id) as isize))).value)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*(pp_blk)).len = (0 as u32);
        set_bit(((prop_id) as i64), (((((&raw mut (*(dspp)).features)) as *mut u64)) as *mut u64));
    }
}

// source line 3363
unsafe extern "C" fn _sde_dspp_sblks_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut snp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    snp = of_get_child_by_name(((np) as *const device_node), ((((*((((&raw mut (dspp_prop))) as *mut sde_prop_type)).wrapping_offset(((2 as i32)) as isize))).prop_name) as *const u8));
    if (!(!(snp).is_null())) {
        return (0 as i32);
    }
    props = sde_get_dt_props(snp, (((10 as i32)) as u64), (((&raw mut (dspp_blocks_prop))) as *mut sde_prop_type), (((10 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if __kforge_is_err(((props) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
            let mut dspp: *mut sde_dspp_cfg = (((((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_dspp_cfg);
            let mut sblk: *mut sde_dspp_sub_blks = ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk;
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).igc)) as *mut sde_pp_blk), (1 as i32), (0 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).pcc)) as *mut sde_pp_blk), (2 as i32), (1 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).gc)) as *mut sde_pp_blk), (3 as i32), (2 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).gamut)) as *mut sde_pp_blk), (7 as i32), (6 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).dither)) as *mut sde_pp_blk), (8 as i32), (7 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).hist)) as *mut sde_pp_blk), (9 as i32), (8 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).hsic)) as *mut sde_pp_blk), (4 as i32), (3 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).memcolor)) as *mut sde_pp_blk), (5 as i32), (4 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).sixzone)) as *mut sde_pp_blk), (6 as i32), (5 as i32), props);
            _sde_init_dspp_sblk(dspp, (((&raw mut (*(sblk)).vlut)) as *mut sde_pp_blk), (10 as i32), (9 as i32), props);
        }
    }
    sde_put_dt_props(props);
    return (0 as i32);
}

// source line 3419
unsafe extern "C" fn _sde_dspp_cmn_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut off_count: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut sblk: *mut sde_dspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dspp_sub_blks);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        props = sde_get_dt_props(np, (((3 as i32)) as u64), (((&raw mut (dspp_prop))) as *mut sde_prop_type), (((3 as u64)) as u32), (((((&raw mut (off_count))) as *mut i32)) as *mut u32));
        if __kforge_is_err(((props) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
        }
        if ((off_count) > ((12 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]off_count %d exceeds MAX_BLOCKS, limiting to %d\n\0".as_ptr()) as *const u8), ((b"_sde_dspp_cmn_parse_dt\0".as_ptr()) as *const u8), (3434 as i32), off_count, (12 as i32)) };
            off_count = (12 as i32);
        }
        (*(sde_cfg)).dspp_count = ((off_count) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).len = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).id = (((((1 as i32)).wrapping_add(i))) as u32);
                snprintf((((&raw mut ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).name)) as *mut u8), (((16 as i32)) as u64), ((b"dspp_%d\0".as_ptr()) as *const u8), i);
                sblk = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((700u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((700u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_dspp_sub_blks);
                if (!(!(sblk).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                ((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk = sblk;
            }
        }
    } // label: end
    sde_put_dt_props(props);
    return rc;
    0 as i32
}

// source line 3463
unsafe extern "C" fn sde_dspp_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = _sde_dspp_cmn_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_dspp_sblks_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_ad_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_ltm_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_dspp_spr_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_dspp_demura_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_rc_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_aiqe_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_ai_scaler_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3507
unsafe extern "C" fn sde_ds_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut top_prop_count: [i32; 4] = core::mem::zeroed::<[i32; 4]>();
    let mut i: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut top_prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 2] = core::mem::zeroed::<[bool; 2]>();
    let mut top_prop_exists: [bool; 4] = core::mem::zeroed::<[bool; 4]>();
    let mut off_count: u32 = 0 as u32;
    let mut top_off_count: u32 = 0 as u32;
    let mut ds: *mut sde_ds_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ds_cfg);
    let mut ds_top: *mut sde_ds_top_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ds_top_cfg);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        top_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        off_count = (0 as u32);
        top_off_count = (0 as u32);
        ds_top = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ds_top_cfg);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_ds_parse_dt\0".as_ptr()) as *const u8), (3518 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).has_dest_scaler)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dest scaler feature not supported\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            rc = (0 as i32);
            break '__lbl_end;
        }
        top_prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((3072 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((3072 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(top_prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (ds_top_prop))) as *mut sde_prop_type), (((4 as u64)) as u32), (((&raw mut (top_prop_count))) as *mut i32), (((((&raw mut (top_off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _read_dt_entry(np, (((&raw mut (ds_top_prop))) as *mut sde_prop_type), (((4 as u64)) as u32), (((&raw mut (top_prop_count))) as *mut i32), (((&raw mut (top_prop_exists))) as *mut bool), top_prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((2 as i32)) as u64), (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((2 as i32)) as u64), (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (ds_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).ds_count = off_count;
        rc = _read_dt_entry(np, (((&raw mut (ds_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if (!((off_count) != 0)) {
            break '__lbl_end;
        }
        ds_top = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } }) as *mut sde_ds_top_cfg);
        if (!(!(ds_top).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(ds_top)).id = (0 as u32);
        snprintf((((&raw mut (*(ds_top)).name)) as *mut u8), (((16 as i32)) as u64), ((b"ds_top_%u\0".as_ptr()) as *const u8), (*(ds_top)).id);
        (*(ds_top)).base = (*((((&raw mut (*((top_prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(ds_top)).len = (*((((&raw mut (*((top_prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(ds_top)).maxupscale = (((20 as i32)) as u32);
        (*(ds_top)).maxinputwidth = (*((((&raw mut (*((top_prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        if (!((*((((&raw mut (top_prop_exists))) as *mut bool)).wrapping_offset(((2 as i32)) as isize)))) {
            (*(ds_top)).maxinputwidth = (((2048 as i32)) as u32);
        }
        (*(ds_top)).maxoutputwidth = (*((((&raw mut (*((top_prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        if (!((*((((&raw mut (top_prop_exists))) as *mut bool)).wrapping_offset(((3 as i32)) as isize)))) {
            (*(ds_top)).maxoutputwidth = (((2560 as i32)) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                ds = ((((&raw mut (*(sde_cfg)).ds)) as *mut sde_ds_cfg)).wrapping_offset((i) as isize);
                (*(ds)).top = ((ds_top) as *const sde_ds_top_cfg);
                (*(ds)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(ds)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                (*(ds)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                snprintf((((&raw mut (*(ds)).name)) as *mut u8), (((16 as i32)) as u64), ((b"ds_%u\0".as_ptr()) as *const u8), (((*(ds)).id).wrapping_sub((((1 as i32)) as u32))));
                if (!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize)))) {
                    (*(ds)).len = (((256 as i32)) as u32);
                }
                if (((*(sde_cfg)).qseed_sw_lib_rev) == ((((3 as i32)) as u32))) {
                    set_bit((((3 as i32)) as i64), (((((&raw mut (*(ds)).features)) as *mut u64)) as *mut u64));
                } else {
                    if (((*(sde_cfg)).qseed_sw_lib_rev) == ((((22 as i32)) as u32))) {
                        set_bit((((22 as i32)) as i64), (((((&raw mut (*(ds)).features)) as *mut u64)) as *mut u64));
                    }
                }
                if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((9 as u32))) {
                    set_bit((((1 as i32)) as i64), (((((&raw mut (*(ds)).features)) as *mut u64)) as *mut u64));
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(ds)).features)) as *mut u64)) as *mut u64));
                }
            }
        }
    } // label: end
    kvfree(((top_prop_value) as *const core::ffi::c_void));
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 3624
unsafe extern "C" fn sde_dsc_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 12] = core::mem::zeroed::<[i32; 12]>();
    let mut i: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 10] = core::mem::zeroed::<[bool; 10]>();
    let mut off_count: u32 = 0 as u32;
    let mut dsc_pair_mask: u32 = 0 as u32;
    let mut dsc_rev: u32 = 0 as u32;
    let mut rev: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dsc: *mut sde_dsc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dsc_cfg);
    let mut sblk: *mut sde_dsc_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dsc_sub_blks);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_dsc_parse_dt\0".as_ptr()) as *const u8), (3636 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((7680 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((7680 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        rc = _validate_dt_entry(np, (((&raw mut (dsc_prop))) as *mut sde_prop_type), (((10 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).dsc_count = off_count;
        rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (dsc_prop))) as *mut sde_prop_type)).wrapping_offset(((3 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (rev))) as *mut *const u8));
        if (((!((rc) != 0))) && ((!((strcmp(rev, ((b"dsc_1_2\0".as_ptr()) as *const u8))) != 0)))) {
            dsc_rev = (((3 as i32)) as u32);
        } else {
            if (((!((rc) != 0))) && ((!((strcmp(rev, ((b"dsc_1_1\0".as_ptr()) as *const u8))) != 0)))) {
                dsc_rev = (((2 as i32)) as u32);
            } else {
                dsc_rev = (((2 as i32)) as u32);
            }
        }
        rc = _read_dt_entry(np, (((&raw mut (dsc_prop))) as *mut sde_prop_type), (((10 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).max_dsc_width = (if ((((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((9 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((9 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((2048 as i32)) as u32) });
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                dsc = ((((&raw mut (*(sde_cfg)).dsc)) as *mut sde_dsc_cfg)).wrapping_offset((i) as isize);
                sblk = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } }) as *mut sde_dsc_sub_blks);
                if (!(!(sblk).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(dsc)).sblk = sblk;
                (*(dsc)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(dsc)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                (*(dsc)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                snprintf((((&raw mut (*(dsc)).name)) as *mut u8), (((16 as i32)) as u64), ((b"dsc_%u\0".as_ptr()) as *const u8), (((*(dsc)).id).wrapping_sub((((1 as i32)) as u32))));
                if (!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize)))) {
                    (*(dsc)).len = (((256 as i32)) as u32);
                }
                if (((*(sde_cfg)).ctl_rev) == ((((256 as i32)) as u32))) {
                    set_bit((((1 as i32)) as i64), (((((&raw mut (*(dsc)).features)) as *mut u64)) as *mut u64));
                }
                dsc_pair_mask = (*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if (dsc_pair_mask) != 0 {
                    set_bit(((dsc_pair_mask) as i64), (((((&raw mut (*(dsc)).dsc_pair_mask)) as *mut u64)) as *mut u64));
                }
                if ((dsc_rev) == ((((3 as i32)) as u32))) {
                    ((*(sblk)).enc).base = (*((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                    ((*(sblk)).enc).len = (*((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    ((*(sblk)).ctl).base = (*((((&raw mut (*((prop_value).wrapping_offset(((6 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                    ((*(sblk)).ctl).len = (*((((&raw mut (*((prop_value).wrapping_offset(((7 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    set_bit((((3 as i32)) as i64), (((((&raw mut (*(dsc)).features)) as *mut u64)) as *mut u64));
                    if ((*((((&raw mut (*((prop_value).wrapping_offset(((8 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                        set_bit((((4 as i32)) as i64), (((((&raw mut (*(dsc)).features)) as *mut u64)) as *mut u64));
                    }
                    if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((9 as u32))) {
                        set_bit((((8 as i32)) as i64), (((((&raw mut (*(dsc)).features)) as *mut u64)) as *mut u64));
                    }
                    if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((10 as u32))) {
                        set_bit((((9 as i32)) as i64), (((((&raw mut (*(dsc)).features)) as *mut u64)) as *mut u64));
                    }
                    if (*(sde_cfg)).has_reduced_ob_max {
                        set_bit((((5 as i32)) as i64), (((((&raw mut (*(dsc)).features)) as *mut u64)) as *mut u64));
                    }
                } else {
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(dsc)).features)) as *mut u64)) as *mut u64));
                }
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 3727
unsafe extern "C" fn sde_vdc_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 12] = core::mem::zeroed::<[i32; 12]>();
    let mut i: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 7] = core::mem::zeroed::<[bool; 7]>();
    let mut off_count: u32 = 0 as u32;
    let mut vdc_rev: u32 = 0 as u32;
    let mut rev: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut vdc: *mut sde_vdc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vdc_cfg);
    let mut sblk: *mut sde_vdc_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vdc_sub_blks);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_vdc_parse_dt\0".as_ptr()) as *const u8), (3739 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((5376 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((5376 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (vdc_prop))) as *mut sde_prop_type), (((7 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).vdc_count = off_count;
        rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (vdc_prop))) as *mut sde_prop_type)).wrapping_offset(((2 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (rev))) as *mut *const u8));
        if ((((rc) == (((22 as i32)).wrapping_neg()))) || (((rc) == (((61 as i32)).wrapping_neg())))) {
            vdc_rev = (0 as u32);
            rc = (0 as i32);
        } else {
            if (((!((rc) != 0))) && ((!((strcmp(rev, ((b"vdc_1_2\0".as_ptr()) as *const u8))) != 0)))) {
                vdc_rev = (0 as u32);
                rc = (0 as i32);
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid vdc configuration\n\0".as_ptr()) as *const u8), ((b"sde_vdc_parse_dt\0".as_ptr()) as *const u8), (3766 as i32)) };
                break '__lbl_end;
            }
        }
        rc = _read_dt_entry(np, (((&raw mut (vdc_prop))) as *mut sde_prop_type), (((7 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                vdc = ((((&raw mut (*(sde_cfg)).vdc)) as *mut sde_vdc_cfg)).wrapping_offset((i) as isize);
                sblk = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } }) as *mut sde_vdc_sub_blks);
                if (!(!(sblk).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(vdc)).sblk = sblk;
                (*(vdc)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(vdc)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                (*(vdc)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                snprintf((((&raw mut (*(vdc)).name)) as *mut u8), (((16 as i32)) as u64), ((b"vdc_%u\0".as_ptr()) as *const u8), (((*(vdc)).id).wrapping_sub((((1 as i32)) as u32))));
                if (!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize)))) {
                    (*(vdc)).len = (((256 as i32)) as u32);
                }
                ((*(sblk)).enc).base = (*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).enc).len = (*((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).ctl).base = (*((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).ctl).len = (*((((&raw mut (*((prop_value).wrapping_offset(((6 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                set_bit(((vdc_rev) as i64), (((((&raw mut (*(vdc)).features)) as *mut u64)) as *mut u64));
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 3811
unsafe extern "C" fn sde_cdm_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 3] = core::mem::zeroed::<[i32; 3]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 3] = core::mem::zeroed::<[bool; 3]>();
    let mut off_count: u32 = 0 as u32;
    let mut cdm: *mut sde_cdm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cdm_cfg);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_cdm_parse_dt\0".as_ptr()) as *const u8), (3821 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((2304 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((2304 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (cdm_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).cdm_count = off_count;
        rc = _read_dt_entry(np, (((&raw mut (cdm_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                cdm = ((((&raw mut (*(sde_cfg)).cdm)) as *mut sde_cdm_cfg)).wrapping_offset((i) as isize);
                (*(cdm)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(cdm)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                snprintf((((&raw mut (*(cdm)).name)) as *mut u8), (((16 as i32)) as u64), ((b"cdm_%u\0".as_ptr()) as *const u8), (((*(cdm)).id).wrapping_sub((((1 as i32)) as u32))));
                (*(cdm)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(sde_cfg)).wb_count))) { break '__kf_loop_2; }
                        { let __lp = ((&raw mut (*(cdm)).wb_connect)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as u64)) << ((((*((((&raw mut (*(sde_cfg)).wb)) as *mut sde_wb_cfg)).wrapping_offset((j) as isize))).id) as u32)))); *__lp = __nv; __nv };
                    }
                }
                (*(cdm)).intf_connect = (if ((*(sde_cfg)).intf_count) != 0 { (16 as u64) } else { (0 as u64) });
                if (((*(sde_cfg)).ctl_rev) == ((((256 as i32)) as u32))) {
                    set_bit((((1 as i32)) as i64), (((((&raw mut (*(cdm)).features)) as *mut u64)) as *mut u64));
                }
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 3864
unsafe extern "C" fn sde_dnsc_blur_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 7] = core::mem::zeroed::<[i32; 7]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 7] = core::mem::zeroed::<[bool; 7]>();
    let mut off_count: u32 = 0 as u32;
    let mut dnsc_blur: *mut sde_dnsc_blur_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dnsc_blur_cfg);
    let mut sblk: *mut sde_dnsc_blur_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dnsc_blur_sub_blks);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_dnsc_blur_parse_dt\0".as_ptr()) as *const u8), (3874 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((5376 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((5376 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (dnsc_blur_prop))) as *mut sde_prop_type), (((7 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        if ((off_count) > ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dnsc_blur block count:%d\n\0".as_ptr()) as *const u8), ((b"sde_dnsc_blur_parse_dt\0".as_ptr()) as *const u8), (3891 as i32), off_count) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(sde_cfg)).dnsc_blur_count = off_count;
        rc = _read_dt_entry(np, (((&raw mut (dnsc_blur_prop))) as *mut sde_prop_type), (((7 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_cfg)).dnsc_blur_count))) { break '__kf_loop_1; }
                dnsc_blur = ((((&raw mut (*(sde_cfg)).dnsc_blur)) as *mut sde_dnsc_blur_cfg)).wrapping_offset((i) as isize);
                sblk = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } }) as *mut sde_dnsc_blur_sub_blks);
                if (!(!(sblk).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(dnsc_blur)).sblk = sblk;
                (*(dnsc_blur)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(dnsc_blur)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                (*(dnsc_blur)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                snprintf((((&raw mut (*(dnsc_blur)).name)) as *mut u8), (((16 as i32)) as u64), ((b"dnsc_blur_%u\0".as_ptr()) as *const u8), (((*(dnsc_blur)).id).wrapping_sub((((1 as i32)) as u32))));
                (*(sde_cfg)).dnsc_blur_rev = (*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).gaus_lut).base = (*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).gaus_lut).len = (*((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                snprintf((((&raw mut ((*(sblk)).gaus_lut).name)) as *mut u8), (((16 as i32)) as u64), ((b"dnsc_blur_lut_%u\0".as_ptr()) as *const u8), (((*(dnsc_blur)).id).wrapping_sub((((1 as i32)) as u32))));
                ((*(sblk)).dither).base = (*((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).dither).len = (*((((&raw mut (*((prop_value).wrapping_offset(((6 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                snprintf((((&raw mut ((*(sblk)).dither).name)) as *mut u8), (((16 as i32)) as u64), ((b"dnsc_blur_dit_%u\0".as_ptr()) as *const u8), (((*(dnsc_blur)).id).wrapping_sub((((1 as i32)) as u32))));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(sde_cfg)).wb_count))) { break '__kf_loop_2; }
                        { let __lp = ((&raw mut (*(dnsc_blur)).wb_connect)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as u64)) << ((((*((((&raw mut (*(sde_cfg)).wb)) as *mut sde_wb_cfg)).wrapping_offset((j) as isize))).id) as u32)))); *__lp = __nv; __nv };
                    }
                }
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 3940
unsafe extern "C" fn sde_uidle_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut prop_exists: [bool; 2] = core::mem::zeroed::<[bool; 2]>();
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut off_count: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_uidle_parse_dt\0".as_ptr()) as *const u8), (3949 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((2 as i32)) as u64), (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((2 as i32)) as u64), (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        rc = _validate_dt_entry(np, (((&raw mut (uidle_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _read_dt_entry(np, (((&raw mut (uidle_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if (((!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize))))) || ((!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((0 as i32)) as isize)))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"offset/len missing, will disable uidle:%d,%d\n\0".as_ptr()) as *const u8), (((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ((*(sde_cfg)).uidle_cfg).id = (((1 as i32)) as u32);
        ((*(sde_cfg)).uidle_cfg).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*(sde_cfg)).uidle_cfg).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        if (((!((((*(sde_cfg)).uidle_cfg).base) != 0))) || ((!((((*(sde_cfg)).uidle_cfg).len) != 0)))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid reg/len [%d, %d], will disable uidle\n\0".as_ptr()) as *const u8), ((b"sde_uidle_parse_dt\0".as_ptr()) as *const u8), (3984 as i32), ((*(sde_cfg)).uidle_cfg).base, ((*(sde_cfg)).uidle_cfg).len) };
            rc = ((22 as i32)).wrapping_neg();
        }
        if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((12 as u32))) {
            set_bit((((3 as i32)) as i64), (((((&raw mut ((*(sde_cfg)).uidle_cfg).features)) as *mut u64)) as *mut u64));
        }
    } // label: end
    if (((rc) != 0) && ((((*(sde_cfg)).uidle_cfg).uidle_rev) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"wrong dt entries, will disable uidle\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        ((*(sde_cfg)).uidle_cfg).uidle_rev = (0 as u32);
    }
    kvfree(((prop_value) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 4002
unsafe extern "C" fn sde_cache_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut slice: *mut llcc_slice_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llcc_slice_desc);
    let mut llcc_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut i: i32 = 0 as i32;
    let mut sde_sys_cache_usecase_id: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((16 as i32)) as u32);
__init[1] = (((54 as i32)) as u32);
__init[2] = (((53 as i32)) as u32);
__init };
    if (!(!(sde_cfg).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_cache_parse_dt\0".as_ptr()) as *const u8), (4023 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    llcc_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"cache-controller\0".as_ptr()) as *const u8));
    if (!(!(llcc_node).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cache controller missing, will disable img cache\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            let mut sc_cfg: *mut sde_sc_cfg = (((((((&raw mut (*(sde_cfg)).sc_cfg)) as *mut sde_sc_cfg)).wrapping_offset((i) as isize))) as *mut sde_sc_cfg);
            let mut usecase_id: u32 = (0 as u32);
            if (!((((generic_test_bit(((i) as u64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            usecase_id = (*((((&raw mut (sde_sys_cache_usecase_id))) as *const u32)).wrapping_offset((i) as isize));
            if (!((usecase_id) != 0)) {
                clear_bit(((i) as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid usecase-id for sys cache:%d\n\0".as_ptr()) as *const u8), i);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            slice = llcc_slice_getd(usecase_id);
            if IS_ERR_OR_NULL(((slice) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get system cache %ld\n\0".as_ptr()) as *const u8), ((b"sde_cache_parse_dt\0".as_ptr()) as *const u8), (4049 as i32), __kforge_ptr_err(((slice) as *const core::ffi::c_void))) };
                return ((22 as i32)).wrapping_neg();
            }
            (*(sc_cfg)).llcc_uid = ((usecase_id) as i32);
            (*(sc_cfg)).slice = slice;
            (*(sc_cfg)).llcc_scid = llcc_get_slice_id(slice);
            (*(sc_cfg)).llcc_slice_size = llcc_get_slice_size(slice);
            sde_core_perf_llcc_stale_configure(sde_cfg, slice);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"img cache:%d usecase_id:%d, scid:%d slice_size:%zu kb\n\0".as_ptr()) as *const u8), i, usecase_id, (*(sc_cfg)).llcc_scid, (*(sc_cfg)).llcc_slice_size);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 4066
unsafe extern "C" fn _sde_vbif_populate_ot_parsing(mut vbif: *mut sde_vbif_cfg, mut prop_value: *mut sde_prop_value, mut prop_count: *mut i32) -> i32 {
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    (*(vbif)).default_ot_rd_limit = (*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"default_ot_rd_limit=%u\n\0".as_ptr()) as *const u8), (*(vbif)).default_ot_rd_limit);
        } else {
            (0 as i32);
        }
    }
    (*(vbif)).default_ot_wr_limit = (*((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"default_ot_wr_limit=%u\n\0".as_ptr()) as *const u8), (*(vbif)).default_ot_wr_limit);
        } else {
            (0 as i32);
        }
    }
    ((*(vbif)).dynamic_ot_rd_tbl).count = (({ let __a: i32 = (*(prop_count).wrapping_offset(((5 as i32)) as isize)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dynamic_ot_rd_tbl.count=%u\n\0".as_ptr()) as *const u8), ((*(vbif)).dynamic_ot_rd_tbl).count);
        } else {
            (0 as i32);
        }
    }
    if (((*(vbif)).dynamic_ot_rd_tbl).count) != 0 {
        ((*(vbif)).dynamic_ot_rd_tbl).cfg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((((*(vbif)).dynamic_ot_rd_tbl).count) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((((*(vbif)).dynamic_ot_rd_tbl).count) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_vbif_dynamic_ot_cfg);
        if (!(!(((*(vbif)).dynamic_ot_rd_tbl).cfg).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
    }
    {
        { { let __v: i32 = (0 as i32); j = __v; __v }; { let __v: i32 = (0 as i32); k = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < (((*(vbif)).dynamic_ot_rd_tbl).count))) { break '__kf_loop_1; }
            ((*(((*(vbif)).dynamic_ot_rd_tbl).cfg).wrapping_offset((j) as isize))).pps = (((*((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize))) as u64);
            ((*(((*(vbif)).dynamic_ot_rd_tbl).cfg).wrapping_offset((j) as isize))).ot_limit = (*((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dynamic_ot_rd_tbl[%d].cfg=<%llu %u>\n\0".as_ptr()) as *const u8), j, ((*(((*(vbif)).dynamic_ot_rd_tbl).cfg).wrapping_offset((j) as isize))).pps, ((*(((*(vbif)).dynamic_ot_rd_tbl).cfg).wrapping_offset((j) as isize))).ot_limit);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    ((*(vbif)).dynamic_ot_wr_tbl).count = (({ let __a: i32 = (*(prop_count).wrapping_offset(((6 as i32)) as isize)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dynamic_ot_wr_tbl.count=%u\n\0".as_ptr()) as *const u8), ((*(vbif)).dynamic_ot_wr_tbl).count);
        } else {
            (0 as i32);
        }
    }
    if (((*(vbif)).dynamic_ot_wr_tbl).count) != 0 {
        ((*(vbif)).dynamic_ot_wr_tbl).cfg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((((*(vbif)).dynamic_ot_wr_tbl).count) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((((*(vbif)).dynamic_ot_wr_tbl).count) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_vbif_dynamic_ot_cfg);
        if (!(!(((*(vbif)).dynamic_ot_wr_tbl).cfg).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
    }
    {
        { { let __v: i32 = (0 as i32); j = __v; __v }; { let __v: i32 = (0 as i32); k = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < (((*(vbif)).dynamic_ot_wr_tbl).count))) { break '__kf_loop_2; }
            ((*(((*(vbif)).dynamic_ot_wr_tbl).cfg).wrapping_offset((j) as isize))).pps = (((*((((&raw mut (*((prop_value).wrapping_offset(((6 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize))) as u64);
            ((*(((*(vbif)).dynamic_ot_wr_tbl).cfg).wrapping_offset((j) as isize))).ot_limit = (*((((&raw mut (*((prop_value).wrapping_offset(((6 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dynamic_ot_wr_tbl[%d].cfg=<%llu %u>\n\0".as_ptr()) as *const u8), j, ((*(((*(vbif)).dynamic_ot_wr_tbl).cfg).wrapping_offset((j) as isize))).pps, ((*(((*(vbif)).dynamic_ot_wr_tbl).cfg).wrapping_offset((j) as isize))).ot_limit);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    if ((((((((*(vbif)).default_ot_rd_limit) != 0) || (((*(vbif)).default_ot_wr_limit) != 0))) || ((((*(vbif)).dynamic_ot_rd_tbl).count) != 0))) || ((((*(vbif)).dynamic_ot_wr_tbl).count) != 0)) {
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(vbif)).features)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
}

// source line 4139
unsafe extern "C" fn _sde_vbif_populate_qos_parsing(mut sde_cfg: *mut sde_mdss_cfg, mut vbif: *mut sde_vbif_cfg, mut prop_value: *mut sde_prop_value, mut prop_count: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut prop_index: i32 = (9 as i32);
    let mut entries: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = prop_index; let __nv = (__old).wrapping_add(1); prop_index = __nv; __old } }; }
            if !(((((i) < ((7 as i32)))) && (((prop_index) < ((16 as i32)))))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).count = (((*(prop_count).wrapping_offset((prop_index) as isize))) as u32);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"qos_tbl[%d].count=%u\n\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).count);
                } else {
                    (0 as i32);
                }
            }
            entries = (((((2 as i32)) as u32)).wrapping_mul((*(sde_cfg)).vbif_qos_nlvl));
            if ((((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).count) == (entries)) {
                ((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).priority_lvl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((entries) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((entries) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).priority_lvl).is_null())) {
                    ((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).count = (0 as u32);
                    return ((12 as i32)).wrapping_neg();
                }
            } else {
                if (((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).count) != 0 {
                    ((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).count = (0 as u32);
                    ((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).priority_lvl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid qos table for client:%d, prop:%d\n\0".as_ptr()) as *const u8), ((b"_sde_vbif_populate_qos_parsing\0".as_ptr()) as *const u8), (4160 as i32), i, prop_index) };
                    continue '__kf_loop_1;
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).count))) { break '__kf_loop_2; }
                    (*(((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).priority_lvl).wrapping_offset((j) as isize)) = (*((((&raw mut (*((prop_value).wrapping_offset((prop_index) as isize))).value)) as *mut u32)).wrapping_offset((j) as isize));
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"client:%d, prop:%d, lvl[%d]=%u\n\0".as_ptr()) as *const u8), i, prop_index, j, (*(((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).priority_lvl).wrapping_offset((j) as isize)));
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
            ((*((((&raw mut (*(vbif)).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((i) as isize))).count = entries;
            set_bit((((2 as i32)) as i64), (((((&raw mut (*(vbif)).features)) as *mut u64)) as *mut u64));
        }
    }
    return (0 as i32);
}

// source line 4178
unsafe extern "C" fn _sde_vbif_populate(mut sde_cfg: *mut sde_mdss_cfg, mut vbif: *mut sde_vbif_cfg, mut prop_value: *mut sde_prop_value, mut prop_count: *mut i32, mut vbif_len: u32, mut i: i32) -> i32 {
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    vbif = ((((&raw mut (*(sde_cfg)).vbif)) as *mut sde_vbif_cfg)).wrapping_offset((i) as isize);
    (*(vbif)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
    (*(vbif)).len = vbif_len;
    (*(vbif)).id = (((0 as u32)).wrapping_add((*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))));
    snprintf((((&raw mut (*(vbif)).name)) as *mut u8), (((16 as i32)) as u64), ((b"vbif_%u\0".as_ptr()) as *const u8), (*(vbif)).id);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vbif:%d\n\0".as_ptr()) as *const u8), (*(vbif)).id);
        } else {
            (0 as i32);
        }
    }
    (*(vbif)).xin_halt_timeout = (((16384 as i32)) as u32);
    rc = _sde_vbif_populate_ot_parsing(vbif, prop_value, prop_count);
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_vbif_populate_qos_parsing(sde_cfg, vbif, prop_value, prop_count);
    if (rc) != 0 {
        return rc;
    }
    (*(vbif)).memtype_count = (((((*(prop_count).wrapping_offset(((7 as i32)) as isize))).wrapping_add((*(prop_count).wrapping_offset(((8 as i32)) as isize))))) as u32);
    if (((*(vbif)).memtype_count) > ((((16 as i32)) as u32))) {
        (*(vbif)).memtype_count = (0 as u32);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]too many memtype defs, ignoring entries\n\0".as_ptr()) as *const u8), ((b"_sde_vbif_populate\0".as_ptr()) as *const u8), (4208 as i32)) };
    }
    {
        { { let __v: i32 = (0 as i32); j = __v; __v }; { let __v: i32 = (0 as i32); k = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((*(prop_count).wrapping_offset(((7 as i32)) as isize))))) { break '__kf_loop_1; }
            (*((((&raw mut (*(vbif)).memtype)) as *mut u32)).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = (*((((&raw mut (*((prop_value).wrapping_offset(((7 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((j) as isize));
        }
    }
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((*(prop_count).wrapping_offset(((8 as i32)) as isize))))) { break '__kf_loop_2; }
            (*((((&raw mut (*(vbif)).memtype)) as *mut u32)).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize)) = (*((((&raw mut (*((prop_value).wrapping_offset(((8 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((j) as isize));
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        set_bit((((3 as i32)) as i64), (((((&raw mut (*(vbif)).features)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
}

// source line 4222
unsafe extern "C" fn sde_vbif_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 16] = core::mem::zeroed::<[i32; 16]>();
    let mut i: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 16] = core::mem::zeroed::<[bool; 16]>();
    let mut off_count: u32 = 0 as u32;
    let mut vbif_len: u32 = 0 as u32;
    let mut vbif: *mut sde_vbif_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vbif_cfg);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        vbif = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vbif_cfg);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_vbif_parse_dt\0".as_ptr()) as *const u8), (4232 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((12288 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((12288 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (vbif_prop))) as *mut sde_prop_type), (((16 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((5 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((6 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((6 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((7 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((7 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((8 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((9 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((9 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((10 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((10 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((11 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((11 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((12 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((12 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((13 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((13 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((14 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((14 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (vbif_prop))) as *mut sde_prop_type)).wrapping_offset(((15 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (prop_count))) as *mut i32)).wrapping_offset(((15 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).vbif_count = off_count;
        rc = _read_dt_entry(np, (((&raw mut (vbif_prop))) as *mut sde_prop_type), (((16 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        vbif_len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        if (!((*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize)))) {
            vbif_len = (((256 as i32)) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                rc = _sde_vbif_populate(sde_cfg, vbif, prop_value, (((&raw mut (prop_count))) as *mut i32), vbif_len, i);
                if (rc) != 0 {
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 4327
unsafe extern "C" fn sde_pp_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 13] = core::mem::zeroed::<[i32; 13]>();
    let mut i: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 13] = core::mem::zeroed::<[bool; 13]>();
    let mut off_count: u32 = 0 as u32;
    let mut major_version: u32 = 0 as u32;
    let mut pp: *mut sde_pingpong_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_pingpong_cfg);
    let mut sblk: *mut sde_pingpong_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_pingpong_sub_blks);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_pp_parse_dt\0".as_ptr()) as *const u8), (4337 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((9984 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((9984 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (pp_prop))) as *mut sde_prop_type), (((13 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).pingpong_count = off_count;
        rc = _read_dt_entry(np, (((&raw mut (pp_prop))) as *mut sde_prop_type), (((13 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        major_version = (((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                pp = ((((&raw mut (*(sde_cfg)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize);
                sblk = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((144u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((144u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } }) as *mut sde_pingpong_sub_blks);
                if (!(!(sblk).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(pp)).sblk = ((sblk) as *const sde_pingpong_sub_blks);
                (*(pp)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(pp)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                snprintf((((&raw mut (*(pp)).name)) as *mut u8), (((16 as i32)) as u64), ((b"pingpong_%u\0".as_ptr()) as *const u8), (((*(pp)).id).wrapping_sub((((1 as i32)) as u32))));
                (*(pp)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).te).base = (*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*(sblk)).te).id = (((1 as i32)) as u32);
                snprintf((((&raw mut ((*(sblk)).te).name)) as *mut u8), (((16 as i32)) as u64), ((b"te_%u\0".as_ptr()) as *const u8), (((*(pp)).id).wrapping_sub((((1 as i32)) as u32))));
                if ((major_version) < ((5 as u32))) {
                    set_bit((((1 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                }
                ((*(sblk)).te2).base = (*((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if (((*(sblk)).te2).base) != 0 {
                    ((*(sblk)).te2).id = (((2 as i32)) as u32);
                    snprintf((((&raw mut ((*(sblk)).te2).name)) as *mut u8), (((16 as i32)) as u64), ((b"te2_%u\0".as_ptr()) as *const u8), (((*(pp)).id).wrapping_sub((((1 as i32)) as u32))));
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                    set_bit((((3 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                }
                if ((*((((&raw mut (*((prop_value).wrapping_offset(((7 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                    set_bit((((4 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                }
                if ((*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                    set_bit((((9 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        { let __lp = ((&raw mut (*(sde_cfg)).dcwb_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
                (*(pp)).dcwb_id = (if (((*(sde_cfg)).dcwb_count) > ((0 as u32))) { (*(sde_cfg)).dcwb_count } else { (((5 as i32)) as u32) });
                if ((major_version) < ((7 as u32))) {
                    ((*(sblk)).dsc).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                    if (((*(sblk)).dsc).base) != 0 {
                        ((*(sblk)).dsc).id = (((5 as i32)) as u32);
                        snprintf((((&raw mut ((*(sblk)).dsc).name)) as *mut u8), (((16 as i32)) as u64), ((b"dsc_%u\0".as_ptr()) as *const u8), (((*(pp)).id).wrapping_sub((((1 as i32)) as u32))));
                        set_bit((((5 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                    }
                }
                if (((*(sde_cfg)).ppb_sz_program) == ((((2 as i32)) as u32))) {
                    set_bit((((11 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                }
                ((*(sblk)).dither).base = (*((((&raw mut (*((prop_value).wrapping_offset(((8 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if (((*(sblk)).dither).base) != 0 {
                    ((*(sblk)).dither).id = (((6 as i32)) as u32);
                    snprintf((((&raw mut ((*(sblk)).dither).name)) as *mut u8), (((16 as i32)) as u64), ((b"dither_%u\0".as_ptr()) as *const u8), (*(pp)).id);
                    set_bit((((6 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                }
                ((*(sblk)).dither).len = (*((((&raw mut (*((prop_value).wrapping_offset(((9 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                ((*(sblk)).dither).version = (*((((&raw mut (*((prop_value).wrapping_offset(((10 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((*((((&raw mut (*((prop_value).wrapping_offset(((11 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                    set_bit((((10 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((29 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((29 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    set_bit((((7 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                }
                if (*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((12 as i32)) as isize)) {
                    set_bit((((8 as i32)) as i64), (((((&raw mut (*(pp)).features)) as *mut u64)) as *mut u64));
                    (*(pp)).merge_3d_id = (((((*((((&raw mut (*((prop_value).wrapping_offset(((12 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_add((((1 as i32)) as u32)))) as i32);
                }
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 4452
unsafe extern "C" fn _sde_top_parse_dt_helper(mut cfg: *mut sde_mdss_cfg, mut props: *mut sde_dt_props) {
    let mut i: i32 = 0 as i32;
    let mut ddr_type: u32 = 0 as u32;
    (*(cfg)).max_sspp_linewidth = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((2 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((2048 as i32)) as u32) });
    (*(cfg)).vig_sspp_linewidth = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((3 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (*(cfg)).max_sspp_linewidth });
    (*(cfg)).scaling_linewidth = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((4 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (*(cfg)).vig_sspp_linewidth });
    (*(cfg)).max_wb_linewidth = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((7 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((7 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((2048 as i32)) as u32) });
    (*(cfg)).max_wb_linewidth_linear = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((8 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((8 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (*(cfg)).max_wb_linewidth });
    (*(cfg)).max_mixer_width = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((5 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((2048 as i32)) as u32) });
    (*(cfg)).max_mixer_blendstages = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((6 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((6 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((7 as i32)) as u32) });
    (*(cfg)).ubwc_rev = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((10 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((10 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (0 as u32) });
    ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).highest_bank_bit = (((2 as i32)) as u32);
    if (*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((9 as i32)) as isize)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*((((&raw mut (*(props)).counts)) as *mut i32)).wrapping_offset(((9 as i32)) as isize))))) { break '__kf_loop_1; }
                ddr_type = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((9 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                if (((!((ddr_type) != 0))) || (((((of_fdt_get_ddrtype()) as u32)) == (ddr_type)))) {
                    ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).highest_bank_bit = (*((((((((&raw mut (*(((*(props)).values).wrapping_offset(((9 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                }
            }
        }
    }
    (*(cfg)).macrotile_mode = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((24 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((24 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (0 as u32) });
    (*(cfg)).ubwc_bw_calc_rev = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((25 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).ubwc_static = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((11 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((11 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (0 as u32) });
    ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).ubwc_swizzle = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((12 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((12 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (0 as u32) });
    ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).has_dest_scaler = ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((22 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0;
    ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).smart_panel_align_mode = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((23 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(cfg)).ipcc_protocol_id = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((32 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(cfg)).ipcc_client_phys_id = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((34 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).hw_fence_mdp_offset = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((37 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if (!((((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).hw_fence_mdp_offset) != 0)) {
        ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).hw_fence_mdp_offset = (((1310720 as i32)) as u32);
    }
    if (((!(((*(cfg)).ipcc_protocol_id) != 0))) || ((!(((*(cfg)).ipcc_client_phys_id) != 0)))) {
        (*(cfg)).hw_fence_rev = (0 as u32);
    }
    (*(cfg)).soccp_ph = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((36 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).has_soccp = (((*(cfg)).soccp_ph) != ((0 as u32)));
    if (*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((27 as i32)) as isize)) {
        (*(cfg)).sec_sid_mask_count = (((*((((&raw mut (*(props)).counts)) as *mut i32)).wrapping_offset(((27 as i32)) as isize))) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg)).sec_sid_mask_count))) { break '__kf_loop_2; }
                (*((((&raw mut (*(cfg)).sec_sid_mask)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((27 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    }
    if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((17 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        set_bit((((15 as i32)) as i64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *mut u64));
    }
    if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((18 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *mut u64));
    }
    if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((20 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        set_bit((((9 as i32)) as i64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *mut u64));
    }
    if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((21 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        set_bit((((14 as i32)) as i64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *mut u64));
    }
    (*(cfg)).pipe_order_type = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((26 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((28 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        set_bit((((13 as i32)) as i64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *mut u64));
    }
    (*(cfg)).qseed_hw_rev = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((14 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(cfg)).trusted_vm_env = ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((29 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0;
    (*(cfg)).max_trusted_vm_displays = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((30 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(cfg)).has_line_insertion = ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((35 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0;
    if (*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((31 as i32)) as isize)) {
        (*(cfg)).tvm_reg_count = (({ let __a: i32 = (*((((&raw mut (*(props)).counts)) as *mut i32)).wrapping_offset(((31 as i32)) as isize)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg)).tvm_reg_count))) { break '__kf_loop_3; }
                ((*((((&raw mut (*(cfg)).tvm_reg)) as *mut resource)).wrapping_offset((i) as isize))).start = (((*((((&raw mut (*(((*(props)).values).wrapping_offset(((31 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as u64);
                ((*((((&raw mut (*(cfg)).tvm_reg)) as *mut resource)).wrapping_offset((i) as isize))).end = ((((*((((&raw mut (*(cfg)).tvm_reg)) as *mut resource)).wrapping_offset((i) as isize))).start).wrapping_add((((*((((&raw mut (*(((*(props)).values).wrapping_offset(((31 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as u64)));
            }
        }
    }
    if ((*((((&raw mut (*(((*(props)).values).wrapping_offset(((33 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        set_bit((((43 as i32)) as i64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *mut u64));
    }
}

// source line 4574
unsafe extern "C" fn sde_top_parse_dt(mut np: *mut device_node, mut cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dma_rc: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut props: *mut sde_dt_props = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dt_props);
    let mut r#type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut major_version: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        props = sde_get_dt_props(np, (((38 as i32)) as u64), (((&raw mut (sde_prop))) as *mut sde_prop_type), (((38 as u64)) as u32), (((((&raw mut (len))) as *mut i32)) as *mut u32));
        if __kforge_is_err(((props) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((props) as *const core::ffi::c_void))) as i32);
        }
        rc = _validate_dt_entry(np, (((((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((27 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), (((((((&raw mut (*(props)).counts)) as *mut i32)).wrapping_offset(((27 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _read_dt_entry(np, (((&raw mut (sde_prop))) as *mut sde_prop_type), (((38 as u64)) as u32), (((&raw mut (*(props)).counts)) as *mut i32), (((&raw mut (*(props)).exists)) as *mut bool), (*(props)).values);
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(cfg)).mdss_count = (((1 as i32)) as u32);
        ((*((((&raw mut (*(cfg)).mdss)) as *mut sde_mdss_base_cfg)).wrapping_offset(((0 as i32)) as isize))).base = (0 as u32);
        ((*((((&raw mut (*(cfg)).mdss)) as *mut sde_mdss_base_cfg)).wrapping_offset(((0 as i32)) as isize))).id = (((1 as i32)) as u32);
        snprintf((((&raw mut ((*((((&raw mut (*(cfg)).mdss)) as *mut sde_mdss_base_cfg)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8), (((16 as i32)) as u64), ((b"mdss_%u\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(cfg)).mdss)) as *mut sde_mdss_base_cfg)).wrapping_offset(((0 as i32)) as isize))).id).wrapping_sub((((1 as i32)) as u32))));
        (*(cfg)).mdp_count = (((1 as i32)) as u32);
        ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).id = (((1 as i32)) as u32);
        snprintf((((&raw mut ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8), (((16 as i32)) as u64), ((b"top_%u\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).id).wrapping_sub((((1 as i32)) as u32))));
        ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).base = (*((((&raw mut (*(((*(props)).values).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).len = (if ((((*((((&raw mut (*(props)).exists)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*(((*(props)).values).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((256 as i32)) as u32) });
        _sde_top_parse_dt_helper(cfg, props);
        major_version = (((*(cfg)).hw_rev) >> (((28 as i32)) as u32));
        if ((major_version) < ((5 as u32))) {
            set_bit((((6 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
        } else {
            if ((major_version) < ((8 as u32))) {
                set_bit((((7 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
            }
        }
        if (((*(cfg)).ppb_sz_program) == ((((1 as i32)) as u32))) {
            set_bit((((11 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
        }
        rc = _add_to_irq_offset_list(cfg, (0 as u32), (((1 as i32)) as u32), ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).base);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _add_to_irq_offset_list(cfg, (0 as u32), (((2 as i32)) as u32), ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).base);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _add_to_irq_offset_list(cfg, (0 as u32), (((3 as i32)) as u32), ((*((((&raw mut (*(cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).base);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((13 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (r#type))) as *mut *const u8));
        if (rc) != 0 {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid %s node in device tree: %d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((13 as i32)) as isize))).prop_name, rc);
                } else {
                    (0 as i32);
                }
            }
            rc = (0 as i32);
        } else {
            if (!((strcmp(r#type, ((b"qseedv3\0".as_ptr()) as *const u8))) != 0)) {
                (*(cfg)).qseed_sw_lib_rev = (((3 as i32)) as u32);
            } else {
                if (!((strcmp(r#type, ((b"qseedv3lite\0".as_ptr()) as *const u8))) != 0)) {
                    (*(cfg)).qseed_sw_lib_rev = (((22 as i32)) as u32);
                } else {
                    if (!((strcmp(r#type, ((b"qseedv2\0".as_ptr()) as *const u8))) != 0)) {
                        (*(cfg)).qseed_sw_lib_rev = (((2 as i32)) as u32);
                    } else {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Unknown type %s for property %s\n\0".as_ptr()) as *const u8), r#type, ((*((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((13 as i32)) as isize))).prop_name);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                }
            }
        }
        rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((15 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (r#type))) as *mut *const u8));
        if (rc) != 0 {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid %s node in device tree: %d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((15 as i32)) as isize))).prop_name, rc);
                } else {
                    (0 as i32);
                }
            }
            rc = (0 as i32);
        } else {
            if (!((strcmp(r#type, ((b"csc\0".as_ptr()) as *const u8))) != 0)) {
                (*(cfg)).csc_type = (((4 as i32)) as u32);
            } else {
                if (!((strcmp(r#type, ((b"csc-10bit\0".as_ptr()) as *const u8))) != 0)) {
                    (*(cfg)).csc_type = (((5 as i32)) as u32);
                } else {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Unknown type %s for property %s\n\0".as_ptr()) as *const u8), r#type, ((*((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((15 as i32)) as isize))).prop_name);
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
        }
        (*(cfg)).smart_dma_rev = (0 as u32);
        dma_rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((19 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (r#type))) as *mut *const u8));
        if (dma_rc) != 0 {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid %s node in device tree: %d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (sde_prop))) as *mut sde_prop_type)).wrapping_offset(((19 as i32)) as isize))).prop_name, dma_rc);
                } else {
                    (0 as i32);
                }
            }
        } else {
            if (!((strcmp(r#type, ((b"smart_dma_v2p5\0".as_ptr()) as *const u8))) != 0)) {
                (*(cfg)).smart_dma_rev = (((12 as i32)) as u32);
            } else {
                if (!((strcmp(r#type, ((b"smart_dma_v2\0".as_ptr()) as *const u8))) != 0)) {
                    (*(cfg)).smart_dma_rev = (((11 as i32)) as u32);
                } else {
                    if (!((strcmp(r#type, ((b"smart_dma_v1\0".as_ptr()) as *const u8))) != 0)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]smart dma 1.0 is not supported in SDE\n\0".as_ptr()) as *const u8), ((b"sde_top_parse_dt\0".as_ptr()) as *const u8), (4684 as i32)) };
                    } else {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unknown smart dma version %s\n\0".as_ptr()) as *const u8), r#type);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                }
            }
        }
    } // label: end
    sde_put_dt_props(props);
    return rc;
    0 as i32
}

// source line 4694
unsafe extern "C" fn _sde_hw_reg_dma_caps(mut sde_cfg: *mut sde_mdss_cfg) {
    let mut ctl: *mut sde_ctl_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ctl_cfg);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).ctl_count))) { break '__kf_loop_1; }
            ctl = ((((&raw mut (*(sde_cfg)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize);
            set_bit((((13 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
        }
    }
}

// source line 4705
unsafe extern "C" fn sde_parse_reg_dma_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut prop_count: [i32; 7] = core::mem::zeroed::<[i32; 7]>();
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut off_count: u32 = 0 as u32;
    let mut prop_exists: [bool; 7] = core::mem::zeroed::<[bool; 7]>();
    let mut dma_type_exists: [bool; 2] = core::mem::zeroed::<[bool; 2]>();
    let mut dma_type: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((7 as i32)) as u64), (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((7 as i32)) as u64), (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = _validate_dt_entry(np, (((&raw mut (reg_dma_prop))) as *mut sde_prop_type), (((7 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (((rc) != 0) || ((!((off_count) != 0)))) {
            break '__lbl_end;
        }
        rc = _read_dt_entry(np, (((&raw mut (reg_dma_prop))) as *mut sde_prop_type), (((7 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).reg_dma_count = (0 as u32);
        memset((((((&raw mut (dma_type_exists))) as *mut [bool; 2])) as *mut core::ffi::c_void), (0 as i32), (2u64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                dma_type = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                if ((dma_type) >= ((((2 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid DMA type %d\n\0".as_ptr()) as *const u8), ((b"sde_parse_reg_dma_dt\0".as_ptr()) as *const u8), (4737 as i32), dma_type) };
                    break '__lbl_end;
                } else {
                    if (*((((&raw mut (dma_type_exists))) as *mut bool)).wrapping_offset((dma_type) as isize)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]DMA type ID %d exists more than once\n\0".as_ptr()) as *const u8), ((b"sde_parse_reg_dma_dt\0".as_ptr()) as *const u8), (4741 as i32), dma_type) };
                        break '__lbl_end;
                    }
                }
                (*((((&raw mut (dma_type_exists))) as *mut bool)).wrapping_offset((dma_type) as isize)) = ((1 as i32)) != 0;
                ((*((((&raw mut ((*(sde_cfg)).dma_cfg).reg_dma_blks)) as *mut sde_reg_dma_blk_info)).wrapping_offset((dma_type) as isize))).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                ((*((((&raw mut ((*(sde_cfg)).dma_cfg).reg_dma_blks)) as *mut sde_reg_dma_blk_info)).wrapping_offset((dma_type) as isize))).valid = ((1 as i32)) != 0;
                { let __lp = ((&raw mut (*(sde_cfg)).reg_dma_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        ((*(sde_cfg)).dma_cfg).version = (*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*(sde_cfg)).dma_cfg).trigger_sel_off = (*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*(sde_cfg)).dma_cfg).broadcast_disabled = (*((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*(sde_cfg)).dma_cfg).xin_id = (*((((&raw mut (*((prop_value).wrapping_offset(((5 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*(sde_cfg)).dma_cfg).clk_ctrl = (((18 as i32)) as u32);
        ((*(sde_cfg)).dma_cfg).vbif_idx = (0 as u32);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            ((*(sde_cfg)).dma_cfg).split_vbif_supported = (((1 as i32)) as u32);
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sde_cfg)).mdp_count))) { break '__kf_loop_2; }
                    ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((i) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset((((*(sde_cfg)).dma_cfg).clk_ctrl) as isize))).reg_off = (*((((((((&raw mut (*((prop_value).wrapping_offset(((6 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    ((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset((i) as isize))).clk_ctrls)) as *mut sde_clk_ctrl_reg)).wrapping_offset((((*(sde_cfg)).dma_cfg).clk_ctrl) as isize))).bit_off = (*((((((((&raw mut (*((prop_value).wrapping_offset(((6 as i32)) as isize))).bit_value)) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                }
            }
        }
        _sde_hw_reg_dma_caps(sde_cfg);
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 4782
unsafe extern "C" fn _sde_perf_parse_dt_validate(mut np: *mut device_node, mut prop_count: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    rc = _validate_dt_entry(np, (((&raw mut (sde_perf_prop))) as *mut sde_prop_type), (((26 as u64)) as u32), prop_count, (((&raw mut (len))) as *mut i32));
    if (rc) != 0 {
        return rc;
    }
    rc = _validate_dt_entry(np, (((((((&raw mut (sde_perf_prop))) as *mut sde_prop_type)).wrapping_offset(((21 as i32)) as isize))) as *mut sde_prop_type), (((1 as i32)) as u32), ((((prop_count).wrapping_offset(((21 as i32)) as isize))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 4799
unsafe extern "C" fn _sde_qos_parse_dt_cfg(mut cfg: *mut sde_mdss_cfg, mut prop_count: *mut i32, mut prop_value: *mut sde_prop_value, mut prop_exists: *mut bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut qos_count: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut lut_hi: u64 = 0 as u64;
    let mut lut_lo: u64 = 0 as u64;
    '__lbl_end: {
        qos_count = (((1 as i32)) as u32);
        if (*(prop_exists).wrapping_offset(((0 as i32)) as isize)) {
            qos_count = (((*(prop_count).wrapping_offset(((0 as i32)) as isize))) as u32);
            ((*(cfg)).perf).qos_refresh_rate = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((qos_count) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((qos_count) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!(((*(cfg)).perf).qos_refresh_rate).is_null())) {
                break '__lbl_end;
            }
            {
                j = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (qos_count))) { break '__kf_loop_1; }
                    (*(((*(cfg)).perf).qos_refresh_rate).wrapping_offset((j) as isize)) = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((j) as isize));
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"qos usage:%d refresh rate:0x%x\n\0".as_ptr()) as *const u8), j, (*(((*(cfg)).perf).qos_refresh_rate).wrapping_offset((j) as isize)));
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
        }
        ((*(cfg)).perf).qos_refresh_count = qos_count;
        ((*(cfg)).perf).danger_lut = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((qos_count) as u64), (144 as u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((qos_count) as u64), (144 as u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u64);
        ((*(cfg)).perf).safe_lut = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kvmalloc_array_node_noprof(((qos_count) as u64), (144 as u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kvmalloc_array_node_noprof(((qos_count) as u64), (144 as u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u64);
        ((*(cfg)).perf).creq_lut = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof(((qos_count) as u64), (144 as u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof(((qos_count) as u64), (144 as u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut u64);
        if (((((!(!(((*(cfg)).perf).creq_lut).is_null()))) || ((!(!(((*(cfg)).perf).safe_lut).is_null()))))) || ((!(!(((*(cfg)).perf).danger_lut).is_null())))) {
            break '__lbl_end;
        }
        if ((((((*(prop_exists).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0) && ((((((*(prop_count).wrapping_offset(((1 as i32)) as isize))) as u32)) >= ((((((((9 as i32)) as u32)).wrapping_mul(qos_count))).wrapping_mul((((2 as i32)) as u32))))))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(prop_count).wrapping_offset(((1 as i32)) as isize))))) { break '__kf_loop_2; }
                    (*(((*(cfg)).perf).danger_lut).wrapping_offset((i) as isize)) = (((*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) as u64);
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"danger usage:%i lut:0x%llx\n\0".as_ptr()) as *const u8), i, (*(((*(cfg)).perf).danger_lut).wrapping_offset((i) as isize)));
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
        }
        if ((((((*(prop_exists).wrapping_offset(((2 as i32)) as isize))) as i32)) != 0) && ((((((*(prop_count).wrapping_offset(((2 as i32)) as isize))) as u32)) >= ((((((((9 as i32)) as u32)).wrapping_mul(qos_count))).wrapping_mul((((2 as i32)) as u32))))))) {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(prop_count).wrapping_offset(((2 as i32)) as isize))))) { break '__kf_loop_3; }
                    (*(((*(cfg)).perf).safe_lut).wrapping_offset((i) as isize)) = (((*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize))) as u64);
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"safe usage:%d lut:0x%llx\n\0".as_ptr()) as *const u8), i, (*(((*(cfg)).perf).safe_lut).wrapping_offset((i) as isize)));
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
        }
        if ((((((*(prop_exists).wrapping_offset(((3 as i32)) as isize))) as i32)) != 0) && ((((((*(prop_count).wrapping_offset(((3 as i32)) as isize))) as u32)) >= ((((((((9 as i32)) as u32)).wrapping_mul(qos_count))).wrapping_mul((((2 as i32)) as u32))))))) {
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((((qos_count).wrapping_mul((((9 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))))) { break '__kf_loop_4; }
                    lut_hi = (((*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((((j).wrapping_mul((2 as i32)))) as isize))) as u64);
                    lut_lo = (((*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((((((j).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as u64);
                    (*(((*(cfg)).perf).creq_lut).wrapping_offset((j) as isize)) = ((((lut_hi) << (((32 as i32)) as u32))) | (lut_lo));
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"creq usage:%d lut:0x%llx\n\0".as_ptr()) as *const u8), j, (*(((*(cfg)).perf).creq_lut).wrapping_offset((j) as isize)));
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
        }
        return (0 as i32);
    } // label: end
    kvfree(((((*(cfg)).perf).qos_refresh_rate) as *const core::ffi::c_void));
    kvfree(((((*(cfg)).perf).creq_lut) as *const core::ffi::c_void));
    kvfree(((((*(cfg)).perf).danger_lut) as *const core::ffi::c_void));
    kvfree(((((*(cfg)).perf).safe_lut) as *const core::ffi::c_void));
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 4873
unsafe extern "C" fn _sde_perf_parse_dt_cfg_populate(mut cfg: *mut sde_mdss_cfg, mut prop_count: *mut i32, mut prop_value: *mut sde_prop_value, mut prop_exists: *mut bool) {
    ((*(cfg)).perf).max_bw_low = (if ((((*(prop_exists).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((7000000 as i32)) as u32) });
    ((*(cfg)).perf).max_bw_high = (if ((((*(prop_exists).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((7000000 as i32)) as u32) });
    ((*(cfg)).perf).min_core_ib = (if ((((*(prop_exists).wrapping_offset(((2 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((2 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((7000000 as i32)) as u32) });
    ((*(cfg)).perf).min_llcc_ib = (if ((((*(prop_exists).wrapping_offset(((3 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((3 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((7000000 as i32)) as u32) });
    ((*(cfg)).perf).min_dram_ib = (if ((((*(prop_exists).wrapping_offset(((4 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((4 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((7000000 as i32)) as u32) });
    ((*(cfg)).perf).undersized_prefill_lines = (if ((((*(prop_exists).wrapping_offset(((9 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((9 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((2 as i32)) as u32) });
    ((*(cfg)).perf).xtra_prefill_lines = (if ((((*(prop_exists).wrapping_offset(((15 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((15 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((2 as i32)) as u32) });
    ((*(cfg)).perf).dest_scale_prefill_lines = (if ((((*(prop_exists).wrapping_offset(((10 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((10 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((3 as i32)) as u32) });
    ((*(cfg)).perf).macrotile_prefill_lines = (if ((((*(prop_exists).wrapping_offset(((11 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((11 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((4 as i32)) as u32) });
    ((*(cfg)).perf).yuv_nv12_prefill_lines = (if ((((*(prop_exists).wrapping_offset(((12 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((12 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((8 as i32)) as u32) });
    ((*(cfg)).perf).linear_prefill_lines = (if ((((*(prop_exists).wrapping_offset(((13 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((13 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((1 as i32)) as u32) });
    ((*(cfg)).perf).downscaling_prefill_lines = (if ((((*(prop_exists).wrapping_offset(((14 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((14 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((1 as i32)) as u32) });
    ((*(cfg)).perf).amortizable_threshold = (if ((((*(prop_exists).wrapping_offset(((18 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((18 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((25 as i32)) as u32) });
    ((*(cfg)).perf).num_ddr_channels = (if ((((*(prop_exists).wrapping_offset(((16 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((16 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((4 as i32)) as u32) });
    ((*(cfg)).perf).dram_efficiency = (if ((((*(prop_exists).wrapping_offset(((17 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((17 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((64 as i32)) as u32) });
    ((*(cfg)).perf).num_mnoc_ports = (if ((((*(prop_exists).wrapping_offset(((19 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((19 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((2 as i32)) as u32) });
    ((*(cfg)).perf).axi_bus_width = (if ((((*(prop_exists).wrapping_offset(((20 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((20 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (((32 as i32)) as u32) });
}

// source line 4962
unsafe extern "C" fn _sde_set_possible_cpu_mask(mut qos_mask: u64) -> i32 {
    let mut cpu: i32 = (0 as i32);
    let mut defective_cores_count: i32 = (0 as i32);
    let mut cpu_qos_mask: *mut cpumask = (((((((&raw mut (qos_mask))) as *mut u64)) as *mut core::ffi::c_void)) as *mut cpumask);
    let mut cpu_p_mask: u64 = (*((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64)).wrapping_offset(((0 as i32)) as isize));
    let mut cpu_defective_qos: u64 = ((qos_mask) & ((!(cpu_p_mask))));
    defective_cores_count = ((cpumask_weight((((((((((&raw mut (cpu_defective_qos))) as *mut u64)) as *mut core::ffi::c_void)) as *mut cpumask)) as *const cpumask))) as i32);
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*((((((((&raw const (cpu_all_bits))) as *const u64)) as *const core::ffi::c_void)) as *mut cpumask))).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if (((((((cpu_possible(((cpu) as u32))) as i32)) != 0) && ((!(cpumask_test_cpu(cpu, ((cpu_qos_mask) as *const cpumask))))))) && (((defective_cores_count) > ((0 as i32))))) {
                cpumask_set_cpu(((cpu) as u32), cpu_qos_mask);
                { let __old = defective_cores_count; let __nv = (__old).wrapping_sub(1); defective_cores_count = __nv; __old };
            } else {
                if (((((cpumask_test_cpu(cpu, ((cpu_qos_mask) as *const cpumask))) as i32)) != 0) && ((!(cpu_possible(((cpu) as u32)))))) {
                    cpumask_clear_cpu(cpu, cpu_qos_mask);
                }
            }
        }
    }
    qos_mask = (*((((&raw mut (*(cpu_qos_mask)).bits)) as *mut u64)).wrapping_offset(((0 as i32)) as isize));
    return ((qos_mask) as i32);
}

// source line 4988
unsafe extern "C" fn _sde_perf_parse_dt_cfg(mut np: *mut device_node, mut cfg: *mut sde_mdss_cfg, mut prop_count: *mut i32, mut prop_value: *mut sde_prop_value, mut prop_exists: *mut bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut qos_mask: u64 = (0 as u64);
    rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (sde_perf_prop))) as *mut sde_prop_type)).wrapping_offset(((5 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (str))) as *mut *const u8));
    ((*(cfg)).perf).core_ib_ff = (if (rc) != 0 { ((b"6.0\0".as_ptr()) as *const u8) } else { str });
    rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (sde_perf_prop))) as *mut sde_prop_type)).wrapping_offset(((6 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (str))) as *mut *const u8));
    ((*(cfg)).perf).core_clk_ff = (if (rc) != 0 { ((b"1.0\0".as_ptr()) as *const u8) } else { str });
    rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (sde_perf_prop))) as *mut sde_prop_type)).wrapping_offset(((7 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (str))) as *mut *const u8));
    ((*(cfg)).perf).comp_ratio_rt = (if (rc) != 0 { ((b"NV12/5/1/1.23 AB24/5/1/1.23 XB24/5/1/1.23\0".as_ptr()) as *const u8) } else { str });
    rc = of_property_read_string(((np) as *const device_node), ((((*((((&raw mut (sde_perf_prop))) as *mut sde_prop_type)).wrapping_offset(((8 as i32)) as isize))).prop_name) as *const u8), (((&raw mut (str))) as *mut *const u8));
    ((*(cfg)).perf).comp_ratio_nrt = (if (rc) != 0 { ((b"NV12/5/1/1.25 AB24/5/1/1.25 XB24/5/1/1.25\0".as_ptr()) as *const u8) } else { str });
    rc = (0 as i32);
    _sde_perf_parse_dt_cfg_populate(cfg, prop_count, prop_value, prop_exists);
    if (*(prop_exists).wrapping_offset(((21 as i32)) as isize)) {
        let mut prop_size: u32 = (((2 as i32)) as u32);
        let mut count: u32 = { let __a: u32 = (((*(prop_count).wrapping_offset(((21 as i32)) as isize))) as u32); let __b: u32 = prop_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        count = { let mut __UNIQUE_ID_x__719: u32 = count;
let mut __UNIQUE_ID_y__720: u32 = (((2 as i32)) as u32);
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < (count))) { break '__kf_loop_1; }
                ((*((((&raw mut ((*(cfg)).perf).cdp_cfg)) as *mut sde_perf_cdp_cfg)).wrapping_offset((j) as isize))).rd_enable = ((*((((&raw mut (*((prop_value).wrapping_offset(((21 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((((((j) as u32)).wrapping_mul(prop_size))) as isize))) != 0;
                ((*((((&raw mut ((*(cfg)).perf).cdp_cfg)) as *mut sde_perf_cdp_cfg)).wrapping_offset((j) as isize))).wr_enable = ((*((((&raw mut (*((prop_value).wrapping_offset(((21 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((((((((j) as u32)).wrapping_mul(prop_size))).wrapping_add((((1 as i32)) as u32)))) as isize))) != 0;
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cdp usage:%d rd:%d wr:%d\n\0".as_ptr()) as *const u8), j, ((((*((((&raw mut ((*(cfg)).perf).cdp_cfg)) as *mut sde_perf_cdp_cfg)).wrapping_offset((j) as isize))).rd_enable) as i32), ((((*((((&raw mut ((*(cfg)).perf).cdp_cfg)) as *mut sde_perf_cdp_cfg)).wrapping_offset((j) as isize))).wr_enable) as i32));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
        set_bit((0 as i64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *mut u64));
    }
    qos_mask = (((if ((((*(prop_exists).wrapping_offset(((22 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((22 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (0 as u32) })) as u64);
    ((*(cfg)).perf).cpu_mask = ((_sde_set_possible_cpu_mask(qos_mask)) as u64);
    qos_mask = (((if ((((*(prop_exists).wrapping_offset(((23 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((23 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { (0 as u32) })) as u64);
    ((*(cfg)).perf).cpu_mask_perf = ((_sde_set_possible_cpu_mask(qos_mask)) as u64);
    ((*(cfg)).perf).cpu_dma_latency = (if ((((*(prop_exists).wrapping_offset(((24 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((24 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { ((((1 as i32)).wrapping_neg()) as u32) });
    ((*(cfg)).perf).cpu_irq_latency = (if ((((*(prop_exists).wrapping_offset(((25 as i32)) as isize))) as i32)) != 0 { (*((((&raw mut (*((prop_value).wrapping_offset(((25 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) } else { ((((1 as i32)).wrapping_neg()) as u32) });
    return (0 as i32);
}

// source line 5060
unsafe extern "C" fn sde_perf_parse_dt(mut np: *mut device_node, mut cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 26] = core::mem::zeroed::<[i32; 26]>();
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 26] = core::mem::zeroed::<[bool; 26]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_freeprop: {
            prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
            if (!(!(cfg).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_perf_parse_dt\0".as_ptr()) as *const u8), (5067 as i32)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((19968 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((19968 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
            if (!(!(prop_value).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            rc = _sde_perf_parse_dt_validate(np, (((&raw mut (prop_count))) as *mut i32));
            if (rc) != 0 {
                break '__lbl_freeprop;
            }
            rc = _read_dt_entry(np, (((&raw mut (sde_perf_prop))) as *mut sde_prop_type), (((26 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
            if (rc) != 0 {
                break '__lbl_freeprop;
            }
            rc = _sde_perf_parse_dt_cfg(np, cfg, (((&raw mut (prop_count))) as *mut i32), prop_value, (((&raw mut (prop_exists))) as *mut bool));
        } // label: freeprop
        kvfree(((prop_value) as *const core::ffi::c_void));
    } // label: end
    return rc;
    0 as i32
}

// source line 5097
unsafe extern "C" fn sde_qos_parse_dt(mut np: *mut device_node, mut cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 4] = core::mem::zeroed::<[i32; 4]>();
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 4] = core::mem::zeroed::<[bool; 4]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_freeprop: {
            prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
            if (!(!(cfg).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_qos_parse_dt\0".as_ptr()) as *const u8), (5104 as i32)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((3072 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((3072 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
            if (!(!(prop_value).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            rc = _validate_dt_entry(np, (((&raw mut (sde_qos_prop))) as *mut sde_prop_type), (((4 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
            if (rc) != 0 {
                break '__lbl_freeprop;
            }
            rc = _read_dt_entry(np, (((&raw mut (sde_qos_prop))) as *mut sde_prop_type), (((4 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
            if (rc) != 0 {
                break '__lbl_freeprop;
            }
            rc = _sde_qos_parse_dt_cfg(cfg, (((&raw mut (prop_count))) as *mut i32), prop_value, (((&raw mut (prop_exists))) as *mut bool));
        } // label: freeprop
        kvfree(((prop_value) as *const core::ffi::c_void));
    } // label: end
    return rc;
    0 as i32
}

// source line 5134
unsafe extern "C" fn sde_parse_merge_3d_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 3] = core::mem::zeroed::<[i32; 3]>();
    let mut off_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 3] = core::mem::zeroed::<[bool; 3]>();
    let mut merge_3d: *mut sde_merge_3d_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_merge_3d_cfg);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((3 as i32)) as u64), (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((3 as i32)) as u64), (768u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        rc = _validate_dt_entry(np, (((&raw mut (merge_3d_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (off_count))) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(sde_cfg)).merge_3d_count = ((off_count) as u32);
        rc = _read_dt_entry(np, (((&raw mut (merge_3d_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            (*(sde_cfg)).merge_3d_count = (0 as u32);
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (off_count))) { break '__kf_loop_1; }
                merge_3d = ((((&raw mut (*(sde_cfg)).merge_3d)) as *mut sde_merge_3d_cfg)).wrapping_offset((i) as isize);
                (*(merge_3d)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(merge_3d)).id = (((((1 as i32)).wrapping_add(i))) as u32);
                snprintf((((&raw mut (*(merge_3d)).name)) as *mut u8), (((16 as i32)) as u64), ((b"merge_3d_%u\0".as_ptr()) as *const u8), (((*(merge_3d)).id).wrapping_sub((((1 as i32)) as u32))));
                (*(merge_3d)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 5176
unsafe extern "C" fn sde_qdss_parse_dt(mut np: *mut device_node, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prop_count: [i32; 3] = core::mem::zeroed::<[i32; 3]>();
    let mut i: i32 = 0 as i32;
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 3] = core::mem::zeroed::<[bool; 3]>();
    let mut off_count: u32 = 0 as u32;
    let mut qdss: *mut sde_qdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_qdss_cfg);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(sde_cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_qdss_parse_dt\0".as_ptr()) as *const u8), (5186 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((2304 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((2304 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        rc = _validate_dt_entry(np, (((&raw mut (qdss_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((((&raw mut (off_count))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            (*(sde_cfg)).qdss_count = (0 as u32);
            break '__lbl_end;
        }
        (*(sde_cfg)).qdss_count = off_count;
        rc = _read_dt_entry(np, (((&raw mut (qdss_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (off_count))) { break '__kf_loop_1; }
                qdss = ((((&raw mut (*(sde_cfg)).qdss)) as *mut sde_qdss_cfg)).wrapping_offset((i) as isize);
                (*(qdss)).base = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset((i) as isize));
                (*(qdss)).id = (((((0 as i32)).wrapping_add(i))) as u32);
                snprintf((((&raw mut (*(qdss)).name)) as *mut u8), (((16 as i32)) as u64), ((b"qdss_%u\0".as_ptr()) as *const u8), (*(qdss)).id);
                (*(qdss)).len = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            }
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 5223
unsafe extern "C" fn sde_hardware_format_caps(mut sde_cfg: *mut sde_mdss_cfg, mut hw_rev: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dma_list_size: u32 = 0 as u32;
    let mut vig_list_size: u32 = 0 as u32;
    let mut wb2_list_size: u32 = 0 as u32;
    let mut wb_rot_fmt_list_size: u32 = 0 as u32;
    let mut virt_vig_list_size: u32 = 0 as u32;
    let mut in_rot_list_size: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut in_rot_restricted_list_size: u32 = 0 as u32;
    let mut inline_fmt_tbl: *const sde_format_extended = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
    let mut inline_restricted_fmt_tbl: *const sde_format_extended = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        '__lbl_free_dma: {
            '__lbl_free_vig: {
                '__lbl_free_virt: {
                    '__lbl_free_wb: {
                        '__lbl_free_wb_rot: {
                            '__lbl_free_in_rot: {
                                '__lbl_free_in_rot_res: {
                                    rc = (0 as i32);
                                    in_rot_list_size = (0 as u32);
                                    index = (0 as u32);
                                    in_rot_restricted_list_size = (0 as u32);
                                    inline_fmt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
                                    inline_restricted_fmt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
                                    dma_list_size = (((42 as u64)) as u32);
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = dma_list_size; let __nv = __old.wrapping_add((((6 as u64)) as u32)); dma_list_size = __nv; __nv };
                                    }
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = dma_list_size; let __nv = __old.wrapping_add((((3 as u64)) as u32)); dma_list_size = __nv; __nv };
                                    }
                                    (*(sde_cfg)).dma_formats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((dma_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((dma_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_format_extended);
                                    if (!(!((*(sde_cfg)).dma_formats).is_null())) {
                                        rc = ((12 as i32)).wrapping_neg();
                                        break '__lbl_out;
                                    }
                                    index = sde_copy_formats((*(sde_cfg)).dma_formats, dma_list_size, (0 as u32), (((&raw const (plane_formats))) as *const sde_format_extended), (((42 as u64)) as u32));
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = index; let __nv = __old.wrapping_add(sde_copy_formats((*(sde_cfg)).dma_formats, dma_list_size, index, (((&raw const (fp16_formats))) as *const sde_format_extended), (((6 as u64)) as u32))); index = __nv; __nv };
                                    }
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = index; let __nv = __old.wrapping_add(sde_copy_formats((*(sde_cfg)).dma_formats, dma_list_size, index, (((&raw const (rgb_lossy_formats))) as *const sde_format_extended), (((3 as u64)) as u32))); index = __nv; __nv };
                                    }
                                    vig_list_size = (((53 as u64)) as u32);
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = vig_list_size; let __nv = __old.wrapping_add((((1 as u64)) as u32)); vig_list_size = __nv; __nv };
                                    }
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = vig_list_size; let __nv = __old.wrapping_add((((6 as u64)) as u32)); vig_list_size = __nv; __nv };
                                    }
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = vig_list_size; let __nv = __old.wrapping_add((((3 as u64)) as u32)); vig_list_size = __nv; __nv };
                                    }
                                    (*(sde_cfg)).vig_formats = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((vig_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((vig_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_format_extended);
                                    if (!(!((*(sde_cfg)).vig_formats).is_null())) {
                                        rc = ((12 as i32)).wrapping_neg();
                                        break '__lbl_free_dma;
                                    }
                                    index = sde_copy_formats((*(sde_cfg)).vig_formats, vig_list_size, (0 as u32), (((&raw const (plane_formats_vig))) as *const sde_format_extended), (((53 as u64)) as u32));
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = index; let __nv = __old.wrapping_add(sde_copy_formats((*(sde_cfg)).vig_formats, vig_list_size, index, (((&raw const (p010_ubwc_formats))) as *const sde_format_extended), (((1 as u64)) as u32))); index = __nv; __nv };
                                    }
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = index; let __nv = __old.wrapping_add(sde_copy_formats((*(sde_cfg)).vig_formats, vig_list_size, index, (((&raw const (fp16_formats))) as *const sde_format_extended), (((6 as u64)) as u32))); index = __nv; __nv };
                                    }
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = index; let __nv = __old.wrapping_add(sde_copy_formats((*(sde_cfg)).vig_formats, vig_list_size, index, (((&raw const (rgb_lossy_formats))) as *const sde_format_extended), (((3 as u64)) as u32))); index = __nv; __nv };
                                    }
                                    virt_vig_list_size = (((42 as u64)) as u32);
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = virt_vig_list_size; let __nv = __old.wrapping_add((((6 as u64)) as u32)); virt_vig_list_size = __nv; __nv };
                                    }
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = virt_vig_list_size; let __nv = __old.wrapping_add((((3 as u64)) as u32)); virt_vig_list_size = __nv; __nv };
                                    }
                                    (*(sde_cfg)).virt_vig_formats = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kvmalloc_array_node_noprof(((virt_vig_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kvmalloc_array_node_noprof(((virt_vig_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut sde_format_extended);
                                    if (!(!((*(sde_cfg)).virt_vig_formats).is_null())) {
                                        rc = ((12 as i32)).wrapping_neg();
                                        break '__lbl_free_vig;
                                    }
                                    index = sde_copy_formats((*(sde_cfg)).virt_vig_formats, virt_vig_list_size, (0 as u32), (((&raw const (plane_formats))) as *const sde_format_extended), (((42 as u64)) as u32));
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = index; let __nv = __old.wrapping_add(sde_copy_formats((*(sde_cfg)).virt_vig_formats, virt_vig_list_size, index, (((&raw const (fp16_formats))) as *const sde_format_extended), (((6 as u64)) as u32))); index = __nv; __nv };
                                    }
                                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((46 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                                        { let __old = index; let __nv = __old.wrapping_add(sde_copy_formats((*(sde_cfg)).virt_vig_formats, virt_vig_list_size, index, (((&raw const (rgb_lossy_formats))) as *const sde_format_extended), (((3 as u64)) as u32))); index = __nv; __nv };
                                    }
                                    wb2_list_size = (((50 as u64)) as u32);
                                    (*(sde_cfg)).wb_formats = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof(((wb2_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof(((wb2_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut sde_format_extended);
                                    if (!(!((*(sde_cfg)).wb_formats).is_null())) {
                                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate wb format list\n\0".as_ptr()) as *const u8), ((b"sde_hardware_format_caps\0".as_ptr()) as *const u8), (5316 as i32)) };
                                        rc = ((12 as i32)).wrapping_neg();
                                        break '__lbl_free_virt;
                                    }
                                    index = sde_copy_formats((*(sde_cfg)).wb_formats, wb2_list_size, (0 as u32), (((&raw const (wb2_formats))) as *const sde_format_extended), (((50 as u64)) as u32));
                                    wb_rot_fmt_list_size = (((5 as u64)) as u32);
                                    (*(sde_cfg)).wb_rot_formats = (({ { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kvmalloc_array_node_noprof(((wb_rot_fmt_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kvmalloc_array_node_noprof(((wb_rot_fmt_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } }) as *mut sde_format_extended);
                                    if (!(!((*(sde_cfg)).wb_rot_formats).is_null())) {
                                        rc = ((12 as i32)).wrapping_neg();
                                        break '__lbl_free_wb;
                                    }
                                    index = sde_copy_formats((*(sde_cfg)).wb_rot_formats, wb_rot_fmt_list_size, (0 as u32), (((&raw const (wb_rot_formats))) as *const sde_format_extended), (((5 as u64)) as u32));
                                    if (((*(sde_cfg)).true_inline_rot_rev) == ((((256 as i32)) as u32))) {
                                        inline_fmt_tbl = (((&raw const (true_inline_rot_v1_fmts))) as *const sde_format_extended);
                                        in_rot_list_size = (((3 as u64)) as u32);
                                    } else {
                                        if (((*(sde_cfg)).true_inline_rot_rev) == ((((512 as i32)) as u32))) {
                                            inline_fmt_tbl = (((&raw const (true_inline_rot_v2_fmts))) as *const sde_format_extended);
                                            in_rot_list_size = (((6 as u64)) as u32);
                                        } else {
                                            if (((*(sde_cfg)).true_inline_rot_rev) == ((((513 as i32)) as u32))) {
                                                inline_fmt_tbl = (((&raw const (true_inline_rot_v201_fmts))) as *const sde_format_extended);
                                                in_rot_list_size = (((7 as u64)) as u32);
                                                inline_restricted_fmt_tbl = (((&raw const (true_inline_rot_v201_restricted_fmts))) as *const sde_format_extended);
                                                in_rot_restricted_list_size = (((5 as u64)) as u32);
                                            } else {
                                                if (((*(sde_cfg)).true_inline_rot_rev) == ((((514 as i32)) as u32))) {
                                                    inline_fmt_tbl = (((&raw const (true_inline_rot_v202_fmts))) as *const sde_format_extended);
                                                    in_rot_list_size = (((9 as u64)) as u32);
                                                    inline_restricted_fmt_tbl = (((&raw const (true_inline_rot_v202_restricted_fmts))) as *const sde_format_extended);
                                                    in_rot_restricted_list_size = (((7 as u64)) as u32);
                                                }
                                            }
                                        }
                                    }
                                    if (in_rot_list_size) != 0 {
                                        (*(sde_cfg)).inline_rot_formats = (({ { let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__9 = _kvmalloc_array_node_noprof(((in_rot_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__9 = _kvmalloc_array_node_noprof(((in_rot_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__9 } }) as *mut sde_format_extended);
                                        if (!(!((*(sde_cfg)).inline_rot_formats).is_null())) {
                                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to alloc inline rot format list\n\0".as_ptr()) as *const u8), ((b"sde_hardware_format_caps\0".as_ptr()) as *const u8), (5359 as i32)) };
                                            rc = ((12 as i32)).wrapping_neg();
                                            break '__lbl_free_wb_rot;
                                        }
                                        index = sde_copy_formats((*(sde_cfg)).inline_rot_formats, in_rot_list_size, (0 as u32), inline_fmt_tbl, in_rot_list_size);
                                    }
                                    if (in_rot_restricted_list_size) != 0 {
                                        (*(sde_cfg)).inline_rot_restricted_formats = (({ { let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__11 = _kvmalloc_array_node_noprof(((in_rot_restricted_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__11 = _kvmalloc_array_node_noprof(((in_rot_restricted_list_size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__11 } }) as *mut sde_format_extended);
                                        if (!(!((*(sde_cfg)).inline_rot_restricted_formats).is_null())) {
                                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to alloc inline rot restricted format list\n\0".as_ptr()) as *const u8), ((b"sde_hardware_format_caps\0".as_ptr()) as *const u8), (5372 as i32)) };
                                            rc = ((12 as i32)).wrapping_neg();
                                            break '__lbl_free_in_rot;
                                        }
                                        index = sde_copy_formats((*(sde_cfg)).inline_rot_restricted_formats, in_rot_restricted_list_size, (0 as u32), inline_restricted_fmt_tbl, in_rot_restricted_list_size);
                                    }
                                    if is_cac_supported(sde_cfg) {
                                        (*(sde_cfg)).cac_formats = (({ { let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__13 = _kmalloc_array_noprof((3 as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__13 = _kmalloc_array_noprof((3 as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__13 } }) as *mut sde_format_extended);
                                        if (!(!((*(sde_cfg)).cac_formats).is_null())) {
                                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to alloc cac format list\n\0".as_ptr()) as *const u8), ((b"sde_hardware_format_caps\0".as_ptr()) as *const u8), (5386 as i32)) };
                                            rc = ((12 as i32)).wrapping_neg();
                                            break '__lbl_free_in_rot_res;
                                        }
                                        index = sde_copy_formats((*(sde_cfg)).cac_formats, (((3 as u64)) as u32), (0 as u32), (((&raw const (cac_formats))) as *const sde_format_extended), (((3 as u64)) as u32));
                                    }
                                    return (0 as i32);
                                } // label: free_in_rot_res
                                kvfree((((*(sde_cfg)).inline_rot_restricted_formats) as *const core::ffi::c_void));
                            } // label: free_in_rot
                            kvfree((((*(sde_cfg)).inline_rot_formats) as *const core::ffi::c_void));
                        } // label: free_wb_rot
                        kvfree((((*(sde_cfg)).wb_rot_formats) as *const core::ffi::c_void));
                    } // label: free_wb
                    kvfree((((*(sde_cfg)).wb_formats) as *const core::ffi::c_void));
                } // label: free_virt
                kvfree((((*(sde_cfg)).virt_vig_formats) as *const core::ffi::c_void));
            } // label: free_vig
            kvfree((((*(sde_cfg)).vig_formats) as *const core::ffi::c_void));
        } // label: free_dma
        kvfree((((*(sde_cfg)).dma_formats) as *const core::ffi::c_void));
    } // label: out
    return rc;
    0 as i32
}

// source line 5415
unsafe extern "C" fn _sde_hw_setup_uidle(mut uidle_cfg: *mut sde_uidle_cfg) {
    if (!(((*(uidle_cfg)).uidle_rev) != 0)) {
        return;
    }
    (*(uidle_cfg)).fal10_exit_cnt = (((128 as i32)) as u32);
    (*(uidle_cfg)).fal10_exit_danger = (((4 as i32)) as u32);
    (*(uidle_cfg)).fal10_danger = (((6 as i32)) as u32);
    (*(uidle_cfg)).fal10_target_idle_time = (((50 as i32)) as u32);
    (*(uidle_cfg)).fal1_target_idle_time = (((40 as i32)) as u32);
    (*(uidle_cfg)).max_dwnscale = (((1500 as i32)) as u32);
    (*(uidle_cfg)).debugfs_ctrl = ((1 as i32)) != 0;
    (*(uidle_cfg)).fal1_max_threshold = (((15 as i32)) as u32);
    if (((*(uidle_cfg)).uidle_rev) == ((((256 as i32)) as u32))) {
        (*(uidle_cfg)).fal10_threshold = (((12 as i32)) as u32);
        (*(uidle_cfg)).max_fps = (((60 as i32)) as u32);
    } else {
        if (((*(uidle_cfg)).uidle_rev) == ((((257 as i32)) as u32))) {
            set_bit((((1 as i32)) as i64), (((((&raw mut (*(uidle_cfg)).features)) as *mut u64)) as *mut u64));
            (*(uidle_cfg)).fal10_threshold = (((13 as i32)) as u32);
            (*(uidle_cfg)).max_fps = (((90 as i32)) as u32);
        } else {
            if (((*(uidle_cfg)).uidle_rev) == ((((258 as i32)) as u32))) {
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(uidle_cfg)).features)) as *mut u64)) as *mut u64));
                (*(uidle_cfg)).fal10_threshold = (((13 as i32)) as u32);
                (*(uidle_cfg)).max_fps = (((90 as i32)) as u32);
                (*(uidle_cfg)).max_fal1_fps = (((240 as i32)) as u32);
                (*(uidle_cfg)).fal1_max_threshold = (((255 as i32)) as u32);
            } else {
                if (((*(uidle_cfg)).uidle_rev) == ((((259 as i32)) as u32))) {
                    set_bit((((1 as i32)) as i64), (((((&raw mut (*(uidle_cfg)).features)) as *mut u64)) as *mut u64));
                    (*(uidle_cfg)).max_fps = (((240 as i32)) as u32);
                    (*(uidle_cfg)).max_fal1_fps = (((240 as i32)) as u32);
                    (*(uidle_cfg)).fal1_max_threshold = (((255 as i32)) as u32);
                    (*(uidle_cfg)).fal10_threshold = (((12 as i32)) as u32);
                } else {
                    if (((*(uidle_cfg)).uidle_rev) == ((((260 as i32)) as u32))) {
                        set_bit((((1 as i32)) as i64), (((((&raw mut (*(uidle_cfg)).features)) as *mut u64)) as *mut u64));
                        (*(uidle_cfg)).max_fps = (((240 as i32)) as u32);
                        (*(uidle_cfg)).max_fal1_fps = (((240 as i32)) as u32);
                        (*(uidle_cfg)).fal1_max_threshold = (((255 as i32)) as u32);
                        (*(uidle_cfg)).fal10_threshold = (((12 as i32)) as u32);
                        set_bit((((2 as i32)) as i64), (((((&raw mut (*(uidle_cfg)).features)) as *mut u64)) as *mut u64));
                    }
                }
            }
        }
    }
}

// source line 5464
unsafe extern "C" fn _sde_hardware_pre_caps(mut sde_cfg: *mut sde_mdss_cfg, mut hw_rev: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (!(!(sde_cfg).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    set_bit((((12 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
    set_bit((((25 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
    set_bit((((31 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
    set_bit((((32 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
    set_bit((((33 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
    set_bit((((18 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
    (*(sde_cfg)).mdss_hw_block_size = (((92 as i32)) as u32);
    (*(sde_cfg)).ppb_buf_max_lines = (((4 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((!((0 as i32)))) as u32);
            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((!((0 as i32)))) as u32);
        }
    }
    if ((((hw_rev) >> (((16 as i32)) as u32))) == ((4103 as u32))) {
        ((*(sde_cfg)).perf).min_prefill_lines = (((21 as i32)) as u32);
        set_bit((((11 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
        clear_bit((((12 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
        clear_bit((((18 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
        clear_bit((((25 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
        clear_bit((((31 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
        clear_bit((((32 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
        clear_bit((((33 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
    } else {
        if ((((hw_rev) >> (((16 as i32)) as u32))) == ((12288 as u32))) {
            set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
            ((*(sde_cfg)).perf).min_prefill_lines = (((25 as i32)) as u32);
            (*(sde_cfg)).vbif_qos_nlvl = (((4 as i32)) as u32);
            (*(sde_cfg)).ts_prefill_rev = (((1 as i32)) as u32);
            set_bit((((11 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
            clear_bit((((12 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
            clear_bit((((25 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
            clear_bit((((31 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
            clear_bit((((32 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
            clear_bit((((33 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
        } else {
            if ((((hw_rev) >> (((16 as i32)) as u32))) == ((16384 as u32))) {
                set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                (*(sde_cfg)).sui_block_xin_mask = (((16241 as i32)) as u32);
                set_bit((((11 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                clear_bit((((25 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                clear_bit((((32 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                clear_bit((((33 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
            } else {
                if ((((hw_rev) >> (((16 as i32)) as u32))) == ((16385 as u32))) {
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                    ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                    (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                    (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                    set_bit((((11 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                    set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                    clear_bit((((25 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                    clear_bit((((31 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                    clear_bit((((32 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                    clear_bit((((33 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                } else {
                    if ((((hw_rev) >> (((16 as i32)) as u32))) == ((20480 as u32))) {
                        set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                        set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                        set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                        set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                        set_bit((((8 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                        set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                        ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                        (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                        (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                        (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                        (*(sde_cfg)).sui_block_xin_mask = (((16241 as i32)) as u32);
                        set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                        set_bit((((11 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                        set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                    } else {
                        if ((((hw_rev) >> (((16 as i32)) as u32))) == ((20481 as u32))) {
                            set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                            ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                            (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                            (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                            (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                            set_bit((((11 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                            set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                            clear_bit((((31 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                            clear_bit((((32 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                            clear_bit((((33 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                        } else {
                            if ((((hw_rev) >> (((16 as i32)) as u32))) == ((20483 as u32))) {
                                set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                                (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                set_bit((((11 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                (*(sde_cfg)).sui_block_xin_mask = (((12001 as i32)) as u32);
                                set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                            } else {
                                if ((((hw_rev) >> (((16 as i32)) as u32))) == ((20482 as u32))) {
                                    set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                    set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                    ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                                    (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                    (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                    clear_bit((((18 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                    (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                    (*(sde_cfg)).sui_block_xin_mask = (((3697 as i32)) as u32);
                                    set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                    set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                } else {
                                    if ((((hw_rev) >> (((16 as i32)) as u32))) == ((24576 as u32))) {
                                        set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                        set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                        set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                        ((*(sde_cfg)).perf).min_prefill_lines = (((35 as i32)) as u32);
                                        (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                        (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                        (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                        (*(sde_cfg)).sui_block_xin_mask = (((16241 as i32)) as u32);
                                        set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                        set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                        set_bit((((8 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                        set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                        (*(sde_cfg)).true_inline_rot_rev = (((256 as i32)) as u32);
                                        ((*(sde_cfg)).uidle_cfg).uidle_rev = (((256 as i32)) as u32);
                                        set_bit((((27 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                    } else {
                                        if ((((hw_rev) >> (((16 as i32)) as u32))) == ((24577 as u32))) {
                                            set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                            set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                            set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                            ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                            (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                            (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                            (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                            (*(sde_cfg)).sui_block_xin_mask = (((3697 as i32)) as u32);
                                            set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                            set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                            set_bit((((8 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                            set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                            (*(sde_cfg)).true_inline_rot_rev = (((256 as i32)) as u32);
                                            set_bit((((27 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                        } else {
                                            if ((((hw_rev) >> (((16 as i32)) as u32))) == ((20484 as u32))) {
                                                set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                                                (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                (*(sde_cfg)).sui_block_xin_mask = (((3169 as i32)) as u32);
                                                clear_bit((((18 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                            } else {
                                                if ((((hw_rev) >> (((16 as i32)) as u32))) == ((24579 as u32))) {
                                                    set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                    ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                                                    (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                    (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                    (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                    (*(sde_cfg)).sui_block_xin_mask = (((3073 as i32)) as u32);
                                                    clear_bit((((18 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                    set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                } else {
                                                    if ((((hw_rev) >> (((16 as i32)) as u32))) == ((24580 as u32))) {
                                                        set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                        set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                        ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                        (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                        (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                        (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                        (*(sde_cfg)).sui_block_xin_mask = (((609 as i32)) as u32);
                                                        set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                        set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                    } else {
                                                        if ((((hw_rev) >> (((16 as i32)) as u32))) == ((24581 as u32))) {
                                                            set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                            ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                                                            (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                            (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                            (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                            (*(sde_cfg)).sui_block_xin_mask = (((1 as i32)) as u32);
                                                            clear_bit((((18 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                        } else {
                                                            if ((((hw_rev) >> (((16 as i32)) as u32))) == ((24584 as u32))) {
                                                                set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                                                                (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                (*(sde_cfg)).sui_block_xin_mask = (((1 as i32)) as u32);
                                                                set_bit((((35 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                            } else {
                                                                if ((((hw_rev) >> (((16 as i32)) as u32))) == ((28672 as u32))) {
                                                                    set_bit((((22 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                                                                    (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
                                                                    (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                                                                    (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
                                                                    set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                    (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                    (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                    (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                    (*(sde_cfg)).sui_block_xin_mask = (((16241 as i32)) as u32);
                                                                    set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                    set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    (*(sde_cfg)).true_inline_rot_rev = (((512 as i32)) as u32);
                                                                    ((*(sde_cfg)).uidle_cfg).uidle_rev = (((257 as i32)) as u32);
                                                                    set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    (*(sde_cfg)).mdss_hw_block_size = (((344 as i32)) as u32);
                                                                    set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    set_bit((0 as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                } else {
                                                                    if ((((hw_rev) >> (((16 as i32)) as u32))) == ((24582 as u32))) {
                                                                        set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                        ((*(sde_cfg)).perf).min_prefill_lines = (((24 as i32)) as u32);
                                                                        (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                        (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                        (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                        (*(sde_cfg)).sui_block_xin_mask = (((3073 as i32)) as u32);
                                                                        clear_bit((((18 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                        set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                        (*(sde_cfg)).mdss_hw_block_size = (((344 as i32)) as u32);
                                                                        set_bit((((30 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                    } else {
                                                                        if ((((hw_rev) >> (((16 as i32)) as u32))) == ((24583 as u32))) {
                                                                            set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            ((*(sde_cfg)).perf).min_prefill_lines = (((35 as i32)) as u32);
                                                                            (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                            (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                            (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                            (*(sde_cfg)).sui_block_xin_mask = (((3697 as i32)) as u32);
                                                                            set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            set_bit((((8 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                            set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            (*(sde_cfg)).true_inline_rot_rev = (((256 as i32)) as u32);
                                                                            set_bit((((27 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            (*(sde_cfg)).mdss_hw_block_size = (((344 as i32)) as u32);
                                                                            set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            set_bit((0 as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                        } else {
                                                                            if ((((((hw_rev) >> (((16 as i32)) as u32))) == ((32769 as u32)))) || (((((hw_rev) >> (((16 as i32)) as u32))) == ((32773 as u32))))) {
                                                                                (*(sde_cfg)).allowed_dsc_reservation_switch = (((1 as i32)) as u32);
                                                                                set_bit((((6 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((5 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((4 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((28 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                (*(sde_cfg)).true_inline_rot_rev = (((513 as i32)) as u32);
                                                                                ((*(sde_cfg)).uidle_cfg).uidle_rev = (((258 as i32)) as u32);
                                                                                set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                (*(sde_cfg)).mdss_hw_block_size = (((344 as i32)) as u32);
                                                                                set_bit((0 as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                                set_bit((((24 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((17 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((10 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((22 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                                                                                (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
                                                                                (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                                                                                (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
                                                                                set_bit((((37 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((23 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((21 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                            } else {
                                                                                if ((((hw_rev) >> (((16 as i32)) as u32))) == ((28674 as u32))) {
                                                                                    set_bit((((3 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                    set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                    ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                    (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                    (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                    (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                    (*(sde_cfg)).sui_block_xin_mask = (((609 as i32)) as u32);
                                                                                    set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                    set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                    set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                    set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                    (*(sde_cfg)).true_inline_rot_rev = (((512 as i32)) as u32);
                                                                                    set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                    set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                    (*(sde_cfg)).mdss_hw_block_size = (((344 as i32)) as u32);
                                                                                    set_bit((((30 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                } else {
                                                                                    if ((((hw_rev) >> (((16 as i32)) as u32))) == ((32770 as u32))) {
                                                                                        (*(sde_cfg)).allowed_dsc_reservation_switch = (((1 as i32)) as u32);
                                                                                        set_bit((((6 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((5 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((4 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                        (*(sde_cfg)).has_reduced_ob_max = ((1 as i32)) != 0;
                                                                                        (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                        (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                        (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                        set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((28 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        (*(sde_cfg)).true_inline_rot_rev = (((513 as i32)) as u32);
                                                                                        set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        (*(sde_cfg)).mdss_hw_block_size = (((344 as i32)) as u32);
                                                                                        set_bit((0 as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((24 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((17 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((10 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((23 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((21 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((37 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        set_bit((((22 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                        (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                                                                                        (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
                                                                                    } else {
                                                                                        if ((((hw_rev) >> (((16 as i32)) as u32))) == ((36864 as u32))) {
                                                                                            set_bit((((6 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((5 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((4 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((28 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((24 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((17 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((10 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((22 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((37 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((23 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((21 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((38 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((39 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            set_bit((0 as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((1 as i32)) as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                                            set_bit((((40 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                            (*(sde_cfg)).allowed_dsc_reservation_switch = (((1 as i32)) as u32);
                                                                                            (*(sde_cfg)).autorefresh_disable_seq = (((1 as i32)) as u32);
                                                                                            ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                            (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                            (*(sde_cfg)).qos_target_time_ns = (((11160 as i32)) as u32);
                                                                                            (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                            (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                            (*(sde_cfg)).true_inline_rot_rev = (((513 as i32)) as u32);
                                                                                            ((*(sde_cfg)).uidle_cfg).uidle_rev = (((259 as i32)) as u32);
                                                                                            (*(sde_cfg)).sid_rev = (((512 as i32)) as u32);
                                                                                            (*(sde_cfg)).mdss_hw_block_size = (((344 as i32)) as u32);
                                                                                            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                                                                                            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
                                                                                            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                                                                                            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
                                                                                            (*(sde_cfg)).has_line_insertion = ((1 as i32)) != 0;
                                                                                        } else {
                                                                                            if ((((hw_rev) >> (((16 as i32)) as u32))) == ((40960 as u32))) {
                                                                                                set_bit((((6 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((7 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((5 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((4 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((28 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((24 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((17 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((10 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((22 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((37 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((23 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((21 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((38 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((39 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((40 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((41 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((8 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                set_bit((((35 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                (*(sde_cfg)).allowed_dsc_reservation_switch = (((1 as i32)) as u32);
                                                                                                (*(sde_cfg)).autorefresh_disable_seq = (((1 as i32)) as u32);
                                                                                                (*(sde_cfg)).ppb_sz_program = (((1 as i32)) as u32);
                                                                                                ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                                (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                                (*(sde_cfg)).qos_target_time_ns = (((11160 as i32)) as u32);
                                                                                                (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                                (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                                (*(sde_cfg)).true_inline_rot_rev = (((513 as i32)) as u32);
                                                                                                ((*(sde_cfg)).uidle_cfg).uidle_rev = (((260 as i32)) as u32);
                                                                                                (*(sde_cfg)).sid_rev = (((512 as i32)) as u32);
                                                                                                (*(sde_cfg)).mdss_hw_block_size = (((344 as i32)) as u32);
                                                                                                (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as u64)) as u32);
                                                                                                (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((10 as u64)) as u32);
                                                                                                (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as u64)) as u32);
                                                                                                (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((10 as u64)) as u32);
                                                                                                (*(sde_cfg)).has_line_insertion = ((1 as i32)) != 0;
                                                                                            } else {
                                                                                                if ((((hw_rev) >> (((16 as i32)) as u32))) == ((49152 as u32))) {
                                                                                                    set_bit((((6 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((7 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((5 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((4 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((28 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((24 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((17 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((46 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((10 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((22 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((37 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((23 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((21 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((38 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((39 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((0 as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((40 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((41 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((8 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((35 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((45 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    set_bit((((47 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                    (*(sde_cfg)).allowed_dsc_reservation_switch = (((1 as i32)) as u32);
                                                                                                    (*(sde_cfg)).autorefresh_disable_seq = (((1 as i32)) as u32);
                                                                                                    (*(sde_cfg)).ppb_sz_program = (((2 as i32)) as u32);
                                                                                                    ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                                    (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                                    (*(sde_cfg)).qos_target_time_ns = (((11160 as i32)) as u32);
                                                                                                    (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                                    (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                                    (*(sde_cfg)).true_inline_rot_rev = (((514 as i32)) as u32);
                                                                                                    ((*(sde_cfg)).uidle_cfg).uidle_rev = (((260 as i32)) as u32);
                                                                                                    (*(sde_cfg)).sid_rev = (((512 as i32)) as u32);
                                                                                                    (*(sde_cfg)).mdss_hw_block_size = (((348 as i32)) as u32);
                                                                                                    (*(sde_cfg)).max_bw_upvote_threshold_ns = (((600000 as i32)) as u32);
                                                                                                    (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as u64)) as u32);
                                                                                                    (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((10 as u64)) as u32);
                                                                                                    (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as u64)) as u32);
                                                                                                    (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((10 as u64)) as u32);
                                                                                                    (*(sde_cfg)).has_line_insertion = ((1 as i32)) != 0;
                                                                                                    (*(sde_cfg)).osc_clk_rate = (((38400000 as i32)) as u64);
                                                                                                } else {
                                                                                                    if ((((hw_rev) >> (((16 as i32)) as u32))) == ((49155 as u32))) {
                                                                                                        set_bit((((6 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((7 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((5 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((4 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((28 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((24 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((17 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((46 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((10 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((22 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((37 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((23 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((21 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((38 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((39 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((0 as i64), (((((&raw mut (*(sde_cfg)).sde_sys_cache_type_map)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((40 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((41 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((8 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((35 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((45 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        set_bit((((47 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                        (*(sde_cfg)).allowed_dsc_reservation_switch = (((1 as i32)) as u32);
                                                                                                        (*(sde_cfg)).autorefresh_disable_seq = (((1 as i32)) as u32);
                                                                                                        (*(sde_cfg)).ppb_sz_program = (((2 as i32)) as u32);
                                                                                                        ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                                        (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                                        (*(sde_cfg)).qos_target_time_ns = (((11160 as i32)) as u32);
                                                                                                        (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                                        (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                                        (*(sde_cfg)).true_inline_rot_rev = (((513 as i32)) as u32);
                                                                                                        ((*(sde_cfg)).uidle_cfg).uidle_rev = (((260 as i32)) as u32);
                                                                                                        (*(sde_cfg)).sid_rev = (((512 as i32)) as u32);
                                                                                                        (*(sde_cfg)).mdss_hw_block_size = (((348 as i32)) as u32);
                                                                                                        (*(sde_cfg)).max_bw_upvote_threshold_ns = (((600000 as i32)) as u32);
                                                                                                        (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as u64)) as u32);
                                                                                                        (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((2 as u64)) as u32);
                                                                                                        (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as u64)) as u32);
                                                                                                        (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((2 as u64)) as u32);
                                                                                                        (*(sde_cfg)).has_line_insertion = ((1 as i32)) != 0;
                                                                                                        (*(sde_cfg)).osc_clk_rate = (((38400000 as i32)) as u64);
                                                                                                        ((*(sde_cfg)).uidle_cfg).fal10_override = ((1 as i32)) != 0;
                                                                                                    } else {
                                                                                                        if ((((hw_rev) >> (((16 as i32)) as u32))) == ((49156 as u32))) {
                                                                                                            set_bit((((6 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((5 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((4 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((20 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((19 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((28 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((9 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((24 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((17 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((10 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((22 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((37 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((23 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((21 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((38 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((34 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((39 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((8 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((35 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((45 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            set_bit((((47 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                            (*(sde_cfg)).allowed_dsc_reservation_switch = (((1 as i32)) as u32);
                                                                                                            (*(sde_cfg)).autorefresh_disable_seq = (((1 as i32)) as u32);
                                                                                                            (*(sde_cfg)).ppb_sz_program = (((2 as i32)) as u32);
                                                                                                            ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                                            (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                                            (*(sde_cfg)).qos_target_time_ns = (((11160 as i32)) as u32);
                                                                                                            (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                                            (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                                            (*(sde_cfg)).true_inline_rot_rev = (((513 as i32)) as u32);
                                                                                                            ((*(sde_cfg)).uidle_cfg).uidle_rev = (((260 as i32)) as u32);
                                                                                                            ((*(sde_cfg)).uidle_cfg).fal10_override = ((1 as i32)) != 0;
                                                                                                            (*(sde_cfg)).sid_rev = (((512 as i32)) as u32);
                                                                                                            (*(sde_cfg)).mdss_hw_block_size = (((348 as i32)) as u32);
                                                                                                            (*(sde_cfg)).max_bw_upvote_threshold_ns = (((600000 as i32)) as u32);
                                                                                                            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as u64)) as u32);
                                                                                                            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((10 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((2 as u64)) as u32);
                                                                                                            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as u64)) as u32);
                                                                                                            (*((((((((&raw mut (*(sde_cfg)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((12 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((2 as u64)) as u32);
                                                                                                            (*(sde_cfg)).has_line_insertion = ((1 as i32)) != 0;
                                                                                                            (*(sde_cfg)).osc_clk_rate = (((38400000 as i32)) as u64);
                                                                                                        } else {
                                                                                                            if ((((hw_rev) >> (((16 as i32)) as u32))) == ((45056 as u32))) {
                                                                                                                set_bit((((2 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((10 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((28 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((16 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((26 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((29 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((24 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((17 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((10 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((37 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((23 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((38 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((39 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((48 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((13 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((46 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
                                                                                                                set_bit((((14 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
                                                                                                                (*(sde_cfg)).allowed_dsc_reservation_switch = (((1 as i32)) as u32);
                                                                                                                (*(sde_cfg)).ppb_sz_program = (((2 as i32)) as u32);
                                                                                                                ((*(sde_cfg)).perf).min_prefill_lines = (((40 as i32)) as u32);
                                                                                                                (*(sde_cfg)).vbif_qos_nlvl = (((8 as i32)) as u32);
                                                                                                                (*(sde_cfg)).qos_target_time_ns = (((13640 as i32)) as u32);
                                                                                                                (*(sde_cfg)).ts_prefill_rev = (((2 as i32)) as u32);
                                                                                                                (*(sde_cfg)).ctl_rev = (((256 as i32)) as u32);
                                                                                                                (*(sde_cfg)).true_inline_rot_rev = (((513 as i32)) as u32);
                                                                                                                (*(sde_cfg)).mdss_hw_block_size = (((348 as i32)) as u32);
                                                                                                                (*(sde_cfg)).cac_version = (((41 as i32)) as u32);
                                                                                                            } else {
                                                                                                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported chipset id:%X\n\0".as_ptr()) as *const u8), ((b"_sde_hardware_pre_caps\0".as_ptr()) as *const u8), (6068 as i32), hw_rev) };
                                                                                                                ((*(sde_cfg)).perf).min_prefill_lines = (((65535 as i32)) as u32);
                                                                                                                rc = ((19 as i32)).wrapping_neg();
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (!((rc) != 0)) {
        rc = sde_hardware_format_caps(sde_cfg, hw_rev);
    }
    _sde_hw_setup_uidle((((&raw mut (*(sde_cfg)).uidle_cfg)) as *mut sde_uidle_cfg));
    return rc;
}

// source line 6081
unsafe extern "C" fn _sde_hw_dnsc_blur_filter_caps(mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut filters: *const sde_dnsc_blur_filter_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_dnsc_blur_filter_info);
    let mut size: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        filters = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_dnsc_blur_filter_info);
        rc = (0 as i32);
        if (((!(((*(sde_cfg)).dnsc_blur_count) != 0))) || ((!(((*(sde_cfg)).dnsc_blur_rev) != 0)))) {
            return (0 as i32);
        }
        if (((*(sde_cfg)).dnsc_blur_rev) == ((((256 as i32)) as u32))) {
            filters = (((&raw const (dnsc_blur_v100_filters))) as *const sde_dnsc_blur_filter_info);
            size = (((2 as u64)) as u32);
        }
        if !(filters).is_null() {
            (*(sde_cfg)).dnsc_blur_filters = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((size) as u64), (64u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((size) as u64), (64u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_dnsc_blur_filter_info);
            if (!(!((*(sde_cfg)).dnsc_blur_filters).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to alloc dnsc_blur filter list\n\0".as_ptr()) as *const u8), ((b"_sde_hw_dnsc_blur_filter_caps\0".as_ptr()) as *const u8), (6099 as i32)) };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            memcpy((((*(sde_cfg)).dnsc_blur_filters) as *mut core::ffi::c_void), ((filters) as *const core::ffi::c_void), (((64u64)).wrapping_mul(((size) as u64))));
            (*(sde_cfg)).dnsc_blur_filter_count = size;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 6113
unsafe extern "C" fn _sde_hw_fence_caps(mut sde_cfg: *mut sde_mdss_cfg) {
    let mut ctl: *mut sde_ctl_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ctl_cfg);
    let mut i: i32 = 0 as i32;
    if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) < ((9 as u32))) {
        return;
    }
    set_bit((((42 as i32)) as i64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *mut u64));
    if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((10 as u32))) {
        set_bit((((12 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *mut u64));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).ctl_count))) { break '__kf_loop_1; }
            ctl = ((((&raw mut (*(sde_cfg)).ctl)) as *mut sde_ctl_cfg)).wrapping_offset((i) as isize);
            set_bit((((7 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            if (((((*(sde_cfg)).hw_rev) >> (((28 as i32)) as u32))) >= ((10 as u32))) {
                set_bit((((8 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
                set_bit((((9 as i32)) as i64), (((((&raw mut (*(ctl)).features)) as *mut u64)) as *mut u64));
            }
        }
    }
}

// source line 6136
unsafe extern "C" fn _sde_hardware_post_caps(mut sde_cfg: *mut sde_mdss_cfg, mut hw_rev: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut max_horz_deci: u32 = (0 as u32);
    let mut max_vert_deci: u32 = (0 as u32);
    if (!(!(sde_cfg).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((32 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((32 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(sde_cfg)).sui_supported_blendstage = (((*(sde_cfg)).max_mixer_blendstages).wrapping_sub((((1 as i32)) as u32)));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).sspp_count))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).sblk).is_null() {
                max_horz_deci = { let mut __UNIQUE_ID_x__721: u32 = max_horz_deci;
let mut __UNIQUE_ID_y__722: u32 = (*(((*((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).sblk)).maxhdeciexp;
{
    {
    }
}
(if ((__UNIQUE_ID_x__721) > (__UNIQUE_ID_y__722)) { __UNIQUE_ID_x__721 } else { __UNIQUE_ID_y__722 }) };
                max_vert_deci = { let mut __UNIQUE_ID_x__724: u32 = max_vert_deci;
let mut __UNIQUE_ID_y__725: u32 = (*(((*((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).sblk)).maxvdeciexp;
{
    {
    }
}
(if ((__UNIQUE_ID_x__724) > (__UNIQUE_ID_y__725)) { __UNIQUE_ID_x__724 } else { __UNIQUE_ID_y__725 }) };
            }
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((((*(sde_cfg)).sui_block_xin_mask) as u64)) & ((((1 as u64)) << ((((*((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).xin_id) as u32))))) != 0)) {
                set_bit((((21 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).features)) as *mut u64)) as *mut u64));
            }
        }
    }
    if (max_horz_deci) != 0 {
        (*(sde_cfg)).max_display_width = (((*(sde_cfg)).max_sspp_linewidth).wrapping_mul(max_horz_deci));
    } else {
        (*(sde_cfg)).max_display_width = (((*(sde_cfg)).max_sspp_linewidth).wrapping_mul((((4 as i32)) as u32)));
    }
    if (max_vert_deci) != 0 {
        (*(sde_cfg)).max_display_height = (((((2160 as i32)) as u32)).wrapping_mul(max_vert_deci));
    } else {
        (*(sde_cfg)).max_display_height = (((8640 as i32)) as u32);
    }
    (*(sde_cfg)).min_display_height = (0 as u32);
    (*(sde_cfg)).min_display_width = (0 as u32);
    (*(sde_cfg)).max_cwb = { let mut __UNIQUE_ID_x__727: u32 = (*(sde_cfg)).wb_count;
let mut __UNIQUE_ID_y__728: u32 = (((1 as i32)) as u32);
(if ((__UNIQUE_ID_x__727) < (__UNIQUE_ID_y__728)) { __UNIQUE_ID_x__727 } else { __UNIQUE_ID_y__728 }) };
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(sde_cfg)).max_cwb = (((2 as i32)) as u32);
    } else {
        (*(sde_cfg)).max_cwb = (((1 as i32)) as u32);
    }
    _sde_hw_fence_caps(sde_cfg);
    rc = _sde_hw_dnsc_blur_filter_caps(sde_cfg);
    return rc;
}

// source line 6194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_catalog_deinit(mut sde_cfg: *mut sde_mdss_cfg) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (!(!(sde_cfg).is_null())) {
        return;
    }
    sde_hw_catalog_irq_offset_list_delete((((&raw mut (*(sde_cfg)).irq_offset_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).sspp_count))) { break '__kf_loop_1; }
            kvfree(((((*((((&raw mut (*(sde_cfg)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).sblk) as *const core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).mixer_count))) { break '__kf_loop_2; }
            kvfree(((((*((((&raw mut (*(sde_cfg)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).sblk) as *const core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).wb_count))) { break '__kf_loop_3; }
            kvfree(((((*((((&raw mut (*(sde_cfg)).wb)) as *mut sde_wb_cfg)).wrapping_offset((i) as isize))).sblk) as *const core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).dspp_count))) { break '__kf_loop_4; }
            kvfree(((((*((((&raw mut (*(sde_cfg)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset((i) as isize))).sblk) as *const core::ffi::c_void));
        }
    }
    if ((*(sde_cfg)).ds_count) != 0 {
        kvfree(((((*((((&raw mut (*(sde_cfg)).ds)) as *mut sde_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).top) as *const core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).pingpong_count))) { break '__kf_loop_5; }
            kvfree(((((*((((&raw mut (*(sde_cfg)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize))).sblk) as *const core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).vdc_count))) { break '__kf_loop_6; }
            kvfree(((((*((((&raw mut (*(sde_cfg)).vdc)) as *mut sde_vdc_cfg)).wrapping_offset((i) as isize))).sblk) as *const core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).dnsc_blur_count))) { break '__kf_loop_7; }
            kvfree(((((*((((&raw mut (*(sde_cfg)).dnsc_blur)) as *mut sde_dnsc_blur_cfg)).wrapping_offset((i) as isize))).sblk) as *const core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_cfg)).vbif_count))) { break '__kf_loop_8; }
            kvfree((((((*((((&raw mut (*(sde_cfg)).vbif)) as *mut sde_vbif_cfg)).wrapping_offset((i) as isize))).dynamic_ot_rd_tbl).cfg) as *const core::ffi::c_void));
            kvfree((((((*((((&raw mut (*(sde_cfg)).vbif)) as *mut sde_vbif_cfg)).wrapping_offset((i) as isize))).dynamic_ot_wr_tbl).cfg) as *const core::ffi::c_void));
            {
                j = (0 as i32);
                let mut __kf_first_9: bool = true;
                '__kf_loop_9: loop {
                    if __kf_first_9 { __kf_first_9 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((7 as i32)))) { break '__kf_loop_9; }
                    kvfree(((((*((((&raw mut ((*((((&raw mut (*(sde_cfg)).vbif)) as *mut sde_vbif_cfg)).wrapping_offset((i) as isize))).qos_tbl)) as *mut sde_vbif_qos_tbl)).wrapping_offset((j) as isize))).priority_lvl) as *const core::ffi::c_void));
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_10: bool = true;
        '__kf_loop_10: loop {
            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_10; }
            if !(((*((((&raw mut (*(sde_cfg)).sc_cfg)) as *mut sde_sc_cfg)).wrapping_offset((i) as isize))).slice).is_null() {
                llcc_slice_putd(((*((((&raw mut (*(sde_cfg)).sc_cfg)) as *mut sde_sc_cfg)).wrapping_offset((i) as isize))).slice);
            }
        }
    }
    kvfree(((((*(sde_cfg)).perf).qos_refresh_rate) as *const core::ffi::c_void));
    kvfree(((((*(sde_cfg)).perf).danger_lut) as *const core::ffi::c_void));
    kvfree(((((*(sde_cfg)).perf).safe_lut) as *const core::ffi::c_void));
    kvfree(((((*(sde_cfg)).perf).creq_lut) as *const core::ffi::c_void));
    kvfree((((*(sde_cfg)).dma_formats) as *const core::ffi::c_void));
    kvfree((((*(sde_cfg)).vig_formats) as *const core::ffi::c_void));
    kvfree((((*(sde_cfg)).wb_formats) as *const core::ffi::c_void));
    kvfree((((*(sde_cfg)).wb_rot_formats) as *const core::ffi::c_void));
    kvfree((((*(sde_cfg)).virt_vig_formats) as *const core::ffi::c_void));
    kvfree((((*(sde_cfg)).inline_rot_formats) as *const core::ffi::c_void));
    kvfree((((*(sde_cfg)).cac_formats) as *const core::ffi::c_void));
    kvfree((((*(sde_cfg)).dnsc_blur_filters) as *const core::ffi::c_void));
    kvfree(((sde_cfg) as *const core::ffi::c_void));
}

// source line 6257
unsafe extern "C" fn sde_hw_ver_parse_dt(mut dev: *mut drm_device, mut np: *mut device_node, mut cfg: *mut sde_mdss_cfg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut prop_count: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut prop_value: *mut sde_prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
    let mut prop_exists: [bool; 2] = core::mem::zeroed::<[bool; 2]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        prop_value = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_prop_value);
        if (!(!(cfg).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_hw_ver_parse_dt\0".as_ptr()) as *const u8), (6265 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        prop_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_prop_value);
        if (!(!(prop_value).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        rc = _validate_dt_entry(np, (((&raw mut (sde_hw_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (len))) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _read_dt_entry(np, (((&raw mut (sde_hw_prop))) as *mut sde_prop_type), (((2 as u64)) as u32), (((&raw mut (prop_count))) as *mut i32), (((&raw mut (prop_exists))) as *mut bool), prop_value);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if (*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) {
            (*(cfg)).hw_rev = (*((((&raw mut (*((prop_value).wrapping_offset(((0 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        } else {
            (*(cfg)).hw_rev = sde_kms_get_hw_version(dev);
        }
        if (*((((&raw mut (prop_exists))) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) {
            (*(cfg)).hw_fence_rev = (*((((&raw mut (*((prop_value).wrapping_offset(((1 as i32)) as isize))).value)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        } else {
            (*(cfg)).hw_fence_rev = (0 as u32);
        }
    } // label: end
    kvfree(((prop_value) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 6299
unsafe extern "C" fn sde_hw_parse_fuse_configuration(mut pdev: *mut platform_device, mut cell_name: *const u8, mut data: *mut u32) -> i32 {
    let mut cell: *mut nvmem_cell = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvmem_cell);
    let mut rc: i32 = (0 as i32);
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut len: u64 = 0 as u64;
    cell = nvmem_cell_get((((&raw mut (*(pdev)).dev)) as *mut device), cell_name);
    rc = PTR_ERR_OR_ZERO(((cell) as *const core::ffi::c_void));
    if (rc) != 0 {
        if ((rc) == (((2 as i32)).wrapping_neg())) {
            return (0 as i32);
        }
        return rc;
    }
    buf = nvmem_cell_read(cell, (((&raw mut (len))) as *mut u64));
    nvmem_cell_put(cell);
    if __kforge_is_err(((buf) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((buf) as *const core::ffi::c_void))) as i32);
    }
    memcpy(((data) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), { let mut __UNIQUE_ID_x__729: u64 = len;
let mut __UNIQUE_ID_y__730: u64 = (8u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__729) < (__UNIQUE_ID_y__730)) { __UNIQUE_ID_x__729 } else { __UNIQUE_ID_y__730 }) });
    kvfree(((buf) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 6326
unsafe extern "C" fn sde_hw_check_ssip_fuse(mut dev: *mut drm_device, mut sde_cfg: *mut sde_mdss_cfg) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut fuse: u32 = (0 as u32);
    let mut disable: bool = ((0 as i32)) != 0;
    let mut polarity: bool = ((0 as i32)) != 0;
    if (((((!(!(dev).is_null()))) || ((!(!((*(dev)).dev).is_null()))))) || ((!(!(sde_cfg).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hw_check_ssip_fuse\0".as_ptr()) as *const u8), (6334 as i32)) };
        return rc;
    }
    pdev = { {
}
((((((((*(dev)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    rc = sde_hw_parse_fuse_configuration(pdev, ((b"ssip_config\0".as_ptr()) as *const u8), (((&raw mut (fuse))) as *mut u32));
    if (rc) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to read ssip config for ss_config %d\n\0".as_ptr()) as *const u8), rc);
            } else {
                (0 as i32);
            }
        }
        (*(sde_cfg)).ssip_allowed = ((0 as i32)) != 0;
        return (0 as i32);
    }
    disable = (((((((fuse) as u64)) & ((2 as u64)))) >> (((1 as i32)) as u32))) != 0;
    polarity = (((((fuse) as u64)) & ((1 as u64)))) != 0;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] ssip: disable = %d polarity = %d\n\0".as_ptr()) as *const u8), ((disable) as i32), ((polarity) as i32)) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s:%d] ssip: disable = %d polarity = %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_check_ssip_fuse\0".as_ptr()) as *const u8), (6349 as i32), ((disable) as i32), ((polarity) as i32)) };
        }
    }
    if (((((((disable) as i32)) != 0) && ((((polarity) as i32)) != 0))) || ((((!(disable))) && ((!(polarity)))))) {
        (*(sde_cfg)).ssip_allowed = ((1 as i32)) != 0;
    } else {
        (*(sde_cfg)).ssip_allowed = ((0 as i32)) != 0;
    }
    return rc;
}

// source line 6361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_catalog_init(mut dev: *mut drm_device) -> *mut sde_mdss_cfg {
    let mut rc: i32 = 0 as i32;
    let mut sde_cfg: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        np = (*((*(dev)).dev)).of_node;
        if (!(!(np).is_null())) {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_mdss_cfg);
        }
        sde_cfg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((21688u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((21688u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut sde_mdss_cfg);
        if (!(!(sde_cfg).is_null())) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_mdss_cfg);
        }
        INIT_LIST_HEAD((((&raw mut (*(sde_cfg)).irq_offset_list)) as *mut list_head));
        rc = sde_hw_ver_parse_dt(dev, np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_hardware_pre_caps(sde_cfg, (*(sde_cfg)).hw_rev);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_top_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_perf_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_qos_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_uidle_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_cache_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_ctl_hyp_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_ctl_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_sspp_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_dspp_top_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_dspp_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_ds_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_dsc_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_vdc_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_pp_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_mixer_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_intf_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_wb_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_cdm_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_dnsc_blur_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_vbif_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_parse_reg_dma_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_parse_merge_3d_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_qdss_parse_dt(np, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = _sde_hardware_post_caps(sde_cfg, (*(sde_cfg)).hw_rev);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = sde_hw_check_ssip_fuse(dev, sde_cfg);
        if (rc) != 0 {
            break '__lbl_end;
        }
        return sde_cfg;
    } // label: end
    sde_hw_catalog_deinit(sde_cfg);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg)
}

