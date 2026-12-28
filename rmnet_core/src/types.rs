// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum data_ep_type_enum_v01
pub const DATA_EP_TYPE_ENUM_MIN_ENUM_VAL_V01: i32 = -2147483648 as i32;
pub const DATA_EP_TYPE_RESERVED_V01: i32 = 0 as i32;
pub const DATA_EP_TYPE_HSIC_V01: i32 = 1 as i32;
pub const DATA_EP_TYPE_HSUSB_V01: i32 = 2 as i32;
pub const DATA_EP_TYPE_PCIE_V01: i32 = 3 as i32;
pub const DATA_EP_TYPE_EMBEDDED_V01: i32 = 4 as i32;
pub const DATA_EP_TYPE_ENUM_MAX_ENUM_VAL_V01: i32 = 2147483647 as i32;

// enum dfc_ip_type_enum_v01
pub const DFC_IP_TYPE_ENUM_MIN_ENUM_VAL_V01: i32 = -2147483647 as i32;
pub const DFC_IPV4_TYPE_V01: i32 = 4 as i32;
pub const DFC_IPV6_TYPE_V01: i32 = 6 as i32;
pub const DFC_IP_TYPE_ENUM_MAX_ENUM_VAL_V01: i32 = 2147483647 as i32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_datarmnet_core_rmnet_config_c_59_1_
pub const IFLA_RMNET_DFC_QOS: u32 = 3 as u32;
pub const IFLA_RMNET_UL_AGG_PARAMS: u32 = 4 as u32;
pub const IFLA_RMNET_UL_AGG_STATE_ID: u32 = 5 as u32;
pub const __IFLA_RMNET_EXT_MAX: u32 = 6 as u32;

// enum hrtimer_mode
pub const HRTIMER_MODE_ABS: u32 = 0 as u32;
pub const HRTIMER_MODE_REL: u32 = 1 as u32;
pub const HRTIMER_MODE_PINNED: u32 = 2 as u32;
pub const HRTIMER_MODE_SOFT: u32 = 4 as u32;
pub const HRTIMER_MODE_HARD: u32 = 8 as u32;
pub const HRTIMER_MODE_LAZY_REARM: u32 = 16 as u32;
pub const HRTIMER_MODE_ABS_PINNED: u32 = 2 as u32;
pub const HRTIMER_MODE_REL_PINNED: u32 = 3 as u32;
pub const HRTIMER_MODE_ABS_SOFT: u32 = 4 as u32;
pub const HRTIMER_MODE_REL_SOFT: u32 = 5 as u32;
pub const HRTIMER_MODE_ABS_PINNED_SOFT: u32 = 6 as u32;
pub const HRTIMER_MODE_REL_PINNED_SOFT: u32 = 7 as u32;
pub const HRTIMER_MODE_ABS_HARD: u32 = 8 as u32;
pub const HRTIMER_MODE_REL_HARD: u32 = 9 as u32;
pub const HRTIMER_MODE_ABS_PINNED_HARD: u32 = 10 as u32;
pub const HRTIMER_MODE_REL_PINNED_HARD: u32 = 11 as u32;

// enum hrtimer_restart
pub const HRTIMER_NORESTART: u32 = 0 as u32;
pub const HRTIMER_RESTART: u32 = 1 as u32;

// enum netdev_tx
pub const __NETDEV_TX_MIN: i32 = -2147483648 as i32;
pub const NETDEV_TX_OK: i32 = 0 as i32;
pub const NETDEV_TX_BUSY: i32 = 16 as i32;

// enum qmi_array_type
pub const NO_ARRAY: u32 = 0 as u32;
pub const STATIC_ARRAY: u32 = 1 as u32;
pub const VAR_LEN_ARRAY: u32 = 2 as u32;

// enum qmi_elem_type
pub const QMI_EOTI: u32 = 0 as u32;
pub const QMI_OPT_FLAG: u32 = 1 as u32;
pub const QMI_DATA_LEN: u32 = 2 as u32;
pub const QMI_UNSIGNED_1_BYTE: u32 = 3 as u32;
pub const QMI_UNSIGNED_2_BYTE: u32 = 4 as u32;
pub const QMI_UNSIGNED_4_BYTE: u32 = 5 as u32;
pub const QMI_UNSIGNED_8_BYTE: u32 = 6 as u32;
pub const QMI_SIGNED_2_BYTE_ENUM: u32 = 7 as u32;
pub const QMI_SIGNED_4_BYTE_ENUM: u32 = 8 as u32;
pub const QMI_STRUCT: u32 = 9 as u32;
pub const QMI_STRING: u32 = 10 as u32;

// enum rmnet_ch_switch_state
pub const CH_SWITCH_NONE: u32 = 0 as u32;
pub const CH_SWITCH_STARTED: u32 = 1 as u32;
pub const CH_SWITCH_ACKED: u32 = 2 as u32;
pub const CH_SWITCH_FAILED_RETRY: u32 = 3 as u32;

// enum rmnet_ctl_log_lvl
pub const RMNET_CTL_LOG_CRIT: u32 = 0 as u32;
pub const RMNET_CTL_LOG_ERR: u32 = 1 as u32;
pub const RMNET_CTL_LOG_INFO: u32 = 2 as u32;
pub const RMNET_CTL_LOG_DEBUG: u32 = 3 as u32;

// enum rmnet_packet_context
pub const RMNET_NET_RX_CTX: u32 = 0 as u32;
pub const RMNET_WQ_CTX: u32 = 1 as u32;

// enum rx_handler_result
pub const RX_HANDLER_CONSUMED: u32 = 0 as u32;
pub const RX_HANDLER_ANOTHER: u32 = 1 as u32;
pub const RX_HANDLER_EXACT: u32 = 2 as u32;
pub const RX_HANDLER_PASS: u32 = 3 as u32;

// enum wda_powersave_config_mask_enum_v01
pub const WDA_DATA_POWERSAVE_CONFIG_MASK_ENUM_MIN_ENUM_VAL_V01: i32 = -2147483647 as i32;
pub const WDA_DATA_POWERSAVE_CONFIG_NOT_SUPPORTED: i32 = 0 as i32;
pub const WDA_DATA_POWERSAVE_CONFIG_DL_MARKER_V01: i32 = 1 as i32;
pub const WDA_DATA_POWERSAVE_CONFIG_FLOW_CTL_V01: i32 = 2 as i32;
pub const WDA_DATA_POWERSAVE_CONFIG_ALL_MASK_V01: i32 = 2147483647 as i32;
pub const WDA_DATA_POWERSAVE_CONFIG_MASK_ENUM_MAX_ENUM_VAL_V01: i32 = 2147483647 as i32;

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_06f24337ef9b {
    pub __val: *mut core::ffi::c_void,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_06f24337ef9b {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_06f24337ef9b>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_06f24337ef9b>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_26c010a9f5a3 {
    pub saddr: u32,
    pub daddr: u32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_26c010a9f5a3 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_26c010a9f5a3>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_26c010a9f5a3>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_2fdb07faa530 {
    pub port: *mut rmnet_port,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_2fdb07faa530 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_2fdb07faa530>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_2fdb07faa530>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_636b458e82f1 {
    pub __val: *mut core::ffi::c_void,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_636b458e82f1 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_636b458e82f1>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_636b458e82f1>()];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6517703b6498 {
    _pad_0: [u8; 2],
    pub sequence: u16, // offset=2
}
unsafe impl Sync for __anon_rec_6517703b6498 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_6517703b6498>()];
const _: [(); 2] = [(); core::mem::align_of::<__anon_rec_6517703b6498>()];
const _: [(); 2] = [(); core::mem::offset_of!(__anon_rec_6517703b6498, sequence)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_6d052e316b5c {
    pub csum_offset: u16,
    pub csum_start: u16,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_6d052e316b5c {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_6d052e316b5c>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_6d052e316b5c>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_73333a061ad6 {
    pub __val: *mut dfc_qmi_data,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_73333a061ad6 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_73333a061ad6>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_73333a061ad6>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_748cf16c1230 {
    pub next: *mut sk_buff,
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for __anon_rec_748cf16c1230 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_748cf16c1230>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_748cf16c1230>()];

// module-local | clang sizeof=776 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_77944ef5907e {
    pub dfc_info: dfc_flow_status_ind_msg_v01,
    pub tx_status: dfc_tx_link_status_ind_msg_v01,
    pub _kforge_size_pad: [u8; 776],
}
unsafe impl Sync for __anon_rec_77944ef5907e {}
const _: [(); 776] = [(); core::mem::size_of::<__anon_rec_77944ef5907e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_77944ef5907e>()];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7b295e004469 {
    pub seq: u32, // offset=0
    pub bytes: u32, // offset=4
    pub pkts: u32, // offset=8
    pub flows: u32, // offset=12
    pub flow: [rmnet_map_flow_info_le; 0], // offset=16
}
unsafe impl Sync for __anon_rec_7b295e004469 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_7b295e004469>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_7b295e004469>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_7b295e004469, seq)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_7b295e004469, bytes)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_7b295e004469, pkts)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_7b295e004469, flows)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_7b295e004469, flow)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7fbaa5d737fd {
    _pad_0: [u8; 16],
    pub dev: *mut net_device, // offset=16
}
unsafe impl Sync for __anon_rec_7fbaa5d737fd {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_7fbaa5d737fd>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7fbaa5d737fd>()];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_7fbaa5d737fd, dev)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_85d95211c089 {
    pub echo: __anon_rec_6517703b6498,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_85d95211c089 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_85d95211c089>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_85d95211c089>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8a6ed1d1b7b5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8a6ed1d1b7b5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8a6ed1d1b7b5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8a6ed1d1b7b5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8a6ed1d23a8c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8a6ed1d23a8c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8a6ed1d23a8c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8a6ed1d23a8c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8a6ed1da0c3a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8a6ed1da0c3a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8a6ed1da0c3a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8a6ed1da0c3a>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_8edb91cd69fe {
    pub val: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_8edb91cd69fe {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8edb91cd69fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8edb91cd69fe>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_966b2cfd87c3 {
    pub __val: *mut core::ffi::c_void,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_966b2cfd87c3 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_966b2cfd87c3>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_966b2cfd87c3>()];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_a37603041cae {
    pub saddr: in6_addr,
    pub daddr: in6_addr,
    pub _kforge_size_pad: [u8; 32],
}
unsafe impl Sync for __anon_rec_a37603041cae {}
const _: [(); 32] = [(); core::mem::size_of::<__anon_rec_a37603041cae>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_a37603041cae>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bd6eb949110c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bd6eb949110c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bd6eb949110c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bd6eb949110c>()];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_edcbbbfdc353 {
    _pad_0: [u8; 2],
    pub flow_control_seq_num: u16, // offset=2
    pub qos_id: u32, // offset=4
}
unsafe impl Sync for __anon_rec_edcbbbfdc353 {}
impl __anon_rec_edcbbbfdc353 {
    #[inline(always)]
    pub const unsafe fn __bf_get_ip_family(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ip_family(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 14) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 14) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 14) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_edcbbbfdc353>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_edcbbbfdc353>()];
const _: [(); 2] = [(); core::mem::offset_of!(__anon_rec_edcbbbfdc353, flow_control_seq_num)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_edcbbbfdc353, qos_id)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_ee4f964feb8e {
    pub u_echo: icmpv6_echo,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_ee4f964feb8e {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_ee4f964feb8e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_ee4f964feb8e>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_efd52644ded6 {
    pub rlock: raw_spinlock,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_efd52644ded6 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_efd52644ded6>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_efd52644ded6>()];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f22c8806b7ab {
    pub seq_num: u32, // offset=0
    pub start_end_seq_num: u32, // offset=4
    pub row_bytes_pending: u32, // offset=8
    pub fc_bytes_pending: u32, // offset=12
}
unsafe impl Sync for __anon_rec_f22c8806b7ab {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_f22c8806b7ab>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_f22c8806b7ab>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_f22c8806b7ab, seq_num)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_f22c8806b7ab, start_end_seq_num)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_f22c8806b7ab, row_bytes_pending)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_f22c8806b7ab, fc_bytes_pending)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_fc4048c2939f {
    pub protocol: u16,
    pub priority: u32,
    pub hash: u32,
    pub _kforge_size_pad: [u8; 56],
}
unsafe impl Sync for __anon_rec_fc4048c2939f {}
impl __anon_rec_fc4048c2939f {
    #[inline(always)]
    pub const unsafe fn __bf_get_ip_summed(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ip_summed(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pkt_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 3) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pkt_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_sw_hash(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_hash(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_fc4048c2939f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_fc4048c2939f>()];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_feec10d386c3 {
    _pad_0: [u8; 36],
    pub mark: u32, // offset=36
    _pad_1: [u8; 16],
}
unsafe impl Sync for __anon_rec_feec10d386c3 {}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_feec10d386c3>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_feec10d386c3>()];
const _: [(); 36] = [(); core::mem::offset_of!(__anon_rec_feec10d386c3, mark)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic64_t {
    pub counter: i64, // offset=0
}
unsafe impl Sync for atomic64_t {}
const _: [(); 8] = [(); core::mem::size_of::<atomic64_t>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic64_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic64_t, counter)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic_t {
    pub counter: i32, // offset=0
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic_t, counter)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpumask {
    pub bits: [u64; 1], // offset=0
}
unsafe impl Sync for cpumask {}
const _: [(); 8] = [(); core::mem::size_of::<cpumask>()];
const _: [(); 8] = [(); core::mem::align_of::<cpumask>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpumask, bits)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct data_ep_id_type_v01 {
    pub ep_type: i32, // offset=0
    pub iface_id: u32, // offset=4
}
unsafe impl Sync for data_ep_id_type_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<data_ep_id_type_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<data_ep_id_type_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(data_ep_id_type_v01, ep_type)];
const _: [(); 4] = [(); core::mem::offset_of!(data_ep_id_type_v01, iface_id)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct delayed_work {
    pub work: work_struct, // offset=0
    pub timer: timer_list, // offset=32
    _pad_0: [u8; 16],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(delayed_work, work)];
const _: [(); 32] = [(); core::mem::offset_of!(delayed_work, timer)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_ack_cmd {
    pub header: dfc_qmap_header, // offset=0
    pub command_name: u8, // offset=4
    _pad_0: [u8; 1],
    pub reserved2: u16, // offset=6
    pub transaction_id: u32, // offset=8
    _pad_1: [u8; 2],
    pub dfc_seq: u16, // offset=14
    pub reserved5: [u8; 3], // offset=16
    pub bearer_id: u8, // offset=19
}
unsafe impl Sync for dfc_ack_cmd {}
impl dfc_ack_cmd {
    #[inline(always)]
    pub const unsafe fn __bf_get_cmd_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cmd_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved3(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved3(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved4(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved4(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ver(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ver(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 20] = [(); core::mem::size_of::<dfc_ack_cmd>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_ack_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_ack_cmd, header)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_ack_cmd, command_name)];
const _: [(); 6] = [(); core::mem::offset_of!(dfc_ack_cmd, reserved2)];
const _: [(); 8] = [(); core::mem::offset_of!(dfc_ack_cmd, transaction_id)];
const _: [(); 14] = [(); core::mem::offset_of!(dfc_ack_cmd, dfc_seq)];
const _: [(); 16] = [(); core::mem::offset_of!(dfc_ack_cmd, reserved5)];
const _: [(); 19] = [(); core::mem::offset_of!(dfc_ack_cmd, bearer_id)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_ancillary_info_type_v01 {
    pub subs_id: u8, // offset=0
    pub mux_id: u8, // offset=1
    pub bearer_id: u8, // offset=2
    _pad_0: [u8; 1],
    pub reserved: u32, // offset=4
}
unsafe impl Sync for dfc_ancillary_info_type_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<dfc_ancillary_info_type_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_ancillary_info_type_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_ancillary_info_type_v01, subs_id)];
const _: [(); 1] = [(); core::mem::offset_of!(dfc_ancillary_info_type_v01, mux_id)];
const _: [(); 2] = [(); core::mem::offset_of!(dfc_ancillary_info_type_v01, bearer_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_ancillary_info_type_v01, reserved)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_bearer_info_type_v01 {
    pub subs_id: u8, // offset=0
    pub mux_id: u8, // offset=1
    pub bearer_id: u8, // offset=2
    _pad_0: [u8; 1],
    pub ip_type: i32, // offset=4
}
unsafe impl Sync for dfc_bearer_info_type_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<dfc_bearer_info_type_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_bearer_info_type_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_bearer_info_type_v01, subs_id)];
const _: [(); 1] = [(); core::mem::offset_of!(dfc_bearer_info_type_v01, mux_id)];
const _: [(); 2] = [(); core::mem::offset_of!(dfc_bearer_info_type_v01, bearer_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_bearer_info_type_v01, ip_type)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_bind_client_req_msg_v01 {
    pub ep_id_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub ep_id: data_ep_id_type_v01, // offset=4
}
unsafe impl Sync for dfc_bind_client_req_msg_v01 {}
const _: [(); 12] = [(); core::mem::size_of::<dfc_bind_client_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_bind_client_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_bind_client_req_msg_v01, ep_id_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_bind_client_req_msg_v01, ep_id)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_bind_client_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for dfc_bind_client_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<dfc_bind_client_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<dfc_bind_client_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_bind_client_resp_msg_v01, resp)];

// module-local | clang sizeof=776 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_flow_status_ind_msg_v01 {
    pub flow_status_valid: u8, // offset=0
    pub flow_status_len: u8, // offset=1
    _pad_0: [u8; 2],
    pub flow_status: [dfc_flow_status_info_type_v01; 16], // offset=4
    pub eod_ack_reqd_valid: u8, // offset=644
    pub eod_ack_reqd: u8, // offset=645
    pub ancillary_info_valid: u8, // offset=646
    pub ancillary_info_len: u8, // offset=647
    pub ancillary_info: [dfc_ancillary_info_type_v01; 16], // offset=648
}
unsafe impl Sync for dfc_flow_status_ind_msg_v01 {}
const _: [(); 776] = [(); core::mem::size_of::<dfc_flow_status_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_flow_status_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_flow_status_ind_msg_v01, flow_status_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(dfc_flow_status_ind_msg_v01, flow_status_len)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_flow_status_ind_msg_v01, flow_status)];
const _: [(); 644] = [(); core::mem::offset_of!(dfc_flow_status_ind_msg_v01, eod_ack_reqd_valid)];
const _: [(); 645] = [(); core::mem::offset_of!(dfc_flow_status_ind_msg_v01, eod_ack_reqd)];
const _: [(); 646] = [(); core::mem::offset_of!(dfc_flow_status_ind_msg_v01, ancillary_info_valid)];
const _: [(); 647] = [(); core::mem::offset_of!(dfc_flow_status_ind_msg_v01, ancillary_info_len)];
const _: [(); 648] = [(); core::mem::offset_of!(dfc_flow_status_ind_msg_v01, ancillary_info)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_flow_status_info_type_v01 {
    pub subs_id: u8, // offset=0
    pub mux_id: u8, // offset=1
    pub bearer_id: u8, // offset=2
    _pad_0: [u8; 1],
    pub num_bytes: u32, // offset=4
    pub seq_num: u16, // offset=8
    pub qos_ids_len: u8, // offset=10
    _pad_1: [u8; 1],
    pub qos_ids: [dfc_qos_id_type_v01; 2], // offset=12
    pub rx_bytes_valid: u8, // offset=28
    _pad_2: [u8; 3],
    pub rx_bytes: u32, // offset=32
    pub ll_status: u8, // offset=36
    _pad_3: [u8; 3],
}
unsafe impl Sync for dfc_flow_status_info_type_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<dfc_flow_status_info_type_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_flow_status_info_type_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, subs_id)];
const _: [(); 1] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, mux_id)];
const _: [(); 2] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, bearer_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, num_bytes)];
const _: [(); 8] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, seq_num)];
const _: [(); 10] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, qos_ids_len)];
const _: [(); 12] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, qos_ids)];
const _: [(); 28] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, rx_bytes_valid)];
const _: [(); 32] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, rx_bytes)];
const _: [(); 36] = [(); core::mem::offset_of!(dfc_flow_status_info_type_v01, ll_status)];

