// ===========================================================================
// LAYER 1: Module Core Logic — cvp_hfi
// Source: qcom/opensource/eva-kernel/msm/eva/cvp_hfi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t10_dma_map_single_attrs"]
    fn dma_map_single_attrs(dev: *mut device, ptr: *mut core::ffi::c_void, size: u64, dir: u32, attrs: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_eva_t10_trace_tracing_eva_frame_from_fw"]
    fn trace_tracing_eva_frame_from_fw(trace: *mut u8);
    #[link_name = "__kabi_wrap_msm_eva_t10_trace_tracing_eva_frame_from_sw"]
    fn trace_tracing_eva_frame_from_sw(aon_cycles: u64, name: *const u8, session_id: u32, stream_id: u32, packet_id: u32, transaction_id: u32, ktid: u64);
    #[link_name = "__kabi_wrap_msm_eva_t10_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(pid: i32, name: *const u8, trace_begin: bool);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static CVP_DEFAULT_BUS_VOTE: msm_cvp_gov_data = unsafe { { let mut __init: msm_cvp_gov_data = core::mem::zeroed();
__init.data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_bus_vote_data);
__init.data_count = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static cvp_max_packets: i32 = (32 as i32);
    pub static mut cur_irq_state: u32 = (((1 as i32)) as u32);
    pub static mut iris_hfi_pm_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((iris_hfi_pm_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((iris_hfi_pm_work).work).entry)) as *mut list_head);
__init.work.func = Some(iris_hfi_pm_handler);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut hal_ops: cvp_hal_ops = unsafe { { let mut __init: cvp_hal_ops = core::mem::zeroed();
__init.interrupt_init = Some(interrupt_init_iris2);
__init.setup_dsp_uc_memmap = Some(setup_dsp_uc_memmap_vpu5);
__init.power_off_controller = Some(__power_off_controller_v1);
__init.power_off_core = Some(__power_off_core_v1);
__init.power_on_controller = Some(__power_on_controller_v1);
__init.power_on_core = Some(__power_on_core_v1);
__init.noc_error_info = Some(__noc_error_info_iris2);
__init.check_ctl_power_on = Some(__check_ctl_power_on_v1);
__init.check_core_power_on = Some(__check_core_power_on_v1);
__init.print_sbm_regs = Some(__print_sidebandmanager_regs_v1);
__init.enable_hw_power_collapse = Some(__enable_hw_power_collapse_v1);
__init.set_registers = Some(__set_registers_v1);
__init.dump_noc_regs = Some(__dump_noc_regs_v1);
__init.reset_control_assert_name = Some(__reset_control_assert_name);
__init.reset_control_deassert_name = Some(__reset_control_deassert_name);
__init.reset_control_acquire_name = Some(__reset_control_acquire);
__init.reset_control_release_name = Some(__reset_control_release);
__init } };
    pub static boot_states: [[u8; 32]; 64] = unsafe { { let mut __init: [[u8; 32]; 64] = core::mem::zeroed();
__init[0][0] = 78u8;
__init[0][1] = 79u8;
__init[0][2] = 84u8;
__init[0][3] = 32u8;
__init[0][4] = 73u8;
__init[0][5] = 78u8;
__init[0][6] = 73u8;
__init[0][7] = 84u8;
__init[1][0] = 82u8;
__init[1][1] = 83u8;
__init[1][2] = 84u8;
__init[1][3] = 95u8;
__init[1][4] = 83u8;
__init[1][5] = 84u8;
__init[1][6] = 65u8;
__init[1][7] = 82u8;
__init[1][8] = 84u8;
__init[2][0] = 73u8;
__init[2][1] = 78u8;
__init[2][2] = 73u8;
__init[2][3] = 84u8;
__init[2][4] = 95u8;
__init[2][5] = 77u8;
__init[2][6] = 69u8;
__init[2][7] = 77u8;
__init[2][8] = 67u8;
__init[2][9] = 84u8;
__init[2][10] = 76u8;
__init[3][0] = 73u8;
__init[3][1] = 78u8;
__init[3][2] = 84u8;
__init[3][3] = 69u8;
__init[3][4] = 78u8;
__init[3][5] = 65u8;
__init[3][6] = 66u8;
__init[3][7] = 76u8;
__init[3][8] = 69u8;
__init[3][9] = 95u8;
__init[3][10] = 82u8;
__init[3][11] = 83u8;
__init[3][12] = 84u8;
__init[4][0] = 76u8;
__init[4][1] = 73u8;
__init[4][2] = 84u8;
__init[4][3] = 66u8;
__init[4][4] = 65u8;
__init[4][5] = 83u8;
__init[4][6] = 69u8;
__init[4][7] = 95u8;
__init[4][8] = 82u8;
__init[4][9] = 83u8;
__init[4][10] = 84u8;
__init[5][0] = 80u8;
__init[5][1] = 82u8;
__init[5][2] = 69u8;
__init[5][3] = 70u8;
__init[5][4] = 69u8;
__init[5][5] = 84u8;
__init[5][6] = 67u8;
__init[5][7] = 72u8;
__init[5][8] = 95u8;
__init[5][9] = 69u8;
__init[5][10] = 78u8;
__init[6][0] = 77u8;
__init[6][1] = 80u8;
__init[6][2] = 85u8;
__init[6][3] = 95u8;
__init[6][4] = 73u8;
__init[6][5] = 78u8;
__init[6][6] = 73u8;
__init[6][7] = 84u8;
__init[7][0] = 67u8;
__init[7][1] = 84u8;
__init[7][2] = 82u8;
__init[7][3] = 76u8;
__init[7][4] = 95u8;
__init[7][5] = 73u8;
__init[7][6] = 78u8;
__init[7][7] = 73u8;
__init[7][8] = 84u8;
__init[7][9] = 95u8;
__init[7][10] = 82u8;
__init[7][11] = 69u8;
__init[7][12] = 65u8;
__init[7][13] = 68u8;
__init[8][0] = 77u8;
__init[8][1] = 69u8;
__init[8][2] = 77u8;
__init[8][3] = 67u8;
__init[8][4] = 84u8;
__init[8][5] = 76u8;
__init[8][6] = 95u8;
__init[8][7] = 76u8;
__init[8][8] = 49u8;
__init[8][9] = 95u8;
__init[8][10] = 70u8;
__init[8][11] = 73u8;
__init[8][12] = 88u8;
__init[9][0] = 82u8;
__init[9][1] = 69u8;
__init[9][2] = 83u8;
__init[9][3] = 84u8;
__init[9][4] = 79u8;
__init[9][5] = 82u8;
__init[9][6] = 69u8;
__init[9][7] = 95u8;
__init[9][8] = 69u8;
__init[9][9] = 88u8;
__init[9][10] = 84u8;
__init[9][11] = 82u8;
__init[9][12] = 65u8;
__init[9][13] = 95u8;
__init[9][14] = 78u8;
__init[9][15] = 87u8;
__init[10][0] = 67u8;
__init[10][1] = 79u8;
__init[10][2] = 82u8;
__init[10][3] = 69u8;
__init[10][4] = 95u8;
__init[10][5] = 82u8;
__init[10][6] = 69u8;
__init[10][7] = 83u8;
__init[10][8] = 84u8;
__init[10][9] = 79u8;
__init[10][10] = 82u8;
__init[10][11] = 69u8;
__init[11][0] = 67u8;
__init[11][1] = 79u8;
__init[11][2] = 76u8;
__init[11][3] = 68u8;
__init[11][4] = 95u8;
__init[11][5] = 66u8;
__init[11][6] = 79u8;
__init[11][7] = 79u8;
__init[11][8] = 84u8;
__init[12][0] = 68u8;
__init[12][1] = 73u8;
__init[12][2] = 83u8;
__init[12][3] = 65u8;
__init[12][4] = 66u8;
__init[12][5] = 76u8;
__init[12][6] = 69u8;
__init[12][7] = 95u8;
__init[12][8] = 67u8;
__init[12][9] = 65u8;
__init[12][10] = 67u8;
__init[12][11] = 72u8;
__init[12][12] = 69u8;
__init[13][0] = 66u8;
__init[13][1] = 69u8;
__init[13][2] = 70u8;
__init[13][3] = 79u8;
__init[13][4] = 82u8;
__init[13][5] = 69u8;
__init[13][6] = 95u8;
__init[13][7] = 77u8;
__init[13][8] = 80u8;
__init[13][9] = 85u8;
__init[13][10] = 95u8;
__init[13][11] = 67u8;
__init[14][0] = 82u8;
__init[14][1] = 69u8;
__init[14][2] = 84u8;
__init[14][3] = 95u8;
__init[14][4] = 77u8;
__init[14][5] = 80u8;
__init[14][6] = 85u8;
__init[14][7] = 95u8;
__init[14][8] = 67u8;
__init[15][0] = 73u8;
__init[15][1] = 78u8;
__init[15][2] = 95u8;
__init[15][3] = 77u8;
__init[15][4] = 80u8;
__init[15][5] = 85u8;
__init[15][6] = 95u8;
__init[15][7] = 67u8;
__init[16][0] = 73u8;
__init[16][1] = 78u8;
__init[16][2] = 95u8;
__init[16][3] = 77u8;
__init[16][4] = 80u8;
__init[16][5] = 85u8;
__init[16][6] = 95u8;
__init[16][7] = 68u8;
__init[16][8] = 69u8;
__init[16][9] = 70u8;
__init[16][10] = 65u8;
__init[16][11] = 85u8;
__init[16][12] = 76u8;
__init[16][13] = 84u8;
__init[17][0] = 73u8;
__init[17][1] = 78u8;
__init[17][2] = 95u8;
__init[17][3] = 77u8;
__init[17][4] = 80u8;
__init[17][5] = 85u8;
__init[17][6] = 95u8;
__init[17][7] = 83u8;
__init[17][8] = 89u8;
__init[17][9] = 78u8;
__init[17][10] = 88u8;
__init[18][0] = 85u8;
__init[18][1] = 67u8;
__init[18][2] = 82u8;
__init[18][3] = 95u8;
__init[18][4] = 83u8;
__init[18][5] = 73u8;
__init[18][6] = 90u8;
__init[18][7] = 69u8;
__init[18][8] = 95u8;
__init[18][9] = 70u8;
__init[18][10] = 65u8;
__init[18][11] = 73u8;
__init[18][12] = 76u8;
__init[19][0] = 85u8;
__init[19][1] = 67u8;
__init[19][2] = 82u8;
__init[19][3] = 95u8;
__init[19][4] = 65u8;
__init[19][5] = 68u8;
__init[19][6] = 68u8;
__init[19][7] = 82u8;
__init[19][8] = 95u8;
__init[19][9] = 70u8;
__init[19][10] = 65u8;
__init[19][11] = 73u8;
__init[19][12] = 76u8;
__init[20][0] = 85u8;
__init[20][1] = 67u8;
__init[20][2] = 82u8;
__init[20][3] = 49u8;
__init[20][4] = 95u8;
__init[20][5] = 83u8;
__init[20][6] = 73u8;
__init[20][7] = 90u8;
__init[20][8] = 69u8;
__init[20][9] = 95u8;
__init[20][10] = 70u8;
__init[20][11] = 65u8;
__init[20][12] = 73u8;
__init[20][13] = 76u8;
__init[21][0] = 85u8;
__init[21][1] = 67u8;
__init[21][2] = 82u8;
__init[21][3] = 49u8;
__init[21][4] = 95u8;
__init[21][5] = 65u8;
__init[21][6] = 68u8;
__init[21][7] = 68u8;
__init[21][8] = 82u8;
__init[21][9] = 95u8;
__init[21][10] = 70u8;
__init[21][11] = 65u8;
__init[21][12] = 73u8;
__init[21][13] = 76u8;
__init[22][0] = 85u8;
__init[22][1] = 67u8;
__init[22][2] = 82u8;
__init[22][3] = 95u8;
__init[22][4] = 79u8;
__init[22][5] = 86u8;
__init[22][6] = 69u8;
__init[22][7] = 82u8;
__init[22][8] = 76u8;
__init[22][9] = 65u8;
__init[22][10] = 80u8;
__init[22][11] = 80u8;
__init[22][12] = 69u8;
__init[22][13] = 68u8;
__init[22][14] = 95u8;
__init[22][15] = 85u8;
__init[22][16] = 67u8;
__init[22][17] = 82u8;
__init[22][18] = 49u8;
__init[23][0] = 85u8;
__init[23][1] = 67u8;
__init[23][2] = 82u8;
__init[23][3] = 49u8;
__init[23][4] = 95u8;
__init[23][5] = 79u8;
__init[23][6] = 86u8;
__init[23][7] = 69u8;
__init[23][8] = 82u8;
__init[23][9] = 76u8;
__init[23][10] = 65u8;
__init[23][11] = 80u8;
__init[23][12] = 80u8;
__init[23][13] = 69u8;
__init[23][14] = 68u8;
__init[23][15] = 95u8;
__init[23][16] = 85u8;
__init[23][17] = 67u8;
__init[23][18] = 82u8;
__init[24][0] = 85u8;
__init[24][1] = 67u8;
__init[24][2] = 82u8;
__init[24][3] = 95u8;
__init[24][4] = 69u8;
__init[24][5] = 81u8;
__init[24][6] = 95u8;
__init[24][7] = 85u8;
__init[24][8] = 67u8;
__init[24][9] = 82u8;
__init[24][10] = 49u8;
__init[25][0] = 77u8;
__init[25][1] = 80u8;
__init[25][2] = 85u8;
__init[25][3] = 95u8;
__init[25][4] = 67u8;
__init[25][5] = 72u8;
__init[25][6] = 69u8;
__init[25][7] = 67u8;
__init[25][8] = 75u8;
__init[25][9] = 95u8;
__init[25][10] = 68u8;
__init[25][11] = 79u8;
__init[25][12] = 78u8;
__init[25][13] = 69u8;
__init[26][0] = 66u8;
__init[26][1] = 69u8;
__init[26][2] = 70u8;
__init[26][3] = 79u8;
__init[26][4] = 82u8;
__init[26][5] = 69u8;
__init[26][6] = 95u8;
__init[26][7] = 73u8;
__init[26][8] = 78u8;
__init[26][9] = 84u8;
__init[26][10] = 95u8;
__init[26][11] = 76u8;
__init[26][12] = 79u8;
__init[26][13] = 67u8;
__init[26][14] = 75u8;
__init[27][0] = 65u8;
__init[27][1] = 70u8;
__init[27][2] = 84u8;
__init[27][3] = 69u8;
__init[27][4] = 82u8;
__init[27][5] = 95u8;
__init[27][6] = 73u8;
__init[27][7] = 78u8;
__init[27][8] = 84u8;
__init[27][9] = 95u8;
__init[27][10] = 76u8;
__init[27][11] = 79u8;
__init[27][12] = 67u8;
__init[27][13] = 75u8;
__init[28][0] = 66u8;
__init[28][1] = 69u8;
__init[28][2] = 70u8;
__init[28][3] = 79u8;
__init[28][4] = 82u8;
__init[28][5] = 69u8;
__init[28][6] = 95u8;
__init[28][7] = 73u8;
__init[28][8] = 78u8;
__init[28][9] = 84u8;
__init[28][10] = 95u8;
__init[28][11] = 85u8;
__init[28][12] = 78u8;
__init[28][13] = 76u8;
__init[28][14] = 79u8;
__init[28][15] = 67u8;
__init[28][16] = 75u8;
__init[29][0] = 65u8;
__init[29][1] = 70u8;
__init[29][2] = 84u8;
__init[29][3] = 69u8;
__init[29][4] = 82u8;
__init[29][5] = 95u8;
__init[29][6] = 73u8;
__init[29][7] = 78u8;
__init[29][8] = 84u8;
__init[29][9] = 95u8;
__init[29][10] = 85u8;
__init[29][11] = 78u8;
__init[29][12] = 76u8;
__init[29][13] = 79u8;
__init[29][14] = 67u8;
__init[29][15] = 75u8;
__init[30][0] = 67u8;
__init[30][1] = 65u8;
__init[30][2] = 76u8;
__init[30][3] = 76u8;
__init[30][4] = 95u8;
__init[30][5] = 83u8;
__init[30][6] = 84u8;
__init[30][7] = 65u8;
__init[30][8] = 82u8;
__init[30][9] = 84u8;
__init[31][0] = 77u8;
__init[31][1] = 65u8;
__init[31][2] = 73u8;
__init[31][3] = 78u8;
__init[31][4] = 95u8;
__init[31][5] = 69u8;
__init[31][6] = 78u8;
__init[31][7] = 84u8;
__init[31][8] = 82u8;
__init[31][9] = 89u8;
__init[32][0] = 86u8;
__init[32][1] = 69u8;
__init[32][2] = 78u8;
__init[32][3] = 85u8;
__init[32][4] = 83u8;
__init[32][5] = 95u8;
__init[32][6] = 73u8;
__init[32][7] = 78u8;
__init[32][8] = 73u8;
__init[32][9] = 84u8;
__init[32][10] = 95u8;
__init[32][11] = 69u8;
__init[32][12] = 78u8;
__init[32][13] = 84u8;
__init[32][14] = 82u8;
__init[32][15] = 89u8;
__init[33][0] = 86u8;
__init[33][1] = 83u8;
__init[33][2] = 89u8;
__init[33][3] = 83u8;
__init[33][4] = 95u8;
__init[33][5] = 73u8;
__init[33][6] = 78u8;
__init[33][7] = 73u8;
__init[33][8] = 84u8;
__init[33][9] = 95u8;
__init[33][10] = 69u8;
__init[33][11] = 78u8;
__init[33][12] = 84u8;
__init[33][13] = 82u8;
__init[33][14] = 89u8;
__init[34][0] = 66u8;
__init[34][1] = 69u8;
__init[34][2] = 70u8;
__init[34][3] = 79u8;
__init[34][4] = 82u8;
__init[34][5] = 69u8;
__init[34][6] = 95u8;
__init[34][7] = 88u8;
__init[34][8] = 79u8;
__init[34][9] = 83u8;
__init[34][10] = 95u8;
__init[34][11] = 67u8;
__init[34][12] = 76u8;
__init[34][13] = 75u8;
__init[35][0] = 65u8;
__init[35][1] = 70u8;
__init[35][2] = 84u8;
__init[35][3] = 69u8;
__init[35][4] = 82u8;
__init[35][5] = 95u8;
__init[35][6] = 88u8;
__init[35][7] = 79u8;
__init[35][8] = 83u8;
__init[35][9] = 95u8;
__init[35][10] = 67u8;
__init[35][11] = 76u8;
__init[35][12] = 75u8;
__init[36][0] = 76u8;
__init[36][1] = 79u8;
__init[36][2] = 71u8;
__init[36][3] = 95u8;
__init[36][4] = 77u8;
__init[36][5] = 85u8;
__init[36][6] = 84u8;
__init[36][7] = 69u8;
__init[36][8] = 88u8;
__init[36][9] = 95u8;
__init[36][10] = 73u8;
__init[36][11] = 78u8;
__init[36][12] = 73u8;
__init[36][13] = 84u8;
__init[37][0] = 67u8;
__init[37][1] = 82u8;
__init[37][2] = 69u8;
__init[37][3] = 65u8;
__init[37][4] = 84u8;
__init[37][5] = 69u8;
__init[37][6] = 95u8;
__init[37][7] = 70u8;
__init[37][8] = 82u8;
__init[37][9] = 65u8;
__init[37][10] = 77u8;
__init[37][11] = 69u8;
__init[37][12] = 87u8;
__init[37][13] = 79u8;
__init[37][14] = 82u8;
__init[37][15] = 75u8;
__init[37][16] = 95u8;
__init[37][17] = 69u8;
__init[37][18] = 78u8;
__init[37][19] = 84u8;
__init[37][20] = 82u8;
__init[37][21] = 89u8;
__init[38][0] = 68u8;
__init[38][1] = 84u8;
__init[38][2] = 71u8;
__init[38][3] = 95u8;
__init[38][4] = 73u8;
__init[38][5] = 78u8;
__init[38][6] = 73u8;
__init[38][7] = 84u8;
__init[39][0] = 73u8;
__init[39][1] = 68u8;
__init[39][2] = 76u8;
__init[39][3] = 69u8;
__init[39][4] = 95u8;
__init[39][5] = 84u8;
__init[39][6] = 65u8;
__init[39][7] = 83u8;
__init[39][8] = 75u8;
__init[39][9] = 95u8;
__init[39][10] = 73u8;
__init[39][11] = 78u8;
__init[39][12] = 73u8;
__init[39][13] = 84u8;
__init[40][0] = 86u8;
__init[40][1] = 69u8;
__init[40][2] = 78u8;
__init[40][3] = 85u8;
__init[40][4] = 83u8;
__init[40][5] = 95u8;
__init[40][6] = 67u8;
__init[40][7] = 79u8;
__init[40][8] = 82u8;
__init[40][9] = 69u8;
__init[40][10] = 95u8;
__init[40][11] = 73u8;
__init[40][12] = 78u8;
__init[40][13] = 73u8;
__init[40][14] = 84u8;
__init[41][0] = 72u8;
__init[41][1] = 87u8;
__init[41][2] = 95u8;
__init[41][3] = 67u8;
__init[41][4] = 79u8;
__init[41][5] = 82u8;
__init[41][6] = 69u8;
__init[41][7] = 83u8;
__init[41][8] = 95u8;
__init[41][9] = 73u8;
__init[41][10] = 78u8;
__init[41][11] = 73u8;
__init[41][12] = 84u8;
__init[42][0] = 82u8;
__init[42][1] = 83u8;
__init[42][2] = 84u8;
__init[42][3] = 95u8;
__init[42][4] = 84u8;
__init[42][5] = 72u8;
__init[42][6] = 82u8;
__init[42][7] = 69u8;
__init[42][8] = 65u8;
__init[42][9] = 68u8;
__init[42][10] = 95u8;
__init[42][11] = 73u8;
__init[42][12] = 78u8;
__init[42][13] = 73u8;
__init[42][14] = 84u8;
__init[43][0] = 72u8;
__init[43][1] = 79u8;
__init[43][2] = 83u8;
__init[43][3] = 84u8;
__init[43][4] = 95u8;
__init[43][5] = 84u8;
__init[43][6] = 72u8;
__init[43][7] = 82u8;
__init[43][8] = 69u8;
__init[43][9] = 65u8;
__init[43][10] = 68u8;
__init[43][11] = 95u8;
__init[43][12] = 73u8;
__init[43][13] = 78u8;
__init[43][14] = 73u8;
__init[43][15] = 84u8;
__init[44][0] = 65u8;
__init[44][1] = 76u8;
__init[44][2] = 76u8;
__init[44][3] = 95u8;
__init[44][4] = 84u8;
__init[44][5] = 72u8;
__init[44][6] = 82u8;
__init[44][7] = 69u8;
__init[44][8] = 65u8;
__init[44][9] = 68u8;
__init[44][10] = 83u8;
__init[44][11] = 95u8;
__init[44][12] = 73u8;
__init[44][13] = 78u8;
__init[44][14] = 73u8;
__init[44][15] = 84u8;
__init[45][0] = 84u8;
__init[45][1] = 65u8;
__init[45][2] = 83u8;
__init[45][3] = 75u8;
__init[45][4] = 95u8;
__init[45][5] = 77u8;
__init[45][6] = 69u8;
__init[45][7] = 77u8;
__init[45][8] = 80u8;
__init[45][9] = 79u8;
__init[45][10] = 79u8;
__init[45][11] = 76u8;
__init[46][0] = 83u8;
__init[46][1] = 69u8;
__init[46][2] = 83u8;
__init[46][3] = 83u8;
__init[46][4] = 73u8;
__init[46][5] = 79u8;
__init[46][6] = 78u8;
__init[46][7] = 95u8;
__init[46][8] = 77u8;
__init[46][9] = 85u8;
__init[46][10] = 84u8;
__init[46][11] = 69u8;
__init[46][12] = 88u8;
__init[47][0] = 83u8;
__init[47][1] = 73u8;
__init[47][2] = 71u8;
__init[47][3] = 78u8;
__init[47][4] = 65u8;
__init[47][5] = 76u8;
__init[47][6] = 83u8;
__init[47][7] = 95u8;
__init[47][8] = 73u8;
__init[47][9] = 78u8;
__init[47][10] = 73u8;
__init[47][11] = 84u8;
__init[48][0] = 82u8;
__init[48][1] = 83u8;
__init[48][2] = 84u8;
__init[48][3] = 95u8;
__init[48][4] = 83u8;
__init[48][5] = 73u8;
__init[48][6] = 71u8;
__init[48][7] = 78u8;
__init[48][8] = 65u8;
__init[48][9] = 76u8;
__init[48][10] = 95u8;
__init[48][11] = 73u8;
__init[48][12] = 78u8;
__init[48][13] = 73u8;
__init[48][14] = 84u8;
__init[49][0] = 73u8;
__init[49][1] = 78u8;
__init[49][2] = 84u8;
__init[49][3] = 82u8;
__init[49][4] = 95u8;
__init[49][5] = 69u8;
__init[49][6] = 78u8;
__init[49][7] = 95u8;
__init[49][8] = 72u8;
__init[49][9] = 79u8;
__init[49][10] = 83u8;
__init[49][11] = 84u8;
__init[50][0] = 73u8;
__init[50][1] = 78u8;
__init[50][2] = 84u8;
__init[50][3] = 82u8;
__init[50][4] = 95u8;
__init[50][5] = 82u8;
__init[50][6] = 69u8;
__init[50][7] = 71u8;
__init[50][8] = 95u8;
__init[50][9] = 72u8;
__init[50][10] = 79u8;
__init[50][11] = 83u8;
__init[50][12] = 84u8;
__init[51][0] = 73u8;
__init[51][1] = 78u8;
__init[51][2] = 84u8;
__init[51][3] = 82u8;
__init[51][4] = 95u8;
__init[51][5] = 69u8;
__init[51][6] = 78u8;
__init[51][7] = 95u8;
__init[51][8] = 68u8;
__init[51][9] = 83u8;
__init[51][10] = 80u8;
__init[52][0] = 73u8;
__init[52][1] = 78u8;
__init[52][2] = 84u8;
__init[52][3] = 82u8;
__init[52][4] = 95u8;
__init[52][5] = 82u8;
__init[52][6] = 69u8;
__init[52][7] = 71u8;
__init[52][8] = 95u8;
__init[52][9] = 68u8;
__init[52][10] = 83u8;
__init[52][11] = 80u8;
__init[53][0] = 88u8;
__init[53][1] = 50u8;
__init[53][2] = 72u8;
__init[53][3] = 83u8;
__init[53][4] = 79u8;
__init[53][5] = 70u8;
__init[53][6] = 84u8;
__init[53][7] = 73u8;
__init[53][8] = 78u8;
__init[53][9] = 84u8;
__init[53][10] = 69u8;
__init[53][11] = 78u8;
__init[54][0] = 72u8;
__init[54][1] = 50u8;
__init[54][2] = 88u8;
__init[54][3] = 83u8;
__init[54][4] = 79u8;
__init[54][5] = 70u8;
__init[54][6] = 84u8;
__init[54][7] = 73u8;
__init[54][8] = 78u8;
__init[54][9] = 84u8;
__init[54][10] = 69u8;
__init[54][11] = 78u8;
__init[55][0] = 67u8;
__init[55][1] = 80u8;
__init[55][2] = 85u8;
__init[55][3] = 50u8;
__init[55][4] = 68u8;
__init[55][5] = 83u8;
__init[55][6] = 80u8;
__init[55][7] = 73u8;
__init[55][8] = 78u8;
__init[55][9] = 84u8;
__init[55][10] = 69u8;
__init[55][11] = 78u8;
__init[56][0] = 68u8;
__init[56][1] = 83u8;
__init[56][2] = 80u8;
__init[56][3] = 50u8;
__init[56][4] = 67u8;
__init[56][5] = 80u8;
__init[56][6] = 85u8;
__init[56][7] = 73u8;
__init[56][8] = 78u8;
__init[56][9] = 84u8;
__init[56][10] = 95u8;
__init[56][11] = 83u8;
__init[56][12] = 87u8;
__init[56][13] = 82u8;
__init[56][14] = 69u8;
__init[56][15] = 83u8;
__init[56][16] = 69u8;
__init[56][17] = 84u8;
__init[57][0] = 84u8;
__init[57][1] = 72u8;
__init[57][2] = 82u8;
__init[57][3] = 69u8;
__init[57][4] = 65u8;
__init[57][5] = 68u8;
__init[57][6] = 83u8;
__init[57][7] = 95u8;
__init[57][8] = 83u8;
__init[57][9] = 84u8;
__init[57][10] = 65u8;
__init[57][11] = 82u8;
__init[57][12] = 84u8;
__init[58][0] = 82u8;
__init[58][1] = 83u8;
__init[58][2] = 84u8;
__init[58][3] = 95u8;
__init[58][4] = 84u8;
__init[58][5] = 72u8;
__init[58][6] = 82u8;
__init[58][7] = 69u8;
__init[58][8] = 65u8;
__init[58][9] = 68u8;
__init[58][10] = 95u8;
__init[58][11] = 83u8;
__init[58][12] = 84u8;
__init[58][13] = 65u8;
__init[58][14] = 82u8;
__init[58][15] = 84u8;
__init[59][0] = 72u8;
__init[59][1] = 83u8;
__init[59][2] = 84u8;
__init[59][3] = 95u8;
__init[59][4] = 84u8;
__init[59][5] = 72u8;
__init[59][6] = 82u8;
__init[59][7] = 69u8;
__init[59][8] = 65u8;
__init[59][9] = 68u8;
__init[59][10] = 95u8;
__init[59][11] = 83u8;
__init[59][12] = 84u8;
__init[59][13] = 65u8;
__init[59][14] = 82u8;
__init[59][15] = 84u8;
__init[60][0] = 72u8;
__init[60][1] = 83u8;
__init[60][2] = 84u8;
__init[60][3] = 95u8;
__init[60][4] = 84u8;
__init[60][5] = 72u8;
__init[60][6] = 82u8;
__init[60][7] = 69u8;
__init[60][8] = 65u8;
__init[60][9] = 68u8;
__init[60][10] = 95u8;
__init[60][11] = 69u8;
__init[60][12] = 78u8;
__init[60][13] = 84u8;
__init[60][14] = 82u8;
__init[60][15] = 89u8;
__init } };
    pub static mut iris_hfi_wd_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (iris_hfi_wd_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (iris_hfi_wd_work).entry)) as *mut list_head);
