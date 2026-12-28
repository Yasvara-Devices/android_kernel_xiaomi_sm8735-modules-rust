// ===========================================================================
// LAYER 1: Module Core Logic — wlan_utility
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/src/wlan_utility.c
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
    pub static wlan_shortssid_table: [u64; 256] = unsafe { { let mut __init: [u64; 256] = core::mem::zeroed();
__init[0] = (0 as u64);
__init[1] = (((1996959894 as i32)) as u64);
__init[2] = (((3993919788 as u32)) as u64);
__init[3] = (((2567524794 as u32)) as u64);
__init[4] = (((124634137 as i32)) as u64);
__init[5] = (((1886057615 as i32)) as u64);
__init[6] = (((3915621685 as u32)) as u64);
__init[7] = (((2657392035 as u32)) as u64);
__init[8] = (((249268274 as i32)) as u64);
__init[9] = (((2044508324 as i32)) as u64);
__init[10] = (((3772115230 as u32)) as u64);
__init[11] = (((2547177864 as u32)) as u64);
__init[12] = (((162941995 as i32)) as u64);
__init[13] = (((2125561021 as i32)) as u64);
__init[14] = (((3887607047 as u32)) as u64);
__init[15] = (((2428444049 as u32)) as u64);
__init[16] = (((498536548 as i32)) as u64);
__init[17] = (((1789927666 as i32)) as u64);
__init[18] = (((4089016648 as u32)) as u64);
__init[19] = (((2227061214 as u32)) as u64);
__init[20] = (((450548861 as i32)) as u64);
__init[21] = (((1843258603 as i32)) as u64);
__init[22] = (((4107580753 as u32)) as u64);
__init[23] = (((2211677639 as u32)) as u64);
__init[24] = (((325883990 as i32)) as u64);
__init[25] = (((1684777152 as i32)) as u64);
__init[26] = (((4251122042 as u32)) as u64);
__init[27] = (((2321926636 as u32)) as u64);
__init[28] = (((335633487 as i32)) as u64);
__init[29] = (((1661365465 as i32)) as u64);
__init[30] = (((4195302755 as u32)) as u64);
__init[31] = (((2366115317 as u32)) as u64);
__init[32] = (((997073096 as i32)) as u64);
__init[33] = (((1281953886 as i32)) as u64);
__init[34] = (((3579855332 as u32)) as u64);
__init[35] = (((2724688242 as u32)) as u64);
__init[36] = (((1006888145 as i32)) as u64);
__init[37] = (((1258607687 as i32)) as u64);
__init[38] = (((3524101629 as u32)) as u64);
__init[39] = (((2768942443 as u32)) as u64);
__init[40] = (((901097722 as i32)) as u64);
__init[41] = (((1119000684 as i32)) as u64);
__init[42] = (((3686517206 as u32)) as u64);
__init[43] = (((2898065728 as u32)) as u64);
__init[44] = (((853044451 as i32)) as u64);
__init[45] = (((1172266101 as i32)) as u64);
__init[46] = (((3705015759 as u32)) as u64);
__init[47] = (((2882616665 as u32)) as u64);
__init[48] = (((651767980 as i32)) as u64);
__init[49] = (((1373503546 as i32)) as u64);
__init[50] = (((3369554304 as u32)) as u64);
__init[51] = (((3218104598 as u32)) as u64);
__init[52] = (((565507253 as i32)) as u64);
__init[53] = (((1454621731 as i32)) as u64);
__init[54] = (((3485111705 as u32)) as u64);
__init[55] = (((3099436303 as u32)) as u64);
__init[56] = (((671266974 as i32)) as u64);
__init[57] = (((1594198024 as i32)) as u64);
__init[58] = (((3322730930 as u32)) as u64);
__init[59] = (((2970347812 as u32)) as u64);
__init[60] = (((795835527 as i32)) as u64);
__init[61] = (((1483230225 as i32)) as u64);
__init[62] = (((3244367275 as u32)) as u64);
__init[63] = (((3060149565 as u32)) as u64);
__init[64] = (((1994146192 as i32)) as u64);
__init[65] = (((31158534 as i32)) as u64);
__init[66] = (((2563907772 as u32)) as u64);
__init[67] = (((4023717930 as u32)) as u64);
__init[68] = (((1907459465 as i32)) as u64);
__init[69] = (((112637215 as i32)) as u64);
__init[70] = (((2680153253 as u32)) as u64);
__init[71] = (((3904427059 as u32)) as u64);
__init[72] = (((2013776290 as i32)) as u64);
__init[73] = (((251722036 as i32)) as u64);
__init[74] = (((2517215374 as u32)) as u64);
__init[75] = (((3775830040 as u32)) as u64);
__init[76] = (((2137656763 as i32)) as u64);
__init[77] = (((141376813 as i32)) as u64);
__init[78] = (((2439277719 as u32)) as u64);
__init[79] = (((3865271297 as u32)) as u64);
__init[80] = (((1802195444 as i32)) as u64);
__init[81] = (((476864866 as i32)) as u64);
__init[82] = (((2238001368 as u32)) as u64);
__init[83] = (((4066508878 as u32)) as u64);
__init[84] = (((1812370925 as i32)) as u64);
__init[85] = (((453092731 as i32)) as u64);
__init[86] = (((2181625025 as u32)) as u64);
__init[87] = (((4111451223 as u32)) as u64);
__init[88] = (((1706088902 as i32)) as u64);
__init[89] = (((314042704 as i32)) as u64);
__init[90] = (((2344532202 as u32)) as u64);
__init[91] = (((4240017532 as u32)) as u64);
__init[92] = (((1658658271 as i32)) as u64);
__init[93] = (((366619977 as i32)) as u64);
__init[94] = (((2362670323 as u32)) as u64);
__init[95] = (((4224994405 as u32)) as u64);
__init[96] = (((1303535960 as i32)) as u64);
__init[97] = (((984961486 as i32)) as u64);
__init[98] = (((2747007092 as u32)) as u64);
__init[99] = (((3569037538 as u32)) as u64);
__init[100] = (((1256170817 as i32)) as u64);
__init[101] = (((1037604311 as i32)) as u64);
__init[102] = (((2765210733 as u32)) as u64);
__init[103] = (((3554079995 as u32)) as u64);
__init[104] = (((1131014506 as i32)) as u64);
__init[105] = (((879679996 as i32)) as u64);
__init[106] = (((2909243462 as u32)) as u64);
__init[107] = (((3663771856 as u32)) as u64);
__init[108] = (((1141124467 as i32)) as u64);
__init[109] = (((855842277 as i32)) as u64);
__init[110] = (((2852801631 as u32)) as u64);
__init[111] = (((3708648649 as u32)) as u64);
__init[112] = (((1342533948 as i32)) as u64);
__init[113] = (((654459306 as i32)) as u64);
__init[114] = (((3188396048 as u32)) as u64);
__init[115] = (((3373015174 as u32)) as u64);
__init[116] = (((1466479909 as i32)) as u64);
__init[117] = (((544179635 as i32)) as u64);
__init[118] = (((3110523913 as u32)) as u64);
__init[119] = (((3462522015 as u32)) as u64);
__init[120] = (((1591671054 as i32)) as u64);
__init[121] = (((702138776 as i32)) as u64);
__init[122] = (((2966460450 as u32)) as u64);
__init[123] = (((3352799412 as u32)) as u64);
__init[124] = (((1504918807 as i32)) as u64);
__init[125] = (((783551873 as i32)) as u64);
__init[126] = (((3082640443 as u32)) as u64);
__init[127] = (((3233442989 as u32)) as u64);
__init[128] = (((3988292384 as u32)) as u64);
__init[129] = (((2596254646 as u32)) as u64);
__init[130] = (((62317068 as i32)) as u64);
__init[131] = (((1957810842 as i32)) as u64);
__init[132] = (((3939845945 as u32)) as u64);
__init[133] = (((2647816111 as u32)) as u64);
__init[134] = (((81470997 as i32)) as u64);
__init[135] = (((1943803523 as i32)) as u64);
__init[136] = (((3814918930 as u32)) as u64);
__init[137] = (((2489596804 as u32)) as u64);
__init[138] = (((225274430 as i32)) as u64);
__init[139] = (((2053790376 as i32)) as u64);
__init[140] = (((3826175755 as u32)) as u64);
__init[141] = (((2466906013 as u32)) as u64);
__init[142] = (((167816743 as i32)) as u64);
__init[143] = (((2097651377 as i32)) as u64);
__init[144] = (((4027552580 as u32)) as u64);
__init[145] = (((2265490386 as u32)) as u64);
__init[146] = (((503444072 as i32)) as u64);
__init[147] = (((1762050814 as i32)) as u64);
__init[148] = (((4150417245 as u32)) as u64);
__init[149] = (((2154129355 as u32)) as u64);
__init[150] = (((426522225 as i32)) as u64);
__init[151] = (((1852507879 as i32)) as u64);
__init[152] = (((4275313526 as u32)) as u64);
__init[153] = (((2312317920 as u32)) as u64);
__init[154] = (((282753626 as i32)) as u64);
__init[155] = (((1742555852 as i32)) as u64);
__init[156] = (((4189708143 as u32)) as u64);
__init[157] = (((2394877945 as u32)) as u64);
__init[158] = (((397917763 as i32)) as u64);
__init[159] = (((1622183637 as i32)) as u64);
__init[160] = (((3604390888 as u32)) as u64);
__init[161] = (((2714866558 as u32)) as u64);
__init[162] = (((953729732 as i32)) as u64);
__init[163] = (((1340076626 as i32)) as u64);
__init[164] = (((3518719985 as u32)) as u64);
__init[165] = (((2797360999 as u32)) as u64);
__init[166] = (((1068828381 as i32)) as u64);
__init[167] = (((1219638859 as i32)) as u64);
__init[168] = (((3624741850 as u32)) as u64);
__init[169] = (((2936675148 as u32)) as u64);
__init[170] = (((906185462 as i32)) as u64);
__init[171] = (((1090812512 as i32)) as u64);
__init[172] = (((3747672003 as u32)) as u64);
__init[173] = (((2825379669 as u32)) as u64);
__init[174] = (((829329135 as i32)) as u64);
__init[175] = (((1181335161 as i32)) as u64);
__init[176] = (((3412177804 as u32)) as u64);
__init[177] = (((3160834842 as u32)) as u64);
__init[178] = (((628085408 as i32)) as u64);
__init[179] = (((1382605366 as i32)) as u64);
__init[180] = (((3423369109 as u32)) as u64);
__init[181] = (((3138078467 as u32)) as u64);
__init[182] = (((570562233 as i32)) as u64);
__init[183] = (((1426400815 as i32)) as u64);
__init[184] = (((3317316542 as u32)) as u64);
__init[185] = (((2998733608 as u32)) as u64);
__init[186] = (((733239954 as i32)) as u64);
__init[187] = (((1555261956 as i32)) as u64);
__init[188] = (((3268935591 as u32)) as u64);
__init[189] = (((3050360625 as u32)) as u64);
__init[190] = (((752459403 as i32)) as u64);
__init[191] = (((1541320221 as i32)) as u64);
__init[192] = (((2607071920 as u32)) as u64);
__init[193] = (((3965973030 as u32)) as u64);
__init[194] = (((1969922972 as i32)) as u64);
__init[195] = (((40735498 as i32)) as u64);
__init[196] = (((2617837225 as u32)) as u64);
__init[197] = (((3943577151 as u32)) as u64);
__init[198] = (((1913087877 as i32)) as u64);
__init[199] = (((83908371 as i32)) as u64);
__init[200] = (((2512341634 as u32)) as u64);
__init[201] = (((3803740692 as u32)) as u64);
__init[202] = (((2075208622 as i32)) as u64);
__init[203] = (((213261112 as i32)) as u64);
__init[204] = (((2463272603 as u32)) as u64);
__init[205] = (((3855990285 as u32)) as u64);
__init[206] = (((2094854071 as i32)) as u64);
__init[207] = (((198958881 as i32)) as u64);
__init[208] = (((2262029012 as u32)) as u64);
__init[209] = (((4057260610 as u32)) as u64);
__init[210] = (((1759359992 as i32)) as u64);
__init[211] = (((534414190 as i32)) as u64);
__init[212] = (((2176718541 as u32)) as u64);
__init[213] = (((4139329115 as u32)) as u64);
__init[214] = (((1873836001 as i32)) as u64);
__init[215] = (((414664567 as i32)) as u64);
__init[216] = (((2282248934 as u32)) as u64);
__init[217] = (((4279200368 as u32)) as u64);
__init[218] = (((1711684554 as i32)) as u64);
__init[219] = (((285281116 as i32)) as u64);
__init[220] = (((2405801727 as u32)) as u64);
__init[221] = (((4167216745 as u32)) as u64);
__init[222] = (((1634467795 as i32)) as u64);
__init[223] = (((376229701 as i32)) as u64);
__init[224] = (((2685067896 as u32)) as u64);
__init[225] = (((3608007406 as u32)) as u64);
__init[226] = (((1308918612 as i32)) as u64);
__init[227] = (((956543938 as i32)) as u64);
__init[228] = (((2808555105 as u32)) as u64);
__init[229] = (((3495958263 as u32)) as u64);
__init[230] = (((1231636301 as i32)) as u64);
__init[231] = (((1047427035 as i32)) as u64);
__init[232] = (((2932959818 as u32)) as u64);
__init[233] = (((3654703836 as u32)) as u64);
__init[234] = (((1088359270 as i32)) as u64);
__init[235] = (((936918000 as i32)) as u64);
__init[236] = (((2847714899 as u32)) as u64);
__init[237] = (((3736837829 as u32)) as u64);
__init[238] = (((1202900863 as i32)) as u64);
__init[239] = (((817233897 as i32)) as u64);
__init[240] = (((3183342108 as u32)) as u64);
__init[241] = (((3401237130 as u32)) as u64);
__init[242] = (((1404277552 as i32)) as u64);
__init[243] = (((615818150 as i32)) as u64);
__init[244] = (((3134207493 as u32)) as u64);
__init[245] = (((3453421203 as u32)) as u64);
__init[246] = (((1423857449 as i32)) as u64);
__init[247] = (((601450431 as i32)) as u64);
__init[248] = (((3009837614 as u32)) as u64);
__init[249] = (((3294710456 as u32)) as u64);
__init[250] = (((1567103746 as i32)) as u64);
__init[251] = (((711928724 as i32)) as u64);
__init[252] = (((3020668471 as u32)) as u64);
__init[253] = (((3272380065 as u32)) as u64);
__init[254] = (((1510334235 as i32)) as u64);
__init[255] = (((755167117 as i32)) as u64);
__init } };
}
use __globals::wlan_shortssid_table;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_get_pdev_id_from_vdev_id: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_get_pdev_id_from_vdev_id ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_get_self_macaddr_from_vdev_id: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_get_self_macaddr_from_vdev_id ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_is_up: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_is_up ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_util_is_vdev_active: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_util_is_vdev_active ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_get_connected_vdev_from_psoc_by_bssid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_get_connected_vdev_from_psoc_by_bssid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_get_connected_vdev_by_bssid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_get_connected_vdev_by_bssid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_minidump_log: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_minidump_log ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_minidump_remove: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_minidump_remove ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_util_is_vdev_in_cac_wait: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_util_is_vdev_in_cac_wait ; .previous");

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_construct_shortssid(mut ssid: *mut u8, mut ssid_len: u8) -> u32 {
    let mut shortssid: u32 = (4294967295 as u32);
    let mut i: u8 = 0 as u8;
    if (((!(!(ssid).is_null()))) || (((((ssid_len) as i32)) > ((32 as i32))))) {
        return shortssid;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ssid_len) as i32)))) { break '__kf_loop_1; }
            shortssid = (((((*((((&raw const (wlan_shortssid_table))) as *const u64)).wrapping_offset((((((shortssid) ^ ((((*(ssid).wrapping_offset((i) as isize))) as u32)))) & ((((255 as i32)) as u32)))) as isize))) ^ (((((shortssid) >> (((8 as i32)) as u32))) as u64)))) as u32);
        }
    }
    return ((shortssid) ^ ((4294967295 as u32)));
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_chan_to_freq(mut chan: u8) -> u32 {
    if ((((chan) as i32)) == ((0 as i32))) {
        return (0 as u32);
    }
    if ((((chan) as i32)) < ((14 as i32))) {
        return (((((2407 as i32)).wrapping_add(((((chan) as i32)).wrapping_mul((5 as i32)))))) as u32);
    } else {
        if ((((chan) as i32)) == ((14 as i32))) {
            return (((2484 as i32)) as u32);
        } else {
            if ((((chan) as i32)) < ((27 as i32))) {
                return (((((2512 as i32)).wrapping_add(((((((chan) as i32)).wrapping_sub((15 as i32)))).wrapping_mul((20 as i32)))))) as u32);
            } else {
                if ((((chan) as i32)) == ((170 as i32))) {
                    return (((5852 as i32)) as u32);
                } else {
                    return (((((5000 as i32)).wrapping_add(((((chan) as i32)).wrapping_mul((5 as i32)))))) as u32);
                }
            }
        }
    }
    0 as u32
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_320_center_freq(mut freq: u32, mut center_freq1: *mut u32, mut center_freq2: *mut u32) {
    (*(center_freq1)) = (0 as u32);
    (*(center_freq2)) = (0 as u32);
    if ((((freq) >= ((((5500 as i32)) as u32)))) && (((freq) <= ((((5800 as i32)) as u32))))) {
        (*(center_freq1)) = (((5650 as i32)) as u32);
    } else {
        if ((((freq) >= ((((5955 as i32)) as u32)))) && (((freq) <= ((((6095 as i32)) as u32))))) {
            (*(center_freq1)) = (((6105 as i32)) as u32);
        } else {
            if ((((freq) >= ((((6115 as i32)) as u32)))) && (((freq) <= ((((6255 as i32)) as u32))))) {
                (*(center_freq1)) = (((6105 as i32)) as u32);
                (*(center_freq2)) = (((6265 as i32)) as u32);
            } else {
                if ((((freq) >= ((((6275 as i32)) as u32)))) && (((freq) <= ((((6415 as i32)) as u32))))) {
                    (*(center_freq1)) = (((6265 as i32)) as u32);
                    (*(center_freq2)) = (((6425 as i32)) as u32);
                } else {
                    if ((((freq) >= ((((6435 as i32)) as u32)))) && (((freq) <= ((((6575 as i32)) as u32))))) {
                        (*(center_freq1)) = (((6425 as i32)) as u32);
                        (*(center_freq2)) = (((6585 as i32)) as u32);
                    } else {
                        if ((((freq) >= ((((6595 as i32)) as u32)))) && (((freq) <= ((((6735 as i32)) as u32))))) {
                            (*(center_freq1)) = (((6585 as i32)) as u32);
                            (*(center_freq2)) = (((6745 as i32)) as u32);
                        } else {
                            if ((((freq) >= ((((6755 as i32)) as u32)))) && (((freq) <= ((((6895 as i32)) as u32))))) {
                                (*(center_freq1)) = (((6745 as i32)) as u32);
                                (*(center_freq2)) = (((6905 as i32)) as u32);
                            } else {
                                if ((((freq) >= ((((6915 as i32)) as u32)))) && (((freq) <= ((((7055 as i32)) as u32))))) {
                                    (*(center_freq1)) = (((6905 as i32)) as u32);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_ie_valid(mut ie: *const u8, mut ie_len: u64) -> bool {
    let mut elen: u8 = 0 as u8;
    '__kf_loop_1: while (ie_len) != 0 {
        if ((ie_len) < ((((2 as i32)) as u64))) {
            return ((0 as i32)) != 0;
        }
        elen = (*(ie).wrapping_offset(((1 as i32)) as isize));
        { let __old = ie_len; let __nv = __old.wrapping_sub((((2 as i32)) as u64)); ie_len = __nv; __nv };
        { let __old = ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ie = __nv; __nv };
        if ((((elen) as u64)) > (ie_len)) {
            return ((0 as i32)) != 0;
        }
        { let __old = ie_len; let __nv = __old.wrapping_sub(((elen) as u64)); ie_len = __nv; __nv };
        { let __old = ie; let __nv = __old.wrapping_offset((((elen) as i32)) as isize); ie = __nv; __nv };
    }
    return ((1 as i32)) != 0;
}

// source line 167
unsafe extern "C" fn wlan_get_ie_ptr_from_eid_n_oui(mut eid: u8, mut oui: *const u8, mut oui_size: u8, mut ie: *const u8, mut ie_len: u16) -> *const u8 {
    let mut left: i32 = ((ie_len) as i32);
    let mut ptr: *const u8 = ie;
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u8 = 0 as u8;
    '__kf_loop_1: while ((left) >= ((2 as i32))) {
        elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
        elem_len = (*(ptr).wrapping_offset(((1 as i32)) as isize));
        { let __old = left; let __nv = __old.wrapping_sub((2 as i32)); left = __nv; __nv };
        if ((((elem_len) as i32)) > (left)) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        }
        if ((((eid) as i32)) == (((elem_id) as i32))) {
            if (!(!(oui).is_null())) {
                return ptr;
            }
            if ((((oui_size) as i32)) > (left)) {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            }
            if ((qdf_mem_cmp(((((((ptr).wrapping_offset(((2 as i32)) as isize))) as *const u8)) as *const core::ffi::c_void), ((oui) as *const core::ffi::c_void), ((oui_size) as u64))) == ((0 as i32))) {
                return ptr;
            }
        }
        { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as i32)); left = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ptr = __nv; __nv };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_iecap_set(mut iecap: *mut u8, mut bit_pos: u8, mut tot_bits: u8, mut value: u32) {
    let mut fit_bits: u8 = 0 as u8;
    let mut byte_cnt: u8 = 0 as u8;
    let mut prev_fit_bits: u8 = (0 as u8);
    let mut shift_value: u32 = 0 as u32;
    byte_cnt = (({ let __a: i32 = ((bit_pos) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    bit_pos = (({ let __a: i32 = ((bit_pos) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    fit_bits = (((((8 as i32)).wrapping_sub(((bit_pos) as i32)))) as u8);
    fit_bits = (((if ((((tot_bits) as i32)) > (((fit_bits) as i32))) { (((8 as i32)).wrapping_sub(((bit_pos) as i32))) } else { ((tot_bits) as i32) })) as u8);
    '__kf_loop_1: while ((((((bit_pos) as i32)).wrapping_add(((tot_bits) as i32)))) > ((8 as i32))) {
        {
            { let __lp = (((iecap).wrapping_offset((byte_cnt) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((((((1 as i32)) << ((((fit_bits) as i32)) as u32))).wrapping_sub((1 as i32)))) << ((((bit_pos) as i32)) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = (((iecap).wrapping_offset((byte_cnt) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((value) & ((((((((1 as i32)) << ((((fit_bits) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32)))) << ((((bit_pos) as i32)) as u32))) as u8))); *__lp = __nv; __nv };
        }
        tot_bits = ((((((tot_bits) as i32)).wrapping_sub(((fit_bits) as i32)))) as u8);
        bit_pos = ((((((bit_pos) as i32)).wrapping_add(((fit_bits) as i32)))) as u8);
        if ((((bit_pos) as i32)) == ((8 as i32))) {
            bit_pos = (0 as u8);
            { let __old = byte_cnt; let __nv = (__old).wrapping_add(1); byte_cnt = __nv; __old };
        }
        prev_fit_bits = ((((((prev_fit_bits) as i32)).wrapping_add(((fit_bits) as i32)))) as u8);
        fit_bits = (((((8 as i32)).wrapping_sub(((bit_pos) as i32)))) as u8);
        fit_bits = (((if ((((tot_bits) as i32)) > (((fit_bits) as i32))) { (((8 as i32)).wrapping_sub(((bit_pos) as i32))) } else { ((tot_bits) as i32) })) as u8);
    }
    if ((((((bit_pos) as i32)).wrapping_add(((tot_bits) as i32)))) <= ((8 as i32))) {
        shift_value = ((value) >> ((((prev_fit_bits) as i32)) as u32));
        {
            { let __lp = (((iecap).wrapping_offset((byte_cnt) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((((((1 as i32)) << ((((fit_bits) as i32)) as u32))).wrapping_sub((1 as i32)))) << ((((bit_pos) as i32)) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = (((iecap).wrapping_offset((byte_cnt) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((shift_value) & ((((((((1 as i32)) << ((((fit_bits) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32)))) << ((((bit_pos) as i32)) as u32))) as u8))); *__lp = __nv; __nv };
        }
    }
}

// source line 246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_iecap_get(mut iecap: *mut u8, mut bit_pos: u8, mut tot_bits: u32) -> u32 {
    let mut fit_bits: u8 = 0 as u8;
    let mut byte_cnt: u8 = 0 as u8;
    let mut temp_val: u8 = 0 as u8;
    let mut cur_bit_pos: u8 = (0 as u8);
    let mut val: u32 = (0 as u32);
    byte_cnt = (({ let __a: i32 = ((bit_pos) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    temp_val = (*((iecap).wrapping_offset((((byte_cnt) as i32)) as isize)));
    bit_pos = (({ let __a: i32 = ((bit_pos) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    fit_bits = (((((8 as i32)).wrapping_sub(((bit_pos) as i32)))) as u8);
    fit_bits = (((if ((tot_bits) > (((fit_bits) as u32))) { (((((8 as i32)).wrapping_sub(((bit_pos) as i32)))) as u32) } else { tot_bits })) as u8);
    '__kf_loop_1: while ((((tot_bits).wrapping_add(((bit_pos) as u32)))) > ((((8 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | (((((((((((temp_val) as i32)) >> ((((bit_pos) as i32)) as u32))) & ((((((1 as i32)) << ((((fit_bits) as i32)) as u32))).wrapping_sub((1 as i32)))))) << ((((cur_bit_pos) as i32)) as u32))) as u32))); val = __nv; __nv };
        tot_bits = ((tot_bits).wrapping_sub(((fit_bits) as u32)));
        bit_pos = ((((((bit_pos) as i32)).wrapping_add(((fit_bits) as i32)))) as u8);
        if ((((bit_pos) as i32)) == ((8 as i32))) {
            bit_pos = (0 as u8);
            { let __old = byte_cnt; let __nv = (__old).wrapping_add(1); byte_cnt = __nv; __old };
            temp_val = (*((iecap).wrapping_offset((((byte_cnt) as i32)) as isize)));
        }
        cur_bit_pos = ((((((cur_bit_pos) as i32)).wrapping_add(((fit_bits) as i32)))) as u8);
        fit_bits = (((((8 as i32)).wrapping_sub(((bit_pos) as i32)))) as u8);
        fit_bits = (((if ((tot_bits) > (((fit_bits) as u32))) { (((((8 as i32)).wrapping_sub(((bit_pos) as i32)))) as u32) } else { tot_bits })) as u8);
    }
    if ((((((bit_pos) as u32)).wrapping_add(tot_bits))) <= ((((8 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | (((((((((((temp_val) as i32)) >> ((((bit_pos) as i32)) as u32))) & ((((((1 as i32)) << ((((fit_bits) as i32)) as u32))).wrapping_sub((1 as i32)))))) << ((((cur_bit_pos) as i32)) as u32))) as u32))); val = __nv; __nv };
    }
    return val;
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_ie_ptr_from_eid(mut eid: u8, mut ie: *const u8, mut ie_len: i32) -> *const u8 {
    return wlan_get_ie_ptr_from_eid_n_oui(eid, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u8), ie, ((ie_len) as u16));
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_vendor_ie_ptr_from_oui(mut oui: *const u8, mut oui_size: u8, mut ie: *const u8, mut ie_len: u16) -> *const u8 {
    return wlan_get_ie_ptr_from_eid_n_oui((((221 as i32)) as u8), oui, oui_size, ie, ie_len);
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_ext_ie_ptr_from_ext_id(mut oui: *const u8, mut oui_size: u8, mut ie: *const u8, mut ie_len: u16) -> *const u8 {
    return wlan_get_ie_ptr_from_eid_n_oui((((255 as i32)) as u8), oui, oui_size, ie, ie_len);
}

// source line 311
#[inline(always)]
unsafe extern "C" fn wlan_get_elemunit_info(mut is_subelem: bool, mut subelemfragid: u8, mut elemunit_fragid: *mut u8, mut elemunit_hdrlen: *mut u64, mut elemunit_maxpayloadlen: *mut u64, mut elemunit_id_pos: *mut i32, mut elemunit_len_pos: *mut i32, mut elemunit_idext_pos: *mut i32) -> u32 {
    if is_subelem {
        if !(elemunit_hdrlen).is_null() {
            (*(elemunit_hdrlen)) = (2u64);
        }
        if !(elemunit_maxpayloadlen).is_null() {
            (*(elemunit_maxpayloadlen)) = (((255 as i32)) as u64);
        }
        if !(elemunit_id_pos).is_null() {
            (*(elemunit_id_pos)) = (0 as i32);
        }
        if !(elemunit_len_pos).is_null() {
            (*(elemunit_len_pos)) = (((1 as u64)) as i32);
        }
        if !(elemunit_idext_pos).is_null() {
            (*(elemunit_idext_pos)) = ((1 as i32)).wrapping_neg();
        }
        if !(elemunit_fragid).is_null() {
            (*(elemunit_fragid)) = subelemfragid;
        }
    } else {
        if !(elemunit_hdrlen).is_null() {
            (*(elemunit_hdrlen)) = (2u64);
        }
        if !(elemunit_maxpayloadlen).is_null() {
            (*(elemunit_maxpayloadlen)) = (((255 as i32)) as u64);
        }
        if !(elemunit_id_pos).is_null() {
            (*(elemunit_id_pos)) = (0 as i32);
        }
        if !(elemunit_len_pos).is_null() {
            (*(elemunit_len_pos)) = (((1 as u64)) as i32);
        }
        if !(elemunit_idext_pos).is_null() {
            (*(elemunit_idext_pos)) = (((2 as u64)) as i32);
        }
        if !(elemunit_fragid).is_null() {
            (*(elemunit_fragid)) = (((242 as i32)) as u8);
        }
    }
    return (0 as u32);
}

// source line 395
unsafe extern "C" fn wlan_get_elemsubelem_fragseq_creationparams(mut is_subelem: bool, mut id: u8, mut payloadlen: u64, mut is_frag_required: *mut bool, mut expected_fragseqlen: *mut u64, mut prepayload_leadbytes: *mut u64, mut num_maxsizefrags: *mut u32, mut smallerfrag_size: *mut u64, mut extrahdrbytes: *mut u64) -> u32 {
    let mut elemunit_hdrlen: u64 = 0 as u64;
    let mut elemunit_maxpayloadlen: u64 = 0 as u64;
    let mut tmp_expected_fragseqlen: u64 = 0 as u64;
    let mut tmp_prepayload_leadbytes: u64 = 0 as u64;
    let mut tmp_num_maxsizefrags: u32 = 0 as u32;
    let mut tmp_smallerfrag_size: u64 = 0 as u64;
    let mut tmp_extrahdrbytes: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if (!(!(is_frag_required).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Pointer to indication of whether fragmentation is required or not is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ret = wlan_get_elemunit_info(is_subelem, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (((&raw mut (elemunit_hdrlen))) as *mut u64), (((&raw mut (elemunit_maxpayloadlen))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    if (((0 as u32)) != (ret)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Get elem unit info: Error %d\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if (((!(is_subelem))) && (((((id) as i32)) == ((255 as i32))))) {
        if ((payloadlen) <= (((elemunit_maxpayloadlen).wrapping_sub((((1 as i32)) as u64))))) {
            (*(is_frag_required)) = ((0 as i32)) != 0;
            return (0 as u32);
        }
    } else {
        if ((payloadlen) <= (elemunit_maxpayloadlen)) {
            (*(is_frag_required)) = ((0 as i32)) != 0;
            return (0 as u32);
        }
    }
    (*(is_frag_required)) = ((1 as i32)) != 0;
    if (((((((((!(!(expected_fragseqlen).is_null()))) && ((!(!(prepayload_leadbytes).is_null()))))) && ((!(!(num_maxsizefrags).is_null()))))) && ((!(!(smallerfrag_size).is_null()))))) && ((!(!(extrahdrbytes).is_null())))) {
        return (0 as u32);
    }
    tmp_expected_fragseqlen = (0 as u64);
    tmp_prepayload_leadbytes = (0 as u64);
    tmp_num_maxsizefrags = (0 as u32);
    tmp_smallerfrag_size = (0 as u64);
    tmp_extrahdrbytes = (0 as u64);
    if (((!(is_subelem))) && (((((id) as i32)) == ((255 as i32))))) {
        tmp_num_maxsizefrags = (({ let __a: u64 = ((payloadlen).wrapping_add((((1 as i32)) as u64))); let __b: u64 = elemunit_maxpayloadlen; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        tmp_smallerfrag_size = { let __a: u64 = ((payloadlen).wrapping_sub(((elemunit_maxpayloadlen).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = elemunit_maxpayloadlen; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    } else {
        tmp_num_maxsizefrags = (({ let __a: u64 = payloadlen; let __b: u64 = elemunit_maxpayloadlen; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        tmp_smallerfrag_size = { let __a: u64 = payloadlen; let __b: u64 = elemunit_maxpayloadlen; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    }
    tmp_extrahdrbytes = ((((((tmp_num_maxsizefrags).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul(elemunit_hdrlen));
    if (tmp_smallerfrag_size) != 0 {
        { let __old = tmp_extrahdrbytes; let __nv = __old.wrapping_add(elemunit_hdrlen); tmp_extrahdrbytes = __nv; __nv };
    }
    if (((!(is_subelem))) && (((((id) as i32)) == ((255 as i32))))) {
        tmp_prepayload_leadbytes = ((elemunit_hdrlen).wrapping_add((((1 as i32)) as u64)));
    } else {
        tmp_prepayload_leadbytes = elemunit_hdrlen;
    }
    tmp_expected_fragseqlen = ((((tmp_prepayload_leadbytes).wrapping_add(payloadlen))).wrapping_add(tmp_extrahdrbytes));
    if !(expected_fragseqlen).is_null() {
        (*(expected_fragseqlen)) = tmp_expected_fragseqlen;
    }
    if !(prepayload_leadbytes).is_null() {
        (*(prepayload_leadbytes)) = tmp_prepayload_leadbytes;
    }
    if !(num_maxsizefrags).is_null() {
        (*(num_maxsizefrags)) = tmp_num_maxsizefrags;
    }
    if !(smallerfrag_size).is_null() {
        (*(smallerfrag_size)) = tmp_smallerfrag_size;
    }
    if !(extrahdrbytes).is_null() {
        (*(extrahdrbytes)) = tmp_extrahdrbytes;
    }
    return (0 as u32);
}

// source line 558
unsafe extern "C" fn wlan_create_elemsubelem_fragseq(mut inline_frag: bool, mut is_subelem: bool, mut id: u8, mut idext: u8, mut subelemfragid: u8, mut payloadbuff: *mut u8, mut payloadbuff_maxsize: u64, mut payloadlen: u64, mut fragbuff: *mut u8, mut fragbuff_maxsize: u64, mut fragseqlen: *mut u64) -> u32 {
    let mut elemunit_fragid: u8 = 0 as u8;
    let mut elemunit_hdrlen: u64 = 0 as u64;
    let mut elemunit_maxpayloadlen: u64 = 0 as u64;
    let mut elemunit_id_pos: i32 = 0 as i32;
    let mut elemunit_len_pos: i32 = 0 as i32;
    let mut elemunit_idext_pos: i32 = 0 as i32;
    let mut curr_elemunit_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_frag_required: bool = false;
    let mut expected_fragseqlen: u64 = 0 as u64;
    let mut num_maxsizefrags: u32 = 0 as u32;
    let mut smallerfrag_size: u64 = 0 as u64;
    let mut extrahdrbytes: u64 = 0 as u64;
    let mut extrahdrbytes_remaining: u64 = 0 as u64;
    let mut prepayload_leadbytes: u64 = 0 as u64;
    let mut payloadbuff_shiftsize: u64 = 0 as u64;
    let mut src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u16 = 0 as u16;
    let mut bytes_to_transfer: u64 = 0 as u64;
    let mut ret: u32 = wlan_get_elemunit_info(is_subelem, subelemfragid, (((&raw mut (elemunit_fragid))) as *mut u8), (((&raw mut (elemunit_hdrlen))) as *mut u64), (((&raw mut (elemunit_maxpayloadlen))) as *mut u64), (((&raw mut (elemunit_id_pos))) as *mut i32), (((&raw mut (elemunit_len_pos))) as *mut i32), (((&raw mut (elemunit_idext_pos))) as *mut i32));
    if (((0 as u32)) != (ret)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Get elem unit info: Error %d\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    ret = wlan_get_elemsubelem_fragseq_creationparams(is_subelem, id, payloadlen, (((&raw mut (is_frag_required))) as *mut bool), (((&raw mut (expected_fragseqlen))) as *mut u64), (((&raw mut (prepayload_leadbytes))) as *mut u64), (((&raw mut (num_maxsizefrags))) as *mut u32), (((&raw mut (smallerfrag_size))) as *mut u64), (((&raw mut (extrahdrbytes))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        return ret;
    }
    if (!(is_frag_required)) {
        if (((!(is_subelem))) && (((((id) as i32)) == ((255 as i32))))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Fragmentation inapplicable for elem with elem ID ext and post elem ID ext payload len %zu\0".as_ptr()) as *const u8), payloadlen);
        } else {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Fragmentation inapplicable for subelem/elem without elem ID ext and with payload len %zu\0".as_ptr()) as *const u8), payloadlen);
        }
        return (((4 as i32)) as u32);
    }
    if (!(!(payloadbuff).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Payload buff is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((payloadbuff_maxsize) == ((0 as u64))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Payload buff max size is 0\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((payloadbuff_maxsize) < (payloadlen)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Payload buff max size %zu < payload len %zu\0".as_ptr()) as *const u8), payloadbuff_maxsize, payloadlen);
        return (((4 as i32)) as u32);
    }
    if inline_frag {
        if ((payloadbuff_maxsize) < (expected_fragseqlen)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Inline frag buff max size %zu < frag sequence expected len %zu\0".as_ptr()) as *const u8), payloadbuff_maxsize, expected_fragseqlen);
            return (((4 as i32)) as u32);
        }
    } else {
        if (!(!(fragbuff).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Frag sequence buff is NULL\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        if ((fragbuff_maxsize) == ((0 as u64))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Frag sequence buff max size is 0\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if ((fragbuff_maxsize) < (expected_fragseqlen)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Frag sequence buff max size %zu < frag sequence expected len %zu\0".as_ptr()) as *const u8), fragbuff_maxsize, expected_fragseqlen);
            return (((4 as i32)) as u32);
        }
    }
    if (!(!(fragseqlen).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Pointer to location of frag sequence len is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    extrahdrbytes_remaining = extrahdrbytes;
    if (smallerfrag_size) != 0 {
        src = ((payloadbuff).wrapping_offset((elemunit_hdrlen) as isize)).wrapping_offset((((((num_maxsizefrags) as u64)).wrapping_mul(elemunit_maxpayloadlen))) as isize);
        if inline_frag {
            dst = (src).wrapping_offset((extrahdrbytes_remaining) as isize);
        } else {
            dst = (((fragbuff).wrapping_offset((elemunit_hdrlen) as isize)).wrapping_offset((((((num_maxsizefrags) as u64)).wrapping_mul(elemunit_maxpayloadlen))) as isize)).wrapping_offset((extrahdrbytes_remaining) as isize);
        }
        bytes_to_transfer = smallerfrag_size;
        if (((((inline_frag) as i32)) != 0) && (((dst) > (src)))) {
            payloadbuff_shiftsize = ((((((((dst) as usize as isize).wrapping_sub((src) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64);
        } else {
            payloadbuff_shiftsize = (0 as u64);
        }
        if (((((inline_frag) as i32)) != 0) && (((payloadbuff_maxsize) > (((prepayload_leadbytes).wrapping_add(payloadlen)))))) {
            { let __old = bytes_to_transfer; let __nv = __old.wrapping_add(((((((payloadbuff_maxsize).wrapping_sub(prepayload_leadbytes))).wrapping_sub(payloadlen))).wrapping_sub(payloadbuff_shiftsize))); bytes_to_transfer = __nv; __nv };
        }
        if inline_frag {
            qdf_mem_move(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((bytes_to_transfer) as u32));
        } else {
            qdf_mem_copy(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((bytes_to_transfer) as u32));
        }
        curr_elemunit_ptr = (dst).wrapping_offset(((elemunit_hdrlen) as isize).wrapping_neg());
        (*(curr_elemunit_ptr).wrapping_offset((elemunit_id_pos) as isize)) = elemunit_fragid;
        (*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize)) = ((smallerfrag_size) as u8);
        { let __old = extrahdrbytes_remaining; let __nv = __old.wrapping_sub(elemunit_hdrlen); extrahdrbytes_remaining = __nv; __nv };
    }
    {
        i = ((num_maxsizefrags) as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((((i) as i32)) > ((1 as i32)))) { break '__kf_loop_1; }
            src = ((payloadbuff).wrapping_offset((elemunit_hdrlen) as isize)).wrapping_offset((((((((((i) as i32)).wrapping_sub((1 as i32)))) as u64)).wrapping_mul(elemunit_maxpayloadlen))) as isize);
            if inline_frag {
                dst = (src).wrapping_offset((extrahdrbytes_remaining) as isize);
            } else {
                dst = (((fragbuff).wrapping_offset((elemunit_hdrlen) as isize)).wrapping_offset((((((((((i) as i32)).wrapping_sub((1 as i32)))) as u64)).wrapping_mul(elemunit_maxpayloadlen))) as isize)).wrapping_offset((extrahdrbytes_remaining) as isize);
            }
            bytes_to_transfer = elemunit_maxpayloadlen;
            if (((((inline_frag) as i32)) != 0) && (((dst) > (src)))) {
                payloadbuff_shiftsize = ((((((((dst) as usize as isize).wrapping_sub((src) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64);
            } else {
                payloadbuff_shiftsize = (0 as u64);
            }
            if (((((((((inline_frag) as i32)) != 0) && (((((i) as u32)) == (num_maxsizefrags))))) && (((payloadbuff_maxsize) > (((prepayload_leadbytes).wrapping_add(payloadlen))))))) && ((!((smallerfrag_size) != 0)))) {
                { let __old = bytes_to_transfer; let __nv = __old.wrapping_add(((((((payloadbuff_maxsize).wrapping_sub(prepayload_leadbytes))).wrapping_sub(payloadlen))).wrapping_sub(payloadbuff_shiftsize))); bytes_to_transfer = __nv; __nv };
            }
            if inline_frag {
                qdf_mem_move(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((bytes_to_transfer) as u32));
            } else {
                qdf_mem_copy(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((bytes_to_transfer) as u32));
            }
            curr_elemunit_ptr = (dst).wrapping_offset(((elemunit_hdrlen) as isize).wrapping_neg());
            (*(curr_elemunit_ptr).wrapping_offset((elemunit_id_pos) as isize)) = elemunit_fragid;
            (*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize)) = ((elemunit_maxpayloadlen) as u8);
            { let __old = extrahdrbytes_remaining; let __nv = __old.wrapping_sub(elemunit_hdrlen); extrahdrbytes_remaining = __nv; __nv };
        }
    }
    if inline_frag {
        curr_elemunit_ptr = payloadbuff;
    } else {
        qdf_mem_copy((((fragbuff).wrapping_offset((elemunit_hdrlen) as isize)) as *mut core::ffi::c_void), (((payloadbuff).wrapping_offset((elemunit_hdrlen) as isize)) as *const core::ffi::c_void), ((elemunit_maxpayloadlen) as u32));
        curr_elemunit_ptr = fragbuff;
    }
    (*(curr_elemunit_ptr).wrapping_offset((elemunit_id_pos) as isize)) = id;
    (*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize)) = ((elemunit_maxpayloadlen) as u8);
    if (((!(is_subelem))) && (((((id) as i32)) == ((255 as i32))))) {
        (*(curr_elemunit_ptr).wrapping_offset((elemunit_idext_pos) as isize)) = idext;
    }
    (*(fragseqlen)) = expected_fragseqlen;
    return (0 as u32);
}

// source line 884
#[inline(always)]
unsafe extern "C" fn wlan_get_elemsubelem_successorfrag(mut is_subelem: bool, mut subelemfragid: u8, mut curr_elemunit_ptr: *mut u8, mut buff: *mut u8, mut buff_maxsize: u64, mut successorfrag: *mut *mut u8, mut successorfrag_totallen: *mut u64, mut successorfrag_payloadlen: *mut u64) -> u32 {
    let mut elemunit_fragid: u8 = 0 as u8;
    let mut elemunit_hdrlen: u64 = 0 as u64;
    let mut elemunit_maxpayloadlen: u64 = 0 as u64;
    let mut elemunit_id_pos: i32 = 0 as i32;
    let mut elemunit_len_pos: i32 = 0 as i32;
    let mut curr_elemunit_totallen: u64 = 0 as u64;
    let mut next_elemunit_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut next_elemunit_totallen: u64 = 0 as u64;
    let mut ret: u32 = wlan_get_elemunit_info(is_subelem, subelemfragid, (((&raw mut (elemunit_fragid))) as *mut u8), (((&raw mut (elemunit_hdrlen))) as *mut u64), (((&raw mut (elemunit_maxpayloadlen))) as *mut u64), (((&raw mut (elemunit_id_pos))) as *mut i32), (((&raw mut (elemunit_len_pos))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    if (((0 as u32)) != (ret)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Get elem unit info: Error %d\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if (!(!(curr_elemunit_ptr).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Ptr to curr elem unit is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(buff).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Elem unit buff is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((buff_maxsize) == ((0 as u64))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Max size of elem unit buff is 0\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(successorfrag).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Double ptr to successor frag is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(successorfrag_totallen).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Ptr to successor frag total len is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(successorfrag_payloadlen).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Ptr to successor frag payload len is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((buff).wrapping_offset((buff_maxsize) as isize)) < ((curr_elemunit_ptr).wrapping_offset((elemunit_hdrlen) as isize))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"(Space %zu after curr elem unit offset %zu in elem unit buff) < (header size of elem unit %zu)\0".as_ptr()) as *const u8), ((buff_maxsize).wrapping_sub(((((((((curr_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))), ((((((curr_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64), elemunit_hdrlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    curr_elemunit_totallen = ((elemunit_hdrlen).wrapping_add((((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64)));
    if (((buff).wrapping_offset((buff_maxsize) as isize)) < ((curr_elemunit_ptr).wrapping_offset((curr_elemunit_totallen) as isize))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"(Space %zu after curr elem unit offset %zu in elem unit buff) < (indicated total len of elem unit %zu)\0".as_ptr()) as *const u8), ((buff_maxsize).wrapping_sub(((((((((curr_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))), ((((((curr_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64), curr_elemunit_totallen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((buff).wrapping_offset((buff_maxsize) as isize)) == ((curr_elemunit_ptr).wrapping_offset((curr_elemunit_totallen) as isize))) {
        (*(successorfrag)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        return (0 as u32);
    }
    next_elemunit_ptr = (curr_elemunit_ptr).wrapping_offset((curr_elemunit_totallen) as isize);
    if (((buff).wrapping_offset((buff_maxsize) as isize)) < ((next_elemunit_ptr).wrapping_offset((elemunit_hdrlen) as isize))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"(Space %zu after next elem unit offset %zu in elem unit buff) < (header size of elem unit %zu)\0".as_ptr()) as *const u8), ((buff_maxsize).wrapping_sub(((((((((next_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))), ((((((next_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64), elemunit_hdrlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    next_elemunit_totallen = ((elemunit_hdrlen).wrapping_add((((*(next_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64)));
    if (((buff).wrapping_offset((buff_maxsize) as isize)) < ((next_elemunit_ptr).wrapping_offset((next_elemunit_totallen) as isize))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"(Space %zu after next elem unit offset %zu in elem unit buff) < (indicated total len of elem unit %zu)\0".as_ptr()) as *const u8), ((buff_maxsize).wrapping_sub(((((((((next_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))), ((((((next_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64), next_elemunit_totallen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((((*(next_elemunit_ptr).wrapping_offset((elemunit_id_pos) as isize))) as i32)) != (((elemunit_fragid) as i32))) {
        (*(successorfrag)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        return (0 as u32);
    }
    if (((((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64)) != (elemunit_maxpayloadlen)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Potential successor frag found though (len %u of payload of curr elem unit) != (max payload len %zu)\0".as_ptr()) as *const u8), (((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as i32), elemunit_maxpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((((*(next_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as i32)) == ((0 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Potential successor frag len is 0\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    (*(successorfrag)) = next_elemunit_ptr;
    (*(successorfrag_totallen)) = next_elemunit_totallen;
    (*(successorfrag_payloadlen)) = (((*(next_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64);
    return (0 as u32);
}

// source line 1040
unsafe extern "C" fn wlan_get_elemsubelem_fragseq_info(mut is_subelem: bool, mut subelemfragid: u8, mut buff: *mut u8, mut buff_maxsize: u64, mut is_fragseq: *mut bool, mut fragseq_totallen: *mut u64, mut fragseq_payloadlen: *mut u64) -> u32 {
    let mut elemunit_hdrlen: u64 = 0 as u64;
    let mut elemunit_id_pos: i32 = 0 as i32;
    let mut elemunit_len_pos: i32 = 0 as i32;
    let mut curr_elemunit_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut curr_elemunit_totallen: u64 = 0 as u64;
    let mut fragseq_currtotallen: u64 = 0 as u64;
    let mut fragseq_currpayloadlen: u64 = 0 as u64;
    let mut successorfrag: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut successorfrag_totallen: u64 = 0 as u64;
    let mut successorfrag_payloadlen: u64 = 0 as u64;
    let mut ret: u32 = wlan_get_elemunit_info(is_subelem, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (((&raw mut (elemunit_hdrlen))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (((&raw mut (elemunit_id_pos))) as *mut i32), (((&raw mut (elemunit_len_pos))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    if (((0 as u32)) != (ret)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Get elem unit info: Error %d\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if (!(!(buff).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Elem unit buff is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((buff_maxsize) == ((0 as u64))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Max size of elem unit buff is 0\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(is_fragseq).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Ptr to status of frag seq presence is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(fragseq_totallen).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Ptr to total len of frag seq is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(fragseq_payloadlen).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Ptr to payload len of frag seq is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    curr_elemunit_ptr = buff;
    fragseq_currtotallen = (0 as u64);
    fragseq_currpayloadlen = (0 as u64);
    if (((buff).wrapping_offset((buff_maxsize) as isize)) < ((curr_elemunit_ptr).wrapping_offset((elemunit_hdrlen) as isize))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"(Space %zu after curr elem unit offset %zu in elem unit buff) < (header size of elem unit %zu)\0".as_ptr()) as *const u8), ((buff_maxsize).wrapping_sub(((((((((curr_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))), ((((((curr_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64), elemunit_hdrlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    curr_elemunit_totallen = ((elemunit_hdrlen).wrapping_add((((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64)));
    if (((buff).wrapping_offset((buff_maxsize) as isize)) < ((curr_elemunit_ptr).wrapping_offset((curr_elemunit_totallen) as isize))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"(Space %zu after curr elem unit offset %zu in elem unit buff) < (indicated total len of elem unit %zu)\0".as_ptr()) as *const u8), ((buff_maxsize).wrapping_sub(((((((((curr_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))), ((((((curr_elemunit_ptr) as usize as isize).wrapping_sub((buff) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64), curr_elemunit_totallen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    successorfrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ret = wlan_get_elemsubelem_successorfrag(is_subelem, subelemfragid, curr_elemunit_ptr, buff, buff_maxsize, (((&raw mut (successorfrag))) as *mut *mut u8), (((&raw mut (successorfrag_totallen))) as *mut u64), (((&raw mut (successorfrag_payloadlen))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        return ret;
    }
    if (!(!(successorfrag).is_null())) {
        (*(is_fragseq)) = ((0 as i32)) != 0;
        (*(fragseq_totallen)) = (0 as u64);
        (*(fragseq_payloadlen)) = (0 as u64);
        return (0 as u32);
    }
    { let __old = fragseq_currtotallen; let __nv = __old.wrapping_add(curr_elemunit_totallen); fragseq_currtotallen = __nv; __nv };
    if (((!(is_subelem))) && ((((((*(curr_elemunit_ptr).wrapping_offset((elemunit_id_pos) as isize))) as i32)) == ((255 as i32))))) {
        { let __old = fragseq_currpayloadlen; let __nv = __old.wrapping_add((((((((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as i32)).wrapping_sub((1 as i32)))) as u64)); fragseq_currpayloadlen = __nv; __nv };
    } else {
        { let __old = fragseq_currpayloadlen; let __nv = __old.wrapping_add((((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64)); fragseq_currpayloadlen = __nv; __nv };
    }
    '__kf_loop_1: while !(successorfrag).is_null() {
        { let __old = fragseq_currtotallen; let __nv = __old.wrapping_add(successorfrag_totallen); fragseq_currtotallen = __nv; __nv };
        { let __old = fragseq_currpayloadlen; let __nv = __old.wrapping_add(successorfrag_payloadlen); fragseq_currpayloadlen = __nv; __nv };
        curr_elemunit_ptr = successorfrag;
        successorfrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = wlan_get_elemsubelem_successorfrag(is_subelem, subelemfragid, curr_elemunit_ptr, buff, buff_maxsize, (((&raw mut (successorfrag))) as *mut *mut u8), (((&raw mut (successorfrag_totallen))) as *mut u64), (((&raw mut (successorfrag_payloadlen))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            return ret;
        }
    }
    (*(is_fragseq)) = ((1 as i32)) != 0;
    (*(fragseq_totallen)) = fragseq_currtotallen;
    (*(fragseq_payloadlen)) = fragseq_currpayloadlen;
    return (0 as u32);
}

// source line 1201
unsafe extern "C" fn wlan_defrag_elemsubelem_fragseq(mut inline_defrag: bool, mut is_subelem: bool, mut subelemfragid: u8, mut fragbuff: *mut u8, mut fragbuff_maxsize: u64, mut defragbuff: *mut u8, mut defragbuff_maxsize: u64, mut defragpayload_len: *mut u64) -> u32 {
    let mut elemunit_fragid: u8 = 0 as u8;
    let mut elemunit_hdrlen: u64 = 0 as u64;
    let mut elemunit_id_pos: i32 = 0 as i32;
    let mut elemunit_len_pos: i32 = 0 as i32;
    let mut elemunit_idext_pos: i32 = 0 as i32;
    let mut is_fragseq: bool = false;
    let mut fragseq_totallen: u64 = 0 as u64;
    let mut fragseq_payloadlen: u64 = 0 as u64;
    let mut curr_elemunit_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut curr_elemunit_payloadlen: u64 = 0 as u64;
    let mut curr_elemunit_totallen: u64 = 0 as u64;
    let mut src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut defragpayload_currlen: u64 = 0 as u64;
    let mut fragbuff_remlen: u64 = 0 as u64;
    let mut ret: u32 = wlan_get_elemunit_info(is_subelem, subelemfragid, (((&raw mut (elemunit_fragid))) as *mut u8), (((&raw mut (elemunit_hdrlen))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (((&raw mut (elemunit_id_pos))) as *mut i32), (((&raw mut (elemunit_len_pos))) as *mut i32), (((&raw mut (elemunit_idext_pos))) as *mut i32));
    if (((0 as u32)) != (ret)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Get elem unit info: Error %d\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if (!(!(fragbuff).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Src buff for frag seq is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((fragbuff_maxsize) == ((0 as u64))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Size of src buff for frag seq is 0\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(inline_defrag)) {
        if (!(!(defragbuff).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Dest buff for defragged payload is NULL\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        if ((defragbuff_maxsize) == ((0 as u64))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Size of dest buff for defragged payload is 0\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    }
    if (!(!(defragpayload_len).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Ptr to len of defragged payload is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ret = wlan_get_elemsubelem_fragseq_info(is_subelem, subelemfragid, fragbuff, fragbuff_maxsize, (((&raw mut (is_fragseq))) as *mut bool), (((&raw mut (fragseq_totallen))) as *mut u64), (((&raw mut (fragseq_payloadlen))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        return ret;
    }
    if (!(is_fragseq)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Frag seq not found at start of src buff for frag seq\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if (((!(inline_defrag))) && (((defragbuff_maxsize) < (fragseq_payloadlen)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"(Size of dest buff for defragged payload %zu) < (size of frag seq payload %zu)\0".as_ptr()) as *const u8), defragbuff_maxsize, fragseq_payloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    defragpayload_currlen = (0 as u64);
    fragbuff_remlen = fragbuff_maxsize;
    curr_elemunit_ptr = fragbuff;
    if (((!(is_subelem))) && ((((((*(curr_elemunit_ptr).wrapping_offset((elemunit_id_pos) as isize))) as i32)) == ((255 as i32))))) {
        curr_elemunit_payloadlen = (((((((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as i32)).wrapping_sub((1 as i32)))) as u64);
        src = ((curr_elemunit_ptr).wrapping_offset((elemunit_hdrlen) as isize)).wrapping_offset(((1 as i32)) as isize);
    } else {
        curr_elemunit_payloadlen = (((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64);
        src = (curr_elemunit_ptr).wrapping_offset((elemunit_hdrlen) as isize);
    }
    curr_elemunit_totallen = ((elemunit_hdrlen).wrapping_add((((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64)));
    if inline_defrag {
        dst = src;
    } else {
        dst = defragbuff;
        qdf_mem_copy(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((curr_elemunit_payloadlen) as u32));
    }
    { let __old = defragpayload_currlen; let __nv = __old.wrapping_add(curr_elemunit_payloadlen); defragpayload_currlen = __nv; __nv };
    { let __old = fragbuff_remlen; let __nv = __old.wrapping_sub(curr_elemunit_totallen); fragbuff_remlen = __nv; __nv };
    { let __old = dst; let __nv = __old.wrapping_offset((curr_elemunit_payloadlen) as isize); dst = __nv; __nv };
    { let __old = curr_elemunit_ptr; let __nv = __old.wrapping_offset((curr_elemunit_totallen) as isize); curr_elemunit_ptr = __nv; __nv };
    '__kf_loop_1: while (((((*(curr_elemunit_ptr).wrapping_offset((elemunit_id_pos) as isize))) as i32)) == (((elemunit_fragid) as i32))) {
        curr_elemunit_payloadlen = (((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64);
        curr_elemunit_totallen = ((elemunit_hdrlen).wrapping_add((((*(curr_elemunit_ptr).wrapping_offset((elemunit_len_pos) as isize))) as u64)));
        src = (curr_elemunit_ptr).wrapping_offset((elemunit_hdrlen) as isize);
        if inline_defrag {
            qdf_mem_move(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((curr_elemunit_payloadlen) as u32));
        } else {
            qdf_mem_copy(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((curr_elemunit_payloadlen) as u32));
        }
        { let __old = defragpayload_currlen; let __nv = __old.wrapping_add(curr_elemunit_payloadlen); defragpayload_currlen = __nv; __nv };
        { let __old = fragbuff_remlen; let __nv = __old.wrapping_sub(curr_elemunit_totallen); fragbuff_remlen = __nv; __nv };
        if ((fragbuff_remlen) == ((0 as u64))) {
            break '__kf_loop_1;
        }
        { let __old = dst; let __nv = __old.wrapping_offset((curr_elemunit_payloadlen) as isize); dst = __nv; __nv };
        { let __old = curr_elemunit_ptr; let __nv = __old.wrapping_offset((curr_elemunit_totallen) as isize); curr_elemunit_ptr = __nv; __nv };
    }
    if (((((inline_defrag) as i32)) != 0) && (((fragbuff_remlen) != ((0 as u64))))) {
        src = curr_elemunit_ptr;
        qdf_mem_move(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((fragbuff_remlen) as u32));
    }
    (*(defragpayload_len)) = defragpayload_currlen;
    return (0 as u32);
}

// source line 1400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_elem_fragseq_requirements(mut elemid: u8, mut payloadlen: u64, mut is_frag_required: *mut bool, mut required_fragbuff_size: *mut u64) -> u32 {
    return wlan_get_elemsubelem_fragseq_creationparams(((0 as i32)) != 0, elemid, payloadlen, is_frag_required, required_fragbuff_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
}

// source line 1416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_create_elem_fragseq(mut inline_frag: bool, mut elemid: u8, mut elemidext: u8, mut payloadbuff: *mut u8, mut payloadbuff_maxsize: u64, mut payloadlen: u64, mut fragbuff: *mut u8, mut fragbuff_maxsize: u64, mut fragseqlen: *mut u64) -> u32 {
    return wlan_create_elemsubelem_fragseq(inline_frag, ((0 as i32)) != 0, elemid, elemidext, (0 as u8), payloadbuff, payloadbuff_maxsize, payloadlen, fragbuff, fragbuff_maxsize, fragseqlen);
}

// source line 1440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_subelem_fragseq_requirements(mut subelemid: u8, mut payloadlen: u64, mut is_frag_required: *mut bool, mut required_fragbuff_size: *mut u64) -> u32 {
    return wlan_get_elemsubelem_fragseq_creationparams(((1 as i32)) != 0, subelemid, payloadlen, is_frag_required, required_fragbuff_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
}

// source line 1456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_create_subelem_fragseq(mut inline_frag: bool, mut subelemid: u8, mut subelemfragid: u8, mut payloadbuff: *mut u8, mut payloadbuff_maxsize: u64, mut payloadlen: u64, mut fragbuff: *mut u8, mut fragbuff_maxsize: u64, mut fragseqlen: *mut u64) -> u32 {
    return wlan_create_elemsubelem_fragseq(inline_frag, ((1 as i32)) != 0, subelemid, (0 as u8), subelemfragid, payloadbuff, payloadbuff_maxsize, payloadlen, fragbuff, fragbuff_maxsize, fragseqlen);
}

// source line 1479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_elem_fragseq_info(mut elembuff: *mut u8, mut elembuff_maxsize: u64, mut is_fragseq: *mut bool, mut fragseq_totallen: *mut u64, mut fragseq_payloadlen: *mut u64) -> u32 {
    return wlan_get_elemsubelem_fragseq_info(((0 as i32)) != 0, (0 as u8), elembuff, elembuff_maxsize, is_fragseq, fragseq_totallen, fragseq_payloadlen);
}

// source line 1494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_defrag_elem_fragseq(mut inline_defrag: bool, mut fragbuff: *mut u8, mut fragbuff_maxsize: u64, mut defragbuff: *mut u8, mut defragbuff_maxsize: u64, mut defragpayload_len: *mut u64) -> u32 {
    return wlan_defrag_elemsubelem_fragseq(inline_defrag, ((0 as i32)) != 0, (0 as u8), fragbuff, fragbuff_maxsize, defragbuff, defragbuff_maxsize, defragpayload_len);
}

// source line 1511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_subelem_fragseq_info(mut subelemfragid: u8, mut subelembuff: *mut u8, mut subelembuff_maxsize: u64, mut is_fragseq: *mut bool, mut fragseq_totallen: *mut u64, mut fragseq_payloadlen: *mut u64) -> u32 {
    return wlan_get_elemsubelem_fragseq_info(((1 as i32)) != 0, subelemfragid, subelembuff, subelembuff_maxsize, is_fragseq, fragseq_totallen, fragseq_payloadlen);
}

// source line 1527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_defrag_subelem_fragseq(mut inline_defrag: bool, mut subelemfragid: u8, mut fragbuff: *mut u8, mut fragbuff_maxsize: u64, mut defragbuff: *mut u8, mut defragbuff_maxsize: u64, mut defragpayload_len: *mut u64) -> u32 {
    return wlan_defrag_elemsubelem_fragseq(inline_defrag, ((1 as i32)) != 0, subelemfragid, fragbuff, fragbuff_maxsize, defragbuff, defragbuff_maxsize, defragpayload_len);
}

// source line 1545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_emulation_platform(mut phy_version: u32) -> bool {
    if ((((((((((((phy_version) == ((((43968 as i32)) as u32)))) || (((phy_version) == ((((43969 as i32)) as u32)))))) || (((phy_version) == ((((43970 as i32)) as u32)))))) || (((phy_version) == ((((43971 as i32)) as u32)))))) || (((phy_version) == ((((65535 as i32)) as u32)))))) || (((phy_version) == ((((43981 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_pdev_id_from_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dbg_id: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_id: u32 = (4294967295 as u32);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, dbg_id);
    if !(vdev).is_null() {
        pdev = wlan_vdev_get_pdev(vdev);
        if !(pdev).is_null() {
            pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
        }
        wlan_objmgr_vdev_release_ref(vdev, dbg_id);
    }
    return pdev_id;
}

// source line 1578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_self_macaddr_from_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dbg_id: u32, mut self_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, dbg_id);
    if !(vdev).is_null() {
        wlan_vdev_obj_lock(vdev);
        qdf_mem_copy((((((&raw mut (*(self_mac_addr)).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wlan_vdev_obj_unlock(vdev);
        wlan_objmgr_vdev_release_ref(vdev, dbg_id);
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 1603
unsafe extern "C" fn wlan_vdev_active(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut flag: *mut u8 = ((arg) as *mut u8);
    wlan_vdev_obj_lock(vdev);
    if ((wlan_vdev_mlme_is_active(vdev)) == ((0 as u32))) {
        (*(flag)) = (((1 as i32)) as u8);
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 1616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_is_up(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return wlan_vdev_allow_connect_n_tx(vdev);
}

// source line 1622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_is_vdev_active(mut pdev: *mut wlan_objmgr_pdev, mut dbg_id: u32) -> u32 {
    let mut flag: u8 = (0 as u8);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_vdev_active), (((((&raw mut (flag))) as *mut u8)) as *mut core::ffi::c_void), (0 as u8), dbg_id);
    if ((((flag) as i32)) == ((1 as i32))) {
        return (0 as u32);
    }
    return (((4 as i32)) as u32);
}

// source line 1641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_change_map_index(mut map: *mut u64, mut id: u8, mut set: u8) {
    if (set) != 0 {
        __qdf_set_bit(((id) as u32), map);
    } else {
        __qdf_clear_bit(((id) as u32), map);
    }
}

// source line 1649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_map_index_is_set(mut map: *mut u64, mut id: u8) -> bool {
    return __qdf_test_bit(((id) as u32), map);
}

// source line 1654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_map_is_any_index_set(mut map: *mut u64, mut nbytes: u64) -> bool {
    return (!(__qdf_bitmap_empty(map, (((((8 as i32)) as u64)).wrapping_mul(nbytes)))));
}

// source line 1659
unsafe extern "C" fn wlan_vdev_chan_change_pending(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut vdev_id_map: *mut u64 = ((arg) as *mut u64);
    let mut id: u8 = (0 as u8);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    wlan_vdev_obj_lock(vdev);
    if ((wlan_vdev_chan_config_valid(vdev)) == ((0 as u32))) {
        id = wlan_vdev_get_id(vdev);
        if ((((id) as i32)) >= (((wlan_psoc_get_max_vdev_count(psoc)) as i32))) {
            wlan_vdev_obj_unlock(vdev);
            return;
        }
        wlan_util_change_map_index(vdev_id_map, id, (((1 as i32)) as u8));
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 1686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_chan_change_pending_vdevs(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id_map: *mut u64, mut dbg_id: u32) -> u32 {
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_vdev_chan_change_pending), ((vdev_id_map) as *mut core::ffi::c_void), (0 as u8), dbg_id);
    return (0 as u32);
}

// source line 1700
unsafe extern "C" fn wlan_vdev_down_pending(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut vdev_id_map: *mut u64 = ((arg) as *mut u64);
    let mut id: u8 = (0 as u8);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut cmd_type: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    if wlan_vdev_mlme_is_mlo_bridge_vdev(vdev) {
        return;
    }
    cmd_type = wlan_serialization_get_vdev_active_cmd_type(vdev);
    wlan_vdev_obj_lock(vdev);
    if ((((wlan_vdev_mlme_is_init_state(vdev)) != ((0 as u32)))) || (((cmd_type) == ((((20 as i32)) as u32))))) {
        id = wlan_vdev_get_id(vdev);
        if ((((id) as i32)) >= (((wlan_psoc_get_max_vdev_count(psoc)) as i32))) {
            wlan_vdev_obj_unlock(vdev);
            return;
        }
        wlan_util_change_map_index(vdev_id_map, id, (((1 as i32)) as u8));
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 1732
unsafe extern "C" fn wlan_vdev_ap_down_pending(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut vdev_id_map: *mut u64 = ((arg) as *mut u64);
    let mut id: u8 = (0 as u8);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut cmd_type: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((1 as i32)) as u32))) {
        return;
    }
    if wlan_vdev_mlme_is_mlo_bridge_vdev(vdev) {
        return;
    }
    cmd_type = wlan_serialization_get_vdev_active_cmd_type(vdev);
    wlan_vdev_obj_lock(vdev);
    if ((((wlan_vdev_mlme_is_init_state(vdev)) != ((0 as u32)))) || (((cmd_type) == ((((20 as i32)) as u32))))) {
        id = wlan_vdev_get_id(vdev);
        if ((((id) as i32)) >= (((wlan_psoc_get_max_vdev_count(psoc)) as i32))) {
            wlan_vdev_obj_unlock(vdev);
            return;
        }
        wlan_util_change_map_index(vdev_id_map, id, (((1 as i32)) as u8));
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 1767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_chan_change_pending_vdevs_down(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id_map: *mut u64, mut dbg_id: u32) -> u32 {
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_vdev_down_pending), ((vdev_id_map) as *mut core::ffi::c_void), (0 as u8), dbg_id);
    return (0 as u32);
}

// source line 1782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_chan_change_pending_ap_vdevs_down(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id_map: *mut u64, mut dbg_id: u32) -> u32 {
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_vdev_ap_down_pending), ((vdev_id_map) as *mut core::ffi::c_void), (0 as u8), dbg_id);
    return (0 as u32);
}

// source line 1799
#[inline(always)]
unsafe extern "C" fn wlan_chan_puncture_eq(mut chan1: *mut wlan_channel, mut chan2: *mut wlan_channel) -> bool {
    if (((((*(chan1)).puncture_bitmap) as i32)) == ((((*(chan2)).puncture_bitmap) as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_chan_eq(mut chan1: *mut wlan_channel, mut chan2: *mut wlan_channel) -> u32 {
    if (((((((((*(chan1)).ch_ieee) as i32)) == ((((*(chan2)).ch_ieee) as i32)))) && ((((((*(chan1)).ch_freq_seg2) as i32)) == ((((*(chan2)).ch_freq_seg2) as i32)))))) && ((((wlan_chan_puncture_eq(chan1, chan2)) as i32)) != 0)) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 1824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_chan_copy(mut tgt: *mut wlan_channel, mut src: *mut wlan_channel) {
    qdf_mem_copy(((tgt) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), (((40u64)) as u32));
}

// source line 1829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_get_active_channel(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_channel {
    let mut comp_vdev_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if ((wlan_vdev_chan_config_valid(vdev)) == ((0 as u32))) {
        if ((wlan_vdev_mlme_is_active(vdev)) == ((0 as u32))) {
            comp_vdev_chan = wlan_vdev_mlme_get_bss_chan(vdev);
        } else {
            comp_vdev_chan = wlan_vdev_mlme_get_des_chan(vdev);
        }
    }
    return comp_vdev_chan;
}

// source line 1869
unsafe extern "C" fn wlan_get_connected_vdev_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut context: *mut wlan_check_bssid_context = ((args) as *mut wlan_check_bssid_context);
    let mut bss_peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut op_mode: u32 = 0 as u32;
    if (*(context)).connected {
        return;
    }
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return;
    }
    if wlan_cm_is_vdev_disconnected(vdev) {
        return;
    }
    if ((wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (bss_peer_mac))) as *mut qdf_mac_addr))) != ((0 as u32))) {
        return;
    }
    if qdf_is_macaddr_equal((((((&raw mut (bss_peer_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(context)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        (*(context)).connected = ((1 as i32)) != 0;
        (*(context)).vdev_id = wlan_vdev_get_id(vdev);
    }
}

// source line 1897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_connected_vdev_from_psoc_by_bssid(mut psoc: *mut wlan_objmgr_psoc, mut bssid: *mut u8, mut vdev_id: *mut u8) -> bool {
    let mut context: wlan_check_bssid_context = core::mem::zeroed::<wlan_check_bssid_context>();
    qdf_mem_zero((((((&raw mut (context))) as *mut wlan_check_bssid_context)) as *mut core::ffi::c_void), (((8u64)) as u32));
    qdf_mem_copy((((((&raw mut ((context).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(wlan_get_connected_vdev_handler), (((((&raw mut (context))) as *mut wlan_check_bssid_context)) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((79 as i32)) as u32));
    if (context).connected {
        (*(vdev_id)) = (context).vdev_id;
    }
    return (context).connected;
}

// source line 1916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_connected_vdev_by_bssid(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut u8, mut vdev_id: *mut u8) -> bool {
    return wlan_get_connected_vdev_from_psoc_by_bssid(wlan_pdev_get_psoc(pdev), bssid, vdev_id);
}

// source line 1949
unsafe extern "C" fn wlan_get_connected_mlo_dev_ctx_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut context: *mut wlan_check_mld_addr_context = ((args) as *mut wlan_check_mld_addr_context);
    let mut bss_peer_mld_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut op_mode: u32 = 0 as u32;
    if (*(context)).connected {
        return;
    }
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return;
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        return;
    }
    if (((0 as u32)) != (wlan_vdev_get_bss_peer_mld_mac(vdev, (((&raw mut (bss_peer_mld_mac))) as *mut qdf_mac_addr)))) {
        return;
    }
    if qdf_is_macaddr_equal((((((&raw mut (bss_peer_mld_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(context)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        (*(context)).connected = ((1 as i32)) != 0;
        (*(context)).vdev_id = wlan_vdev_get_id(vdev);
    }
}

// source line 1975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_connected_vdev_by_mld_addr(mut psoc: *mut wlan_objmgr_psoc, mut mld_mac: *mut u8, mut vdev_id: *mut u8) -> bool {
    let mut context: wlan_check_mld_addr_context = core::mem::zeroed::<wlan_check_mld_addr_context>();
    qdf_mem_zero((((((&raw mut (context))) as *mut wlan_check_mld_addr_context)) as *mut core::ffi::c_void), (((8u64)) as u32));
    qdf_copy_macaddr((((&raw mut (context).mld_addr)) as *mut qdf_mac_addr), ((((mld_mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(wlan_get_connected_mlo_dev_ctx_handler), (((((&raw mut (context))) as *mut wlan_check_mld_addr_context)) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((67 as i32)) as u32));
    if (context).connected {
        (*(vdev_id)) = (context).vdev_id;
    }
    return (context).connected;
}

// source line 1995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_eht_chan_phy_mode(mut freq: u32, mut bw_val: u16, mut chan_width: u32) -> u32 {
    if wlan_reg_is_24ghz_ch_freq(freq) {
        if ((((bw_val) as i32)) == ((20 as i32))) {
            return (((32 as i32)) as u32);
        } else {
            if ((((bw_val) as i32)) == ((40 as i32))) {
                return (((36 as i32)) as u32);
            }
        }
    } else {
        if ((((bw_val) as i32)) == ((20 as i32))) {
            return (((31 as i32)) as u32);
        } else {
            if ((((bw_val) as i32)) == ((40 as i32))) {
                return (((33 as i32)) as u32);
            } else {
                if ((((bw_val) as i32)) == ((80 as i32))) {
                    return (((37 as i32)) as u32);
                } else {
                    if ((chan_width) == ((((3 as i32)) as u32))) {
                        return (((39 as i32)) as u32);
                    } else {
                        if ((chan_width) == ((((7 as i32)) as u32))) {
                            return (((40 as i32)) as u32);
                        }
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 2029
unsafe extern "C" fn wlan_pdev_chan_match(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut comp_vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut ch_filter: *mut wlan_vdev_ch_check_filter = ((arg) as *mut wlan_vdev_ch_check_filter);
    let mut vdev_chan: wlan_channel = core::mem::zeroed::<wlan_channel>();
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut iter_vdev_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if ((*(ch_filter)).flag) != 0 {
        return;
    }
    if ((comp_vdev) == ((*(ch_filter)).vdev)) {
        return;
    }
    wlan_vdev_obj_lock(comp_vdev);
    chan = wlan_vdev_get_active_channel(comp_vdev);
    if (!(!(chan).is_null())) {
        wlan_vdev_obj_unlock(comp_vdev);
        return;
    }
    wlan_chan_copy((((&raw mut (vdev_chan))) as *mut wlan_channel), chan);
    wlan_vdev_obj_unlock(comp_vdev);
    wlan_vdev_obj_lock((*(ch_filter)).vdev);
    iter_vdev_chan = wlan_vdev_mlme_get_des_chan((*(ch_filter)).vdev);
    if ((wlan_chan_eq((((&raw mut (vdev_chan))) as *mut wlan_channel), iter_vdev_chan)) != ((0 as u32))) {
        (*(ch_filter)).flag = (((1 as i32)) as u8);
        __qdf_trace_noop((((56 as i32)) as u32), ((b"==> iter vdev id: %d: ieee %d, mode %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(comp_vdev)) as i32), (((vdev_chan).ch_ieee) as i32), (vdev_chan).ch_phymode);
        __qdf_trace_noop((((56 as i32)) as u32), ((b"fl %016llx, fl-ext %08x, s1 %d, s2 %d \0".as_ptr()) as *const u8), (vdev_chan).ch_flags, (((vdev_chan).ch_flagext) as i32), (((vdev_chan).ch_freq_seg1) as i32), (((vdev_chan).ch_freq_seg2) as i32));
        __qdf_trace_noop((((56 as i32)) as u32), ((b"==> base vdev id: %d: ieee %d mode %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(ch_filter)).vdev)) as i32), (((*(iter_vdev_chan)).ch_ieee) as i32), (*(iter_vdev_chan)).ch_phymode);
        __qdf_trace_noop((((56 as i32)) as u32), ((b"fl %016llx, fl-ext %08x s1 %d, s2 %d\0".as_ptr()) as *const u8), (*(iter_vdev_chan)).ch_flags, (((*(iter_vdev_chan)).ch_flagext) as i32), (((*(iter_vdev_chan)).ch_freq_seg1) as i32), (((*(iter_vdev_chan)).ch_freq_seg2) as i32));
    }
    wlan_vdev_obj_unlock((*(ch_filter)).vdev);
}

// source line 2078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_pdev_vdevs_deschan_match(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut dbg_id: u32) -> u32 {
    let mut ch_filter: wlan_vdev_ch_check_filter = core::mem::zeroed::<wlan_vdev_ch_check_filter>();
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (wlan_pdev_nif_feat_cap_get(pdev, (((134217728 as i32)) as u32))) != 0 {
        return (0 as u32);
    }
    if ((wlan_objmgr_vdev_try_get_ref(vdev, dbg_id)) == ((0 as u32))) {
        (ch_filter).flag = (0 as u8);
        (ch_filter).vdev = vdev;
        wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_pdev_chan_match), (((((&raw mut (ch_filter))) as *mut wlan_vdev_ch_check_filter)) as *mut core::ffi::c_void), (0 as u8), dbg_id);
        wlan_objmgr_vdev_release_ref(vdev, dbg_id);
        if (((((ch_filter).flag) as i32)) == ((0 as i32))) {
            return (0 as u32);
        }
    }
    return (((16 as i32)) as u32);
}

// source line 2107
unsafe extern "C" fn wlan_vdev_restart_progress(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut flag: *mut u8 = ((arg) as *mut u8);
    wlan_vdev_obj_lock(vdev);
    if ((wlan_vdev_is_restart_progress(vdev)) == ((0 as u32))) {
        (*(flag)) = (((1 as i32)) as u8);
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 2120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_is_pdev_restart_progress(mut pdev: *mut wlan_objmgr_pdev, mut dbg_id: u32) -> u32 {
    let mut flag: u8 = (0 as u8);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_vdev_restart_progress), (((((&raw mut (flag))) as *mut u8)) as *mut core::ffi::c_void), (0 as u8), dbg_id);
    if ((((flag) as i32)) == ((1 as i32))) {
        return (0 as u32);
    }
    return (((4 as i32)) as u32);
}

// source line 2138
unsafe extern "C" fn wlan_vdev_scan_allowed(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut flag: *mut u8 = ((arg) as *mut u8);
    wlan_vdev_obj_lock(vdev);
    if ((wlan_vdev_mlme_is_scan_allowed(vdev)) != ((0 as u32))) {
        (*(flag)) = (((1 as i32)) as u8);
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 2151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_is_pdev_scan_allowed(mut pdev: *mut wlan_objmgr_pdev, mut dbg_id: u32) -> u32 {
    let mut flag: u8 = (0 as u8);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_vdev_scan_allowed), (((((&raw mut (flag))) as *mut u8)) as *mut core::ffi::c_void), (0 as u8), dbg_id);
    if ((((flag) as i32)) == ((1 as i32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_stats_get_rssi(mut db2dbm_enabled: bool, mut bcn_snr: i32, mut dat_snr: i32, mut rssi: *mut i8) {
    let mut snr: u32 = 0 as u32;
    if db2dbm_enabled {
        if ((bcn_snr) != ((255 as i32))) {
            (*(rssi)) = ((bcn_snr) as i8);
        } else {
            if ((dat_snr) != ((255 as i32))) {
                (*(rssi)) = ((dat_snr) as i8);
            } else {
                (*(rssi)) = ((((96 as i32)).wrapping_neg()) as i8);
            }
        }
    } else {
        if ((((bcn_snr) >= ((0 as i32)))) && (((bcn_snr) < ((96 as i32))))) {
            snr = ((bcn_snr) as u32);
        } else {
            if ((((dat_snr) >= ((0 as i32)))) && (((dat_snr) < ((96 as i32))))) {
                snr = ((dat_snr) as u32);
            } else {
                snr = (0 as u32);
            }
        }
        (*(rssi)) = ((((snr).wrapping_add(((((96 as i32)).wrapping_neg()) as u32)))) as i8);
    }
}

// source line 2205
unsafe extern "C" fn wlan_util_get_mode_specific_peer_count(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut temp_count: u16 = (0 as u16);
    let mut count: *mut wlan_op_mode_peer_count = ((arg) as *mut wlan_op_mode_peer_count);
    wlan_vdev_obj_lock(vdev);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((*(count)).opmode)) {
        temp_count = wlan_vdev_get_peer_count(vdev);
        if ((((temp_count) as i32)) > ((1 as i32))) {
            { let __lp = ((&raw mut (*(count)).peer_count)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((((temp_count) as i32)).wrapping_sub((1 as i32)))) as u16)); *__lp = __nv; __nv };
        }
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 2222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_get_peer_count_for_mode(mut pdev: *mut wlan_objmgr_pdev, mut mode: u32) -> u16 {
    let mut count: wlan_op_mode_peer_count = core::mem::zeroed::<wlan_op_mode_peer_count>();
    (count).opmode = mode;
    (count).peer_count = (0 as u16);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_util_get_mode_specific_peer_count), (((((&raw mut (count))) as *mut wlan_op_mode_peer_count)) as *mut core::ffi::c_void), (0 as u8), (0 as u32));
    return (count).peer_count;
}

// source line 2398
unsafe extern "C" fn wlan_minidump_log_enabled(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 2405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_minidump_log(mut start_addr: *mut core::ffi::c_void, mut size: u64, mut psoc_obj: *mut core::ffi::c_void, mut r#type: u32, mut name: *const u8) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(psoc_obj).is_null())) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"Minidump: Psoc is NULL\0".as_ptr()) as *const u8));
        return;
    }
    psoc = ((psoc_obj) as *mut wlan_objmgr_psoc);
    if ((!(psoc).is_null()) && ((((wlan_minidump_log_enabled(psoc, r#type)) as i32)) != 0)) {
        qdf_minidump_log(start_addr, size, name);
    }
}

// source line 2424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_minidump_remove(mut start_addr: *mut core::ffi::c_void, mut size: u64, mut psoc_obj: *mut core::ffi::c_void, mut r#type: u32, mut name: *const u8) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(psoc_obj).is_null())) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"Minidump: Psoc is NULL\0".as_ptr()) as *const u8));
        return;
    }
    psoc = ((psoc_obj) as *mut wlan_objmgr_psoc);
    if ((!(psoc).is_null()) && ((((wlan_minidump_log_enabled(psoc, r#type)) as i32)) != 0)) {
        qdf_minidump_remove(start_addr, size, name);
    }
}

// source line 2443
unsafe extern "C" fn vdev_cac_in_progress(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut cac_is_in_progress: *mut bool = ((arg) as *mut bool);
    if (*(cac_is_in_progress)) {
        return;
    }
    if ((wlan_vdev_is_dfs_cac_wait(vdev)) == ((0 as u32))) {
        (*(cac_is_in_progress)) = ((1 as i32)) != 0;
    }
}

// source line 2456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_is_vdev_in_cac_wait(mut pdev: *mut wlan_objmgr_pdev, mut dbg_id: u32) -> bool {
    let mut cac_is_in_progress: bool = ((0 as i32)) != 0;
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(vdev_cac_in_progress), (((((&raw mut (cac_is_in_progress))) as *mut bool)) as *mut core::ffi::c_void), (0 as u8), dbg_id);
    return cac_is_in_progress;
}

// source line 2471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_rsn_data_from_ie_ptr(mut ie_ptr: *const u8, mut ie_len: i32) -> *const u8 {
    let mut rsn_ie: *const u8 = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd*\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ie_ptr, ((ie_len) as u16));
    if ((!(rsn_ie).is_null()) && ((((((*(rsn_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) > ((4 as i32))))) {
        return rsn_ie;
    }
    rsn_ie = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd)\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ie_ptr, ((ie_len) as u16));
    if ((!(rsn_ie).is_null()) && ((((((*(rsn_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) > ((4 as i32))))) {
        return rsn_ie;
    }
    rsn_ie = wlan_get_ie_ptr_from_eid((((48 as i32)) as u8), ie_ptr, ie_len);
    if !(rsn_ie).is_null() {
        return rsn_ie;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 2502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_rsnxe_data_from_ie_ptr(mut ie_ptr: *const u8, mut ie_len: i32) -> *const u8 {
    let mut rsnx_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rsno_gen: u8 = wlan_is_rsn_override_present(ie_ptr, ie_len);
    rsnx_ie = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd+\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ie_ptr, ((ie_len) as u16));
    if ((!(rsnx_ie).is_null()) && ((((rsno_gen) as i32)) != 0)) {
        return rsnx_ie;
    }
    rsnx_ie = wlan_get_ie_ptr_from_eid((((244 as i32)) as u8), ie_ptr, ie_len);
    if !(rsnx_ie).is_null() {
        return rsnx_ie;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 2521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_rsn_override_present(mut ie: *const u8, mut len: i32) -> u8 {
    let mut rsno: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    if (((!(!(ie).is_null()))) || (((len) <= ((4 as i32))))) {
        return (0 as u8);
    }
    rsno = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd*\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ie, ((len) as u16));
    if !(rsno).is_null() {
        return (((3 as i32)) as u8);
    }
    rsno = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd)\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ie, ((len) as u16));
    if !(rsno).is_null() {
        return (((2 as i32)) as u8);
    }
    return (0 as u8);
}

// source line 2541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_rsn_sel_ie_from_ie_ptr(mut ie: *const u8, mut len: i32) -> *const u8 {
    return wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd,\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ie, ((len) as u16));
}