// module-local | clang sizeof=18 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_get_flow_status_req_msg_v01 {
    pub bearer_id_list_valid: u8, // offset=0
    pub bearer_id_list_len: u8, // offset=1
    pub bearer_id_list: [u8; 16], // offset=2
}
unsafe impl Sync for dfc_get_flow_status_req_msg_v01 {}
const _: [(); 18] = [(); core::mem::size_of::<dfc_get_flow_status_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<dfc_get_flow_status_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_get_flow_status_req_msg_v01, bearer_id_list_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(dfc_get_flow_status_req_msg_v01, bearer_id_list_len)];
const _: [(); 2] = [(); core::mem::offset_of!(dfc_get_flow_status_req_msg_v01, bearer_id_list)];

// module-local | clang sizeof=648 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_get_flow_status_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub flow_status_valid: u8, // offset=4
    pub flow_status_len: u8, // offset=5
    _pad_0: [u8; 2],
    pub flow_status: [dfc_flow_status_info_type_v01; 16], // offset=8
}
unsafe impl Sync for dfc_get_flow_status_resp_msg_v01 {}
const _: [(); 648] = [(); core::mem::size_of::<dfc_get_flow_status_resp_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_get_flow_status_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_get_flow_status_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_get_flow_status_resp_msg_v01, flow_status_valid)];
const _: [(); 5] = [(); core::mem::offset_of!(dfc_get_flow_status_resp_msg_v01, flow_status_len)];
const _: [(); 8] = [(); core::mem::offset_of!(dfc_get_flow_status_resp_msg_v01, flow_status)];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_indication_register_req_msg_v01 {
    pub report_flow_status_valid: u8, // offset=0
    pub report_flow_status: u8, // offset=1
    pub report_tx_link_status_valid: u8, // offset=2
    pub report_tx_link_status: u8, // offset=3
}
unsafe impl Sync for dfc_indication_register_req_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<dfc_indication_register_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<dfc_indication_register_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_indication_register_req_msg_v01, report_flow_status_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(dfc_indication_register_req_msg_v01, report_flow_status)];
const _: [(); 2] = [(); core::mem::offset_of!(dfc_indication_register_req_msg_v01, report_tx_link_status_valid)];
const _: [(); 3] = [(); core::mem::offset_of!(dfc_indication_register_req_msg_v01, report_tx_link_status)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_indication_register_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for dfc_indication_register_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<dfc_indication_register_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<dfc_indication_register_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_indication_register_resp_msg_v01, resp)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_qmap_header {
    _pad_0: [u8; 1],
    pub mux_id: u8, // offset=1
    pub pkt_len: u16, // offset=2
}
unsafe impl Sync for dfc_qmap_header {}
impl dfc_qmap_header {
    #[inline(always)]
    pub const unsafe fn __bf_get_cd_bit(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cd_bit(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pad_len(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pad_len(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved_bit(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved_bit(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<dfc_qmap_header>()];
const _: [(); 2] = [(); core::mem::align_of::<dfc_qmap_header>()];
const _: [(); 1] = [(); core::mem::offset_of!(dfc_qmap_header, mux_id)];
const _: [(); 2] = [(); core::mem::offset_of!(dfc_qmap_header, pkt_len)];

// module-local | clang sizeof=400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_qmi_data {
    pub rmnet_port: *mut core::ffi::c_void, // offset=0
    pub dfc_wq: *mut workqueue_struct, // offset=8
    pub svc_arrive: work_struct, // offset=16
    pub handle: qmi_handle, // offset=48
    pub ssctl: sockaddr_qrtr, // offset=312
    pub svc: svc_info, // offset=324
    pub qmi_ind_work: work_struct, // offset=336
    pub qmi_ind_q: list_head, // offset=368
    pub qmi_ind_lock: spinlock, // offset=384
    pub index: i32, // offset=388
    pub restart_state: i32, // offset=392
    _pad_0: [u8; 4],
}
unsafe impl Sync for dfc_qmi_data {}
const _: [(); 400] = [(); core::mem::size_of::<dfc_qmi_data>()];
const _: [(); 8] = [(); core::mem::align_of::<dfc_qmi_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_qmi_data, rmnet_port)];
const _: [(); 8] = [(); core::mem::offset_of!(dfc_qmi_data, dfc_wq)];
const _: [(); 16] = [(); core::mem::offset_of!(dfc_qmi_data, svc_arrive)];
const _: [(); 48] = [(); core::mem::offset_of!(dfc_qmi_data, handle)];
const _: [(); 312] = [(); core::mem::offset_of!(dfc_qmi_data, ssctl)];
const _: [(); 324] = [(); core::mem::offset_of!(dfc_qmi_data, svc)];
const _: [(); 336] = [(); core::mem::offset_of!(dfc_qmi_data, qmi_ind_work)];
const _: [(); 368] = [(); core::mem::offset_of!(dfc_qmi_data, qmi_ind_q)];
const _: [(); 384] = [(); core::mem::offset_of!(dfc_qmi_data, qmi_ind_lock)];
const _: [(); 388] = [(); core::mem::offset_of!(dfc_qmi_data, index)];
const _: [(); 392] = [(); core::mem::offset_of!(dfc_qmi_data, restart_state)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_qos_id_type_v01 {
    pub qos_id: u32, // offset=0
    pub ip_type: i32, // offset=4
}
unsafe impl Sync for dfc_qos_id_type_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<dfc_qos_id_type_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_qos_id_type_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_qos_id_type_v01, qos_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_qos_id_type_v01, ip_type)];

// module-local | clang sizeof=800 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_svc_ind {
    pub list: list_head, // offset=0
    pub msg_id: u16, // offset=16
    _pad_0: [u8; 2],
    pub d: __anon_rec_77944ef5907e, // offset=20
    _pad_1: [u8; 4],
}
unsafe impl Sync for dfc_svc_ind {}
const _: [(); 800] = [(); core::mem::size_of::<dfc_svc_ind>()];
const _: [(); 8] = [(); core::mem::align_of::<dfc_svc_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_svc_ind, list)];
const _: [(); 16] = [(); core::mem::offset_of!(dfc_svc_ind, msg_id)];
const _: [(); 20] = [(); core::mem::offset_of!(dfc_svc_ind, d)];

// module-local | clang sizeof=132 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dfc_tx_link_status_ind_msg_v01 {
    pub tx_status: u8, // offset=0
    pub bearer_info_valid: u8, // offset=1
    pub bearer_info_len: u8, // offset=2
    _pad_0: [u8; 1],
    pub bearer_info: [dfc_bearer_info_type_v01; 16], // offset=4
}
unsafe impl Sync for dfc_tx_link_status_ind_msg_v01 {}
const _: [(); 132] = [(); core::mem::size_of::<dfc_tx_link_status_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dfc_tx_link_status_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dfc_tx_link_status_ind_msg_v01, tx_status)];
const _: [(); 1] = [(); core::mem::offset_of!(dfc_tx_link_status_ind_msg_v01, bearer_info_valid)];
const _: [(); 2] = [(); core::mem::offset_of!(dfc_tx_link_status_ind_msg_v01, bearer_info_len)];
const _: [(); 4] = [(); core::mem::offset_of!(dfc_tx_link_status_ind_msg_v01, bearer_info)];

