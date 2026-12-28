// ===========================================================================
// LAYER 1: Module Core Logic — mi_dsi_panel
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_panel.c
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
    pub static mut g_panel_id: [u64; 2] = [0 as u64; 2];
    #[unsafe(no_mangle)]
    pub static mut g_panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    pub static lhbm_o10u_white_high_ratio_pa: [i32; 27] = unsafe { { let mut __init: [i32; 27] = core::mem::zeroed();
__init[0] = (1220 as i32);
__init[1] = (1215 as i32);
__init[2] = (1210 as i32);
__init[3] = (1205 as i32);
__init[4] = (1195 as i32);
__init[5] = (1185 as i32);
__init[6] = (1175 as i32);
__init[7] = (1165 as i32);
__init[8] = (1155 as i32);
__init[9] = (1145 as i32);
__init[10] = (1135 as i32);
__init[11] = (1125 as i32);
__init[12] = (1115 as i32);
__init[13] = (1105 as i32);
__init[14] = (1095 as i32);
__init[15] = (1090 as i32);
__init[16] = (1080 as i32);
__init[17] = (1070 as i32);
__init[18] = (1060 as i32);
__init[19] = (1055 as i32);
__init[20] = (1045 as i32);
__init[21] = (1035 as i32);
__init[22] = (1030 as i32);
__init[23] = (1020 as i32);
__init[24] = (1015 as i32);
__init[25] = (1005 as i32);
__init[26] = (1000 as i32);
__init } };
    pub static lhbm_o10u_white_low_ratio_pa: [i32; 27] = unsafe { { let mut __init: [i32; 27] = core::mem::zeroed();
__init[0] = (1215 as i32);
__init[1] = (1210 as i32);
__init[2] = (1205 as i32);
__init[3] = (1200 as i32);
__init[4] = (1190 as i32);
__init[5] = (1180 as i32);
__init[6] = (1170 as i32);
__init[7] = (1160 as i32);
__init[8] = (1150 as i32);
__init[9] = (1140 as i32);
__init[10] = (1130 as i32);
__init[11] = (1120 as i32);
__init[12] = (1110 as i32);
__init[13] = (1100 as i32);
__init[14] = (1090 as i32);
__init[15] = (1085 as i32);
__init[16] = (1075 as i32);
__init[17] = (1065 as i32);
__init[18] = (1055 as i32);
__init[19] = (1050 as i32);
__init[20] = (1040 as i32);
__init[21] = (1030 as i32);
__init[22] = (1025 as i32);
__init[23] = (1015 as i32);
__init[24] = (1010 as i32);
__init[25] = (1000 as i32);
__init[26] = (995 as i32);
__init } };
    pub static lhbm_o10u_white_high_ratio_pb: [[i32; 33]; 3] = unsafe { { let mut __init: [[i32; 33]; 3] = core::mem::zeroed();
__init[0][0] = (1096 as i32);
__init[0][1] = (1093 as i32);
__init[0][2] = (1091 as i32);
__init[0][3] = (1088 as i32);
__init[0][4] = (1086 as i32);
__init[0][5] = (1086 as i32);
__init[0][6] = (1084 as i32);
__init[0][7] = (1083 as i32);
__init[0][8] = (1083 as i32);
__init[0][9] = (1082 as i32);
__init[0][10] = (1081 as i32);
__init[0][11] = (1080 as i32);
__init[0][12] = (1079 as i32);
__init[0][13] = (1079 as i32);
__init[0][14] = (1075 as i32);
__init[0][15] = (1069 as i32);
__init[0][16] = (1065 as i32);
__init[0][17] = (1060 as i32);
__init[0][18] = (1054 as i32);
__init[0][19] = (1050 as i32);
__init[0][20] = (1045 as i32);
__init[0][21] = (1041 as i32);
__init[0][22] = (1037 as i32);
__init[0][23] = (1032 as i32);
__init[0][24] = (1029 as i32);
__init[0][25] = (1024 as i32);
__init[0][26] = (1019 as i32);
__init[0][27] = (1016 as i32);
__init[0][28] = (1010 as i32);
__init[0][29] = (1005 as i32);
__init[0][30] = (1002 as i32);
__init[0][31] = (998 as i32);
__init[0][32] = (995 as i32);
__init[1][0] = (1092 as i32);
__init[1][1] = (1090 as i32);
__init[1][2] = (1088 as i32);
__init[1][3] = (1086 as i32);
__init[1][4] = (1085 as i32);
__init[1][5] = (1084 as i32);
__init[1][6] = (1083 as i32);
__init[1][7] = (1082 as i32);
__init[1][8] = (1082 as i32);
__init[1][9] = (1081 as i32);
__init[1][10] = (1080 as i32);
__init[1][11] = (1079 as i32);
__init[1][12] = (1079 as i32);
__init[1][13] = (1078 as i32);
__init[1][14] = (1074 as i32);
__init[1][15] = (1068 as i32);
__init[1][16] = (1064 as i32);
__init[1][17] = (1059 as i32);
__init[1][18] = (1055 as i32);
__init[1][19] = (1051 as i32);
__init[1][20] = (1046 as i32);
__init[1][21] = (1041 as i32);
__init[1][22] = (1038 as i32);
__init[1][23] = (1033 as i32);
__init[1][24] = (1030 as i32);
__init[1][25] = (1025 as i32);
__init[1][26] = (1020 as i32);
__init[1][27] = (1017 as i32);
__init[1][28] = (1012 as i32);
__init[1][29] = (1008 as i32);
__init[1][30] = (1005 as i32);
__init[1][31] = (1000 as i32);
__init[1][32] = (998 as i32);
__init[2][0] = (1103 as i32);
__init[2][1] = (1098 as i32);
__init[2][2] = (1094 as i32);
__init[2][3] = (1089 as i32);
__init[2][4] = (1087 as i32);
__init[2][5] = (1085 as i32);
__init[2][6] = (1083 as i32);
__init[2][7] = (1081 as i32);
__init[2][8] = (1080 as i32);
__init[2][9] = (1078 as i32);
__init[2][10] = (1077 as i32);
__init[2][11] = (1076 as i32);
__init[2][12] = (1075 as i32);
__init[2][13] = (1075 as i32);
__init[2][14] = (1070 as i32);
__init[2][15] = (1064 as i32);
__init[2][16] = (1060 as i32);
__init[2][17] = (1054 as i32);
__init[2][18] = (1048 as i32);
__init[2][19] = (1044 as i32);
__init[2][20] = (1039 as i32);
__init[2][21] = (1034 as i32);
__init[2][22] = (1030 as i32);
__init[2][23] = (1025 as i32);
__init[2][24] = (1021 as i32);
__init[2][25] = (1016 as i32);
__init[2][26] = (1011 as i32);
__init[2][27] = (1007 as i32);
__init[2][28] = (1002 as i32);
__init[2][29] = (997 as i32);
__init[2][30] = (994 as i32);
__init[2][31] = (989 as i32);
__init[2][32] = (986 as i32);
__init } };
    pub static lhbm_o10u_white_low_ratio_pb: [[i32; 33]; 3] = unsafe { { let mut __init: [[i32; 33]; 3] = core::mem::zeroed();
__init[0][0] = (986 as i32);
__init[0][1] = (984 as i32);
__init[0][2] = (984 as i32);
__init[0][3] = (983 as i32);
__init[0][4] = (983 as i32);
__init[0][5] = (982 as i32);
__init[0][6] = (981 as i32);
__init[0][7] = (979 as i32);
__init[0][8] = (978 as i32);
__init[0][9] = (978 as i32);
__init[0][10] = (977 as i32);
__init[0][11] = (977 as i32);
__init[0][12] = (977 as i32);
__init[0][13] = (976 as i32);
__init[0][14] = (974 as i32);
__init[0][15] = (969 as i32);
__init[0][16] = (968 as i32);
__init[0][17] = (961 as i32);
__init[0][18] = (957 as i32);
__init[0][19] = (955 as i32);
__init[0][20] = (950 as i32);
__init[0][21] = (946 as i32);
__init[0][22] = (945 as i32);
__init[0][23] = (940 as i32);
__init[0][24] = (937 as i32);
__init[0][25] = (934 as i32);
__init[0][26] = (928 as i32);
__init[0][27] = (927 as i32);
__init[0][28] = (924 as i32);
__init[0][29] = (918 as i32);
__init[0][30] = (917 as i32);
__init[0][31] = (912 as i32);
__init[0][32] = (910 as i32);
__init[1][0] = (990 as i32);
__init[1][1] = (988 as i32);
__init[1][2] = (987 as i32);
__init[1][3] = (987 as i32);
__init[1][4] = (986 as i32);
__init[1][5] = (986 as i32);
__init[1][6] = (985 as i32);
__init[1][7] = (982 as i32);
__init[1][8] = (982 as i32);
__init[1][9] = (982 as i32);
__init[1][10] = (981 as i32);
__init[1][11] = (980 as i32);
__init[1][12] = (980 as i32);
__init[1][13] = (979 as i32);
__init[1][14] = (978 as i32);
__init[1][15] = (973 as i32);
__init[1][16] = (971 as i32);
__init[1][17] = (965 as i32);
__init[1][18] = (961 as i32);
__init[1][19] = (959 as i32);
__init[1][20] = (954 as i32);
__init[1][21] = (950 as i32);
__init[1][22] = (949 as i32);
__init[1][23] = (945 as i32);
__init[1][24] = (941 as i32);
__init[1][25] = (939 as i32);
__init[1][26] = (933 as i32);
__init[1][27] = (932 as i32);
__init[1][28] = (928 as i32);
__init[1][29] = (923 as i32);
__init[1][30] = (922 as i32);
__init[1][31] = (918 as i32);
__init[1][32] = (916 as i32);
__init[2][0] = (985 as i32);
__init[2][1] = (983 as i32);
__init[2][2] = (982 as i32);
__init[2][3] = (982 as i32);
__init[2][4] = (981 as i32);
__init[2][5] = (981 as i32);
__init[2][6] = (980 as i32);
__init[2][7] = (977 as i32);
__init[2][8] = (977 as i32);
__init[2][9] = (977 as i32);
__init[2][10] = (976 as i32);
__init[2][11] = (975 as i32);
__init[2][12] = (975 as i32);
__init[2][13] = (974 as i32);
__init[2][14] = (972 as i32);
__init[2][15] = (967 as i32);
__init[2][16] = (964 as i32);
__init[2][17] = (958 as i32);
__init[2][18] = (954 as i32);
__init[2][19] = (951 as i32);
__init[2][20] = (947 as i32);
__init[2][21] = (942 as i32);
__init[2][22] = (940 as i32);
__init[2][23] = (936 as i32);
__init[2][24] = (932 as i32);
__init[2][25] = (929 as i32);
__init[2][26] = (923 as i32);
__init[2][27] = (921 as i32);
__init[2][28] = (918 as i32);
__init[2][29] = (913 as i32);
__init[2][30] = (911 as i32);
__init[2][31] = (906 as i32);
__init[2][32] = (904 as i32);
__init } };
    pub static mafr_framerate_map: [__anon_rec_af5425028a25; 5] = unsafe { { let mut __init: [__anon_rec_af5425028a25; 5] = core::mem::zeroed();
__init[0].framerate = (((120 as i32)) as u32);
__init[0].cfg_index = (0 as i32);
__init[1].framerate = (((60 as i32)) as u32);
__init[1].cfg_index = (1 as i32);
__init[2].framerate = (((101 as i32)) as u32);
__init[2].cfg_index = (2 as i32);
__init[3].framerate = (((102 as i32)) as u32);
__init[3].cfg_index = (3 as i32);
__init[4].framerate = (((1 as i32)) as u32);
__init[4].cfg_index = (4 as i32);
__init } };
    pub static debug_mafr_framerate_map: [__anon_rec_978d034099df; 3] = unsafe { { let mut __init: [__anon_rec_978d034099df; 3] = core::mem::zeroed();
__init[0].framerate = (((120 as i32)) as u32);
__init[0].cfg_index = (8 as i32);
__init[1].framerate = (((60 as i32)) as u32);
__init[1].cfg_index = (7 as i32);
__init[2].framerate = (((10 as i32)) as u32);
__init[2].cfg_index = (2 as i32);
__init } };
    pub static O3_dbv_set: [i32; 2114] = unsafe { { let mut __init: [i32; 2114] = core::mem::zeroed();
__init[0] = (820 as i32);
__init[1] = (820 as i32);
__init[2] = (820 as i32);
__init[3] = (820 as i32);
__init[4] = (820 as i32);
__init[5] = (820 as i32);
__init[6] = (820 as i32);
__init[7] = (820 as i32);
__init[8] = (820 as i32);
__init[9] = (820 as i32);
__init[10] = (820 as i32);
__init[11] = (820 as i32);
__init[12] = (820 as i32);
__init[13] = (820 as i32);
__init[14] = (820 as i32);
__init[15] = (820 as i32);
__init[16] = (820 as i32);
__init[17] = (820 as i32);
__init[18] = (820 as i32);
__init[19] = (820 as i32);
__init[20] = (820 as i32);
__init[21] = (820 as i32);
__init[22] = (820 as i32);
__init[23] = (820 as i32);
__init[24] = (820 as i32);
__init[25] = (820 as i32);
__init[26] = (820 as i32);
__init[27] = (820 as i32);
__init[28] = (820 as i32);
__init[29] = (820 as i32);
__init[30] = (820 as i32);
__init[31] = (820 as i32);
__init[32] = (820 as i32);
__init[33] = (820 as i32);
__init[34] = (820 as i32);
__init[35] = (820 as i32);
__init[36] = (820 as i32);
__init[37] = (820 as i32);
__init[38] = (820 as i32);
__init[39] = (820 as i32);
__init[40] = (820 as i32);
__init[41] = (820 as i32);
__init[42] = (820 as i32);
__init[43] = (820 as i32);
__init[44] = (820 as i32);
__init[45] = (820 as i32);
__init[46] = (820 as i32);
__init[47] = (820 as i32);
__init[48] = (820 as i32);
__init[49] = (825 as i32);
__init[50] = (825 as i32);
__init[51] = (825 as i32);
__init[52] = (825 as i32);
__init[53] = (825 as i32);
__init[54] = (825 as i32);
__init[55] = (825 as i32);
__init[56] = (825 as i32);
__init[57] = (825 as i32);
__init[58] = (825 as i32);
__init[59] = (825 as i32);
__init[60] = (825 as i32);
__init[61] = (825 as i32);
__init[62] = (825 as i32);
__init[63] = (825 as i32);
__init[64] = (825 as i32);
__init[65] = (825 as i32);
__init[66] = (825 as i32);
__init[67] = (825 as i32);
__init[68] = (825 as i32);
__init[69] = (825 as i32);
__init[70] = (825 as i32);
__init[71] = (825 as i32);
__init[72] = (825 as i32);
__init[73] = (825 as i32);
__init[74] = (825 as i32);
__init[75] = (825 as i32);
__init[76] = (825 as i32);
__init[77] = (825 as i32);
__init[78] = (825 as i32);
__init[79] = (825 as i32);
__init[80] = (825 as i32);
__init[81] = (825 as i32);
__init[82] = (825 as i32);
__init[83] = (825 as i32);
__init[84] = (825 as i32);
__init[85] = (825 as i32);
__init[86] = (825 as i32);
__init[87] = (825 as i32);
__init[88] = (825 as i32);
__init[89] = (825 as i32);
__init[90] = (825 as i32);
__init[91] = (825 as i32);
__init[92] = (825 as i32);
__init[93] = (825 as i32);
__init[94] = (825 as i32);
__init[95] = (825 as i32);
__init[96] = (825 as i32);
__init[97] = (825 as i32);
__init[98] = (830 as i32);
__init[99] = (830 as i32);
__init[100] = (830 as i32);
__init[101] = (830 as i32);
__init[102] = (830 as i32);
__init[103] = (830 as i32);
__init[104] = (830 as i32);
__init[105] = (830 as i32);
__init[106] = (830 as i32);
__init[107] = (830 as i32);
__init[108] = (830 as i32);
__init[109] = (830 as i32);
__init[110] = (830 as i32);
__init[111] = (830 as i32);
__init[112] = (830 as i32);
__init[113] = (830 as i32);
__init[114] = (830 as i32);
__init[115] = (830 as i32);
__init[116] = (830 as i32);
__init[117] = (830 as i32);
__init[118] = (830 as i32);
__init[119] = (830 as i32);
__init[120] = (830 as i32);
__init[121] = (830 as i32);
__init[122] = (830 as i32);
__init[123] = (830 as i32);
__init[124] = (830 as i32);
__init[125] = (830 as i32);
__init[126] = (830 as i32);
__init[127] = (830 as i32);
__init[128] = (830 as i32);
__init[129] = (830 as i32);
__init[130] = (830 as i32);
__init[131] = (830 as i32);
__init[132] = (830 as i32);
__init[133] = (830 as i32);
__init[134] = (830 as i32);
__init[135] = (830 as i32);
__init[136] = (830 as i32);
__init[137] = (830 as i32);
__init[138] = (830 as i32);
__init[139] = (830 as i32);
__init[140] = (830 as i32);
__init[141] = (830 as i32);
__init[142] = (830 as i32);
__init[143] = (830 as i32);
__init[144] = (830 as i32);
__init[145] = (830 as i32);
__init[146] = (835 as i32);
__init[147] = (835 as i32);
__init[148] = (835 as i32);
__init[149] = (835 as i32);
__init[150] = (835 as i32);
__init[151] = (835 as i32);
__init[152] = (835 as i32);
__init[153] = (835 as i32);
__init[154] = (835 as i32);
__init[155] = (835 as i32);
__init[156] = (835 as i32);
__init[157] = (835 as i32);
__init[158] = (835 as i32);
__init[159] = (835 as i32);
__init[160] = (835 as i32);
__init[161] = (835 as i32);
__init[162] = (835 as i32);
__init[163] = (835 as i32);
__init[164] = (835 as i32);
__init[165] = (835 as i32);
__init[166] = (835 as i32);
__init[167] = (835 as i32);
__init[168] = (835 as i32);
__init[169] = (835 as i32);
__init[170] = (835 as i32);
__init[171] = (835 as i32);
__init[172] = (835 as i32);
__init[173] = (835 as i32);
__init[174] = (835 as i32);
__init[175] = (835 as i32);
__init[176] = (835 as i32);
__init[177] = (835 as i32);
__init[178] = (835 as i32);
__init[179] = (835 as i32);
__init[180] = (835 as i32);
__init[181] = (835 as i32);
__init[182] = (835 as i32);
__init[183] = (835 as i32);
__init[184] = (835 as i32);
__init[185] = (835 as i32);
__init[186] = (835 as i32);
__init[187] = (835 as i32);
__init[188] = (835 as i32);
__init[189] = (835 as i32);
__init[190] = (835 as i32);
__init[191] = (835 as i32);
__init[192] = (835 as i32);
__init[193] = (835 as i32);
__init[194] = (835 as i32);
__init[195] = (840 as i32);
__init[196] = (840 as i32);
__init[197] = (840 as i32);
__init[198] = (840 as i32);
__init[199] = (840 as i32);
__init[200] = (840 as i32);
__init[201] = (840 as i32);
__init[202] = (840 as i32);
__init[203] = (840 as i32);
__init[204] = (840 as i32);
__init[205] = (840 as i32);
__init[206] = (840 as i32);
__init[207] = (840 as i32);
__init[208] = (840 as i32);
__init[209] = (840 as i32);
__init[210] = (840 as i32);
__init[211] = (840 as i32);
__init[212] = (840 as i32);
__init[213] = (840 as i32);
__init[214] = (840 as i32);
__init[215] = (840 as i32);
__init[216] = (840 as i32);
__init[217] = (840 as i32);
__init[218] = (840 as i32);
__init[219] = (840 as i32);
__init[220] = (840 as i32);
__init[221] = (840 as i32);
__init[222] = (840 as i32);
__init[223] = (840 as i32);
__init[224] = (840 as i32);
__init[225] = (840 as i32);
__init[226] = (840 as i32);
__init[227] = (840 as i32);
__init[228] = (840 as i32);
__init[229] = (840 as i32);
__init[230] = (840 as i32);
__init[231] = (840 as i32);
__init[232] = (840 as i32);
__init[233] = (840 as i32);
__init[234] = (840 as i32);
__init[235] = (840 as i32);
__init[236] = (840 as i32);
__init[237] = (840 as i32);
__init[238] = (840 as i32);
__init[239] = (840 as i32);
__init[240] = (840 as i32);
__init[241] = (840 as i32);
__init[242] = (840 as i32);
__init[243] = (840 as i32);
__init[244] = (845 as i32);
__init[245] = (845 as i32);
__init[246] = (845 as i32);
__init[247] = (845 as i32);
__init[248] = (845 as i32);
__init[249] = (845 as i32);
__init[250] = (845 as i32);
__init[251] = (845 as i32);
__init[252] = (845 as i32);
__init[253] = (845 as i32);
__init[254] = (845 as i32);
__init[255] = (845 as i32);
__init[256] = (845 as i32);
__init[257] = (845 as i32);
__init[258] = (845 as i32);
__init[259] = (845 as i32);
__init[260] = (845 as i32);
__init[261] = (845 as i32);
__init[262] = (845 as i32);
__init[263] = (845 as i32);
__init[264] = (845 as i32);
__init[265] = (845 as i32);
__init[266] = (845 as i32);
__init[267] = (845 as i32);
__init[268] = (845 as i32);
__init[269] = (845 as i32);
__init[270] = (845 as i32);
__init[271] = (845 as i32);
__init[272] = (845 as i32);
__init[273] = (845 as i32);
__init[274] = (845 as i32);
__init[275] = (845 as i32);
__init[276] = (845 as i32);
__init[277] = (845 as i32);
__init[278] = (845 as i32);
__init[279] = (845 as i32);
__init[280] = (845 as i32);
__init[281] = (845 as i32);
__init[282] = (845 as i32);
__init[283] = (845 as i32);
__init[284] = (845 as i32);
__init[285] = (845 as i32);
__init[286] = (845 as i32);
__init[287] = (845 as i32);
__init[288] = (845 as i32);
__init[289] = (845 as i32);
__init[290] = (845 as i32);
__init[291] = (845 as i32);
__init[292] = (845 as i32);
__init[293] = (850 as i32);
__init[294] = (850 as i32);
__init[295] = (850 as i32);
__init[296] = (850 as i32);
__init[297] = (850 as i32);
__init[298] = (850 as i32);
__init[299] = (850 as i32);
__init[300] = (850 as i32);
__init[301] = (850 as i32);
__init[302] = (850 as i32);
__init[303] = (850 as i32);
__init[304] = (850 as i32);
__init[305] = (850 as i32);
__init[306] = (850 as i32);
__init[307] = (850 as i32);
__init[308] = (850 as i32);
__init[309] = (850 as i32);
__init[310] = (850 as i32);
__init[311] = (850 as i32);
__init[312] = (850 as i32);
__init[313] = (850 as i32);
__init[314] = (850 as i32);
__init[315] = (850 as i32);
__init[316] = (850 as i32);
__init[317] = (850 as i32);
__init[318] = (850 as i32);
__init[319] = (850 as i32);
__init[320] = (850 as i32);
__init[321] = (850 as i32);
__init[322] = (850 as i32);
__init[323] = (850 as i32);
__init[324] = (850 as i32);
__init[325] = (850 as i32);
__init[326] = (850 as i32);
__init[327] = (850 as i32);
__init[328] = (850 as i32);
__init[329] = (850 as i32);
__init[330] = (850 as i32);
__init[331] = (850 as i32);
__init[332] = (850 as i32);
__init[333] = (850 as i32);
__init[334] = (850 as i32);
__init[335] = (850 as i32);
__init[336] = (850 as i32);
__init[337] = (850 as i32);
__init[338] = (850 as i32);
__init[339] = (850 as i32);
__init[340] = (850 as i32);
__init[341] = (850 as i32);
__init[342] = (855 as i32);
__init[343] = (855 as i32);
__init[344] = (855 as i32);
__init[345] = (855 as i32);
__init[346] = (855 as i32);
__init[347] = (855 as i32);
__init[348] = (855 as i32);
__init[349] = (855 as i32);
__init[350] = (855 as i32);
__init[351] = (855 as i32);
__init[352] = (855 as i32);
__init[353] = (855 as i32);
__init[354] = (855 as i32);
__init[355] = (855 as i32);
__init[356] = (855 as i32);
__init[357] = (855 as i32);
__init[358] = (855 as i32);
__init[359] = (855 as i32);
__init[360] = (855 as i32);
__init[361] = (855 as i32);
__init[362] = (855 as i32);
__init[363] = (855 as i32);
__init[364] = (855 as i32);
__init[365] = (855 as i32);
__init[366] = (855 as i32);
__init[367] = (855 as i32);
__init[368] = (855 as i32);
__init[369] = (855 as i32);
__init[370] = (855 as i32);
__init[371] = (855 as i32);
__init[372] = (855 as i32);
__init[373] = (855 as i32);
__init[374] = (855 as i32);
__init[375] = (855 as i32);
__init[376] = (855 as i32);
__init[377] = (855 as i32);
__init[378] = (855 as i32);
__init[379] = (855 as i32);
__init[380] = (855 as i32);
__init[381] = (855 as i32);
__init[382] = (855 as i32);
__init[383] = (855 as i32);
__init[384] = (855 as i32);
__init[385] = (855 as i32);
__init[386] = (855 as i32);
__init[387] = (855 as i32);
__init[388] = (855 as i32);
__init[389] = (855 as i32);
__init[390] = (860 as i32);
__init[391] = (860 as i32);
__init[392] = (860 as i32);
__init[393] = (860 as i32);
__init[394] = (860 as i32);
__init[395] = (860 as i32);
__init[396] = (860 as i32);
__init[397] = (860 as i32);
__init[398] = (860 as i32);
__init[399] = (860 as i32);
__init[400] = (860 as i32);
__init[401] = (860 as i32);
__init[402] = (860 as i32);
__init[403] = (860 as i32);
__init[404] = (860 as i32);
__init[405] = (860 as i32);
__init[406] = (860 as i32);
__init[407] = (860 as i32);
__init[408] = (860 as i32);
__init[409] = (860 as i32);
__init[410] = (860 as i32);
__init[411] = (860 as i32);
__init[412] = (860 as i32);
__init[413] = (860 as i32);
__init[414] = (860 as i32);
__init[415] = (860 as i32);
__init[416] = (860 as i32);
__init[417] = (860 as i32);
__init[418] = (860 as i32);
__init[419] = (860 as i32);
__init[420] = (860 as i32);
__init[421] = (860 as i32);
__init[422] = (860 as i32);
__init[423] = (860 as i32);
__init[424] = (860 as i32);
__init[425] = (860 as i32);
__init[426] = (860 as i32);
__init[427] = (860 as i32);
__init[428] = (860 as i32);
__init[429] = (860 as i32);
__init[430] = (860 as i32);
__init[431] = (860 as i32);
__init[432] = (860 as i32);
__init[433] = (860 as i32);
__init[434] = (860 as i32);
__init[435] = (860 as i32);
__init[436] = (860 as i32);
__init[437] = (860 as i32);
__init[438] = (860 as i32);
__init[439] = (865 as i32);
__init[440] = (865 as i32);
__init[441] = (865 as i32);
__init[442] = (865 as i32);
__init[443] = (865 as i32);
__init[444] = (865 as i32);
__init[445] = (865 as i32);
__init[446] = (865 as i32);
__init[447] = (865 as i32);
__init[448] = (865 as i32);
__init[449] = (865 as i32);
__init[450] = (865 as i32);
__init[451] = (865 as i32);
__init[452] = (865 as i32);
__init[453] = (865 as i32);
__init[454] = (865 as i32);
__init[455] = (865 as i32);
__init[456] = (865 as i32);
__init[457] = (865 as i32);
__init[458] = (865 as i32);
__init[459] = (865 as i32);
__init[460] = (865 as i32);
__init[461] = (865 as i32);
__init[462] = (865 as i32);
__init[463] = (865 as i32);
__init[464] = (865 as i32);
__init[465] = (865 as i32);
__init[466] = (865 as i32);
__init[467] = (865 as i32);
__init[468] = (865 as i32);
__init[469] = (865 as i32);
__init[470] = (865 as i32);
__init[471] = (865 as i32);
__init[472] = (865 as i32);
__init[473] = (865 as i32);
__init[474] = (865 as i32);
__init[475] = (865 as i32);
__init[476] = (865 as i32);
__init[477] = (865 as i32);
__init[478] = (865 as i32);
__init[479] = (865 as i32);
__init[480] = (865 as i32);
__init[481] = (865 as i32);
__init[482] = (865 as i32);
__init[483] = (865 as i32);
__init[484] = (865 as i32);
__init[485] = (865 as i32);
__init[486] = (865 as i32);
__init[487] = (865 as i32);
__init[488] = (870 as i32);
__init[489] = (870 as i32);
__init[490] = (870 as i32);
__init[491] = (870 as i32);
__init[492] = (870 as i32);
__init[493] = (870 as i32);
__init[494] = (870 as i32);
__init[495] = (870 as i32);
__init[496] = (870 as i32);
__init[497] = (870 as i32);
__init[498] = (870 as i32);
__init[499] = (870 as i32);
__init[500] = (870 as i32);
__init[501] = (870 as i32);
__init[502] = (870 as i32);
__init[503] = (870 as i32);
__init[504] = (870 as i32);
__init[505] = (870 as i32);
__init[506] = (870 as i32);
__init[507] = (870 as i32);
__init[508] = (870 as i32);
__init[509] = (870 as i32);
__init[510] = (870 as i32);
__init[511] = (870 as i32);
__init[512] = (870 as i32);
__init[513] = (870 as i32);
__init[514] = (870 as i32);
__init[515] = (870 as i32);
__init[516] = (870 as i32);
__init[517] = (870 as i32);
__init[518] = (870 as i32);
__init[519] = (870 as i32);
__init[520] = (870 as i32);
__init[521] = (870 as i32);
__init[522] = (870 as i32);
__init[523] = (870 as i32);
__init[524] = (870 as i32);
__init[525] = (870 as i32);
__init[526] = (870 as i32);
__init[527] = (870 as i32);
__init[528] = (870 as i32);
__init[529] = (870 as i32);
__init[530] = (870 as i32);
__init[531] = (870 as i32);
__init[532] = (870 as i32);
__init[533] = (870 as i32);
__init[534] = (870 as i32);
__init[535] = (870 as i32);
__init[536] = (870 as i32);
__init[537] = (875 as i32);
__init[538] = (875 as i32);
__init[539] = (875 as i32);
__init[540] = (875 as i32);
__init[541] = (875 as i32);
__init[542] = (875 as i32);
__init[543] = (875 as i32);
__init[544] = (875 as i32);
__init[545] = (875 as i32);
__init[546] = (875 as i32);
__init[547] = (875 as i32);
__init[548] = (875 as i32);
__init[549] = (875 as i32);
__init[550] = (875 as i32);
__init[551] = (875 as i32);
__init[552] = (875 as i32);
__init[553] = (875 as i32);
__init[554] = (875 as i32);
__init[555] = (875 as i32);
__init[556] = (875 as i32);
__init[557] = (875 as i32);
__init[558] = (875 as i32);
__init[559] = (875 as i32);
__init[560] = (875 as i32);
__init[561] = (875 as i32);
__init[562] = (875 as i32);
__init[563] = (875 as i32);
__init[564] = (875 as i32);
__init[565] = (875 as i32);
__init[566] = (875 as i32);
__init[567] = (875 as i32);
__init[568] = (875 as i32);
__init[569] = (875 as i32);
__init[570] = (875 as i32);
__init[571] = (875 as i32);
__init[572] = (875 as i32);
__init[573] = (875 as i32);
__init[574] = (875 as i32);
__init[575] = (875 as i32);
__init[576] = (875 as i32);
__init[577] = (875 as i32);
__init[578] = (875 as i32);
__init[579] = (875 as i32);
__init[580] = (875 as i32);
__init[581] = (875 as i32);
__init[582] = (875 as i32);
__init[583] = (875 as i32);
__init[584] = (875 as i32);
__init[585] = (875 as i32);
__init[586] = (880 as i32);
__init[587] = (880 as i32);
__init[588] = (880 as i32);
__init[589] = (880 as i32);
__init[590] = (880 as i32);
__init[591] = (880 as i32);
__init[592] = (880 as i32);
__init[593] = (880 as i32);
__init[594] = (880 as i32);
__init[595] = (880 as i32);
__init[596] = (880 as i32);
__init[597] = (880 as i32);
__init[598] = (880 as i32);
__init[599] = (880 as i32);
__init[600] = (880 as i32);
__init[601] = (880 as i32);
__init[602] = (880 as i32);
__init[603] = (880 as i32);
__init[604] = (880 as i32);
__init[605] = (880 as i32);
__init[606] = (880 as i32);
__init[607] = (880 as i32);
__init[608] = (880 as i32);
__init[609] = (880 as i32);
__init[610] = (880 as i32);
__init[611] = (880 as i32);
__init[612] = (880 as i32);
__init[613] = (880 as i32);
__init[614] = (880 as i32);
__init[615] = (880 as i32);
__init[616] = (880 as i32);
__init[617] = (880 as i32);
__init[618] = (880 as i32);
__init[619] = (880 as i32);
__init[620] = (880 as i32);
__init[621] = (880 as i32);
__init[622] = (880 as i32);
__init[623] = (880 as i32);
__init[624] = (880 as i32);
__init[625] = (880 as i32);
__init[626] = (880 as i32);
__init[627] = (880 as i32);
__init[628] = (880 as i32);
__init[629] = (880 as i32);
__init[630] = (880 as i32);
__init[631] = (880 as i32);
__init[632] = (880 as i32);
__init[633] = (880 as i32);
__init[634] = (885 as i32);
__init[635] = (885 as i32);
__init[636] = (885 as i32);
__init[637] = (885 as i32);
__init[638] = (885 as i32);
__init[639] = (885 as i32);
__init[640] = (885 as i32);
__init[641] = (885 as i32);
__init[642] = (885 as i32);
__init[643] = (885 as i32);
__init[644] = (885 as i32);
__init[645] = (885 as i32);
__init[646] = (885 as i32);
__init[647] = (885 as i32);
__init[648] = (885 as i32);
__init[649] = (885 as i32);
__init[650] = (885 as i32);
__init[651] = (885 as i32);
__init[652] = (885 as i32);
__init[653] = (885 as i32);
__init[654] = (885 as i32);
__init[655] = (885 as i32);
__init[656] = (885 as i32);
__init[657] = (885 as i32);
__init[658] = (885 as i32);
__init[659] = (885 as i32);
__init[660] = (885 as i32);
__init[661] = (885 as i32);
__init[662] = (885 as i32);
__init[663] = (885 as i32);
__init[664] = (885 as i32);
__init[665] = (885 as i32);
__init[666] = (885 as i32);
__init[667] = (885 as i32);
__init[668] = (885 as i32);
__init[669] = (885 as i32);
__init[670] = (885 as i32);
__init[671] = (885 as i32);
__init[672] = (885 as i32);
__init[673] = (885 as i32);
__init[674] = (885 as i32);
__init[675] = (885 as i32);
__init[676] = (885 as i32);
__init[677] = (885 as i32);
__init[678] = (885 as i32);
__init[679] = (885 as i32);
__init[680] = (885 as i32);
__init[681] = (885 as i32);
__init[682] = (885 as i32);
__init[683] = (890 as i32);
__init[684] = (890 as i32);
__init[685] = (890 as i32);
__init[686] = (890 as i32);
__init[687] = (890 as i32);
__init[688] = (890 as i32);
__init[689] = (890 as i32);
__init[690] = (890 as i32);
__init[691] = (890 as i32);
__init[692] = (890 as i32);
__init[693] = (890 as i32);
__init[694] = (890 as i32);
__init[695] = (890 as i32);
__init[696] = (890 as i32);
__init[697] = (890 as i32);
__init[698] = (890 as i32);
__init[699] = (890 as i32);
__init[700] = (890 as i32);
__init[701] = (890 as i32);
__init[702] = (890 as i32);
__init[703] = (890 as i32);
__init[704] = (890 as i32);
__init[705] = (890 as i32);
__init[706] = (890 as i32);
__init[707] = (890 as i32);
__init[708] = (890 as i32);
__init[709] = (890 as i32);
__init[710] = (890 as i32);
__init[711] = (890 as i32);
__init[712] = (890 as i32);
__init[713] = (890 as i32);
__init[714] = (890 as i32);
__init[715] = (890 as i32);
__init[716] = (890 as i32);
__init[717] = (890 as i32);
__init[718] = (890 as i32);
__init[719] = (890 as i32);
__init[720] = (890 as i32);
__init[721] = (890 as i32);
__init[722] = (890 as i32);
__init[723] = (890 as i32);
__init[724] = (890 as i32);
__init[725] = (890 as i32);
__init[726] = (890 as i32);
__init[727] = (890 as i32);
__init[728] = (890 as i32);
__init[729] = (890 as i32);
__init[730] = (890 as i32);
__init[731] = (890 as i32);
__init[732] = (895 as i32);
__init[733] = (895 as i32);
__init[734] = (895 as i32);
__init[735] = (895 as i32);
__init[736] = (895 as i32);
__init[737] = (895 as i32);
__init[738] = (895 as i32);
__init[739] = (895 as i32);
__init[740] = (895 as i32);
__init[741] = (895 as i32);
__init[742] = (895 as i32);
__init[743] = (895 as i32);
__init[744] = (895 as i32);
__init[745] = (895 as i32);
__init[746] = (895 as i32);
__init[747] = (895 as i32);
__init[748] = (895 as i32);
__init[749] = (895 as i32);
__init[750] = (895 as i32);
__init[751] = (895 as i32);
__init[752] = (895 as i32);
__init[753] = (895 as i32);
__init[754] = (895 as i32);
__init[755] = (895 as i32);
__init[756] = (895 as i32);
__init[757] = (895 as i32);
__init[758] = (895 as i32);
__init[759] = (895 as i32);
__init[760] = (895 as i32);
__init[761] = (895 as i32);
__init[762] = (895 as i32);
__init[763] = (895 as i32);
__init[764] = (895 as i32);
__init[765] = (895 as i32);
__init[766] = (895 as i32);
__init[767] = (895 as i32);
__init[768] = (895 as i32);
__init[769] = (895 as i32);
__init[770] = (895 as i32);
__init[771] = (895 as i32);
__init[772] = (895 as i32);
__init[773] = (895 as i32);
__init[774] = (895 as i32);
__init[775] = (895 as i32);
__init[776] = (895 as i32);
__init[777] = (895 as i32);
__init[778] = (895 as i32);
__init[779] = (895 as i32);
__init[780] = (895 as i32);
__init[781] = (900 as i32);
__init[782] = (900 as i32);
__init[783] = (900 as i32);
__init[784] = (900 as i32);
__init[785] = (900 as i32);
__init[786] = (900 as i32);
__init[787] = (900 as i32);
__init[788] = (900 as i32);
__init[789] = (900 as i32);
__init[790] = (900 as i32);
__init[791] = (900 as i32);
__init[792] = (900 as i32);
__init[793] = (900 as i32);
__init[794] = (900 as i32);
__init[795] = (900 as i32);
__init[796] = (900 as i32);
__init[797] = (900 as i32);
__init[798] = (900 as i32);
__init[799] = (900 as i32);
__init[800] = (900 as i32);
__init[801] = (900 as i32);
__init[802] = (900 as i32);
__init[803] = (900 as i32);
__init[804] = (900 as i32);
__init[805] = (900 as i32);
__init[806] = (900 as i32);
__init[807] = (900 as i32);
__init[808] = (900 as i32);
__init[809] = (900 as i32);
__init[810] = (900 as i32);
__init[811] = (900 as i32);
__init[812] = (900 as i32);
__init[813] = (900 as i32);
__init[814] = (900 as i32);
__init[815] = (900 as i32);
__init[816] = (900 as i32);
__init[817] = (900 as i32);
__init[818] = (900 as i32);
__init[819] = (900 as i32);
__init[820] = (900 as i32);
__init[821] = (900 as i32);
__init[822] = (900 as i32);
__init[823] = (900 as i32);
__init[824] = (900 as i32);
__init[825] = (900 as i32);
__init[826] = (900 as i32);
__init[827] = (900 as i32);
__init[828] = (900 as i32);
__init[829] = (900 as i32);
__init[830] = (905 as i32);
__init[831] = (905 as i32);
__init[832] = (905 as i32);
__init[833] = (905 as i32);
__init[834] = (905 as i32);
__init[835] = (905 as i32);
__init[836] = (905 as i32);
__init[837] = (905 as i32);
__init[838] = (905 as i32);
__init[839] = (905 as i32);
__init[840] = (905 as i32);
__init[841] = (905 as i32);
__init[842] = (905 as i32);
__init[843] = (905 as i32);
__init[844] = (905 as i32);
__init[845] = (905 as i32);
__init[846] = (905 as i32);
__init[847] = (905 as i32);
__init[848] = (905 as i32);
__init[849] = (905 as i32);
__init[850] = (905 as i32);
__init[851] = (905 as i32);
__init[852] = (905 as i32);
__init[853] = (905 as i32);
__init[854] = (905 as i32);
__init[855] = (905 as i32);
__init[856] = (905 as i32);
__init[857] = (905 as i32);
__init[858] = (905 as i32);
__init[859] = (905 as i32);
__init[860] = (905 as i32);
__init[861] = (905 as i32);
__init[862] = (905 as i32);
__init[863] = (905 as i32);
__init[864] = (905 as i32);
__init[865] = (905 as i32);
__init[866] = (905 as i32);
__init[867] = (905 as i32);
__init[868] = (905 as i32);
__init[869] = (905 as i32);
__init[870] = (905 as i32);
__init[871] = (905 as i32);
__init[872] = (905 as i32);
__init[873] = (905 as i32);
__init[874] = (905 as i32);
__init[875] = (905 as i32);
__init[876] = (905 as i32);
__init[877] = (905 as i32);
__init[878] = (910 as i32);
__init[879] = (910 as i32);
__init[880] = (910 as i32);
__init[881] = (910 as i32);
__init[882] = (910 as i32);
__init[883] = (910 as i32);
__init[884] = (910 as i32);
__init[885] = (910 as i32);
__init[886] = (910 as i32);
__init[887] = (910 as i32);
__init[888] = (910 as i32);
__init[889] = (910 as i32);
__init[890] = (910 as i32);
__init[891] = (910 as i32);
__init[892] = (910 as i32);
__init[893] = (910 as i32);
__init[894] = (910 as i32);
__init[895] = (910 as i32);
__init[896] = (910 as i32);
__init[897] = (910 as i32);
__init[898] = (910 as i32);
__init[899] = (910 as i32);
__init[900] = (910 as i32);
__init[901] = (910 as i32);
__init[902] = (910 as i32);
__init[903] = (910 as i32);
__init[904] = (910 as i32);
__init[905] = (910 as i32);
__init[906] = (910 as i32);
__init[907] = (910 as i32);
__init[908] = (910 as i32);
__init[909] = (910 as i32);
__init[910] = (910 as i32);
__init[911] = (910 as i32);
__init[912] = (910 as i32);
__init[913] = (910 as i32);
__init[914] = (910 as i32);
__init[915] = (910 as i32);
__init[916] = (910 as i32);
__init[917] = (910 as i32);
__init[918] = (910 as i32);
__init[919] = (910 as i32);
__init[920] = (910 as i32);
__init[921] = (910 as i32);
__init[922] = (910 as i32);
__init[923] = (910 as i32);
__init[924] = (910 as i32);
__init[925] = (910 as i32);
__init[926] = (910 as i32);
__init[927] = (915 as i32);
__init[928] = (915 as i32);
__init[929] = (915 as i32);
__init[930] = (915 as i32);
__init[931] = (915 as i32);
__init[932] = (915 as i32);
__init[933] = (915 as i32);
__init[934] = (915 as i32);
__init[935] = (915 as i32);
__init[936] = (915 as i32);
__init[937] = (915 as i32);
__init[938] = (915 as i32);
__init[939] = (915 as i32);
__init[940] = (915 as i32);
__init[941] = (915 as i32);
__init[942] = (915 as i32);
__init[943] = (915 as i32);
__init[944] = (915 as i32);
__init[945] = (915 as i32);
__init[946] = (915 as i32);
__init[947] = (915 as i32);
__init[948] = (915 as i32);
__init[949] = (915 as i32);
__init[950] = (915 as i32);
__init[951] = (915 as i32);
__init[952] = (915 as i32);
__init[953] = (915 as i32);
__init[954] = (915 as i32);
__init[955] = (915 as i32);
__init[956] = (915 as i32);
__init[957] = (915 as i32);
__init[958] = (915 as i32);
__init[959] = (915 as i32);
__init[960] = (915 as i32);
__init[961] = (915 as i32);
__init[962] = (915 as i32);
__init[963] = (915 as i32);
__init[964] = (915 as i32);
__init[965] = (915 as i32);
__init[966] = (915 as i32);
__init[967] = (915 as i32);
__init[968] = (915 as i32);
__init[969] = (915 as i32);
__init[970] = (915 as i32);
__init[971] = (915 as i32);
__init[972] = (915 as i32);
__init[973] = (915 as i32);
__init[974] = (915 as i32);
__init[975] = (915 as i32);
__init[976] = (920 as i32);
__init[977] = (920 as i32);
__init[978] = (920 as i32);
__init[979] = (920 as i32);
__init[980] = (920 as i32);
__init[981] = (920 as i32);
__init[982] = (920 as i32);
__init[983] = (920 as i32);
__init[984] = (920 as i32);
__init[985] = (920 as i32);
__init[986] = (920 as i32);
__init[987] = (920 as i32);
__init[988] = (920 as i32);
__init[989] = (920 as i32);
__init[990] = (920 as i32);
__init[991] = (920 as i32);
__init[992] = (920 as i32);
__init[993] = (920 as i32);
__init[994] = (920 as i32);
__init[995] = (920 as i32);
__init[996] = (920 as i32);
__init[997] = (920 as i32);
__init[998] = (920 as i32);
__init[999] = (920 as i32);
__init[1000] = (920 as i32);
__init[1001] = (920 as i32);
__init[1002] = (920 as i32);
__init[1003] = (920 as i32);
__init[1004] = (920 as i32);
__init[1005] = (920 as i32);
__init[1006] = (920 as i32);
__init[1007] = (920 as i32);
__init[1008] = (920 as i32);
__init[1009] = (920 as i32);
__init[1010] = (920 as i32);
__init[1011] = (920 as i32);
__init[1012] = (920 as i32);
__init[1013] = (920 as i32);
__init[1014] = (920 as i32);
__init[1015] = (920 as i32);
__init[1016] = (920 as i32);
__init[1017] = (920 as i32);
__init[1018] = (920 as i32);
__init[1019] = (920 as i32);
__init[1020] = (920 as i32);
__init[1021] = (920 as i32);
__init[1022] = (920 as i32);
__init[1023] = (920 as i32);
__init[1024] = (920 as i32);
__init[1025] = (925 as i32);
__init[1026] = (925 as i32);
__init[1027] = (925 as i32);
__init[1028] = (925 as i32);
__init[1029] = (925 as i32);
__init[1030] = (925 as i32);
__init[1031] = (925 as i32);
__init[1032] = (925 as i32);
__init[1033] = (925 as i32);
__init[1034] = (925 as i32);
__init[1035] = (925 as i32);
__init[1036] = (925 as i32);
__init[1037] = (925 as i32);
__init[1038] = (925 as i32);
__init[1039] = (925 as i32);
__init[1040] = (925 as i32);
__init[1041] = (925 as i32);
__init[1042] = (925 as i32);
__init[1043] = (925 as i32);
__init[1044] = (925 as i32);
__init[1045] = (925 as i32);
__init[1046] = (925 as i32);
__init[1047] = (925 as i32);
__init[1048] = (925 as i32);
__init[1049] = (925 as i32);
__init[1050] = (925 as i32);
__init[1051] = (925 as i32);
__init[1052] = (925 as i32);
__init[1053] = (925 as i32);
__init[1054] = (925 as i32);
__init[1055] = (925 as i32);
__init[1056] = (925 as i32);
__init[1057] = (925 as i32);
__init[1058] = (925 as i32);
__init[1059] = (925 as i32);
__init[1060] = (925 as i32);
__init[1061] = (925 as i32);
__init[1062] = (925 as i32);
__init[1063] = (925 as i32);
__init[1064] = (925 as i32);
__init[1065] = (925 as i32);
__init[1066] = (925 as i32);
__init[1067] = (925 as i32);
__init[1068] = (925 as i32);
__init[1069] = (925 as i32);
__init[1070] = (925 as i32);
__init[1071] = (925 as i32);
__init[1072] = (925 as i32);
__init[1073] = (925 as i32);
__init[1074] = (930 as i32);
__init[1075] = (930 as i32);
__init[1076] = (930 as i32);
__init[1077] = (930 as i32);
__init[1078] = (930 as i32);
__init[1079] = (930 as i32);
__init[1080] = (930 as i32);
__init[1081] = (930 as i32);
__init[1082] = (930 as i32);
__init[1083] = (930 as i32);
__init[1084] = (930 as i32);
__init[1085] = (930 as i32);
__init[1086] = (930 as i32);
__init[1087] = (930 as i32);
__init[1088] = (930 as i32);
__init[1089] = (930 as i32);
__init[1090] = (930 as i32);
__init[1091] = (930 as i32);
__init[1092] = (930 as i32);
__init[1093] = (930 as i32);
__init[1094] = (930 as i32);
__init[1095] = (930 as i32);
__init[1096] = (930 as i32);
__init[1097] = (930 as i32);
__init[1098] = (930 as i32);
__init[1099] = (930 as i32);
__init[1100] = (930 as i32);
__init[1101] = (930 as i32);
__init[1102] = (930 as i32);
__init[1103] = (930 as i32);
__init[1104] = (930 as i32);
__init[1105] = (930 as i32);
__init[1106] = (930 as i32);
__init[1107] = (930 as i32);
__init[1108] = (930 as i32);
__init[1109] = (930 as i32);
__init[1110] = (930 as i32);
__init[1111] = (930 as i32);
__init[1112] = (930 as i32);
__init[1113] = (930 as i32);
__init[1114] = (930 as i32);
__init[1115] = (930 as i32);
__init[1116] = (930 as i32);
__init[1117] = (930 as i32);
__init[1118] = (930 as i32);
__init[1119] = (930 as i32);
__init[1120] = (930 as i32);
__init[1121] = (930 as i32);
__init[1122] = (935 as i32);
__init[1123] = (935 as i32);
__init[1124] = (935 as i32);
__init[1125] = (935 as i32);
__init[1126] = (935 as i32);
__init[1127] = (935 as i32);
__init[1128] = (935 as i32);
__init[1129] = (935 as i32);
__init[1130] = (935 as i32);
__init[1131] = (935 as i32);
__init[1132] = (935 as i32);
__init[1133] = (935 as i32);
__init[1134] = (935 as i32);
__init[1135] = (935 as i32);
__init[1136] = (935 as i32);
__init[1137] = (935 as i32);
__init[1138] = (935 as i32);
__init[1139] = (935 as i32);
__init[1140] = (935 as i32);
__init[1141] = (935 as i32);
__init[1142] = (935 as i32);
__init[1143] = (935 as i32);
__init[1144] = (935 as i32);
__init[1145] = (935 as i32);
__init[1146] = (935 as i32);
__init[1147] = (935 as i32);
__init[1148] = (935 as i32);
__init[1149] = (935 as i32);
__init[1150] = (935 as i32);
__init[1151] = (935 as i32);
__init[1152] = (935 as i32);
__init[1153] = (935 as i32);
__init[1154] = (935 as i32);
__init[1155] = (935 as i32);
__init[1156] = (935 as i32);
__init[1157] = (935 as i32);
__init[1158] = (935 as i32);
__init[1159] = (935 as i32);
__init[1160] = (935 as i32);
__init[1161] = (935 as i32);
__init[1162] = (935 as i32);
__init[1163] = (935 as i32);
__init[1164] = (935 as i32);
__init[1165] = (935 as i32);
__init[1166] = (935 as i32);
__init[1167] = (935 as i32);
__init[1168] = (935 as i32);
__init[1169] = (935 as i32);
__init[1170] = (935 as i32);
__init[1171] = (940 as i32);
__init[1172] = (940 as i32);
__init[1173] = (940 as i32);
__init[1174] = (940 as i32);
__init[1175] = (940 as i32);
__init[1176] = (940 as i32);
__init[1177] = (940 as i32);
__init[1178] = (940 as i32);
__init[1179] = (940 as i32);
__init[1180] = (940 as i32);
__init[1181] = (940 as i32);
__init[1182] = (940 as i32);
__init[1183] = (940 as i32);
__init[1184] = (940 as i32);
__init[1185] = (940 as i32);
__init[1186] = (940 as i32);
__init[1187] = (940 as i32);
__init[1188] = (940 as i32);
__init[1189] = (940 as i32);
__init[1190] = (940 as i32);
__init[1191] = (940 as i32);
__init[1192] = (940 as i32);
__init[1193] = (940 as i32);
__init[1194] = (940 as i32);
__init[1195] = (940 as i32);
__init[1196] = (940 as i32);
__init[1197] = (940 as i32);
__init[1198] = (940 as i32);
__init[1199] = (940 as i32);
__init[1200] = (940 as i32);
__init[1201] = (940 as i32);
__init[1202] = (940 as i32);
__init[1203] = (940 as i32);
__init[1204] = (940 as i32);
__init[1205] = (940 as i32);
__init[1206] = (940 as i32);
__init[1207] = (940 as i32);
__init[1208] = (940 as i32);
__init[1209] = (940 as i32);
__init[1210] = (940 as i32);
__init[1211] = (940 as i32);
__init[1212] = (940 as i32);
__init[1213] = (940 as i32);
__init[1214] = (940 as i32);
__init[1215] = (940 as i32);
__init[1216] = (940 as i32);
__init[1217] = (940 as i32);
__init[1218] = (940 as i32);
__init[1219] = (940 as i32);
__init[1220] = (945 as i32);
__init[1221] = (945 as i32);
__init[1222] = (945 as i32);
__init[1223] = (945 as i32);
__init[1224] = (945 as i32);
__init[1225] = (945 as i32);
__init[1226] = (945 as i32);
__init[1227] = (945 as i32);
__init[1228] = (945 as i32);
__init[1229] = (945 as i32);
__init[1230] = (945 as i32);
__init[1231] = (945 as i32);
__init[1232] = (945 as i32);
__init[1233] = (945 as i32);
__init[1234] = (945 as i32);
__init[1235] = (945 as i32);
__init[1236] = (945 as i32);
__init[1237] = (945 as i32);
__init[1238] = (945 as i32);
__init[1239] = (945 as i32);
__init[1240] = (945 as i32);
__init[1241] = (945 as i32);
__init[1242] = (945 as i32);
__init[1243] = (945 as i32);
__init[1244] = (945 as i32);
__init[1245] = (945 as i32);
__init[1246] = (945 as i32);
__init[1247] = (945 as i32);
__init[1248] = (945 as i32);
__init[1249] = (945 as i32);
__init[1250] = (945 as i32);
__init[1251] = (945 as i32);
__init[1252] = (945 as i32);
__init[1253] = (945 as i32);
__init[1254] = (945 as i32);
__init[1255] = (945 as i32);
__init[1256] = (945 as i32);
__init[1257] = (945 as i32);
__init[1258] = (945 as i32);
__init[1259] = (945 as i32);
__init[1260] = (945 as i32);
__init[1261] = (945 as i32);
__init[1262] = (945 as i32);
__init[1263] = (945 as i32);
__init[1264] = (945 as i32);
__init[1265] = (945 as i32);
__init[1266] = (945 as i32);
__init[1267] = (945 as i32);
__init[1268] = (945 as i32);
__init[1269] = (950 as i32);
__init[1270] = (950 as i32);
__init[1271] = (950 as i32);
__init[1272] = (950 as i32);
__init[1273] = (950 as i32);
__init[1274] = (950 as i32);
__init[1275] = (950 as i32);
__init[1276] = (950 as i32);
__init[1277] = (950 as i32);
__init[1278] = (950 as i32);
__init[1279] = (950 as i32);
__init[1280] = (950 as i32);
__init[1281] = (950 as i32);
__init[1282] = (950 as i32);
__init[1283] = (950 as i32);
__init[1284] = (950 as i32);
__init[1285] = (950 as i32);
__init[1286] = (950 as i32);
__init[1287] = (950 as i32);
__init[1288] = (950 as i32);
__init[1289] = (950 as i32);
__init[1290] = (950 as i32);
__init[1291] = (950 as i32);
__init[1292] = (950 as i32);
__init[1293] = (950 as i32);
__init[1294] = (950 as i32);
__init[1295] = (950 as i32);
__init[1296] = (950 as i32);
__init[1297] = (950 as i32);
__init[1298] = (950 as i32);
__init[1299] = (950 as i32);
__init[1300] = (950 as i32);
__init[1301] = (950 as i32);
__init[1302] = (950 as i32);
__init[1303] = (950 as i32);
__init[1304] = (950 as i32);
__init[1305] = (950 as i32);
__init[1306] = (950 as i32);
__init[1307] = (950 as i32);
__init[1308] = (950 as i32);
__init[1309] = (950 as i32);
__init[1310] = (950 as i32);
__init[1311] = (950 as i32);
__init[1312] = (950 as i32);
__init[1313] = (950 as i32);
__init[1314] = (950 as i32);
__init[1315] = (950 as i32);
__init[1316] = (950 as i32);
__init[1317] = (950 as i32);
__init[1318] = (955 as i32);
__init[1319] = (955 as i32);
__init[1320] = (955 as i32);
__init[1321] = (955 as i32);
__init[1322] = (955 as i32);
__init[1323] = (955 as i32);
__init[1324] = (955 as i32);
__init[1325] = (955 as i32);
__init[1326] = (955 as i32);
__init[1327] = (955 as i32);
__init[1328] = (955 as i32);
__init[1329] = (955 as i32);
__init[1330] = (955 as i32);
__init[1331] = (955 as i32);
__init[1332] = (955 as i32);
__init[1333] = (955 as i32);
__init[1334] = (955 as i32);
__init[1335] = (955 as i32);
__init[1336] = (955 as i32);
__init[1337] = (955 as i32);
__init[1338] = (955 as i32);
__init[1339] = (955 as i32);
__init[1340] = (955 as i32);
__init[1341] = (955 as i32);
__init[1342] = (955 as i32);
__init[1343] = (955 as i32);
__init[1344] = (955 as i32);
__init[1345] = (955 as i32);
__init[1346] = (955 as i32);
__init[1347] = (955 as i32);
__init[1348] = (955 as i32);
__init[1349] = (955 as i32);
__init[1350] = (955 as i32);
__init[1351] = (955 as i32);
__init[1352] = (955 as i32);
__init[1353] = (955 as i32);
__init[1354] = (955 as i32);
__init[1355] = (955 as i32);
__init[1356] = (955 as i32);
__init[1357] = (955 as i32);
__init[1358] = (955 as i32);
__init[1359] = (955 as i32);
__init[1360] = (955 as i32);
__init[1361] = (955 as i32);
__init[1362] = (955 as i32);
__init[1363] = (955 as i32);
__init[1364] = (955 as i32);
__init[1365] = (955 as i32);
__init[1366] = (960 as i32);
__init[1367] = (960 as i32);
__init[1368] = (960 as i32);
__init[1369] = (960 as i32);
__init[1370] = (960 as i32);
__init[1371] = (960 as i32);
__init[1372] = (960 as i32);
__init[1373] = (960 as i32);
__init[1374] = (960 as i32);
__init[1375] = (960 as i32);
__init[1376] = (960 as i32);
__init[1377] = (960 as i32);
__init[1378] = (960 as i32);
__init[1379] = (960 as i32);
__init[1380] = (960 as i32);
__init[1381] = (960 as i32);
__init[1382] = (960 as i32);
__init[1383] = (960 as i32);
__init[1384] = (960 as i32);
__init[1385] = (960 as i32);
__init[1386] = (960 as i32);
__init[1387] = (960 as i32);
__init[1388] = (960 as i32);
__init[1389] = (960 as i32);
__init[1390] = (960 as i32);
__init[1391] = (960 as i32);
__init[1392] = (960 as i32);
__init[1393] = (960 as i32);
__init[1394] = (960 as i32);
__init[1395] = (960 as i32);
__init[1396] = (960 as i32);
__init[1397] = (960 as i32);
__init[1398] = (960 as i32);
__init[1399] = (960 as i32);
__init[1400] = (960 as i32);
__init[1401] = (960 as i32);
__init[1402] = (960 as i32);
__init[1403] = (960 as i32);
__init[1404] = (960 as i32);
__init[1405] = (960 as i32);
__init[1406] = (960 as i32);
__init[1407] = (960 as i32);
__init[1408] = (960 as i32);
__init[1409] = (960 as i32);
__init[1410] = (960 as i32);
__init[1411] = (960 as i32);
__init[1412] = (960 as i32);
__init[1413] = (960 as i32);
__init[1414] = (960 as i32);
__init[1415] = (965 as i32);
__init[1416] = (965 as i32);
__init[1417] = (965 as i32);
__init[1418] = (965 as i32);
__init[1419] = (965 as i32);
__init[1420] = (965 as i32);
__init[1421] = (965 as i32);
__init[1422] = (965 as i32);
__init[1423] = (965 as i32);
__init[1424] = (965 as i32);
__init[1425] = (965 as i32);
__init[1426] = (965 as i32);
__init[1427] = (965 as i32);
__init[1428] = (965 as i32);
__init[1429] = (965 as i32);
__init[1430] = (965 as i32);
__init[1431] = (965 as i32);
__init[1432] = (965 as i32);
__init[1433] = (965 as i32);
__init[1434] = (965 as i32);
__init[1435] = (965 as i32);
__init[1436] = (965 as i32);
__init[1437] = (965 as i32);
__init[1438] = (965 as i32);
__init[1439] = (965 as i32);
__init[1440] = (965 as i32);
__init[1441] = (965 as i32);
__init[1442] = (965 as i32);
__init[1443] = (965 as i32);
__init[1444] = (965 as i32);
__init[1445] = (965 as i32);
__init[1446] = (965 as i32);
__init[1447] = (965 as i32);
__init[1448] = (965 as i32);
__init[1449] = (965 as i32);
__init[1450] = (965 as i32);
__init[1451] = (965 as i32);
__init[1452] = (965 as i32);
__init[1453] = (965 as i32);
__init[1454] = (965 as i32);
__init[1455] = (965 as i32);
__init[1456] = (965 as i32);
__init[1457] = (965 as i32);
__init[1458] = (965 as i32);
__init[1459] = (965 as i32);
__init[1460] = (965 as i32);
__init[1461] = (965 as i32);
__init[1462] = (965 as i32);
__init[1463] = (965 as i32);
__init[1464] = (970 as i32);
__init[1465] = (970 as i32);
__init[1466] = (970 as i32);
__init[1467] = (970 as i32);
__init[1468] = (970 as i32);
__init[1469] = (970 as i32);
__init[1470] = (970 as i32);
__init[1471] = (970 as i32);
__init[1472] = (970 as i32);
__init[1473] = (970 as i32);
__init[1474] = (970 as i32);
__init[1475] = (970 as i32);
__init[1476] = (970 as i32);
__init[1477] = (970 as i32);
__init[1478] = (970 as i32);
__init[1479] = (970 as i32);
__init[1480] = (970 as i32);
__init[1481] = (970 as i32);
__init[1482] = (970 as i32);
__init[1483] = (970 as i32);
__init[1484] = (970 as i32);
__init[1485] = (970 as i32);
__init[1486] = (970 as i32);
__init[1487] = (970 as i32);
__init[1488] = (970 as i32);
__init[1489] = (970 as i32);
__init[1490] = (970 as i32);
__init[1491] = (970 as i32);
__init[1492] = (970 as i32);
__init[1493] = (970 as i32);
__init[1494] = (970 as i32);
__init[1495] = (970 as i32);
__init[1496] = (970 as i32);
__init[1497] = (970 as i32);
__init[1498] = (970 as i32);
__init[1499] = (970 as i32);
__init[1500] = (970 as i32);
__init[1501] = (970 as i32);
__init[1502] = (970 as i32);
__init[1503] = (970 as i32);
__init[1504] = (970 as i32);
__init[1505] = (970 as i32);
__init[1506] = (970 as i32);
__init[1507] = (970 as i32);
__init[1508] = (970 as i32);
__init[1509] = (970 as i32);
__init[1510] = (970 as i32);
__init[1511] = (970 as i32);
__init[1512] = (970 as i32);
__init[1513] = (975 as i32);
__init[1514] = (975 as i32);
__init[1515] = (975 as i32);
__init[1516] = (975 as i32);
__init[1517] = (975 as i32);
__init[1518] = (975 as i32);
__init[1519] = (975 as i32);
__init[1520] = (975 as i32);
__init[1521] = (975 as i32);
__init[1522] = (975 as i32);
__init[1523] = (975 as i32);
__init[1524] = (975 as i32);
__init[1525] = (975 as i32);
__init[1526] = (975 as i32);
__init[1527] = (975 as i32);
__init[1528] = (975 as i32);
__init[1529] = (975 as i32);
__init[1530] = (975 as i32);
__init[1531] = (975 as i32);
__init[1532] = (975 as i32);
__init[1533] = (975 as i32);
__init[1534] = (975 as i32);
__init[1535] = (975 as i32);
__init[1536] = (975 as i32);
__init[1537] = (975 as i32);
__init[1538] = (975 as i32);
__init[1539] = (975 as i32);
__init[1540] = (975 as i32);
__init[1541] = (975 as i32);
__init[1542] = (975 as i32);
__init[1543] = (975 as i32);
__init[1544] = (975 as i32);
__init[1545] = (975 as i32);
__init[1546] = (975 as i32);
__init[1547] = (975 as i32);
__init[1548] = (975 as i32);
__init[1549] = (975 as i32);
__init[1550] = (975 as i32);
__init[1551] = (975 as i32);
__init[1552] = (975 as i32);
__init[1553] = (975 as i32);
__init[1554] = (975 as i32);
__init[1555] = (975 as i32);
__init[1556] = (975 as i32);
__init[1557] = (975 as i32);
__init[1558] = (975 as i32);
__init[1559] = (975 as i32);
__init[1560] = (975 as i32);
__init[1561] = (975 as i32);
__init[1562] = (980 as i32);
__init[1563] = (980 as i32);
__init[1564] = (980 as i32);
__init[1565] = (980 as i32);
__init[1566] = (980 as i32);
__init[1567] = (980 as i32);
__init[1568] = (980 as i32);
__init[1569] = (980 as i32);
__init[1570] = (980 as i32);
__init[1571] = (980 as i32);
__init[1572] = (980 as i32);
__init[1573] = (980 as i32);
__init[1574] = (980 as i32);
__init[1575] = (980 as i32);
__init[1576] = (980 as i32);
__init[1577] = (980 as i32);
__init[1578] = (980 as i32);
__init[1579] = (980 as i32);
__init[1580] = (980 as i32);
__init[1581] = (980 as i32);
__init[1582] = (980 as i32);
__init[1583] = (980 as i32);
__init[1584] = (980 as i32);
__init[1585] = (980 as i32);
__init[1586] = (980 as i32);
__init[1587] = (980 as i32);
__init[1588] = (980 as i32);
__init[1589] = (980 as i32);
__init[1590] = (980 as i32);
__init[1591] = (980 as i32);
__init[1592] = (980 as i32);
__init[1593] = (980 as i32);
__init[1594] = (980 as i32);
__init[1595] = (980 as i32);
__init[1596] = (980 as i32);
__init[1597] = (980 as i32);
__init[1598] = (980 as i32);
__init[1599] = (980 as i32);
__init[1600] = (980 as i32);
__init[1601] = (980 as i32);
__init[1602] = (980 as i32);
__init[1603] = (980 as i32);
__init[1604] = (980 as i32);
__init[1605] = (980 as i32);
__init[1606] = (980 as i32);
__init[1607] = (980 as i32);
__init[1608] = (980 as i32);
__init[1609] = (980 as i32);
__init[1610] = (985 as i32);
__init[1611] = (985 as i32);
__init[1612] = (985 as i32);
__init[1613] = (985 as i32);
__init[1614] = (985 as i32);
__init[1615] = (985 as i32);
__init[1616] = (985 as i32);
__init[1617] = (985 as i32);
__init[1618] = (985 as i32);
__init[1619] = (985 as i32);
__init[1620] = (985 as i32);
__init[1621] = (985 as i32);
__init[1622] = (985 as i32);
__init[1623] = (985 as i32);
__init[1624] = (985 as i32);
__init[1625] = (985 as i32);
__init[1626] = (985 as i32);
__init[1627] = (985 as i32);
__init[1628] = (985 as i32);
__init[1629] = (985 as i32);
__init[1630] = (985 as i32);
__init[1631] = (985 as i32);
__init[1632] = (985 as i32);
__init[1633] = (985 as i32);
__init[1634] = (985 as i32);
__init[1635] = (985 as i32);
__init[1636] = (985 as i32);
__init[1637] = (985 as i32);
__init[1638] = (985 as i32);
__init[1639] = (985 as i32);
__init[1640] = (985 as i32);
__init[1641] = (985 as i32);
__init[1642] = (985 as i32);
__init[1643] = (985 as i32);
__init[1644] = (985 as i32);
__init[1645] = (985 as i32);
__init[1646] = (985 as i32);
__init[1647] = (985 as i32);
__init[1648] = (985 as i32);
__init[1649] = (985 as i32);
__init[1650] = (985 as i32);
__init[1651] = (985 as i32);
__init[1652] = (985 as i32);
__init[1653] = (985 as i32);
__init[1654] = (985 as i32);
__init[1655] = (985 as i32);
__init[1656] = (985 as i32);
__init[1657] = (985 as i32);
__init[1658] = (985 as i32);
__init[1659] = (990 as i32);
__init[1660] = (990 as i32);
__init[1661] = (990 as i32);
__init[1662] = (990 as i32);
__init[1663] = (990 as i32);
__init[1664] = (990 as i32);
__init[1665] = (990 as i32);
__init[1666] = (990 as i32);
__init[1667] = (990 as i32);
__init[1668] = (990 as i32);
__init[1669] = (990 as i32);
__init[1670] = (990 as i32);
__init[1671] = (990 as i32);
__init[1672] = (990 as i32);
__init[1673] = (990 as i32);
__init[1674] = (990 as i32);
__init[1675] = (990 as i32);
__init[1676] = (990 as i32);
__init[1677] = (990 as i32);
__init[1678] = (990 as i32);
__init[1679] = (990 as i32);
__init[1680] = (990 as i32);
__init[1681] = (990 as i32);
__init[1682] = (990 as i32);
__init[1683] = (990 as i32);
__init[1684] = (990 as i32);
__init[1685] = (990 as i32);
__init[1686] = (990 as i32);
__init[1687] = (990 as i32);
__init[1688] = (990 as i32);
__init[1689] = (990 as i32);
__init[1690] = (990 as i32);
__init[1691] = (990 as i32);
__init[1692] = (990 as i32);
__init[1693] = (990 as i32);
__init[1694] = (990 as i32);
__init[1695] = (990 as i32);
__init[1696] = (990 as i32);
__init[1697] = (990 as i32);
__init[1698] = (990 as i32);
__init[1699] = (990 as i32);
__init[1700] = (990 as i32);
__init[1701] = (990 as i32);
__init[1702] = (990 as i32);
__init[1703] = (990 as i32);
__init[1704] = (990 as i32);
__init[1705] = (990 as i32);
__init[1706] = (990 as i32);
__init[1707] = (990 as i32);
__init[1708] = (995 as i32);
__init[1709] = (995 as i32);
__init[1710] = (995 as i32);
__init[1711] = (995 as i32);
__init[1712] = (995 as i32);
__init[1713] = (995 as i32);
__init[1714] = (995 as i32);
__init[1715] = (995 as i32);
__init[1716] = (995 as i32);
__init[1717] = (995 as i32);
__init[1718] = (995 as i32);
__init[1719] = (995 as i32);
__init[1720] = (995 as i32);
__init[1721] = (995 as i32);
__init[1722] = (995 as i32);
__init[1723] = (995 as i32);
__init[1724] = (995 as i32);
__init[1725] = (995 as i32);
__init[1726] = (995 as i32);
__init[1727] = (995 as i32);
__init[1728] = (995 as i32);
__init[1729] = (995 as i32);
__init[1730] = (995 as i32);
__init[1731] = (995 as i32);
__init[1732] = (995 as i32);
__init[1733] = (995 as i32);
__init[1734] = (995 as i32);
__init[1735] = (995 as i32);
__init[1736] = (995 as i32);
__init[1737] = (995 as i32);
__init[1738] = (995 as i32);
__init[1739] = (995 as i32);
__init[1740] = (995 as i32);
__init[1741] = (995 as i32);
__init[1742] = (995 as i32);
__init[1743] = (995 as i32);
__init[1744] = (995 as i32);
__init[1745] = (995 as i32);
__init[1746] = (995 as i32);
__init[1747] = (995 as i32);
__init[1748] = (995 as i32);
__init[1749] = (995 as i32);
__init[1750] = (995 as i32);
__init[1751] = (995 as i32);
__init[1752] = (995 as i32);
__init[1753] = (995 as i32);
__init[1754] = (995 as i32);
__init[1755] = (995 as i32);
__init[1756] = (995 as i32);
__init[1757] = (1000 as i32);
__init[1758] = (1000 as i32);
__init[1759] = (1000 as i32);
__init[1760] = (1000 as i32);
__init[1761] = (1000 as i32);
__init[1762] = (1000 as i32);
__init[1763] = (1000 as i32);
__init[1764] = (1000 as i32);
__init[1765] = (1000 as i32);
__init[1766] = (1000 as i32);
__init[1767] = (1000 as i32);
__init[1768] = (1000 as i32);
__init[1769] = (1000 as i32);
__init[1770] = (1000 as i32);
__init[1771] = (1000 as i32);
__init[1772] = (1000 as i32);
__init[1773] = (1000 as i32);
__init[1774] = (1000 as i32);
__init[1775] = (1000 as i32);
__init[1776] = (1000 as i32);
__init[1777] = (1000 as i32);
__init[1778] = (1000 as i32);
__init[1779] = (1000 as i32);
__init[1780] = (1000 as i32);
__init[1781] = (1000 as i32);
__init[1782] = (1000 as i32);
__init[1783] = (1000 as i32);
__init[1784] = (1000 as i32);
__init[1785] = (1000 as i32);
__init[1786] = (1000 as i32);
__init[1787] = (1000 as i32);
__init[1788] = (1000 as i32);
__init[1789] = (1000 as i32);
__init[1790] = (1000 as i32);
__init[1791] = (1000 as i32);
__init[1792] = (1000 as i32);
__init[1793] = (1000 as i32);
__init[1794] = (1000 as i32);
__init[1795] = (1000 as i32);
__init[1796] = (1000 as i32);
__init[1797] = (1000 as i32);
__init[1798] = (1000 as i32);
__init[1799] = (1000 as i32);
__init[1800] = (1000 as i32);
__init[1801] = (1000 as i32);
__init[1802] = (1000 as i32);
__init[1803] = (1000 as i32);
__init[1804] = (1000 as i32);
__init[1805] = (1000 as i32);
__init[1806] = (1005 as i32);
__init[1807] = (1005 as i32);
__init[1808] = (1005 as i32);
__init[1809] = (1005 as i32);
__init[1810] = (1005 as i32);
__init[1811] = (1005 as i32);
__init[1812] = (1005 as i32);
__init[1813] = (1005 as i32);
__init[1814] = (1005 as i32);
__init[1815] = (1005 as i32);
__init[1816] = (1005 as i32);
__init[1817] = (1005 as i32);
__init[1818] = (1005 as i32);
__init[1819] = (1005 as i32);
__init[1820] = (1005 as i32);
__init[1821] = (1005 as i32);
__init[1822] = (1005 as i32);
__init[1823] = (1005 as i32);
__init[1824] = (1005 as i32);
__init[1825] = (1005 as i32);
__init[1826] = (1005 as i32);
__init[1827] = (1005 as i32);
__init[1828] = (1005 as i32);
__init[1829] = (1005 as i32);
__init[1830] = (1005 as i32);
__init[1831] = (1005 as i32);
__init[1832] = (1005 as i32);
__init[1833] = (1005 as i32);
__init[1834] = (1005 as i32);
__init[1835] = (1005 as i32);
__init[1836] = (1005 as i32);
__init[1837] = (1005 as i32);
__init[1838] = (1005 as i32);
__init[1839] = (1005 as i32);
__init[1840] = (1005 as i32);
__init[1841] = (1005 as i32);
__init[1842] = (1005 as i32);
__init[1843] = (1005 as i32);
__init[1844] = (1005 as i32);
__init[1845] = (1005 as i32);
__init[1846] = (1005 as i32);
__init[1847] = (1005 as i32);
__init[1848] = (1005 as i32);
__init[1849] = (1005 as i32);
__init[1850] = (1005 as i32);
__init[1851] = (1005 as i32);
__init[1852] = (1005 as i32);
__init[1853] = (1005 as i32);
__init[1854] = (1010 as i32);
__init[1855] = (1010 as i32);
__init[1856] = (1010 as i32);
__init[1857] = (1010 as i32);
__init[1858] = (1010 as i32);
__init[1859] = (1010 as i32);
__init[1860] = (1010 as i32);
__init[1861] = (1010 as i32);
__init[1862] = (1010 as i32);
__init[1863] = (1010 as i32);
__init[1864] = (1010 as i32);
__init[1865] = (1010 as i32);
__init[1866] = (1010 as i32);
__init[1867] = (1010 as i32);
__init[1868] = (1010 as i32);
__init[1869] = (1010 as i32);
__init[1870] = (1010 as i32);
__init[1871] = (1010 as i32);
__init[1872] = (1010 as i32);
__init[1873] = (1010 as i32);
__init[1874] = (1010 as i32);
__init[1875] = (1010 as i32);
__init[1876] = (1010 as i32);
__init[1877] = (1010 as i32);
__init[1878] = (1010 as i32);
__init[1879] = (1010 as i32);
__init[1880] = (1010 as i32);
__init[1881] = (1010 as i32);
__init[1882] = (1010 as i32);
__init[1883] = (1010 as i32);
__init[1884] = (1010 as i32);
__init[1885] = (1010 as i32);
__init[1886] = (1010 as i32);
__init[1887] = (1010 as i32);
__init[1888] = (1010 as i32);
__init[1889] = (1010 as i32);
__init[1890] = (1010 as i32);
__init[1891] = (1010 as i32);
__init[1892] = (1010 as i32);
__init[1893] = (1010 as i32);
__init[1894] = (1010 as i32);
__init[1895] = (1010 as i32);
__init[1896] = (1010 as i32);
__init[1897] = (1010 as i32);
__init[1898] = (1010 as i32);
__init[1899] = (1010 as i32);
__init[1900] = (1010 as i32);
__init[1901] = (1010 as i32);
__init[1902] = (1010 as i32);
__init[1903] = (1015 as i32);
__init[1904] = (1015 as i32);
__init[1905] = (1015 as i32);
__init[1906] = (1015 as i32);
__init[1907] = (1015 as i32);
__init[1908] = (1015 as i32);
__init[1909] = (1015 as i32);
__init[1910] = (1015 as i32);
__init[1911] = (1015 as i32);
__init[1912] = (1015 as i32);
__init[1913] = (1015 as i32);
__init[1914] = (1015 as i32);
__init[1915] = (1015 as i32);
__init[1916] = (1015 as i32);
__init[1917] = (1015 as i32);
__init[1918] = (1015 as i32);
__init[1919] = (1015 as i32);
__init[1920] = (1015 as i32);
__init[1921] = (1015 as i32);
__init[1922] = (1015 as i32);
__init[1923] = (1015 as i32);
__init[1924] = (1015 as i32);
__init[1925] = (1015 as i32);
__init[1926] = (1015 as i32);
__init[1927] = (1015 as i32);
__init[1928] = (1015 as i32);
__init[1929] = (1015 as i32);
__init[1930] = (1015 as i32);
__init[1931] = (1015 as i32);
__init[1932] = (1015 as i32);
__init[1933] = (1015 as i32);
__init[1934] = (1015 as i32);
__init[1935] = (1015 as i32);
__init[1936] = (1015 as i32);
__init[1937] = (1015 as i32);
__init[1938] = (1015 as i32);
__init[1939] = (1015 as i32);
__init[1940] = (1015 as i32);
__init[1941] = (1015 as i32);
__init[1942] = (1015 as i32);
__init[1943] = (1015 as i32);
__init[1944] = (1015 as i32);
__init[1945] = (1015 as i32);
__init[1946] = (1015 as i32);
__init[1947] = (1015 as i32);
__init[1948] = (1015 as i32);
__init[1949] = (1015 as i32);
__init[1950] = (1015 as i32);
__init[1951] = (1015 as i32);
__init[1952] = (1020 as i32);
__init[1953] = (1020 as i32);
__init[1954] = (1020 as i32);
__init[1955] = (1020 as i32);
__init[1956] = (1020 as i32);
__init[1957] = (1020 as i32);
__init[1958] = (1020 as i32);
__init[1959] = (1020 as i32);
__init[1960] = (1020 as i32);
__init[1961] = (1020 as i32);
__init[1962] = (1020 as i32);
__init[1963] = (1020 as i32);
__init[1964] = (1020 as i32);
__init[1965] = (1020 as i32);
__init[1966] = (1020 as i32);
__init[1967] = (1020 as i32);
__init[1968] = (1020 as i32);
__init[1969] = (1020 as i32);
__init[1970] = (1020 as i32);
__init[1971] = (1020 as i32);
__init[1972] = (1020 as i32);
__init[1973] = (1020 as i32);
__init[1974] = (1020 as i32);
__init[1975] = (1020 as i32);
__init[1976] = (1020 as i32);
__init[1977] = (1020 as i32);
__init[1978] = (1020 as i32);
__init[1979] = (1020 as i32);
__init[1980] = (1020 as i32);
__init[1981] = (1020 as i32);
__init[1982] = (1020 as i32);
__init[1983] = (1020 as i32);
__init[1984] = (1020 as i32);
__init[1985] = (1020 as i32);
__init[1986] = (1020 as i32);
__init[1987] = (1020 as i32);
__init[1988] = (1020 as i32);
__init[1989] = (1020 as i32);
__init[1990] = (1020 as i32);
__init[1991] = (1020 as i32);
__init[1992] = (1020 as i32);
__init[1993] = (1020 as i32);
__init[1994] = (1020 as i32);
__init[1995] = (1020 as i32);
__init[1996] = (1020 as i32);
__init[1997] = (1020 as i32);
__init[1998] = (1020 as i32);
__init[1999] = (1020 as i32);
__init[2000] = (1020 as i32);
__init[2001] = (1023 as i32);
__init[2002] = (1023 as i32);
__init[2003] = (1023 as i32);
__init[2004] = (1023 as i32);
__init[2005] = (1023 as i32);
__init[2006] = (1023 as i32);
__init[2007] = (1023 as i32);
__init[2008] = (1023 as i32);
__init[2009] = (1023 as i32);
__init[2010] = (1023 as i32);
__init[2011] = (1023 as i32);
__init[2012] = (1023 as i32);
__init[2013] = (1023 as i32);
__init[2014] = (1023 as i32);
__init[2015] = (1023 as i32);
__init[2016] = (1023 as i32);
__init[2017] = (1023 as i32);
__init[2018] = (1023 as i32);
__init[2019] = (1023 as i32);
__init[2020] = (1023 as i32);
__init[2021] = (1023 as i32);
__init[2022] = (1023 as i32);
__init[2023] = (1023 as i32);
__init[2024] = (1023 as i32);
__init[2025] = (1023 as i32);
__init[2026] = (1023 as i32);
__init[2027] = (1023 as i32);
__init[2028] = (1023 as i32);
__init[2029] = (1023 as i32);
__init[2030] = (1023 as i32);
__init[2031] = (1023 as i32);
__init[2032] = (1023 as i32);
__init[2033] = (1023 as i32);
__init[2034] = (1023 as i32);
__init[2035] = (1023 as i32);
__init[2036] = (1023 as i32);
__init[2037] = (1023 as i32);
__init[2038] = (1023 as i32);
__init[2039] = (1023 as i32);
__init[2040] = (1023 as i32);
__init[2041] = (1023 as i32);
__init[2042] = (1023 as i32);
__init[2043] = (1023 as i32);
__init[2044] = (1023 as i32);
__init[2045] = (1023 as i32);
__init[2046] = (1023 as i32);
__init[2047] = (1023 as i32);
__init[2048] = (1023 as i32);
__init[2049] = (1023 as i32);
__init[2050] = (1023 as i32);
__init[2051] = (1023 as i32);
__init[2052] = (1023 as i32);
__init[2053] = (1023 as i32);
__init[2054] = (1023 as i32);
__init[2055] = (1023 as i32);
__init[2056] = (1023 as i32);
__init[2057] = (1023 as i32);
__init[2058] = (1023 as i32);
__init[2059] = (1023 as i32);
__init[2060] = (1023 as i32);
__init[2061] = (1023 as i32);
__init[2062] = (1023 as i32);
__init[2063] = (1023 as i32);
__init[2064] = (1023 as i32);
__init[2065] = (1023 as i32);
__init[2066] = (1023 as i32);
__init[2067] = (1023 as i32);
__init[2068] = (1023 as i32);
__init[2069] = (1023 as i32);
__init[2070] = (1023 as i32);
__init[2071] = (1023 as i32);
__init[2072] = (1023 as i32);
__init[2073] = (1023 as i32);
__init[2074] = (1023 as i32);
__init[2075] = (1023 as i32);
__init[2076] = (1023 as i32);
__init[2077] = (1023 as i32);
__init[2078] = (1023 as i32);
__init[2079] = (1023 as i32);
__init[2080] = (1023 as i32);
__init[2081] = (1023 as i32);
__init[2082] = (1023 as i32);
__init[2083] = (1023 as i32);
__init[2084] = (1023 as i32);
__init[2085] = (1023 as i32);
__init[2086] = (1023 as i32);
__init[2087] = (1023 as i32);
__init[2088] = (1023 as i32);
__init[2089] = (1023 as i32);
__init[2090] = (1023 as i32);
__init[2091] = (1023 as i32);
__init[2092] = (1023 as i32);
__init[2093] = (1023 as i32);
__init[2094] = (1023 as i32);
__init[2095] = (1023 as i32);
__init[2096] = (1023 as i32);
__init[2097] = (1023 as i32);
__init[2098] = (1023 as i32);
__init[2099] = (1023 as i32);
__init[2100] = (1023 as i32);
__init[2101] = (1023 as i32);
__init[2102] = (1023 as i32);
__init[2103] = (1023 as i32);
__init[2104] = (1023 as i32);
__init[2105] = (1023 as i32);
__init[2106] = (1023 as i32);
__init[2107] = (1023 as i32);
__init[2108] = (1023 as i32);
__init[2109] = (1023 as i32);
__init[2110] = (1023 as i32);
__init[2111] = (1023 as i32);
__init[2112] = (1023 as i32);
__init[2113] = (1023 as i32);
__init } };
}
use __globals::g_panel_id;
pub use __globals::g_panel;
use __globals::lhbm_o10u_white_high_ratio_pa;
use __globals::lhbm_o10u_white_low_ratio_pa;
use __globals::lhbm_o10u_white_high_ratio_pb;
use __globals::lhbm_o10u_white_low_ratio_pb;
use __globals::mafr_framerate_map;
use __globals::debug_mafr_framerate_map;
use __globals::O3_dbv_set;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dsi_panel_gesture_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dsi_panel_gesture_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mi_display_gesture_callback_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mi_display_gesture_callback_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mi_dsi_panel_lockdown_info_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mi_dsi_panel_lockdown_info_read ; .previous");

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_pwr_enable_vregs(mut regs: *mut dsi_regulator_info, mut enable: bool, mut index: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut vreg: *mut dsi_vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
    let mut num_of_v: i32 = 0 as i32;
    let mut pre_on_ms: u32 = 0 as u32;
    let mut post_on_ms: u32 = 0 as u32;
    let mut pre_off_ms: u32 = 0 as u32;
    let mut post_off_ms: u32 = 0 as u32;
    '__lbl_error: {
        '__lbl_error_disable_voltage: {
            '__lbl_error_disable_opt_mode: {
                rc = (0 as i32);
                num_of_v = (0 as i32);
                if enable {
                    vreg = (((((*(regs)).vregs).wrapping_offset((index) as isize))) as *mut dsi_vreg);
                    pre_on_ms = (*(vreg)).pre_on_sleep;
                    post_on_ms = (*(vreg)).post_on_sleep;
                    if ((*(vreg)).pre_on_sleep) != 0 {
                        usleep_range(((((pre_on_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((pre_on_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                    }
                    rc = regulator_set_load((*(vreg)).vreg, (((*(vreg)).enable_load) as i32));
                    if ((rc) < ((0 as i32))) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: mi Setting optimum mode failed for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(vreg)).vreg_name)) as *mut u8));
                        break '__lbl_error;
                    }
                    num_of_v = regulator_count_voltages((*(vreg)).vreg);
                    if ((num_of_v) > ((0 as i32))) {
                        rc = regulator_set_voltage((*(vreg)).vreg, (((*(vreg)).min_voltage) as i32), (((*(vreg)).max_voltage) as i32));
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: mi Set voltage(%s) fail, rc=%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(vreg)).vreg_name)) as *mut u8), rc);
                            break '__lbl_error_disable_opt_mode;
                        }
                    }
                    rc = regulator_enable((*(vreg)).vreg);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: mi enable failed for %s, rc=%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(vreg)).vreg_name)) as *mut u8), rc);
                        break '__lbl_error_disable_voltage;
                    }
                    if ((*(vreg)).post_on_sleep) != 0 {
                        usleep_range(((((post_on_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((post_on_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                    }
                } else {
                    vreg = (((((*(regs)).vregs).wrapping_offset((index) as isize))) as *mut dsi_vreg);
                    pre_off_ms = (*(vreg)).pre_off_sleep;
                    post_off_ms = (*(vreg)).post_off_sleep;
                    if (pre_off_ms) != 0 {
                        usleep_range(((((pre_off_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((pre_off_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                    }
                    regulator_disable(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg);
                    if (post_off_ms) != 0 {
                        usleep_range(((((post_off_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((post_off_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                    }
                    regulator_set_load(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg, ((((*((*(regs)).vregs).wrapping_offset((index) as isize))).disable_load) as i32));
                    num_of_v = regulator_count_voltages((*(vreg)).vreg);
                    if ((num_of_v) > ((0 as i32))) {
                        regulator_set_voltage(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg, ((((*((*(regs)).vregs).wrapping_offset((index) as isize))).off_min_voltage) as i32), ((((*((*(regs)).vregs).wrapping_offset((index) as isize))).max_voltage) as i32));
                    }
                }
                (0 as i32);
                return (0 as i32);
            } // label: error_disable_opt_mode
            regulator_set_load(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg, ((((*((*(regs)).vregs).wrapping_offset((index) as isize))).disable_load) as i32));
        } // label: error_disable_voltage
        if ((num_of_v) > ((0 as i32))) {
            regulator_set_voltage(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg, (0 as i32), ((((*((*(regs)).vregs).wrapping_offset((index) as isize))).max_voltage) as i32));
        }
    } // label: error
    vreg = (((((*(regs)).vregs).wrapping_offset((index) as isize))) as *mut dsi_vreg);
    pre_off_ms = (*(vreg)).pre_off_sleep;
    post_off_ms = (*(vreg)).post_off_sleep;
    if (pre_off_ms) != 0 {
        usleep_range(((((pre_off_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((pre_off_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
    }
    regulator_disable(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg);
    if (post_off_ms) != 0 {
        usleep_range(((((post_off_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((post_off_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
    }
    regulator_set_load(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg, ((((*((*(regs)).vregs).wrapping_offset((index) as isize))).disable_load) as i32));
    num_of_v = regulator_count_voltages(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg);
    if ((num_of_v) > ((0 as i32))) {
        regulator_set_voltage(((*((*(regs)).vregs).wrapping_offset((index) as isize))).vreg, (0 as i32), ((((*((*(regs)).vregs).wrapping_offset((index) as isize))).max_voltage) as i32));
    }
    return rc;
    0 as i32
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_gesture_enable(mut enable: bool) {
    if (!(!(g_panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"dsi_panel_gesture_enable\0".as_ptr()) as *const u8), (163 as i32)) };
        return;
    }
    ((*(g_panel)).mi_cfg).tddi_gesture_flag = enable;
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_display_gesture_callback_register(mut cb: Option<unsafe extern "C" fn()>) {
    if (!(!(g_panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_display_gesture_callback_register\0".as_ptr()) as *const u8), (173 as i32)) };
        return;
    }
    ((*(g_panel)).mi_cfg).mi_display_gesture_cb = cb;
    (0 as i32);
    return;
}

// source line 182
unsafe extern "C" fn mi_panel_id_init(mut panel: *mut dsi_panel) -> i32 {
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_panel_id_init\0".as_ptr()) as *const u8), (185 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    g_panel = panel;
    ((*(g_panel)).mi_cfg).mi_display_gesture_cb = (Option::<unsafe extern "C" fn()>::None);
    (*((((&raw mut (g_panel_id))) as *mut u64)).wrapping_offset((mi_get_disp_id((*(panel)).r#type)) as isize)) = ((*(panel)).mi_cfg).mi_panel_id;
    return (0 as i32);
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_get_panel_id_by_dsi_panel(mut panel: *mut dsi_panel) -> u32 {
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_get_panel_id_by_dsi_panel\0".as_ptr()) as *const u8), (199 as i32)) };
        return (0 as u32);
    }
    return mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id);
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_get_panel_id_by_disp_id(mut disp_id: i32) -> u32 {
    if (!((is_support_disp_id(((disp_id) as u32))) != 0)) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] Unsupported display id\n\0".as_ptr()) as *const u8), ((b"mi_get_panel_id_by_disp_id\0".as_ptr()) as *const u8), (209 as i32)) };
        return (0 as u32);
    }
    return mi_get_panel_id((*((((&raw mut (g_panel_id))) as *mut u64)).wrapping_offset((disp_id) as isize)));
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_pre_init(mut panel: *mut dsi_panel) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_pre_init\0".as_ptr()) as *const u8), (222 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(mi_cfg)).dsi_panel = panel;
    rc = ((((*(panel)).utils).read_u64).unwrap_unchecked())(((((*(panel)).utils).data) as *const device_node), ((b"mi,panel-id\0".as_ptr()) as *const u8), (((&raw mut (*(mi_cfg)).mi_panel_id)) as *mut u64));
    if (rc) != 0 {
        (*(mi_cfg)).mi_panel_id = (0 as u64);
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] mi,panel-id not specified\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_pre_init\0".as_ptr()) as *const u8), (233 as i32)) };
    } else {
        (0 as i32);
    }
    rc = mi_panel_id_init(panel);
    return rc;
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_init(mut panel: *mut dsi_panel) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_init\0".as_ptr()) as *const u8), (249 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(mi_cfg)).doze_lock)) as *mut mutex), ((b"&mi_cfg->doze_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(mi_cfg)).disp_wakelock = wakeup_source_register((core::ptr::null_mut::<core::ffi::c_void>() as *mut device), ((b"disp_wakelock\0".as_ptr()) as *const u8));
    if (!(!((*(mi_cfg)).disp_wakelock).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] doze_wakelock wake_source register failed\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_init\0".as_ptr()) as *const u8), (259 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    mi_dsi_panel_parse_config(panel);
    atomic_set((((&raw mut (*(mi_cfg)).brightness_clone)) as *mut atomic_t), (0 as i32));
    mi_display_pwrkey_callback_set(Some(mi_display_powerkey_callback));
    return (0 as i32);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_deinit(mut panel: *mut dsi_panel) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_deinit\0".as_ptr()) as *const u8), (276 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if !((*(mi_cfg)).disp_wakelock).is_null() {
        wakeup_source_unregister((*(mi_cfg)).disp_wakelock);
    }
    return (0 as i32);
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_acquire_wakelock(mut panel: *mut dsi_panel) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_acquire_wakelock\0".as_ptr()) as *const u8), (293 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if !((*(mi_cfg)).disp_wakelock).is_null() {
        __pm_stay_awake((*(mi_cfg)).disp_wakelock);
    }
    return (0 as i32);
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_release_wakelock(mut panel: *mut dsi_panel) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_release_wakelock\0".as_ptr()) as *const u8), (311 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if !((*(mi_cfg)).disp_wakelock).is_null() {
        __pm_relax((*(mi_cfg)).disp_wakelock);
    }
    return (0 as i32);
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_aod_and_panel_initialized(mut panel: *mut dsi_panel) -> bool {
    if (((((((*(panel)).power_mode) == ((1 as i32)))) || ((((*(panel)).power_mode) == ((2 as i32)))))) && ((((dsi_panel_initialized(panel)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_esd_irq_ctrl(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_esd_irq_ctrl\0".as_ptr()) as *const u8), (340 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    ret = mi_dsi_panel_esd_irq_ctrl_locked(panel, enable);
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return ret;
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_esd_irq_ctrl_locked(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut desc: *mut irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_desc);
    if (((!(!(panel).is_null()))) || ((!((*(panel)).panel_initialized)))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] Panel not ready!\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_esd_irq_ctrl_locked\0".as_ptr()) as *const u8), (357 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if gpio_is_valid((*(mi_cfg)).esd_err_irq_gpio) {
        if ((*(mi_cfg)).esd_err_irq) != 0 {
            if enable {
                if (!((*(mi_cfg)).esd_err_enabled)) {
                    desc = irq_to_desc((((*(mi_cfg)).esd_err_irq) as u32));
                    if (!(irq_settings_is_level(desc))) {
                        { let __lp = ((&raw mut (*(desc)).core_internal_state__do_not_mess_with_it)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((512 as i32)))) as u32))); *__lp = __nv; __nv };
                    }
                    enable_irq_wake((((*(mi_cfg)).esd_err_irq) as u32));
                    enable_irq((((*(mi_cfg)).esd_err_irq) as u32));
                    (*(mi_cfg)).esd_err_enabled = ((1 as i32)) != 0;
                    (0 as i32);
                }
            } else {
                if (*(mi_cfg)).esd_err_enabled {
                    disable_irq_wake((((*(mi_cfg)).esd_err_irq) as u32));
                    disable_irq_nosync((((*(mi_cfg)).esd_err_irq) as u32));
                    (*(mi_cfg)).esd_err_enabled = ((0 as i32)) != 0;
                    (0 as i32);
                }
            }
        }
    } else {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 392
unsafe extern "C" fn mi_disp_set_dimming_delayed_work_handler(mut work: *mut kthread_work) {
    let mut delayed_work: *mut disp_delayed_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_delayed_work) };
    let mut panel: *mut dsi_panel = (((*(delayed_work)).data) as *mut dsi_panel);
    let mut ctl: disp_feature_ctl = core::mem::zeroed::<disp_feature_ctl>();
    memset((((((&raw mut (ctl))) as *mut disp_feature_ctl)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    (ctl).feature_id = (0 as u32);
    (ctl).feature_val = (1 as i32);
    (0 as i32);
    mi_dsi_acquire_wakelock(panel);
    mi_dsi_panel_set_disp_param(panel, (((&raw mut (ctl))) as *mut disp_feature_ctl));
    mi_dsi_release_wakelock(panel);
    kfree(((delayed_work) as *const core::ffi::c_void));
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_tigger_dimming_delayed_work(mut panel: *mut dsi_panel) -> i32 {
    let mut disp_id: i32 = (0 as i32);
    let mut df: *mut disp_feature = mi_get_disp_feature();
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut delayed_work: *mut disp_delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_delayed_work);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_tigger_dimming_delayed_work\0".as_ptr()) as *const u8), (419 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    delayed_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_delayed_work);
    if (!(!(delayed_work).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] failed to allocate delayed_work buffer\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_tigger_dimming_delayed_work\0".as_ptr()) as *const u8), (425 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    disp_id = mi_get_disp_id((*(panel)).r#type);
    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
    {
        {
            memset((((((&raw mut (*((((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).node)) as *mut list_head));
            (*((((&raw mut (*((((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).func = Some(mi_disp_set_dimming_delayed_work_handler);
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work))).timer)) as *mut timer_list), Some(kthread_delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(delayed_work)).dd_ptr = dd_ptr;
    (*(delayed_work)).wq = (((&raw mut (*(dd_ptr)).pending_wq)) as *mut wait_queue_head);
    (*(delayed_work)).data = ((panel) as *mut core::ffi::c_void);
    return ((kthread_queue_delayed_work((*(dd_ptr)).worker, (((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work), msecs_to_jiffies(((*(panel)).mi_cfg).panel_on_dimming_delay))) as i32);
}

// source line 444
unsafe extern "C" fn mi_disp_timming_switch_delayed_work_handler(mut work: *mut kthread_work) {
    let mut delayed_work: *mut disp_delayed_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_delayed_work) };
    let mut dsi_panel: *mut dsi_panel = (((*(delayed_work)).data) as *mut dsi_panel);
    mi_dsi_acquire_wakelock(dsi_panel);
    dsi_panel_acquire_panel_lock(dsi_panel);
    if (*(dsi_panel)).panel_initialized {
        dsi_panel_tx_cmd_set(dsi_panel, (((63 as i32)) as u32), ((0 as i32)) != 0);
        (0 as i32);
    } else {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] Panel not initialized, don't send DSI_CMD_SET_MI_FRAME_SWITCH_MODE_SEC\n\0".as_ptr()) as *const u8), ((b"mi_disp_timming_switch_delayed_work_handler\0".as_ptr()) as *const u8), (459 as i32)) };
    }
    dsi_panel_release_panel_lock(dsi_panel);
    mi_dsi_release_wakelock(dsi_panel);
    kfree(((delayed_work) as *const core::ffi::c_void));
}

// source line 468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_tigger_timming_switch_delayed_work(mut panel: *mut dsi_panel) -> i32 {
    let mut disp_id: i32 = (0 as i32);
    let mut df: *mut disp_feature = mi_get_disp_feature();
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut delayed_work: *mut disp_delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_delayed_work);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_tigger_timming_switch_delayed_work\0".as_ptr()) as *const u8), (476 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    delayed_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_delayed_work);
    if (!(!(delayed_work).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] failed to allocate delayed_work buffer\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_tigger_timming_switch_delayed_work\0".as_ptr()) as *const u8), (482 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    disp_id = mi_get_disp_id((*(panel)).r#type);
    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
    {
        {
            memset((((((&raw mut (*((((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).node)) as *mut list_head));
            (*((((&raw mut (*((((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).func = Some(mi_disp_timming_switch_delayed_work_handler);
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work))).timer)) as *mut timer_list), Some(kthread_delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(delayed_work)).dd_ptr = dd_ptr;
    (*(delayed_work)).wq = (((&raw mut (*(dd_ptr)).pending_wq)) as *mut wait_queue_head);
    (*(delayed_work)).data = ((panel) as *mut core::ffi::c_void);
    return ((kthread_queue_delayed_work((*(dd_ptr)).worker, (((&raw mut (*(delayed_work)).delayed_work)) as *mut kthread_delayed_work), msecs_to_jiffies((((20 as i32)) as u32)))) as i32);
}

// source line 499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_update_flat_mode_on_cmd(mut panel: *mut dsi_panel, mut r#type: u32) -> i32 {
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut update_D5_cfg: u8 = (0 as u8);
    let mut cmd_update_index: u32 = (0 as u32);
    let mut cmd_update_count: u8 = (0 as u8);
    let mut i: i32 = (0 as i32);
    if ((r#type) != ((((51 as i32)) as u32))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid type parameter\n\0".as_ptr()) as *const u8), ((b"mi_dsi_update_flat_mode_on_cmd\0".as_ptr()) as *const u8), (510 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || ((!(!((*((*(panel)).cur_mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_update_flat_mode_on_cmd\0".as_ptr()) as *const u8), (515 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cur_mode = (*(panel)).cur_mode;
    cmd_update_index = (((9 as i32)) as u32);
    info = (*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((cmd_update_index) as isize));
    cmd_update_count = (((*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((cmd_update_index) as isize))) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((cmd_update_count) as i32)))) { break '__kf_loop_1; }
            if ((!(info).is_null()) && ((((*(info)).mipi_address) == ((((213 as i32)) as u32))))) {
                update_D5_cfg = (((115 as i32)) as u8);
                (0 as i32);
                mi_dsi_panel_update_cmd_set(panel, cur_mode, r#type, info, (((&raw mut (update_D5_cfg))) as *mut u8), (((1u64)) as u32));
            }
            { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
        }
    }
    return (0 as i32);
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_hbm_fod_on(mut panel: *mut dsi_panel) -> bool {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    let mut feature_val: i32 = 0 as i32;
    let mut is_fod_on: bool = ((0 as i32)) != 0;
    feature_val = (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((9 as i32)) as isize));
    match ((feature_val) as i128) {
        1 | 2 | 3 | 4 | 5 | 6 | 7 => '__kf_sw_1: {
            is_fod_on = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (((*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) == ((1 as i32))) {
        is_fod_on = ((1 as i32)) != 0;
    }
    return is_fod_on;
}

// source line 569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_dc_on_skip_backlight(mut panel: *mut dsi_panel, mut bl_lvl: u32) -> bool {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if (!((*(mi_cfg)).dc_feature_enable)) {
        return ((0 as i32)) != 0;
    }
    if (((*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) == ((0 as i32))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(mi_cfg)).dc_type) == ((((1 as i32)) as u32)))) && (((bl_lvl) < ((*(mi_cfg)).dc_threshold)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_backlight_set_skip(mut panel: *mut dsi_panel, mut bl_lvl: u32) -> bool {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if (*(mi_cfg)).in_fod_calibration {
        (0 as i32);
        return ((1 as i32)) != 0;
    } else {
        if is_hbm_fod_on(panel) {
            if ((bl_lvl) != ((0 as u32))) {
                (0 as i32);
                return ((0 as i32)) != 0;
            } else {
                (0 as i32);
            }
            return ((1 as i32)) != 0;
        } else {
            if ((((bl_lvl) != ((0 as u32)))) && ((((is_dc_on_skip_backlight(panel, bl_lvl)) as i32)) != 0)) {
                (0 as i32);
                return ((1 as i32)) != 0;
            } else {
                if (((((*(panel)).power_mode) == ((1 as i32)))) || ((((*(panel)).power_mode) == ((2 as i32))))) {
                    if ((bl_lvl) == ((0 as u32))) {
                        (0 as i32);
                        return ((1 as i32)) != 0;
                    }
                    return ((0 as i32)) != 0;
                } else {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    false
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_update_last_bl_level(mut panel: *mut dsi_panel, mut brightness: i32) {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_last_bl_level\0".as_ptr()) as *const u8), (625 as i32)) };
        return;
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if (((((((((((*(mi_cfg)).last_bl_level) == ((0 as u32)))) || ((((*(mi_cfg)).dimming_state) == ((((2 as i32)) as u32)))))) && (((brightness) > ((0 as i32)))))) && ((!(is_hbm_fod_on(panel)))))) && ((!((*(mi_cfg)).in_fod_calibration)))) {
        mi_dsi_panel_tigger_dimming_delayed_work(panel);
        if (((*(mi_cfg)).dimming_state) == ((((2 as i32)) as u32))) {
            (*(mi_cfg)).dimming_state = (0 as u32);
        }
    }
    (*(mi_cfg)).last_bl_level = ((brightness) as u32);
    if ((brightness) != ((0 as i32))) {
        (*(mi_cfg)).last_no_zero_bl_level = ((brightness) as u32);
    }
    return;
}

// source line 647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_print_register_value_log(mut panel: *mut dsi_panel, mut cmd: *mut dsi_cmd_desc) -> i32 {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bl_lvl: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    static mut use_count: i32 = (20 as i32);
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((!(!(cmd).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] Invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_print_register_value_log\0".as_ptr()) as *const u8), (660 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    buf = ((((*(cmd)).msg).tx_buf) as *mut u8);
    if ((!(buf).is_null()) && ((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((81 as i32))))) {
        if ((((*(cmd)).msg).tx_len) >= ((((3 as i32)) as u64))) {
            if ((*(panel)).bl_config).bl_inverted_dbv {
                bl_lvl = (((((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(buf).wrapping_offset(((2 as i32)) as isize))) as i32)))) as u32);
            } else {
                bl_lvl = (((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*(buf).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
            }
            if (({ let __old = use_count; let __nv = (__old).wrapping_sub(1); use_count = __nv; __old }) > ((0 as i32))) {
                (0 as i32);
            }
            if (((!(((*(mi_cfg)).last_bl_level) != 0))) || ((!((bl_lvl) != 0)))) {
                use_count = (20 as i32);
            }
        }
        if (((mi_get_register_log_mask((*(buf).wrapping_offset(((0 as i32)) as isize)))) & ((((1 as i32)) as u32)))) != 0 {
            (0 as i32);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < (((*(cmd)).msg).tx_len))) { break '__kf_loop_1; }
                    (0 as i32);
                }
            }
            if (((mi_get_register_log_mask((*(buf).wrapping_offset(((0 as i32)) as isize)))) & ((((2 as i32)) as u32)))) != 0 {
                dump_stack();
            }
        }
    } else {
        if ((!(buf).is_null()) && ((mi_get_register_log_mask((*(buf).wrapping_offset(((0 as i32)) as isize)))) != 0)) {
            buf_size = ((((((((*(cmd)).msg).tx_len).wrapping_mul((((5 as i32)) as u64)))).wrapping_add((((1 as i32)) as u64)))) as i32);
            buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(buffer).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            memset(((buffer) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < (((*(cmd)).msg).tx_len))) { break '__kf_loop_2; }
                    { let __old = count; let __nv = __old.wrapping_add(snprintf((buffer).wrapping_offset((count) as isize), ((((buf_size).wrapping_sub(count))) as u64), ((b"0x%02X \0".as_ptr()) as *const u8), (((*(buf).wrapping_offset((i) as isize))) as i32))); count = __nv; __nv };
                }
            }
            if ((count) == (((buf_size).wrapping_sub((1 as i32))))) {
                (*(buffer).wrapping_offset((count) as isize)) = (0 as u8);
                (0 as i32);
                kfree(((buffer) as *const core::ffi::c_void));
            } else {
                kfree(((buffer) as *const core::ffi::c_void));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_parse_sub_timing(mut mi_mode: *mut mi_mode_info, mut utils: *mut dsi_parser_utils) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ddic_mode: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_error: {
        rc = (0 as i32);
        rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"qcom,mdss-dsi-panel-framerate\0".as_ptr()) as *const u8), (((&raw mut (*(mi_mode)).timing_refresh_rate)) as *mut u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] failed to read qcom,mdss-dsi-panel-framerate, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_sub_timing\0".as_ptr()) as *const u8), (729 as i32), rc) };
            break '__lbl_error;
        }
        ddic_mode = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-ddic-mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if !(ddic_mode).is_null() {
            if (!((strcmp(ddic_mode, ((b"normal\0".as_ptr()) as *const u8))) != 0)) {
                (*(mi_mode)).ddic_mode = (0 as u32);
            } else {
                if (!((strcmp(ddic_mode, ((b"idle\0".as_ptr()) as *const u8))) != 0)) {
                    (*(mi_mode)).ddic_mode = (((1 as i32)) as u32);
                } else {
                    if (!((strcmp(ddic_mode, ((b"auto\0".as_ptr()) as *const u8))) != 0)) {
                        (*(mi_mode)).ddic_mode = (((2 as i32)) as u32);
                    } else {
                        if (!((strcmp(ddic_mode, ((b"qsync\0".as_ptr()) as *const u8))) != 0)) {
                            (*(mi_mode)).ddic_mode = (((3 as i32)) as u32);
                        } else {
                            if (!((strcmp(ddic_mode, ((b"diff\0".as_ptr()) as *const u8))) != 0)) {
                                (*(mi_mode)).ddic_mode = (((4 as i32)) as u32);
                            } else {
                                if (!((strcmp(ddic_mode, ((b"test\0".as_ptr()) as *const u8))) != 0)) {
                                    (*(mi_mode)).ddic_mode = (((5 as i32)) as u32);
                                } else {
                                    (0 as i32);
                                    (*(mi_mode)).ddic_mode = (0 as u32);
                                }
                            }
                        }
                    }
                }
            }
        } else {
            (0 as i32);
            (*(mi_mode)).ddic_mode = (0 as u32);
            (*(mi_mode)).sf_refresh_rate = (*(mi_mode)).timing_refresh_rate;
            (*(mi_mode)).ddic_min_refresh_rate = (*(mi_mode)).timing_refresh_rate;
        }
        if (((*(mi_mode)).ddic_mode) != ((0 as u32))) {
            rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-sf-framerate\0".as_ptr()) as *const u8), (((&raw mut (*(mi_mode)).sf_refresh_rate)) as *mut u32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] failed to read mi,mdss-dsi-sf-framerate, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_sub_timing\0".as_ptr()) as *const u8), (766 as i32), rc) };
                break '__lbl_error;
            }
            rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-ddic-min-framerate\0".as_ptr()) as *const u8), (((&raw mut (*(mi_mode)).ddic_min_refresh_rate)) as *mut u32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] failed to read mi,mdss-dsi-ddic-min-framerate, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_sub_timing\0".as_ptr()) as *const u8), (776 as i32), rc) };
                break '__lbl_error;
            }
        }
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 790
unsafe extern "C" fn mi_dsi_panel_parse_cmd_sets_update_sub(mut panel: *mut dsi_panel, mut mode: *mut dsi_display_mode, mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut length: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut arr_32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut arr: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut type1: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_error_free_arr_32: {
            rc = (0 as i32);
            j = (0 as i32);
            k = (0 as i32);
            length = (0 as u32);
            count = (0 as u32);
            size = (0 as u32);
            arr_32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
            type1 = ((1 as i32)).wrapping_neg();
            if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid arguments\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_cmd_sets_update_sub\0".as_ptr()) as *const u8), (806 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            arr = (((((*(utils)).get_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), (*((((&raw mut (cmd_set_update_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), (((((&raw mut (length))) as *mut u32)) as *mut i32))) as *const u32);
            if (!(!(arr).is_null())) {
                (0 as i32);
                return rc;
            }
            if (((length) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] syntax error\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_cmd_sets_update_sub\0".as_ptr()) as *const u8), (820 as i32), (*((((&raw mut (cmd_set_update_map))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (0 as i32);
            {
                j = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((151 as i32)))) { break '__kf_loop_1; }
                    if !(strstr((*((((&raw mut (cmd_set_update_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((j) as isize)))).is_null() {
                        type1 = j;
                        (0 as i32);
                        break '__kf_loop_1;
                    }
                }
            }
            if ((((type1) < ((0 as i32)))) || (((j) == ((151 as i32))))) {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            length = (({ let __a: u64 = ((length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
            size = ((((((length) as u64)).wrapping_mul((4u64)))) as u32);
            arr_32 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!(arr_32).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), (*((((&raw mut (cmd_set_update_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), arr_32, ((length) as u64));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] read failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_cmd_sets_update_sub\0".as_ptr()) as *const u8), (852 as i32), (*((((&raw mut (cmd_set_update_map))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
                break '__lbl_error_free_arr_32;
            }
            count = { let __a: u32 = length; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            size = ((((((count) as u64)).wrapping_mul((16u64)))) as u32);
            info = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut dsi_cmd_update_info);
            if (!(!(info).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error_free_arr_32;
            }
            (*((((&raw mut (*((*(mode)).priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((r#type) as isize)) = info;
            (*((((&raw mut (*((*(mode)).priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((r#type) as isize)) = count;
            {
                k = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = __old.wrapping_add((3 as i32)); k = __nv; __nv }; }
                    if !(((((k) as u32)) < (length))) { break '__kf_loop_2; }
                    (*(info)).r#type = ((type1) as u32);
                    (*(info)).mipi_address = (*(arr_32).wrapping_offset((k) as isize));
                    (*(info)).index = (*(arr_32).wrapping_offset((((k).wrapping_add((1 as i32)))) as isize));
                    (*(info)).length = (*(arr_32).wrapping_offset((((k).wrapping_add((2 as i32)))) as isize));
                    (0 as i32);
                    { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
                }
            }
        } // label: error_free_arr_32
        kfree(((arr_32) as *const core::ffi::c_void));
    } // label: error
    return rc;
    0 as i32
}

// source line 884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_parse_cmd_sets_update(mut panel: *mut dsi_panel, mut mode: *mut dsi_display_mode) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (((!(!(mode).is_null()))) || ((!(!((*(mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid arguments\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_cmd_sets_update\0".as_ptr()) as *const u8), (891 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((24 as i32)))) { break '__kf_loop_1; }
            rc = mi_dsi_panel_parse_cmd_sets_update_sub(panel, mode, ((i) as u32));
        }
    }
    return rc;
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_update_cmd_set(mut panel: *mut dsi_panel, mut mode: *mut dsi_display_mode, mut r#type: u32, mut info: *mut dsi_cmd_update_info, mut payload: *mut u8, mut size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut cmds: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    let mut count: u32 = 0 as u32;
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tx_len: u64 = 0 as u64;
    if (((((!(!(panel).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!((*(mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid panel or cur_mode params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_cmd_set\0".as_ptr()) as *const u8), (919 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(info).is_null()))) || ((!(!(payload).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid info or payload params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_cmd_set\0".as_ptr()) as *const u8), (924 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((r#type) != ((*(info)).r#type))) || (((size) != ((*(info)).length)))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] please check type(%d, %d) or update size(%d, %d)\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_cmd_set\0".as_ptr()) as *const u8), (930 as i32), r#type, (*(info)).r#type, (*(info)).length, size) };
        return ((22 as i32)).wrapping_neg();
    }
    cmds = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).cmds;
    count = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).count;
    if ((count) == ((0 as u32))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] No commands to be sent\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_cmd_set\0".as_ptr()) as *const u8), (938 as i32), (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            (0 as i32);
        }
    }
    if ((!(cmds).is_null()) && (((count) >= ((*(info)).index)))) {
        tx_buf = (((((*(cmds).wrapping_offset(((*(info)).index) as isize))).msg).tx_buf) as *mut u8);
        tx_len = (((*(cmds).wrapping_offset(((*(info)).index) as isize))).msg).tx_len;
        if ((((!(tx_buf).is_null()) && ((((((*(tx_buf).wrapping_offset(((0 as i32)) as isize))) as u32)) == ((*(info)).mipi_address))))) && (((tx_len) >= ((((*(info)).length) as u64))))) {
            memcpy(((((((tx_buf).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((payload) as *const core::ffi::c_void), (((*(info)).length) as u64));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < (tx_len))) { break '__kf_loop_2; }
                    (0 as i32);
                }
            }
        } else {
            if !(tx_buf).is_null() {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] %s mipi address(0x%02X != 0x%02X)\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_cmd_set\0".as_ptr()) as *const u8), (969 as i32), (*(panel)).r#type, (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)), (((*(tx_buf).wrapping_offset(((0 as i32)) as isize))) as i32), (*(info)).mipi_address) };
            } else {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] panel tx_buf is NULL pointer\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_cmd_set\0".as_ptr()) as *const u8), (973 as i32), (*(panel)).r#type) };
            }
            rc = ((22 as i32)).wrapping_neg();
        }
    } else {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] panel cmd[%s] index error\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_cmd_set\0".as_ptr()) as *const u8), (979 as i32), (*(panel)).r#type, (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_write_cmd_set(mut panel: *mut dsi_panel, mut cmd_sets: *mut dsi_panel_cmd_set) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut len: i64 = 0 as i64;
    let mut cmds: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    let mut count: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        i = (0 as i32);
        if (!(!(panel).is_null())) {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_cmd_set\0".as_ptr()) as *const u8), (996 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        cmds = (*(cmd_sets)).cmds;
        count = (*(cmd_sets)).count;
        state = (*(cmd_sets)).state;
        if ((count) == ((0 as u32))) {
            (0 as i32);
            break '__lbl_error;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
                (*(cmds)).ctrl_flags = (0 as u32);
                if ((state) == ((0 as u32))) {
                    { let __lp = ((&raw mut ((*(cmds)).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u16))); *__lp = __nv; __nv };
                }
                len = ((dsi_host_transfer_sub((*(panel)).host, cmds, ((0 as i32)) != 0)) as i64);
                if ((len) < ((0 as i64))) {
                    rc = ((len) as i32);
                    { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] failed to set cmds, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_cmd_set\0".as_ptr()) as *const u8), (1019 as i32), rc) };
                    break '__lbl_error;
                }
                if ((*(cmds)).post_wait_ms) != 0 {
                    usleep_range((((((*(cmds)).post_wait_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), (((((((*(cmds)).post_wait_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                }
                { let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old };
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_write_dsi_cmd_set(mut panel: *mut dsi_panel, mut r#type: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut tx_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: i32 = 0 as i32;
    let mut cmd_count: u32 = 0 as u32;
    let mut buf_count: i32 = 0 as i32;
    let mut cmds: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    let mut state: u32 = 0 as u32;
    let mut mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        i = (0 as i32);
        j = (0 as i32);
        tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buf_size = (1024 as i32);
        cmd_count = (0 as u32);
        buf_count = (1024 as i32);
        if (((((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || (((r#type) < ((0 as i32)))))) || (((r#type) >= ((151 as i32))))) {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd_set\0".as_ptr()) as *const u8), (1045 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buffer).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        mode = (*(panel)).cur_mode;
        cmds = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).cmds;
        cmd_count = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).count;
        state = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).state;
        if ((cmd_count) == ((0 as u32))) {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] No commands to be sent\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd_set\0".as_ptr()) as *const u8), (1063 as i32), (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
            rc = ((11 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (cmd_count))) { break '__kf_loop_1; }
                memset(((buffer) as *mut core::ffi::c_void), (0 as i32), ((buf_size) as u64));
                buf_count = snprintf(buffer, ((buf_size) as u64), ((b"%02zX\0".as_ptr()) as *const u8), ((*(cmds)).msg).tx_len);
                tx_buf = ((((*(cmds)).msg).tx_buf) as *mut u8);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u64)) < (((*(cmds)).msg).tx_len))) { break '__kf_loop_2; }
                        { let __old = buf_count; let __nv = __old.wrapping_add(snprintf((buffer).wrapping_offset((buf_count) as isize), ((((buf_size).wrapping_sub(buf_count))) as u64), ((b" %02X\0".as_ptr()) as *const u8), (((*(tx_buf).wrapping_offset((j) as isize))) as i32))); buf_count = __nv; __nv };
                    }
                }
                (0 as i32);
                { let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old };
            }
        }
        rc = dsi_panel_tx_cmd_set(panel, ((r#type) as u32), ((0 as i32)) != 0);
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    kfree(((buffer) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_show_dsi_cmd_set_type(mut panel: *mut dsi_panel, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut count: i64 = (0 as i64);
    let mut r#type: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_show_dsi_cmd_set_type\0".as_ptr()) as *const u8), (1102 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    count = ((snprintf(buf, size, ((b"%s: dsi cmd_set name\n\0".as_ptr()) as *const u8), ((b"id\0".as_ptr()) as *mut u8))) as i64);
    {
        r#type = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = r#type; let __nv = (__old).wrapping_add(1); r#type = __nv; __old }; }
            if !(((r#type) < ((151 as i32)))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"%02d: %s\n\0".as_ptr()) as *const u8), r#type, (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize)))) as i64)); count = __nv; __nv };
        }
    }
    return count;
}

// source line 1116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_update_doze_cmd_locked(mut panel: *mut dsi_panel, mut value: u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut cmd_update_index: u32 = (0 as u32);
    let mut cmd_update_count: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    if (((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || ((!(!((*((*(panel)).cur_mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_doze_cmd_locked\0".as_ptr()) as *const u8), (1126 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cur_mode = (*(panel)).cur_mode;
    cmd_update_index = (((8 as i32)) as u32);
    info = (*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((cmd_update_index) as isize));
    cmd_update_count = (*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((cmd_update_index) as isize));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (cmd_update_count))) { break '__kf_loop_1; }
            (0 as i32);
            mi_dsi_panel_update_cmd_set(panel, cur_mode, (((46 as i32)) as u32), info, (((&raw mut (value))) as *mut u8), (((1u64)) as u32));
            { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
        }
    }
    return rc;
}

// source line 1150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_doze_brightness(mut panel: *mut dsi_panel, mut doze_brightness: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    '__lbl_exit: {
        rc = (0 as i32);
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if (!(dsi_panel_initialized(panel))) {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] panel is not initialized!\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_doze_brightness\0".as_ptr()) as *const u8), (1159 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
        if is_hbm_fod_on(panel) {
            (*(mi_cfg)).last_doze_brightness = (*(mi_cfg)).doze_brightness;
            (*(mi_cfg)).doze_brightness = doze_brightness;
            (0 as i32);
        } else {
            if ((((((*(panel)).mi_cfg).panel_state) == ((1 as i32)))) || ((((*(mi_cfg)).doze_brightness) != (doze_brightness)))) {
                if ((((doze_brightness) == ((0 as u32)))) && ((((((*(panel)).power_mode) == ((1 as i32)))) || ((((*(panel)).power_mode) == ((2 as i32))))))) {
                    if ((((((*(mi_cfg)).sf_set_doze_brightness) as i32)) != 0) && ((((*(mi_cfg)).last_bl_level) > ((((150 as i32)) as u32))))) {
                        doze_brightness = (((1 as i32)) as u32);
                    } else {
                        doze_brightness = (((2 as i32)) as u32);
                    }
                }
                if ((doze_brightness) == ((((1 as i32)) as u32))) {
                    ((*(panel)).mi_cfg).panel_state = (2 as i32);
                    rc = dsi_panel_tx_cmd_set(panel, (((45 as i32)) as u32), ((0 as i32)) != 0);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] failed to send DOZE_HBM cmd, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_doze_brightness\0".as_ptr()) as *const u8), (1190 as i32), (*(panel)).r#type, rc) };
                    }
                } else {
                    if ((doze_brightness) == ((((2 as i32)) as u32))) {
                        ((*(panel)).mi_cfg).panel_state = (3 as i32);
                        rc = dsi_panel_tx_cmd_set(panel, (((46 as i32)) as u32), ((0 as i32)) != 0);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] failed to send DOZE_LBM cmd, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_doze_brightness\0".as_ptr()) as *const u8), (1199 as i32), (*(panel)).r#type, rc) };
                        }
                    }
                }
                (*(mi_cfg)).last_doze_brightness = (*(mi_cfg)).doze_brightness;
                (*(mi_cfg)).doze_brightness = doze_brightness;
                (0 as i32);
                if (((((((*(panel)).panel_mode) == ((((1 as i32)) as u32)))) && (((((*(mi_cfg)).aod_enter_flags) as i32)) != 0))) && (((((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32))))))) {
                    dsi_panel_video_mode_post_aod_locked(panel);
                }
            } else {
                (0 as i32);
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_get_doze_brightness(mut panel: *mut dsi_panel, mut doze_brightness: *mut u32) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_doze_brightness\0".as_ptr()) as *const u8), (1229 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(doze_brightness)) = (*(mi_cfg)).doze_brightness;
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_get_brightness(mut panel: *mut dsi_panel, mut brightness: *mut u32) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_brightness\0".as_ptr()) as *const u8), (1248 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(brightness)) = (*(mi_cfg)).last_bl_level;
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_write_dsi_cmd(mut panel: *mut dsi_panel, mut ctl: *mut dsi_cmd_rw_ctl) -> i32 {
    let mut cmd_sets: dsi_panel_cmd_set = core::mem::zeroed::<dsi_panel_cmd_set>();
    let mut packet_count: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit_unlock: {
        '__lbl_exit_free1: {
            '__lbl_exit_free2: {
                cmd_sets = { let mut __init: dsi_panel_cmd_set = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
                packet_count = (0 as u32);
                rc = (0 as i32);
                mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
                if (((!(!(panel).is_null()))) || ((!((*(panel)).panel_initialized)))) {
                    { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] Panel not initialized!\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd\0".as_ptr()) as *const u8), (1272 as i32)) };
                    rc = ((11 as i32)).wrapping_neg();
                    break '__lbl_exit_unlock;
                }
                if (((!(((*(ctl)).tx_len) != 0))) || ((!(!((*(ctl)).tx_ptr).is_null())))) {
                    { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd\0".as_ptr()) as *const u8), (1278 as i32), (*(panel)).r#type) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit_unlock;
                }
                rc = dsi_panel_get_cmd_pkt_count((((*(ctl)).tx_ptr) as *const u8), (*(ctl)).tx_len, (((&raw mut (packet_count))) as *mut u32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] write dsi commands failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd\0".as_ptr()) as *const u8), (1287 as i32), (*(panel)).r#type, rc) };
                    break '__lbl_exit_unlock;
                }
                (0 as i32);
                rc = dsi_panel_alloc_cmd_packets((((&raw mut (cmd_sets))) as *mut dsi_panel_cmd_set), packet_count);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] failed to allocate cmd packets, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd\0".as_ptr()) as *const u8), (1296 as i32), (*(panel)).r#type, rc) };
                    break '__lbl_exit_unlock;
                }
                rc = dsi_panel_create_cmd_packets((((*(ctl)).tx_ptr) as *const u8), (*(ctl)).tx_len, packet_count, (cmd_sets).cmds);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] failed to create cmd packets, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd\0".as_ptr()) as *const u8), (1304 as i32), (*(panel)).r#type, rc) };
                    break '__lbl_exit_free1;
                }
                if (((((*(ctl)).tx_state) as i32)) == ((0 as i32))) {
                    (cmd_sets).state = (0 as u32);
                } else {
                    if (((((*(ctl)).tx_state) as i32)) == ((1 as i32))) {
                        (cmd_sets).state = (((1 as i32)) as u32);
                    } else {
                        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] command state unrecognized\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd\0".as_ptr()) as *const u8), (1313 as i32), (*(panel)).r#type) };
                        break '__lbl_exit_free1;
                    }
                }
                rc = mi_dsi_panel_write_cmd_set(panel, (((&raw mut (cmd_sets))) as *mut dsi_panel_cmd_set));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] failed to send cmds, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_write_dsi_cmd\0".as_ptr()) as *const u8), (1320 as i32), (*(panel)).r#type, rc) };
                    break '__lbl_exit_free2;
                }
            } // label: exit_free2
            if ((((*(ctl)).tx_len) != 0) && (!((*(ctl)).tx_ptr).is_null())) {
                dsi_panel_destroy_cmd_packets((((&raw mut (cmd_sets))) as *mut dsi_panel_cmd_set));
            }
        } // label: exit_free1
        if ((((*(ctl)).tx_len) != 0) && (!((*(ctl)).tx_ptr).is_null())) {
            dsi_panel_dealloc_cmd_packets((((&raw mut (cmd_sets))) as *mut dsi_panel_cmd_set));
        }
    } // label: exit_unlock
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_brightness_clone(mut panel: *mut dsi_panel, mut brightness_clone: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut disp_id: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_brightness_clone\0".as_ptr()) as *const u8), (1343 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if ((brightness_clone) > ((*(mi_cfg)).max_brightness_clone)) {
        brightness_clone = (*(mi_cfg)).max_brightness_clone;
    }
    atomic_set((((&raw mut (*(mi_cfg)).brightness_clone)) as *mut atomic_t), ((brightness_clone) as i32));
    disp_id = mi_get_disp_id((*(panel)).r#type);
    mi_disp_feature_event_notify_by_type(disp_id, (((5 as i32)) as u32), (((4u64)) as u32), ((atomic_read((((((&raw mut (*(mi_cfg)).brightness_clone)) as *mut atomic_t)) as *const atomic_t))) as u64));
    return rc;
}

// source line 1362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_get_brightness_clone(mut panel: *mut dsi_panel, mut brightness_clone: *mut u32) -> i32 {
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_brightness_clone\0".as_ptr()) as *const u8), (1366 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(brightness_clone)) = ((atomic_read((((((&raw mut ((*(panel)).mi_cfg).brightness_clone)) as *mut atomic_t)) as *const atomic_t))) as u32);
    return (0 as i32);
}

// source line 1375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_get_max_brightness_clone(mut panel: *mut dsi_panel, mut max_brightness_clone: *mut u32) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_max_brightness_clone\0".as_ptr()) as *const u8), (1381 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(max_brightness_clone)) = (*(mi_cfg)).max_brightness_clone;
    return (0 as i32);
}

// source line 1391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_update_backlight_in_aod(mut panel: *mut dsi_panel, mut restore_backlight: bool) {
    let mut bl_lvl: i32 = (0 as i32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    let mut dsi: *mut mipi_dsi_device = (((&raw mut (*(panel)).mipi_device)) as *mut mipi_dsi_device);
    if restore_backlight {
        bl_lvl = (((*(mi_cfg)).last_bl_level) as i32);
    } else {
        match (((*(mi_cfg)).doze_brightness) as i128) {
            1 => '__kf_sw_1: {
                bl_lvl = (*(mi_cfg)).doze_hbm_dbv_level;
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                bl_lvl = (*(mi_cfg)).doze_lbm_dbv_level;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return;
            },
        }
    }
    (0 as i32);
    if ((*(panel)).bl_config).bl_inverted_dbv {
        bl_lvl = ((((((bl_lvl) & ((255 as i32)))) << (((8 as i32)) as u32))) | (((bl_lvl) >> (((8 as i32)) as u32))));
    }
    mipi_dsi_dcs_set_display_brightness(dsi, ((bl_lvl) as u16));
    return;
}

// source line 1421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_update_51_mipi_cmd(mut panel: *mut dsi_panel, mut r#type: u32, mut bl_lvl: i32) -> i32 {
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut cmd_update_index: u32 = (0 as u32);
    let mut cmd_update_count: u32 = (0 as u32);
    let mut bl_buf: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut j: i32 = (0 as i32);
    let mut size: i32 = (2 as i32);
    if (((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || ((!(!((*((*(panel)).cur_mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_update_51_mipi_cmd\0".as_ptr()) as *const u8), (1433 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cur_mode = (*(panel)).cur_mode;
    (0 as i32);
    (*((((&raw mut (bl_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((bl_lvl) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*((((&raw mut (bl_buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((bl_lvl) & ((255 as i32)))) as u8);
    size = (2 as i32);
    match ((r#type) as i128) {
        18 => '__kf_sw_1: {
            cmd_update_index = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            cmd_update_index = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            cmd_update_index = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        45 => '__kf_sw_1: {
            cmd_update_index = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            cmd_update_index = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] unsupport cmd %s\n\0".as_ptr()) as *const u8), ((b"mi_dsi_update_51_mipi_cmd\0".as_ptr()) as *const u8), (1463 as i32), (*(panel)).r#type, (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    info = (*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((cmd_update_index) as isize));
    cmd_update_count = (*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((cmd_update_index) as isize));
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < (cmd_update_count))) { break '__kf_loop_2; }
            (0 as i32);
            if ((!(info).is_null()) && ((((*(info)).mipi_address) != ((((81 as i32)) as u32))))) {
                (0 as i32);
                { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
                continue '__kf_loop_2;
            } else {
                mi_dsi_panel_update_cmd_set(panel, cur_mode, r#type, info, (((&raw mut (bl_buf))) as *mut u8), ((size) as u32));
                break '__kf_loop_2;
            }
        }
    }
    return (0 as i32);
}

// source line 1494
unsafe extern "C" fn mi_dsi_send_flat_sync_with_te_locked(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    (0 as i32);
    return rc;
}

// source line 1519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_csc_by_temper_comp(mut panel: *mut dsi_panel, mut temp_val: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_csc_by_temper_comp\0".as_ptr()) as *const u8), (1523 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = mi_dsi_panel_csc_by_temper_comp_locked(panel, temp_val);
    if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32))) {
        rc = mi_dsi_panel_nova_csc_by_temper_comp_locked(panel, temp_val);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 1536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_csc_by_temper_comp_locked(mut panel: *mut dsi_panel, mut temp_val: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut real_temp_val: i32 = temp_val;
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_csc_by_temper_comp_locked\0".as_ptr()) as *const u8), (1543 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if ((((((mi_get_panel_id_by_dsi_panel(panel)) != ((((3 as i32)) as u32)))) && (((mi_get_panel_id_by_dsi_panel(panel)) != ((((1 as i32)) as u32)))))) && (((mi_get_panel_id_by_dsi_panel(panel)) != ((((6 as i32)) as u32))))) {
        return rc;
    }
    if ((((((*(panel)).id_config).build_id) as i32)) < ((32 as i32))) {
        rc = dsi_panel_tx_cmd_set(panel, (((85 as i32)) as u32), ((0 as i32)) != 0);
        return rc;
    }
    if ((temp_val) < ((32 as i32))) {
        rc = dsi_panel_tx_cmd_set(panel, (((85 as i32)) as u32), ((0 as i32)) != 0);
    } else {
        if ((((temp_val) >= ((32 as i32)))) && (((temp_val) < ((36 as i32))))) {
            rc = dsi_panel_tx_cmd_set(panel, (((87 as i32)) as u32), ((0 as i32)) != 0);
        } else {
            if ((((temp_val) >= ((36 as i32)))) && (((temp_val) < ((40 as i32))))) {
                rc = dsi_panel_tx_cmd_set(panel, (((88 as i32)) as u32), ((0 as i32)) != 0);
            } else {
                if ((((((((((mi_get_panel_id_by_dsi_panel(panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((1 as i32)) as u32)))))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((6 as i32)) as u32)))))) && (((temp_val) >= ((40 as i32)))))) && (((temp_val) < ((45 as i32))))) {
                    rc = dsi_panel_tx_cmd_set(panel, (((89 as i32)) as u32), ((0 as i32)) != 0);
                } else {
                    if ((((((((mi_get_panel_id_by_dsi_panel(panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((1 as i32)) as u32)))))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((6 as i32)) as u32)))))) && (((temp_val) >= ((45 as i32))))) {
                        rc = dsi_panel_tx_cmd_set(panel, (((90 as i32)) as u32), ((0 as i32)) != 0);
                    } else {
                        rc = dsi_panel_tx_cmd_set(panel, (((89 as i32)) as u32), ((0 as i32)) != 0);
                    }
                }
            }
        }
    }
    (*(mi_cfg)).real_dbi_state = real_temp_val;
    return rc;
}

// source line 1593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_gamma_by_temper_comp(mut panel: *mut dsi_panel, mut temp_val: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_gamma_by_temper_comp\0".as_ptr()) as *const u8), (1597 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = mi_dsi_panel_gamma_by_temper_comp_locked(panel, temp_val);
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 1606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_gamma_by_temper_comp_locked(mut panel: *mut dsi_panel, mut temp_val: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut real_temp_val: i32 = temp_val;
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_gamma_by_temper_comp_locked\0".as_ptr()) as *const u8), (1613 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if ((temp_val) < ((27 as i32))) {
        rc = dsi_panel_tx_cmd_set(panel, (((139 as i32)) as u32), ((0 as i32)) != 0);
    } else {
        if ((((temp_val) >= ((28 as i32)))) && (((temp_val) < ((32 as i32))))) {
            rc = dsi_panel_tx_cmd_set(panel, (((140 as i32)) as u32), ((0 as i32)) != 0);
        } else {
            if ((((temp_val) >= ((33 as i32)))) && (((temp_val) < ((38 as i32))))) {
                rc = dsi_panel_tx_cmd_set(panel, (((141 as i32)) as u32), ((0 as i32)) != 0);
            } else {
                if ((((temp_val) >= ((39 as i32)))) && (((temp_val) < ((42 as i32))))) {
                    rc = dsi_panel_tx_cmd_set(panel, (((142 as i32)) as u32), ((0 as i32)) != 0);
                } else {
                    if ((((temp_val) >= ((43 as i32)))) && (((temp_val) < ((45 as i32))))) {
                        rc = dsi_panel_tx_cmd_set(panel, (((143 as i32)) as u32), ((0 as i32)) != 0);
                    } else {
                        rc = dsi_panel_tx_cmd_set(panel, (((143 as i32)) as u32), ((0 as i32)) != 0);
                    }
                }
            }
        }
    }
    (*(mi_cfg)).real_dbi_state = real_temp_val;
    return rc;
}

// source line 1649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_nova_csc_by_temper_comp_locked(mut panel: *mut dsi_panel, mut temp_val: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut real_temp_val: i32 = temp_val;
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_nova_csc_by_temper_comp_locked\0".as_ptr()) as *const u8), (1656 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if ((mi_get_panel_id_by_dsi_panel(panel)) != ((((7 as i32)) as u32))) {
        return rc;
    }
    if ((temp_val) < ((26 as i32))) {
        rc = dsi_panel_tx_cmd_set(panel, (((85 as i32)) as u32), ((0 as i32)) != 0);
    } else {
        if ((((temp_val) >= ((26 as i32)))) && (((temp_val) < ((28 as i32))))) {
            rc = dsi_panel_tx_cmd_set(panel, (((144 as i32)) as u32), ((0 as i32)) != 0);
        } else {
            if ((((temp_val) >= ((28 as i32)))) && (((temp_val) < ((30 as i32))))) {
                rc = dsi_panel_tx_cmd_set(panel, (((145 as i32)) as u32), ((0 as i32)) != 0);
            } else {
                if ((((temp_val) >= ((30 as i32)))) && (((temp_val) < ((32 as i32))))) {
                    rc = dsi_panel_tx_cmd_set(panel, (((146 as i32)) as u32), ((0 as i32)) != 0);
                } else {
                    if ((((temp_val) >= ((32 as i32)))) && (((temp_val) < ((34 as i32))))) {
                        rc = dsi_panel_tx_cmd_set(panel, (((147 as i32)) as u32), ((0 as i32)) != 0);
                    } else {
                        if ((((temp_val) >= ((34 as i32)))) && (((temp_val) < ((36 as i32))))) {
                            rc = dsi_panel_tx_cmd_set(panel, (((148 as i32)) as u32), ((0 as i32)) != 0);
                        } else {
                            if ((((temp_val) >= ((36 as i32)))) && (((temp_val) < ((38 as i32))))) {
                                rc = dsi_panel_tx_cmd_set(panel, (((149 as i32)) as u32), ((0 as i32)) != 0);
                            } else {
                                if ((((temp_val) >= ((38 as i32)))) && (((temp_val) < ((40 as i32))))) {
                                    rc = dsi_panel_tx_cmd_set(panel, (((150 as i32)) as u32), ((0 as i32)) != 0);
                                } else {
                                    rc = dsi_panel_tx_cmd_set(panel, (((89 as i32)) as u32), ((0 as i32)) != 0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (*(mi_cfg)).real_dbi_state = real_temp_val;
    return rc;
}

// source line 1705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_dbi_by_temp(mut panel: *mut dsi_panel, mut temp_val: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_dbi_by_temp\0".as_ptr()) as *const u8), (1710 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 1722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_round_corner_locked(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_round_corner_locked\0".as_ptr()) as *const u8), (1727 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(panel)).mi_cfg).ddic_round_corner_enabled {
        if enable {
            rc = dsi_panel_tx_cmd_set(panel, (((60 as i32)) as u32), ((0 as i32)) != 0);
        } else {
            rc = dsi_panel_tx_cmd_set(panel, (((61 as i32)) as u32), ((0 as i32)) != 0);
        }
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] failed to send ROUND_CORNER(%s) cmds, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_round_corner_locked\0".as_ptr()) as *const u8), (1742 as i32), (*(panel)).r#type, (if (((enable) as i32)) != 0 { ((b"On\0".as_ptr()) as *mut u8) } else { ((b"Off\0".as_ptr()) as *mut u8) }), rc) };
        }
    } else {
        (0 as i32);
    }
    return rc;
}

// source line 1751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_round_corner(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_round_corner\0".as_ptr()) as *const u8), (1756 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = mi_dsi_panel_set_round_corner_locked(panel, enable);
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 1769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_fp_unlock_state(mut panel: *mut dsi_panel, mut fp_unlock_value: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut update_bl: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        update_bl = (0 as i32);
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if ((((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((1 as i32)) as u32)))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((2 as i32)) as u32)))))) && (((fp_unlock_value) == ((((2 as i32)) as u32))))) {
            ((*(panel)).mi_cfg).fp_unlock_success = ((1 as i32)) != 0;
        }
        if (!(dsi_panel_initialized(panel))) {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] panel is not initialized!\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_fp_unlock_state\0".as_ptr()) as *const u8), (1782 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((((((((*(panel)).power_mode) == ((1 as i32)))) || ((((*(panel)).power_mode) == ((2 as i32)))))) && ((!((((*(panel)).mi_cfg).fullscreen_aod_status) != 0))))) && (((fp_unlock_value) == ((((2 as i32)) as u32))))) {
            if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
                if ((((*(panel)).mi_cfg).last_no_zero_bl_level) < ((((207 as i32)) as u32))) {
                    mi_dsi_update_51_mipi_cmd(panel, (((18 as i32)) as u32), update_bl);
                    if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
                        mi_dsi_update_switch_cmd_O3(panel, (((1 as i32)) as u32), (((18 as i32)) as u32));
                    }
                    rc = dsi_panel_tx_cmd_set(panel, (((18 as i32)) as u32), ((0 as i32)) != 0);
                }
            } else {
                if ((((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((1 as i32)) as u32)))))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((2 as i32)) as u32))))) {
                    if ((((*(panel)).mi_cfg).last_no_zero_bl_level) < ((((412 as i32)) as u32))) {
                        mi_dsi_update_51_mipi_cmd(panel, (((18 as i32)) as u32), update_bl);
                        rc = dsi_panel_tx_cmd_set(panel, (((18 as i32)) as u32), ((0 as i32)) != 0);
                    }
                }
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_dc_mode(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_dc_mode\0".as_ptr()) as *const u8), (1831 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    rc = mi_dsi_panel_set_dc_mode_locked(panel, enable);
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
}

// source line 1843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_dc_mode_locked(mut panel: *mut dsi_panel, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_dc_mode_locked\0".as_ptr()) as *const u8), (1849 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if (*(mi_cfg)).dc_feature_enable {
        if enable {
            rc = dsi_panel_tx_cmd_set(panel, (((57 as i32)) as u32), ((0 as i32)) != 0);
            (*(mi_cfg)).real_dc_state = (((1 as i32)) as u32);
        } else {
            rc = dsi_panel_tx_cmd_set(panel, (((58 as i32)) as u32), ((0 as i32)) != 0);
            (*(mi_cfg)).real_dc_state = (0 as u32);
        }
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] failed to set DC mode: %d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_dc_mode_locked\0".as_ptr()) as *const u8), (1867 as i32), ((enable) as i32)) };
        } else {
            (0 as i32);
        }
    } else {
        (0 as i32);
    }
    return rc;
}

// source line 1878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_need_tx_or_rx_cmd(mut feature_id: u32) -> bool {
    match ((feature_id) as i128) {
        10 | 13 | 35 => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
    }
    false
}

// source line 1890
unsafe extern "C" fn mi_dsi_panel_update_lhbm_param_O10U_PA(mut panel: *mut dsi_panel, mut r#type: u32, mut bl_lvl: i32) -> i32 {
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut cmd_update_index: u32 = (0 as u32);
    let mut cmd_update_count: u32 = (0 as u32);
    let mut bl_index: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    let mut tmp: u32 = 0 as u32;
    let mut d1_reg_buf: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((36 as i32)) as u8);
__init[1] = (((192 as i32)) as u8);
__init[2] = (((34 as i32)) as u8);
__init[3] = (((8 as i32)) as u8);
__init[4] = (((41 as i32)) as u8);
__init[5] = (((172 as i32)) as u8);
__init };
    if (((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || ((!(!((*((*(panel)).cur_mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_lhbm_param_O10U_PA\0".as_ptr()) as *const u8), (1903 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(panel)).mi_cfg).read_lhbm_gamma_success)) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] read_lhbm_gamma failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_lhbm_param_O10U_PA\0".as_ptr()) as *const u8), (1908 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((0 as i32)) <= (bl_lvl))) && (((bl_lvl) < ((4545 as i32))))) {
        bl_index = (0 as u8);
    } else {
        if ((bl_lvl) < ((7584 as i32))) {
            bl_index = (((1 as i32)) as u8);
        } else {
            if ((bl_lvl) < ((8875 as i32))) {
                bl_index = (((2 as i32)) as u8);
            } else {
                if ((bl_lvl) < ((11025 as i32))) {
                    bl_index = (((3 as i32)) as u8);
                } else {
                    if ((bl_lvl) < ((11124 as i32))) {
                        bl_index = (((4 as i32)) as u8);
                    } else {
                        if ((bl_lvl) < ((11223 as i32))) {
                            bl_index = (((5 as i32)) as u8);
                        } else {
                            if ((bl_lvl) < ((11322 as i32))) {
                                bl_index = (((6 as i32)) as u8);
                            } else {
                                if ((bl_lvl) < ((11421 as i32))) {
                                    bl_index = (((7 as i32)) as u8);
                                } else {
                                    if ((bl_lvl) < ((11520 as i32))) {
                                        bl_index = (((8 as i32)) as u8);
                                    } else {
                                        if ((bl_lvl) < ((11619 as i32))) {
                                            bl_index = (((9 as i32)) as u8);
                                        } else {
                                            if ((bl_lvl) < ((11717 as i32))) {
                                                bl_index = (((10 as i32)) as u8);
                                            } else {
                                                if ((bl_lvl) < ((11816 as i32))) {
                                                    bl_index = (((11 as i32)) as u8);
                                                } else {
                                                    if ((bl_lvl) < ((11915 as i32))) {
                                                        bl_index = (((12 as i32)) as u8);
                                                    } else {
                                                        if ((bl_lvl) < ((12014 as i32))) {
                                                            bl_index = (((13 as i32)) as u8);
                                                        } else {
                                                            if ((bl_lvl) < ((12113 as i32))) {
                                                                bl_index = (((14 as i32)) as u8);
                                                            } else {
                                                                if ((bl_lvl) < ((12212 as i32))) {
                                                                    bl_index = (((15 as i32)) as u8);
                                                                } else {
                                                                    if ((bl_lvl) < ((12311 as i32))) {
                                                                        bl_index = (((16 as i32)) as u8);
                                                                    } else {
                                                                        if ((bl_lvl) < ((12410 as i32))) {
                                                                            bl_index = (((17 as i32)) as u8);
                                                                        } else {
                                                                            if ((bl_lvl) < ((12508 as i32))) {
                                                                                bl_index = (((18 as i32)) as u8);
                                                                            } else {
                                                                                if ((bl_lvl) < ((12607 as i32))) {
                                                                                    bl_index = (((19 as i32)) as u8);
                                                                                } else {
                                                                                    if ((bl_lvl) < ((12706 as i32))) {
                                                                                        bl_index = (((20 as i32)) as u8);
                                                                                    } else {
                                                                                        if ((bl_lvl) < ((12805 as i32))) {
                                                                                            bl_index = (((21 as i32)) as u8);
                                                                                        } else {
                                                                                            if ((bl_lvl) < ((12904 as i32))) {
                                                                                                bl_index = (((22 as i32)) as u8);
                                                                                            } else {
                                                                                                if ((bl_lvl) < ((13003 as i32))) {
                                                                                                    bl_index = (((23 as i32)) as u8);
                                                                                                } else {
                                                                                                    if ((bl_lvl) < ((13102 as i32))) {
                                                                                                        bl_index = (((24 as i32)) as u8);
                                                                                                    } else {
                                                                                                        if ((bl_lvl) < ((13200 as i32))) {
                                                                                                            bl_index = (((25 as i32)) as u8);
                                                                                                        } else {
                                                                                                            if ((bl_lvl) <= ((16383 as i32))) {
                                                                                                                bl_index = (((26 as i32)) as u8);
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
    match ((r#type) as i128) {
        130 => '__kf_sw_1: {
            cmd_update_index = (((19 as i32)) as u32);
            memcpy((((((((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(panel)).mi_cfg).lhbm_rgb_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (6 as u64));
            {
                i = (((1 as i32)) as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
                    tmp = (({ let __a: i32 = (((((((((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))).wrapping_mul((4 as i32)))).wrapping_mul((*((((&raw const (lhbm_o10u_white_high_ratio_pa))) as *const i32)).wrapping_offset((bl_index) as isize)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = ((((((tmp) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((tmp) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            break '__kf_sw_1;
        },
        132 => '__kf_sw_1: {
            cmd_update_index = (((21 as i32)) as u32);
            memcpy((((((((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(panel)).mi_cfg).lhbm_rgb_param)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (6 as u64));
            {
                i = (((1 as i32)) as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_3; }
                    tmp = (({ let __a: i32 = (((((((((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))).wrapping_mul((4 as i32)))).wrapping_mul((*((((&raw const (lhbm_o10u_white_low_ratio_pa))) as *const i32)).wrapping_offset((bl_index) as isize)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = ((((((tmp) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((tmp) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            break '__kf_sw_1;
        },
        131 => '__kf_sw_1: {
            cmd_update_index = (((20 as i32)) as u32);
            memcpy((((((((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(panel)).mi_cfg).lhbm_rgb_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (6 as u64));
            {
                i = (((1 as i32)) as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_4; }
                    tmp = (({ let __a: i32 = (((((((((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))).wrapping_mul((4 as i32)))).wrapping_mul((*((((&raw const (lhbm_o10u_white_high_ratio_pa))) as *const i32)).wrapping_offset((bl_index) as isize)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = ((((((tmp) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((tmp) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            break '__kf_sw_1;
        },
        133 => '__kf_sw_1: {
            cmd_update_index = (((22 as i32)) as u32);
            memcpy((((((((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(panel)).mi_cfg).lhbm_rgb_param)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (6 as u64));
            {
                i = (((1 as i32)) as u8);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_5; }
                    tmp = (({ let __a: i32 = (((((((((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))).wrapping_mul((4 as i32)))).wrapping_mul((*((((&raw const (lhbm_o10u_white_low_ratio_pa))) as *const i32)).wrapping_offset((bl_index) as isize)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = ((((((tmp) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((tmp) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] unsupport cmd %s\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_lhbm_param_O10U_PA\0".as_ptr()) as *const u8), (2018 as i32), (*(panel)).r#type, (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    priv_info = (*((*(panel)).cur_mode)).priv_info;
    info = (*((((&raw mut (*(priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((cmd_update_index) as isize));
    cmd_update_count = (*((((&raw mut (*(priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((cmd_update_index) as isize));
    {
        i = (0 as u8);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (cmd_update_count))) { break '__kf_loop_6; }
            if !(info).is_null() {
                (0 as i32);
                if (((*(info)).mipi_address) == ((((209 as i32)) as u32))) {
                    mi_dsi_panel_update_cmd_set(panel, (*(panel)).cur_mode, r#type, info, (((&raw mut (d1_reg_buf))) as *mut u8), (((6u64)) as u32));
                }
                { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 2044
unsafe extern "C" fn mi_dsi_panel_update_lhbm_param_O10U_PB(mut panel: *mut dsi_panel, mut r#type: u32, mut bl_lvl: i32) -> i32 {
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut cmd_update_index: u32 = (0 as u32);
    let mut cmd_update_count: u32 = (0 as u32);
    let mut bl_index: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    let mut tmp: u32 = 0 as u32;
    let mut d1_reg_buf: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((38 as i32)) as u8);
__init[1] = (((196 as i32)) as u8);
__init[2] = (((36 as i32)) as u8);
__init[3] = (((16 as i32)) as u8);
__init[4] = (((44 as i32)) as u8);
__init[5] = (((74 as i32)) as u8);
__init };
    if (((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || ((!(!((*((*(panel)).cur_mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_lhbm_param_O10U_PB\0".as_ptr()) as *const u8), (2057 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(panel)).mi_cfg).read_lhbm_gamma_success)) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] read_lhbm_gamma failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_lhbm_param_O10U_PB\0".as_ptr()) as *const u8), (2062 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((0 as i32)) <= (bl_lvl))) && (((bl_lvl) <= ((1080 as i32))))) {
        bl_index = (0 as u8);
    } else {
        if ((bl_lvl) <= ((1491 as i32))) {
            bl_index = (((1 as i32)) as u8);
        } else {
            if ((bl_lvl) <= ((1901 as i32))) {
                bl_index = (((2 as i32)) as u8);
            } else {
                if ((bl_lvl) <= ((2311 as i32))) {
                    bl_index = (((3 as i32)) as u8);
                } else {
                    if ((bl_lvl) <= ((2721 as i32))) {
                        bl_index = (((4 as i32)) as u8);
                    } else {
                        if ((bl_lvl) <= ((3503 as i32))) {
                            bl_index = (((5 as i32)) as u8);
                        } else {
                            if ((bl_lvl) <= ((4284 as i32))) {
                                bl_index = (((6 as i32)) as u8);
                            } else {
                                if ((bl_lvl) <= ((5066 as i32))) {
                                    bl_index = (((7 as i32)) as u8);
                                } else {
                                    if ((bl_lvl) <= ((5847 as i32))) {
                                        bl_index = (((8 as i32)) as u8);
                                    } else {
                                        if ((bl_lvl) <= ((6629 as i32))) {
                                            bl_index = (((9 as i32)) as u8);
                                        } else {
                                            if ((bl_lvl) <= ((7410 as i32))) {
                                                bl_index = (((10 as i32)) as u8);
                                            } else {
                                                if ((bl_lvl) <= ((8191 as i32))) {
                                                    bl_index = (((11 as i32)) as u8);
                                                } else {
                                                    if ((bl_lvl) <= ((9559 as i32))) {
                                                        bl_index = (((12 as i32)) as u8);
                                                    } else {
                                                        if ((bl_lvl) <= ((10926 as i32))) {
                                                            bl_index = (((13 as i32)) as u8);
                                                        } else {
                                                            if ((bl_lvl) <= ((11046 as i32))) {
                                                                bl_index = (((14 as i32)) as u8);
                                                            } else {
                                                                if ((bl_lvl) <= ((11166 as i32))) {
                                                                    bl_index = (((15 as i32)) as u8);
                                                                } else {
                                                                    if ((bl_lvl) <= ((11286 as i32))) {
                                                                        bl_index = (((16 as i32)) as u8);
                                                                    } else {
                                                                        if ((bl_lvl) <= ((11405 as i32))) {
                                                                            bl_index = (((17 as i32)) as u8);
                                                                        } else {
                                                                            if ((bl_lvl) <= ((11525 as i32))) {
                                                                                bl_index = (((18 as i32)) as u8);
                                                                            } else {
                                                                                if ((bl_lvl) <= ((11645 as i32))) {
                                                                                    bl_index = (((19 as i32)) as u8);
                                                                                } else {
                                                                                    if ((bl_lvl) <= ((11764 as i32))) {
                                                                                        bl_index = (((20 as i32)) as u8);
                                                                                    } else {
                                                                                        if ((bl_lvl) <= ((11884 as i32))) {
                                                                                            bl_index = (((21 as i32)) as u8);
                                                                                        } else {
                                                                                            if ((bl_lvl) <= ((12004 as i32))) {
                                                                                                bl_index = (((22 as i32)) as u8);
                                                                                            } else {
                                                                                                if ((bl_lvl) <= ((12123 as i32))) {
                                                                                                    bl_index = (((23 as i32)) as u8);
                                                                                                } else {
                                                                                                    if ((bl_lvl) <= ((12243 as i32))) {
                                                                                                        bl_index = (((24 as i32)) as u8);
                                                                                                    } else {
                                                                                                        if ((bl_lvl) <= ((12363 as i32))) {
                                                                                                            bl_index = (((25 as i32)) as u8);
                                                                                                        } else {
                                                                                                            if ((bl_lvl) <= ((12482 as i32))) {
                                                                                                                bl_index = (((26 as i32)) as u8);
                                                                                                            } else {
                                                                                                                if ((bl_lvl) <= ((12602 as i32))) {
                                                                                                                    bl_index = (((27 as i32)) as u8);
                                                                                                                } else {
                                                                                                                    if ((bl_lvl) <= ((12722 as i32))) {
                                                                                                                        bl_index = (((28 as i32)) as u8);
                                                                                                                    } else {
                                                                                                                        if ((bl_lvl) <= ((12841 as i32))) {
                                                                                                                            bl_index = (((29 as i32)) as u8);
                                                                                                                        } else {
                                                                                                                            if ((bl_lvl) <= ((12961 as i32))) {
                                                                                                                                bl_index = (((30 as i32)) as u8);
                                                                                                                            } else {
                                                                                                                                if ((bl_lvl) <= ((13081 as i32))) {
                                                                                                                                    bl_index = (((31 as i32)) as u8);
                                                                                                                                } else {
                                                                                                                                    if ((bl_lvl) <= ((4095 as i32))) {
                                                                                                                                        bl_index = (((32 as i32)) as u8);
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
                        }
                    }
                }
            }
        }
    }
    match ((r#type) as i128) {
        130 => '__kf_sw_1: {
            cmd_update_index = (((19 as i32)) as u32);
            memcpy((((((((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(panel)).mi_cfg).lhbm_rgb_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (6 as u64));
            {
                i = (((1 as i32)) as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
                    tmp = (({ let __a: i32 = (((((((((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))).wrapping_mul((4 as i32)))).wrapping_mul((*((((((((&raw const (lhbm_o10u_white_high_ratio_pb))) as *mut [i32; 33])).wrapping_offset(({ let __a: i32 = ((((i) as i32)).wrapping_sub((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *const i32)).wrapping_offset((bl_index) as isize)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = ((((((tmp) >> (((8 as i32)) as u32))) & ((((63 as i32)) as u32)))) as u8);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((tmp) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            break '__kf_sw_1;
        },
        132 => '__kf_sw_1: {
            cmd_update_index = (((21 as i32)) as u32);
            memcpy((((((((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(panel)).mi_cfg).lhbm_rgb_param)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (6 as u64));
            {
                i = (((1 as i32)) as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_3; }
                    tmp = (({ let __a: i32 = (((((((((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))).wrapping_mul((4 as i32)))).wrapping_mul((*((((((((&raw const (lhbm_o10u_white_low_ratio_pb))) as *mut [i32; 33])).wrapping_offset(({ let __a: i32 = ((((i) as i32)).wrapping_sub((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *const i32)).wrapping_offset((bl_index) as isize)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = ((((((tmp) >> (((8 as i32)) as u32))) & ((((63 as i32)) as u32)))) as u8);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((tmp) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            break '__kf_sw_1;
        },
        131 => '__kf_sw_1: {
            cmd_update_index = (((20 as i32)) as u32);
            memcpy((((((((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(panel)).mi_cfg).lhbm_rgb_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (6 as u64));
            {
                i = (((1 as i32)) as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_4; }
                    tmp = (({ let __a: i32 = (((((((((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))).wrapping_mul((4 as i32)))).wrapping_mul((*((((((((&raw const (lhbm_o10u_white_high_ratio_pb))) as *mut [i32; 33])).wrapping_offset(({ let __a: i32 = ((((i) as i32)).wrapping_sub((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *const i32)).wrapping_offset((bl_index) as isize)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = ((((((tmp) >> (((8 as i32)) as u32))) & ((((63 as i32)) as u32)))) as u8);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((tmp) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            break '__kf_sw_1;
        },
        133 => '__kf_sw_1: {
            cmd_update_index = (((22 as i32)) as u32);
            memcpy((((((((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(panel)).mi_cfg).lhbm_rgb_param)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (6 as u64));
            {
                i = (((1 as i32)) as u8);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_5; }
                    tmp = (({ let __a: i32 = (((((((((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))).wrapping_mul((4 as i32)))).wrapping_mul((*((((((((&raw const (lhbm_o10u_white_low_ratio_pb))) as *mut [i32; 33])).wrapping_offset(({ let __a: i32 = ((((i) as i32)).wrapping_sub((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *const i32)).wrapping_offset((bl_index) as isize)))); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = ((((((tmp) >> (((8 as i32)) as u32))) & ((((63 as i32)) as u32)))) as u8);
                    (*((((&raw mut (d1_reg_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((tmp) & ((((255 as i32)) as u32)))) as u8);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [%s] unsupport cmd %s\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_lhbm_param_O10U_PB\0".as_ptr()) as *const u8), (2192 as i32), (*(panel)).r#type, (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    priv_info = (*((*(panel)).cur_mode)).priv_info;
    info = (*((((&raw mut (*(priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((cmd_update_index) as isize));
    cmd_update_count = (*((((&raw mut (*(priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((cmd_update_index) as isize));
    {
        i = (0 as u8);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (cmd_update_count))) { break '__kf_loop_6; }
            if !(info).is_null() {
                (0 as i32);
                if (((*(info)).mipi_address) == ((((209 as i32)) as u32))) {
                    mi_dsi_panel_update_cmd_set(panel, (*(panel)).cur_mode, r#type, info, (((&raw mut (d1_reg_buf))) as *mut u8), (((6u64)) as u32));
                }
                { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 2218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_lhbm_fod_locked(mut panel: *mut dsi_panel, mut ctl: *mut disp_feature_ctl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut update_bl_lvl: i32 = (0 as i32);
    let mut last_bl_level_store: u32 = (0 as u32);
    let mut lhbm_type: u32 = (((151 as i32)) as u32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (((((!(!(panel).is_null()))) || ((!(!(ctl).is_null()))))) || ((((*(ctl)).feature_id) != ((((9 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_lhbm_fod_locked\0".as_ptr()) as *const u8), (2228 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if (((*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) > ((0 as i32))) {
        (0 as i32);
        last_bl_level_store = (*(mi_cfg)).last_bl_level;
        (*(mi_cfg)).last_bl_level = (((*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) as u32);
    }
    (0 as i32);
    match (((*(ctl)).feature_val) as i128) {
        0 => '__kf_sw_1: {
            mi_dsi_update_backlight_in_aod(panel, ((1 as i32)) != 0);
            (0 as i32);
            lhbm_type = (((135 as i32)) as u32);
            rc = dsi_panel_tx_cmd_set(panel, lhbm_type, ((0 as i32)) != 0);
            (*(mi_cfg)).dimming_state = (((2 as i32)) as u32);
            mi_dsi_panel_update_last_bl_level(panel, (((*(mi_cfg)).last_bl_level) as i32));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            (0 as i32);
            mi_dsi_update_backlight_in_aod(panel, ((0 as i32)) != 0);
            lhbm_type = (((135 as i32)) as u32);
            (0 as i32);
            rc = dsi_panel_tx_cmd_set(panel, lhbm_type, ((0 as i32)) != 0);
            if (*(mi_cfg)).need_fod_animal_in_normal {
                ((*(panel)).mi_cfg).aod_to_normal_statue = ((1 as i32)) != 0;
            }
            (*(mi_cfg)).dimming_state = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (0 as i32);
            mi_dsi_update_backlight_in_aod(panel, ((1 as i32)) != 0);
            lhbm_type = (((135 as i32)) as u32);
            (0 as i32);
            rc = dsi_panel_tx_cmd_set(panel, lhbm_type, ((0 as i32)) != 0);
            (*(mi_cfg)).dimming_state = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(mi_cfg)).dimming_state = (((1 as i32)) as u32);
            (0 as i32);
            lhbm_type = (((130 as i32)) as u32);
            update_bl_lvl = (((*(mi_cfg)).last_bl_level) as i32);
            if is_aod_and_panel_initialized(panel) {
                match (((*(mi_cfg)).doze_brightness) as i128) {
                    1 => '__kf_sw_2: {
                        update_bl_lvl = (*(mi_cfg)).doze_hbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        update_bl_lvl = (*(mi_cfg)).doze_lbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        update_bl_lvl = (*(mi_cfg)).doze_hbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_2;
                    },
                }
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32))) {
                mi_dsi_panel_update_lhbm_param_O10U_PA(panel, lhbm_type, update_bl_lvl);
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32))) {
                mi_dsi_panel_update_lhbm_param_O10U_PB(panel, lhbm_type, update_bl_lvl);
            }
            rc = dsi_panel_tx_cmd_set(panel, lhbm_type, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (0 as i32);
            (*(mi_cfg)).dimming_state = (((1 as i32)) as u32);
            lhbm_type = (((132 as i32)) as u32);
            update_bl_lvl = (((*(mi_cfg)).last_bl_level) as i32);
            if is_aod_and_panel_initialized(panel) {
                match (((*(mi_cfg)).doze_brightness) as i128) {
                    1 => '__kf_sw_3: {
                        update_bl_lvl = (*(mi_cfg)).doze_hbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_3;
                    },
                    2 => '__kf_sw_3: {
                        update_bl_lvl = (*(mi_cfg)).doze_lbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        update_bl_lvl = (*(mi_cfg)).doze_lbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_3;
                    },
                }
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32))) {
                mi_dsi_panel_update_lhbm_param_O10U_PA(panel, lhbm_type, update_bl_lvl);
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32))) {
                mi_dsi_panel_update_lhbm_param_O10U_PB(panel, lhbm_type, update_bl_lvl);
            }
            rc = dsi_panel_tx_cmd_set(panel, lhbm_type, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (0 as i32);
            (*(mi_cfg)).dimming_state = (((1 as i32)) as u32);
            lhbm_type = (((134 as i32)) as u32);
            rc = dsi_panel_tx_cmd_set(panel, lhbm_type, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (0 as i32);
            (*(mi_cfg)).dimming_state = (((1 as i32)) as u32);
            lhbm_type = (((131 as i32)) as u32);
            update_bl_lvl = (((*(mi_cfg)).last_bl_level) as i32);
            if is_aod_and_panel_initialized(panel) {
                match (((*(mi_cfg)).doze_brightness) as i128) {
                    1 => '__kf_sw_4: {
                        update_bl_lvl = (*(mi_cfg)).doze_hbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_4;
                    },
                    2 => '__kf_sw_4: {
                        update_bl_lvl = (*(mi_cfg)).doze_lbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_4;
                    },
                    _ => '__kf_sw_4: {
                        update_bl_lvl = (*(mi_cfg)).doze_hbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_4;
                    },
                }
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32))) {
                mi_dsi_panel_update_lhbm_param_O10U_PA(panel, lhbm_type, update_bl_lvl);
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32))) {
                mi_dsi_panel_update_lhbm_param_O10U_PB(panel, lhbm_type, update_bl_lvl);
            }
            mi_dsi_update_backlight_in_aod(panel, ((0 as i32)) != 0);
            rc = dsi_panel_tx_cmd_set(panel, lhbm_type, ((0 as i32)) != 0);
            ((*(panel)).mi_cfg).panel_state = (1 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (0 as i32);
            (*(mi_cfg)).dimming_state = (((1 as i32)) as u32);
            lhbm_type = (((133 as i32)) as u32);
            update_bl_lvl = (((*(mi_cfg)).last_bl_level) as i32);
            if is_aod_and_panel_initialized(panel) {
                match (((*(mi_cfg)).doze_brightness) as i128) {
                    1 => '__kf_sw_5: {
                        update_bl_lvl = (*(mi_cfg)).doze_hbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_5;
                    },
                    2 => '__kf_sw_5: {
                        update_bl_lvl = (*(mi_cfg)).doze_lbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_5;
                    },
                    _ => '__kf_sw_5: {
                        update_bl_lvl = (*(mi_cfg)).doze_lbm_dbv_level;
                        (0 as i32);
                        break '__kf_sw_5;
                    },
                }
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32))) {
                mi_dsi_panel_update_lhbm_param_O10U_PA(panel, lhbm_type, update_bl_lvl);
            }
            if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32))) {
                mi_dsi_panel_update_lhbm_param_O10U_PB(panel, lhbm_type, update_bl_lvl);
            }
            mi_dsi_update_backlight_in_aod(panel, ((0 as i32)) != 0);
            rc = dsi_panel_tx_cmd_set(panel, lhbm_type, ((0 as i32)) != 0);
            ((*(panel)).mi_cfg).panel_state = (1 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid local hbm value\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_lhbm_fod_locked\0".as_ptr()) as *const u8), (2435 as i32)) };
            break '__kf_sw_1;
        },
    }
    if (((*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) > ((0 as i32))) {
        (*(mi_cfg)).last_bl_level = last_bl_level_store;
    }
    return rc;
}

// source line 2445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_disp_param(mut panel: *mut dsi_panel, mut ctl: *mut disp_feature_ctl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut notification: panel_event_notification = core::mem::zeroed::<panel_event_notification>();
    let mut panel_type: u32 = 0 as u32;
    '__lbl_exit: {
        rc = (0 as i32);
        mi_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
        notification = { let mut __init: panel_event_notification = core::mem::zeroed();
__init.notif_type = (0 as u32);
__init };
        panel_type = (((1 as i32)) as u32);
        if (((!(!(panel).is_null()))) || ((!(!(ctl).is_null())))) {
            { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_disp_param\0".as_ptr()) as *const u8), (2455 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        (0 as i32);
        mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
        if (((!((*(panel)).panel_initialized))) && ((((mi_dsi_panel_need_tx_or_rx_cmd((*(ctl)).feature_id)) as i32)) != 0)) {
            if (((*(ctl)).feature_id) == ((((8 as i32)) as u32))) {
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize)) = (*(ctl)).feature_val;
            }
            if (((*(ctl)).feature_id) == ((((20 as i32)) as u32))) {
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize)) = (*(ctl)).feature_val;
            }
            (0 as i32);
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!((strncmp((*(panel)).r#type, ((b"primary\0".as_ptr()) as *const u8), (((7 as i32)) as u64))) != 0)) {
            panel_type = (((1 as i32)) as u32);
        } else {
            panel_type = (((2 as i32)) as u32);
        }
        (notification).panel = (((&raw mut (*(panel)).drm_panel)) as *mut drm_panel);
        ((notification).notif_data).old_fps = (0 as u32);
        ((notification).notif_data).new_fps = (0 as u32);
        ((notification).notif_data).early_trigger = ((1 as i32)) != 0;
        match (((*(ctl)).feature_id) as i128) {
            0 => '__kf_sw_1: {
                if (!((*(mi_cfg)).disable_ic_dimming)) {
                    if (((*(mi_cfg)).dimming_state) != ((((1 as i32)) as u32))) {
                        (*(mi_cfg)).ic_dimming_by_feature = (((*(ctl)).feature_val) as u32);
                        if (((*(ctl)).feature_val) == ((1 as i32))) {
                            rc = dsi_panel_tx_cmd_set(panel, (((41 as i32)) as u32), ((0 as i32)) != 0);
                        } else {
                            rc = dsi_panel_tx_cmd_set(panel, (((42 as i32)) as u32), ((0 as i32)) != 0);
                        }
                        (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*(ctl)).feature_val;
                    } else {
                        (0 as i32);
                    }
                } else {
                    (0 as i32);
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (*(ctl)).feature_val;
                mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(panel)).r#type), (((7 as i32)) as u32), (((4u64)) as u32), (((*(ctl)).feature_val) as u64));
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (((((is_aod_and_panel_initialized(panel)) as i32)) != 0) && ((is_aod_brightness((((*(ctl)).feature_val) as u32))) != 0)) {
                    if (((*(ctl)).feature_val) == ((1 as i32))) {
                        rc = dsi_panel_tx_cmd_set(panel, (((45 as i32)) as u32), ((0 as i32)) != 0);
                    } else {
                        rc = dsi_panel_tx_cmd_set(panel, (((46 as i32)) as u32), ((0 as i32)) != 0);
                    }
                } else {
                    if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
                        mi_dsi_update_switch_cmd_O3(panel, (((1 as i32)) as u32), (((18 as i32)) as u32));
                    }
                    rc = dsi_panel_tx_cmd_set(panel, (((18 as i32)) as u32), ((0 as i32)) != 0);
                }
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (*(ctl)).feature_val;
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (!((*(mi_cfg)).flat_sync_te)) {
                    if (((*(ctl)).feature_val) == ((1 as i32))) {
                        (0 as i32);
                        mi_dsi_update_flat_mode_on_cmd(panel, (((51 as i32)) as u32));
                        rc = dsi_panel_tx_cmd_set(panel, (((51 as i32)) as u32), ((0 as i32)) != 0);
                        { let __old = rc; let __nv = (__old | (dsi_panel_tx_cmd_set(panel, (((53 as i32)) as u32), ((0 as i32)) != 0))); rc = __nv; __nv };
                    } else {
                        (0 as i32);
                        rc = dsi_panel_tx_cmd_set(panel, (((52 as i32)) as u32), ((0 as i32)) != 0);
                        { let __old = rc; let __nv = (__old | (dsi_panel_tx_cmd_set(panel, (((54 as i32)) as u32), ((0 as i32)) != 0))); rc = __nv; __nv };
                    }
                    mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(panel)).r#type), (((12 as i32)) as u32), (((4u64)) as u32), (((*(ctl)).feature_val) as u64));
                } else {
                    rc = mi_dsi_send_flat_sync_with_te_locked(panel, (((*(ctl)).feature_val) == ((1 as i32))));
                }
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((6 as i32)) as isize)) = (*(ctl)).feature_val;
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                (0 as i32);
                if (*(mi_cfg)).dc_feature_enable {
                    rc = mi_dsi_panel_set_dc_mode_locked(panel, (((*(ctl)).feature_val) == ((1 as i32))));
                }
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize)) = (*(ctl)).feature_val;
                mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(panel)).r#type), (((8 as i32)) as u32), (((4u64)) as u32), (((*(ctl)).feature_val) as u64));
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                rc = mi_dsi_panel_set_lhbm_fod_locked(panel, ctl);
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((9 as i32)) as isize)) = (*(ctl)).feature_val;
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if (((*(ctl)).feature_val) == (((1 as i32)).wrapping_neg())) {
                    (0 as i32);
                    dsi_panel_update_backlight(panel, (*(mi_cfg)).last_bl_level);
                    (*(mi_cfg)).in_fod_calibration = ((0 as i32)) != 0;
                } else {
                    if (((((*(ctl)).feature_val) >= ((0 as i32)))) && ((((((*(ctl)).feature_val) as u32)) <= (((*(panel)).bl_config).bl_max_level)))) {
                        (*(mi_cfg)).in_fod_calibration = ((1 as i32)) != 0;
                        rc = dsi_panel_tx_cmd_set(panel, (((42 as i32)) as u32), ((0 as i32)) != 0);
                        dsi_panel_update_backlight(panel, (((*(ctl)).feature_val) as u32));
                        (*(mi_cfg)).dimming_state = (0 as u32);
                    } else {
                        (*(mi_cfg)).in_fod_calibration = ((0 as i32)) != 0;
                        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] FOD calibration invalid brightness level:%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_disp_param\0".as_ptr()) as *const u8), (2652 as i32), (*(ctl)).feature_val) };
                    }
                }
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) = (*(ctl)).feature_val;
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((12 as i32)) as isize)) = (*(ctl)).feature_val;
                mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(panel)).r#type), (((13 as i32)) as u32), (((4u64)) as u32), (((*(ctl)).feature_val) as u64));
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                (0 as i32);
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((10 as i32)) as isize)) = (*(ctl)).feature_val;
                break '__kf_sw_1;
            },
            13 => '__kf_sw_1: {
                (0 as i32);
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((13 as i32)) as isize)) = (*(ctl)).feature_val;
                break '__kf_sw_1;
            },
            14 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            15 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            17 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            18 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            19 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            20 => '__kf_sw_1: {
                (0 as i32);
                if ((((((((mi_get_panel_id_by_dsi_panel(panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((6 as i32)) as u32)))))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((1 as i32)) as u32)))))) && (((((((*(panel)).id_config).build_id) as i32)) < ((32 as i32))))) {
                    rc = mi_dsi_panel_csc_by_temper_comp_locked(panel, (0 as i32));
                }
                if ((((((((mi_get_panel_id_by_dsi_panel(panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((6 as i32)) as u32)))))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((1 as i32)) as u32)))))) && (((((((*(panel)).id_config).build_id) as i32)) >= ((32 as i32))))) {
                    rc = mi_dsi_panel_csc_by_temper_comp_locked(panel, (*(ctl)).feature_val);
                    (0 as i32);
                }
                if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((5 as i32)) as u32))) {
                    rc = mi_dsi_panel_gamma_by_temper_comp_locked(panel, (*(ctl)).feature_val);
                    (0 as i32);
                }
                if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32))) {
                    rc = mi_dsi_panel_nova_csc_by_temper_comp_locked(panel, (*(ctl)).feature_val);
                    (0 as i32);
                }
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize)) = (*(ctl)).feature_val;
                break '__kf_sw_1;
            },
            21 => '__kf_sw_1: {
                (0 as i32);
                rc = mi_dsi_panel_set_round_corner_locked(panel, (((*(ctl)).feature_val) == ((1 as i32))));
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((21 as i32)) as isize)) = (*(ctl)).feature_val;
                break '__kf_sw_1;
            },
            22 => '__kf_sw_1: {
                (0 as i32);
                if (((((((*(panel)).bl_config).bl_normal_max) != 0) && ((((((*(ctl)).feature_val) as u32)) > (((*(panel)).bl_config).bl_normal_max))))) && (((((*(panel)).mi_cfg).last_bl_level) <= (((*(panel)).bl_config).bl_normal_max)))) {
                    (notification).notif_type = (((5 as i32)) as u32);
                    panel_event_notification_trigger(panel_type, (((&raw mut (notification))) as *mut panel_event_notification));
                } else {
                    if (((((((*(panel)).bl_config).bl_normal_max) != 0) && ((((((*(ctl)).feature_val) as u32)) <= (((*(panel)).bl_config).bl_normal_max))))) && (((((*(panel)).mi_cfg).last_bl_level) > (((*(panel)).bl_config).bl_normal_max)))) {
                        (notification).notif_type = (((6 as i32)) as u32);
                        panel_event_notification_trigger(panel_type, (((&raw mut (notification))) as *mut panel_event_notification));
                    }
                }
                ((*(panel)).mi_cfg).last_bl_level = (((*(ctl)).feature_val) as u32);
                dsi_panel_update_backlight(panel, ((*(panel)).mi_cfg).last_bl_level);
                break '__kf_sw_1;
            },
            23 => '__kf_sw_1: {
                ((*(panel)).mi_cfg).last_bl_level = (((*(ctl)).feature_val) as u32);
                (0 as i32);
                break '__kf_sw_1;
            },
            35 => '__kf_sw_1: {
                (0 as i32);
                (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((35 as i32)) as isize)) = (*(ctl)).feature_val;
                mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(panel)).r#type), (((15 as i32)) as u32), (((4u64)) as u32), (((*(ctl)).feature_val) as u64));
                ((*(panel)).mi_cfg).fullscreen_aod_status = (((*(ctl)).feature_val) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid feature argument: %d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_disp_param\0".as_ptr()) as *const u8), (2783 as i32), (*(ctl)).feature_id) };
                break '__kf_sw_1;
            },
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_get_disp_param(mut panel: *mut dsi_panel, mut ctl: *mut disp_feature_ctl) -> i32 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut i: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((!(!(ctl).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_disp_param\0".as_ptr()) as *const u8), (2798 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((is_support_disp_feature_id((*(ctl)).feature_id)) != 0)) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] unsupported disp feature id\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_disp_param\0".as_ptr()) as *const u8), (2803 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            if ((((i) as u32)) == ((*(ctl)).feature_id)) {
                (*(ctl)).feature_val = (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset((i) as isize));
                (0 as i32);
            }
        }
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_show_disp_param(mut panel: *mut dsi_panel, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut count: i64 = (0 as i64);
    let mut i: i32 = (0 as i32);
    if (((((!(!(panel).is_null()))) || ((!(!(buf).is_null()))))) || ((!((size) != 0)))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_show_disp_param\0".as_ptr()) as *const u8), (2830 as i32)) };
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    count = ((snprintf(buf, size, ((b"%40s: feature vaule\n\0".as_ptr()) as *const u8), ((b"feature name[feature id]\0".as_ptr()) as *mut u8))) as i64);
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"%36s[%02d]: %d\n\0".as_ptr()) as *const u8), get_disp_feature_id_name(((i) as u32)), i, (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset((i) as isize)))) as i64)); count = __nv; __nv };
        }
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return count;
}

// source line 2849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_parse_build_id_read_config(mut panel: *mut dsi_panel) -> i32 {
    let mut id_config: *mut drm_panel_build_id_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_build_id_config);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] Invalid Params\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_build_id_read_config\0".as_ptr()) as *const u8), (2856 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    id_config = (((&raw mut (*(panel)).id_config)) as *mut drm_panel_build_id_config);
    (*(id_config)).build_id = (0 as u8);
    if (!(!(id_config).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,panel-build-id-read-length\0".as_ptr()) as *const u8), (((&raw mut (*(id_config)).id_cmds_rlen)) as *mut u32));
    if (rc) != 0 {
        (*(id_config)).id_cmds_rlen = (0 as u32);
        return ((22 as i32)).wrapping_neg();
    }
    dsi_panel_parse_cmd_sets_sub((((&raw mut (*(id_config)).id_cmd)) as *mut dsi_panel_cmd_set), (((67 as i32)) as u32), utils);
    if (!((((*(id_config)).id_cmd).count) != 0)) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] panel build id read command parsing failed\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_build_id_read_config\0".as_ptr()) as *const u8), (2875 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_parse_wp_reg_read_config(mut panel: *mut dsi_panel) -> i32 {
    let mut wp_config: *mut drm_panel_wp_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_wp_config);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] Invalid Params\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_wp_reg_read_config\0".as_ptr()) as *const u8), (2888 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    wp_config = (((&raw mut (*(panel)).wp_config)) as *mut drm_panel_wp_config);
    if (!(!(wp_config).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dsi_panel_parse_cmd_sets_sub((((&raw mut (*(wp_config)).wp_cmd)) as *mut dsi_panel_cmd_set), (((74 as i32)) as u32), utils);
    if (!((((*(wp_config)).wp_cmd).count) != 0)) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] wp_info read command parsing failed\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_wp_reg_read_config\0".as_ptr()) as *const u8), (2899 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dsi_panel_parse_cmd_sets_sub((((&raw mut (*(wp_config)).pre_tx_cmd)) as *mut dsi_panel_cmd_set), (((75 as i32)) as u32), utils);
    if (!((((*(wp_config)).pre_tx_cmd).count) != 0)) {
        (0 as i32);
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-panel-wp-read-length\0".as_ptr()) as *const u8), (((&raw mut (*(wp_config)).wp_cmds_rlen)) as *mut u32));
    if (((rc) != 0) || ((!(((*(wp_config)).wp_cmds_rlen) != 0)))) {
        (*(wp_config)).wp_cmds_rlen = (0 as u32);
        return ((22 as i32)).wrapping_neg();
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-panel-wp-read-index\0".as_ptr()) as *const u8), (((&raw mut (*(wp_config)).wp_read_info_index)) as *mut u32));
    if (((rc) != 0) || ((!(((*(wp_config)).wp_read_info_index) != 0)))) {
        (*(wp_config)).wp_read_info_index = (0 as u32);
    }
    (*(wp_config)).return_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(wp_config)).wp_cmds_rlen) as u64), (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(wp_config)).wp_cmds_rlen) as u64), (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!((*(wp_config)).return_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_panel_parse_cell_id_read_config(mut panel: *mut dsi_panel) -> i32 {
    let mut cell_id_config: *mut drm_panel_cell_id_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_cell_id_config);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut rc: i32 = (0 as i32);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] Invalid Params\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_cell_id_read_config\0".as_ptr()) as *const u8), (2937 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cell_id_config = (((&raw mut (*(panel)).cell_id_config)) as *mut drm_panel_cell_id_config);
    if (!(!(cell_id_config).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dsi_panel_parse_cmd_sets_sub((((&raw mut (*(cell_id_config)).cell_id_cmd)) as *mut dsi_panel_cmd_set), (((71 as i32)) as u32), utils);
    if (!((((*(cell_id_config)).cell_id_cmd).count) != 0)) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] cell_id_info read command parsing failed\n\0".as_ptr()) as *const u8), ((b"dsi_panel_parse_cell_id_read_config\0".as_ptr()) as *const u8), (2948 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dsi_panel_parse_cmd_sets_sub((((&raw mut (*(cell_id_config)).pre_tx_cmd)) as *mut dsi_panel_cmd_set), (((72 as i32)) as u32), utils);
    if (!((((*(cell_id_config)).pre_tx_cmd).count) != 0)) {
        (0 as i32);
    }
    dsi_panel_parse_cmd_sets_sub((((&raw mut (*(cell_id_config)).after_tx_cmd)) as *mut dsi_panel_cmd_set), (((73 as i32)) as u32), utils);
    if (!((((*(cell_id_config)).after_tx_cmd).count) != 0)) {
        (0 as i32);
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-panel-cell-id-read-length\0".as_ptr()) as *const u8), (((&raw mut (*(cell_id_config)).cell_id_cmds_rlen)) as *mut u32));
    if (((rc) != 0) || ((!(((*(cell_id_config)).cell_id_cmds_rlen) != 0)))) {
        (*(cell_id_config)).cell_id_cmds_rlen = (0 as u32);
        return ((22 as i32)).wrapping_neg();
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-panel-cell-id-read-index\0".as_ptr()) as *const u8), (((&raw mut (*(cell_id_config)).cell_id_read_info_index)) as *mut u32));
    if (((rc) != 0) || ((!(((*(cell_id_config)).cell_id_read_info_index) != 0)))) {
        (*(cell_id_config)).cell_id_read_info_index = (0 as u32);
    }
    (*(cell_id_config)).return_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(cell_id_config)).cell_id_cmds_rlen) as u64), (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(cell_id_config)).cell_id_cmds_rlen) as u64), (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!((*(cell_id_config)).return_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_nolp_locked(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut doze_brightness: u32 = 0 as u32;
    let mut update_bl: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        doze_brightness = ((*(panel)).mi_cfg).doze_brightness;
        update_bl = (0 as i32);
        if ((((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) != ((((1 as i32)) as u32)))) && (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) != ((((2 as i32)) as u32)))))) && (((((*(panel)).mi_cfg).panel_state) == ((1 as i32))))) {
            (0 as i32);
            break '__lbl_exit;
        }
        if ((doze_brightness) == ((0 as u32))) {
            doze_brightness = ((*(panel)).mi_cfg).last_doze_brightness;
        }
        match ((doze_brightness) as i128) {
            1 => '__kf_sw_1: {
                (0 as i32);
                update_bl = ((*(panel)).mi_cfg).doze_hbm_dbv_level;
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (0 as i32);
                update_bl = ((*(panel)).mi_cfg).doze_lbm_dbv_level;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        if ((((((((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((1 as i32)) as u32)))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((2 as i32)) as u32)))))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((3 as i32)) as u32)))))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((5 as i32)) as u32)))))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((6 as i32)) as u32))))) {
            update_bl = ((((*(panel)).mi_cfg).last_bl_level) as i32);
        } else {
            if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
                if ((((*(panel)).mi_cfg).last_bl_level) == ((0 as u32))) {
                    if ((((*(panel)).mi_cfg).last_no_zero_bl_level) < (((update_bl) as u32))) {
                        update_bl = ((((*(panel)).mi_cfg).last_bl_level) as i32);
                    } else {
                        rc = dsi_panel_tx_cmd_set(panel, (((41 as i32)) as u32), ((0 as i32)) != 0);
                    }
                } else {
                    if ((((*(panel)).mi_cfg).last_bl_level) > (((update_bl) as u32))) {
                        rc = dsi_panel_tx_cmd_set(panel, (((41 as i32)) as u32), ((0 as i32)) != 0);
                    }
                    update_bl = ((((*(panel)).mi_cfg).last_bl_level) as i32);
                }
                if (!(((*(panel)).mi_cfg).disable_ic_dimming)) {
                    mi_dsi_panel_tigger_dimming_delayed_work(panel);
                }
            }
        }
        mi_dsi_update_51_mipi_cmd(panel, (((18 as i32)) as u32), update_bl);
        if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
            mi_dsi_update_switch_cmd_O3(panel, (((1 as i32)) as u32), (((18 as i32)) as u32));
        }
        rc = dsi_panel_tx_cmd_set(panel, (((18 as i32)) as u32), ((0 as i32)) != 0);
        if (((((!((rc) != 0))) && (((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((8 as i32)) as u32)))))))) && (((((*(panel)).mi_cfg).last_bl_level) > ((0 as u32))))) {
            dsi_panel_update_backlight(panel, ((*(panel)).mi_cfg).last_bl_level);
        }
    } // label: exit
    (*(panel)).power_mode = (0 as i32);
    return rc;
    0 as i32
}

// source line 3059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_count_info(mut panel: *mut dsi_panel, mut count_info: *mut disp_count_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((!(!(count_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_set_count_info\0".as_ptr()) as *const u8), (3065 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    match (((*(count_info)).count_info_type) as i128) {
        0 => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 3131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_get_mafr_fps_index(mut panel: *mut dsi_panel, mut index: u32) -> i32 {
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut mi_timing: *mut mi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_mode_info);
    let mut mafr_fps_index: i32 = (0 as i32);
    let mut cur_framerate: u32 = (0 as u32);
    if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_mafr_fps_index\0".as_ptr()) as *const u8), (3140 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cur_mode = (*(panel)).cur_mode;
    mi_timing = (((&raw mut (*(cur_mode)).mi_timing)) as *mut mi_mode_info);
    if (!(((*(panel)).mi_cfg).mafr_debug_switch)) {
        match (((*(mi_timing)).ddic_mode) as i128) {
            0 => '__kf_sw_1: {
                cur_framerate = ((*(cur_mode)).timing).refresh_rate;
                if ((((index) == ((((1 as i32)) as u32)))) || (((index) == ((((4 as i32)) as u32))))) {
                    cur_framerate = (((101 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                cur_framerate = (*(mi_timing)).ddic_min_refresh_rate;
                break '__kf_sw_1;
            },
            2 | 3 => '__kf_sw_1: {
                cur_framerate = (*(mi_timing)).sf_refresh_rate;
                if ((((index) == ((((1 as i32)) as u32)))) || (((index) == ((((4 as i32)) as u32))))) {
                    if ((cur_framerate) == ((((120 as i32)) as u32))) {
                        cur_framerate = (((101 as i32)) as u32);
                    } else {
                        if ((cur_framerate) == ((((60 as i32)) as u32))) {
                            cur_framerate = (((102 as i32)) as u32);
                        }
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] unsupported ddic_mode\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_mafr_fps_index\0".as_ptr()) as *const u8), (3173 as i32)) };
                return ((22 as i32)).wrapping_neg();
            },
        }
        if ((index) == ((((2 as i32)) as u32))) {
            (0 as i32);
            ((*(panel)).mi_cfg).second_mafr_framerate = cur_framerate;
        }
        let mut map_size: u64 = (5 as u64);
        {
            let mut i: u64 = (0 as u64);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (map_size))) { break '__kf_loop_2; }
                if ((cur_framerate) == (((*((((&raw const (mafr_framerate_map))) as *const __anon_rec_af5425028a25)).wrapping_offset((i) as isize))).framerate)) {
                    mafr_fps_index = ((*((((&raw const (mafr_framerate_map))) as *const __anon_rec_af5425028a25)).wrapping_offset((i) as isize))).cfg_index;
                    break '__kf_loop_2;
                }
            }
        }
    } else {
        if ((index) == ((((2 as i32)) as u32))) {
            cur_framerate = ((*(panel)).mi_cfg).second_mafr_framerate;
        } else {
            if ((index) == ((((1 as i32)) as u32))) {
                cur_framerate = ((*(panel)).mi_cfg).first_mafr_framerate;
            } else {
                if ((index) == ((((4 as i32)) as u32))) {
                    cur_framerate = ((*(panel)).mi_cfg).third_mafr_framerate;
                }
            }
        }
        let mut map_size: u64 = (3 as u64);
        {
            let mut i: u64 = (0 as u64);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (map_size))) { break '__kf_loop_3; }
                if ((cur_framerate) == (((*((((&raw const (debug_mafr_framerate_map))) as *const __anon_rec_978d034099df)).wrapping_offset((i) as isize))).framerate)) {
                    mafr_fps_index = ((*((((&raw const (debug_mafr_framerate_map))) as *const __anon_rec_978d034099df)).wrapping_offset((i) as isize))).cfg_index;
                    break '__kf_loop_3;
                }
            }
        }
    }
    return mafr_fps_index;
}

// source line 3230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_update_mafr_status(mut panel: *mut dsi_panel, mut roi: *mut dsi_rect) -> i32 {
    if (((((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || ((!(!((*((*(panel)).cur_mode)).priv_info).is_null()))))) || ((!(!(roi).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] [roi] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_mafr_status\0".as_ptr()) as *const u8), (3234 as i32)) };
        return ((61 as i32)).wrapping_neg();
    }
    if ((*(panel)).mi_cfg).mafr_debug_switch {
        let mut mafr_enable: bool = ((*(panel)).mi_cfg).mafr_debug_feature_enable;
        if (!(mafr_enable)) {
            let mut ret: i32 = dsi_panel_tx_cmd_set(panel, (((83 as i32)) as u32), ((0 as i32)) != 0);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: success to send disable mafr cmds by debug.\n\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DISABLE_MAFR_MODE cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, ret);
            }
            return ret;
        }
    } else {
        if (!(((*(panel)).mi_cfg).mafr_enable_flag_)) {
            mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
            let mut ret: i32 = dsi_panel_tx_cmd_set(panel, (((83 as i32)) as u32), ((0 as i32)) != 0);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: success to send disable mafr mode cmds.\n\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DISABLE_MAFR_MODE cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, ret);
            }
            mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
            return ret;
        }
    }
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut cmd_type: u32 = (((82 as i32)) as u32);
    let mut cmd_update_index: u32 = (((16 as i32)) as u32);
    info = (*((((&raw mut (*((*((*(panel)).cur_mode)).priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((cmd_update_index) as isize));
    let mut cmd_update_count: u8 = (((*((((&raw mut (*((*((*(panel)).cur_mode)).priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((cmd_update_index) as isize))) as u8);
    let mut mi_mafr_mode: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init[1] = (((5 as i32)) as u8);
__init };
    let mut mi_mafr_area: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (((12 as i32)) as u8);
__init[3] = (((127 as i32)) as u8);
__init };
    let mut mi_mafr_cfg: [[u8; 14]; 9] = { let mut __init: [[u8; 14]; 9] = core::mem::zeroed();
__init[0][0] = (((1 as i32)) as u8);
__init[0][1] = (((1 as i32)) as u8);
__init[0][2] = (((1 as i32)) as u8);
__init[0][3] = (((1 as i32)) as u8);
__init[0][4] = (((3 as i32)) as u8);
__init[0][5] = (0 as u8);
__init[0][6] = (((1 as i32)) as u8);
__init[0][7] = (((1 as i32)) as u8);
__init[0][8] = (0 as u8);
__init[0][9] = (((1 as i32)) as u8);
__init[0][10] = (((1 as i32)) as u8);
__init[0][11] = (0 as u8);
__init[0][12] = (((1 as i32)) as u8);
__init[0][13] = (((3 as i32)) as u8);
__init[1][0] = (((1 as i32)) as u8);
__init[1][1] = (((3 as i32)) as u8);
__init[1][2] = (((1 as i32)) as u8);
__init[1][3] = (((1 as i32)) as u8);
__init[1][4] = (((1 as i32)) as u8);
__init[1][5] = (0 as u8);
__init[1][6] = (((1 as i32)) as u8);
__init[1][7] = (((1 as i32)) as u8);
__init[1][8] = (0 as u8);
__init[1][9] = (((1 as i32)) as u8);
__init[1][10] = (((1 as i32)) as u8);
__init[1][11] = (0 as u8);
__init[1][12] = (((1 as i32)) as u8);
__init[1][13] = (((11 as i32)) as u8);
__init[2][0] = (((1 as i32)) as u8);
__init[2][1] = (((1 as i32)) as u8);
__init[2][2] = (((1 as i32)) as u8);
__init[2][3] = (((1 as i32)) as u8);
__init[2][4] = (((3 as i32)) as u8);
__init[2][5] = (((1 as i32)) as u8);
__init[2][6] = (((1 as i32)) as u8);
__init[2][7] = (((1 as i32)) as u8);
__init[2][8] = (0 as u8);
__init[2][9] = (((1 as i32)) as u8);
__init[2][10] = (((1 as i32)) as u8);
__init[2][11] = (0 as u8);
__init[2][12] = (((1 as i32)) as u8);
__init[2][13] = (((11 as i32)) as u8);
__init[3][0] = (((1 as i32)) as u8);
__init[3][1] = (((3 as i32)) as u8);
__init[3][2] = (((1 as i32)) as u8);
__init[3][3] = (((1 as i32)) as u8);
__init[3][4] = (((1 as i32)) as u8);
__init[3][5] = (0 as u8);
__init[3][6] = (((1 as i32)) as u8);
__init[3][7] = (((1 as i32)) as u8);
__init[3][8] = (0 as u8);
__init[3][9] = (((1 as i32)) as u8);
__init[3][10] = (((1 as i32)) as u8);
__init[3][11] = (0 as u8);
__init[3][12] = (((1 as i32)) as u8);
__init[3][13] = (((11 as i32)) as u8);
__init[4][0] = (((1 as i32)) as u8);
__init[4][1] = (((1 as i32)) as u8);
__init[4][2] = (((1 as i32)) as u8);
__init[4][3] = (((1 as i32)) as u8);
__init[4][4] = (((3 as i32)) as u8);
__init[4][5] = (((1 as i32)) as u8);
__init[4][6] = (((1 as i32)) as u8);
__init[4][7] = (((4 as i32)) as u8);
__init[4][8] = (((1 as i32)) as u8);
__init[4][9] = (((1 as i32)) as u8);
__init[4][10] = (((11 as i32)) as u8);
__init[4][11] = (((30 as i32)) as u8);
__init[4][12] = (((1 as i32)) as u8);
__init[4][13] = (((119 as i32)) as u8);
__init[5][0] = (((1 as i32)) as u8);
__init[5][1] = (((11 as i32)) as u8);
__init[5][2] = (((1 as i32)) as u8);
__init[5][3] = (((1 as i32)) as u8);
__init[5][4] = (((11 as i32)) as u8);
__init[5][5] = (((1 as i32)) as u8);
__init[5][6] = (((1 as i32)) as u8);
__init[5][7] = (((11 as i32)) as u8);
__init[5][8] = (((1 as i32)) as u8);
__init[5][9] = (((1 as i32)) as u8);
__init[5][10] = (((11 as i32)) as u8);
__init[5][11] = (((1 as i32)) as u8);
__init[5][12] = (((1 as i32)) as u8);
__init[5][13] = (((11 as i32)) as u8);
__init[6][0] = (((1 as i32)) as u8);
__init[6][1] = (((3 as i32)) as u8);
__init[6][2] = (((1 as i32)) as u8);
__init[6][3] = (((1 as i32)) as u8);
__init[6][4] = (((3 as i32)) as u8);
__init[6][5] = (((1 as i32)) as u8);
__init[6][6] = (((1 as i32)) as u8);
__init[6][7] = (((3 as i32)) as u8);
__init[6][8] = (((1 as i32)) as u8);
__init[6][9] = (((1 as i32)) as u8);
__init[6][10] = (((3 as i32)) as u8);
__init[6][11] = (((1 as i32)) as u8);
__init[6][12] = (((1 as i32)) as u8);
__init[6][13] = (((3 as i32)) as u8);
__init[7][0] = (((1 as i32)) as u8);
__init[7][1] = (((1 as i32)) as u8);
__init[7][2] = (((1 as i32)) as u8);
__init[7][3] = (((1 as i32)) as u8);
__init[7][4] = (((1 as i32)) as u8);
__init[7][5] = (((1 as i32)) as u8);
__init[7][6] = (((1 as i32)) as u8);
__init[7][7] = (((1 as i32)) as u8);
__init[7][8] = (((1 as i32)) as u8);
__init[7][9] = (((1 as i32)) as u8);
__init[7][10] = (((1 as i32)) as u8);
__init[7][11] = (((1 as i32)) as u8);
__init[7][12] = (((1 as i32)) as u8);
__init[7][13] = (((1 as i32)) as u8);
__init[8][0] = (((1 as i32)) as u8);
__init[8][1] = (0 as u8);
__init[8][2] = (((1 as i32)) as u8);
__init[8][3] = (((1 as i32)) as u8);
__init[8][4] = (0 as u8);
__init[8][5] = (((1 as i32)) as u8);
__init[8][6] = (((1 as i32)) as u8);
__init[8][7] = (0 as u8);
__init[8][8] = (((1 as i32)) as u8);
__init[8][9] = (((1 as i32)) as u8);
__init[8][10] = (0 as u8);
__init[8][11] = (((1 as i32)) as u8);
__init[8][12] = (((1 as i32)) as u8);
__init[8][13] = (0 as u8);
__init };
    let mut mafr_cfg_index: i32 = mi_dsi_panel_get_mafr_fps_index(panel, (((2 as i32)) as u32));
    let mut mafr_low_fps_index: i32 = (5 as i32);
    let mut first_area_6b_index: i32 = (10 as i32);
    let mut update_length: u8 = (0 as u8);
    let mut update_6B_reg_val: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old } }; }
            if !(((i) < (((cmd_update_count) as i32)))) { break '__kf_loop_1; }
            if (((*(info)).mipi_address) == ((((107 as i32)) as u32))) {
                if (((*(info)).length) == ((((4 as i32)) as u32))) {
                    (*((((&raw mut (mi_mafr_area))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((((((*(roi)).y) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
                    (*((((&raw mut (mi_mafr_area))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(roi)).y) as i32)) & ((255 as i32)))) as u8);
                    (*((((&raw mut (mi_mafr_area))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((((((((*(roi)).y) as i32)).wrapping_sub((1 as i32)))).wrapping_add((((*(roi)).h) as i32)))) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
                    (*((((&raw mut (mi_mafr_area))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((((((*(roi)).y) as i32)).wrapping_sub((1 as i32)))).wrapping_add((((*(roi)).h) as i32)))) & ((255 as i32)))) as u8);
                    update_6B_reg_val = (((&raw mut (mi_mafr_area))) as *mut u8);
                    update_length = (((4 as i32)) as u8);
                }
                if (((((*(info)).length) == ((((14 as i32)) as u32)))) && ((((((*(info)).index) == (((first_area_6b_index) as u32)))) || ((((*(info)).index) == (((((first_area_6b_index).wrapping_add((4 as i32)))) as u32))))))) {
                    if (!(((*(panel)).mi_cfg).mafr_debug_switch)) {
                        ((*(panel)).mi_cfg).first_mafr_framerate = (((10 as i32)) as u32);
                        ((*(panel)).mi_cfg).third_mafr_framerate = (((10 as i32)) as u32);
                    }
                    if (((*(info)).index) == (((first_area_6b_index) as u32))) {
                        mafr_low_fps_index = mi_dsi_panel_get_mafr_fps_index(panel, (((1 as i32)) as u32));
                    } else {
                        mafr_low_fps_index = mi_dsi_panel_get_mafr_fps_index(panel, (((4 as i32)) as u32));
                    }
                    update_6B_reg_val = (((((((&raw mut (mi_mafr_cfg))) as *mut [u8; 14])).wrapping_offset((mafr_low_fps_index) as isize))) as *mut u8);
                    update_length = (((14 as i32)) as u8);
                }
                if (((((*(info)).length) == ((((14 as i32)) as u32)))) && ((((*(info)).index) == (((((first_area_6b_index).wrapping_add((2 as i32)))) as u32))))) {
                    update_6B_reg_val = (((((((&raw mut (mi_mafr_cfg))) as *mut [u8; 14])).wrapping_offset((mafr_cfg_index) as isize))) as *mut u8);
                    update_length = (((14 as i32)) as u8);
                }
                if (((((*(info)).length) == ((((1 as i32)) as u32)))) && ((((*(info)).index) == ((((17 as i32)) as u32))))) {
                    if (!(((*(panel)).mi_cfg).mafr_debug_switch)) {
                        update_6B_reg_val = (((((((&raw mut (mi_mafr_mode))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8);
                    } else {
                        update_6B_reg_val = (((((((&raw mut (mi_mafr_mode))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                    }
                    update_length = (((1 as i32)) as u8);
                    (0 as i32);
                }
            }
            if !(update_6B_reg_val).is_null() {
                mi_dsi_panel_update_cmd_set(panel, (*(panel)).cur_mode, cmd_type, info, update_6B_reg_val, ((update_length) as u32));
                if (((((*(info)).length) != ((((1 as i32)) as u32)))) && ((((*(info)).index) != ((((17 as i32)) as u32))))) {
                    (0 as i32);
                }
                update_6B_reg_val = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
        }
    }
    mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    let mut ret: i32 = dsi_panel_tx_cmd_set(panel, (((82 as i32)) as u32), ((0 as i32)) != 0);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: success to send enable mafr mode cmds.\n\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to send DSI_CMD_SET_ROI cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, ret);
    }
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return ret;
}

// source line 3402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_update_switch_cmd_O3(mut panel: *mut dsi_panel, mut cmd_update_index: u32, mut index: u32) -> i32 {
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut i: i32 = (0 as i32);
    let mut dc_6C_cfg: u8 = (0 as u8);
    let mut cmd_update_count: u8 = (0 as u8);
    if (((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || ((!(!((*((*(panel)).cur_mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_update_switch_cmd_O3\0".as_ptr()) as *const u8), (3412 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cur_mode = (*(panel)).cur_mode;
    if ((((*(panel)).mi_cfg).real_dc_state) == ((((1 as i32)) as u32))) {
        dc_6C_cfg = (((*((*(cur_mode)).priv_info)).dc_on_6Creg) as u8);
    } else {
        dc_6C_cfg = (((*((*(cur_mode)).priv_info)).dc_off_6Creg) as u8);
    }
    info = (*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((cmd_update_index) as isize));
    cmd_update_count = (((*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((cmd_update_index) as isize))) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((cmd_update_count) as i32)))) { break '__kf_loop_1; }
            (0 as i32);
            if ((!(info).is_null()) && ((((*(info)).mipi_address) == ((((108 as i32)) as u32))))) {
                mi_dsi_panel_update_cmd_set(panel, cur_mode, index, info, (((&raw mut (dc_6C_cfg))) as *mut u8), (((1u64)) as u32));
            }
            { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
        }
    }
    return (0 as i32);
}

// source line 3444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_set_switch_cmd_before(mut panel: *mut dsi_panel, mut fps_mode: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut last_fps: i32 = (0 as i32);
    let mut last_fps_mode: i32 = (0 as i32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut mi_timing: *mut mi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_mode_info);
    if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_set_switch_cmd_before\0".as_ptr()) as *const u8), (3453 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    last_fps = (((*(mi_cfg)).last_refresh_rate) as i32);
    last_fps_mode = (((*(mi_cfg)).last_fps_mode) as i32);
    mi_timing = (((&raw mut (*((*(panel)).cur_mode)).mi_timing)) as *mut mi_mode_info);
    if ((((((last_fps) == ((1 as i32)))) && (((fps_mode) == ((2 as i32)))))) || (((((((fps_mode) == ((1 as i32)))) && ((((*(mi_timing)).ddic_min_refresh_rate) == ((((1 as i32)) as u32)))))) && (((last_fps_mode) == ((2 as i32))))))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] O3 switch idle 1hz to auto 1hz remove delay cmd, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        return rc;
    }
    if ((((last_fps) == ((120 as i32)))) && (((((last_fps_mode) == ((2 as i32)))) || (((last_fps_mode) == ((3 as i32))))))) {
        mi_dsi_update_switch_cmd_O3(panel, (((13 as i32)) as u32), (((79 as i32)) as u32));
        rc = dsi_panel_tx_cmd_set(panel, (((79 as i32)) as u32), ((0 as i32)) != 0);
    } else {
        if ((last_fps) >= ((90 as i32))) {
            mi_dsi_update_switch_cmd_O3(panel, (((15 as i32)) as u32), (((81 as i32)) as u32));
            rc = dsi_panel_tx_cmd_set(panel, (((81 as i32)) as u32), ((0 as i32)) != 0);
        } else {
            if ((last_fps) >= ((24 as i32))) {
                mi_dsi_update_switch_cmd_O3(panel, (((14 as i32)) as u32), (((80 as i32)) as u32));
                rc = dsi_panel_tx_cmd_set(panel, (((80 as i32)) as u32), ((0 as i32)) != 0);
            } else {
                if ((last_fps) >= ((1 as i32))) {
                    mi_dsi_update_switch_cmd_O3(panel, (((13 as i32)) as u32), (((79 as i32)) as u32));
                    rc = dsi_panel_tx_cmd_set(panel, (((79 as i32)) as u32), ((0 as i32)) != 0);
                }
            }
        }
    }
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: [%s] O3 failed to send DSI_CMD_SET_MI_TIMING_SWITCH BEFOR cmds, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
    }
    return rc;
}

// source line 3507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_parse_dc_fps_config(mut panel: *mut dsi_panel, mut mode: *mut dsi_display_mode) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut dc_6c_cfg: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init };
    priv_info = (*(mode)).priv_info;
    rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dc-status-control-dc-6C-cfg\0".as_ptr()) as *const u8), (((&raw mut (dc_6c_cfg))) as *mut u32), (((2 as i32)) as u64));
    if (rc) != 0 {
        (0 as i32);
    } else {
        (0 as i32);
        (*(priv_info)).dc_on_6Creg = (*((((&raw mut (dc_6c_cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(priv_info)).dc_off_6Creg = (*((((&raw mut (dc_6c_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    }
    return (0 as i32);
}

// source line 3535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_auto_limit_by_dbv(mut panel: *mut dsi_panel, mut bl_lvl: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut cmd_update_count: u32 = (0 as u32);
    let mut j: i32 = (0 as i32);
    if (((!(!(panel).is_null()))) || ((((((((8191 as i32)) as u32)).wrapping_sub(bl_lvl))) < ((0 as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((mi_get_panel_id_by_dsi_panel(panel)) != ((((4 as i32)) as u32))) {
        return (0 as i32);
    }
    if ((bl_lvl) == ((0 as u32))) {
        (*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
        (*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((52 as i32)) as u8);
        return (0 as i32);
    } else {
        if (((((((((8191 as i32)) as u32)).wrapping_sub(bl_lvl))) as u64)) < ((2114 as u64))) {
            if (((((((*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((((*((((&raw const (O3_dbv_set))) as *const i32)).wrapping_offset(((((((8191 as i32)) as u32)).wrapping_sub(bl_lvl))) as isize))) >> (((8 as i32)) as u32))) & ((255 as i32)))))) && ((((((*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*((((&raw const (O3_dbv_set))) as *const i32)).wrapping_offset(((((((8191 as i32)) as u32)).wrapping_sub(bl_lvl))) as isize))) & ((255 as i32))))))) {
                return (0 as i32);
            }
            (*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((((*((((&raw const (O3_dbv_set))) as *const i32)).wrapping_offset(((((((8191 as i32)) as u32)).wrapping_sub(bl_lvl))) as isize))) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
            (*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((*((((&raw const (O3_dbv_set))) as *const i32)).wrapping_offset(((((((8191 as i32)) as u32)).wrapping_sub(bl_lvl))) as isize))) & ((255 as i32)))) as u8);
            (0 as i32);
        } else {
            if (((((((*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((3 as i32)))) && ((((((*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32))))) {
                return (0 as i32);
            }
            (*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
            (*((((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
            (0 as i32);
        }
    }
    priv_info = (*((*(panel)).cur_mode)).priv_info;
    info = (*((((&raw mut (*(priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset(((17 as i32)) as isize));
    cmd_update_count = (*((((&raw mut (*(priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset(((17 as i32)) as isize));
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < (cmd_update_count))) { break '__kf_loop_1; }
            if !(info).is_null() {
                (0 as i32);
                if (((*(info)).mipi_address) == ((((193 as i32)) as u32))) {
                    mi_dsi_panel_update_cmd_set(panel, (*(panel)).cur_mode, (((84 as i32)) as u32), info, (((&raw mut ((*(panel)).mi_cfg).o3_dbv_param)) as *mut u8), (((2u64)) as u32));
                }
                { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
            }
        }
    }
    rc = dsi_panel_tx_cmd_set(panel, (((84 as i32)) as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] (%s) send  cmds(%s) failed! bl_lvl(%d),rc(%d)\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_auto_limit_by_dbv\0".as_ptr()) as *const u8), (3606 as i32), (*(panel)).name, (*((((&raw mut (cmd_set_prop_map))) as *mut *const u8)).wrapping_offset(((*(info)).r#type) as isize)), bl_lvl, rc) };
        return rc;
    }
    return rc;
}

// source line 3612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_dvb_demura_compensate(mut panel: *mut dsi_panel, mut bl_lvl: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if ((((bl_lvl) <= ((((206 as i32)) as u32)))) && ((!((*(mi_cfg)).demura_switch_enabled)))) {
        rc = dsi_panel_tx_cmd_set(panel, (((137 as i32)) as u32), ((0 as i32)) != 0);
        if ((rc) == ((0 as i32))) {
            (*(mi_cfg)).demura_switch_enabled = ((1 as i32)) != 0;
        }
    } else {
        if ((((bl_lvl) > ((((206 as i32)) as u32)))) && (((((*(mi_cfg)).demura_switch_enabled) as i32)) != 0)) {
            rc = dsi_panel_tx_cmd_set(panel, (((138 as i32)) as u32), ((0 as i32)) != 0);
            if ((rc) == ((0 as i32))) {
                (*(mi_cfg)).demura_switch_enabled = ((0 as i32)) != 0;
            }
        }
    }
    return rc;
}

// source line 3633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_update_ic_dimming_by_bl(mut panel: *mut dsi_panel, mut bl_lvl: u32) {
    if (((((((((*(panel)).mi_cfg).disable_ic_dimming) as i32)) != 0) || ((((*(panel)).power_mode) != ((0 as i32)))))) || (((((mi_get_panel_id_by_dsi_panel(panel)) != ((((3 as i32)) as u32)))) && (((mi_get_panel_id_by_dsi_panel(panel)) != ((((1 as i32)) as u32))))))) {
        return;
    }
    if ((((*(panel)).mi_cfg).ic_dimming_by_feature) == ((0 as u32))) {
        return;
    }
    if ((((((bl_lvl) >= ((((411 as i32)) as u32)))) && (((((*(panel)).mi_cfg).dimming_state) != ((((1 as i32)) as u32)))))) && ((((*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) == ((1 as i32))))) {
        dsi_panel_tx_cmd_set(panel, (((42 as i32)) as u32), ((0 as i32)) != 0);
        (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    } else {
        if ((((((bl_lvl) < ((((411 as i32)) as u32)))) && (((((*(panel)).mi_cfg).dimming_state) != ((((1 as i32)) as u32)))))) && ((((*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) == ((0 as i32))))) {
            dsi_panel_tx_cmd_set(panel, (((41 as i32)) as u32), ((0 as i32)) != 0);
            (*((((&raw mut ((*(panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (1 as i32);
        }
    }
}

// source line 4067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_set_debug_param(mut panel: *mut dsi_panel) -> i64 {
    return ((((1 as i32)).wrapping_neg()) as i64);
}

// source line 4072
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_get_debug_param(mut panel: *mut dsi_panel, mut buf: *mut u8, mut size: u64) -> i64 {
    if (!(!(buf).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_get_debug_param\0".as_ptr()) as *const u8), (4076 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((snprintf(buf, size, ((b"perf build not support!\n\0".as_ptr()) as *const u8))) as i64);
}

// source line 4085
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_update_gamma_param(mut panel: *mut dsi_panel, mut cmd_update_index: u32, mut r#type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut info: *mut dsi_cmd_update_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_update_info);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut cmd_update_count: u32 = (0 as u32);
    let mut update_rgb_reg_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut update_rgb_reg: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = (0 as i32);
    if (((!(((*(panel)).mi_cfg).read_gamma_success))) || (((((mi_get_panel_id_by_dsi_panel(panel)) != ((((3 as i32)) as u32)))) && (((mi_get_panel_id_by_dsi_panel(panel)) != ((((1 as i32)) as u32))))))) {
        (0 as i32);
        return (0 as i32);
    }
    if (((((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null()))))) || ((!(!((*((*(panel)).cur_mode)).priv_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_update_gamma_param\0".as_ptr()) as *const u8), (4106 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cur_mode = (*(panel)).cur_mode;
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    info = (*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update)) as *mut *mut dsi_cmd_update_info)).wrapping_offset((cmd_update_index) as isize));
    cmd_update_count = (*((((&raw mut (*((*(cur_mode)).priv_info)).cmd_update_count)) as *mut u32)).wrapping_offset((cmd_update_index) as isize));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (cmd_update_count))) { break '__kf_loop_1; }
            (0 as i32);
            (*((((&raw mut (update_rgb_reg))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(mi_cfg)).gamma_rgb_param)) as *mut u8)).wrapping_offset(((((2 as i32)).wrapping_mul({ let __a: i32 = i; let __b: i32 = (6 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) as isize));
            (*((((&raw mut (update_rgb_reg))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(mi_cfg)).gamma_rgb_param)) as *mut u8)).wrapping_offset(((((((2 as i32)).wrapping_mul({ let __a: i32 = i; let __b: i32 = (6 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((1 as i32)))) as isize));
            (0 as i32);
            update_rgb_reg_ptr = (((&raw mut (update_rgb_reg))) as *mut u8);
            mi_dsi_panel_update_cmd_set(panel, cur_mode, r#type, info, (((&raw mut (update_rgb_reg))) as *mut u8), (((2 as i32)) as u32));
            { let __old = info; let __nv = (__old).wrapping_offset(1); info = __nv; __old };
        }
    }
    return rc;
}

// source line 4134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_lockdown_info_read(mut plockdowninfo: *mut u8) -> i64 {
    let mut item_size: u64 = 0 as u64;
    let mut lockdown_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(plockdowninfo).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-panel:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_lockdown_info_read\0".as_ptr()) as *const u8), (4140 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    lockdown_ptr = qcom_smem_get(((((1 as i32)).wrapping_neg()) as u32), (((499 as i32)) as u32), (((&raw mut (item_size))) as *mut u64));
    if (((!(__kforge_is_err(((lockdown_ptr) as *const core::ffi::c_void))))) && (((item_size) > ((0 as u64))))) {
        memcpy(((plockdowninfo) as *mut core::ffi::c_void), ((lockdown_ptr) as *const core::ffi::c_void), item_size);
        (0 as i32);
        return ((item_size) as i64);
    } else {
        (0 as i32);
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    0 as i64
}