__init.func = Some(iris_hfi_wd_work_handler);
__init } };
    pub static mut mid_names: [*const u8; 25] = unsafe { { let mut __init: [*const u8; 25] = core::mem::zeroed();
__init[0] = ((b"CVP_FW\0".as_ptr()) as *const u8);
__init[1] = ((b"ARP_DATA\0".as_ptr()) as *const u8);
__init[2] = ((b"CDM_DATA\0".as_ptr()) as *const u8);
__init[3] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[4] = ((b"CVP_MPU_PIXEL\0".as_ptr()) as *const u8);
__init[5] = ((b"CVP_MPU_NON_PIXEL\0".as_ptr()) as *const u8);
__init[6] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[7] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[8] = ((b"CVP_FDU_PIXEL\0".as_ptr()) as *const u8);
__init[9] = ((b"CVP_FDU_NON_PIXEL\0".as_ptr()) as *const u8);
__init[10] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[11] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[12] = ((b"CVP_GCE_PIXEL\0".as_ptr()) as *const u8);
__init[13] = ((b"CVP_GCE_NON_PIXEL\0".as_ptr()) as *const u8);
__init[14] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[15] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[16] = ((b"CVP_TOF_PIXEL\0".as_ptr()) as *const u8);
__init[17] = ((b"CVP_TOF_NON_PIXEL\0".as_ptr()) as *const u8);
__init[18] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[19] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[20] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[21] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[22] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[23] = ((b"Invalid\0".as_ptr()) as *const u8);
__init[24] = ((b"CVP_RGE_NON_PIXEL\0".as_ptr()) as *const u8);
__init } };
}
pub use __globals::CVP_DEFAULT_BUS_VOTE;
pub use __globals::cvp_max_packets;
use __globals::cur_irq_state;
use __globals::iris_hfi_pm_work;
use __globals::hal_ops;
use __globals::boot_states;
use __globals::iris_hfi_wd_work;
use __globals::mid_names;

// source line 116
unsafe extern "C" fn cvp_iommu_map(mut domain: *mut iommu_domain, mut iova: u64, mut paddr: u64, mut size: u64, mut prot: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = iommu_map(domain, iova, paddr, size, prot, (0 as u32));
    return rc;
}

// source line 213
#[inline(always)]
unsafe extern "C" fn __strict_check(mut device: *mut iris_hfi_device) {
    msm_cvp_res_handle_fatal_hw_error((*(device)).res, (!(mutex_is_locked((((&raw mut (*(device)).lock)) as *mut mutex)))));
}

// source line 219
#[inline(always)]
unsafe extern "C" fn __set_state(mut device: *mut iris_hfi_device, mut state: u32) {
    (*(device)).state = state;
}

// source line 225
#[inline(always)]
unsafe extern "C" fn __core_in_valid_state(mut device: *mut iris_hfi_device) -> bool {
    return (((*(device)).state) != ((((1 as i32)) as u32)));
}

// source line 230
#[inline(always)]
unsafe extern "C" fn is_sys_cache_present(mut device: *mut iris_hfi_device) -> bool {
    return (*((*(device)).res)).sys_cache_present;
}

// source line 235
unsafe extern "C" fn cvp_synx_recover() -> i32 {
    return synx_recover((((8 as i32)) as u32));
}

// source line 246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_aon_time() -> u64 {
    let mut val: u64 = 0 as u64;
    __kabi_asm_msm_eva_cvp_hfi_76((((&raw mut (val))) as *mut u64));
    return val;
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_hfi_version() -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut hfi: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    core = (*(cvp_driver)).cvp_core;
    hfi = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    return (((*(hfi)).version) as i32);
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_msg_size(mut hdr: *mut cvp_hfi_msg_session_hdr) -> u32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut minor_ver: u32 = 0 as u32;
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        device = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    } else {
        return (0 as u32);
    }
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: NULL device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"get_msg_size\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return (0 as u32);
    }
    minor_ver = (((((*(device)).version) & ((((16777184 as i32)) as u32)))) >> (((5 as i32)) as u32));
    if ((minor_ver) < ((((2 as i32)) as u32))) {
        return (((48u64)) as u32);
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).packet_type)) as *const u32)) == ((((67244087 as i32)) as u32))) {
        return (((296u64)) as u32);
    } else {
        return (((48u64)) as u32);
    }
    0 as u32
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_msg_session_id(mut msg: *mut core::ffi::c_void) -> u32 {
    let mut hdr: *mut cvp_hfi_msg_session_hdr = ((msg) as *mut cvp_hfi_msg_session_hdr);
    return core::ptr::read_unaligned(((&raw mut (*(hdr)).session_id)) as *const u32);
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_msg_errorcode(mut msg: *mut core::ffi::c_void) -> u32 {
    let mut hdr: *mut cvp_hfi_msg_session_hdr = ((msg) as *mut cvp_hfi_msg_session_hdr);
    return core::ptr::read_unaligned(((&raw mut (*(hdr)).error_type)) as *const u32);
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_msg_opconfigs(mut msg: *mut core::ffi::c_void, mut session_id: *mut u32, mut error_type: *mut u32, mut config_id: *mut u32) -> i32 {
    let mut cfg: *mut cvp_hfi_msg_session_op_cfg_packet = ((msg) as *mut cvp_hfi_msg_session_op_cfg_packet);
    (*(session_id)) = core::ptr::read_unaligned(((&raw mut (*(cfg)).session_id)) as *const u32);
    (*(error_type)) = core::ptr::read_unaligned(((&raw mut (*(cfg)).error_type)) as *const u32);
    (*(config_id)) = core::ptr::read_unaligned(((&raw mut (*(cfg)).op_conf_id)) as *const u32);
    return (0 as i32);
}

// source line 324
unsafe extern "C" fn __dump_packet(mut packet: *mut u8, mut log_level: u32) {
    let mut c: u32 = (0 as u32);
    let mut packet_size: u32 = (*(((packet) as *mut u32)));
    let mut row: [u8; 96] = core::mem::zeroed::<[u8; 96]>();
    {
        c = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }; }
            if !(((((c).wrapping_mul((((32 as i32)) as u32)))) < (packet_size))) { break '__kf_loop_1; }
            let mut bytes_to_read: i32 = (((if ((((((c).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((32 as i32)) as u32)))) > (packet_size)) { { let __a: u32 = packet_size; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b } } else { (((32 as i32)) as u32) })) as i32);
            hex_dump_to_buffer((((packet).wrapping_offset((((c).wrapping_mul((((32 as i32)) as u32)))) as isize)) as *const core::ffi::c_void), ((bytes_to_read) as u64), (32 as i32), (4 as i32), (((&raw mut (row))) as *mut u8), (96u64), ((0 as i32)) != 0);
            {
                if (((((msm_cvp_debug) as u32)) & (log_level))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        if ((((log_level) == ((((1 as i32)) as u32)))) || (((log_level) == ((((2 as i32)) as u32))))) {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((log_level) as i32)), (((&raw mut (row))) as *mut u8)) };
                        } else {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s\n\0".as_ptr()) as *const u8), get_debug_level_str(((log_level) as i32)), (((&raw mut (row))) as *mut u8)) };
                        }
                    }
                }
            }
        }
    }
}

// source line 342
unsafe extern "C" fn __dsp_suspend(mut device: *mut iris_hfi_device, mut force: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    if msm_cvp_dsp_disable {
        return (0 as i32);
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: suspend dsp\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_suspend\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    rc = cvp_dsp_suspend(force);
    if (rc) != 0 {
        if ((rc) != (((16 as i32)).wrapping_neg())) {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dsp suspend failed with error %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_suspend\0".as_ptr()) as *const u8), rc) };
                    }
                }
            }
        }
        return rc;
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: dsp suspended\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_suspend\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 363
unsafe extern "C" fn __dsp_resume(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    if msm_cvp_dsp_disable {
        return (0 as i32);
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: resume dsp\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_resume\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    rc = cvp_dsp_resume();
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dsp resume failed with error %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_resume\0".as_ptr()) as *const u8), rc) };
                    }
                }
            }
        }
        return rc;
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: dsp resumed\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_resume\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return rc;
}

// source line 383
unsafe extern "C" fn __dsp_shutdown(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    if msm_cvp_dsp_disable {
        return (0 as i32);
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: shutdown dsp\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_shutdown\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    rc = cvp_dsp_shutdown();
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dsp shutdown failed with error %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dsp_shutdown\0".as_ptr()) as *const u8), rc) };
                    }
                }
            }
        }
    }
    {
        if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: dsp shutdown successful\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__dsp_shutdown\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return rc;
}

// source line 402
unsafe extern "C" fn __acquire_regulator(mut rinfo: *mut regulator_info, mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (*(rinfo)).has_hw_power_collapse {
        rc = regulator_set_mode((*(rinfo)).regulator, (((2 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to acquire regulator control: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(rinfo)).name) };
                        }
                    }
                }
            }
        } else {
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Acquire regulator control from HW: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(rinfo)).name) };
                        }
                    }
                }
            }
        }
    }
    if (!((regulator_is_enabled((*(rinfo)).regulator)) != 0)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Regulator is not enabled %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(rinfo)).name) };
                    }
                }
            }
        }
        msm_cvp_res_handle_fatal_hw_error((*(device)).res, ((1 as i32)) != 0);
    }
    return rc;
}

// source line 437
unsafe extern "C" fn __hand_off_regulator(mut rinfo: *mut regulator_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (*(rinfo)).has_hw_power_collapse {
        rc = regulator_set_mode((*(rinfo)).regulator, (((1 as i32)) as u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to hand off regulator control: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(rinfo)).name) };
                        }
                    }
                }
            }
        } else {
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Hand off regulator control to HW: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(rinfo)).name) };
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 458
unsafe extern "C" fn __hand_off_regulators(mut device: *mut iris_hfi_device) -> i32 {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut rc: i32 = 0 as i32;
    let mut c: i32 = 0 as i32;
    '__lbl_err_reg_handoff_failed: {
        rc = (0 as i32);
        c = (0 as i32);
        {
            rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(1); rinfo = __nv; __nv }; }
                if !(((rinfo) < ((((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)).wrapping_offset((((*((*(device)).res)).regulator_set).count) as isize)))) { break '__kf_loop_1; }
                rc = __hand_off_regulator(rinfo);
                if (rc) != 0 {
                    break '__lbl_err_reg_handoff_failed;
                }
                { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old };
            }
        }
        return rc;
    } // label: err_reg_handoff_failed
    {
        rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset((c) as isize))) as *mut regulator_info);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(-1); rinfo = __nv; __nv }; }
            if !(((rinfo) >= (((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)))) { break '__kf_loop_2; }
            __acquire_regulator(rinfo, device);
        }
    }
    return rc;
    0 as i32
}

// source line 482
unsafe extern "C" fn __take_back_regulators(mut device: *mut iris_hfi_device) -> i32 {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut rc: i32 = (0 as i32);
    {
        rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(1); rinfo = __nv; __nv }; }
            if !(((rinfo) < ((((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)).wrapping_offset((((*((*(device)).res)).regulator_set).count) as isize)))) { break '__kf_loop_1; }
            rc = __acquire_regulator(rinfo, device);
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 500
unsafe extern "C" fn __write_queue(mut qinfo: *mut cvp_iface_q_info, mut packet: *mut u8, mut rx_req_is_set: *mut bool) -> i32 {
    let mut queue: *mut cvp_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_queue_header);
    let mut cmd_pkt: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut packet_size_in_words: u32 = 0 as u32;
    let mut new_write_idx: u32 = 0 as u32;
    let mut empty_space: u32 = 0 as u32;
    let mut read_idx: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut write_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"__write_queue\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    if (((!(!(qinfo).is_null()))) || ((!(!(packet).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!(((*(qinfo)).q_array).align_virtual_addr).is_null())) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Queues have already been freed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    queue = (((*(qinfo)).q_hdr) as *mut cvp_hfi_queue_header);
    if (!(!(queue).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: queue not present\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((2 as i32)).wrapping_neg();
    }
    cmd_pkt = ((packet) as *mut cvp_hfi_cmd_session_hdr);
    if ((((core::ptr::read_unaligned(((&raw mut (*(cmd_pkt)).size)) as *const u32)) as u64)) >= ((44u64))) {
        if (((msm_cvp_debug) & ((8 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: pkt_type %08x sess_id %08x trans_id %u ktid %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((8 as i32)), ((b"__write_queue\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_pkt)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd_pkt)).session_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_pkt)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)))) };
                }
            }
        }
    } else {
        if ((core::ptr::read_unaligned(((&raw mut (*(cmd_pkt)).size)) as *const u32)) >= ((((12 as i32)) as u32))) {
            if (((msm_cvp_debug) & ((8 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: pkt_type %08x sess_id %08x\n\0".as_ptr()) as *const u8), get_debug_level_str((8 as i32)), ((b"__write_queue\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_pkt)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd_pkt)).session_id)) as *const u32)) };
                    }
                }
            }
        }
    }
    if (((msm_cvp_debug) & ((32 as i32)))) != 0 {
        {
            if (((msm_cvp_debug) & ((32 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((32 as i32)), ((b"__write_queue\0".as_ptr()) as *const u8), qinfo) };
                    }
                }
            }
        }
        __dump_packet(packet, (((32 as i32)) as u32));
    }
    packet_size_in_words = (((*(((packet) as *mut u32)))) >> (((2 as i32)) as u32));
    if (((!((packet_size_in_words) != 0))) || (((packet_size_in_words) > (((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32)))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid packet size\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    spin_lock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
    read_idx = (*(queue)).qhdr_read_idx;
    write_idx = (*(queue)).qhdr_write_idx;
    empty_space = (if ((write_idx) >= (read_idx)) { ((((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32))).wrapping_sub(((write_idx).wrapping_sub(read_idx)))) } else { ((read_idx).wrapping_sub(write_idx)) });
    if ((empty_space) <= (packet_size_in_words)) {
        (*(queue)).qhdr_tx_req = (((1 as i32)) as u32);
        spin_unlock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Insufficient size (%d) to write (%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), empty_space, packet_size_in_words) };
                    }
                }
            }
        }
        return ((39 as i32)).wrapping_neg();
    }
    (*(queue)).qhdr_tx_req = (0 as u32);
    new_write_idx = ((write_idx).wrapping_add(packet_size_in_words));
    write_ptr = (((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((write_idx) << (((2 as i32)) as u32))) as isize)) as *mut u32);
    if ((((write_ptr) < (((((*(qinfo)).q_array).align_virtual_addr) as *mut u32)))) || (((write_ptr) > ((((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((*(qinfo)).q_array).mem_size) as isize)) as *mut u32))))) {
        spin_unlock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid write index\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    if ((new_write_idx) < (((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32)))) {
        memcpy(((write_ptr) as *mut core::ffi::c_void), ((packet) as *const core::ffi::c_void), ((((packet_size_in_words) << (((2 as i32)) as u32))) as u64));
    } else {
        { let __old = new_write_idx; let __nv = __old.wrapping_sub(((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32))); new_write_idx = __nv; __nv };
        memcpy(((write_ptr) as *mut core::ffi::c_void), ((packet) as *const core::ffi::c_void), ((((((packet_size_in_words).wrapping_sub(new_write_idx))) << (((2 as i32)) as u32))) as u64));
        memcpy(((((*(qinfo)).q_array).align_virtual_addr) as *mut core::ffi::c_void), (((packet).wrapping_offset((((((packet_size_in_words).wrapping_sub(new_write_idx))) << (((2 as i32)) as u32))) as isize)) as *const core::ffi::c_void), ((((new_write_idx) << (((2 as i32)) as u32))) as u64));
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    (*(queue)).qhdr_write_idx = new_write_idx;
    if !(rx_req_is_set).is_null() {
        (*(rx_req_is_set)) = (((*(queue)).qhdr_rx_req) == ((((1 as i32)) as u32)));
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    spin_unlock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
    trace_tracing_mark_write((*(get_current())).tgid, ((b"__write_queue\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 605
unsafe extern "C" fn __read_queue(mut qinfo: *mut cvp_iface_q_info, mut packet: *mut u8, mut pb_tx_req_is_set: *mut u32) -> i32 {
    let mut queue: *mut cvp_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_queue_header);
    let mut msg_pkt: *mut cvp_hfi_msg_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_msg_session_hdr);
    let mut packet_size_in_words: u32 = 0 as u32;
    let mut new_read_idx: u32 = 0 as u32;
    let mut packet_size_in_bytes: u32 = 0 as u32;
    let mut read_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut receive_request: u32 = (0 as u32);
    let mut read_idx: u32 = 0 as u32;
    let mut write_idx: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((((!(!(qinfo).is_null()))) || ((!(!(packet).is_null()))))) || ((!(!(pb_tx_req_is_set).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!(((*(qinfo)).q_array).align_virtual_addr).is_null())) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Queues have already been freed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    queue = (((*(qinfo)).q_hdr) as *mut cvp_hfi_queue_header);
    if (!(!(queue).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Queue memory is not allocated\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    spin_lock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
    if ((((*(queue)).qhdr_type) & ((((1 as i32)) as u32)))) != 0 {
        receive_request = (((1 as i32)) as u32);
    }
    read_idx = (*(queue)).qhdr_read_idx;
    write_idx = (*(queue)).qhdr_write_idx;
    if ((read_idx) == (write_idx)) {
        (*(queue)).qhdr_rx_req = receive_request;
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        (*(pb_tx_req_is_set)) = (0 as u32);
        if ((write_idx) != ((*(queue)).qhdr_write_idx)) {
            (*(queue)).qhdr_rx_req = (0 as u32);
        } else {
            spin_unlock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
            {
                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s queue is empty, rx_req = %u, tx_req = %u, read_idx = %u\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (if (receive_request) != 0 { ((b"message\0".as_ptr()) as *mut u8) } else { ((b"debug\0".as_ptr()) as *mut u8) }), (*(queue)).qhdr_rx_req, (*(queue)).qhdr_tx_req, (*(queue)).qhdr_read_idx) };
                        }
                    }
                }
            }
            return ((61 as i32)).wrapping_neg();
        }
    }
    read_ptr = (((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((read_idx) << (((2 as i32)) as u32))) as isize)) as *mut u32);
    if ((((read_ptr) < (((((*(qinfo)).q_array).align_virtual_addr) as *mut u32)))) || (((read_ptr) > (((((((*(qinfo)).q_array).align_virtual_addr).wrapping_offset((((*(qinfo)).q_array).mem_size) as isize)).wrapping_offset((((4u64)) as isize).wrapping_neg())) as *mut u32))))) {
        spin_unlock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid read index\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    packet_size_in_words = (((*(read_ptr))) >> (((2 as i32)) as u32));
    packet_size_in_bytes = (*(read_ptr));
    if (!((packet_size_in_words) != 0)) {
        spin_unlock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Zero packet size\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((61 as i32)).wrapping_neg();
    }
    new_read_idx = ((read_idx).wrapping_add(packet_size_in_words));
    if ((((((packet_size_in_words) << (((2 as i32)) as u32))) <= ((((12288 as i32)) as u32)))) && (((read_idx) <= (((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32)))))) {
        if ((new_read_idx) < (((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32)))) {
            memcpy(((packet) as *mut core::ffi::c_void), ((read_ptr) as *const core::ffi::c_void), ((((packet_size_in_words) << (((2 as i32)) as u32))) as u64));
        } else {
            { let __old = new_read_idx; let __nv = __old.wrapping_sub(((((*(qinfo)).q_array).mem_size) >> (((2 as i32)) as u32))); new_read_idx = __nv; __nv };
            memcpy(((packet) as *mut core::ffi::c_void), ((read_ptr) as *const core::ffi::c_void), ((((((packet_size_in_words).wrapping_sub(new_read_idx))) << (((2 as i32)) as u32))) as u64));
            memcpy((((packet).wrapping_offset((((((packet_size_in_words).wrapping_sub(new_read_idx))) << (((2 as i32)) as u32))) as isize)) as *mut core::ffi::c_void), ((((*(qinfo)).q_array).align_virtual_addr) as *const core::ffi::c_void), ((((new_read_idx) << (((2 as i32)) as u32))) as u64));
        }
        (*(((packet) as *mut u32))) = packet_size_in_bytes;
    } else {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: BAD packet received, read_idx: %#x, pkt_size: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), read_idx, ((packet_size_in_words) << (((2 as i32)) as u32))) };
                    }
                }
            }
        }
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Dropping this packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        new_read_idx = write_idx;
        rc = ((61 as i32)).wrapping_neg();
    }
    if ((new_read_idx) != ((*(queue)).qhdr_write_idx)) {
        (*(queue)).qhdr_rx_req = (0 as u32);
    } else {
        (*(queue)).qhdr_rx_req = receive_request;
    }
    (*(queue)).qhdr_read_idx = new_read_idx;
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    (*(pb_tx_req_is_set)) = (((if (((*(queue)).qhdr_tx_req) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    spin_unlock((((&raw mut (*(qinfo)).hfi_lock)) as *mut spinlock));
    if (!(((((*(queue)).qhdr_type) & ((((2 as i32)) as u32)))) != 0)) {
        msg_pkt = ((packet) as *mut cvp_hfi_msg_session_hdr);
        {
            if (((msm_cvp_debug) & ((8 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s:  pkt_type %08x sess_id %08x trans_id %u ktid %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((8 as i32)), ((b"__read_queue\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(msg_pkt)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(msg_pkt)).session_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(msg_pkt)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(msg_pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)))) };
                    }
                }
            }
        }
    }
    if (((((msm_cvp_debug) & ((32 as i32)))) != 0) && ((!(((((*(queue)).qhdr_type) & ((((2 as i32)) as u32)))) != 0)))) {
        {
            if (((msm_cvp_debug) & ((32 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((32 as i32)), ((b"__read_queue\0".as_ptr()) as *const u8), qinfo) };
                    }
                }
            }
        }
        __dump_packet(packet, (((32 as i32)) as u32));
    }
    return rc;
}

// source line 754
unsafe extern "C" fn __smem_alloc(mut dev: *mut iris_hfi_device, mut mem: *mut cvp_mem_addr, mut size: u32, mut align: u32, mut flags: u32) -> i32 {
    let mut alloc: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_smem_alloc: {
        alloc = (((&raw mut (*(mem)).mem_data)) as *mut msm_cvp_smem);
        rc = (0 as i32);
        if (((((!(!(dev).is_null()))) || ((!(!(mem).is_null()))))) || ((!((size) != 0)))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: start to alloc size: %d, flags: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), size, flags) };
                    }
                }
            }
        }
        (*(alloc)).flags = flags;
        rc = msm_cvp_smem_alloc(((size) as u64), align, (1 as i32), (((*(dev)).res) as *mut core::ffi::c_void), alloc);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Alloc failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_fail_smem_alloc;
        }
        {
            if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: ptr = %pK, size = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"__smem_alloc\0".as_ptr()) as *const u8), (*(alloc)).kvaddr, size) };
                    }
                }
            }
        }
        (*(mem)).mem_size = (*(alloc)).size;
        (*(mem)).align_virtual_addr = (((*(alloc)).kvaddr) as *mut u8);
        (*(mem)).align_device_addr = (*(alloc)).device_addr;
        (*(alloc)).pkt_type = (0 as u32);
        (*(alloc)).buf_idx = (0 as u32);
        return rc;
    } // label: fail_smem_alloc
    return rc;
    0 as i32
}

// source line 788
unsafe extern "C" fn __smem_free(mut dev: *mut iris_hfi_device, mut mem: *mut msm_cvp_smem) {
    if (((!(!(dev).is_null()))) || ((!(!(mem).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: invalid param %pK %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dev, mem) };
                    }
                }
            }
        }
        return;
    }
    msm_cvp_smem_free(mem);
}

// source line 798
unsafe extern "C" fn __write_register(mut device: *mut iris_hfi_device, mut reg: u32, mut value: u32) {
    let mut hwiosymaddr: u32 = reg;
    let mut base_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                    }
                }
            }
        }
        return;
    }
    __strict_check(device);
    if (!((*(device)).power_enabled)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: HFI Write register failed : Power is OFF\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        msm_cvp_res_handle_fatal_hw_error((*(device)).res, ((1 as i32)) != 0);
        return;
    }
    base_addr = (*((*(device)).cvp_hal_data)).register_base;
    {
        if (((msm_cvp_debug) & ((512 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Base addr: %pK, written to: %#x, Value: %#x...\n\0".as_ptr()) as *const u8), get_debug_level_str((512 as i32)), base_addr, hwiosymaddr, value) };
                }
            }
        }
    }
    { let __old = base_addr; let __nv = __old.wrapping_offset((hwiosymaddr) as isize); base_addr = __nv; __nv };
    writel_relaxed(value, ((base_addr) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 836
unsafe extern "C" fn __read_gcc_register(mut device: *mut iris_hfi_device, mut reg: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut base_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    __strict_check(device);
    if (!((*(device)).power_enabled)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s HFI Read register failed : Power is OFF\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__read_gcc_register\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        msm_cvp_res_handle_fatal_hw_error((*(device)).res, ((1 as i32)) != 0);
        return ((22 as i32)).wrapping_neg();
    }
    base_addr = (*((*(device)).cvp_hal_data)).gcc_reg_base;
    rc = ((readl_relaxed((((base_addr).wrapping_offset((reg) as isize)) as *const core::ffi::c_void))) as i32);
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    {
        if (((msm_cvp_debug) & ((512 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: GCC Base addr: %pK, read from: %#x, value: %#x...\n\0".as_ptr()) as *const u8), get_debug_level_str((512 as i32)), base_addr, reg, rc) };
                }
            }
        }
    }
    return rc;
}

// source line 871
unsafe extern "C" fn __read_register(mut device: *mut iris_hfi_device, mut reg: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut base_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    __strict_check(device);
    if (!((*(device)).power_enabled)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: HFI Read register failed : Power is OFF\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        msm_cvp_res_handle_fatal_hw_error((*(device)).res, ((1 as i32)) != 0);
        return ((22 as i32)).wrapping_neg();
    }
    base_addr = (*((*(device)).cvp_hal_data)).register_base;
    rc = ((readl_relaxed((((base_addr).wrapping_offset((reg) as isize)) as *const core::ffi::c_void))) as i32);
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    {
        if (((msm_cvp_debug) & ((512 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Base addr: %pK, read from: %#x, value: %#x...\n\0".as_ptr()) as *const u8), get_debug_level_str((512 as i32)), base_addr, reg, rc) };
                }
            }
        }
    }
    return rc;
}

// source line 914
unsafe extern "C" fn __set_threshold_registers(mut device: *mut iris_hfi_device) {
    let mut version: u32 = ((__read_register(device, (((720896 as i32)) as u32))) as u32);
    { let __old = version; let __nv = (__old & ((((!((65535 as u64)))) as u32))); version = __nv; __nv };
    if ((version) != ((((809697280 as i32)) as u32))) {
        return;
    }
    if (__tzbsp_set_cvp_state((((2 as i32)) as u32))) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to restore threshold values\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
}

// source line 927
unsafe extern "C" fn __enter_cpu_noc_lpi(mut device: *mut iris_hfi_device, mut caller: u32) {
    let mut lpi_status: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut max_count: u32 = (((2000 as i32)) as u32);
    __write_register(device, (((851992 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((720988 as i32)) as u32), (((1 as i32)) as u32));
    '__kf_loop_1: while ((count) < (max_count)) {
        lpi_status = ((__read_register(device, (((720992 as i32)) as u32))) as u32);
        if (((((((((lpi_status) as u64)) & ((2 as u64)))) != 0) || ((((((lpi_status) as u64)) & ((4 as u64)))) != 0))) && ((!((((((lpi_status) as u64)) & ((1 as u64)))) != 0)))) {
            __write_register(device, (((720988 as i32)) as u32), (0 as u32));
            usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
            __write_register(device, (((851992 as i32)) as u32), (((1 as i32)) as u32));
            __write_register(device, (((720988 as i32)) as u32), (((1 as i32)) as u32));
            usleep_range((((1000 as i32)) as u64), (((1200 as i32)) as u64));
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        } else {
            break '__kf_loop_1;
        }
    }
    __write_register(device, (((720988 as i32)) as u32), (0 as u32));
    if ((count) == (max_count)) {
        let mut pc_ready: u32 = 0 as u32;
        let mut wfi_status: u32 = 0 as u32;
        wfi_status = ((__read_register(device, (((786448 as i32)) as u32))) as u32);
        pc_ready = ((__read_register(device, (((655436 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - %d, CPU Noc is not in LPI: %x %x %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__enter_cpu_noc_lpi\0".as_ptr()) as *const u8), caller, lpi_status, wfi_status, pc_ready) };
                    }
                }
            }
        }
        (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).print_sbm_regs).is_some())) { { (((*((*(device)).hal_ops)).print_sbm_regs).unwrap_unchecked())(device); } } else { { (0 as i32); } });
    } else {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - %d, CPU Noc is in LPI: lpi_status %x (count %d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__enter_cpu_noc_lpi\0".as_ptr()) as *const u8), caller, lpi_status, count) };
                }
            }
        }
    }
}

// source line 979
unsafe extern "C" fn __enter_core_noc_lpi(mut device: *mut iris_hfi_device, mut caller: u32) {
    let mut lpi_status: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut max_count: u32 = (((2000 as i32)) as u32);
    let mut val: u32 = (0 as u32);
    __write_register(device, (((106520 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((917512 as i32)) as u32), (((1 as i32)) as u32));
    '__kf_loop_1: while ((count) < (max_count)) {
        lpi_status = ((__read_register(device, (((917516 as i32)) as u32))) as u32);
        if (((((((((lpi_status) as u64)) & ((2 as u64)))) != 0) || ((((((lpi_status) as u64)) & ((4 as u64)))) != 0))) && ((!((((((lpi_status) as u64)) & ((1 as u64)))) != 0)))) {
            __write_register(device, (((917512 as i32)) as u32), (0 as u32));
            usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
            __write_register(device, (((106520 as i32)) as u32), (((1 as i32)) as u32));
            val = ((__read_register(device, (((106504 as i32)) as u32))) as u32);
            __write_register(device, (((106504 as i32)) as u32), ((((((val) as u64)) & ((!((3 as u64)))))) as u32));
            __write_register(device, (((917512 as i32)) as u32), (((1 as i32)) as u32));
            usleep_range((((1000 as i32)) as u64), (((1200 as i32)) as u64));
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        } else {
            break '__kf_loop_1;
        }
    }
    __write_register(device, (((917512 as i32)) as u32), (0 as u32));
    if ((count) == (max_count)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - %d, CORE Noc is not in LPI: lpi_status %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__enter_core_noc_lpi\0".as_ptr()) as *const u8), caller, lpi_status) };
                    }
                }
            }
        }
        (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).print_sbm_regs).is_some())) { { (((*((*(device)).hal_ops)).print_sbm_regs).unwrap_unchecked())(device); } } else { { (0 as i32); } });
    } else {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - %d, CORE Noc is in LPI: lpi_status %x (count %d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__enter_core_noc_lpi\0".as_ptr()) as *const u8), caller, lpi_status, count) };
                }
            }
        }
    }
}