// kernel-abi | clang sizeof=656 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ethtool_ops {
    _pad_0: [u8; 88],
    pub nway_reset: Option<unsafe extern "C" fn(*mut net_device) -> i32>, // offset=88
    _pad_1: [u8; 112],
    pub get_strings: Option<unsafe extern "C" fn(*mut net_device, u32, *mut u8)>, // offset=208
    _pad_2: [u8; 8],
    pub get_ethtool_stats: Option<unsafe extern "C" fn(*mut net_device, *mut ethtool_stats, *mut u64)>, // offset=224
    _pad_3: [u8; 32],
    pub get_sset_count: Option<unsafe extern "C" fn(*mut net_device, i32) -> i32>, // offset=264
    _pad_4: [u8; 384],
}
unsafe impl Sync for ethtool_ops {}
const _: [(); 656] = [(); core::mem::size_of::<ethtool_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<ethtool_ops>()];
const _: [(); 88] = [(); core::mem::offset_of!(ethtool_ops, nway_reset)];
const _: [(); 208] = [(); core::mem::offset_of!(ethtool_ops, get_strings)];
const _: [(); 224] = [(); core::mem::offset_of!(ethtool_ops, get_ethtool_stats)];
const _: [(); 264] = [(); core::mem::offset_of!(ethtool_ops, get_sset_count)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ethtool_stats {
    _pad_0: [u8; 8],
}
unsafe impl Sync for ethtool_stats {}
const _: [(); 8] = [(); core::mem::size_of::<ethtool_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ethtool_stats>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct frag_hdr {
    pub nexthdr: u8, // offset=0
    _pad_0: [u8; 7],
}
unsafe impl Sync for frag_hdr {}
const _: [(); 8] = [(); core::mem::size_of::<frag_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<frag_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(frag_hdr, nexthdr)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_family {
    pub hdrsize: u32, // offset=0
    pub name: [u8; 16], // offset=4
    pub version: u32, // offset=20
    pub maxattr: u32, // offset=24
    _pad_0: [u8; 1],
    pub n_ops: u8, // offset=29
    _pad_1: [u8; 10],
    pub policy: *const nla_policy, // offset=40
    _pad_2: [u8; 32],
    pub ops: *const genl_ops, // offset=80
    _pad_3: [u8; 72],
}
unsafe impl Sync for genl_family {}
const _: [(); 160] = [(); core::mem::size_of::<genl_family>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_family>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_family, hdrsize)];
const _: [(); 4] = [(); core::mem::offset_of!(genl_family, name)];
const _: [(); 20] = [(); core::mem::offset_of!(genl_family, version)];
const _: [(); 24] = [(); core::mem::offset_of!(genl_family, maxattr)];
const _: [(); 29] = [(); core::mem::offset_of!(genl_family, n_ops)];
const _: [(); 40] = [(); core::mem::offset_of!(genl_family, policy)];
const _: [(); 80] = [(); core::mem::offset_of!(genl_family, ops)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_info {
    pub snd_seq: u32, // offset=0
    pub snd_portid: u32, // offset=4
    _pad_0: [u8; 24],
    pub attrs: *mut *mut nlattr, // offset=32
    _pad_1: [u8; 64],
}
unsafe impl Sync for genl_info {}
const _: [(); 104] = [(); core::mem::size_of::<genl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_info, snd_seq)];
const _: [(); 4] = [(); core::mem::offset_of!(genl_info, snd_portid)];
const _: [(); 32] = [(); core::mem::offset_of!(genl_info, attrs)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_ops {
    pub doit: Option<unsafe extern "C" fn(*mut sk_buff, *mut genl_info) -> i32>, // offset=0
    _pad_0: [u8; 8],
    pub dumpit: Option<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>, // offset=16
    _pad_1: [u8; 20],
    pub cmd: u8, // offset=44
    _pad_2: [u8; 1],
    pub flags: u8, // offset=46
    _pad_3: [u8; 1],
}
unsafe impl Sync for genl_ops {}
const _: [(); 48] = [(); core::mem::size_of::<genl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_ops, doit)];
const _: [(); 16] = [(); core::mem::offset_of!(genl_ops, dumpit)];
const _: [(); 44] = [(); core::mem::offset_of!(genl_ops, cmd)];
const _: [(); 46] = [(); core::mem::offset_of!(genl_ops, flags)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct gro_cells {
    _pad_0: [u8; 8],
}
unsafe impl Sync for gro_cells {}
const _: [(); 8] = [(); core::mem::size_of::<gro_cells>()];
const _: [(); 8] = [(); core::mem::align_of::<gro_cells>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct header_ops {
    _pad_0: [u8; 48],
}
unsafe impl Sync for header_ops {}
const _: [(); 48] = [(); core::mem::size_of::<header_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<header_ops>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_head {
    pub first: *mut hlist_node, // offset=0
}
unsafe impl Sync for hlist_head {}
const _: [(); 8] = [(); core::mem::size_of::<hlist_head>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_head, first)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_node {
    pub next: *mut hlist_node, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for hlist_node {}
const _: [(); 16] = [(); core::mem::size_of::<hlist_node>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_node, next)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct hrtimer {
    _pad_0: [u8; 80],
}
unsafe impl Sync for hrtimer {}
const _: [(); 80] = [(); core::mem::size_of::<hrtimer>()];
const _: [(); 8] = [(); core::mem::align_of::<hrtimer>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icmp6hdr {
    pub icmp6_type: u8, // offset=0
    _pad_0: [u8; 3],
    pub icmp6_dataun: __anon_rec_ee4f964feb8e, // offset=4
}
unsafe impl Sync for icmp6hdr {}
const _: [(); 8] = [(); core::mem::size_of::<icmp6hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<icmp6hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(icmp6hdr, icmp6_type)];
const _: [(); 4] = [(); core::mem::offset_of!(icmp6hdr, icmp6_dataun)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icmphdr {
    pub r#type: u8, // offset=0
    _pad_0: [u8; 3],
    pub un: __anon_rec_85d95211c089, // offset=4
}
unsafe impl Sync for icmphdr {}
const _: [(); 8] = [(); core::mem::size_of::<icmphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<icmphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(icmphdr, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(icmphdr, un)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icmpv6_echo {
    _pad_0: [u8; 2],
    pub sequence: u16, // offset=2
}
unsafe impl Sync for icmpv6_echo {}
const _: [(); 4] = [(); core::mem::size_of::<icmpv6_echo>()];
const _: [(); 2] = [(); core::mem::align_of::<icmpv6_echo>()];
const _: [(); 2] = [(); core::mem::offset_of!(icmpv6_echo, sequence)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ifla_rmnet_flags {
    pub flags: u32, // offset=0
    pub mask: u32, // offset=4
}
unsafe impl Sync for ifla_rmnet_flags {}
const _: [(); 8] = [(); core::mem::size_of::<ifla_rmnet_flags>()];
const _: [(); 4] = [(); core::mem::align_of::<ifla_rmnet_flags>()];
const _: [(); 0] = [(); core::mem::offset_of!(ifla_rmnet_flags, flags)];
const _: [(); 4] = [(); core::mem::offset_of!(ifla_rmnet_flags, mask)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct in6_addr {
    _pad_0: [u8; 16],
}
unsafe impl Sync for in6_addr {}
const _: [(); 16] = [(); core::mem::size_of::<in6_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<in6_addr>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iphdr {
    _pad_0: [u8; 2],
    pub tot_len: u16, // offset=2
    pub id: u16, // offset=4
    pub frag_off: u16, // offset=6
    _pad_1: [u8; 1],
    pub protocol: u8, // offset=9
    pub check: u16, // offset=10
    pub saddr: u32, // offset=12
    pub daddr: u32, // offset=16
}
unsafe impl Sync for iphdr {}
impl iphdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_ihl(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ihl(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_version(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_version(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 20] = [(); core::mem::size_of::<iphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<iphdr>()];
const _: [(); 2] = [(); core::mem::offset_of!(iphdr, tot_len)];
const _: [(); 4] = [(); core::mem::offset_of!(iphdr, id)];
const _: [(); 6] = [(); core::mem::offset_of!(iphdr, frag_off)];
const _: [(); 9] = [(); core::mem::offset_of!(iphdr, protocol)];
const _: [(); 10] = [(); core::mem::offset_of!(iphdr, check)];
const _: [(); 12] = [(); core::mem::offset_of!(iphdr, saddr)];
const _: [(); 16] = [(); core::mem::offset_of!(iphdr, daddr)];

// kernel-abi | clang sizeof=2 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct ipv6_opt_hdr {
    pub nexthdr: u8, // offset=0
    pub hdrlen: u8, // offset=1
}
unsafe impl Sync for ipv6_opt_hdr {}
const _: [(); 2] = [(); core::mem::size_of::<ipv6_opt_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<ipv6_opt_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipv6_opt_hdr, nexthdr)];
const _: [(); 1] = [(); core::mem::offset_of!(ipv6_opt_hdr, hdrlen)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipv6hdr {
    _pad_0: [u8; 4],
    pub payload_len: u16, // offset=4
    pub nexthdr: u8, // offset=6
    _pad_1: [u8; 1],
    pub saddr: in6_addr, // offset=8
    pub daddr: in6_addr, // offset=24
}
unsafe impl Sync for ipv6hdr {}
const _: [(); 40] = [(); core::mem::size_of::<ipv6hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<ipv6hdr>()];
const _: [(); 4] = [(); core::mem::offset_of!(ipv6hdr, payload_len)];
const _: [(); 6] = [(); core::mem::offset_of!(ipv6hdr, nexthdr)];
const _: [(); 8] = [(); core::mem::offset_of!(ipv6hdr, saddr)];
const _: [(); 24] = [(); core::mem::offset_of!(ipv6hdr, daddr)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ll_ack_work {
    pub work: work_struct, // offset=0
    pub nl_pid: u32, // offset=32
    pub nl_seq: u32, // offset=36
    pub bearer_id: u8, // offset=40
    pub status_code: u8, // offset=41
    pub current_ch: u8, // offset=42
    _pad_0: [u8; 5],
}
unsafe impl Sync for ll_ack_work {}
const _: [(); 48] = [(); core::mem::size_of::<ll_ack_work>()];
const _: [(); 8] = [(); core::mem::align_of::<ll_ack_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(ll_ack_work, work)];
const _: [(); 32] = [(); core::mem::offset_of!(ll_ack_work, nl_pid)];
const _: [(); 36] = [(); core::mem::offset_of!(ll_ack_work, nl_seq)];
const _: [(); 40] = [(); core::mem::offset_of!(ll_ack_work, bearer_id)];
const _: [(); 41] = [(); core::mem::offset_of!(ll_ack_work, status_code)];
const _: [(); 42] = [(); core::mem::offset_of!(ll_ack_work, current_ch)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mq_map {
    pub bearer: *mut rmnet_bearer_map, // offset=0
    pub is_ll_ch: bool, // offset=8
    pub drop_on_remove: bool, // offset=9
    _pad_0: [u8; 6],
}
unsafe impl Sync for mq_map {}
const _: [(); 16] = [(); core::mem::size_of::<mq_map>()];
const _: [(); 8] = [(); core::mem::align_of::<mq_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(mq_map, bearer)];
const _: [(); 8] = [(); core::mem::offset_of!(mq_map, is_ll_ch)];
const _: [(); 9] = [(); core::mem::offset_of!(mq_map, drop_on_remove)];

// kernel-abi | clang sizeof=4544 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net {
    _pad_0: [u8; 4544],
}
unsafe impl Sync for net {}
const _: [(); 4544] = [(); core::mem::size_of::<net>()];
const _: [(); 64] = [(); core::mem::align_of::<net>()];

// kernel-abi | clang sizeof=2816 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net_device {
    _pad_0: [u8; 8],
    pub netdev_ops: *const net_device_ops, // offset=8
    pub header_ops: *const header_ops, // offset=16
    _pad_1: [u8; 16],
    pub real_num_tx_queues: u32, // offset=40
    pub gso_max_size: u32, // offset=44
    _pad_2: [u8; 8],
    pub mtu: u32, // offset=56
    pub needed_headroom: u16, // offset=60
    _pad_3: [u8; 114],
    pub flags: u32, // offset=176
    pub hard_header_len: u16, // offset=180
    _pad_4: [u8; 2],
    pub features: u64, // offset=184
    _pad_5: [u8; 32],
    pub ifindex: i32, // offset=224
    _pad_6: [u8; 20],
    pub rx_handler: Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32>, // offset=248
    pub rx_handler_data: *mut core::ffi::c_void, // offset=256
    _pad_7: [u8; 16],
    pub name: [u8; 16], // offset=280
    _pad_8: [u8; 184],
    pub hw_features: u64, // offset=480
    _pad_9: [u8; 48],
    pub r#type: u16, // offset=536
    _pad_10: [u8; 222],
    pub ethtool_ops: *const ethtool_ops, // offset=760
    _pad_11: [u8; 23],
    pub perm_addr: [u8; 32], // offset=791
    _pad_12: [u8; 425],
    pub num_tx_queues: u32, // offset=1248
    _pad_13: [u8; 12],
    pub tx_queue_len: u32, // offset=1264
    _pad_14: [u8; 240],
    pub needs_free_netdev: bool, // offset=1508
    _pad_15: [u8; 899],
    pub rtnl_link_ops: *const rtnl_link_ops, // offset=2408
    _pad_16: [u8; 400],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];
const _: [(); 8] = [(); core::mem::offset_of!(net_device, netdev_ops)];
const _: [(); 16] = [(); core::mem::offset_of!(net_device, header_ops)];
const _: [(); 40] = [(); core::mem::offset_of!(net_device, real_num_tx_queues)];
const _: [(); 44] = [(); core::mem::offset_of!(net_device, gso_max_size)];
const _: [(); 56] = [(); core::mem::offset_of!(net_device, mtu)];
const _: [(); 60] = [(); core::mem::offset_of!(net_device, needed_headroom)];
const _: [(); 176] = [(); core::mem::offset_of!(net_device, flags)];
const _: [(); 180] = [(); core::mem::offset_of!(net_device, hard_header_len)];
const _: [(); 184] = [(); core::mem::offset_of!(net_device, features)];
const _: [(); 224] = [(); core::mem::offset_of!(net_device, ifindex)];
const _: [(); 248] = [(); core::mem::offset_of!(net_device, rx_handler)];
const _: [(); 256] = [(); core::mem::offset_of!(net_device, rx_handler_data)];
const _: [(); 280] = [(); core::mem::offset_of!(net_device, name)];
const _: [(); 480] = [(); core::mem::offset_of!(net_device, hw_features)];
const _: [(); 536] = [(); core::mem::offset_of!(net_device, r#type)];
const _: [(); 760] = [(); core::mem::offset_of!(net_device, ethtool_ops)];
const _: [(); 791] = [(); core::mem::offset_of!(net_device, perm_addr)];
const _: [(); 1248] = [(); core::mem::offset_of!(net_device, num_tx_queues)];
const _: [(); 1264] = [(); core::mem::offset_of!(net_device, tx_queue_len)];
const _: [(); 1508] = [(); core::mem::offset_of!(net_device, needs_free_netdev)];
const _: [(); 2408] = [(); core::mem::offset_of!(net_device, rtnl_link_ops)];

// kernel-abi | clang sizeof=664 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct net_device_ops {
    pub ndo_init: Option<unsafe extern "C" fn(*mut net_device) -> i32>, // offset=0
    pub ndo_uninit: Option<unsafe extern "C" fn(*mut net_device)>, // offset=8
    _pad_0: [u8; 16],
    pub ndo_start_xmit: Option<unsafe extern "C" fn(*mut sk_buff, *mut net_device) -> i32>, // offset=32
    _pad_1: [u8; 8],
    pub ndo_select_queue: Option<unsafe extern "C" fn(*mut net_device, *mut sk_buff, *mut net_device) -> u16>, // offset=48
    _pad_2: [u8; 88],
    pub ndo_change_mtu: Option<unsafe extern "C" fn(*mut net_device, i32) -> i32>, // offset=144
    _pad_3: [u8; 16],
    pub ndo_get_stats64: Option<unsafe extern "C" fn(*mut net_device, *mut rtnl_link_stats64)>, // offset=168
    _pad_4: [u8; 160],
    pub ndo_add_slave: Option<unsafe extern "C" fn(*mut net_device, *mut net_device, *mut netlink_ext_ack) -> i32>, // offset=336
    pub ndo_del_slave: Option<unsafe extern "C" fn(*mut net_device, *mut net_device) -> i32>, // offset=344
    _pad_5: [u8; 208],
    pub ndo_get_iflink: Option<unsafe extern "C" fn(*const net_device) -> i32>, // offset=560
    _pad_6: [u8; 96],
}
unsafe impl Sync for net_device_ops {}
const _: [(); 664] = [(); core::mem::size_of::<net_device_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<net_device_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(net_device_ops, ndo_init)];
const _: [(); 8] = [(); core::mem::offset_of!(net_device_ops, ndo_uninit)];
const _: [(); 32] = [(); core::mem::offset_of!(net_device_ops, ndo_start_xmit)];
const _: [(); 48] = [(); core::mem::offset_of!(net_device_ops, ndo_select_queue)];
const _: [(); 144] = [(); core::mem::offset_of!(net_device_ops, ndo_change_mtu)];
const _: [(); 168] = [(); core::mem::offset_of!(net_device_ops, ndo_get_stats64)];
const _: [(); 336] = [(); core::mem::offset_of!(net_device_ops, ndo_add_slave)];
const _: [(); 344] = [(); core::mem::offset_of!(net_device_ops, ndo_del_slave)];
const _: [(); 560] = [(); core::mem::offset_of!(net_device_ops, ndo_get_iflink)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netdev_notifier_info {
    _pad_0: [u8; 16],
}
unsafe impl Sync for netdev_notifier_info {}
const _: [(); 16] = [(); core::mem::size_of::<netdev_notifier_info>()];
const _: [(); 8] = [(); core::mem::align_of::<netdev_notifier_info>()];

// kernel-abi | clang sizeof=320 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct netdev_queue {
    _pad_0: [u8; 320],
}
unsafe impl Sync for netdev_queue {}
const _: [(); 320] = [(); core::mem::size_of::<netdev_queue>()];
const _: [(); 64] = [(); core::mem::align_of::<netdev_queue>()];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netlink_callback {
    _pad_0: [u8; 128],
}
unsafe impl Sync for netlink_callback {}
const _: [(); 128] = [(); core::mem::size_of::<netlink_callback>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_callback>()];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netlink_ext_ack {
    _pad_0: [u8; 128],
}
unsafe impl Sync for netlink_ext_ack {}
const _: [(); 128] = [(); core::mem::size_of::<netlink_ext_ack>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_ext_ack>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct nla_policy {
    pub r#type: u8, // offset=0
    pub validation_type: u8, // offset=1
    pub len: u16, // offset=2
    _pad_0: [u8; 4],
    pub min: i16, // offset=8
    pub max: i16, // offset=10
    _pad_1: [u8; 4],
}
unsafe impl Sync for nla_policy {}
const _: [(); 16] = [(); core::mem::size_of::<nla_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<nla_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(nla_policy, r#type)];
const _: [(); 1] = [(); core::mem::offset_of!(nla_policy, validation_type)];
const _: [(); 2] = [(); core::mem::offset_of!(nla_policy, len)];
const _: [(); 8] = [(); core::mem::offset_of!(nla_policy, min)];
const _: [(); 10] = [(); core::mem::offset_of!(nla_policy, max)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct nlattr {
    _pad_0: [u8; 4],
}
unsafe impl Sync for nlattr {}
const _: [(); 4] = [(); core::mem::size_of::<nlattr>()];
const _: [(); 2] = [(); core::mem::align_of::<nlattr>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nlmsgerr {
    pub error: i32, // offset=0
    pub msg: nlmsghdr, // offset=4
}
unsafe impl Sync for nlmsgerr {}
const _: [(); 20] = [(); core::mem::size_of::<nlmsgerr>()];
const _: [(); 4] = [(); core::mem::align_of::<nlmsgerr>()];
const _: [(); 0] = [(); core::mem::offset_of!(nlmsgerr, error)];
const _: [(); 4] = [(); core::mem::offset_of!(nlmsgerr, msg)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nlmsghdr {
    pub nlmsg_len: u32, // offset=0
    pub nlmsg_type: u16, // offset=4
    pub nlmsg_flags: u16, // offset=6
    pub nlmsg_seq: u32, // offset=8
    pub nlmsg_pid: u32, // offset=12
}
unsafe impl Sync for nlmsghdr {}
const _: [(); 16] = [(); core::mem::size_of::<nlmsghdr>()];
const _: [(); 4] = [(); core::mem::align_of::<nlmsghdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_len)];
const _: [(); 4] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_type)];
const _: [(); 6] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_flags)];
const _: [(); 8] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_seq)];
const _: [(); 12] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_pid)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];

// kernel-abi | clang sizeof=64 align=16 packed=false
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct page {
    _pad_0: [u8; 64],
}
unsafe impl Sync for page {}
const _: [(); 64] = [(); core::mem::size_of::<page>()];
const _: [(); 16] = [(); core::mem::align_of::<page>()];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_cmd_hdr {
    _pad_0: [u8; 1],
    pub mux_id: u8, // offset=1
    pub pkt_len: u16, // offset=2
    pub cmd_name: u8, // offset=4
    _pad_1: [u8; 1],
    pub reserved2: u16, // offset=6
    pub tx_id: u32, // offset=8
}
unsafe impl Sync for qmap_cmd_hdr {}
impl qmap_cmd_hdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_cd_bit(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cd_bit(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_cmd_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cmd_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pad_len(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pad_len(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved_bit(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved_bit(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 12] = [(); core::mem::size_of::<qmap_cmd_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_cmd_hdr>()];
const _: [(); 1] = [(); core::mem::offset_of!(qmap_cmd_hdr, mux_id)];
const _: [(); 2] = [(); core::mem::offset_of!(qmap_cmd_hdr, pkt_len)];
const _: [(); 4] = [(); core::mem::offset_of!(qmap_cmd_hdr, cmd_name)];
const _: [(); 6] = [(); core::mem::offset_of!(qmap_cmd_hdr, reserved2)];
const _: [(); 8] = [(); core::mem::offset_of!(qmap_cmd_hdr, tx_id)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_dfc_config {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub cmd_id: u8, // offset=13
    pub reserved: u8, // offset=14
    _pad_0: [u8; 1],
    pub ep_type: u32, // offset=16
    pub iface_id: u32, // offset=20
    pub reserved3: u32, // offset=24
}
unsafe impl Sync for qmap_dfc_config {}
impl qmap_dfc_config {
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tx_info(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tx_info(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 28] = [(); core::mem::size_of::<qmap_dfc_config>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_dfc_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_dfc_config, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_dfc_config, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_dfc_config, cmd_id)];
const _: [(); 14] = [(); core::mem::offset_of!(qmap_dfc_config, reserved)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_dfc_config, ep_type)];
const _: [(); 20] = [(); core::mem::offset_of!(qmap_dfc_config, iface_id)];
const _: [(); 24] = [(); core::mem::offset_of!(qmap_dfc_config, reserved3)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_dfc_end_marker_cnf {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub reserved: u8, // offset=13
    pub bearer_id: u8, // offset=14
    pub reserved2: u8, // offset=15
    pub reserved3: u16, // offset=16
    pub seq_num: u16, // offset=18
    pub reserved4: u32, // offset=20
}
unsafe impl Sync for qmap_dfc_end_marker_cnf {}
const _: [(); 24] = [(); core::mem::size_of::<qmap_dfc_end_marker_cnf>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_dfc_end_marker_cnf>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_dfc_end_marker_cnf, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_dfc_end_marker_cnf, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_dfc_end_marker_cnf, reserved)];
const _: [(); 14] = [(); core::mem::offset_of!(qmap_dfc_end_marker_cnf, bearer_id)];
const _: [(); 15] = [(); core::mem::offset_of!(qmap_dfc_end_marker_cnf, reserved2)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_dfc_end_marker_cnf, reserved3)];
const _: [(); 18] = [(); core::mem::offset_of!(qmap_dfc_end_marker_cnf, seq_num)];
const _: [(); 20] = [(); core::mem::offset_of!(qmap_dfc_end_marker_cnf, reserved4)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_dfc_end_marker_req {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub reserved: u8, // offset=13
    pub bearer_id: u8, // offset=14
    pub reserved2: u8, // offset=15
    pub reserved3: u16, // offset=16
    pub seq_num: u16, // offset=18
    pub reserved4: u32, // offset=20
}
unsafe impl Sync for qmap_dfc_end_marker_req {}
const _: [(); 24] = [(); core::mem::size_of::<qmap_dfc_end_marker_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_dfc_end_marker_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_dfc_end_marker_req, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_dfc_end_marker_req, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_dfc_end_marker_req, reserved)];
const _: [(); 14] = [(); core::mem::offset_of!(qmap_dfc_end_marker_req, bearer_id)];
const _: [(); 15] = [(); core::mem::offset_of!(qmap_dfc_end_marker_req, reserved2)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_dfc_end_marker_req, reserved3)];
const _: [(); 18] = [(); core::mem::offset_of!(qmap_dfc_end_marker_req, seq_num)];
const _: [(); 20] = [(); core::mem::offset_of!(qmap_dfc_end_marker_req, reserved4)];

// module-local | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_dfc_ind {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub reserved: u8, // offset=13
    pub seq_num: u16, // offset=14
    pub reserved2: u8, // offset=16
    _pad_0: [u8; 1],
    pub bearer_id: u8, // offset=18
    _pad_1: [u8; 1],
    pub grant: u32, // offset=20
    pub rx_bytes: u32, // offset=24
    pub reserved6: u32, // offset=28
}
unsafe impl Sync for qmap_dfc_ind {}
impl qmap_dfc_ind {
    #[inline(always)]
    pub const unsafe fn __bf_get_bearer_status(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 3) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bearer_status(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ll_status(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ll_status(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved3(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 5) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved3(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved4(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved4(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rx_bytes_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rx_bytes_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_bidir(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tcp_bidir(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tx_info(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tx_info(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tx_info_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tx_info_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 32] = [(); core::mem::size_of::<qmap_dfc_ind>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_dfc_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_dfc_ind, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_dfc_ind, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_dfc_ind, reserved)];
const _: [(); 14] = [(); core::mem::offset_of!(qmap_dfc_ind, seq_num)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_dfc_ind, reserved2)];
const _: [(); 18] = [(); core::mem::offset_of!(qmap_dfc_ind, bearer_id)];
const _: [(); 20] = [(); core::mem::offset_of!(qmap_dfc_ind, grant)];
const _: [(); 24] = [(); core::mem::offset_of!(qmap_dfc_ind, rx_bytes)];
const _: [(); 28] = [(); core::mem::offset_of!(qmap_dfc_ind, reserved6)];

// module-local | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_dfc_powersave_req {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    _pad_0: [u8; 1],
    pub reserved2: u8, // offset=14
    _pad_1: [u8; 1],
    pub ep_type: u32, // offset=16
    pub iface_id: u32, // offset=20
    pub num_bearers: u8, // offset=24
    pub bearer_id: [u8; 32], // offset=25
    pub reserved4: [u8; 3], // offset=57
}
unsafe impl Sync for qmap_dfc_powersave_req {}
impl qmap_dfc_powersave_req {
    #[inline(always)]
    pub const unsafe fn __bf_get_allow(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_allow(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_autoshut(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_autoshut(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_mode(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_mode(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved3(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved3(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 60] = [(); core::mem::size_of::<qmap_dfc_powersave_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_dfc_powersave_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_dfc_powersave_req, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_dfc_powersave_req, cmd_ver)];
const _: [(); 14] = [(); core::mem::offset_of!(qmap_dfc_powersave_req, reserved2)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_dfc_powersave_req, ep_type)];
const _: [(); 20] = [(); core::mem::offset_of!(qmap_dfc_powersave_req, iface_id)];
const _: [(); 24] = [(); core::mem::offset_of!(qmap_dfc_powersave_req, num_bearers)];
const _: [(); 25] = [(); core::mem::offset_of!(qmap_dfc_powersave_req, bearer_id)];
const _: [(); 57] = [(); core::mem::offset_of!(qmap_dfc_powersave_req, reserved4)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_dfc_query {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub reserved: u8, // offset=13
    pub bearer_id: u8, // offset=14
    pub reserved2: u8, // offset=15
    pub reserved3: u32, // offset=16
}
unsafe impl Sync for qmap_dfc_query {}
const _: [(); 20] = [(); core::mem::size_of::<qmap_dfc_query>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_dfc_query>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_dfc_query, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_dfc_query, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_dfc_query, reserved)];
const _: [(); 14] = [(); core::mem::offset_of!(qmap_dfc_query, bearer_id)];
const _: [(); 15] = [(); core::mem::offset_of!(qmap_dfc_query, reserved2)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_dfc_query, reserved3)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_dfc_query_resp {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub bearer_id: u8, // offset=13
    _pad_0: [u8; 2],
    pub grant: u32, // offset=16
    pub rx_bytes: u32, // offset=20
    pub reserved4: u32, // offset=24
}
unsafe impl Sync for qmap_dfc_query_resp {}
impl qmap_dfc_query_resp {
    #[inline(always)]
    pub const unsafe fn __bf_get_invalid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_invalid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rx_bytes_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rx_bytes_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_bidir(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tcp_bidir(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 28] = [(); core::mem::size_of::<qmap_dfc_query_resp>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_dfc_query_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_dfc_query_resp, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_dfc_query_resp, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_dfc_query_resp, bearer_id)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_dfc_query_resp, grant)];
const _: [(); 20] = [(); core::mem::offset_of!(qmap_dfc_query_resp, rx_bytes)];
const _: [(); 24] = [(); core::mem::offset_of!(qmap_dfc_query_resp, reserved4)];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_ll_bearer {
    pub bearer_id: u8, // offset=0
    pub status: u8, // offset=1
    pub reserved: [u8; 2], // offset=2
}
unsafe impl Sync for qmap_ll_bearer {}
const _: [(); 4] = [(); core::mem::size_of::<qmap_ll_bearer>()];
const _: [(); 1] = [(); core::mem::align_of::<qmap_ll_bearer>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_ll_bearer, bearer_id)];
const _: [(); 1] = [(); core::mem::offset_of!(qmap_ll_bearer, status)];
const _: [(); 2] = [(); core::mem::offset_of!(qmap_ll_bearer, reserved)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_ll_switch {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub reserved: u8, // offset=13
    pub request_type: u8, // offset=14
    pub num_bearers: u8, // offset=15
    pub bearer: [qmap_ll_bearer; 0], // offset=16
}
unsafe impl Sync for qmap_ll_switch {}
const _: [(); 16] = [(); core::mem::size_of::<qmap_ll_switch>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_ll_switch>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_ll_switch, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_ll_switch, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_ll_switch, reserved)];
const _: [(); 14] = [(); core::mem::offset_of!(qmap_ll_switch, request_type)];
const _: [(); 15] = [(); core::mem::offset_of!(qmap_ll_switch, num_bearers)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_ll_switch, bearer)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_ll_switch_resp {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub reserved: [u8; 2], // offset=13
    pub num_bearers: u8, // offset=15
    pub bearer: [qmap_ll_bearer; 0], // offset=16
}
unsafe impl Sync for qmap_ll_switch_resp {}
const _: [(); 16] = [(); core::mem::size_of::<qmap_ll_switch_resp>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_ll_switch_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_ll_switch_resp, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_ll_switch_resp, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_ll_switch_resp, reserved)];
const _: [(); 15] = [(); core::mem::offset_of!(qmap_ll_switch_resp, num_bearers)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_ll_switch_resp, bearer)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_ll_switch_status {
    pub hdr: qmap_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=12
    pub reserved: [u8; 2], // offset=13
    pub num_bearers: u8, // offset=15
    pub bearer: [qmap_ll_bearer; 0], // offset=16
}
unsafe impl Sync for qmap_ll_switch_status {}
const _: [(); 16] = [(); core::mem::size_of::<qmap_ll_switch_status>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_ll_switch_status>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmap_ll_switch_status, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(qmap_ll_switch_status, cmd_ver)];
const _: [(); 13] = [(); core::mem::offset_of!(qmap_ll_switch_status, reserved)];
const _: [(); 15] = [(); core::mem::offset_of!(qmap_ll_switch_status, num_bearers)];
const _: [(); 16] = [(); core::mem::offset_of!(qmap_ll_switch_status, bearer)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmapv5_cmd_hdr {
    _pad_0: [u8; 1],
    pub mux_id: u8, // offset=1
    pub pkt_len: u16, // offset=2
    pub csum_hdr: rmnet_map_v5_csum_header, // offset=4
    pub cmd_name: u8, // offset=8
    _pad_1: [u8; 1],
    pub reserved2: u16, // offset=10
    pub tx_id: u32, // offset=12
}
unsafe impl Sync for qmapv5_cmd_hdr {}
impl qmapv5_cmd_hdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_cd_bit(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cd_bit(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_cmd_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cmd_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_next_hdr(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_next_hdr(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pad_len(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pad_len(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<qmapv5_cmd_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<qmapv5_cmd_hdr>()];
const _: [(); 1] = [(); core::mem::offset_of!(qmapv5_cmd_hdr, mux_id)];
const _: [(); 2] = [(); core::mem::offset_of!(qmapv5_cmd_hdr, pkt_len)];
const _: [(); 4] = [(); core::mem::offset_of!(qmapv5_cmd_hdr, csum_hdr)];
const _: [(); 8] = [(); core::mem::offset_of!(qmapv5_cmd_hdr, cmd_name)];
const _: [(); 10] = [(); core::mem::offset_of!(qmapv5_cmd_hdr, reserved2)];
const _: [(); 12] = [(); core::mem::offset_of!(qmapv5_cmd_hdr, tx_id)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmapv5_dfc_end_marker_cnf {
    pub hdr: qmapv5_cmd_hdr, // offset=0
    pub cmd_ver: u8, // offset=16
    pub reserved: u8, // offset=17
    pub bearer_id: u8, // offset=18
    pub reserved2: u8, // offset=19
    pub reserved3: u16, // offset=20
    pub seq_num: u16, // offset=22
    pub reserved4: u32, // offset=24
}
unsafe impl Sync for qmapv5_dfc_end_marker_cnf {}
const _: [(); 28] = [(); core::mem::size_of::<qmapv5_dfc_end_marker_cnf>()];
const _: [(); 4] = [(); core::mem::align_of::<qmapv5_dfc_end_marker_cnf>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmapv5_dfc_end_marker_cnf, hdr)];
const _: [(); 16] = [(); core::mem::offset_of!(qmapv5_dfc_end_marker_cnf, cmd_ver)];
const _: [(); 17] = [(); core::mem::offset_of!(qmapv5_dfc_end_marker_cnf, reserved)];
const _: [(); 18] = [(); core::mem::offset_of!(qmapv5_dfc_end_marker_cnf, bearer_id)];
const _: [(); 19] = [(); core::mem::offset_of!(qmapv5_dfc_end_marker_cnf, reserved2)];
const _: [(); 20] = [(); core::mem::offset_of!(qmapv5_dfc_end_marker_cnf, reserved3)];
const _: [(); 22] = [(); core::mem::offset_of!(qmapv5_dfc_end_marker_cnf, seq_num)];
const _: [(); 24] = [(); core::mem::offset_of!(qmapv5_dfc_end_marker_cnf, reserved4)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_elem_info {
    pub data_type: u32, // offset=0
    pub elem_len: u32, // offset=4
    pub elem_size: u32, // offset=8
    pub array_type: u32, // offset=12
    pub tlv_type: u8, // offset=16
    _pad_0: [u8; 3],
    pub offset: u32, // offset=20
    pub ei_array: *const qmi_elem_info, // offset=24
}
unsafe impl Sync for qmi_elem_info {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_elem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_elem_info, data_type)];
const _: [(); 4] = [(); core::mem::offset_of!(qmi_elem_info, elem_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_elem_info, elem_size)];
const _: [(); 12] = [(); core::mem::offset_of!(qmi_elem_info, array_type)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_elem_info, tlv_type)];
const _: [(); 20] = [(); core::mem::offset_of!(qmi_elem_info, offset)];
const _: [(); 24] = [(); core::mem::offset_of!(qmi_elem_info, ei_array)];

// kernel-abi | clang sizeof=264 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qmi_handle {
    _pad_0: [u8; 264],
}
unsafe impl Sync for qmi_handle {}
const _: [(); 264] = [(); core::mem::size_of::<qmi_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_handle>()];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_info {
    pub flag: i32, // offset=0
    _pad_0: [u8; 4],
    pub wda_client: *mut core::ffi::c_void, // offset=8
    pub wda_pending: *mut core::ffi::c_void, // offset=16
    pub dfc_clients: [*mut core::ffi::c_void; 2], // offset=24
    pub dfc_pending: [*mut core::ffi::c_void; 2], // offset=40
    pub dfc_client_exiting: [bool; 2], // offset=56
    _pad_1: [u8; 6],
    pub ps_work_active: u64, // offset=64
    pub ps_enabled: bool, // offset=72
    pub dl_msg_active: bool, // offset=73
    pub ps_ignore_grant: bool, // offset=74
    _pad_2: [u8; 1],
    pub ps_ext: i32, // offset=76
}
unsafe impl Sync for qmi_info {}
const _: [(); 80] = [(); core::mem::size_of::<qmi_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_info, flag)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_info, wda_client)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_info, wda_pending)];
const _: [(); 24] = [(); core::mem::offset_of!(qmi_info, dfc_clients)];
const _: [(); 40] = [(); core::mem::offset_of!(qmi_info, dfc_pending)];
const _: [(); 56] = [(); core::mem::offset_of!(qmi_info, dfc_client_exiting)];
const _: [(); 64] = [(); core::mem::offset_of!(qmi_info, ps_work_active)];
const _: [(); 72] = [(); core::mem::offset_of!(qmi_info, ps_enabled)];
const _: [(); 73] = [(); core::mem::offset_of!(qmi_info, dl_msg_active)];
const _: [(); 74] = [(); core::mem::offset_of!(qmi_info, ps_ignore_grant)];
const _: [(); 76] = [(); core::mem::offset_of!(qmi_info, ps_ext)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_msg_handler {
    pub r#type: u32, // offset=0
    pub msg_id: u32, // offset=4
    pub ei: *const qmi_elem_info, // offset=8
    pub decoded_size: u64, // offset=16
    pub r#fn: Option<unsafe extern "C" fn(*mut qmi_handle, *mut sockaddr_qrtr, *mut qmi_txn, *const core::ffi::c_void)>, // offset=24
}
unsafe impl Sync for qmi_msg_handler {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_msg_handler>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_msg_handler>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_msg_handler, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(qmi_msg_handler, msg_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_msg_handler, ei)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_msg_handler, decoded_size)];
const _: [(); 24] = [(); core::mem::offset_of!(qmi_msg_handler, r#fn)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_ops {
    pub new_server: Option<unsafe extern "C" fn(*mut qmi_handle, *mut qmi_service) -> i32>, // offset=0
    pub del_server: Option<unsafe extern "C" fn(*mut qmi_handle, *mut qmi_service)>, // offset=8
    _pad_0: [u8; 32],
}
unsafe impl Sync for qmi_ops {}
const _: [(); 48] = [(); core::mem::size_of::<qmi_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_ops, new_server)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_ops, del_server)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_response_type_v01 {
    pub result: u16, // offset=0
    pub error: u16, // offset=2
}
unsafe impl Sync for qmi_response_type_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<qmi_response_type_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<qmi_response_type_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_response_type_v01, result)];
const _: [(); 2] = [(); core::mem::offset_of!(qmi_response_type_v01, error)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_rmnet_ps_ind {
    pub ps_on_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=0
    pub ps_off_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=8
    pub list: list_head, // offset=16
}
unsafe impl Sync for qmi_rmnet_ps_ind {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_rmnet_ps_ind>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_rmnet_ps_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_rmnet_ps_ind, ps_on_handler)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_rmnet_ps_ind, ps_off_handler)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_rmnet_ps_ind, list)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qmi_service {
    _pad_0: [u8; 12],
    pub node: u32, // offset=12
    pub port: u32, // offset=16
    _pad_1: [u8; 28],
}
unsafe impl Sync for qmi_service {}
const _: [(); 48] = [(); core::mem::size_of::<qmi_service>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_service>()];
const _: [(); 12] = [(); core::mem::offset_of!(qmi_service, node)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_service, port)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qmi_txn {
    _pad_0: [u8; 72],
}
unsafe impl Sync for qmi_txn {}
const _: [(); 72] = [(); core::mem::size_of::<qmi_txn>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_txn>()];

// module-local | clang sizeof=344 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qos_info {
    pub list: list_head, // offset=0
    pub mux_id: u8, // offset=16
    _pad_0: [u8; 7],
    pub real_dev: *mut net_device, // offset=24
    pub vnd_dev: *mut net_device, // offset=32
    pub flow_head: list_head, // offset=40
    pub bearer_head: list_head, // offset=56
    pub mq: [mq_map; 16], // offset=72
    pub tran_num: u32, // offset=328
    pub qos_lock: spinlock, // offset=332
    pub removed_bearer: *mut rmnet_bearer_map, // offset=336
}
unsafe impl Sync for qos_info {}
const _: [(); 344] = [(); core::mem::size_of::<qos_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qos_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qos_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qos_info, mux_id)];
const _: [(); 24] = [(); core::mem::offset_of!(qos_info, real_dev)];
const _: [(); 32] = [(); core::mem::offset_of!(qos_info, vnd_dev)];
const _: [(); 40] = [(); core::mem::offset_of!(qos_info, flow_head)];
const _: [(); 56] = [(); core::mem::offset_of!(qos_info, bearer_head)];
const _: [(); 72] = [(); core::mem::offset_of!(qos_info, mq)];
const _: [(); 328] = [(); core::mem::offset_of!(qos_info, tran_num)];
const _: [(); 332] = [(); core::mem::offset_of!(qos_info, qos_lock)];
const _: [(); 336] = [(); core::mem::offset_of!(qos_info, removed_bearer)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qspinlock {
    pub val: atomic_t, // offset=0
}
unsafe impl Sync for qspinlock {}
const _: [(); 4] = [(); core::mem::size_of::<qspinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qspinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qspinlock, val)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct raw_spinlock {
    pub raw_lock: qspinlock, // offset=0
}
unsafe impl Sync for raw_spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<raw_spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<raw_spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(raw_spinlock, raw_lock)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_agg_page {
    pub list: list_head, // offset=0
    pub page: *mut page, // offset=16
}
unsafe impl Sync for rmnet_agg_page {}
const _: [(); 24] = [(); core::mem::size_of::<rmnet_agg_page>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_agg_page>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_agg_page, list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_agg_page, page)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_agg_stats {
    pub ul_agg_reuse: u64, // offset=0
    pub ul_agg_alloc: u64, // offset=8
}
unsafe impl Sync for rmnet_agg_stats {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_agg_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_agg_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_agg_stats, ul_agg_reuse)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_agg_stats, ul_agg_alloc)];

// module-local | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_aggregation_state {
    pub params: rmnet_egress_agg_params, // offset=0
    pub agg_time: timespec64, // offset=8
    pub agg_last: timespec64, // offset=24
    pub hrtimer: hrtimer, // offset=40
    pub agg_wq: work_struct, // offset=120
    pub agg_lock: spinlock, // offset=152
    _pad_0: [u8; 4],
    pub agg_skb: *mut sk_buff, // offset=160
    pub send_agg_skb: Option<unsafe extern "C" fn(*mut sk_buff) -> i32>, // offset=168
    pub agg_state: i32, // offset=176
    pub agg_count: u8, // offset=180
    pub agg_size_order: u8, // offset=181
    _pad_1: [u8; 2],
    pub agg_list: list_head, // offset=184
    pub agg_head: *mut rmnet_agg_page, // offset=200
    pub stats: *mut rmnet_agg_stats, // offset=208
}
unsafe impl Sync for rmnet_aggregation_state {}
const _: [(); 216] = [(); core::mem::size_of::<rmnet_aggregation_state>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_aggregation_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_aggregation_state, params)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_time)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_last)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_aggregation_state, hrtimer)];
const _: [(); 120] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_wq)];
const _: [(); 152] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_lock)];
const _: [(); 160] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_skb)];
const _: [(); 168] = [(); core::mem::offset_of!(rmnet_aggregation_state, send_agg_skb)];
const _: [(); 176] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_state)];
const _: [(); 180] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_count)];
const _: [(); 181] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_size_order)];
const _: [(); 184] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_list)];
const _: [(); 200] = [(); core::mem::offset_of!(rmnet_aggregation_state, agg_head)];
const _: [(); 208] = [(); core::mem::offset_of!(rmnet_aggregation_state, stats)];

// module-local | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_bearer_map {
    pub list: list_head, // offset=0
    pub bearer_id: u8, // offset=16
    _pad_0: [u8; 3],
    pub flow_ref: i32, // offset=20
    pub grant_size: u32, // offset=24
    pub grant_thresh: u32, // offset=28
    pub seq: u16, // offset=32
    pub ack_req: u8, // offset=34
    _pad_1: [u8; 1],
    pub last_grant: u32, // offset=36
    pub last_seq: u16, // offset=40
    _pad_2: [u8; 2],
    pub bytes_in_flight: u32, // offset=44
    pub last_adjusted_grant: u32, // offset=48
    pub tcp_bidir: bool, // offset=52
    pub rat_switch: bool, // offset=53
    pub tx_off: bool, // offset=54
    _pad_3: [u8; 1],
    pub ack_txid: u32, // offset=56
    pub mq_idx: u32, // offset=60
    pub ack_mq_idx: u32, // offset=64
    _pad_4: [u8; 4],
    pub qos: *mut qos_info, // offset=72
    pub watchdog: timer_list, // offset=80
    pub watchdog_started: bool, // offset=120
    pub watchdog_quit: bool, // offset=121
    _pad_5: [u8; 2],
    pub watchdog_expire_cnt: u32, // offset=124
    pub ch_switch: rmnet_ch_switch, // offset=128
}
unsafe impl Sync for rmnet_bearer_map {}
const _: [(); 200] = [(); core::mem::size_of::<rmnet_bearer_map>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_bearer_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_bearer_map, list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_bearer_map, bearer_id)];
const _: [(); 20] = [(); core::mem::offset_of!(rmnet_bearer_map, flow_ref)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_bearer_map, grant_size)];
const _: [(); 28] = [(); core::mem::offset_of!(rmnet_bearer_map, grant_thresh)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_bearer_map, seq)];
const _: [(); 34] = [(); core::mem::offset_of!(rmnet_bearer_map, ack_req)];
const _: [(); 36] = [(); core::mem::offset_of!(rmnet_bearer_map, last_grant)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_bearer_map, last_seq)];
const _: [(); 44] = [(); core::mem::offset_of!(rmnet_bearer_map, bytes_in_flight)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_bearer_map, last_adjusted_grant)];
const _: [(); 52] = [(); core::mem::offset_of!(rmnet_bearer_map, tcp_bidir)];
const _: [(); 53] = [(); core::mem::offset_of!(rmnet_bearer_map, rat_switch)];
const _: [(); 54] = [(); core::mem::offset_of!(rmnet_bearer_map, tx_off)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_bearer_map, ack_txid)];
const _: [(); 60] = [(); core::mem::offset_of!(rmnet_bearer_map, mq_idx)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_bearer_map, ack_mq_idx)];
const _: [(); 72] = [(); core::mem::offset_of!(rmnet_bearer_map, qos)];
const _: [(); 80] = [(); core::mem::offset_of!(rmnet_bearer_map, watchdog)];
const _: [(); 120] = [(); core::mem::offset_of!(rmnet_bearer_map, watchdog_started)];
const _: [(); 121] = [(); core::mem::offset_of!(rmnet_bearer_map, watchdog_quit)];
const _: [(); 124] = [(); core::mem::offset_of!(rmnet_bearer_map, watchdog_expire_cnt)];
const _: [(); 128] = [(); core::mem::offset_of!(rmnet_bearer_map, ch_switch)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ch_switch {
    pub current_ch: u8, // offset=0
    pub switch_to_ch: u8, // offset=1
    pub retry_left: u8, // offset=2
    pub status_code: u8, // offset=3
    pub auto_switched: bool, // offset=4
    _pad_0: [u8; 3],
    pub state: u32, // offset=8
    pub switch_txid: u32, // offset=12
    pub flags: u32, // offset=16
    pub timer_quit: bool, // offset=20
    _pad_1: [u8; 3],
    pub guard_timer: timer_list, // offset=24
    pub nl_pid: u32, // offset=64
    pub nl_seq: u32, // offset=68
}
unsafe impl Sync for rmnet_ch_switch {}
const _: [(); 72] = [(); core::mem::size_of::<rmnet_ch_switch>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ch_switch>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ch_switch, current_ch)];
const _: [(); 1] = [(); core::mem::offset_of!(rmnet_ch_switch, switch_to_ch)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_ch_switch, retry_left)];
const _: [(); 3] = [(); core::mem::offset_of!(rmnet_ch_switch, status_code)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_ch_switch, auto_switched)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_ch_switch, state)];
const _: [(); 12] = [(); core::mem::offset_of!(rmnet_ch_switch, switch_txid)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ch_switch, flags)];
const _: [(); 20] = [(); core::mem::offset_of!(rmnet_ch_switch, timer_quit)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ch_switch, guard_timer)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_ch_switch, nl_pid)];
const _: [(); 68] = [(); core::mem::offset_of!(rmnet_ch_switch, nl_seq)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_coal_close_stats {
    pub non_coal: u64, // offset=0
    pub ip_miss: u64, // offset=8
    pub trans_miss: u64, // offset=16
    pub hw_nl: u64, // offset=24
    pub hw_pkt: u64, // offset=32
    pub hw_byte: u64, // offset=40
    pub hw_time: u64, // offset=48
    pub hw_evict: u64, // offset=56
    pub coal: u64, // offset=64
}
unsafe impl Sync for rmnet_coal_close_stats {}
const _: [(); 72] = [(); core::mem::size_of::<rmnet_coal_close_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_coal_close_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_coal_close_stats, non_coal)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_coal_close_stats, ip_miss)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_coal_close_stats, trans_miss)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_coal_close_stats, hw_nl)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_coal_close_stats, hw_pkt)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_coal_close_stats, hw_byte)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_coal_close_stats, hw_time)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_coal_close_stats, hw_evict)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_coal_close_stats, coal)];

