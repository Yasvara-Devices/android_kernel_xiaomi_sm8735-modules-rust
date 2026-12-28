// ===========================================================================
// LAYER 1: Module Core Logic — dsi_pll_3nm
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_pll_3nm.c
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
    #[unsafe(no_mangle)]
    pub static mut pll_3nm_dphy_lb: [dsi_pll_div_table; 19] = unsafe { { let mut __init: [dsi_pll_div_table; 19] = core::mem::zeroed();
__init[0].min_hz = (((27270000 as i32)) as u64);
__init[0].max_hz = (((30000000 as i32)) as u64);
__init[0].pll_div = (2 as i32);
__init[0].phy_div = (11 as i32);
__init[1].min_hz = (((30000000 as i32)) as u64);
__init[1].max_hz = (((33330000 as i32)) as u64);
__init[1].pll_div = (4 as i32);
__init[1].phy_div = (5 as i32);
__init[2].min_hz = (((33330000 as i32)) as u64);
__init[2].max_hz = (((37500000 as i32)) as u64);
__init[2].pll_div = (2 as i32);
__init[2].phy_div = (9 as i32);
__init[3].min_hz = (((37500000 as i32)) as u64);
__init[3].max_hz = (((40000000 as i32)) as u64);
__init[3].pll_div = (8 as i32);
__init[3].phy_div = (2 as i32);
__init[4].min_hz = (((40000000 as i32)) as u64);
__init[4].max_hz = (((42860000 as i32)) as u64);
__init[4].pll_div = (1 as i32);
__init[4].phy_div = (15 as i32);
__init[5].min_hz = (((42860000 as i32)) as u64);
__init[5].max_hz = (((46150000 as i32)) as u64);
__init[5].pll_div = (2 as i32);
__init[5].phy_div = (7 as i32);
__init[6].min_hz = (((46150000 as i32)) as u64);
__init[6].max_hz = (((50000000 as i32)) as u64);
__init[6].pll_div = (1 as i32);
__init[6].phy_div = (13 as i32);
__init[7].min_hz = (((50000000 as i32)) as u64);
__init[7].max_hz = (((54550000 as i32)) as u64);
__init[7].pll_div = (4 as i32);
__init[7].phy_div = (3 as i32);
__init[8].min_hz = (((54550000 as i32)) as u64);
__init[8].max_hz = (((60000000 as i32)) as u64);
__init[8].pll_div = (1 as i32);
__init[8].phy_div = (11 as i32);
__init[9].min_hz = (((60000000 as i32)) as u64);
__init[9].max_hz = (((66670000 as i32)) as u64);
__init[9].pll_div = (2 as i32);
__init[9].phy_div = (5 as i32);
__init[10].min_hz = (((66670000 as i32)) as u64);
__init[10].max_hz = (((75000000 as i32)) as u64);
__init[10].pll_div = (1 as i32);
__init[10].phy_div = (9 as i32);
__init[11].min_hz = (((75000000 as i32)) as u64);
__init[11].max_hz = (((85710000 as i32)) as u64);
__init[11].pll_div = (8 as i32);
__init[11].phy_div = (1 as i32);
__init[12].min_hz = (((85710000 as i32)) as u64);
__init[12].max_hz = (((100000000 as i32)) as u64);
__init[12].pll_div = (1 as i32);
__init[12].phy_div = (7 as i32);
__init[13].min_hz = (((100000000 as i32)) as u64);
__init[13].max_hz = (((120000000 as i32)) as u64);
__init[13].pll_div = (2 as i32);
__init[13].phy_div = (3 as i32);
__init[14].min_hz = (((120000000 as i32)) as u64);
__init[14].max_hz = (((150000000 as i32)) as u64);
__init[14].pll_div = (1 as i32);
__init[14].phy_div = (5 as i32);
__init[15].min_hz = (((150000000 as i32)) as u64);
__init[15].max_hz = (((200000000 as i32)) as u64);
__init[15].pll_div = (4 as i32);
__init[15].phy_div = (1 as i32);
__init[16].min_hz = (((200000000 as i32)) as u64);
__init[16].max_hz = (((300000000 as i32)) as u64);
__init[16].pll_div = (1 as i32);
__init[16].phy_div = (3 as i32);
__init[17].min_hz = (((300000000 as i32)) as u64);
__init[17].max_hz = (((600000000 as i32)) as u64);
__init[17].pll_div = (2 as i32);
__init[17].phy_div = (1 as i32);
__init[18].min_hz = (((600000000 as i32)) as u64);
__init[18].max_hz = (((1500000000 as i32)) as u64);
__init[18].pll_div = (1 as i32);
__init[18].phy_div = (1 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut pll_3nm_dphy_hb: [dsi_pll_div_table; 19] = unsafe { { let mut __init: [dsi_pll_div_table; 19] = core::mem::zeroed();
__init[0].min_hz = (((68180000 as i32)) as u64);
__init[0].max_hz = (((75000000 as i32)) as u64);
__init[0].pll_div = (2 as i32);
__init[0].phy_div = (11 as i32);
__init[1].min_hz = (((75000000 as i32)) as u64);
__init[1].max_hz = (((83330000 as i32)) as u64);
__init[1].pll_div = (4 as i32);
__init[1].phy_div = (5 as i32);
__init[2].min_hz = (((83330000 as i32)) as u64);
__init[2].max_hz = (((93750000 as i32)) as u64);
__init[2].pll_div = (2 as i32);
__init[2].phy_div = (9 as i32);
__init[3].min_hz = (((93750000 as i32)) as u64);
__init[3].max_hz = (((100000000 as i32)) as u64);
__init[3].pll_div = (8 as i32);
__init[3].phy_div = (2 as i32);
__init[4].min_hz = (((100000000 as i32)) as u64);
__init[4].max_hz = (((107140000 as i32)) as u64);
__init[4].pll_div = (1 as i32);
__init[4].phy_div = (15 as i32);
__init[5].min_hz = (((107140000 as i32)) as u64);
__init[5].max_hz = (((115380000 as i32)) as u64);
__init[5].pll_div = (2 as i32);
__init[5].phy_div = (7 as i32);
__init[6].min_hz = (((115380000 as i32)) as u64);
__init[6].max_hz = (((125000000 as i32)) as u64);
__init[6].pll_div = (1 as i32);
__init[6].phy_div = (13 as i32);
__init[7].min_hz = (((125000000 as i32)) as u64);
__init[7].max_hz = (((136360000 as i32)) as u64);
__init[7].pll_div = (4 as i32);
__init[7].phy_div = (3 as i32);
__init[8].min_hz = (((136360000 as i32)) as u64);
__init[8].max_hz = (((150000000 as i32)) as u64);
__init[8].pll_div = (1 as i32);
__init[8].phy_div = (11 as i32);
__init[9].min_hz = (((150000000 as i32)) as u64);
__init[9].max_hz = (((166670000 as i32)) as u64);
__init[9].pll_div = (2 as i32);
__init[9].phy_div = (5 as i32);
__init[10].min_hz = (((166670000 as i32)) as u64);
__init[10].max_hz = (((187500000 as i32)) as u64);
__init[10].pll_div = (1 as i32);
__init[10].phy_div = (9 as i32);
__init[11].min_hz = (((187500000 as i32)) as u64);
__init[11].max_hz = (((214290000 as i32)) as u64);
__init[11].pll_div = (8 as i32);
__init[11].phy_div = (1 as i32);
__init[12].min_hz = (((214290000 as i32)) as u64);
__init[12].max_hz = (((250000000 as i32)) as u64);
__init[12].pll_div = (1 as i32);
__init[12].phy_div = (7 as i32);
__init[13].min_hz = (((250000000 as i32)) as u64);
__init[13].max_hz = (((300000000 as i32)) as u64);
__init[13].pll_div = (2 as i32);
__init[13].phy_div = (3 as i32);
__init[14].min_hz = (((300000000 as i32)) as u64);
__init[14].max_hz = (((375000000 as i32)) as u64);
__init[14].pll_div = (1 as i32);
__init[14].phy_div = (5 as i32);
__init[15].min_hz = (((375000000 as i32)) as u64);
__init[15].max_hz = (((500000000 as i32)) as u64);
__init[15].pll_div = (4 as i32);
__init[15].phy_div = (1 as i32);
__init[16].min_hz = (((500000000 as i32)) as u64);
__init[16].max_hz = (((750000000 as i32)) as u64);
__init[16].pll_div = (1 as i32);
__init[16].phy_div = (3 as i32);
__init[17].min_hz = (((750000000 as i32)) as u64);
__init[17].max_hz = (((1500000000 as i32)) as u64);
__init[17].pll_div = (2 as i32);
__init[17].phy_div = (1 as i32);
__init[18].min_hz = (((1500000000 as i32)) as u64);
__init[18].max_hz = (((5000000000 as i64)) as u64);
__init[18].pll_div = (1 as i32);
__init[18].phy_div = (1 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut pll_3nm_cphy_lb: [dsi_pll_div_table; 11] = unsafe { { let mut __init: [dsi_pll_div_table; 11] = core::mem::zeroed();
__init[0].min_hz = (((30000000 as i32)) as u64);
__init[0].max_hz = (((37500000 as i32)) as u64);
__init[0].pll_div = (4 as i32);
__init[0].phy_div = (5 as i32);
__init[1].min_hz = (((37500000 as i32)) as u64);
__init[1].max_hz = (((50000000 as i32)) as u64);
__init[1].pll_div = (8 as i32);
__init[1].phy_div = (2 as i32);
__init[2].min_hz = (((50000000 as i32)) as u64);
__init[2].max_hz = (((60000000 as i32)) as u64);
__init[2].pll_div = (4 as i32);
__init[2].phy_div = (3 as i32);
__init[3].min_hz = (((60000000 as i32)) as u64);
__init[3].max_hz = (((75000000 as i32)) as u64);
__init[3].pll_div = (2 as i32);
__init[3].phy_div = (5 as i32);
__init[4].min_hz = (((75000000 as i32)) as u64);
__init[4].max_hz = (((100000000 as i32)) as u64);
__init[4].pll_div = (8 as i32);
__init[4].phy_div = (1 as i32);
__init[5].min_hz = (((100000000 as i32)) as u64);
__init[5].max_hz = (((120000000 as i32)) as u64);
__init[5].pll_div = (2 as i32);
__init[5].phy_div = (3 as i32);
__init[6].min_hz = (((120000000 as i32)) as u64);
__init[6].max_hz = (((150000000 as i32)) as u64);
__init[6].pll_div = (1 as i32);
__init[6].phy_div = (5 as i32);
__init[7].min_hz = (((150000000 as i32)) as u64);
__init[7].max_hz = (((200000000 as i32)) as u64);
__init[7].pll_div = (4 as i32);
__init[7].phy_div = (1 as i32);
__init[8].min_hz = (((200000000 as i32)) as u64);
__init[8].max_hz = (((300000000 as i32)) as u64);
__init[8].pll_div = (1 as i32);
__init[8].phy_div = (3 as i32);
__init[9].min_hz = (((300000000 as i32)) as u64);
__init[9].max_hz = (((600000000 as i32)) as u64);
__init[9].pll_div = (2 as i32);
__init[9].phy_div = (1 as i32);
__init[10].min_hz = (((600000000 as i32)) as u64);
__init[10].max_hz = (((1500000000 as i32)) as u64);
__init[10].pll_div = (1 as i32);
__init[10].phy_div = (1 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut pll_3nm_cphy_hb: [dsi_pll_div_table; 11] = unsafe { { let mut __init: [dsi_pll_div_table; 11] = core::mem::zeroed();
__init[0].min_hz = (((75000000 as i32)) as u64);
__init[0].max_hz = (((93750000 as i32)) as u64);
__init[0].pll_div = (4 as i32);
__init[0].phy_div = (5 as i32);
__init[1].min_hz = (((93750000 as i32)) as u64);
__init[1].max_hz = (((12500000 as i32)) as u64);
__init[1].pll_div = (8 as i32);
__init[1].phy_div = (2 as i32);
__init[2].min_hz = (((125000000 as i32)) as u64);
__init[2].max_hz = (((150000000 as i32)) as u64);
__init[2].pll_div = (4 as i32);
__init[2].phy_div = (3 as i32);
__init[3].min_hz = (((150000000 as i32)) as u64);
__init[3].max_hz = (((187500000 as i32)) as u64);
__init[3].pll_div = (2 as i32);
__init[3].phy_div = (5 as i32);
__init[4].min_hz = (((187500000 as i32)) as u64);
__init[4].max_hz = (((250000000 as i32)) as u64);
__init[4].pll_div = (8 as i32);
__init[4].phy_div = (1 as i32);
__init[5].min_hz = (((250000000 as i32)) as u64);
__init[5].max_hz = (((300000000 as i32)) as u64);
__init[5].pll_div = (2 as i32);
__init[5].phy_div = (3 as i32);
__init[6].min_hz = (((300000000 as i32)) as u64);
__init[6].max_hz = (((375000000 as i32)) as u64);
__init[6].pll_div = (1 as i32);
__init[6].phy_div = (5 as i32);
__init[7].min_hz = (((375000000 as i32)) as u64);
__init[7].max_hz = (((500000000 as i32)) as u64);
__init[7].pll_div = (4 as i32);
__init[7].phy_div = (1 as i32);
__init[8].min_hz = (((500000000 as i32)) as u64);
__init[8].max_hz = (((750000000 as i32)) as u64);
__init[8].pll_div = (1 as i32);
__init[8].phy_div = (3 as i32);
__init[9].min_hz = (((750000000 as i32)) as u64);
__init[9].max_hz = (((1500000000 as i32)) as u64);
__init[9].pll_div = (2 as i32);
__init[9].phy_div = (1 as i32);
__init[10].min_hz = (((1500000000 as i32)) as u64);
__init[10].max_hz = (((5000000000 as i64)) as u64);
__init[10].pll_div = (1 as i32);
__init[10].phy_div = (1 as i32);
__init } };
    pub static mut pll_rsc_db: [*mut dsi_pll_resource; 4] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource); 4];
    pub static mut plls: [dsi_pll_3nm; 4] = [unsafe { core::mem::zeroed() }; 4];
    pub static pll_byteclk_ops: clk_ops = unsafe { { let mut __init: clk_ops = core::mem::zeroed();
__init.recalc_rate = Some(dsi_pll_byteclk_recalc_rate);
__init.set_rate = Some(dsi_pll_set_rate_stub);
__init.determine_rate = Some(dsi_pll_byteclk_determine_rate);
__init.prepare = Some(dsi_pll_prepare_stub);
__init.unprepare = Some(dsi_pll_unprepare_stub);
__init } };
    pub static pll_pclk_ops: clk_ops = unsafe { { let mut __init: clk_ops = core::mem::zeroed();
__init.recalc_rate = Some(dsi_pll_pclk_recalc_rate);
__init.set_rate = Some(dsi_pll_set_rate_stub);
__init.determine_rate = Some(dsi_pll_pclk_determine_rate);
__init.prepare = Some(dsi_pll_prepare_stub);
__init.unprepare = Some(dsi_pll_unprepare_stub);
__init } };
    pub static mut __kforge_cl_0: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"dsi0_phy_pll_out_byteclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_byteclk_ops))) as *const clk_ops);
__init } };
    pub static mut dsi0_phy_pll_out_byteclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_0))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_1: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"dsi1_phy_pll_out_byteclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_byteclk_ops))) as *const clk_ops);
__init } };
    pub static mut dsi1_phy_pll_out_byteclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_1))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_2: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"dsi_m_phy_pll_out_byteclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_byteclk_ops))) as *const clk_ops);