// source line 1030
unsafe extern "C" fn __enter_video_ctl_noc_lpi(mut device: *mut iris_hfi_device, mut caller: u32) {
    let mut lpi_status: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut max_count: u32 = (((2000 as i32)) as u32);
    __write_register(device, (((917548 as i32)) as u32), (((1 as i32)) as u32));
    '__kf_loop_1: while ((count) < (max_count)) {
        lpi_status = ((__read_register(device, (((917552 as i32)) as u32))) as u32);
        if (((((((((lpi_status) as u64)) & ((2 as u64)))) != 0) || ((((((lpi_status) as u64)) & ((4 as u64)))) != 0))) && ((!((((((lpi_status) as u64)) & ((1 as u64)))) != 0)))) {
            __write_register(device, (((917548 as i32)) as u32), (0 as u32));
            usleep_range((((10 as i32)) as u64), (((20 as i32)) as u64));
            __write_register(device, (((917548 as i32)) as u32), (((1 as i32)) as u32));
            usleep_range((((1000 as i32)) as u64), (((1200 as i32)) as u64));
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        } else {
            break '__kf_loop_1;
        }
    }
    __write_register(device, (((917548 as i32)) as u32), (0 as u32));
    if ((count) == (max_count)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - %d, CVP_VIDEO_CTL Noc is not in LPI: lpi_status %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__enter_video_ctl_noc_lpi\0".as_ptr()) as *const u8), caller, lpi_status) };
                    }
                }
            }
        }
        (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).print_sbm_regs).is_some())) { { (((*((*(device)).hal_ops)).print_sbm_regs).unwrap_unchecked())(device); } } else { { (0 as i32); } });
    } else {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - %d, CVP_VIDEO_CTL Noc is in LPI: lpi_status %x (count %d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__enter_video_ctl_noc_lpi\0".as_ptr()) as *const u8), caller, lpi_status, count) };
                }
            }
        }
    }
}

// source line 1075
unsafe extern "C" fn __unvote_buses(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bus: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    '__lbl_err_unknown_device: {
        rc = (0 as i32);
        bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
        kfree(((((*(device)).bus_vote).data) as *const core::ffi::c_void));
        ((*(device)).bus_vote).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_bus_vote_data);
        ((*(device)).bus_vote).data_count = (0 as u32);
        {
            bus = ((((((*((*(device)).res)).bus_set).bus_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut bus_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bus; let __nv = (__old).wrapping_offset(1); bus = __nv; __nv }; }
                if !(((bus) < ((((((((*((*(device)).res)).bus_set).bus_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut bus_info)).wrapping_offset((((*((*(device)).res)).bus_set).count) as isize)))) { break '__kf_loop_1; }
                rc = cvp_set_bw(bus, (0 as u64));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed unvoting bus\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__unvote_buses\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    break '__lbl_err_unknown_device;
                }
            }
        }
    } // label: err_unknown_device
    return rc;
    0 as i32
}

// source line 1097
unsafe extern "C" fn __vote_buses(mut device: *mut iris_hfi_device, mut data: *mut cvp_bus_vote_data, mut num_data: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bus: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    let mut new_data: *mut cvp_bus_vote_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_bus_vote_data);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_no_mem: {
        '__lbl_no_data_count: {
            rc = (0 as i32);
            bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
            new_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_bus_vote_data);
            if (!((num_data) != 0)) {
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: No vote data available\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_no_data_count;
            } else {
                if (!(!(data).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid voting data\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
            }
            new_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((data) as *const core::ffi::c_void), ((((num_data) as u64)).wrapping_mul((20u64))), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((data) as *const core::ffi::c_void), ((((num_data) as u64)).wrapping_mul((20u64))), (3264 as u32));
}
_res } }) as *mut cvp_bus_vote_data);
            if (!(!(new_data).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Can't alloc memory to cache bus votes\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_err_no_mem;
            }
        } // label: no_data_count
        kfree(((((*(device)).bus_vote).data) as *const core::ffi::c_void));
        ((*(device)).bus_vote).data = new_data;
        ((*(device)).bus_vote).data_count = ((num_data) as u32);
        {
            bus = ((((((*((*(device)).res)).bus_set).bus_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut bus_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bus; let __nv = (__old).wrapping_offset(1); bus = __nv; __nv }; }
                if !(((bus) < ((((((((*((*(device)).res)).bus_set).bus_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut bus_info)).wrapping_offset((((*((*(device)).res)).bus_set).count) as isize)))) { break '__kf_loop_1; }
                if !(bus).is_null() {
                    rc = cvp_set_bw(bus, (((*((((&raw mut (*(bus)).range)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64));
                    if (rc) != 0 {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed voting bus %s to ab %u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(bus)).name, (((*((((&raw mut (*(bus)).range)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul((((1000 as i32)) as u32)))) };
                                }
                            }
                        }
                    }
                }
            }
        }
    } // label: err_no_mem
    return rc;
    0 as i32
}

// source line 1138
unsafe extern "C" fn iris_hfi_vote_buses(mut dev: *mut core::ffi::c_void, mut bus: *mut bus_info, mut bw: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut device: *mut iris_hfi_device = ((dev) as *mut iris_hfi_device);
    if (!(!(device).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    rc = cvp_set_bw(bus, bw);
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 1153
unsafe extern "C" fn __core_set_resource(mut device: *mut iris_hfi_device, mut resource_hdr: *mut cvp_resource_hdr, mut resource_value: *mut core::ffi::c_void) -> i32 {
    let mut pkt: *mut cvp_hfi_cmd_sys_set_resource_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_set_resource_packet);
    let mut res_sc_info: *mut cvp_hfi_resource_syscache_info_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_resource_syscache_info_type);
    let mut rc: i32 = 0 as i32;
    let mut pkt_size: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_create_pkt: {
        rc = (0 as i32);
        pkt_size = (0 as i32);
        if (((((!(!(device).is_null()))) || ((!(!(resource_hdr).is_null()))))) || ((!(!(resource_value).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: set_res: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        res_sc_info = ((resource_value) as *mut cvp_hfi_resource_syscache_info_type);
        if (((((*(resource_hdr)).resource_id) == ((((1 as i32)) as u32)))) && ((((*(res_sc_info)).num_entries) > ((0 as u32))))) {
            pkt_size = (((((20 as u64)).wrapping_add((((8u64)).wrapping_mul((((*(res_sc_info)).num_entries) as u64)))))) as i32);
        } else {
            pkt_size = (((20 as u64)) as i32);
        }
        pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pkt_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pkt_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hfi_cmd_sys_set_resource_packet);
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).sys_set_resource).is_some())) { (((*((*(device)).pkt_ops)).sys_set_resource).unwrap_unchecked())(pkt, resource_hdr, resource_value) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: set_res: failed to create packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_create_pkt;
        }
        rc = __iface_cmdq_write(device, ((pkt) as *mut core::ffi::c_void));
        if (rc) != 0 {
            rc = ((39 as i32)).wrapping_neg();
        }
    } // label: err_create_pkt
    kfree(((pkt) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1195
unsafe extern "C" fn __core_release_resource(mut device: *mut iris_hfi_device, mut resource_hdr: *mut cvp_resource_hdr) -> i32 {
    let mut pkt: *mut cvp_hfi_cmd_sys_release_resource_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_release_resource_packet);
    let mut packet: [u8; 100] = core::mem::zeroed::<[u8; 100]>();
    let mut rc: i32 = 0 as i32;
    '__lbl_err_create_pkt: {
        rc = (0 as i32);
        if (((!(!(device).is_null()))) || ((!(!(resource_hdr).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: release_res: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        pkt = (((((&raw mut (packet))) as *mut u8)) as *mut cvp_hfi_cmd_sys_release_resource_packet);
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).sys_release_resource).is_some())) { (((*((*(device)).pkt_ops)).sys_release_resource).unwrap_unchecked())(pkt, resource_hdr) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: release_res: failed to create packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_create_pkt;
        }
        rc = __iface_cmdq_write(device, ((pkt) as *mut core::ffi::c_void));
        if (rc) != 0 {
            rc = ((39 as i32)).wrapping_neg();
        }
    } // label: err_create_pkt
    return rc;
    0 as i32
}

// source line 1225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __tzbsp_set_cvp_state(mut state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = qcom_scm_set_remote_state(state, (((26 as i32)) as u32));
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Set state %d, resp %d\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), state, rc) };
                }
            }
        }
    }
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed qcom_scm_set_remote_state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                    }
                }
            }
        }
        return rc;
    }
    return (0 as i32);
}

// source line 1253
#[inline(always)]
unsafe extern "C" fn check_tensilica_in_reset(mut device: *mut iris_hfi_device) {
    let mut xtss_reset_ro: u32 = (((1 as i32)) as u32);
    xtss_reset_ro = ((__read_register(device, (((786464 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: tensilica xtss_reset_ro %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), xtss_reset_ro) };
                }
            }
        }
    }
}

// source line 1327
#[inline(always)]
unsafe extern "C" fn __boot_firmware(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctrl_init_val: u32 = (0 as u32);
    let mut ctrl_status: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut max_tries: u32 = (((5000 as i32)) as u32);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"__boot_firmware\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    if ((if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).enable_hw_power_collapse).is_some())) { (((*((*(device)).hal_ops)).enable_hw_power_collapse).unwrap_unchecked())(device) } else { (0 as i32) })) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enabled inter-frame PC\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    ctrl_init_val = (((1 as u64)) as u32);
    __write_register(device, (((655432 as i32)) as u32), ctrl_init_val);
    '__kf_loop_1: while (((!((((ctrl_status) & ((((1 as i32)) as u32)))) != 0))) && (((count) < (max_tries)))) {
        ctrl_status = ((__read_register(device, (((655436 as i32)) as u32))) as u32);
        if ((((ctrl_status) & ((((254 as i32)) as u32)))) == ((((4 as i32)) as u32))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: invalid setting for UC_REGION\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((61 as i32)).wrapping_neg();
            break '__kf_loop_1;
        }
        usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    if (!((((ctrl_status) & ((((1 as i32)) as u32)))) != 0)) {
        ctrl_init_val = ((__read_register(device, (((655432 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to boot FW status: %x %x %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ctrl_status, ctrl_init_val, (((((((&raw const (boot_states))) as *mut [u8; 32])).wrapping_offset((((((ctrl_status) >> (((9 as i32)) as u32))) & ((((63 as i32)) as u32)))) as isize))) as *const u8)) };
                    }
                }
            }
        }
        check_tensilica_in_reset(device);
        rc = ((19 as i32)).wrapping_neg();
    }
    __write_register(device, (((655688 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((655720 as i32)) as u32), (0 as u32));
    trace_tracing_mark_write((*(get_current())).tgid, ((b"__boot_firmware\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
}

// source line 1393
unsafe extern "C" fn iris_hfi_resume(mut dev: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut device: *mut iris_hfi_device = ((dev) as *mut iris_hfi_device);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_resume\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Resuming Iris\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    rc = __resume(device);
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 1412
unsafe extern "C" fn iris_hfi_suspend(mut dev: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut device: *mut iris_hfi_device = ((dev) as *mut iris_hfi_device);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_suspend\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!((*((*(device)).res)).sw_power_collapsible)) {
            return ((524 as i32)).wrapping_neg();
        }
    }
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Suspending Iris\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    rc = __power_collapse(device, ((1 as i32)) != 0);
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Iris is busy\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"iris_hfi_suspend\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        rc = ((16 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    if (!((rc) != 0)) {
        cancel_delayed_work((((&raw mut (iris_hfi_pm_work))) as *mut delayed_work));
    }
    return rc;
}

// source line 1440
unsafe extern "C" fn cvp_dump_csr(mut dev: *mut iris_hfi_device) {
    let mut reg: u32 = 0 as u32;
    if (!(!(dev).is_null())) {
        return;
    }
    if (((!((*(dev)).power_enabled))) || (((((*(dev)).reg_dumped) as i32)) != 0)) {
        return;
    }
    reg = ((__read_register(dev, (((786448 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_WRAPPER_CPU_STATUS: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((655436 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CPU_CS_SCIACMDARG0: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((720908 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_WRAPPER_INTR_STATUS: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((655696 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CPU_CS_H2ASOFTINT: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((655384 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CPU_CS_A2HSOFTINT: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    if (!(((if ((((!(dev).is_null()) && (!((*(dev)).hal_ops).is_null()))) && (((*((*(dev)).hal_ops)).check_ctl_power_on).is_some())) { (((*((*(dev)).hal_ops)).check_ctl_power_on).unwrap_unchecked())(dev) } else { (0 as i32) })) != 0)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP control power on\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
    } else {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP control power off\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    reg = ((__read_register(dev, (((720976 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_WRAPPER_CPU_CLOCK_CONFIG: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((721032 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_WRAPPER_CORE_CLOCK_CONFIG: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    (if ((((!(dev).is_null()) && (!((*(dev)).hal_ops).is_null()))) && (((*((*(dev)).hal_ops)).dump_noc_regs).is_some())) { { (((*((*(dev)).hal_ops)).dump_noc_regs).unwrap_unchecked())(dev); } } else { { (0 as i32); } });
    (*(dev)).reg_dumped = ((1 as i32)) != 0;
}

// source line 1477
unsafe extern "C" fn iris_hfi_flush_debug_queue(mut dev: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    '__lbl_exit: {
        rc = (0 as i32);
        device = ((dev) as *mut iris_hfi_device);
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_flush_debug_queue\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
        if (!((*(device)).power_enabled)) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: iris power off\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"iris_hfi_flush_debug_queue\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        cvp_dump_csr(device);
        __flush_debug_queue(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    } // label: exit
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1501
unsafe extern "C" fn iris_hfi_scale_clocks(mut dev: *mut core::ffi::c_void, mut freq: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    '__lbl_exit: {
        rc = (0 as i32);
        device = ((dev) as *mut iris_hfi_device);
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid args: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
        if (__resume(device)) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Resume from power collapse failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = msm_cvp_set_clocks_impl(device, freq);
    } // label: exit
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1527
unsafe extern "C" fn __iface_cmdq_write_relaxed(mut device: *mut iris_hfi_device, mut pkt: *mut core::ffi::c_void, mut requires_interrupt: *mut bool) -> i32 {
    let mut q_info: *mut cvp_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_iface_q_info);
    let mut cmd_packet: *mut cvp_hal_cmd_pkt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_cmd_pkt_hdr);
    let mut result: i32 = 0 as i32;
    '__lbl_err_q_null: {
        '__lbl_err_q_write: {
            result = ((7 as i32)).wrapping_neg();
            if (((!(!(device).is_null()))) || ((!(!(pkt).is_null())))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            __strict_check(device);
            if (!(__core_in_valid_state(device))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - fw not in init state\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__iface_cmdq_write_relaxed\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_err_q_null;
            }
            cmd_packet = ((pkt) as *mut cvp_hal_cmd_pkt_hdr);
            (*(device)).last_packet_type = (*(cmd_packet)).packet_type;
            q_info = (((((((&raw mut (*(device)).iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cvp_iface_q_info);
            if (!(!(q_info).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cannot write to shared Q's\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_q_null;
            }
            if (!(!(((*(q_info)).q_array).align_virtual_addr).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cannot write to shared CMD Q's\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                result = ((61 as i32)).wrapping_neg();
                break '__lbl_err_q_null;
            }
            if (__resume(device)) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Power on failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__iface_cmdq_write_relaxed\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_err_q_write;
            }
            if (!((__write_queue(q_info, ((pkt) as *mut u8), requires_interrupt)) != 0)) {
                if (*((*(device)).res)).sw_power_collapsible {
                    cancel_delayed_work((((&raw mut (iris_hfi_pm_work))) as *mut delayed_work));
                    if (!(queue_delayed_work((*(device)).iris_pm_workq, (((&raw mut (iris_hfi_pm_work))) as *mut delayed_work), msecs_to_jiffies((*((*(device)).res)).msm_cvp_pwr_collapse_delay)))) {
                        {
                            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: PM work already scheduled\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                                    }
                                }
                            }
                        }
                    }
                }
                result = (0 as i32);
            } else {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: __iface_cmdq_write: queue full\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
            }
        } // label: err_q_write
    } // label: err_q_null
    return result;
    0 as i32
}

// source line 1594
unsafe extern "C" fn __iface_cmdq_write(mut device: *mut iris_hfi_device, mut pkt: *mut core::ffi::c_void) -> i32 {
    let mut needs_interrupt: bool = ((0 as i32)) != 0;
    let mut cmd_hdr: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut rc: i32 = __iface_cmdq_write_relaxed(device, pkt, (((&raw mut (needs_interrupt))) as *mut bool));
    if (((!((rc) != 0))) && ((((needs_interrupt) as i32)) != 0)) {
        rc = (0 as i32);
        if ((if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).check_ctl_power_on).is_some())) { (((*((*(device)).hal_ops)).check_ctl_power_on).unwrap_unchecked())(device) } else { (0 as i32) })) != 0 {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s power off, don't access reg\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__iface_cmdq_write\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        __write_register(device, (((655696 as i32)) as u32), (((1 as i32)) as u32));
    }
    cmd_hdr = ((pkt) as *mut cvp_hfi_cmd_session_hdr);
    { if ((((((((msm_cvp_debug) & ((65536 as i32)))) == ((65536 as i32)))) && (((core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32)) > ((((67178496 as i32)) as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).size)) as *const u32)) as u64)) >= ((44u64))))) {
    let mut aon_cycles: u64 = (0 as u64);
    let mut sess_id: u32 = (0 as u32);
    let mut pkt_id: u32 = (0 as u32);
    let mut stream_id: u32 = (0 as u32);
    let mut t_id: u32 = (0 as u32);
    let mut ktid: u64 = (0 as u64);
    sess_id = core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).session_id)) as *const u32);
    pkt_id = core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32);
    stream_id = core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).stream_idx)) as *const u32);
    t_id = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32);
    aon_cycles = get_aon_time();
    ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
    trace_tracing_eva_frame_from_sw(aon_cycles, ((b"EVA_KMD_FWD_END\0".as_ptr()) as *const u8), sess_id, stream_id, pkt_id, t_id, ktid);
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: tracing_eva_frame_from_sw: AON_TIMESTAMP: %llu %s session_id = 0x%x stream_id = 0x%x packet_id = 0x%x transaction_id = 0x%x ktid = 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), aon_cycles, ((b"EVA_KMD_FWD_END\0".as_ptr()) as *mut u8), sess_id, stream_id, pkt_id, t_id, ktid) };
                }
            }
        }
    }
}
 };
    return rc;
}

// source line 1617
unsafe extern "C" fn __iface_msgq_read(mut device: *mut iris_hfi_device, mut pkt: *mut core::ffi::c_void) -> i32 {
    let mut tx_req_is_set: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut q_info: *mut cvp_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_iface_q_info);
    '__lbl_read_error_null: {
        tx_req_is_set = (0 as u32);
        rc = (0 as i32);
        if (!(!(pkt).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        __strict_check(device);
        if (!(__core_in_valid_state(device))) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - fw not in init state\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__iface_msgq_read\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_read_error_null;
        }
        q_info = (((((((&raw mut (*(device)).iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((1 as i32)) as isize))) as *mut cvp_iface_q_info);
        if ((((*(q_info)).q_array).align_virtual_addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cannot read from shared MSG Q's\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((61 as i32)).wrapping_neg();
            break '__lbl_read_error_null;
        }
        if (!((__read_queue(q_info, ((pkt) as *mut u8), (((&raw mut (tx_req_is_set))) as *mut u32))) != 0)) {
            if (tx_req_is_set) != 0 {
                if ((if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).check_ctl_power_on).is_some())) { (((*((*(device)).hal_ops)).check_ctl_power_on).unwrap_unchecked())(device) } else { (0 as i32) })) != 0 {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s power off, don't access reg\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__iface_msgq_read\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                __write_register(device, (((655696 as i32)) as u32), (((1 as i32)) as u32));
            }
            rc = (0 as i32);
        } else {
            rc = ((61 as i32)).wrapping_neg();
        }
    } // label: read_error_null
    return rc;
    0 as i32
}

// source line 1661
unsafe extern "C" fn __iface_dbgq_read(mut device: *mut iris_hfi_device, mut pkt: *mut core::ffi::c_void) -> i32 {
    let mut tx_req_is_set: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut q_info: *mut cvp_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_iface_q_info);
    '__lbl_dbg_error_null: {
        tx_req_is_set = (0 as u32);
        rc = (0 as i32);
        if (!(!(pkt).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        __strict_check(device);
        q_info = (((((((&raw mut (*(device)).iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((2 as i32)) as isize))) as *mut cvp_iface_q_info);
        if ((((*(q_info)).q_array).align_virtual_addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cannot read from shared DBG Q's\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((61 as i32)).wrapping_neg();
            break '__lbl_dbg_error_null;
        }
        if (!((__read_queue(q_info, ((pkt) as *mut u8), (((&raw mut (tx_req_is_set))) as *mut u32))) != 0)) {
            if (tx_req_is_set) != 0 {
                if ((if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).check_ctl_power_on).is_some())) { (((*((*(device)).hal_ops)).check_ctl_power_on).unwrap_unchecked())(device) } else { (0 as i32) })) != 0 {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s power off, don't access reg\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__iface_dbgq_read\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                __write_register(device, (((655696 as i32)) as u32), (((1 as i32)) as u32));
            }
            rc = (0 as i32);
        } else {
            rc = ((61 as i32)).wrapping_neg();
        }
    } // label: dbg_error_null
    return rc;
    0 as i32
}

// source line 1698
unsafe extern "C" fn __set_queue_hdr_defaults(mut q_hdr: *mut cvp_hfi_queue_header) {
    (*(q_hdr)).qhdr_status = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_type = (((16842752 as i32)) as u32);
    (*(q_hdr)).qhdr_q_size = (((204800 as i32)) as u32);
    (*(q_hdr)).qhdr_pkt_size = (0 as u32);
    (*(q_hdr)).qhdr_rx_wm = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_tx_wm = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_rx_req = (((1 as i32)) as u32);
    (*(q_hdr)).qhdr_tx_req = (0 as u32);
    (*(q_hdr)).qhdr_rx_irq_status = (0 as u32);
    (*(q_hdr)).qhdr_tx_irq_status = (0 as u32);
    (*(q_hdr)).qhdr_read_idx = (0 as u32);
    (*(q_hdr)).qhdr_write_idx = (0 as u32);
}

// source line 1744
unsafe extern "C" fn __interface_dsp_queues_init(mut dev: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut iface_q: *mut cvp_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_iface_q_info);
    let mut offset: i32 = 0 as i32;
    let mut fw_bias: u64 = 0 as u64;
    let mut q_size: u64 = 0 as u64;
    let mut mem_data: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut kvaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dma_handle: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut count: i32 = 0 as i32;
    let mut max_retries: i32 = 0 as i32;
    '__lbl_fail_dma_alloc: {
        '__lbl_fail_dma_map: {
            rc = (0 as i32);
            offset = (0 as i32);
            fw_bias = (0 as u64);
            count = (0 as i32);
            max_retries = (10 as i32);
            q_size = (3145728 as u64);
            mem_data = (((&raw mut ((*(dev)).dsp_iface_q_table).mem_data)) as *mut msm_cvp_smem);
            if !((*(mem_data)).kvaddr).is_null() {
                memset((*(mem_data)).kvaddr, (0 as i32), q_size);
                cvp_dsp_init_hfi_queue_hdr(dev);
                return (0 as i32);
            }
            '__kf_loop_1: while ((count) < (max_retries)) {
                kvaddr = dma_alloc_coherent(((*((*(dev)).res)).mem_cdsp).dev, q_size, (((&raw mut (dma_handle))) as *mut u64), (3264 as u32));
                if IS_ERR_OR_NULL(((kvaddr) as *const core::ffi::c_void)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed dma allocation, retry %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__interface_dsp_queues_init\0".as_ptr()) as *const u8), count) };
                                }
                            }
                        }
                    }
                    usleep_range((((100000 as i32)) as u64), (((105000 as i32)) as u64));
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                } else {
                    {
                        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: DMA Allocation success\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), ((b"__interface_dsp_queues_init\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    break '__kf_loop_1;
                }
            }
            if IS_ERR_OR_NULL(((kvaddr) as *const core::ffi::c_void)) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed dma allocation\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__interface_dsp_queues_init\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_fail_dma_alloc;
            }
            cb = msm_cvp_smem_get_context_bank((*(dev)).res, (((8 as i32)) as u32));
            if (!(!(cb).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to get DSP context bank\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__interface_dsp_queues_init\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_fail_dma_map;
            }
            iova = dma_map_single_attrs((*(cb)).dev, phys_to_virt(dma_handle), q_size, (0 as u32), (0 as u64));
            if (dma_mapping_error((*(cb)).dev, iova)) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed dma mapping\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__interface_dsp_queues_init\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_fail_dma_map;
            }
            {
                if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: kvaddr %pK dma_handle %#llx iova %#llx size %zd\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"__interface_dsp_queues_init\0".as_ptr()) as *const u8), kvaddr, dma_handle, iova, q_size) };
                        }
                    }
                }
            }
            memset(((mem_data) as *mut core::ffi::c_void), (0 as i32), (128u64));
            (*(mem_data)).kvaddr = kvaddr;
            (*(mem_data)).device_addr = ((iova) as u32);
            (*(mem_data)).dma_handle = dma_handle;
            (*(mem_data)).size = ((q_size) as u32);
            ((*(mem_data)).mapping_info).cb_info = ((cb) as *mut core::ffi::c_void);
            if (!(is_iommu_present((*(dev)).res))) {
                fw_bias = (*((*(dev)).cvp_hal_data)).firmware_base;
            }
            ((*(dev)).dsp_iface_q_table).align_virtual_addr = ((kvaddr) as *mut u8);
            ((*(dev)).dsp_iface_q_table).align_device_addr = ((((iova).wrapping_sub(fw_bias))) as u32);
            ((*(dev)).dsp_iface_q_table).mem_size = (((456 as u64)) as u32);
            offset = ((((*(dev)).dsp_iface_q_table).mem_size) as i32);
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                    iface_q = (((((((&raw mut (*(dev)).dsp_iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset((i) as isize))) as *mut cvp_iface_q_info);
                    ((*(iface_q)).q_array).align_device_addr = ((((((iova).wrapping_add(((offset) as u64)))).wrapping_sub(fw_bias))) as u32);
                    ((*(iface_q)).q_array).align_virtual_addr = (((((kvaddr) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut u8);
                    ((*(iface_q)).q_array).mem_size = (((819200 as i32)) as u32);
                    { let __old = offset; let __nv = __old.wrapping_add(((((*(iface_q)).q_array).mem_size) as i32)); offset = __nv; __nv };
                    {
                        spinlock_check((((&raw mut (*(iface_q)).hfi_lock)) as *mut spinlock));
                        (*((((&raw mut (*(iface_q)).hfi_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                    }
                }
            }
            cvp_dsp_init_hfi_queue_hdr(dev);
            return rc;
        } // label: fail_dma_map
        dma_free_coherent(((*((*(dev)).res)).mem_cdsp).dev, q_size, kvaddr, dma_handle);
    } // label: fail_dma_alloc
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 1841
unsafe extern "C" fn __interface_queues_release(mut device: *mut iris_hfi_device) {
}

// source line 1902
unsafe extern "C" fn __get_qdss_iommu_virtual_addr(mut dev: *mut iris_hfi_device, mut mem_map: *mut cvp_hfi_mem_map, mut domain: *mut iommu_domain) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut iova: u64 = (((2147487744 as u32)) as u64);
    let mut num_entries: i32 = ((*((*(dev)).res)).qdss_addr_set).count;
    let mut qdss_addr_tbl: *mut addr_range = ((*((*(dev)).res)).qdss_addr_set).addr_tbl;
    if (!((num_entries) != 0)) {
        return ((61 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_entries))) { break '__kf_loop_1; }
            if !(domain).is_null() {
                rc = cvp_iommu_map(domain, iova, ((((*(qdss_addr_tbl).wrapping_offset((i) as isize))).start) as u64), ((((*(qdss_addr_tbl).wrapping_offset((i) as isize))).size) as u64), (3 as i32));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: IOMMU QDSS mapping failed for addr %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((*(qdss_addr_tbl).wrapping_offset((i) as isize))).start) };
                                }
                            }
                        }
                    }
                    rc = ((12 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
            } else {
                iova = ((((*(qdss_addr_tbl).wrapping_offset((i) as isize))).start) as u64);
            }
            ((*(mem_map).wrapping_offset((i) as isize))).virtual_addr = ((iova) as u32);
            ((*(mem_map).wrapping_offset((i) as isize))).physical_addr = ((*(qdss_addr_tbl).wrapping_offset((i) as isize))).start;
            ((*(mem_map).wrapping_offset((i) as isize))).size = ((*(qdss_addr_tbl).wrapping_offset((i) as isize))).size;
            ((*(mem_map).wrapping_offset((i) as isize))).attr = (0 as u32);
            { let __old = iova; let __nv = __old.wrapping_add(((((*(mem_map).wrapping_offset((i) as isize))).size) as u64)); iova = __nv; __nv };
        }
    }
    if ((i) < (num_entries)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: QDSS mapping failed, Freeing other entries %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), i) };
                    }
                }
            }
        }
        {
            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((!(domain).is_null()) && (((i) >= ((0 as i32)))))) { break '__kf_loop_2; }
                iommu_unmap(domain, ((((*(mem_map).wrapping_offset((i) as isize))).virtual_addr) as u64), ((((*(mem_map).wrapping_offset((i) as isize))).size) as u64));
            }
        }
    }
    return rc;
}

// source line 1954
unsafe extern "C" fn __setup_ucregion_memory_map(mut device: *mut iris_hfi_device) {
    __write_register(device, (((655460 as i32)) as u32), ((*(device)).iface_q_table).align_device_addr);
    __write_register(device, (((655464 as i32)) as u32), (((4194304 as u64)) as u32));
    __write_register(device, (((655444 as i32)) as u32), ((*(device)).iface_q_table).align_device_addr);
    __write_register(device, (((655440 as i32)) as u32), (((1 as i32)) as u32));
    if (((*(device)).sfr).align_device_addr) != 0 {
        __write_register(device, (((655452 as i32)) as u32), ((*(device)).sfr).align_device_addr);
    }
    if (((*(device)).qdss).align_device_addr) != 0 {
        __write_register(device, (((655456 as i32)) as u32), ((*(device)).qdss).align_device_addr);
    }
    (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).setup_dsp_uc_memmap).is_some())) { { (((*((*(device)).hal_ops)).setup_dsp_uc_memmap).unwrap_unchecked())(device); } } else { { (0 as i32); } });
}