// module-local | clang sizeof=296 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_coal_stats {
    pub coal_rx: u64, // offset=0
    pub coal_pkts: u64, // offset=8
    pub coal_hdr_nlo_err: u64, // offset=16
    pub coal_hdr_pkt_err: u64, // offset=24
    pub coal_csum_err: u64, // offset=32
    pub coal_reconstruct: u64, // offset=40
    pub coal_ip_invalid: u64, // offset=48
    pub coal_trans_invalid: u64, // offset=56
    pub close: rmnet_coal_close_stats, // offset=64
    pub coal_veid: [u64; 16], // offset=136
    pub coal_tcp: u64, // offset=264
    pub coal_tcp_bytes: u64, // offset=272
    pub coal_udp: u64, // offset=280
    pub coal_udp_bytes: u64, // offset=288
}
unsafe impl Sync for rmnet_coal_stats {}
const _: [(); 296] = [(); core::mem::size_of::<rmnet_coal_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_coal_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_rx)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_pkts)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_hdr_nlo_err)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_hdr_pkt_err)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_csum_err)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_reconstruct)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_ip_invalid)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_trans_invalid)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_coal_stats, close)];
const _: [(); 136] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_veid)];
const _: [(); 264] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_tcp)];
const _: [(); 272] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_tcp_bytes)];
const _: [(); 280] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_udp)];
const _: [(); 288] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_udp_bytes)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_core_pid_boost_info {
    pub boost_enabled: u32, // offset=0
    pub boost_period: u32, // offset=4
    pub pid: u32, // offset=8
}
unsafe impl Sync for rmnet_core_pid_boost_info {}
const _: [(); 12] = [(); core::mem::size_of::<rmnet_core_pid_boost_info>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_core_pid_boost_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_core_pid_boost_info, boost_enabled)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_core_pid_boost_info, boost_period)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_core_pid_boost_info, pid)];

