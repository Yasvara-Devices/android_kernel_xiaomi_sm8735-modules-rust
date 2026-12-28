/* Auto-generated per-TU Layer-2 Kernel ABI C glue: nxp_nci::i2c_drv */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/nxp/opensource/driver/nfc/common.h"

void __kabi_wrap_nxp_nci___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_nxp_nci_device_init_wakeup(struct device * __kf_p0, bool __kf_p1) {
    return (device_init_wakeup)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_nxp_nci_device_may_wakeup(struct device * __kf_p0) {
    return (device_may_wakeup)(__kf_p0);
}

int __kabi_wrap_nxp_nci_disable_irq_wake(unsigned int __kf_p0) {
    return (disable_irq_wake)(__kf_p0);
}

int __kabi_wrap_nxp_nci_enable_irq_wake(unsigned int __kf_p0) {
    return (enable_irq_wake)(__kf_p0);
}

bool __kabi_wrap_nxp_nci_i2c_check_functionality(struct i2c_adapter * __kf_p0, u32 __kf_p1) {
    return (i2c_check_functionality)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_nxp_nci_i2c_get_clientdata(const struct i2c_client * __kf_p0) {
    return (i2c_get_clientdata)(__kf_p0);
}

int __kabi_wrap_nxp_nci_i2c_master_send(const struct i2c_client * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (i2c_master_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_nxp_nci_i2c_set_clientdata(struct i2c_client * __kf_p0, void * __kf_p1) {
    (i2c_set_clientdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_nxp_nci_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_nxp_nci_pm_wakeup_event(struct device * __kf_p0, unsigned int __kf_p1) {
    (pm_wakeup_event)(__kf_p0, __kf_p1);
}

int __kabi_wrap_nxp_nci_request_irq(unsigned int __kf_p0, enum irqreturn (*__kf_p1)(int, void *), unsigned long __kf_p2, const char * __kf_p3, void * __kf_p4) {
    return (request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_nxp_nci_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_nxp_nci_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

/* TU i2c_drv | 14 static-inline wrappers | 0 asm helpers | tracepoints=false */