// source line 1975
unsafe extern "C" fn __hfi_queue_init(mut dev: *mut iris_hfi_device) {
    let mut i: i32 = 0 as i32;
    let mut offset: i32 = (0 as i32);
    let mut q_tbl_hdr: *mut cvp_hfi_queue_table_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_queue_table_header);
    let mut iface_q: *mut cvp_iface_q_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_iface_q_info);
    let mut q_hdr: *mut cvp_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_queue_header);
    if (!(!(dev).is_null())) {
        return;
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*(dev)).iface_q_table).mem_size) as i32)); offset = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            iface_q = (((((((&raw mut (*(dev)).iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset((i) as isize))) as *mut cvp_iface_q_info);
            ((*(iface_q)).q_array).align_device_addr = ((((*(dev)).iface_q_table).align_device_addr).wrapping_add(((offset) as u32)));
            ((*(iface_q)).q_array).align_virtual_addr = (((*(dev)).iface_q_table).align_virtual_addr).wrapping_offset((offset) as isize);
            ((*(iface_q)).q_array).mem_size = (((819200 as i32)) as u32);
            { let __old = offset; let __nv = __old.wrapping_add(((((*(iface_q)).q_array).mem_size) as i32)); offset = __nv; __nv };
            (*(iface_q)).q_hdr = ((((((*(dev)).iface_q_table).align_virtual_addr).wrapping_offset(((288u64)) as isize)).wrapping_offset((((((i) as u64)).wrapping_mul((56u64)))) as isize)) as *mut core::ffi::c_void);
            __set_queue_hdr_defaults((((*(iface_q)).q_hdr) as *mut cvp_hfi_queue_header));
            {
                spinlock_check((((&raw mut (*(iface_q)).hfi_lock)) as *mut spinlock));
                (*((((&raw mut (*(iface_q)).hfi_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
        }
    }
    q_tbl_hdr = ((((*(dev)).iface_q_table).align_virtual_addr) as *mut cvp_hfi_queue_table_header);
    (*(q_tbl_hdr)).qtbl_version = (0 as u32);
    (*(q_tbl_hdr)).device_addr = ((dev) as *mut core::ffi::c_void);
    sized_strscpy((((&raw mut (*(q_tbl_hdr)).name)) as *mut u8), ((b"msm_cvp\0".as_ptr()) as *const u8), (256 as u64));
    (*(q_tbl_hdr)).qtbl_size = (((456 as u64)) as u32);
    (*(q_tbl_hdr)).qtbl_qhdr0_offset = (((288u64)) as u32);
    (*(q_tbl_hdr)).qtbl_qhdr_size = (((56u64)) as u32);
    (*(q_tbl_hdr)).qtbl_num_q = (((3 as i32)) as u32);
    (*(q_tbl_hdr)).qtbl_num_active_q = (((3 as i32)) as u32);
    iface_q = (((((((&raw mut (*(dev)).iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cvp_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut cvp_hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    iface_q = (((((((&raw mut (*(dev)).iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((1 as i32)) as isize))) as *mut cvp_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut cvp_hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    iface_q = (((((((&raw mut (*(dev)).iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((2 as i32)) as isize))) as *mut cvp_iface_q_info);
    q_hdr = (((*(iface_q)).q_hdr) as *mut cvp_hfi_queue_header);
    (*(q_hdr)).qhdr_start_addr = ((*(iface_q)).q_array).align_device_addr;
    { let __lp = ((&raw mut (*(q_hdr)).qhdr_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    (*(q_hdr)).qhdr_rx_req = (0 as u32);
}

// source line 2051
unsafe extern "C" fn __sfr_init(mut dev: *mut iris_hfi_device) {
    let mut vsfr: *mut cvp_hfi_sfr_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_sfr_struct);
    if (!(!(dev).is_null())) {
        return;
    }
    vsfr = ((((*(dev)).sfr).align_virtual_addr) as *mut cvp_hfi_sfr_struct);
    if !(vsfr).is_null() {
        (*(vsfr)).bufSize = (((1048576 as i32)) as u32);
    }
}

// source line 2064
unsafe extern "C" fn __interface_queues_init(mut dev: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut qdss: *mut cvp_hfi_mem_map_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_mem_map_table);
    let mut mem_map: *mut cvp_hfi_mem_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_mem_map);
    let mut mem_addr: *mut cvp_mem_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_mem_addr);
    let mut num_entries: i32 = 0 as i32;
    let mut fw_bias: u64 = 0 as u64;
    let mut q_size: u64 = 0 as u64;
    let mut mem_map_table_base_addr: u64 = 0 as u64;
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    '__lbl_fail_alloc_queue: {
        '__lbl_dsp_hfi_queue_init: {
            '__lbl_sfr_init: {
                '__lbl_hfi_queue_init: {
                    rc = (0 as i32);
                    num_entries = ((*((*(dev)).res)).qdss_addr_set).count;
                    fw_bias = (0 as u64);
                    q_size = (3141632 as u64);
                    mem_addr = (((&raw mut (*(dev)).mem_addr)) as *mut cvp_mem_addr);
                    if (!(is_iommu_present((*(dev)).res))) {
                        fw_bias = (*((*(dev)).cvp_hal_data)).firmware_base;
                    }
                    if !(((*(dev)).iface_q_table).align_virtual_addr).is_null() {
                        memset(((((*(dev)).iface_q_table).align_virtual_addr) as *mut core::ffi::c_void), (0 as i32), q_size);
                        break '__lbl_hfi_queue_init;
                    }
                    rc = __smem_alloc(dev, mem_addr, ((q_size) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: iface_q_table_alloc_fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_alloc_queue;
                    }
                    ((*(dev)).iface_q_table).align_virtual_addr = (*(mem_addr)).align_virtual_addr;
                    ((*(dev)).iface_q_table).align_device_addr = (((((((*(mem_addr)).align_device_addr) as u64)).wrapping_sub(fw_bias))) as u32);
                    ((*(dev)).iface_q_table).mem_size = (((456 as u64)) as u32);
                    ((*(dev)).iface_q_table).mem_data = (*(mem_addr)).mem_data;
                } // label: hfi_queue_init
                __hfi_queue_init(dev);
                if !(((*(dev)).sfr).align_virtual_addr).is_null() {
                    memset(((((*(dev)).sfr).align_virtual_addr) as *mut core::ffi::c_void), (0 as i32), (((1048576 as i32)) as u64));
                    break '__lbl_sfr_init;
                }
                rc = __smem_alloc(dev, mem_addr, (((1048576 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: sfr_alloc_fail: SFR not will work\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                                }
                            }
                        }
                    }
                    ((*(dev)).sfr).align_device_addr = (0 as u32);
                } else {
                    ((*(dev)).sfr).align_device_addr = (((((((*(mem_addr)).align_device_addr) as u64)).wrapping_sub(fw_bias))) as u32);
                    ((*(dev)).sfr).align_virtual_addr = (*(mem_addr)).align_virtual_addr;
                    ((*(dev)).sfr).mem_size = (((1048576 as i32)) as u32);
                    ((*(dev)).sfr).mem_data = (*(mem_addr)).mem_data;
                }
            } // label: sfr_init
            __sfr_init(dev);
            if !(((*(dev)).qdss).align_virtual_addr).is_null() {
                break '__lbl_dsp_hfi_queue_init;
            }
            if (((((msm_cvp_fw_debug_mode) & ((2 as i32)))) != 0) && ((num_entries) != 0)) {
                rc = __smem_alloc(dev, mem_addr, (((4096 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: qdss_alloc_fail: QDSS messages logging will not work\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                                }
                            }
                        }
                    }
                    ((*(dev)).qdss).align_device_addr = (0 as u32);
                } else {
                    ((*(dev)).qdss).align_device_addr = (((((((*(mem_addr)).align_device_addr) as u64)).wrapping_sub(fw_bias))) as u32);
                    ((*(dev)).qdss).align_virtual_addr = (*(mem_addr)).align_virtual_addr;
                    ((*(dev)).qdss).mem_size = (((4096 as i32)) as u32);
                    ((*(dev)).qdss).mem_data = (*(mem_addr)).mem_data;
                }
            }
            if !(((*(dev)).qdss).align_virtual_addr).is_null() {
                qdss = ((((*(dev)).qdss).align_virtual_addr) as *mut cvp_hfi_mem_map_table);
                (*(qdss)).mem_map_num_entries = ((num_entries) as u32);
                mem_map_table_base_addr = ((((((*(dev)).qdss).align_device_addr) as u64)).wrapping_add((8u64)));
                (*(qdss)).mem_map_table_base_addr = ((mem_map_table_base_addr) as u32);
                mem_map = (((qdss).wrapping_offset(((1 as i32)) as isize)) as *mut cvp_hfi_mem_map);
                cb = msm_cvp_smem_get_context_bank((*(dev)).res, (0 as u32));
                if (!(!(cb).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to get context bank\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__interface_queues_init\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = __get_qdss_iommu_virtual_addr(dev, mem_map, (*(cb)).domain);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: IOMMU mapping failed, Freeing qdss memdata\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    __smem_free(dev, (((&raw mut ((*(dev)).qdss).mem_data)) as *mut msm_cvp_smem));
                    ((*(dev)).qdss).align_virtual_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    ((*(dev)).qdss).align_device_addr = (0 as u32);
                }
            }
        } // label: dsp_hfi_queue_init
        rc = __interface_dsp_queues_init(dev);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: dsp_queues_init failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_fail_alloc_queue;
        }
        __setup_ucregion_memory_map(dev);
        return (0 as i32);
    } // label: fail_alloc_queue
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 2180
unsafe extern "C" fn __sys_set_debug(mut device: *mut iris_hfi_device, mut debug: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_set_property_packet);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_set_debug: {
        rc = (0 as i32);
        pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hfi_cmd_sys_set_property_packet);
        if (!(!(pkt).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to allocate memory for sys set property packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).sys_debug_config).is_some())) { (((*((*(device)).pkt_ops)).sys_debug_config).unwrap_unchecked())(pkt, debug) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Debug mode setting to FW failed %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                        }
                    }
                }
            }
            rc = ((39 as i32)).wrapping_neg();
            break '__lbl_fail_set_debug;
        }
        if (__iface_cmdq_write(device, ((pkt) as *mut core::ffi::c_void))) != 0 {
            rc = ((39 as i32)).wrapping_neg();
            break '__lbl_fail_set_debug;
        }
    } // label: fail_set_debug
    kfree(((pkt) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 2208
unsafe extern "C" fn __sys_set_idle_indicator(mut device: *mut iris_hfi_device, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_set_property_packet);
    pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hfi_cmd_sys_set_property_packet);
    rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).sys_set_idle_indicator).is_some())) { (((*((*(device)).pkt_ops)).sys_set_idle_indicator).unwrap_unchecked())(pkt, ((enable) as u32)) } else { (0 as i32) });
    if (__iface_cmdq_write(device, ((pkt) as *mut core::ffi::c_void))) != 0 {
        kfree(((pkt) as *const core::ffi::c_void));
        return ((39 as i32)).wrapping_neg();
    }
    kfree(((pkt) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 2226
unsafe extern "C" fn __sys_set_coverage(mut device: *mut iris_hfi_device, mut mode: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_set_property_packet);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_set_coverage: {
        rc = (0 as i32);
        pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hfi_cmd_sys_set_property_packet);
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).sys_coverage_config).is_some())) { (((*((*(device)).pkt_ops)).sys_coverage_config).unwrap_unchecked())(pkt, mode) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Coverage mode setting to FW failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            rc = ((39 as i32)).wrapping_neg();
            break '__lbl_fail_set_coverage;
        }
        if (__iface_cmdq_write(device, ((pkt) as *mut core::ffi::c_void))) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to send coverage pkt to f/w\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            rc = ((39 as i32)).wrapping_neg();
            break '__lbl_fail_set_coverage;
        }
    } // label: fail_set_coverage
    kfree(((pkt) as *const core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 2253
unsafe extern "C" fn __sys_set_power_control(mut device: *mut iris_hfi_device, mut enable: bool) -> i32 {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut supported: bool = ((0 as i32)) != 0;
    let mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_set_property_packet);
    {
        rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(1); rinfo = __nv; __nv }; }
            if !(((rinfo) < ((((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)).wrapping_offset((((*((*(device)).res)).regulator_set).count) as isize)))) { break '__kf_loop_1; }
            if (*(rinfo)).has_hw_power_collapse {
                supported = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(supported)) {
        return (0 as i32);
    }
    pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hfi_cmd_sys_set_property_packet);
    (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).sys_power_control).is_some())) { (((*((*(device)).pkt_ops)).sys_power_control).unwrap_unchecked())(pkt, ((enable) as u32)) } else { (0 as i32) });
    if (__iface_cmdq_write(device, ((pkt) as *mut core::ffi::c_void))) != 0 {
        kfree(((pkt) as *const core::ffi::c_void));
        return ((39 as i32)).wrapping_neg();
    }
    kfree(((pkt) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 2282
unsafe extern "C" fn cvp_pm_qos_update(mut device: *mut iris_hfi_device, mut vote_on: bool) {
    let mut latency: u32 = 0 as u32;
    let mut off_vote_cnt: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut err: i32 = (0 as i32);
    spin_lock((((&raw mut ((*((*(device)).res)).pm_qos).lock)) as *mut spinlock));
    off_vote_cnt = ((*((*(device)).res)).pm_qos).off_vote_cnt;
    spin_unlock((((&raw mut ((*((*(device)).res)).pm_qos).lock)) as *mut spinlock));
    if (((((vote_on) as i32)) != 0) && ((off_vote_cnt) != 0)) {
        return;
    }
    latency = (if (((vote_on) as i32)) != 0 { ((*((*(device)).res)).pm_qos).latency_us } else { (((((2147483647 as u32)) as i32)) as u32) });
    if (((((*((*(device)).res)).pm_qos).latency_us) != 0) && (!(((*((*(device)).res)).pm_qos).pm_qos_hdls).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*((*(device)).res)).pm_qos).silver_count))) { break '__kf_loop_1; }
                if (!(cpu_possible((((*((((&raw mut ((*((*(device)).res)).pm_qos).silver_cores)) as *mut i32)).wrapping_offset((i) as isize))) as u32)))) {
                    continue '__kf_loop_1;
                }
                err = dev_pm_qos_update_request(((((((*((*(device)).res)).pm_qos).pm_qos_hdls).wrapping_offset((i) as isize))) as *mut dev_pm_qos_request), ((latency) as i32));
                if ((err) < ((0 as i32))) {
                    if vote_on {
                        {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: pm qos on failed %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), err) };
                                    }
                                }
                            }
                        }
                    } else {
                        {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: pm qos off failed %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), err) };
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

// source line 2315
unsafe extern "C" fn iris_pm_qos_update(mut device: *mut core::ffi::c_void) -> i32 {
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_pm_qos_update\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    dev = ((device) as *mut iris_hfi_device);
    mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
    cvp_pm_qos_update(dev, ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2333
unsafe extern "C" fn __hwfence_regs_map(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cb: *mut context_bank_info = msm_cvp_smem_get_context_bank((*(device)).res, (0 as u32));
    if (!(!(cb).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: fail to get cb\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__hwfence_regs_map\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((*(device)).res)).reg_mappings).ipclite_phyaddr) != ((0 as u64))) {
        rc = cvp_iommu_map((*(cb)).domain, ((*((*(device)).res)).reg_mappings).ipclite_iova, ((*((*(device)).res)).reg_mappings).ipclite_phyaddr, ((((*((*(device)).res)).reg_mappings).ipclite_size) as u64), (3 as i32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: map ipclite fail %d %#x %#x %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc, ((*((*(device)).res)).reg_mappings).ipclite_iova, ((*((*(device)).res)).reg_mappings).ipclite_phyaddr, ((*((*(device)).res)).reg_mappings).ipclite_size) };
                        }
                    }
                }
            }
            return rc;
        }
    }
    if ((((*((*(device)).res)).reg_mappings).hwmutex_phyaddr) != ((0 as u64))) {
        rc = cvp_iommu_map((*(cb)).domain, ((*((*(device)).res)).reg_mappings).hwmutex_iova, ((*((*(device)).res)).reg_mappings).hwmutex_phyaddr, ((((*((*(device)).res)).reg_mappings).hwmutex_size) as u64), (19 as i32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: map hwmutex fail %d %#x %#x %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc, ((*((*(device)).res)).reg_mappings).hwmutex_iova, ((*((*(device)).res)).reg_mappings).hwmutex_phyaddr, ((*((*(device)).res)).reg_mappings).hwmutex_size) };
                        }
                    }
                }
            }
            return rc;
        }
    }
    if ((((*((*(device)).res)).reg_mappings).aon_phyaddr) != ((0 as u64))) {
        rc = cvp_iommu_map((*(cb)).domain, ((*((*(device)).res)).reg_mappings).aon_iova, ((*((*(device)).res)).reg_mappings).aon_phyaddr, ((((*((*(device)).res)).reg_mappings).aon_size) as u64), (19 as i32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: map aon fail %d %#x %#x %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc, ((*((*(device)).res)).reg_mappings).aon_iova, ((*((*(device)).res)).reg_mappings).aon_phyaddr, ((*((*(device)).res)).reg_mappings).aon_size) };
                        }
                    }
                }
            }
            return rc;
        }
    }
    if ((((*((*(device)).res)).reg_mappings).timer_phyaddr) != ((0 as u64))) {
        rc = cvp_iommu_map((*(cb)).domain, ((*((*(device)).res)).reg_mappings).timer_iova, ((*((*(device)).res)).reg_mappings).timer_phyaddr, ((((*((*(device)).res)).reg_mappings).timer_size) as u64), (19 as i32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: map timer fail %d %#x %#x %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc, ((*((*(device)).res)).reg_mappings).timer_iova, ((*((*(device)).res)).reg_mappings).timer_phyaddr, ((*((*(device)).res)).reg_mappings).timer_size) };
                        }
                    }
                }
            }
            return rc;
        }
    }
    return rc;
}

// source line 2403
unsafe extern "C" fn __hwfence_regs_unmap(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cb: *mut context_bank_info = msm_cvp_smem_get_context_bank((*(device)).res, (0 as u32));
    if (!(!(cb).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: fail to get cb\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__hwfence_regs_unmap\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((*(device)).res)).reg_mappings).ipclite_iova) != ((0 as u64))) {
        iommu_unmap((*(cb)).domain, ((*((*(device)).res)).reg_mappings).ipclite_iova, ((((*((*(device)).res)).reg_mappings).ipclite_size) as u64));
    }
    if ((((*((*(device)).res)).reg_mappings).hwmutex_iova) != ((0 as u64))) {
        iommu_unmap((*(cb)).domain, ((*((*(device)).res)).reg_mappings).hwmutex_iova, ((((*((*(device)).res)).reg_mappings).hwmutex_size) as u64));
    }
    if ((((*((*(device)).res)).reg_mappings).aon_iova) != ((0 as u64))) {
        iommu_unmap((*(cb)).domain, ((*((*(device)).res)).reg_mappings).aon_iova, ((((*((*(device)).res)).reg_mappings).aon_size) as u64));
    }
    if ((((*((*(device)).res)).reg_mappings).timer_iova) != ((0 as u64))) {
        iommu_unmap((*(cb)).domain, ((*((*(device)).res)).reg_mappings).timer_iova, ((((*((*(device)).res)).reg_mappings).timer_size) as u64));
    }
    return rc;
}

// source line 2437
unsafe extern "C" fn iris_hfi_core_init(mut device: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ipcc_iova: u32 = 0 as u32;
    let mut pkt: cvp_hfi_cmd_sys_init_packet = core::mem::zeroed::<cvp_hfi_cmd_sys_init_packet>();
    let mut pversion_pkt: *mut cvp_hfi_cmd_sys_get_property_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_get_property_packet);
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut err: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut cpu: u32 = 0 as u32;
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_no_mem: {
        '__lbl_err_load_fw: {
            '__lbl_err_core_init: {
                '__lbl_err_init_queues: {
                    '__lbl_pm_qos_bail: {
                        rc = (0 as i32);
                        if (!(!(device).is_null())) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            return ((19 as i32)).wrapping_neg();
                        }
                        dev = ((device) as *mut iris_hfi_device);
                        {
                            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: Core initializing\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                                    }
                                }
                            }
                        }
                        pm_stay_awake(((*((*((*(dev)).res)).pdev)).dev).parent);
                        mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
                        ((*(dev)).bus_vote).data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_bus_vote_data);
                        if (!(!(((*(dev)).bus_vote).data).is_null())) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Bus vote data memory is not allocated\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_no_mem;
                        }
                        ((*(dev)).bus_vote).data_count = (((1 as i32)) as u32);
                        (*(((*(dev)).bus_vote).data)).power_mode = (((2 as i32)) as u32);
                        __hwfence_regs_map(dev);
                        rc = __power_on_init(dev);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to power on init EVA\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_load_fw;
                        }
                        rc = cvp_synx_recover();
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to recover synx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_core_init;
                        }
                        if msm_cvp_mmrm_enabled {
                            rc = msm_cvp_mmrm_register(((device) as *mut iris_hfi_device));
                            if (rc) != 0 {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to register mmrm client\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                            }
                                        }
                                    }
                                }
                                break '__lbl_err_core_init;
                            }
                        }
                        __set_state(dev, (((2 as i32)) as u32));
                        (*(dev)).reg_dumped = ((0 as i32)) != 0;
                        {
                            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: Dev_Virt: %pa, Reg_Virt: %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (((&raw mut (*((*(dev)).cvp_hal_data)).firmware_base)) as *mut u64), (*((*(dev)).cvp_hal_data)).register_base) };
                                    }
                                }
                            }
                        }
                        rc = __interface_queues_init(dev);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: failed to init queues\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_init_queues;
                        }
                        cvp_register_va_md_region();
                        add_va_node_to_list((0 as u32), ((dev) as *mut core::ffi::c_void), (((2232u64)) as u32), ((b"iris_hfi_device-dev\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
                        add_queue_header_to_va_md_list(((dev) as *mut core::ffi::c_void));
                        add_hfi_queue_to_va_md_list(((dev) as *mut core::ffi::c_void));
                        rc = msm_cvp_map_ipcc_regs((((&raw mut (ipcc_iova))) as *mut u32));
                        if (!((rc) != 0)) {
                            {
                                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016msm_cvp: %4s: IPCC iova 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ipcc_iova) };
                                        }
                                    }
                                }
                            }
                            __write_register(dev, (((655456 as i32)) as u32), ipcc_iova);
                        }
                        rc = __load_fw(dev);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to load Iris FW\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_core_init;
                        }
                        rc = __boot_firmware(dev);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to start core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            rc = ((19 as i32)).wrapping_neg();
                            break '__lbl_err_core_init;
                        }
                        (*(dev)).version = ((__read_register(dev, (((655448 as i32)) as u32))) as u32);
                        rc = (if ((((!(dev).is_null()) && (!((*(dev)).pkt_ops).is_null()))) && (((*((*(dev)).pkt_ops)).sys_init).is_some())) { (((*((*(dev)).pkt_ops)).sys_init).unwrap_unchecked())((((&raw mut (pkt))) as *mut cvp_hfi_cmd_sys_init_packet), (0 as u32)) } else { (0 as i32) });
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create sys init pkt\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_err_core_init;
                        }
                        if (__iface_cmdq_write(dev, (((((&raw mut (pkt))) as *mut cvp_hfi_cmd_sys_init_packet)) as *mut core::ffi::c_void))) != 0 {
                            rc = ((39 as i32)).wrapping_neg();
                            break '__lbl_err_core_init;
                        }
                        pversion_pkt = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((16 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((16 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut cvp_hfi_cmd_sys_get_property_packet);
                        rc = (if ((((!(dev).is_null()) && (!((*(dev)).pkt_ops).is_null()))) && (((*((*(dev)).pkt_ops)).sys_image_version).is_some())) { (((*((*(dev)).pkt_ops)).sys_image_version).unwrap_unchecked())(pversion_pkt) } else { (0 as i32) });
                        if (((rc) != 0) || ((__iface_cmdq_write(dev, ((pversion_pkt) as *mut core::ffi::c_void))) != 0)) {
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to send image version pkt to f/w\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                                    }
                                }
                            }
                        }
                        kfree(((pversion_pkt) as *const core::ffi::c_void));
                        __sys_set_debug(((device) as *mut iris_hfi_device), ((msm_cvp_fw_debug) as u32));
                        __enable_subcaches(((device) as *mut iris_hfi_device));
                        __set_subcaches(((device) as *mut iris_hfi_device));
                        __set_ubwc_config(((device) as *mut iris_hfi_device));
                        __sys_set_idle_indicator(((device) as *mut iris_hfi_device), ((1 as i32)) != 0);
                        if (((*((*(dev)).res)).pm_qos).latency_us) != 0 {
                            err = (0 as i32);
                            ((*((*(dev)).res)).pm_qos).pm_qos_hdls = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof(((((*((*(dev)).res)).pm_qos).silver_count) as u64), (72u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof(((((*((*(dev)).res)).pm_qos).silver_count) as u64), (72u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut dev_pm_qos_request);
                            if (!(!(((*((*(dev)).res)).pm_qos).pm_qos_hdls).is_null())) {
                                {
                                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed allocate pm_qos_hdls\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                                            }
                                        }
                                    }
                                }
                                break '__lbl_pm_qos_bail;
                            }
                            {
                                i = (0 as u32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < (((*((*(dev)).res)).pm_qos).silver_count))) { break '__kf_loop_1; }
                                    cpu = (((*((((&raw mut ((*((*(dev)).res)).pm_qos).silver_cores)) as *mut i32)).wrapping_offset((i) as isize))) as u32);
                                    if (!(cpu_possible(cpu))) {
                                        continue '__kf_loop_1;
                                    }
                                    err = dev_pm_qos_add_request(get_cpu_device(cpu), ((((((*((*(dev)).res)).pm_qos).pm_qos_hdls).wrapping_offset((i) as isize))) as *mut dev_pm_qos_request), (((1 as i32)) as u32), ((((*((*(dev)).res)).pm_qos).latency_us) as i32));
                                    if ((err) < ((0 as i32))) {
                                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                {
                                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s pm_qos_add_req %d failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"iris_hfi_core_init\0".as_ptr()) as *const u8), i) };
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } // label: pm_qos_bail
                    mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
                    cvp_dsp_send_hfi_queue();
                    pm_relax(((*((*((*(dev)).res)).pdev)).dev).parent);
                    {
                        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Core inited successfully\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                                }
                            }
                        }
                    }
                    return (0 as i32);
                } // label: err_init_queues
                __interface_queues_release(dev);
                power_off_iris2(dev);
                __deinit_resources(dev);
            } // label: err_core_init
            __set_state(dev, (((1 as i32)) as u32));
            __unload_fw(dev);
            if !((*(dev)).mmrm_cvp).is_null() {
                msm_cvp_mmrm_deregister(dev);
            }
        } // label: err_load_fw
        __hwfence_regs_unmap(dev);
    } // label: err_no_mem
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Core init failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    pm_relax(((*((*((*(dev)).res)).pdev)).dev).parent);
    return rc;
    0 as i32
}