__init } };
    pub static mut dsi_m_phy_pll_out_byteclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_2))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_3: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"dsi0_phy_pll_out_dsiclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_pclk_ops))) as *const clk_ops);
__init } };
    pub static mut dsi0_phy_pll_out_dsiclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_3))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_4: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"dsi1_phy_pll_out_dsiclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_pclk_ops))) as *const clk_ops);
__init } };
    pub static mut dsi1_phy_pll_out_dsiclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_4))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_5: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"dsi_m_phy_pll_out_dsiclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_pclk_ops))) as *const clk_ops);
__init } };
    pub static mut dsi_m_phy_pll_out_dsiclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_5))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_6: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"mdss_1_dsi0_phy_pll_out_byteclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_byteclk_ops))) as *const clk_ops);
__init } };
    pub static mut mdss_1_dsi0_phy_pll_out_byteclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_6))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_7: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"mdss_1_dsi1_phy_pll_out_byteclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_byteclk_ops))) as *const clk_ops);
__init } };
    pub static mut mdss_1_dsi1_phy_pll_out_byteclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_7))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_8: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"mdss_1_dsi0_phy_pll_out_dsiclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_pclk_ops))) as *const clk_ops);
__init } };
    pub static mut mdss_1_dsi0_phy_pll_out_dsiclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_8))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut __kforge_cl_9: clk_init_data = unsafe { { let mut __init: clk_init_data = core::mem::zeroed();
__init.name = ((b"mdss_1_dsi1_phy_pll_out_dsiclk\0".as_ptr()) as *const u8);
__init.ops = (((&raw const (pll_pclk_ops))) as *const clk_ops);
__init } };
    pub static mut mdss_1_dsi1_phy_pll_out_dsiclk: dsi_pll_clk = unsafe { { let mut __init: dsi_pll_clk = core::mem::zeroed();
__init.hw.init = (((((&raw mut (__kforge_cl_9))) as *mut clk_init_data)) as *const clk_init_data);
__init } };
    pub static mut dsi_pllcc_3nm: [*mut dsi_pll_clk; 10] = unsafe { { let mut __init: [*mut dsi_pll_clk; 10] = core::mem::zeroed();
__init[0] = (((&raw mut (dsi0_phy_pll_out_byteclk))) as *mut dsi_pll_clk);
__init[1] = (((&raw mut (dsi0_phy_pll_out_dsiclk))) as *mut dsi_pll_clk);
__init[2] = (((&raw mut (dsi1_phy_pll_out_byteclk))) as *mut dsi_pll_clk);
__init[3] = (((&raw mut (dsi1_phy_pll_out_dsiclk))) as *mut dsi_pll_clk);
__init[4] = (((&raw mut (mdss_1_dsi0_phy_pll_out_byteclk))) as *mut dsi_pll_clk);
__init[5] = (((&raw mut (mdss_1_dsi0_phy_pll_out_dsiclk))) as *mut dsi_pll_clk);
__init[6] = (((&raw mut (mdss_1_dsi1_phy_pll_out_byteclk))) as *mut dsi_pll_clk);
__init[7] = (((&raw mut (mdss_1_dsi1_phy_pll_out_dsiclk))) as *mut dsi_pll_clk);
__init[8] = (((&raw mut (dsi_m_phy_pll_out_byteclk))) as *mut dsi_pll_clk);
__init[9] = (((&raw mut (dsi_m_phy_pll_out_dsiclk))) as *mut dsi_pll_clk);
__init } };
}
pub use __globals::pll_3nm_dphy_lb;
pub use __globals::pll_3nm_dphy_hb;
pub use __globals::pll_3nm_cphy_lb;
pub use __globals::pll_3nm_cphy_hb;
use __globals::pll_rsc_db;
use __globals::plls;
use __globals::pll_byteclk_ops;
use __globals::pll_pclk_ops;
use __globals::__kforge_cl_0;
use __globals::dsi0_phy_pll_out_byteclk;
use __globals::__kforge_cl_1;
use __globals::dsi1_phy_pll_out_byteclk;
use __globals::__kforge_cl_2;
use __globals::dsi_m_phy_pll_out_byteclk;
use __globals::__kforge_cl_3;
use __globals::dsi0_phy_pll_out_dsiclk;
use __globals::__kforge_cl_4;
use __globals::dsi1_phy_pll_out_dsiclk;
use __globals::__kforge_cl_5;
use __globals::dsi_m_phy_pll_out_dsiclk;
use __globals::__kforge_cl_6;
use __globals::mdss_1_dsi0_phy_pll_out_byteclk;
use __globals::__kforge_cl_7;
use __globals::mdss_1_dsi1_phy_pll_out_byteclk;
use __globals::__kforge_cl_8;
use __globals::mdss_1_dsi0_phy_pll_out_dsiclk;
use __globals::__kforge_cl_9;
use __globals::mdss_1_dsi1_phy_pll_out_dsiclk;
use __globals::dsi_pllcc_3nm;