// module-local | clang sizeof=400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_core_pid_boost_req {
    pub list: [rmnet_core_pid_boost_info; 32], // offset=0
    pub timestamp: u64, // offset=384
    pub list_len: u16, // offset=392
    pub valid: u8, // offset=394
    _pad_0: [u8; 5],
}
unsafe impl Sync for rmnet_core_pid_boost_req {}
const _: [(); 400] = [(); core::mem::size_of::<rmnet_core_pid_boost_req>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_core_pid_boost_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_core_pid_boost_req, list)];
const _: [(); 384] = [(); core::mem::offset_of!(rmnet_core_pid_boost_req, timestamp)];
const _: [(); 392] = [(); core::mem::offset_of!(rmnet_core_pid_boost_req, list_len)];
const _: [(); 394] = [(); core::mem::offset_of!(rmnet_core_pid_boost_req, valid)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_core_pid_bps_info {
    pub tx_bps: u64, // offset=0
    pub pid: u32, // offset=8
    pub boost_remaining_ms: u32, // offset=12
}
unsafe impl Sync for rmnet_core_pid_bps_info {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_core_pid_bps_info>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_core_pid_bps_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_core_pid_bps_info, tx_bps)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_core_pid_bps_info, pid)];
const _: [(); 12] = [(); core::mem::offset_of!(rmnet_core_pid_bps_info, boost_remaining_ms)];

// module-local | clang sizeof=528 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_core_pid_bps_req {
    pub list: [rmnet_core_pid_bps_info; 32], // offset=0
    pub timestamp: u64, // offset=512
    pub list_len: u16, // offset=520
    pub valid: u8, // offset=522
    _pad_0: [u8; 5],
}
unsafe impl Sync for rmnet_core_pid_bps_req {}
const _: [(); 528] = [(); core::mem::size_of::<rmnet_core_pid_bps_req>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_core_pid_bps_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_core_pid_bps_req, list)];
const _: [(); 512] = [(); core::mem::offset_of!(rmnet_core_pid_bps_req, timestamp)];
const _: [(); 520] = [(); core::mem::offset_of!(rmnet_core_pid_bps_req, list_len)];
const _: [(); 522] = [(); core::mem::offset_of!(rmnet_core_pid_bps_req, valid)];