// source line 2621
unsafe extern "C" fn iris_hfi_core_release(mut dev: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut device: *mut iris_hfi_device = ((dev) as *mut iris_hfi_device);
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut next: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut qos_hdl: *mut dev_pm_qos_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_qos_request);
    let mut ipcc_iova: u32 = 0 as u32;
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Core releasing\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    if (((((*((*(device)).res)).pm_qos).latency_us) != 0) && (!(((*((*(device)).res)).pm_qos).pm_qos_hdls).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*((*(device)).res)).pm_qos).silver_count))) { break '__kf_loop_1; }
                if (!(cpu_possible((((*((((&raw mut ((*((*(device)).res)).pm_qos).silver_cores)) as *mut i32)).wrapping_offset((i) as isize))) as u32)))) {
                    continue '__kf_loop_1;
                }
                qos_hdl = ((((((*((*(device)).res)).pm_qos).pm_qos_hdls).wrapping_offset((i) as isize))) as *mut dev_pm_qos_request);
                if ((((qos_hdl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_qos_request)))) && ((dev_pm_qos_request_active(qos_hdl)) != 0)) {
                    dev_pm_qos_remove_request(qos_hdl);
                }
            }
        }
        kfree(((((*((*(device)).res)).pm_qos).pm_qos_hdls) as *const core::ffi::c_void));
        ((*((*(device)).res)).pm_qos).pm_qos_hdls = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_qos_request);
    }
    __resume(device);
    __set_state(device, (((1 as i32)) as u32));
    rc = __tzbsp_set_cvp_state((0 as u32));
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to suspend cvp FW%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                }
            }
        }
    }
    __dsp_shutdown(device);
    __disable_subcaches(device);
    ipcc_iova = ((__read_register(device, (((655456 as i32)) as u32))) as u32);
    msm_cvp_unmap_ipcc_regs(ipcc_iova);
    __unload_fw(device);
    __hwfence_regs_unmap(device);
    if msm_cvp_mmrm_enabled {
        rc = msm_cvp_mmrm_deregister(device);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed msm_cvp_mmrm_deregister:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_core_release\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
        }
    }
    {
        { { let __v: *mut cvp_hal_session = { {
}
((((((((*((((&raw mut (*(device)).sess_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) }; session = __v; __v }; { let __v: *mut cvp_hal_session = { {
}
(((((((((*(session)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) }; next = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cvp_hal_session = next; session = __v; __v }; { let __v: *mut cvp_hal_session = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(session)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).sess_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            list_del((((&raw mut (*(session)).list)) as *mut list_head));
            (*(session)).device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    }
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Core released successfully\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 2684
unsafe extern "C" fn __core_clear_interrupt(mut device: *mut iris_hfi_device) {
    let mut intr_status: u32 = (0 as u32);
    let mut mask: u32 = (0 as u32);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: NULL device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__core_clear_interrupt\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    intr_status = ((__read_register(device, (((720908 as i32)) as u32))) as u32);
    mask = (((100 as i32)) as u32);
    if (((intr_status) & (mask))) != 0 {
        { let __lp = ((&raw mut (*(device)).intr_status)) as *mut u32; let __old = *__lp; let __nv = (__old | (intr_status)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(device)).reg_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: INTERRUPT for device: %pK: times: %d status: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), device, (*(device)).reg_count, intr_status) };
                    }
                }
            }
        }
    } else {
        { let __lp = ((&raw mut (*(device)).spur_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    __write_register(device, (((655388 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 2714
unsafe extern "C" fn iris_hfi_core_trigger_ssr(mut device: *mut core::ffi::c_void, mut r#type: u32) -> i32 {
    let mut pkt: cvp_hfi_cmd_sys_test_ssr_packet = core::mem::zeroed::<cvp_hfi_cmd_sys_test_ssr_packet>();
    let mut rc: i32 = 0 as i32;
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    '__lbl_err_create_pkt: {
        rc = (0 as i32);
        cvp_free_va_md_list();
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((19 as i32)).wrapping_neg();
        }
        dev = ((device) as *mut iris_hfi_device);
        if (mutex_trylock((((&raw mut (*(dev)).lock)) as *mut mutex))) != 0 {
            rc = (if ((((!(dev).is_null()) && (!((*(dev)).pkt_ops).is_null()))) && (((*((*(dev)).pkt_ops)).ssr_cmd).is_some())) { (((*((*(dev)).pkt_ops)).ssr_cmd).unwrap_unchecked())(r#type, (((&raw mut (pkt))) as *mut cvp_hfi_cmd_sys_test_ssr_packet)) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to create packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_core_trigger_ssr\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_err_create_pkt;
            }
            if (__iface_cmdq_write(dev, (((((&raw mut (pkt))) as *mut cvp_hfi_cmd_sys_test_ssr_packet)) as *mut core::ffi::c_void))) != 0 {
                rc = ((39 as i32)).wrapping_neg();
            }
        } else {
            return ((11 as i32)).wrapping_neg();
        }
    } // label: err_create_pkt
    mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2747
unsafe extern "C" fn __set_default_sys_properties(mut device: *mut iris_hfi_device) {
    if (__sys_set_debug(device, ((msm_cvp_fw_debug) as u32))) != 0 {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Setting fw_debug msg ON failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    if (__sys_set_power_control(device, (msm_cvp_fw_low_power_mode) != 0)) != 0 {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Setting h/w power collapse ON failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
}

// source line 2755
unsafe extern "C" fn __session_clean(mut session: *mut cvp_hal_session) {
    let mut temp: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut next: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut tmp: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null())))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__session_clean\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    device = (((*(session)).device) as *mut iris_hfi_device);
    core = (*(cvp_driver)).cvp_core;
    inst = (((*(session)).session_id) as *mut msm_cvp_inst);
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: deleted the session: %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), session) };
                }
            }
        }
    }
    {
        { { let __v: *mut cvp_hal_session = { {
}
((((((((*((((&raw mut (*(device)).sess_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) }; temp = __v; __v }; { let __v: *mut cvp_hal_session = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cvp_hal_session = next; temp = __v; __v }; { let __v: *mut cvp_hal_session = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).sess_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((session) == (temp)) {
                list_del((((&raw mut (*(session)).list)) as *mut list_head));
                break '__kf_loop_1;
            }
        }
    }
    mutex_lock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
    tmp = idr_remove((((&raw mut (*(core)).sess_idr)) as *mut idr), (((*(inst)).sess_id) as u64));
    if ((tmp) != (((session) as *mut core::ffi::c_void))) {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__session_clean\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
    (*(session)) = { let mut __init: cvp_hal_session = core::mem::zeroed();
__init.list.next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
__init };
    kfree(((session) as *const core::ffi::c_void));
}

// source line 2793
unsafe extern "C" fn iris_hfi_session_clean(mut session: *mut core::ffi::c_void) -> i32 {
    let mut sess_close: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    if (!(!(session).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_clean\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    sess_close = ((session) as *mut cvp_hal_session);
    device = (((*(sess_close)).device) as *mut iris_hfi_device);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid device handle %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_clean\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    __session_clean(sess_close);
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2819
unsafe extern "C" fn iris_debug_hook(mut device: *mut core::ffi::c_void) -> i32 {
    let mut dev: *mut iris_hfi_device = ((device) as *mut iris_hfi_device);
    let mut val: u32 = 0 as u32;
    let mut mask_val: u32 = (0 as u32);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_debug_hook\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Stop NOC transactions from EVA Core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    val = ((__read_register(dev, (((65544 as i32)) as u32))) as u32);
    __write_register(dev, (((65544 as i32)) as u32), ((((((val) as u64)) | ((4 as u64)))) as u32));
    val = ((__read_register(dev, (((65672 as i32)) as u32))) as u32);
    __write_register(dev, (((65672 as i32)) as u32), ((((((val) as u64)) | ((4 as u64)))) as u32));
    val = ((__read_register(dev, (((65800 as i32)) as u32))) as u32);
    __write_register(dev, (((65800 as i32)) as u32), ((((((val) as u64)) | ((4 as u64)))) as u32));
    val = ((__read_register(dev, (((94272 as i32)) as u32))) as u32);
    __write_register(dev, (((94272 as i32)) as u32), ((((((val) as u64)) | ((1 as u64)))) as u32));
    mask_val = ((__read_register(dev, (((720912 as i32)) as u32))) as u32);
    { let __old = mask_val; let __nv = (__old | ((((96 as i32)) as u32))); mask_val = __nv; __nv };
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Masking Core and CPU NOC interrupts\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    __write_register(dev, (((720912 as i32)) as u32), mask_val);
    return (0 as i32);
}

// source line 2849
unsafe extern "C" fn iris_hfi_session_init(mut device: *mut core::ffi::c_void, mut session_id: *mut core::ffi::c_void, mut new_session: *mut *mut core::ffi::c_void) -> i32 {
    let mut pkt: cvp_hfi_cmd_sys_session_init_packet = core::mem::zeroed::<cvp_hfi_cmd_sys_session_init_packet>();
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut s: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut id: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_session_init_fail: {
        id = (0 as i32);
        if (((!(!(device).is_null()))) || ((!(!(new_session).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_init\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        dev = ((device) as *mut iris_hfi_device);
        core = (*(cvp_driver)).cvp_core;
        inst = ((session_id) as *mut msm_cvp_inst);
        mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
        s = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hal_session);
        if (!(!(s).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: new session fail: Out of memory\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_session_init_fail;
        }
        (*(s)).session_id = session_id;
        (*(s)).device = ((dev) as *mut core::ffi::c_void);
        mutex_lock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
        idr_preload((3264 as u32));
        id = idr_alloc((((&raw mut (*(core)).sess_idr)) as *mut idr), ((s) as *mut core::ffi::c_void), (2147418112 as i32), (((2147483647 as u32)) as i32), (10240 as u32));
        idr_preload_end();
        mutex_unlock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
        if ((id) < ((0 as i32))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: idr allocation failed for session %pK of inst %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_init\0".as_ptr()) as *const u8), s, session_id) };
                        }
                    }
                }
            }
            break '__lbl_err_session_init_fail;
        }
        {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: inst %pK, session %pK, idr_id = 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"iris_hfi_session_init\0".as_ptr()) as *const u8), session_id, s, id) };
                    }
                }
            }
        }
        list_add_tail((((&raw mut (*(s)).list)) as *mut list_head), (((&raw mut (*(dev)).sess_head)) as *mut list_head));
        __set_default_sys_properties(((device) as *mut iris_hfi_device));
        (*(inst)).sess_id = ((id) as u32);
        if ((if ((((!(dev).is_null()) && (!((*(dev)).pkt_ops).is_null()))) && (((*((*(dev)).pkt_ops)).session_init).is_some())) { (((*((*(dev)).pkt_ops)).session_init).unwrap_unchecked())((((&raw mut (pkt))) as *mut cvp_hfi_cmd_sys_session_init_packet), s) } else { (0 as i32) })) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: session_init: failed to create packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            (*(inst)).sess_id = (((57005 as i32)) as u32);
            break '__lbl_err_session_init_fail;
        }
        (*(new_session)) = ((s) as *mut core::ffi::c_void);
        if (__iface_cmdq_write(dev, (((((&raw mut (pkt))) as *mut cvp_hfi_cmd_sys_session_init_packet)) as *mut core::ffi::c_void))) != 0 {
            break '__lbl_err_session_init_fail;
        }
        mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
        return (0 as i32);
    } // label: err_session_init_fail
    if !(s).is_null() {
        __session_clean(s);
    }
    (*(inst)).sess_id = (0 as u32);
    (*(new_session)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2924
unsafe extern "C" fn __send_session_cmd(mut session: *mut cvp_hal_session, mut pkt_type: i32) -> i32 {
    let mut pkt: cvp_hal_session_cmd_pkt = core::mem::zeroed::<cvp_hal_session_cmd_pkt>();
    let mut rc: i32 = 0 as i32;
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    '__lbl_err_create_pkt: {
        rc = (0 as i32);
        device = (((*(session)).device) as *mut iris_hfi_device);
        if (!(__is_session_valid(device, session, ((b"__send_session_cmd\0".as_ptr()) as *const u8)))) {
            return ((104 as i32)).wrapping_neg();
        }
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).session_cmd).is_some())) { (((*((*(device)).pkt_ops)).session_cmd).unwrap_unchecked())((((&raw mut (pkt))) as *mut cvp_hal_session_cmd_pkt), pkt_type, session) } else { (0 as i32) });
        if ((rc) == (((1 as i32)).wrapping_neg())) {
            return (0 as i32);
        }
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: send session cmd: create pkt failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_create_pkt;
        }
        if (__iface_cmdq_write((((*(session)).device) as *mut iris_hfi_device), (((((&raw mut (pkt))) as *mut cvp_hal_session_cmd_pkt)) as *mut core::ffi::c_void))) != 0 {
            rc = ((39 as i32)).wrapping_neg();
        }
    } // label: err_create_pkt
    return rc;
    0 as i32
}

// source line 2950
unsafe extern "C" fn __send_session_cmd_ktid(mut session: *mut cvp_hal_session, mut pkt_type: i32, mut ktid: u64) -> i32 {
    let mut pkt: cvp_hfi_cmd_session_hdr = core::mem::zeroed::<cvp_hfi_cmd_session_hdr>();
    let mut rc: i32 = 0 as i32;
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    '__lbl_err_create_pkt: {
        rc = (0 as i32);
        device = (((*(session)).device) as *mut iris_hfi_device);
        if (!(__is_session_valid(device, session, ((b"__send_session_cmd_ktid\0".as_ptr()) as *const u8)))) {
            return ((104 as i32)).wrapping_neg();
        }
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).session_cmd_ktid).is_some())) { (((*((*(device)).pkt_ops)).session_cmd_ktid).unwrap_unchecked())((((&raw mut (pkt))) as *mut cvp_hfi_cmd_session_hdr), pkt_type, session, ktid) } else { (0 as i32) });
        if ((rc) == (((1 as i32)).wrapping_neg())) {
            return (0 as i32);
        }
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: create pkt failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__send_session_cmd_ktid\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_err_create_pkt;
        }
        if (__iface_cmdq_write((((*(session)).device) as *mut iris_hfi_device), (((((&raw mut (pkt))) as *mut cvp_hfi_cmd_session_hdr)) as *mut core::ffi::c_void))) != 0 {
            rc = ((39 as i32)).wrapping_neg();
        }
    } // label: err_create_pkt
    return rc;
    0 as i32
}

// source line 2979
unsafe extern "C" fn iris_hfi_session_end(mut session: *mut core::ffi::c_void) -> i32 {
    let mut sess: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut rc: i32 = (0 as i32);
    if (!(!(session).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_end\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    sess = ((session) as *mut cvp_hal_session);
    device = (((*(sess)).device) as *mut iris_hfi_device);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid session %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_end\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    if msm_cvp_fw_coverage {
        if (__sys_set_coverage((((*(sess)).device) as *mut iris_hfi_device), ((msm_cvp_fw_coverage) as u32))) != 0 {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Fw_coverage msg ON failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
    }
    rc = __send_session_cmd(((session) as *mut cvp_hal_session), (65544 as i32));
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 3011
unsafe extern "C" fn iris_hfi_session_abort(mut sess: *mut core::ffi::c_void) -> i32 {
    let mut session: *mut cvp_hal_session = ((sess) as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut rc: i32 = (0 as i32);
    if (((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_abort\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    device = (((*(session)).device) as *mut iris_hfi_device);
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    rc = __send_session_cmd(session, (65546 as i32));
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 3033
unsafe extern "C" fn iris_hfi_session_set_buffers(mut sess: *mut core::ffi::c_void, mut iova: u32, mut size: u32) -> i32 {
    let mut pkt: cvp_hfi_cmd_session_set_buffers_packet = core::mem::zeroed::<cvp_hfi_cmd_session_set_buffers_packet>();
    let mut rc: i32 = 0 as i32;
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut ktid: u64 = 0 as u64;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut session_id: u32 = 0 as u32;
    '__lbl_err_create_pkt: {
        '__lbl_err_set_buf: {
            rc = (0 as i32);
            session = ((sess) as *mut cvp_hal_session);
            inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
            session_id = (0 as u32);
            if (((((((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null()))))) || ((!((iova) != 0))))) || ((!((size) != 0)))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            device = (((*(session)).device) as *mut iris_hfi_device);
            mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
            if (!(__is_session_valid(device, session, ((b"iris_hfi_session_set_buffers\0".as_ptr()) as *const u8)))) {
                rc = ((104 as i32)).wrapping_neg();
                break '__lbl_err_create_pkt;
            }
            core = (*(cvp_driver)).cvp_core;
            session_id = (*((((*(session)).session_id) as *mut msm_cvp_inst))).sess_id;
            inst = cvp_get_inst_from_id(core, session_id);
            if (!(!(inst).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_set_buffers\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_create_pkt;
            }
            ktid = ((atomic64_inc_return((((&raw mut (*((*(inst)).core)).kernel_trans_id)) as *mut atomic64_t))) as u64);
            { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (pkt).client_data)) as *mut cvp_hfi_client)).kdata)) as *mut u64, ktid);
            rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).session_set_buffers).is_some())) { (((*((*(device)).pkt_ops)).session_set_buffers).unwrap_unchecked())((((((&raw mut (pkt))) as *mut cvp_hfi_cmd_session_set_buffers_packet)) as *mut core::ffi::c_void), session, iova, size) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: set buffers: failed to create packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_set_buf;
            }
            if (__iface_cmdq_write((((*(session)).device) as *mut iris_hfi_device), (((((&raw mut (pkt))) as *mut cvp_hfi_cmd_session_set_buffers_packet)) as *mut core::ffi::c_void))) != 0 {
                rc = ((39 as i32)).wrapping_neg();
            }
        } // label: err_set_buf
        cvp_put_inst(inst);
    } // label: err_create_pkt
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3087
unsafe extern "C" fn iris_hfi_session_release_buffers(mut sess: *mut core::ffi::c_void) -> i32 {
    let mut pkt: cvp_session_release_buffers_packet = core::mem::zeroed::<cvp_session_release_buffers_packet>();
    let mut rc: i32 = 0 as i32;
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut ktid: u64 = 0 as u64;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut session_id: u32 = 0 as u32;
    '__lbl_err_create_pkt: {
        '__lbl_err_release_buf: {
            rc = (0 as i32);
            session = ((sess) as *mut cvp_hal_session);
            inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
            session_id = (0 as u32);
            if (((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null())))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            device = (((*(session)).device) as *mut iris_hfi_device);
            mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
            if (!(__is_session_valid(device, session, ((b"iris_hfi_session_release_buffers\0".as_ptr()) as *const u8)))) {
                rc = ((104 as i32)).wrapping_neg();
                break '__lbl_err_create_pkt;
            }
            core = (*(cvp_driver)).cvp_core;
            session_id = (*((((*(session)).session_id) as *mut msm_cvp_inst))).sess_id;
            inst = cvp_get_inst_from_id(core, session_id);
            if (!(!(inst).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_release_buffers\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_create_pkt;
            }
            ktid = ((atomic64_inc_return((((&raw mut (*((*(inst)).core)).kernel_trans_id)) as *mut atomic64_t))) as u64);
            { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (pkt).client_data)) as *mut cvp_hfi_client)).kdata)) as *mut u64, ktid);
            rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).session_release_buffers).is_some())) { (((*((*(device)).pkt_ops)).session_release_buffers).unwrap_unchecked())((((((&raw mut (pkt))) as *mut cvp_session_release_buffers_packet)) as *mut core::ffi::c_void), session) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: release buffers: failed to create packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_release_buf;
            }
            if (__iface_cmdq_write((((*(session)).device) as *mut iris_hfi_device), (((((&raw mut (pkt))) as *mut cvp_session_release_buffers_packet)) as *mut core::ffi::c_void))) != 0 {
                rc = ((39 as i32)).wrapping_neg();
            }
        } // label: err_release_buf
        cvp_put_inst(inst);
    } // label: err_create_pkt
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3140
unsafe extern "C" fn iris_hfi_session_send(mut sess: *mut core::ffi::c_void, mut in_pkt: *mut eva_kmd_hfi_packet) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pkt: eva_kmd_hfi_packet = core::mem::zeroed::<eva_kmd_hfi_packet>();
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    '__lbl_err_send_pkt: {
        rc = (0 as i32);
        session = ((sess) as *mut cvp_hal_session);
        if (((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: invalid session\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((19 as i32)).wrapping_neg();
        }
        device = (((*(session)).device) as *mut iris_hfi_device);
        mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
        if (!(__is_session_valid(device, session, ((b"iris_hfi_session_send\0".as_ptr()) as *const u8)))) {
            rc = ((104 as i32)).wrapping_neg();
            break '__lbl_err_send_pkt;
        }
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).session_send).is_some())) { (((*((*(device)).pkt_ops)).session_send).unwrap_unchecked())((((&raw mut (pkt))) as *mut eva_kmd_hfi_packet), session, in_pkt) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: failed to create pkt\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_send_pkt;
        }
        if (__iface_cmdq_write((((*(session)).device) as *mut iris_hfi_device), (((((&raw mut (pkt))) as *mut eva_kmd_hfi_packet)) as *mut core::ffi::c_void))) != 0 {
            rc = ((39 as i32)).wrapping_neg();
        }
    } // label: err_send_pkt
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
    return rc;
    0 as i32
}

// source line 3178
unsafe extern "C" fn iris_hfi_session_flush(mut sess: *mut core::ffi::c_void, mut ktid: u64) -> i32 {
    let mut session: *mut cvp_hal_session = ((sess) as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut rc: i32 = (0 as i32);
    if (((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_flush\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    device = (((*(session)).device) as *mut iris_hfi_device);
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    rc = __send_session_cmd_ktid(session, (67178593 as i32), ktid);
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 3200
unsafe extern "C" fn iris_hfi_session_start(mut sess: *mut core::ffi::c_void, mut ktid: u64) -> i32 {
    let mut session: *mut cvp_hal_session = ((sess) as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut rc: i32 = (0 as i32);
    if (((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_start\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    device = (((*(session)).device) as *mut iris_hfi_device);
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    rc = __send_session_cmd_ktid(session, (67178632 as i32), ktid);
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 3222
unsafe extern "C" fn iris_hfi_session_stop(mut sess: *mut core::ffi::c_void, mut ktid: u64) -> i32 {
    let mut session: *mut cvp_hal_session = ((sess) as *mut cvp_hal_session);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut rc: i32 = (0 as i32);
    if (((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Params %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_session_stop\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    device = (((*(session)).device) as *mut iris_hfi_device);
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    rc = __send_session_cmd_ktid(session, (67178633 as i32), ktid);
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 3244
unsafe extern "C" fn __process_fatal_error(mut device: *mut iris_hfi_device) {
    let mut cmd_done: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    (((*(device)).callback).unwrap_unchecked())((((9 as i32)) as u32), (((((&raw mut (cmd_done))) as *mut msm_cvp_cb_cmd_done)) as *mut core::ffi::c_void));
}

// source line 3252
unsafe extern "C" fn __prepare_pc(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pkt: cvp_hfi_cmd_sys_pc_prep_packet = core::mem::zeroed::<cvp_hfi_cmd_sys_pc_prep_packet>();
    '__lbl_err_pc_prep: {
        rc = (0 as i32);
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).sys_pc_prep).is_some())) { (((*((*(device)).pkt_ops)).sys_pc_prep).unwrap_unchecked())((((&raw mut (pkt))) as *mut cvp_hfi_cmd_sys_pc_prep_packet)) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create sys pc prep pkt\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_pc_prep;
        }
        if (__iface_cmdq_write(device, (((((&raw mut (pkt))) as *mut cvp_hfi_cmd_sys_pc_prep_packet)) as *mut core::ffi::c_void))) != 0 {
            rc = ((39 as i32)).wrapping_neg();
        }
        if (rc) != 0 {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to prepare iris for power off\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
    } // label: err_pc_prep
    return rc;
    0 as i32
}

// source line 3271
unsafe extern "C" fn iris_hfi_pm_handler(mut work: *mut work_struct) {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        device = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    } else {
        return;
    }
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: NULL device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_pm_handler\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Entering %s\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"iris_hfi_pm_handler\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    if (((*(device)).skip_pc_count) >= ((((10 as i32)) as u32))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to PC for %d times\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(device)).skip_pc_count) };
                    }
                }
            }
        }
        (*(device)).skip_pc_count = (0 as u32);
        __process_fatal_error(device);
        return;
    }
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    if (((gfa_cv).state) == ((((4 as i32)) as u32))) {
        rc = __power_collapse(device, ((1 as i32)) != 0);
    } else {
        rc = __power_collapse(device, ((0 as i32)) != 0);
    }
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    match ((rc) as i128) {
        0 => '__kf_sw_1: {
            (*(device)).skip_pc_count = (0 as u32);
            cancel_delayed_work((((&raw mut (iris_hfi_pm_work))) as *mut delayed_work));
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: power collapse successful!\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"iris_hfi_pm_handler\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        -16 => '__kf_sw_1: {
            (*(device)).skip_pc_count = (0 as u32);
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: retry PC as cvp is busy\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"iris_hfi_pm_handler\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            queue_delayed_work((*(device)).iris_pm_workq, (((&raw mut (iris_hfi_pm_work))) as *mut delayed_work), msecs_to_jiffies((*((*(device)).res)).msm_cvp_pwr_collapse_delay));
            break '__kf_sw_1;
        },
        -11 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(device)).skip_pc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: retry power collapse (count %d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"iris_hfi_pm_handler\0".as_ptr()) as *const u8), (*(device)).skip_pc_count) };
                        }
                    }
                }
            }
            queue_delayed_work((*(device)).iris_pm_workq, (((&raw mut (iris_hfi_pm_work))) as *mut delayed_work), msecs_to_jiffies((*((*(device)).res)).msm_cvp_pwr_collapse_delay));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: power collapse failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_pm_handler\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 3338
unsafe extern "C" fn __power_collapse(mut device: *mut iris_hfi_device, mut force: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut wfi_status: u32 = 0 as u32;
    let mut idle_status: u32 = 0 as u32;
    let mut pc_ready: u32 = 0 as u32;
    let mut count: i32 = 0 as i32;
    let mut max_tries: i32 = 0 as i32;
    '__lbl_skip_power_off: {
        '__lbl_exit: {
            rc = (0 as i32);
            wfi_status = (0 as u32);
            idle_status = (0 as u32);
            pc_ready = (0 as u32);
            count = (0 as i32);
            max_tries = (150 as i32);
            if (!(!(device).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__power_collapse\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!((*(device)).power_enabled)) {
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: Power already disabled\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__power_collapse\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
            rc = ((__core_in_valid_state(device)) as i32);
            if (!((rc) != 0)) {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Core is in bad state, Skipping power collapse\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            rc = __dsp_suspend(device, force);
            if ((((rc) == (((16 as i32)).wrapping_neg()))) || (((rc) == (((22 as i32)).wrapping_neg())))) {
                break '__lbl_exit;
            } else {
                if (rc) != 0 {
                    break '__lbl_skip_power_off;
                }
            }
            __flush_debug_queue(device, (*(device)).raw_packet);
            pc_ready = ((((__read_register(device, (((655436 as i32)) as u32))) & ((256 as i32)))) as u32);
            if (!((pc_ready) != 0)) {
                wfi_status = ((__read_register(device, (((786448 as i32)) as u32))) as u32);
                idle_status = ((__read_register(device, (((655436 as i32)) as u32))) as u32);
                if (!((((((wfi_status) as u64)) & ((1 as u64)))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Skipping PC as wfi_status (%#x) bit not set\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), wfi_status) };
                                }
                            }
                        }
                    }
                    break '__lbl_skip_power_off;
                }
                if (!((((((idle_status) as u64)) & ((1073741824 as u64)))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Skipping PC as idle_status (%#x) bit not set\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), idle_status) };
                                }
                            }
                        }
                    }
                    break '__lbl_skip_power_off;
                }
                rc = __prepare_pc(device);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed PC %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_skip_power_off;
                }
                '__kf_loop_1: while ((count) < (max_tries)) {
                    wfi_status = ((__read_register(device, (((786448 as i32)) as u32))) as u32);
                    pc_ready = ((__read_register(device, (((655436 as i32)) as u32))) as u32);
                    if (((((((wfi_status) as u64)) & ((1 as u64)))) != 0) && ((((pc_ready) & ((((256 as i32)) as u32)))) != 0)) {
                        break '__kf_loop_1;
                    }
                    usleep_range((((150 as i32)) as u64), (((250 as i32)) as u64));
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
                if ((count) == (max_tries)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Skip PC. Core is not ready (%#x, %#x)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), wfi_status, pc_ready) };
                                }
                            }
                        }
                    }
                    break '__lbl_skip_power_off;
                }
            } else {
                wfi_status = ((__read_register(device, (((786448 as i32)) as u32))) as u32);
                if (!((((((wfi_status) as u64)) & ((1 as u64)))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Skip PC as wfi_status (%#x) bit not set\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), wfi_status) };
                                }
                            }
                        }
                    }
                    break '__lbl_skip_power_off;
                }
            }
            rc = __suspend(device);
            if (rc) != 0 {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed __suspend\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
        } // label: exit
        return rc;
    } // label: skip_power_off
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Skip PC(%#x, %#x, %#x)\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), wfi_status, idle_status, pc_ready) };
                }
            }
        }
    }
    __flush_debug_queue(device, (*(device)).raw_packet);
    return ((11 as i32)).wrapping_neg();
    0 as i32
}

// source line 3438
unsafe extern "C" fn __process_sys_error(mut device: *mut iris_hfi_device) {
    let mut vsfr: *mut cvp_hfi_sfr_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_sfr_struct);
    let mut sfr_buf_size: u32 = (0 as u32);
    vsfr = ((((*(device)).sfr).align_virtual_addr) as *mut cvp_hfi_sfr_struct);
    sfr_buf_size = (*(vsfr)).bufSize;
    if ((!(vsfr).is_null()) && (((sfr_buf_size) < ((((1048576 as i32)) as u32))))) {
        let mut p: *mut core::ffi::c_void = memchr((((((&raw mut (*(vsfr)).rg_data)) as *mut u8)) as *const core::ffi::c_void), (0 as i32), ((sfr_buf_size) as u64));
        if ((p) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            (*((((&raw mut (*(vsfr)).rg_data)) as *mut u8)).wrapping_offset((((sfr_buf_size).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (0 as u8);
        }
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: SFR Message from FW: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(vsfr)).rg_data)) as *mut u8)) };
                    }
                }
            }
        }
    }
}

