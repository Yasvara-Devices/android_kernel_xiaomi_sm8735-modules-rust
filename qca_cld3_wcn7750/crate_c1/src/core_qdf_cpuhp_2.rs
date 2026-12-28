// ===========================================================================
// LAYER 1: Module Core Logic — qdf_cpuhp_2
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_cpuhp.c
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
    pub static mut __qdf_cpuhp_on_up: Option<unsafe extern "C" fn(u32)> = None;
    pub static mut __qdf_cpuhp_on_down: Option<unsafe extern "C" fn(u32)> = None;
    pub static mut registered_hotplug_state: i32 = 0 as i32;
}
use __globals::__qdf_cpuhp_on_up;
use __globals::__qdf_cpuhp_on_down;
use __globals::registered_hotplug_state;

// source line 77
unsafe extern "C" fn qdf_cpuhp_up_handler(mut cpu: u32) -> i32 {
    ((__qdf_cpuhp_on_up).unwrap_unchecked())(cpu);
    return (0 as i32);
}

// source line 84
unsafe extern "C" fn qdf_cpuhp_down_handler(mut cpu: u32) -> i32 {
    ((__qdf_cpuhp_on_down).unwrap_unchecked())(cpu);
    return (0 as i32);
}

// source line 91
#[inline(always)]
unsafe extern "C" fn qdf_cpuhp_register_callbacks() {
    registered_hotplug_state = cpuhp_setup_state((185 as i32), ((b"wlan/qca-qdf:online\0".as_ptr()) as *const u8), Some(qdf_cpuhp_up_handler), Some(qdf_cpuhp_down_handler));
}

// source line 99
#[inline(always)]
unsafe extern "C" fn qdf_cpuhp_unregister_callbacks() {
    {
        if (!((registered_hotplug_state) != 0)) {
        }
    }
    if (registered_hotplug_state) != 0 {
        cpuhp_remove_state(registered_hotplug_state);
    }
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_cpuhp_os_init(mut on_up: Option<unsafe extern "C" fn(u32)>, mut on_down: Option<unsafe extern "C" fn(u32)>) {
    __qdf_cpuhp_on_up = on_up;
    __qdf_cpuhp_on_down = on_down;
    qdf_cpuhp_register_callbacks();
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_cpuhp_os_deinit() {
    qdf_cpuhp_unregister_callbacks();
}