// module-local | clang sizeof=528 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_core_pid_bps_resp {
    pub list: [rmnet_core_pid_bps_info; 32], // offset=0
    pub timestamp: u64, // offset=512
    pub list_len: u16, // offset=520
    pub valid: u8, // offset=522
    _pad_0: [u8; 5],
}
unsafe impl Sync for rmnet_core_pid_bps_resp {}
const _: [(); 528] = [(); core::mem::size_of::<rmnet_core_pid_bps_resp>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_core_pid_bps_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_core_pid_bps_resp, list)];
const _: [(); 512] = [(); core::mem::offset_of!(rmnet_core_pid_bps_resp, timestamp)];
const _: [(); 520] = [(); core::mem::offset_of!(rmnet_core_pid_bps_resp, list_len)];
const _: [(); 522] = [(); core::mem::offset_of!(rmnet_core_pid_bps_resp, valid)];

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_core_tether_info_req {
    pub tether_filters_en: u8, // offset=0
    pub valid: u8, // offset=1
}
unsafe impl Sync for rmnet_core_tether_info_req {}
const _: [(); 2] = [(); core::mem::size_of::<rmnet_core_tether_info_req>()];
const _: [(); 1] = [(); core::mem::align_of::<rmnet_core_tether_info_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_core_tether_info_req, tether_filters_en)];
const _: [(); 1] = [(); core::mem::offset_of!(rmnet_core_tether_info_req, valid)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_client_hooks {
    pub ctl_dl_client_hook: Option<unsafe extern "C" fn(*mut sk_buff)>, // offset=0
}
unsafe impl Sync for rmnet_ctl_client_hooks {}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_ctl_client_hooks>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_client_hooks>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_client_hooks, ctl_dl_client_hook)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_client_if {
    pub reg: Option<unsafe extern "C" fn(*mut rmnet_ctl_client_hooks) -> *mut core::ffi::c_void>, // offset=0
    pub dereg: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=8
    pub send: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> i32>, // offset=16
    pub log: Option<unsafe extern "C" fn(u32, *const u8, i32, *const core::ffi::c_void, u32)>, // offset=24
}
unsafe impl Sync for rmnet_ctl_client_if {}
const _: [(); 32] = [(); core::mem::size_of::<rmnet_ctl_client_if>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_client_if>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_client_if, reg)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_ctl_client_if, dereg)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ctl_client_if, send)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ctl_client_if, log)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_egress_agg_params {
    pub agg_size: u16, // offset=0
    pub agg_count: u8, // offset=2
    pub agg_features: u8, // offset=3
    pub agg_time: u32, // offset=4
}
unsafe impl Sync for rmnet_egress_agg_params {}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_egress_agg_params>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_egress_agg_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_egress_agg_params, agg_size)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_egress_agg_params, agg_count)];
const _: [(); 3] = [(); core::mem::offset_of!(rmnet_egress_agg_params, agg_features)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_egress_agg_params, agg_time)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_endpoint {
    pub mux_id: u8, // offset=0
    _pad_0: [u8; 7],
    pub egress_dev: *mut net_device, // offset=8
    pub hlnode: hlist_node, // offset=16
}
unsafe impl Sync for rmnet_endpoint {}
const _: [(); 32] = [(); core::mem::size_of::<rmnet_endpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_endpoint>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_endpoint, mux_id)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_endpoint, egress_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_endpoint, hlnode)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_flow_map {
    pub list: list_head, // offset=0
    pub bearer_id: u8, // offset=16
    _pad_0: [u8; 3],
    pub flow_id: u32, // offset=20
    pub ip_type: i32, // offset=24
    pub mq_idx: u32, // offset=28
    pub bearer: *mut rmnet_bearer_map, // offset=32
}
unsafe impl Sync for rmnet_flow_map {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_flow_map>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_flow_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_flow_map, list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_flow_map, bearer_id)];
const _: [(); 20] = [(); core::mem::offset_of!(rmnet_flow_map, flow_id)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_flow_map, ip_type)];
const _: [(); 28] = [(); core::mem::offset_of!(rmnet_flow_map, mq_idx)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_flow_map, bearer)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_frag_descriptor {
    pub list: list_head, // offset=0
    pub frags: list_head, // offset=16
    pub dev: *mut net_device, // offset=32
    pub coal_bufsize: u32, // offset=40
    pub coal_bytes: u32, // offset=44
    pub len: u32, // offset=48
    pub hash: u32, // offset=52
    pub priority: u32, // offset=56
    pub tcp_seq: u32, // offset=60
    pub ip_id: u16, // offset=64
    pub tcp_flags: u16, // offset=66
    pub data_offset: u16, // offset=68
    pub gso_size: u16, // offset=70
    pub gso_segs: u16, // offset=72
    pub ip_len: u16, // offset=74
    pub trans_len: u16, // offset=76
    pub ip_proto: u8, // offset=78
    pub trans_proto: u8, // offset=79
    pub pkt_id: u8, // offset=80
    _pad_0: [u8; 7],
}
unsafe impl Sync for rmnet_frag_descriptor {}
impl rmnet_frag_descriptor {
    #[inline(always)]
    pub const unsafe fn __bf_get_csum_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_csum_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_flush_shs(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_flush_shs(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_hdrs_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_hdrs_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ip_id_set(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ip_id_set(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_flags_set(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tcp_flags_set(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_seq_set(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tcp_seq_set(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 88] = [(); core::mem::size_of::<rmnet_frag_descriptor>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_frag_descriptor>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_frag_descriptor, list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_frag_descriptor, frags)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_frag_descriptor, dev)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_frag_descriptor, coal_bufsize)];
const _: [(); 44] = [(); core::mem::offset_of!(rmnet_frag_descriptor, coal_bytes)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_frag_descriptor, len)];
const _: [(); 52] = [(); core::mem::offset_of!(rmnet_frag_descriptor, hash)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_frag_descriptor, priority)];
const _: [(); 60] = [(); core::mem::offset_of!(rmnet_frag_descriptor, tcp_seq)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_frag_descriptor, ip_id)];
const _: [(); 66] = [(); core::mem::offset_of!(rmnet_frag_descriptor, tcp_flags)];
const _: [(); 68] = [(); core::mem::offset_of!(rmnet_frag_descriptor, data_offset)];
const _: [(); 70] = [(); core::mem::offset_of!(rmnet_frag_descriptor, gso_size)];
const _: [(); 72] = [(); core::mem::offset_of!(rmnet_frag_descriptor, gso_segs)];
const _: [(); 74] = [(); core::mem::offset_of!(rmnet_frag_descriptor, ip_len)];
const _: [(); 76] = [(); core::mem::offset_of!(rmnet_frag_descriptor, trans_len)];
const _: [(); 78] = [(); core::mem::offset_of!(rmnet_frag_descriptor, ip_proto)];
const _: [(); 79] = [(); core::mem::offset_of!(rmnet_frag_descriptor, trans_proto)];
const _: [(); 80] = [(); core::mem::offset_of!(rmnet_frag_descriptor, pkt_id)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_frag_descriptor_pool {
    pub free_list: list_head, // offset=0
    pub pool_size: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for rmnet_frag_descriptor_pool {}
const _: [(); 24] = [(); core::mem::size_of::<rmnet_frag_descriptor_pool>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_frag_descriptor_pool>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_frag_descriptor_pool, free_list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_frag_descriptor_pool, pool_size)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_fragment {
    pub list: list_head, // offset=0
    pub frag: skb_frag, // offset=16
}
unsafe impl Sync for rmnet_fragment {}
const _: [(); 32] = [(); core::mem::size_of::<rmnet_fragment>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_fragment>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_fragment, list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_fragment, frag)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ll_buffer {
    pub list: list_head, // offset=0
    pub page: *mut page, // offset=16
    pub temp_alloc: bool, // offset=24
    pub submitted: bool, // offset=25
    _pad_0: [u8; 6],
}
unsafe impl Sync for rmnet_ll_buffer {}
const _: [(); 32] = [(); core::mem::size_of::<rmnet_ll_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ll_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ll_buffer, list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ll_buffer, page)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ll_buffer, temp_alloc)];
const _: [(); 25] = [(); core::mem::offset_of!(rmnet_ll_buffer, submitted)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ll_buffer_pool {
    pub buf_list: list_head, // offset=0
    pub pool_lock: spinlock, // offset=16
    _pad_0: [u8; 4],
    pub last: *mut list_head, // offset=24
    pub pool_size: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for rmnet_ll_buffer_pool {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_ll_buffer_pool>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ll_buffer_pool>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ll_buffer_pool, buf_list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ll_buffer_pool, pool_lock)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ll_buffer_pool, last)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_ll_buffer_pool, pool_size)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ll_client_ops {
    pub buffer_queue: Option<unsafe extern "C" fn(*mut rmnet_ll_endpoint, *mut rmnet_ll_buffer) -> i32>, // offset=0
    pub query_free_descriptors: Option<unsafe extern "C" fn(*mut rmnet_ll_endpoint) -> i32>, // offset=8
    pub tx: Option<unsafe extern "C" fn(*mut sk_buff) -> i32>, // offset=16
    pub init: Option<unsafe extern "C" fn() -> i32>, // offset=24
    pub exit: Option<unsafe extern "C" fn() -> i32>, // offset=32
}
unsafe impl Sync for rmnet_ll_client_ops {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_ll_client_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ll_client_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ll_client_ops, buffer_queue)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_ll_client_ops, query_free_descriptors)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ll_client_ops, tx)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ll_client_ops, init)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_ll_client_ops, exit)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ll_endpoint {
    pub buf_pool: rmnet_ll_buffer_pool, // offset=0
    pub phys_dev: *mut net_device, // offset=40
    pub r#priv: *mut core::ffi::c_void, // offset=48
    pub dev_mru: u32, // offset=56
    pub page_order: u32, // offset=60
    pub buf_len: u32, // offset=64
    _pad_0: [u8; 4],
}
unsafe impl Sync for rmnet_ll_endpoint {}
const _: [(); 72] = [(); core::mem::size_of::<rmnet_ll_endpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ll_endpoint>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ll_endpoint, buf_pool)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_ll_endpoint, phys_dev)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_ll_endpoint, r#priv)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_ll_endpoint, dev_mru)];
const _: [(); 60] = [(); core::mem::offset_of!(rmnet_ll_endpoint, page_order)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_ll_endpoint, buf_len)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ll_stats {
    pub tx_queue: u64, // offset=0
    pub tx_queue_err: u64, // offset=8
    pub tx_complete: u64, // offset=16
    pub tx_complete_err: u64, // offset=24
    pub rx_queue: u64, // offset=32
    pub rx_queue_err: u64, // offset=40
    pub rx_status_err: u64, // offset=48
    pub rx_null: u64, // offset=56
    pub rx_oom: u64, // offset=64
    pub rx_pkts: u64, // offset=72
    pub rx_tmp_allocs: u64, // offset=80
    pub tx_disabled: u64, // offset=88
    pub tx_enabled: u64, // offset=96
    pub tx_fc_queued: u64, // offset=104
    pub tx_fc_sent: u64, // offset=112
    pub tx_fc_err: u64, // offset=120
}
unsafe impl Sync for rmnet_ll_stats {}
const _: [(); 128] = [(); core::mem::size_of::<rmnet_ll_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ll_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_queue)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_queue_err)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_complete)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_complete_err)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_ll_stats, rx_queue)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_ll_stats, rx_queue_err)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_ll_stats, rx_status_err)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_ll_stats, rx_null)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_ll_stats, rx_oom)];
const _: [(); 72] = [(); core::mem::offset_of!(rmnet_ll_stats, rx_pkts)];
const _: [(); 80] = [(); core::mem::offset_of!(rmnet_ll_stats, rx_tmp_allocs)];
const _: [(); 88] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_disabled)];
const _: [(); 96] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_enabled)];
const _: [(); 104] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_fc_queued)];
const _: [(); 112] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_fc_sent)];
const _: [(); 120] = [(); core::mem::offset_of!(rmnet_ll_stats, tx_fc_err)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_coal_metadata {
    pub ip_header: *mut core::ffi::c_void, // offset=0
    pub trans_header: *mut core::ffi::c_void, // offset=8
    pub ip_len: u16, // offset=16
    pub trans_len: u16, // offset=18
    pub data_offset: u16, // offset=20
    pub data_len: u16, // offset=22
    pub ip_proto: u8, // offset=24
    pub trans_proto: u8, // offset=25
    pub pkt_id: u8, // offset=26
    pub pkt_count: u8, // offset=27
    _pad_0: [u8; 4],
}
unsafe impl Sync for rmnet_map_coal_metadata {}
const _: [(); 32] = [(); core::mem::size_of::<rmnet_map_coal_metadata>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_map_coal_metadata>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, ip_header)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, trans_header)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, ip_len)];
const _: [(); 18] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, trans_len)];
const _: [(); 20] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, data_offset)];
const _: [(); 22] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, data_len)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, ip_proto)];
const _: [(); 25] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, trans_proto)];
const _: [(); 26] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, pkt_id)];
const _: [(); 27] = [(); core::mem::offset_of!(rmnet_map_coal_metadata, pkt_count)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_control_command {
    pub command_name: u8, // offset=0
    _pad_0: [u8; 1],
    pub reserved2: u16, // offset=2
    pub transaction_id: u32, // offset=4
    pub flow_control: __anon_rec_edcbbbfdc353, // offset=8
}
unsafe impl Sync for rmnet_map_control_command {}
impl rmnet_map_control_command {
    #[inline(always)]
    pub const unsafe fn __bf_get_cmd_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cmd_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_map_control_command>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_control_command>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_control_command, command_name)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_map_control_command, reserved2)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_map_control_command, transaction_id)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_map_control_command, flow_control)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_control_command_header {
    pub command_name: u8, // offset=0
    _pad_0: [u8; 3],
    pub transaction_id: u32, // offset=4
}
unsafe impl Sync for rmnet_map_control_command_header {}
impl rmnet_map_control_command_header {
    #[inline(always)]
    pub const unsafe fn __bf_get_cmd_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cmd_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_e(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_e(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ext(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ext(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 5) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_source_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 15) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_source_id(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 15) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 15) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_map_control_command_header>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_control_command_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_control_command_header, command_name)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_map_control_command_header, transaction_id)];