// source line 3460
unsafe extern "C" fn __flush_debug_queue(mut device: *mut iris_hfi_device, mut packet: *mut u8) {
    let mut local_packet: bool = ((0 as i32)) != 0;
    let mut log_level: u32 = (((4096 as i32)) as u32);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__flush_debug_queue\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    if (!(!(packet).is_null())) {
        packet = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((12288 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((12288 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(packet).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: In %s() Fail to allocate mem\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__flush_debug_queue\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return;
        }
        local_packet = ((1 as i32)) != 0;
        log_level = (((1 as i32)) as u32);
    }
    '__kf_loop_1: while (!((__iface_dbgq_read(device, ((packet) as *mut core::ffi::c_void))) != 0)) {
        let mut pkt: *mut cvp_hfi_packet_header = ((packet) as *mut cvp_hfi_packet_header);
        if (((((*(pkt)).size) as u64)) < ((8u64))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid pkt size - %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__flush_debug_queue\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            continue '__kf_loop_1;
        }
        if (((*(pkt)).packet_type) == ((((131076 as i32)) as u32))) {
            let mut pkt: *mut cvp_hfi_msg_sys_debug_packet = ((packet) as *mut cvp_hfi_msg_sys_debug_packet);
            { if (((((((((*(pkt)).size) as u64)) < ((24u64)))) || ((((*(pkt)).msg_size) < ((((3 as i32)) as u32)))))) || ((((((*(pkt)).msg_size) as u64)) > ((((((((*(pkt)).size) as u64)).wrapping_sub((24u64)))).wrapping_add((1u64))))))) {
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid msg size - %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__flush_debug_queue\0".as_ptr()) as *const u8), (*(pkt)).msg_size) };
                }
            }
        }
    }
    continue '__kf_loop_1;
}
 };
            (*((((&raw mut (*(pkt)).rg_msg_data)) as *mut u8)).wrapping_offset(((((*(pkt)).msg_size).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (0 as u8);
            {
                if (((((msm_cvp_debug) as u32)) & (log_level))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        if ((((log_level) == ((((1 as i32)) as u32)))) || (((log_level) == ((((2 as i32)) as u32))))) {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((log_level) as i32)), (((((((&raw mut (*(pkt)).rg_msg_data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) };
                        } else {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s\0".as_ptr()) as *const u8), get_debug_level_str(((log_level) as i32)), (((((((&raw mut (*(pkt)).rg_msg_data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) };
                        }
                    }
                }
            }
            if (((((log_level) & ((((4096 as i32)) as u32)))) != 0) && ((((*(pkt)).msg_type) == ((((128 as i32)) as u32))))) {
                trace_tracing_eva_frame_from_fw((((((((&raw mut (*(pkt)).rg_msg_data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8));
            }
        }
    }
    if local_packet {
        kfree(((packet) as *const core::ffi::c_void));
    }
}

// source line 3536
unsafe extern "C" fn __is_session_valid(mut device: *mut iris_hfi_device, mut session: *mut cvp_hal_session, mut func: *const u8) -> bool {
    let mut temp: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    '__lbl_invalid: {
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
        if (((!(!(device).is_null()))) || ((!(!(session).is_null())))) {
            break '__lbl_invalid;
        }
        {
            temp = { {
}
((((((((*((((&raw mut (*(device)).sess_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cvp_hal_session = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) }; temp = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).sess_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((session) == (temp)) {
                    return ((1 as i32)) != 0;
                }
            }
        }
    } // label: invalid
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: device %pK, invalid session %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), func, device, session) };
                }
            }
        }
    }
    return ((0 as i32)) != 0;
    false
}

// source line 3554
unsafe extern "C" fn __get_session(mut device: *mut iris_hfi_device, mut session_id: u32) -> *mut cvp_hal_session {
    let mut temp: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    {
        temp = { {
}
((((((((*((((&raw mut (*(device)).sess_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cvp_hal_session = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_hal_session) }; temp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).sess_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            inst = (((*(temp)).session_id) as *mut msm_cvp_inst);
            if ((session_id) == ((*(inst)).sess_id)) {
                return temp;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
}

// source line 3573
unsafe extern "C" fn process_system_msg(mut info: *mut msm_cvp_cb_info, mut device: *mut iris_hfi_device, mut raw_packet: *mut core::ffi::c_void) {
    let mut sys_init_done: cvp_hal_sys_init_done = { let mut __init: cvp_hal_sys_init_done = core::mem::zeroed();
__init.dec_codec_supported = (0 as u32);
__init };
    match (((*(info)).response_type) as i128) {
        9 => '__kf_sw_1: {
            __process_sys_error(device);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Received SYS_RELEASE_RESOURCE\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Received SYS_INIT_DONE\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            (sys_init_done).capabilities = (*(device)).sys_init_capabilities;
            cvp_hfi_process_sys_init_done_prop_read(((raw_packet) as *mut cvp_hfi_msg_sys_init_done_packet), (((&raw mut (sys_init_done))) as *mut cvp_hal_sys_init_done));
            ((((*(info)).response).cmd).data).sys_init_done = sys_init_done;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 3601
unsafe extern "C" fn get_session_id(mut info: *mut msm_cvp_cb_info) -> *mut *mut core::ffi::c_void {
    let mut session_id: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    match (((*(info)).response_type) as i128) {
        11 | 12 | 14 | 15 | 16 | 18 | 13 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 27 | 10 | 28 | 29 => '__kf_sw_1: {
            session_id = (((&raw mut (((*(info)).response).cmd).session_id)) as *mut *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            session_id = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
    }
    return session_id;
}

// source line 3635
unsafe extern "C" fn print_msg_hdr(mut hdr: *mut core::ffi::c_void) {
    let mut new_hdr: *mut cvp_hfi_msg_session_hdr = ((hdr) as *mut cvp_hfi_msg_session_hdr);
    {
        if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: HFI MSG received: %x %x %x %x %x %x %x %#llx\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), core::ptr::read_unaligned(((&raw mut (*(new_hdr)).size)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(new_hdr)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(new_hdr)).session_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(new_hdr)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(new_hdr)).client_data)) as *mut cvp_hfi_client)).data1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(new_hdr)).client_data)) as *mut cvp_hfi_client)).data2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(new_hdr)).error_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(new_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) };
                }
            }
        }
    }
}

// source line 3649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __response_handler(mut device: *mut iris_hfi_device) -> i32 {
    let mut packets: *mut msm_cvp_cb_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_cb_info);
    let mut packet_count: i32 = (0 as i32);
    let mut raw_packet: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut requeue_pm_work: bool = ((1 as i32)) != 0;
    if (((!(!(device).is_null()))) || ((((*(device)).state) != ((((2 as i32)) as u32))))) {
        return (0 as i32);
    }
    packets = (*(device)).response_pkt;
    raw_packet = (*(device)).raw_packet;
    if (((!(!(raw_packet).is_null()))) || ((!(!(packets).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid args : Res pkt = %pK, Raw pkt = %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__response_handler\0".as_ptr()) as *const u8), packets, raw_packet) };
                    }
                }
            }
        }
        return (0 as i32);
    }
    if ((((*(device)).intr_status) & ((((96 as i32)) as u32)))) != 0 {
        if ((((*(device)).intr_status) & ((((64 as i32)) as u32)))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__response_handler\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%d,%d] msm_cvp: %4s: Received Xtensa NOC error\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"err\0".as_ptr()) as *mut u8)) };
}
 };
        }
        if ((((*(device)).intr_status) & ((((32 as i32)) as u32)))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__response_handler\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%d,%d] msm_cvp: %4s: Received CVP core NOC error\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"err\0".as_ptr()) as *mut u8)) };
}
 };
        }
    }
    '__kf_loop_1: while (!((__iface_msgq_read(device, ((raw_packet) as *mut core::ffi::c_void))) != 0)) {
        let mut session_id: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
        let mut info: *mut msm_cvp_cb_info = ((((packets).wrapping_offset(({ let __old = packet_count; let __nv = (__old).wrapping_add(1); packet_count = __nv; __old }) as isize))) as *mut msm_cvp_cb_info);
        let mut hdr: *mut cvp_hfi_msg_session_hdr = ((raw_packet) as *mut cvp_hfi_msg_session_hdr);
        let mut rc: i32 = (0 as i32);
        print_msg_hdr(((hdr) as *mut core::ffi::c_void));
        rc = cvp_hfi_process_msg_packet((0 as u32), ((raw_packet) as *mut core::ffi::c_void), info);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Corrupt/unknown packet found, discarding\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            { let __old = packet_count; let __nv = (__old).wrapping_sub(1); packet_count = __nv; __nv };
            continue '__kf_loop_1;
        } else {
            if (((*(info)).response_type) == ((0 as u32))) {
                { let __old = packet_count; let __nv = (__old).wrapping_sub(1); packet_count = __nv; __nv };
                continue '__kf_loop_1;
            }
        }
        process_system_msg(info, device, ((raw_packet) as *mut core::ffi::c_void));
        session_id = get_session_id(info);
        if !(session_id).is_null() {
            let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
            session = __get_session(device, (((((*(session_id))) as u64)) as u32));
            if (!(!(session).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Unrecognized MSG (%#x) session (%pK), discarding\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(info)).response_type, (*(session_id))) };
                            }
                        }
                    }
                }
                { let __old = packet_count; let __nv = (__old).wrapping_sub(1); packet_count = __nv; __nv };
                continue '__kf_loop_1;
            }
            (*(session_id)) = (*(session)).session_id;
        }
        if ((packet_count) >= (cvp_max_packets)) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Too many packets in message queue!\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            break '__kf_loop_1;
        }
        if (((*(info)).response_type) == ((((9 as i32)) as u32))) {
            break '__kf_loop_1;
        }
    }
    if (((((requeue_pm_work) as i32)) != 0) && (((((*((*(device)).res)).sw_power_collapsible) as i32)) != 0)) {
        cancel_delayed_work((((&raw mut (iris_hfi_pm_work))) as *mut delayed_work));
        if (!(queue_delayed_work((*(device)).iris_pm_workq, (((&raw mut (iris_hfi_pm_work))) as *mut delayed_work), msecs_to_jiffies((*((*(device)).res)).msm_cvp_pwr_collapse_delay)))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: PM work already scheduled\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
        }
    }
    __flush_debug_queue(device, raw_packet);
    return packet_count;
}

// source line 3752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn iris_hfi_core_work_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut num_responses: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut intr_status: u32 = 0 as u32;
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut r: *mut msm_cvp_cb_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_cb_info);
    let mut rsp: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static mut warning_on: bool = ((1 as i32)) != 0;
    '__lbl_err_no_work: {
        num_responses = (0 as i32);
        i = (0 as i32);
        trace_tracing_mark_write((*(get_current())).tgid, ((b"iris_hfi_core_work_handler\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        cur_irq_state = (((2 as i32)) as u32);
        core = (*(cvp_driver)).cvp_core;
        if !(core).is_null() {
            device = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
        } else {
            { let mut __ret_do_once: bool = true;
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
    __warn_printk(((b"EVA Core is not created\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_eva_cvp_hfi_77();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
            cur_irq_state = (((1 as i32)) as u32);
            return (((1 as i32)) as u32);
        }
        mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
        cur_irq_state = (((3 as i32)) as u32);
        if (!(__core_in_valid_state(device))) {
            if warning_on {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Core not in init state\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"iris_hfi_core_work_handler\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                warning_on = ((0 as i32)) != 0;
            }
            break '__lbl_err_no_work;
        }
        warning_on = ((1 as i32)) != 0;
        if (!(((*(device)).callback).is_some())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: No interrupt callback function: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                        }
                    }
                }
            }
            break '__lbl_err_no_work;
        }
        if (__resume(device)) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Power enable failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_core_work_handler\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_err_no_work;
        }
        __core_clear_interrupt(device);
        num_responses = __response_handler(device);
        {
            if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s:: cvp_driver_debug num_responses = %d \0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), ((b"iris_hfi_core_work_handler\0".as_ptr()) as *const u8), num_responses) };
                    }
                }
            }
        }
    } // label: err_no_work
    intr_status = (*(device)).intr_status;
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !((((!(IS_ERR_OR_NULL((((*(device)).response_pkt) as *const core::ffi::c_void))))) && (((i) < (num_responses))))) { break '__kf_loop_1; }
            r = (((((*(device)).response_pkt).wrapping_offset((i) as isize))) as *mut msm_cvp_cb_info);
            rsp = (((((&raw mut (*(r)).response)) as *mut __anon_rec_932c6bc3df50)) as *mut core::ffi::c_void);
            if (!(__core_in_valid_state(device))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Ignore responses from %d to %d invalid state\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((i).wrapping_add((1 as i32))), num_responses) };
                            }
                        }
                    }
                }
                break '__kf_loop_1;
            }
            {
                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Processing response %d of %d, type %d\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), ((i).wrapping_add((1 as i32))), num_responses, (*(r)).response_type) };
                        }
                    }
                }
            }
            (((*(device)).callback).unwrap_unchecked())((*(r)).response_type, rsp);
        }
    }
    if (!((((intr_status) & ((((8 as i32)) as u32)))) != 0)) {
        enable_irq((*((*(device)).cvp_hal_data)).irq);
    }
    cur_irq_state = (((1 as i32)) as u32);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"iris_hfi_core_work_handler\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 3842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_hfi_isr(mut irq: i32, mut dev: *mut core::ffi::c_void) -> u32 {
    trace_tracing_mark_write((*(get_current())).tgid, ((b"iris_hfi_isr\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    disable_irq_nosync(((irq) as u32));
    trace_tracing_mark_write((*(get_current())).tgid, ((b"iris_hfi_isr\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return (((2 as i32)) as u32);
}

// source line 3861
unsafe extern "C" fn iris_hfi_wd_work_handler(mut work: *mut work_struct) {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut response: msm_cvp_cb_cmd_done = { let mut __init: msm_cvp_cb_cmd_done = core::mem::zeroed();
__init.device_id = (0 as u32);
__init };
    let mut cmd: u32 = (((8 as i32)) as u32);
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        device = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    } else {
        return;
    }
    if (msm_cvp_hw_wd_recovery) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Cleaning up as HW WD recovery is enable %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), msm_cvp_hw_wd_recovery) };
                    }
                }
            }
        }
        (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).print_sbm_regs).is_some())) { { (((*((*(device)).hal_ops)).print_sbm_regs).unwrap_unchecked())(device); } } else { { (0 as i32); } });
        (response).device_id = (0 as u32);
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Halt Tensilica\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        __write_register(device, (((786432 as i32)) as u32), (((1 as i32)) as u32));
        handle_sys_error(cmd, (((((&raw mut (response))) as *mut msm_cvp_cb_cmd_done)) as *mut core::ffi::c_void));
        enable_irq((*((*(device)).cvp_hal_data)).irq_wd);
    } else {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Crashing the device as HW WD recovery is disable %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), msm_cvp_hw_wd_recovery) };
                    }
                }
            }
        }
        {
            {
                __kabi_asm_msm_eva_cvp_hfi_78();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
}

// source line 3892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn iris_hfi_isr_wd(mut irq: i32, mut dev: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut iris_hfi_device = ((dev) as *mut iris_hfi_device);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Got HW WDOG IRQ\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    disable_irq_nosync(((irq) as u32));
    queue_work((*(device)).cvp_workq, (((&raw mut (iris_hfi_wd_work))) as *mut work_struct));
    return (((1 as i32)) as u32);
}

// source line 3902
unsafe extern "C" fn __init_reset_clk(mut res: *mut msm_cvp_platform_resources, mut reset_index: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut rst: *mut reset_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_control);
    let mut rst_info: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut rst_set: *mut reset_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_set);
    '__lbl_skip_reset_init: {
        rc = (0 as i32);
        rst_set = (((&raw mut (*(res)).reset_set)) as *mut reset_set);
        if (!(!((*(rst_set)).reset_tbl).is_null())) {
            return (0 as i32);
        }
        rst_info = (((((*(rst_set)).reset_tbl).wrapping_offset((reset_index) as isize))) as *mut reset_info);
        rst = (*(rst_info)).rst;
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: reset_clk: name %s rst %pK required_stage=%d\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((*((*(rst_set)).reset_tbl).wrapping_offset((reset_index) as isize))).name, rst, (*(rst_info)).required_stage) };
                    }
                }
            }
        }
        if !(rst).is_null() {
            break '__lbl_skip_reset_init;
        }
        if (((*(rst_info)).required_stage) == ((((1 as i32)) as u32))) {
            rst = reset_control_get_exclusive_released((((&raw mut (*((*(res)).pdev)).dev)) as *mut device), ((*((*(rst_set)).reset_tbl).wrapping_offset((reset_index) as isize))).name);
            if __kforge_is_err(((rst) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((rst) as *const core::ffi::c_void))) as i32);
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: reset get exclusive fail %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                            }
                        }
                    }
                }
                return rc;
            }
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: reset_clk: name %s get exclusive rst %llx\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((*((*(rst_set)).reset_tbl).wrapping_offset((reset_index) as isize))).name, rst) };
                        }
                    }
                }
            }
        } else {
            if (((*(rst_info)).required_stage) == ((0 as u32))) {
                rst = devm_reset_control_get((((&raw mut (*((*(res)).pdev)).dev)) as *mut device), ((*((*(rst_set)).reset_tbl).wrapping_offset((reset_index) as isize))).name);
                if __kforge_is_err(((rst) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((rst) as *const core::ffi::c_void))) as i32);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: reset get fail %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    return rc;
                }
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: reset_clk: name %s get rst %llx\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((*((*(rst_set)).reset_tbl).wrapping_offset((reset_index) as isize))).name, rst) };
                            }
                        }
                    }
                }
            } else {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid reset stage\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
        ((*((*(rst_set)).reset_tbl).wrapping_offset((reset_index) as isize))).rst = rst;
        (*(rst_info)).state = (0 as u32);
        return (0 as i32);
    } // label: skip_reset_init
    return rc;
    0 as i32
}

// source line 3955
unsafe extern "C" fn __reset_control_assert_name(mut device: *mut iris_hfi_device, mut name: *const u8) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut rc: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    {
        rcinfo = ((((((*((*(device)).res)).reset_set).reset_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut reset_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rcinfo; let __nv = (__old).wrapping_offset(1); rcinfo = __nv; __nv }; }
            if !(((rcinfo) < ((((((((*((*(device)).res)).reset_set).reset_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut reset_info)).wrapping_offset((((*((*(device)).res)).reset_set).count) as isize)))) { break '__kf_loop_1; }
            if (strcmp((*(rcinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            found = ((1 as i32)) != 0;
            rc = reset_control_assert((*(rcinfo)).rst);
            if (rc) != 0 {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to assert reset control (%s), rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__reset_control_assert_name\0".as_ptr()) as *const u8), (*(rcinfo)).name, rc) };
                        }
                    }
                }
            } else {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: assert reset control (%s)\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__reset_control_assert_name\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                        }
                    }
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: reset control (%s) not found\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__reset_control_assert_name\0".as_ptr()) as *const u8), name) };
                    }
                }
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 3986
unsafe extern "C" fn __reset_control_deassert_name(mut device: *mut iris_hfi_device, mut name: *const u8) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut rc: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    {
        rcinfo = ((((((*((*(device)).res)).reset_set).reset_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut reset_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rcinfo; let __nv = (__old).wrapping_offset(1); rcinfo = __nv; __nv }; }
            if !(((rcinfo) < ((((((((*((*(device)).res)).reset_set).reset_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut reset_info)).wrapping_offset((((*((*(device)).res)).reset_set).count) as isize)))) { break '__kf_loop_1; }
            if (strcmp((*(rcinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            found = ((1 as i32)) != 0;
            rc = reset_control_deassert((*(rcinfo)).rst);
            if (rc) != 0 {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: deassert reset control for (%s) failed, rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__reset_control_deassert_name\0".as_ptr()) as *const u8), (*(rcinfo)).name, rc) };
                        }
                    }
                }
            } else {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: deassert reset control (%s)\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__reset_control_deassert_name\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                        }
                    }
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: reset control (%s) not found\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__reset_control_deassert_name\0".as_ptr()) as *const u8), name) };
                    }
                }
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 4016
unsafe extern "C" fn __reset_control_acquire(mut device: *mut iris_hfi_device, mut name: *const u8) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut rc: i32 = 0 as i32;
    let mut found: bool = false;
    let mut max_retries: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rcinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
                rc = (0 as i32);
                found = ((0 as i32)) != 0;
                max_retries = (10 as i32);
                rcinfo = ((((((*((*(device)).res)).reset_set).reset_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut reset_info);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((rcinfo) < ((((((((*((*(device)).res)).reset_set).reset_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut reset_info)).wrapping_offset((((*((*(device)).res)).reset_set).count) as isize))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (strcmp((*(rcinfo)).name, name)) != 0 {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                found = ((1 as i32)) != 0;
                if (((*(rcinfo)).state) == ((((1 as i32)) as u32))) {
                    return rc;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: acquire_again
            2 => {
                rc = reset_control_acquire((*(rcinfo)).rst);
                if (rc) != 0 {
                    if ((rc) == (((16 as i32)).wrapping_neg())) {
                        usleep_range((((500 as i32)) as u64), (((1000 as i32)) as u64));
                        { let __old = max_retries; let __nv = (__old).wrapping_sub(1); max_retries = __nv; __old };
                        if (max_retries) != 0 {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        } else {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s acquire %s -EBUSY\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__reset_control_acquire\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                                        }
                                    }
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                        }
                    } else {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: acquire failed (%s) rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__reset_control_acquire\0".as_ptr()) as *const u8), (*(rcinfo)).name, rc) };
                                    }
                                }
                            }
                        }
                        rc = ((22 as i32)).wrapping_neg();
                    }
                } else {
                    {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: reset acquire succeed (%s)\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__reset_control_acquire\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                                }
                            }
                        }
                    }
                    (*(rcinfo)).state = (((1 as i32)) as u32);
                }
                __kforge_lbl = 4; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = rcinfo; let __nv = (__old).wrapping_offset(1); rcinfo = __nv; __nv };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                if (!(found)) {
                    {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: reset control (%s) not found\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__reset_control_acquire\0".as_ptr()) as *const u8), name) };
                                }
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4066
unsafe extern "C" fn __reset_control_release(mut device: *mut iris_hfi_device, mut name: *const u8) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut rc: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    {
        rcinfo = ((((((*((*(device)).res)).reset_set).reset_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut reset_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rcinfo; let __nv = (__old).wrapping_offset(1); rcinfo = __nv; __nv }; }
            if !(((rcinfo) < ((((((((*((*(device)).res)).reset_set).reset_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut reset_info)).wrapping_offset((((*((*(device)).res)).reset_set).count) as isize)))) { break '__kf_loop_1; }
            if (strcmp((*(rcinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            found = ((1 as i32)) != 0;
            if (((*(rcinfo)).state) != ((((1 as i32)) as u32))) {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Double releasing reset clk?\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            reset_control_release((*(rcinfo)).rst);
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: reset release succeed (%s)\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__reset_control_release\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                        }
                    }
                }
            }
            (*(rcinfo)).state = (((2 as i32)) as u32);
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: reset control (%s) not found\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__reset_control_release\0".as_ptr()) as *const u8), name) };
                    }
                }
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 4095
unsafe extern "C" fn __deinit_bus(mut device: *mut iris_hfi_device) {
    let mut bus: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    if (!(!(device).is_null())) {
        return;
    }
    kfree(((((*(device)).bus_vote).data) as *const core::ffi::c_void));
    (*(device)).bus_vote = CVP_DEFAULT_BUS_VOTE;
    {
        bus = ((((((*((*(device)).res)).bus_set).bus_tbl).wrapping_offset((((((*((*(device)).res)).bus_set).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut bus_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bus; let __nv = (__old).wrapping_offset(-1); bus = __nv; __nv }; }
            if !(((bus) >= (((((((*((*(device)).res)).bus_set).bus_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut bus_info)))) { break '__kf_loop_1; }
            dev_set_drvdata((*(bus)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            icc_put((*(bus)).client);
            (*(bus)).client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
        }
    }
}

// source line 4112
unsafe extern "C" fn __init_bus(mut device: *mut iris_hfi_device) -> i32 {
    let mut bus: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    let mut rc: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_err_add_dev: {
        bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
        rc = (0 as i32);
        if (!(!(device).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            bus = ((((((*((*(device)).res)).bus_set).bus_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut bus_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bus; let __nv = (__old).wrapping_offset(1); bus = __nv; __nv }; }
                if !(((bus) < ((((((((*((*(device)).res)).bus_set).bus_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut bus_info)).wrapping_offset((((*((*(device)).res)).bus_set).count) as isize)))) { break '__kf_loop_1; }
                { let mut __ret_warn_on: i32 = (((!((!(!(dev_get_drvdata((((*(bus)).dev) as *const device))).is_null()))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s's drvdata already set\n\0".as_ptr()) as *const u8), dev_name((((*(bus)).dev) as *const device)));
    __kabi_asm_msm_eva_cvp_hfi_79();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                dev_set_drvdata((*(bus)).dev, ((device) as *mut core::ffi::c_void));
                (*(bus)).client = of_icc_get((*(bus)).dev, (*(bus)).name);
                if IS_ERR_OR_NULL((((*(bus)).client) as *const core::ffi::c_void)) {
                    rc = (({ let __kf_elvis = __kforge_ptr_err((((*(bus)).client) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((521 as i32)).wrapping_neg()) as i64) } }) as i32);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to register bus %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(bus)).name, rc) };
                                }
                            }
                        }
                    }
                    (*(bus)).client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
                    break '__lbl_err_add_dev;
                }
            }
        }
        return (0 as i32);
    } // label: err_add_dev
    __deinit_bus(device);
    return rc;
    0 as i32
}

// source line 4146
unsafe extern "C" fn __deinit_regulators(mut device: *mut iris_hfi_device) {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    {
        rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset((((((*((*(device)).res)).regulator_set).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut regulator_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(-1); rinfo = __nv; __nv }; }
            if !(((rinfo) >= (((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)))) { break '__kf_loop_1; }
            if !((*(rinfo)).regulator).is_null() {
                regulator_put((*(rinfo)).regulator);
                (*(rinfo)).regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
            }
        }
    }
}

// source line 4158
unsafe extern "C" fn __init_regulators(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    '__lbl_err_reg_get: {
        rc = (0 as i32);
        rinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
        {
            rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(1); rinfo = __nv; __nv }; }
                if !(((rinfo) < ((((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)).wrapping_offset((((*((*(device)).res)).regulator_set).count) as isize)))) { break '__kf_loop_1; }
                (*(rinfo)).regulator = regulator_get((((&raw mut (*((*((*(device)).res)).pdev)).dev)) as *mut device), (((*(rinfo)).name) as *const u8));
                if IS_ERR_OR_NULL((((*(rinfo)).regulator) as *const core::ffi::c_void)) {
                    rc = (({ let __kf_elvis = __kforge_ptr_err((((*(rinfo)).regulator) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((521 as i32)).wrapping_neg()) as i64) } }) as i32);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get regulator: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(rinfo)).name) };
                                }
                            }
                        }
                    }
                    (*(rinfo)).regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                    break '__lbl_err_reg_get;
                }
            }
        }
        return (0 as i32);
    } // label: err_reg_get
    __deinit_regulators(device);
    return rc;
    0 as i32
}

// source line 4182
unsafe extern "C" fn __deinit_subcaches(mut device: *mut iris_hfi_device) {
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    '__lbl_exit: {
        sinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: deinit_subcaches: invalid device %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        if (!(is_sys_cache_present(device))) {
            break '__lbl_exit;
        }
        {
            sinfo = ((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset((((((*((*(device)).res)).subcache_set).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut subcache_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sinfo; let __nv = (__old).wrapping_offset(-1); sinfo = __nv; __nv }; }
                if !(((sinfo) >= (((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info)))) { break '__kf_loop_1; }
                if !((*(sinfo)).subcache).is_null() {
                    {
                        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: deinit_subcaches: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(sinfo)).name) };
                                }
                            }
                        }
                    }
                    llcc_slice_putd((*(sinfo)).subcache);
                    (*(sinfo)).subcache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llcc_slice_desc);
                }
            }
        }
    } // label: exit
    return;
}

// source line 4208
unsafe extern "C" fn __init_subcaches(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    '__lbl_err_subcache_get: {
        rc = (0 as i32);
        sinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: init_subcaches: invalid device %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(is_sys_cache_present(device))) {
            return (0 as i32);
        }
        {
            sinfo = ((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sinfo; let __nv = (__old).wrapping_offset(1); sinfo = __nv; __nv }; }
                if !(((sinfo) < ((((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info)).wrapping_offset((((*((*(device)).res)).subcache_set).count) as isize)))) { break '__kf_loop_1; }
                if (!((strcmp(((b"cvp\0".as_ptr()) as *const u8), (*(sinfo)).name)) != 0)) {
                    (*(sinfo)).subcache = llcc_slice_getd((((28 as i32)) as u32));
                } else {
                    if (!((strcmp(((b"cvpfw\0".as_ptr()) as *const u8), (*(sinfo)).name)) != 0)) {
                        (*(sinfo)).subcache = llcc_slice_getd((((32 as i32)) as u32));
                    } else {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid subcache name %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(sinfo)).name) };
                                    }
                                }
                            }
                        }
                    }
                }
                if IS_ERR_OR_NULL((((*(sinfo)).subcache) as *const core::ffi::c_void)) {
                    rc = (((if (__kforge_ptr_err((((*(sinfo)).subcache) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err((((*(sinfo)).subcache) as *const core::ffi::c_void)) } else { ((((521 as i32)).wrapping_neg()) as i64) })) as i32);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: init_subcaches: invalid subcache: %s rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(sinfo)).name, rc) };
                                }
                            }
                        }
                    }
                    (*(sinfo)).subcache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llcc_slice_desc);
                    break '__lbl_err_subcache_get;
                }
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: init_subcaches: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(sinfo)).name) };
                            }
                        }
                    }
                }
            }
        }
        return (0 as i32);
    } // label: err_subcache_get
    __deinit_subcaches(device);
    return rc;
    0 as i32
}

// source line 4251
unsafe extern "C" fn __init_resources(mut device: *mut iris_hfi_device, mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_init_clocks: {
        '__lbl_err_init_bus: {
            '__lbl_err_init_reset_clk: {
                rc = (0 as i32);
                trace_tracing_mark_write((*(get_current())).tgid, ((b"__init_resources\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                rc = __init_regulators(device);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get all regulators\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    return ((19 as i32)).wrapping_neg();
                }
                rc = msm_cvp_init_clocks(device);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to init clocks\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    rc = ((19 as i32)).wrapping_neg();
                    break '__lbl_err_init_clocks;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (((*((*(device)).res)).reset_set).count))) { break '__kf_loop_1; }
                        rc = __init_reset_clk(res, i);
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to init reset clocks\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            rc = ((19 as i32)).wrapping_neg();
                            break '__lbl_err_init_reset_clk;
                        }
                    }
                }
                rc = __init_bus(device);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to init bus: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_err_init_bus;
                }
                rc = __init_subcaches(device);
                if (rc) != 0 {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to init subcaches: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                            }
                        }
                    }
                }
                (*(device)).sys_init_capabilities = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((23424 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((23424 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_cvp_capability);
                trace_tracing_mark_write((*(get_current())).tgid, ((b"__init_resources\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
                return rc;
            } // label: err_init_reset_clk
        } // label: err_init_bus
        msm_cvp_deinit_clocks(device);
    } // label: err_init_clocks
    __deinit_regulators(device);
    return rc;
    0 as i32
}

// source line 4304
unsafe extern "C" fn __deinit_resources(mut device: *mut iris_hfi_device) {
    __deinit_subcaches(device);
    __deinit_bus(device);
    msm_cvp_deinit_clocks(device);
    __deinit_regulators(device);
    kfree((((*(device)).sys_init_capabilities) as *const core::ffi::c_void));
    (*(device)).sys_init_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_capability);
}

// source line 4314
unsafe extern "C" fn __disable_regulator_impl(mut rinfo: *mut regulator_info, mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_disable_regulator_failed: {
        rc = (0 as i32);
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Disabling regulator %s\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(rinfo)).name) };
                    }
                }
            }
        }
        rc = __acquire_regulator(rinfo, device);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to acquire control on %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(rinfo)).name) };
                        }
                    }
                }
            }
            break '__lbl_disable_regulator_failed;
        }
        rc = regulator_disable((*(rinfo)).regulator);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to disable %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(rinfo)).name, rc) };
                        }
                    }
                }
            }
            break '__lbl_disable_regulator_failed;
        }
        return (0 as i32);
    } // label: disable_regulator_failed
    msm_cvp_res_handle_fatal_hw_error((*(device)).res, ((1 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 4357
unsafe extern "C" fn __disable_hw_power_collapse(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!((msm_cvp_fw_low_power_mode) != 0)) {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Not enabling hardware power collapse\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                    }
                }
            }
        }
        return (0 as i32);
    }
    rc = __take_back_regulators(device);
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s : Failed to disable HW power collapse %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__disable_hw_power_collapse\0".as_ptr()) as *const u8), rc) };
                }
            }
        }
    }
    return rc;
}