// source line 70
#[inline(always)]
unsafe extern "C" fn dsi_pll_set_pll_post_div(mut pll: *mut dsi_pll_resource, mut pll_post_div: u32) {
    let mut i: i32 = 0 as i32;
    let mut pll_post_div_val: u32 = (0 as u32);
    if ((pll_post_div) == ((((1 as i32)) as u32))) {
        pll_post_div_val = (0 as u32);
    }
    if ((pll_post_div) == ((((2 as i32)) as u32))) {
        pll_post_div_val = (((1 as i32)) as u32);
    }
    if ((pll_post_div) == ((((4 as i32)) as u32))) {
        pll_post_div_val = (((2 as i32)) as u32);
    }
    if ((pll_post_div) == ((((8 as i32)) as u32))) {
        pll_post_div_val = (((3 as i32)) as u32);
    }
    {
        (0 as i32);
        writel_relaxed(pll_post_div_val, ((((((*(pll)).pll_base) as *mut u8).wrapping_offset(((340 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            {
                (0 as i32);
                writel_relaxed(pll_post_div_val, ((((((*((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).pll_base) as *mut u8).wrapping_offset(((340 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 93
#[inline(always)]
unsafe extern "C" fn dsi_pll_get_pll_post_div(mut pll: *mut dsi_pll_resource) -> i32 {
    let mut reg_val: u32 = readl_relaxed(((((((*(pll)).pll_base) as *mut u8).wrapping_offset(((340 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    return (((1 as i32)) << ((reg_val) as u32));
}

// source line 102
#[inline(always)]
unsafe extern "C" fn dsi_pll_set_phy_post_div(mut pll: *mut dsi_pll_resource, mut phy_post_div: u32) {
    let mut reg_val: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    reg_val = readl_relaxed(((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg_val; let __nv = (__old & ((((!((15 as i32)))) as u32))); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | (phy_post_div)); reg_val = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg_val, ((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            reg_val = readl_relaxed(((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            { let __old = reg_val; let __nv = (__old & ((((!((15 as i32)))) as u32))); reg_val = __nv; __nv };
            { let __old = reg_val; let __nv = (__old | ((((1 as i32)) as u32))); reg_val = __nv; __nv };
            {
                (0 as i32);
                writel_relaxed(reg_val, ((((((*((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 123
#[inline(always)]
unsafe extern "C" fn dsi_pll_get_phy_post_div(mut pll: *mut dsi_pll_resource) -> i32 {
    let mut reg_val: u32 = (0 as u32);
    reg_val = readl_relaxed(((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    return ((((reg_val) & ((((15 as i32)) as u32)))) as i32);
}

// source line 133
#[inline(always)]
unsafe extern "C" fn dsi_pll_set_dsiclk_sel(mut pll: *mut dsi_pll_resource, mut dsiclk_sel: u32) {
    let mut reg_val: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    reg_val = readl_relaxed(((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg_val; let __nv = (__old & ((((!((3 as i32)))) as u32))); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | (dsiclk_sel)); reg_val = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg_val, ((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            reg_val = readl_relaxed(((((((*((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            { let __old = reg_val; let __nv = (__old & ((((!((3 as i32)))) as u32))); reg_val = __nv; __nv };
            { let __old = reg_val; let __nv = (__old | (dsiclk_sel)); reg_val = __nv; __nv };
            {
                (0 as i32);
                writel_relaxed(reg_val, ((((((*((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 152
#[inline(always)]
unsafe extern "C" fn dsi_pll_get_dsiclk_sel(mut pll: *mut dsi_pll_resource) -> i32 {
    let mut reg_val: u32 = readl_relaxed(((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    return ((((reg_val) & ((((3 as i32)) as u32)))) as i32);
}

// source line 161
#[inline(always)]
unsafe extern "C" fn dsi_pll_set_pclk_div(mut pll: *mut dsi_pll_resource, mut pclk_div: u32) {
    let mut reg_val: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    reg_val = readl_relaxed(((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg_val; let __nv = (__old & ((((!((240 as i32)))) as u32))); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | (((pclk_div) << (((4 as i32)) as u32)))); reg_val = __nv; __nv };
    {
        (0 as i32);
        writel_relaxed(reg_val, ((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            reg_val = readl_relaxed(((((((*((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            { let __old = reg_val; let __nv = (__old & ((((!((240 as i32)))) as u32))); reg_val = __nv; __nv };
            { let __old = reg_val; let __nv = (__old | (((pclk_div) << (((4 as i32)) as u32)))); reg_val = __nv; __nv };
            {
                (0 as i32);
                writel_relaxed(reg_val, ((((((*((*((((&raw mut (*(pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 180
#[inline(always)]
unsafe extern "C" fn dsi_pll_get_pclk_div(mut pll: *mut dsi_pll_resource) -> i32 {
    let mut reg_val: u32 = readl_relaxed(((((((*(pll)).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    return ((((((reg_val) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) as i32);
}

// source line 192
unsafe extern "C" fn dsi_pll_config_slave(mut rsc: *mut dsi_pll_resource) {
    let mut reg: u32 = 0 as u32;
    let mut orsc: *mut dsi_pll_resource = (*((((&raw mut (pll_rsc_db))) as *mut *mut dsi_pll_resource)).wrapping_offset(((1 as i32)) as isize));
    let mut slave_idx: i32 = 0 as i32;
    if (!(!(rsc).is_null())) {
        return;
    }
    if (((((*(rsc)).index) != ((0 as u32)))) && ((((*(rsc)).index) != ((((2 as i32)) as u32))))) {
        return;
    }
    (*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource);
    slave_idx = (((((*(rsc)).index).wrapping_add((((1 as i32)) as u32)))) as i32);
    orsc = (*((((&raw mut (pll_rsc_db))) as *mut *mut dsi_pll_resource)).wrapping_offset((slave_idx) as isize));
    if (!(!(orsc).is_null())) {
        { {
}
_printk(((b"\x014[drm] [msm-dsi-warn]: DSI_PLL_%d: slave PLL unavilable, assuming standalone config\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    reg = readl_relaxed(((((((*(orsc)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = reg; let __nv = (__old & ((((12 as u64)) as u32))); reg = __nv; __nv };
    if ((reg) == ((((4 as i32)) as u32))) {
        (*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset(((0 as i32)) as isize)) = orsc;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: Slave PLL %s\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset(((0 as i32)) as isize))).is_null() { ((b"configured\0".as_ptr()) as *mut u8) } else { ((b"absent\0".as_ptr()) as *mut u8) }));
}

// source line 229
unsafe extern "C" fn dsi_pll_setup_config(mut pll: *mut dsi_pll_3nm, mut rsc: *mut dsi_pll_resource) {
    let mut config: *mut dsi_pll_config = (((&raw mut (*(pll)).pll_configuration)) as *mut dsi_pll_config);
    (*(config)).ref_freq = (((19200000 as i32)) as u32);
    (*(config)).output_div = (((1 as i32)) as u32);
    (*(config)).dec_bits = (((8 as i32)) as u32);
    (*(config)).frac_bits = (((18 as i32)) as u32);
    (*(config)).lock_timer = (((64 as i32)) as u32);
    (*(config)).ssc_freq = (((31500 as i32)) as u32);
    (*(config)).ssc_offset = (((4800 as i32)) as u32);
    (*(config)).ssc_adj_per = (((2 as i32)) as u32);
    (*(config)).thresh_cycles = (((32 as i32)) as u32);
    (*(config)).refclk_cycles = (((256 as i32)) as u32);
    (*(config)).div_override = ((0 as i32)) != 0;
    (*(config)).ignore_frac = ((0 as i32)) != 0;
    (*(config)).disable_prescaler = ((0 as i32)) != 0;
    (*(config)).enable_ssc = (*(rsc)).ssc_en;
    (*(config)).ssc_center = (*(rsc)).ssc_center;
    if (*(config)).enable_ssc {
        if ((*(rsc)).ssc_freq) != 0 {
            (*(config)).ssc_freq = (*(rsc)).ssc_freq;
        }
        if ((*(rsc)).ssc_ppm) != 0 {
            (*(config)).ssc_offset = (*(rsc)).ssc_ppm;
        }
    }
}

// source line 258
unsafe extern "C" fn dsi_pll_calc_dec_frac(mut pll: *mut dsi_pll_3nm, mut rsc: *mut dsi_pll_resource) {
    let mut config: *mut dsi_pll_config = (((&raw mut (*(pll)).pll_configuration)) as *mut dsi_pll_config);
    let mut regs: *mut dsi_pll_regs = (((&raw mut (*(pll)).reg_setup)) as *mut dsi_pll_regs);
    let mut fref: u64 = (((*(rsc)).vco_ref_clk_rate) as u64);
    let mut pll_freq: u64 = 0 as u64;
    let mut divider: u64 = 0 as u64;
    let mut dec: u64 = 0 as u64;
    let mut dec_multiple: u64 = 0 as u64;
    let mut frac: u32 = 0 as u32;
    let mut multiplier: u64 = 0 as u64;
    pll_freq = (((*(rsc)).vco_current_rate) as u64);
    if (*(config)).disable_prescaler {
        divider = fref;
    } else {
        divider = ((fref).wrapping_mul((((2 as i32)) as u64)));
    }
    multiplier = (((((1 as i32)) << (((*(config)).frac_bits) as u32))) as u64);
    dec_multiple = div_u64(((pll_freq).wrapping_mul(multiplier)), ((divider) as u32));
    div_u64_rem(dec_multiple, ((multiplier) as u32), (((&raw mut (frac))) as *mut u32));
    dec = div_u64(dec_multiple, ((multiplier) as u32));
    if ((pll_freq) < ((163000000 as u64))) {
        (*(regs)).pll_clock_inverters = (((160 as i32)) as u32);
    } else {
        if ((pll_freq) < ((175000000 as u64))) {
            (*(regs)).pll_clock_inverters = (((32 as i32)) as u32);
        } else {
            if ((pll_freq) < ((325000000 as u64))) {
                (*(regs)).pll_clock_inverters = (((160 as i32)) as u32);
            } else {
                if ((pll_freq) < ((350000000 as u64))) {
                    (*(regs)).pll_clock_inverters = (((32 as i32)) as u32);
                } else {
                    if ((pll_freq) < ((650000000 as u64))) {
                        (*(regs)).pll_clock_inverters = (((160 as i32)) as u32);
                    } else {
                        if ((pll_freq) < ((700000000 as u64))) {
                            (*(regs)).pll_clock_inverters = (((32 as i32)) as u32);
                        } else {
                            if ((pll_freq) < ((1300000000 as u64))) {
                                (*(regs)).pll_clock_inverters = (((160 as i32)) as u32);
                            } else {
                                if ((pll_freq) < ((2500000000 as u64))) {
                                    (*(regs)).pll_clock_inverters = (((32 as i32)) as u32);
                                } else {
                                    if ((pll_freq) < ((4000000000 as u64))) {
                                        (*(regs)).pll_clock_inverters = (0 as u32);
                                    } else {
                                        (*(regs)).pll_clock_inverters = (((64 as i32)) as u32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (*(regs)).pll_lockdet_rate = (*(config)).lock_timer;
    (*(regs)).decimal_div_start = ((dec) as u32);
    (*(regs)).frac_div_start_low = ((frac) & ((((255 as i32)) as u32)));
    (*(regs)).frac_div_start_mid = ((((frac) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(regs)).frac_div_start_high = ((((frac) & ((((196608 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(regs)).pll_prop_gain_rate = (((10 as i32)) as u32);
}

// source line 311
unsafe extern "C" fn dsi_pll_calc_ssc(mut pll: *mut dsi_pll_3nm, mut rsc: *mut dsi_pll_resource) {
    let mut config: *mut dsi_pll_config = (((&raw mut (*(pll)).pll_configuration)) as *mut dsi_pll_config);
    let mut regs: *mut dsi_pll_regs = (((&raw mut (*(pll)).reg_setup)) as *mut dsi_pll_regs);
    let mut ssc_per: u32 = 0 as u32;
    let mut ssc_mod: u32 = 0 as u32;
    let mut ssc_step_size: u64 = 0 as u64;
    let mut frac: u64 = 0 as u64;
    if (!((*(config)).enable_ssc)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: SSC not enabled\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return;
    }
    ssc_per = (({ let __a: u32 = { let mut __x: u32 = (*(config)).ref_freq;
let mut __d: u32 = (*(config)).ssc_freq;
{ let __a: u32 = ((__x).wrapping_add({ let __a: u32 = __d; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })); let __b: u32 = __d; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } }; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)));
    ssc_mod = { let __a: u32 = ((ssc_per).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((*(config)).ssc_adj_per).wrapping_add((((1 as i32)) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    { let __old = ssc_per; let __nv = __old.wrapping_sub(ssc_mod); ssc_per = __nv; __nv };
    frac = (((((((*(regs)).frac_div_start_low) | ((((*(regs)).frac_div_start_mid) << (((8 as i32)) as u32))))) | ((((*(regs)).frac_div_start_high) << (((16 as i32)) as u32))))) as u64);
    ssc_step_size = (((*(regs)).decimal_div_start) as u64);
    { let __old = ssc_step_size; let __nv = __old.wrapping_mul((((((1 as i32)) << (((*(config)).frac_bits) as u32))) as u64)); ssc_step_size = __nv; __nv };
    { let __old = ssc_step_size; let __nv = __old.wrapping_add(frac); ssc_step_size = __nv; __nv };
    { let __old = ssc_step_size; let __nv = __old.wrapping_mul((((*(config)).ssc_offset) as u64)); ssc_step_size = __nv; __nv };
    { let __old = ssc_step_size; let __nv = __old.wrapping_mul((((((*(config)).ssc_adj_per).wrapping_add((((1 as i32)) as u32)))) as u64)); ssc_step_size = __nv; __nv };
    ssc_step_size = div_u64(ssc_step_size, ((ssc_per).wrapping_add((((1 as i32)) as u32))));
    ssc_step_size = { let mut __d: i32 = (1000000 as i32);
let mut _tmp: u64 = ((ssc_step_size).wrapping_add((({ let __a: i32 = __d; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)));
{ let mut __base: u32 = ((__d) as u32);
let mut __rem: u32 = (({ let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
_tmp = { let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
_tmp };
    (*(regs)).ssc_div_per_low = ((ssc_per) & ((((255 as i32)) as u32)));
    (*(regs)).ssc_div_per_high = ((((ssc_per) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(regs)).ssc_stepsize_low = ((((ssc_step_size) & ((((255 as i32)) as u64)))) as u32);
    (*(regs)).ssc_stepsize_high = ((((((ssc_step_size) & ((((65280 as i32)) as u64)))) >> (((8 as i32)) as u32))) as u32);
    (*(regs)).ssc_adjper_low = (((*(config)).ssc_adj_per) & ((((255 as i32)) as u32)));
    (*(regs)).ssc_adjper_high = (((((*(config)).ssc_adj_per) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(regs)).ssc_control = (((if ((((*(config)).ssc_center) as i32)) != 0 { (1 as u64) } else { (0 as u64) })) as u32);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: SCC: Dec:%d, frac:%llu, frac_bits:%d\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(regs)).decimal_div_start, frac, (*(config)).frac_bits);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: SSC: div_per:0x%X, stepsize:0x%X, adjper:0x%X\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ssc_per, ((ssc_step_size) as u32), (*(config)).ssc_adj_per);
}

// source line 354
unsafe extern "C" fn dsi_pll_ssc_commit(mut pll: *mut dsi_pll_3nm, mut rsc: *mut dsi_pll_resource) {
    let mut pll_base: *mut core::ffi::c_void = (*(rsc)).pll_base;
    let mut regs: *mut dsi_pll_regs = (((&raw mut (*(pll)).reg_setup)) as *mut dsi_pll_regs);
    if ((*(pll)).pll_configuration).enable_ssc {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: SSC is enabled\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        {
            (0 as i32);
            writel_relaxed((*(regs)).ssc_stepsize_low, (((((pll_base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((*(regs)).ssc_stepsize_high, (((((pll_base) as *mut u8).wrapping_offset(((292 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((*(regs)).ssc_div_per_low, (((((pll_base) as *mut u8).wrapping_offset(((296 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((*(regs)).ssc_div_per_high, (((((pll_base) as *mut u8).wrapping_offset(((300 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((*(regs)).ssc_adjper_low, (((((pll_base) as *mut u8).wrapping_offset(((304 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((*(regs)).ssc_adjper_high, (((((pll_base) as *mut u8).wrapping_offset(((308 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            (0 as i32);
            writel_relaxed((((((2 as u64)) | ((((*(regs)).ssc_control) as u64)))) as u32), (((((pll_base) as *mut u8).wrapping_offset(((336 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
}

// source line 371
unsafe extern "C" fn dsi_pll_config_hzindep_reg(mut pll: *mut dsi_pll_3nm, mut rsc: *mut dsi_pll_resource) {
    let mut pll_base: *mut core::ffi::c_void = (*(rsc)).pll_base;
    let mut vco_rate: u64 = (((*(rsc)).vco_current_rate) as u64);
    let mut i: i32 = 0 as i32;
    if ((vco_rate) < ((3100000000 as u64))) {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((600 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        (0 as i32);
        writel_relaxed((((3 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((600 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if ((vco_rate) < ((1557000000 as u64))) {
        (0 as i32);
        writel_relaxed((((8 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((576 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((576 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((1 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((3 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((78 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((64 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((68 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((186 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((104 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((12 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((120 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((168 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((184 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((8 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((10 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((352 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((192 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((360 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((132 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((368 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((130 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((368 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((76 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((376 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((128 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((400 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((41 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((47 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((42 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((148 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((63 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((148 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((34 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((608 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            {
                (0 as i32);
                writel_relaxed((((34 as i32)) as u32), ((((((*((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).pll_base) as *mut u8).wrapping_offset(((608 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 419
unsafe extern "C" fn dsi_pll_init_val(mut rsc: *mut dsi_pll_resource) {
    let mut pll_base: *mut core::ffi::c_void = (*(rsc)).pll_base;
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((63 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((128 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((16 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((32 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((16 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((2 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((28 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((72 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((2 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((76 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((32 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((84 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((255 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((88 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((92 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((10 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((96 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((37 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((100 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((186 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((104 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((79 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((108 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((10 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((112 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((116 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((12 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((120 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((32 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((124 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((128 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((255 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((16 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((136 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((70 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((140 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((84 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((152 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((156 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((160 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((64 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((164 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((4 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((172 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((176 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((180 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((184 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((16 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((188 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((192 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((8 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((196 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((8 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((200 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((220 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((3 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((264 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((268 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((276 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((292 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((296 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((300 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((304 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((308 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((312 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((316 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((320 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((324 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((328 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((332 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((336 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((340 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((64 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((344 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((64 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((348 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((12 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((352 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((10 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((356 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((192 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((360 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((364 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((84 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((368 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((84 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((372 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((76 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((376 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((76 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((380 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((3 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((384 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((388 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((392 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((396 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((128 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((400 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((6 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((404 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((25 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((408 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((412 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((416 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((64 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((420 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((32 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((424 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((428 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((432 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((436 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((440 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((460 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((448 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((452 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((456 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((444 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((464 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((2 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((468 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((17 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((472 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((476 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((480 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((128 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((484 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((488 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((492 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((496 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((500 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((504 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((508 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((512 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((516 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((524 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((528 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((532 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((536 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((540 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((544 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((548 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((29 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((552 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((28 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((556 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((255 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((560 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((34 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((564 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((9 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((568 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((572 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((576 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((580 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((64 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((584 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), (((((pll_base) as *mut u8).wrapping_offset(((588 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((16 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((592 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((16 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((596 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((3 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((604 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 556
unsafe extern "C" fn dsi_pll_detect_phy_mode(mut pll: *mut dsi_pll_3nm, mut rsc: *mut dsi_pll_resource) {
    let mut reg_val: u32 = readl_relaxed(((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (*(pll)).cphy_enabled = ((if (((((reg_val) as u64)) & ((64 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 564
unsafe extern "C" fn dsi_pll_commit(mut pll: *mut dsi_pll_3nm, mut rsc: *mut dsi_pll_resource) {
    let mut pll_base: *mut core::ffi::c_void = (*(rsc)).pll_base;
    let mut reg: *mut dsi_pll_regs = (((&raw mut (*(pll)).reg_setup)) as *mut dsi_pll_regs);
    {
        (0 as i32);
        writel_relaxed((((18 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((188 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((*(reg)).decimal_div_start, (((((pll_base) as *mut u8).wrapping_offset(((224 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((*(reg)).frac_div_start_low, (((((pll_base) as *mut u8).wrapping_offset(((228 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((*(reg)).frac_div_start_mid, (((((pll_base) as *mut u8).wrapping_offset(((232 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((*(reg)).frac_div_start_high, (((((pll_base) as *mut u8).wrapping_offset(((236 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((*(reg)).pll_lockdet_rate, (((((pll_base) as *mut u8).wrapping_offset(((344 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((6 as i32)) as u32), (((((pll_base) as *mut u8).wrapping_offset(((404 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((if ((((*(pll)).cphy_enabled) as i32)) != 0 { (0 as i32) } else { (16 as i32) })) as u32), (((((pll_base) as *mut u8).wrapping_offset(((592 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((*(reg)).pll_clock_inverters, (((((pll_base) as *mut u8).wrapping_offset(((584 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 580
unsafe extern "C" fn dsi_pll_3nm_lock_status(mut pll: *mut dsi_pll_resource) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut delay_us: u32 = (((100 as i32)) as u32);
    let mut timeout_us: u32 = (((5000 as i32)) as u32);
    if (*(pll)).phy_pll_bypass {
        return (0 as i32);
    }
    rc = { let mut __timeout_us: u64 = ((timeout_us) as u64);
let mut __left_ns: i64 = ((((__timeout_us).wrapping_mul((((1000 as i64)) as u64)))) as i64);
let mut __delay_us: u64 = ((delay_us) as u64);
let mut __delay_ns: u64 = ((__delay_us).wrapping_mul((((1000 as i64)) as u64)));
let mut ___ret: i32 = 0 as i32;
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((__left_ns) < ((0 as i64)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        status = readl(((((((*(pll)).pll_base) as *mut u8).wrapping_offset(((432 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((((((status) as u64)) & ((1 as u64)))) > ((0 as u64))) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__delay_us) != 0 {
            udelay(__delay_us);
            if (__timeout_us) != 0 {
                { let __old = __left_ns; let __nv = __old.wrapping_sub(((__delay_ns) as i64)); __left_ns = __nv; __nv };
            }
        }
        cpu_relax();
        if (__timeout_us) != 0 {
            { let __old = __left_ns; let __nv = (__old).wrapping_sub(1); __left_ns = __nv; __old };
        }
    }
}
___ret };
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: lock failed, status=0x%08x\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), status);
    }
    return rc;
}

// source line 601
unsafe extern "C" fn dsi_pll_disable_pll_bias(mut rsc: *mut dsi_pll_resource) {
    let mut data: u32 = readl_relaxed(((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(rsc)).pll_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(((((((data) as u64)) & ((!((32 as u64)))))) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    ndelay((((250 as i32)) as u64));
}

// source line 610
unsafe extern "C" fn dsi_pll_enable_pll_bias(mut rsc: *mut dsi_pll_resource) {
    let mut data: u32 = readl_relaxed(((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        (0 as i32);
        writel_relaxed(((((((data) as u64)) | ((32 as u64)))) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed((((192 as i32)) as u32), ((((((*(rsc)).pll_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    ndelay((((250 as i32)) as u64));
}

// source line 619
unsafe extern "C" fn dsi_pll_disable_global_clk(mut rsc: *mut dsi_pll_resource) {
    let mut data: u32 = readl_relaxed(((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        (0 as i32);
        writel_relaxed(((((((data) as u64)) & ((!((32 as u64)))))) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 627
unsafe extern "C" fn dsi_pll_enable_global_clk(mut rsc: *mut dsi_pll_resource) {
    let mut data: u32 = 0 as u32;
    {
        (0 as i32);
        writel_relaxed((((4 as i32)) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    data = readl_relaxed(((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        (0 as i32);
        writel_relaxed(((((((((data) as u64)) | ((32 as u64)))) | ((16 as u64)))) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 639
unsafe extern "C" fn dsi_pll_phy_analog_reset(mut rsc: *mut dsi_pll_resource) {
    {
        (0 as i32);
        writel_relaxed((((1 as u64)) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((296 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((296 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 652
unsafe extern "C" fn dsi_pll_disable_sub(mut rsc: *mut dsi_pll_resource) {
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    dsi_pll_disable_pll_bias(rsc);
}

// source line 658
unsafe extern "C" fn dsi_pll_unprepare_stub(mut hw: *mut clk_hw) {
}

// source line 662
unsafe extern "C" fn dsi_pll_prepare_stub(mut hw: *mut clk_hw) -> i32 {
    return (0 as i32);
}

// source line 667
unsafe extern "C" fn dsi_pll_set_rate_stub(mut hw: *mut clk_hw, mut rate: u64, mut parent_rate: u64) -> i32 {
    return (0 as i32);
}

// source line 672
unsafe extern "C" fn dsi_pll_byteclk_round_rate(mut hw: *mut clk_hw, mut rate: u64, mut parent_rate: *mut u64) -> i64 {
    let mut pll: *mut dsi_pll_clk = to_pll_clk_hw(hw);
    let mut pll_res: *mut dsi_pll_resource = (((*(pll)).r#priv) as *mut dsi_pll_resource);
    return (*(pll_res)).byteclk_rate;
}

// source line 681
unsafe extern "C" fn dsi_pll_pclk_round_rate(mut hw: *mut clk_hw, mut rate: u64, mut parent_rate: *mut u64) -> i64 {
    let mut pll: *mut dsi_pll_clk = to_pll_clk_hw(hw);
    let mut pll_res: *mut dsi_pll_resource = (((*(pll)).r#priv) as *mut dsi_pll_resource);
    return (*(pll_res)).pclk_rate;
}

// source line 690
unsafe extern "C" fn dsi_pll_vco_recalc_rate(mut pll: *mut dsi_pll_resource) -> u64 {
    let mut ref_clk: u64 = 0 as u64;
    let mut multiplier: u64 = 0 as u64;
    let mut frac: u32 = 0 as u32;
    let mut dec: u32 = 0 as u32;
    let mut pll_post_div: u32 = 0 as u32;
    let mut pll_freq: u64 = 0 as u64;
    let mut tmp64: u64 = 0 as u64;
    let mut vco_rate: u64 = 0 as u64;
    let mut pll_3nm: *mut dsi_pll_3nm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_3nm);
    let mut config: *mut dsi_pll_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_config);
    ref_clk = (((*(pll)).vco_ref_clk_rate) as u64);
    pll_3nm = (((*(pll)).r#priv) as *mut dsi_pll_3nm);
    if (!(!(pll_3nm).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: pll configuration not found\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    config = (((&raw mut (*(pll_3nm)).pll_configuration)) as *mut dsi_pll_config);
    dec = readl_relaxed(((((((*(pll)).pll_base) as *mut u8).wrapping_offset(((224 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = dec; let __nv = (__old & ((((255 as i32)) as u32))); dec = __nv; __nv };
    frac = readl_relaxed(((((((*(pll)).pll_base) as *mut u8).wrapping_offset(((228 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = frac; let __nv = (__old | (((((readl_relaxed(((((((*(pll)).pll_base) as *mut u8).wrapping_offset(((232 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32)))); frac = __nv; __nv };
    { let __old = frac; let __nv = (__old | (((((readl_relaxed(((((((*(pll)).pll_base) as *mut u8).wrapping_offset(((236 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((3 as i32)) as u32)))) << (((16 as i32)) as u32)))); frac = __nv; __nv };
    multiplier = (((((1 as i32)) << (((*(config)).frac_bits) as u32))) as u64);
    pll_freq = ((((dec) as u64)).wrapping_mul(((ref_clk).wrapping_mul((((2 as i32)) as u64)))));
    tmp64 = ((((ref_clk).wrapping_mul((((2 as i32)) as u64)))).wrapping_mul(((frac) as u64)));
    { let __old = pll_freq; let __nv = __old.wrapping_add(div_u64(tmp64, ((multiplier) as u32))); pll_freq = __nv; __nv };
    pll_post_div = ((dsi_pll_get_pll_post_div(pll)) as u32);
    vco_rate = div_u64(pll_freq, pll_post_div);
    (*(pll)).vco_rate = ((vco_rate) as i64);
    return vco_rate;
}

// source line 731
unsafe extern "C" fn dsi_pll_byteclk_recalc_rate(mut hw: *mut clk_hw, mut parent_rate: u64) -> u64 {
    let mut byte_pll: *mut dsi_pll_clk = to_pll_clk_hw(hw);
    let mut pll: *mut dsi_pll_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource);
    let mut vco_rate: u64 = (0 as u64);
    let mut byte_rate: u64 = (0 as u64);
    let mut phy_post_div: u32 = 0 as u32;
    if (!(!((*(byte_pll)).r#priv).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_PLL_%d: pll priv is null\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return (0 as u64);
    }
    pll = (((*(byte_pll)).r#priv) as *mut dsi_pll_resource);
    if (((*(pll)).byteclk_rate) != ((0 as i64))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: returning byte clk rate = %lld %ld\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(pll)).byteclk_rate, parent_rate);
        return (((*(pll)).byteclk_rate) as u64);
    }
    vco_rate = dsi_pll_vco_recalc_rate(pll);
    phy_post_div = ((dsi_pll_get_phy_post_div(pll)) as u32);
    byte_rate = div_u64(vco_rate, phy_post_div);
    if (((*(pll)).r#type) == ((0 as u32))) {
        byte_rate = div_u64(byte_rate, (((8 as i32)) as u32));
    } else {
        byte_rate = div_u64(byte_rate, (((7 as i32)) as u32));
    }
    (*(pll)).byteclk_rate = ((byte_rate) as i64);
    return byte_rate;
}

// source line 772
unsafe extern "C" fn dsi_pll_pclk_recalc_rate(mut hw: *mut clk_hw, mut parent_rate: u64) -> u64 {
    let mut pix_pll: *mut dsi_pll_clk = to_pll_clk_hw(hw);
    let mut pll: *mut dsi_pll_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource);
    let mut vco_rate: u64 = (0 as u64);
    let mut pclk_rate: u64 = (0 as u64);
    let mut phy_post_div: u32 = 0 as u32;
    let mut pclk_div: u32 = 0 as u32;
    let mut dsiclk_sel: u32 = 0 as u32;
    if (!(!((*(pix_pll)).r#priv).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_PLL_%d: pll priv is null\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return (0 as u64);
    }
    pll = (((*(pix_pll)).r#priv) as *mut dsi_pll_resource);
    if (((*(pll)).pclk_rate) != ((0 as i64))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: returning pclk rate = %lld %ld\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(pll)).pclk_rate, parent_rate);
        return (((*(pll)).pclk_rate) as u64);
    }
    vco_rate = dsi_pll_vco_recalc_rate(pll);
    phy_post_div = ((dsi_pll_get_phy_post_div(pll)) as u32);
    dsiclk_sel = ((dsi_pll_get_dsiclk_sel(pll)) as u32);
    if ((dsiclk_sel) == ((0 as u32))) {
        pclk_rate = div_u64(vco_rate, phy_post_div);
    } else {
        if ((dsiclk_sel) == ((((1 as i32)) as u32))) {
            pclk_rate = div_u64(vco_rate, phy_post_div);
            pclk_rate = div_u64(pclk_rate, (((2 as i32)) as u32));
        } else {
            if ((((dsiclk_sel) == ((((3 as i32)) as u32)))) && ((((*(pll)).r#type) == ((((1 as i32)) as u32))))) {
                pclk_rate = ((vco_rate).wrapping_mul((((2 as i32)) as u64)));
                pclk_rate = div_u64(pclk_rate, (((7 as i32)) as u32));
            }
        }
    }
    pclk_div = ((dsi_pll_get_pclk_div(pll)) as u32);
    pclk_rate = div_u64(pclk_rate, pclk_div);
    (*(pll)).pclk_rate = ((pclk_rate) as i64);
    return pclk_rate;
}

// source line 820
unsafe extern "C" fn dsi_pll_byteclk_determine_rate(mut hw: *mut clk_hw, mut req: *mut clk_rate_request) -> i32 {
    let mut rate: i64 = dsi_pll_byteclk_round_rate(hw, (*(req)).rate, (((&raw mut (*(req)).best_parent_rate)) as *mut u64));
    if ((rate) < ((0 as i64))) {
        return ((rate) as i32);
    }
    (*(req)).rate = ((rate) as u64);
    return (0 as i32);
}

// source line 831
unsafe extern "C" fn dsi_pll_pclk_determine_rate(mut hw: *mut clk_hw, mut req: *mut clk_rate_request) -> i32 {
    let mut rate: i64 = dsi_pll_pclk_round_rate(hw, (*(req)).rate, (((&raw mut (*(req)).best_parent_rate)) as *mut u64));
    if ((rate) < ((0 as i64))) {
        return ((rate) as i32);
    }
    (*(req)).rate = ((rate) as u64);
    return (0 as i32);
}

// source line 956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pll_clock_register_3nm(mut pdev: *mut platform_device, mut pll_res: *mut dsi_pll_resource) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ndx: i32 = 0 as i32;
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut clk_data: *mut clk_onecell_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_onecell_data);
    let mut num_clks: i32 = 0 as i32;
    let mut byteclk_idx: i32 = 0 as i32;
    let mut dsiclk_idx: i32 = 0 as i32;
    '__lbl_clk_register_fail: {
        rc = (0 as i32);
        num_clks = (4 as i32);
        if (((((((((!(!(pdev).is_null()))) || ((!(!(((*(pdev)).dev).of_node).is_null()))))) || ((!(!(pll_res).is_null()))))) || ((!(!((*(pll_res)).pll_base).is_null()))))) || ((!(!((*(pll_res)).phy_base).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            return ((22 as i32)).wrapping_neg();
        }
        ndx = (((*(pll_res)).index) as i32);
        if ((ndx) >= ((4 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: not supported\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            return ((22 as i32)).wrapping_neg();
        }
        (*((((&raw mut (pll_rsc_db))) as *mut *mut dsi_pll_resource)).wrapping_offset((ndx) as isize)) = pll_res;
        ((*((((&raw mut (plls))) as *mut dsi_pll_3nm)).wrapping_offset((ndx) as isize))).rsc = pll_res;
        (*(pll_res)).r#priv = (((((((((&raw mut (plls))) as *mut dsi_pll_3nm)).wrapping_offset((ndx) as isize))) as *mut dsi_pll_3nm)) as *mut core::ffi::c_void);
        (*(pll_res)).vco_delay = (((1 as i32)) as u32);
        (*(pll_res)).vco_min_rate = (((600000000 as i32)) as i64);
        (*(pll_res)).vco_ref_clk_rate = (((19200000 as u64)) as i64);
        dsi_pll_setup_config((((*(pll_res)).r#priv) as *mut dsi_pll_3nm), pll_res);
        clk_data = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (16u64), (3264 as u32))) as *mut clk_onecell_data);
        if (!(!(clk_data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(clk_data)).clks = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((((num_clks) as u64)).wrapping_mul((8u64))), (3264 as u32))) as *mut *mut clk);
        if (!(!((*(clk_data)).clks).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(clk_data)).clk_num = ((num_clks) as u32);
        byteclk_idx = (((2 as i32)).wrapping_mul(ndx));
        dsiclk_idx = (((((2 as i32)).wrapping_mul(ndx))).wrapping_add((1 as i32)));
        (*((*((((&raw mut (dsi_pllcc_3nm))) as *mut *mut dsi_pll_clk)).wrapping_offset((byteclk_idx) as isize)))).r#priv = ((pll_res) as *mut core::ffi::c_void);
        (*((*((((&raw mut (dsi_pllcc_3nm))) as *mut *mut dsi_pll_clk)).wrapping_offset((dsiclk_idx) as isize)))).r#priv = ((pll_res) as *mut core::ffi::c_void);
        clk = devm_clk_register((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*((*((((&raw mut (dsi_pllcc_3nm))) as *mut *mut dsi_pll_clk)).wrapping_offset((byteclk_idx) as isize)))).hw)) as *mut clk_hw));
        if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: byte clk registration failed\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_clk_register_fail;
        }
        (*((*(clk_data)).clks).wrapping_offset(((0 as i32)) as isize)) = clk;
        clk = devm_clk_register((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*((*((((&raw mut (dsi_pllcc_3nm))) as *mut *mut dsi_pll_clk)).wrapping_offset((dsiclk_idx) as isize)))).hw)) as *mut clk_hw));
        if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: dsi clk registration failed\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_clk_register_fail;
        }
        (*((*(clk_data)).clks).wrapping_offset(((1 as i32)) as isize)) = clk;
        if ((ndx) == ((0 as i32))) {
            (*((*((((&raw mut (dsi_pllcc_3nm))) as *mut *mut dsi_pll_clk)).wrapping_offset(((8 as i32)) as isize)))).r#priv = ((pll_res) as *mut core::ffi::c_void);
            (*((*((((&raw mut (dsi_pllcc_3nm))) as *mut *mut dsi_pll_clk)).wrapping_offset(((9 as i32)) as isize)))).r#priv = ((pll_res) as *mut core::ffi::c_void);
            clk = devm_clk_register((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*((*((((&raw mut (dsi_pllcc_3nm))) as *mut *mut dsi_pll_clk)).wrapping_offset(((8 as i32)) as isize)))).hw)) as *mut clk_hw));
            if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: mbyte clk registration failed\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_clk_register_fail;
            }
            (*((*(clk_data)).clks).wrapping_offset(((2 as i32)) as isize)) = clk;
            clk = devm_clk_register((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*((*((((&raw mut (dsi_pllcc_3nm))) as *mut *mut dsi_pll_clk)).wrapping_offset(((9 as i32)) as isize)))).hw)) as *mut clk_hw));
            if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: mdsi clk registration failed\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_clk_register_fail;
            }
            (*((*(clk_data)).clks).wrapping_offset(((3 as i32)) as isize)) = clk;
        }
        rc = of_clk_add_provider(((*(pdev)).dev).of_node, Some(of_clk_src_onecell_get), ((clk_data) as *mut core::ffi::c_void));
        if (!((rc) != 0)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_PLL_%d: Registered clocks successfully\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            return rc;
        }
    } // label: clk_register_fail
    return rc;
    0 as i32
}

// source line 1056
unsafe extern "C" fn dsi_pll_3nm_set_byteclk_div(mut pll: *mut dsi_pll_resource, mut commit: bool) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut table_size: i32 = 0 as i32;
    let mut pll_post_div: u32 = (0 as u32);
    let mut phy_post_div: u32 = (0 as u32);
    let mut table: *mut dsi_pll_div_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_div_table);
    let mut bitclk_rate: u64 = 0 as u64;
    let mut phy_rate_split: u64 = (1500000000 as u64);
    if (((*(pll)).r#type) == ((0 as u32))) {
        bitclk_rate = (((((*(pll)).byteclk_rate).wrapping_mul((((8 as i32)) as i64)))) as u64);
        if ((bitclk_rate) <= (phy_rate_split)) {
            table = (((&raw mut (pll_3nm_dphy_lb))) as *mut dsi_pll_div_table);
            table_size = (((19 as u64)) as i32);
        } else {
            table = (((&raw mut (pll_3nm_dphy_hb))) as *mut dsi_pll_div_table);
            table_size = (((19 as u64)) as i32);
        }
    } else {
        bitclk_rate = (((((*(pll)).byteclk_rate).wrapping_mul((((7 as i32)) as i64)))) as u64);
        if ((bitclk_rate) <= (phy_rate_split)) {
            table = (((&raw mut (pll_3nm_cphy_lb))) as *mut dsi_pll_div_table);
            table_size = (((11 as u64)) as i32);
        } else {
            table = (((&raw mut (pll_3nm_cphy_hb))) as *mut dsi_pll_div_table);
            table_size = (((11 as u64)) as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (table_size))) { break '__kf_loop_1; }
            if ((((((*(table).wrapping_offset((i) as isize))).min_hz) <= (bitclk_rate))) && (((bitclk_rate) <= (((*(table).wrapping_offset((i) as isize))).max_hz)))) {
                pll_post_div = ((((*(table).wrapping_offset((i) as isize))).pll_div) as u32);
                phy_post_div = ((((*(table).wrapping_offset((i) as isize))).phy_div) as u32);
                break '__kf_loop_1;
            }
        }
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: bit clk rate: %llu, pll_post_div: %d, phy_post_div: %d\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), bitclk_rate, pll_post_div, phy_post_div);
    if commit {
        dsi_pll_set_pll_post_div(pll, pll_post_div);
        dsi_pll_set_phy_post_div(pll, phy_post_div);
    }
    (*(pll)).vco_rate = ((((((bitclk_rate).wrapping_mul(((pll_post_div) as u64)))).wrapping_mul(((phy_post_div) as u64)))) as i64);
    return (0 as i32);
}

// source line 1109
unsafe extern "C" fn dsi_pll_calc_dphy_pclk_div(mut pll: *mut dsi_pll_resource) -> i32 {
    let mut m_val: u32 = 0 as u32;
    let mut n_val: u32 = 0 as u32;
    let mut dsiclk_sel: u32 = 0 as u32;
    let mut pclk_div: u32 = 0 as u32;
    if (((((*(pll)).bpp) == ((30 as i32)))) && ((((*(pll)).lanes) == ((4 as i32))))) {
        m_val = (((2 as i32)) as u32);
        n_val = (((3 as i32)) as u32);
    } else {
        if (((((*(pll)).bpp) == ((18 as i32)))) && ((((*(pll)).lanes) == ((2 as i32))))) {
            m_val = (((2 as i32)) as u32);
            n_val = (((9 as i32)) as u32);
        } else {
            if (((((*(pll)).bpp) == ((18 as i32)))) && ((((*(pll)).lanes) == ((4 as i32))))) {
                m_val = (((4 as i32)) as u32);
                n_val = (((9 as i32)) as u32);
            } else {
                if (((((*(pll)).bpp) == ((16 as i32)))) && ((((*(pll)).lanes) == ((3 as i32))))) {
                    m_val = (((3 as i32)) as u32);
                    n_val = (((8 as i32)) as u32);
                } else {
                    m_val = (((1 as i32)) as u32);
                    n_val = (((1 as i32)) as u32);
                }
            }
        }
    }
    dsiclk_sel = ((dsi_pll_get_dsiclk_sel(pll)) as u32);
    pclk_div = (((*(pll)).bpp) as u32);
    pclk_div = { let mut x_: u32 = pclk_div;
let mut n_: u32 = m_val;
let mut d_: u32 = n_val;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    if ((dsiclk_sel) == ((((1 as i32)) as u32))) {
        { let mut __base: u32 = (((2 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((pclk_div) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pclk_div = (({ let __a: u64 = ((pclk_div) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
__rem };
    }
    { let mut __base: u32 = (((*(pll)).lanes) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((pclk_div) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pclk_div = (({ let __a: u64 = ((pclk_div) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
__rem };
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: bpp:%d lanes:%d m_val:%u n_val:%u dsiclk_sel:%u pclk_div: %u\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(pll)).bpp, (*(pll)).lanes, m_val, n_val, dsiclk_sel, pclk_div);
    return ((pclk_div) as i32);
}

// source line 1148
unsafe extern "C" fn dsi_pll_calc_cphy_pclk_div(mut pll: *mut dsi_pll_resource) -> i32 {
    let mut m_val: u32 = 0 as u32;
    let mut n_val: u32 = 0 as u32;
    let mut dsiclk_sel: u32 = 0 as u32;
    let mut pclk_div: u32 = 0 as u32;
    let mut num: u32 = 0 as u32;
    let mut den: u32 = 0 as u32;
    let mut phy_post_div: u32 = ((dsi_pll_get_phy_post_div(pll)) as u32);
    if (((((*(pll)).bpp) == ((24 as i32)))) && ((((*(pll)).lanes) == ((2 as i32))))) {
        m_val = (((2 as i32)) as u32);
        n_val = (((3 as i32)) as u32);
    } else {
        if (((*(pll)).bpp) == ((30 as i32))) {
            if (((*(pll)).lanes) == ((1 as i32))) {
                m_val = (((4 as i32)) as u32);
                n_val = (((15 as i32)) as u32);
            } else {
                m_val = (((16 as i32)) as u32);
                n_val = (((35 as i32)) as u32);
            }
        } else {
            if (((*(pll)).bpp) == ((18 as i32))) {
                if (((*(pll)).lanes) == ((1 as i32))) {
                    m_val = (((8 as i32)) as u32);
                    n_val = (((63 as i32)) as u32);
                } else {
                    if (((*(pll)).lanes) == ((2 as i32))) {
                        m_val = (((16 as i32)) as u32);
                        n_val = (((63 as i32)) as u32);
                    } else {
                        if (((*(pll)).lanes) == ((3 as i32))) {
                            m_val = (((8 as i32)) as u32);
                            n_val = (((21 as i32)) as u32);
                        } else {
                            m_val = (((1 as i32)) as u32);
                            n_val = (((1 as i32)) as u32);
                        }
                    }
                }
            } else {
                if (((((*(pll)).bpp) == ((16 as i32)))) && ((((*(pll)).lanes) == ((3 as i32))))) {
                    m_val = (((3 as i32)) as u32);
                    n_val = (((7 as i32)) as u32);
                } else {
                    m_val = (((1 as i32)) as u32);
                    n_val = (((1 as i32)) as u32);
                }
            }
        }
    }
    dsiclk_sel = ((dsi_pll_get_dsiclk_sel(pll)) as u32);
    num = ((m_val).wrapping_mul((((*(pll)).bpp) as u32)));
    den = ((n_val).wrapping_mul((((*(pll)).lanes) as u32)));
    if ((dsiclk_sel) == ((((3 as i32)) as u32))) {
        { let __old = num; let __nv = __old.wrapping_mul(phy_post_div); num = __nv; __nv };
        { let __old = den; let __nv = __old.wrapping_mul((((8 as i32)) as u32)); den = __nv; __nv };
    } else {
        if ((dsiclk_sel) == ((((2 as i32)) as u32))) {
            { let __old = num; let __nv = __old.wrapping_mul((((((7 as i32)) as u32)).wrapping_mul(phy_post_div))); num = __nv; __nv };
            { let __old = den; let __nv = __old.wrapping_mul((((16 as i32)) as u32)); den = __nv; __nv };
        } else {
            if ((dsiclk_sel) == ((0 as u32))) {
                { let __old = num; let __nv = __old.wrapping_mul((((7 as i32)) as u32)); num = __nv; __nv };
                { let __old = den; let __nv = __old.wrapping_mul((((16 as i32)) as u32)); den = __nv; __nv };
            }
        }
    }
    pclk_div = { let mut x_: i32 = (1 as i32);
let mut n_: u32 = num;
let mut d_: u32 = den;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: bpp:%d lanes:%d m_val:%u n_val:%u phy_post_div:%u dsiclk_sel:%u pclk_div:%u\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(pll)).bpp, (*(pll)).lanes, m_val, n_val, phy_post_div, dsiclk_sel, pclk_div);
    return ((pclk_div) as i32);
}

// source line 1218
unsafe extern "C" fn dsi_pll_calc_dsiclk_sel(mut pll: *mut dsi_pll_resource) -> i32 {
    let mut dsiclk_sel: u32 = 0 as u32;
    if (((*(pll)).r#type) == ((0 as u32))) {
        if (((((*(pll)).bpp) == ((30 as i32)))) && ((((((*(pll)).lanes) == ((2 as i32)))) || ((((*(pll)).lanes) == ((4 as i32))))))) {
            dsiclk_sel = (0 as u32);
        } else {
            if (((((*(pll)).bpp) == ((3 as i32)))) && ((((*(pll)).lanes) >= ((3 as i32))))) {
                dsiclk_sel = (0 as u32);
            } else {
                dsiclk_sel = (((1 as i32)) as u32);
            }
        }
    } else {
        if (((((((*(pll)).bpp) == ((24 as i32)))) || ((((((*(pll)).bpp) == ((16 as i32)))) && ((((*(pll)).lanes) == ((2 as i32)))))))) || ((((((*(pll)).bpp) == ((30 as i32)))) && ((((*(pll)).lanes) == ((1 as i32))))))) {
            dsiclk_sel = (((3 as i32)) as u32);
        } else {
            if (((((*(pll)).bpp) == ((3 as i32)))) && ((((*(pll)).lanes) >= ((2 as i32))))) {
                dsiclk_sel = (((2 as i32)) as u32);
            } else {
                dsiclk_sel = (0 as u32);
            }
        }
    }
    return ((dsiclk_sel) as i32);
}

// source line 1242
unsafe extern "C" fn dsi_pll_3nm_set_pclk_div(mut pll: *mut dsi_pll_resource, mut commit: bool) -> i32 {
    let mut dsiclk_sel: i32 = (0 as i32);
    let mut pclk_div: i32 = (0 as i32);
    let mut pclk_src_rate: u64 = 0 as u64;
    let mut pll_post_div: u32 = 0 as u32;
    let mut phy_post_div: u32 = 0 as u32;
    pll_post_div = ((dsi_pll_get_pll_post_div(pll)) as u32);
    pclk_src_rate = div_u64((((*(pll)).vco_rate) as u64), pll_post_div);
    phy_post_div = ((dsi_pll_get_phy_post_div(pll)) as u32);
    dsiclk_sel = dsi_pll_calc_dsiclk_sel(pll);
    dsi_pll_set_dsiclk_sel(pll, ((dsiclk_sel) as u32));
    if ((dsiclk_sel) == ((0 as i32))) {
        pclk_src_rate = div_u64(pclk_src_rate, phy_post_div);
    } else {
        if ((dsiclk_sel) == ((1 as i32))) {
            pclk_src_rate = div_u64(pclk_src_rate, phy_post_div);
            pclk_src_rate = div_u64(pclk_src_rate, (((2 as i32)) as u32));
        } else {
            if ((((dsiclk_sel) == ((3 as i32)))) && ((((*(pll)).r#type) == ((((1 as i32)) as u32))))) {
                { let __old = pclk_src_rate; let __nv = __old.wrapping_mul((((2 as i32)) as u64)); pclk_src_rate = __nv; __nv };
                pclk_src_rate = div_u64(pclk_src_rate, (((7 as i32)) as u32));
            }
        }
    }
    if (((*(pll)).r#type) == ((0 as u32))) {
        pclk_div = dsi_pll_calc_dphy_pclk_div(pll);
    } else {
        pclk_div = dsi_pll_calc_cphy_pclk_div(pll);
    }
    (*(pll)).pclk_rate = ((div_u64(pclk_src_rate, ((pclk_div) as u32))) as i64);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: pclk rate: %llu, dsiclk_sel: %d, pclk_div: %d\n\0".as_ptr()) as *const u8), (if !(pll).is_null() { (*(pll)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(pll)).pclk_rate, dsiclk_sel, pclk_div);
    if commit {
        dsi_pll_set_pclk_div(pll, ((pclk_div) as u32));
    }
    return (0 as i32);
}

// source line 1284
unsafe extern "C" fn dsi_pll_3nm_vco_set_rate(mut pll_res: *mut dsi_pll_resource) -> i32 {
    let mut pll: *mut dsi_pll_3nm = (((*(pll_res)).r#priv) as *mut dsi_pll_3nm);
    if (!(!(pll).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: pll configuration not found\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: rate=%llu\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(pll_res)).vco_rate);
    (*(pll_res)).vco_current_rate = (*(pll_res)).vco_rate;
    dsi_pll_detect_phy_mode(pll, pll_res);
    dsi_pll_calc_dec_frac(pll, pll_res);
    dsi_pll_calc_ssc(pll, pll_res);
    dsi_pll_commit(pll, pll_res);
    dsi_pll_config_hzindep_reg(pll, pll_res);
    dsi_pll_ssc_commit(pll, pll_res);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 1316
unsafe extern "C" fn dsi_pll_read_stored_trim_codes(mut pll_res: *mut dsi_pll_resource, mut vco_clk_rate: u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    if (!(!((*(pll_res)).dfps).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(pll_res)).dfps)).vco_rate_cnt))) { break '__kf_loop_1; }
            let mut codes_info: *mut dfps_codes_info = (((((((&raw mut (*((*(pll_res)).dfps)).codes_dfps)) as *mut dfps_codes_info)).wrapping_offset((i) as isize))) as *mut dfps_codes_info);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: valid=%d vco_rate=%d, code %d %d %d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(codes_info)).is_valid, (*(codes_info)).clk_rate, ((*(codes_info)).pll_codes).pll_codes_1, ((*(codes_info)).pll_codes).pll_codes_2, ((*(codes_info)).pll_codes).pll_codes_3);
            if ((((vco_clk_rate) != ((((*(codes_info)).clk_rate) as u64)))) && (((*(codes_info)).is_valid) != 0)) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(pll_res)).cache_pll_trim_codes)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = ((((*(codes_info)).pll_codes).pll_codes_1) as i32);
            (*((((&raw mut (*(pll_res)).cache_pll_trim_codes)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = ((((*(codes_info)).pll_codes).pll_codes_2) as i32);
            (*((((&raw mut (*(pll_res)).cache_pll_trim_codes)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = ((((*(codes_info)).pll_codes).pll_codes_3) as i32);
            found = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: trim_code_0=0x%x trim_code_1=0x%x trim_code_2=0x%x\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((((&raw mut (*(pll_res)).cache_pll_trim_codes)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(pll_res)).cache_pll_trim_codes)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(pll_res)).cache_pll_trim_codes)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)));
    return (0 as i32);
}

// source line 1355
unsafe extern "C" fn dsi_pll_3nm_dynamic_refresh(mut pll: *mut dsi_pll_3nm, mut rsc: *mut dsi_pll_resource) {
    let mut data: u32 = 0 as u32;
    let mut offset: u32 = (((1280 as i32)) as u32);
    let mut upper_addr: u32 = (0 as u32);
    let mut upper_addr2: u32 = (0 as u32);
    let mut reg: *mut dsi_pll_regs = (((&raw mut (*(pll)).reg_setup)) as *mut dsi_pll_regs);
    let mut i: i32 = 0 as i32;
    data = readl_relaxed(((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = data; let __nv = (__old & ((((!((32 as u64)))) as u32))); data = __nv; __nv };
    writel_relaxed((((((((983040 as i32)) as u32)) | (((data) << (((8 as i32)) as u32))))) | ((((5 as i32)) as u32))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((0 as u32))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((0 as u32))); upper_addr = __nv; __nv };
    writel_relaxed((((((((301989888 as i32)) as u32)) | ((((({ let __a: u32 = (((((188 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((7 as i32)) as u32))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((0 as u32))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((188 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((3 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((*(reg)).frac_div_start_low) << (((24 as i32)) as u32))) | ((((({ let __a: u32 = (((((228 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((*(reg)).decimal_div_start) << (((8 as i32)) as u32))))) | ((({ let __a: u32 = (((((224 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((224 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((4 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((228 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((5 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((*(reg)).frac_div_start_high) << (((24 as i32)) as u32))) | ((((({ let __a: u32 = (((((236 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((*(reg)).frac_div_start_mid) << (((8 as i32)) as u32))))) | ((({ let __a: u32 = (((((232 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((232 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((6 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((236 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((7 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((268435456 as i32)) as u32)) | ((((({ let __a: u32 = (((((344 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((49152 as i32)) as u32)))) | ((({ let __a: u32 = (((((40 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((40 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((8 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((344 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((9 as i32)) as u32)))); upper_addr = __nv; __nv };
    data = ((readl_relaxed(((((((*(rsc)).pll_base) as *mut u8).wrapping_offset(((340 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((3 as i32)) as u32)));
    writel_relaxed((((((((((100663296 as i32)) as u32)) | ((((({ let __a: u32 = (((((404 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | (((data) << (((8 as i32)) as u32))))) | ((({ let __a: u32 = (((((340 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((340 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((10 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((404 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((11 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((*(reg)).pll_clock_inverters) << (((24 as i32)) as u32))) | ((((({ let __a: u32 = (((((584 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((if ((((*(pll)).cphy_enabled) as i32)) != 0 { (0 as i32) } else { (16 as i32) })) << (((8 as i32)) as u32))) as u32)))) | ((({ let __a: u32 = (((((592 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((592 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((12 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((584 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((13 as i32)) as u32)))); upper_addr = __nv; __nv };
    data = readl_relaxed(((((((*(rsc)).pll_base) as *mut u8).wrapping_offset(((576 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    writel_relaxed(((((((((data) << (((24 as i32)) as u32))) | ((((({ let __a: u32 = (((((576 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((256 as i32)) as u32)))) | ((({ let __a: u32 = (((((600 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((600 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((14 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((576 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((15 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((50331648 as i32)) as u32)) | ((((({ let __a: u32 = (((((4 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((256 as i32)) as u32)))) | ((({ let __a: u32 = (((((24 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((24 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((16 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((4 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((17 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((0 as u32)) | ((((({ let __a: u32 = (((((32 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(rsc)).cache_pll_trim_codes)) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) << (((8 as i32)) as u32))) as u32)))) | ((({ let __a: u32 = (((((16 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((56 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((16 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((18 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((32 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((19 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((1073741824 as i32)) as u32)) | ((((({ let __a: u32 = (((((68 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((19968 as i32)) as u32)))) | ((({ let __a: u32 = (((((36 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((36 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((20 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((68 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((21 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((201326592 as i32)) as u32)) | ((((({ let __a: u32 = (((((120 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((47616 as i32)) as u32)))) | ((({ let __a: u32 = (((((104 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((104 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((22 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((120 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((23 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((0 as u32)) | ((((({ let __a: u32 = (((((184 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((({ let __a: u32 = (((((168 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((68 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((168 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((24 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((184 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((25 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((*(reg)).pll_prop_gain_rate) << (((24 as i32)) as u32))) | ((((({ let __a: u32 = (((((352 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((2048 as i32)) as u32)))) | ((({ let __a: u32 = (((((200 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((72 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((200 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((26 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((352 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((27 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed(((((((((((-2113929216i128) as i32)) as u32)) | ((((({ let __a: u32 = (((((368 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((49152 as i32)) as u32)))) | ((({ let __a: u32 = (((((360 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((76 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((360 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((28 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((368 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((29 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed(((((((((((-2147483648i128) as i32)) as u32)) | ((((({ let __a: u32 = (((((400 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((19456 as i32)) as u32)))) | ((({ let __a: u32 = (((((376 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((80 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((376 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((30 as i32)) as u32)))); upper_addr = __nv; __nv };
    { let __old = upper_addr; let __nv = (__old | ((((((((((((((400 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((31 as i32)) as u32)))); upper_addr = __nv; __nv };
    writel_relaxed((((((((((1056964608 as i32)) as u32)) | ((((({ let __a: u32 = (((((148 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((10496 as i32)) as u32)))) | ((({ let __a: u32 = (((((144 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((84 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr2; let __nv = (__old | ((((((((((((144 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32)))); upper_addr2 = __nv; __nv };
    { let __old = upper_addr2; let __nv = (__old | ((((((((((((((148 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((1 as i32)) as u32)))); upper_addr2 = __nv; __nv };
    writel_relaxed((((((((((1140850688 as i32)) as u32)) | ((((({ let __a: u32 = (((((68 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((57344 as i32)) as u32)))) | ((({ let __a: u32 = (((((40 as i32)) as u32)).wrapping_add(offset)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((255 as i32)) as u32))))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((88 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    { let __old = upper_addr2; let __nv = (__old | ((((((((((((((440 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((2 as i32)) as u32)))); upper_addr2 = __nv; __nv };
    { let __old = upper_addr2; let __nv = (__old | ((((((((((((((68 as i32)) as u32)).wrapping_add(offset))) >> (((2 as i32)) as u32))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((3 as i32)) as u32)))); upper_addr2 = __nv; __nv };
    data = readl_relaxed(((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    writel_relaxed(((((((((data) << (((24 as i32)) as u32))) | ((((262144 as i32)) as u32)))) | ((((16384 as i32)) as u32)))) | ((((11 as i32)) as u32))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((92 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            writel_relaxed((((((((2131296256 as i32)) as u32)) | (((data) << (((8 as i32)) as u32))))) | ((((4 as i32)) as u32))), ((((((*((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).dyn_pll_base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    writel_relaxed((((17760527 as i32)) as u32), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((128 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((17760527 as i32)) as u32), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((132 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((17760527 as i32)) as u32), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((136 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    data = ((((((readl_relaxed(((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64)) | ((32 as u64)))) as u32);
    writel_relaxed((((((((17235968 as i32)) as u32)) | (((data) << (((8 as i32)) as u32))))) | ((((5 as i32)) as u32))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((140 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((((((((data) << (((24 as i32)) as u32))) | ((((327680 as i32)) as u32)))) | (((data) << (((8 as i32)) as u32))))) | ((((5 as i32)) as u32))), ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
            if (!(!((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            data = ((((((readl_relaxed(((((((*((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).phy_base) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64)) | ((32 as u64)))) as u32);
            writel_relaxed((((((((17235968 as i32)) as u32)) | (((data) << (((8 as i32)) as u32))))) | ((((5 as i32)) as u32))), ((((((*((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).dyn_pll_base) as *mut u8).wrapping_offset(((140 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            writel_relaxed(((((((((data) << (((24 as i32)) as u32))) | ((((327680 as i32)) as u32)))) | (((data) << (((8 as i32)) as u32))))) | ((((5 as i32)) as u32))), ((((((*((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)))).dyn_pll_base) as *mut u8).wrapping_offset(((144 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    {
        (0 as i32);
        writel_relaxed(upper_addr, ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((148 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        (0 as i32);
        writel_relaxed(upper_addr2, ((((((*(rsc)).dyn_pll_base) as *mut u8).wrapping_offset(((152 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1520
unsafe extern "C" fn dsi_pll_3nm_dynamic_clk_vco_set_rate(mut rsc: *mut dsi_pll_resource) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pll: *mut dsi_pll_3nm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_3nm);
    let mut rate: u32 = 0 as u32;
    if (!(!(rsc).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: pll resource not found\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return ((22 as i32)).wrapping_neg();
    }
    rate = (((*(rsc)).vco_rate) as u32);
    pll = (((*(rsc)).r#priv) as *mut dsi_pll_3nm);
    if (!(!(pll).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: pll configuration not found\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return ((22 as i32)).wrapping_neg();
    }
    rc = dsi_pll_read_stored_trim_codes(rsc, ((rate) as u64));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: cannot find pll codes rate=%u\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rate);
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: ndx=%d, rate=%u\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(rsc)).index, rate);
    (*(rsc)).vco_current_rate = ((rate) as i64);
    dsi_pll_calc_dec_frac(pll, rsc);
    dsi_pll_3nm_dynamic_refresh(pll, rsc);
    return (0 as i32);
}

// source line 1555
unsafe extern "C" fn dsi_pll_3nm_enable(mut rsc: *mut dsi_pll_resource) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        {
            (0 as i32);
            writel_relaxed((((1 as i32)) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        rc = dsi_pll_3nm_lock_status(rsc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: lock failed\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            break '__lbl_error;
        }
        dsi_pll_enable_global_clk(rsc);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                dsi_pll_enable_global_clk((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)));
            }
        }
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1588
unsafe extern "C" fn dsi_pll_3nm_disable(mut rsc: *mut dsi_pll_resource) -> i32 {
    let mut i: i32 = 0 as i32;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: stop PLL\n\0".as_ptr()) as *const u8), (if !(rsc).is_null() { (*(rsc)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
    dsi_pll_disable_global_clk(rsc);
    {
        (0 as i32);
        writel_relaxed((0 as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    dsi_pll_disable_sub(rsc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_pll_disable_global_clk((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)));
            dsi_pll_disable_sub((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)));
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 1617
unsafe extern "C" fn dsi_pll_assert_pll_reset(mut rsc: *mut dsi_pll_resource) {
    let mut data: u32 = (0 as u32);
    {
        (0 as i32);
        writel_relaxed(((((((data) as u64)) | ((128 as u64)))) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        (0 as i32);
        writel_relaxed(((((((data) as u64)) & ((!((128 as u64)))))) as u32), ((((((*(rsc)).phy_base) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pll_3nm_trigger_resets_pre_enable(mut rsc: *mut dsi_pll_resource) {
    let mut i: i32 = 0 as i32;
    dsi_pll_assert_pll_reset(rsc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_pll_assert_pll_reset((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 1648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pll_3nm_configure(mut pll: *mut core::ffi::c_void, mut commit: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rsc: *mut dsi_pll_resource = ((pll) as *mut dsi_pll_resource);
    if commit {
        dsi_pll_3nm_trigger_resets_pre_enable(rsc);
    }
    dsi_pll_config_slave(rsc);
    dsi_pll_enable_pll_bias(rsc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_pll_enable_pll_bias((*((((&raw mut (*(rsc)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset((i) as isize)));
        }
    }
    dsi_pll_init_val(rsc);
    rc = dsi_pll_3nm_set_byteclk_div(rsc, commit);
    rc = dsi_pll_3nm_set_pclk_div(rsc, commit);
    if commit {
        rc = dsi_pll_3nm_vco_set_rate(rsc);
    } else {
        rc = dsi_pll_3nm_dynamic_clk_vco_set_rate(rsc);
    }
    return (0 as i32);
}

// source line 1684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pll_3nm_toggle(mut pll: *mut core::ffi::c_void, mut prepare: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pll_res: *mut dsi_pll_resource = ((pll) as *mut dsi_pll_resource);
    if (!(!(pll_res).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: dsi pll resources are not available\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return ((22 as i32)).wrapping_neg();
    }
    if prepare {
        rc = dsi_pll_3nm_enable(pll_res);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: enable failed: %d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
        }
    } else {
        rc = dsi_pll_3nm_disable(pll_res);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: disable failed: %d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
        }
    }
    return rc;
}

// source line 1707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pll_3nm_program_slave(mut pll: *mut dsi_pll_resource, mut skip_op: bool) -> i32 {
    let mut m_pll: *mut dsi_pll_resource = (*((((&raw mut (pll_rsc_db))) as *mut *mut dsi_pll_resource)).wrapping_offset(((0 as i32)) as isize));
    let mut pll_post_div: u32 = 0 as u32;
    let mut phy_post_div: u32 = 0 as u32;
    let mut dsiclk_sel: u32 = 0 as u32;
    let mut pclk_div: u32 = 0 as u32;
    if (((*(pll)).index) == ((0 as u32))) {
        { {
}
_printk(((b"\x013invalid pll index\n\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    (*((((&raw mut (*(m_pll)).slave)) as *mut *mut dsi_pll_resource)).wrapping_offset(((((*(pll)).index).wrapping_sub((((1 as i32)) as u32)))) as isize)) = pll;
    if skip_op {
        return (0 as i32);
    }
    dsi_pll_enable_pll_bias(pll);
    pll_post_div = ((dsi_pll_get_pll_post_div(m_pll)) as u32);
    phy_post_div = (((1 as i32)) as u32);
    pclk_div = ((dsi_pll_get_pclk_div(m_pll)) as u32);
    dsiclk_sel = ((dsi_pll_get_dsiclk_sel(m_pll)) as u32);
    dsi_pll_set_pll_post_div(pll, pll_post_div);
    dsi_pll_set_phy_post_div(pll, phy_post_div);
    dsi_pll_set_dsiclk_sel(pll, dsiclk_sel);
    dsi_pll_set_pclk_div(pll, pclk_div);
    {
        (0 as i32);
        writel_relaxed((((34 as i32)) as u32), ((((((*(pll)).pll_base) as *mut u8).wrapping_offset(((608 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    dsi_pll_phy_analog_reset(pll);
    dsi_pll_enable_global_clk(pll);
    return (0 as i32);
}