// module-local | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_dl_csum_trailer {
    pub reserved1: u8, // offset=0
    _pad_0: [u8; 1],
    pub csum_start_offset: u16, // offset=2
    pub csum_length: u16, // offset=4
    pub csum_value: u16, // offset=6
}
unsafe impl Sync for rmnet_map_dl_csum_trailer {}
impl rmnet_map_dl_csum_trailer {
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_map_dl_csum_trailer>()];
const _: [(); 2] = [(); core::mem::align_of::<rmnet_map_dl_csum_trailer>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_dl_csum_trailer, reserved1)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_map_dl_csum_trailer, csum_start_offset)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_map_dl_csum_trailer, csum_length)];
const _: [(); 6] = [(); core::mem::offset_of!(rmnet_map_dl_csum_trailer, csum_value)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_dl_ind {
    pub priority: u8, // offset=0
    _pad_0: [u8; 7],
    pub dl_hdr_handler_v2: Option<unsafe extern "C" fn(*mut rmnet_map_dl_ind_hdr, *mut rmnet_map_control_command_header)>, // offset=8
    pub dl_trl_handler_v2: Option<unsafe extern "C" fn(*mut rmnet_map_dl_ind_trl, *mut rmnet_map_control_command_header)>, // offset=16
    pub list: list_head, // offset=24
}
unsafe impl Sync for rmnet_map_dl_ind {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_map_dl_ind>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_map_dl_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_dl_ind, priority)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_map_dl_ind, dl_hdr_handler_v2)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_map_dl_ind, dl_trl_handler_v2)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_map_dl_ind, list)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_dl_ind_hdr {
    pub le: __anon_rec_7b295e004469, // offset=0
}
unsafe impl Sync for rmnet_map_dl_ind_hdr {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_map_dl_ind_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_dl_ind_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_dl_ind_hdr, le)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_dl_ind_trl {
    pub seq_le: u32, // offset=0
}
unsafe impl Sync for rmnet_map_dl_ind_trl {}
const _: [(); 4] = [(); core::mem::size_of::<rmnet_map_dl_ind_trl>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_dl_ind_trl>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_dl_ind_trl, seq_le)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_flow_info_le {
    pub mux_id: u32, // offset=0
    pub flow_id: u32, // offset=4
    pub bytes: u32, // offset=8
    pub pkts: u32, // offset=12
}
unsafe impl Sync for rmnet_map_flow_info_le {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_map_flow_info_le>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_flow_info_le>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_flow_info_le, mux_id)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_map_flow_info_le, flow_id)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_map_flow_info_le, bytes)];
const _: [(); 12] = [(); core::mem::offset_of!(rmnet_map_flow_info_le, pkts)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_header {
    _pad_0: [u8; 1],
    pub mux_id: u8, // offset=1
    pub pkt_len: u16, // offset=2
}
unsafe impl Sync for rmnet_map_header {}
impl rmnet_map_header {
    #[inline(always)]
    pub const unsafe fn __bf_get_cd_bit(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cd_bit(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_next_hdr(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_next_hdr(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pad_len(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pad_len(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<rmnet_map_header>()];
const _: [(); 2] = [(); core::mem::align_of::<rmnet_map_header>()];
const _: [(); 1] = [(); core::mem::offset_of!(rmnet_map_header, mux_id)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_map_header, pkt_len)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_pb_ind {
    pub priority: u8, // offset=0
    _pad_0: [u8; 7],
    pub pb_ind_handler: Option<unsafe extern "C" fn(*mut rmnet_map_pb_ind_hdr)>, // offset=8
    pub list: list_head, // offset=16
}
unsafe impl Sync for rmnet_map_pb_ind {}
const _: [(); 32] = [(); core::mem::size_of::<rmnet_map_pb_ind>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_map_pb_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_pb_ind, priority)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_map_pb_ind, pb_ind_handler)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_map_pb_ind, list)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_pb_ind_hdr {
    pub le: __anon_rec_f22c8806b7ab, // offset=0
}
unsafe impl Sync for rmnet_map_pb_ind_hdr {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_map_pb_ind_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_pb_ind_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_pb_ind_hdr, le)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_ul_csum_header {
    pub csum_start_offset: u16, // offset=0
    _pad_0: [u8; 2],
}
unsafe impl Sync for rmnet_map_ul_csum_header {}
impl rmnet_map_ul_csum_header {
    #[inline(always)]
    pub const unsafe fn __bf_get_csum_enabled(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_csum_enabled(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_csum_insert_offset(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 14) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_csum_insert_offset(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 14) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 14) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_udp_ind(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_udp_ind(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<rmnet_map_ul_csum_header>()];
const _: [(); 2] = [(); core::mem::align_of::<rmnet_map_ul_csum_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_ul_csum_header, csum_start_offset)];

// module-local | clang sizeof=28 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_v5_coal_header {
    _pad_0: [u8; 4],
    pub nl_pairs: [rmnet_map_v5_nl_pair; 6], // offset=4
}
unsafe impl Sync for rmnet_map_v5_coal_header {}
impl rmnet_map_v5_coal_header {
    #[inline(always)]
    pub const unsafe fn __bf_get_close_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_close_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_close_value(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_close_value(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_csum_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_csum_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_header_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_header_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_next_hdr(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_next_hdr(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_num_nlos(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 3) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_num_nlos(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_virtual_channel_id(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_virtual_channel_id(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 28] = [(); core::mem::size_of::<rmnet_map_v5_coal_header>()];
const _: [(); 2] = [(); core::mem::align_of::<rmnet_map_v5_coal_header>()];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_map_v5_coal_header, nl_pairs)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_v5_csum_header {
    _pad_0: [u8; 2],
    pub reserved: u16, // offset=2
}
unsafe impl Sync for rmnet_map_v5_csum_header {}
impl rmnet_map_v5_csum_header {
    #[inline(always)]
    pub const unsafe fn __bf_get_aps_prio(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_aps_prio(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_csum_valid_required(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_csum_valid_required(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_header_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_header_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_hw_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_hw_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_hw_reserved_bit(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_hw_reserved_bit(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_next_hdr(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_next_hdr(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_priority(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_priority(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<rmnet_map_v5_csum_header>()];
const _: [(); 2] = [(); core::mem::align_of::<rmnet_map_v5_csum_header>()];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_map_v5_csum_header, reserved)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_v5_nl_pair {
    pub pkt_len: u16, // offset=0
    pub csum_error_bitmap: u8, // offset=2
    pub num_packets: u8, // offset=3
}
unsafe impl Sync for rmnet_map_v5_nl_pair {}
const _: [(); 4] = [(); core::mem::size_of::<rmnet_map_v5_nl_pair>()];
const _: [(); 2] = [(); core::mem::align_of::<rmnet_map_v5_nl_pair>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_v5_nl_pair, pkt_len)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_map_v5_nl_pair, csum_error_bitmap)];
const _: [(); 3] = [(); core::mem::offset_of!(rmnet_map_v5_nl_pair, num_packets)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_v5_tso_header {
    _pad_0: [u8; 2],
    pub segment_size: u16, // offset=2
}
unsafe impl Sync for rmnet_map_v5_tso_header {}
impl rmnet_map_v5_tso_header {
    #[inline(always)]
    pub const unsafe fn __bf_get_header_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_header_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_hw_reserved(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 5) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_hw_reserved(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ip_id_cfg(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ip_id_cfg(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_next_hdr(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_next_hdr(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_priority(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_priority(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_zero_csum(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_zero_csum(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<rmnet_map_v5_tso_header>()];
const _: [(); 2] = [(); core::mem::align_of::<rmnet_map_v5_tso_header>()];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_map_v5_tso_header, segment_size)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_module_hook_info {
    pub func: *mut core::ffi::c_void, // offset=0
}
unsafe impl Sync for rmnet_module_hook_info {}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_module_hook_info>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_module_hook_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_module_hook_info, func)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_module_hook_register_info {
    pub hooknum: i32, // offset=0
    _pad_0: [u8; 4],
    pub func: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for rmnet_module_hook_register_info {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_module_hook_register_info>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_module_hook_register_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_module_hook_register_info, hooknum)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_module_hook_register_info, func)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_pcpu_stats {
    pub stats: rmnet_vnd_stats, // offset=0
    pub syncp: u64_stats_sync, // offset=40
}
unsafe impl Sync for rmnet_pcpu_stats {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_pcpu_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_pcpu_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_pcpu_stats, stats)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_pcpu_stats, syncp)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_pid_node_s {
    pub list: hlist_node, // offset=0
    pub timstamp_last_query: i64, // offset=16
    pub tx_bytes: u64, // offset=24
    pub tx_bytes_last_query: u64, // offset=32
    pub tx_bps: u64, // offset=40
    pub sched_boost_period_ms: u64, // offset=48
    pub sched_boost_remaining_ms: i32, // offset=56
    pub sched_boost_enable: i32, // offset=60
    pub pid: i32, // offset=64
    _pad_0: [u8; 4],
}
unsafe impl Sync for rmnet_pid_node_s {}
const _: [(); 72] = [(); core::mem::size_of::<rmnet_pid_node_s>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_pid_node_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_pid_node_s, list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_pid_node_s, timstamp_last_query)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_pid_node_s, tx_bytes)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_pid_node_s, tx_bytes_last_query)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_pid_node_s, tx_bps)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_pid_node_s, sched_boost_period_ms)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_pid_node_s, sched_boost_remaining_ms)];
const _: [(); 60] = [(); core::mem::offset_of!(rmnet_pid_node_s, sched_boost_enable)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_pid_node_s, pid)];

// module-local | clang sizeof=2872 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_port {
    pub dev: *mut net_device, // offset=0
    pub data_format: u32, // offset=8
    pub nr_rmnet_devs: u8, // offset=12
    pub rmnet_mode: u8, // offset=13
    _pad_0: [u8; 2],
    pub muxed_ep: [hlist_head; 255], // offset=16
    pub bridge_ep: *mut net_device, // offset=2056
    pub rmnet_perf: *mut core::ffi::c_void, // offset=2064
    pub agg_state: [rmnet_aggregation_state; 2], // offset=2072
    pub qmi_info: *mut core::ffi::c_void, // offset=2504
    pub dl_list: list_head, // offset=2512
    pub stats: rmnet_port_priv_stats, // offset=2528
    pub dl_marker_flush: i32, // offset=2776
    _pad_1: [u8; 4],
    pub pb_list: list_head, // offset=2784
    pub shs_cfg: rmnet_shs_clnt_s, // offset=2800
    pub phy_shs_cfg: rmnet_shs_clnt_s, // offset=2816
    pub desc_pool_lock: spinlock, // offset=2832
    _pad_2: [u8; 4],
    pub frag_desc_pool: *mut rmnet_frag_descriptor_pool, // offset=2840
    pub dfc_pm_notifier: notifier_block, // offset=2848
}
unsafe impl Sync for rmnet_port {}
const _: [(); 2872] = [(); core::mem::size_of::<rmnet_port>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_port>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_port, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_port, data_format)];
const _: [(); 12] = [(); core::mem::offset_of!(rmnet_port, nr_rmnet_devs)];
const _: [(); 13] = [(); core::mem::offset_of!(rmnet_port, rmnet_mode)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_port, muxed_ep)];
const _: [(); 2056] = [(); core::mem::offset_of!(rmnet_port, bridge_ep)];
const _: [(); 2064] = [(); core::mem::offset_of!(rmnet_port, rmnet_perf)];
const _: [(); 2072] = [(); core::mem::offset_of!(rmnet_port, agg_state)];
const _: [(); 2504] = [(); core::mem::offset_of!(rmnet_port, qmi_info)];
const _: [(); 2512] = [(); core::mem::offset_of!(rmnet_port, dl_list)];
const _: [(); 2528] = [(); core::mem::offset_of!(rmnet_port, stats)];
const _: [(); 2776] = [(); core::mem::offset_of!(rmnet_port, dl_marker_flush)];
const _: [(); 2784] = [(); core::mem::offset_of!(rmnet_port, pb_list)];
const _: [(); 2800] = [(); core::mem::offset_of!(rmnet_port, shs_cfg)];
const _: [(); 2816] = [(); core::mem::offset_of!(rmnet_port, phy_shs_cfg)];
const _: [(); 2832] = [(); core::mem::offset_of!(rmnet_port, desc_pool_lock)];
const _: [(); 2840] = [(); core::mem::offset_of!(rmnet_port, frag_desc_pool)];
const _: [(); 2848] = [(); core::mem::offset_of!(rmnet_port, dfc_pm_notifier)];

// module-local | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_port_priv_stats {
    pub dl_hdr_last_qmap_vers: u64, // offset=0
    pub dl_hdr_last_ep_id: u64, // offset=8
    pub dl_hdr_last_trans_id: u64, // offset=16
    pub dl_hdr_last_seq: u64, // offset=24
    pub dl_hdr_last_bytes: u64, // offset=32
    pub dl_hdr_last_pkts: u64, // offset=40
    pub dl_hdr_last_flows: u64, // offset=48
    pub dl_hdr_count: u64, // offset=56
    pub dl_hdr_total_bytes: u64, // offset=64
    pub dl_hdr_total_pkts: u64, // offset=72
    pub dl_trl_last_seq: u64, // offset=80
    pub dl_trl_count: u64, // offset=88
    pub agg: rmnet_agg_stats, // offset=96
    pub dl_chain_stat: [u64; 7], // offset=112
    pub dl_frag_stat_1: u64, // offset=168
    pub dl_frag_stat: [u64; 5], // offset=176
    pub pb_marker_count: u64, // offset=216
    pub pb_marker_seq: u64, // offset=224
    pub chained_packets_recvd: u64, // offset=232
    pub packets_chained: u64, // offset=240
}
unsafe impl Sync for rmnet_port_priv_stats {}
const _: [(); 248] = [(); core::mem::size_of::<rmnet_port_priv_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_port_priv_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_last_qmap_vers)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_last_ep_id)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_last_trans_id)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_last_seq)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_last_bytes)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_last_pkts)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_last_flows)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_count)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_total_bytes)];
const _: [(); 72] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_total_pkts)];
const _: [(); 80] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_trl_last_seq)];
const _: [(); 88] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_trl_count)];
const _: [(); 96] = [(); core::mem::offset_of!(rmnet_port_priv_stats, agg)];
const _: [(); 112] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_chain_stat)];
const _: [(); 168] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_frag_stat_1)];
const _: [(); 176] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_frag_stat)];
const _: [(); 216] = [(); core::mem::offset_of!(rmnet_port_priv_stats, pb_marker_count)];
const _: [(); 224] = [(); core::mem::offset_of!(rmnet_port_priv_stats, pb_marker_seq)];
const _: [(); 232] = [(); core::mem::offset_of!(rmnet_port_priv_stats, chained_packets_recvd)];
const _: [(); 240] = [(); core::mem::offset_of!(rmnet_port_priv_stats, packets_chained)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_powersave_work {
    pub work: delayed_work, // offset=0
    pub port: *mut core::ffi::c_void, // offset=88
    pub old_rx_pkts: u64, // offset=96
    pub old_tx_pkts: u64, // offset=104
}
unsafe impl Sync for rmnet_powersave_work {}
const _: [(); 112] = [(); core::mem::size_of::<rmnet_powersave_work>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_powersave_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_powersave_work, work)];
const _: [(); 88] = [(); core::mem::offset_of!(rmnet_powersave_work, port)];
const _: [(); 96] = [(); core::mem::offset_of!(rmnet_powersave_work, old_rx_pkts)];
const _: [(); 104] = [(); core::mem::offset_of!(rmnet_powersave_work, old_tx_pkts)];

// module-local | clang sizeof=504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_priv {
    pub mux_id: u8, // offset=0
    _pad_0: [u8; 7],
    pub real_dev: *mut net_device, // offset=8
    pub pcpu_stats: *mut rmnet_pcpu_stats, // offset=16
    pub gro_cells: gro_cells, // offset=24
    pub stats: rmnet_priv_stats, // offset=32
    pub qos_info: *mut core::ffi::c_void, // offset=480
    pub aps_cb: [u8; 16], // offset=488
}
unsafe impl Sync for rmnet_priv {}
const _: [(); 504] = [(); core::mem::size_of::<rmnet_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_priv, mux_id)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_priv, real_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_priv, pcpu_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_priv, gro_cells)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_priv, stats)];
const _: [(); 480] = [(); core::mem::offset_of!(rmnet_priv, qos_info)];
const _: [(); 488] = [(); core::mem::offset_of!(rmnet_priv, aps_cb)];

// module-local | clang sizeof=448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_priv_stats {
    pub csum_ok: u64, // offset=0
    pub csum_valid_unset: u64, // offset=8
    pub csum_validation_failed: u64, // offset=16
    pub csum_err_bad_buffer: u64, // offset=24
    pub csum_err_invalid_ip_version: u64, // offset=32
    pub csum_err_invalid_transport: u64, // offset=40
    pub csum_fragmented_pkt: u64, // offset=48
    pub csum_skipped: u64, // offset=56
    pub csum_sw: u64, // offset=64
    pub csum_hw: u64, // offset=72
    pub coal: rmnet_coal_stats, // offset=80
    pub ul_prio: u64, // offset=376
    pub tso_pkts: u64, // offset=384
    pub tso_arriv_errs: u64, // offset=392
    pub tso_segment_success: u64, // offset=400
    pub tso_segment_fail: u64, // offset=408
    pub tso_segment_skip: u64, // offset=416
    pub ll_tso_segs: u64, // offset=424
    pub ll_tso_errs: u64, // offset=432
    pub aps_prio: u64, // offset=440
}
unsafe impl Sync for rmnet_priv_stats {}
const _: [(); 448] = [(); core::mem::size_of::<rmnet_priv_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_priv_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_ok)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_valid_unset)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_validation_failed)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_err_bad_buffer)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_err_invalid_ip_version)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_err_invalid_transport)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_fragmented_pkt)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_skipped)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_sw)];
const _: [(); 72] = [(); core::mem::offset_of!(rmnet_priv_stats, csum_hw)];
const _: [(); 80] = [(); core::mem::offset_of!(rmnet_priv_stats, coal)];
const _: [(); 376] = [(); core::mem::offset_of!(rmnet_priv_stats, ul_prio)];
const _: [(); 384] = [(); core::mem::offset_of!(rmnet_priv_stats, tso_pkts)];
const _: [(); 392] = [(); core::mem::offset_of!(rmnet_priv_stats, tso_arriv_errs)];
const _: [(); 400] = [(); core::mem::offset_of!(rmnet_priv_stats, tso_segment_success)];
const _: [(); 408] = [(); core::mem::offset_of!(rmnet_priv_stats, tso_segment_fail)];
const _: [(); 416] = [(); core::mem::offset_of!(rmnet_priv_stats, tso_segment_skip)];
const _: [(); 424] = [(); core::mem::offset_of!(rmnet_priv_stats, ll_tso_segs)];
const _: [(); 432] = [(); core::mem::offset_of!(rmnet_priv_stats, ll_tso_errs)];
const _: [(); 440] = [(); core::mem::offset_of!(rmnet_priv_stats, aps_prio)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_shs_clnt_s {
    pub config: u16, // offset=0
    pub map_mask: u16, // offset=2
    pub max_pkts: u16, // offset=4
    _pad_0: [u8; 2],
    pub info: __anon_rec_2fdb07faa530, // offset=8
}
unsafe impl Sync for rmnet_shs_clnt_s {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_shs_clnt_s>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_shs_clnt_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_shs_clnt_s, config)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_shs_clnt_s, map_mask)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_shs_clnt_s, max_pkts)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_shs_clnt_s, info)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_skb_cb {
    pub flush_shs: u8, // offset=0
    pub qmap_steer: u8, // offset=1
    pub tethered: bool, // offset=2
    _pad_0: [u8; 1],
    pub coal_bytes: u32, // offset=4
    pub coal_bufsize: u32, // offset=8
    pub bif: u32, // offset=12
    pub ack_thresh: u32, // offset=16
    pub ack_forced: u32, // offset=20
}
unsafe impl Sync for rmnet_skb_cb {}
const _: [(); 24] = [(); core::mem::size_of::<rmnet_skb_cb>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_skb_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_skb_cb, flush_shs)];
const _: [(); 1] = [(); core::mem::offset_of!(rmnet_skb_cb, qmap_steer)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_skb_cb, tethered)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_skb_cb, coal_bytes)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_skb_cb, coal_bufsize)];
const _: [(); 12] = [(); core::mem::offset_of!(rmnet_skb_cb, bif)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_skb_cb, ack_thresh)];
const _: [(); 20] = [(); core::mem::offset_of!(rmnet_skb_cb, ack_forced)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_vnd_stats {
    pub rx_pkts: u64, // offset=0
    pub rx_bytes: u64, // offset=8
    pub tx_pkts: u64, // offset=16
    pub tx_bytes: u64, // offset=24
    pub tx_drops: u32, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for rmnet_vnd_stats {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_vnd_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_vnd_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_vnd_stats, rx_pkts)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_vnd_stats, rx_bytes)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_vnd_stats, tx_pkts)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_vnd_stats, tx_bytes)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_vnd_stats, tx_drops)];