// source line 4374
unsafe extern "C" fn __enable_regulator(mut device: *mut iris_hfi_device, mut name: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    {
        rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(1); rinfo = __nv; __nv }; }
            if !(((rinfo) < ((((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)).wrapping_offset((((*((*(device)).res)).regulator_set).count) as isize)))) { break '__kf_loop_1; }
            if (strcmp((((*(rinfo)).name) as *const u8), name)) != 0 {
                continue '__kf_loop_1;
            }
            rc = regulator_enable((*(rinfo)).regulator);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(rinfo)).name, rc) };
                            }
                        }
                    }
                }
                return rc;
            }
            if (!((regulator_is_enabled((*(rinfo)).regulator)) != 0)) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: regulator %s not enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__enable_regulator\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                            }
                        }
                    }
                }
                regulator_disable((*(rinfo)).regulator);
                return ((22 as i32)).wrapping_neg();
            }
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Enabled regulator %s\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(rinfo)).name) };
                        }
                    }
                }
            }
            return (0 as i32);
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: regulator %s not found\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), name) };
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 4405
unsafe extern "C" fn __disable_regulator(mut device: *mut iris_hfi_device, mut name: *const u8) -> i32 {
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    {
        rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset((((((*((*(device)).res)).regulator_set).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut regulator_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(-1); rinfo = __nv; __nv }; }
            if !(((rinfo) >= (((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)))) { break '__kf_loop_1; }
            if (strcmp((((*(rinfo)).name) as *const u8), name)) != 0 {
                continue '__kf_loop_1;
            }
            __disable_regulator_impl(rinfo, device);
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s Disabled regulator %s\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"__disable_regulator\0".as_ptr()) as *const u8), name) };
                        }
                    }
                }
            }
            return (0 as i32);
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s regulator %s not found\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__disable_regulator\0".as_ptr()) as *const u8), name) };
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 4424
unsafe extern "C" fn __enable_subcaches(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut c: u32 = 0 as u32;
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    '__lbl_err_activate_fail: {
        rc = (0 as i32);
        c = (0 as u32);
        if (((((msm_cvp_syscache_disable) as i32)) != 0) || ((!(is_sys_cache_present(device))))) {
            return (0 as i32);
        }
        {
            sinfo = ((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sinfo; let __nv = (__old).wrapping_offset(1); sinfo = __nv; __nv }; }
                if !(((sinfo) < ((((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info)).wrapping_offset((((*((*(device)).res)).subcache_set).count) as isize)))) { break '__kf_loop_1; }
                rc = llcc_slice_activate((*(sinfo)).subcache);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to activate %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(sinfo)).name, rc) };
                                }
                            }
                        }
                    }
                    msm_cvp_res_handle_fatal_hw_error((*(device)).res, ((1 as i32)) != 0);
                    break '__lbl_err_activate_fail;
                }
                (*(sinfo)).isactive = ((1 as i32)) != 0;
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Activated subcache %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(sinfo)).name) };
                            }
                        }
                    }
                }
                { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old };
            }
        }
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Activated %d Subcaches to CVP\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), c) };
                    }
                }
            }
        }
        return (0 as i32);
    } // label: err_activate_fail
    __release_subcaches(device);
    __disable_subcaches(device);
    return (0 as i32);
    0 as i32
}

// source line 4460
unsafe extern "C" fn __set_subcaches(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut c: u32 = 0 as u32;
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    let mut resource: [u32; 52] = core::mem::zeroed::<[u32; 52]>();
    let mut sc_res_info: *mut cvp_hfi_resource_syscache_info_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_resource_syscache_info_type);
    let mut sc_res: *mut cvp_hfi_resource_subcache_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_resource_subcache_type);
    let mut rhdr: cvp_resource_hdr = core::mem::zeroed::<cvp_resource_hdr>();
    '__lbl_err_fail_set_subacaches: {
        rc = (0 as i32);
        c = (0 as u32);
        if ((((((*((*(device)).res)).sys_cache_res_set) as i32)) != 0) || ((((msm_cvp_syscache_disable) as i32)) != 0)) {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Subcaches already set or disabled\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            return (0 as i32);
        }
        memset((((((&raw mut (resource))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (208 as u64));
        sc_res_info = (((((&raw mut (resource))) as *mut u32)) as *mut cvp_hfi_resource_syscache_info_type);
        sc_res = (((((((&raw mut (*(sc_res_info)).rg_subcache_entries)) as *mut cvp_hfi_resource_subcache_type)).wrapping_offset(((0 as i32)) as isize))) as *mut cvp_hfi_resource_subcache_type);
        {
            sinfo = ((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sinfo; let __nv = (__old).wrapping_offset(1); sinfo = __nv; __nv }; }
                if !(((sinfo) < ((((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info)).wrapping_offset((((*((*(device)).res)).subcache_set).count) as isize)))) { break '__kf_loop_1; }
                if (*(sinfo)).isactive {
                    ((*(sc_res).wrapping_offset((c) as isize))).size = (((*((*(sinfo)).subcache)).slice_size) as u32);
                    ((*(sc_res).wrapping_offset((c) as isize))).sc_id = (*((*(sinfo)).subcache)).slice_id;
                    { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old };
                }
            }
        }
        if (c) != 0 {
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Setting %d Subcaches\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), c) };
                        }
                    }
                }
            }
            (rhdr).resource_handle = ((sc_res_info) as *mut core::ffi::c_void);
            (rhdr).resource_id = (((1 as i32)) as u32);
            (*(sc_res_info)).num_entries = c;
            rc = __core_set_resource(device, (((&raw mut (rhdr))) as *mut cvp_resource_hdr), ((sc_res_info) as *mut core::ffi::c_void));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to set subcaches %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                            }
                        }
                    }
                }
                break '__lbl_err_fail_set_subacaches;
            }
            {
                sinfo = ((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = sinfo; let __nv = (__old).wrapping_offset(1); sinfo = __nv; __nv }; }
                    if !(((sinfo) < ((((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info)).wrapping_offset((((*((*(device)).res)).subcache_set).count) as isize)))) { break '__kf_loop_2; }
                    if (*(sinfo)).isactive {
                        (*(sinfo)).isset = ((1 as i32)) != 0;
                    }
                }
            }
            {
                if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Set Subcaches done to CVP\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                        }
                    }
                }
            }
            (*((*(device)).res)).sys_cache_res_set = ((1 as i32)) != 0;
        }
        return (0 as i32);
    } // label: err_fail_set_subacaches
    __disable_subcaches(device);
    return (0 as i32);
    0 as i32
}

// source line 4523
unsafe extern "C" fn __release_subcaches(mut device: *mut iris_hfi_device) -> i32 {
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    let mut rc: i32 = (0 as i32);
    let mut c: u32 = (0 as u32);
    let mut resource: [u32; 52] = core::mem::zeroed::<[u32; 52]>();
    let mut sc_res_info: *mut cvp_hfi_resource_syscache_info_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_resource_syscache_info_type);
    let mut sc_res: *mut cvp_hfi_resource_subcache_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_resource_subcache_type);
    let mut rhdr: cvp_resource_hdr = core::mem::zeroed::<cvp_resource_hdr>();
    if (((((msm_cvp_syscache_disable) as i32)) != 0) || ((!(is_sys_cache_present(device))))) {
        return (0 as i32);
    }
    memset((((((&raw mut (resource))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (208 as u64));
    sc_res_info = (((((&raw mut (resource))) as *mut u32)) as *mut cvp_hfi_resource_syscache_info_type);
    sc_res = (((((((&raw mut (*(sc_res_info)).rg_subcache_entries)) as *mut cvp_hfi_resource_subcache_type)).wrapping_offset(((0 as i32)) as isize))) as *mut cvp_hfi_resource_subcache_type);
    {
        sinfo = ((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset((((((*((*(device)).res)).subcache_set).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut subcache_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sinfo; let __nv = (__old).wrapping_offset(-1); sinfo = __nv; __nv }; }
            if !(((sinfo) >= (((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info)))) { break '__kf_loop_1; }
            if (*(sinfo)).isset {
                ((*(sc_res).wrapping_offset((c) as isize))).size = (((*((*(sinfo)).subcache)).slice_size) as u32);
                ((*(sc_res).wrapping_offset((c) as isize))).sc_id = (*((*(sinfo)).subcache)).slice_id;
                { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old };
                (*(sinfo)).isset = ((0 as i32)) != 0;
            }
        }
    }
    if ((c) > ((0 as u32))) {
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Releasing %d subcaches\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), c) };
                    }
                }
            }
        }
        (rhdr).resource_handle = ((sc_res_info) as *mut core::ffi::c_void);
        (rhdr).resource_id = (((1 as i32)) as u32);
        rc = __core_release_resource(device, (((&raw mut (rhdr))) as *mut cvp_resource_hdr));
        if (rc) != 0 {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to release %d subcaches\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), c) };
                    }
                }
            }
        }
    }
    (*((*(device)).res)).sys_cache_res_set = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 4568
unsafe extern "C" fn __disable_subcaches(mut device: *mut iris_hfi_device) -> i32 {
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    let mut rc: i32 = (0 as i32);
    if (((((msm_cvp_syscache_disable) as i32)) != 0) || ((!(is_sys_cache_present(device))))) {
        return (0 as i32);
    }
    {
        sinfo = ((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset((((((*((*(device)).res)).subcache_set).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut subcache_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sinfo; let __nv = (__old).wrapping_offset(-1); sinfo = __nv; __nv }; }
            if !(((sinfo) >= (((((((*((*(device)).res)).subcache_set).subcache_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut subcache_info)))) { break '__kf_loop_1; }
            if (*(sinfo)).isactive {
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: De-activate subcache %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (*(sinfo)).name) };
                            }
                        }
                    }
                }
                rc = llcc_slice_deactivate((*(sinfo)).subcache);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to de-activate %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(sinfo)).name, rc) };
                                }
                            }
                        }
                    }
                }
                (*(sinfo)).isactive = ((0 as i32)) != 0;
            }
        }
    }
    return (0 as i32);
}

// source line 4594
unsafe extern "C" fn interrupt_init_iris2(mut device: *mut iris_hfi_device) {
    let mut mask_val: u32 = (0 as u32);
    mask_val = ((__read_register(device, (((720912 as i32)) as u32))) as u32);
    { let __old = mask_val; let __nv = (__old & ((((!((100 as i32)))) as u32))); mask_val = __nv; __nv };
    __write_register(device, (((720912 as i32)) as u32), mask_val);
    {
        if (((msm_cvp_debug) & ((512 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Init irq: reg: %x, mask value %x\n\0".as_ptr()) as *const u8), get_debug_level_str((512 as i32)), (720912 as i32), mask_val) };
                }
            }
        }
    }
    mask_val = (0 as u32);
    mask_val = ((__read_register(device, (((4 as i32)) as u32))) as u32);
    { let __old = mask_val; let __nv = (__old & ((((!((256 as i32)))) as u32))); mask_val = __nv; __nv };
    __write_register(device, (((4 as i32)) as u32), mask_val);
    {
        if (((msm_cvp_debug) & ((512 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Init irq_wd: reg: %x, mask value %x\n\0".as_ptr()) as *const u8), get_debug_level_str((512 as i32)), (4 as i32), mask_val) };
                }
            }
        }
    }
}

// source line 4615
unsafe extern "C" fn setup_dsp_uc_memmap_vpu5(mut device: *mut iris_hfi_device) {
    __write_register(device, (((655412 as i32)) as u32), ((*(device)).dsp_iface_q_table).align_device_addr);
    __write_register(device, (((655416 as i32)) as u32), ((*(device)).dsp_iface_q_table).align_device_addr);
    __write_register(device, (((655420 as i32)) as u32), (((*(device)).dsp_iface_q_table).mem_data).size);
}

// source line 4632
unsafe extern "C" fn __set_ubwc_config(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_set_property_packet);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_to_set_ubwc_config: {
        rc = (0 as i32);
        if (!(!((*((*(device)).res)).ubwc_config).is_null())) {
            return (0 as i32);
        }
        pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hfi_cmd_sys_set_property_packet);
        rc = (if ((((!(device).is_null()) && (!((*(device)).pkt_ops).is_null()))) && (((*((*(device)).pkt_ops)).sys_ubwc_config).is_some())) { (((*((*(device)).pkt_ops)).sys_ubwc_config).unwrap_unchecked())(pkt, (*((*(device)).res)).ubwc_config) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: ubwc config setting to FW failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            rc = ((39 as i32)).wrapping_neg();
            break '__lbl_fail_to_set_ubwc_config;
        }
        if (__iface_cmdq_write(device, ((pkt) as *mut core::ffi::c_void))) != 0 {
            rc = ((39 as i32)).wrapping_neg();
            break '__lbl_fail_to_set_ubwc_config;
        }
    } // label: fail_to_set_ubwc_config
    kfree(((pkt) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 4663
unsafe extern "C" fn __iris_power_on(mut device: *mut iris_hfi_device) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_vote_buses: {
        '__lbl_fail_enable_controller: {
            '__lbl_fail_enable_core: {
                rc = (0 as i32);
                if (*(device)).power_enabled {
                    return (0 as i32);
                }
                rc = __vote_buses(device, ((*(device)).bus_vote).data, ((((*(device)).bus_vote).data_count) as i32));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to vote buses, err: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_vote_buses;
                }
                rc = (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).power_on_controller).is_some())) { (((*((*(device)).hal_ops)).power_on_controller).unwrap_unchecked())(device) } else { (0 as i32) });
                if (rc) != 0 {
                    break '__lbl_fail_enable_controller;
                }
                rc = (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).power_on_core).is_some())) { (((*((*(device)).hal_ops)).power_on_core).unwrap_unchecked())(device) } else { (0 as i32) });
                if (rc) != 0 {
                    break '__lbl_fail_enable_core;
                }
                rc = msm_cvp_scale_clocks(device);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to scale clocks, perf may regress\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                                }
                            }
                        }
                    }
                    rc = (0 as i32);
                } else {
                    {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Done with scaling\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                                }
                            }
                        }
                    }
                }
                (*(device)).power_enabled = ((1 as i32)) != 0;
                __write_register(device, (((852544 as i32)) as u32), (((1 as i32)) as u32));
                __write_register(device, (((851976 as i32)) as u32), (((3 as i32)) as u32));
                core = (*(cvp_driver)).cvp_core;
                if !(core).is_null() {
                    __write_register(device, (((721016 as i32)) as u32), (*(core)).soc_version);
                    if (((*(core)).soc_version) == ((((131072 as i32)) as u32))) {
                        __write_register(device, (((1023780 as i32)) as u32), (((1 as i32)) as u32));
                    }
                }
                __enter_cpu_noc_lpi(device, (((1 as i32)) as u32));
                __enter_video_ctl_noc_lpi(device, (((1 as i32)) as u32));
                __enter_core_noc_lpi(device, (((1 as i32)) as u32));
                rc = (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).set_registers).is_some())) { (((*((*(device)).hal_ops)).set_registers).unwrap_unchecked())(device) } else { (0 as i32) });
                if (rc) != 0 {
                    break '__lbl_fail_enable_core;
                }
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Done with register set\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                            }
                        }
                    }
                }
                rc = (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).check_core_power_on).is_some())) { (((*((*(device)).hal_ops)).check_core_power_on).unwrap_unchecked())(device) } else { (0 as i32) });
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CORE power on failed %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_enable_core;
                }
                rc = (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).check_ctl_power_on).is_some())) { (((*((*(device)).hal_ops)).check_ctl_power_on).unwrap_unchecked())(device) } else { (0 as i32) });
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CTRL power on failed %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_enable_core;
                }
                (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).interrupt_init).is_some())) { { (((*((*(device)).hal_ops)).interrupt_init).unwrap_unchecked())(device); } } else { { (0 as i32); } });
                {
                    if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Done with interrupt enabling\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                            }
                        }
                    }
                }
                (*(device)).intr_status = (0 as u32);
                enable_irq((*((*(device)).cvp_hal_data)).irq);
                __write_register(device, (((720980 as i32)) as u32), (((7 as i32)) as u32));
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__iris_power_on\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cvp (eva) powered on\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"pwr\0".as_ptr()) as *mut u8)) };
}
 };
                return (0 as i32);
            } // label: fail_enable_core
            (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).power_off_controller).is_some())) { (((*((*(device)).hal_ops)).power_off_controller).unwrap_unchecked())(device) } else { (0 as i32) });
        } // label: fail_enable_controller
        __unvote_buses(device);
    } // label: fail_vote_buses
    (*(device)).power_enabled = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 4766
#[inline(always)]
unsafe extern "C" fn __suspend(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_tzbsp_suspend: {
        rc = (0 as i32);
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        } else {
            if (!((*(device)).power_enabled)) {
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Power already disabled\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                            }
                        }
                    }
                }
                return (0 as i32);
            }
        }
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Entering suspend\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                    }
                }
            }
        }
        rc = __tzbsp_set_cvp_state((0 as u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to suspend cvp core %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                        }
                    }
                }
            }
            break '__lbl_err_tzbsp_suspend;
        }
        __disable_subcaches(device);
        power_off_iris2(device);
        if (((((*((*(device)).res)).pm_qos).latency_us) != 0) && (!(((*((*(device)).res)).pm_qos).pm_qos_hdls).is_null())) {
            cvp_pm_qos_update(device, ((0 as i32)) != 0);
        }
        return rc;
    } // label: err_tzbsp_suspend
    return rc;
    0 as i32
}

// source line 4799
unsafe extern "C" fn power_off_iris2(mut device: *mut iris_hfi_device) {
    if (((!((*(device)).power_enabled))) || ((!((*((*(device)).res)).sw_power_collapsible)))) {
        return;
    }
    if (!(((((*(device)).intr_status) & ((((8 as i32)) as u32)))) != 0)) {
        disable_irq_nosync((*((*(device)).cvp_hal_data)).irq);
    }
    (*(device)).intr_status = (0 as u32);
    (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).power_off_core).is_some())) { (((*((*(device)).hal_ops)).power_off_core).unwrap_unchecked())(device) } else { (0 as i32) });
    (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).power_off_controller).is_some())) { (((*((*(device)).hal_ops)).power_off_controller).unwrap_unchecked())(device) } else { (0 as i32) });
    if (__unvote_buses(device)) != 0 {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to unvote for buses\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    (*(device)).power_enabled = ((0 as i32)) != 0;
    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cvp (eva) power collapsed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"pwr\0".as_ptr()) as *mut u8)) };
}

// source line 4821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __resume(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    '__lbl_err_iris_power_on: {
        '__lbl_err_set_cvp_state: {
            '__lbl_err_reset_core: {
                '__lbl_exit: {
                    rc = (0 as i32);
                    if (!(!(device).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                                    }
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    } else {
                        if (*(device)).power_enabled {
                            break '__lbl_exit;
                        } else {
                            if (!(__core_in_valid_state(device))) {
                                {
                                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016msm_cvp: %4s: iris_hfi_device in deinit state.\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                                            }
                                        }
                                    }
                                }
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                    core = (*(cvp_driver)).cvp_core;
                    {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Resuming from power collapse\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                                }
                            }
                        }
                    }
                    rc = __iris_power_on(device);
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to power on cvp\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                    }
                                }
                            }
                        }
                        break '__lbl_err_iris_power_on;
                    }
                    __setup_ucregion_memory_map(device);
                    rc = __tzbsp_set_cvp_state((((1 as i32)) as u32));
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to resume cvp core %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                    }
                                }
                            }
                        }
                        break '__lbl_err_set_cvp_state;
                    }
                    rc = __boot_firmware(device);
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to reset cvp core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                    }
                                }
                            }
                        }
                        break '__lbl_err_reset_core;
                    }
                    __set_threshold_registers(device);
                    if (((((*((*(device)).res)).pm_qos).latency_us) != 0) && (!(((*((*(device)).res)).pm_qos).pm_qos_hdls).is_null())) {
                        cvp_pm_qos_update(device, ((1 as i32)) != 0);
                    }
                    __sys_set_debug(device, ((msm_cvp_fw_debug) as u32));
                    __enable_subcaches(device);
                    __set_subcaches(device);
                    __dsp_resume(device);
                    {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Resumed from power collapse\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                                }
                            }
                        }
                    }
                } // label: exit
                if (((*(device)).last_packet_type) != ((((65538 as i32)) as u32))) {
                    (*(device)).skip_pc_count = (0 as u32);
                }
                return rc;
            } // label: err_reset_core
            __tzbsp_set_cvp_state((0 as u32));
        } // label: err_set_cvp_state
        power_off_iris2(device);
    } // label: err_iris_power_on
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to resume from power collapse\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    return rc;
    0 as i32
}

// source line 4894
unsafe extern "C" fn __power_on_init(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_iris_init: {
        rc = (0 as i32);
        rc = __init_resources(device, (*(device)).res);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to init resources: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                        }
                    }
                }
            }
            return rc;
        }
        rc = __initialize_packetization(device);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to initialize packetization\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_fail_iris_init;
        }
        rc = __iris_power_on(device);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to power on iris in in load_fw\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_fail_iris_init;
        }
        return rc;
    } // label: fail_iris_init
    __deinit_resources(device);
    return rc;
    0 as i32
}

// source line 4923
unsafe extern "C" fn __load_fw(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_load_fw: {
        rc = (0 as i32);
        if (((((!((*((*(device)).res)).use_non_secure_pil))) && ((!(((*((*(device)).res)).firmware_base) != 0))))) || (((((*((*(device)).res)).use_non_secure_pil) as i32)) != 0)) {
            rc = load_cvp_fw_impl(device);
            if (rc) != 0 {
                break '__lbl_fail_load_fw;
            }
        }
        return rc;
    } // label: fail_load_fw
    power_off_iris2(device);
    return rc;
    0 as i32
}

// source line 4940
unsafe extern "C" fn __unload_fw(mut device: *mut iris_hfi_device) {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        return;
    }
    if (!(((((*(device)).resources).fw).cookie) != 0)) {
        return;
    }
    cancel_delayed_work((((&raw mut (iris_hfi_pm_work))) as *mut delayed_work));
    if (((*(device)).state) != ((((1 as i32)) as u32))) {
        { let mut _wq: *mut workqueue_struct = (*(device)).iris_pm_workq;
__flush_workqueue(_wq);
 };
    }
    unload_cvp_fw_impl(device);
    __interface_queues_release(device);
    power_off_iris2(device);
    __deinit_resources(device);
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Firmware unloaded\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
}

// source line 4962
unsafe extern "C" fn iris_hfi_get_fw_info(mut dev: *mut core::ffi::c_void, mut fw_info: *mut cvp_hal_fw_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    '__lbl_fail_version_string: {
        i = (0 as i32);
        device = ((dev) as *mut iris_hfi_device);
        if (((!(!(device).is_null()))) || ((!(!(fw_info).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid parameter: device = %pK fw_info = %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_get_fw_info\0".as_ptr()) as *const u8), device, fw_info) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
        '__kf_loop_1: while (((((((*((((&raw mut (*(cvp_driver)).fw_version)) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as i32)) != ((86 as i32)))) && (((i) < ((128 as i32))))) {
        }
        if ((i) == ((127 as i32))) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Iris version string is not proper\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            (*((((&raw mut (*(fw_info)).version)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            break '__lbl_fail_version_string;
        }
        memcpy((((((((((&raw mut (*(fw_info)).version)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (*(cvp_driver)).fw_version)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((128 as i32)) as u64));
        (*((((&raw mut (*(fw_info)).version)) as *mut u8)).wrapping_offset(((127 as i32)) as isize)) = (0 as u8);
    } // label: fail_version_string
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: F/W version retrieved : %s\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), (((&raw mut (*(fw_info)).version)) as *mut u8)) };
                }
            }
        }
    }
    (*(fw_info)).base_addr = (*((*(device)).cvp_hal_data)).firmware_base;
    (*(fw_info)).register_base = (((*((*(device)).res)).register_base) as i32);
    (*(fw_info)).register_size = (((*((*(device)).cvp_hal_data)).register_size) as i32);
    (*(fw_info)).irq = (((*((*(device)).cvp_hal_data)).irq) as i32);
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 5000
unsafe extern "C" fn iris_hfi_get_core_capabilities(mut dev: *mut core::ffi::c_void) -> i32 {
    {
        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s not supported yet!\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((b"iris_hfi_get_core_capabilities\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 5055
unsafe extern "C" fn __print_reg_details_errlog3_low(mut val: u32) {
    let mut mid: u32 = 0 as u32;
    let mut sid: u32 = 0 as u32;
    mid = ((((val) >> (((5 as i32)) as u32))) & ((((31 as i32)) as u32)));
    sid = ((((val) >> (((2 as i32)) as u32))) & ((((7 as i32)) as u32)));
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRLOG3_LOW:     %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Sub-client:%s, SID: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*((((&raw mut (mid_names))) as *const *const u8)).wrapping_offset((mid) as isize)), sid) };
                }
            }
        }
    }
}

// source line 5069
unsafe extern "C" fn __print_reg_details_errlog1_high(mut val: u32) {
    let mut mid: u32 = 0 as u32;
    let mut pid: u32 = 0 as u32;
    let mut rw: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    mid = ((val) & ((((31 as i32)) as u32)));
    pid = ((((val) >> (((5 as i32)) as u32))) & ((((31 as i32)) as u32)));
    if ((((((mid) >> (((5 as i32)) as u32))) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
        rw = ((b"Write to DDR\0".as_ptr()) as *mut u8);
    } else {
        if ((((((mid) >> (((5 as i32)) as u32))) & ((((1 as i32)) as u32)))) == ((0 as u32))) {
            rw = ((b"Read from DDR\0".as_ptr()) as *mut u8);
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRLOG1_HIGH:     %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: MID: %#x, PID: %#x, Op: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), mid, pid, rw) };
                }
            }
        }
    }
}

// source line 5087
unsafe extern "C" fn __err_log(mut logging: bool, mut data: *mut u32, mut name: *const u8, mut val: u32) {
    if logging {
        (*(data)) = val;
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), name, val) };
                }
            }
        }
    }
}

// source line 5095
unsafe extern "C" fn __noc_error_info_iris2(mut device: *mut iris_hfi_device) {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut noc_log: *mut cvp_noc_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_noc_log);
    let mut val: u32 = (0 as u32);
    let mut regi: u32 = 0 as u32;
    let mut regiii: u32 = 0 as u32;
    let mut log_required: bool = ((0 as i32)) != 0;
    let mut rc: i32 = 0 as i32;
    core = (*(cvp_driver)).cvp_core;
    if (((!(((*(core)).ssr_count) != 0))) && (((((*(core)).resources).max_ssr_allowed) > ((((1 as i32)) as u32))))) {
        log_required = ((1 as i32)) != 0;
    }
    noc_log = (((&raw mut ((*(core)).log).noc_log)) as *mut cvp_noc_log);
    if ((*(noc_log)).used) != 0 {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Data already in NoC log, skip logging\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        return;
    }
    (*(noc_log)).used = (((1 as i32)) as u32);
    rc = (0 as i32);
    __disable_hw_power_collapse(device);
    val = (((if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).check_core_power_on).is_some())) { (((*((*(device)).hal_ops)).check_core_power_on).unwrap_unchecked())(device) } else { (0 as i32) })) as u32);
    regi = ((__read_register(device, (((917540 as i32)) as u32))) as u32);
    regiii = ((__read_register(device, (((721032 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: noc reg check: %#x %#x %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val, regi, regiii) };
                }
            }
        }
    }
    val = ((__read_register(device, (((851968 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_swid_low)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_SWID_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((851972 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_swid_high)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_SWID_HIGH\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((851976 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_mainctl_low)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_MAINCTL_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((851984 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errvld_low)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRVLD_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((851992 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errclr_low)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRCLR_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((852000 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errlog0_low)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRLOG0_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((852004 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errlog0_high)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRLOG0_HIGH\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((852008 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errlog1_low)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRLOG1_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((852012 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errlog1_high)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRLOG1_HIGH\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((852016 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errlog2_low)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRLOG2_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((852020 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errlog2_high)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRLOG2_HIGH\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((852024 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errlog3_low)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRLOG3_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((852028 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_ctrl_errlog3_high)) as *mut u32), ((b"CVP_NOC_ERL_MAIN_ERRLOG3_HIGH\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106496 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_swid_low)) as *mut u32), ((b"CVP_NOC__CORE_ERL_MAIN_SWID_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106500 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_swid_high)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_SWID_HIGH\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106504 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_mainctl_low)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_MAINCTL_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106512 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errvld_low)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRVLD_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106520 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errclr_low)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRCLR_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106528 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errlog0_low)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRLOG0_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106532 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errlog0_high)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRLOG0_HIGH\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106536 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errlog1_low)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRLOG1_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106540 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errlog1_high)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRLOG1_HIGH\0".as_ptr()) as *const u8), val);
    __print_reg_details_errlog1_high(val);
    val = ((__read_register(device, (((106544 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errlog2_low)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRLOG2_LOW\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106548 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errlog2_high)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRLOG2_HIGH\0".as_ptr()) as *const u8), val);
    val = ((__read_register(device, (((106552 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errlog3_low)) as *mut u32), ((b"CORE ERRLOG3_LOW, below details\0".as_ptr()) as *const u8), val);
    __print_reg_details_errlog3_low(val);
    val = ((__read_register(device, (((106556 as i32)) as u32))) as u32);
    __err_log(log_required, (((&raw mut (*(noc_log)).err_core_errlog3_high)) as *mut u32), ((b"CVP_NOC_CORE_ERL_MAIN_ERRLOG3_HIGH\0".as_ptr()) as *const u8), val);
    __write_register(device, (((106520 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((8 as i32)) as u32), (0 as u32));
    __write_register(device, (((12 as i32)) as u32), (((63 as i32)) as u32));
    __write_register(device, (((721032 as i32)) as u32), (0 as u32));
}

// source line 5228
unsafe extern "C" fn iris_hfi_noc_error_info(mut dev: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    if (!(!(dev).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: null device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_noc_error_info\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    device = ((dev) as *mut iris_hfi_device);
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: non error information\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_noc_error_info\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).noc_error_info).is_some())) { { (((*((*(device)).hal_ops)).noc_error_info).unwrap_unchecked())(device); } } else { { (0 as i32); } });
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 5248
unsafe extern "C" fn __initialize_packetization(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(device).is_null()))) || ((!(!((*(device)).res).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - invalid param\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__initialize_packetization\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(device)).packetization_type = (0 as u32);
    (*(device)).pkt_ops = cvp_hfi_get_pkt_ops_handle((*(device)).packetization_type);
    if (!(!((*(device)).pkt_ops).is_null())) {
        rc = ((22 as i32)).wrapping_neg();
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get pkt_ops handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 5269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __init_cvp_ops(mut device: *mut iris_hfi_device) {
    (*(device)).hal_ops = (((&raw mut (hal_ops))) as *mut cvp_hal_ops);
}

// source line 5274
unsafe extern "C" fn __add_device(mut res: *mut msm_cvp_platform_resources, mut callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>) -> *mut iris_hfi_device {
    let mut hdevice: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_exit: {
        '__lbl_err_cleanup: {
            hdevice = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
            rc = (0 as i32);
            if (((!(!(res).is_null()))) || ((!((callback).is_some())))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid Parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
            }
            hdevice = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut iris_hfi_device);
            if (!(!(hdevice).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: failed to allocate new device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
            (*(hdevice)).response_pkt = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((cvp_max_packets) as u64), (768u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((cvp_max_packets) as u64), (768u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut msm_cvp_cb_info);
            if (!(!((*(hdevice)).response_pkt).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: failed to allocate response_pkt\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_cleanup;
            }
            (*(hdevice)).raw_packet = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((((12288 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((((12288 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
            if (!(!((*(hdevice)).raw_packet).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: failed to allocate raw packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_cleanup;
            }
            rc = (((*((vm_manager).vm_ops)).vm_init_reg_and_irq).unwrap_unchecked())(hdevice, res);
            if (rc) != 0 {
                break '__lbl_err_cleanup;
            }
            (*(hdevice)).res = res;
            (*(hdevice)).callback = callback;
            __init_cvp_ops(hdevice);
            (*(hdevice)).cvp_workq = { { let mut _res__5: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"msm_cvp_workerq_iris\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__5 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"msm_cvp_workerq_iris\0".as_ptr()) as *mut u8));
}
_res__5 } };
            if (!(!((*(hdevice)).cvp_workq).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: : create cvp workq failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_cleanup;
            }
            (*(hdevice)).iris_pm_workq = { { let mut _res__7: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"pm_workerq_iris\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__7 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"pm_workerq_iris\0".as_ptr()) as *mut u8));
}
_res__7 } };
            if (!(!((*(hdevice)).iris_pm_workq).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: : create pm workq failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_cleanup;
            }
            {
                __mutex_init((((&raw mut (*(hdevice)).lock)) as *mut mutex), ((b"&hdevice->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            INIT_LIST_HEAD((((&raw mut (*(hdevice)).sess_head)) as *mut list_head));
            return hdevice;
        } // label: err_cleanup
        if !((*(hdevice)).iris_pm_workq).is_null() {
            destroy_workqueue((*(hdevice)).iris_pm_workq);
        }
        if !((*(hdevice)).cvp_workq).is_null() {
            destroy_workqueue((*(hdevice)).cvp_workq);
        }
        kfree((((*(hdevice)).response_pkt) as *const core::ffi::c_void));
        kfree((((*(hdevice)).raw_packet) as *const core::ffi::c_void));
        kfree(((hdevice) as *const core::ffi::c_void));
    } // label: exit
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device)
}

// source line 5345
unsafe extern "C" fn __get_device(mut res: *mut msm_cvp_platform_resources, mut callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>) -> *mut iris_hfi_device {
    if (((!(!(res).is_null()))) || ((!((callback).is_some())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), res, callback) };
                    }
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    }
    return __add_device(res, callback);
}

// source line 5356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_iris_hfi_delete_device(mut device: *mut core::ffi::c_void) {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    if (!(!(device).is_null())) {
        return;
    }
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        dev = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    }
    if (!(!(dev).is_null())) {
        return;
    }
    mutex_destroy((((&raw mut (*(dev)).lock)) as *mut mutex));
    destroy_workqueue((*(dev)).cvp_workq);
    destroy_workqueue((*(dev)).iris_pm_workq);
    free_irq((*((*(dev)).cvp_hal_data)).irq, ((dev) as *mut core::ffi::c_void));
    iounmap((((*((*(dev)).cvp_hal_data)).register_base) as *mut core::ffi::c_void));
    iounmap((((*((*(dev)).cvp_hal_data)).gcc_reg_base) as *mut core::ffi::c_void));
    kfree((((*(dev)).cvp_hal_data) as *const core::ffi::c_void));
    kfree((((*(dev)).response_pkt) as *const core::ffi::c_void));
    kfree((((*(dev)).raw_packet) as *const core::ffi::c_void));
    kfree(((dev) as *const core::ffi::c_void));
}

// source line 5388
unsafe extern "C" fn iris_hfi_validate_session(mut sess: *mut core::ffi::c_void, mut func: *const u8) -> i32 {
    let mut session: *mut cvp_hal_session = ((sess) as *mut cvp_hal_session);
    let mut rc: i32 = (0 as i32);
    let mut device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    if (((!(!(session).is_null()))) || ((!(!((*(session)).device).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s:  %s Invalid Params %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"iris_hfi_validate_session\0".as_ptr()) as *const u8), session) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    device = (((*(session)).device) as *mut iris_hfi_device);
    mutex_lock((((&raw mut (*(device)).lock)) as *mut mutex));
    if (!(__is_session_valid(device, session, func))) {
        rc = ((104 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(device)).lock)) as *mut mutex));
    return rc;
}

// source line 5974
unsafe extern "C" fn __check_ctl_power_on_v1(mut device: *mut iris_hfi_device) -> i32 {
    let mut reg: u32 = ((__read_register(device, (((1015860 as i32)) as u32))) as u32);
    if (!((((reg) & ((2147483648 as u32)))) != 0)) {
        return ((1 as i32)).wrapping_neg();
    }
    reg = ((__read_register(device, (((1015884 as i32)) as u32))) as u32);
    if (((reg) & ((2147483648 as u32)))) != 0 {
        return ((2 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5989
unsafe extern "C" fn __check_core_power_on_v1(mut device: *mut iris_hfi_device) -> i32 {
    let mut reg: u32 = ((__read_register(device, (((1015912 as i32)) as u32))) as u32);
    if (!((((reg) & ((2147483648 as u32)))) != 0)) {
        return ((1 as i32)).wrapping_neg();
    }
    reg = ((__read_register(device, (((1015932 as i32)) as u32))) as u32);
    if (((reg) & ((2147483648 as u32)))) != 0 {
        return ((2 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 6004
unsafe extern "C" fn __power_on_controller_v1(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_reset_sleep: {
        '__lbl_fail_enable_axi0: {
            '__lbl_fail_enable_axi0c: {
                '__lbl_fail_enable_cvp: {
                    '__lbl_fail_enable_freerun: {
                        rc = (0 as i32);
                        trace_tracing_mark_write((*(get_current())).tgid, ((b"__power_on_controller_v1\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                        rc = __enable_regulator(device, ((b"cvp\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable ctrler: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            return rc;
                        }
                        rc = msm_cvp_prepare_enable_clk(device, ((b"sleep_clk\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable sleep clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_reset_sleep;
                        }
                        rc = msm_cvp_prepare_enable_clk(device, ((b"core_axi_clock\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable axi0 clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_enable_axi0;
                        }
                        rc = msm_cvp_prepare_enable_clk(device, ((b"cvp_axi_clock\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable axi0c clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_enable_axi0c;
                        }
                        rc = msm_cvp_prepare_enable_clk(device, ((b"cvp_clk\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable cvp_clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_enable_cvp;
                        }
                        rc = msm_cvp_prepare_enable_clk(device, ((b"cvp_freerun_clk\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable cvp_freerun_clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_fail_enable_freerun;
                        }
                        {
                            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: EVA controller powered on\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                                    }
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: fail_enable_freerun
                    msm_cvp_disable_unprepare_clk(device, ((b"cvp\0".as_ptr()) as *const u8));
                } // label: fail_enable_cvp
                msm_cvp_disable_unprepare_clk(device, ((b"cvp_axi_clock\0".as_ptr()) as *const u8));
            } // label: fail_enable_axi0c
            msm_cvp_disable_unprepare_clk(device, ((b"core_axi_clock\0".as_ptr()) as *const u8));
        } // label: fail_enable_axi0
        msm_cvp_disable_unprepare_clk(device, ((b"sleep_clk\0".as_ptr()) as *const u8));
    } // label: fail_reset_sleep
    __disable_regulator(device, ((b"cvp\0".as_ptr()) as *const u8));
    trace_tracing_mark_write((*(get_current())).tgid, ((b"__power_on_controller_v1\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 6081
unsafe extern "C" fn __power_on_core_v1(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_enable_clk_src: {
        '__lbl_fail_enable_core: {
            '__lbl_fail_enable_freerun: {
                rc = (0 as i32);
                trace_tracing_mark_write((*(get_current())).tgid, ((b"__power_on_core_v1\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                rc = __enable_regulator(device, ((b"cvp-core\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable core: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    return rc;
                }
                rc = msm_cvp_prepare_enable_clk(device, ((b"eva_cc_mvs0_clk_src\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable eva_cc_mvs0_clk_src:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_enable_clk_src;
                }
                rc = msm_cvp_prepare_enable_clk(device, ((b"core_clk\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable core_clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_enable_core;
                }
                rc = msm_cvp_prepare_enable_clk(device, ((b"core_freerun_clk\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable core_freerun_clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_enable_freerun;
                }
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: EVA core powered on\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                            }
                        }
                    }
                }
                trace_tracing_mark_write((*(get_current())).tgid, ((b"__power_on_core_v1\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
                return (0 as i32);
            } // label: fail_enable_freerun
            msm_cvp_disable_unprepare_clk(device, ((b"core_clk\0".as_ptr()) as *const u8));
        } // label: fail_enable_core
        msm_cvp_disable_unprepare_clk(device, ((b"eva_cc_mvs0_clk_src\0".as_ptr()) as *const u8));
    } // label: fail_enable_clk_src
    __disable_regulator(device, ((b"cvp-core\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 6125
unsafe extern "C" fn __power_off_core_v1(mut device: *mut iris_hfi_device) -> i32 {
    let mut config: u32 = 0 as u32;
    let mut value: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut max_count: u32 = (((10 as i32)) as u32);
    value = ((__read_register(device, (((1015912 as i32)) as u32))) as u32);
    if (!((((value) & ((2147483648 as u32)))) != 0)) {
        value = ((__read_register(device, (((126980 as i32)) as u32))) as u32);
        if (value) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Core off with NOC RESET ACK non-zero %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), value) };
                        }
                    }
                }
            }
            (if ((((!(device).is_null()) && (!((*(device)).hal_ops).is_null()))) && (((*((*(device)).hal_ops)).print_sbm_regs).is_some())) { { (((*((*(device)).hal_ops)).print_sbm_regs).unwrap_unchecked())(device); } } else { { (0 as i32); } });
        }
        __disable_regulator(device, ((b"cvp-core\0".as_ptr()) as *const u8));
        msm_cvp_disable_unprepare_clk(device, ((b"core_clk\0".as_ptr()) as *const u8));
        return (0 as i32);
    } else {
        if (((!((((value) & ((((2 as i32)) as u32)))) != 0))) && ((msm_cvp_fw_low_power_mode) != 0)) {
            __disable_regulator(device, ((b"cvp-core\0".as_ptr()) as *const u8));
            msm_cvp_disable_unprepare_clk(device, ((b"core_clk\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
    }
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Driver controls Core power off now\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                }
            }
        }
    }
    config = ((__read_register(device, (((721032 as i32)) as u32))) as u32);
    if (config) != 0 {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: core clock config not enabled, enable it to access core\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                    }
                }
            }
        }
        __write_register(device, (((721032 as i32)) as u32), (0 as u32));
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            value = ((__read_register(device, (((80 as i32)) as u32))) as u32);
            if (((value) & ((((4194304 as i32)) as u32)))) != 0 {
                break '__kf_loop_1;
            } else {
                usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
        if !(((count) < (max_count))) { break '__kf_loop_1; }
    }
    if ((count) == (max_count)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Core fail to go idle %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), value) };
                    }
                }
            }
        }
    }
    __enter_core_noc_lpi(device, (((2 as i32)) as u32));
    __write_register(device, (((655712 as i32)) as u32), (((3 as i32)) as u32));
    __write_register(device, (((721032 as i32)) as u32), config);
    __disable_hw_power_collapse(device);
    usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
    __disable_regulator(device, ((b"cvp-core\0".as_ptr()) as *const u8));
    msm_cvp_disable_unprepare_clk(device, ((b"core_clk\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 6207
unsafe extern "C" fn __power_off_controller_v1(mut device: *mut iris_hfi_device) -> i32 {
    let mut lpi_status: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut max_count: u32 = (((1000 as i32)) as u32);
    let mut rc: i32 = 0 as i32;
    __write_register(device, (((655720 as i32)) as u32), (((3 as i32)) as u32));
    __enter_cpu_noc_lpi(device, (((3 as i32)) as u32));
    __enter_video_ctl_noc_lpi(device, (((3 as i32)) as u32));
    __write_register(device, (((720980 as i32)) as u32), (0 as u32));
    lpi_status = (((1 as i32)) as u32);
    count = (0 as u32);
    '__kf_loop_1: while (((lpi_status) != 0) && (((count) < (max_count)))) {
        lpi_status = ((__read_register(device, (((720984 as i32)) as u32))) as u32);
        usleep_range((((50 as i32)) as u64), (((100 as i32)) as u64));
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: DBLP Release: lpi_status %d(count %d)\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), lpi_status, count) };
                }
            }
        }
    }
    if ((count) == (max_count)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: DBLP Release: lpi_status %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), lpi_status) };
                    }
                }
            }
        }
    }
    rc = msm_cvp_disable_unprepare_clk(device, ((b"core_freerun_clk\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to disable core_freerun_clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                }
            }
        }
    }
    rc = msm_cvp_disable_unprepare_clk(device, ((b"cvp_freerun_clk\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to disable cvp_freerun_clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                    }
                }
            }
        }
    }
    rc = msm_cvp_disable_unprepare_clk(device, ((b"cvp_clk\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to disable cvp_clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                    }
                }
            }
        }
    }
    rc = msm_cvp_disable_unprepare_clk(device, ((b"sleep_clk\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to disable sleep clk: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                    }
                }
            }
        }
    }
    __disable_regulator(device, ((b"cvp\0".as_ptr()) as *const u8));
    __write_register(device, (((917524 as i32)) as u32), (((1 as i32)) as u32));
    rc = msm_cvp_disable_unprepare_clk(device, ((b"core_axi_clock\0".as_ptr()) as *const u8));
    rc = msm_cvp_disable_unprepare_clk(device, ((b"cvp_axi_clock\0".as_ptr()) as *const u8));
    rc = msm_cvp_disable_unprepare_clk(device, ((b"eva_cc_mvs0_clk_src\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to disable eva_cc_mvs0_clk_src: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 6303
unsafe extern "C" fn __print_sidebandmanager_regs_v1(mut device: *mut iris_hfi_device) {
    let mut sbm_ln0_low: u32 = 0 as u32;
    let mut axi_cbcr: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut main_sbm_ln0_low: u32 = 0 as u32;
    let mut main_sbm_ln0_high: u32 = 0 as u32;
    let mut main_sbm_ln1_high: u32 = 0 as u32;
    let mut cpu_cs_x2rpmh: u32 = 0 as u32;
    '__lbl_exit: {
        main_sbm_ln0_low = (3735928559 as u32);
        main_sbm_ln0_high = (3735928559 as u32);
        main_sbm_ln1_high = (3735928559 as u32);
        sbm_ln0_low = ((__read_register(device, (((852736 as i32)) as u32))) as u32);
        cpu_cs_x2rpmh = ((__read_register(device, (((655720 as i32)) as u32))) as u32);
        __write_register(device, (((655720 as i32)) as u32), ((cpu_cs_x2rpmh) | ((((4 as i32)) as u32))));
        usleep_range((((500 as i32)) as u64), (((1000 as i32)) as u64));
        val = ((__read_register(device, (((655720 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((512 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: CVP_CPU_CS_X2RPMh %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((512 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((655728 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((512 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: CVP_CPU_CS_X2RPMh_STATUS %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((512 as i32)), val) };
                    }
                }
            }
        }
        cpu_cs_x2rpmh = ((__read_register(device, (((655720 as i32)) as u32))) as u32);
        if (!((((cpu_cs_x2rpmh) & ((((4 as i32)) as u32)))) != 0)) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: failed set CVP_CPU_CS_X2RPMH mask %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), cpu_cs_x2rpmh) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        axi_cbcr = ((__read_gcc_register(device, (((585736 as i32)) as u32))) as u32);
        if (((axi_cbcr) & ((2147483648 as u32)))) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: failed to turn on AXI clock %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), axi_cbcr) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        val = ((__read_register(device, (((851984 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRVLD_LOW %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852552 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_SBM_FAULTINSTATUS0_LOW %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852000 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRLOG0_LOW %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852004 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRLOG0_HIGH %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852008 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRLOG1_LOW %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852012 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRLOG1_HIGH %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852016 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRLOG2_LOW %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852020 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRLOG2_HIGH %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852024 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRLOG3_LOW %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        val = ((__read_register(device, (((852028 as i32)) as u32))) as u32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_ERL_MAIN_ERRLOG3_HIGH %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                    }
                }
            }
        }
        main_sbm_ln0_low = ((__read_register(device, (((94464 as i32)) as u32))) as u32);
        main_sbm_ln0_high = ((__read_register(device, (((94468 as i32)) as u32))) as u32);
        main_sbm_ln1_high = ((__read_register(device, (((94476 as i32)) as u32))) as u32);
    } // label: exit
    cpu_cs_x2rpmh = ((cpu_cs_x2rpmh) & ((((!((4 as i32)))) as u32)));
    __write_register(device, (((655720 as i32)) as u32), cpu_cs_x2rpmh);
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Sidebandmanager regs %x %x %x %x %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), sbm_ln0_low, main_sbm_ln0_low, main_sbm_ln0_high, main_sbm_ln1_high, cpu_cs_x2rpmh) };
                }
            }
        }
    }
}

// source line 6385
unsafe extern "C" fn __enable_hw_power_collapse_v1(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut r#loop: i32 = (10 as i32);
    let mut reg_gdsc: u32 = 0 as u32;
    if (!((msm_cvp_fw_low_power_mode) != 0)) {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Not enabling hardware power collapse\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                    }
                }
            }
        }
        return (0 as i32);
    }
    rc = __hand_off_regulators(device);
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s : Failed to enable HW power collapse %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__enable_hw_power_collapse_v1\0".as_ptr()) as *const u8), rc) };
                    }
                }
            }
        }
        return rc;
    }
    '__kf_loop_1: while (r#loop) != 0 {
        reg_gdsc = ((__read_register(device, (((1015912 as i32)) as u32))) as u32);
        if (((reg_gdsc) & ((2147483648 as u32)))) != 0 {
            usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
            { let __old = r#loop; let __nv = (__old).wrapping_sub(1); r#loop = __nv; __old };
        } else {
            break '__kf_loop_1;
        }
    }
    if (!((r#loop) != 0)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: fail to power off CORE during resume\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 6421
unsafe extern "C" fn __set_registers_v1(mut device: *mut iris_hfi_device) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut pdata: *mut msm_cvp_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_platform_data);
    let mut reg_set: *mut reg_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_set);
    let mut i: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    if (!(!((*(device)).res).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: device resources null, cannot set registers\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = (*(cvp_driver)).cvp_core;
    pdata = (*(core)).platform_data;
    reg_set = (((&raw mut (*((*(device)).res)).reg_set)) as *mut reg_set);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(reg_set)).count))) { break '__kf_loop_1; }
            __write_register(device, ((*((*(reg_set)).reg_tbl).wrapping_offset((i) as isize))).reg, ((*((*(reg_set)).reg_tbl).wrapping_offset((i) as isize))).value);
            {
                if (((msm_cvp_debug) & ((512 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: write_reg offset=%x, val=%x\n\0".as_ptr()) as *const u8), get_debug_level_str((512 as i32)), ((*((*(reg_set)).reg_tbl).wrapping_offset((i) as isize))).reg, ((*((*(reg_set)).reg_tbl).wrapping_offset((i) as isize))).value) };
                        }
                    }
                }
            }
        }
    }
    __write_register(device, (((655712 as i32)) as u32), (((2 as i32)) as u32));
    __write_register(device, (((655712 as i32)) as u32), (0 as u32));
    val = ((__read_register(device, (((65544 as i32)) as u32))) as u32);
    __write_register(device, (((65544 as i32)) as u32), ((((((val) as u64)) & ((!((4 as u64)))))) as u32));
    val = ((__read_register(device, (((65672 as i32)) as u32))) as u32);
    __write_register(device, (((65672 as i32)) as u32), ((((((val) as u64)) & ((!((4 as u64)))))) as u32));
    val = ((__read_register(device, (((65800 as i32)) as u32))) as u32);
    __write_register(device, (((65800 as i32)) as u32), ((((((val) as u64)) & ((!((4 as u64)))))) as u32));
    __write_register(device, (((114704 as i32)) as u32), (((255 as i32)) as u32));
    __write_register(device, (((114712 as i32)) as u32), (((7 as i32)) as u32));
    __write_register(device, (((122904 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((((122912 as i32)) as u32)).wrapping_add((*((*(device)).res)).rcg_vnoc_clk_en_low)), (((1 as i32)) as u32));
    usleep_range((((5 as i32)) as u64), (((10 as i32)) as u64));
    __write_register(device, (((122904 as i32)) as u32), (0 as u32));
    __write_register(device, (((917524 as i32)) as u32), (0 as u32));
    __write_register(device, (((655676 as i32)) as u32), (*((*(pdata)).noc_qos)).axi_qos);
    __write_register(device, (((77872 as i32)) as u32), (*((*(pdata)).noc_qos)).prioritylut_low);
    __write_register(device, (((77876 as i32)) as u32), (*((*(pdata)).noc_qos)).prioritylut_high);
    __write_register(device, (((77880 as i32)) as u32), (*((*(pdata)).noc_qos)).urgency_low);
    __write_register(device, (((77888 as i32)) as u32), (*((*(pdata)).noc_qos)).dangerlut_low);
    __write_register(device, (((77896 as i32)) as u32), (*((*(pdata)).noc_qos)).safelut_low);
    __write_register(device, (((78896 as i32)) as u32), (*((*(pdata)).noc_qos)).prioritylut_low);
    __write_register(device, (((78900 as i32)) as u32), (*((*(pdata)).noc_qos)).prioritylut_high);
    __write_register(device, (((78904 as i32)) as u32), (*((*(pdata)).noc_qos)).urgency_low);
    __write_register(device, (((78912 as i32)) as u32), (*((*(pdata)).noc_qos)).dangerlut_low);
    __write_register(device, (((78920 as i32)) as u32), (*((*(pdata)).noc_qos)).safelut_low);
    __write_register(device, (((79920 as i32)) as u32), (*((*(pdata)).noc_qos)).prioritylut_low);
    __write_register(device, (((79924 as i32)) as u32), (*((*(pdata)).noc_qos)).prioritylut_high);
    __write_register(device, (((79928 as i32)) as u32), (*((*(pdata)).noc_qos)).urgency_low_ro);
    __write_register(device, (((79936 as i32)) as u32), (*((*(pdata)).noc_qos)).dangerlut_low);
    __write_register(device, (((79944 as i32)) as u32), (*((*(pdata)).noc_qos)).safelut_low);
    __write_register(device, (((78088 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((78216 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((79112 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((79240 as i32)) as u32), (((1 as i32)) as u32));
    __write_register(device, (((106504 as i32)) as u32), (((3 as i32)) as u32));
    __write_register(device, (((94272 as i32)) as u32), (((1 as i32)) as u32));
    return (0 as i32);
}

// source line 6513
unsafe extern "C" fn __dump_noc_regs_v1(mut device: *mut iris_hfi_device) {
    let mut val: u32 = (0 as u32);
    let mut config: u32 = 0 as u32;
    let mut rinfo: *mut regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_info);
    let mut rc: i32 = (0 as i32);
    if (msm_cvp_fw_low_power_mode) != 0 {
        {
            rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(1); rinfo = __nv; __nv }; }
                if !(((rinfo) < ((((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)).wrapping_offset((((*((*(device)).res)).regulator_set).count) as isize)))) { break '__kf_loop_1; }
                if (strcmp((((*(rinfo)).name) as *const u8), ((b"cvp-core\0".as_ptr()) as *const u8))) != 0 {
                    continue '__kf_loop_1;
                }
                rc = __acquire_regulator(rinfo, device);
                if (rc) != 0 {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s, Failed to acquire regulator control: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"__dump_noc_regs_v1\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                            }
                        }
                    }
                }
            }
        }
    }
    val = ((__read_register(device, (((1015912 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s, CVP_CC_MVS0_GDSCR: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dump_noc_regs_v1\0".as_ptr()) as *const u8), val) };
                }
            }
        }
    }
    config = ((__read_register(device, (((721032 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s, CVP_WRAPPER_CORE_CLOCK_CONFIG: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__dump_noc_regs_v1\0".as_ptr()) as *const u8), config) };
                }
            }
        }
    }
    if (config) != 0 {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: core clock config not enabled, enable it to access core\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32))) };
                    }
                }
            }
        }
        __write_register(device, (((721032 as i32)) as u32), (0 as u32));
    }
    val = ((__read_register(device, (((78088 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_A_NIU_DECCTL_LOW: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((78216 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_A_NIU_ENCCTL_LOW: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((79112 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_B_NIU_DECCTL_LOW: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((79240 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_B_NIU_ENCCTL_LOW: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((94272 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_MAIN_SIDEBANDMANAGER_FAULTINEN0_LOW: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((94464 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_MAIN_SIDEBANDMANAGER_SENSELN0_LOW: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((94468 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_MAIN_SIDEBANDMANAGER_SENSELN0_HIGH: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((94476 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_MAIN_SIDEBANDMANAGER_SENSELN1_HIGH: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Dumping Core NoC registers\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106496 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC__CORE_ERL_MAIN_SWID_LOW: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106500 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_SWID_HIGH 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106504 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_MAINCTL_LOW 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106512 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRVLD_LOW 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106520 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRCLR_LOW 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106528 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRLOG0_LOW 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106532 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRLOG0_HIGH 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106536 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRLOG1_LOW 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106540 as i32)) as u32))) as u32);
    __print_reg_details_errlog1_high(val);
    val = ((__read_register(device, (((106544 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRLOG2_LOW 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106548 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRLOG2_HIGH 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    val = ((__read_register(device, (((106552 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CORE ERRLOG3_LOW 0x%x, below details\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    __print_reg_details_errlog3_low(val);
    val = ((__read_register(device, (((106556 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_NOC_CORE_ERL_MAIN_ERRLOG3_HIGH 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), val) };
                }
            }
        }
    }
    __write_register(device, (((106520 as i32)) as u32), (((1 as i32)) as u32));
    if (msm_cvp_fw_low_power_mode) != 0 {
        {
            rinfo = ((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rinfo; let __nv = (__old).wrapping_offset(1); rinfo = __nv; __nv }; }
                if !(((rinfo) < ((((((((*((*(device)).res)).regulator_set).regulator_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut regulator_info)).wrapping_offset((((*((*(device)).res)).regulator_set).count) as isize)))) { break '__kf_loop_2; }
                if (strcmp((((*(rinfo)).name) as *const u8), ((b"cvp-core\0".as_ptr()) as *const u8))) != 0 {
                    continue '__kf_loop_2;
                }
                rc = __hand_off_regulator(rinfo);
            }
        }
    }
    __write_register(device, (((721032 as i32)) as u32), config);
}

// source line 6599
unsafe extern "C" fn iris_init_hfi_callbacks(mut ops_tbl: *mut cvp_hfi_ops) {
    (*(ops_tbl)).core_init = Some(iris_hfi_core_init);
    (*(ops_tbl)).core_release = Some(iris_hfi_core_release);
    (*(ops_tbl)).core_trigger_ssr = Some(iris_hfi_core_trigger_ssr);
    (*(ops_tbl)).session_init = Some(iris_hfi_session_init);
    (*(ops_tbl)).session_end = Some(iris_hfi_session_end);
    (*(ops_tbl)).session_start = Some(iris_hfi_session_start);
    (*(ops_tbl)).session_stop = Some(iris_hfi_session_stop);
    (*(ops_tbl)).session_abort = Some(iris_hfi_session_abort);
    (*(ops_tbl)).session_clean = Some(iris_hfi_session_clean);
    (*(ops_tbl)).session_set_buffers = Some(iris_hfi_session_set_buffers);
    (*(ops_tbl)).session_release_buffers = Some(iris_hfi_session_release_buffers);
    (*(ops_tbl)).session_send = Some(iris_hfi_session_send);
    (*(ops_tbl)).session_flush = Some(iris_hfi_session_flush);
    (*(ops_tbl)).scale_clocks = Some(iris_hfi_scale_clocks);
    (*(ops_tbl)).vote_bus = Some(iris_hfi_vote_buses);
    (*(ops_tbl)).get_fw_info = Some(iris_hfi_get_fw_info);
    (*(ops_tbl)).get_core_capabilities = Some(iris_hfi_get_core_capabilities);
    (*(ops_tbl)).suspend = Some(iris_hfi_suspend);
    (*(ops_tbl)).resume = Some(iris_hfi_resume);
    (*(ops_tbl)).flush_debug_queue = Some(iris_hfi_flush_debug_queue);
    (*(ops_tbl)).noc_error_info = Some(iris_hfi_noc_error_info);
    (*(ops_tbl)).validate_session = Some(iris_hfi_validate_session);
    (*(ops_tbl)).pm_qos_update = Some(iris_pm_qos_update);
    (*(ops_tbl)).debug_hook = Some(iris_debug_hook);
}

// source line 6627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_iris_hfi_initialize(mut ops_tbl: *mut cvp_hfi_ops, mut res: *mut msm_cvp_platform_resources, mut callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_iris_hfi_init: {
        rc = (0 as i32);
        if (((((!(!(ops_tbl).is_null()))) || ((!(!(res).is_null()))))) || ((!((callback).is_some())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK %pK %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ops_tbl, res, callback) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err_iris_hfi_init;
        }
        (*(ops_tbl)).hfi_device_data = ((__get_device(res, callback)) as *mut core::ffi::c_void);
        if IS_ERR_OR_NULL((((*(ops_tbl)).hfi_device_data) as *const core::ffi::c_void)) {
            rc = (({ let __kf_elvis = __kforge_ptr_err((((*(ops_tbl)).hfi_device_data) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((22 as i32)).wrapping_neg()) as i64) } }) as i32);
            break '__lbl_err_iris_hfi_init;
        }
        iris_init_hfi_callbacks(ops_tbl);
    } // label: err_iris_hfi_init
    return rc;
    0 as i32
}

// source line 6653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_clock_reg_print(mut dev: *mut iris_hfi_device) {
    let mut reg: u32 = 0 as u32;
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Clock Controller Debug Prints:\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_clock_reg_print\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((1015860 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CC_MVS0C_GDSCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((1015884 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CC_MVS0C_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((1015912 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CC_MVS0_GDSCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((1015932 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CC_MVS0_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((1015972 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CC_AHB_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((1016056 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CC_SLEEP_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((1015948 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CC_MVS0_FREERUN_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_register(dev, (((1015900 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_CC_MVS0C_FREERUN_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_gcc_register(dev, (((585736 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_GCC_EVA_AXI0_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_gcc_register(dev, (((585752 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_GCC_EVA_AXI0C_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_gcc_register(dev, (((585732 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_GCC_EVA_AHB_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
    reg = ((__read_gcc_register(dev, (((585756 as i32)) as u32))) as u32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: CVP_GCC_EVA_XO_CBCR: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), reg) };
                }
            }
        }
    }
}