// kernel-abi | clang sizeof=240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtnl_link_ops {
    _pad_0: [u8; 48],
    pub kind: *const u8, // offset=48
    pub priv_size: u64, // offset=56
    _pad_1: [u8; 8],
    pub setup: Option<unsafe extern "C" fn(*mut net_device)>, // offset=72
    _pad_2: [u8; 4],
    pub maxtype: u32, // offset=84
    pub policy: *const nla_policy, // offset=88
    pub validate: Option<unsafe extern "C" fn(*mut *mut nlattr, *mut *mut nlattr, *mut netlink_ext_ack) -> i32>, // offset=96
    pub newlink: Option<unsafe extern "C" fn(*mut net_device, *mut rtnl_newlink_params, *mut netlink_ext_ack) -> i32>, // offset=104
    pub changelink: Option<unsafe extern "C" fn(*mut net_device, *mut *mut nlattr, *mut *mut nlattr, *mut netlink_ext_ack) -> i32>, // offset=112
    pub dellink: Option<unsafe extern "C" fn(*mut net_device, *mut list_head)>, // offset=120
    pub get_size: Option<unsafe extern "C" fn(*const net_device) -> u64>, // offset=128
    pub fill_info: Option<unsafe extern "C" fn(*mut sk_buff, *const net_device) -> i32>, // offset=136
    _pad_3: [u8; 96],
}
unsafe impl Sync for rtnl_link_ops {}
const _: [(); 240] = [(); core::mem::size_of::<rtnl_link_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<rtnl_link_ops>()];
const _: [(); 48] = [(); core::mem::offset_of!(rtnl_link_ops, kind)];
const _: [(); 56] = [(); core::mem::offset_of!(rtnl_link_ops, priv_size)];
const _: [(); 72] = [(); core::mem::offset_of!(rtnl_link_ops, setup)];
const _: [(); 84] = [(); core::mem::offset_of!(rtnl_link_ops, maxtype)];
const _: [(); 88] = [(); core::mem::offset_of!(rtnl_link_ops, policy)];
const _: [(); 96] = [(); core::mem::offset_of!(rtnl_link_ops, validate)];
const _: [(); 104] = [(); core::mem::offset_of!(rtnl_link_ops, newlink)];
const _: [(); 112] = [(); core::mem::offset_of!(rtnl_link_ops, changelink)];
const _: [(); 120] = [(); core::mem::offset_of!(rtnl_link_ops, dellink)];
const _: [(); 128] = [(); core::mem::offset_of!(rtnl_link_ops, get_size)];
const _: [(); 136] = [(); core::mem::offset_of!(rtnl_link_ops, fill_info)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtnl_link_stats64 {
    pub rx_packets: u64, // offset=0
    pub tx_packets: u64, // offset=8
    pub rx_bytes: u64, // offset=16
    pub tx_bytes: u64, // offset=24
    _pad_0: [u8; 24],
    pub tx_dropped: u64, // offset=56
    _pad_1: [u8; 136],
}
unsafe impl Sync for rtnl_link_stats64 {}
const _: [(); 200] = [(); core::mem::size_of::<rtnl_link_stats64>()];
const _: [(); 8] = [(); core::mem::align_of::<rtnl_link_stats64>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtnl_link_stats64, rx_packets)];
const _: [(); 8] = [(); core::mem::offset_of!(rtnl_link_stats64, tx_packets)];
const _: [(); 16] = [(); core::mem::offset_of!(rtnl_link_stats64, rx_bytes)];
const _: [(); 24] = [(); core::mem::offset_of!(rtnl_link_stats64, tx_bytes)];
const _: [(); 56] = [(); core::mem::offset_of!(rtnl_link_stats64, tx_dropped)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtnl_newlink_params {
    pub src_net: *mut net, // offset=0
    _pad_0: [u8; 16],
    pub tb: *mut *mut nlattr, // offset=24
    pub data: *mut *mut nlattr, // offset=32
}
unsafe impl Sync for rtnl_newlink_params {}
const _: [(); 40] = [(); core::mem::size_of::<rtnl_newlink_params>()];
const _: [(); 8] = [(); core::mem::align_of::<rtnl_newlink_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtnl_newlink_params, src_net)];
const _: [(); 24] = [(); core::mem::offset_of!(rtnl_newlink_params, tb)];
const _: [(); 32] = [(); core::mem::offset_of!(rtnl_newlink_params, data)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    pub next: *mut sk_buff, // offset=0
    _pad_0: [u8; 8],
    pub dev: *mut net_device, // offset=16
    pub sk: *mut sock, // offset=24
    _pad_1: [u8; 8],
    pub cb: [u8; 48], // offset=40
    _pad_2: [u8; 24],
    pub len: u32, // offset=112
    pub data_len: u32, // offset=116
    _pad_3: [u8; 4],
    pub queue_mapping: u16, // offset=124
    _pad_4: [u8; 10],
    pub csum_start: u16, // offset=136
    pub csum_offset: u16, // offset=138
    pub priority: u32, // offset=140
    _pad_5: [u8; 4],
    pub hash: u32, // offset=148
    _pad_6: [u8; 12],
    pub mark: u32, // offset=164
    _pad_7: [u8; 8],
    pub protocol: u16, // offset=176
    _pad_8: [u8; 22],
    pub head: *mut u8, // offset=200
    pub data: *mut u8, // offset=208
    _pad_9: [u8; 16],
}
unsafe impl Sync for sk_buff {}
impl sk_buff {
    #[inline(always)]
    pub const unsafe fn __bf_get_ip_summed(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(128);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ip_summed(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(128);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pkt_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(128);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 3) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pkt_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(128);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_sw_hash(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(130);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_hash(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(130);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 0] = [(); core::mem::offset_of!(sk_buff, next)];
const _: [(); 16] = [(); core::mem::offset_of!(sk_buff, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(sk_buff, sk)];
const _: [(); 40] = [(); core::mem::offset_of!(sk_buff, cb)];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];
const _: [(); 116] = [(); core::mem::offset_of!(sk_buff, data_len)];
const _: [(); 124] = [(); core::mem::offset_of!(sk_buff, queue_mapping)];
const _: [(); 136] = [(); core::mem::offset_of!(sk_buff, csum_start)];
const _: [(); 138] = [(); core::mem::offset_of!(sk_buff, csum_offset)];
const _: [(); 140] = [(); core::mem::offset_of!(sk_buff, priority)];
const _: [(); 148] = [(); core::mem::offset_of!(sk_buff, hash)];
const _: [(); 164] = [(); core::mem::offset_of!(sk_buff, mark)];
const _: [(); 176] = [(); core::mem::offset_of!(sk_buff, protocol)];
const _: [(); 200] = [(); core::mem::offset_of!(sk_buff, head)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for sk_buff_head {}
const _: [(); 24] = [(); core::mem::size_of::<sk_buff_head>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff_head>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct skb_frag {
    _pad_0: [u8; 12],
    pub offset: u32, // offset=12
}
unsafe impl Sync for skb_frag {}
const _: [(); 16] = [(); core::mem::size_of::<skb_frag>()];
const _: [(); 8] = [(); core::mem::align_of::<skb_frag>()];
const _: [(); 12] = [(); core::mem::offset_of!(skb_frag, offset)];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct skb_shared_info {
    _pad_0: [u8; 2],
    pub nr_frags: u8, // offset=2
    _pad_1: [u8; 1],
    pub gso_size: u16, // offset=4
    pub gso_segs: u16, // offset=6
    pub frag_list: *mut sk_buff, // offset=8
    _pad_2: [u8; 8],
    pub gso_type: u32, // offset=24
    _pad_3: [u8; 20],
    pub frags: [skb_frag; 17], // offset=48
}
unsafe impl Sync for skb_shared_info {}
const _: [(); 320] = [(); core::mem::size_of::<skb_shared_info>()];
const _: [(); 8] = [(); core::mem::align_of::<skb_shared_info>()];
const _: [(); 2] = [(); core::mem::offset_of!(skb_shared_info, nr_frags)];
const _: [(); 4] = [(); core::mem::offset_of!(skb_shared_info, gso_size)];
const _: [(); 6] = [(); core::mem::offset_of!(skb_shared_info, gso_segs)];
const _: [(); 8] = [(); core::mem::offset_of!(skb_shared_info, frag_list)];
const _: [(); 24] = [(); core::mem::offset_of!(skb_shared_info, gso_type)];
const _: [(); 48] = [(); core::mem::offset_of!(skb_shared_info, frags)];

// kernel-abi | clang sizeof=800 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sock {
    _pad_0: [u8; 800],
}
unsafe impl Sync for sock {}
const _: [(); 800] = [(); core::mem::size_of::<sock>()];
const _: [(); 8] = [(); core::mem::align_of::<sock>()];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sockaddr_qrtr {
    pub sq_family: u16, // offset=0
    _pad_0: [u8; 2],
    pub sq_node: u32, // offset=4
    pub sq_port: u32, // offset=8
}
unsafe impl Sync for sockaddr_qrtr {}
const _: [(); 12] = [(); core::mem::size_of::<sockaddr_qrtr>()];
const _: [(); 4] = [(); core::mem::align_of::<sockaddr_qrtr>()];
const _: [(); 0] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_family)];
const _: [(); 4] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_node)];
const _: [(); 8] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_port)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spinlock {
    pub rlock: raw_spinlock, // offset=0
}
unsafe impl Sync for spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(spinlock, rlock)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct svc_info {
    pub instance: u32, // offset=0
    pub ep_type: u32, // offset=4
    pub iface_id: u32, // offset=8
}
unsafe impl Sync for svc_info {}
const _: [(); 12] = [(); core::mem::size_of::<svc_info>()];
const _: [(); 4] = [(); core::mem::align_of::<svc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(svc_info, instance)];
const _: [(); 4] = [(); core::mem::offset_of!(svc_info, ep_type)];
const _: [(); 8] = [(); core::mem::offset_of!(svc_info, iface_id)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tasklet_struct {
    _pad_0: [u8; 16],
    pub count: atomic_t, // offset=16
    pub use_callback: bool, // offset=20
    _pad_1: [u8; 3],
    pub callback: Option<unsafe extern "C" fn(*mut tasklet_struct)>, // offset=24
    _pad_2: [u8; 8],
}
unsafe impl Sync for tasklet_struct {}
const _: [(); 40] = [(); core::mem::size_of::<tasklet_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<tasklet_struct>()];
const _: [(); 16] = [(); core::mem::offset_of!(tasklet_struct, count)];
const _: [(); 20] = [(); core::mem::offset_of!(tasklet_struct, use_callback)];
const _: [(); 24] = [(); core::mem::offset_of!(tasklet_struct, callback)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tcmsg {
    pub tcm_family: u8, // offset=0
    pub tcm__pad1: u8, // offset=1
    pub tcm__pad2: u16, // offset=2
    pub tcm_ifindex: i32, // offset=4
    pub tcm_handle: u32, // offset=8
    pub tcm_parent: u32, // offset=12
    pub tcm_info: u32, // offset=16
}
unsafe impl Sync for tcmsg {}
const _: [(); 20] = [(); core::mem::size_of::<tcmsg>()];
const _: [(); 4] = [(); core::mem::align_of::<tcmsg>()];
const _: [(); 0] = [(); core::mem::offset_of!(tcmsg, tcm_family)];
const _: [(); 1] = [(); core::mem::offset_of!(tcmsg, tcm__pad1)];
const _: [(); 2] = [(); core::mem::offset_of!(tcmsg, tcm__pad2)];
const _: [(); 4] = [(); core::mem::offset_of!(tcmsg, tcm_ifindex)];
const _: [(); 8] = [(); core::mem::offset_of!(tcmsg, tcm_handle)];
const _: [(); 12] = [(); core::mem::offset_of!(tcmsg, tcm_parent)];
const _: [(); 16] = [(); core::mem::offset_of!(tcmsg, tcm_info)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union tcp_word_hdr {
    pub words: [u32; 5],
    pub _kforge_size_pad: [u8; 20],
}
unsafe impl Sync for tcp_word_hdr {}
const _: [(); 20] = [(); core::mem::size_of::<tcp_word_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<tcp_word_hdr>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tcphdr {
    pub source: u16, // offset=0
    pub dest: u16, // offset=2
    pub seq: u32, // offset=4
    _pad_0: [u8; 8],
    pub check: u16, // offset=16
    _pad_1: [u8; 2],
}
unsafe impl Sync for tcphdr {}
impl tcphdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_doff(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_doff(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_fin(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_fin(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_psh(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_psh(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 20] = [(); core::mem::size_of::<tcphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<tcphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(tcphdr, source)];
const _: [(); 2] = [(); core::mem::offset_of!(tcphdr, dest)];
const _: [(); 4] = [(); core::mem::offset_of!(tcphdr, seq)];
const _: [(); 16] = [(); core::mem::offset_of!(tcphdr, check)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timespec64 {
    pub tv_sec: i64, // offset=0
    pub tv_nsec: i64, // offset=8
}
unsafe impl Sync for timespec64 {}
const _: [(); 16] = [(); core::mem::size_of::<timespec64>()];
const _: [(); 8] = [(); core::mem::align_of::<timespec64>()];
const _: [(); 0] = [(); core::mem::offset_of!(timespec64, tv_sec)];
const _: [(); 8] = [(); core::mem::offset_of!(timespec64, tv_nsec)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct u64_stats_sync {
    _empty: [u8; 0],
}
unsafe impl Sync for u64_stats_sync {}
const _: [(); 0] = [(); core::mem::size_of::<u64_stats_sync>()];
const _: [(); 1] = [(); core::mem::align_of::<u64_stats_sync>()];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct udphdr {
    pub source: u16, // offset=0
    pub dest: u16, // offset=2
    pub len: u16, // offset=4
    pub check: u16, // offset=6
}
unsafe impl Sync for udphdr {}
const _: [(); 8] = [(); core::mem::size_of::<udphdr>()];
const _: [(); 2] = [(); core::mem::align_of::<udphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(udphdr, source)];
const _: [(); 2] = [(); core::mem::offset_of!(udphdr, dest)];
const _: [(); 4] = [(); core::mem::offset_of!(udphdr, len)];
const _: [(); 6] = [(); core::mem::offset_of!(udphdr, check)];

// module-local | clang sizeof=344 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wda_qmi_data {
    pub rmnet_port: *mut core::ffi::c_void, // offset=0
    pub wda_wq: *mut workqueue_struct, // offset=8
    pub svc_arrive: work_struct, // offset=16
    pub handle: qmi_handle, // offset=48
    pub ssctl: sockaddr_qrtr, // offset=312
    pub svc: svc_info, // offset=324
    pub restart_state: i32, // offset=336
    _pad_0: [u8; 4],
}
unsafe impl Sync for wda_qmi_data {}
const _: [(); 344] = [(); core::mem::size_of::<wda_qmi_data>()];
const _: [(); 8] = [(); core::mem::align_of::<wda_qmi_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(wda_qmi_data, rmnet_port)];
const _: [(); 8] = [(); core::mem::offset_of!(wda_qmi_data, wda_wq)];
const _: [(); 16] = [(); core::mem::offset_of!(wda_qmi_data, svc_arrive)];
const _: [(); 48] = [(); core::mem::offset_of!(wda_qmi_data, handle)];
const _: [(); 312] = [(); core::mem::offset_of!(wda_qmi_data, ssctl)];
const _: [(); 324] = [(); core::mem::offset_of!(wda_qmi_data, svc)];
const _: [(); 336] = [(); core::mem::offset_of!(wda_qmi_data, restart_state)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wda_set_powersave_config_req_msg_v01 {
    pub ep_id: data_ep_id_type_v01, // offset=0
    pub req_data_cfg_valid: u8, // offset=8
    _pad_0: [u8; 3],
    pub req_data_cfg: i32, // offset=12
}
unsafe impl Sync for wda_set_powersave_config_req_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wda_set_powersave_config_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wda_set_powersave_config_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wda_set_powersave_config_req_msg_v01, ep_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wda_set_powersave_config_req_msg_v01, req_data_cfg_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wda_set_powersave_config_req_msg_v01, req_data_cfg)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wda_set_powersave_config_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub data_cfg_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub data_cfg: i32, // offset=8
}
unsafe impl Sync for wda_set_powersave_config_resp_msg_v01 {}
const _: [(); 12] = [(); core::mem::size_of::<wda_set_powersave_config_resp_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wda_set_powersave_config_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wda_set_powersave_config_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wda_set_powersave_config_resp_msg_v01, data_cfg_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wda_set_powersave_config_resp_msg_v01, data_cfg)];

// module-local | clang sizeof=39 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wda_set_powersave_mode_req_msg_v01 {
    pub powersave_control_flag: u8, // offset=0
    pub allow_dfc_notify_valid: u8, // offset=1
    pub allow_dfc_notify: u8, // offset=2
    pub allow_bearer_id_list_valid: u8, // offset=3
    pub allow_bearer_id_list_len: u8, // offset=4
    pub allow_bearer_id_list: [u8; 32], // offset=5
    pub auto_shut_allow_bearer_valid: u8, // offset=37
    pub auto_shut_allow_bearer: u8, // offset=38
}
unsafe impl Sync for wda_set_powersave_mode_req_msg_v01 {}
const _: [(); 39] = [(); core::mem::size_of::<wda_set_powersave_mode_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wda_set_powersave_mode_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wda_set_powersave_mode_req_msg_v01, powersave_control_flag)];
const _: [(); 1] = [(); core::mem::offset_of!(wda_set_powersave_mode_req_msg_v01, allow_dfc_notify_valid)];
const _: [(); 2] = [(); core::mem::offset_of!(wda_set_powersave_mode_req_msg_v01, allow_dfc_notify)];
const _: [(); 3] = [(); core::mem::offset_of!(wda_set_powersave_mode_req_msg_v01, allow_bearer_id_list_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wda_set_powersave_mode_req_msg_v01, allow_bearer_id_list_len)];
const _: [(); 5] = [(); core::mem::offset_of!(wda_set_powersave_mode_req_msg_v01, allow_bearer_id_list)];
const _: [(); 37] = [(); core::mem::offset_of!(wda_set_powersave_mode_req_msg_v01, auto_shut_allow_bearer_valid)];
const _: [(); 38] = [(); core::mem::offset_of!(wda_set_powersave_mode_req_msg_v01, auto_shut_allow_bearer)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wda_set_powersave_mode_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wda_set_powersave_mode_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wda_set_powersave_mode_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wda_set_powersave_mode_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wda_set_powersave_mode_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_struct {
    pub data: atomic64_t, // offset=0
    pub entry: list_head, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut work_struct)>, // offset=24
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(work_struct, data)];
const _: [(); 8] = [(); core::mem::offset_of!(work_struct, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(work_struct, func)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

